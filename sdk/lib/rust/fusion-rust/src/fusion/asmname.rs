// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IUnknown: GUID = _GUID {
    Data1: 0 as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IAssemblyName: GUID = _GUID {
    Data1: 0xcd193bc0 as ::core::ffi::c_uint,
    Data2: 0xb4bc as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut separator: [WCHAR; 3] = [
    ',' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut version: [WCHAR; 8] = [
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut culture: [WCHAR; 8] = [
    'C' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut pubkey: [WCHAR; 15] = [
    'P' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'K' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut procarch: [WCHAR; 22] = [
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

// COBJMACROS and INITGUID are valueless feature flags with no Rust item.
// WINE_DEFAULT_DEBUG_CHANNEL(fusion) is a debug-channel registration macro, handled by the crate's DPRINT/ERR macros.

#[repr(C)]
pub struct IAssemblyNameImpl {
    pub IAssemblyName_iface: IAssemblyName,

    pub path: LPWSTR,

    pub displayname: LPWSTR,
    pub name: LPWSTR,
    pub culture: LPWSTR,
    pub procarch: LPWSTR,

    pub version: [WORD; 4],
    pub versize: DWORD,

    pub pubkey: [BYTE; 8],
    pub haspubkey: BOOL,

    pub pekind: PEKIND,

    pub ref_: LONG,
}

pub const CHARS_PER_PUBKEY: i32 = 16;


unsafe extern "C" fn impl_from_IAssemblyName(mut iface: *mut IAssemblyName) -> *mut IAssemblyNameImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(IAssemblyNameImpl, IAssemblyName_iface))
        as *mut IAssemblyNameImpl;
}

unsafe extern "system" fn IAssemblyNameImpl_QueryInterface(iface: *mut IAssemblyName, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);

    *ppobj = core::ptr::null_mut();

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IAssemblyName))) != 0)
    {
        IAssemblyName_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IAssemblyName_iface) as LPVOID;
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", This, debugstr_guid(riid), ppobj);
    return E_NOINTERFACE;
}
unsafe extern "system" fn IAssemblyNameImpl_AddRef(iface: *mut IAssemblyName) -> ULONG {
    let mut This: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    let mut refCount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("(%p)->(ref before = %lu)\n", This, refCount.wrapping_sub(1 as ULONG));

    return refCount;
}

unsafe extern "system" fn IAssemblyNameImpl_Release(mut iface: *mut IAssemblyName) -> ULONG {
    let mut This: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    let mut refCount: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p)->(ref before = %lu)\n", This, refCount.wrapping_add(1 as ULONG));
    if refCount == 0 {
        free((*This).path as *mut ::core::ffi::c_void);
        free((*This).displayname as *mut ::core::ffi::c_void);
        free((*This).name as *mut ::core::ffi::c_void);
        free((*This).culture as *mut ::core::ffi::c_void);
        free((*This).procarch as *mut ::core::ffi::c_void);
        free(This as *mut ::core::ffi::c_void);
    }
    return refCount;
}
unsafe extern "system" fn IAssemblyNameImpl_SetProperty(
    iface: *mut IAssemblyName,
    PropertyId: DWORD,
    pvProperty: LPVOID,
    cbProperty: DWORD,
) -> HRESULT {
    // FIXME("(%p, %ld, %p, %ld) stub!\n", iface, PropertyId, pvProperty, cbProperty);
    E_NOTIMPL
}

