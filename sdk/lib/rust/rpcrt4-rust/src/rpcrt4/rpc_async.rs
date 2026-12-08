use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const RPC_ASYNC_SIGNATURE: u32 = 0x43595341;

unsafe extern "C" fn valid_async_handle(mut pAsync: PRPC_ASYNC_STATE) -> BOOL {
    return ((*pAsync).Signature == RPC_ASYNC_SIGNATURE as ULONG) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RpcAsyncInitializeHandle(pAsync: PRPC_ASYNC_STATE, Size: u32) -> RPC_STATUS {
    if Size as usize != core::mem::size_of::<_RPC_ASYNC_STATE>() {
        ERR!("invalid Size %d\n", Size);
        return ERROR_INVALID_PARAMETER as RPC_STATUS;
    }

    (*pAsync).Size = core::mem::size_of::<_RPC_ASYNC_STATE>() as _;
    (*pAsync).Signature = RPC_ASYNC_SIGNATURE as _;
    (*pAsync).Lock = 0 as _;
    (*pAsync).Flags = 0 as _;
    (*pAsync).StubInfo = core::ptr::null_mut();
    (*pAsync).RuntimeInfo = core::ptr::null_mut();
    memset(
        &raw mut (*pAsync).Reserved as *mut LONG_PTR as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<_RPC_ASYNC_STATE>() - core::mem::offset_of!(RPC_ASYNC_STATE, Reserved),
    );

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcAsyncGetCallStatus(pAsync: PRPC_ASYNC_STATE) -> RPC_STATUS {
    // FIXME("(%p): stub\n", pAsync);
    (RPC_S_INVALID_ASYNC_HANDLE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcAsyncCompleteCall(
    mut pAsync: PRPC_ASYNC_STATE,
    mut Reply: *mut core::ffi::c_void,
) -> RPC_STATUS {
    let mut data: *mut async_call_data = core::ptr::null_mut::<async_call_data>();
    WINE_TRACE!("(%p, %p)\n", pAsync, Reply);
    if valid_async_handle(pAsync) == 0 {
        return RPC_S_INVALID_ASYNC_HANDLE as RPC_STATUS;
    }
    WINE_TRACE!("pAsync %p, pAsync->StubInfo %p\n", pAsync, (*pAsync).StubInfo);
    data = (*pAsync).StubInfo as *mut async_call_data;
    if (*(*data).pStubMsg).IsClient != 0 {
        return NdrpCompleteAsyncClientCall(pAsync as *mut RPC_ASYNC_STATE, Reply);
    }
    return NdrpCompleteAsyncServerCall(pAsync as *mut RPC_ASYNC_STATE, Reply);
}

#[no_mangle]
pub unsafe extern "system" fn RpcAsyncAbortCall(
    pAsync: PRPC_ASYNC_STATE,
    ExceptionCode: ULONG,
) -> RPC_STATUS {
    // FIXME("(%p, %ld/0x%lx): stub\n", pAsync, ExceptionCode, ExceptionCode);
    (RPC_S_INVALID_ASYNC_HANDLE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcAsyncCancelCall(
    pAsync: PRPC_ASYNC_STATE,
    fAbortCall: BOOL,
) -> RPC_STATUS {
    // FIXME("(%p, %s): stub\n", pAsync, fAbortCall ? "TRUE" : "FALSE");
    (RPC_S_INVALID_ASYNC_HANDLE as i32)
}
