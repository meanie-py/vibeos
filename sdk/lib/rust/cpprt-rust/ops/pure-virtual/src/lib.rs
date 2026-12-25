//! `__cxa_pure_virtual`, from sdk/lib/cpprt/__cxa_pure_virtual.cpp: what a vtable's slot for a
//! pure virtual function points at. Calling one is a bug, so it breaks into the debugger
//! (`__debugbreak`) and, like the C, returns if the debugger continues. A crate of its own so
//! it is an archive member of its own: stdunk and wdf01000 define their own.
#![no_std]

#[no_mangle]
pub unsafe extern "C" fn __cxa_pure_virtual() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    core::arch::asm!("int3", options(nomem, nostack));
    // MSVC's __debugbreak on ARM64 is `brk #0xF000`, which clang emits for it too.
    #[cfg(target_arch = "aarch64")]
    core::arch::asm!("brk #0xf000", options(nomem, nostack));
}
