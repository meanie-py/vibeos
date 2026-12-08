use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct EnumConnections {
    pub IEnumConnections_iface: IEnumConnections,
    pub ref_: LONG,
    pub iter: u32,
    pub cp: *mut ConnectionPoint,
}

pub type PEnumConnections = *mut EnumConnections;
unsafe extern "C" fn impl_from_IEnumConnections(iface: *mut IEnumConnections) -> *mut EnumConnections {
    (iface as *mut u8).sub(core::mem::offset_of!(EnumConnections, IEnumConnections_iface)) as *mut EnumConnections
}

unsafe extern "system" fn EnumConnections_QueryInterface(iface: *mut IEnumConnections, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    if IsEqualGUID(riid, &raw const IID_IUnknown) != 0 {
        *ppv = &raw mut (*This).IEnumConnections_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &raw const IID_IEnumConnections) != 0 {
        *ppv = &raw mut (*This).IEnumConnections_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn EnumConnections_AddRef(iface: *mut IEnumConnections) -> ULONG {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    ref_0
}

unsafe extern "system" fn EnumConnections_Release(iface: *mut IEnumConnections) -> ULONG {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_) as ULONG;

    if ref_ == 0 {
        IConnectionPoint_Release(&raw mut (*(*This).cp).IConnectionPoint_iface);
        heap_free(This as *mut core::ffi::c_void);
    }

    ref_
}

unsafe extern "system" fn EnumConnections_Next(iface: *mut IEnumConnections, cConnections: ULONG, rgcd: *mut CONNECTDATA, pcFetched: *mut ULONG) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let mut fetched: ULONG = 0;

    while fetched < cConnections && (*This).iter < (*(*This).cp).sinks_size {
        if (*(*(*This).cp).sinks.offset((*This).iter as isize)).unk.is_null() {
            (*This).iter = (*This).iter.wrapping_add(1);
            continue;
        }

        (*rgcd.offset(fetched as isize)).pUnk = (*(*(*This).cp).sinks.offset((*This).iter as isize)).unk;
        (*This).iter = (*This).iter.wrapping_add(1);
        (*rgcd.offset(fetched as isize)).dwCookie = (*This).iter as DWORD;
        IUnknown_AddRef((*rgcd.offset(fetched as isize)).pUnk);
        fetched = fetched.wrapping_add(1);
    }

    if !pcFetched.is_null() {
        *pcFetched = fetched;
    }
    return if fetched == cConnections { S_OK } else { S_FALSE };
}

unsafe extern "system" fn EnumConnections_Skip(iface: *mut IEnumConnections, cConnections: ULONG) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let _ = This;
    let _ = cConnections;
    return E_NOTIMPL;
}

unsafe extern "system" fn EnumConnections_Reset(iface: *mut IEnumConnections) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let _ = This;
    E_NOTIMPL
}

