//! Optional native-presentation comparison. The default stays at three buffers
//! with tearing allowed wherever DXGI supports it, including oversized output.
use windows::Win32::Graphics::Dxgi::{DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Buffers {
    Default,
    Auto,
    Fixed(u32),
}

impl Buffers {
    fn parse(raw: Option<&str>) -> Result<Self, &str> {
        match raw.map(str::trim) {
            None => Ok(Self::Default),
            Some(v) if v.eq_ignore_ascii_case("auto") => Ok(Self::Auto),
            Some(v) => match v.parse::<u32>() {
                Ok(n @ 2..=4) => Ok(Self::Fixed(n)),
                _ => Err(v),
            },
        }
    }

    fn count(self, fg: bool, vr: bool) -> u32 {
        match self {
            Self::Fixed(n) => n,
            Self::Auto if !fg && !vr => 2,
            _ => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoTearing {
    Default,
    Always,
    Oversized,
}

impl NoTearing {
    fn parse(raw: Option<&str>) -> Self {
        match raw.map(str::trim) {
            Some(v) if v.eq_ignore_ascii_case("auto") => Self::Oversized,
            Some(v) if v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true") => Self::Always,
            _ => Self::Default,
        }
    }

    fn allow(self, supported: bool, oversized: bool) -> bool {
        supported && self != Self::Always && !(self == Self::Oversized && oversized)
    }
}

fn exceeds(output: (u32, u32), desktop: (u32, u32)) -> bool {
    output.0 > desktop.0 || output.1 > desktop.1
}

/// Surface count and creation flags cannot be renegotiated by a live FG toggle.
/// In particular DXGI requires the original ALLOW_TEARING flag on ResizeBuffers.
pub(super) struct Policy {
    pub(super) buffers: u32,
    pub(super) oversized: bool,
    pub(super) created_with_tearing: bool,
    watch_fg: bool,
    watch_size: bool,
}

impl Policy {
    pub(super) fn for_window(output: (u32, u32), desktop: Option<(u32, u32)>, supported: bool) -> Self {
        let raw = kn_core::env_var("KN_SWAP_BUFFERS").ok();
        let mode = Buffers::parse(raw.as_deref()).unwrap_or_else(|v| {
            tracing::warn!("swap chain: KN_SWAP_BUFFERS={v} is not auto or 2 to 4; 3 are made");
            Buffers::Default
        });
        // Settings (including saved F10 values) are applied before the first
        // present. A generator can be requested before it has any frames to show.
        let fg = crate::dlssfg::asked_count() > 0 || crate::dlssfg::generated_each() > 0;
        let xess = crate::xefg::on();
        let fsr_proxy = crate::fsrfg::proxy_asked();
        let vr = crate::vr::enabled() || crate::vr::active();
        let buffers = mode.count(fg || xess || fsr_proxy, vr);
        let no_tearing = NoTearing::parse(kn_core::env_var("KN_NO_TEARING").ok().as_deref());
        let oversized = desktop.is_some_and(|size| exceeds(output, size));
        let created_with_tearing = no_tearing.allow(supported, oversized);
        tracing::info!(
            buffer_policy = ?mode, buffers, fg, xess, fsr_proxy, vr,
            no_tearing = ?no_tearing, supported, ?output, ?desktop, oversized, tearing = created_with_tearing,
            "swap chain: presentation policy at creation"
        );
        Self {
            buffers,
            oversized,
            created_with_tearing,
            watch_fg: mode == Buffers::Auto && buffers == 2,
            watch_size: no_tearing == NoTearing::Oversized && supported,
        }
    }

    pub(super) fn flags(&self) -> DXGI_SWAP_CHAIN_FLAG {
        if self.created_with_tearing { DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING } else { DXGI_SWAP_CHAIN_FLAG(0) }
    }

    /// Only the per-present flag can change. A chain created without tearing
    /// must never present with it, even after moving to a larger monitor.
    pub(super) fn refresh(&mut self, output: (u32, u32), desktop: Option<(u32, u32)>) {
        if self.watch_fg && crate::dlssfg::asked_count() > 0 {
            self.watch_fg = false;
            tracing::warn!(
                "swap chain: frame generation requested after KN_SWAP_BUFFERS=auto chose 2; keeping 2 for this run. Restart with frame generation on to select 3 buffers"
            );
        }
        if !self.watch_size {
            return;
        }
        let Some(desktop) = desktop else { return };
        let oversized = exceeds(output, desktop);
        if oversized == self.oversized {
            return;
        }
        self.oversized = oversized;
        super::OVERSIZED_SWAPCHAIN.store(oversized, std::sync::atomic::Ordering::Relaxed);
        let allow = NoTearing::Oversized.allow(self.created_with_tearing, oversized);
        super::TEARING.store(allow, std::sync::atomic::Ordering::Relaxed);
        if !oversized && !self.created_with_tearing {
            tracing::info!("swap chain: output now fits the desktop; restart to allow tearing with KN_NO_TEARING=auto");
        }
        tracing::info!(?output, ?desktop, oversized, tearing = allow, "swap chain: KN_NO_TEARING=auto size change");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_auto_keeps_headroom_for_fg_and_vr_without_changing_fixed_counts() {
        assert_eq!(Buffers::parse(None), Ok(Buffers::Default));
        assert_eq!(Buffers::parse(Some(" Auto ")), Ok(Buffers::Auto));
        for fg in [false, true] {
            for vr in [false, true] {
                assert_eq!(Buffers::Default.count(fg, vr), 3);
                assert_eq!(Buffers::Auto.count(fg, vr), if fg || vr { 3 } else { 2 });
                for n in 2..=4 {
                    let mode = Buffers::parse(Some(&n.to_string())).unwrap();
                    assert_eq!(mode, Buffers::Fixed(n));
                    assert_eq!(mode.count(fg, vr), n);
                }
            }
        }
        for bad in ["", "1", "5", "2x"] {
            assert!(Buffers::parse(Some(bad)).is_err());
        }
    }

    #[test]
    fn auto_tearing_respects_output_extent_dxgi_and_manual_overrides() {
        let desktop = (2560, 1440);
        assert!(!exceeds(desktop, desktop));
        assert!(!exceeds((1920, 1080), desktop));
        assert!(exceeds((2561, 1440), desktop));
        assert!(exceeds((2560, 1441), desktop));
        let auto = NoTearing::parse(Some(" AUTO "));
        assert!(auto.allow(true, false));
        assert!(!auto.allow(true, true));
        for oversized in [false, true] {
            assert!(!auto.allow(false, oversized));
            for raw in [None, Some("0"), Some("off"), Some("false"), Some("unknown")] {
                assert!(NoTearing::parse(raw).allow(true, oversized));
                assert!(!NoTearing::parse(raw).allow(false, oversized));
            }
            for raw in ["1", " ON ", "true"] {
                assert!(!NoTearing::parse(Some(raw)).allow(true, oversized));
            }
        }
    }
}
