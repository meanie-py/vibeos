//! SHGetStockIconInfo, SHGetPropertyStoreForWindow, SHCreateAssociationRegistration (Vista+
//! exports written for the app corpus).
//!
//! SHGetKnownFolderPath and SHGetKnownFolderIDList used to live here too, as a walk over the
//! pre-sync CSIDL table that answered ERROR_FILE_NOT_FOUND for every Vista-only FOLDERID
//! (Downloads, SavedGames, Links, ...). They are now shellpath.rs's port of the Wine-11.16 C.
//!
//! Stock icons: PARTIAL by design. SIIDs are mapped onto the IDI_SHELL_* icon resources that
//! this shell32 actually contains (drives, folders, network, printers, recycle bin, ...);
//! every SIID without a distinct resource falls back to the generic document icon, and
//! `iIcon` is reported as the negative resource id (the ExtractIcon convention).

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::*;
use ntdll_sys::nt::SIZE_T;
// One declaration per external symbol: island.rs.
use crate::island::CoTaskMemAlloc;
use crate::island::GetModuleFileNameW;
use crate::island::GetSystemMetrics;
use crate::island::LoadImageW;
use core::ffi::c_void;
use core::ptr::{null_mut, read_unaligned};

extern "system" {
}
extern "C" {
    fn SIC_GetIconIndex(sSourceFile: LPCWSTR, dwSourceIndex: INT, dwFlags: DWORD) -> INT;
}


pub use crate::island::SHSTOCKICONINFO;

const SHGSI_ICON: UINT = 0x100;
const SHGSI_SMALLICON: UINT = 0x1;
const SHGSI_SHELLICONSIZE: UINT = 0x4;
const SHGSI_SYSICONINDEX: UINT = 0x4000;
// The island value (our shellapi.h, 175); the Windows 10 SDK adds six more ids (181).
const SIID_MAX_ICONS: INT = crate::island::SHSTOCKICONID_SIID_MAX_ICONS as INT;
const IDI_SHELL_DOCUMENT: INT = 1;

/// SIID -> shell32 icon resource id (IDI_SHELL_*). Unlisted SIIDs use the document icon.
fn stock_icon_resource(siid: INT) -> INT {
    match siid {
        0 | 1 => 1,
        2 => 3,
        3 | 34 | 52 | 53 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        7 => 8,
        8 | 35 => 9,
        9 => 10,
        10 => 11,
        11 | 24 | 33 | 36..=47 | 62..=70 => 12,
        12 => 13,
        13 => 14,
        14 | 28 => 15,
        15 | 29 => 17,
        16 | 71 | 72 => 18,
        17 => 23,
        18 => 24,
        19 => 29,
        20 => 30,
        22 => 32,
        23 => 33,
        25 => 48,
        27 | 30 => 140,
        31 => 141,
        83 => 148,
        _ => IDI_SHELL_DOCUMENT,
    }
}

#[no_mangle]
pub unsafe extern "system" fn SHGetStockIconInfo(siid: INT, uFlags: UINT, psii: *mut SHSTOCKICONINFO) -> HRESULT {
    if psii.is_null() || (*psii).cbSize as usize != core::mem::size_of::<SHSTOCKICONINFO>() {
        return E_INVALIDARG;
    }
    if siid < 0 || siid >= SIID_MAX_ICONS {
        return E_INVALIDARG;
    }
    let inst = crate::win32::shell32_hInstance;
    (*psii).hIcon = null_mut();
    (*psii).iSysImageIndex = -1;
    (*psii).iIcon = 0;
    core::ptr::write_bytes(core::ptr::addr_of_mut!((*psii).szPath).cast::<u8>(), 0, MAX_PATH * core::mem::size_of::<WCHAR>());

    let res = stock_icon_resource(siid);
    GetModuleFileNameW(inst, core::ptr::addr_of_mut!((*psii).szPath).cast(), MAX_PATH as DWORD);
    (*psii).iIcon = -res;

    if uFlags & SHGSI_ICON != 0 {
        // Small unless the caller asked for large; SHELLICONSIZE is treated as large.
        let small = uFlags & SHGSI_SMALLICON != 0 && uFlags & SHGSI_SHELLICONSIZE == 0;
        let (cx, cy) = if small {
            (GetSystemMetrics(49), GetSystemMetrics(50))
        } else {
            (GetSystemMetrics(11), GetSystemMetrics(12))
        };
        // IMAGE_ICON = 1
        (*psii).hIcon = (LoadImageW(inst, res as usize as LPCWSTR, 1, cx, cy, 0)).cast();
        if (*psii).hIcon.is_null() {
            return E_FAIL;
        }
    }
    if uFlags & SHGSI_SYSICONINDEX != 0 {
        (*psii).iSysImageIndex = SIC_GetIconIndex(core::ptr::addr_of!((*psii).szPath).cast(), -res, 0);
    }
    S_OK
}

// SHGetPropertyStoreForWindow returns the window's IPropertyStore (the app user model ID store).
// This tree has no property-store implementation to hand out, so no store is returned: *ppv is
// cleared and E_NOTIMPL reported, as the interface can't be produced rather than faking one.
#[no_mangle]
pub unsafe extern "system" fn SHGetPropertyStoreForWindow(
    hwnd: HWND,
    riid: *const c_void,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}

// Vista. Windows hands out an IApplicationAssociationRegistration (CLSID
// ApplicationAssociationRegistration); the Rust shellole has no such class to construct,
// so the call fails E_NOTIMPL with *ppv cleared, rather than returning an object whose
// methods would all fail.
#[no_mangle]
pub unsafe extern "system" fn SHCreateAssociationRegistration(
    _riid: *const c_void,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();
    E_NOTIMPL
}
