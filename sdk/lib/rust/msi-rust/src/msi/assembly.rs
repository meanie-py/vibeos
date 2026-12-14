use crate::msi::action::msi_get_component_action;
use crate::msi::action::msi_get_loaded_feature;
use crate::msi::action::msi_get_loaded_file;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_06CE3B723CD4: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0031, 0x002E, 0x0034, 0x0033, 0x0032, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_07133D0D3B1D: [u16; 33] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D,
    0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0047, 0x006C, 0x006F, 0x0062,
    0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_135203996591: [u16; 23] = [
    0x004Du16, 0x0073, 0x0069, 0x0055, 0x006E, 0x0070, 0x0075, 0x0062, 0x006C, 0x0069,
    0x0073, 0x0068, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_2968A8384EC9: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0030, 0x002E, 0x0033, 0x0037, 0x0030, 0x0035, 0x0000];
pub static RUSTCONV_WSTR_2D600709D440: [u16; 13] = [
    0x005Cu16, 0x006D, 0x0073, 0x0063, 0x006F, 0x0072, 0x0065, 0x0065, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_2DFBBF5C3AD0: [u16; 41] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0041,
    0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C,
    0x0000,
];
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_3C40C364AEC0: [u16; 11] = [
    0x0076u16, 0x0032, 0x002E, 0x0030, 0x002E, 0x0035, 0x0030, 0x0037, 0x0032, 0x0037,
    0x0000,
];
pub static RUSTCONV_WSTR_5842F9B403C0: [u16; 27] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D,
    0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_5BD25A4C97C7: [u16; 28] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073,
    0x005C, 0x0047, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_6B04803ED4D0: [u16; 11] = [
    0x0076u16, 0x0034, 0x002E, 0x0030, 0x002E, 0x0033, 0x0030, 0x0033, 0x0031, 0x0039,
    0x0000,
];
pub static RUSTCONV_WSTR_6C579D99B758: [u16; 54] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0073, 0x0069, 0x0041, 0x0073,
    0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x0060, 0x0020, 0x0057, 0x0048,
    0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043, 0x006F, 0x006D, 0x0070, 0x006F,
    0x006E, 0x0065, 0x006E, 0x0074, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_7E95E8427FF4: [u16; 8] = [0x0025u16, 0x0073, 0x003D, 0x0022, 0x0025, 0x0073, 0x0022, 0x0000];
