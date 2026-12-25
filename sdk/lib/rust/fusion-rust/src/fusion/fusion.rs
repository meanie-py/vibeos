use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    fn GetWindowsDirectoryW(lpBuffer: *mut u16, uSize: UINT) -> UINT;
    fn lstrcpyW(lpString1: *mut u16, lpString2: *const u16) -> *mut u16;
}
// No local `swprintf`: the prelude's is `#[link_name = "_snwprintf"]`. The C's four-argument
// swprintf is a header inline over _vsnwprintf; msvcrt EXPORTS `swprintf` as the legacy
// (buf, fmt, ...), so a local import of it took MAX_PATH as the format pointer and
// GetCachePath faulted reading 0x104 (Wine's fusion suite, the `fusion` subtest).

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
// WINAPI in the C, so "system": as "C" the i386 caller did not expect mscoree's stdcall
// GetCORVersion to pop its 12 bytes, ESP came back 12 off, and a later `ret` jumped into the
// stack (Wine's fusion suite, the `fusion` subtest: c0000005 at an EIP inside the stack, i386
// only; the calling conventions are one on x64 and arm64).
static mut pGetCORVersion: Option<unsafe extern "system" fn(LPWSTR, DWORD, *mut DWORD) -> HRESULT> =
    None;

// #define COBJMACROS (no value; COM object macros are inlined by the functions)

// WINE_DEFAULT_DEBUG_CHANNEL(fusion): debug channel "fusion" (use DPRINT macros)

#[no_mangle]
pub unsafe extern "system" fn InitializeFusion() -> HRESULT {
    // FIXME("\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn ClearDownloadCache() -> HRESULT {
    // FIXME("stub!\n");
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CopyPDBs(unknown: *mut core::ffi::c_void) -> HRESULT {
    // FIXME("(%p) stub!\n", unknown);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CreateInstallReferenceEnum(
    ppRefEnum: *mut *mut IInstallReferenceEnum,
    pName: *mut IAssemblyName,
    dwFlags: DWORD,
    pvReserved: LPVOID,
) -> HRESULT {
    // FIXME("(%p, %p, %08lx, %p) stub!\n", ppRefEnum, pName, dwFlags, pvReserved);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CreateApplicationContext(
    name: *mut IAssemblyName,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%p, %p\n", name, ctx);
    E_NOTIMPL
}

unsafe extern "C" fn get_corversion(mut version: LPWSTR, mut size: DWORD) -> HRESULT {
    let mut hmscoree: HMODULE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut len: DWORD = 0;
    hmscoree = LoadLibraryA(b"mscoree.dll\0".as_ptr() as *const i8) as HMODULE;
    if hmscoree.is_null() {
        return E_FAIL;
    }
    pGetCORVersion = core::mem::transmute(GetProcAddress(
        hmscoree as HINSTANCE,
        b"GetCORVersion\0".as_ptr() as *const i8,
    ));
    if pGetCORVersion.is_none() {
        hr = E_FAIL;
    } else {
        hr = pGetCORVersion.unwrap_unchecked()(
            version,
            size,
            core::ptr::addr_of_mut!(len),
        );
    }
    FreeLibrary(hmscoree);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GetCachePath(
    dwCacheFlags: ASM_CACHE_FLAGS,
    pwzCachePath: LPWSTR,
    pcchPath: PDWORD,
) -> HRESULT {
    static assembly: [u16; 10] = [0x005Cu16, 0x0061, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x0000];
    static gac: [u16; 5] = [0x005Cu16, 0x0047, 0x0041, 0x0043, 0x0000];
    static nativeimg: [u16; 14] = [
    0x004Eu16, 0x0061, 0x0074, 0x0069, 0x0076, 0x0065, 0x0049, 0x006D, 0x0061, 0x0067,
    0x0065, 0x0073, 0x005F, 0x0000,
];
    static dotnet: [u16; 15] = [
    0x005Cu16, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074,
    0x002E, 0x004E, 0x0045, 0x0054, 0x0000,
];
    // "%s\\%s\\%s%s_64" on Win64, "..._32" otherwise, as the C's #ifdef _WIN64 has it: the
    // translation kept only the 64-bit row, so i386 named the wrong ZAP directory.
    #[cfg(target_pointer_width = "64")]
    static zapfmt: [u16; 14] = [
    0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x0025, 0x0073,
    0x005F, 0x0036, 0x0034, 0x0000,
];
    #[cfg(target_pointer_width = "32")]
    static zapfmt: [u16; 14] = [
    0x0025u16, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x0025, 0x0073,
    0x005F, 0x0033, 0x0032, 0x0000,
];
    let mut path: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut windir: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut version: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut len: DWORD = 0;
    let mut hr: HRESULT = S_OK;

    if pcchPath.is_null() {
        return E_INVALIDARG;
    }

    len = GetWindowsDirectoryW(&raw mut windir as LPWSTR, MAX_PATH as UINT) as DWORD;
    lstrcpyW(&raw mut path as LPWSTR, &raw mut windir as *mut u16 as LPCWSTR);

    match dwCacheFlags as u32 {
        ASM_CACHE_ZAP => {
            hr = get_corversion(&raw mut version as LPWSTR, MAX_PATH as DWORD);
            if hr < 0 {
                return hr;
            }

            len = swprintf(
                &raw mut path as *mut u16,
                (ARRAY_SIZE!(path)) as _,
                &raw const zapfmt as *const u16,
                &raw mut windir as *mut u16,
                (&raw const assembly as *const u16).offset(1 as isize),
                &raw const nativeimg as *const u16,
                &raw mut version as *mut u16,
            ) as DWORD;
        }
        ASM_CACHE_GAC => {
            lstrcpyW(
                (&raw mut path as *mut u16).offset(len as isize),
                &raw const assembly as LPCWSTR,
            );
            len = len.wrapping_add((ARRAY_SIZE!(assembly) - 1) as DWORD);
            lstrcpyW(
                (&raw mut path as *mut u16).offset(len as isize),
                &raw const gac as LPCWSTR,
            );
            len = len.wrapping_add((ARRAY_SIZE!(gac) - 1) as DWORD);
        }
        ASM_CACHE_DOWNLOAD => {
            return E_FAIL;
        }
        ASM_CACHE_ROOT => {
            lstrcpyW(
                (&raw mut path as *mut u16).offset(len as isize),
                &raw const assembly as LPCWSTR,
            );
            len = len.wrapping_add((ARRAY_SIZE!(assembly) - 1) as DWORD);
        }
        ASM_CACHE_ROOT_EX => {
            lstrcpyW(
                (&raw mut path as *mut u16).offset(len as isize),
                &raw const dotnet as LPCWSTR,
            );
            len = len.wrapping_add((ARRAY_SIZE!(dotnet) - 1) as DWORD);
            lstrcpyW(
                (&raw mut path as *mut u16).offset(len as isize),
                &raw const assembly as LPCWSTR,
            );
            len = len.wrapping_add((ARRAY_SIZE!(assembly) - 1) as DWORD);
        }
        _ => {
            return E_INVALIDARG;
        }
    }

    len = len.wrapping_add(1);
    if *pcchPath <= len || pwzCachePath.is_null() {
        hr = E_NOT_SUFFICIENT_BUFFER;
    } else if !pwzCachePath.is_null() {
        lstrcpyW(pwzCachePath, &raw mut path as *mut u16 as LPCWSTR);
    }

    *pcchPath = len;
    return hr;
}
