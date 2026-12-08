use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn inet_ntop(
    mut af: ::core::ffi::c_int,
    mut src: *const ::core::ffi::c_void,
    mut dst: *mut ::core::ffi::c_char,
    mut cnt: size_t,
) -> *const ::core::ffi::c_char {
    let mut in_: in_addr = core::mem::zeroed();
    let mut text_addr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();

    if af == (AF_INET as i32) {
        memcpy(
            core::ptr::addr_of_mut!(in_.S_un.S_addr) as *mut ::core::ffi::c_void,
            src,
            core::mem::size_of::<ULONG>() as size_t,
        );
        text_addr = inet_ntoa(in_);
        if !text_addr.is_null() && !dst.is_null() {
            strncpy(dst, text_addr, cnt);
            return dst;
        }
    }

    return core::ptr::null();
}
