//! Optional pre-present gate pacing and telemetry. Times are taken immediately
//! after release_held_at_present, before host presentation (not scan-out).

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Legacy,
    Adaptive,
}

impl Mode {
    fn parse(s: &str) -> Self {
        if s.trim().eq_ignore_ascii_case("adaptive") { Self::Adaptive } else { Self::Legacy }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Legacy => "legacy",
            Self::Adaptive => "adaptive",
        }
    }
}

pub(super) fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| Mode::parse(&kn_core::env_var("KN_PRESENT_WAIT_MODE").unwrap_or_default()))
}

pub(super) fn start() -> Option<Instant> {
    crate::perf_flags::pacing_trace().then(Instant::now)
}

#[derive(Default)]
pub(super) struct Outcome {
    pub pending: bool,
    pub probes: u32,
    pub forced: bool,
    pub wait_us: u64,
    pub(super) timer_waits: u32,
    pub(super) timer_fallbacks: u32,
}

const FAST_WINDOW: Duration = Duration::from_micros(250);
const FAST_STEP: Duration = Duration::from_micros(25);
const SLEEP_STEP: Duration = Duration::from_micros(250);

/// A short polling cadence at first, bounded backoff for long waits. The
/// 250 us initial yield window is unchanged; never spin for the whole budget.
fn adaptive_step(elapsed: Duration) -> Duration {
    if elapsed < Duration::from_millis(1) {
        Duration::from_micros(75)
    } else if elapsed < Duration::from_millis(4) {
        Duration::from_micros(125)
    } else {
        SLEEP_STEP
    }
}

pub(super) fn pause(mode: Mode, started: Instant, elapsed: Duration, budget: Duration, out: &mut Outcome) {
    let remaining = budget.saturating_sub(elapsed);
    if mode == Mode::Adaptive && out.probes == 0 {
        // A concurrent fence signal may already have drained the queue.
        return;
    }
    if elapsed < FAST_WINDOW {
        let step_start = Instant::now();
        let target = FAST_STEP.min(remaining);
        while step_start.elapsed() < target {
            std::thread::yield_now();
        }
    } else if mode == Mode::Legacy {
        std::thread::sleep(SLEEP_STEP.min(remaining));
    } else {
        // A private auto-reset timer per presenting thread: never share a
        // pending expiry between callers, or change global timer resolution.
        thread_local! {
            static TIMER: Option<Timer> = Timer::new();
        }
        let step = adaptive_step(elapsed);
        let waited = TIMER.try_with(|timer| {
            // Account for first-use timer creation inside the original deadline.
            let left = budget.saturating_sub(started.elapsed());
            timer.as_ref().is_some_and(|t| t.wait(step.min(left), left))
        }).unwrap_or(false);
        if waited {
            out.timer_waits += 1;
        } else {
            // Older Windows, a restricted handle, or a failed API call: use
            // the old sleep cadence. Never mistake a timer failure for readiness.
            out.timer_fallbacks += 1;
            let left = budget.saturating_sub(started.elapsed());
            if !left.is_zero() {
                std::thread::sleep(SLEEP_STEP.min(left));
            }
        }
    }
}

struct Timer(windows_sys::Win32::Foundation::HANDLE);

