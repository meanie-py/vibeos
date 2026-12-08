use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn avi_splitter_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    static CLSID_wg_avi_splitter: GUID = GUID {
        Data1: 0x272bfbfb,
        Data2: 0x50d0,
        Data3: 0x4078,
        Data4: [
            0xb6,
            0x00,
            0x1e,
            0x95,
            0x9c,
            0x30,
            0x13,
            0x37,
        ],
    };
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_wg_avi_splitter),
        outer as LPUNKNOWN,
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        out as *mut LPVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn mpeg1_splitter_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    static CLSID_wg_mpeg1_splitter: GUID = GUID {
        Data1: 0xa8edbf98,
        Data2: 0x2442,
        Data3: 0x42c5,
        Data4: [
            0x85,
            0xa1,
            0xab,
            0x05,
            0xa5,
            0x80,
            0xdf,
            0x53,
        ],
    };
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_wg_mpeg1_splitter),
        outer as LPUNKNOWN,
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        out as *mut LPVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn wave_parser_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    static CLSID_wg_wave_parser: GUID = GUID {
        Data1: 0x3f839ec7,
        Data2: 0x5ea6,
        Data3: 0x49e1,
        Data4: [
            0x80,
            0xc2,
            0x1e,
            0xa3,
            0x00,
            0xf8,
            0xb0,
            0xe0,
        ],
    };
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_wg_wave_parser),
        outer as LPUNKNOWN,
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        out as *mut LPVOID,
    );
}
