use crate::windowscodecs::decoder::CommonDecoder_CreateInstance;
use crate::windowscodecs::encoder::CommonEncoder_CreateInstance;
use crate::windowscodecs::info::CreateComponentInfo;
use crate::windowscodecs::info::ReleaseComponentInfos;
use crate::windowscodecs::libjpeg::jpeg_decoder_create;
use crate::windowscodecs::libjpeg::jpeg_encoder_create;
use crate::windowscodecs::converter::pixelformat;
use crate::windowscodecs::libtiff::tiff_decoder_create;
use crate::windowscodecs::libtiff::tiff_encoder_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut windowscodecs_module: HMODULE =
    ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// COBJMACROS: valueless object-like macro, no constant to emit.
// WIC_DllMain: extern function declaration, provided by the caller's extern block.
// windowscodecs_module: defined by file-scope data, not emitted here.

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            windowscodecs_module = hinstDLL as HMODULE;
        }
        DLL_PROCESS_DETACH => {
            if !lpvReserved.is_null() {
            } else {
                ReleaseComponentInfos();
            }
        }
        _ => {}
    }

    return WIC_DllMain(hinstDLL, fdwReason, lpvReserved);
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}
#[no_mangle]
pub unsafe extern "C" fn get_pixelformat_bpp(pixelformat: *const GUID, bpp: *mut UINT) -> HRESULT {
    let mut hr: HRESULT;
    let mut info: *mut IWICComponentInfo = core::ptr::null_mut();
    let mut formatinfo: *mut IWICPixelFormatInfo = core::ptr::null_mut();

    hr = CreateComponentInfo(pixelformat as *const CLSID, core::ptr::addr_of_mut!(info));
    if hr >= 0 as HRESULT {
        hr = IWICComponentInfo_QueryInterface(
            info,
            core::ptr::addr_of!(IID_IWICPixelFormatInfo),
            core::ptr::addr_of_mut!(formatinfo) as *mut *mut core::ffi::c_void,
        );

        if hr >= 0 as HRESULT {
            hr = IWICPixelFormatInfo_GetBitsPerPixel(formatinfo, bpp);

            IWICPixelFormatInfo_Release(formatinfo);
        }

        IWICComponentInfo_Release(info);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn TiffDecoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT;
    let mut decoder: *mut decoder = core::ptr::null_mut();
    let mut decoder_info: decoder_info = core::mem::zeroed();

    hr = tiff_decoder_create(core::ptr::addr_of_mut!(decoder_info), core::ptr::addr_of_mut!(decoder));

    if hr >= 0 {
        hr = CommonDecoder_CreateInstance(decoder, core::ptr::addr_of_mut!(decoder_info), iid, ppv);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn TiffEncoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT;
    let mut encoder: *mut encoder = core::mem::zeroed();
    let mut encoder_info: encoder_info = core::mem::zeroed();

    hr = tiff_encoder_create(
        core::ptr::addr_of_mut!(encoder_info),
        core::ptr::addr_of_mut!(encoder),
    );

    if hr >= 0 as HRESULT {
        hr = CommonEncoder_CreateInstance(encoder, core::ptr::addr_of_mut!(encoder_info), iid, ppv);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn JpegDecoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT;
    let mut decoder: *mut decoder = core::ptr::null_mut();
    let mut decoder_info: decoder_info = core::mem::zeroed();

    hr = jpeg_decoder_create(core::ptr::addr_of_mut!(decoder_info), core::ptr::addr_of_mut!(decoder));

    if hr >= 0 as HRESULT {
        hr = CommonDecoder_CreateInstance(decoder, core::ptr::addr_of_mut!(decoder_info), iid, ppv);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn JpegEncoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT;
    let mut encoder: *mut encoder = core::ptr::null_mut();
    let mut encoder_info: encoder_info = core::mem::zeroed();

    hr = jpeg_encoder_create(core::ptr::addr_of_mut!(encoder_info), core::ptr::addr_of_mut!(encoder));

    if hr >= 0 {
        hr = CommonEncoder_CreateInstance(encoder, core::ptr::addr_of_mut!(encoder_info), iid, ppv);
    }

    return hr;
}
