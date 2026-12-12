//! CPU-side timing only: compare pacer deadlines with Present calls.
//! Neither the return of Present nor these deadlines are scan-out times.
use super::{Duration, Instant, Shown};

#[derive(Default)]
pub(super) struct Trace {
    previous: Option<(Instant, Instant)>,
    start_us: [Vec<u32>; 2],
    interval_error_us: Vec<u32>,
}

fn micros(d: Duration) -> u32 {
    d.as_micros().min(u128::from(u32::MAX)) as u32
}

fn p95(values: &mut [u32]) -> Option<u32> {
    let last = values.len().checked_sub(1)?;
    Some(*values.select_nth_unstable((last * 95 + 50) / 100).1)
}

impl Trace {
    pub(super) fn note(&mut self, scheduled: Option<(Instant, Shown)>, start: Instant, returned: Instant) {
        let Some((due, kind)) = scheduled else {
            // Proxy presentation has no deadline set by our pacer.
            self.previous = None;
            return;
        };
        let i = usize::from(kind == Shown::Kept);
        self.start_us[i].push(micros(start.saturating_duration_since(due)));
        if let Some((old_due, old_return)) = self.previous.replace((due, returned))
            && let Some(planned) = due.checked_duration_since(old_due)
            && let Some(actual) = returned.checked_duration_since(old_return)
            && planned < Duration::from_millis(250)
            && actual < Duration::from_millis(250)
        {
            self.interval_error_us.push(micros(actual.abs_diff(planned)));
        }
    }

    pub(super) fn continuation(&self) -> Self {
        Self { previous: self.previous, ..Self::default() }
    }

    pub(super) fn report(mut self) {
        let [generated, kept] = &mut self.start_us;
        if generated.is_empty() && kept.is_empty() {
            return;
        }
        tracing::info!(
            generated_n = generated.len(),
            kept_n = kept.len(),
            pairs = self.interval_error_us.len(),
            generated_due_to_present_p95_us = p95(generated),
            kept_due_to_present_p95_us = p95(kept),
            interval_abs_error_p95_us = p95(&mut self.interval_error_us),
            "frame generation: pacer deadlines"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_offset_is_not_jitter_and_pairs_cross_reports() {
        let base = Instant::now();
        let t = |ms| base + Duration::from_millis(ms);
        let mut v = Trace::default();
        v.note(Some((t(0), Shown::Generated(0))), t(2), t(3));
        v.note(Some((t(24), Shown::Kept)), t(25), t(27));
        assert_eq!(v.start_us, [vec![2000], vec![1000]]);
        assert_eq!(v.interval_error_us, [0]);
        let next = v.continuation();
        v.report();
        v = next;
        v.note(Some((t(48), Shown::Generated(0))), t(51), t(55));
        assert_eq!(v.interval_error_us, [4000]);
        assert_eq!(v.start_us[0], [3000]);
        assert!(v.start_us[1].is_empty());
    }

    #[test]
    fn proxies_pauses_and_reversed_targets_do_not_form_pairs() {
        let base = Instant::now();
        let t = |ms| base + Duration::from_millis(ms);
        let mut v = Trace::default();
        v.note(Some((t(0), Shown::Kept)), t(0), t(0));
        v.note(None, t(20), t(21));
        v.note(Some((t(40), Shown::Kept)), t(41), t(43));
        v.note(Some((t(30), Shown::Generated(0))), t(50), t(51));
        v.note(Some((t(401), Shown::Kept)), t(402), t(403));
        assert!(v.interval_error_us.is_empty());
        assert_eq!(p95(&mut []), None);
        assert_eq!(p95(&mut (1..=100).rev().collect::<Vec<_>>()), Some(95));
    }
}
