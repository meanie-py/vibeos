use crate::combase::combase::CoCreateInstance;
use crate::combase::combase::CoGetClassObject;
use crate::combase::combase::CoGetPSClsid;
use crate::combase::malloc::CoTaskMemFree;
use crate::combase::hglobalstream::CreateStreamOnHGlobal;
use crate::combase::apartment::apartment_createwindowifneeded;
use crate::combase::apartment::apartment_findfromoxid;
use crate::combase::apartment::apartment_get_current_or_mta;
use crate::combase::apartment::apartment_getoxid;
use crate::combase::apartment::apartment_release;
use crate::combase::stubmanager::get_stub_manager;
use crate::combase::stubmanager::get_stub_manager_from_object;
use crate::combase::stubmanager::ipid_get_dest_context;
use crate::combase::stubmanager::stub_manager_ext_addref;
use crate::combase::stubmanager::stub_manager_ext_release;
use crate::combase::stubmanager::stub_manager_find_ifstub;
use crate::combase::stubmanager::stub_manager_int_release;
use crate::combase::stubmanager::stub_manager_is_table_marshaled;
use crate::combase::stubmanager::stub_manager_new_ifstub;
use crate::combase::stubmanager::stub_manager_notify_unmarshal;
use crate::combase::stubmanager::stub_manager_release_marshal_data;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const NORMALEXTREFS: u32 = 5;

pub const SORFP_TABLEWEAK: u32 = SORF_OXRES1;

pub const SORFP_NOLIFETIMEMGMT: u32 = SORF_OXRES2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ifproxy {
    pub entry: list,
    pub parent: *mut proxy_manager,
    pub iface: *mut core::ffi::c_void,
    pub stdobjref: STDOBJREF,
    pub iid: IID,
    pub proxy: *mut IRpcProxyBuffer,
    pub refs: ULONG,
    pub chan: *mut IRpcChannelBuffer,
}
pub type Pifproxy = *mut ifproxy;

#[repr(C)]
pub struct proxy_manager {
    pub IMultiQI_iface: IMultiQI,
    pub IMarshal_iface: IMarshal,
    pub IClientSecurity_iface: IClientSecurity,
    pub parent: *mut apartment,
    pub entry: list,
    pub oxid: OXID,
    pub oxid_info: OXID_INFO,
    pub oid: OID,
    pub interfaces: list,
    pub refs: LONG,
    pub cs: CRITICAL_SECTION,
    pub sorflags: ULONG,
    pub remunk: *mut IRemUnknown,
    pub remoting_mutex: HANDLE,
    pub dest_context: MSHCTX,
    pub dest_context_data: *mut core::ffi::c_void,
}
pub type Pproxy_manager = *mut proxy_manager;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ftmarshaler {
    pub IUnknown_inner: IUnknown,
    pub IMarshal_iface: IMarshal,
    pub outer_unk: *mut IUnknown,
    pub refcount: LONG,
}
pub type Pftmarshaler = *mut ftmarshaler;

pub static ftmarshaler_inner_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(ftmarshaler_inner_QueryInterface),
    AddRef: Some(ftmarshaler_inner_AddRef),
    Release: Some(ftmarshaler_inner_Release),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub union ftmarshaler_data {
    pub value: UINT64,
    pub object: *mut IUnknown,
}
pub type Pftmarshaler_data = *mut ftmarshaler_data;

pub static ftmarshaler_vtbl: IMarshalVtbl = IMarshalVtbl {
    QueryInterface: Some(ftmarshaler_QueryInterface),
    AddRef: Some(ftmarshaler_AddRef),
    Release: Some(ftmarshaler_Release),
    GetUnmarshalClass: Some(ftmarshaler_GetUnmarshalClass),
    GetMarshalSizeMax: Some(ftmarshaler_GetMarshalSizeMax),
    MarshalInterface: Some(ftmarshaler_MarshalInterface),
    UnmarshalInterface: Some(ftmarshaler_UnmarshalInterface),
    ReleaseMarshalData: Some(ftmarshaler_ReleaseMarshalData),
    DisconnectObject: Some(ftmarshaler_DisconnectObject),
};

pub static ClientIdentity_Vtbl: IMultiQIVtbl = IMultiQIVtbl {
    QueryInterface: Some(ClientIdentity_QueryInterface),
    AddRef: Some(ClientIdentity_AddRef),
    Release: Some(ClientIdentity_Release),
    QueryMultipleInterfaces: Some(ClientIdentity_QueryMultipleInterfaces),
};

pub static ProxyMarshal_Vtbl: IMarshalVtbl = IMarshalVtbl {
    QueryInterface: Some(Proxy_QueryInterface),
    AddRef: Some(Proxy_AddRef),
    Release: Some(Proxy_Release),
    GetUnmarshalClass: Some(Proxy_GetUnmarshalClass),
    GetMarshalSizeMax: Some(Proxy_GetMarshalSizeMax),
    MarshalInterface: Some(Proxy_MarshalInterface),
    UnmarshalInterface: Some(Proxy_UnmarshalInterface),
    ReleaseMarshalData: Some(Proxy_ReleaseMarshalData),
    DisconnectObject: Some(Proxy_DisconnectObject),
};

