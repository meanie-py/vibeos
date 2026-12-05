//! The GUID data library `mmc_uuids`: one `#[no_mangle]` 16-byte static per GUID, each in its own
//! archive member. The data is generated (defs.rs); this file supplies the type and the panic
//! handler a no_std staticlib must have.
//!
//! Nothing else may be exported here. The archive is linked into user and kernel modules alike,
//! and a linker searching it for ANY undefined symbol pulls in the member that defines it: an
//! exported `rust_eh_personality` once resolved a kernel driver's (cmipci.sys) reference, pulled
//! in a user-mode panic runtime with it, and failed the link on `NtTerminateProcess`.
#![no_std]
#![allow(non_snake_case, non_upper_case_globals)]

/// Win32 `GUID`: Data1 LE u32, Data2/Data3 LE u16, Data4 raw bytes, 4-byte aligned, exactly the
/// layout `DEFINE_GUID` emits.
#[repr(C)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

mod defs;

/// Required by no_std, unreachable (this crate has no code), and deliberately self-contained: no
/// panic runtime, so even a member pulled by accident references nothing.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
