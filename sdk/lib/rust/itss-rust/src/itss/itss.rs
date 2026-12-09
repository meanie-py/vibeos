use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IITStorage: GUID = _GUID {
    Data1: 0x88cc31de as ::core::ffi::c_uint,
    Data2: 0x27ab as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ITStorage: GUID = _GUID {
    Data1: 0x5d02926a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x212e as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MSITStore: GUID = _GUID {
    Data1: 0x9d148290 as ::core::ffi::c_uint,
    Data2: 0xb9c8 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ITSProtocol: GUID = _GUID {
    Data1: 0x9d148291 as ::core::ffi::c_uint,
    Data2: 0xb9c8 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut dll_count: LONG = 0 as LONG;

static mut ITStorage_factory: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ITSSCF_Vtbl,
        },
        pfnCreateInstance: Some(
            ITSS_create as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }
};

static mut MSITStore_factory: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ITSSCF_Vtbl,
        },
        pfnCreateInstance: Some(
            ITS_IParseDisplayName_create
                as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }
};

static mut ITSProtocol_factory: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ITSSCF_Vtbl,
        },
        pfnCreateInstance: Some(
            ITSProtocol_create as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(itss): debug channel declaration (macro, no Rust equivalent emitted here)

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub pfnCreateInstance: Option<unsafe extern "C" fn(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT>,
}
pub type PIClassFactoryImpl = *mut IClassFactoryImpl;

#[repr(C)]
pub struct ITStorageImpl {
    pub IITStorage_iface: IITStorage,
    pub ref_: LONG,
}
pub type PITStorageImpl = *mut ITStorageImpl;
unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return CONTAINING_RECORD!(iface, IClassFactoryImpl, IClassFactory_iface);
}

unsafe extern "system" fn ITSSCF_QueryInterface(iface: LPCLASSFACTORY, riid: *const IID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != false
    {
        IClassFactory_AddRef(iface as *mut IClassFactory);
        *ppobj = core::ptr::addr_of_mut!((*This).IClassFactory_iface) as LPVOID;
        return S_OK;
    }

    WARN!(
        "(%p)->(%s,%p),not found\n",
        This,
        debugstr_guid(riid as *const GUID),
        ppobj
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn ITSSCF_AddRef(iface: LPCLASSFACTORY) -> ULONG {
    ITSS_LockModule();
    return 2;
}

unsafe extern "system" fn ITSSCF_Release(iface: LPCLASSFACTORY) -> ULONG {
    let _ = iface;
    ITSS_UnlockModule();
    return 1;
}

unsafe extern "system" fn ITSSCF_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!(
        "(%p)->(%p %s %p)\n",
        This,
        outer,
        debugstr_guid(riid),
        ppv
    );

    if !outer.is_null() && !IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    hres = ((*This).pfnCreateInstance).unwrap_unchecked()(
        outer,
        core::ptr::addr_of_mut!(unk) as *mut LPVOID,
    );
    if hres < 0 {
        *ppv = core::ptr::null_mut();
        return hres;
    }

    if !IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) {
        hres = IUnknown_QueryInterface(unk, riid, ppv);
        IUnknown_Release(unk);
    } else {
        *ppv = unk as *mut core::ffi::c_void;
    }
    return hres;
}

unsafe extern "system" fn ITSSCF_LockServer(iface: LPCLASSFACTORY, dolock: BOOL) -> HRESULT {
    if dolock != 0 {
        ITSS_LockModule();
    } else {
        ITSS_UnlockModule();
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, iid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let factory: *const IClassFactoryImpl;

    if IsEqualGUID!(core::ptr::addr_of!(CLSID_ITStorage), rclsid) != false {
        factory = core::ptr::addr_of!(ITStorage_factory);
    } else if IsEqualGUID!(core::ptr::addr_of!(CLSID_MSITStore), rclsid) != false {
        factory = core::ptr::addr_of!(MSITStore_factory);
    } else if IsEqualGUID!(core::ptr::addr_of!(CLSID_ITSProtocol), rclsid) != false {
        factory = core::ptr::addr_of!(ITSProtocol_factory);
    } else {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    return IUnknown_QueryInterface(factory as *mut IUnknown, iid, ppv);
}

unsafe extern "C" fn impl_from_IITStorage(iface: *mut IITStorage) -> *mut ITStorageImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(ITStorageImpl, IITStorage_iface)) as *mut ITStorageImpl;
}