pub static ProxyCliSec_Vtbl: IClientSecurityVtbl = IClientSecurityVtbl {
    QueryInterface: Some(ProxyCliSec_QueryInterface),
    AddRef: Some(ProxyCliSec_AddRef),
    Release: Some(ProxyCliSec_Release),
    QueryBlanket: Some(ProxyCliSec_QueryBlanket),
    SetBlanket: Some(ProxyCliSec_SetBlanket),
    CopyProxy: Some(ProxyCliSec_CopyProxy),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct stdmarshal {
    pub IMarshal_iface: IMarshal,
    pub refcount: LONG,
    pub dest_context: DWORD,
    pub dest_context_data: *mut core::ffi::c_void,
}
pub type Pstdmarshal = *mut stdmarshal;

pub static StdMarshalVtbl: IMarshalVtbl = IMarshalVtbl {
    QueryInterface: Some(StdMarshalImpl_QueryInterface),
    AddRef: Some(StdMarshalImpl_AddRef),
    Release: Some(StdMarshalImpl_Release),
    GetUnmarshalClass: Some(StdMarshalImpl_GetUnmarshalClass),
    GetMarshalSizeMax: Some(StdMarshalImpl_GetMarshalSizeMax),
    MarshalInterface: Some(StdMarshalImpl_MarshalInterface),
    UnmarshalInterface: Some(StdMarshalImpl_UnmarshalInterface),
    ReleaseMarshalData: Some(StdMarshalImpl_ReleaseMarshalData),
    DisconnectObject: Some(StdMarshalImpl_DisconnectObject),
};
unsafe extern "C" fn impl_from_IMultiQI(iface: *mut IMultiQI) -> *mut proxy_manager {
    return CONTAINING_RECORD!(iface, proxy_manager, IMultiQI_iface);
}

unsafe extern "C" fn impl_from_IMarshal(iface: *mut IMarshal) -> *mut proxy_manager {
    return CONTAINING_RECORD!(iface, proxy_manager, IMarshal_iface);
}

unsafe extern "C" fn impl_from_IClientSecurity(iface: *mut IClientSecurity) -> *mut proxy_manager {
    CONTAINING_RECORD!(iface, proxy_manager, IClientSecurity_iface)
}

unsafe extern "C" fn impl_ft_from_IUnknown(iface: *mut IUnknown) -> *mut ftmarshaler {
    return CONTAINING_RECORD!(iface, ftmarshaler, IUnknown_inner);
}

unsafe extern "C" fn impl_ft_from_IMarshal(iface: *mut IMarshal) -> *mut ftmarshaler {
    return CONTAINING_RECORD!(iface, ftmarshaler, IMarshal_iface);
}

#[no_mangle]
pub unsafe extern "system" fn CoMarshalHresult(stream: *mut IStream, hresult: HRESULT) -> HRESULT {
    let mut hresult = hresult;
    return IStream_Write(
        stream,
        core::ptr::addr_of_mut!(hresult) as *const core::ffi::c_void,
        core::mem::size_of::<HRESULT>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn CoUnmarshalHresult(
    stream: *mut IStream,
    phresult: *mut HRESULT,
) -> HRESULT {
    IStream_Read(
        stream,
        phresult as LPVOID,
        core::mem::size_of::<HRESULT>() as u32,
        core::ptr::null_mut(),
    )
}

#[no_mangle]
pub unsafe extern "system" fn CoGetInterfaceAndReleaseStream(stream: *mut IStream, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT { let mut hr: HRESULT; if stream.is_null() { return E_INVALIDARG; } hr = CoUnmarshalInterface(stream, riid, obj); IStream_Release(stream); return hr; }

#[no_mangle]
pub unsafe extern "system" fn CoMarshalInterThreadInterfaceInStream(
    riid: *const IID,
    unk: *mut IUnknown,
    stream: *mut *mut IStream,
) -> HRESULT {
    let mut xpos: ULARGE_INTEGER = core::mem::zeroed();
    let mut seekto: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, stream as *mut LPSTREAM);
    if hr < 0 {
        return hr;
    }
    hr = CoMarshalInterface(*stream, riid, unk, (MSHCTX_INPROC) as DWORD, core::ptr::null_mut(), MSHLFLAGS_NORMAL);

    if hr >= 0 {
        memset(&mut seekto as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<LARGE_INTEGER>());
        IStream_Seek(*stream, seekto, STREAM_SEEK_SET, &mut xpos);
    } else {
        IStream_Release(*stream);
        *stream = core::ptr::null_mut();
    }

    hr
}
unsafe extern "system" fn ftmarshaler_inner_QueryInterface(iface: *mut IUnknown, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let marshaler: *mut ftmarshaler = impl_ft_from_IUnknown(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(&raw const IID_IUnknown, riid) != 0 {
        *obj = &raw mut (*marshaler).IUnknown_inner as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IMarshal, riid) != 0 {
        *obj = &raw mut (*marshaler).IMarshal_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);

    S_OK
}
unsafe extern "system" fn ftmarshaler_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let marshaler: *mut ftmarshaler = impl_ft_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*marshaler).refcount) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn ftmarshaler_inner_Release(iface: *mut IUnknown) -> ULONG {
    let marshaler: *mut ftmarshaler = impl_ft_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*marshaler).refcount as *mut i32) as ULONG;

    if refcount == 0 {
        free(marshaler as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn ftmarshaler_QueryInterface(iface: *mut IMarshal, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let marshaler: *mut ftmarshaler = impl_ft_from_IMarshal(iface);
    return IUnknown_QueryInterface((*marshaler).outer_unk, riid, obj);
}
unsafe extern "system" fn ftmarshaler_AddRef(iface: *mut IMarshal) -> ULONG {
    let marshaler: *mut ftmarshaler = impl_ft_from_IMarshal(iface);

    return IUnknown_AddRef((*marshaler).outer_unk);
}
unsafe extern "system" fn ftmarshaler_Release(iface: *mut IMarshal) -> ULONG {
    let marshaler: *mut ftmarshaler = impl_ft_from_IMarshal(iface);

    IUnknown_Release((*marshaler).outer_unk)
}
unsafe extern "system" fn ftmarshaler_GetUnmarshalClass(
    iface: *mut IMarshal,
    riid: REFIID,
    pv: *mut core::ffi::c_void,
    dest_context: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlflags: DWORD,
    clsid: *mut CLSID,
) -> HRESULT {
    if dest_context == (MSHCTX_INPROC as DWORD) || dest_context == (MSHCTX_CROSSCTX as DWORD) {
        *clsid = CLSID_InProcFreeMarshaler;
    } else {
        *clsid = CLSID_StdMarshal;
    }

    S_OK
}
unsafe extern "system" fn ftmarshaler_GetMarshalSizeMax(
    iface: *mut IMarshal,
    riid: *const IID,
    pv: *mut ::core::ffi::c_void,
    dest_context: DWORD,
    pvDestContext: *mut ::core::ffi::c_void,
    mshlflags: DWORD,
    size: *mut DWORD,
) -> HRESULT {
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    if dest_context == (MSHCTX_INPROC as DWORD) || dest_context == (MSHCTX_CROSSCTX as DWORD) {
        *size = (core::mem::size_of::<DWORD>())
            .wrapping_add(core::mem::size_of::<ftmarshaler_data>())
            .wrapping_add(core::mem::size_of::<GUID>()) as DWORD;
        return S_OK;
    }

    CoGetStandardMarshal(riid, pv as *mut IUnknown, dest_context, pvDestContext, mshlflags, &raw mut marshal);
    hr = IMarshal_GetMarshalSizeMax(marshal, riid, pv, dest_context, pvDestContext, mshlflags, size);
    IMarshal_Release(marshal);
    return hr;
}

unsafe extern "system" fn ftmarshaler_MarshalInterface(iface: *mut IMarshal, stream: *mut IStream, riid: *const IID, pv: *mut core::ffi::c_void, dest_context: DWORD, pvDestContext: *mut core::ffi::c_void, mshlflags: DWORD) -> HRESULT {
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    /* If the marshalling happens inside the same process the interface pointer is
       copied between the apartments */
    if dest_context == (MSHCTX_INPROC as DWORD) || dest_context == (MSHCTX_CROSSCTX as DWORD) {
        let mut data: ftmarshaler_data = core::mem::zeroed();
        let mut unknown_guid: GUID = core::mem::zeroed();

        data.value = 0;
        hr = IUnknown_QueryInterface(pv as *mut IUnknown, riid, &mut data.object as *mut _ as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        /* don't hold a reference to table-weak marshaled interfaces */
        if mshlflags & MSHLFLAGS_TABLEWEAK != 0 {
            IUnknown_Release(data.object);
        }

        hr = IStream_Write(stream, &mshlflags as *const _ as *const core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, core::ptr::null_mut());
        if hr != S_OK {
            return STG_E_MEDIUMFULL;
        }

        hr = IStream_Write(stream, &data as *const _ as *const core::ffi::c_void, core::mem::size_of::<ftmarshaler_data>() as ULONG, core::ptr::null_mut());
        if hr != S_OK {
            return STG_E_MEDIUMFULL;
        }

        hr = IStream_Write(stream, &unknown_guid as *const _ as *const core::ffi::c_void, core::mem::size_of::<GUID>() as ULONG, core::ptr::null_mut());
        if hr != S_OK {
            return STG_E_MEDIUMFULL;
        }

        return S_OK;
    }

    /* Use the standard marshaler to handle all other cases */
    CoGetStandardMarshal(riid, pv as *mut IUnknown, dest_context, pvDestContext, mshlflags, &mut marshal);
    hr = IMarshal_MarshalInterface(marshal, stream, riid, pv, dest_context, pvDestContext, mshlflags);
    IMarshal_Release(marshal);
    hr
}

unsafe extern "system" fn ftmarshaler_UnmarshalInterface(
    iface: *mut IMarshal,
    stream: *mut IStream,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut data: ftmarshaler_data = ftmarshaler_data { value: 0 };
    let mut mshlflags: DWORD = 0;
    let mut unknown_guid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hr: HRESULT;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(mshlflags) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
        core::mem::size_of::<ftmarshaler_data>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(unknown_guid) as *mut core::ffi::c_void,
        core::mem::size_of::<GUID>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    hr = IUnknown_QueryInterface(data.object, riid, ppv);
    if (mshlflags & (MSHLFLAGS_TABLEWEAK | MSHLFLAGS_TABLESTRONG)) == 0 {
        IUnknown_Release(data.object);
    }

    hr
}

unsafe extern "system" fn ftmarshaler_ReleaseMarshalData(
    iface: *mut IMarshal,
    stream: *mut IStream,
) -> HRESULT {
    let mut data: ftmarshaler_data = ftmarshaler_data { value: 0 };
    let mut mshlflags: DWORD = 0;
    let mut unknown_guid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hr: HRESULT;

    hr = IStream_Read(
        stream,
        &mut mshlflags as *mut DWORD as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    hr = IStream_Read(
        stream,
        &mut data as *mut ftmarshaler_data as *mut core::ffi::c_void,
        core::mem::size_of::<ftmarshaler_data>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    hr = IStream_Read(
        stream,
        &mut unknown_guid as *mut GUID as *mut core::ffi::c_void,
        core::mem::size_of::<GUID>() as ULONG,
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    IUnknown_Release(data.object);
    return S_OK;
}
unsafe extern "system" fn ftmarshaler_DisconnectObject(
    iface: *mut IMarshal,
    reserved: DWORD,
) -> HRESULT {
    // TRACE("\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoCreateFreeThreadedMarshaler(
    outer: *mut IUnknown,
    marshaler: *mut *mut IUnknown,
) -> HRESULT {
    let mut object: *mut ftmarshaler = core::ptr::null_mut::<ftmarshaler>();

    object = malloc(core::mem::size_of::<ftmarshaler>()) as *mut ftmarshaler;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IUnknown_inner.lpVtbl = &raw const ftmarshaler_inner_vtbl;
    (*object).IMarshal_iface.lpVtbl = &raw const ftmarshaler_vtbl;
    (*object).refcount = 1;
    (*object).outer_unk = if !outer.is_null() {
        outer
    } else {
        &raw mut (*object).IUnknown_inner
    };

    *marshaler = &raw mut (*object).IUnknown_inner;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoGetMarshalSizeMax(
    size: *mut ULONG,
    riid: *const IID,
    unk: *mut IUnknown,
    dest_context: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlFlags: DWORD,
) -> HRESULT {
    let mut std_marshal: BOOL = (FALSE) as BOOL;
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    if unk.is_null() {
        return E_POINTER;
    }

    hr = IUnknown_QueryInterface(
        unk,
        core::ptr::addr_of!(IID_IMarshal),
        &mut marshal as *mut *mut IMarshal as *mut *mut core::ffi::c_void,
    );
    if hr != S_OK {
        std_marshal = (TRUE) as BOOL;
        hr = CoGetStandardMarshal(
            riid,
            unk,
            dest_context,
            pvDestContext,
            mshlFlags,
            &mut marshal,
        );
    }
    if hr != S_OK {
        return hr;
    }

    hr = IMarshal_GetMarshalSizeMax(
        marshal,
        riid,
        (unk).cast(),
        dest_context,
        pvDestContext,
        mshlFlags,
        size,
    );
    if std_marshal == 0 {
        /* add on the size of the whole OBJREF structure like native does */
        *size += core::mem::size_of::<OBJREF>() as ULONG;
    }

    IMarshal_Release(marshal);
    hr
}

unsafe extern "C" fn dump_mshflags(flags: MSHLFLAGS) {
    if flags & MSHLFLAGS_TABLESTRONG != 0 {
        TRACE!(" MSHLFLAGS_TABLESTRONG");
    }
    if flags & MSHLFLAGS_TABLEWEAK != 0 {
        TRACE!(" MSHLFLAGS_TABLEWEAK");
    }
    if !(flags & (MSHLFLAGS_TABLESTRONG | MSHLFLAGS_TABLEWEAK) != 0) {
        TRACE!(" MSHLFLAGS_NORMAL");
    }
    if flags & MSHLFLAGS_NOPING != 0 {
        TRACE!(" MSHLFLAGS_NOPING");
    }
}

#[no_mangle]
pub unsafe extern "system" fn CoMarshalInterface(
    stream: *mut IStream,
    riid: *const IID,
    unk: *mut IUnknown,
    dest_context: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlFlags: DWORD,
) -> HRESULT {
    let mut marshaler_clsid: CLSID = core::mem::zeroed();
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    dump_mshflags(mshlFlags);

    if unk.is_null() || stream.is_null() {
        return E_INVALIDARG;
    }

    hr = IUnknown_QueryInterface(unk, &IID_IMarshal, &mut marshal as *mut *mut IMarshal as *mut *mut core::ffi::c_void);
    if hr != S_OK {
        hr = CoGetStandardMarshal(riid, unk, dest_context, pvDestContext, mshlFlags, &mut marshal);
    }
    if hr != S_OK {
        ERR!("Failed to get marshaller, %#lx\n", hr);
        return hr;
    }

    hr = IMarshal_GetUnmarshalClass(marshal, riid, (unk).cast(), dest_context, pvDestContext, mshlFlags, &mut marshaler_clsid);
    if hr != S_OK {
        ERR!("IMarshal::GetUnmarshalClass failed, %#lx\n", hr);
        IMarshal_Release(marshal);
        return hr;
    }

    // FIXME: implement handler marshaling too
    if ((IsEqualCLSID!(&raw const marshaler_clsid, &raw const CLSID_StdMarshal)) != 0) {
    } else {
        let mut objref: OBJREF = core::mem::zeroed();

        objref.signature = OBJREF_SIGNATURE;
        objref.iid = *riid;
        objref.flags = OBJREF_CUSTOM;
        objref.u_objref.u_custom.clsid = marshaler_clsid;
        objref.u_objref.u_custom.cbExtension = 0;
        objref.u_objref.u_custom.size = 0;
        hr = IMarshal_GetMarshalSizeMax(marshal, riid, (unk).cast(), dest_context, pvDestContext, mshlFlags, &mut objref.u_objref.u_custom.size);
        if hr != S_OK {
            ERR!("Failed to get max size of marshal data, error %#lx\n", hr);
            IMarshal_Release(marshal);
            return hr;
        }
        // write constant sized common header and OR_CUSTOM data into stream
        hr = IStream_Write(stream, (&raw mut objref).cast(), (FIELD_OFFSET!(OBJREF, u_objref.u_custom.pData)) as ULONG, core::ptr::null_mut());
        if hr != S_OK {
            ERR!("Failed to write OR_CUSTOM header to stream with %#lx\n", hr);
            IMarshal_Release(marshal);
            return hr;
        }
    }

    hr = IMarshal_MarshalInterface(marshal, stream, riid, (unk).cast(), dest_context, pvDestContext, mshlFlags);
    if hr != S_OK {
        ERR!("Failed to marshal the interface %s, hr %#lx\n", debugstr_guid(riid), hr);
        IMarshal_Release(marshal);
        return hr;
    }

    // cleanup:
    IMarshal_Release(marshal);

    return hr;
}

unsafe extern "C" fn get_unmarshaler_from_stream(
    stream: *mut IStream,
    marshal: *mut *mut IMarshal,
    iid: *mut IID,
) -> HRESULT {
    let mut objref: OBJREF = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut res: ULONG = core::mem::zeroed();

    /* read common OBJREF header */
    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(objref) as *mut core::ffi::c_void,
        FIELD_OFFSET!(OBJREF, u_objref) as ULONG,
        &mut res,
    );
    if hr != S_OK || (res != FIELD_OFFSET!(OBJREF, u_objref) as ULONG) {
        ERR!("Failed to read common OBJREF header, %#lx\n", hr);
        return STG_E_READFAULT;
    }

    /* sanity check on header */
    if objref.signature != OBJREF_SIGNATURE {
        ERR!("Bad OBJREF signature %#lx\n", objref.signature);
        return RPC_E_INVALID_OBJREF;
    }

    if !iid.is_null() {
        *iid = objref.iid;
    }

    /* FIXME: handler marshaling */
    if objref.flags & OBJREF_STANDARD != 0 {
        *marshal = core::ptr::null_mut();
        return S_FALSE;
    } else if objref.flags & OBJREF_CUSTOM != 0 {
        let custom_header_size: ULONG = (FIELD_OFFSET!(OBJREF, u_objref.u_custom.pData)
            - FIELD_OFFSET!(OBJREF, u_objref.u_custom)) as ULONG;

        /* read constant sized OR_CUSTOM data from stream */
        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(objref.u_objref.u_custom) as *mut core::ffi::c_void,
            custom_header_size,
            &mut res,
        );
        if hr != S_OK || (res != custom_header_size) {
            ERR!("Failed to read OR_CUSTOM header, %#lx\n", hr);
            return STG_E_READFAULT;
        }
        /* now create the marshaler specified in the stream */
        hr = CoCreateInstance(
            core::ptr::addr_of_mut!(objref.u_objref.u_custom.clsid),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IMarshal),
            marshal as *mut LPVOID,
        );
    } else {
        return RPC_E_INVALID_OBJREF;
    }

    if hr != S_OK {
        ERR!("Failed to create marshal, %#lx\n", hr);
    }

    hr
}

unsafe extern "C" fn std_release_marshal_data(stream: *mut IStream) -> HRESULT {
    let mut stubmgr: *mut stub_manager = core::ptr::null_mut();
    let mut obj: OR_STANDARD = core::mem::zeroed();
    let mut apt: *mut apartment = core::ptr::null_mut();
    let mut res: ULONG = 0;
    let mut hr: HRESULT;

    hr = IStream_Read(
        stream,
        &mut obj as *mut OR_STANDARD as *mut core::ffi::c_void,
        core::mem::size_of::<OR_STANDARD>() as ULONG,
        &mut res,
    );
    if hr != S_OK {
        return STG_E_READFAULT;
    }

    if obj.saResAddr.wNumEntries != 0 {
        ERR!("unsupported size of DUALSTRINGARRAY\n");
        return E_NOTIMPL;
    }

    apt = apartment_findfromoxid(obj.std.oxid);
    if apt.is_null() {
        WARN!(
            "Could not map OXID %s to apartment object\n",
            wine_dbgstr_longlong(obj.std.oxid)
        );
        return RPC_E_INVALID_OBJREF;
    }

    stubmgr = get_stub_manager(apt, obj.std.oid);
    if stubmgr.is_null() {
        apartment_release(apt);
        ERR!(
            "could not map object ID to stub manager, oxid=%s, oid=%s\n",
            wine_dbgstr_longlong(obj.std.oxid),
            wine_dbgstr_longlong(obj.std.oid)
        );
        return RPC_E_INVALID_OBJREF;
    }

    stub_manager_release_marshal_data(
        stubmgr,
        obj.std.cPublicRefs,
        &mut obj.std.ipid,
        (obj.std.flags & SORFP_TABLEWEAK) as BOOL,
    );

    stub_manager_int_release(stubmgr);
    apartment_release(apt);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoReleaseMarshalData(stream: *mut IStream) -> HRESULT {
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_unmarshaler_from_stream(stream, &mut marshal, core::ptr::null_mut());
    if hr == S_FALSE {
        hr = std_release_marshal_data(stream);
        if hr != S_OK {
            ERR!("StdMarshal ReleaseMarshalData failed with error %#lx\n", hr);
        }
        return hr;
    }
    if hr != S_OK {
        return hr;
    }

    /* call the helper object to do the releasing of marshal data */
    hr = IMarshal_ReleaseMarshalData(marshal, stream);
    if hr != S_OK {
        ERR!("IMarshal::ReleaseMarshalData failed with error %#lx\n", hr);
    }

    IMarshal_Release(marshal);
    return hr;
}
unsafe extern "C" fn std_unmarshal_interface(
    dest_context: MSHCTX,
    dest_context_data: LPVOID,
    stream: *mut IStream,
    riid: *const IID,
    ppv: *mut LPVOID,
    dest_context_known: BOOL,
) -> HRESULT {
    let mut dest_context = dest_context;
    let mut dest_context_data = dest_context_data;
    let mut dest_context_known = dest_context_known;
    let mut stubmgr: *mut stub_manager = core::ptr::null_mut();
    let mut obj: OR_STANDARD = core::mem::zeroed();
    let mut res: ULONG = 0;
    let mut hres: HRESULT = 0;
    let mut apt: *mut apartment;
    let mut stub_apt: *mut apartment = core::ptr::null_mut();

    /* we need an apartment to unmarshal into */
    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("Apartment not initialized\n");
        return CO_E_NOTINITIALIZED;
    }

    /* read STDOBJREF from wire */
    hres = IStream_Read(
        stream,
        &mut obj as *mut _ as *mut core::ffi::c_void,
        core::mem::offset_of!(OR_STANDARD, saResAddr.aStringArray) as ULONG,
        &mut res,
    );
    if hres != S_OK {
        apartment_release(apt);
        return STG_E_READFAULT;
    }

    if obj.saResAddr.wNumEntries != 0 {
        ERR!("unsupported size of DUALSTRINGARRAY\n");
        return E_NOTIMPL;
    }

    /* check if we're marshalling back to ourselves */
    if apartment_getoxid(apt) == obj.std.oxid && {
        stubmgr = get_stub_manager(apt, obj.std.oid);
        !stubmgr.is_null()
    } {
        hres = IUnknown_QueryInterface((*stubmgr).object, riid, ppv);

        /* unref the ifstub. FIXME: only do this on success? */
        if stub_manager_is_table_marshaled(stubmgr, &mut obj.std.ipid) == 0 {
            stub_manager_ext_release(
                stubmgr,
                obj.std.cPublicRefs,
                (obj.std.flags & SORFP_TABLEWEAK) as BOOL,
                (FALSE) as BOOL,
            );
        }

        stub_manager_int_release(stubmgr);
        apartment_release(apt);
        return hres;
    }

    /* notify stub manager about unmarshal if process-local object.
     * note: if the oxid is not found then we and native will quite happily
     * ignore table marshaling and normal marshaling rules regarding number of
     * unmarshals, etc, but if you abuse these rules then your proxy could end
     * up returning RPC_E_DISCONNECTED. */
    stub_apt = apartment_findfromoxid(obj.std.oxid);
    if !stub_apt.is_null() {
        stubmgr = get_stub_manager(stub_apt, obj.std.oid);
        if !stubmgr.is_null() {
            if stub_manager_notify_unmarshal(stubmgr, &mut obj.std.ipid) == 0 {
                hres = CO_E_OBJNOTCONNECTED;
            }
            if hres >= 0 && ((dest_context_known) == 0) {
                hres = ipid_get_dest_context(
                    &mut obj.std.ipid,
                    &mut dest_context,
                    &mut dest_context_data,
                );
            }
        } else {
            WARN!(
                "Couldn't find object for OXID %s, OID %s, assuming disconnected\n",
                wine_dbgstr_longlong(obj.std.oxid),
                wine_dbgstr_longlong(obj.std.oid),
            );
            hres = CO_E_OBJNOTCONNECTED;
        }
    } else {
        TRACE!(
            "Treating unmarshal from OXID %s as inter-process\n",
            wine_dbgstr_longlong(obj.std.oxid),
        );
    }

    if hres == S_OK {
        hres = unmarshal_object(
            &obj.std,
            apt,
            dest_context,
            dest_context_data,
            riid,
            if !stubmgr.is_null() {
                &(*stubmgr).oxid_info
            } else {
                core::ptr::null()
            },
            ppv,
        );
    }

    if !stubmgr.is_null() {
        stub_manager_int_release(stubmgr);
    }
    if !stub_apt.is_null() {
        apartment_release(stub_apt);
    }

    if hres != S_OK {
        WARN!("Failed with error %#lx\n", hres);
    } else {
        TRACE!("Successfully created proxy %p\n", *ppv);
    }

    apartment_release(apt);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn CoUnmarshalInterface(
    stream: *mut IStream,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut object: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut iid: IID = IID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };

    if stream.is_null() || ppv.is_null() {
        return E_INVALIDARG;
    }

    hr = get_unmarshaler_from_stream(stream, &mut marshal, &mut iid);
    if hr == S_FALSE {
        hr = std_unmarshal_interface(
            0,
            core::ptr::null_mut(),
            stream,
            &mut iid,
            &mut object as *mut *mut IUnknown as *mut LPVOID,
            (FALSE) as BOOL,
        );
        if hr != S_OK {
            ERR!("StdMarshal UnmarshalInterface failed, hr %#lx\n", hr);
        }
    } else if hr == S_OK {
        /* call the helper object to do the actual unmarshaling */
        hr = IMarshal_UnmarshalInterface(
            marshal,
            stream,
            &mut iid,
            &mut object as *mut *mut IUnknown as *mut LPVOID,
        );
        IMarshal_Release(marshal);
        if hr != S_OK {
            ERR!("IMarshal::UnmarshalInterface failed, hr %#lx\n", hr);
        }
    }

    if hr == S_OK {
        /* IID_NULL means use the interface ID of the marshaled object */
        if ((IsEqualIID!(riid, &raw const IID_NULL)) == 0) && ((IsEqualIID!(riid, &raw const iid)) == 0) {
            hr = IUnknown_QueryInterface(object, riid, ppv);
            if hr != S_OK {
                ERR!("Couldn't query for interface %s, hr %#lx\n", debugstr_guid(riid), hr);
            }
            IUnknown_Release(object);
        } else {
            *ppv = object as LPVOID;
        }
    }

    hr
}

unsafe extern "C" fn get_facbuf_for_iid(
    riid: *const IID,
    facbuf: *mut *mut IPSFactoryBuffer,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut clsid: CLSID = CLSID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    hr = CoGetPSClsid(riid, &mut clsid);
    if hr != S_OK {
        return hr;
    }
    return CoGetClassObject(
        &mut clsid,
        CLSCTX_INPROC_SERVER | CLSCTX_PS_DLL,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IPSFactoryBuffer),
        facbuf as *mut LPVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn marshal_object(apt: *mut apartment, stdobjref: *mut STDOBJREF, riid: *const IID, object: *mut IUnknown, dest_context: DWORD, dest_context_data: *mut ::core::ffi::c_void, mshlflags: MSHLFLAGS) -> HRESULT {
    let mut manager: *mut stub_manager;
    let mut ifstub: *mut ifstub;
    let mut tablemarshal: BOOL;
    let mut hr: HRESULT;

    (*stdobjref).oxid = apartment_getoxid(apt);

    hr = apartment_createwindowifneeded(apt);
    if hr != S_OK {
        return hr;
    }

    manager = get_stub_manager_from_object(apt, object, (TRUE) as BOOL);
    if manager.is_null() {
        return E_OUTOFMEMORY;
    }

    (*stdobjref).flags = SORF_NULL;
    if mshlflags & MSHLFLAGS_TABLEWEAK != 0 {
        (*stdobjref).flags |= SORFP_TABLEWEAK;
    }
    if mshlflags & MSHLFLAGS_NOPING != 0 {
        (*stdobjref).flags |= SORF_NOPING;
    }
    (*stdobjref).oid = (*manager).oid;

    tablemarshal = ((mshlflags & MSHLFLAGS_TABLESTRONG) != 0 || (mshlflags & MSHLFLAGS_TABLEWEAK) != 0) as BOOL;

    /* make sure ifstub that we are creating is unique */
    ifstub = stub_manager_find_ifstub(manager, riid, mshlflags);
    if ifstub.is_null() {
        let mut stub: *mut IRpcStubBuffer = core::ptr::null_mut();

        /* IUnknown doesn't require a stub buffer, because it never goes out on
         * the wire */
        if ((IsEqualIID!(riid, &raw const IID_IUnknown)) == 0) {
            let mut psfb: *mut IPSFactoryBuffer = core::ptr::null_mut();

            hr = get_facbuf_for_iid(riid, &mut psfb);
            if hr == S_OK {
                hr = IPSFactoryBuffer_CreateStub(psfb, riid, (*manager).object, &mut stub);
                IPSFactoryBuffer_Release(psfb);
                if hr != S_OK {
                    ERR!(
                        "Failed to create an IRpcStubBuffer from IPSFactory for %s with error %#lx\n",
                        debugstr_guid(riid),
                        hr
                    );
                }
            } else {
                WARN!(
                    "couldn't get IPSFactory buffer for interface %s\n",
                    debugstr_guid(riid)
                );
                hr = E_NOINTERFACE;
            }
        }

        if hr == S_OK {
            ifstub = stub_manager_new_ifstub(manager, stub, riid, dest_context, dest_context_data, mshlflags);
            if ifstub.is_null() {
                hr = E_OUTOFMEMORY;
            }
        }
        if !stub.is_null() {
            IRpcStubBuffer_Release(stub);
        }

        if hr != S_OK {
            stub_manager_int_release(manager);
            /* destroy the stub manager if it has no ifstubs by releasing
             * zero external references */
            stub_manager_ext_release(manager, 0, (FALSE) as BOOL, (TRUE) as BOOL);
            return hr;
        }
    }

    if tablemarshal == 0 {
        (*stdobjref).cPublicRefs = NORMALEXTREFS;
        stub_manager_ext_addref(manager, (*stdobjref).cPublicRefs, (FALSE) as BOOL);
    } else {
        (*stdobjref).cPublicRefs = 0;
        if mshlflags & MSHLFLAGS_TABLESTRONG != 0 {
            stub_manager_ext_addref(manager, 1, (FALSE) as BOOL);
        } else {
            stub_manager_ext_addref(manager, 0, (TRUE) as BOOL);
        }
    }

    /* FIXME: check return value */
    rpc_register_interface(riid);

    (*stdobjref).ipid = (*ifstub).ipid;

    stub_manager_int_release(manager);
    return S_OK;
}
unsafe extern "system" fn ClientIdentity_QueryInterface(
    mut iface: *mut IMultiQI,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut mqi: MULTI_QI = MULTI_QI {
        pIID: ::core::ptr::null::<IID>(),
        pItf: ::core::ptr::null_mut::<IUnknown>(),
        hr: 0,
    };

    mqi.pIID = riid;
    hr = IMultiQI_QueryMultipleInterfaces(iface, 1, &raw mut mqi);
    *ppv = mqi.pItf as *mut ::core::ffi::c_void;

    return hr;
}

unsafe extern "system" fn ClientIdentity_AddRef(iface: *mut IMultiQI) -> ULONG {
    let This: *mut proxy_manager = impl_from_IMultiQI(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ClientIdentity_Release(iface: *mut IMultiQI) -> ULONG {
    let This: *mut proxy_manager = impl_from_IMultiQI(iface);
    let refs: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs) as *mut LONG) as ULONG;
    if refs == 0 {
        proxy_manager_destroy(This);
    }
    return refs;
}

unsafe extern "system" fn ClientIdentity_QueryMultipleInterfaces(iface: *mut IMultiQI, cMQIs: ULONG, pMQIs: *mut MULTI_QI) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IMultiQI(iface);
    let mut qiresults: *mut REMQIRESULT = core::ptr::null_mut();
    let mut nonlocal_mqis: ULONG = 0;
    let mut i: ULONG;
    let mut successful_mqis: ULONG = 0;
    let iids: *mut IID = malloc(cMQIs as usize * core::mem::size_of::<IID>()) as *mut IID;
    /* mapping of RemQueryInterface index to QueryMultipleInterfaces index */
    let mapping: *mut ULONG = malloc(cMQIs as usize * core::mem::size_of::<ULONG>()) as *mut ULONG;

    /* try to get a local interface - this includes already active proxy
     * interfaces and also interfaces exposed by the proxy manager */
    i = 0;
    while i < cMQIs {
        (*pMQIs.offset(i as isize)).hr = proxy_manager_query_local_interface(This, (*pMQIs.offset(i as isize)).pIID, &raw mut (*pMQIs.offset(i as isize)).pItf as *mut *mut core::ffi::c_void);
        if (*pMQIs.offset(i as isize)).hr == S_OK {
            successful_mqis = successful_mqis.wrapping_add(1);
        } else {
            *iids.offset(nonlocal_mqis as isize) = *(*pMQIs.offset(i as isize)).pIID;
            *mapping.offset(nonlocal_mqis as isize) = i;
            nonlocal_mqis = nonlocal_mqis.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    /* if we have more than one interface not found locally then we must try
     * to query the remote object for it */
    if nonlocal_mqis != 0 {
        let mut remunk: *mut IRemUnknown = core::ptr::null_mut();
        let mut hr: HRESULT;
        let ipid: *mut IPID;

        /* get the ipid of the first entry */
        /* FIXME: should we implement ClientIdentity on the ifproxies instead
         * of the proxy_manager so we use the correct ipid here? */
        ipid = &raw mut (*(LIST_ENTRY!(list_head(&raw mut (*This).interfaces), ifproxy, entry))).stdobjref.ipid;

        /* get IRemUnknown proxy so we can communicate with the remote object */
        hr = proxy_manager_get_remunknown(This, &raw mut remunk);

        if hr >= 0 {
            hr = IRemUnknown_RemQueryInterface(remunk, ipid, NORMALEXTREFS, (nonlocal_mqis) as u16, iids, &raw mut qiresults);
            IRemUnknown_Release(remunk);
            if hr < 0 {
                WARN!("IRemUnknown_RemQueryInterface failed with error %#lx\n", hr);
            }
        }

        /* IRemUnknown_RemQueryInterface can return S_FALSE if only some of
         * the interfaces were returned */
        if hr >= 0 {
            let apt: *mut apartment = apartment_get_current_or_mta();

            /* try to unmarshal each object returned to us */
            i = 0;
            while i < nonlocal_mqis {
                let index: ULONG = *mapping.offset(i as isize);
                let mut hrobj: HRESULT = (*qiresults.offset(i as isize)).hResult;
                if hrobj == S_OK {
                    hrobj = unmarshal_object(
                        &raw mut (*qiresults.offset(i as isize)).std,
                        apt,
                        (*This).dest_context,
                        (*This).dest_context_data,
                        (*pMQIs.offset(index as isize)).pIID,
                        &raw mut (*This).oxid_info,
                        &raw mut (*pMQIs.offset(index as isize)).pItf as *mut *mut core::ffi::c_void,
                    );
                }

                if hrobj == S_OK {
                    successful_mqis = successful_mqis.wrapping_add(1);
                } else {
                    ERR!("Failed to get pointer to interface %s\n", debugstr_guid((*pMQIs.offset(index as isize)).pIID));
                }
                (*pMQIs.offset(index as isize)).hr = hrobj;
                i = i.wrapping_add(1);
            }

            apartment_release(apt);
        }

        /* free the memory allocated by the proxy */
        CoTaskMemFree((qiresults).cast());
    }

    free((iids).cast());
    free((mapping).cast());

    if successful_mqis == cMQIs {
        return S_OK; /* we got all requested interfaces */
    } else if successful_mqis == 0 {
        return E_NOINTERFACE; /* we didn't get any interfaces */
    } else {
        return S_FALSE; /* we got some interfaces */
    }
}
unsafe extern "system" fn Proxy_QueryInterface(
    iface: *mut IMarshal,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IMarshal(iface);
    return IMultiQI_QueryInterface(core::ptr::addr_of_mut!((*This).IMultiQI_iface), riid, ppvObject);
}
unsafe extern "system" fn Proxy_AddRef(iface: *mut IMarshal) -> ULONG {
    let This: *mut proxy_manager = impl_from_IMarshal(iface);
    return IMultiQI_AddRef(core::ptr::addr_of_mut!((*This).IMultiQI_iface));
}

unsafe extern "system" fn Proxy_Release(iface: *mut IMarshal) -> ULONG {
    let This: *mut proxy_manager = impl_from_IMarshal(iface);
    return IMultiQI_Release(core::ptr::addr_of_mut!((*This).IMultiQI_iface));
}
unsafe extern "system" fn Proxy_GetUnmarshalClass(
    iface: *mut IMarshal,
    riid: *const IID,
    pv: *mut core::ffi::c_void,
    dwDestContext: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlflags: DWORD,
    pCid: *mut CLSID,
) -> HRESULT {
    *pCid = CLSID_StdMarshal;
    return S_OK;
}

unsafe extern "system" fn Proxy_GetMarshalSizeMax(
    iface: *mut IMarshal,
    riid: *const IID,
    pv: *mut core::ffi::c_void,
    dwDestContext: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlflags: DWORD,
    pSize: *mut DWORD,
) -> HRESULT {
    *pSize = core::mem::offset_of!(OBJREF, u_objref.u_standard.saResAddr.aStringArray) as DWORD;
    return S_OK;
}

unsafe extern "C" fn fill_std_objref(objref: *mut OBJREF, iid: *const GUID, std: *mut STDOBJREF) {
    (*objref).signature = OBJREF_SIGNATURE as ULONG;
    (*objref).flags = OBJREF_STANDARD as ULONG;
    (*objref).iid = *iid;
    if !std.is_null() {
        (*objref).u_objref.u_standard.std = *std;
    }
    memset(
        &raw mut (*objref).u_objref.u_standard.saResAddr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DUALSTRINGARRAY>() as size_t,
    );
}

unsafe extern "system" fn Proxy_MarshalInterface(
    iface: LPMARSHAL,
    pStm: *mut IStream,
    riid: REFIID,
    pv: *mut core::ffi::c_void,
    dwDestContext: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlflags: DWORD,
) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IMarshal(iface as *mut IMarshal);
    let mut hr: HRESULT;
    let mut ifproxy: *mut ifproxy = core::ptr::null_mut();

    hr = proxy_manager_find_ifproxy(This, riid, &mut ifproxy);
    if hr >= 0 {
        let mut stdobjref: STDOBJREF = (*ifproxy).stdobjref;

        stdobjref.cPublicRefs = 0;

        if mshlflags != MSHLFLAGS_TABLEWEAK && mshlflags != MSHLFLAGS_TABLESTRONG {
            let mut cPublicRefs: ULONG = (*ifproxy).refs;
            let mut cPublicRefsOld: ULONG;
            loop {
                let mut cPublicRefsNew: ULONG;
                cPublicRefsOld = cPublicRefs;
                stdobjref.cPublicRefs = cPublicRefs / 2;
                cPublicRefsNew = cPublicRefs - stdobjref.cPublicRefs;
                cPublicRefs = (InterlockedCompareExchange(
                    &mut (*ifproxy).refs as *mut ULONG as *mut LONG,
                    (cPublicRefsNew) as i32,
                    (cPublicRefsOld) as i32,
                )) as ULONG;
                if cPublicRefs == cPublicRefsOld {
                    break;
                }
            }
        }

        if stdobjref.cPublicRefs == 0 && mshlflags != MSHLFLAGS_TABLEWEAK {
            let mut remunk: *mut IRemUnknown = core::ptr::null_mut();
            hr = proxy_manager_get_remunknown(This, &mut remunk);
            if hr == S_OK {
                let mut hrref: HRESULT = S_OK;
                let mut rif: REMINTERFACEREF = core::mem::zeroed();
                rif.ipid = (*ifproxy).stdobjref.ipid;
                rif.cPublicRefs = if mshlflags == MSHLFLAGS_TABLESTRONG {
                    1
                } else {
                    NORMALEXTREFS
                };
                rif.cPrivateRefs = 0;
                hr = IRemUnknown_RemAddRef(remunk, 1, &mut rif, &mut hrref);
                IRemUnknown_Release(remunk);
                if hr == S_OK && hrref == S_OK {
                    if mshlflags != MSHLFLAGS_TABLESTRONG {
                        stdobjref.cPublicRefs = rif.cPublicRefs;
                    }
                } else {
                    ERR!(
                        "IRemUnknown_RemAddRef returned with %#lx, hrref = %#lx\n",
                        hr,
                        hrref
                    );
                }
            }
        }

        if hr >= 0 {
            let mut objref: OBJREF = core::mem::zeroed();

            fill_std_objref(&mut objref, riid, &mut stdobjref);
            hr = IStream_Write(
                pStm,
                (&raw mut objref).cast(),
                core::mem::offset_of!(OBJREF, u_objref.u_standard.saResAddr.aStringArray) as ULONG,
                core::ptr::null_mut(),
            );
        }
    } else {
        let mut remunk: *mut IRemUnknown = unsafe { core::mem::zeroed() };
        let mut ipid: *mut IPID;
        let mut qiresults: *mut REMQIRESULT = core::ptr::null_mut();
        let mut iid: IID = *riid;

        ipid = &mut (*LIST_ENTRY!(list_head(&mut (*This).interfaces), ifproxy, entry)).stdobjref.ipid;

        hr = proxy_manager_get_remunknown(This, &mut remunk);

        if hr == S_OK {
            hr = IRemUnknown_RemQueryInterface(
                remunk,
                ipid,
                NORMALEXTREFS,
                1,
                &mut iid,
                &mut qiresults,
            );
            if hr >= 0 {
                let mut objref: OBJREF = core::mem::zeroed();

                fill_std_objref(&mut objref, riid, &mut (*qiresults).std);
                hr = IStream_Write(
                    pStm,
                    (&raw mut objref).cast(),
                    core::mem::offset_of!(OBJREF, u_objref.u_standard.saResAddr.aStringArray) as ULONG,
                    core::ptr::null_mut(),
                );
                if hr < 0 {
                    let mut rif: REMINTERFACEREF = core::mem::zeroed();
                    rif.ipid = (*qiresults).std.ipid;
                    rif.cPublicRefs = (*qiresults).std.cPublicRefs;
                    rif.cPrivateRefs = 0;
                    IRemUnknown_RemRelease(remunk, 1, &mut rif);
                }
                CoTaskMemFree((qiresults).cast());
            } else {
                ERR!("IRemUnknown_RemQueryInterface failed with error %#lx\n", hr);
            }
            IRemUnknown_Release(remunk);
        }
    }

    hr
}

unsafe extern "system" fn Proxy_UnmarshalInterface(
    iface: *mut IMarshal,
    pStm: *mut IStream,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IMarshal(iface);
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = StdMarshalImpl_Construct(
        core::ptr::addr_of!(IID_IMarshal),
        (*This).dest_context as DWORD,
        (*This).dest_context_data,
        &mut marshal as *mut *mut IMarshal as *mut *mut core::ffi::c_void,
    );
    if 0 > hr {
        return hr;
    }

    hr = IMarshal_UnmarshalInterface(marshal, pStm, riid, ppv);
    IMarshal_Release(marshal);
    return hr;
}
unsafe extern "system" fn Proxy_ReleaseMarshalData(iface: *mut IMarshal, pStm: *mut IStream) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IMarshal(iface);
    let mut marshal: *mut IMarshal = core::ptr::null_mut::<IMarshal>();
    let mut hr: HRESULT;

    hr = StdMarshalImpl_Construct(
        core::ptr::addr_of!(IID_IMarshal),
        (*This).dest_context as DWORD,
        (*This).dest_context_data,
        core::ptr::addr_of_mut!(marshal) as *mut LPVOID,
    );
    if ((hr) < 0) {
        return hr;
    }

    hr = IMarshal_ReleaseMarshalData(marshal, pStm);
    IMarshal_Release(marshal);
    return hr;
}

unsafe extern "system" fn Proxy_DisconnectObject(iface: *mut IMarshal, dwReserved: DWORD) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IMarshal(iface);
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = StdMarshalImpl_Construct(&raw const IID_IMarshal, (*This).dest_context as DWORD,
            (*This).dest_context_data, &raw mut marshal as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = IMarshal_DisconnectObject(marshal, dwReserved);
    IMarshal_Release(marshal);
    return hr;
}

unsafe extern "system" fn ProxyCliSec_QueryInterface(
    iface: *mut IClientSecurity,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut proxy_manager = impl_from_IClientSecurity(iface);
    return IMultiQI_QueryInterface(core::ptr::addr_of_mut!((*This).IMultiQI_iface), riid, ppvObject);
}
unsafe extern "system" fn ProxyCliSec_AddRef(iface: *mut IClientSecurity) -> ULONG {
    let This: *mut proxy_manager = impl_from_IClientSecurity(iface);
    return IMultiQI_AddRef(core::ptr::addr_of_mut!((*This).IMultiQI_iface));
}

unsafe extern "system" fn ProxyCliSec_Release(iface: *mut IClientSecurity) -> ULONG {
    let This: *mut proxy_manager = impl_from_IClientSecurity(iface);
    return IMultiQI_Release(core::ptr::addr_of_mut!((*This).IMultiQI_iface));
}

unsafe extern "system" fn ProxyCliSec_QueryBlanket(
    iface: *mut IClientSecurity,
    pProxy: *mut IUnknown,
    pAuthnSvc: *mut DWORD,
    pAuthzSvc: *mut DWORD,
    ppServerPrincName: *mut *mut OLECHAR,
    pAuthnLevel: *mut DWORD,
    pImpLevel: *mut DWORD,
    pAuthInfo: *mut *mut core::ffi::c_void,
    pCapabilities: *mut DWORD,
) -> HRESULT {
    if !pAuthnSvc.is_null() {
        *pAuthnSvc = 0;
    }
    if !pAuthzSvc.is_null() {
        *pAuthzSvc = 0;
    }
    if !ppServerPrincName.is_null() {
        *ppServerPrincName = core::ptr::null_mut::<OLECHAR>();
    }
    if !pAuthnLevel.is_null() {
        *pAuthnLevel = RPC_C_AUTHN_LEVEL_DEFAULT;
    }
    if !pImpLevel.is_null() {
        *pImpLevel = RPC_C_IMP_LEVEL_DEFAULT;
    }
    if !pAuthInfo.is_null() {
        *pAuthInfo = core::ptr::null_mut();
    }
    if !pCapabilities.is_null() {
        *pCapabilities = EOAC_NONE;
    }
    E_NOTIMPL
}
unsafe extern "system" fn ProxyCliSec_SetBlanket(
    iface: *mut IClientSecurity,
    pProxy: *mut IUnknown,
    AuthnSvc: DWORD,
    AuthzSvc: DWORD,
    pServerPrincName: *mut OLECHAR,
    AuthnLevel: DWORD,
    ImpLevel: DWORD,
    pAuthInfo: *mut core::ffi::c_void,
    Capabilities: DWORD,
) -> HRESULT {
    // FIXME("%p, %ld, %ld, %s, %ld, %ld, %p, %#lx: stub\n", pProxy, AuthnSvc, AuthzSvc, pServerPrincName == COLE_DEFAULT_PRINCIPAL ? "<default principal>" : debugstr_w(pServerPrincName), AuthnLevel, ImpLevel, pAuthInfo, Capabilities);
    E_NOTIMPL
}

unsafe extern "system" fn ProxyCliSec_CopyProxy(
    iface: *mut IClientSecurity,
    pProxy: *mut IUnknown,
    ppCopy: *mut *mut IUnknown,
) -> HRESULT {
    *ppCopy = core::ptr::null_mut();
    E_NOTIMPL
}

unsafe extern "C" fn ifproxy_get_public_ref(This: *mut ifproxy) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if WAIT_OBJECT_0 != WaitForSingleObject((*(*This).parent).remoting_mutex, INFINITE) {
        ERR!("Wait failed for ifproxy %p\n", This);
        return E_UNEXPECTED;
    }

    if (*This).refs == 0 {
        let mut remunk: *mut IRemUnknown = core::ptr::null_mut();

        hr = proxy_manager_get_remunknown((*This).parent, &mut remunk);
        if hr == S_OK {
            let mut hrref: HRESULT = S_OK;
            let mut rif: REMINTERFACEREF = core::mem::zeroed();
            rif.ipid = (*This).stdobjref.ipid;
            rif.cPublicRefs = NORMALEXTREFS;
            rif.cPrivateRefs = 0;
            hr = IRemUnknown_RemAddRef(remunk, 1, &mut rif, &mut hrref);
            IRemUnknown_Release(remunk);
            if hr == S_OK && hrref == S_OK {
                InterlockedExchangeAdd(&mut (*This).refs as *mut ULONG as *mut LONG, NORMALEXTREFS as LONG);
            } else {
                ERR!("IRemUnknown_RemAddRef returned with %#lx, hrref = %#lx\n", hr, hrref);
            }
        }
    }
    ReleaseMutex((*(*This).parent).remoting_mutex);

    return hr;
}

unsafe extern "C" fn ifproxy_release_public_refs(This: *mut ifproxy) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut public_refs: LONG;

    if WAIT_OBJECT_0 != WaitForSingleObject((*(*This).parent).remoting_mutex, INFINITE) {
        ERR!("Wait failed for ifproxy %p\n", This);
        return E_UNEXPECTED;
    }

    public_refs = (*This).refs as LONG;
    if public_refs > 0 {
        let mut remunk: *mut IRemUnknown = core::ptr::null_mut();

        hr = proxy_manager_get_remunknown((*This).parent as *mut proxy_manager, &mut remunk);
        if hr == S_OK {
            let mut rif: REMINTERFACEREF = core::mem::zeroed();
            rif.ipid = (*This).stdobjref.ipid;
            rif.cPublicRefs = public_refs as ULONG;
            rif.cPrivateRefs = 0 as ULONG;
            hr = IRemUnknown_RemRelease(remunk, 1, &mut rif);
            IRemUnknown_Release(remunk);
            if hr == S_OK {
                InterlockedExchangeAdd(&mut (*This).refs as *mut ULONG as *mut LONG, -public_refs);
            } else if hr == RPC_E_DISCONNECTED {
                WARN!(
                    "couldn't release references because object was disconnected: oxid = %s, oid = %s\n",
                    wine_dbgstr_longlong((*(*This).parent).oxid),
                    wine_dbgstr_longlong((*(*This).parent).oid)
                );
            } else {
                ERR!("IRemUnknown_RemRelease failed with error %#lx\n", hr);
            }
        }
    }
    ReleaseMutex((*(*This).parent).remoting_mutex);

    hr
}

unsafe extern "C" fn ifproxy_disconnect(This: *mut ifproxy) {
    ifproxy_release_public_refs(This);
    if !(*This).proxy.is_null() {
        IRpcProxyBuffer_Disconnect((*This).proxy);
    }

    IRpcChannelBuffer_Release((*This).chan);
    (*This).chan = core::ptr::null_mut();
}

unsafe extern "C" fn ifproxy_destroy(This: *mut ifproxy) {
    // release public references to this object so that the stub can know
    // when to destroy itself
    ifproxy_release_public_refs(This);

    list_remove(core::ptr::addr_of_mut!((*This).entry));

    if !(*This).chan.is_null() {
        IRpcChannelBuffer_Release((*This).chan);
        (*This).chan = core::ptr::null_mut();
    }

    if !(*This).proxy.is_null() {
        IRpcProxyBuffer_Release((*This).proxy);
    }

    free(This as *mut core::ffi::c_void);
}

unsafe extern "C" fn proxy_manager_construct(
    apt: *mut apartment,
    sorflags: ULONG,
    oxid: OXID,
    oid: OID,
    oxid_info: *const OXID_INFO,
    proxy_manager: *mut *mut proxy_manager,
) -> HRESULT {
    let This: *mut proxy_manager = malloc(::core::mem::size_of::<proxy_manager>() as size_t) as *mut proxy_manager;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).remoting_mutex = CreateMutexW(::core::ptr::null_mut(), (FALSE) as BOOL, ::core::ptr::null());
    if (*This).remoting_mutex.is_null() {
        free(This as *mut ::core::ffi::c_void);
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    if !oxid_info.is_null() {
        (*This).oxid_info.dwPid = (*oxid_info).dwPid;
        (*This).oxid_info.dwTid = (*oxid_info).dwTid;
        (*This).oxid_info.ipidRemUnknown = (*oxid_info).ipidRemUnknown;
        (*This).oxid_info.dwAuthnHint = (*oxid_info).dwAuthnHint;
        (*This).oxid_info.psa = ::core::ptr::null_mut();
    } else {
        let hr: HRESULT = rpc_resolve_oxid(oxid, &raw mut (*This).oxid_info);
        if hr < 0 {
            CloseHandle((*This).remoting_mutex);
            free(This as *mut ::core::ffi::c_void);
            return hr;
        }
    }

    (*This).IMultiQI_iface.lpVtbl = &raw const ClientIdentity_Vtbl;
    (*This).IMarshal_iface.lpVtbl = &raw const ProxyMarshal_Vtbl;
    (*This).IClientSecurity_iface.lpVtbl = &raw const ProxyCliSec_Vtbl;

    list_init(&raw mut (*This).entry);
    list_init(&raw mut (*This).interfaces);

    InitializeCriticalSectionEx(&raw mut (*This).cs, 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = (concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR);

    (*This).parent = apt;

    (*This).oxid = oxid;
    (*This).oid = oid;

    (*This).refs = 1;

    (*This).sorflags = sorflags;

    (*This).remunk = ::core::ptr::null_mut();

    (*This).dest_context = (MSHCTX_INPROC as u32);
    (*This).dest_context_data = ::core::ptr::null_mut();

    EnterCriticalSection(&raw mut (*apt).cs);
    list_add_tail(&raw mut (*apt).proxies, &raw mut (*This).entry);
    LeaveCriticalSection(&raw mut (*apt).cs);

    *proxy_manager = This;
    return S_OK;
}
unsafe extern "C" fn proxy_manager_set_context(
    This: *mut proxy_manager,
    dest_context: MSHCTX,
    dest_context_data: *mut core::ffi::c_void,
) {
    let mut old_dest_context: MSHCTX;
    let mut new_dest_context: MSHCTX;

    loop {
        old_dest_context = (*This).dest_context;
        new_dest_context = old_dest_context;
        match (old_dest_context as u32) as i32 {
            MSHCTX_INPROC => {
                new_dest_context = dest_context;
            }
            MSHCTX_CROSSCTX => match (dest_context as u32) as i32 {
                MSHCTX_INPROC => {}
                _ => {
                    new_dest_context = dest_context;
                }
            },
            MSHCTX_LOCAL => match (dest_context as u32) as i32 {
                MSHCTX_INPROC | MSHCTX_CROSSCTX => {}
                _ => {
                    new_dest_context = dest_context;
                }
            },
            MSHCTX_NOSHAREDMEM => match (dest_context as u32) as i32 {
                MSHCTX_DIFFERENTMACHINE => {
                    new_dest_context = dest_context;
                }
                _ => {}
            },
            _ => {}
        }

        if old_dest_context == new_dest_context {
            break;
        }

        new_dest_context = (InterlockedCompareExchange(
            core::ptr::addr_of_mut!((*This).dest_context) as PLONG,
            (new_dest_context) as i32,
            (old_dest_context) as i32,
        )) as MSHCTX;

        if new_dest_context == old_dest_context {
            break;
        }
    }

    if !dest_context_data.is_null() {
        InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*This).dest_context_data),
            dest_context_data,
        );
    }
}

unsafe extern "C" fn proxy_manager_query_local_interface(
    This: *mut proxy_manager,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut ifproxy: *mut ifproxy = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0
        || IsEqualIID!(riid, &raw const IID_IMultiQI) != 0
    {
        *ppv = &raw mut (*This).IMultiQI_iface as *mut core::ffi::c_void;
        IMultiQI_AddRef(&raw mut (*This).IMultiQI_iface);
        return S_OK;
    }
    if IsEqualIID!(riid, &raw const IID_IMarshal) != 0 {
        *ppv = &raw mut (*This).IMarshal_iface as *mut core::ffi::c_void;
        IMarshal_AddRef(&raw mut (*This).IMarshal_iface);
        return S_OK;
    }
    if IsEqualIID!(riid, &raw const IID_IClientSecurity) != 0 {
        *ppv = &raw mut (*This).IClientSecurity_iface as *mut core::ffi::c_void;
        IClientSecurity_AddRef(&raw mut (*This).IClientSecurity_iface);
        return S_OK;
    }

    hr = proxy_manager_find_ifproxy(This, riid, &raw mut ifproxy);
    if hr == S_OK {
        *ppv = (*ifproxy).iface;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "C" fn proxy_manager_create_ifproxy(
    This: *mut proxy_manager,
    stdobjref: *const STDOBJREF,
    riid: *const IID,
    channel: *mut IRpcChannelBuffer,
    iif_out: *mut *mut ifproxy,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut psfb: *mut IPSFactoryBuffer = core::ptr::null_mut();
    let ifproxy: *mut ifproxy = malloc(core::mem::size_of::<ifproxy>() as size_t) as *mut ifproxy;
    if ifproxy.is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(&raw mut (*ifproxy).entry);

    (*ifproxy).parent = This;
    (*ifproxy).stdobjref = *stdobjref;
    (*ifproxy).iid = *riid;
    (*ifproxy).refs = 0;
    (*ifproxy).proxy = core::ptr::null_mut();

    assert!(!channel.is_null());
    (*ifproxy).chan = channel;

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        (*ifproxy).iface = &raw mut (*This).IMultiQI_iface as *mut core::ffi::c_void;
        IMultiQI_AddRef(&raw mut (*This).IMultiQI_iface);
        hr = S_OK;
    } else {
        hr = get_facbuf_for_iid(riid, &raw mut psfb);
        if hr == S_OK {
            hr = IPSFactoryBuffer_CreateProxy(
                psfb,
                &raw mut (*This).IMultiQI_iface as *mut IUnknown,
                riid,
                &raw mut (*ifproxy).proxy,
                &raw mut (*ifproxy).iface,
            );
            IPSFactoryBuffer_Release(psfb);
            if hr != S_OK {
                ERR!(
                    "Could not create proxy for interface %s, error %#lx\n",
                    debugstr_guid(riid),
                    hr
                );
            }
        } else {
            ERR!(
                "Could not get IPSFactoryBuffer for interface %s, error %#lx\n",
                debugstr_guid(riid),
                hr
            );
        }

        if hr == S_OK {
            hr = IRpcProxyBuffer_Connect((*ifproxy).proxy, (*ifproxy).chan);
        }
    }

    if hr == S_OK {
        EnterCriticalSection(&raw mut (*This).cs);
        list_add_tail(&raw mut (*This).interfaces, &raw mut (*ifproxy).entry);
        LeaveCriticalSection(&raw mut (*This).cs);

        *iif_out = ifproxy;
    } else {
        ifproxy_destroy(ifproxy);
    }

    hr
}

unsafe extern "C" fn proxy_manager_find_ifproxy(
    This: *mut proxy_manager,
    riid: REFIID,
    ifproxy_found: *mut *mut ifproxy,
) -> HRESULT {
    let mut hr: HRESULT = E_NOINTERFACE;
    let mut ifproxy: *mut ifproxy;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    ifproxy = ((*This).interfaces.next as *mut u8)
        .offset(-(core::mem::offset_of!(ifproxy, entry) as isize)) as *mut ifproxy;
    while core::ptr::addr_of_mut!((*ifproxy).entry) != core::ptr::addr_of_mut!((*This).interfaces) {
        if IsEqualIID!(riid, core::ptr::addr_of_mut!((*ifproxy).iid)) != 0 {
            *ifproxy_found = ifproxy;
            hr = S_OK;
            break;
        }
        ifproxy = ((*ifproxy).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(ifproxy, entry) as isize)) as *mut ifproxy;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    hr
}

unsafe extern "C" fn proxy_manager_disconnect(This: *mut proxy_manager) {
    let mut ifproxy: *mut ifproxy;

    EnterCriticalSection(&raw mut (*This).cs);

    /* SORFP_NOLIFTIMEMGMT proxies (for IRemUnknown) shouldn't be
     * disconnected - it won't do anything anyway, except cause
     * problems for other objects that depend on this proxy always
     * working */
    if !((*This).sorflags & SORFP_NOLIFETIMEMGMT as ULONG != 0) {
        ifproxy = ((*This).interfaces.next as *mut u8).offset(
            -(core::mem::offset_of!(ifproxy, entry) as isize),
        ) as *mut ifproxy;
        while &raw mut (*ifproxy).entry != &raw mut (*This).interfaces {
            ifproxy_disconnect(ifproxy);
            ifproxy = ((*ifproxy).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(ifproxy, entry) as isize),
            ) as *mut ifproxy;
        }
    }

    /* apartment is being destroyed so don't keep a pointer around to it */
    (*This).parent = core::ptr::null_mut();

    LeaveCriticalSection(&raw mut (*This).cs);
}

unsafe extern "C" fn proxy_manager_get_remunknown(This: *mut proxy_manager, remunk: *mut *mut IRemUnknown) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut apt: *mut apartment;
    let mut called_in_original_apt: BOOL;

    /* we don't want to try and unmarshal or use IRemUnknown if we don't want
     * lifetime management */
    if (*This).sorflags & SORFP_NOLIFETIMEMGMT != 0 {
        return S_FALSE;
    }

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        return CO_E_NOTINITIALIZED;
    }

    called_in_original_apt = ((!(*This).parent.is_null()) && ((*(*This).parent).oxid == (*apt).oxid)) as BOOL;

    EnterCriticalSection(&raw mut (*This).cs);
    /* only return the cached object if called from the original apartment.
     * in future, we might want to make the IRemUnknown proxy callable from any
     * apartment to avoid these checks */
    if !(*This).remunk.is_null() && called_in_original_apt != 0 {
        /* already created - return existing object */
        *remunk = (*This).remunk;
        IRemUnknown_AddRef(*remunk);
    } else if (*This).parent.is_null() {
        /* disconnected - we can't create IRemUnknown */
        *remunk = core::ptr::null_mut();
        hr = S_FALSE;
    } else {
        let mut stdobjref: STDOBJREF = core::mem::zeroed();
        /* Don't want IRemUnknown lifetime management as this is IRemUnknown!
         * We also don't care about whether or not the stub is still alive */
        stdobjref.flags = (SORFP_NOLIFETIMEMGMT | SORF_NOPING) as ULONG;
        stdobjref.cPublicRefs = 1 as ULONG;
        /* oxid of destination object */
        stdobjref.oxid = (*This).oxid;
        /* FIXME: what should be used for the oid? The DCOM draft doesn't say */
        stdobjref.oid = (-(1 as i64)) as OID;
        stdobjref.ipid = (*This).oxid_info.ipidRemUnknown;

        /* do the unmarshal */
        hr = unmarshal_object(
            &raw const stdobjref,
            apt,
            (*This).dest_context,
            (*This).dest_context_data,
            &raw const IID_IRemUnknown,
            &raw const (*This).oxid_info,
            remunk as *mut *mut core::ffi::c_void,
        );
        if hr == S_OK && called_in_original_apt != 0 {
            (*This).remunk = *remunk;
            IRemUnknown_AddRef((*This).remunk);
        }
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    apartment_release(apt);

    return hr;
}

