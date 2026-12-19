//! ORPHAN-BY-DESIGN: a standalone object as well as a crate root: Cargo reaches it through
//! op/Cargo.toml's `[lib] path`, which scan_orphan_modules does not read, and add_rust_object
//! compiles it alone (sdk/cmake/gcc.cmake), like ../../libcntpr-objects/*.rs.
//! sdk/lib/crt/mem/memcmp.c as Rust. One file, two builds that cannot drift: the crate root
//! of memcmp-op (the cargo cells' engine:crate:memcmp-rust) and, compiled alone by
//! add_rust_object, cmake's libmemcmp (sdk/lib/crt/mem/mem.cmake).
//!
//! A mem primitive in Rust is one lowering away from calling itself: anything that becomes an
//! llvm.mem* intrinsic (core::ptr::copy*, write_bytes, slice copy/fill/==) is emitted as a
//! call to memcpy/memset/memcmp, i.e. to itself here, and hangs silently. So the body is a
//! plain byte loop. `no_builtins` additionally keeps LLVM from recognising a libcall idiom in
//! it, but it does NOT stop intrinsic lowering (a write_bytes memset still calls itself under
//! it, all three arches, 2026-12-18), so the real guard is the binary lint
//! scan_mem_self_calls, which disassembles the built object on every arch and fails on any
//! relocation or branch to memcmp/memcpy/memset/memmove.
#![no_std]
#![no_builtins]

#[no_mangle]
pub unsafe extern "C" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let (a, b) = (*s1.add(i), *s2.add(i));
        if a != b {
            return a as i32 - b as i32;
        }
        i += 1;
    }
    0
}
