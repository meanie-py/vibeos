use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn InitOCHostClass(param8: i32) {}

#[no_mangle]
pub unsafe extern "system" fn SHCreateSavedWindows() {}

#[no_mangle]
pub unsafe extern "system" fn UEMRegisterNotify(param8: i32, paramC: i32) {}

#[no_mangle]
pub unsafe extern "system" fn SHCreateBandForPidl(
    param8: LPCITEMIDLIST,
    paramC: *mut IUnknown,
    param10: BOOL,
) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SHPidlFromDataObject(
    param8: *mut IDataObject,
    paramC: *mut i32,
    param10: i32,
    param14: *mut FILEDESCRIPTORW,
) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn IDataObject_GetDeskBandState(param8: i32) -> i32 {
    return -1;
}

#[no_mangle]
pub unsafe extern "system" fn SHParseIECommandLine(param8: i32, paramC: i32) -> i32 {
    return -1;
}

#[no_mangle]
pub unsafe extern "system" fn Channel_GetFolderPidl() -> LPITEMIDLIST {
    (NULL).cast()
}
#[no_mangle]
pub unsafe extern "system" fn ChannelBand_Create(pidl: LPITEMIDLIST) -> *mut IUnknown {
    (NULL).cast()
}

#[no_mangle]
pub unsafe extern "system" fn Channels_SetBandInfoSFB(param8: *mut IUnknown) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn IUnknown_SetBandInfoSFB(
    param8: *mut IUnknown,
    paramC: i32,
) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn Channel_QuickLaunch() -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SHGetNavigateTarget(
    param8: i32,
    paramC: i32,
    param10: i32,
    param14: i32,
) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn GetInfoTip(
    param8: *mut IUnknown,
    paramC: i32,
    param10: *mut LPTSTR,
    cchMax: i32,
) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SHWriteClassesOfCategories(
    param8: i32,
    paramC: i32,
    param10: i32,
    param14: i32,
    param18: i32,
    param1C: i32,
    param20: i32,
) -> HRESULT {
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SHIsExplorerBrowser() -> BOOL {
    (TRUE as i32)
}
