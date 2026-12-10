use crate::prelude::*;
use core::ffi::c_void;
unsafe extern "C" fn impl_from_IPersistStorage(iface: *mut IPersistStorage) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IPersistStorage_iface)
}

unsafe extern "system" fn PersistStorage_QueryInterface(iface: *mut IPersistStorage, riid: *const CLSID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppobj);
}
unsafe extern "system" fn PersistStorage_AddRef(iface: *mut IPersistStorage) -> ULONG {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn PersistStorage_Release(iface: *mut IPersistStorage) -> ULONG {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn PersistStorage_GetClassID(iface: *mut IPersistStorage, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    TRACE!("(%p)->(%p)\n", This, pClassID);

    if pClassID.is_null() {
        return E_INVALIDARG;
    }

    *pClassID = if (*This).version == 1 { CLSID_WebBrowser_V1 } else { CLSID_WebBrowser };
    return S_OK;
}

unsafe extern "system" fn PersistStorage_IsDirty(iface: *mut IPersistStorage) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    FIXME!("(%p)\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn PersistStorage_InitNew(iface: *mut IPersistStorage, pStg: LPSTORAGE) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    FIXME!("(%p)->(%p)\n", This, pStg);
    let _ = pStg;
    return S_OK;
}

unsafe extern "system" fn PersistStorage_Load(iface: *mut IPersistStorage, pStg: LPSTORAGE) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    FIXME!("(%p)->(%p)\n", This, pStg);
    E_NOTIMPL
}

unsafe extern "system" fn PersistStorage_Save(iface: *mut IPersistStorage, pStg: LPSTORAGE, fSameAsLoad: BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    FIXME!("(%p)->(%p %x)\n", This, pStg, fSameAsLoad);
    let _ = (pStg, fSameAsLoad);
    E_NOTIMPL
}
unsafe extern "system" fn PersistStorage_SaveCompleted(iface: *mut IPersistStorage, pStgNew: LPSTORAGE) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    FIXME!("(%p)->(%p)\n", This, pStgNew);
    E_NOTIMPL
}
unsafe extern "system" fn PersistStorage_HandsOffStorage(iface: *mut IPersistStorage) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStorage(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistMemory(iface: *mut IPersistMemory) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IPersistMemory_iface);
}
unsafe extern "system" fn PersistMemory_QueryInterface(iface: *mut IPersistMemory, riid: *const CLSID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppobj);
}

unsafe extern "system" fn PersistMemory_AddRef(iface: *mut IPersistMemory) -> ULONG {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn PersistMemory_Release(iface: *mut IPersistMemory) -> ULONG {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}
unsafe extern "system" fn PersistMemory_GetClassID(iface: *mut IPersistMemory, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    FIXME!("(%p)->(%p)\n", This, pClassID);
    E_NOTIMPL
}

unsafe extern "system" fn PersistMemory_IsDirty(iface: *mut IPersistMemory) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistMemory_InitNew(iface: *mut IPersistMemory) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    FIXME!("(%p)\n", This);
    return S_OK;
}
unsafe extern "system" fn PersistMemory_Load(iface: *mut IPersistMemory, pMem: LPVOID, cbSize: ULONG) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    WINE_FIXME!("(%p)->(%p %lx)\n", This, pMem, cbSize);
    return S_OK;
}

unsafe extern "system" fn PersistMemory_Save(iface: *mut IPersistMemory, pMem: LPVOID, fClearDirty: BOOL, cbSize: ULONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    FIXME!("(%p)->(%p %x %lx)\n", This, pMem, fClearDirty, cbSize);
    return E_NOTIMPL;
}
unsafe extern "system" fn PersistMemory_GetSizeMax(
    iface: *mut IPersistMemory,
    pCbSize: *mut ULONG,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistMemory(iface);
    FIXME!("(%p)->(%p)\n", This, pCbSize);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistStreamInit(iface: *mut IPersistStreamInit) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IPersistStreamInit_iface)
}
unsafe extern "system" fn PersistStreamInit_QueryInterface(iface: *mut IPersistStreamInit, riid: *const IID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppobj);
}

