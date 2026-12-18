//! `dll/win32/shell32/prop.cpp` + `prop.h` — the [PROP]VARIANT helpers upstream added in
//! c891aefdcff ("Implement CFolder[Item] getters/setters") and grew in a5f51269c88.
//!
//! Upstream's CMakeLists never compiled prop.cpp into this tree's shell32 (it arrived after
//! CFolder.cpp / CFolderItems.cpp / CShellDispatch.cpp, its only callers, were flipped to
//! Rust), so none of its symbols exist anywhere else. Hand-ported, and only the parts the
//! Rust CFolder / CFolderItem / CFolderItems call. NOT ported yet (no Rust caller):
//! `SHELL_VariantToPropVariant`, `SHELL_PropVariantChangeType` (with their PROPSYS
//! LoadLibrary/fallback pair and `SHELL_VariantCopy`), and the `VariantTimeToFileTime` inline.
//!
//! Everything here has plain C++ linkage upstream (or is a header inline), so nothing is
//! `#[no_mangle]`: these are crate-internal Rust functions.

use crate::prelude::*;
use crate::shell32::sdk_consts::{
    PIDSI_COMMENTS, PID_STG_ATTRIBUTES, PID_STG_NAME, PID_STG_SIZE, PID_STG_STORAGETYPE,
    PID_STG_WRITETIME,
};

/// `VariantToIdlist` — upstream a5f51269c88 moved it from CShellDispatch.cpp into prop.cpp.
/// The Rust body stays in `shell_dispatch.rs`, where it was translated; this is its prop.h
/// name.
pub use crate::shell_dispatch::VariantToIdlist;

// wtypes.h VARENUM members this module tests for.
pub const VT_I4: VARTYPE = 3;
pub const VT_DISPATCH: VARTYPE = 9;
pub const VT_VARIANT: VARTYPE = 12;
pub const VT_UNKNOWN: VARTYPE = 13;
pub const VT_BYREF: VARTYPE = 0x4000;

/// `PSGUID_STORAGE` {B725F130-47EF-101A-A5F1-02608C9EEBAC}.
// `ntdll_sys::nt::GUID`, the type `PROPERTYKEY::fmtid` has (the prelude's `GUID` is com-sys's).
const PSGUID_STORAGE: ntdll_sys::nt::GUID = ntdll_sys::nt::GUID {
    Data1: 0xb725f130,
    Data2: 0x47ef,
    Data3: 0x101a,
    Data4: [0xa5, 0xf1, 0x02, 0x60, 0x8c, 0x9e, 0xeb, 0xac],
};
/// `PSGUID_SUMMARYINFORMATION` {F29F85E0-4FF9-1068-AB91-08002B27B3D9}.
const PSGUID_SUMMARYINFORMATION: ntdll_sys::nt::GUID = ntdll_sys::nt::GUID {
    Data1: 0xf29f85e0,
    Data2: 0x4ff9,
    Data3: 0x1068,
    Data4: [0xab, 0x91, 0x08, 0x00, 0x2b, 0x27, 0xb3, 0xd9],
};

// prop.h `DEFINE_SHELL32PROPERTYKEY` (the SHELL32_NOPROPSYSLIB arm, which is the one built:
// "PropSys does not yet have all the PKEY_'s we need").
pub static PKEY_Size: PROPERTYKEY = PROPERTYKEY { fmtid: PSGUID_STORAGE, pid: PID_STG_SIZE };
pub static PKEY_FileAttributes: PROPERTYKEY = PROPERTYKEY { fmtid: PSGUID_STORAGE, pid: PID_STG_ATTRIBUTES };
pub static PKEY_DateModified: PROPERTYKEY = PROPERTYKEY { fmtid: PSGUID_STORAGE, pid: PID_STG_WRITETIME };
pub static PKEY_ItemTypeText: PROPERTYKEY = PROPERTYKEY { fmtid: PSGUID_STORAGE, pid: PID_STG_STORAGETYPE };
pub static PKEYSHELL32_Name: PROPERTYKEY = PROPERTYKEY { fmtid: PSGUID_STORAGE, pid: PID_STG_NAME };
pub static PKEYSHELL32_Comments: PROPERTYKEY = PROPERTYKEY { fmtid: PSGUID_SUMMARYINFORMATION, pid: PIDSI_COMMENTS };

/// One `g_PkMap` row: a legacy (pre-Vista `ExtendedProperty`) name and its key.
struct SHELL32PKEYMAP {
    pszLegacyName: &'static [u16],
    pkey: &'static PROPERTYKEY,
}

/// ASCII-to-UTF-16 for the fixed legacy names below; `N` includes the terminator.
const fn wz<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = s[i] as u16;
        i += 1;
    }
    out
}

static WZ_NAME: [u16; 5] = wz(b"Name\0");
static WZ_TYPE: [u16; 5] = wz(b"Type\0");
static WZ_SIZE: [u16; 5] = wz(b"Size\0");
static WZ_ATTRIBUTES: [u16; 11] = wz(b"Attributes\0");
static WZ_WRITE: [u16; 6] = wz(b"Write\0");
static WZ_DOCCOMMENTS: [u16; 12] = wz(b"DocComments\0");

