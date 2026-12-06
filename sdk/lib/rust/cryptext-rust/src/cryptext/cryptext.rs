// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_2B6B27DB33C0: [u16; 38] = [
    0x0054u16, 0x0068, 0x0069, 0x0073, 0x0020, 0x0069, 0x0073, 0x0020, 0x006E, 0x006F,
    0x0074, 0x0020, 0x0061, 0x0020, 0x0076, 0x0061, 0x006C, 0x0069, 0x0064, 0x0020,
    0x0063, 0x0065, 0x0072, 0x0074, 0x0069, 0x0066, 0x0069, 0x0063, 0x0061, 0x0074,
    0x0065, 0x0020, 0x0066, 0x0069, 0x006C, 0x0065, 0x002E, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut g_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstance: HINSTANCE, dwReason: DWORD, lpReserved: LPVOID) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            g_hInstance = hInstance;
            DisableThreadLibraryCalls(hInstance);
        }
        _ => {}
    }

    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptExtOpenCERW(hWnd: HWND, hInst: HINSTANCE, file: LPCWSTR, nCmdShow: DWORD) {
    let mut pvContext: PCCERT_CONTEXT = core::ptr::null();
    if !file.is_null() {
        if CryptQueryObject(
            CERT_QUERY_OBJECT_FILE as DWORD,
            file as *const core::ffi::c_void,
            CERT_QUERY_CONTENT_FLAG_CERT as DWORD,
            CERT_QUERY_FORMAT_FLAG_ALL as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(pvContext) as *mut *const PVOID as *mut *const core::ffi::c_void,
        ) != 0
        {
            let mut CertViewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
            CertViewInfo.dwSize = core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as DWORD;
            CertViewInfo.pCertContext = pvContext;
            CryptUIDlgViewCertificateW(
                core::ptr::addr_of_mut!(CertViewInfo) as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
                core::ptr::null_mut(),
            );
            CertFreeCertificateContext(pvContext);
        } else {
            let mut Message: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];

            if LoadStringW(
                g_hInstance,
                IDS_INVALIDFILE as UINT,
                core::ptr::addr_of_mut!(Message) as LPWSTR,
                MAX_PATH as core::ffi::c_int,
            ) != 0
            {
                MessageBoxW(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(Message) as LPCWSTR,
                    core::ptr::null(),
                    MB_OK as UINT,
                );
            } else {
                MessageBoxW(
                    core::ptr::null_mut(),
                    RUSTCONV_WSTR_2B6B27DB33C0.as_ptr() as LPCWSTR,
                    core::ptr::null(),
                    MB_OK as UINT,
                );
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn CryptExtOpenCER(hWnd: HWND, hInst: HINSTANCE, file: LPCSTR, nCmdShow: DWORD) {
    let mut fileW: LPWSTR = core::ptr::null_mut();
    let mut len: i32 = 0;
    if !file.is_null() {
        len = MultiByteToWideChar(CP_ACP, 0, file, -(1), core::ptr::null_mut(), 0);
        fileW = HeapAlloc(GetProcessHeap(), 0, (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
        if !fileW.is_null() {
            MultiByteToWideChar(CP_ACP, 0, file, -(1), fileW, len);
            CryptExtOpenCERW(hWnd, hInst, fileW as LPCWSTR, nCmdShow);
            HeapFree(GetProcessHeap(), 0, fileW as PVOID);
        }
    }
}
