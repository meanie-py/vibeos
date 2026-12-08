use crate::rpcrt4::cproxy::IUnknown_AddRef_Proxy;
use crate::rpcrt4::cproxy::IUnknown_QueryInterface_Proxy;
use crate::rpcrt4::cproxy::IUnknown_Release_Proxy;
use crate::rpcrt4::ndr_clientserver::NdrServerInitializeNew;
use crate::rpcrt4::rpcrt4_main::RpcRaiseException;
use crate::rpcrt4::ndr_ole::create_stub;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]

#[no_mangle]

// File-scope preamble of cstub.c: no declarations to emit.
// Both `static const IRpcStubBufferVtbl` tables (CStdStubBuffer_Vtbl and
// CStdStubBuffer_Delegating_Vtbl) are COM vtable tables, which are generated
// from the bindgen struct by vtbl_gen.py and are skipped here.
// WINE_DEFAULT_DEBUG_CHANNEL(ole) is a debug-channel macro, and the crate's
// DPRINT/ERR/WARN macros replace it, so nothing is emitted for it.

unsafe extern "system" fn stub_filter(eptr: *mut EXCEPTION_POINTERS) -> LONG {
    if (*(*eptr).ExceptionRecord).ExceptionFlags & EXCEPTION_NONCONTINUABLE as DWORD != 0 {
        return EXCEPTION_CONTINUE_SEARCH as LONG;
    }
    // Divergence (logging only): a hardware fault in a server method is a bug, and once this
    // handler turns it into the call's HRESULT nothing else records WHERE it happened. An RPC
    // raise (RPC_S_* / RPC_X_*, below 0x80000000) is the normal error path and stays quiet.
    let rec = (*eptr).ExceptionRecord;
    if (*rec).ExceptionCode as u32 >= 0xC000_0000 {
        ERR!(
            "stub method faulted: code 0x%08lx at %p\n",
            (*rec).ExceptionCode as u32,
            (*rec).ExceptionAddress
        );
    }
    return EXCEPTION_EXECUTE_HANDLER as LONG;
}

unsafe extern "C" fn impl_from_IRpcStubBuffer(iface: *mut IRpcStubBuffer) -> *mut CStdStubBuffer {
    // CONTAINING_RECORD(&iface->lpVtbl, ..): the ADDRESS of the field. Reading it instead
    // made `This` the vtable (ole32's _IRemUnknownStubVtbl + 0x20), and the first AddRef
    // wrote into .rdata -- explorer died on it before the Startup folder ran.
    return (core::ptr::addr_of_mut!((*iface).lpVtbl) as *mut u8)
        .sub(core::mem::offset_of!(CStdStubBuffer, lpVtbl)) as *mut CStdStubBuffer;
}

unsafe extern "C" fn impl_from_delegating(iface: *mut IRpcStubBuffer) -> *mut cstdstubbuffer_delegating_t {
    return CONTAINING_RECORD!(impl_from_IRpcStubBuffer(iface), cstdstubbuffer_delegating_t, stub_buffer);
}

