use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(ieframe);  -- debug channel declaration, no Rust equivalent needed

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConnectionPoint {
    pub IConnectionPoint_iface: IConnectionPoint,
    pub container: *mut IConnectionPointContainer,
    pub sinks: *mut *mut IDispatch,
    pub sinks_size: DWORD,
    pub iid: IID,
}
pub type PConnectionPoint = *mut ConnectionPoint;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct EnumConnections {
    pub IEnumConnections_iface: IEnumConnections,
    pub ref_: LONG,
    pub cp: *mut ConnectionPoint,
    pub iter: DWORD,
}
pub type PEnumConnections = *mut EnumConnections;
unsafe extern "C" fn impl_from_IConnectionPointContainer(iface: *mut IConnectionPointContainer) -> *mut ConnectionPointContainer {
    CONTAINING_RECORD!(iface, ConnectionPointContainer, IConnectionPointContainer_iface)
}

unsafe extern "system" fn ConnectionPointContainer_QueryInterface(iface: *mut IConnectionPointContainer, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    return IUnknown_QueryInterface((*This).impl_, riid, ppv);
}
unsafe extern "system" fn ConnectionPointContainer_AddRef(iface: *mut IConnectionPointContainer) -> ULONG {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    return IUnknown_AddRef((*This).impl_);
}

unsafe extern "system" fn ConnectionPointContainer_Release(iface: *mut IConnectionPointContainer) -> ULONG {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    return IUnknown_Release((*This).impl_);
}

unsafe extern "system" fn ConnectionPointContainer_EnumConnectionPoints(
    iface: *mut IConnectionPointContainer,
    ppEnum: *mut LPENUMCONNECTIONPOINTS,
) -> HRESULT {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    FIXME!("(%p)->(%p)\n", This, ppEnum);
    E_NOTIMPL
}
unsafe extern "system" fn ConnectionPointContainer_FindConnectionPoint(
    iface: *mut IConnectionPointContainer,
    riid: REFIID,
    ppCP: *mut LPCONNECTIONPOINT,
) -> HRESULT {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);

    if ppCP.is_null() {
        WARN!("ppCP == NULL\n");
        return E_POINTER;
    }

    *ppCP = core::ptr::null_mut();

    if IsEqualGUID!(&DIID_DWebBrowserEvents2, riid) {
        *ppCP = &mut (*(*This).wbe2).IConnectionPoint_iface;
    } else if IsEqualGUID!(&DIID_DWebBrowserEvents, riid) {
        *ppCP = &mut (*(*This).wbe).IConnectionPoint_iface;
    } else if IsEqualGUID!(&IID_IPropertyNotifySink, riid) {
        *ppCP = &mut (*(*This).pns).IConnectionPoint_iface;
    }

    if !(*ppCP).is_null() {
        IConnectionPoint_AddRef(*ppCP);
        return S_OK;
    }

    WARN!("Unsupported IID %s\n", debugstr_guid(riid));
    CONNECT_E_NOCONNECTION
}
unsafe extern "C" fn impl_from_IConnectionPoint(iface: *mut IConnectionPoint) -> *mut ConnectionPoint {
    return CONTAINING_RECORD!(iface, ConnectionPoint, IConnectionPoint_iface);
}

unsafe extern "C" fn impl_from_IEnumConnections(iface: *mut IEnumConnections) -> *mut EnumConnections {
    return CONTAINING_RECORD!(iface, EnumConnections, IEnumConnections_iface);
}