unsafe extern "system" fn IAssemblyNameImpl_GetProperty(
    iface: *mut IAssemblyName,
    PropertyId: DWORD,
    pvProperty: LPVOID,
    pcbProperty: LPDWORD,
) -> HRESULT {
    let name: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    let mut size: DWORD;

    size = *pcbProperty;
    match PropertyId {
        ASM_NAME_NULL_PUBLIC_KEY | ASM_NAME_NULL_PUBLIC_KEY_TOKEN => {
            if (*name).haspubkey != 0 {
                return S_OK;
            }
            return S_FALSE;
        }

        ASM_NAME_NULL_CUSTOM => {
            return S_OK;
        }

        ASM_NAME_NAME => {
            *pcbProperty = 0 as DWORD;
            if !(*name).name.is_null() {
                *pcbProperty = ((lstrlenW((*name).name as LPCWSTR)
                    + 1 as ::core::ffi::c_int)
                    * 2 as ::core::ffi::c_int) as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                lstrcpyW(pvProperty as LPWSTR, (*name).name as LPCWSTR);
            }
        }

        ASM_NAME_MAJOR_VERSION => {
            *pcbProperty = 0 as DWORD;
            if (*name).versize >= 1 as DWORD {
                *pcbProperty = ::core::mem::size_of::<WORD>() as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                *(pvProperty as *mut WORD) =
                    (*name).version[0 as usize];
            }
        }

        ASM_NAME_MINOR_VERSION => {
            *pcbProperty = 0 as DWORD;
            if (*name).versize >= 2 as DWORD {
                *pcbProperty = ::core::mem::size_of::<WORD>() as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                *(pvProperty as *mut WORD) =
                    (*name).version[1 as usize];
            }
        }

        ASM_NAME_BUILD_NUMBER => {
            *pcbProperty = 0 as DWORD;
            if (*name).versize >= 3 as DWORD {
                *pcbProperty = ::core::mem::size_of::<WORD>() as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                *(pvProperty as *mut WORD) =
                    (*name).version[2 as usize];
            }
        }

        ASM_NAME_REVISION_NUMBER => {
            *pcbProperty = 0 as DWORD;
            if (*name).versize >= 4 as DWORD {
                *pcbProperty = ::core::mem::size_of::<WORD>() as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                *(pvProperty as *mut WORD) =
                    (*name).version[3 as usize];
            }
        }

        ASM_NAME_CULTURE => {
            *pcbProperty = 0 as DWORD;
            if !(*name).culture.is_null() {
                *pcbProperty = ((lstrlenW((*name).culture as LPCWSTR)
                    + 1 as ::core::ffi::c_int)
                    * 2 as ::core::ffi::c_int) as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                lstrcpyW(pvProperty as LPWSTR, (*name).culture as LPCWSTR);
            }
        }

        ASM_NAME_PUBLIC_KEY_TOKEN => {
            *pcbProperty = 0 as DWORD;
            if (*name).haspubkey != 0 {
                *pcbProperty = (::core::mem::size_of::<DWORD>() as DWORD)
                    * 2 as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                memcpy(
                    pvProperty as *mut ::core::ffi::c_void,
                    core::ptr::addr_of_mut!((*name).pubkey) as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<DWORD>() as usize)
                        * (2 as usize),
                );
            }
        }

        ASM_NAME_ARCHITECTURE => {
            *pcbProperty = 0 as DWORD;
            if (*name).pekind as ::core::ffi::c_uint
                != peNone as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                *pcbProperty = ::core::mem::size_of::<PEKIND>() as DWORD;
                if size < *pcbProperty {
                    return STRSAFE_E_INSUFFICIENT_BUFFER;
                }
                *(pvProperty as *mut PEKIND) = (*name).pekind;
            }
        }

        _ => {
            *pcbProperty = 0 as DWORD;
        }
    }

    return S_OK;
}
unsafe extern "system" fn IAssemblyNameImpl_Finalize(iface: *mut IAssemblyName) -> HRESULT {
    // FIXME("(%p) stub!\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn IAssemblyNameImpl_GetDisplayName(
    iface: *mut IAssemblyName,
    szDisplayName: LPOLESTR,
    pccDisplayName: LPDWORD,
    dwDisplayFlags: DWORD,
) -> HRESULT {
    static equals: [u16; 2] = [0x003Du16, 0x0000];
    let name: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    let mut verstr: [WCHAR; 30] = [0; 30];
    let mut cultureval: *mut WCHAR = core::ptr::null_mut();
    let mut size: DWORD = 0;

    if dwDisplayFlags == 0 {
        if (*name).displayname.is_null() || *(*name).displayname == 0 {
            return FUSION_E_INVALID_NAME;
        }

        size = (lstrlenW((*name).displayname as LPCWSTR) + 1) as DWORD;

        if *pccDisplayName < size {
            *pccDisplayName = size;
            return E_NOT_SUFFICIENT_BUFFER;
        }

        if !szDisplayName.is_null() {
            lstrcpyW(szDisplayName as LPWSTR, (*name).displayname as LPCWSTR);
        }
        *pccDisplayName = size;

        return S_OK;
    }

    if (*name).name.is_null() || *(*name).name == 0 {
        return FUSION_E_INVALID_NAME;
    }

    /* Verify buffer size is sufficient */
    size = (lstrlenW((*name).name as LPCWSTR) + 1) as DWORD;

    if (dwDisplayFlags & ASM_DISPLAYF_VERSION) != 0 && (*name).versize > 0 {
        static spec: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
        static period: [u16; 2] = [0x002Eu16, 0x0000];
        let mut i: DWORD = 0;

        wsprintfW(
            core::ptr::addr_of_mut!(verstr) as LPWSTR,
            core::ptr::addr_of!(spec) as LPCWSTR,
            (*name).version[0 as usize] as i32,
        );

        i = 1 as DWORD;
        while i < (*name).versize {
            let mut value: [WCHAR; 6] = [0; 6];
            wsprintfW(
                core::ptr::addr_of_mut!(value) as LPWSTR,
                core::ptr::addr_of!(spec) as LPCWSTR,
                (*name).version[i as usize] as i32,
            );

            lstrcatW(
                core::ptr::addr_of_mut!(verstr) as LPWSTR,
                core::ptr::addr_of!(period) as LPCWSTR,
            );
            lstrcatW(
                core::ptr::addr_of_mut!(verstr) as LPWSTR,
                core::ptr::addr_of!(value) as LPCWSTR,
            );
            i = i.wrapping_add(1);
        }

        size = size.wrapping_add(
            (lstrlenW(core::ptr::addr_of!(separator) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(version) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(equals) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of_mut!(verstr) as LPCWSTR)) as DWORD,
        );
    }

    if (dwDisplayFlags & ASM_DISPLAYF_CULTURE) != 0 && !(*name).culture.is_null() {
        static neutral: [u16; 8] = [0x006Eu16, 0x0065, 0x0075, 0x0074, 0x0072, 0x0061, 0x006C, 0x0000];

        cultureval = (if lstrlenW((*name).culture as LPCWSTR) == 2 {
            (*name).culture
        } else {
            core::ptr::addr_of!(neutral) as *const WCHAR as LPWSTR
        }) as *mut WCHAR;
        size = size.wrapping_add(
            (lstrlenW(core::ptr::addr_of!(separator) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(culture) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(equals) as LPCWSTR)
                + lstrlenW(cultureval as LPCWSTR)) as DWORD,
        );
    }

    if (dwDisplayFlags & ASM_DISPLAYF_PUBLIC_KEY_TOKEN) != 0 && (*name).haspubkey != 0 {
        size = size.wrapping_add(
            (lstrlenW(core::ptr::addr_of!(separator) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(pubkey) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(equals) as LPCWSTR)
                + CHARS_PER_PUBKEY) as DWORD,
        );
    }

    if (dwDisplayFlags & ASM_DISPLAYF_PROCESSORARCHITECTURE) != 0 && !(*name).procarch.is_null() {
        size = size.wrapping_add(
            (lstrlenW(core::ptr::addr_of!(separator) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(procarch) as LPCWSTR)
                + lstrlenW(core::ptr::addr_of!(equals) as LPCWSTR)
                + lstrlenW((*name).procarch as LPCWSTR)) as DWORD,
        );
    }

    if size > *pccDisplayName {
        *pccDisplayName = size;
        return E_NOT_SUFFICIENT_BUFFER;
    }

    /* Construct the string */
    lstrcpyW(szDisplayName as LPWSTR, (*name).name as LPCWSTR);

    if (dwDisplayFlags & ASM_DISPLAYF_VERSION) != 0 && (*name).versize > 0 {
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(separator) as LPCWSTR);

        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(version) as LPCWSTR);
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(equals) as LPCWSTR);
        lstrcatW(
            szDisplayName as LPWSTR,
            core::ptr::addr_of_mut!(verstr) as LPCWSTR,
        );
    }

    if (dwDisplayFlags & ASM_DISPLAYF_CULTURE) != 0 && !(*name).culture.is_null() {
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(separator) as LPCWSTR);

        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(culture) as LPCWSTR);
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(equals) as LPCWSTR);
        lstrcatW(szDisplayName as LPWSTR, cultureval as LPCWSTR);
    }

    if (dwDisplayFlags & ASM_DISPLAYF_PUBLIC_KEY_TOKEN) != 0 && (*name).haspubkey != 0 {
        let mut pkt: [WCHAR; (CHARS_PER_PUBKEY + 1) as usize] =
            [0; (CHARS_PER_PUBKEY + 1) as usize];
        static spec: [u16; 33] = [
    0x0025u16, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030,
    0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078,
    0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030,
    0x0032, 0x0078, 0x0000,
];

        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(separator) as LPCWSTR);

        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(pubkey) as LPCWSTR);
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(equals) as LPCWSTR);

        wsprintfW(
            core::ptr::addr_of_mut!(pkt) as LPWSTR,
            core::ptr::addr_of!(spec) as LPCWSTR,
            (*name).pubkey[0 as usize] as i32,
            (*name).pubkey[1 as usize] as i32,
            (*name).pubkey[2 as usize] as i32,
            (*name).pubkey[3 as usize] as i32,
            (*name).pubkey[4 as usize] as i32,
            (*name).pubkey[5 as usize] as i32,
            (*name).pubkey[6 as usize] as i32,
            (*name).pubkey[7 as usize] as i32,
        );

        lstrcatW(
            szDisplayName as LPWSTR,
            core::ptr::addr_of_mut!(pkt) as LPCWSTR,
        );
    }

    if (dwDisplayFlags & ASM_DISPLAYF_PROCESSORARCHITECTURE) != 0 && !(*name).procarch.is_null() {
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(separator) as LPCWSTR);

        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(procarch) as LPCWSTR);
        lstrcatW(szDisplayName as LPWSTR, core::ptr::addr_of!(equals) as LPCWSTR);
        lstrcatW(szDisplayName as LPWSTR, (*name).procarch as LPCWSTR);
    }

    *pccDisplayName = size;
    return S_OK;
}
unsafe extern "system" fn IAssemblyNameImpl_Reserved(
    iface: *mut IAssemblyName,
    refIID: REFIID,
    pUnkReserved1: *mut IUnknown,
    pUnkReserved2: *mut IUnknown,
    szReserved: LPCOLESTR,
    llReserved: LONGLONG,
    pvReserved: LPVOID,
    cbReserved: DWORD,
    ppReserved: *mut LPVOID,
) -> HRESULT {
    // TRACE("(%p, %s, %p, %p, %s, %s, %p, %ld, %p)\n", iface, debugstr_guid(refIID), pUnkReserved1, pUnkReserved2, debugstr_w(szReserved), wine_dbgstr_longlong(llReserved), pvReserved, cbReserved, ppReserved);
    E_NOTIMPL
}