unsafe extern "C" fn get_stub_header(stub: *const CStdStubBuffer) -> *const CInterfaceStubHeader {
    let vtbl: *const CInterfaceStubVtbl = CONTAINING_RECORD!((*stub).lpVtbl, CInterfaceStubVtbl, Vtbl) as *const CInterfaceStubVtbl;

    return core::ptr::addr_of!((*vtbl).header);
}
#[no_mangle]
pub unsafe extern "C" fn CStdStubBuffer_Construct(
    riid: *const IID,
    pUnkServer: LPUNKNOWN,
    name: PCInterfaceName,
    vtbl: *mut CInterfaceStubVtbl,
    pPSFactory: LPPSFACTORYBUFFER,
    ppStub: *mut LPRPCSTUBBUFFER,
) -> HRESULT {
    let mut This: *mut CStdStubBuffer = core::ptr::null_mut();
    let mut pvServer: *mut IUnknown = core::ptr::null_mut();
    let mut r: HRESULT = 0;

    if IsEqualGUID!((*vtbl).header.piid, riid) == false {
        ERR!("IID mismatch during stub creation\n");
        return RPC_E_UNEXPECTED;
    }

    r = IUnknown_QueryInterface(
        pUnkServer,
        riid,
        &raw mut pvServer as *mut *mut core::ffi::c_void,
    );
    if r < 0 {
        return r;
    }

    This = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<CStdStubBuffer>() as size_t) as _,
    ) as *mut CStdStubBuffer;
    if This.is_null() {
        IUnknown_Release(pvServer);
        return E_OUTOFMEMORY;
    }

    (*This).lpVtbl = &raw mut (*vtbl).Vtbl;
    (*This).RefCount = 1;
    (*This).pvServerObject = pvServer;
    (*This).pPSFactory = pPSFactory;
    *ppStub = This as LPRPCSTUBBUFFER;

    IPSFactoryBuffer_AddRef(pPSFactory as *mut IPSFactoryBuffer);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn fill_delegated_proxy_table(mut vtbl: *mut IUnknownVtbl, mut num: DWORD) -> BOOL {
    let mut entry: *mut *const ::core::ffi::c_void =
        vtbl.offset(1 as isize) as *mut *const ::core::ffi::c_void;
    let mut i: DWORD = 0;
    if num > NB_THUNK_ENTRIES as DWORD {
        WINE_FIXME!("%lu methods not supported\n", num);
        return (FALSE) as BOOL;
    }
    (*vtbl).QueryInterface = Some(IUnknown_QueryInterface_Proxy);
    (*vtbl).AddRef = Some(IUnknown_AddRef_Proxy);
    (*vtbl).Release = Some(IUnknown_Release_Proxy);
    i = 0 as DWORD;
    while i < num.wrapping_sub(3 as DWORD) {
        if (*entry.offset(i as isize)).is_null() {
            let ref mut fresh27 = *entry.offset(i as isize);
            *fresh27 = delegating_vtbl.methods[i as usize];
        }
        i = i.wrapping_add(1);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn get_delegating_vtbl(num: DWORD) -> *const IUnknownVtbl {
    if num > NB_THUNK_ENTRIES as DWORD {
        FIXME!("%lu methods not supported\n", num);
        return core::ptr::null::<IUnknownVtbl>();
    }
    return core::ptr::addr_of!(delegating_vtbl.vtbl);
}
#[no_mangle]
pub unsafe extern "C" fn CStdStubBuffer_Delegating_Construct(
    riid: REFIID,
    pUnkServer: LPUNKNOWN,
    name: PCInterfaceName,
    vtbl: *mut CInterfaceStubVtbl,
    delegating_iid: REFIID,
    pPSFactory: LPPSFACTORYBUFFER,
    ppStub: *mut LPRPCSTUBBUFFER,
) -> HRESULT {
    let mut This: *mut cstdstubbuffer_delegating_t = core::ptr::null_mut();
    let mut pvServer: *mut IUnknown = core::ptr::null_mut();
    let mut r: HRESULT;

    if !IsEqualGUID!((*vtbl).header.piid, riid) {
        ERR!("IID mismatch during stub creation\n");
        return RPC_E_UNEXPECTED;
    }

    r = IUnknown_QueryInterface(
        pUnkServer,
        riid,
        core::ptr::addr_of_mut!(pvServer) as *mut *mut core::ffi::c_void,
    );
    if r < 0 {
        return r;
    }

    This = calloc(
        1,
        (core::mem::size_of::<cstdstubbuffer_delegating_t>()) as _,
    ) as *mut cstdstubbuffer_delegating_t;
    if This.is_null() {
        IUnknown_Release(pvServer);
        return E_OUTOFMEMORY;
    }

    (*This).base_obj.lpVtbl =
        get_delegating_vtbl((*vtbl).header.DispatchTableCount as DWORD);
    r = create_stub(
        delegating_iid,
        core::ptr::addr_of_mut!((*This).base_obj),
        core::ptr::addr_of_mut!((*This).base_stub),
    );
    if r < 0 {
        free(This as *mut core::ffi::c_void);
        IUnknown_Release(pvServer);
        return r;
    }

    (*This).stub_buffer.lpVtbl = core::ptr::addr_of_mut!((*vtbl).Vtbl);
    (*This).stub_buffer.RefCount = 1 as LONG;
    (*This).stub_buffer.pvServerObject = pvServer;
    (*This).stub_buffer.pPSFactory = pPSFactory;
    *ppStub = core::ptr::addr_of_mut!((*This).stub_buffer) as LPRPCSTUBBUFFER;

    IPSFactoryBuffer_AddRef(pPSFactory);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_QueryInterface(iface: LPRPCSTUBBUFFER, riid: REFIID, obj: *mut LPVOID) -> HRESULT {
    let mut This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface as *mut IRpcStubBuffer);

    if ((IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), riid)) != 0)
        || ((IsEqualIID!(core::ptr::addr_of!(IID_IRpcStubBuffer), riid)) != 0)
    {
        IRpcStubBuffer_AddRef(iface as *mut IRpcStubBuffer);
        *obj = iface as LPVOID;
        return S_OK;
    }
    *obj = core::ptr::null_mut() as LPVOID;
    return E_NOINTERFACE;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_AddRef(iface: LPRPCSTUBBUFFER) -> ULONG {
    let mut This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface as *mut IRpcStubBuffer);
    WINE_TRACE!("(%p)->AddRef()\n", This);
    return InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).RefCount) as *mut ::core::ffi::c_long,
    ) as ULONG;
}

