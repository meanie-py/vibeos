//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/printf/vprintf.c: `vfprintf(stdout, …)`, with `stdout` stdio.h's
//! `&_iob[1]` (the `_iob` array itself, not `__iob_func()`). `va_list` is a by-value `char *` on every Windows ABI we build, so
//! it passes through as a pointer.
#![no_std]

/// stdio.h's `struct _iobuf`, needed only for its size (the stride to `_iob[1]`).
#[repr(C)]
pub struct FILE {
    _ptr: *mut u8,
    _cnt: i32,
    _base: *mut u8,
    _flag: i32,
    _file: i32,
    _charbuf: i32,
    _bufsiz: i32,
    _tmpfname: *mut u8,
}

extern "C" {
    static mut _iob: [FILE; 0];
    fn vfprintf(stream: *mut FILE, format: *const u8, argptr: *mut u8) -> i32;
}

#[no_mangle]
pub unsafe extern "C" fn vprintf(format: *const u8, argptr: *mut u8) -> i32 {
    vfprintf((&raw mut _iob).cast::<FILE>().add(1), format, argptr)
}
