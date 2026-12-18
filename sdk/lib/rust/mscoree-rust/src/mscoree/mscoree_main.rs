use crate::mscoree::metahost::CLRMetaHostPolicy_CreateInstance;
use crate::mscoree::metahost::CLRMetaHost_CreateInstance;
use crate::mscoree::metahost::CLRMetaHost_ExitProcess;
use crate::mscoree::metahost::CLRMetaHost_GetRuntime;
use crate::mscoree::metahost::CLRMetaHost_GetVersionFromFile;
use crate::mscoree::metahost::ICLRRuntimeInfo_GetRuntimeHost;
use crate::mscoree::corruntimehost::RuntimeHost_CreateManagedInstance;
use crate::mscoree::corruntimehost::RuntimeHost_GetIUnknownForObject;
use crate::mscoree::corruntimehost::create_monodata;
use crate::mscoree::metahost::expect_no_runtimes;
use crate::mscoree::metahost::get_mono_path;
use crate::mscoree::metahost::get_runtime_info;
use crate::mscoree::corruntimehost::runtimehost_init;
use crate::mscoree::corruntimehost::runtimehost_uninit;
use crate::prelude::*;
use core::ffi::c_void;

// rpcproxy.h under USE_NEW_WINE_REGISTER_RESOURCES (this module's CMakeLists defines it):
// `#define __wine_register_resources __wine_register_resources_new`, declared `__cdecl`.
// The translation said "system", which on i386 is the undefined `___wine_register_resources_new@0`.
extern "C" {
    #[link_name = "__wine_register_resources_new"]
    fn __wine_register_resources() -> HRESULT;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_ICorDebug: GUID = _GUID {
    Data1: 0x3d6f5f61 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x7538 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ICLRRuntimeInfo: GUID = _GUID {
    Data1: 0xbd39d1d2 as ::core::ffi::c_uint,
    Data2: 0xba2f as ::core::ffi::c_ushort,
    Data3: 0x486a as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CLRDebuggingLegacy: GUID = _GUID {
    Data1: 0xdf8395b5 as ::core::ffi::c_uint,
    Data2: 0xa4ba as ::core::ffi::c_ushort,
    Data3: 0x450b as ::core::ffi::c_ushort,
    Data4: [
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CLRMetaHost: GUID = _GUID {
    Data1: 0x9280188d as ::core::ffi::c_uint,
    Data2: 0xe8e as ::core::ffi::c_ushort,
    Data3: 0x4867 as ::core::ffi::c_ushort,
    Data4: [
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CLRMetaHostPolicy: GUID = _GUID {
    Data1: 0x2ebcd49a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1b47 as ::core::ffi::c_ushort,
    Data3: 0x4a61 as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

pub static WINE_MONO_VERSION: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"9.4.0\0") };

static mut print_tls_index: DWORD = TLS_OUT_OF_INDEXES;

// #define COBJMACROS: configuration flag with no value, not emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(mscoree) / WINE_DECLARE_DEBUG_CHANNEL(winediag): debug-channel macros, not emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct print_handler_tls {
    pub length: i32,
    pub buffer: [i8; 1018],
}

pub type fnCreateInstance =
    Option<unsafe extern "C" fn(riid: REFIID, ppObj: *mut LPVOID) -> HRESULT>;

#[repr(C)]
pub struct mscorecf {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: i32,
    pub pfnCreateInstance: fnCreateInstance,
    pub clsid: CLSID,
}

pub type PMSCORECF = *mut mscorecf;

// static const struct IClassFactoryVtbl mscorecf_vtbl = {...};
// Skipped: COM vtable table, generated by vtbl_gen.py.
#[no_mangle]
pub unsafe extern "C" fn WtoA(wstr: LPCWSTR) -> *mut core::ffi::c_char {
    let mut length: core::ffi::c_int = 0;
    let mut result: *mut core::ffi::c_char = core::ptr::null_mut();

    length = WideCharToMultiByte(CP_UTF8, 0, wstr, -1, core::ptr::null_mut(), 0, core::ptr::null(), core::ptr::null_mut());

    result = malloc(length as usize) as *mut core::ffi::c_char;

    if !result.is_null() {
        WideCharToMultiByte(CP_UTF8, 0, wstr, -1, result as LPSTR, length, core::ptr::null(), core::ptr::null_mut());
    }

    return result;
}

unsafe extern "C" fn get_install_root(install_dir: LPWSTR) -> BOOL {
    static dotnet_key: [WCHAR; 34] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x002E,
    0x004E, 0x0045, 0x0054, 0x0046, 0x0072, 0x0061, 0x006D, 0x0065, 0x0077, 0x006F,
    0x0072, 0x006B, 0x005C, 0x0000,
];
    static install_root: [WCHAR; 12] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0052, 0x006F, 0x006F,
    0x0074, 0x0000,
];

    let mut len: DWORD;
    let mut key: HKEY = core::ptr::null_mut();

    if RegOpenKeyExW(HKEY_LOCAL_MACHINE, dotnet_key.as_ptr(), 0, KEY_READ, &mut key) != 0 {
        return (FALSE) as BOOL;
    }

    len = (MAX_PATH as usize * core::mem::size_of::<WCHAR>()) as DWORD;
    if RegQueryValueExW(key, install_root.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), install_dir as LPBYTE, &mut len) != 0 {
        RegCloseKey(key);
        return (FALSE) as BOOL;
    }
    RegCloseKey(key);

    (TRUE as i32)
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut mscorecf {
    return CONTAINING_RECORD!(iface, mscorecf, IClassFactory_iface);
}
unsafe extern "system" fn mscorecf_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) || IsEqualGUID!(riid, &raw const IID_IClassFactory) {
        IClassFactory_AddRef(iface);
        *ppobj = iface as LPVOID;
        return S_OK;
    }

    ERR!("interface %s not implemented\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn mscorecf_AddRef(iface: *mut IClassFactory) -> ULONG {
    let This: *mut mscorecf = impl_from_IClassFactory(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*This).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn mscorecf_Release(iface: *mut IClassFactory) -> ULONG {
    let This: *mut mscorecf = impl_from_IClassFactory(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn mscorecf_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: LPUNKNOWN,
    riid: *const IID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut mscorecf = impl_from_IClassFactory(iface);
    let mut hr: HRESULT;
    let mut punk: *mut IUnknown = core::mem::zeroed();

    *ppobj = core::ptr::null_mut();

    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    hr = (*This).pfnCreateInstance.unwrap_unchecked()(
        &mut (*This).clsid,
        &mut punk as *mut *mut IUnknown as *mut LPVOID,
    );
    if hr >= 0 {
        hr = IUnknown_QueryInterface(punk, riid, ppobj as *mut *mut core::ffi::c_void);

        IUnknown_Release(punk);
    } else {
        WARN!("Cannot create an instance object. 0x%08lx\n", hr);
    }
    hr
}
unsafe extern "system" fn mscorecf_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // FIXME("(%p)->(%d),stub!\n",iface,dolock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CorBindToRuntimeHost(
    pwszVersion: LPCWSTR,
    pwszBuildFlavor: LPCWSTR,
    pwszHostConfigFile: LPCWSTR,
    pReserved: *mut core::ffi::c_void,
    startupFlags: DWORD,
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut ret: HRESULT;
    let mut info: *mut ICLRRuntimeInfo = core::mem::zeroed();

    *ppv = core::ptr::null_mut();

    ret = get_runtime_info(core::ptr::null_mut(), pwszVersion, pwszHostConfigFile, core::ptr::null_mut(), startupFlags, 0, (TRUE) as BOOL, &mut info);

    if ret >= 0 {
        ret = ICLRRuntimeInfo_GetInterface(info, rclsid, riid, ppv);

        ICLRRuntimeInfo_Release(info);
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn mono_print_handler_fn(string: *const ::core::ffi::c_char, is_stdout: INT) {
    let mut tls: *mut print_handler_tls = TlsGetValue(print_tls_index) as *mut print_handler_tls;

    if tls.is_null() {
        tls = malloc(::core::mem::size_of::<print_handler_tls>() as size_t) as *mut print_handler_tls;
        (*tls).length = 0 as ::core::ffi::c_int;
        TlsSetValue(print_tls_index, tls as PVOID);
    }

    let mut string = string;
    while *string != 0 {
        let mut remaining_buffer: ::core::ffi::c_int =
            (::core::mem::size_of::<[::core::ffi::c_char; 1018]>() as usize)
                .wrapping_sub((*tls).length as usize) as ::core::ffi::c_int;
        let mut length: ::core::ffi::c_int = strlen(string) as ::core::ffi::c_int;
        let newline: *const ::core::ffi::c_char = memchr(
            string as *const ::core::ffi::c_void,
            '\n' as i32,
            (if length < remaining_buffer { length } else { remaining_buffer }) as size_t,
        ) as *const ::core::ffi::c_char;

        if !newline.is_null() {
            length = (newline.offset_from(string) as ::core::ffi::c_longlong
                + 1 as ::core::ffi::c_longlong) as ::core::ffi::c_int;
            wine_dbg_printf(
                b"%.*s%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                (*tls).length,
                &raw mut (*tls).buffer as *mut ::core::ffi::c_char,
                length,
                string,
            );
            (*tls).length = 0 as ::core::ffi::c_int;
            string = string.offset(length as isize);
        } else if length > remaining_buffer {
            wine_dbg_printf(
                b"%.*s%.*s\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*tls).length,
                &raw mut (*tls).buffer as *mut ::core::ffi::c_char,
                remaining_buffer,
                string,
            );
            (*tls).length = 0 as ::core::ffi::c_int;
            string = string.offset(remaining_buffer as isize);
        } else {
            memcpy(
                (&raw mut (*tls).buffer as *mut ::core::ffi::c_char).offset((*tls).length as isize)
                    as *mut ::core::ffi::c_void,
                string as *const ::core::ffi::c_void,
                length as size_t,
            );
            (*tls).length += length;
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn mono_log_handler_fn(log_domain: *const ::core::ffi::c_char, log_level: *const ::core::ffi::c_char, message: *const ::core::ffi::c_char, fatal: INT, user_data: *mut ::core::ffi::c_void) {
    let mut len: SIZE_T = (if !log_domain.is_null() {
        (strlen(log_domain) as SIZE_T).wrapping_add(2 as SIZE_T)
    } else {
        0 as SIZE_T
    })
    .wrapping_add(strlen(message) as SIZE_T)
    .wrapping_add(strlen(b"\n\0" as *const u8 as *const core::ffi::c_char) as SIZE_T)
    .wrapping_add(1 as SIZE_T);
    let mut msg: *mut core::ffi::c_char = calloc(
        len as size_t,
        core::mem::size_of::<core::ffi::c_char>() as size_t,
    ) as *mut core::ffi::c_char;

    if !msg.is_null() {
        sprintf(
            msg,
            b"%s%s%s\n\0" as *const u8 as *const core::ffi::c_char,
            if !log_domain.is_null() {
                log_domain
            } else {
                b"\0" as *const u8 as *const core::ffi::c_char
            },
            if !log_domain.is_null() {
                b": \0" as *const u8 as *const core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const core::ffi::c_char
            },
            message,
        );
        mono_print_handler_fn(msg, 0 as INT);
    }

    free(msg as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            runtimehost_init();

            print_tls_index = TlsAlloc();

            if print_tls_index == TLS_OUT_OF_INDEXES {
                return (FALSE) as BOOL;
            }
        }
        DLL_THREAD_DETACH => {
            if print_tls_index != TLS_OUT_OF_INDEXES {
                free(TlsGetValue(print_tls_index));
            }
        }
        DLL_PROCESS_DETACH => {
            expect_no_runtimes();
            if lpvReserved.is_null() {
                runtimehost_uninit();
                if print_tls_index != TLS_OUT_OF_INDEXES {
                    free(TlsGetValue(print_tls_index));
                    TlsFree(print_tls_index);
                }
            }
        }
        _ => {}
    }
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn _CorExeMain2(ptrMemory: PBYTE, cntMemory: DWORD, imageName: LPWSTR, loaderName: LPWSTR, cmdLine: LPWSTR) -> i32 {
    TRACE!("(%p, %lu, %s, %s, %s)\n", ptrMemory, cntMemory, debugstr_w(imageName as *const WCHAR), debugstr_w(loaderName as *const WCHAR), debugstr_w(cmdLine as *const WCHAR));
    FIXME!("Directly running .NET applications not supported.\n");
    return -1;
}

#[no_mangle]
pub unsafe extern "system" fn CorExitProcess(exitCode: i32) {
    CLRMetaHost_ExitProcess(core::ptr::null_mut(), exitCode);
}

#[no_mangle]
pub unsafe extern "system" fn _CorImageUnloading(imageBase: PVOID) {
    // TRACE("(%p): stub\n", imageBase);
}

#[no_mangle]
pub unsafe extern "system" fn _CorValidateImage(
    imageBase: *mut PVOID,
    imageName: LPCWSTR,
) -> HRESULT {
    // TRACE("(%p, %s): stub\n", imageBase, debugstr_w(imageName));
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn GetCORSystemDirectory(pbuffer: LPWSTR, cchBuffer: DWORD, dwLength: *mut DWORD) -> HRESULT {
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();
    let mut ret: HRESULT;

    if dwLength.is_null() || pbuffer.is_null() {
        return E_POINTER;
    }

    ret = get_runtime_info(core::ptr::null(), core::ptr::null(), core::ptr::null(), core::ptr::null_mut(), 0, RUNTIME_INFO_UPGRADE_VERSION, (TRUE) as BOOL, &raw mut info);

    if ret >= 0 {
        *dwLength = cchBuffer;
        ret = ICLRRuntimeInfo_GetRuntimeDirectory(info, pbuffer, dwLength);

        ICLRRuntimeInfo_Release(info);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetCORVersion(pbuffer: LPWSTR, cchBuffer: DWORD, dwLength: *mut DWORD) -> HRESULT {
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();
    let mut ret: HRESULT;

    if dwLength.is_null() || pbuffer.is_null() {
        return E_POINTER;
    }

    ret = get_runtime_info(core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), 0, RUNTIME_INFO_UPGRADE_VERSION, (TRUE) as BOOL, &mut info);

    if ret >= 0 {
        *dwLength = cchBuffer;
        ret = ICLRRuntimeInfo_GetVersionString(info, pbuffer, dwLength);

        ICLRRuntimeInfo_Release(info);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CorIsLatestSvc(unk1: *mut i32, unk2: *mut i32) -> HRESULT {
    WINE_ERR_!(__wine_dbch_winediag, "If this function is called, it is likely the result of a broken .NET installation\n");

    if unk1.is_null() || unk2.is_null() {
        return E_POINTER;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CorGetSvc(unk: *mut core::ffi::c_void) -> HRESULT {
    WINE_ERR_!(__wine_dbch_winediag,
        "If this function is called, it is likely the result of a broken .NET installation\n"
    );

    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn GetRequestedRuntimeInfo(
    pExe: LPCWSTR,
    pwszVersion: LPCWSTR,
    pConfigurationFile: LPCWSTR,
    startupFlags: DWORD,
    runtimeInfoFlags: DWORD,
    pDirectory: LPWSTR,
    dwDirectory: DWORD,
    mut dwDirectoryLength: *mut DWORD,
    pVersion: LPWSTR,
    cchBuffer: DWORD,
    mut dwlength: *mut DWORD,
) -> HRESULT {
    let mut ret: HRESULT;
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();
    let mut length_dummy: DWORD = 0;

    if dwDirectoryLength.is_null() {
        dwDirectoryLength = &raw mut length_dummy;
    }

    if dwlength.is_null() {
        dwlength = &raw mut length_dummy;
    }

    ret = get_runtime_info(pExe, pwszVersion, pConfigurationFile, core::ptr::null_mut(), startupFlags, runtimeInfoFlags, (TRUE) as BOOL, &raw mut info);

    if ret >= 0 {
        *dwlength = cchBuffer;
        ret = ICLRRuntimeInfo_GetVersionString(info, pVersion, dwlength);

        if ret >= 0 {
            if !pwszVersion.is_null() {
                *pVersion.offset(0 as isize) = *pwszVersion.offset(0 as isize);
            }

            *dwDirectoryLength = dwDirectory;
            ret = ICLRRuntimeInfo_GetRuntimeDirectory(info, pDirectory, dwDirectoryLength);
        }

        ICLRRuntimeInfo_Release(info);
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn GetRequestedRuntimeVersion(
    pExe: LPWSTR,
    pVersion: LPWSTR,
    cchBuffer: DWORD,
    dwlength: *mut DWORD,
) -> HRESULT {
    if dwlength.is_null() {
        return E_POINTER;
    }

    return GetRequestedRuntimeInfo(
        pExe,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        pVersion,
        cchBuffer,
        dwlength,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GetRealProcAddress(
    procname: LPCSTR,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%s, %p)\n", debugstr_a(procname), ppv);
    CLR_E_SHIM_RUNTIMEEXPORT
}

#[no_mangle]
pub unsafe extern "system" fn GetFileVersion(
    szFilename: LPCWSTR,
    szBuffer: LPWSTR,
    cchBuffer: DWORD,
    dwLength: *mut DWORD,
) -> HRESULT {
    if szFilename.is_null() || dwLength.is_null() {
        return E_POINTER;
    }

    *dwLength = cchBuffer;
    return CLRMetaHost_GetVersionFromFile(core::ptr::null_mut(), szFilename, szBuffer, dwLength);
}

#[no_mangle]
pub unsafe extern "system" fn LoadLibraryShim(
    szDllName: LPCWSTR,
    mut szVersion: LPCWSTR,
    pvReserved: LPVOID,
    phModDll: *mut HMODULE,
) -> HRESULT {
    let mut ret: HRESULT = S_OK;
    let mut dll_filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut version: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    static default_version: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0031, 0x002E, 0x0034, 0x0033, 0x0032, 0x0032, 0x0000];
    static slash: [u16; 2] = [0x005Cu16, 0x0000];
    let mut dummy: DWORD = 0;

    if szDllName.is_null() || phModDll.is_null() {
        return E_POINTER;
    }

    if get_install_root(dll_filename.as_mut_ptr()) == 0 {
        ERR!("error reading registry key for installroot\n");
        dll_filename[0] = 0;
    } else {
        if szVersion.is_null() {
            ret = GetCORVersion(
                version.as_mut_ptr(),
                MAX_PATH,
                &raw mut dummy,
            );
            if ret >= 0 {
                szVersion = version.as_ptr();
            } else {
                szVersion = default_version.as_ptr();
            }
        }
        lstrcatW(dll_filename.as_mut_ptr(), szVersion);
        lstrcatW(dll_filename.as_mut_ptr(), slash.as_ptr());
    }

    lstrcatW(dll_filename.as_mut_ptr(), szDllName);

    *phModDll = LoadLibraryW(dll_filename.as_mut_ptr()) as HMODULE;

    if !(*phModDll).is_null() {
        S_OK
    } else {
        E_HANDLE
    }
}

#[no_mangle]
pub unsafe extern "system" fn LockClrVersion(
    hostCallback: FLockClrVersionCallback,
    pBeginHostSetup: *mut FLockClrVersionCallback,
    pEndHostSetup: *mut FLockClrVersionCallback,
) -> HRESULT {
    // FIXME("(%p %p %p): stub\n", hostCallback, pBeginHostSetup, pEndHostSetup);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoInitializeCor(fFlags: DWORD) -> HRESULT {
    // FIXME("(0x%08lx): stub\n", fFlags);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn GetAssemblyMDImport(
    szFileName: LPCWSTR,
    riid: REFIID,
    ppIUnk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("(%p %s, %s, %p): stub\n", szFileName, debugstr_w(szFileName), debugstr_guid(riid), *ppIUnk);
    (ERROR_CALL_NOT_IMPLEMENTED as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GetVersionFromProcess(
    hProcess: HANDLE,
    pVersion: LPWSTR,
    cchBuffer: DWORD,
    dwLength: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p, %p, %ld, %p): stub\n", hProcess, pVersion, cchBuffer, dwLength);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn LoadStringRCEx(culture: LCID, resId: UINT, pBuffer: LPWSTR, iBufLen: i32, bQuiet: i32, pBufLen: *mut i32) -> HRESULT {
    let mut res: HRESULT = S_OK;
    if (iBufLen <= 0) || pBuffer.is_null() {
        return E_INVALIDARG;
    }
    *pBuffer.offset(0 as isize) = 0;
    if resId != 0 {
        res = E_NOTIMPL;
    } else {
        res = E_FAIL;
    }
    if !pBufLen.is_null() {
        *pBufLen = lstrlenW(pBuffer as LPCWSTR);
    }
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn LoadStringRC(
    resId: UINT,
    pBuffer: LPWSTR,
    iBufLen: ::core::ffi::c_int,
    bQuiet: ::core::ffi::c_int,
) -> HRESULT {
    return LoadStringRCEx(
        -1i32 as LCID,
        resId,
        pBuffer,
        iBufLen,
        bQuiet,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn CorBindToRuntimeEx(
    szVersion: LPWSTR,
    szBuildFlavor: LPWSTR,
    nflags: DWORD,
    rslsid: REFCLSID,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut ret: HRESULT;
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();

    *ppv = core::ptr::null_mut();

    ret = get_runtime_info(
        core::ptr::null(),
        szVersion as LPCWSTR,
        core::ptr::null(),
        core::ptr::null_mut(),
        nflags,
        RUNTIME_INFO_UPGRADE_VERSION,
        (TRUE) as BOOL,
        &mut info,
    );

    if ret >= 0 {
        ret = ICLRRuntimeInfo_GetInterface(info, rslsid, riid, ppv);
        ICLRRuntimeInfo_Release(info);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CorBindToCurrentRuntime(
    filename: LPCWSTR,
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut ret: HRESULT;
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut::<ICLRRuntimeInfo>();

    *ppv = core::ptr::null_mut::<core::ffi::c_void>() as LPVOID;

    ret = get_runtime_info(
        core::ptr::null::<WCHAR>(),
        core::ptr::null::<WCHAR>(),
        filename,
        core::ptr::null_mut::<IStream>(),
        0 as DWORD,
        RUNTIME_INFO_UPGRADE_VERSION as DWORD,
        (TRUE) as BOOL,
        &mut info,
    );

    if ret >= 0 {
        ret = ICLRRuntimeInfo_GetInterface(info, rclsid, riid, ppv);

        ICLRRuntimeInfo_Release(info);
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn ClrCreateManagedInstance(
    pTypeName: LPCWSTR,
    riid: *const IID,
    ppObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut ret: HRESULT;
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();
    let mut host: *mut RuntimeHost = core::ptr::null_mut();
    let mut obj: *mut MonoObject = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();

    /* FIXME: How to determine which runtime version to use? */
    ret = get_runtime_info(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
        RUNTIME_INFO_UPGRADE_VERSION,
        (TRUE) as BOOL,
        &raw mut info,
    );

    if ret >= 0 {
        ret = ICLRRuntimeInfo_GetRuntimeHost(info, &raw mut host);

        ICLRRuntimeInfo_Release(info);
    }

    if ret >= 0 {
        ret = RuntimeHost_CreateManagedInstance(host, pTypeName, core::ptr::null_mut(), &raw mut obj);
    }

    if ret >= 0 {
        ret = RuntimeHost_GetIUnknownForObject(host, obj, &raw mut unk);
    }

    if ret >= 0 {
        ret = IUnknown_QueryInterface(unk, riid, ppObject);
        IUnknown_Release(unk);
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn StrongNameSignatureVerification(
    filename: LPCWSTR,
    inFlags: DWORD,
    pOutFlags: *mut DWORD,
) -> BOOLEAN {
    // FIXME("(%s, 0x%lX, %p): stub\n", debugstr_w(filename), inFlags, pOutFlags);
    (FALSE as u8)
}

#[no_mangle]
pub unsafe extern "system" fn StrongNameSignatureVerificationEx(
    filename: LPCWSTR,
    forceVerification: BOOLEAN,
    pVerified: *mut BOOLEAN,
) -> BOOLEAN {
    WINE_FIXME!("(%s, %u, %p): stub\n", debugstr_w(filename as *const WCHAR), forceVerification as i32, pVerified);
    *pVerified = (TRUE as u8);
    return (TRUE) as BOOLEAN;
}

#[no_mangle]
pub unsafe extern "system" fn StrongNameTokenFromAssembly(
    path: LPCWSTR,
    token: *mut *mut BYTE,
    size: *mut ULONG,
) -> BOOLEAN {
    // FIXME("(%s, %p, %p): stub\n", debugstr_w(path), token, size);
    (FALSE as u8)
}

#[no_mangle]
pub unsafe extern "system" fn CreateDebuggingInterfaceFromVersion(
    nDebugVersion: i32,
    version: LPCWSTR,
    ppv: *mut *mut IUnknown,
) -> HRESULT {
    static v2_0: [u16; 11] = [
    0x0076u16, 0x0032, 0x002E, 0x0030, 0x002E, 0x0035, 0x0030, 0x0037, 0x0032, 0x0037,
    0x0000,
];
    let mut hr: HRESULT = E_FAIL;
    let mut runtimeinfo: *mut ICLRRuntimeInfo = core::mem::zeroed();

    if nDebugVersion < 1 || nDebugVersion > 4 {
        return E_INVALIDARG;
    }

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    *ppv = core::ptr::null_mut();

    if wcscmp(version, v2_0.as_ptr()) != 0 {
        return E_INVALIDARG;
    }

    if nDebugVersion != 3 {
        return E_INVALIDARG;
    }

    hr = CLRMetaHost_GetRuntime(
        core::ptr::null_mut(),
        version,
        &IID_ICLRRuntimeInfo,
        &mut runtimeinfo as *mut *mut ICLRRuntimeInfo as *mut LPVOID,
    );
    if hr == S_OK {
        hr = ICLRRuntimeInfo_GetInterface(
            runtimeinfo,
            &CLSID_CLRDebuggingLegacy,
            &IID_ICorDebug,
            ppv as *mut LPVOID,
        );

        ICLRRuntimeInfo_Release(runtimeinfo);
    }

    if (*ppv).is_null() {
        return E_FAIL;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn CLRCreateInstance(
    clsid: REFCLSID,
    riid: REFIID,
    ppInterface: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(clsid, &CLSID_CLRMetaHost) != false {
        return CLRMetaHost_CreateInstance(riid, ppInterface);
    }
    if IsEqualGUID!(clsid, &CLSID_CLRMetaHostPolicy) != false {
        return CLRMetaHostPolicy_CreateInstance(riid, ppInterface);
    }

    CLASS_E_CLASSNOTAVAILABLE
}

#[no_mangle]
pub unsafe extern "system" fn CreateInterface(
    clsid: REFCLSID,
    riid: REFIID,
    ppInterface: *mut LPVOID,
) -> HRESULT {
    // TRACE("(%s,%s,%p)\n", debugstr_guid(clsid), debugstr_guid(riid), ppInterface);
    CLRCreateInstance(clsid, riid, ppInterface)
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut mscorecf;
    let mut hr: HRESULT;

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    This = malloc(core::mem::size_of::<mscorecf>()) as *mut mscorecf;

    (*This).IClassFactory_iface.lpVtbl = &raw const mscorecf_vtbl as *const IClassFactoryVtbl;
    (*This).pfnCreateInstance = Some(create_monodata);
    (*This).ref_ = 1;
    (*This).clsid = *rclsid;

    hr = IClassFactory_QueryInterface(&raw mut (*This).IClassFactory_iface, riid, ppv as *mut *mut core::ffi::c_void);
    IClassFactory_Release(&raw mut (*This).IClassFactory_iface);

    return hr;
}

unsafe extern "C" fn parse_msi_version_string(version: *const i8, parts: *mut i32) {
    let mut minor_start: *const i8 = core::ptr::null();
    let mut build_start: *const i8 = core::ptr::null();

    *parts.offset(0 as isize) = atoi(version);

    *parts.offset(1 as isize) = 2 as i32;
    *parts.offset(0 as isize) = *parts.offset(1 as isize);

    minor_start = strchr(version, '.' as i32);
    if !minor_start.is_null() {
        minor_start = minor_start.offset(1);
        *parts.offset(2 as isize) = atoi(minor_start);

        build_start = strchr(minor_start, '.' as i32);
        if !build_start.is_null() {
            *parts.offset(1 as isize) = atoi(build_start.offset(1));
        }
    }
}

unsafe extern "C" fn compare_versions(a: *const i8, b: *const i8) -> i32 {
    let mut a_parts: [i32; 3] = [0; 3];
    let mut b_parts: [i32; 3] = [0; 3];
    let mut i: i32;

    parse_msi_version_string(a, a_parts.as_mut_ptr());
    parse_msi_version_string(b, b_parts.as_mut_ptr());

    i = 0;
    while i < 3 {
        if a_parts[i as usize] != b_parts[i as usize] {
            return a_parts[i as usize] - b_parts[i as usize];
        }
        i += 1;
    }

    0
}

unsafe extern "C" fn invoke_appwiz() -> BOOL {
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
    let mut si: STARTUPINFOW = core::mem::zeroed();
    let mut app: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut args: *mut WCHAR;
    let mut len: LONG;
    let mut ret: BOOL;

    static controlW: [u16; 13] = [
    0x005Cu16, 0x0063, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x002E, 0x0065,
    0x0078, 0x0065, 0x0000,
];
    static argsW: [u16; 25] = [
    0x0020u16, 0x0061, 0x0070, 0x0070, 0x0077, 0x0069, 0x007A, 0x002E, 0x0063, 0x0070,
    0x006C, 0x0020, 0x0069, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x005F,
    0x006D, 0x006F, 0x006E, 0x006F, 0x0000,
];

    len = GetSystemDirectoryW(app.as_mut_ptr(), MAX_PATH - ARRAY_SIZE!(controlW) as u32) as LONG;
    memcpy((app.as_mut_ptr()).offset(len as isize) as *mut core::ffi::c_void, controlW.as_ptr() as *const core::ffi::c_void, core::mem::size_of_val(&controlW));

    args = malloc(len as usize * core::mem::size_of::<WCHAR>() + core::mem::size_of_val(&controlW) + core::mem::size_of_val(&argsW)) as *mut WCHAR;
    if args.is_null() {
        return (FALSE) as BOOL;
    }

    memcpy(args as *mut core::ffi::c_void, app.as_ptr() as *const core::ffi::c_void, len as usize * core::mem::size_of::<WCHAR>() + core::mem::size_of_val(&controlW));
    memcpy(args.offset(len as isize + ARRAY_SIZE!(controlW) as isize - 1 as isize) as *mut core::ffi::c_void, argsW.as_ptr() as *const core::ffi::c_void, core::mem::size_of_val(&argsW));

    memset(&mut si as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of_val(&si));
    si.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;
    ret = CreateProcessW(app.as_ptr(), args, core::ptr::null_mut(), core::ptr::null_mut(), (FALSE) as BOOL, 0, core::ptr::null_mut(), core::ptr::null(), &mut si, &mut pi);
    free(args as *mut core::ffi::c_void);
    if ret != 0 {
        CloseHandle(pi.hThread);
        WaitForSingleObject(pi.hProcess, INFINITE);
        CloseHandle(pi.hProcess);
    }

    ret
}

unsafe extern "C" fn get_support_msi(mono_path: LPCWSTR, msi_path: LPWSTR) -> BOOL {
    static support_msi_relative: [u16; 30] = [
    0x005Cu16, 0x0073, 0x0075, 0x0070, 0x0070, 0x006F, 0x0072, 0x0074, 0x005C, 0x0077,
    0x0069, 0x006E, 0x0065, 0x006D, 0x006F, 0x006E, 0x006F, 0x002D, 0x0073, 0x0075,
    0x0070, 0x0070, 0x006F, 0x0072, 0x0074, 0x002E, 0x006D, 0x0073, 0x0069, 0x0000,
];
    let mut pMsiOpenPackageW: unsafe extern "system" fn(LPCWSTR, *mut ULONG) -> UINT;
    let mut pMsiGetProductPropertyA: unsafe extern "system" fn(
        ULONG,
        LPCSTR,
        LPSTR,
        LPDWORD,
    ) -> UINT;
    let mut pMsiCloseHandle: unsafe extern "system" fn(ULONG) -> UINT;
    let mut hmsi: HMODULE = core::ptr::null_mut();
    let mut versionstringbuf: [::core::ffi::c_char; 15] =
        [0; 15];
    let mut res: UINT = 0;
    let mut buffer_size: DWORD = 0;
    let mut msiproduct: ULONG = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    hmsi = GetModuleHandleA(b"msi\0" as *const u8 as LPCSTR);

    lstrcpyW(msi_path, mono_path);
    lstrcatW(msi_path, &raw const support_msi_relative as LPCWSTR);

    pMsiOpenPackageW = core::mem::transmute::<
        FARPROC,
        unsafe extern "system" fn(LPCWSTR, *mut ULONG) -> UINT,
    >(GetProcAddress(
        hmsi as HINSTANCE,
        b"MsiOpenPackageW\0" as *const u8 as LPCSTR,
    ));

    res = pMsiOpenPackageW(msi_path as LPCWSTR, &raw mut msiproduct);

    if res == ERROR_SUCCESS {
        buffer_size = core::mem::size_of::<[::core::ffi::c_char; 15]>() as DWORD;

        pMsiGetProductPropertyA = core::mem::transmute::<
            FARPROC,
            unsafe extern "system" fn(
                ULONG,
                LPCSTR,
                LPSTR,
                LPDWORD,
            ) -> UINT,
        >(GetProcAddress(
            hmsi as HINSTANCE,
            b"MsiGetProductPropertyA\0" as *const u8 as LPCSTR,
        ));

        res = pMsiGetProductPropertyA(
            msiproduct,
            b"ProductVersion\0" as *const u8 as LPCSTR,
            &raw mut versionstringbuf as LPSTR,
            &raw mut buffer_size,
        );

        pMsiCloseHandle = core::mem::transmute::<FARPROC, unsafe extern "system" fn(ULONG) -> UINT>(
            GetProcAddress(hmsi as HINSTANCE, b"MsiCloseHandle\0" as *const u8 as LPCSTR),
        );

        pMsiCloseHandle(msiproduct);
    }

    if res == ERROR_SUCCESS {
        if compare_versions(
            (WINE_MONO_VERSION).as_ptr(),
            &raw mut versionstringbuf as *const ::core::ffi::c_char,
        ) <= 0
        {
            ret = (TRUE) as BOOL;
        }
    }

    return ret;
}

unsafe extern "C" fn install_wine_mono() -> BOOL {
    let mut is_wow64: BOOL = (FALSE) as BOOL;
    let mut hmsi: HMODULE = core::ptr::null_mut();
    let mut initresult: HRESULT = E_FAIL;
    let mut pMsiEnumRelatedProductsA: Option<
        unsafe extern "system" fn(
            LPCSTR,
            DWORD,
            DWORD,
            LPSTR,
        ) -> UINT,
    > = None;
    let mut pMsiGetProductInfoA: Option<
        unsafe extern "system" fn(
            LPCSTR,
            LPCSTR,
            LPSTR,
            *mut DWORD,
        ) -> UINT,
    > = None;
    let mut pMsiInstallProductW: Option<
        unsafe extern "system" fn(LPCWSTR, LPCWSTR) -> UINT,
    > = None;
    let mut versionstringbuf: [core::ffi::c_char; 15] =
        [0; 15];
    let mut productcodebuf: [core::ffi::c_char; 39] =
        [0; 39];
    let mut res: UINT = 0;
    let mut buffer_size: DWORD = 0;
    let mut ret: BOOL = 0;
    let mut mono_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut support_msi_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    let mono_upgrade_code: *const core::ffi::c_char =
        b"{DE624609-C6B5-486A-9274-EF0B854F6BC5}\0".as_ptr() as *const core::ffi::c_char;

    IsWow64Process(GetCurrentProcess(), core::ptr::addr_of_mut!(is_wow64));

    if is_wow64 != 0 {
        return (TRUE) as BOOL;
    }

    if get_mono_path(mono_path.as_mut_ptr(), (FALSE) as BOOL) == 0 {
        return invoke_appwiz();
    }

    hmsi = LoadLibraryA(b"msi\0".as_ptr() as LPCSTR) as HMODULE;

    if hmsi.is_null() {
        ERR!("couldn't load msi.dll\n");
        return (FALSE) as BOOL;
    }

    pMsiEnumRelatedProductsA = core::mem::transmute::<*mut core::ffi::c_void, _>(
        core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(GetProcAddress(
            hmsi as HINSTANCE,
            b"MsiEnumRelatedProductsA\0".as_ptr() as LPCSTR,
        )),
    );

    res = (pMsiEnumRelatedProductsA.unwrap_unchecked())(
        mono_upgrade_code,
        0,
        0,
        productcodebuf.as_mut_ptr() as LPSTR,
    );

    if res == ERROR_SUCCESS {
        pMsiGetProductInfoA = core::mem::transmute::<*mut core::ffi::c_void, _>(
            core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(GetProcAddress(
                hmsi as HINSTANCE,
                b"MsiGetProductInfoA\0".as_ptr() as LPCSTR,
            )),
        );

        buffer_size = core::mem::size_of::<[core::ffi::c_char; 15]>() as DWORD;

        res = (pMsiGetProductInfoA.unwrap_unchecked())(
            productcodebuf.as_mut_ptr() as LPCSTR,
            b"VersionString\0".as_ptr() as LPCSTR,
            versionstringbuf.as_mut_ptr() as LPSTR,
            core::ptr::addr_of_mut!(buffer_size),
        );
    } else if res != ERROR_NO_MORE_ITEMS {
        ERR!("MsiEnumRelatedProducts failed, err=%u\n", res);
    }

    'end: {
        if res == ERROR_SUCCESS {
            if compare_versions(
                (WINE_MONO_VERSION).as_ptr(),
                versionstringbuf.as_mut_ptr(),
            ) <= 0
            {
                ret = (TRUE) as BOOL;
                break 'end;
            }
        }

        initresult = CoInitialize(core::ptr::null_mut());

        ret = get_support_msi(
            mono_path.as_mut_ptr() as LPCWSTR,
            support_msi_path.as_mut_ptr() as LPWSTR,
        );
        if ret == 0 {
            ret = ((get_mono_path(
                mono_path.as_mut_ptr() as LPWSTR,
                (TRUE) as BOOL,
            ) != 0)
                && (get_support_msi(
                    mono_path.as_mut_ptr() as LPCWSTR,
                    support_msi_path.as_mut_ptr() as LPWSTR,
                ) != 0)) as core::ffi::c_int as BOOL;
        }

        if ret != 0 {
            pMsiInstallProductW = core::mem::transmute::<*mut core::ffi::c_void, _>(
                core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(GetProcAddress(
                    hmsi as HINSTANCE,
                    b"MsiInstallProductW\0".as_ptr() as LPCSTR,
                )),
            );

            res = (pMsiInstallProductW.unwrap_unchecked())(
                support_msi_path.as_mut_ptr() as LPCWSTR,
                core::ptr::null::<WCHAR>(),
            );

            if res == ERROR_SUCCESS {
                ret = (TRUE) as BOOL;
                break 'end;
            } else {
                ERR!("MsiInstallProduct failed, err=%i\n", res);
            }
        }

        ret = invoke_appwiz();
    }

    if !hmsi.is_null() {
        FreeLibrary(hmsi);
    }
    if initresult >= 0 {
        CoUninitialize();
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    install_wine_mono();
    return __wine_register_resources();
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    __wine_unregister_resources()
}

#[no_mangle]
pub unsafe extern "system" fn CoEEShutDownCOM() {
    // FIXME("stub.\n");
}

#[no_mangle]
pub unsafe extern "system" fn ND_RU1(ptr: *const core::ffi::c_void, offset: INT) -> INT {
    return *(ptr as *const BYTE).offset(offset as isize) as INT;
}

#[no_mangle]
pub unsafe extern "system" fn ND_RI2(ptr: *const core::ffi::c_void, offset: INT) -> INT {
    return *((ptr as *const BYTE).offset(offset as isize) as *const SHORT) as INT;
}

#[no_mangle]
pub unsafe extern "system" fn ND_RI4(ptr: *const core::ffi::c_void, offset: INT) -> INT {
    return *((ptr as *const BYTE).offset(offset as isize) as *const INT);
}

#[no_mangle]
pub unsafe extern "system" fn ND_RI8(ptr: *const core::ffi::c_void, offset: INT) -> INT64 {
    return *((ptr as *const BYTE).offset(offset as isize) as *const INT64);
}

#[no_mangle]
pub unsafe extern "system" fn ND_WU1(ptr: *mut core::ffi::c_void, offset: INT, val: BYTE) {
    *(ptr as *mut BYTE).offset(offset as isize) = val;
}

#[no_mangle]
pub unsafe extern "system" fn ND_WI2(ptr: *mut core::ffi::c_void, offset: INT, val: SHORT) {
    *((ptr as *mut BYTE).offset(offset as isize) as *mut SHORT) = val;
}

#[no_mangle]
pub unsafe extern "system" fn ND_WI4(ptr: *mut core::ffi::c_void, offset: INT, val: INT) {
    *((ptr as *mut BYTE).offset(offset as isize) as *mut INT) = val;
}

#[no_mangle]
pub unsafe extern "system" fn ND_WI8(ptr: *mut core::ffi::c_void, offset: INT, val: INT64) {
    *((ptr as *mut BYTE).offset(offset as isize) as *mut INT64) = val;
}

#[no_mangle]
pub unsafe extern "system" fn ND_CopyObjDst(src: *const core::ffi::c_void, dst: *mut core::ffi::c_void, offset: INT, size: INT) {
    memcpy((dst as *mut BYTE).offset(offset as isize) as *mut core::ffi::c_void, src, size as usize);
}

#[no_mangle]
pub unsafe extern "system" fn ND_CopyObjSrc(src: *const core::ffi::c_void, offset: INT, dst: *mut core::ffi::c_void, size: INT) {
    memcpy(dst, (src as *const BYTE).offset(offset as isize) as *const core::ffi::c_void, size as usize);
}

// COM vtable tables — generated from mscoree_main.c by vtbl_gen.py
/// mscoree_main.c:190 `static const IClassFactoryVtbl mscorecf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static mscorecf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(mscorecf_QueryInterface),
    AddRef: Some(mscorecf_AddRef),
    Release: Some(mscorecf_Release),
    CreateInstance: Some(mscorecf_CreateInstance),
    LockServer: Some(mscorecf_LockServer),
};
