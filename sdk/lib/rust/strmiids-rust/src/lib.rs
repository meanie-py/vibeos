//! The GUID data library `strmiids`: one `#[no_mangle]` 16-byte static per GUID, in its own archive
//! member. Generated data in defs.rs; this file only supplies the type and the panic runtime a
//! no_std staticlib needs.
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

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

/// core's i386 `.eh_frame` names a personality routine; nothing here unwinds, so it is never
/// called.
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
