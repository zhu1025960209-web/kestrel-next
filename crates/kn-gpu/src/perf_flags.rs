//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding.

use std::sync::OnceLock;

/// Telemetry is opt-in, independently of the performance options below.
#[inline]
pub(crate) fn pacing_trace() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| kn_core::env_var("KN_PACING_TRACE").is_ok_and(|v| v.trim() == "1"))
}

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = kn_core::env_os(var)
            .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"));
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "KN_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "KN_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_send_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "KN_OPT_SEND_BATCH",
        "early copy-queue DMA kickoff & graphics pre-send command-list batching",
    )
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "KN_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "KN_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "KN_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

/// Whether to install the title's native fence wait detour on supported builds.
pub fn opt_fence_wait() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "KN_OPT_FENCE_WAIT", "title fence wait")
}

/// `KN_OPT_RECORD_PRIORITY` (defaults to ON, `1`):
/// - `1` (unset, `1`, `on`, `true`, `yes`) raises the title's recording
///   threads to `THREAD_PRIORITY_HIGHEST` (`crate::list`'s `recording_priority`);
/// - `2` (`ab`) switches that at every frame-rate line, for an A/B
///   measurement in one run;
/// - `0` (`0`, `off`, `false`, `no`) leaves them as the title made them.
pub(crate) fn opt_record_priority() -> u8 {
    *RECORD_PRIORITY.get_or_init(|| {
        let mode = record_priority_mode(kn_core::env_var("KN_OPT_RECORD_PRIORITY").ok().as_deref());
        tracing::info!(
            mode,
            "perf: title recording threads at HIGHEST priority (KN_OPT_RECORD_PRIORITY)"
        );
        mode
    })
}

/// [`opt_record_priority`]'s mode, read once.
static RECORD_PRIORITY: OnceLock<u8> = OnceLock::new();

/// [`opt_record_priority`]'s mode if it has been read (at the first reset of
/// a title list), else 0, without reading it: a report line asks this and
/// says nothing of the setting before the title has recorded anything.
pub(crate) fn record_priority_if_read() -> u8 {
    RECORD_PRIORITY.get().copied().unwrap_or(0)
}

/// The mode a value of `KN_OPT_RECORD_PRIORITY` asks for: see
/// [`opt_record_priority`].
fn record_priority_mode(value: Option<&str>) -> u8 {
    match value.map(str::trim) {
        Some(v)
            if v == "0"
                || v.eq_ignore_ascii_case("off")
                || v.eq_ignore_ascii_case("false")
                || v.eq_ignore_ascii_case("no") =>
        {
            0
        }
        Some(v) if v.eq_ignore_ascii_case("ab") => 2,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::record_priority_mode;

    #[test]
    fn record_priority_defaults_to_on_and_supports_opt_out_and_ab() {
        for (v, mode) in [
            (None, 1),
            (Some(""), 1),
            (Some("1"), 1),
            (Some(" on "), 1),
            (Some("ON"), 1),
            (Some("true"), 1),
            (Some("yes"), 1),
            (Some("0"), 0),
            (Some(" 0 "), 0),
            (Some("off"), 0),
            (Some("OFF"), 0),
            (Some("false"), 0),
            (Some("no"), 0),
            (Some("ab"), 2),
            (Some("AB\r\n"), 2),
        ] {
            assert_eq!(record_priority_mode(v), mode, "{v:?}");
        }
    }
}