unsafe extern "system" fn EnumConnections_Clone(iface: *mut IEnumConnections, ppEnum: *mut *mut IEnumConnections) -> HRESULT {
    let This: *mut EnumConnections = impl_from_IEnumConnections(iface);
    let _ = (This, ppEnum);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IConnectionPoint(iface: *mut IConnectionPoint) -> *mut ConnectionPoint {
    (iface as *mut u8).sub(core::mem::offset_of!(ConnectionPoint, IConnectionPoint_iface)) as *mut ConnectionPoint
}

unsafe extern "system" fn ConnectionPoint_QueryInterface(iface: *mut IConnectionPoint, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IConnectionPoint_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IConnectionPoint, riid) != 0 {
        *ppv = &raw mut (*This).IConnectionPoint_iface as LPVOID;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!(b"Unsupported interface %s\n\0".as_ptr() as PCHAR, debugstr_mshtml_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ConnectionPoint_AddRef(iface: *mut IConnectionPoint) -> ULONG {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    return IConnectionPointContainer_AddRef(core::ptr::addr_of_mut!((*(*This).container).IConnectionPointContainer_iface));
}

unsafe extern "system" fn ConnectionPoint_Release(iface: *mut IConnectionPoint) -> ULONG {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    return IConnectionPointContainer_Release(core::ptr::addr_of_mut!((*(*This).container).IConnectionPointContainer_iface));
}

unsafe extern "system" fn ConnectionPoint_GetConnectionInterface(iface: *mut IConnectionPoint, pIID: *mut IID) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if pIID.is_null() {
        return E_POINTER;
    }

    *pIID = *(*This).iid;
    return S_OK;
}

unsafe extern "system" fn ConnectionPoint_GetConnectionPointContainer(iface: *mut IConnectionPoint, ppCPC: *mut *mut IConnectionPointContainer) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if ppCPC.is_null() {
        return E_POINTER;
    }

    *ppCPC = core::ptr::addr_of_mut!((*(*This).container).IConnectionPointContainer_iface);
    IConnectionPointContainer_AddRef(*ppCPC);
    return S_OK;
}
unsafe extern "system" fn ConnectionPoint_Advise(iface: *mut IConnectionPoint, pUnkSink: *mut IUnknown, pdwCookie: *mut DWORD) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    let mut sink: *mut IUnknown = core::ptr::null_mut();
    let mut i: DWORD;
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(pUnkSink, (*This).iid, core::ptr::addr_of_mut!(sink) as *mut *mut core::ffi::c_void);
    if hres < 0 && IsEqualGUID(&IID_IPropertyNotifySink, (*This).iid) == 0 {
        hres = IUnknown_QueryInterface(pUnkSink, &IID_IDispatch, core::ptr::addr_of_mut!(sink) as *mut *mut core::ffi::c_void);
    }
    if hres < 0 {
        return CONNECT_E_CANNOTCONNECT;
    }

    if !(*This).sinks.is_null() {
        i = 0;
        while i < (*This).sinks_size {
            if (*(*This).sinks.offset(i as isize)).unk.is_null() {
                break;
            }
            i = i.wrapping_add(1);
        }

        if i == (*This).sinks_size {
            (*This).sinks_size = (*This).sinks_size.wrapping_add(1);
            (*This).sinks = heap_realloc(
                (*This).sinks as *mut core::ffi::c_void,
                ((*This).sinks_size as usize).wrapping_mul(core::mem::size_of::<C2RustUnnamed_16>()),
            ) as *mut C2RustUnnamed_16;
        }
    } else {
        (*This).sinks = heap_alloc(core::mem::size_of::<C2RustUnnamed_16>()) as *mut C2RustUnnamed_16;
        (*This).sinks_size = 1;
        i = 0;
    }

    (*(*This).sinks.offset(i as isize)).unk = sink;
    if !pdwCookie.is_null() {
        *pdwCookie = i.wrapping_add(1);
    }

    if i == 0 && !(*This).data.is_null() && (*(*This).data).on_advise.is_some() {
        (*(*This).data).on_advise.expect("non-null function pointer")(
            (*(*This).container).outer,
            (*This).data as *mut _,
        );
    }

    S_OK
}

unsafe extern "system" fn ConnectionPoint_Unadvise(iface: *mut IConnectionPoint, dwCookie: DWORD) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if dwCookie == 0 || dwCookie > (*This).sinks_size || (*(*This).sinks.offset((dwCookie - 1) as isize)).unk.is_null() {
        return CONNECT_E_NOCONNECTION;
    }

    IUnknown_Release((*(*This).sinks.offset((dwCookie - 1) as isize)).unk);
    (*(*This).sinks.offset((dwCookie - 1) as isize)).unk = core::ptr::null_mut();

    S_OK
}

