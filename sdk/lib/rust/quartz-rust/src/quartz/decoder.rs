use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn mpeg_audio_codec_create(mut outer: *mut IUnknown, mut out: *mut *mut IUnknown) -> HRESULT {
    static CLSID_wg_mpeg_audio_decoder: GUID = GUID {
        Data1: 0xc9f285f8,
        Data2: 0x4380,
        Data3: 0x4121,
        Data4: [
            0x97,
            0x1f,
            0x49,
            0xa9,
            0x53,
            0x16,
            0xc2,
            0x7b,
        ],
    };
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_wg_mpeg_audio_decoder),
        outer as LPUNKNOWN,
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        out as *mut LPVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn mpeg_video_codec_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    static mut CLSID_wg_mpeg_video_decoder: GUID = GUID {
        Data1: 0x5ed2e5f6,
        Data2: 0xbf3e,
        Data3: 0x4180,
        Data4: [
            0x83,
            0xa4,
            0x48,
            0x47,
            0xcc,
            0x5b,
            0x4e,
            0xa3,
        ],
    };
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_wg_mpeg_video_decoder),
        outer as LPUNKNOWN,
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        out as *mut LPVOID,
    );
}
