//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/mbstring/mbstrlen.c as libcntpr builds it (`_LIBCNT_`): count characters,
//! stepping two bytes over a lead byte per the kernel's `NlsLeadByteInfo` table.
#![no_std]
#![allow(non_upper_case_globals)]

extern "C" {
    static NlsLeadByteInfo: *const u16;
}

#[no_mangle]
pub unsafe extern "C" fn _mbstrlen(mut s: *const u8) -> usize {
    let mut len = 0;
    while *s != 0 {
        // The C's FIXME stands: no check that the trail byte exists or is valid.
        s = s.add(if *NlsLeadByteInfo.add(*s as usize) != 0 { 2 } else { 1 });
        len += 1;
    }
    len
}
