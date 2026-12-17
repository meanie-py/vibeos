use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DriverEntry(Context1: PVOID, Context2: PVOID) -> NTSTATUS {
    STATUS_SUCCESS
}
