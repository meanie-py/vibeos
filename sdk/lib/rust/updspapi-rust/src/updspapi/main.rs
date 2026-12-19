use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn UpdSpSetDynamicStringA(
    hinf: HINF,
    str1: LPSTR,
    str2: LPSTR,
) -> DWORD {
    FIXME!("%p %s %s\n", hinf, debugstr_a(str1), debugstr_a(str2));
    1
}
