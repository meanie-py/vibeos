//! The NLS layer unicode.c calls through, routed the way the C routes it.
//!
//! unicode.c never converts or case-maps by itself: it calls nls.c's exports
//! (`RtlUnicodeToOemN`, `RtlpUpcaseUnicodeChar`, ...) and reads its `Nls*` globals. Each
//! build supplies that layer differently, and this module is the one place that knows:
//!
//! - `kernel` (ntoskrnl and ntdll): nls_tables.rs, the table-driven port of nls.c, over the
//!   tables `RtlResetRtlTranslations` loads.
//! - `bldr` (the boot loaders' blrtl-rust): boot/rtl/nlsboot.c's Rust port, linked by name
//!   from blrtl-rust (ASCII-only case mapping, no tables).
//! - neither (the host byte-diff harness, rtl-difftest): the shared CP1252 model in
//!   cabi/mod.rs, which the harness's C side models identically.
//!
//! The unicode.c wrappers used to call the model directly in every build, so the kernel
//! ignored the loaded tables (OEM is code page 437, so every byte >= 0x80 differed from
//! the C) and the loaders could not have used nlsboot at all.

#![allow(non_snake_case, non_upper_case_globals)]

#[cfg(any(feature = "kernel", feature = "bldr"))]
use super::{STRING, UNICODE_STRING};

#[cfg(feature = "kernel")]
pub use super::nls_tables::{
    NlsLeadByteInfo, NlsMbOemCodePageTag, NlsOemDefaultChar, NlsOemLeadByteInfo,
    NlsOemToUnicodeTable, NlsUnicodeDefaultChar, NlsUnicodeToMbOemTable, NlsUnicodeToOemTable,
    RtlMultiByteToUnicodeN, RtlOemToUnicodeN, RtlUnicodeToMultiByteN, RtlUnicodeToOemN,
    RtlUpcaseUnicodeToMultiByteN, RtlUpcaseUnicodeToOemN, RtlUpperChar, RtlpDowncaseUnicodeChar,
    RtlpUpcaseUnicodeChar,
};

#[cfg(all(feature = "bldr", not(feature = "kernel")))]
extern "system" {
    pub fn RtlMultiByteToUnicodeN(u: *mut u16, us: u32, rs: *mut u32, mb: *const u8, mbs: u32) -> i32;
    pub fn RtlOemToUnicodeN(u: *mut u16, us: u32, rs: *mut u32, oem: *const u8, oems: u32) -> i32;
    pub fn RtlUnicodeToMultiByteN(mb: *mut u8, mbs: u32, rs: *mut u32, u: *const u16, us: u32) -> i32;
    pub fn RtlUnicodeToOemN(oem: *mut u8, oems: u32, rs: *mut u32, u: *const u16, us: u32) -> i32;
    pub fn RtlUpcaseUnicodeToMultiByteN(mb: *mut u8, mbs: u32, rs: *mut u32, u: *const u16, us: u32) -> i32;
    pub fn RtlUpcaseUnicodeToOemN(oem: *mut u8, oems: u32, rs: *mut u32, u: *const u16, us: u32) -> i32;
    pub fn RtlUpperChar(c: u8) -> u8;
    pub fn RtlpUpcaseUnicodeChar(c: u16) -> u16;
    pub fn RtlpDowncaseUnicodeChar(c: u16) -> u16;
    // nlsboot.c's globals (BOOLEAN / PUSHORT / PCHAR / USHORT).
    pub static mut NlsLeadByteInfo: *mut u16;
    pub static mut NlsMbOemCodePageTag: u8;
    pub static mut NlsOemLeadByteInfo: *mut u16;
    pub static mut NlsOemToUnicodeTable: *mut u16;
    pub static mut NlsUnicodeToMbOemTable: *mut u16;
    pub static mut NlsUnicodeToOemTable: *mut i8;
    pub static mut NlsOemDefaultChar: u16;
    pub static mut NlsUnicodeDefaultChar: u16;
}

#[cfg(not(any(feature = "kernel", feature = "bldr")))]
pub use super::{
    RtlMultiByteToUnicodeN, RtlOemToUnicodeN, RtlUnicodeToMultiByteN, RtlUnicodeToOemN,
    RtlUpcaseUnicodeToMultiByteN, RtlUpcaseUnicodeToOemN,
};

// Safe entry points for core_rs (which forbids `unsafe`). The case helpers read the NLS
// tables, which the kernel/ntdll load in their init before any string op, and nlsboot
// reads none; so a call is sound wherever the C's would be.
#[cfg(any(feature = "kernel", feature = "bldr"))]
pub fn upcase(c: u16) -> u16 {
    unsafe { RtlpUpcaseUnicodeChar(c) }
}
#[cfg(any(feature = "kernel", feature = "bldr"))]
pub fn downcase(c: u16) -> u16 {
    unsafe { RtlpDowncaseUnicodeChar(c) }
}
#[cfg(any(feature = "kernel", feature = "bldr"))]
pub fn upper(c: u8) -> u8 {
    unsafe { RtlUpperChar(c) }
}