unsafe extern "system" fn ITStorageImpl_QueryInterface(
    iface: *mut IITStorage,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IITStorage))
    {
        IITStorage_AddRef(iface);
        *ppvObject = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "(%p)->(%s,%p),not found\n",
        This,
        debugstr_guid(riid),
        ppvObject
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn ITStorageImpl_AddRef(iface: *mut IITStorage) -> ULONG {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn ITStorageImpl_Release(iface: *mut IITStorage) -> ULONG {
    let This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        HeapFree(GetProcessHeap(), 0, This as PVOID);
        ITSS_UnlockModule();
    }

    return ref_0;
}

unsafe extern "system" fn ITStorageImpl_StgCreateDocfile(
    iface: *mut IITStorage,
    pwcsName: *const WCHAR,
    grfMode: DWORD,
    reserved: DWORD,
    ppstgOpen: *mut *mut IStorage,
) -> HRESULT {
    let This: *mut ITStorageImpl = impl_from_IITStorage(iface);

    TRACE!("%p %s %lu %lu %p\n", This, debugstr_w(pwcsName), grfMode, reserved, ppstgOpen);

    return ITSS_StgOpenStorage(
        pwcsName,
        core::ptr::null_mut(),
        grfMode,
        core::ptr::null_mut(),
        reserved,
        ppstgOpen,
    );
}

unsafe extern "system" fn ITStorageImpl_StgCreateDocfileOnILockBytes(
    iface: *mut IITStorage,
    plkbyt: *mut ILockBytes,
    grfMode: DWORD,
    reserved: DWORD,
    ppstgOpen: *mut *mut IStorage,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_StgIsStorageFile(
    iface: *mut IITStorage,
    pwcsName: *const WCHAR,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_StgIsStorageILockBytes(
    iface: *mut IITStorage,
    plkbyt: *mut ILockBytes,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_StgOpenStorage(
    iface: *mut IITStorage,
    pwcsName: *const WCHAR,
    pstgPriority: *mut IStorage,
    grfMode: DWORD,
    snbExclude: SNB,
    reserved: DWORD,
    ppstgOpen: *mut *mut IStorage,
) -> HRESULT {
    let This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    WINE_TRACE!("%p %s %p %ld %p\n", This, debugstr_w(pwcsName), pstgPriority, grfMode, snbExclude);
    return ITSS_StgOpenStorage(
        pwcsName,
        pstgPriority,
        grfMode,
        snbExclude,
        reserved,
        ppstgOpen,
    );
}

unsafe extern "system" fn ITStorageImpl_StgOpenStorageOnILockBytes(
    iface: *mut IITStorage,
    plkbyt: *mut ILockBytes,
    pStgPriority: *mut IStorage,
    grfMode: DWORD,
    snbExclude: SNB,
    reserved: DWORD,
    ppstgOpen: *mut *mut IStorage,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    WINE_FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_StgSetTimes(
    iface: *mut IITStorage,
    lpszName: *const WCHAR,
    pctime: *const FILETIME,
    patime: *const FILETIME,
    pmtime: *const FILETIME,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        FIXME!("%p\n", This);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_SetControlData(
    iface: *mut IITStorage,
    pControlData: PITS_Control_Data,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_DefaultControlData(
    iface: *mut IITStorage,
    ppControlData: *mut PITS_Control_Data,
) -> HRESULT {
    let This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITStorageImpl_Compact(
    iface: *mut IITStorage,
    pwcsName: *const WCHAR,
    iLev: ECompactionLev,
) -> HRESULT {
    let mut This: *mut ITStorageImpl = impl_from_IITStorage(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn ITSS_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    let mut its: *mut ITStorageImpl = core::ptr::null_mut();

    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    its = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<ITStorageImpl>() as SIZE_T,
    ) as *mut ITStorageImpl;
    (*its).IITStorage_iface.lpVtbl = core::ptr::addr_of!(ITStorageImpl_Vtbl);
    (*its).ref_ = 1 as LONG;

    *ppObj = its as LPVOID;

    ITSS_LockModule();
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    return if dll_count != 0 { S_FALSE } else { S_OK };
}

// COM vtable tables — generated from itss.c by vtbl_gen.py
/// itss.c:135 `static const IClassFactoryVtbl ITSSCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ITSSCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ITSSCF_QueryInterface),
    AddRef: Some(ITSSCF_AddRef),
    Release: Some(ITSSCF_Release),
    CreateInstance: Some(ITSSCF_CreateInstance),
    LockServer: Some(ITSSCF_LockServer),
};

/// itss.c:343 `static const IITStorageVtbl ITStorageImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ITStorageImpl_Vtbl: IITStorageVtbl = IITStorageVtbl {
    QueryInterface: Some(ITStorageImpl_QueryInterface),
    AddRef: Some(ITStorageImpl_AddRef),
    Release: Some(ITStorageImpl_Release),
    StgCreateDocfile: Some(ITStorageImpl_StgCreateDocfile),
    StgCreateDocfileOnILockBytes: Some(ITStorageImpl_StgCreateDocfileOnILockBytes),
    StgIsStorageFile: Some(ITStorageImpl_StgIsStorageFile),
    StgIsStorageILockBytes: Some(ITStorageImpl_StgIsStorageILockBytes),
    StgOpenStorage: Some(ITStorageImpl_StgOpenStorage),
    StgOpenStorageOnILockBytes: Some(ITStorageImpl_StgOpenStorageOnILockBytes),
    StgSetTimes: Some(ITStorageImpl_StgSetTimes),
    SetControlData: Some(ITStorageImpl_SetControlData),
    DefaultControlData: Some(ITStorageImpl_DefaultControlData),
    Compact: Some(ITStorageImpl_Compact),
};
