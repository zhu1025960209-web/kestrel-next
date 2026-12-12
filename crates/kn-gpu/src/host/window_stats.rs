//! The overlay samples once a second, while the submit and GPU ledgers
//! cover the whole report. Combine per-frame costs by frame count, not by
//! sample count; one slow second must not weigh as much as two fast ones.
use std::time::Duration;

#[derive(Default)]
pub(super) struct Window {
    pub(super) elapsed: Duration,
    pub(super) frames: u64,
    // Draws, recording, preparation, fence wait and presentation.
    totals: [f64; 5],
}

impl Window {
    pub(super) fn add(&mut self, elapsed: Duration, frames: u32, per_frame: [f64; 5]) {
        self.elapsed += elapsed;
        self.frames += u64::from(frames);
        for (total, sample) in self.totals.iter_mut().zip(per_frame) {
            *total += sample * f64::from(frames);
        }
    }

    fn averages(&self) -> [f64; 5] {
        self.totals.map(|n| n / self.frames.max(1) as f64)
    }

    pub(super) fn busy(&self, idle_ms_per_frame: f64) -> f64 {
        let elapsed_ms = self.elapsed.as_secs_f64() * 1000.0;
        if self.frames == 0 || elapsed_ms == 0.0 {
            return 0.0;
        }
        (100.0 * (1.0 - idle_ms_per_frame * self.frames as f64 / elapsed_ms)).clamp(0.0, 100.0)
    }

    pub(super) fn report(&self) {
        if !crate::perf_flags::pacing_trace() && !crate::cardzones::times() {
            return;
        }
        let seconds = self.elapsed.as_secs_f64();
        let fps = self.frames as f64 / seconds;
        let [draws, recording, prep, wait, present] = self.averages();
        tracing::info!(
            frames = self.frames,
            elapsed_us = self.elapsed.as_micros() as u64,
            game_fps = format_args!("{fps:.3}"),
            draws_per_frame = format_args!("{draws:.2}"),
            recording_ms = format_args!("{recording:.3}"),
            submit_prep_ms = format_args!("{prep:.3}"),
            submit_fence_wait_ms = format_args!("{wait:.3}"),
            present_ms = format_args!("{present:.3}"),
            process_private_mib = super::private_resident() >> 20,
            "submission window"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unequal_samples_cover_all_frames_and_clear_at_boundary() {
        let mut w = Window::default();
        w.add(Duration::from_secs(4), 100, [3000., 20., 3., 10., 1.]);
        w.add(Duration::from_secs(1), 10, [4100., 31., 14., 21., 12.]);
        let line = std::mem::take(&mut w);
        assert_eq!(line.frames, 110);
        assert_eq!(line.averages(), [3100., 21., 4., 11., 2.]);
        assert_eq!(line.elapsed, Duration::from_secs(5));
        // At 10 ms idle/frame the full window is 78% busy; the last
        // second alone would incorrectly make it 90%.
        assert!((line.busy(10.) - 78.).abs() < 1e-9);
        assert_eq!(line.busy(51.), 0.);
        assert_eq!(w.frames, 0);
        assert_eq!(w.elapsed, Duration::ZERO);
        assert_eq!(w.busy(10.), 0.);
        assert_eq!(w.averages(), [0.; 5]);
    }
}