unsafe extern "system" fn IAssemblyNameImpl_GetName(
    iface: *mut IAssemblyName,
    lpcwBuffer: LPDWORD,
    pwzName: *mut WCHAR,
) -> HRESULT {
    let name: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    let mut len: DWORD = 0;

    if !(*name).name.is_null() {
        len = (lstrlenW((*name).name as LPCWSTR) + 1) as DWORD;
    } else {
        len = 0;
    }

    if *lpcwBuffer < len {
        *lpcwBuffer = len;
        return E_NOT_SUFFICIENT_BUFFER;
    }
    if (*name).name.is_null() {
        *lpcwBuffer.offset(0 as isize) = 0;
    } else {
        lstrcpyW(pwzName as LPWSTR, (*name).name as LPCWSTR);
    }

    *lpcwBuffer = len;
    return S_OK;
}
unsafe extern "system" fn IAssemblyNameImpl_GetVersion(
    mut iface: *mut IAssemblyName,
    mut pdwVersionHi: LPDWORD,
    mut pdwVersionLow: LPDWORD,
) -> HRESULT {
    let mut name: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    WINE_TRACE!("(%p, %p, %p)\n", iface, pdwVersionHi, pdwVersionLow);
    *pdwVersionHi = 0 as DWORD;
    *pdwVersionLow = 0 as DWORD;
    if (*name).versize != 4 {
        return FUSION_E_INVALID_NAME;
    }
    *pdwVersionHi = (((((*name).version[0 as usize] as DWORD)
        << 16)
        + (*name).version[1 as usize] as DWORD)) as DWORD;
    *pdwVersionLow = (((((*name).version[2 as usize] as DWORD)
        << 16)
        + (*name).version[3 as usize] as DWORD)) as DWORD;
    return S_OK;
}