unsafe extern "system" fn ConnectionPoint_EnumConnections(
    iface: *mut IConnectionPoint,
    ppEnum: *mut *mut IEnumConnections,
) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    let mut ret: *mut EnumConnections;

    ret = heap_alloc(core::mem::size_of::<EnumConnections>() as usize) as *mut EnumConnections;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IEnumConnections_iface.lpVtbl = core::ptr::addr_of!(EnumConnectionsVtbl) as _;
    (*ret).ref_ = 1;
    (*ret).iter = 0;

    IConnectionPoint_AddRef(core::ptr::addr_of_mut!((*This).IConnectionPoint_iface));
    (*ret).cp = This;

    *ppEnum = core::ptr::addr_of_mut!((*ret).IEnumConnections_iface);
    return S_OK;
}
unsafe extern "C" fn ConnectionPoint_Init(
    cp: *mut ConnectionPoint,
    container: *mut ConnectionPointContainer,
    riid: *const IID,
    data: *mut cp_static_data_t,
) {
    (*cp).IConnectionPoint_iface.lpVtbl = &raw const ConnectionPointVtbl;
    (*cp).container = container;
    (*cp).sinks = core::ptr::null_mut();
    (*cp).sinks_size = 0;
    (*cp).iid = riid;
    (*cp).data = data;
}
unsafe extern "C" fn ConnectionPoint_Destroy(This: *mut ConnectionPoint) {
    let mut i: DWORD;
    i = 0;
    while i < (*This).sinks_size {
        if !(*(*This).sinks.offset(i as isize)).unk.is_null() {
            IUnknown_Release((*(*This).sinks.offset(i as isize)).unk);
        }
        i = i.wrapping_add(1);
    }
    heap_free((*This).sinks as *mut core::ffi::c_void);
}
unsafe extern "C" fn get_cp(
    container: *mut ConnectionPointContainer,
    riid: *const IID,
    do_create: BOOL,
) -> *mut ConnectionPoint {
    let mut iter: *const cpc_entry_t = (*container).cp_entries;
    let mut idx: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;

    while !(*iter).riid.is_null() {
        if IsEqualGUID((*iter).riid, riid) != 0 {
            break;
        }
        iter = iter.offset(1);
    }
    if (*iter).riid.is_null() {
        return core::ptr::null_mut();
    }
    idx = iter.offset_from((*container).cp_entries) as ::core::ffi::c_uint;

    if (*container).cps.is_null() {
        if do_create == 0 {
            return core::ptr::null_mut();
        }

        while !(*iter).riid.is_null() {
            iter = iter.offset(1);
        }
        (*container).cps = heap_alloc(
            (iter.offset_from((*container).cp_entries) as usize)
                .wrapping_mul(core::mem::size_of::<ConnectionPoint>()),
        ) as *mut ConnectionPoint;
        if (*container).cps.is_null() {
            return core::ptr::null_mut();
        }

        i = 0 as ::core::ffi::c_uint;
        while !(*(*container).cp_entries.offset(i as isize)).riid.is_null() {
            ConnectionPoint_Init(
                (*container).cps.offset(i as isize),
                container,
                (*(*container).cp_entries.offset(i as isize)).riid,
                (*(*container).cp_entries.offset(i as isize)).desc,
            );
            i = i.wrapping_add(1);
        }
    }

    (*container).cps.offset(idx as isize)
}
#[no_mangle]
pub unsafe extern "C" fn call_property_onchanged(container: *mut ConnectionPointContainer, dispid: DISPID) {
    let mut cp: *mut ConnectionPoint = core::ptr::null_mut();
    let mut i: DWORD = 0;
    cp = get_cp(container, &raw const IID_IPropertyNotifySink, FALSE);
    if cp.is_null() {
        return;
    }
    while i < (*cp).sinks_size {
        if !(*(*cp).sinks.offset(i as isize)).propnotif.is_null() {
            IPropertyNotifySink_OnChanged((*(*cp).sinks.offset(i as isize)).propnotif, dispid);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn impl_from_IConnectionPointContainer(
    iface: *mut IConnectionPointContainer,
) -> *mut ConnectionPointContainer {
    CONTAINING_RECORD!(iface, ConnectionPointContainer, IConnectionPointContainer_iface)
}
unsafe extern "system" fn ConnectionPointContainer_QueryInterface(iface: *mut IConnectionPointContainer, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}
unsafe extern "system" fn ConnectionPointContainer_AddRef(iface: *mut IConnectionPointContainer) -> ULONG {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    return IUnknown_AddRef((*This).outer);
}
unsafe extern "system" fn ConnectionPointContainer_Release(iface: *mut IConnectionPointContainer) -> ULONG {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    IUnknown_Release((*This).outer)
}

unsafe extern "system" fn ConnectionPointContainer_EnumConnectionPoints(
    iface: *mut IConnectionPointContainer,
    ppEnum: *mut *mut IEnumConnectionPoints,
) -> HRESULT {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    let _ = This;
    let _ = ppEnum;
    return E_NOTIMPL;
}

unsafe extern "system" fn ConnectionPointContainer_FindConnectionPoint(
    iface: *mut IConnectionPointContainer,
    riid: *const IID,
    ppCP: *mut *mut IConnectionPoint,
) -> HRESULT {
    let This: *mut ConnectionPointContainer = impl_from_IConnectionPointContainer(iface);
    let mut cp: *mut ConnectionPoint = core::ptr::null_mut::<ConnectionPoint>();
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/conpoint.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ConnectionPointContainer_FindConnectionPoint\0" as *const u8
                as *const ::core::ffi::c_char,
            395 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_mshtml_guid(riid as *const GUID),
            ppCP,
        );
    }
    if !(*This).forward_container.is_null() {
        return IConnectionPointContainer_FindConnectionPoint(
            core::ptr::addr_of_mut!((*(*This).forward_container).IConnectionPointContainer_iface),
            riid,
            ppCP,
        );
    }
    cp = get_cp(This, riid, TRUE);
    if cp.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/conpoint.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"ConnectionPointContainer_FindConnectionPoint\0" as *const u8
                    as *const ::core::ffi::c_char,
                403 as ::core::ffi::c_int,
                b"unsupported riid %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debugstr_mshtml_guid(riid as *const GUID),
            );
        }
        *ppCP = core::ptr::null_mut::<IConnectionPoint>();
        return CONNECT_E_NOCONNECTION;
    }
    *ppCP = core::ptr::addr_of_mut!((*cp).IConnectionPoint_iface);
    IConnectionPoint_AddRef(*ppCP);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ConnectionPointContainer_Init(This: *mut ConnectionPointContainer, outer: *mut IUnknown, cp_entries: *const cpc_entry_t) {
    (*This).IConnectionPointContainer_iface.lpVtbl = &raw const ConnectionPointContainerVtbl;
    (*This).cp_entries = cp_entries;
    (*This).cps = core::ptr::null_mut();
    (*This).outer = outer;
    (*This).forward_container = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn ConnectionPointContainer_Destroy(This: *mut ConnectionPointContainer) {
    let mut i: core::ffi::c_uint;
    if (*This).cps.is_null() {
        return;
    }
    i = 0;
    while !(*(*This).cp_entries.add(i as usize)).riid.is_null() {
        ConnectionPoint_Destroy((*This).cps.add(i as usize));
        i = i.wrapping_add(1);
    }
    heap_free((*This).cps as *mut core::ffi::c_void);
}

// COM vtable tables — generated from conpoint.c by vtbl_gen.py
/// conpoint.c:125 `static const IEnumConnectionsVtbl EnumConnectionsVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static EnumConnectionsVtbl: IEnumConnectionsVtbl = IEnumConnectionsVtbl {
    QueryInterface: Some(EnumConnections_QueryInterface),
    AddRef: Some(EnumConnections_AddRef),
    Release: Some(EnumConnections_Release),
    Next: Some(EnumConnections_Next),
    Skip: Some(EnumConnections_Skip),
    Reset: Some(EnumConnections_Reset),
    Clone: Some(EnumConnections_Clone),
};

/// conpoint.c:278 `static const IConnectionPointVtbl ConnectionPointVtbl`  (slot order: com-sys/bindgen_i386.rs)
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

/// conpoint.c:413 `static const IConnectionPointContainerVtbl ConnectionPointContainerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ConnectionPointContainerVtbl: IConnectionPointContainerVtbl = IConnectionPointContainerVtbl {
    QueryInterface: Some(ConnectionPointContainer_QueryInterface),
    AddRef: Some(ConnectionPointContainer_AddRef),
    Release: Some(ConnectionPointContainer_Release),
    EnumConnectionPoints: Some(ConnectionPointContainer_EnumConnectionPoints),
    FindConnectionPoint: Some(ConnectionPointContainer_FindConnectionPoint),
};
