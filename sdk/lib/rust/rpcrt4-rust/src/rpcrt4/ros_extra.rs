use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn RpcGetAuthorizationContextForClient(
    ClientBinding: RPC_BINDING_HANDLE,
    ImpersonateOnReturn: BOOL,
    Reserved1: *mut core::ffi::c_void,
    expiration_time: PLARGE_INTEGER,
    Reserved2: LUID,
    Reserved3: DWORD,
    Reserved4: PVOID,
    authz_client_context: *mut PVOID,
) -> RPC_STATUS {
    // FIXME("(%p, %d, %p, %p, (%d, %u), %u, %p, %p): stub\n", ClientBinding, ImpersonateOnReturn, Reserved1, expiration_time, Reserved2.HighPart, Reserved2.LowPart, Reserved3, Reserved4, authz_client_context);
    (RPC_S_NO_CONTEXT_AVAILABLE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcOpenClientProcess(
    binding: *mut core::ffi::c_void,
    desired_access: DWORD,
    client_process: *mut HANDLE,
) -> RPC_STATUS {
    TRACE!("(%p, %#lx, %p)\n", binding, desired_access, client_process);

    if !client_process.is_null() {
        *client_process = core::ptr::null_mut();
    }
    return RPC_S_CANNOT_SUPPORT as RPC_STATUS;
}