impl Timer {
    fn new() -> Option<Self> {
        use windows_sys::Win32::System::Threading::{
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, SYNCHRONIZATION_SYNCHRONIZE,
            TIMER_MODIFY_STATE,
        };
        // SAFETY: unnamed, private timer; null attributes use the default security descriptor.
        let handle = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                SYNCHRONIZATION_SYNCHRONIZE | TIMER_MODIFY_STATE,
            )
        };
        if handle.is_null() { None } else { Some(Self(handle)) }
    }

    fn wait(&self, step: Duration, remaining: Duration) -> bool {
        use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
        use windows_sys::Win32::System::Threading::{SetWaitableTimer, WaitForSingleObject};
        if step.is_zero() {
            return false;
        }
        // Relative one-shot due time (negative 100 ns ticks). The timeout also
        // bounds a broken timer; WAIT_TIMEOUT goes back to the normal gate probe.
        let due = -(step.as_nanos().div_ceil(100) as i64);
        let timeout_ms = remaining.as_nanos().div_ceil(1_000_000).clamp(1, 2) as u32;
        // SAFETY: a live handle owned by this thread; due lives through the call,
        // no callback, completion context or periodic signalling.
        unsafe {
            SetWaitableTimer(self.0, &due, 0, None, std::ptr::null(), 0) != 0
                && matches!(WaitForSingleObject(self.0, timeout_ms), WAIT_OBJECT_0 | WAIT_TIMEOUT)
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        // SAFETY: this thread exclusively owns the timer and is done waiting.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[derive(Default)]
struct Batch {
    first_frame: u64,
    last_frame: u64,
    gates: Vec<u64>,
    waits: Vec<u64>,
    pending_frames: u64,
    probes: u64,
    forced_frames: u64,
    timer_waits: u64,
    timer_fallbacks: u64,
    pairs: u64,
    jitter4_pairs: u64,
    jitter4_poll_pairs: u64,
    jitter4_gate4_pairs: u64,
}

struct Previous {
    frame: u64,
    at: Instant,
    interval: Option<Duration>,
    gate_us: u64,
    polled: bool,
}

struct Window {
    start: Instant,
    prev: Option<Previous>,
    batch: Batch,
}

impl Window {
    fn new(start: Instant) -> Self {
        Self { start, prev: None, batch: Batch::default() }
    }

    fn add(&mut self, frame: u64, at: Instant, gate_us: u64, out: Outcome) -> Option<Batch> {
        let b = &mut self.batch;
        if b.gates.is_empty() {
            b.first_frame = frame;
        }
        b.last_frame = frame;
        b.gates.push(gate_us);
        b.pending_frames += u64::from(out.pending);
        b.probes += u64::from(out.probes);
        b.forced_frames += u64::from(out.forced);
        b.timer_waits += u64::from(out.timer_waits);
        b.timer_fallbacks += u64::from(out.timer_fallbacks);
        let polled = out.probes != 0;
        if polled {
            b.waits.push(out.wait_us);
        }
        let mut interval = None;
        if let Some(prev) = &self.prev
            && prev.frame.checked_add(1) == Some(frame)
            && let Some(dt) = at.checked_duration_since(prev.at)
        {
            interval = Some(dt);
            if let Some(prior) = prev.interval {
                b.pairs += 1;
                if dt.abs_diff(prior) >= Duration::from_millis(4) {
                    b.jitter4_pairs += 1;
                    b.jitter4_poll_pairs += u64::from(polled || prev.polled);
                    b.jitter4_gate4_pairs += u64::from(gate_us.abs_diff(prev.gate_us) >= 4_000);
                }
            }
        }
        // Keep the last two timestamps across windows. Do not join missing or
        // out-of-order presents, and do not count the very first interval as a pair.
        self.prev = Some(Previous { frame, at, interval, gate_us, polled });
        if at.saturating_duration_since(self.start) >= Duration::from_secs(5) {
            self.start = at;
            Some(std::mem::take(b))
        } else {
            None
        }
    }
}

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    let n = sorted.len().saturating_sub(1);
    sorted.get((n * pct + 50) / 100).copied().unwrap_or(0)
}

pub(super) fn record(start: Instant, frame: u64, out: Outcome) {
    static WINDOW: Mutex<Option<Window>> = Mutex::new(None);
    let at = Instant::now();
    let gate_us = at.duration_since(start).as_micros() as u64;
    let ready = super::lock(&WINDOW)
        .get_or_insert_with(|| Window::new(start))
        .add(frame, at, gate_us, out);
    // Sort and log outside the trace lock and all queue locks.
    let Some(mut b) = ready else { return };
    crate::draw::sweep_trace::report();
    b.gates.sort_unstable();
    b.waits.sort_unstable();
    tracing::info!(
        mode = %mode().label(),
        first_frame = b.first_frame,
        last_frame = b.last_frame,
        frames = b.gates.len(),
        pending_frames = b.pending_frames,
        poll_frames = b.waits.len(),
        probes = b.probes,
        forced_frames = b.forced_frames,
        timer_waits = b.timer_waits,
        timer_fallbacks = b.timer_fallbacks,
        gate_p50_us = percentile(&b.gates, 50),
        gate_p95_us = percentile(&b.gates, 95),
        gate_max_us = percentile(&b.gates, 100),
        wait_p95_us = percentile(&b.waits, 95),
        pairs = b.pairs,
        jitter4_pairs = b.jitter4_pairs,
        jitter4_poll_pairs = b.jitter4_poll_pairs,
        jitter4_gate4_pairs = b.jitter4_gate4_pairs,
        "present gate pacing"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_adaptive_only_and_bounded_backoff() {
        for v in ["", "unknown", "legacy", "1"] {
            assert_eq!(Mode::parse(v), Mode::Legacy);
        }
        assert_eq!(Mode::parse(" Adaptive "), Mode::Adaptive);
        assert_eq!(adaptive_step(Duration::from_micros(250)).as_micros(), 75);
        assert_eq!(adaptive_step(Duration::from_millis(1)).as_micros(), 125);
        assert_eq!(adaptive_step(Duration::from_millis(4)), SLEEP_STEP);
    }

    #[test]
    fn high_resolution_timer_wakes_or_returns_to_legacy_sleep() {
        let start = Instant::now();
        let mut out = Outcome { probes: 1, ..Outcome::default() };
        pause(Mode::Adaptive, start, FAST_WINDOW, Duration::from_millis(100), &mut out);
        assert_eq!(out.timer_waits + out.timer_fallbacks, 1);
        assert!(start.elapsed() >= Duration::from_micros(50));
        eprintln!("adaptive timer: waits={} fallback={}", out.timer_waits, out.timer_fallbacks);
    }

    #[test]
    fn trace_pairs_survive_window_rollovers_but_not_missing_frames() {
        let base = Instant::now();
        let mut window = Window::new(base);
        let mut push = |frame, ms, gate_us, probes| {
            window.add(frame, base + Duration::from_millis(ms), gate_us, Outcome {
                pending: probes > 0,
                probes,
                forced: false,
                wait_us: gate_us,
                ..Outcome::default()
            })
        };
        assert!(push(1, 4_940, 0, 0).is_none());
        assert!(push(2, 4_970, 0, 0).is_none());
        let b = push(3, 5_004, 4_000, 2).unwrap();
        assert_eq!((b.pairs, b.jitter4_pairs, b.jitter4_poll_pairs, b.jitter4_gate4_pairs), (1, 1, 1, 1));
        assert_eq!((b.pending_frames, b.probes, b.waits.len()), (1, 2, 1));
        assert_eq!(percentile(&b.gates, 95), 4_000);
        assert_eq!(percentile(&[], 95), 0);
        assert!(push(4, 5_034, 0, 0).is_none());
        assert!(push(7, 5_050, 0, 0).is_none());
        let b = push(8, 10_010, 0, 0).unwrap();
        assert_eq!((b.pairs, b.jitter4_pairs, b.jitter4_poll_pairs, b.jitter4_gate4_pairs), (1, 1, 1, 1));
        assert!(b.waits.is_empty());
    }

    /// Manual measurement on the same monotonic clock as the gate. A known
    /// due time models an in-flight writer, without adding scheduler noise
    /// from another thread or touching the game's queues.
    #[test]
    #[ignore = "wall-clock experiment, run explicitly with --nocapture"]
    fn measure_gate_wake_delay() {
        let budget = Duration::from_millis(100);
        let mut overshoot = [Vec::new(), Vec::new()];
        let mut probes = [0u64; 2];
        let mut timers = [0u64; 2];
        let mut fallback = [0u64; 2];
        for step in 0..208 {
            let target_us = 300 + (step * 977 % 3_700);
            for offset in 0..2 {
                let i = (step + offset) % 2;
                let mode = [Mode::Legacy, Mode::Adaptive][i];
                let ready = Duration::from_micros(target_us as u64);
                let start = Instant::now();
                let mut result = Outcome::default();
                loop {
                    let elapsed = start.elapsed();
                    if elapsed >= ready {
                        if step >= 8 {
                            overshoot[i].push((elapsed - ready).as_micros() as u64);
                            probes[i] += u64::from(result.probes);
                            timers[i] += u64::from(result.timer_waits);
                            fallback[i] += u64::from(result.timer_fallbacks);
                        }
                        break;
                    }
                    pause(mode, start, elapsed, budget, &mut result);
                    result.probes += 1;
                }
            }
        }
        for (i, data) in overshoot.iter_mut().enumerate() {
            data.sort_unstable();
            eprintln!(
                "gate microbench mode={} n={} overshoot_p50_us={} overshoot_p95_us={} overshoot_max_us={} probes={} timers={} fallback={}",
                [Mode::Legacy, Mode::Adaptive][i].label(), data.len(), percentile(data, 50),
                percentile(data, 95), percentile(data, 100), probes[i], timers[i], fallback[i]
            );
        }
    }
}