unsafe extern "system" fn IAssemblyNameImpl_IsEqual(
    iface: *mut IAssemblyName,
    pName: *mut IAssemblyName,
    flags: DWORD,
) -> HRESULT {
    let name1: *mut IAssemblyNameImpl = impl_from_IAssemblyName(iface);
    let name2: *mut IAssemblyNameImpl = impl_from_IAssemblyName(pName);

    TRACE!("(%p, %p, 0x%08lx)\n", iface, pName, flags);

    if pName.is_null() {
        return S_FALSE;
    }
    if (flags & !(ASM_CMPF_IL_ALL as DWORD)) != 0 {
        FIXME!("unsupported flags\n");
    }

    if (flags & (ASM_CMPF_NAME as DWORD)) != 0
        && lstrcmpW((*name1).name as LPCWSTR, (*name2).name as LPCWSTR) != 0
    {
        return S_FALSE;
    }
    if (*name1).versize != 0 && (*name2).versize != 0 {
        if (flags & (ASM_CMPF_MAJOR_VERSION as DWORD)) != 0
            && (*name1).version[0 as usize] as i32
                != (*name2).version[0 as usize] as i32
        {
            return S_FALSE;
        }
        if (flags & (ASM_CMPF_MINOR_VERSION as DWORD)) != 0
            && (*name1).version[1 as usize] as i32
                != (*name2).version[1 as usize] as i32
        {
            return S_FALSE;
        }
        if (flags & (ASM_CMPF_BUILD_NUMBER as DWORD)) != 0
            && (*name1).version[2 as usize] as i32
                != (*name2).version[2 as usize] as i32
        {
            return S_FALSE;
        }
        if (flags & (ASM_CMPF_REVISION_NUMBER as DWORD)) != 0
            && (*name1).version[3 as usize] as i32
                != (*name2).version[3 as usize] as i32
        {
            return S_FALSE;
        }
    }
    if (flags & (ASM_CMPF_PUBLIC_KEY_TOKEN as DWORD)) != 0
        && (*name1).haspubkey != 0
        && (*name2).haspubkey != 0
        && memcmp(
            core::ptr::addr_of_mut!((*name1).pubkey) as *const core::ffi::c_void,
            core::ptr::addr_of_mut!((*name2).pubkey) as *const core::ffi::c_void,
            core::mem::size_of::<[BYTE; 8]>() as usize,
        ) != 0
    {
        return S_FALSE;
    }

    if (flags & (ASM_CMPF_CULTURE as DWORD)) != 0
        && !(*name1).culture.is_null()
        && !(*name2).culture.is_null()
        && lstrcmpW((*name1).culture as LPCWSTR, (*name2).culture as LPCWSTR) != 0
    {
        return S_FALSE;
    }

    return S_OK;
}
unsafe extern "system" fn IAssemblyNameImpl_Clone(
    iface: *mut IAssemblyName,
    pName: *mut *mut IAssemblyName,
) -> HRESULT {
    // FIXME("(%p, %p) stub!\n", iface, pName);
    E_NOTIMPL
}