unsafe extern "C" fn proxy_manager_addref_if_alive(This: *mut proxy_manager) -> LONG {
    let mut refs: LONG = ReadNoFence(&raw mut (*This).refs);
    let mut old_refs: LONG;
    let mut new_refs: LONG;

    loop {
        if refs == 0 {
            return 0;
        }

        old_refs = refs;
        new_refs = refs + 1;

        refs = InterlockedCompareExchange(&raw mut (*This).refs, new_refs, old_refs);
        if refs == old_refs {
            break;
        }
    }

    new_refs
}

unsafe extern "C" fn proxy_manager_destroy(This: *mut proxy_manager) {
    let mut cursor: *mut list = core::ptr::null_mut::<list>();

    if !(*This).parent.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).cs));

        /* remove ourself from the list of proxy objects in the apartment */
        cursor = (*(*This).parent).proxies.next;
        while cursor != core::ptr::addr_of_mut!((*(*This).parent).proxies) {
            if cursor == core::ptr::addr_of_mut!((*This).entry) {
                list_remove(core::ptr::addr_of_mut!((*This).entry));
                break;
            } else {
                cursor = (*cursor).next;
            }
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).cs));
    }

    /* destroy all of the interface proxies */
    loop {
        cursor = list_head(core::ptr::addr_of_mut!((*This).interfaces));
        if cursor.is_null() {
            break;
        }
        let ifproxy: *mut ifproxy = (cursor as *mut u8)
            .offset(-(core::mem::offset_of!(ifproxy, entry) as isize))
            as *mut ifproxy;
        ifproxy_destroy(ifproxy);
    }

    if !(*This).remunk.is_null() {
        IRemUnknown_Release((*This).remunk);
    }
    CoTaskMemFree((*This).oxid_info.psa as LPVOID);

    (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    CloseHandle((*This).remoting_mutex);

    free(This as *mut core::ffi::c_void);
}

