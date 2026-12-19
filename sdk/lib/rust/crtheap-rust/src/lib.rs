//! sdk/lib/crtheap: the C heap entry points as thin wrappers over the process heap, for a
//! module that imports no CRT DLL (shcore). One function per C file there; the behaviour is
//! the C's, including `realloc(p, 0)` freeing `p` and returning NULL, and `_recalloc`
//! zeroing only through HEAP_ZERO_MEMORY (bytes the block gains, as HeapReAlloc defines it).
#![no_std]
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use core::ptr::null_mut;

type Handle = *mut c_void;

const HEAP_ZERO_MEMORY: u32 = 0x0000_0008;

extern "system" {
    fn GetProcessHeap() -> Handle;
    fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut c_void;
    fn HeapReAlloc(heap: Handle, flags: u32, mem: *mut c_void, bytes: usize) -> *mut c_void;
    fn HeapFree(heap: Handle, flags: u32, mem: *mut c_void) -> i32;
    fn HeapSize(heap: Handle, flags: u32, mem: *const c_void) -> usize;
}

/// malloc.c
#[no_mangle]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
    HeapAlloc(GetProcessHeap(), 0, size)
}

/// free.c
#[no_mangle]
pub unsafe extern "C" fn free(block: *mut c_void) {
    HeapFree(GetProcessHeap(), 0, block);
}

/// calloc.c. The C's overflow test (`Size != 0 && bytes / Size != Count`) is exactly a
/// checked multiply failing.
#[no_mangle]
pub unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut c_void {
    match count.checked_mul(size) {
        Some(bytes) => HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, bytes),
        None => null_mut(),
    }
}

/// realloc.c
#[no_mangle]
pub unsafe extern "C" fn realloc(block: *mut c_void, size: usize) -> *mut c_void {
    if block.is_null() {
        return HeapAlloc(GetProcessHeap(), 0, size);
    }
    if size != 0 {
        return HeapReAlloc(GetProcessHeap(), 0, block, size);
    }
    HeapFree(GetProcessHeap(), 0, block);
    null_mut()
}

/// _msize.c
#[no_mangle]
pub unsafe extern "C" fn _msize(block: *mut c_void) -> usize {
    HeapSize(GetProcessHeap(), 0, block)
}

/// _recalloc.c
#[no_mangle]
pub unsafe extern "C" fn _recalloc(block: *mut c_void, count: usize, size: usize) -> *mut c_void {
    let Some(new_size) = count.checked_mul(size) else {
        return null_mut();
    };
    if block.is_null() {
        return HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, new_size);
    }
    if new_size == 0 {
        HeapFree(GetProcessHeap(), 0, block);
        return null_mut();
    }
    HeapReAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, block, new_size)
}

type RecallocFn = unsafe extern "C" fn(*mut c_void, usize, usize) -> *mut c_void;

/// _recalloc.c also defines the import-thunk pointer, so a caller compiled with
/// `dllimport` for `_recalloc` (msvcrt's declaration) links against this module's copy.
/// i386's C symbol `_imp___recalloc` gets the cdecl underscore, giving `__imp___recalloc`.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub static _imp___recalloc: RecallocFn = _recalloc;
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub static __imp__recalloc: RecallocFn = _recalloc;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

/// core's i386 `.eh_frame` names a personality routine; nothing here unwinds, so it is
/// never called.
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
