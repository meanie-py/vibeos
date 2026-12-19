use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn ProcessPrng(data: *mut BYTE, size: SIZE_T) -> BOOL {
    (RtlGenRandom((data).cast(), (size) as ULONG)) as _
}
