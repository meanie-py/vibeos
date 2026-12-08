use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn NdrClientInitializeNew(
    pRpcMessage: PRPC_MESSAGE,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pStubDesc: PMIDL_STUB_DESC,
    ProcNum: ::core::ffi::c_uint,
) {
    TRACE!(
        "(pRpcMessage == ^%p, pStubMsg == ^%p, pStubDesc == ^%p, ProcNum == %d)\n",
        pRpcMessage,
        pStubMsg,
        pStubDesc,
        ProcNum
    );

    (*pRpcMessage).Handle = core::ptr::null_mut();
    (*pRpcMessage).ProcNum = ProcNum | RPC_FLAGS_VALID_BIT;
    (*pRpcMessage).RpcInterfaceInformation = (*pStubDesc).RpcInterfaceInformation;
    (*pRpcMessage).RpcFlags = 0;
    (*pRpcMessage).ReservedForRuntime = core::ptr::null_mut();
    (*pRpcMessage).DataRepresentation = NDR_LOCAL_DATA_REPRESENTATION;

    (*pStubMsg).RpcMsg = pRpcMessage;
    (*pStubMsg).BufferStart = core::ptr::null_mut();
    (*pStubMsg).BufferEnd = core::ptr::null_mut();
    (*pStubMsg).BufferLength = 0;
    (*pStubMsg).IsClient = (TRUE as u8);
    (*pStubMsg).ReuseBuffer = (FALSE as i32);
    (*pStubMsg).pAllocAllNodesContext = core::ptr::null_mut();
    (*pStubMsg).pPointerQueueState = core::ptr::null_mut();
    (*pStubMsg).IgnoreEmbeddedPointers = 0;
    (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
    (*pStubMsg).CorrDespIncrement = 0;
    (*pStubMsg).uFlags = 0;
    (*pStubMsg).UniquePtrCount = 0;
    (*pStubMsg).pfnAllocate = (*pStubDesc).pfnAllocate;
    (*pStubMsg).pfnFree = (*pStubDesc).pfnFree;
    (*pStubMsg).StackTop = core::ptr::null_mut();
    (*pStubMsg).StubDesc = pStubDesc;
    (*pStubMsg).FullPtrRefId = 0;
    (*pStubMsg).PointerLength = 0;
    (*pStubMsg).set_fInDontFree(0);
    (*pStubMsg).set_fDontCallFreeInst(0);
    (*pStubMsg).set_fHasReturn(0);
    (*pStubMsg).set_fHasExtensions(0);
    (*pStubMsg).set_fHasNewCorrDesc(0);
    (*pStubMsg).set_fIsIn(0);
    (*pStubMsg).set_fIsOut(0);
    (*pStubMsg).set_fIsOicf(0);
    (*pStubMsg).set_fBufferValid(0);
    (*pStubMsg).set_fHasMemoryValidateCallback(0);
    (*pStubMsg).set_fInFree(0);
    (*pStubMsg).set_fNeedMCCP(0);
    (*pStubMsg).set_fUnused2(0);
    (*pStubMsg).dwDestContext = MSHCTX_DIFFERENTMACHINE;
    (*pStubMsg).pvDestContext = core::ptr::null_mut();
    (*pStubMsg).pRpcChannelBuffer = core::ptr::null_mut();
    (*pStubMsg).pArrayInfo = core::ptr::null_mut();
    (*pStubMsg).dwStubPhase = 0;
    /* FIXME: LowStackMark */
    (*pStubMsg).pAsyncMsg = core::ptr::null_mut();
    (*pStubMsg).pCorrInfo = core::ptr::null_mut();
    (*pStubMsg).pCorrMemory = core::ptr::null_mut();
    (*pStubMsg).pMemoryList = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerInitializeNew(
    pRpcMsg: PRPC_MESSAGE,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pStubDesc: PMIDL_STUB_DESC,
) -> *mut ::core::ffi::c_uchar {
    WINE_TRACE!("(pRpcMsg == ^%p, pStubMsg == ^%p, pStubDesc == ^%p)\n", pRpcMsg, pStubMsg, pStubDesc);

    (*pStubMsg).RpcMsg = pRpcMsg;
    (*pStubMsg).Buffer = (*pRpcMsg).Buffer as *mut ::core::ffi::c_uchar;
    (*pStubMsg).BufferStart = (*pStubMsg).Buffer;
    (*pStubMsg).BufferEnd = (*pStubMsg).Buffer.offset((*pRpcMsg).BufferLength as isize);
    (*pStubMsg).BufferLength = (*pRpcMsg).BufferLength as ULONG;
    (*pStubMsg).IsClient = FALSE as _;
    (*pStubMsg).ReuseBuffer = FALSE as _;
    (*pStubMsg).pAllocAllNodesContext = ::core::ptr::null_mut::<NDR_ALLOC_ALL_NODES_CONTEXT>();
    (*pStubMsg).pPointerQueueState = ::core::ptr::null_mut::<NDR_POINTER_QUEUE_STATE>();
    (*pStubMsg).IgnoreEmbeddedPointers = 0 as _;
    (*pStubMsg).PointerBufferMark = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*pStubMsg).CorrDespIncrement = 0 as _;
    (*pStubMsg).uFlags = 0 as _;
    (*pStubMsg).UniquePtrCount = 0 as _;
    (*pStubMsg).pfnAllocate = (*pStubDesc).pfnAllocate;
    (*pStubMsg).pfnFree = (*pStubDesc).pfnFree;
    (*pStubMsg).StackTop = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*pStubMsg).StubDesc = pStubDesc as *const _MIDL_STUB_DESC;
    (*pStubMsg).FullPtrXlatTables = ::core::ptr::null_mut::<_FULL_PTR_XLAT_TABLES>();
    (*pStubMsg).FullPtrRefId = 0 as _;
    (*pStubMsg).PointerLength = 0 as _;
    (*pStubMsg).set_fInDontFree(0 as _);
    (*pStubMsg).set_fDontCallFreeInst(0 as _);
    (*pStubMsg).set_fHasReturn(0 as _);
    (*pStubMsg).set_fHasExtensions(0 as _);
    (*pStubMsg).set_fHasNewCorrDesc(0 as _);
    (*pStubMsg).set_fIsIn(0 as _);
    (*pStubMsg).set_fIsOut(0 as _);
    (*pStubMsg).set_fIsOicf(0 as _);
    (*pStubMsg).set_fHasMemoryValidateCallback(0 as _);
    (*pStubMsg).set_fInFree(0 as _);
    (*pStubMsg).set_fNeedMCCP(0 as _);
    (*pStubMsg).set_fUnused2(0 as _);
    (*pStubMsg).dwDestContext = MSHCTX_DIFFERENTMACHINE as DWORD;
    (*pStubMsg).pvDestContext = ::core::ptr::null_mut();
    (*pStubMsg).pRpcChannelBuffer = ::core::ptr::null_mut::<IRpcChannelBuffer>();
    (*pStubMsg).pArrayInfo = ::core::ptr::null_mut();
    (*pStubMsg).dwStubPhase = 0 as DWORD;
    // FIXME: LowStackMark
    (*pStubMsg).pAsyncMsg = ::core::ptr::null_mut::<_NDR_ASYNC_MESSAGE>();
    (*pStubMsg).pCorrInfo = ::core::ptr::null_mut::<_NDR_CORRELATION_INFO>();
    (*pStubMsg).pCorrMemory = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*pStubMsg).pMemoryList = ::core::ptr::null_mut();

    return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
}

