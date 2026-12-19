use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_WICImagingFactory: GUID = _GUID {
    Data1: 0xcacaf262 as ::core::ffi::c_uint,
    Data2: 0x9370 as ::core::ffi::c_ushort,
    Data3: 0x4615 as ::core::ffi::c_ushort,
    Data4: [
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IWICImagingFactory: GUID = _GUID {
    Data1: 0xec5ec8a9 as ::core::ffi::c_uint,
    Data2: 0xc395 as ::core::ffi::c_ushort,
    Data3: 0x4314 as ::core::ffi::c_ushort,
    Data4: [
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: REFCLSID,
    iid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    FIXME!("(%s,%s,%p) stub\n", debugstr_guid(rclsid), debugstr_guid(iid), ppv);
    CLASS_E_CLASSNOTAVAILABLE
}

#[no_mangle]
pub unsafe extern "system" fn WICCreateColorTransform_Proxy(
    ppIWICColorTransform: *mut *mut IWICColorTransform,
) -> HRESULT {
    TRACE!("(%p)\n", ppIWICColorTransform);
    let mut hr: HRESULT;
    let mut init: HRESULT;
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();

    if ppIWICColorTransform.is_null() {
        return E_INVALIDARG;
    }

    init = CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED);

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_WICImagingFactory),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IWICImagingFactory),
        core::ptr::addr_of_mut!(factory) as *mut LPVOID,
    );
    if hr < 0 {
        if init >= 0 {
            CoUninitialize();
        }
        return hr;
    }
    hr = IWICImagingFactory_CreateColorTransformer(factory, ppIWICColorTransform);
    IWICImagingFactory_Release(factory);

    if init >= 0 {
        CoUninitialize();
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn IWICColorTransform_Initialize_Proxy_W(
    iface: *mut IWICColorTransform,
    pIBitmapSource: *mut IWICBitmapSource,
    pIContextSource: *mut IWICColorContext,
    pIContextDest: *mut IWICColorContext,
    pixelFmtDest: REFWICPixelFormatGUID,
) -> HRESULT {
    TRACE!("(%p,%p,%p,%p,%s)\n", iface, pIBitmapSource, pIContextSource, pIContextDest, debugstr_guid(pixelFmtDest));
    IWICColorTransform_Initialize(iface, pIBitmapSource, pIContextSource, pIContextDest, pixelFmtDest)
}