/// `BOOLEAN RtlpDidUnicodeToOemWork(PCUNICODE_STRING, POEM_STRING)` (unicode.c): FALSE
/// when a byte came out as the OEM default char from a source char that was not the
/// Unicode default, i.e. a real unmappable substitution happened. `Buffer[i]` is a signed
/// CHAR promoted to int, so a byte >= 0x80 never equals the USHORT default.
#[cfg(any(feature = "kernel", feature = "bldr"))]
#[no_mangle]
pub unsafe extern "system" fn RtlpDidUnicodeToOemWork(
    unicode_string: *const UNICODE_STRING,
    oem_string: *const STRING,
) -> u8 {
    if NlsMbOemCodePageTag == 0 {
        let os = &*oem_string;
        let us = &*unicode_string;
        let mut i: u32 = 0;
        while i < os.Length as u32 {
            let oem_ch = *os.Buffer.add(i as usize) as i8 as i32;
            let uni_ch = *us.Buffer.add(i as usize);
            if oem_ch == NlsOemDefaultChar as i32 && uni_ch != NlsUnicodeDefaultChar {
                return 0;
            }
            i += 1;
        }
        return 1;
    }
    // multi-byte: the C's FIXME returns TRUE
    1
}

/// The host model of `RtlpDidUnicodeToOemWork`, over the same `OemString->Length` the C
/// walks.
#[cfg(not(any(feature = "kernel", feature = "bldr")))]
pub unsafe fn RtlpDidUnicodeToOemWork(
    unicode_string: *const super::UNICODE_STRING,
    oem_string: *const super::STRING,
) -> u8 {
    let n = (*oem_string).Length as usize;
    let oem = if n == 0 { &[][..] } else { core::slice::from_raw_parts((*oem_string).Buffer, n) };
    let un = (*unicode_string).Length as usize / 2;
    let uni = if un == 0 || (*unicode_string).Buffer.is_null() {
        &[][..]
    } else {
        core::slice::from_raw_parts((*unicode_string).Buffer, un)
    };
    crate::core_rs::nls::did_oem_work(uni, oem) as u8
}

// ── String sizes (the `Rtl*Size` macros of ndk/rtlfuncs.h) ────────────────────────────
//
// unicode.c sizes every converted string with a macro that is `Length+1` or `Length/2`
// on a single-byte code page and a table walk on a DBCS one (932/936/949/950). These
// return the macro's value, terminator included. Only the kernel/ntdll build loads DBCS
// tables; the loaders (nlsboot) and the host model are single-byte by construction.
//
// Divergence from the C: ReactOS's `RtlxOemStringToUnicodeSize` and
// `RtlxUnicodeStringToOemSize` walk the ANSI tables (`RtlMultiByteToUnicodeSize`,
// `RtlUnicodeToMultiByteSize`), which is only right when ANSI and OEM are the same code
// page. These walk the OEM tables, which is what the names promise.

/// Bytes of the OEM form of `s`, plus the NUL (`RtlUnicodeStringToOemSize`).
pub unsafe fn unicode_to_oem_size(s: *const super::UNICODE_STRING) -> u32 {
    #[cfg(feature = "kernel")] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    return super::nls_tables::unicode_to_oem_size((*s).Buffer, (*s).Length as u32) + 1;
    #[cfg(not(feature = "kernel"))] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    return ((*s).Length as u32 + 2) / 2;
}

/// Bytes of the ANSI form of `s`, plus the NUL (`RtlUnicodeStringToAnsiSize`).
pub unsafe fn unicode_to_ansi_size(s: *const super::UNICODE_STRING) -> u32 {
    #[cfg(feature = "kernel")] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    {
        let mut n = 0u32;
        super::nls_tables::RtlUnicodeToMultiByteSize(&mut n, (*s).Buffer, (*s).Length as u32);
        return n + 1;
    }
    #[cfg(not(feature = "kernel"))] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    return ((*s).Length as u32 + 2) / 2;
}

/// Bytes of the UTF-16 form of OEM `s`, plus the NUL (`RtlOemStringToUnicodeSize`).
pub unsafe fn oem_to_unicode_size(s: *const super::STRING) -> u32 {
    #[cfg(feature = "kernel")] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    return super::nls_tables::oem_to_unicode_size((*s).Buffer, (*s).Length as u32) + 2;
    #[cfg(not(feature = "kernel"))] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    return ((*s).Length as u32 + 1) * 2;
}

/// Bytes of the UTF-16 form of ANSI `s`, plus the NUL (`RtlAnsiStringToUnicodeSize`).
pub unsafe fn ansi_to_unicode_size(s: *const super::STRING) -> u32 {
    #[cfg(feature = "kernel")] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    {
        let mut n = 0u32;
        super::nls_tables::RtlMultiByteToUnicodeSize(&mut n, (*s).Buffer, (*s).Length as u32);
        return n + 2;
    }
    #[cfg(not(feature = "kernel"))] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    return ((*s).Length as u32 + 1) * 2;
}

/// Whether OEM byte `b` opens a two-byte character on the loaded OEM code page.
pub unsafe fn is_oem_lead_byte(b: u8) -> bool {
    #[cfg(feature = "kernel")] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    if NlsMbOemCodePageTag != 0 {
        return b >= 0x80 && *NlsOemLeadByteInfo.add(b as usize) != 0;
    }
    let _ = b;
    false
}

/// Whether UTF-16 `c` takes two bytes on the loaded OEM code page.
pub unsafe fn is_oem_double_byte(c: u16) -> bool {
    #[cfg(feature = "kernel")] // nolint: kernel-feature-mode (nls_tables: ntdll loads the same tables)
    if NlsMbOemCodePageTag != 0 {
        return c >= 0x80 && (*NlsUnicodeToMbOemTable.add(c as usize) >> 8) != 0;
    }
    let _ = c;
    false
}