unsafe extern "C" fn unsafe_impl_from_IAssemblyName(iface: *mut IAssemblyName) -> *mut IAssemblyNameImpl {
    assert!((*iface).lpVtbl == &raw const AssemblyNameVtbl);

    return impl_from_IAssemblyName(iface);
}
#[no_mangle]
pub unsafe extern "C" fn IAssemblyName_SetPath(iface: *mut IAssemblyName, path: LPCWSTR) -> HRESULT {
    let name: *mut IAssemblyNameImpl = unsafe_impl_from_IAssemblyName(iface);

    (*name).path = wcsdup(path) as LPWSTR;
    if (*name).path.is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn IAssemblyName_GetPath(iface: *mut IAssemblyName, buf: LPWSTR, len: *mut ULONG) -> HRESULT {
    let mut buffer_size: ULONG = *len;
    let mut name: *mut IAssemblyNameImpl = unsafe_impl_from_IAssemblyName(iface);

    if (*name).path.is_null() {
        return S_OK;
    }

    if buf.is_null() {
        buffer_size = 0;
    }

    *len = (lstrlenW((*name).path as LPCWSTR) + 1) as ULONG;

    if *len <= buffer_size {
        lstrcpyW(buf, (*name).path as LPCWSTR);
    } else {
        return E_NOT_SUFFICIENT_BUFFER;
    }

    return S_OK;
}

unsafe extern "C" fn parse_version(name: *mut IAssemblyNameImpl, version_local: LPWSTR) -> HRESULT {
    let mut beg: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut end: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    beg = version_local;
    while i < 4 as ::core::ffi::c_int {
        if *beg == 0 {
            return S_OK;
        }
        end = wcschr(beg as *const WCHAR, '.' as i32 as WCHAR) as LPWSTR;
        if !end.is_null() {
            *end = '\0' as i32 as WCHAR;
        }
        (*name).version[i as usize] = wcstol(
            beg as *const WCHAR,
            ::core::ptr::null_mut::<*mut WCHAR>(),
            10 as ::core::ffi::c_int,
        ) as WORD;
        (*name).versize = (*name).versize.wrapping_add(1);
        if end.is_null() && i < 3 as ::core::ffi::c_int {
            return S_OK;
        }
        beg = end.offset(1 as isize);
        i += 1;
    }
    return S_OK;
}

unsafe extern "C" fn parse_culture(
    name: *mut IAssemblyNameImpl,
    culture_local: LPCWSTR,
) -> HRESULT {
    if lstrlenW(culture_local) == 2 {
        (*name).culture = wcsdup(culture_local) as LPWSTR;
    } else {
        (*name).culture = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr()) as LPWSTR;
    }

    return S_OK;
}

