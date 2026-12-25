//! Minimal zero-dependency JNI bridge matching `android/ObsCore.kt`.
//!
//! Covers the primitive JNI exports (`recommendBitrateKbps`, `switcherNew`,
//! `switcherUpdate`, `switcherFree`) without requiring the external `jni` crate.

use std::ffi::c_void;

use crate::config::StreamConfig;
use crate::switcher::{BitrateState, BitrateSwitcher, SwitcherConfig};

#[no_mangle]
pub extern "system" fn Java_com_cobayu_obscore_ObsCore_recommendBitrateKbps(
    _env: *mut c_void,
    _class: *mut c_void,
    width: i32,
    height: i32,
    fps: i32,
    bpp_milli: i32,
) -> i32 {
    if width <= 0 || height <= 0 || fps <= 0 {
        return 0;
    }
    StreamConfig::recommend_bitrate_kbps(
        width as u32,
        height as u32,
        fps as u32,
        bpp_milli.max(0) as u32,
    ) as i32
}

#[no_mangle]
pub extern "system" fn Java_com_cobayu_obscore_ObsCore_switcherNew(
    _env: *mut c_void,
    _class: *mut c_void,
    low_kbps: i32,
    disconnect_kbps: i32,
    hysteresis_samples: i32,
) -> i64 {
    let sw = BitrateSwitcher::new(SwitcherConfig {
        low_kbps: low_kbps.max(0) as u32,
        disconnect_kbps: disconnect_kbps.max(0) as u32,
        hysteresis_samples: hysteresis_samples.max(1) as u32,
    });
    Box::into_raw(Box::new(sw)) as i64
}

/// Returns `0` = Normal, `1` = Low, `2` = Disconnect.
///
/// # Safety
/// `handle` must be 0 or a value returned by `Java_com_cobayu_obscore_ObsCore_switcherNew`.
#[no_mangle]
pub unsafe extern "system" fn Java_com_cobayu_obscore_ObsCore_switcherUpdate(
    _env: *mut c_void,
    _class: *mut c_void,
    handle: i64,
    bitrate_kbps: i32,
) -> i32 {
    if handle == 0 {
        return 0;
    }
    let sw = &mut *(handle as *mut BitrateSwitcher);
    match sw.update(bitrate_kbps.max(0) as u32) {
        BitrateState::Normal => 0,
        BitrateState::Low => 1,
        BitrateState::Disconnect => 2,
    }
}

/// # Safety
/// `handle` must be 0 or a value returned by `Java_com_cobayu_obscore_ObsCore_switcherNew`.
#[no_mangle]
pub unsafe extern "system" fn Java_com_cobayu_obscore_ObsCore_switcherFree(
    _env: *mut c_void,
    _class: *mut c_void,
    handle: i64,
) {
    if handle != 0 {
        drop(Box::from_raw(handle as *mut BitrateSwitcher));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;

    #[test]
    fn test_jni_primitives() {
        let kbps = Java_com_cobayu_obscore_ObsCore_recommendBitrateKbps(
            null_mut(),
            null_mut(),
            1920,
            1080,
            60,
            100,
        );
        assert_eq!(kbps, 12441);

        unsafe {
            let h =
                Java_com_cobayu_obscore_ObsCore_switcherNew(null_mut(), null_mut(), 1500, 300, 2);
            assert_eq!(
                Java_com_cobayu_obscore_ObsCore_switcherUpdate(null_mut(), null_mut(), h, 1000),
                0
            );
            assert_eq!(
                Java_com_cobayu_obscore_ObsCore_switcherUpdate(null_mut(), null_mut(), h, 1000),
                1
            );
            Java_com_cobayu_obscore_ObsCore_switcherFree(null_mut(), null_mut(), h);
        }
    }
}