#[no_mangle]
pub unsafe extern "system" fn NdrGetBuffer(
    stubmsg: PMIDL_STUB_MESSAGE,
    buflen: ULONG,
    handle: RPC_BINDING_HANDLE,
) -> *mut ::core::ffi::c_uchar {
    let mut status: RPC_STATUS;

    (*(*stubmsg).RpcMsg).Handle = handle;
    (*(*stubmsg).RpcMsg).BufferLength = buflen as ::core::ffi::c_uint;

    status = I_RpcGetBuffer((*stubmsg).RpcMsg as *mut RPC_MESSAGE);
    if status != RPC_S_OK as RPC_STATUS {
        RpcRaiseException(status);
    }

    (*stubmsg).Buffer = (*(*stubmsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar;
    (*stubmsg).set_fBufferValid(TRUE as ::core::ffi::c_uint);
    (*stubmsg).BufferLength = (*(*stubmsg).RpcMsg).BufferLength as ULONG;
    return (*stubmsg).Buffer;
}

#[no_mangle]
pub unsafe extern "system" fn NdrFreeBuffer(pStubMsg: PMIDL_STUB_MESSAGE) {
    if (*pStubMsg).fBufferValid() != 0 {
        I_RpcFreeBuffer((*pStubMsg).RpcMsg);
        (*pStubMsg).set_fBufferValid((FALSE) as _);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrSendReceive(
    stubmsg: PMIDL_STUB_MESSAGE,
    buffer: *mut u8,
) -> *mut u8 {
    let mut status: RPC_STATUS;

    TRACE!("(stubmsg == %p, buffer == %p)\n", stubmsg, buffer);

    /* FIXME: how to handle errors? (raise exception?) */
    if stubmsg.is_null() {
        ERR!("NULL stub message.  No action taken.\n");
        return core::ptr::null_mut();
    }
    if (*stubmsg).RpcMsg.is_null() {
        ERR!("RPC Message not present in stub message.  No action taken.\n");
        return core::ptr::null_mut();
    }

    /* avoid sending uninitialised parts of the buffer on the wire */
    (*(*stubmsg).RpcMsg).BufferLength = buffer
        .offset_from((*(*stubmsg).RpcMsg).Buffer as *mut u8) as i64 as u32;
    status = I_RpcSendReceive((*stubmsg).RpcMsg as *mut RPC_MESSAGE);
    if status != RPC_S_OK {
        RpcRaiseException(status);
    }

    (*stubmsg).BufferLength = (*(*stubmsg).RpcMsg).BufferLength as ULONG;
    (*stubmsg).BufferStart = (*(*stubmsg).RpcMsg).Buffer as *mut u8;
    (*stubmsg).BufferEnd = (*stubmsg).BufferStart.offset((*stubmsg).BufferLength as isize);
    (*stubmsg).Buffer = (*stubmsg).BufferStart;

    /* FIXME: is this the right return value? */
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrMapCommAndFaultStatus(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pCommStatus: *mut ULONG,
    mut pFaultStatus: *mut ULONG,
    mut Status: RPC_STATUS,
) -> RPC_STATUS {
    WINE_TRACE!("(%p, %p, %p, %ld)\n", pStubMsg, pCommStatus, pFaultStatus, Status);
    match (Status) as u32 {
        ERROR_INVALID_HANDLE
        | RPC_S_INVALID_BINDING
        | RPC_S_UNKNOWN_IF
        | RPC_S_SERVER_UNAVAILABLE
        | RPC_S_SERVER_TOO_BUSY
        | RPC_S_CALL_FAILED_DNE
        | RPC_S_PROTOCOL_ERROR
        | RPC_S_UNSUPPORTED_TRANS_SYN
        | RPC_S_UNSUPPORTED_TYPE
        | RPC_S_PROCNUM_OUT_OF_RANGE
        | EPT_S_NOT_REGISTERED
        | RPC_S_COMM_FAILURE => {
            *pCommStatus = Status as ULONG;
            *pFaultStatus = 0 as ULONG;
        }
        _ => {
            *pCommStatus = 0 as ULONG;
            *pFaultStatus = Status as ULONG;
        }
    }
    return RPC_S_OK as RPC_STATUS;
}