unsafe extern "C" fn is_hex(c: WCHAR) -> BOOL {
    return ((c >= 'a' as WCHAR && c <= 'f' as WCHAR)
        || (c >= 'A' as WCHAR && c <= 'F' as WCHAR)
        || (c >= '0' as WCHAR && c <= '9' as WCHAR)) as BOOL;
}

unsafe extern "C" fn hextobyte(c: WCHAR) -> BYTE {
    if c as i32 >= '0' as i32 && c as i32 <= '9' as i32 {
        return (c as i32 - '0' as i32) as BYTE;
    }
    if c as i32 >= 'A' as i32 && c as i32 <= 'F' as i32 {
        return (c as i32 - 'A' as i32 + 10) as BYTE;
    }
    if c as i32 >= 'a' as i32 && c as i32 <= 'f' as i32 {
        return (c as i32 - 'a' as i32 + 10) as BYTE;
    }
    return 0 as BYTE;
}

unsafe extern "C" fn parse_pubkey(name: *mut IAssemblyNameImpl, pubkey_local: LPCWSTR) -> HRESULT {
    let mut i: ::core::ffi::c_int;
    let mut val: BYTE;
    static mut nullstr: [WCHAR; 5] = [0x006Eu16, 0x0075, 0x006C, 0x006C, 0x0000];

    if lstrcmpiW(pubkey_local, core::ptr::addr_of!(nullstr) as LPCWSTR) == 0 {
        return FUSION_E_PRIVATE_ASM_DISALLOWED;
    }

    if lstrlenW(pubkey_local) < CHARS_PER_PUBKEY {
        return FUSION_E_INVALID_NAME;
    }

    i = 0;
    while i < CHARS_PER_PUBKEY {
        if is_hex(*pubkey_local.offset(i as isize)) == 0 {
            return FUSION_E_INVALID_NAME;
        }
        i += 1;
    }

    (*name).haspubkey = (TRUE as i32);

    i = 0;
    while i < CHARS_PER_PUBKEY {
        val = (((hextobyte(*pubkey_local.offset(i as isize)) as ::core::ffi::c_int)
            << 4)
            + hextobyte(*pubkey_local.offset((i + 1) as isize))
                as ::core::ffi::c_int) as BYTE;
        (*name).pubkey[(i / 2) as usize] = val as BYTE;
        i += 2;
    }

    return S_OK;
}

