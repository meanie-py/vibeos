use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// No file-scope constants, types, or tables in this preamble. The include guard is dropped, `read_u32` is a function (translated separately), and `skip_u32_unknown` is a prototype with no definition here.

pub unsafe extern "C" fn read_u32(ptr: *mut *const i8) -> u32 {
    let mut r: u32 = 0;
    memcpy(
        &raw mut r as *mut core::ffi::c_void,
        *ptr as *const core::ffi::c_void,
        core::mem::size_of::<u32>(),
    );
    *ptr = (*ptr).add(core::mem::size_of::<u32>());
    return r;
}