unsafe extern "C" fn find_proxy_manager(
    apt: *mut apartment,
    oxid: OXID,
    oid: OID,
    proxy_found: *mut *mut proxy_manager,
) -> BOOL {
    let mut proxy: *mut proxy_manager = core::ptr::null_mut::<proxy_manager>();
    let mut found: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    proxy = ((*apt).proxies.next as *mut i8)
        .offset(-(core::mem::offset_of!(proxy_manager, entry) as isize))
        as *mut proxy_manager;
    while core::ptr::addr_of_mut!((*proxy).entry) != core::ptr::addr_of_mut!((*apt).proxies) {
        if oxid == (*proxy).oxid && oid == (*proxy).oid {
            if proxy_manager_addref_if_alive(proxy) != 0 {
                *proxy_found = proxy;
                found = (TRUE) as BOOL;
                break;
            }
        }
        proxy = ((*proxy).entry.next as *mut i8)
            .offset(-(core::mem::offset_of!(proxy_manager, entry) as isize))
            as *mut proxy_manager;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    return found;
}
#[no_mangle]
pub unsafe extern "C" fn apartment_disconnectproxies(apt: *mut apartment) -> HRESULT {
    let mut proxy: *mut proxy_manager = ((*apt).proxies.next as *mut u8)
        .offset(-(core::mem::offset_of!(proxy_manager, entry) as isize))
        as *mut proxy_manager;
    while &raw mut (*proxy).entry != &raw mut (*apt).proxies {
        proxy_manager_disconnect(proxy);
        proxy = ((*proxy).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(proxy_manager, entry) as isize))
            as *mut proxy_manager;
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_StdMarshal(iface: *mut IMarshal) -> *mut stdmarshal {
    return CONTAINING_RECORD!(iface, stdmarshal, IMarshal_iface);
}
unsafe extern "system" fn StdMarshalImpl_QueryInterface(iface: *mut IMarshal, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), riid) != 0 || IsEqualIID!(core::ptr::addr_of!(IID_IMarshal), riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
        IMarshal_AddRef(iface);
        return S_OK;
    }
    E_NOINTERFACE
}

