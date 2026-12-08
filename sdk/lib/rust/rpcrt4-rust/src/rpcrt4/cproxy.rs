use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// #define COBJMACROS: valueless object-like macro, no Rust constant emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(ole): debug-channel declaration, no Rust equivalent emitted.
// extern void ObjectStublessClient3(void); and ObjectStublessClient4(void);: extern declarations, belong in the caller's extern block.
// static const IRpcProxyBufferVtbl StdProxy_Vtbl: COM vtable table, skipped per vtbl_gen.py.

unsafe extern "C" fn impl_from_IRpcProxyBuffer(
    mut iface: *mut IRpcProxyBuffer,
) -> *mut StdProxyImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(StdProxyImpl, IRpcProxyBuffer_iface),
    ) as *mut StdProxyImpl;
}

unsafe extern "C" fn impl_from_proxy_obj(mut iface: *mut ::core::ffi::c_void) -> *mut StdProxyImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(StdProxyImpl, PVtbl)) as *mut StdProxyImpl;
}
#[no_mangle]
pub unsafe extern "C" fn fill_stubless_table(vtbl: *mut IUnknownVtbl, num: DWORD) -> BOOL {
    let entry_size: size_t = (ObjectStublessClient4 as unsafe extern "C" fn() as usize)
        .wrapping_sub(ObjectStublessClient3 as unsafe extern "C" fn() as usize) as size_t;
    let mut entry: *mut *const ::core::ffi::c_void =
        vtbl.offset(1 as isize) as *mut *const ::core::ffi::c_void;
    let mut i: DWORD;

    if num >= NB_THUNK_ENTRIES as DWORD {
        WINE_FIXME!("%lu methods not supported\n", num);
        return FALSE as BOOL;
    }
    i = 0 as DWORD;
    while i < num.wrapping_sub(3 as DWORD) {
        if *entry
            == -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void
                as *const ::core::ffi::c_void
        {
            *entry = (ObjectStublessClient3 as unsafe extern "C" fn() as usize)
                .wrapping_add((i as size_t).wrapping_mul(entry_size) as usize)
                as *const ::core::ffi::c_void;
        }
        i = i.wrapping_add(1);
        entry = entry.offset(1);
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn StdProxy_Construct(riid: *const IID, mut pUnkOuter: LPUNKNOWN, ProxyInfo: *const ProxyFileInfo, Index: ::core::ffi::c_int, pPSFactory: LPPSFACTORYBUFFER, ppProxy: *mut LPRPCPROXYBUFFER, ppvObj: *mut LPVOID) -> HRESULT {
    let mut This: *mut StdProxyImpl = core::ptr::null_mut();
    let mut name: PCInterfaceName = *(*ProxyInfo).pNamesArray.offset(Index as isize);
    let mut vtbl: *mut CInterfaceProxyVtbl =
        *(*ProxyInfo).pProxyVtblList.offset(Index as isize) as *mut CInterfaceProxyVtbl;

    /* TableVersion = 2 means it is the stubless version of CInterfaceProxyVtbl */
    if ((*ProxyInfo).TableVersion as c_int) > 1 {
        let count: ULONG = (**(*ProxyInfo).pStubVtblList.offset(Index as isize))
            .header
            .DispatchTableCount;
        vtbl = (vtbl as *mut *const c_void).offset(1 as isize)
            as *mut CInterfaceProxyVtbl;
        fill_stubless_table(
            addr_of_mut!((*vtbl).Vtbl) as *mut *mut c_void as *mut IUnknownVtbl,
            count as DWORD,
        );
    }

    if !IsEqualGUID!((*vtbl).header.piid, riid) {
        ERR!("IID mismatch during proxy creation\n");
        return RPC_E_UNEXPECTED;
    }

    This = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<StdProxyImpl>() as size_t) as _,
    ) as *mut StdProxyImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    if pUnkOuter.is_null() {
        pUnkOuter = addr_of_mut!((*This).IRpcProxyBuffer_iface) as *mut IUnknown as LPUNKNOWN;
    }
    (*This).IRpcProxyBuffer_iface.lpVtbl = addr_of!(StdProxy_Vtbl);
    (*This).PVtbl = addr_of_mut!((*vtbl).Vtbl) as *mut *mut c_void;
    (*This).RefCount = 1 as LONG;
    (*This).piid = (*vtbl).header.piid;
    (*This).base_object = core::ptr::null_mut::<IUnknown>();
    (*This).base_proxy = core::ptr::null_mut::<IRpcProxyBuffer>();
    (*This).pUnkOuter = pUnkOuter as *mut IUnknown;
    (*This).name = name;
    (*This).pPSFactory = pPSFactory as *mut IPSFactoryBuffer;
    (*This).pChannel = core::ptr::null_mut::<IRpcChannelBuffer>();

    if !(*ProxyInfo).pDelegatedIIDs.is_null()
        && !(*(*ProxyInfo).pDelegatedIIDs.offset(Index as isize)).is_null()
    {
        let mut r: HRESULT = create_proxy(
            *(*ProxyInfo).pDelegatedIIDs.offset(Index as isize),
            core::ptr::null_mut::<IUnknown>(),
            addr_of_mut!((*This).base_proxy),
            addr_of_mut!((*This).base_object) as *mut *mut c_void,
        );
        if r < 0 {
            free(This as *mut c_void);
            return r;
        }
    }

    *ppProxy = addr_of_mut!((*This).IRpcProxyBuffer_iface) as LPRPCPROXYBUFFER;
    *ppvObj = addr_of_mut!((*This).PVtbl) as LPVOID;
    IUnknown_AddRef(*ppvObj as *mut IUnknown);
    IPSFactoryBuffer_AddRef(pPSFactory as *mut IPSFactoryBuffer);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn StdProxy_QueryInterface(iface: *mut IRpcProxyBuffer, riid: *const IID, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut StdProxyImpl = impl_from_IRpcProxyBuffer(iface);
    WINE_TRACE!("(%p)->QueryInterface(%s,%p)\n", This, debugstr_guid(riid as *const _GUID), obj);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false
        || IsEqualGUID!((*This).piid, riid) != false
    {
        *obj = &raw mut (*This).PVtbl as *mut ::core::ffi::c_void;
        InterlockedIncrement(&raw mut (*This).RefCount as *mut ::core::ffi::c_long);
        return S_OK;
    }

    if IsEqualGUID!(&raw const IID_IRpcProxyBuffer, riid) != false {
        *obj = &raw mut (*This).IRpcProxyBuffer_iface as *mut ::core::ffi::c_void;
        InterlockedIncrement(&raw mut (*This).RefCount as *mut ::core::ffi::c_long);
        return S_OK;
    }

    return E_NOINTERFACE;
}

#[no_mangle]
pub unsafe extern "system" fn StdProxy_AddRef(iface: *mut IRpcProxyBuffer) -> ULONG {
    let mut This: *mut StdProxyImpl = impl_from_IRpcProxyBuffer(iface);

    TRACE!("(%p)->AddRef()\n", This);

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).RefCount) as *mut i32) as ULONG;
}