unsafe extern "C" fn parse_procarch(name: *mut IAssemblyNameImpl, procarch_local: LPCWSTR) -> HRESULT {
    static msilW: [u16; 5] = [0x006Du16, 0x0073, 0x0069, 0x006C, 0x0000];
    static x86W: [u16; 4] = [0x0078u16, 0x0038, 0x0036, 0x0000];
    static ia64W: [u16; 5] = [0x0069u16, 0x0061, 0x0036, 0x0034, 0x0000];
    static amd64W: [u16; 6] = [0x0061u16, 0x006D, 0x0064, 0x0036, 0x0034, 0x0000];

    if lstrcmpiW(procarch_local, core::ptr::addr_of!(msilW) as LPCWSTR) != 0 {
        // handled below
    } else {
        (*name).pekind = peMSIL;
        return S_OK;
    }
    if lstrcmpiW(procarch_local, core::ptr::addr_of!(x86W) as LPCWSTR) == 0 {
        (*name).pekind = peI386;
    } else if lstrcmpiW(procarch_local, core::ptr::addr_of!(ia64W) as LPCWSTR) == 0 {
        (*name).pekind = peIA64;
    } else if lstrcmpiW(procarch_local, core::ptr::addr_of!(amd64W) as LPCWSTR) == 0 {
        (*name).pekind = peAMD64;
    } else {
        ERR!("unrecognized architecture: %s\n", wine_dbgstr_w(procarch_local));
        return FUSION_E_INVALID_NAME;
    }

    return S_OK;
}

