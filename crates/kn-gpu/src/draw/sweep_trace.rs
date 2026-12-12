//! Time the elected heap refresh separately from waiting for an earlier
//! frame to finish. Only sampled with KN_PACING_TRACE=1. No locks or I/O
//! while holding the descriptor-sweep critical section.
use std::sync::Mutex;

#[derive(Default)]
struct Samples {
    claim_us: Vec<u64>,
    sweep_us: Vec<u64>,
}

static SAMPLES: Mutex<Samples> = Mutex::new(Samples { claim_us: Vec::new(), sweep_us: Vec::new() });

pub(super) fn note(claim_us: u64, sweep_us: u64) {
    let mut window = SAMPLES.lock().unwrap_or_else(|e| e.into_inner());
    if window.sweep_us.len() < 8192 {
        window.claim_us.push(claim_us);
        window.sweep_us.push(sweep_us);
    }
}

fn tail(values: &mut [u64]) -> (u64, u64) {
    if values.is_empty() {
        return (0, 0);
    }
    values.sort_unstable();
    (values[(values.len() * 95).div_ceil(100) - 1], values[values.len() - 1])
}

pub(crate) fn report() {
    let mut s = std::mem::take(&mut *SAMPLES.lock().unwrap_or_else(|e| e.into_inner()));
    let (claim_p95_us, claim_max_us) = tail(&mut s.claim_us);
    let (sweep_p95_us, sweep_max_us) = tail(&mut s.sweep_us);
    tracing::info!(
        passes = s.sweep_us.len(), claim_p95_us, claim_max_us, sweep_p95_us, sweep_max_us,
        "descriptor sweep pacing"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_tail_is_nearest_rank_and_keeps_the_maximum_separate() {
        assert_eq!(tail(&mut []), (0, 0));
        assert_eq!(tail(&mut [9]), (9, 9));
        let mut data = (1..=20).rev().collect::<Vec<_>>();
        assert_eq!(tail(&mut data), (19, 20));
    }
}