unsafe extern "system" fn EnumConnections_QueryInterface(iface: *mut IEnumConnections, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = &mut (*This).IEnumConnections_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IEnumConnections, riid) {
        *ppv = &mut (*This).IEnumConnections_iface as *mut _ as *mut core::ffi::c_void;
    } else {
        WARN!("Unsupported interface %s\n", debugstr_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn EnumConnections_AddRef(iface: *mut IEnumConnections) -> ULONG {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    return ref_ as ULONG;
}

unsafe extern "system" fn EnumConnections_Release(iface: *mut IEnumConnections) -> ULONG {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_ == 0 {
        IConnectionPoint_Release(core::ptr::addr_of_mut!((*(*This).cp).IConnectionPoint_iface));
        free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn EnumConnections_Next(
    iface: *mut IEnumConnections,
    cConnections: ULONG,
    pgcd: *mut CONNECTDATA,
    pcFetched: *mut ULONG,
) -> HRESULT {
    let mut cConnections = cConnections;
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    TRACE!("(%p)->(%lu %p %p)\n", This, cConnections, pgcd, pcFetched);
    let mut cnt: ULONG = 0;

    while {
        let fresh = cConnections;
        cConnections = cConnections.wrapping_sub(1);
        fresh != 0
    } {
        while (*This).iter < (*(*This).cp).sinks_size
            && (*(*(*This).cp).sinks.offset((*This).iter as isize)).is_null()
        {
            (*This).iter = (*This).iter.wrapping_add(1);
        }
        if (*This).iter == (*(*This).cp).sinks_size {
            break;
        }

        (*pgcd.offset(cnt as isize)).pUnk =
            *(*(*This).cp).sinks.offset((*This).iter as isize) as *mut IUnknown;
        (*pgcd.offset(cnt as isize)).dwCookie = cnt.wrapping_add(1) as DWORD;
        (*This).iter = (*This).iter.wrapping_add(1);
        cnt = cnt.wrapping_add(1);
    }

    if !pcFetched.is_null() {
        *pcFetched = cnt;
    }
    if cnt != 0 {
        S_OK
    } else {
        S_FALSE
    }
}

unsafe extern "system" fn EnumConnections_Skip(iface: *mut IEnumConnections, cConnections: ULONG) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    FIXME!("(%p)->(%lu)\n", This, cConnections);
    E_NOTIMPL
}
unsafe extern "system" fn EnumConnections_Reset(iface: *mut IEnumConnections) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn EnumConnections_Clone(iface: *mut IEnumConnections, ppEnum: *mut *mut IEnumConnections) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    FIXME!("(%p)->(%p)\n", This, ppEnum);
    return E_NOTIMPL;
}
unsafe extern "system" fn ConnectionPoint_QueryInterface(
    iface: *mut IConnectionPoint,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IConnectionPoint_iface as LPVOID;
    } else if IsEqualGUID!(&raw const IID_IConnectionPoint, riid) {
        *ppv = &raw mut (*This).IConnectionPoint_iface as LPVOID;
    }

    if !(*ppv).is_null() {
        IConnectionPointContainer_AddRef((*This).container);
        return S_OK;
    }

    WARN!("Unsupported interface %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn ConnectionPoint_AddRef(iface: *mut IConnectionPoint) -> ULONG {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    return IConnectionPointContainer_AddRef((*This).container);
}

unsafe extern "system" fn ConnectionPoint_Release(iface: *mut IConnectionPoint) -> ULONG {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    return IConnectionPointContainer_Release((*This).container);
}
unsafe extern "system" fn ConnectionPoint_GetConnectionInterface(
    iface: *mut IConnectionPoint,
    pIID: *mut IID,
) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    TRACE!("(%p)->(%p)\n", This, pIID);
    *pIID = (*This).iid;
    return S_OK;
}
unsafe extern "system" fn ConnectionPoint_GetConnectionPointContainer(
    iface: *mut IConnectionPoint,
    ppCPC: *mut *mut IConnectionPointContainer,
) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    TRACE!("(%p)->(%p)\n", This, ppCPC);

    *ppCPC = (*This).container;
    IConnectionPointContainer_AddRef((*This).container);
    return S_OK;
}