#[no_mangle]
pub unsafe extern "system" fn NdrCStdStubBuffer_Release(
    iface: LPRPCSTUBBUFFER,
    pPSF: LPPSFACTORYBUFFER,
) -> ULONG {
    let This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface);
    let mut refs: ULONG;

    refs = InterlockedDecrement(core::ptr::addr_of_mut!((*This).RefCount) as *mut core::ffi::c_long) as ULONG;
    if refs == 0 {
        IRpcStubBuffer_Disconnect(iface);

        IPSFactoryBuffer_Release(pPSF);
        free((This).cast());
    }
    return refs;
}

#[no_mangle]
pub unsafe extern "system" fn NdrCStdStubBuffer2_Release(
    iface: LPRPCSTUBBUFFER,
    pPSF: LPPSFACTORYBUFFER,
) -> ULONG {
    let mut This: *mut cstdstubbuffer_delegating_t = impl_from_delegating(iface as *mut IRpcStubBuffer);
    let mut refs: ULONG;

    refs = InterlockedDecrement(core::ptr::addr_of_mut!((*This).stub_buffer.RefCount) as *mut core::ffi::c_long) as ULONG;
    if refs == 0 {
        /* Just like NdrCStdStubBuffer_Release, we shouldn't call
           Disconnect here */
        IRpcStubBuffer_Disconnect(core::ptr::addr_of_mut!((*This).stub_buffer) as *mut IRpcStubBuffer);

        IRpcStubBuffer_Release((*This).base_stub);
        IPSFactoryBuffer_Release(pPSF);
        free(This as *mut core::ffi::c_void);
    }

    return refs;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_Connect(
    iface: LPRPCSTUBBUFFER,
    lpUnkServer: LPUNKNOWN,
) -> HRESULT {
    let mut This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface as *mut IRpcStubBuffer);
    let mut r: HRESULT = 0;
    let mut new: *mut IUnknown = core::ptr::null_mut();

    TRACE!("(%p)->Connect(%p)\n", This, lpUnkServer);

    r = IUnknown_QueryInterface(
        lpUnkServer,
        (*get_stub_header(This)).piid,
        core::ptr::addr_of_mut!(new) as *mut *mut core::ffi::c_void,
    );
    new = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*This).pvServerObject) as *mut *mut core::ffi::c_void as *mut PVOID,
        new as PVOID,
    ) as *mut IUnknown;
    if !new.is_null() {
        IUnknown_Release(new);
    }
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_Disconnect(iface: LPRPCSTUBBUFFER) {
    let This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface);
    let mut old: *mut IUnknown;

    old = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*This).pvServerObject) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
    ) as *mut IUnknown;

    if !old.is_null() {
        IUnknown_Release(old);
    }
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_Invoke(
    iface: LPRPCSTUBBUFFER,
    pMsg: PRPCOLEMESSAGE,
    pChannel: LPRPCCHANNELBUFFER,
) -> HRESULT {
    let This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface);
    let header: *const CInterfaceStubHeader = get_stub_header(This);
    let mut dwPhase: DWORD = STUB_UNMARSHAL;
    let mut hr: HRESULT = S_OK;

    TRACE!("(%p)->Invoke(%p,%p)\n", This, pMsg, pChannel);
    // __TRY { dispatch } __EXCEPT(stub_filter): a server method that raises (an NDR
    // unmarshal fault, RpcRaiseException) becomes the HRESULT returned to the channel,
    // instead of unwinding out of the stub and killing the server's apartment thread.
    let caught = ntdll_sys::seh::try_except(
        &mut dwPhase,
        |phase| {
            if !(*header).pDispatchTable.is_null() {
                (*(*header).pDispatchTable.offset((*pMsg).iMethod as isize)).unwrap_unchecked()(
                    iface as *mut IRpcStubBuffer,
                    pChannel as *mut IRpcChannelBuffer,
                    pMsg as PRPC_MESSAGE,
                    phase,
                );
            } else {
                /* pure interpreted */
                NdrStubCall2(
                    iface as *mut IRpcStubBuffer,
                    pChannel as *mut IRpcChannelBuffer,
                    pMsg as PRPC_MESSAGE,
                    phase,
                );
            }
        },
        |_, pointers| stub_filter(pointers as *mut EXCEPTION_POINTERS) as i32,
    );
    if let Err(code) = caught {
        let dwExceptionCode: DWORD = code as DWORD;
        WARN!(
            "a stub call failed with exception 0x%08lx (%ld)\n",
            dwExceptionCode,
            dwExceptionCode
        );
        if (dwExceptionCode as HRESULT) < 0 { // FAILED()
            hr = dwExceptionCode as HRESULT;
        } else {
            hr = HRESULT_FROM_WIN32!(dwExceptionCode);
        }
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_IsIIDSupported(
    iface: LPRPCSTUBBUFFER,
    riid: REFIID,
) -> LPRPCSTUBBUFFER {
    let stub: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface);

    if IsEqualGUID!((*get_stub_header(stub)).piid, riid) != false {
        return iface;
    }
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_CountRefs(iface: LPRPCSTUBBUFFER) -> ULONG {
    let This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface as *mut IRpcStubBuffer);
    return ((*This).RefCount) as ULONG;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_DebugServerQueryInterface(
    iface: LPRPCSTUBBUFFER,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface);
    TRACE!("(%p)->DebugServerQueryInterface(%p)\n", This, ppv);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CStdStubBuffer_DebugServerRelease(iface: LPRPCSTUBBUFFER, pv: LPVOID) {
    let mut This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface as *mut IRpcStubBuffer);
    WINE_TRACE!("(%p)->DebugServerRelease(%p)\n", This, pv);
}

