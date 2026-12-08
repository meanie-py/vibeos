use crate::prelude::*;
use KeGetCurrentProcessorNumber;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn UcxStampProcessorNumber(Urb: PURB) {
    *(core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer.hca) as *mut ULONG) = KeGetCurrentProcessorNumber();
}
#[no_mangle]
pub unsafe extern "system" fn UcxSetTransferDirection(Urb: PURB, Pipe: *const UcxPipe) {
    if (*Pipe).DirectionIn != 0 {
        (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags |= USBD_TRANSFER_DIRECTION_IN;
    } else {
        (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags &= !USBD_TRANSFER_DIRECTION_IN;
    }
}