unsafe extern "system" fn ConnectionPoint_Advise(iface: *mut IConnectionPoint, pUnkSink: *mut IUnknown, pdwCookie: *mut DWORD) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    TRACE!("(%p)->(%p %p)\n", This, pUnkSink, pdwCookie);
    let mut disp: *mut IDispatch = core::mem::zeroed();
    let mut i: DWORD;
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(pUnkSink, &mut (*This).iid, &mut disp as *mut *mut IDispatch as *mut LPVOID);
    if (hres) < 0 {
        hres = IUnknown_QueryInterface(pUnkSink, &IID_IDispatch, &mut disp as *mut *mut IDispatch as *mut LPVOID);
        if (hres) < 0 {
            return CONNECT_E_CANNOTCONNECT;
        }
    }

    if !(*This).sinks.is_null() {
        i = 0;
        while i < (*This).sinks_size {
            if (*(*This).sinks.add(i as usize)).is_null() {
                break;
            }
            i += 1;
        }

        if i == (*This).sinks_size {
            (*This).sinks_size += 1;
            (*This).sinks = realloc(
                (*This).sinks as *mut core::ffi::c_void,
                ((*This).sinks_size as usize) * core::mem::size_of::<*mut IDispatch>(),
            ) as *mut *mut IDispatch;
        }
    } else {
        (*This).sinks = malloc(core::mem::size_of::<*mut IDispatch>()) as *mut *mut IDispatch;
        (*This).sinks_size = 1;
        i = 0;
    }

    *(*This).sinks.add(i as usize) = disp;
    *pdwCookie = i + 1;

    S_OK
}

unsafe extern "system" fn ConnectionPoint_Unadvise(iface: *mut IConnectionPoint, dwCookie: DWORD) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    TRACE!("(%p)->(%ld)\n", This, dwCookie);

    if dwCookie == 0 || dwCookie > (*This).sinks_size || (*(*This).sinks.offset(dwCookie.wrapping_sub(1) as isize)).is_null() {
        return CONNECT_E_NOCONNECTION;
    }

    IDispatch_Release(*(*This).sinks.offset(dwCookie.wrapping_sub(1) as isize));
    *(*This).sinks.offset(dwCookie.wrapping_sub(1) as isize) = core::ptr::null_mut();

    S_OK
}

