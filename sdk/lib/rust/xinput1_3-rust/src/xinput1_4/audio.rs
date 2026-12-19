//! dll/win32/xinput1_4/audio.c: XInputGetAudioDeviceIds (xinput1_4 only, ordinal #10;
//! Wine leaves it a spec stub). Built only with the `xinput1_4` feature, which
//! xinput1_4-cargo turns on; xinput1_3.dll does not export it.
//!
//! The HID backend in xinput1_3/main.rs never sees a headset, so a connected pad
//! reports none, which is the documented answer for a pad without one: ERROR_SUCCESS
//! with both IDs empty. A user index past XUSER_MAX_COUNT is ERROR_BAD_ARGUMENTS and a
//! disconnected slot ERROR_DEVICE_NOT_CONNECTED, as XInputGetCapabilities reports them.
use crate::prelude::*;
use crate::xinput1_3::main::XInputGetCapabilities;

// C: `static void no_device(WCHAR *id, UINT *count)`
unsafe fn no_device(id: *mut WCHAR, count: *mut UINT) {
    if count.is_null() {
        return;
    }
    if !id.is_null() && *count != 0 {
        *id = 0;
    }
    *count = 0;
}

#[no_mangle]
pub unsafe extern "system" fn XInputGetAudioDeviceIds(
    index: DWORD,
    render_id: *mut WCHAR,
    render_count: *mut UINT,
    capture_id: *mut WCHAR,
    capture_count: *mut UINT,
) -> DWORD {
    let mut caps: XINPUT_CAPABILITIES = core::mem::zeroed();

    if index >= XUSER_MAX_COUNT as DWORD {
        return ERROR_BAD_ARGUMENTS as DWORD;
    }
    let ret = XInputGetCapabilities(index, 0, &mut caps);
    if ret != 0 {
        return ret;
    }

    no_device(render_id, render_count);
    no_device(capture_id, capture_count);
    ERROR_SUCCESS as DWORD
}