unsafe extern "system" fn CStdStubBuffer_Delegating_Connect(
    iface: LPRPCSTUBBUFFER,
    lpUnkServer: LPUNKNOWN,
) -> HRESULT {
    let This: *mut cstdstubbuffer_delegating_t =
        impl_from_delegating(iface as *mut IRpcStubBuffer);
    let mut r: HRESULT = 0;
    TRACE!("(%p)->Connect(%p)\n", This, lpUnkServer);
    r = CStdStubBuffer_Connect(iface, lpUnkServer);
    if r >= 0 {
        r = IRpcStubBuffer_Connect(
            (*This).base_stub,
            core::ptr::addr_of_mut!((*This).base_obj) as *mut IUnknown,
        );
    }
    return r;
}
unsafe extern "system" fn CStdStubBuffer_Delegating_Disconnect(mut iface: LPRPCSTUBBUFFER) {
    let mut This: *mut cstdstubbuffer_delegating_t =
        impl_from_delegating(iface as *mut IRpcStubBuffer);
    WINE_TRACE!("(%p)->Disconnect()\n", This);
    IRpcStubBuffer_Disconnect((*This).base_stub);
    CStdStubBuffer_Disconnect(iface);
}

unsafe extern "system" fn CStdStubBuffer_Delegating_CountRefs(iface: LPRPCSTUBBUFFER) -> ULONG {
    let This: *mut cstdstubbuffer_delegating_t = impl_from_delegating(iface as *mut IRpcStubBuffer);
    let mut ret: ULONG;

    ret = CStdStubBuffer_CountRefs(iface);
    ret = ret.wrapping_add(IRpcStubBuffer_CountRefs((*This).base_stub));

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn CStdStubBuffer_GetServerInfo(mut iface: *mut IRpcStubBuffer) -> *const MIDL_SERVER_INFO {
    let mut stub: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface);

    return (*get_stub_header(stub)).pServerInfo;
}