pub static RUSTCONV_WSTR_805E45FC9925: [u16; 22] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073,
    0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_8787715B70EF: [u16; 46] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062,
    0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_9773654AA6CF: [u16; 5] = [0x006Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C27AFAFE4601: [u16; 21] = [
    0x004Du16, 0x0073, 0x0069, 0x0050, 0x0075, 0x0062, 0x006C, 0x0069, 0x0073, 0x0068,
    0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_C5AACCF045AB: [u16; 47] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0041,
    0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C,
    0x0047, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_D4FC9152F41D: [u16; 58] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0073, 0x0069, 0x0041, 0x0073,
    0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x004E, 0x0061, 0x006D, 0x0065,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043,
    0x006F, 0x006D, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074, 0x005F, 0x0060,
    0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_DFE522255E55: [u16; 11] = [
    0x0066u16, 0x0075, 0x0073, 0x0069, 0x006F, 0x006E, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
pub static RUSTCONV_WSTR_FDAEA842648D: [u16; 52] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062,
    0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0047, 0x006C, 0x006F, 0x0062, 0x0061,
    0x006C, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_0A34A2FCEB1B: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0032, 0x002E, 0x0034, 0x0033, 0x0032, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_2968A8384EC9: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0030, 0x002E, 0x0033, 0x0037, 0x0030, 0x0035, 0x0000];
pub static RUSTCONV_C2R_WSTR_3C40C364AEC0: [u16; 11] = [
    0x0076u16, 0x0032, 0x002E, 0x0030, 0x002E, 0x0035, 0x0030, 0x0037, 0x0032, 0x0037,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_6B04803ED4D0: [u16; 11] = [
    0x0076u16, 0x0034, 0x002E, 0x0030, 0x002E, 0x0033, 0x0030, 0x0033, 0x0031, 0x0039,
    0x0000,
];

static mut clr_version: [*const WCHAR; 4] = unsafe {
    [
        RUSTCONV_C2R_WSTR_2968A8384EC9.as_ptr(),
        RUSTCONV_C2R_WSTR_0A34A2FCEB1B.as_ptr(),
        RUSTCONV_C2R_WSTR_3C40C364AEC0.as_ptr(),
        RUSTCONV_C2R_WSTR_6B04803ED4D0.as_ptr(),
    ]
};

// #define COBJMACROS: flag-only object-like macro with no value, nothing to emit.

// WINE_DEFAULT_DEBUG_CHANNEL(msi): declares the default debug channel for this file.

#[repr(C)]
pub struct assembly_name {
    pub count: DWORD,
    pub index: UINT,
    pub attrs: *mut *mut WCHAR,
}

const msidbAssemblyAttributesWin32: DWORD = 1;

unsafe extern "C" fn load_fusion_dlls(mut package: *mut MSIPACKAGE) {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let len: DWORD = GetSystemDirectoryW(core::ptr::addr_of_mut!(path) as *mut WCHAR, MAX_PATH) as DWORD;

    lstrcpyW((core::ptr::addr_of_mut!(path) as *mut WCHAR).offset(len as isize), RUSTCONV_WSTR_2D600709D440.as_ptr());
    if (*package).hmscoree.is_null() {
        (*package).hmscoree = LoadLibraryW(core::ptr::addr_of_mut!(path) as *mut WCHAR as LPCWSTR) as HMODULE;
        if (*package).hmscoree.is_null() {
            return;
        }
    }
    let raw_proc: *mut core::ffi::c_void = core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(
        GetProcAddress((*package).hmscoree as HINSTANCE, b"LoadLibraryShim\0" as *const u8 as LPCSTR),
    );
    if raw_proc.is_null() {
        FreeLibrary((*package).hmscoree);
        (*package).hmscoree = core::ptr::null_mut();
        return;
    }
    let pLoadLibraryShim: unsafe extern "system" fn(
        *const WCHAR,
        *const WCHAR,
        *mut core::ffi::c_void,
        *mut HMODULE,
    ) -> HRESULT = core::mem::transmute(raw_proc);

    if (*package).hfusion10.is_null() {
        pLoadLibraryShim(RUSTCONV_WSTR_DFE522255E55.as_ptr(), RUSTCONV_WSTR_2968A8384EC9.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!((*package).hfusion10));
    }
    if (*package).hfusion11.is_null() {
        pLoadLibraryShim(RUSTCONV_WSTR_DFE522255E55.as_ptr(), RUSTCONV_WSTR_06CE3B723CD4.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!((*package).hfusion11));
    }
    if (*package).hfusion20.is_null() {
        pLoadLibraryShim(RUSTCONV_WSTR_DFE522255E55.as_ptr(), RUSTCONV_WSTR_3C40C364AEC0.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!((*package).hfusion20));
    }
    if (*package).hfusion40.is_null() {
        pLoadLibraryShim(RUSTCONV_WSTR_DFE522255E55.as_ptr(), RUSTCONV_WSTR_6B04803ED4D0.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!((*package).hfusion40));
    }
}

unsafe extern "C" fn init_assembly_caches(mut package: *mut MSIPACKAGE) -> BOOL {
    // `HRESULT (WINAPI *pCreateAssemblyCache)(..)`, also reused for the fusion entry points: `extern "system"`.
    let mut pCreateAssemblyCache: unsafe extern "system" fn(*mut *mut IAssemblyCache, DWORD) -> HRESULT = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(::core::ptr::null_mut());
    if (*package).cache_sxs.is_null()
        && CreateAssemblyCache(&raw mut (*package).cache_sxs, 0 as DWORD) != S_OK
    {
        return (FALSE) as BOOL;
    }
    load_fusion_dlls(package);
    (*package).pGetFileVersion = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
        ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
            GetProcAddress((*package).hmscoree as HINSTANCE, b"GetFileVersion\0" as *const u8 as LPCSTR),
        ),
    );
    if !(*package).hfusion10.is_null() && (*package).cache_net[CLR_VERSION_V10 as usize].is_null() {
        pCreateAssemblyCache = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
            ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress((*package).hfusion10 as HINSTANCE, b"CreateAssemblyCache\0" as *const u8 as LPCSTR),
            ),
        );
        pCreateAssemblyCache(
            (&raw mut (*package).cache_net[CLR_VERSION_V10 as usize]) as *mut *mut IAssemblyCache,
            0 as DWORD,
        );
    }
    if !(*package).hfusion11.is_null() && (*package).cache_net[CLR_VERSION_V11 as usize].is_null() {
        pCreateAssemblyCache = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
            ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress((*package).hfusion11 as HINSTANCE, b"CreateAssemblyCache\0" as *const u8 as LPCSTR),
            ),
        );
        pCreateAssemblyCache(
            (&raw mut (*package).cache_net[CLR_VERSION_V11 as usize]) as *mut *mut IAssemblyCache,
            0 as DWORD,
        );
    }
    if !(*package).hfusion20.is_null() && (*package).cache_net[CLR_VERSION_V20 as usize].is_null() {
        pCreateAssemblyCache = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
            ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress((*package).hfusion20 as HINSTANCE, b"CreateAssemblyCache\0" as *const u8 as LPCSTR),
            ),
        );
        pCreateAssemblyCache(
            (&raw mut (*package).cache_net[CLR_VERSION_V20 as usize]) as *mut *mut IAssemblyCache,
            0 as DWORD,
        );
    }
    if !(*package).hfusion40.is_null() && (*package).cache_net[CLR_VERSION_V40 as usize].is_null() {
        pCreateAssemblyCache = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
            ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress((*package).hfusion40 as HINSTANCE, b"CreateAssemblyCache\0" as *const u8 as LPCSTR),
            ),
        );
        pCreateAssemblyCache(
            (&raw mut (*package).cache_net[CLR_VERSION_V40 as usize]) as *mut *mut IAssemblyCache,
            0 as DWORD,
        );
        (*package).pCreateAssemblyNameObject = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
            ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress((*package).hfusion40 as HINSTANCE, b"CreateAssemblyNameObject\0" as *const u8 as LPCSTR),
            ),
        );
        (*package).pCreateAssemblyEnum = ::core::mem::transmute::<*mut ::core::ffi::c_void, _>(
            ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress((*package).hfusion40 as HINSTANCE, b"CreateAssemblyEnum\0" as *const u8 as LPCSTR),
            ),
        );
    }
    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn msi_destroy_assembly_caches(package: *mut MSIPACKAGE) {
    let mut i: UINT;
    if !(*package).cache_sxs.is_null() {
        IAssemblyCache_Release((*package).cache_sxs);
        (*package).cache_sxs = core::ptr::null_mut();
    }
    i = 0 as UINT;
    while i < CLR_VERSION_MAX as UINT {
        if !(*package).cache_net[i as usize].is_null() {
            IAssemblyCache_Release((*package).cache_net[i as usize]);
            (*package).cache_net[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    (*package).pGetFileVersion = None;
    (*package).pCreateAssemblyNameObject = None;
    (*package).pCreateAssemblyEnum = None;
    FreeLibrary((*package).hfusion10);
    FreeLibrary((*package).hfusion11);
    FreeLibrary((*package).hfusion20);
    FreeLibrary((*package).hfusion40);
    FreeLibrary((*package).hmscoree);
    (*package).hfusion10 = core::ptr::null_mut();
    (*package).hfusion11 = core::ptr::null_mut();
    (*package).hfusion20 = core::ptr::null_mut();
    (*package).hfusion40 = core::ptr::null_mut();
    (*package).hmscoree = core::ptr::null_mut();
}

unsafe extern "C" fn get_assembly_record(package: *mut MSIPACKAGE, comp: *const WCHAR) -> *mut MSIRECORD {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT = 0;

    r = MSI_OpenQuery((*package).db, core::ptr::addr_of_mut!(view), RUSTCONV_WSTR_6C579D99B758.as_ptr(), comp);
    if r != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    r = MSI_ViewExecute(view, core::ptr::null_mut());
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return core::ptr::null_mut();
    }
    r = MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec));
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return core::ptr::null_mut();
    }
    if (MSI_RecordGetString(rec, 4)).is_null() {
        TRACE!("component is a global assembly\n");
    }

    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rec;
}

