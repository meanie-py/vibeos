// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_9AB341725DA8: [u16; 40] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0053,
    0x0068, 0x0061, 0x0072, 0x0065, 0x0064, 0x0020, 0x0054, 0x006F, 0x006F, 0x006C,
    0x0073, 0x005C, 0x0074, 0x0032, 0x0065, 0x006D, 0x0062, 0x0065, 0x0064, 0x0000,
];

use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn TTLoadEmbeddedFont(
    phFontReference: *mut HANDLE,
    ulFlags: ULONG,
    pulPrivStatus: *mut ULONG,
    ulPrivs: ULONG,
    pulStatus: *mut ULONG,
    lpfnReadFromStream: READEMBEDPROC,
    lpvReadStream: LPVOID,
    szWinFamilyName: LPWSTR,
    szMacFamilyName: LPSTR,
    pTTLoadInfo: *mut TTLOADINFO,
) -> LONG {
    FIXME!("%p, %#lx, %p, %lu, %p, %p, %p, %s, %s, %p stub\n", phFontReference, ulFlags, pulPrivStatus, ulPrivs, pulStatus, lpfnReadFromStream, lpvReadStream, debugstr_w(szWinFamilyName), szMacFamilyName, pTTLoadInfo);
    (E_API_NOTIMPL as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTEmbedFont(
    hDC: HDC,
    ulFlags: ULONG,
    ulCharSet: ULONG,
    pulPrivStatus: *mut ULONG,
    pulStatus: *mut ULONG,
    lpfnWriteToStream: WRITEEMBEDPROC,
    lpvWriteStream: LPVOID,
    pusCharCodeSet: *mut USHORT,
    usCharCodeCount: USHORT,
    usLanguage: USHORT,
    pTTEmbedInfo: *mut TTEMBEDINFO,
) -> LONG {
    FIXME!("%p, %#lx, %lu, %p, %p, %p, %p, %p, %u, %u, %p stub\n", hDC, ulFlags, ulCharSet, pulPrivStatus, pulStatus, lpfnWriteToStream, lpvWriteStream, pusCharCodeSet, usCharCodeCount, usLanguage, pTTEmbedInfo);
    (E_API_NOTIMPL as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TTGetEmbeddingType(hDC: HDC, status: *mut ULONG) -> LONG {
    let mut otm: OUTLINETEXTMETRICW = core::mem::zeroed();
    let mut fsType: WORD = 0;

    if hDC.is_null() {
        return E_HDCINVALID as LONG;
    }

    otm.otmSize = core::mem::size_of::<OUTLINETEXTMETRICW>() as UINT;
    if GetOutlineTextMetricsW(hDC, otm.otmSize, core::ptr::addr_of_mut!(otm)) == 0 {
        return E_NOTATRUETYPEFONT as LONG;
    }

    if status.is_null() {
        return E_PERMISSIONSINVALID as LONG;
    }

    fsType = otm.otmfsType as WORD;
    otm.otmfsType = (fsType as UINT) & (0xf as UINT);
    if otm.otmfsType == (LICENSE_INSTALLABLE as UINT) {
        *status = EMBED_INSTALLABLE as ULONG;
    } else if (otm.otmfsType & (LICENSE_EDITABLE as UINT)) != 0 {
        *status = EMBED_EDITABLE as ULONG;
    } else if (otm.otmfsType & (LICENSE_PREVIEWPRINT as UINT)) != 0 {
        *status = EMBED_PREVIEWPRINT as ULONG;
    } else if (otm.otmfsType & (LICENSE_NOEMBEDDING as UINT)) != 0 {
        *status = EMBED_NOEMBEDDING as ULONG;
    } else {
        WARN!("unrecognized flags, %#x\n", otm.otmfsType);
        *status = EMBED_INSTALLABLE as ULONG;
    }

    return E_NONE as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn TTIsEmbeddingEnabledForFacename(facename: LPCSTR, enabled: *mut BOOL) -> LONG {
    let mut index: DWORD;
    let mut hkey: HKEY = core::mem::zeroed();
    let mut ret: LONG = 0;

    if facename.is_null() {
        return E_FACENAMEINVALID as LONG;
    }

    if enabled.is_null() {
        return E_PBENABLEDINVALID as LONG;
    }

    *enabled = TRUE as BOOL;
    'out: {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_9AB341725DA8.as_ptr(), 0, GENERIC_READ, core::ptr::addr_of_mut!(hkey)) != 0 {
            break 'out;
        }

        *enabled = TRUE as BOOL;
        ret = ERROR_SUCCESS as LONG;
        index = 0 as DWORD;
        while ret != ERROR_NO_MORE_ITEMS as LONG {
            let mut name_len: DWORD;
            let mut value_len: DWORD;
            let mut value: DWORD = core::mem::zeroed();
            let mut type_: DWORD = core::mem::zeroed();
            let mut name: [CHAR; (LF_FACESIZE as _)] = [0; (LF_FACESIZE as _)];

            name_len = ARRAY_SIZE!(name) as DWORD;
            value_len = core::mem::size_of::<DWORD>() as DWORD;
            let fresh = index;
            index = index.wrapping_add(1);
            ret = RegEnumValueA(
                hkey,
                fresh,
                core::ptr::addr_of_mut!(name) as LPSTR,
                core::ptr::addr_of_mut!(name_len),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(type_),
                core::ptr::addr_of_mut!(value) as *mut BYTE,
                core::ptr::addr_of_mut!(value_len),
            );
            if ret != 0 || type_ != REG_DWORD as DWORD {
                continue;
            }

            if lstrcmpiA(core::ptr::addr_of!(name) as LPCSTR, facename) == 0 {
                *enabled = (value != 0) as BOOL;
                break;
            }
        }
        RegCloseKey(hkey);
    }

    TRACE!(
        "embedding %s for %s\n",
        if *enabled != 0 { b"enabled\0".as_ptr() as LPCSTR } else { b"disabled\0".as_ptr() as LPCSTR },
        debugstr_a(facename)
    );
    return E_NONE as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn TTIsEmbeddingEnabled(hDC: HDC, enabled: *mut BOOL) -> LONG {
    let mut otm: *mut OUTLINETEXTMETRICA = core::ptr::null_mut();
    let mut ret: LONG = 0;
    let mut len: UINT = 0;

    if hDC.is_null() {
        return (E_HDCINVALID) as LONG;
    }

    len = GetOutlineTextMetricsA(hDC, 0, core::ptr::null_mut());
    if len == 0 {
        return (E_ERRORACCESSINGFACENAME) as LONG;
    }

    otm = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as *mut OUTLINETEXTMETRICA;
    if otm.is_null() {
        return (E_NOFREEMEMORY) as LONG;
    }

    GetOutlineTextMetricsA(hDC, len, otm as LPOUTLINETEXTMETRICA);
    ret = TTIsEmbeddingEnabledForFacename((otm as LPCSTR).offset((*otm).otmpFaceName as ULONG_PTR as isize), enabled);
    HeapFree(GetProcessHeap(), 0, otm as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn TTDeleteEmbeddedFont(
    hFontReference: HANDLE,
    flags: ULONG,
    status: *mut ULONG,
) -> LONG {
    FIXME!("%p, %#lx, %p stub\n", hFontReference, flags, status);
    (E_API_NOTIMPL as i32)
}