// learn.microsoft.com/en-us/windows/win32/api/propsys/nf-propsys-psgetpropertydescriptionbyname
static g_PkMap: [SHELL32PKEYMAP; 6] = [
    SHELL32PKEYMAP { pszLegacyName: &WZ_NAME, pkey: &PKEYSHELL32_Name },
    SHELL32PKEYMAP { pszLegacyName: &WZ_TYPE, pkey: &PKEY_ItemTypeText }, // System.ItemTypeText
    SHELL32PKEYMAP { pszLegacyName: &WZ_SIZE, pkey: &PKEY_Size }, // System.Size
    SHELL32PKEYMAP { pszLegacyName: &WZ_ATTRIBUTES, pkey: &PKEY_FileAttributes }, // System.FileAttributes
    SHELL32PKEYMAP { pszLegacyName: &WZ_WRITE, pkey: &PKEY_DateModified }, // System.DateModified
    SHELL32PKEYMAP { pszLegacyName: &WZ_DOCCOMMENTS, pkey: &PKEYSHELL32_Comments }, // System.Comment
];

unsafe fn SHELL_GetPropertyKeyFromLegacyName(pszString: LPCWSTR) -> *const PROPERTYKEY {
    for entry in g_PkMap.iter() {
        if _wcsicmp(entry.pszLegacyName.as_ptr(), pszString) == 0 {
            return entry.pkey;
        }
    }
    core::ptr::null()
}

/// The pre-Vista `PSPropertyKeyFromString` stand-in: "{fmtid} pid" (also "{fmtid},pid").
unsafe fn SHELL_PropertyKeyFromPropertyKeyString(mut pszString: LPCWSTR, pkey: *mut PROPERTYKEY) -> HRESULT {
    if crate::wine::shellord::GUIDFromStringW(pszString, core::ptr::addr_of_mut!((*pkey).fmtid).cast()) != 0 {
        // A GUID string is exactly 38 characters, braces included.
        pszString = pszString.add(38);
        while *pszString == b',' as u16 || *pszString == b' ' as u16 {
            pszString = pszString.add(1);
        }
        (*pkey).pid = StrToIntW(pszString) as DWORD;
        if (*pkey).pid != 0 {
            return S_OK;
        }
    }
    E_INVALIDARG
}

/// `const PROPERTYKEY* SHELL_GetPropertyKeyFromString(PCWSTR pszString, PROPERTYKEY *pkey)`:
/// either `pkey` filled from a "{fmtid} pid" string, or a static key for a legacy name, or
/// NULL.
pub unsafe fn SHELL_GetPropertyKeyFromString(pszString: LPCWSTR, pkey: *mut PROPERTYKEY) -> *const PROPERTYKEY {
    // Diverges from the C: a NULL BSTR is a valid empty string to script callers, but
    // GUIDFromStringW and _wcsicmp would both dereference it. No key matches "".
    if pszString.is_null() {
        return core::ptr::null();
    }
    if SHELL_PropertyKeyFromPropertyKeyString(pszString, pkey) >= 0 {
        return pkey;
    }
    SHELL_GetPropertyKeyFromLegacyName(pszString)
}

/// prop.h `static inline VARIANT* VariantDerefVariant(const VARIANT *pV)`: look through one
/// VT_BYREF|VT_VARIANT level.
#[inline]
pub unsafe fn VariantDerefVariant(pV: *const VARIANT) -> *mut VARIANT {
    if V_VT!(pV) == (VT_BYREF | VT_VARIANT) && !(*pV).n1.n2.n3.pvarVal.is_null() {
        return (*pV).n1.n2.n3.pvarVal.cast();
    }
    pV as *mut VARIANT
}

/// `HRESULT VariantQueryInterface(VARIANT *pV, REFIID riid, void **ppv)`: QI the object a
/// VT_DISPATCH / VT_UNKNOWN (or VT_DISPATCH|VT_BYREF) variant holds.
pub unsafe fn VariantQueryInterface(pV: *mut VARIANT, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    let pV = VariantDerefVariant(pV);
    let vt = V_VT!(pV);
    let punk: *mut IUnknown = if vt == (VT_DISPATCH | VT_BYREF) {
        let pp = (*pV).n1.n2.n3.ppdispVal;
        if pp.is_null() || (*pp).is_null() {
            return E_UNEXPECTED;
        }
        (*pp).cast()
    } else if vt == VT_DISPATCH || vt == VT_UNKNOWN {
        let p: *mut IUnknown = (*pV).n1.n2.n3.punkVal.cast();
        if p.is_null() {
            return E_UNEXPECTED;
        }
        p
    } else {
        return E_FAIL;
    };
    ((*(*punk).lpVtbl).QueryInterface)(punk, riid.cast(), ppv)
}