unsafe extern "C" fn parse_value(mut str: *const WCHAR, mut len: ::core::ffi::c_uint) -> *mut WCHAR {
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut p: *const WCHAR = str;
    let mut quoted: BOOL = (FALSE) as BOOL;
    let mut i: ::core::ffi::c_uint = 0;

    ret = malloc(
        (len.wrapping_add(1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    if *p == '"' as WCHAR {
        quoted = (TRUE) as BOOL;
        p = p.add(1);
    }
    while *p != 0 && *p != '"' as WCHAR {
        *ret.add(i as usize) = *p;
        p = p.add(1);
        i = i.wrapping_add(1);
    }
    if (quoted != 0 && *p != '"' as WCHAR) || (quoted == 0 && *p == '"' as WCHAR) {
        free(ret as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    *ret.add(i as usize) = 0 as WCHAR;
    return ret;
}

unsafe extern "C" fn parse_display_name(name: *mut IAssemblyNameImpl, szAssemblyName: LPCWSTR) -> HRESULT {
    let mut str: LPWSTR = core::ptr::null_mut();
    let mut save: LPWSTR = core::ptr::null_mut();
    let mut ptr: LPWSTR = core::ptr::null_mut();
    let mut ptr2: LPWSTR = core::ptr::null_mut();
    let mut value: LPWSTR = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut done: BOOL = (FALSE) as BOOL;

    if szAssemblyName.is_null() {
        return S_OK;
    }

    (*name).displayname = wcsdup(szAssemblyName as *const WCHAR) as LPWSTR;
    if (*name).displayname.is_null() {
        return E_OUTOFMEMORY;
    }

    str = wcsdup(szAssemblyName as *const WCHAR) as LPWSTR;
    save = str;
    'done: {
        if str.is_null() {
            hr = E_OUTOFMEMORY;
            break 'done;
        }

        ptr = wcschr(str as *const WCHAR, ',' as WCHAR) as LPWSTR;
        if !ptr.is_null() {
            *ptr = 0 as WCHAR;
        }

        /* no ',' but ' ' only */
        if ptr.is_null() && !wcschr(str as *const WCHAR, ' ' as WCHAR).is_null() {
            hr = FUSION_E_INVALID_NAME;
            break 'done;
        }

        (*name).name = wcsdup(str as *const WCHAR) as LPWSTR;
        if (*name).name.is_null() {
            hr = E_OUTOFMEMORY;
            break 'done;
        }

        if ptr.is_null() {
            break 'done;
        }

        str = ptr.offset(1 as isize);
        while done == 0 {
            ptr = wcschr(str as *const WCHAR, '=' as WCHAR) as LPWSTR;
            if ptr.is_null() {
                hr = FUSION_E_INVALID_NAME;
                break 'done;
            }

            let fresh15 = ptr;
            ptr = ptr.offset(1);
            *fresh15 = 0 as WCHAR;
            if *ptr == 0 {
                hr = FUSION_E_INVALID_NAME;
                break 'done;
            }

            ptr2 = wcschr(ptr as *const WCHAR, ',' as WCHAR) as LPWSTR;
            if ptr2.is_null() {
                ptr2 = wcschr(ptr as *const WCHAR, 0 as WCHAR) as LPWSTR;
                if ptr2.is_null() {
                    hr = FUSION_E_INVALID_NAME;
                    break 'done;
                }

                done = (TRUE) as BOOL;
            }

            *ptr2 = 0 as WCHAR;
            value = parse_value(ptr as *const WCHAR, ptr2.offset_from(ptr) as core::ffi::c_uint) as LPWSTR;
            if value.is_null() {
                hr = FUSION_E_INVALID_NAME;
                break 'done;
            }

            while *str == ' ' as WCHAR {
                str = str.offset(1);
            }

            if lstrcmpiW(str as LPCWSTR, core::ptr::addr_of!(version) as LPCWSTR) == 0 {
                hr = parse_version(name, value);
            } else if lstrcmpiW(str as LPCWSTR, core::ptr::addr_of!(culture) as LPCWSTR) == 0 {
                hr = parse_culture(name, value as LPCWSTR);
            } else if lstrcmpiW(str as LPCWSTR, core::ptr::addr_of!(pubkey) as LPCWSTR) == 0 {
                hr = parse_pubkey(name, value as LPCWSTR);
            } else if lstrcmpiW(str as LPCWSTR, core::ptr::addr_of!(procarch) as LPCWSTR) == 0 {
                (*name).procarch = value;
                value = core::ptr::null_mut();

                hr = parse_procarch(name, (*name).procarch as LPCWSTR);
            }
            free(value as *mut core::ffi::c_void);

            if hr < 0 {
                break 'done;
            }

            str = ptr2.offset(1 as isize);
        }
    }

    free(save as *mut core::ffi::c_void);
    if hr < 0 {
        free((*name).displayname as *mut core::ffi::c_void);
        free((*name).name as *mut core::ffi::c_void);
        free((*name).culture as *mut core::ffi::c_void);
        free((*name).procarch as *mut core::ffi::c_void);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CreateAssemblyNameObject(
    mut ppAssemblyNameObj: *mut *mut IAssemblyName,
    mut szAssemblyName: LPCWSTR,
    mut dwFlags: DWORD,
    mut pvReserved: LPVOID,
) -> HRESULT {
    let mut name: *mut IAssemblyNameImpl = core::ptr::null_mut::<IAssemblyNameImpl>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p, %s, %08lx, %p)\n", ppAssemblyNameObj, debugstr_w(szAssemblyName as *const WCHAR), dwFlags, pvReserved);
    if ppAssemblyNameObj.is_null() {
        return E_INVALIDARG;
    }
    if dwFlags & CANOF_PARSE_DISPLAY_NAME as DWORD != 0
        && (szAssemblyName.is_null() || *szAssemblyName == 0)
    {
        return E_INVALIDARG;
    }
    name = calloc(
        1 as size_t,
        core::mem::size_of::<IAssemblyNameImpl>() as size_t,
    ) as *mut IAssemblyNameImpl;
    if name.is_null() {
        return E_OUTOFMEMORY;
    }
    (*name).IAssemblyName_iface.lpVtbl = core::ptr::addr_of!(AssemblyNameVtbl);
    (*name).ref_ = 1 as LONG;
    hr = parse_display_name(name, szAssemblyName);
    if hr < 0 as HRESULT {
        free(name as *mut core::ffi::c_void);
        return hr;
    }
    *ppAssemblyNameObj = core::ptr::addr_of_mut!((*name).IAssemblyName_iface);
    return S_OK;
}

// COM vtable tables — generated from asmname.c by vtbl_gen.py
/// asmname.c:500 `static const IAssemblyNameVtbl AssemblyNameVtbl`  (slot order: rust:types_amd64.rs)
pub static AssemblyNameVtbl: IAssemblyNameVtbl = IAssemblyNameVtbl {
    QueryInterface: Some(IAssemblyNameImpl_QueryInterface),
    AddRef: Some(IAssemblyNameImpl_AddRef),
    Release: Some(IAssemblyNameImpl_Release),
    SetProperty: Some(IAssemblyNameImpl_SetProperty),
    GetProperty: Some(IAssemblyNameImpl_GetProperty),
    Finalize: Some(IAssemblyNameImpl_Finalize),
    GetDisplayName: Some(IAssemblyNameImpl_GetDisplayName),
    Reserved: Some(IAssemblyNameImpl_Reserved),
    GetName: Some(IAssemblyNameImpl_GetName),
    GetVersion: Some(IAssemblyNameImpl_GetVersion),
    IsEqual: Some(IAssemblyNameImpl_IsEqual),
    Clone: Some(IAssemblyNameImpl_Clone),
};