unsafe extern "C" fn get_assembly_name_attribute(rec: *mut MSIRECORD, param: LPVOID) -> UINT {
    let name: *mut assembly_name = param as *mut assembly_name;
    let attr: *const WCHAR = MSI_RecordGetString(rec, 2 as UINT);
    let value: *const WCHAR = MSI_RecordGetString(rec, 3 as UINT);
    let mut len: core::ffi::c_int = lstrlenW(RUSTCONV_WSTR_7E95E8427FF4.as_ptr())
        + lstrlenW(attr as LPCWSTR)
        + lstrlenW(value as LPCWSTR);

    *(*name).attrs.offset((*name).index as isize) =
        malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()))
            as *mut WCHAR;
    if (*(*name).attrs.offset((*name).index as isize)).is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    if wcsicmp(attr as *const u16, RUSTCONV_WSTR_9773654AA6CF.as_ptr()) == 0 {
        let fresh16 = (*name).index;
        (*name).index = (*name).index.wrapping_add(1);
        lstrcpyW(
            *(*name).attrs.offset(fresh16 as isize) as LPWSTR,
            value as LPCWSTR,
        );
    } else {
        let fresh17 = (*name).index;
        (*name).index = (*name).index.wrapping_add(1);
        swprintf(
            *(*name).attrs.offset(fresh17 as isize) as *mut u16,
            len as usize,
            RUSTCONV_WSTR_7E95E8427FF4.as_ptr(),
            attr,
            value,
        );
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_assembly_display_name(
    db: *mut MSIDATABASE,
    comp: *const WCHAR,
    assembly: *mut MSIASSEMBLY,
) -> *mut WCHAR {
    let mut name: assembly_name = assembly_name {
        count: 0,
        index: 0,
        attrs: core::ptr::null_mut(),
    };
    let mut display_name: *mut WCHAR = core::ptr::null_mut();
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut len: ::core::ffi::c_int = 0;

    r = MSI_OpenQuery(
        db,
        core::ptr::addr_of_mut!(view),
        RUSTCONV_WSTR_D4FC9152F41D.as_ptr(),
        comp,
    );
    if r != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    name.count = 0;
    name.index = 0;
    name.attrs = core::ptr::null_mut();
    MSI_IterateRecords(
        view,
        core::ptr::addr_of_mut!(name.count),
        None,
        core::ptr::null_mut(),
    );

    'done: {
        if name.count == 0 {
            break 'done;
        }

        name.attrs = malloc(
            (name.count as size_t).wrapping_mul(::core::mem::size_of::<*mut WCHAR>() as size_t),
        ) as *mut *mut WCHAR;
        if name.attrs.is_null() {
            break 'done;
        }

        MSI_IterateRecords(
            view,
            core::ptr::null_mut::<DWORD>(),
            Some(
                get_assembly_name_attribute
                    as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT,
            ),
            core::ptr::addr_of_mut!(name) as LPVOID,
        );

        len = 0;
        i = 0;
        while (i as DWORD) < name.count {
            len += lstrlenW(*name.attrs.offset(i as isize) as LPCWSTR)
                + 1;
            i = i.wrapping_add(1);
        }

        display_name = malloc(
            ((len + 1) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if !display_name.is_null() {
            *display_name.offset(0 as isize) = 0;
            i = 0;
            while (i as DWORD) < name.count {
                lstrcatW(display_name, *name.attrs.offset(i as isize) as LPCWSTR);
                if (i as DWORD) < name.count.wrapping_sub(1 as DWORD) {
                    lstrcatW(display_name, RUSTCONV_WSTR_32434DC5B0F7.as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    if !name.attrs.is_null() {
        i = 0;
        while (i as DWORD) < name.count {
            free(*name.attrs.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free(name.attrs as *mut ::core::ffi::c_void);
    }
    return display_name;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_assembly_path(package: *mut MSIPACKAGE, displayname: *const WCHAR) -> *mut WCHAR {
    let mut hr: HRESULT;
    let mut info: ASSEMBLY_INFO = core::mem::zeroed();
    let mut cache: *mut IAssemblyCache;

    if init_assembly_caches(package) == 0 {
        return core::ptr::null_mut();
    }
    cache = (*package).cache_net[CLR_VERSION_V40 as usize];
    if cache.is_null() {
        return core::ptr::null_mut();
    }

    memset(
        core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<ASSEMBLY_INFO>() as usize,
    );
    info.cbAssemblyInfo = core::mem::size_of::<ASSEMBLY_INFO>() as ULONG;
    hr = IAssemblyCache_QueryAssemblyInfo(
        cache,
        0 as DWORD,
        displayname as LPCWSTR,
        core::ptr::addr_of_mut!(info),
    );
    if hr != E_NOT_SUFFICIENT_BUFFER as HRESULT {
        return core::ptr::null_mut();
    }

    info.pszCurrentAssemblyPathBuf =
        malloc((info.cchBuf as usize).wrapping_mul(core::mem::size_of::<WCHAR>()))
            as *mut WCHAR;
    if info.pszCurrentAssemblyPathBuf.is_null() {
        return core::ptr::null_mut();
    }

    hr = IAssemblyCache_QueryAssemblyInfo(
        cache,
        0 as DWORD,
        displayname as LPCWSTR,
        core::ptr::addr_of_mut!(info),
    );
    if hr < 0 as HRESULT {
        free(info.pszCurrentAssemblyPathBuf as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    info.pszCurrentAssemblyPathBuf
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_assembly_enum(package: *mut MSIPACKAGE, displayname: *const WCHAR) -> *mut IAssemblyEnum {
    let mut hr: HRESULT = 0;
    let mut name: *mut IAssemblyName = core::ptr::null_mut();
    let mut ret: *mut IAssemblyEnum = core::ptr::null_mut();
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;

    if init_assembly_caches(package) == 0
        || (*package).pCreateAssemblyNameObject.is_none()
        || (*package).pCreateAssemblyEnum.is_none()
    {
        return core::ptr::null_mut();
    }

    hr = (*package).pCreateAssemblyNameObject.unwrap_unchecked()(
        core::ptr::addr_of_mut!(name),
        displayname,
        CANOF_PARSE_DISPLAY_NAME as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return core::ptr::null_mut();
    }

    hr = IAssemblyName_GetName(
        name,
        core::ptr::addr_of_mut!(len),
        core::ptr::null_mut(),
    );
    if hr != E_NOT_SUFFICIENT_BUFFER || {
        str = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        str.is_null()
    } {
        IAssemblyName_Release(name);
        return core::ptr::null_mut();
    }

    hr = IAssemblyName_GetName(name, core::ptr::addr_of_mut!(len), str);
    IAssemblyName_Release(name);
    if hr < 0 {
        free(str as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    hr = (*package).pCreateAssemblyNameObject.unwrap_unchecked()(
        core::ptr::addr_of_mut!(name),
        str,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    free(str as *mut core::ffi::c_void);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    hr = (*package).pCreateAssemblyEnum.unwrap_unchecked()(
        core::ptr::addr_of_mut!(ret),
        core::ptr::null_mut(),
        name,
        ASM_CACHE_GAC as DWORD,
        core::ptr::null_mut(),
    );
    IAssemblyName_Release(name);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_load_assembly(package: *mut MSIPACKAGE, comp: *mut MSICOMPONENT) -> *mut MSIASSEMBLY {
    let mut rec: *mut MSIRECORD;
    let mut a: *mut MSIASSEMBLY;

    rec = get_assembly_record(package, (*comp).Component as *const WCHAR);
    if rec.is_null() {
        return core::ptr::null_mut();
    }
    a = calloc(1, (core::mem::size_of::<MSIASSEMBLY>()) as _) as *mut MSIASSEMBLY;
    if a.is_null() {
        msiobj_release(&raw mut (*rec).hdr);
        return core::ptr::null_mut();
    }
    (*a).feature = wcsdup(MSI_RecordGetString(rec, 2) as *const wchar_t) as LPWSTR;

    (*a).manifest = wcsdup(MSI_RecordGetString(rec, 3) as *const wchar_t) as LPWSTR;

    (*a).application = wcsdup(MSI_RecordGetString(rec, 4) as *const wchar_t) as LPWSTR;

    (*a).attributes = MSI_RecordGetInteger(rec, 5) as DWORD;

    (*a).display_name = get_assembly_display_name((*package).db, (*comp).Component as *const WCHAR, a) as LPWSTR;
    if (*a).display_name.is_null() {
        WARN!("can't get display name\n");
        msiobj_release(&raw mut (*rec).hdr);
        free((*a).feature as *mut core::ffi::c_void);
        free((*a).manifest as *mut core::ffi::c_void);
        free((*a).application as *mut core::ffi::c_void);
        free(a as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    msiobj_release(&raw mut (*rec).hdr);
    return a;
}

unsafe extern "C" fn get_clr_version(
    mut package: *mut MSIPACKAGE,
    mut filename: *const WCHAR,
) -> clr_version {
    let mut len: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut version: clr_version = CLR_VERSION_V11;
    let mut strW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if (*package).pGetFileVersion.is_none() {
        return CLR_VERSION_V10;
    }
    hr = (*package)
        .pGetFileVersion
        .unwrap_unchecked()(
        filename,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
        &raw mut len,
    );
    if hr != E_NOT_SUFFICIENT_BUFFER {
        return CLR_VERSION_V11;
    }
    strW = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if !strW.is_null() {
        hr = (*package)
            .pGetFileVersion
            .unwrap_unchecked()(filename, strW, len, &raw mut len);
        if hr == S_OK {
            let mut i: UINT = 0;
            i = 0 as UINT;
            while i < CLR_VERSION_MAX as UINT {
                if wcscmp(strW, clr_version[i as usize]) == 0 {
                    version = i as clr_version;
                }
                i = i.wrapping_add(1);
            }
        }
        free(strW as *mut ::core::ffi::c_void);
    }
    return version;
}
#[no_mangle]
pub unsafe extern "C" fn msi_install_assembly(package: *mut MSIPACKAGE, comp: *mut MSICOMPONENT) -> UINT {
    let mut hr: HRESULT;
    let mut manifest: *const WCHAR;
    let mut cache: *mut IAssemblyCache;
    let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut();

    // C: if (!init_assembly_caches(..)). `!` on the int BOOL was a bitwise not: always true.
    if init_assembly_caches(package) == 0 {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if !(*(*comp).assembly).feature.is_null() {
        feature = msi_get_loaded_feature(package, (*(*comp).assembly).feature as *const WCHAR);
    }

    if !(*assembly).application.is_null() {
        if !feature.is_null() {
            (*feature).Action = INSTALLSTATE_LOCAL;
        }
        return ERROR_SUCCESS as UINT;
    }

    if (*assembly).attributes == msidbAssemblyAttributesWin32 as DWORD {
        if (*assembly).manifest.is_null() {
            WARN!("no manifest\n");
            return ERROR_FUNCTION_FAILED as UINT;
        }
        manifest = (*msi_get_loaded_file(package, (*assembly).manifest as *const WCHAR)).TargetPath
            as *const WCHAR;
        cache = (*package).cache_sxs;
    } else {
        manifest = (*msi_get_loaded_file(package, (*comp).KeyPath as *const WCHAR)).TargetPath
            as *const WCHAR;
        cache = (*package).cache_net[get_clr_version(package, manifest) as usize];
        if cache.is_null() {
            return ERROR_SUCCESS as UINT;
        }
    }

    hr = IAssemblyCache_InstallAssembly(cache, 0, manifest, core::ptr::null());
    if hr != S_OK {
        ERR!(
            "failed to install assembly %s (%#lx)\n",
            debugstr_w(manifest),
            hr
        );
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if !feature.is_null() {
        (*feature).Action = INSTALLSTATE_LOCAL;
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_uninstall_assembly(mut package: *mut MSIPACKAGE, mut comp: *mut MSICOMPONENT) -> UINT {
    let mut hr: HRESULT = 0;
    let mut cache: *mut IAssemblyCache = core::ptr::null_mut::<IAssemblyCache>();
    let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();

    if init_assembly_caches(package) == 0 {
        return ERROR_FUNCTION_FAILED;
    }

    if !(*(*comp).assembly).feature.is_null() {
        feature = msi_get_loaded_feature(package, (*(*comp).assembly).feature as *const WCHAR);
    }

    if !(*assembly).application.is_null() {
        if !feature.is_null() {
            (*feature).Action = INSTALLSTATE_ABSENT;
        }
        return ERROR_SUCCESS;
    }

    if (*assembly).attributes == msidbAssemblyAttributesWin32 {
        cache = (*package).cache_sxs;
        hr = IAssemblyCache_UninstallAssembly(
            cache,
            0,
            (*assembly).display_name as LPCWSTR,
            core::ptr::null::<FUSION_INSTALL_REFERENCE>(),
            core::ptr::null_mut::<ULONG>(),
        );
        if hr < 0 {
            WARN!("failed to uninstall assembly %#lx\n", hr);
        }
    } else {
        let mut i: u32 = 0;
        i = 0;
        while i < CLR_VERSION_MAX {
            if !((*assembly).clr_version[i as usize] == 0) {
                cache = (*package).cache_net[i as usize];
                if !cache.is_null() {
                    hr = IAssemblyCache_UninstallAssembly(
                        cache,
                        0,
                        (*assembly).display_name as LPCWSTR,
                        core::ptr::null::<FUSION_INSTALL_REFERENCE>(),
                        core::ptr::null_mut::<ULONG>(),
                    );
                    if hr < 0 {
                        WARN!("failed to uninstall assembly %#lx\n", hr);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }

    if !feature.is_null() {
        (*feature).Action = INSTALLSTATE_ABSENT;
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn build_local_assembly_path(filename: *const WCHAR) -> *mut WCHAR {
    let mut i: UINT = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    ret = malloc(
        (wcslen(filename) as usize + 1)
            * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while *filename.offset(i as isize) != 0 {
        if *filename.offset(i as isize) == '\\' as WCHAR || *filename.offset(i as isize) == '/' as WCHAR {
            *ret.offset(i as isize) = '|' as WCHAR;
        } else {
            *ret.offset(i as isize) = *filename.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    *ret.offset(i as isize) = 0 as WCHAR;
    return ret;
}

unsafe extern "C" fn open_assemblies_key(
    mut context: UINT,
    mut win32: BOOL,
    mut hkey: *mut HKEY,
) -> LONG {
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *const u16 = core::ptr::null();
    if context == MSIINSTALLCONTEXT_MACHINE {
        root = HKEY_CLASSES_ROOT;
        if win32 != 0 {
            path = RUSTCONV_WSTR_5842F9B403C0.as_ptr();
        } else {
            path = RUSTCONV_WSTR_805E45FC9925.as_ptr();
        }
    } else {
        root = HKEY_CURRENT_USER;
        if win32 != 0 {
            path = RUSTCONV_WSTR_8787715B70EF.as_ptr();
        } else {
            path = RUSTCONV_WSTR_2DFBBF5C3AD0.as_ptr();
        }
    }
    return RegCreateKeyW(root, path, hkey as *mut HKEY) as LONG;
}

unsafe extern "C" fn open_local_assembly_key(context: UINT, win32: BOOL, filename: *const WCHAR, hkey: *mut HKEY) -> LONG {
    let mut res: LONG;
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *mut WCHAR;

    path = build_local_assembly_path(filename);
    if path.is_null() {
        return ERROR_OUTOFMEMORY as LONG;
    }

    res = open_assemblies_key(context, win32, core::ptr::addr_of_mut!(root));
    if res != 0 {
        free(path as *mut core::ffi::c_void);
        return res;
    }
    res = RegCreateKeyW(root, path as *const WCHAR, hkey) as LONG;
    RegCloseKey(root);
    free(path as *mut core::ffi::c_void);
    return res;
}

unsafe extern "C" fn delete_local_assembly_key(mut context: UINT, mut win32: BOOL, mut filename: *const WCHAR) -> LONG {
    let mut res: LONG;
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *mut WCHAR;

    path = build_local_assembly_path(filename);
    if path.is_null() {
        return ERROR_OUTOFMEMORY as LONG;
    }

    res = open_assemblies_key(context, win32, core::ptr::addr_of_mut!(root));
    if res != 0 {
        free(path as *mut ::core::ffi::c_void);
        return res;
    }
    res = RegDeleteKeyW(root, path as *const WCHAR) as LONG;
    RegCloseKey(root);
    free(path as *mut ::core::ffi::c_void);
    return res;
}

unsafe extern "C" fn open_global_assembly_key(
    mut context: UINT,
    mut win32: BOOL,
    mut hkey: *mut HKEY,
) -> LONG {
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *const WCHAR = core::ptr::null();
    if context == MSIINSTALLCONTEXT_MACHINE {
        root = HKEY_CLASSES_ROOT;
        if win32 != 0 {
            path = RUSTCONV_WSTR_07133D0D3B1D.as_ptr();
        } else {
            path = RUSTCONV_WSTR_5BD25A4C97C7.as_ptr();
        }
    } else {
        root = HKEY_CURRENT_USER;
        if win32 != 0 {
            path = RUSTCONV_WSTR_FDAEA842648D.as_ptr();
        } else {
            path = RUSTCONV_WSTR_C5AACCF045AB.as_ptr();
        }
    }
    return RegCreateKeyW(root, path, hkey as PHKEY) as LONG;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_MsiPublishAssemblies(mut package: *mut MSIPACKAGE) -> UINT {
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();

    if (*package).script as i32 == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_C27AFAFE4601.as_ptr());
    }

    comp = ((*package).components.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSICOMPONENT, entry) as isize))
        as *mut MSICOMPONENT;
    while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*package).components) {
        'body: {
            let mut res: LONG = 0;
            let mut hkey: HKEY = core::ptr::null_mut();
            let mut guid: GUID = core::mem::zeroed();
            let mut size: DWORD = 0;
            let mut buffer: [WCHAR; 43] = [0; 43];
            let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
            let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
            let mut win32: BOOL = 0;

            if assembly.is_null() || (*comp).ComponentId.is_null() {
                break 'body;
            }

            (*comp).Action = msi_get_component_action(package, comp);
            if (*comp).Action as i32 != INSTALLSTATE_LOCAL {
                break 'body;
            }

            CLSIDFromString((*package).ProductCode as LPCOLESTR, core::ptr::addr_of_mut!(guid));
            encode_base85_guid(
                core::ptr::addr_of_mut!(guid),
                addr_of_mut!(buffer) as *mut WCHAR,
            );
            buffer[20 as usize] = '>' as WCHAR;
            CLSIDFromString((*comp).ComponentId as LPCOLESTR, core::ptr::addr_of_mut!(guid));
            encode_base85_guid(
                core::ptr::addr_of_mut!(guid),
                (addr_of_mut!(buffer) as *mut WCHAR).offset(21 as isize),
            );
            buffer[42 as usize] = 0 as WCHAR;

            win32 = ((*assembly).attributes & msidbAssemblyAttributesWin32) as BOOL;
            if !(*assembly).application.is_null() {
                let mut file: *mut MSIFILE =
                    msi_get_loaded_file(package, (*assembly).application);
                if file.is_null() {
                    WARN!(
                        "no matching file %s for local assembly\n",
                        debugstr_w((*assembly).application as *const WCHAR)
                    );
                    break 'body;
                }
                res = open_local_assembly_key(
                    (*package).Context as UINT,
                    win32,
                    (*file).TargetPath as *const WCHAR,
                    core::ptr::addr_of_mut!(hkey),
                );
                if res != 0 {
                    WARN!("failed to open local assembly key %ld\n", res);
                    return ERROR_FUNCTION_FAILED;
                }
            } else {
                res = open_global_assembly_key(
                    (*package).Context as UINT,
                    win32,
                    core::ptr::addr_of_mut!(hkey),
                );
                if res != 0 {
                    WARN!("failed to open global assembly key %ld\n", res);
                    return ERROR_FUNCTION_FAILED;
                }
            }

            size = ::core::mem::size_of::<[WCHAR; 43]>() as DWORD;
            res = RegSetValueExW(
                hkey,
                (*assembly).display_name as LPCWSTR,
                0 as DWORD,
                REG_MULTI_SZ as DWORD,
                addr_of_mut!(buffer) as *mut WCHAR as *const BYTE,
                size,
            ) as LONG;
            if res != 0 {
                WARN!("failed to set assembly value %ld\n", res);
            }
            RegCloseKey(hkey);

            uirow = MSI_CreateRecord(2);
            MSI_RecordSetStringW(uirow, 2, (*assembly).display_name as LPCWSTR);
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }
        comp = ((*comp).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSICOMPONENT, entry) as isize))
            as *mut MSICOMPONENT;
    }
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_MsiUnpublishAssemblies(mut package: *mut MSIPACKAGE) -> UINT {
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_135203996591.as_ptr());
    }
    comp = ((*package).components.next as *mut u8).offset(
        -(core::mem::offset_of!(MSICOMPONENT, entry) as isize),
    ) as *mut MSICOMPONENT;
    while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*package).components) {
        let mut res: LONG = 0;
        let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
        let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
        let mut win32: BOOL = 0;
        if !(assembly.is_null() || (*comp).ComponentId.is_null()) {
            (*comp).Action = msi_get_component_action(package, comp);
            if (*comp).Action == INSTALLSTATE_ABSENT {
                win32 = (((*assembly).attributes & msidbAssemblyAttributesWin32 as DWORD) != 0) as BOOL;
                let mut do_ui: bool = true;
                if !(*assembly).application.is_null() {
                    let mut file: *mut MSIFILE =
                        msi_get_loaded_file(package, (*assembly).application);
                    if file.is_null() {
                        WARN!(
                            b"no matching file %s for local assembly\n\0".as_ptr() as *const ::core::ffi::c_char,
                            debugstr_w((*assembly).application)
                        );
                        do_ui = false;
                    } else {
                        res = delete_local_assembly_key(
                            (*package).Context as UINT,
                            win32,
                            (*file).TargetPath as *const WCHAR,
                        );
                        if res != 0 {
                            WARN!(
                                b"failed to delete local assembly key %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
                                res
                            );
                        }
                    }
                } else {
                    let mut hkey: HKEY = core::ptr::null_mut();
                    res = open_global_assembly_key(
                        (*package).Context as UINT,
                        win32,
                        core::ptr::addr_of_mut!(hkey),
                    );
                    if res != 0 {
                        WARN!(
                            b"failed to delete global assembly key %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
                            res
                        );
                    } else {
                        res = RegDeleteValueW(hkey, (*assembly).display_name as LPCWSTR) as LONG;
                        if res != 0 {
                            WARN!(
                                b"failed to delete global assembly value %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
                                res
                            );
                        }
                        RegCloseKey(hkey);
                    }
                }
                if do_ui {
                    uirow = MSI_CreateRecord(2);
                    MSI_RecordSetStringW(uirow, 2, (*assembly).display_name as LPCWSTR);
                    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
                    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
                }
            }
        }
        comp = ((*comp).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSICOMPONENT, entry) as isize),
        ) as *mut MSICOMPONENT;
    }
    return ERROR_SUCCESS;
}
