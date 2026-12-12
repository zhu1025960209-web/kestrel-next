//! Only cache empty vectors: COM references must die on the submitting
//! thread at the original boundary, never on the next submit or at TLS exit.
use super::{ID3D12CommandList, Reuse};
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

type Commands = Vec<Option<ID3D12CommandList>>;
thread_local! {
    static EMPTY: Cell<Commands> = const { Cell::new(Vec::new()) };
}

pub(super) struct Lists(pub(super) Commands);

impl Lists {
    pub(super) fn take(count: usize) -> Self {
        let mut commands = EMPTY.try_with(Cell::take).unwrap_or_default();
        commands.reserve(count.saturating_mul(2));
        Self(commands)
    }
}

impl Drop for Lists {
    fn drop(&mut self) {
        self.0.reuse();
        let _ = EMPTY.try_with(|slot| slot.set(std::mem::take(&mut self.0)));
    }
}

// Only the host's main graphics/compute submit path; copy DMA, pre-sends
// and the frame generator have independent queues and must not be mixed in.
static CALLS: AtomicU64 = AtomicU64::new(0);
static LISTS: AtomicU64 = AtomicU64::new(0);

#[inline]
pub(super) fn sent(lists: usize) {
    if crate::perf_flags::pacing_trace() {
        CALLS.fetch_add(1, Relaxed);
        LISTS.fetch_add(lists as u64, Relaxed);
    }
}

pub(super) fn report(frames: f64) {
    if crate::perf_flags::pacing_trace() {
        let calls = CALLS.swap(0, Relaxed);
        let lists = LISTS.swap(0, Relaxed);
        tracing::info!(
            frames = frames as u64,
            execute_calls = calls,
            command_lists = lists,
            lists_per_frame = format_args!("{:.2}", lists as f64 / frames.max(1.0)),
            calls_per_frame = format_args!("{:.2}", calls as f64 / frames.max(1.0)),
            "main graphics/compute submissions"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{join_copy_ranges, join_ranges};

    #[test]
    fn scratch_is_empty_bounded_and_reentrant() {
        let mut first = Lists::take(8);
        first.0.push(None);
        let cap = first.0.capacity();
        let nested = Lists::take(3);
        assert!(nested.0.is_empty());
        drop(nested);
        assert_eq!(first.0.len(), 1);
        drop(first);
        let reused = Lists::take(1);
        assert_eq!(reused.0.capacity(), cap);
        assert!(reused.0.is_empty());
        drop(reused);
        drop(Lists::take(super::super::KEEP_BYTES));
        assert_eq!(Lists::take(0).0.capacity(), 0);
    }

    #[test]
    fn in_place_joins_preserve_exact_bytes_and_copy_ownership() {
        let mut plain = Vec::new();
        let mut by_copy = Vec::new();
        let mut expected = [[false; 128]; 4];
        for round in 0..64_usize {
            let mut input = Vec::new();
            for k in 0..(round % 13) {
                let owner = (round + k * 3) % 4;
                let lo = (k * 39 + round * 13) % 116;
                let hi = (lo + (round * 7 + k) % 13).saturating_sub(3);
                input.push((owner, lo, hi));
                if lo < hi {
                    expected[owner][lo..hi].fill(true);
                }
            }
            join_ranges(&mut plain, input.iter().map(|&(_, a, b)| (a, b)));
            join_copy_ranges(&mut by_copy, input);
            assert!(plain.windows(2).all(|w| w[0].1 < w[1].0));
            assert!(by_copy.windows(2).all(|w| w[0].0 < w[1].0 || (w[0].0 == w[1].0 && w[0].2 < w[1].1)));
            for i in 0..128 {
                assert_eq!(plain.iter().any(|&(a, b)| a <= i && i < b), expected.iter().any(|r| r[i]));
                for (o, row) in expected.iter().enumerate() {
                    assert_eq!(by_copy.iter().any(|&(id, a, b)| id == o && a <= i && i < b), row[i]);
                }
            }
        }
    }
}
