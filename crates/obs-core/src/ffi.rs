//! C ABI bindings for using `obs-core` from C, C++, or Android JNI/Kotlin.

use std::ffi::CStr;
use std::os::raw::c_char;

use crate::config::StreamConfig;
use crate::stats::FrameStats;
use crate::switcher::{BitrateState, BitrateSwitcher, SwitcherConfig};

/// Returns recommended video bitrate in kbps (clamped 500..=50_000, or 0 for zero input).
#[no_mangle]
pub extern "C" fn obs_core_recommend_bitrate_kbps(
    width: u32,
    height: u32,
    fps: u32,
    bpp_milli: u32,
) -> u32 {
    StreamConfig::recommend_bitrate_kbps(width, height, fps, bpp_milli)
}

/// Validates a null-terminated stream URL. Returns 1 if valid, 0 otherwise.
///
/// # Safety
/// `url_ptr` must be null or point to a valid null-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn obs_core_is_valid_stream_url(url_ptr: *const c_char) -> i32 {
    if url_ptr.is_null() {
        return 0;
    }
    let Ok(url) = CStr::from_ptr(url_ptr).to_str() else {
        return 0;
    };
    StreamConfig::validate_url(url).is_ok() as i32
}

/// Creates a new `FrameStats` handle. Free with `obs_core_frame_stats_free`.
#[no_mangle]
pub extern "C" fn obs_core_frame_stats_new() -> *mut FrameStats {
    Box::into_raw(Box::new(FrameStats::new()))
}

/// Frees a `FrameStats` handle.
///
/// # Safety
/// `stats` must be null or a pointer returned by `obs_core_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_core_frame_stats_free(stats: *mut FrameStats) {
    if !stats.is_null() {
        drop(Box::from_raw(stats));
    }
}

/// Records a frame. `dropped != 0` marks it dropped.
///
/// # Safety
/// `stats` must be null or a pointer returned by `obs_core_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_core_frame_stats_record(stats: *mut FrameStats, dropped: i32) {
    if let Some(s) = stats.as_mut() {
        s.record(dropped != 0);
    }
}

/// Returns the drop rate in permille (0..=1000).
///
/// # Safety
/// `stats` must be null or a pointer returned by `obs_core_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_core_frame_stats_drop_rate_permille(
    stats: *const FrameStats,
) -> u32 {
    stats.as_ref().map(|s| s.drop_rate_permille()).unwrap_or(0)
}

/// Creates a new `BitrateSwitcher` handle. Free with `obs_core_switcher_free`.
#[no_mangle]
pub extern "C" fn obs_core_switcher_new(
    low_kbps: u32,
    disconnect_kbps: u32,
    hysteresis_samples: u32,
) -> *mut BitrateSwitcher {
    Box::into_raw(Box::new(BitrateSwitcher::new(SwitcherConfig {
        low_kbps,
        disconnect_kbps,
        hysteresis_samples,
    })))
}

/// Frees a `BitrateSwitcher` handle.
///
/// # Safety
/// `sw` must be null or a pointer returned by `obs_core_switcher_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_core_switcher_free(sw: *mut BitrateSwitcher) {
    if !sw.is_null() {
        drop(Box::from_raw(sw));
    }
}

/// Updates the switcher with a new bitrate sample.
/// Returns `0` = Normal, `1` = Low, `2` = Disconnect.
///
/// # Safety
/// `sw` must be null or a pointer returned by `obs_core_switcher_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_core_switcher_update(
    sw: *mut BitrateSwitcher,
    bitrate_kbps: u32,
) -> i32 {
    let Some(s) = sw.as_mut() else {
        return 0;
    };
    match s.update(bitrate_kbps) {
        BitrateState::Normal => 0,
        BitrateState::Low => 1,
        BitrateState::Disconnect => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_ffi_roundtrip() {
        assert_eq!(obs_core_recommend_bitrate_kbps(1920, 1080, 60, 100), 12441);
        let url = CString::new("srt://ingest.example.com:9000").unwrap();
        assert_eq!(unsafe { obs_core_is_valid_stream_url(url.as_ptr()) }, 1);
        assert_eq!(unsafe { obs_core_is_valid_stream_url(std::ptr::null()) }, 0);

        unsafe {
            let stats = obs_core_frame_stats_new();
            obs_core_frame_stats_record(stats, 0);
            obs_core_frame_stats_record(stats, 1);
            assert_eq!(obs_core_frame_stats_drop_rate_permille(stats), 500);
            obs_core_frame_stats_free(stats);

            let sw = obs_core_switcher_new(1500, 300, 2);
            assert_eq!(obs_core_switcher_update(sw, 1000), 0);
            assert_eq!(obs_core_switcher_update(sw, 1000), 1);
            obs_core_switcher_free(sw);
        }
    }
}
