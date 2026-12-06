use crate::msi::registry::MSIREG_OpenPatchesKey;
use crate::msi::registry::MSIREG_OpenProductKey;
use crate::msi::registry::MSIREG_OpenUserPatchesKey;
use crate::msi::registry::msi_reg_set_val_str;
use crate::msi::registry::squash_guid;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B50EE03BAE6: [u16; 13] = [
    0x004Du16, 0x0065, 0x0064, 0x0069, 0x0061, 0x0050, 0x0061, 0x0063, 0x006B, 0x0061,
    0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_2DAEDBB54EA7: [u16; 9] = [0x0025u16, 0x0063, 0x003B, 0x0025, 0x0064, 0x003B, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_467EAFCD7DAA: [u16; 4] = [0x004Eu16, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_60864AAE2645: [u16; 2] = [0x0031u16, 0x0000];
pub static RUSTCONV_WSTR_61AC7246B1FC: [u16; 4] = [0x0023u16, 0x0025, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_A2200A5F3696: [u16; 11] = [
    0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x004C, 0x0069, 0x0073, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_A529AACC86FC: [u16; 6] = [0x004Du16, 0x0065, 0x0064, 0x0069, 0x0061, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_AB04297BDC11: [u16; 4] = [0x0055u16, 0x0052, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_BCE941D196C2: [u16; 2] = [0x002Fu16, 0x0000];
pub static RUSTCONV_WSTR_C53F1704ADF8: [u16; 2] = [0x003Bu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static mut INSTALLPROPERTY_PACKAGENAMEW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LASTUSEDSOURCEW: [WCHAR; 15] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LASTUSEDTYPEW: [WCHAR; 13] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_MEDIAPACKAGEPATHW: [WCHAR; 17] = [
    'M' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_DISKPROMPTW: [WCHAR; 11] = [
    'D' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

// #define COBJMACROS  (empty object-like macro, no Rust declaration needed)
// WINE_DEFAULT_DEBUG_CHANNEL(msi)  (debug channel registration macro, channel "msi")

#[repr(C)]
pub struct media_info {
    pub entry: list,
    pub path: LPWSTR,
    pub szIndex: [u16; 10],
    pub index: u32,
}

unsafe extern "C" fn OpenSourceKey(
    szProduct: LPCWSTR,
    key: *mut HKEY,
    dwOptions: DWORD,
    context: MSIINSTALLCONTEXT,
    create: BOOL,
) -> UINT {
    let mut rootkey: HKEY = core::ptr::null_mut();
    let mut rc: UINT = ERROR_FUNCTION_FAILED;

    if context == MSIINSTALLCONTEXT_USERUNMANAGED {
        if (dwOptions & MSICODE_PATCH) != 0 {
            rc = MSIREG_OpenUserPatchesKey(szProduct, &raw mut rootkey, create);
        } else {
            rc = MSIREG_OpenProductKey(szProduct, core::ptr::null(), context, &raw mut rootkey, create);
        }
    } else if context == MSIINSTALLCONTEXT_USERMANAGED {
        if (dwOptions & MSICODE_PATCH) != 0 {
            rc = MSIREG_OpenUserPatchesKey(szProduct, &raw mut rootkey, create);
        } else {
            rc = MSIREG_OpenProductKey(szProduct, core::ptr::null(), context, &raw mut rootkey, create);
        }
    } else if context == MSIINSTALLCONTEXT_MACHINE {
        if (dwOptions & MSICODE_PATCH) != 0 {
            rc = MSIREG_OpenPatchesKey(szProduct, &raw mut rootkey, create);
        } else {
            rc = MSIREG_OpenProductKey(szProduct, core::ptr::null(), context, &raw mut rootkey, create);
        }
    }

    if rc != ERROR_SUCCESS {
        if (dwOptions & MSICODE_PATCH) != 0 {
            return ERROR_UNKNOWN_PATCH;
        } else {
            return ERROR_UNKNOWN_PRODUCT;
        }
    }

    if create != 0 {
        rc = (RegCreateKeyW(rootkey, RUSTCONV_WSTR_A2200A5F3696.as_ptr(), key)) as UINT;
    } else {
        rc = (RegOpenKeyW(rootkey, RUSTCONV_WSTR_A2200A5F3696.as_ptr(), key)) as UINT;
        if rc != ERROR_SUCCESS {
            rc = ERROR_BAD_CONFIGURATION;
        }
    }
    RegCloseKey(rootkey);

    return rc;
}

unsafe extern "C" fn OpenMediaSubkey(
    mut rootkey: HKEY,
    mut key: *mut HKEY,
    mut create: BOOL,
) -> UINT {
    let mut rc: UINT = 0;
    if create != 0 {
        rc = RegCreateKeyW(rootkey, RUSTCONV_WSTR_A529AACC86FC.as_ptr() as LPCWSTR, key as PHKEY) as UINT;
    } else {
        rc = RegOpenKeyW(rootkey, RUSTCONV_WSTR_A529AACC86FC.as_ptr() as LPCWSTR, key as PHKEY) as UINT;
    }
    return rc;
}

unsafe extern "C" fn OpenNetworkSubkey(rootkey: HKEY, key: *mut HKEY, create: BOOL) -> UINT {
    let mut rc: UINT;

    if create != 0 {
        rc = (RegCreateKeyW(rootkey, RUSTCONV_WSTR_467EAFCD7DAA.as_ptr(), key)) as UINT;
    } else {
        rc = (RegOpenKeyW(rootkey, RUSTCONV_WSTR_467EAFCD7DAA.as_ptr(), key)) as UINT;
    }

    return rc;
}

unsafe extern "C" fn OpenURLSubkey(mut rootkey: HKEY, mut key: *mut HKEY, mut create: BOOL) -> UINT {
    let mut rc: UINT;
    if create != 0 {
        rc = RegCreateKeyW(rootkey, RUSTCONV_WSTR_AB04297BDC11.as_ptr() as LPCWSTR, key as PHKEY) as UINT;
    } else {
        rc = RegOpenKeyW(rootkey, RUSTCONV_WSTR_AB04297BDC11.as_ptr() as LPCWSTR, key as PHKEY) as UINT;
    }
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListEnumMediaDisksA(
    szProductCodeOrPatchCode: *const core::ffi::c_char,
    szUserSid: *const core::ffi::c_char,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    dwIndex: DWORD,
    pdwDiskId: *mut DWORD,
    szVolumeLabel: *mut core::ffi::c_char,
    pcchVolumeLabel: *mut DWORD,
    szDiskPrompt: *mut core::ffi::c_char,
    pcchDiskPrompt: *mut DWORD,
) -> UINT {
    let mut product: *mut WCHAR = core::ptr::null_mut();
    let mut usersid: *mut WCHAR = core::ptr::null_mut();
    let mut volume: *mut WCHAR = core::ptr::null_mut();
    let mut prompt: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT = ERROR_INVALID_PARAMETER;

    if !szDiskPrompt.is_null() && pcchDiskPrompt.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if !szProductCodeOrPatchCode.is_null() {
        product = strdupAtoW(szProductCodeOrPatchCode as LPCSTR) as *mut WCHAR;
    }
    if !szUserSid.is_null() {
        usersid = strdupAtoW(szUserSid as LPCSTR) as *mut WCHAR;
    }

    /* FIXME: add tests for an invalid format */

    if !pcchVolumeLabel.is_null() {
        volume = malloc(
            (*pcchVolumeLabel as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
    }

    if !pcchDiskPrompt.is_null() {
        prompt = malloc(
            (*pcchDiskPrompt as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
    }

    if !volume.is_null() {
        *volume = 0;
    }
    if !prompt.is_null() {
        *prompt = 0;
    }
    r = MsiSourceListEnumMediaDisksW(
        product as *const WCHAR,
        usersid as *const WCHAR,
        dwContext,
        dwOptions,
        dwIndex,
        pdwDiskId,
        volume,
        pcchVolumeLabel,
        prompt,
        pcchDiskPrompt,
    );
    'done: {
        if r != ERROR_SUCCESS {
            break 'done;
        }

        if !szVolumeLabel.is_null() && !pcchVolumeLabel.is_null() {
            WideCharToMultiByte(
                CP_ACP,
                0,
                volume as LPCWSTR,
                -1,
                szVolumeLabel as LPSTR,
                (*pcchVolumeLabel).wrapping_add(1 as DWORD) as core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
        }

        if !szDiskPrompt.is_null() {
            WideCharToMultiByte(
                CP_ACP,
                0,
                prompt as LPCWSTR,
                -1,
                szDiskPrompt as LPSTR,
                (*pcchDiskPrompt).wrapping_add(1 as DWORD) as core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
        }
    }

    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(volume as *mut core::ffi::c_void);
    free(prompt as *mut core::ffi::c_void);

    r
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListEnumMediaDisksW(
    szProductCodeOrPatchCode: *const WCHAR,
    szUserSid: *const WCHAR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    dwIndex: DWORD,
    pdwDiskId: *mut DWORD,
    szVolumeLabel: *mut WCHAR,
    pcchVolumeLabel: *mut DWORD,
    szDiskPrompt: *mut WCHAR,
    pcchDiskPrompt: *mut DWORD,
) -> UINT {
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut convert: [WCHAR; 11] = [0; 11];
    let mut value: *mut WCHAR = core::ptr::null_mut();
    let mut data: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut ptr2: *mut WCHAR = core::ptr::null_mut();
    let mut source: HKEY = core::ptr::null_mut();
    let mut media: HKEY = core::ptr::null_mut();
    let mut valuesz: DWORD = 0;
    let mut datasz: DWORD = 0 as DWORD;
    let mut type_0: DWORD = 0;
    let mut numvals: DWORD = 0;
    let mut size: DWORD = 0;
    let mut res: LONG = 0;
    let mut r: UINT = 0;
    static mut index: DWORD = 0 as DWORD;

    if szProductCodeOrPatchCode.is_null()
        || squash_guid(
            szProductCodeOrPatchCode as LPCWSTR,
            &raw mut squashed_pc as LPWSTR,
        ) == 0
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if dwContext == MSIINSTALLCONTEXT_MACHINE as MSIINSTALLCONTEXT && !szUserSid.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if dwOptions != MSICODE_PRODUCT as DWORD && dwOptions != MSICODE_PATCH as DWORD
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if !szDiskPrompt.is_null() && pcchDiskPrompt.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if dwIndex == 0 as DWORD {
        index = 0 as DWORD;
    }

    if dwIndex != index {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    r = OpenSourceKey(
        szProductCodeOrPatchCode as LPCWSTR,
        &raw mut source,
        dwOptions,
        dwContext,
        (FALSE) as BOOL,
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    r = OpenMediaSubkey(source, &raw mut media, (FALSE) as BOOL);
    if r != ERROR_SUCCESS as UINT {
        RegCloseKey(source);
        return ERROR_NO_MORE_ITEMS as UINT;
    }

    res = RegQueryInfoKeyW(
        media,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw mut numvals,
        &raw mut valuesz,
        &raw mut datasz,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        r = ERROR_BAD_CONFIGURATION as UINT;
        // goto done
        free(value as *mut core::ffi::c_void);
        free(data as *mut core::ffi::c_void);
        RegCloseKey(source);
        return r;
    }

    valuesz = valuesz.wrapping_add(1);
    value = malloc(
        (valuesz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    datasz = datasz.wrapping_add(1);
    data = malloc(
        (datasz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if value.is_null() || data.is_null() {
        r = ERROR_OUTOFMEMORY as UINT;
        // goto done
        free(value as *mut core::ffi::c_void);
        free(data as *mut core::ffi::c_void);
        RegCloseKey(source);
        return r;
    }

    r = RegEnumValueW(
        media,
        dwIndex,
        value as LPWSTR,
        &raw mut valuesz,
        core::ptr::null_mut(),
        &raw mut type_0,
        data as LPBYTE,
        &raw mut datasz,
    ) as UINT;
    if r != ERROR_SUCCESS as UINT {
        // goto done
        free(value as *mut core::ffi::c_void);
        free(data as *mut core::ffi::c_void);
        RegCloseKey(source);
        return r;
    }

    if !pdwDiskId.is_null() {
        *pdwDiskId = wcstol(
            value,
            core::ptr::null_mut(),
            10 as core::ffi::c_int,
        ) as DWORD;
    }

    ptr2 = data;
    ptr = wcschr(data, ';' as u16) as *mut WCHAR;
    if ptr.is_null() {
        ptr = data;
    } else {
        *ptr = 0 as WCHAR;
    }

    if !pcchVolumeLabel.is_null() {
        if type_0 == REG_DWORD as DWORD {
            swprintf(
                &raw mut convert as *mut WCHAR,
                (ARRAY_SIZE!(convert)) as _,
                RUSTCONV_WSTR_61AC7246B1FC.as_ptr(),
                *data as core::ffi::c_int,
            );
            size = lstrlenW(&raw mut convert as *mut WCHAR as LPCWSTR) as DWORD;
            ptr2 = &raw mut convert as *mut WCHAR;
        } else {
            size = lstrlenW(data as LPCWSTR) as DWORD;
        }

        if size >= *pcchVolumeLabel {
            r = ERROR_MORE_DATA as UINT;
        } else if !szVolumeLabel.is_null() {
            lstrcpyW(szVolumeLabel as LPWSTR, ptr2 as LPCWSTR);
        }

        *pcchVolumeLabel = size;
    }

    if !pcchDiskPrompt.is_null() {
        if *ptr == 0 {
            ptr = ptr.offset(1);
        }

        if type_0 == REG_DWORD as DWORD {
            swprintf(
                &raw mut convert as *mut WCHAR,
                (ARRAY_SIZE!(convert)) as _,
                RUSTCONV_WSTR_61AC7246B1FC.as_ptr(),
                *ptr as core::ffi::c_int,
            );
            size = lstrlenW(&raw mut convert as *mut WCHAR as LPCWSTR) as DWORD;
            ptr = &raw mut convert as *mut WCHAR;
        } else {
            size = lstrlenW(ptr as LPCWSTR) as DWORD;
        }

        if size >= *pcchDiskPrompt {
            r = ERROR_MORE_DATA as UINT;
        } else if !szDiskPrompt.is_null() {
            lstrcpyW(szDiskPrompt as LPWSTR, ptr as LPCWSTR);
        }

        *pcchDiskPrompt = size;
    }

    index = index.wrapping_add(1);

    // done:
    free(value as *mut core::ffi::c_void);
    free(data as *mut core::ffi::c_void);
    RegCloseKey(source);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListEnumSourcesA(
    szProductCodeOrPatch: *const core::ffi::c_char,
    szUserSid: *const core::ffi::c_char,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    dwIndex: DWORD,
    szSource: *mut core::ffi::c_char,
    pcchSource: *mut DWORD,
) -> UINT {
    let mut product: *mut WCHAR = core::ptr::null_mut();
    let mut usersid: *mut WCHAR = core::ptr::null_mut();
    let mut source: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut r: UINT = ERROR_INVALID_PARAMETER;
    static mut index: DWORD = 0;

    TRACE!(
        "%s, %s, %d, %#lx, %lu, %p, %p)\n",
        debugstr_a(szProductCodeOrPatch),
        debugstr_a(szUserSid),
        dwContext,
        dwOptions,
        dwIndex,
        szSource,
        pcchSource
    );

    if dwIndex == 0 {
        index = 0;
    }

    'done: {
        if !szSource.is_null() && pcchSource.is_null() {
            break 'done;
        }

        if dwIndex != index {
            break 'done;
        }

        if !szProductCodeOrPatch.is_null() {
            product = strdupAtoW(szProductCodeOrPatch as LPCSTR) as *mut WCHAR;
        }
        if !szUserSid.is_null() {
            usersid = strdupAtoW(szUserSid as LPCSTR) as *mut WCHAR;
        }

        r = MsiSourceListEnumSourcesW(
            product as *const WCHAR,
            usersid as *const WCHAR,
            dwContext,
            dwOptions,
            dwIndex,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(len),
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        len = len.wrapping_add(1);
        source = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        ) as *mut WCHAR;
        if source.is_null() {
            r = ERROR_OUTOFMEMORY;
            break 'done;
        }

        *source = 0;
        r = MsiSourceListEnumSourcesW(
            product as *const WCHAR,
            usersid as *const WCHAR,
            dwContext,
            dwOptions,
            dwIndex,
            source,
            core::ptr::addr_of_mut!(len),
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        len = WideCharToMultiByte(
            CP_ACP,
            0,
            source as LPCWSTR,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as DWORD;
        if !pcchSource.is_null() && *pcchSource >= len {
            WideCharToMultiByte(
                CP_ACP,
                0,
                source as LPCWSTR,
                -1,
                szSource as LPSTR,
                len as core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
        } else if !szSource.is_null() {
            r = ERROR_MORE_DATA;
        }

        if !pcchSource.is_null() {
            *pcchSource = len - 1;
        }
    }

    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(source as *mut core::ffi::c_void);

    if r == ERROR_SUCCESS {
        if !szSource.is_null() || pcchSource.is_null() {
            index = index.wrapping_add(1);
        }
    } else if dwIndex > index {
        index = 0;
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListEnumSourcesW(
    szProductCodeOrPatch: *const WCHAR,
    szUserSid: *const WCHAR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    dwIndex: DWORD,
    szSource: *mut WCHAR,
    pcchSource: *mut DWORD,
) -> UINT {
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut name: [WCHAR; 32] = [0; 32];
    let mut source: HKEY = core::ptr::null_mut();
    let mut subkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut r: UINT = ERROR_INVALID_PARAMETER;
    static mut index: DWORD = 0;

    'done: {
        if dwIndex == 0 {
            index = 0;
        }

        if szProductCodeOrPatch.is_null()
            || squash_guid(szProductCodeOrPatch, squashed_pc.as_mut_ptr()) == 0
        {
            break 'done;
        }

        if !szSource.is_null() && pcchSource.is_null() {
            break 'done;
        }

        if (dwOptions & (MSISOURCETYPE_NETWORK | MSISOURCETYPE_URL)) == 0 {
            break 'done;
        }

        if (dwOptions & MSISOURCETYPE_NETWORK) != 0 && (dwOptions & MSISOURCETYPE_URL) != 0 {
            break 'done;
        }

        if dwContext == MSIINSTALLCONTEXT_MACHINE && !szUserSid.is_null() {
            break 'done;
        }

        if dwIndex != index {
            break 'done;
        }

        r = OpenSourceKey(
            szProductCodeOrPatch,
            core::ptr::addr_of_mut!(source),
            dwOptions,
            dwContext,
            (FALSE) as BOOL,
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        if (dwOptions & MSISOURCETYPE_NETWORK) != 0 {
            r = OpenNetworkSubkey(source, core::ptr::addr_of_mut!(subkey), (FALSE) as BOOL);
        } else if (dwOptions & MSISOURCETYPE_URL) != 0 {
            r = OpenURLSubkey(source, core::ptr::addr_of_mut!(subkey), (FALSE) as BOOL);
        }

        if r != ERROR_SUCCESS {
            r = ERROR_NO_MORE_ITEMS;
            break 'done;
        }

        swprintf(
            name.as_mut_ptr(),
            (ARRAY_SIZE!(name)) as _,
            RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
            dwIndex + 1,
        );

        res = RegQueryValueExW(
            subkey,
            name.as_mut_ptr() as LPCWSTR,
            0 as LPDWORD,
            0 as LPDWORD,
            szSource as LPBYTE,
            pcchSource,
        );
        if res != (ERROR_SUCCESS as LONG) && res != (ERROR_MORE_DATA as LONG) {
            r = ERROR_NO_MORE_ITEMS;
        }
    }

    RegCloseKey(subkey);
    RegCloseKey(source);

    if r == ERROR_SUCCESS {
        if !szSource.is_null() || pcchSource.is_null() {
            index = index.wrapping_add(1);
        }
    } else if dwIndex > index {
        index = 0;
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListGetInfoA(
    szProduct: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szProperty: LPCSTR,
    szValue: LPSTR,
    pcchValue: LPDWORD,
) -> UINT {
    let mut ret: UINT = 0;
    let mut product: LPWSTR = core::ptr::null_mut();
    let mut usersid: LPWSTR = core::ptr::null_mut();
    let mut property: LPWSTR = core::ptr::null_mut();
    let mut value: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0 as DWORD;

    if !szValue.is_null() && pcchValue.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if !szProduct.is_null() {
        product = strdupAtoW(szProduct);
    }
    if !szUserSid.is_null() {
        usersid = strdupAtoW(szUserSid);
    }
    if !szProperty.is_null() {
        property = strdupAtoW(szProperty);
    }

    'done: {
        ret = MsiSourceListGetInfoW(
            product as LPCWSTR,
            usersid as LPCWSTR,
            dwContext,
            dwOptions,
            property as LPCWSTR,
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::addr_of_mut!(len),
        );
        if ret != ERROR_SUCCESS as UINT {
            break 'done;
        }

        len = len.wrapping_add(1);
        value = malloc(
            (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        if value.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }

        *value = 0 as WCHAR;
        ret = MsiSourceListGetInfoW(
            product as LPCWSTR,
            usersid as LPCWSTR,
            dwContext,
            dwOptions,
            property as LPCWSTR,
            value,
            core::ptr::addr_of_mut!(len),
        );
        if ret != ERROR_SUCCESS as UINT {
            break 'done;
        }

        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            value as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        if *pcchValue >= len {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                value as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                szValue,
                len as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
        } else if !szValue.is_null() {
            ret = ERROR_MORE_DATA as UINT;
        }

        *pcchValue = len.wrapping_sub(1 as DWORD);
    }

    free(product as *mut ::core::ffi::c_void);
    free(usersid as *mut ::core::ffi::c_void);
    free(property as *mut ::core::ffi::c_void);
    free(value as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListGetInfoW(
    szProduct: LPCWSTR,
    szUserSid: LPCWSTR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    mut szProperty: LPCWSTR,
    mut szValue: LPWSTR,
    pcchValue: LPDWORD,
) -> UINT {
    let mut source: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut sourcekey: HKEY = core::ptr::null_mut();
    let mut media: HKEY = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut rc: UINT;

    if szProduct.is_null() || squash_guid(szProduct, &raw mut squashed_pc as LPWSTR) == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if !szValue.is_null() && pcchValue.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if dwContext as core::ffi::c_uint != MSIINSTALLCONTEXT_USERMANAGED as core::ffi::c_uint
        && dwContext as core::ffi::c_uint != MSIINSTALLCONTEXT_USERUNMANAGED as core::ffi::c_uint
        && dwContext as core::ffi::c_uint != MSIINSTALLCONTEXT_MACHINE as core::ffi::c_uint
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if szProperty.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if !szUserSid.is_null() {
        FIXME!("Unhandled UserSid %s\n", debugstr_w(szUserSid));
    }

    rc = OpenSourceKey(
        szProduct,
        &raw mut sourcekey,
        dwOptions,
        dwContext,
        FALSE as BOOL,
    ) as UINT;
    if rc != ERROR_SUCCESS as UINT {
        return rc;
    }

    if wcscmp(szProperty, (INSTALLPROPERTY_MEDIAPACKAGEPATHW).as_ptr()) == 0
        || wcscmp(szProperty, (INSTALLPROPERTY_DISKPROMPTW).as_ptr()) == 0
    {
        rc = OpenMediaSubkey(sourcekey, &raw mut media, FALSE as BOOL) as UINT;
        if rc != ERROR_SUCCESS as UINT {
            RegCloseKey(sourcekey);
            return ERROR_SUCCESS as UINT;
        }

        if wcscmp(szProperty, (INSTALLPROPERTY_MEDIAPACKAGEPATHW).as_ptr()) == 0 {
            szProperty = RUSTCONV_WSTR_1B50EE03BAE6.as_ptr();
        }

        RegQueryValueExW(
            media,
            szProperty,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            szValue as LPBYTE,
            pcchValue,
        );
        RegCloseKey(media);
    } else if wcscmp(szProperty, (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr()) == 0
        || wcscmp(szProperty, (INSTALLPROPERTY_LASTUSEDTYPEW).as_ptr()) == 0
    {
        rc = RegQueryValueExW(
            sourcekey,
            (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw mut size,
        ) as UINT;
        'output_out: {
            if rc != ERROR_SUCCESS as UINT {
                static mut szEmpty: [WCHAR; 1] = [0x0000u16];
                rc = ERROR_SUCCESS as UINT;
                source = core::ptr::null_mut();
                ptr = core::ptr::addr_of_mut!(szEmpty) as *mut WCHAR;
                break 'output_out;
            }

            source = malloc(size as usize) as *mut WCHAR;
            RegQueryValueExW(
                sourcekey,
                (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                source as LPBYTE,
                &raw mut size,
            );

            if *source == 0 {
                free(source as *mut core::ffi::c_void);
                RegCloseKey(sourcekey);
                return ERROR_SUCCESS as UINT;
            }

            if wcscmp(szProperty, (INSTALLPROPERTY_LASTUSEDTYPEW).as_ptr()) == 0 {
                if *source != ('n' as WCHAR) && *source != ('u' as WCHAR) && *source != ('m' as WCHAR) {
                    free(source as *mut core::ffi::c_void);
                    RegCloseKey(sourcekey);
                    return ERROR_SUCCESS as UINT;
                }

                ptr = source;
                *source.offset(1 as isize) = '\0' as WCHAR;
            } else {
                ptr = wcsrchr(source as *const WCHAR, ';' as WCHAR) as *mut WCHAR;
                if ptr.is_null() {
                    ptr = source;
                } else {
                    ptr = ptr.offset(1);
                }
            }
        }
        if !szValue.is_null() {
            if (lstrlenW(ptr as LPCWSTR) as DWORD) < *pcchValue {
                lstrcpyW(szValue, ptr as LPCWSTR);
            } else {
                rc = ERROR_MORE_DATA as UINT;
            }
        }

        *pcchValue = lstrlenW(ptr as LPCWSTR) as DWORD;
        free(source as *mut core::ffi::c_void);
    } else if wcscmp(szProperty, (INSTALLPROPERTY_PACKAGENAMEW).as_ptr()) == 0 {
        *pcchValue = (*pcchValue as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        rc = RegQueryValueExW(
            sourcekey,
            (INSTALLPROPERTY_PACKAGENAMEW).as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            szValue as LPBYTE,
            pcchValue,
        ) as UINT;
        if rc != ERROR_SUCCESS as UINT && rc != ERROR_MORE_DATA as UINT {
            *pcchValue = 0 as DWORD;
            rc = ERROR_SUCCESS as UINT;
        } else {
            if *pcchValue != 0 {
                *pcchValue = ((*pcchValue).wrapping_sub(1 as DWORD) as usize)
                    .wrapping_div(core::mem::size_of::<WCHAR>()) as DWORD;
            }
            if !szValue.is_null() {
                *szValue.offset(*pcchValue as isize) = '\0' as WCHAR;
            }
        }
    } else {
        rc = ERROR_UNKNOWN_PROPERTY as UINT;
    }

    RegCloseKey(sourcekey);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListSetInfoA(
    szProduct: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szProperty: LPCSTR,
    szValue: LPCSTR,
) -> UINT {
    let mut ret: UINT;
    let mut product: LPWSTR = core::ptr::null_mut();
    let mut usersid: LPWSTR = core::ptr::null_mut();
    let mut property: LPWSTR = core::ptr::null_mut();
    let mut value: LPWSTR = core::ptr::null_mut();

    if !szProduct.is_null() {
        product = strdupAtoW(szProduct);
    }
    if !szUserSid.is_null() {
        usersid = strdupAtoW(szUserSid);
    }
    if !szProperty.is_null() {
        property = strdupAtoW(szProperty);
    }
    if !szValue.is_null() {
        value = strdupAtoW(szValue);
    }

    ret = MsiSourceListSetInfoW(
        product as *const WCHAR,
        usersid as *const WCHAR,
        dwContext,
        dwOptions,
        property as *const WCHAR,
        value as *const WCHAR,
    );

    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(property as *mut core::ffi::c_void);
    free(value as *mut core::ffi::c_void);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_set_last_used_source(
    mut product: LPCWSTR,
    mut usersid: LPCWSTR,
    mut context: MSIINSTALLCONTEXT,
    mut options: DWORD,
    mut value: LPCWSTR,
) -> UINT {
    let mut source: HKEY = core::ptr::null_mut();
    let mut buffer: LPWSTR = core::ptr::null_mut();
    let mut typechar: WCHAR = 0;
    let mut size: DWORD = 0;
    let mut r: UINT = 0;
    let mut index: ::core::ffi::c_int = 1;

    if (options & MSISOURCETYPE_NETWORK) != 0 {
        typechar = 'n' as u16;
    } else if (options & MSISOURCETYPE_URL) != 0 {
        typechar = 'u' as u16;
    } else if (options & MSISOURCETYPE_MEDIA) != 0 {
        typechar = 'm' as u16;
    } else {
        return ERROR_INVALID_PARAMETER;
    }

    if (options & MSISOURCETYPE_MEDIA) == 0 {
        r = MsiSourceListAddSourceExW(
            product,
            usersid,
            context,
            options,
            value,
            0,
        );
        if r != ERROR_SUCCESS {
            return r;
        }

        index = 0;
        loop {
            r = MsiSourceListEnumSourcesW(
                product,
                usersid,
                context,
                options,
                index as DWORD,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if !(r == ERROR_SUCCESS) {
                break;
            }
            index += 1;
        }

        if r != ERROR_NO_MORE_ITEMS {
            return r;
        }
    }

    size = (lstrlenW(RUSTCONV_WSTR_2DAEDBB54EA7.as_ptr())
        + lstrlenW(value)
        + 7) as DWORD;
    buffer = malloc(
        (size as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    if buffer.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    r = OpenSourceKey(
        product,
        core::ptr::addr_of_mut!(source),
        MSICODE_PRODUCT,
        context,
        (FALSE) as BOOL,
    );
    if r != ERROR_SUCCESS {
        free(buffer as *mut core::ffi::c_void);
        return r;
    }

    swprintf(
        buffer,
        size as usize,
        RUSTCONV_WSTR_2DAEDBB54EA7.as_ptr(),
        typechar as ::core::ffi::c_int,
        index,
        value,
    );

    size = ((lstrlenW(buffer as LPCWSTR) + 1) as usize)
        .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
    r = RegSetValueExW(
        source,
        (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
        0,
        REG_SZ,
        buffer as LPBYTE,
        size,
    ) as UINT;
    free(buffer as *mut core::ffi::c_void);

    RegCloseKey(source);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListSetInfoW(
    szProduct: *const WCHAR,
    szUserSid: *const WCHAR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szProperty: *const WCHAR,
    szValue: *const WCHAR,
) -> UINT {
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut sourcekey: HKEY = core::ptr::null_mut();
    let mut media: HKEY = core::ptr::null_mut();
    let mut property: LPCWSTR = core::ptr::null();
    let mut rc: UINT = 0;

    if szProduct.is_null() || squash_guid(szProduct, &raw mut squashed_pc as LPWSTR) == 0 {
        return ERROR_INVALID_PARAMETER;
    }

    if szProperty.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if szValue.is_null() {
        return ERROR_UNKNOWN_PROPERTY;
    }

    if dwContext == MSIINSTALLCONTEXT_MACHINE && !szUserSid.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if (dwOptions & MSICODE_PATCH) != 0 {
        return ERROR_UNKNOWN_PATCH;
    }

    property = szProperty;
    if wcscmp(szProperty, (INSTALLPROPERTY_MEDIAPACKAGEPATHW).as_ptr()) == 0 {
        property = RUSTCONV_WSTR_1B50EE03BAE6.as_ptr();
    }

    rc = OpenSourceKey(
        szProduct,
        core::ptr::addr_of_mut!(sourcekey),
        MSICODE_PRODUCT,
        dwContext,
        (FALSE) as BOOL,
    );
    if rc != ERROR_SUCCESS {
        return rc;
    }

    if wcscmp(szProperty, (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr()) != 0
        && (dwOptions & (MSISOURCETYPE_NETWORK | MSISOURCETYPE_URL)) != 0
    {
        RegCloseKey(sourcekey);
        return ERROR_INVALID_PARAMETER;
    }

    if wcscmp(szProperty, (INSTALLPROPERTY_MEDIAPACKAGEPATHW).as_ptr()) == 0
        || wcscmp(szProperty, (INSTALLPROPERTY_DISKPROMPTW).as_ptr()) == 0
    {
        rc = OpenMediaSubkey(sourcekey, core::ptr::addr_of_mut!(media), (TRUE) as BOOL);
        if rc == ERROR_SUCCESS {
            rc = (msi_reg_set_val_str(media, property, szValue)) as UINT;
            RegCloseKey(media);
        }
    } else if wcscmp(szProperty, (INSTALLPROPERTY_PACKAGENAMEW).as_ptr()) == 0 {
        let size: DWORD = ((lstrlenW(szValue) + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        rc = (RegSetValueExW(
            sourcekey,
            (INSTALLPROPERTY_PACKAGENAMEW).as_ptr(),
            0,
            REG_SZ,
            szValue as *const BYTE,
            size,
        )) as UINT;
        if rc != ERROR_SUCCESS {
            rc = ERROR_UNKNOWN_PROPERTY;
        }
    } else if wcscmp(szProperty, (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr()) == 0 {
        if (dwOptions & (MSISOURCETYPE_NETWORK | MSISOURCETYPE_URL)) == 0 {
            rc = ERROR_INVALID_PARAMETER;
        } else {
            rc = msi_set_last_used_source(szProduct, szUserSid, dwContext, dwOptions, szValue);
        }
    } else {
        rc = ERROR_UNKNOWN_PROPERTY;
    }

    RegCloseKey(sourcekey);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListAddSourceW(
    mut szProduct: LPCWSTR,
    mut szUserName: LPCWSTR,
    mut dwReserved: DWORD,
    mut szSource: LPCWSTR,
) -> UINT {
    let mut sidstr: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut ret: INT = 0;
    let mut sidsize: DWORD = 0;
    let mut domsize: DWORD = 0;
    let mut context: DWORD = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: UINT = 0;
    WINE_TRACE!("%s %s %s\n", debugstr_w(szProduct as *const WCHAR), debugstr_w(szUserName as *const WCHAR), debugstr_w(szSource as *const WCHAR));

    if szSource.is_null() || *szSource == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if dwReserved != 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if szProduct.is_null() || squash_guid(szProduct, squashed_pc.as_mut_ptr() as LPWSTR) == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if szUserName.is_null() || *szUserName == 0 {
        context = MSIINSTALLCONTEXT_MACHINE as DWORD;
    } else {
        if LookupAccountNameW(
            core::ptr::null::<WCHAR>(),
            szUserName,
            NULL,
            core::ptr::addr_of_mut!(sidsize),
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::addr_of_mut!(domsize),
            core::ptr::null_mut(),
        ) != 0
        {
            let mut psid: PSID = malloc(sidsize as usize) as PSID;

            if LookupAccountNameW(
                core::ptr::null::<WCHAR>(),
                szUserName,
                psid,
                core::ptr::addr_of_mut!(sidsize),
                core::ptr::null_mut::<WCHAR>(),
                core::ptr::addr_of_mut!(domsize),
                core::ptr::null_mut(),
            ) != 0
            {
                ConvertSidToStringSidW(psid, core::ptr::addr_of_mut!(sidstr));
            }

            free(psid as *mut core::ffi::c_void);
        }

        r = MSIREG_OpenProductKey(
            szProduct,
            core::ptr::null::<WCHAR>(),
            MSIINSTALLCONTEXT_USERMANAGED as _,
            core::ptr::addr_of_mut!(hkey),
            FALSE as _,
        );
        if r == ERROR_SUCCESS as UINT {
            context = MSIINSTALLCONTEXT_USERMANAGED as DWORD;
        } else {
            r = MSIREG_OpenProductKey(
                szProduct,
                core::ptr::null::<WCHAR>(),
                MSIINSTALLCONTEXT_USERUNMANAGED as _,
                core::ptr::addr_of_mut!(hkey),
                FALSE as _,
            );
            if r != ERROR_SUCCESS as UINT {
                return ERROR_UNKNOWN_PRODUCT as UINT;
            }

            context = MSIINSTALLCONTEXT_USERUNMANAGED as DWORD;
        }

        RegCloseKey(hkey);
    }

    ret = MsiSourceListAddSourceExW(
        szProduct as *const WCHAR,
        sidstr as *const WCHAR,
        context as MSIINSTALLCONTEXT,
        MSISOURCETYPE_NETWORK as DWORD,
        szSource as *const WCHAR,
        0 as DWORD,
    ) as INT;

    if !sidstr.is_null() {
        LocalFree(sidstr as HLOCAL);
    }

    return ret as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListAddSourceA(
    szProduct: LPCSTR,
    szUserName: LPCSTR,
    dwReserved: DWORD,
    szSource: LPCSTR,
) -> UINT {
    let mut ret: INT;
    let mut szwproduct: LPWSTR;
    let mut szwusername: LPWSTR;
    let mut szwsource: LPWSTR;

    szwproduct = strdupAtoW(szProduct);
    szwusername = strdupAtoW(szUserName);
    szwsource = strdupAtoW(szSource);

    ret = (MsiSourceListAddSourceW(szwproduct, szwusername, dwReserved, szwsource)) as INT;

    free(szwproduct as *mut ::core::ffi::c_void);
    free(szwusername as *mut ::core::ffi::c_void);
    free(szwsource as *mut ::core::ffi::c_void);

    return ret as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListAddSourceExA(
    szProduct: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szSource: LPCSTR,
    dwIndex: DWORD,
) -> UINT {
    let mut ret: UINT = 0;
    let mut product: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut usersid: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut source: LPWSTR = core::ptr::null_mut::<WCHAR>();

    product = strdupAtoW(szProduct);
    usersid = strdupAtoW(szUserSid);
    source = strdupAtoW(szSource);

    ret = MsiSourceListAddSourceExW(
        product as *const WCHAR,
        usersid as *const WCHAR,
        dwContext,
        dwOptions,
        source as *const WCHAR,
        dwIndex,
    );

    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(source as *mut core::ffi::c_void);

    return ret;
}

unsafe extern "C" fn free_source_list(sourcelist: *mut list) {
    while list_empty(sourcelist) == 0 {
        let mut info: *mut media_info = (list_head(sourcelist) as *mut u8).offset(
            -(core::mem::offset_of!(media_info, entry) as isize),
        ) as *mut media_info;
        list_remove(&raw mut (*info).entry);
        free((*info).path as *mut core::ffi::c_void);
        free(info as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn add_source_to_list(
    mut sourcelist: *mut list,
    mut info: *mut media_info,
    mut index: *mut DWORD,
) {
    let mut iter: *mut media_info = core::ptr::null_mut::<media_info>();
    let mut found: BOOL = (FALSE) as BOOL;

    if !index.is_null() {
        *index = 0;
    }

    if list_empty(sourcelist) != 0 {
        list_add_head(sourcelist, &raw mut (*info).entry);
        return;
    }

    iter = ((*sourcelist).next as *mut u8)
        .sub(core::mem::offset_of!(media_info, entry)) as *mut media_info;
    while &raw mut (*iter).entry != sourcelist {
        if found == 0 && (*info).index < (*iter).index {
            found = (TRUE) as BOOL;
            list_add_before(&raw mut (*iter).entry, &raw mut (*info).entry);
        }

        /* update the rest of the list */
        if found != 0 {
            (*iter).index = (*iter).index.wrapping_add(1);
            swprintf(
                &raw mut (*iter).szIndex as *mut WCHAR,
                (ARRAY_SIZE!((*iter).szIndex)) as _,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                (*iter).index,
            );
        } else if !index.is_null() {
            *index = (*index).wrapping_add(1);
        }

        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(media_info, entry)) as *mut media_info;
    }

    if found == 0 {
        list_add_after(&raw mut (*iter).entry, &raw mut (*info).entry);
    }
}

unsafe extern "C" fn fill_source_list(
    sourcelist: *mut list,
    sourcekey: HKEY,
    count: *mut DWORD,
) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;
    let mut index: DWORD = 0 as DWORD;
    let mut name: [WCHAR; 10] = [0; 10];
    let mut size: DWORD = 0;
    let mut val_size: DWORD = 0;
    let mut entry: *mut media_info = ::core::ptr::null_mut::<media_info>();

    *count = 0 as DWORD;

    'error: {
        while r == (ERROR_SUCCESS as UINT) {
            size = ARRAY_SIZE!(name) as DWORD;
            r = RegEnumValueW(
                sourcekey,
                index,
                &raw mut name as LPWSTR,
                &raw mut size,
                ::core::ptr::null_mut::<DWORD>(),
                ::core::ptr::null_mut::<DWORD>(),
                ::core::ptr::null_mut::<BYTE>(),
                &raw mut val_size,
            ) as UINT;
            if r != (ERROR_SUCCESS as UINT) {
                return r;
            }

            entry = malloc(::core::mem::size_of::<media_info>() as usize) as *mut media_info;
            if entry.is_null() {
                break 'error;
            }

            (*entry).path = malloc(val_size as usize) as LPWSTR;
            if (*entry).path.is_null() {
                free(entry as *mut ::core::ffi::c_void);
                break 'error;
            }

            lstrcpyW(
                &raw mut (*entry).szIndex as LPWSTR,
                &raw mut name as *mut WCHAR as LPCWSTR,
            );
            (*entry).index = wcstol(
                &raw mut name as *mut WCHAR,
                ::core::ptr::null_mut::<*mut WCHAR>(),
                10 as ::core::ffi::c_int,
            ) as DWORD;

            size = size.wrapping_add(1);
            r = RegEnumValueW(
                sourcekey,
                index,
                &raw mut name as LPWSTR,
                &raw mut size,
                ::core::ptr::null_mut::<DWORD>(),
                ::core::ptr::null_mut::<DWORD>(),
                (*entry).path as LPBYTE,
                &raw mut val_size,
            ) as UINT;
            if r != (ERROR_SUCCESS as UINT) {
                free((*entry).path as *mut ::core::ffi::c_void);
                free(entry as *mut ::core::ffi::c_void);
                break 'error;
            }

            *count = (*count).wrapping_add(1);
            index = *count;
            add_source_to_list(sourcelist, entry, ::core::ptr::null_mut::<DWORD>());
        }
    }

    *count = -(1 as ::core::ffi::c_int) as DWORD;
    free_source_list(sourcelist);
    return ERROR_OUTOFMEMORY as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListAddSourceExW(
    szProduct: *const WCHAR,
    szUserSid: *const WCHAR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szSource: *const WCHAR,
    dwIndex: DWORD,
) -> UINT {
    let mut sourcekey: HKEY = core::ptr::null_mut();
    let mut typekey: HKEY = core::ptr::null_mut();
    let mut rc: UINT = 0;
    let mut sourcelist: list = core::mem::zeroed();
    let mut info: *mut media_info = core::ptr::null_mut();
    let mut source: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut name: [WCHAR; 10] = [0; 10];
    let mut postfix: LPCWSTR = core::ptr::null();
    let mut size: DWORD = 0;
    let mut count: DWORD = 0;
    let mut index: DWORD = 0;

    if szProduct.is_null()
        || squash_guid(szProduct, addr_of_mut!(squashed_pc) as *mut WCHAR) == 0
    {
        return ERROR_INVALID_PARAMETER;
    }

    if szSource.is_null() || *szSource == 0 {
        return ERROR_INVALID_PARAMETER;
    }

    if (dwOptions & (MSISOURCETYPE_NETWORK | MSISOURCETYPE_URL)) == 0 {
        return ERROR_INVALID_PARAMETER;
    }

    if (dwOptions & MSICODE_PATCH) != 0 {
        return ERROR_FUNCTION_FAILED;
    }

    if !szUserSid.is_null() && (dwContext & MSIINSTALLCONTEXT_MACHINE) != 0 {
        return ERROR_INVALID_PARAMETER;
    }

    rc = OpenSourceKey(
        szProduct,
        addr_of_mut!(sourcekey),
        MSICODE_PRODUCT,
        dwContext,
        (FALSE) as BOOL,
    );
    if rc != ERROR_SUCCESS {
        return rc;
    }

    if (dwOptions & MSISOURCETYPE_NETWORK) != 0 {
        rc = OpenNetworkSubkey(sourcekey, addr_of_mut!(typekey), (TRUE) as BOOL);
    } else if (dwOptions & MSISOURCETYPE_URL) != 0 {
        rc = OpenURLSubkey(sourcekey, addr_of_mut!(typekey), (TRUE) as BOOL);
    } else if (dwOptions & MSISOURCETYPE_MEDIA) != 0 {
        rc = OpenMediaSubkey(sourcekey, addr_of_mut!(typekey), (TRUE) as BOOL);
    } else {
        ERR!("unknown media type: %#lx\n", dwOptions);
        RegCloseKey(sourcekey);
        return ERROR_FUNCTION_FAILED;
    }
    if rc != ERROR_SUCCESS {
        ERR!("can't open subkey %u\n", rc);
        RegCloseKey(sourcekey);
        return rc;
    }

    postfix = if (dwOptions & MSISOURCETYPE_NETWORK) != 0 {
        RUSTCONV_WSTR_B7FC02907B1F.as_ptr()
    } else {
        RUSTCONV_WSTR_BCE941D196C2.as_ptr()
    };

    'done: {
        if *szSource.offset((lstrlenW(szSource) - 1) as isize)
            == *postfix
        {
            source = wcsdup(szSource as *const wchar_t) as *mut WCHAR;
        } else {
            size = (lstrlenW(szSource) + 2) as DWORD;
            source = malloc(
                (size as usize) * core::mem::size_of::<WCHAR>(),
            ) as *mut WCHAR;
            lstrcpyW(source as LPWSTR, szSource as LPCWSTR);
            lstrcatW(source as LPWSTR, postfix);
        }

        list_init(addr_of_mut!(sourcelist));
        rc = fill_source_list(addr_of_mut!(sourcelist), typekey, addr_of_mut!(count));
        if rc != ERROR_NO_MORE_ITEMS {
            break 'done;
        }

        size = ((lstrlenW(source as LPCWSTR) + 1) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD;

        if count == 0 {
            rc = RegSetValueExW(
                typekey,
                RUSTCONV_WSTR_60864AAE2645.as_ptr(),
                0,
                REG_EXPAND_SZ,
                source as LPBYTE,
                size,
            ) as UINT;
            break 'done;
        } else if dwIndex > count || dwIndex == 0 {
            swprintf(
                addr_of_mut!(name) as *mut WCHAR,
                (ARRAY_SIZE!(name)) as _,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                count + 1,
            );
            rc = RegSetValueExW(
                typekey,
                addr_of_mut!(name) as *mut WCHAR as LPCWSTR,
                0,
                REG_EXPAND_SZ,
                source as LPBYTE,
                size,
            ) as UINT;
            break 'done;
        } else {
            swprintf(
                addr_of_mut!(name) as *mut WCHAR,
                (ARRAY_SIZE!(name)) as _,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                dwIndex,
            );
            info = malloc(core::mem::size_of::<media_info>()) as *mut media_info;
            if info.is_null() {
                rc = ERROR_OUTOFMEMORY;
                break 'done;
            }

            (*info).path = wcsdup(source as LPCWSTR) as LPWSTR;
            lstrcpyW(
                addr_of_mut!((*info).szIndex) as *mut WCHAR as LPWSTR,
                addr_of_mut!(name) as *mut WCHAR as LPCWSTR,
            );
            (*info).index = dwIndex;
            add_source_to_list(addr_of_mut!(sourcelist), info, addr_of_mut!(index));

            info = ((sourcelist.next as *mut u8)
                .offset(-(core::mem::offset_of!(media_info, entry) as isize)))
                as *mut media_info;
            while addr_of_mut!((*info).entry) != addr_of_mut!(sourcelist) {
                if !((*info).index < index) {
                    size = ((lstrlenW((*info).path as LPCWSTR)
                        + 1) as usize
                        * core::mem::size_of::<WCHAR>()) as DWORD;
                    rc = RegSetValueExW(
                        typekey,
                        addr_of_mut!((*info).szIndex) as *mut WCHAR as LPCWSTR,
                        0,
                        REG_EXPAND_SZ,
                        (*info).path as LPBYTE,
                        size,
                    ) as UINT;
                    if rc != ERROR_SUCCESS {
                        break 'done;
                    }
                }
                info = (((*info).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(media_info, entry) as isize)))
                    as *mut media_info;
            }
        }
    }

    free_source_list(addr_of_mut!(sourcelist));
    free(source as *mut core::ffi::c_void);
    RegCloseKey(typekey);
    RegCloseKey(sourcekey);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListAddMediaDiskA(
    szProduct: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    dwDiskId: DWORD,
    szVolumeLabel: LPCSTR,
    szDiskPrompt: LPCSTR,
) -> UINT {
    let mut r: UINT;
    let mut product: LPWSTR = core::ptr::null_mut();
    let mut usersid: LPWSTR = core::ptr::null_mut();
    let mut volume: LPWSTR = core::ptr::null_mut();
    let mut prompt: LPWSTR = core::ptr::null_mut();

    if !szProduct.is_null() {
        product = strdupAtoW(szProduct);
    }
    if !szUserSid.is_null() {
        usersid = strdupAtoW(szUserSid);
    }
    if !szVolumeLabel.is_null() {
        volume = strdupAtoW(szVolumeLabel);
    }
    if !szDiskPrompt.is_null() {
        prompt = strdupAtoW(szDiskPrompt);
    }

    r = MsiSourceListAddMediaDiskW(
        product as *const WCHAR,
        usersid as *const WCHAR,
        dwContext,
        dwOptions,
        dwDiskId,
        volume as *const WCHAR,
        prompt as *const WCHAR,
    );

    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(volume as *mut core::ffi::c_void);
    free(prompt as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListAddMediaDiskW(szProduct: *const WCHAR, szUserSid: *const WCHAR, dwContext: MSIINSTALLCONTEXT, dwOptions: DWORD, dwDiskId: DWORD, szVolumeLabel: *const WCHAR, szDiskPrompt: *const WCHAR) -> UINT {
    let mut sourcekey: HKEY = core::ptr::null_mut();
    let mut mediakey: HKEY = core::ptr::null_mut();
    let mut rc: UINT;
    let mut buffer: *mut WCHAR;
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut szIndex: [WCHAR; 10] = [0; 10];
    let mut size: DWORD;

    if szProduct.is_null() || squash_guid(szProduct, squashed_pc.as_mut_ptr()) == 0 {
        return ERROR_INVALID_PARAMETER;
    }

    if dwOptions != MSICODE_PRODUCT && dwOptions != MSICODE_PATCH {
        return ERROR_INVALID_PARAMETER;
    }

    if (!szVolumeLabel.is_null() && *szVolumeLabel == 0) || (!szDiskPrompt.is_null() && *szDiskPrompt == 0) {
        return ERROR_INVALID_PARAMETER;
    }

    if (dwContext & MSIINSTALLCONTEXT_MACHINE) != 0 && !szUserSid.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if (dwOptions & MSICODE_PATCH) != 0 {
        return ERROR_FUNCTION_FAILED;
    }

    rc = OpenSourceKey(szProduct, core::ptr::addr_of_mut!(sourcekey), MSICODE_PRODUCT, dwContext, (FALSE) as BOOL);
    if rc != ERROR_SUCCESS {
        return rc;
    }

    OpenMediaSubkey(sourcekey, core::ptr::addr_of_mut!(mediakey), (TRUE) as BOOL);

    swprintf(szIndex.as_mut_ptr(), (ARRAY_SIZE!(szIndex)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), dwDiskId);

    size = 2;
    if !szVolumeLabel.is_null() {
        size = size.wrapping_add(lstrlenW(szVolumeLabel) as DWORD);
    }
    if !szDiskPrompt.is_null() {
        size = size.wrapping_add(lstrlenW(szDiskPrompt) as DWORD);
    }

    size = size.wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD);
    buffer = malloc(size as usize) as *mut WCHAR;
    *buffer = '\0' as WCHAR;

    if !szVolumeLabel.is_null() {
        lstrcpyW(buffer, szVolumeLabel);
    }
    lstrcatW(buffer, RUSTCONV_WSTR_C53F1704ADF8.as_ptr());
    if !szDiskPrompt.is_null() {
        lstrcatW(buffer, szDiskPrompt);
    }

    RegSetValueExW(mediakey, szIndex.as_mut_ptr(), 0, REG_SZ, buffer as LPBYTE, size);
    free(buffer as *mut core::ffi::c_void);

    RegCloseKey(sourcekey);
    RegCloseKey(mediakey);

    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListClearAllA(
    szProduct: *const i8,
    szUserName: *const i8,
    dwReserved: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %#lx\n", debugstr_a(szProduct), debugstr_a(szUserName), dwReserved );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListClearAllW(
    szProduct: *const WCHAR,
    szUserName: *const WCHAR,
    dwReserved: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %#lx\n", debugstr_w(szProduct), debugstr_w(szUserName), dwReserved );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListClearAllExA(
    szProduct: *const i8,
    szUserSid: *const i8,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %d, %#lx\n", debugstr_a(szProduct), debugstr_a(szUserSid), dwContext, dwOptions );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListClearAllExW(
    szProduct: *const WCHAR,
    szUserSid: *const WCHAR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %d, %#lx\n", debugstr_w(szProduct), debugstr_w(szUserSid), dwContext, dwOptions );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListClearSourceA(
    szProductCodeOrPatchCode: *const i8,
    szUserSid: *const i8,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szSource: *const i8,
) -> UINT {
    // FIXME( "%s, %s, %d, %#lx, %s\n", debugstr_a(szProductCodeOrPatchCode), debugstr_a(szUserSid), dwContext, dwOptions, debugstr_a(szSource) );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListClearSourceW(
    szProductCodeOrPatchCode: *const WCHAR,
    szUserSid: *const WCHAR,
    dwContext: MSIINSTALLCONTEXT,
    dwOptions: DWORD,
    szSource: LPCWSTR,
) -> UINT {
    // FIXME( "%s, %s, %d, %#lx, %s\n", debugstr_w(szProductCodeOrPatchCode), debugstr_w(szUserSid), dwContext, dwOptions, debugstr_w(szSource) );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListForceResolutionA(
    product: *const i8,
    user: *const i8,
    reserved: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %#lx\n", debugstr_a(product), debugstr_a(user), reserved );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiSourceListForceResolutionW(
    product: *const WCHAR,
    user: *const WCHAR,
    reserved: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %#lx\n", debugstr_w(product), debugstr_w(user), reserved );
    ERROR_SUCCESS
}