unsafe extern "system" fn ConnectionPoint_EnumConnections(
    iface: *mut IConnectionPoint,
    ppEnum: *mut *mut IEnumConnections,
) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    TRACE!("(%p)->(%p)\n", This, ppEnum);
    let mut ret: *mut EnumConnections;

    ret = malloc(core::mem::size_of::<EnumConnections>() as usize) as *mut EnumConnections;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IEnumConnections_iface.lpVtbl = core::ptr::addr_of!(EnumConnectionsVtbl);
    (*ret).ref_ = 1;
    (*ret).iter = 0;

    IConnectionPoint_AddRef(core::ptr::addr_of_mut!((*This).IConnectionPoint_iface));
    (*ret).cp = This;

    *ppEnum = core::ptr::addr_of_mut!((*ret).IEnumConnections_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn call_sink(This: *mut ConnectionPoint, dispid: DISPID, dispparams: *mut DISPPARAMS) {
    let mut i: DWORD = 0;
    while i < (*This).sinks_size {
        if !(*(*This).sinks.offset(i as isize)).is_null() {
            IDispatch_Invoke(
                *(*This).sinks.offset(i as isize),
                dispid,
                &raw const IID_NULL,
                LOCALE_SYSTEM_DEFAULT,
                (DISPATCH_METHOD) as WORD,
                dispparams,
                ::core::ptr::null_mut::<VARIANT>(),
                ::core::ptr::null_mut::<EXCEPINFO>(),
                ::core::ptr::null_mut::<UINT>(),
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn ConnectionPoint_Create(
    riid: *const IID,
    cp: *mut *mut ConnectionPoint,
    container: *mut IConnectionPointContainer,
) {
    let ret: *mut ConnectionPoint =
        malloc(::core::mem::size_of::<ConnectionPoint>()) as *mut ConnectionPoint;

    (*ret).IConnectionPoint_iface.lpVtbl = &raw const ConnectionPointVtbl;

    (*ret).sinks = ::core::ptr::null_mut();
    (*ret).sinks_size = 0;
    (*ret).container = container;

    (*ret).iid = *riid;

    *cp = ret;
}

unsafe extern "C" fn ConnectionPoint_Destroy(This: *mut ConnectionPoint) {
    let mut i: DWORD;
    i = 0;
    while i < (*This).sinks_size {
        if !(*(*This).sinks.offset(i as isize)).is_null() {
            IDispatch_Release(*(*This).sinks.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }

    free((*This).sinks as *mut ::core::ffi::c_void);
    free(This as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ConnectionPointContainer_Init(This: *mut ConnectionPointContainer, impl_: *mut IUnknown) {
    (*This).IConnectionPointContainer_iface.lpVtbl = core::ptr::addr_of!(ConnectionPointContainerVtbl);

    ConnectionPoint_Create(
        core::ptr::addr_of!(DIID_DWebBrowserEvents2),
        core::ptr::addr_of_mut!((*This).wbe2),
        core::ptr::addr_of_mut!((*This).IConnectionPointContainer_iface),
    );
    ConnectionPoint_Create(
        core::ptr::addr_of!(DIID_DWebBrowserEvents),
        core::ptr::addr_of_mut!((*This).wbe),
        core::ptr::addr_of_mut!((*This).IConnectionPointContainer_iface),
    );
    ConnectionPoint_Create(
        core::ptr::addr_of!(IID_IPropertyNotifySink),
        core::ptr::addr_of_mut!((*This).pns),
        core::ptr::addr_of_mut!((*This).IConnectionPointContainer_iface),
    );

    (*This).impl_ = impl_;
}
#[no_mangle]
pub unsafe extern "C" fn ConnectionPointContainer_Destroy(This: *mut ConnectionPointContainer) {
    ConnectionPoint_Destroy((*This).wbe2);
    ConnectionPoint_Destroy((*This).wbe);
    ConnectionPoint_Destroy((*This).pns);
}

// COM vtable tables — generated from events.c by vtbl_gen.py
/// events.c:112 `static const IConnectionPointContainerVtbl ConnectionPointContainerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ConnectionPointContainerVtbl: IConnectionPointContainerVtbl = IConnectionPointContainerVtbl {
    QueryInterface: Some(ConnectionPointContainer_QueryInterface),
    AddRef: Some(ConnectionPointContainer_AddRef),
    Release: Some(ConnectionPointContainer_Release),
    EnumConnectionPoints: Some(ConnectionPointContainer_EnumConnectionPoints),
    FindConnectionPoint: Some(ConnectionPointContainer_FindConnectionPoint),
};

/// events.c:235 `static const IEnumConnectionsVtbl EnumConnectionsVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static EnumConnectionsVtbl: IEnumConnectionsVtbl = IEnumConnectionsVtbl {
    QueryInterface: Some(EnumConnections_QueryInterface),
    AddRef: Some(EnumConnections_AddRef),
    Release: Some(EnumConnections_Release),
    Next: Some(EnumConnections_Next),
    Skip: Some(EnumConnections_Skip),
    Reset: Some(EnumConnections_Reset),
    Clone: Some(EnumConnections_Clone),
};

/// events.c:378 `static const IConnectionPointVtbl ConnectionPointVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ConnectionPointVtbl: IConnectionPointVtbl = IConnectionPointVtbl {
    QueryInterface: Some(ConnectionPoint_QueryInterface),
    AddRef: Some(ConnectionPoint_AddRef),
    Release: Some(ConnectionPoint_Release),
    GetConnectionInterface: Some(ConnectionPoint_GetConnectionInterface),
    GetConnectionPointContainer: Some(ConnectionPoint_GetConnectionPointContainer),
    Advise: Some(ConnectionPoint_Advise),
    Unadvise: Some(ConnectionPoint_Unadvise),
    EnumConnections: Some(ConnectionPoint_EnumConnections),
};