#[no_mangle]
pub unsafe extern "system" fn NdrStubForwardingFunction(
    iface: *mut IRpcStubBuffer,
    pChannel: *mut IRpcChannelBuffer,
    pMsg: PRPC_MESSAGE,
    pdwStubPhase: *mut DWORD,
) {
    /* Note pMsg is passed intact since RPCOLEMESSAGE is basically a RPC_MESSAGE. */

    let mut This: *mut cstdstubbuffer_delegating_t = impl_from_delegating(iface);
    let mut r: HRESULT = IRpcStubBuffer_Invoke((*This).base_stub, pMsg as *mut RPCOLEMESSAGE, pChannel);
    if r < 0 {
        RpcRaiseException(r as RPC_STATUS);
    }
    return;
}

unsafe extern "system" fn placeholder() {}

#[no_mangle]
pub unsafe extern "system" fn NdrStubInitialize(
    pRpcMsg: PRPC_MESSAGE,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pStubDescriptor: PMIDL_STUB_DESC,
    pRpcChannelBuffer: LPRPCCHANNELBUFFER,
) {
    NdrServerInitializeNew(pRpcMsg, pStubMsg, pStubDescriptor);
    (*pStubMsg).pRpcChannelBuffer = pRpcChannelBuffer;
    IRpcChannelBuffer_GetDestCtx(
        (*pStubMsg).pRpcChannelBuffer,
        core::ptr::addr_of_mut!((*pStubMsg).dwDestContext),
        core::ptr::addr_of_mut!((*pStubMsg).pvDestContext),
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrStubGetBuffer(
    mut iface: LPRPCSTUBBUFFER,
    mut pRpcChannelBuffer: LPRPCCHANNELBUFFER,
    mut pStubMsg: PMIDL_STUB_MESSAGE,
) {
    let mut This: *mut CStdStubBuffer = impl_from_IRpcStubBuffer(iface as *mut IRpcStubBuffer);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p, %p, %p)\n", This, pRpcChannelBuffer, pStubMsg);
    (*(*pStubMsg).RpcMsg).BufferLength = (*pStubMsg).BufferLength as ::core::ffi::c_uint;
    hr = IRpcChannelBuffer_GetBuffer(
        pRpcChannelBuffer as *mut IRpcChannelBuffer,
        (*pStubMsg).RpcMsg as *mut RPCOLEMESSAGE,
        (*get_stub_header(This)).piid,
    );
    if hr < 0 {
        RpcRaiseException(hr as RPC_STATUS);
        return;
    }
    (*pStubMsg).Buffer = (*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar;
}

// COM vtable tables — generated from cstub.c by vtbl_gen.py
/// cstub.c:348 `static const IRpcStubBufferVtbl CStdStubBuffer_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
#[no_mangle]
pub static CStdStubBuffer_Vtbl: IRpcStubBufferVtbl = IRpcStubBufferVtbl {
    QueryInterface: Some(CStdStubBuffer_QueryInterface),
    AddRef: Some(CStdStubBuffer_AddRef),
    Release: None,
    Connect: Some(CStdStubBuffer_Connect),
    Disconnect: Some(CStdStubBuffer_Disconnect),
    Invoke: Some(CStdStubBuffer_Invoke),
    IsIIDSupported: Some(CStdStubBuffer_IsIIDSupported),
    CountRefs: Some(CStdStubBuffer_CountRefs),
    DebugServerQueryInterface: Some(CStdStubBuffer_DebugServerQueryInterface),
    DebugServerRelease: Some(CStdStubBuffer_DebugServerRelease),
};

/// cstub.c:397 `static const IRpcStubBufferVtbl CStdStubBuffer_Delegating_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
#[no_mangle]
pub static CStdStubBuffer_Delegating_Vtbl: IRpcStubBufferVtbl = IRpcStubBufferVtbl {
    QueryInterface: Some(CStdStubBuffer_QueryInterface),
    AddRef: Some(CStdStubBuffer_AddRef),
    Release: None,
    Connect: Some(CStdStubBuffer_Delegating_Connect),
    Disconnect: Some(CStdStubBuffer_Delegating_Disconnect),
    Invoke: Some(CStdStubBuffer_Invoke),
    IsIIDSupported: Some(CStdStubBuffer_IsIIDSupported),
    CountRefs: Some(CStdStubBuffer_Delegating_CountRefs),
    DebugServerQueryInterface: Some(CStdStubBuffer_DebugServerQueryInterface),
    DebugServerRelease: Some(CStdStubBuffer_DebugServerRelease),
};
