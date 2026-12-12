//! Upload memory for bytes the CPU sends to buffers in the card's memory.
//! A user cuts a piece of `n` bytes, writes the bytes into it, and queues a
//! copy out of it; the submission that takes the copy marks the piece taken
//! by its number. Pieces are cut from 8 or 16 MiB arenas, and an arena
//! is cut from again once nothing waits in it and the highest submission
//! that took a piece of it has finished. A piece of more than
//! [`ARENA_PIECE_MOST`] bytes is an upload buffer of its own, which the
//! caller retires once its copy is on a queue.
//!
//! Each user keeps its own [`Staging`] behind its own lock (the buffer
//! objects' uploads, `crate::shadow`; the fed heap, `crate::heapfeed`): the
//! arenas are written only under it.
//!
//! The lock protects the arenas; the host's call that makes upload memory is
//! made with no lock held, since the submitting thread waits for the users'
//! locks. So [`Staging::cut`] never makes memory: where no arena has room
//! and none is free, or the piece is a buffer of its own, it says what is
//! wanted ([`Want`]). The user lets its lock go, has it made
//! ([`Want::make`]), takes the lock again and cuts the piece from what was
//! made. A concurrent maker's spare is retained until an idle tail trim.
//!
//! What the users keep for it: a piece's bytes are read and its copy queued
//! in one section of the user's lock, the cut included, so that a later
//! copy holds later bytes whichever threads make them.

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

use crate::host::host;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

/// Bytes of an upload arena.
const ARENA: u64 = 16 << 20;
const COMPACT_ARENA: u64 = 8 << 20;
const IDLE_SUBMISSIONS: u64 = 120;
static PRESSURE: AtomicBool = AtomicBool::new(false);
static MADE: AtomicU64 = AtomicU64::new(0);
static TRIMMED: AtomicU64 = AtomicU64::new(0);

// Only count a 3 -> 2 -> 3 cycle in the very same pool. An allocation
// from another heap shard is not evidence that trimming was premature.
const GRACE_MS: u64 = 5_000;
static REGROWN: AtomicU64 = AtomicU64::new(0);
static REUSED: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct Third {
    trimmed_ms: Option<u64>,
    regrown: bool,
    used_ms: Option<u64>,
    deferred: bool,
}

impl Third {
    fn trimmed(&mut self, now: u64) {
        *self = Self { trimmed_ms: (now > 0).then_some(now), ..Self::default() };
    }

    fn added(&mut self, now: u64) {
        self.regrown = self.trimmed_ms.take().is_some_and(|at| now.saturating_sub(at) < GRACE_MS);
        if self.regrown {
            REGROWN.fetch_add(1, Relaxed);
        }
    }

    fn used(&mut self, now: u64) {
        self.used_ms = Some(now);
        if std::mem::take(&mut self.deferred) {
            REUSED.fetch_add(1, Relaxed);
        }
    }