unsafe extern "system" fn StdMarshalImpl_AddRef(iface: *mut IMarshal) -> ULONG {
    let marshal: *mut stdmarshal = impl_from_StdMarshal(iface);
    return InterlockedIncrement(&raw mut (*marshal).refcount as *mut LONG) as ULONG;
}

unsafe extern "system" fn StdMarshalImpl_Release(iface: *mut IMarshal) -> ULONG {
    let marshal: *mut stdmarshal = impl_from_StdMarshal(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*marshal).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        free(marshal as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn StdMarshalImpl_GetUnmarshalClass(
    iface: *mut IMarshal,
    riid: *const IID,
    pv: *mut core::ffi::c_void,
    dwDestContext: DWORD,
    pvDestContext: *mut core::ffi::c_void,
    mshlflags: DWORD,
    pCid: *mut CLSID,
) -> HRESULT {
    *pCid = CLSID_StdMarshal;
    return S_OK;
}

unsafe extern "system" fn StdMarshalImpl_GetMarshalSizeMax(iface: *mut IMarshal, riid: REFIID, pv: *mut core::ffi::c_void, dwDestContext: DWORD, pvDestContext: *mut core::ffi::c_void, mshlflags: DWORD, pSize: *mut DWORD) -> HRESULT {
    *pSize = core::mem::size_of::<OBJREF>() as DWORD;
    return S_OK;
}

unsafe extern "system" fn StdMarshalImpl_MarshalInterface(iface: *mut IMarshal, stream: *mut IStream, riid: *const IID, pv: *mut core::ffi::c_void, dest_context: DWORD, dest_context_data: *mut core::ffi::c_void, mshlflags: DWORD) -> HRESULT {
    let mut res: ULONG = 0;
    let mut hr: HRESULT;
    let mut objref: OBJREF = core::mem::zeroed();
    let mut apt: *mut apartment;

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("Apartment not initialized\n");
        return CO_E_NOTINITIALIZED;
    }

    /* make sure this apartment can be reached from other threads / processes */
    rpc_start_remoting(apt);

    fill_std_objref(&mut objref, riid, core::ptr::null_mut());
    hr = marshal_object(apt, core::ptr::addr_of_mut!((*(&mut objref as *mut OBJREF)).u_objref.u_standard.std), riid, (pv).cast(), dest_context,
            dest_context_data, mshlflags as MSHLFLAGS);
    apartment_release(apt);
    if hr != S_OK {
        ERR!("Failed to create ifstub, hr %#lx\n", hr);
        return hr;
    }

    return IStream_Write(stream, &mut objref as *mut OBJREF as *const core::ffi::c_void, core::mem::offset_of!(OBJREF, u_objref.u_standard.saResAddr.aStringArray) as ULONG, &mut res);
}

unsafe extern "C" fn unmarshal_object(stdobjref: *const STDOBJREF, apt: *mut apartment, dest_context: MSHCTX, dest_context_data: *mut core::ffi::c_void, riid: *const IID, oxid_info: *const OXID_INFO, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut proxy_manager: *mut proxy_manager = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    assert!(!apt.is_null());

    /* create a new proxy manager if one doesn't already exist for the
     * object */
    if find_proxy_manager(apt, (*stdobjref).oxid, (*stdobjref).oid, &raw mut proxy_manager) == 0 {
        hr = proxy_manager_construct(apt, (*stdobjref).flags,
                                     (*stdobjref).oxid, (*stdobjref).oid, oxid_info,
                                     &raw mut proxy_manager);
    } else {
        TRACE!("proxy manager already created, using\n");
    }

    if hr == S_OK {
        let mut ifproxy: *mut ifproxy = core::ptr::null_mut();

        proxy_manager_set_context(proxy_manager, dest_context, dest_context_data);

        hr = proxy_manager_find_ifproxy(proxy_manager, riid, &raw mut ifproxy);
        if hr == E_NOINTERFACE {
            let mut chanbuf: *mut IRpcChannelBuffer = core::ptr::null_mut();
            hr = rpc_create_clientchannel(&raw const (*stdobjref).oxid, &raw const (*stdobjref).ipid,
                    &raw mut (*proxy_manager).oxid_info, riid, (*proxy_manager).dest_context,
                    (*proxy_manager).dest_context_data, &raw mut chanbuf, apt);
            if hr == S_OK {
                hr = proxy_manager_create_ifproxy(proxy_manager, stdobjref, riid, chanbuf, &raw mut ifproxy);
            }
        } else {
            IUnknown_AddRef((*ifproxy).iface as *mut IUnknown);
        }

        if hr == S_OK {
            InterlockedExchangeAdd(&raw mut (*ifproxy).refs as *mut LONG, (*stdobjref).cPublicRefs as LONG);
            /* get at least one external reference to the object to keep it alive */
            hr = ifproxy_get_public_ref(ifproxy);
            if hr < 0 {
                ifproxy_destroy(ifproxy);
            }
        }

        if hr == S_OK {
            *object = (*ifproxy).iface;
        }
    }

    /* release our reference to the proxy manager - the client/apartment
     * will hold on to the remaining reference for us */
    if !proxy_manager.is_null() {
        IMultiQI_Release(&raw mut (*proxy_manager).IMultiQI_iface);
    }

    return hr;
}

unsafe extern "system" fn StdMarshalImpl_UnmarshalInterface(
    iface: *mut IMarshal,
    stream: *mut IStream,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let marshal: *mut stdmarshal = impl_from_StdMarshal(iface);
    let mut objref: OBJREF = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut res: ULONG = unsafe { core::mem::zeroed() };

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(objref) as *mut core::ffi::c_void,
        // C: FIELD_OFFSET(OBJREF, u_objref). The translation had invented
        // `impl_from_StdMarshal(NULL)` here.
        core::mem::offset_of!(OBJREF, u_objref) as ULONG,
        core::ptr::addr_of_mut!(res),
    );
    if hr != S_OK as HRESULT
        || (res != core::mem::offset_of!(OBJREF, u_objref) as ULONG)
    {
        ERR!("Failed to read common OBJREF header, %#lx\n", hr);
        return STG_E_READFAULT as HRESULT;
    }

    if objref.signature != OBJREF_SIGNATURE as ULONG {
        ERR!("Bad OBJREF signature %#lx\n", objref.signature);
        return RPC_E_INVALID_OBJREF as HRESULT;
    }

    if objref.flags & OBJREF_STANDARD as ULONG == 0 {
        return E_NOTIMPL as HRESULT;
    }

    std_unmarshal_interface(
        (*marshal).dest_context as MSHCTX,
        (*marshal).dest_context_data,
        stream,
        riid,
        ppv,
        TRUE as BOOL,
    )
}

