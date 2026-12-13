use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn vSetDdrawflag() {
    FIXME!("stub: vSetDrawFlag %u\n", vDrawflag);
    static mut vDrawflag: u32 = 1;
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
}