    fn defer(&mut self, now: u64, policy: Retention) -> bool {
        if policy.grace && policy.keep == 2 && self.regrown
            && self.used_ms.is_some_and(|at| now.saturating_sub(at) < GRACE_MS)
        {
            self.deferred = true;
            return true;
        }
        false
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Retention {
    keep: usize,
    compact: bool,
    grace: bool,
}

fn grace_enabled() -> bool {
    static GRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GRACE.get_or_init(|| kn_core::env_var("KN_UPLOAD_GRACE").is_ok_and(|v| v.trim() == "1"))
}

fn arena_size(compact: bool) -> u64 {
    if compact { COMPACT_ARENA } else { ARENA }
}

fn pressure(previous: bool, available: Option<u64>) -> bool {
    match available {
        Some(n) if n < 1536 << 20 => true,
        Some(n) if n >= 2560 << 20 => false,
        _ => previous,
    }
}

fn keep_arenas(compact: bool, low: bool, tight: bool) -> usize {
    match (low, compact && tight) {
        (false, _) => 4,
        (true, true) => 1,
        (true, false) => 2,
    }
}

/// Use the existing frame report's RAM sample. Never call the OS while
/// holding an upload lock, and do not oscillate around a single threshold.
pub(crate) fn report(available: Option<u64>) {
    if !crate::host::compact_memory() {
        return;
    }
    let old = PRESSURE.load(Relaxed);
    let tight = pressure(old, available);
    PRESSURE.store(tight, Relaxed);
    let made = MADE.swap(0, Relaxed);
    let trimmed = TRIMMED.swap(0, Relaxed);
    let regrown = REGROWN.swap(0, Relaxed);
    let reused = REUSED.swap(0, Relaxed);
    if old != tight || crate::perf_flags::pacing_trace() {
        tracing::info!(
            tight, arena_mib = COMPACT_ARENA >> 20,
            idle_target = keep_arenas(true, true, tight),
            made_mib = made >> 20, trimmed_mib = trimmed >> 20,
            grace_enabled = grace_enabled(), third_regrown_5s = regrown, deferred_reused = reused,
            "upload arenas: compact memory"
        );
    }
}

fn reusable(waiting: u32, sent_in: u64, finished: u64) -> bool {
    waiting == 0 && sent_in <= finished
}

fn can_trim(waiting: u32, sent_in: u64, finished: u64, current: bool, compact: bool) -> bool {
    (!current || compact) && reusable(waiting, sent_in, finished)
        && finished - sent_in >= IDLE_SUBMISSIONS
}

/// An upload of more than this gets a buffer of its own.
const ARENA_PIECE_MOST: u64 = 4 << 20;

/// Upload memory cut for one upload: the CPU writes the piece, and the
/// copy of the submission that takes it reads it.
pub(crate) struct Piece {
    pub(crate) buffer: ID3D12Resource,
    /// Where the piece begins in `buffer`.
    pub(crate) offset: u64,
    /// Where the CPU writes it (`buffer`'s mapping at `offset`).
    pub(crate) data: *mut u8,
    /// The arena it was cut from; none for a buffer of its own.
    pub(crate) arena: Option<usize>,
}

/// One arena of upload memory.
struct Arena {
    capacity: u64,
    buffer: ID3D12Resource,
    data: *mut u8,
    /// Bytes cut since it was last (re)started.
    used: u64,
    /// Pieces cut and not yet taken by a submission.
    waiting: u32,
    /// The highest submission that took a piece of it: it is used again
    /// once that one has finished and nothing waits in it.
    sent_in: u64,
}

/// A user's arenas.
pub(crate) struct Staging {
    arenas: Vec<Arena>,
    third: Third,
    /// The arena pieces are cut from now.
    current: Option<usize>,
    /// The name its arenas are given on the host.
    name: &'static str,
    /// Told of every upload buffer made: whether an arena, and its bytes.
    made: fn(bool, u64),
}

// SAFETY: the arenas' mappings are written only by the holder of the
// `Staging` (each user keeps it behind its own lock); D3D12 objects are
// free-threaded.
unsafe impl Send for Staging {}

impl Staging {
    /// No arenas yet. `name`: what its arenas are called on the host;
    /// `made`: told of each upload buffer made (whether an arena, bytes).
    pub(crate) const fn new(name: &'static str, made: fn(bool, u64)) -> Staging {
        Staging {
            arenas: Vec::new(), current: None, name, made,
            third: Third { trimmed_ms: None, regrown: false, used_ms: None, deferred: false },
        }
    }

    /// Upload memory for `len` bytes: from an arena, or a buffer of its own
    /// over [`ARENA_PIECE_MOST`]. Makes nothing: where that takes upload
    /// memory not yet made, what is wanted, which the caller makes with its
    /// lock let go and cuts from with [`Staging::cut_with`].
    pub(crate) fn cut(&mut self, len: u64) -> Result<Piece, Want> {
        let (name, made) = (self.name, self.made);
        let want = |own| Want { len, own, name, made };
        if len > ARENA_PIECE_MOST {
            return Err(want(true));
        }
        let piece = len.max(1).next_multiple_of(16);
        if self.current.is_none_or(|i| self.arenas[i].used + piece > self.arenas[i].capacity) {
            let finished = crate::host::finished();
            let current = self.current;
            // A full current arena can be rewound too, but only once
            // every piece was taken and its final submission has landed.
            let compact = crate::host::compact_memory();
            let free = self.arenas.iter().enumerate().position(|(i, a)| {
                (Some(i) != current || compact) && reusable(a.waiting, a.sent_in, finished)
            });
            let Some(i) = free else {
                return Err(want(false));
            };
            self.arenas[i].used = 0;
            self.current = Some(i);
        }
        Ok(self.cut_current(piece))
    }

    /// Upload memory for `len` bytes from `made` (a [`Want`]'s, made with
    /// no lock held): a buffer of its own is the piece; an arena is added
    /// to the arenas, becomes the current one if that has no room for the
    /// piece, and the piece is cut from the current one. `Err(made)`, with
    /// nothing changed, where `made` cannot hold the piece (an arena for a
    /// piece over [`ARENA_PIECE_MOST`], a buffer of its own shorter than
    /// `len`): never for the `len` of the [`Want`] it was made for. The
    /// caller drops it with its lock let go.
    pub(crate) fn cut_with(&mut self, len: u64, made: Made) -> Result<Piece, Made> {
        if made.own {
            if made.len < len {
                return Err(made);
            }
            return Ok(Piece { buffer: made.buffer, offset: 0, data: made.data, arena: None });
        }
        if len > ARENA_PIECE_MOST || made.len < len.max(1).next_multiple_of(16) {
            return Err(made);
        }
        if self.arenas.len() == 2 && self.third.trimmed_ms.is_some() {
            self.third.added(crate::host::coarse_ms());
        }
        self.arenas.push(Arena {
            capacity: made.len, buffer: made.buffer, data: made.data, used: 0, waiting: 0, sent_in: 0,
        });
        let piece = len.max(1).next_multiple_of(16);
        if self.current.is_none_or(|i| self.arenas[i].used + piece > self.arenas[i].capacity) {
            self.current = Some(self.arenas.len() - 1);
        }
        Ok(self.cut_current(piece))
    }

    /// [`Staging::cut_with`] of `made` where there is some and it holds the
    /// piece, else [`Staging::cut`]. What of `made` is not used stays in it,
    /// for the caller to drop with its lock let go.
    pub(crate) fn cut_from(&mut self, len: u64, made: &mut Option<Made>) -> Result<Piece, Want> {
        match made.take().map(|m| self.cut_with(len, m)) {
            Some(Ok(piece)) => Ok(piece),
            Some(Err(m)) => {
                *made = Some(m);
                self.cut(len)
            }
            None => self.cut(len),
        }
    }

    /// A piece of `piece` bytes (on 16) from the current arena, which has
    /// room for it.
    fn cut_current(&mut self, piece: u64) -> Piece {
        let i = self.current.expect("an arena with room is current");
        let a = &mut self.arenas[i];
        let at = a.used;
        a.used += piece;
        a.waiting += 1;
        debug_assert!(a.used <= a.capacity);
        // SAFETY: the whole aligned piece is inside this arena's mapping.
        Piece { buffer: a.buffer.clone(), offset: at, data: unsafe { a.data.add(at as usize) }, arena: Some(i) }
    }

    /// A piece cut from arena `arena` (a [`Piece`]'s) is taken by
    /// submission `number`: the arena is used again once that one has
    /// finished. Nothing for a buffer of its own.
    pub(crate) fn taken(&mut self, arena: Option<usize>, number: u64) {
        if let Some(i) = arena {
            let a = &mut self.arenas[i];
            a.waiting = a.waiting.saturating_sub(1);
            if i == 2 && self.third.regrown && a.sent_in != number {
                self.third.used(crate::host::coarse_ms());
            }
            a.sent_in = a.sent_in.max(number);
        }
    }

    /// A soft target, not a cap on simultaneous in-flight transfers.
    pub(crate) fn default_keep_arenas() -> Retention {
        let compact = crate::host::compact_memory();
        let keep = keep_arenas(compact, crate::host::low_ram_host(), PRESSURE.load(Relaxed));
        Retention { keep, compact, grace: compact && keep == 2 && grace_enabled() }
    }

    /// Only remove an idle tail. This preserves all live piece indices.
    /// A stale current tail can be released in compact mode: the next cut
    /// selects another arena. Resources are dropped outside the caller's lock.
    pub(crate) fn trim_idle(&mut self, finished: u64, policy: Retention) -> Vec<ID3D12Resource> {
        let mut trimmed = Vec::new();
        while self.arenas.len() > policy.keep {
            let last_idx = self.arenas.len() - 1;
            let current = self.current == Some(last_idx);
            let a = &self.arenas[last_idx];
            if !can_trim(a.waiting, a.sent_in, finished, current, policy.compact) {
                break;
            }
            if last_idx == 2 && policy.compact {
                let now = crate::host::coarse_ms();
                if self.third.defer(now, policy) {
                    break;
                }
                self.third.trimmed(now);
            }
            if let Some(removed) = self.arenas.pop() {
                if current {
                    self.current = None;
                }
                if policy.compact {
                    TRIMMED.fetch_add(removed.capacity, Relaxed);
                }
                trimmed.push(removed.buffer);
            }
        }
        trimmed
    }
}

/// Upload memory a [`Staging::cut`] wants made: an arena, or a buffer of
/// its own of `len` bytes.
pub(crate) struct Want {
    len: u64,
    own: bool,
    name: &'static str,
    made: fn(bool, u64),
}

impl Want {
    /// Makes it on the host, with no lock of the user's held (the host's
    /// call may wait). `None` if the host made no upload buffer.
    pub(crate) fn make(self) -> Option<Made> {
        let host = host()?;
        let bytes = if self.own { self.len } else { arena_size(crate::host::compact_memory()) };
        let (buffer, data) = host.upload_buffer(crate::hostmem::Pool::Upload, bytes)?;
        if !self.own {
            if crate::host::compact_memory() {
                MADE.fetch_add(bytes, Relaxed);
            }
            let name = self.name;
            crate::host::name(&buffer, || name.into());
        }
        (self.made)(!self.own, bytes);
        Some(Made { buffer, data, own: self.own, len: bytes })
    }
}

/// Upload memory made for a [`Want`], for [`Staging::cut_with`].
pub(crate) struct Made {
    buffer: ID3D12Resource,
    data: *mut u8,
    own: bool,
    len: u64,
}

#[cfg(test)]
mod warp;

#[cfg(test)]
mod compact_tests {
    use super::*;

    #[test]
    fn pressure_has_a_dead_band_and_does_not_affect_normal_hosts() {
        assert_eq!(arena_size(false), 16 << 20);
        assert_eq!(arena_size(true), 8 << 20);
        assert!(arena_size(true) >= ARENA_PIECE_MOST.next_multiple_of(16));
        assert!(pressure(false, Some(570 << 20)));
        assert!(!pressure(false, Some(1536 << 20)));
        assert!(pressure(true, Some(2048 << 20)));
        assert!(pressure(true, None));
        assert!(!pressure(true, Some(2560 << 20)));
        assert_eq!(keep_arenas(true, true, true), 1);
        assert_eq!(keep_arenas(true, true, false), 2);
        assert_eq!(keep_arenas(false, true, true), 2);
        assert_eq!(keep_arenas(false, false, true), 4);
    }

    #[test]
    fn grace_only_follows_use_of_a_quickly_regrown_third_in_this_pool() {
        let normal = Retention { keep: 2, compact: true, grace: true };
        let mut a = Third::default();
        let mut b = Third::default();
        a.trimmed(100);
        b.added(200);
        b.used(201);
        assert!(!b.defer(300, normal));
        a.added(300);
        assert!(!a.defer(300, normal)); // unused spare
        a.used(400);
        assert!(!a.defer(500, Retention { grace: false, ..normal }));
        assert!(a.defer(501, normal));
        a.used(4500);
        assert!(!a.deferred);
        assert!(a.defer(9499, normal));
        assert!(!a.defer(9500, normal));
        a.trimmed(9500);
        a.added(14500);
        a.used(14501);
        assert!(!a.defer(14502, normal));
    }

    #[test]
    fn pressure_overrides_recent_reuse() {
        let mut a = Third::default();
        a.trimmed(10);
        a.added(20);
        a.used(30);
        assert!(!a.defer(40, Retention { keep: 1, compact: true, grace: true }));
        a.trimmed(40);
        assert!(!a.regrown && !a.deferred && a.used_ms.is_none());
    }

    #[test]
    fn stale_current_can_retire_only_after_every_piece_lands() {
        assert!(!reusable(1, 5, 200));
        assert!(!reusable(0, 201, 200));
        assert!(reusable(0, 200, 200));
        for current in [false, true] {
            assert!(!can_trim(1, 1, 200, current, true));
            assert!(!can_trim(0, 900, 200, current, true));
            assert!(!can_trim(0, 81, 200, current, true));
            assert!(can_trim(0, 80, 200, current, true));
            assert_eq!(can_trim(0, 80, 200, current, false), !current);
        }
    }
}