unsafe extern "system" fn StdProxy_Release(iface: LPRPCPROXYBUFFER) -> ULONG {
    let mut refs: ULONG;
    let mut This: *mut StdProxyImpl = impl_from_IRpcProxyBuffer(iface as *mut IRpcProxyBuffer);

    refs = InterlockedDecrement(&raw mut (*This).RefCount as *mut core::ffi::c_long) as ULONG;
    if refs == 0 {
        if !(*This).pChannel.is_null() {
            IRpcProxyBuffer_Disconnect(&raw mut (*This).IRpcProxyBuffer_iface);
        }

        if !(*This).base_object.is_null() {
            IUnknown_Release((*This).base_object);
        }
        if !(*This).base_proxy.is_null() {
            IRpcProxyBuffer_Release((*This).base_proxy);
        }

        IPSFactoryBuffer_Release((*This).pPSFactory);
        free(This as *mut core::ffi::c_void);
    }

    return refs;
}

#[no_mangle]
pub unsafe extern "system" fn StdProxy_Connect(iface: *mut IRpcProxyBuffer, pChannel: *mut IRpcChannelBuffer) -> HRESULT {
    let mut This: *mut StdProxyImpl = impl_from_IRpcProxyBuffer(iface);
    TRACE!("(%p)->Connect(%p)\n", This, pChannel);

    (*This).pChannel = pChannel;
    IRpcChannelBuffer_AddRef(pChannel);
    if !(*This).base_proxy.is_null() {
        IRpcProxyBuffer_Connect((*This).base_proxy, pChannel);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn StdProxy_Disconnect(iface: *mut IRpcProxyBuffer) {
    let mut This: *mut StdProxyImpl = impl_from_IRpcProxyBuffer(iface);
    WINE_TRACE!("(%p)->Disconnect()\n", This);
    if !(*This).base_proxy.is_null() {
        IRpcProxyBuffer_Disconnect((*This).base_proxy);
    }
    IRpcChannelBuffer_Release((*This).pChannel);
    (*This).pChannel = core::ptr::null_mut::<IRpcChannelBuffer>();
}

// `LPRPCCHANNELBUFFER *ppChannel`: ONE level. The port declared two and stored through
// `**ppChannel` -- i.e. through the still-NULL pStubMsg->pRpcChannelBuffer -- so every object
// proxy call faulted in NdrProxyInitialize and returned 0xc0000005 (cstub winetest, :1399).
unsafe extern "C" fn StdProxy_GetChannel(iface: LPVOID, ppChannel: *mut LPRPCCHANNELBUFFER) {
    let This: *mut StdProxyImpl = impl_from_proxy_obj(iface);

    if !(*This).pChannel.is_null() {
        IRpcChannelBuffer_AddRef((*This).pChannel);
    }

    *ppChannel = (*This).pChannel;
}

unsafe extern "C" fn StdProxy_GetIID(iface: LPVOID, ppiid: *mut *const IID) {
    let mut This: *mut StdProxyImpl = impl_from_proxy_obj(iface);
    *ppiid = (*This).piid;
}

#[no_mangle]
pub unsafe extern "system" fn IUnknown_QueryInterface_Proxy(
    iface: LPUNKNOWN,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut StdProxyImpl = impl_from_proxy_obj(iface as *mut core::ffi::c_void);
    return IUnknown_QueryInterface((*This).pUnkOuter, riid, ppvObj);
}

#[no_mangle]
pub unsafe extern "system" fn IUnknown_AddRef_Proxy(iface: LPUNKNOWN) -> ULONG {
    let mut This: *mut StdProxyImpl = impl_from_proxy_obj(iface as *mut ::core::ffi::c_void);
    WINE_TRACE!("(%p)->AddRef() %s\n", This, (*This).name);
    return IUnknown_AddRef((*This).pUnkOuter);
}

#[no_mangle]
pub unsafe extern "system" fn IUnknown_Release_Proxy(iface: LPUNKNOWN) -> ULONG {
    let mut This: *mut StdProxyImpl = impl_from_proxy_obj(iface as *mut core::ffi::c_void);
    return IUnknown_Release((*This).pUnkOuter);
}

#[no_mangle]
pub unsafe extern "system" fn NdrProxyInitialize(
    This: *mut core::ffi::c_void,
    pRpcMsg: PRPC_MESSAGE,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pStubDescriptor: PMIDL_STUB_DESC,
    ProcNum: core::ffi::c_uint,
) {
    TRACE!(
        "(%p,%p,%p,%p,%d)\n",
        This,
        pRpcMsg,
        pStubMsg,
        pStubDescriptor,
        ProcNum
    );
    NdrClientInitializeNew(pRpcMsg, pStubMsg, pStubDescriptor, ProcNum);
    StdProxy_GetChannel(
        This as LPVOID,
        core::ptr::addr_of_mut!((*pStubMsg).pRpcChannelBuffer) as *mut LPRPCCHANNELBUFFER,
    );
    if (*pStubMsg).pRpcChannelBuffer.is_null() {
        RpcRaiseException(CO_E_OBJNOTCONNECTED);
    }
    IRpcChannelBuffer_GetDestCtx(
        (*pStubMsg).pRpcChannelBuffer as *mut IRpcChannelBuffer,
        core::ptr::addr_of_mut!((*pStubMsg).dwDestContext),
        core::ptr::addr_of_mut!((*pStubMsg).pvDestContext),
    );
    TRACE!(
        "channel=%p\n",
        (*pStubMsg).pRpcChannelBuffer
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrProxyGetBuffer(
    This: *mut ::core::ffi::c_void,
    pStubMsg: PMIDL_STUB_MESSAGE,
) {
    let mut hr: HRESULT = 0;
    let mut riid: *const IID = ::core::ptr::null::<IID>();
    WINE_TRACE!("(%p,%p)\n", This, pStubMsg);
    (*(*pStubMsg).RpcMsg).BufferLength = (*pStubMsg).BufferLength as ::core::ffi::c_uint;
    (*pStubMsg).dwStubPhase = PROXY_GETBUFFER as DWORD;
    StdProxy_GetIID(This as LPVOID, ::core::ptr::addr_of_mut!(riid));
    hr = IRpcChannelBuffer_GetBuffer(
        (*pStubMsg).pRpcChannelBuffer as *mut IRpcChannelBuffer,
        (*pStubMsg).RpcMsg as *mut RPCOLEMESSAGE,
        riid,
    );
    if hr < 0 as HRESULT {
        RpcRaiseException(hr as RPC_STATUS);
        return;
    }
    (*pStubMsg).set_fBufferValid(TRUE as ::core::ffi::c_uint);
    (*pStubMsg).BufferStart = (*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar;
    (*pStubMsg).BufferEnd = (*pStubMsg)
        .BufferStart
        .offset((*pStubMsg).BufferLength as isize);
    (*pStubMsg).Buffer = (*pStubMsg).BufferStart;
    (*pStubMsg).dwStubPhase = PROXY_MARSHAL as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn NdrProxySendReceive(
    This: *mut core::ffi::c_void,
    pStubMsg: PMIDL_STUB_MESSAGE,
) {
    let mut Status: ULONG = 0;
    let mut hr: HRESULT = 0;

    if (*pStubMsg).pRpcChannelBuffer.is_null() {
        WARN!("Trying to use disconnected proxy %p\n", This);
        RpcRaiseException(RPC_E_DISCONNECTED);
    }

    (*pStubMsg).dwStubPhase = PROXY_SENDRECEIVE;
    /* avoid sending uninitialised parts of the buffer on the wire */
    (*(*pStubMsg).RpcMsg).BufferLength = (*pStubMsg)
        .Buffer
        .offset_from((*(*pStubMsg).RpcMsg).Buffer as *mut u8) as _;
    hr = IRpcChannelBuffer_SendReceive(
        (*pStubMsg).pRpcChannelBuffer as *mut IRpcChannelBuffer,
        (*pStubMsg).RpcMsg as *mut RPCOLEMESSAGE,
        core::ptr::addr_of_mut!(Status),
    );
    (*pStubMsg).dwStubPhase = PROXY_UNMARSHAL;
    (*pStubMsg).BufferLength = (*(*pStubMsg).RpcMsg).BufferLength as ULONG;
    (*pStubMsg).BufferStart = (*(*pStubMsg).RpcMsg).Buffer as *mut u8;
    (*pStubMsg).BufferEnd = (*pStubMsg)
        .BufferStart
        .offset((*pStubMsg).BufferLength as isize);
    (*pStubMsg).Buffer = (*pStubMsg).BufferStart;

    /* raise exception if call failed */
    if hr == (RPC_S_CALL_FAILED as HRESULT) {
        RpcRaiseException((*((*pStubMsg).Buffer as *mut DWORD)) as RPC_STATUS);
    } else if hr < 0 {
        RpcRaiseException(hr);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrProxyFreeBuffer(This: *mut core::ffi::c_void, pStubMsg: PMIDL_STUB_MESSAGE) {
    if (*pStubMsg).fBufferValid() != 0 {
        IRpcChannelBuffer_FreeBuffer(
            (*pStubMsg).pRpcChannelBuffer,
            (*pStubMsg).RpcMsg as *mut RPCOLEMESSAGE,
        );
        (*pStubMsg).set_fBufferValid((FALSE) as _);
    }
    IRpcChannelBuffer_Release((*pStubMsg).pRpcChannelBuffer);
    (*pStubMsg).pRpcChannelBuffer = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrProxyErrorHandler(dwExceptionCode: DWORD) -> HRESULT {
    WARN!("(0x%08lx): a proxy call failed\n", dwExceptionCode);

    if (dwExceptionCode as HRESULT) < 0 { // FAILED(): the DWORD is tested as a signed HRESULT
        return dwExceptionCode as HRESULT;
    } else {
        return HRESULT_FROM_WIN32!(dwExceptionCode);
    }
}

// COM vtable tables — generated from cproxy.c by vtbl_gen.py
/// cproxy.c:210 `static const IRpcProxyBufferVtbl StdProxy_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static StdProxy_Vtbl: IRpcProxyBufferVtbl = IRpcProxyBufferVtbl {
    QueryInterface: Some(StdProxy_QueryInterface),
    AddRef: Some(StdProxy_AddRef),
    Release: Some(StdProxy_Release),
    Connect: Some(StdProxy_Connect),
    Disconnect: Some(StdProxy_Disconnect),
};