unsafe extern "system" fn PersistStreamInit_AddRef(iface: *mut IPersistStreamInit) -> ULONG {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn PersistStreamInit_Release(iface: *mut IPersistStreamInit) -> ULONG {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}
unsafe extern "system" fn PersistStreamInit_GetClassID(
    iface: *mut IPersistStreamInit,
    pClassID: *mut CLSID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    return IPersistStorage_GetClassID(core::ptr::addr_of_mut!((*This).IPersistStorage_iface), pClassID);
}
unsafe extern "system" fn PersistStreamInit_IsDirty(iface: *mut IPersistStreamInit) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    return IPersistStorage_IsDirty(&raw mut (*This).IPersistStorage_iface);
}

unsafe extern "system" fn PersistStreamInit_Load(iface: *mut IPersistStreamInit, pStg: LPSTREAM) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    FIXME!("(%p)->(%p)\n", This, pStg);
    return S_OK;
}

unsafe extern "system" fn PersistStreamInit_Save(iface: *mut IPersistStreamInit, pStg: LPSTREAM, fSameAsLoad: BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    FIXME!("(%p)->(%p %x)\n", This, pStg, fSameAsLoad);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistStreamInit_GetSizeMax(iface: *mut IPersistStreamInit, pcbSize: *mut ULARGE_INTEGER) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    FIXME!("(%p)->(%p)\n", This, pcbSize);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistStreamInit_InitNew(iface: *mut IPersistStreamInit) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IPersistStreamInit(iface);
    FIXME!("(%p)\n", This);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn WebBrowser_Persist_Init(This: *mut WebBrowser) {
    (*This).IPersistStorage_iface.lpVtbl = core::ptr::addr_of!(PersistStorageVtbl);
    (*This).IPersistMemory_iface.lpVtbl = core::ptr::addr_of!(PersistMemoryVtbl);
    (*This).IPersistStreamInit_iface.lpVtbl = core::ptr::addr_of!(PersistStreamInitVtbl);
}

// COM vtable tables — generated from persist.c by vtbl_gen.py
/// persist.c:116 `static const IPersistStorageVtbl PersistStorageVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistStorageVtbl: IPersistStorageVtbl = IPersistStorageVtbl {
    QueryInterface: Some(PersistStorage_QueryInterface),
    AddRef: Some(PersistStorage_AddRef),
    Release: Some(PersistStorage_Release),
    GetClassID: Some(PersistStorage_GetClassID),
    IsDirty: Some(PersistStorage_IsDirty),
    InitNew: Some(PersistStorage_InitNew),
    Load: Some(PersistStorage_Load),
    Save: Some(PersistStorage_Save),
    SaveCompleted: Some(PersistStorage_SaveCompleted),
    HandsOffStorage: Some(PersistStorage_HandsOffStorage),
};

/// persist.c:203 `static const IPersistMemoryVtbl PersistMemoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistMemoryVtbl: IPersistMemoryVtbl = IPersistMemoryVtbl {
    QueryInterface: Some(PersistMemory_QueryInterface),
    AddRef: Some(PersistMemory_AddRef),
    Release: Some(PersistMemory_Release),
    GetClassID: Some(PersistMemory_GetClassID),
    IsDirty: Some(PersistMemory_IsDirty),
    Load: Some(PersistMemory_Load),
    Save: Some(PersistMemory_Save),
    GetSizeMax: Some(PersistMemory_GetSizeMax),
    InitNew: Some(PersistMemory_InitNew),
};

/// persist.c:286 `static const IPersistStreamInitVtbl PersistStreamInitVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistStreamInitVtbl: IPersistStreamInitVtbl = IPersistStreamInitVtbl {
    QueryInterface: Some(PersistStreamInit_QueryInterface),
    AddRef: Some(PersistStreamInit_AddRef),
    Release: Some(PersistStreamInit_Release),
    GetClassID: Some(PersistStreamInit_GetClassID),
    IsDirty: Some(PersistStreamInit_IsDirty),
    Load: Some(PersistStreamInit_Load),
    Save: Some(PersistStreamInit_Save),
    GetSizeMax: Some(PersistStreamInit_GetSizeMax),
    InitNew: Some(PersistStreamInit_InitNew),
};
