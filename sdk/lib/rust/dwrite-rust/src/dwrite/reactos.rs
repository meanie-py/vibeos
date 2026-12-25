use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn FT_Message_v(format: *const core::ffi::c_char, ap_list: *mut ::core::ffi::c_void) {
    let mut va: va_list = *(ap_list as *mut va_list);

    WARN!(format as PCHAR, va);

}


#[no_mangle]
pub unsafe extern "C" fn FT_Panic_v(format: *const i8, ap_list: *mut ::core::ffi::c_void) {
    let mut va: va_list = *(ap_list as *mut va_list);

    ERR!((format as PCHAR), va);

}
