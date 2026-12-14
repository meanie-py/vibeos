unsafe fn comp_value(mut ptr: *const u16, mut dpc: ::core::ffi::c_int) -> ::core::ffi::c_int {
    // htmlbody.c: while(dpc--) with ptr advanced only for non-NUL characters.
    // isdigitW is iswdigit, ASCII 0-9 in the C locale.
    let mut ret: ::core::ffi::c_int = 0;
    if dpc > 2 {
        dpc = 2;
    }
    while dpc != 0 {
        dpc = dpc.wrapping_sub(1);
        if *ptr == 0 {
            ret = ret.wrapping_mul(16);
        } else {
            let ch = *ptr;
            ptr = ptr.add(1);
            if ch >= b'0' as u16 && ch <= b'9' as u16 {
                ret = ret.wrapping_mul(16).wrapping_add(ch as ::core::ffi::c_int - b'0' as ::core::ffi::c_int);
            } else if b'a' as u16 <= ch && ch <= b'f' as u16 {
                ret = ret.wrapping_mul(16).wrapping_add(ch as ::core::ffi::c_int - b'a' as ::core::ffi::c_int + 10);
            } else if b'A' as u16 <= ch && ch <= b'F' as u16 {
                ret = ret.wrapping_mul(16).wrapping_add(ch as ::core::ffi::c_int - b'A' as ::core::ffi::c_int + 10);
            } else {
                ret = ret.wrapping_mul(16);
            }
        }
    }
    ret
}
