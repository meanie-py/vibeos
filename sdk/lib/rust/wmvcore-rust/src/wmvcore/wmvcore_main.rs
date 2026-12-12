use crate::prelude::*;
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
pub static mut IID_IWMProfileManager: GUID = _GUID {
    Data1: 0xd16679f2 as ::core::ffi::c_uint,
    Data2: 0x6ca0 as ::core::ffi::c_ushort,
    Data3: 0x472d as ::core::ffi::c_ushort,
    Data4: [
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IWMProfileManager2: GUID = _GUID {
    Data1: 0x7a924e51 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x73c1 as ::core::ffi::c_ushort,
    Data3: 0x494d as ::core::ffi::c_ushort,
    Data4: [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(wmvcore): debug channel name for this file
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "wmvcore";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMProfileManager {
    pub IWMProfileManager2_iface: IWMProfileManager2,
    pub ref_: LONG,
}

pub type PWMProfileManager = *mut WMProfileManager;


#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    fdwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    TRACE!("(0x%p, %d, %p)\n", hinstDLL, fdwReason, lpvReserved);

    match fdwReason {
        // `case DLL_WINE_PREATTACH:` is under `#ifndef __REACTOS__` (dead here), and ReactOS
        // defines no such constant: as a bare name the arm was a binding that matched EVERY
        // reason and returned FALSE.
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    FIXME!("(): stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn WMCheckURLExtension(mut url: *const WCHAR) -> HRESULT {
    WINE_FIXME!("(%s): stub\n", wine_dbgstr_w(url));
    if url.is_null() {
        return E_INVALIDARG;
    }
    return NS_E_INVALID_NAME;
}

#[no_mangle]
pub unsafe extern "system" fn WMCheckURLScheme(scheme: *const WCHAR) -> HRESULT {
    FIXME!("(%s): stub\n", wine_dbgstr_w(scheme));
    NS_E_INVALID_NAME
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateEditor(editor: *mut *mut IWMMetadataEditor) -> HRESULT {
    *editor = core::ptr::null_mut();

    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateBackupRestorer(
    mut callback: *mut IUnknown,
    mut licBackup: *mut *mut IWMLicenseBackup,
) -> HRESULT {
    if callback.is_null() {
        return E_INVALIDARG;
    }

    *licBackup = core::ptr::null_mut();

    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWMProfileManager2(iface: *mut IWMProfileManager2) -> *mut WMProfileManager {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(WMProfileManager, IWMProfileManager2_iface)) as *mut WMProfileManager;
}

unsafe extern "system" fn WMProfileManager_QueryInterface(iface: *mut IWMProfileManager2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IWMProfileManager2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IWMProfileManager), riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IWMProfileManager2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IWMProfileManager2), riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IWMProfileManager2_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn WMProfileManager_AddRef(iface: *mut IWMProfileManager2) -> ULONG {
    let This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    let mut ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%d\n", This, ref_);

    return ref_ as ULONG;
}
unsafe extern "system" fn WMProfileManager_Release(iface: *mut IWMProfileManager2) -> ULONG {
    let This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn WMProfileManager_CreateEmptyProfile(iface: *mut IWMProfileManager2, version: WMT_VERSION, ret: *mut *mut IWMProfile) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    FIXME!("(%p)->(%x %p)\n", This, version, ret);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager_LoadProfileByID(iface: *mut IWMProfileManager2, guid: *const GUID, ret: *mut *mut IWMProfile) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager_LoadProfileByData(
    iface: *mut IWMProfileManager2,
    profile: *const WCHAR,
    ret: *mut *mut IWMProfile,
) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    TRACE!(
        "(%p)->(%s %p)\n",
        This,
        debugstr_w(profile),
        ret
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager_SaveProfile(iface: *mut IWMProfileManager2, profile: *mut IWMProfile, profile_str: *mut WCHAR, len: *mut DWORD) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager_GetSystemProfileCount(iface: *mut IWMProfileManager2, ret: *mut DWORD) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager_LoadSystemProfile(
    iface: *mut IWMProfileManager2,
    index: DWORD,
    ret: *mut *mut IWMProfile,
) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, index, ret);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager2_GetSystemProfileVersion(iface: *mut IWMProfileManager2, version: *mut WMT_VERSION) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn WMProfileManager2_SetSystemProfileVersion(iface: *mut IWMProfileManager2, version: WMT_VERSION) -> HRESULT {
    let mut This: *mut WMProfileManager = impl_from_IWMProfileManager2(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, version as ::core::ffi::c_uint);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn WMCreateProfileManager(ret: *mut *mut IWMProfileManager) -> HRESULT {
    let mut profile_mgr: *mut WMProfileManager = core::ptr::null_mut::<WMProfileManager>();
    WINE_TRACE!("(%p)\n", ret);
    profile_mgr = heap_alloc((core::mem::size_of::<WMProfileManager>() as SIZE_T) as _) as *mut WMProfileManager;
    if profile_mgr.is_null() {
        return E_OUTOFMEMORY;
    }
    (*profile_mgr).IWMProfileManager2_iface.lpVtbl = &raw const WMProfileManager2Vtbl;
    (*profile_mgr).ref_ = 1;
    *ret = &raw mut (*profile_mgr).IWMProfileManager2_iface as *mut IWMProfileManager;
    return S_OK;
}

// COM vtable tables — generated from wmvcore_main.c by vtbl_gen.py
/// wmvcore_main.c:203 `static const IWMProfileManager2Vtbl WMProfileManager2Vtbl`  (slot order: rust:types_amd64.rs)
pub static WMProfileManager2Vtbl: IWMProfileManager2Vtbl = IWMProfileManager2Vtbl {
    QueryInterface: Some(WMProfileManager_QueryInterface),
    AddRef: Some(WMProfileManager_AddRef),
    Release: Some(WMProfileManager_Release),
    CreateEmptyProfile: Some(WMProfileManager_CreateEmptyProfile),
    LoadProfileByID: Some(WMProfileManager_LoadProfileByID),
    LoadProfileByData: Some(WMProfileManager_LoadProfileByData),
    SaveProfile: Some(WMProfileManager_SaveProfile),
    GetSystemProfileCount: Some(WMProfileManager_GetSystemProfileCount),
    LoadSystemProfile: Some(WMProfileManager_LoadSystemProfile),
    GetSystemProfileVersion: Some(WMProfileManager2_GetSystemProfileVersion),
    SetSystemProfileVersion: Some(WMProfileManager2_SetSystemProfileVersion),
};
