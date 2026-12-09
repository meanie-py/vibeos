use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn HubDeviceBytesReturned(Child: *mut HubChild) -> ULONG {
    return (*Child).m_Control.Urb.TransferBufferLength;
}
