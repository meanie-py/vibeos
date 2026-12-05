//! The GUID data library `mmc_uuids`: one `#[no_mangle]` 16-byte static per GUID, each in its own
//! archive member. The data is generated (defs.rs); this file only supplies the type.
//!
//! Linked as the rlib itself (an ar archive), into user and kernel modules alike. A linker pulls
//! in any member that defines a symbol it still needs, so the archive must define GUIDs and
//! nothing else. As a staticlib it did not, twice: an exported `rust_eh_personality` dragged a
//! user-mode panic runtime into a kernel driver (cmipci.sys, unresolved NtTerminateProcess), and
//! its panic handler became rshell.dll's `rust_begin_unwind`, an infinite loop. An rlib needs
//! neither, and carries no core.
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