unsafe extern "system" fn StdMarshalImpl_ReleaseMarshalData(
    iface: *mut IMarshal,
    stream: *mut IStream,
) -> HRESULT {
    let mut objref: OBJREF = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut res: ULONG = core::mem::zeroed();

    hr = IStream_Read(
        stream,
        &mut objref as *mut OBJREF as *mut core::ffi::c_void,
        core::mem::offset_of!(OBJREF, u_objref) as ULONG,
        &mut res,
    );
    if hr != S_OK
        || (res != core::mem::offset_of!(OBJREF, u_objref) as ULONG)
    {
        ERR!("Failed to read common OBJREF header, %#lx\n", hr);
        return STG_E_READFAULT;
    }

    if objref.signature != OBJREF_SIGNATURE {
        ERR!("Bad OBJREF signature %#lx\n", objref.signature);
        return RPC_E_INVALID_OBJREF;
    }

    if !(objref.flags & OBJREF_STANDARD != 0) {
        return E_NOTIMPL;
    }

    return std_release_marshal_data(stream);
}
unsafe extern "system" fn StdMarshalImpl_DisconnectObject(
    iface: *mut IMarshal,
    reserved: DWORD,
) -> HRESULT {
    // FIXME("(), stub!\n");
    S_OK
}
unsafe extern "C" fn StdMarshalImpl_Construct(riid: *const IID, dest_context: DWORD, dest_context_data: *mut core::ffi::c_void, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut object: *mut stdmarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = malloc(core::mem::size_of::<stdmarshal>()) as *mut stdmarshal;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IMarshal_iface.lpVtbl = core::ptr::addr_of!(StdMarshalVtbl);
    (*object).refcount = 1;
    (*object).dest_context = dest_context;
    (*object).dest_context_data = dest_context_data;

    hr = IMarshal_QueryInterface(core::ptr::addr_of_mut!((*object).IMarshal_iface), riid, ppvObject);
    IMarshal_Release(core::ptr::addr_of_mut!((*object).IMarshal_iface));

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn InternalCoStdMarshalObject(
    riid: REFIID,
    dest_context: DWORD,
    dest_context_data: *mut core::ffi::c_void,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    StdMarshalImpl_Construct(riid, dest_context, dest_context_data, ppvObject)
}

#[no_mangle]
pub unsafe extern "system" fn CoGetStandardMarshal(
    riid: *const IID,
    pUnk: *mut IUnknown,
    dwDestContext: DWORD,
    dest_context: *mut core::ffi::c_void,
    flags: DWORD,
    marshal: *mut *mut IMarshal,
) -> HRESULT {
    if pUnk.is_null() {
        return E_NOTIMPL;
    }

    return StdMarshalImpl_Construct(
        core::ptr::addr_of!(IID_IMarshal),
        dwDestContext,
        dest_context,
        marshal as *mut *mut core::ffi::c_void,
    );
}
