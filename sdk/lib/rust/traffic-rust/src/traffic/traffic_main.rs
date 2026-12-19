use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn TcRegisterClient(
    mut version: ULONG,
    mut context: HANDLE,
    mut list: PTCI_CLIENT_FUNC_LIST,
    mut buffer: PHANDLE,
) -> ULONG {
    WINE_FIXME!("(%lu %p %p %p) stub\n", version, context, list, buffer);
    if !buffer.is_null() {
        *buffer = INVALID_HANDLE_VALUE as *mut core::ffi::c_void;
    }
    return ERROR_CALL_NOT_IMPLEMENTED as ULONG;
}

#[no_mangle]
pub unsafe extern "system" fn TcDeregisterClient(ClientHandle: HANDLE) -> ULONG {
    FIXME!("%p: stub\n", ClientHandle);
    ERROR_CALL_NOT_IMPLEMENTED
}
