// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0B8366C74D50: [u16; 17] = [
    0x004Cu16, 0x0069, 0x0062, 0x0065, 0x0072, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0020, 0x0053, 0x0065, 0x0072, 0x0069, 0x0066, 0x0000,
];
pub static RUSTCONV_WSTR_3778D0351AEC: [u16; 8] = [0x0043u16, 0x006F, 0x0075, 0x0072, 0x0069, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_3FF4DA2ECE99: [u16; 16] = [
    0x004Cu16, 0x0069, 0x0062, 0x0065, 0x0072, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_63E2C1D1BD0B: [u16; 16] = [
    0x004Cu16, 0x0069, 0x0062, 0x0065, 0x0072, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0020, 0x004D, 0x006F, 0x006E, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_69BE2E3F4A5C: [u16; 7] = [0x0054u16, 0x0061, 0x0068, 0x006F, 0x006D, 0x0061, 0x0000];
pub static RUSTCONV_WSTR_94765B5D5F7E: [u16; 21] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x0020,
    0x0053, 0x0061, 0x006E, 0x0073, 0x0020, 0x0053, 0x0065, 0x0072, 0x0069, 0x0066,
    0x0000,
];
pub static RUSTCONV_WSTR_B128C529D488: [u16; 12] = [
    0x0043u16, 0x006F, 0x0075, 0x0072, 0x0069, 0x0065, 0x0072, 0x0020, 0x004E, 0x0065,
    0x0077, 0x0000,
];
pub static RUSTCONV_WSTR_CD8397DE2CFB: [u16; 6] = [0x0041u16, 0x0072, 0x0069, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_EAA244502482: [u16; 16] = [
    0x0054u16, 0x0069, 0x006D, 0x0065, 0x0073, 0x0020, 0x004E, 0x0065, 0x0077, 0x0020,
    0x0052, 0x006F, 0x006D, 0x0061, 0x006E, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut installedFontCollection: GpFontCollection = GpFontCollection {
    FontFamilies: ::core::ptr::null::<*mut GpFontFamily>() as *mut *mut GpFontFamily,
    count: 0,
    allocated: 0,
};

static mut critsect_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut font_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut critsect_debug.ProcessLocksList,
            Blink: &raw mut critsect_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut font_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const critsect_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut mac_langid_table: [LANGID; 151] = [
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x9 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0xc as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x7 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x10 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x13 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1d as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0xa as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x6 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x16 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x14 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0xd as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x11 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0xb as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x8 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0xf as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3a as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1f as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1a as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x7c04 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x20 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x39 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1e as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x12 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x27 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x15 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0xe as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x25 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x26 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3b as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x38 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x29 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x19 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x2 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x13 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3c as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1c as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x18 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x5 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1b as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x24 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x1a as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2f as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x22 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x23 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x43 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3f as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x2 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2c as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2b as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x37 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x40 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x28 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x42 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x50 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x50 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x63 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x60 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x59 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x51 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x61 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4f as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4e as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x45 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4d as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x47 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x46 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x48 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4c as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4b as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x49 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x4a as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x5b as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x53 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x54 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2a as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x21 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3e as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x5e as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x73 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x41 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x52 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2d as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x6b as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x44 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x80 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x56 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x36 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x7e as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x5d as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x91 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x2 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x3c as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    0 as ::core::ffi::c_int as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x6f as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
    ((0x1 as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
        | 0x2c as ::core::ffi::c_int as USHORT as ::core::ffi::c_int) as LANGID,
];

#[repr(C, packed(2))]
pub struct TT_OS2_V2 {
    pub version: u16,
    pub xAvgCharWidth: i16,
    pub usWeightClass: u16,
    pub usWidthClass: u16,
    pub fsType: i16,
    pub ySubscriptXSize: i16,
    pub ySubscriptYSize: i16,
    pub ySubscriptXOffset: i16,
    pub ySubscriptYOffset: i16,
    pub ySuperscriptXSize: i16,
    pub ySuperscriptYSize: i16,
    pub ySuperscriptXOffset: i16,
    pub ySuperscriptYOffset: i16,
    pub yStrikeoutSize: i16,
    pub yStrikeoutPosition: i16,
    pub sFamilyClass: i16,
    pub panose: PANOSE,
    pub ulUnicodeRange1: u32,
    pub ulUnicodeRange2: u32,
    pub ulUnicodeRange3: u32,
    pub ulUnicodeRange4: u32,
    pub achVendID: [i8; 4],
    pub fsSelection: u16,
    pub usFirstCharIndex: u16,
    pub usLastCharIndex: u16,
    /* version 0 (TrueType 1.5) */
    pub sTypoAscender: u16,
    pub sTypoDescender: u16,
    pub sTypoLineGap: u16,
    pub usWinAscent: u16,
    pub usWinDescent: u16,
    /* version 1 (TrueType 1.66) */
    pub ulCodePageRange1: u32,
    pub ulCodePageRange2: u32,
    /* version 2 (OpenType 1.2) */
    pub sxHeight: i16,
    pub sCapHeight: i16,
    pub usDefaultChar: u16,
    pub usBreakChar: u16,
    pub usMaxContext: u16,
}

#[repr(C, packed(2))]
pub struct TT_HHEA {
    pub Version: u32,
    pub Ascender: i16,
    pub Descender: i16,
    pub LineGap: i16,
    pub advanceWidthMax: u16,
    pub minLeftSideBearing: i16,
    pub minRightSideBearing: i16,
    pub xMaxExtent: i16,
    pub caretSlopeRise: i16,
    pub caretSlopeRun: i16,
    pub caretOffset: i16,
    pub reserved: [i16; 4],
    pub metricDataFormat: i16,
    pub numberOfHMetrics: u16,
}

pub const MS_OS2_TAG: u32 = 0x322F534F; // MS_MAKE_TAG('O','S','/','2')

pub const MS_HHEA_TAG: u32 = 0x61656868; // MS_MAKE_TAG('h','h','e','a')

#[repr(C)]
pub struct font_metrics {
    pub facename: [u16; 32], // WCHAR facename[LF_FACESIZE], LF_FACESIZE = 32
    pub em_height: u16,
    pub ascent: u16,
    pub descent: u16,
    pub line_spacing: u16, /* in font units */
    pub dpi: i32,
}

pub const TT_PLATFORM_APPLE_UNICODE: i32 = 0;

pub const TT_PLATFORM_MACINTOSH: i32 = 1;

pub const TT_PLATFORM_MICROSOFT: i32 = 3;

pub const TT_APPLE_ID_DEFAULT: i32 = 0;

pub const TT_APPLE_ID_ISO_10646: i32 = 2;

pub const TT_APPLE_ID_UNICODE_2_0: i32 = 3;

pub const TT_MS_ID_SYMBOL_CS: i32 = 0;

pub const TT_MS_ID_UNICODE_CS: i32 = 1;

pub const TT_MAC_ID_SIMPLIFIED_CHINESE: i32 = 25;

pub const NAME_ID_FULL_FONT_NAME: i32 = 4;

#[repr(C)]
pub struct tt_header {
    pub version: u32,
    pub tables_no: u16,
    pub search_range: u16,
    pub entry_selector: u16,
    pub range_shift: u16,
}

pub const TT_HEADER_VERSION_1: i32 = 0x00010000;

pub const TT_HEADER_VERSION_CFF: i32 = 0x4f54544f;

#[repr(C)]
pub struct tt_table_directory {
    pub tag: [i8; 4],      /* table name */
    pub check_sum: u32,    /* Check sum */
    pub offset: u32,       /* Offset from beginning of file */
    pub length: u32,       /* length of the table in bytes */
}

#[repr(C)]
pub struct tt_name_table {
    pub format: u16,          /* format selector. Always 0 */
    pub count: u16,           /* Name Records count */
    pub string_offset: u16,   /* Offset for strings storage, * from start of the table */
}

#[repr(C)]
pub struct tt_name_record {
    pub platform_id: u16,
    pub encoding_id: u16,
    pub language_id: u16,
    pub name_id: u16,
    pub length: u16,
    pub offset: u16,      /* from start of storage area */
}

#[repr(C)]
pub struct add_font_param {
    pub collection: *mut GpFontCollection,
    pub is_system: BOOL,
    pub stat: GpStatus,
    pub hdc: HDC,
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFont(
    fontFamily: *const GpFontFamily,
    emSize: REAL,
    style: INT,
    unit: Unit,
    font: *mut *mut GpFont,
) -> GpStatus {
    let mut hfont: HFONT = ::core::ptr::null_mut::<HFONT__>();
    let mut otm: OUTLINETEXTMETRICW = _OUTLINETEXTMETRICW {
        otmSize: 0,
        otmTextMetrics: tagTEXTMETRICW {
            tmHeight: 0,
            tmAscent: 0,
            tmDescent: 0,
            tmInternalLeading: 0,
            tmExternalLeading: 0,
            tmAveCharWidth: 0,
            tmMaxCharWidth: 0,
            tmWeight: 0,
            tmOverhang: 0,
            tmDigitizedAspectX: 0,
            tmDigitizedAspectY: 0,
            tmFirstChar: 0,
            tmLastChar: 0,
            tmDefaultChar: 0,
            tmBreakChar: 0,
            tmItalic: 0,
            tmUnderlined: 0,
            tmStruckOut: 0,
            tmPitchAndFamily: 0,
            tmCharSet: 0,
        },
        otmFiller: 0,
        otmPanoseNumber: tagPANOSE {
            bFamilyType: 0,
            bSerifStyle: 0,
            bWeight: 0,
            bProportion: 0,
            bContrast: 0,
            bStrokeVariation: 0,
            bArmStyle: 0,
            bLetterform: 0,
            bMidline: 0,
            bXHeight: 0,
        },
        otmfsSelection: 0,
        otmfsType: 0,
        otmsCharSlopeRise: 0,
        otmsCharSlopeRun: 0,
        otmItalicAngle: 0,
        otmEMSquare: 0,
        otmAscent: 0,
        otmDescent: 0,
        otmLineGap: 0,
        otmsCapEmHeight: 0,
        otmsXHeight: 0,
        otmrcFontBox: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        otmMacAscent: 0,
        otmMacDescent: 0,
        otmMacLineGap: 0,
        otmusMinimumPPEM: 0,
        otmptSubscriptSize: tagPOINT { x: 0, y: 0 },
        otmptSubscriptOffset: tagPOINT { x: 0, y: 0 },
        otmptSuperscriptSize: tagPOINT { x: 0, y: 0 },
        otmptSuperscriptOffset: tagPOINT { x: 0, y: 0 },
        otmsStrikeoutSize: 0,
        otmsStrikeoutPosition: 0,
        otmsUnderscoreSize: 0,
        otmsUnderscorePosition: 0,
        otmpFamilyName: ::core::ptr::null_mut::<CHAR>(),
        otmpFaceName: ::core::ptr::null_mut::<CHAR>(),
        otmpStyleName: ::core::ptr::null_mut::<CHAR>(),
        otmpFullName: ::core::ptr::null_mut::<CHAR>(),
    };
    let mut lfw: LOGFONTW = tagLOGFONTW {
        lfHeight: 0,
        lfWidth: 0,
        lfEscapement: 0,
        lfOrientation: 0,
        lfWeight: 0,
        lfItalic: 0,
        lfUnderline: 0,
        lfStrikeOut: 0,
        lfCharSet: 0,
        lfOutPrecision: 0,
        lfClipPrecision: 0,
        lfQuality: 0,
        lfPitchAndFamily: 0,
        lfFaceName: [0; 32],
    };
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut stat: GpStatus = Ok_0;
    let mut ret: ::core::ffi::c_int = 0;
    if fontFamily.is_null() || font.is_null() || (emSize as ::core::ffi::c_double) < 0.0f64 {
        return InvalidParameter;
    }
    WINE_TRACE!("%p (%s), %f, %d, %d, %p\n", fontFamily, debugstr_w(&raw const (*fontFamily).FamilyName as *const WCHAR), emSize as ::core::ffi::c_double, style, unit as ::core::ffi::c_uint, font);
    memset(
        &raw mut lfw as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<LOGFONTW>() as size_t,
    );
    stat = GdipGetFamilyName(
        fontFamily,
        &raw mut lfw.lfFaceName as *mut WCHAR,
        LANG_NEUTRAL as LANGID,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    lfw.lfHeight = -units_to_pixels(
        emSize,
        unit as GpUnit,
        (*fontFamily).dpi as REAL,
        FALSE as ::core::ffi::c_int,
    ) as LONG;
    lfw.lfWeight = (if style as ::core::ffi::c_int & FontStyleBold as ::core::ffi::c_int != 0 {
        FW_BOLD as LONG
    } else {
        FW_REGULAR as LONG
    }) as LONG;
    lfw.lfItalic = (style as ::core::ffi::c_int & FontStyleItalic as ::core::ffi::c_int) as BYTE;
    lfw.lfUnderline =
        (style as ::core::ffi::c_int & FontStyleUnderline as ::core::ffi::c_int) as BYTE;
    lfw.lfStrikeOut =
        (style as ::core::ffi::c_int & FontStyleStrikeout as ::core::ffi::c_int) as BYTE;
    lfw.lfCharSet = DEFAULT_CHARSET as BYTE;
    hfont = CreateFontIndirectW(&raw mut lfw);
    hdc = CreateCompatibleDC(0 as HDC);
    SelectObject(hdc, hfont as HGDIOBJ);
    otm.otmSize = ::core::mem::size_of::<OUTLINETEXTMETRICW>() as UINT;
    ret = GetOutlineTextMetricsW(hdc, otm.otmSize, &raw mut otm) as ::core::ffi::c_int;
    DeleteDC(hdc);
    DeleteObject(hfont as HGDIOBJ);
    if ret == 0 {
        return NotTrueTypeFont;
    }
    *font = calloc(
        1 as size_t,
        ::core::mem::size_of::<GpFont>() as size_t,
    ) as *mut GpFont;
    if (*font).is_null() {
        return OutOfMemory;
    }
    (**font).unit = unit;
    (**font).emSize = emSize;
    (**font).otm = otm;
    GdipCloneFontFamily(fontFamily as *mut GpFontFamily, &raw mut (**font).family);
    WINE_TRACE!("<-- %p\n", *font);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "system" fn GdipCreateFontFromLogfontW(hdc: HDC, logfont: *const LOGFONTW, font: *mut *mut GpFont) -> GpStatus {
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut oldfont: HFONT = core::ptr::null_mut();
    let mut otm: OUTLINETEXTMETRICW = core::mem::zeroed();
    let mut facename: [WCHAR; LF_FACESIZE as usize] = [0 as WCHAR; LF_FACESIZE as usize];
    let mut stat: GpStatus;
    let mut ret: ::core::ffi::c_int;

    WINE_TRACE!("(%p, %p, %p)\n", hdc, logfont, font);

    if hdc.is_null() || logfont.is_null() || font.is_null() {
        return InvalidParameter;
    }

    hfont = CreateFontIndirectW(logfont);
    oldfont = SelectObject(hdc, hfont as HGDIOBJ) as HFONT;
    otm.otmSize = ::core::mem::size_of::<OUTLINETEXTMETRICW>() as UINT;
    ret = GetOutlineTextMetricsW(hdc, otm.otmSize, core::ptr::addr_of_mut!(otm)) as ::core::ffi::c_int;
    GetTextFaceW(
        hdc,
        LF_FACESIZE as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(facename) as *mut WCHAR as LPWSTR,
    );
    SelectObject(hdc, oldfont as HGDIOBJ);
    DeleteObject(hfont as HGDIOBJ);

    if ret == 0 {
        return NotTrueTypeFont;
    }

    *font = calloc(
        1 as usize,
        ::core::mem::size_of::<GpFont>() as usize,
    ) as *mut GpFont;
    if (*font).is_null() {
        return OutOfMemory;
    }

    (**font).unit = UnitWorld;
    (**font).emSize = (otm.otmTextMetrics.tmHeight - otm.otmTextMetrics.tmInternalLeading) as REAL;
    (**font).otm = otm;

    stat = GdipCreateFontFamilyFromName(
        core::ptr::addr_of_mut!(facename) as *mut WCHAR,
        core::ptr::null_mut::<GpFontCollection>(),
        core::ptr::addr_of_mut!((**font).family),
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        free(*font as *mut ::core::ffi::c_void);
        *font = core::ptr::null_mut::<GpFont>();
        return NotTrueTypeFont;
    }

    WINE_TRACE!("<-- %p\n", *font);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFontFromLogfontA(
    hdc: HDC,
    lfa: *const LOGFONTA,
    font: *mut *mut GpFont,
) -> GpStatus {
    let mut lfw: LOGFONTW = core::mem::zeroed();
    WINE_TRACE!("(%p, %p, %p)\n", hdc, lfa, font);
    if lfa.is_null() || font.is_null() {
        return InvalidParameter;
    }
    memcpy(
        &raw mut lfw as *mut ::core::ffi::c_void,
        lfa as *const ::core::ffi::c_void,
        FIELD_OFFSET!(LOGFONTA, lfFaceName) as usize,
    );
    if MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        &raw const (*lfa).lfFaceName as LPCSTR,
        -(1 as ::core::ffi::c_int),
        &raw mut lfw.lfFaceName as LPWSTR,
        LF_FACESIZE,
    ) == 0
    {
        return GenericError;
    }
    return GdipCreateFontFromLogfontW(hdc, &raw mut lfw, font);
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteFont(font: *mut GpFont) -> GpStatus {
    if font.is_null() {
        return InvalidParameter;
    }
    GdipDeleteFontFamily((*font).family);
    free(font as *mut core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFontFromDC(hdc: HDC, font: *mut *mut GpFont) -> GpStatus {
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut lfw: LOGFONTW = core::mem::zeroed();

    if font.is_null() {
        return InvalidParameter;
    }

    hfont = GetCurrentObject(hdc, OBJ_FONT as UINT) as HFONT;
    if hfont.is_null() {
        return GenericError;
    }

    if GetObjectW(
        hfont as HANDLE,
        core::mem::size_of::<LOGFONTW>() as core::ffi::c_int,
        &raw mut lfw as LPVOID,
    ) == 0
    {
        return GenericError;
    }

    return GdipCreateFontFromLogfontW(hdc, &raw mut lfw, font);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFamily(font: *mut GpFont, family: *mut *mut GpFontFamily) -> GpStatus {
    WINE_TRACE!("%p %p\n", font, family);
    if !(!font.is_null() && !family.is_null()) {
        return InvalidParameter;
    }
    return GdipCloneFontFamily((*font).family, family);
}

unsafe extern "C" fn get_font_size(font: *const GpFont) -> REAL {
    (*font).emSize
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontSize(mut font: *mut GpFont, mut size: *mut REAL) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", font, size);
    if !(!font.is_null() && !size.is_null()) {
        return InvalidParameter;
    }
    *size = get_font_size(font);
    WINE_TRACE!("%s,%ld => %f\n", debugstr_w(core::ptr::addr_of_mut!((*(*font).family).FamilyName) as *mut WCHAR), (*font).otm.otmTextMetrics.tmHeight, *size as ::core::ffi::c_double);
    return Ok_0;
}

unsafe extern "C" fn get_font_style(font: *const GpFont) -> INT {
    let mut style: INT;
    if (*font).otm.otmTextMetrics.tmWeight > FW_REGULAR {
        style = FontStyleBold as INT;
    } else {
        style = FontStyleRegular as INT;
    }
    if (*font).otm.otmTextMetrics.tmItalic != 0 {
        style |= FontStyleItalic as INT;
    }
    if (*font).otm.otmTextMetrics.tmUnderlined != 0 {
        style |= FontStyleUnderline as INT;
    }
    if (*font).otm.otmTextMetrics.tmStruckOut != 0 {
        style |= FontStyleStrikeout as INT;
    }
    return style;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontStyle(font: *mut GpFont, style: *mut INT) -> GpStatus {
    WINE_TRACE!("%p %p\n", font, style);
    if !(!font.is_null() && !style.is_null()) {
        return InvalidParameter;
    }
    *style = get_font_style(font);
    WINE_TRACE!("%s,%ld => %d\n", debugstr_w(core::ptr::addr_of_mut!((*(*font).family).FamilyName) as *mut WCHAR), (*font).otm.otmTextMetrics.tmHeight, *style);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontUnit(font: *mut GpFont, unit: *mut Unit) -> GpStatus {
    if !(!font.is_null() && !unit.is_null()) {
        return InvalidParameter;
    }

    *unit = (*font).unit;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLogFontA(
    font: *mut GpFont,
    graphics: *mut GpGraphics,
    lfa: *mut LOGFONTA,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut lfw: LOGFONTW = core::mem::zeroed();

    status = GdipGetLogFontW(font, graphics, &raw mut lfw);
    if status != Ok_0 {
        return status;
    }

    memcpy(
        lfa as *mut core::ffi::c_void,
        &raw mut lfw as *const core::ffi::c_void,
        core::mem::offset_of!(LOGFONTA, lfFaceName) as usize,
    );

    if WideCharToMultiByte(
        CP_ACP as UINT,
        0,
        &raw mut lfw.lfFaceName as *mut WCHAR as LPCWSTR,
        -1,
        &raw mut (*lfa).lfFaceName as LPSTR,
        LF_FACESIZE,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    ) == 0
    {
        return GenericError;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLogFontW(
    font: *mut GpFont,
    graphics: *mut GpGraphics,
    lf: *mut LOGFONTW,
) -> GpStatus {
    let mut angle: REAL = 0.0;
    let mut rel_height: REAL = 0.0;
    let mut height: REAL = 0.0;
    let mut matrix: GpMatrix = GpMatrix { matrix: [0.0; 6] };

    if font.is_null() || graphics.is_null() || lf.is_null() {
        return InvalidParameter;
    }

    matrix = (*graphics).worldtrans;

    if (*font).unit as u32 == UnitPixel as u32 || (*font).unit as u32 == UnitWorld as u32 {
        height = units_to_pixels(
            (*font).emSize,
            (*graphics).unit,
            (*graphics).yres,
            (*graphics).printer_display,
        );
        if (*graphics).unit as u32 != UnitDisplay as u32 {
            GdipScaleMatrix(
                &raw mut matrix,
                (*graphics).scale,
                (*graphics).scale,
                MatrixOrderAppend,
            );
        }
    } else {
        if (*graphics).unit as u32 == UnitDisplay as u32 || (*graphics).unit as u32 == UnitPixel as u32 {
            height = units_to_pixels(
                (*font).emSize,
                (*font).unit as GpUnit,
                (*graphics).xres,
                (*graphics).printer_display,
            );
        } else {
            height = units_to_pixels(
                (*font).emSize,
                (*font).unit as GpUnit,
                (*graphics).yres,
                (*graphics).printer_display,
            );
        }
    }

    GdipMultiplyMatrix(
        &raw mut matrix,
        &raw mut (*graphics).gdi_transform,
        MatrixOrderAppend,
    );
    transform_properties(
        graphics,
        &raw mut matrix,
        FALSE,
        core::ptr::null_mut::<REAL>(),
        &raw mut rel_height,
        &raw mut angle,
    );
    get_log_fontW(font, graphics, lf);

    (*lf).lfHeight = -(gdip_round(height * rel_height) as LONG);
    (*lf).lfOrientation = gdip_round(
        (angle as f64 / M_PI * 1800.0f64) as REAL,
    ) as LONG;
    (*lf).lfEscapement = (*lf).lfOrientation;
    if (*lf).lfEscapement < 0 {
        (*lf).lfEscapement += 3600;
        (*lf).lfOrientation += 3600;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneFont(font: *mut GpFont, cloneFont: *mut *mut GpFont) -> GpStatus {
    if font.is_null() || cloneFont.is_null() {
        return InvalidParameter;
    }
    *cloneFont = calloc(1, core::mem::size_of::<GpFont>()) as *mut GpFont;
    if (*cloneFont).is_null() {
        return OutOfMemory;
    }
    **cloneFont = *font;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontHeight(
    font: *const GpFont,
    graphics: *const GpGraphics,
    height: *mut REAL,
) -> GpStatus {
    let mut dpi: REAL = 0.;
    let mut stat: GpStatus;
    let mut font_height: REAL = 0.;

    if font.is_null() || height.is_null() {
        return InvalidParameter;
    }

    stat = GdipGetFontHeightGivenDPI(font, (*(*font).family).dpi as REAL, &raw mut font_height);
    if stat as u32 != Ok_0 as u32 {
        return stat;
    }

    if graphics.is_null() {
        *height = font_height;
        return Ok_0;
    }

    stat = GdipGetDpiY(graphics as *mut GpGraphics, &raw mut dpi);
    if stat as u32 != Ok_0 as u32 {
        return stat;
    }

    *height = pixels_to_units(
        font_height,
        (*graphics).unit,
        dpi,
        (*graphics).printer_display,
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontHeightGivenDPI(
    font: *const GpFont,
    dpi: REAL,
    height: *mut REAL,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut style: INT = 0;
    let mut line_spacing: UINT16 = 0;
    let mut em_height: UINT16 = 0;
    let mut font_size: REAL = 0.;

    if font.is_null() || height.is_null() {
        return InvalidParameter;
    }

    font_size = units_to_pixels(
        get_font_size(font),
        (*font).unit as GpUnit,
        dpi,
        FALSE,
    );
    style = get_font_style(font);
    stat = GdipGetLineSpacing((*font).family, style, &raw mut line_spacing);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    stat = GdipGetEmHeight((*font).family, style, &raw mut em_height);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }

    *height = line_spacing as REAL * font_size / em_height as REAL;

    return Ok_0;
}
unsafe extern "system" fn is_font_installed_proc(
    elf: *const LOGFONTW,
    ntm: *const TEXTMETRICW,
    type_: DWORD,
    lParam: LPARAM,
) -> INT {
    let elfW = elf as *const ENUMLOGFONTW;
    let lf: *mut LOGFONTW = lParam as *mut LOGFONTW;

    if (type_ & (RASTER_FONTTYPE as DWORD)) != 0 {
        return 1 as INT;
    }

    *lf = *elf;
    /* replace substituted font name by a real one */
    lstrcpynW(
        core::ptr::addr_of_mut!((*lf).lfFaceName) as LPWSTR,
        core::ptr::addr_of!((*elfW).elfFullName) as LPCWSTR,
        LF_FACESIZE,
    );
    return 0 as INT;
}

unsafe extern "C" fn get_font_metrics(hdc: HDC, fm: *mut font_metrics) -> BOOL {
    let mut otm: OUTLINETEXTMETRICW = core::mem::zeroed();
    let mut tt_os2: TT_OS2_V2 = core::mem::zeroed();
    let mut tt_hori: TT_HHEA = core::mem::zeroed();
    let mut size: LONG = 0;
    let mut line_gap: UINT16 = 0;

    otm.otmSize = core::mem::size_of::<OUTLINETEXTMETRICW>() as UINT;
    if GetOutlineTextMetricsW(hdc, otm.otmSize, core::ptr::addr_of_mut!(otm)) == 0 {
        return FALSE;
    }

    (*fm).em_height = otm.otmEMSquare as UINT16;
    (*fm).dpi = GetDeviceCaps(hdc, LOGPIXELSY);

    memset(
        core::ptr::addr_of_mut!(tt_hori) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<TT_HHEA>() as usize,
    );
    if GetFontData(
        hdc,
        MS_HHEA_TAG,
        0,
        core::ptr::addr_of_mut!(tt_hori) as PVOID,
        core::mem::size_of::<TT_HHEA>() as DWORD,
    ) != GDI_ERROR as DWORD
    {
        (*fm).ascent = (GET_BE_WORD!(tt_hori.Ascender)) as UINT16;
        (*fm).descent = (-(GET_BE_WORD!(tt_hori.Descender) as ::core::ffi::c_int)) as UINT16;

        line_gap = GET_BE_WORD!(tt_hori.LineGap) as UINT16;
        (*fm).line_spacing = ((*fm).ascent as ::core::ffi::c_int
            + (*fm).descent as ::core::ffi::c_int
            + line_gap as ::core::ffi::c_int) as UINT16;

        if (*fm).ascent as ::core::ffi::c_int + (*fm).descent as ::core::ffi::c_int
            != 0
        {
            return TRUE;
        }
    }

    size = GetFontData(
        hdc,
        MS_OS2_TAG,
        0,
        core::ptr::null_mut(),
        0,
    ) as LONG;
    if size as DWORD == GDI_ERROR as DWORD {
        return FALSE;
    }

    if size as usize > core::mem::size_of::<TT_OS2_V2>() as usize {
        size = core::mem::size_of::<TT_OS2_V2>() as LONG;
    }

    memset(
        core::ptr::addr_of_mut!(tt_os2) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<TT_OS2_V2>() as usize,
    );
    if GetFontData(
        hdc,
        MS_OS2_TAG,
        0,
        core::ptr::addr_of_mut!(tt_os2) as PVOID,
        size as DWORD,
    ) != size as DWORD
    {
        return FALSE;
    }

    (*fm).ascent = GET_BE_WORD!(tt_os2.usWinAscent) as UINT16;
    (*fm).descent = GET_BE_WORD!(tt_os2.usWinDescent) as UINT16;

    if (*fm).ascent as ::core::ffi::c_int + (*fm).descent as ::core::ffi::c_int
        == 0
    {
        (*fm).ascent = GET_BE_WORD!(tt_os2.sTypoAscender) as UINT16;
        (*fm).descent = GET_BE_WORD!(tt_os2.sTypoDescender) as UINT16;
    }
    line_gap = GET_BE_WORD!(tt_os2.sTypoLineGap) as UINT16;
    (*fm).line_spacing = ((*fm).ascent as ::core::ffi::c_int
        + (*fm).descent as ::core::ffi::c_int
        + line_gap as ::core::ffi::c_int) as UINT16;

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateFontFamilyFromName(
    name: *const WCHAR,
    mut collection: *mut GpFontCollection,
    family: *mut *mut GpFontFamily,
) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();
    let mut lf: LOGFONTW = core::mem::zeroed();
    let mut status: GpStatus;
    let mut i: ::core::ffi::c_int;

    WINE_TRACE!("%s, %p %p\n", debugstr_w(name), collection, family);

    if name.is_null() || family.is_null() {
        return InvalidParameter;
    }

    if collection.is_null() {
        status = GdipNewInstalledFontCollection(core::ptr::addr_of_mut!(collection));
        if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return status;
        }
    }

    status = FontFamilyNotFound;

    hdc = CreateCompatibleDC(core::ptr::null_mut());

    if EnumFontFamiliesW(
        hdc,
        name as LPCWSTR,
        Some(
            is_font_installed_proc
                as unsafe extern "system" fn(*const LOGFONTW, *const TEXTMETRICW, DWORD, LPARAM) -> INT,
        ),
        core::ptr::addr_of_mut!(lf) as LPARAM,
    ) == 0
    {
        i = 0;
        while i < (*collection).count {
            if wcsicmp(
                core::ptr::addr_of_mut!(lf.lfFaceName) as *mut WCHAR,
                core::ptr::addr_of_mut!((**(*collection).FontFamilies.offset(i as isize)).FamilyName)
                    as *mut WCHAR,
            ) == 0
            {
                status = GdipCloneFontFamily(*(*collection).FontFamilies.offset(i as isize), family);
                WINE_TRACE!("<-- %p\n", *family);
                break;
            } else {
                i += 1;
            }
        }
    }

    DeleteDC(hdc);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneFontFamily(
    mut family: *mut GpFontFamily,
    mut clone: *mut *mut GpFontFamily,
) -> GpStatus {
    if family.is_null() || clone.is_null() {
        return InvalidParameter;
    }
    WINE_TRACE!("%p (%s), %p\n", family, debugstr_w(core::ptr::addr_of_mut!((*family).FamilyName) as *mut WCHAR), clone);

    *clone = family;

    if (*family).installed == 0 {
        InterlockedIncrement(core::ptr::addr_of_mut!((*family).ref_) as *mut core::ffi::c_long);
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFamilyName(
    family: *const GpFontFamily,
    name: *mut WCHAR,
    language: LANGID,
) -> GpStatus {
    static mut lang_fixme: i32 = 0;

    TRACE!("%p, %p, %d\n", family, name, language as i32);

    if family.is_null() {
        return InvalidParameter;
    }

    if name.is_null() {
        return Ok_0;
    }

    if language as i32 != LANG_NEUTRAL as INT && {
        let fresh15 = lang_fixme;
        lang_fixme = lang_fixme + 1;
        fresh15 == 0
    } {
        FIXME!("No support for handling of multiple languages!\n");
    }

    lstrcpynW(
        name,
        core::ptr::addr_of!((*family).FamilyName) as LPCWSTR,
        LF_FACESIZE,
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteFontFamily(FontFamily: *mut GpFontFamily) -> GpStatus {
    if FontFamily.is_null() {
        return InvalidParameter;
    }
    if (*FontFamily).installed == 0
        && InterlockedDecrement(
            core::ptr::addr_of_mut!((*FontFamily).ref_) as *mut core::ffi::c_long,
        ) == 0
    {
        free(FontFamily as *mut core::ffi::c_void);
    }
    Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCellAscent(
    family: *const GpFontFamily,
    style: INT,
    CellAscent: *mut UINT16,
) -> GpStatus {
    if !(!family.is_null() && !CellAscent.is_null()) {
        return InvalidParameter;
    }

    *CellAscent = (*family).ascent;

    TRACE!(
        "%s => %u\n",
        debugstr_w(core::ptr::addr_of!((*family).FamilyName) as *const WCHAR),
        *CellAscent as INT
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetCellDescent(
    family: *const GpFontFamily,
    style: INT,
    CellDescent: *mut UINT16,
) -> GpStatus {
    TRACE!("(%p, %d, %p)\n", family, style, CellDescent);

    if !(!family.is_null() && !CellDescent.is_null()) {
        return InvalidParameter;
    }

    *CellDescent = (*family).descent;

    TRACE!(
        "%s => %u\n",
        debugstr_w(core::ptr::addr_of!((*family).FamilyName) as *const WCHAR),
        *CellDescent as u32
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetEmHeight(
    family: *const GpFontFamily,
    style: INT,
    EmHeight: *mut UINT16,
) -> GpStatus {
    if !(!family.is_null() && !EmHeight.is_null()) {
        return InvalidParameter;
    }

    *EmHeight = (*family).em_height;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineSpacing(
    family: *const GpFontFamily,
    style: INT,
    LineSpacing: *mut UINT16,
) -> GpStatus {
    TRACE!("%p, %d, %p\n", family, style, LineSpacing);
    if !(!family.is_null() && !LineSpacing.is_null()) {
        return InvalidParameter;
    }
    if style != 0 {
        FIXME!("ignoring style\n");
    }
    *LineSpacing = (*family).line_spacing;
    TRACE!(
        "%s => %u\n",
        debugstr_w(core::ptr::addr_of!((*family).FamilyName) as *const WCHAR),
        *LineSpacing as core::ffi::c_int
    );
    return Ok_0;
}

unsafe extern "system" fn font_has_style_proc(
    elf: *const LOGFONTW,
    ntm: *const TEXTMETRICW,
    type_0: DWORD,
    lParam: LPARAM,
) -> INT {
    let mut fontstyle: INT = FontStyleRegular as INT;

    if ntm.is_null() {
        return 1 as INT;
    }

    if (*ntm).tmWeight >= (FW_BOLD as i32) {
        fontstyle |= FontStyleBold as INT;
    }
    if (*ntm).tmItalic != 0 {
        fontstyle |= FontStyleItalic as INT;
    }
    if (*ntm).tmUnderlined != 0 {
        fontstyle |= FontStyleUnderline as INT;
    }
    if (*ntm).tmStruckOut != 0 {
        fontstyle |= FontStyleStrikeout as INT;
    }

    return (lParam as INT != fontstyle) as INT;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsStyleAvailable(
    family: *const GpFontFamily,
    style: INT,
    IsStyleAvailable: *mut BOOL,
) -> GpStatus {
    let mut hdc: HDC = core::ptr::null_mut();

    if !(!family.is_null() && !IsStyleAvailable.is_null()) {
        return InvalidParameter;
    }

    *IsStyleAvailable = FALSE;

    hdc = CreateCompatibleDC(core::ptr::null_mut());

    if EnumFontFamiliesW(
        hdc,
        core::ptr::addr_of!((*family).FamilyName) as LPCWSTR,
        Some(
            font_has_style_proc
                as unsafe extern "system" fn(*const LOGFONTW, *const TEXTMETRICW, DWORD, LPARAM) -> INT,
        ),
        style as LPARAM,
    ) == 0
    {
        *IsStyleAvailable = TRUE;
    }

    DeleteDC(hdc);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetGenericFontFamilyMonospace(nativeFamily: *mut *mut GpFontFamily) -> GpStatus {
    let mut stat: GpStatus;

    if nativeFamily.is_null() {
        return InvalidParameter;
    }

    stat = GdipCreateFontFamilyFromName(RUSTCONV_WSTR_B128C529D488.as_ptr(), core::ptr::null_mut(), nativeFamily);

    if stat == FontFamilyNotFound {
        stat = GdipCreateFontFamilyFromName(RUSTCONV_WSTR_63E2C1D1BD0B.as_ptr(), core::ptr::null_mut(), nativeFamily);
    }

    if stat == FontFamilyNotFound {
        stat = GdipCreateFontFamilyFromName(RUSTCONV_WSTR_3778D0351AEC.as_ptr(), core::ptr::null_mut(), nativeFamily);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetGenericFontFamilySerif(nativeFamily: *mut *mut GpFontFamily) -> GpStatus {
    let mut stat: GpStatus;

    if nativeFamily.is_null() {
        return InvalidParameter;
    }

    stat = GdipCreateFontFamilyFromName(RUSTCONV_WSTR_EAA244502482.as_ptr(), core::ptr::null_mut(), nativeFamily);

    if stat == FontFamilyNotFound {
        stat = GdipCreateFontFamilyFromName(RUSTCONV_WSTR_0B8366C74D50.as_ptr(), core::ptr::null_mut(), nativeFamily);
    }

    if stat == FontFamilyNotFound {
        stat = GdipGetGenericFontFamilySansSerif(nativeFamily);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetGenericFontFamilySansSerif(
    mut nativeFamily: *mut *mut GpFontFamily,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    TRACE!("(%p)\n", nativeFamily);
    if nativeFamily.is_null() {
        return InvalidParameter;
    }
    stat = GdipCreateFontFamilyFromName(
        RUSTCONV_WSTR_94765B5D5F7E.as_ptr(),
        core::ptr::null_mut(),
        nativeFamily,
    );
    if stat as u32 == FontFamilyNotFound as u32 {
        stat = GdipCreateFontFamilyFromName(
            RUSTCONV_WSTR_69BE2E3F4A5C.as_ptr(),
            core::ptr::null_mut(),
            nativeFamily,
        );
    }
    if stat as u32 == FontFamilyNotFound as u32 {
        stat = GdipCreateFontFamilyFromName(
            RUSTCONV_WSTR_CD8397DE2CFB.as_ptr(),
            core::ptr::null_mut(),
            nativeFamily,
        );
    }
    if stat as u32 == FontFamilyNotFound as u32 {
        stat = GdipCreateFontFamilyFromName(
            RUSTCONV_WSTR_3FF4DA2ECE99.as_ptr(),
            core::ptr::null_mut(),
            nativeFamily,
        );
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipNewPrivateFontCollection(
    fontCollection: *mut *mut GpFontCollection,
) -> GpStatus {
    if fontCollection.is_null() {
        return InvalidParameter;
    }
    *fontCollection = calloc(
        1 as usize,
        core::mem::size_of::<GpFontCollection>(),
    ) as *mut GpFontCollection;
    if (*fontCollection).is_null() {
        return OutOfMemory;
    }
    (**fontCollection).FontFamilies = core::ptr::null_mut();
    (**fontCollection).count = 0 as INT;
    (**fontCollection).allocated = 0 as INT;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeletePrivateFontCollection(
    fontCollection: *mut *mut GpFontCollection,
) -> GpStatus {
    let mut i: INT;
    if fontCollection.is_null() {
        return InvalidParameter;
    }
    i = 0;
    while i < (**fontCollection).count {
        GdipDeleteFontFamily(*(**fontCollection).FontFamilies.offset(i as isize));
        i += 1;
    }
    free((**fontCollection).FontFamilies as *mut core::ffi::c_void);
    free(*fontCollection as *mut core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPrivateAddFontFile(
    mut collection: *mut GpFontCollection,
    mut name: *const WCHAR,
) -> GpStatus {
    let mut file: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut mapping: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut size: LARGE_INTEGER = _LARGE_INTEGER {
        __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
            HighPart: 0,
        },
    };
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut status: GpStatus = Ok_0;
    WINE_TRACE!("%p, %s\n", collection, debugstr_w(name));
    if collection.is_null() || name.is_null() {
        return InvalidParameter;
    }
    file = CreateFileW(
        name as LPCWSTR,
        GENERIC_READ as DWORD,
        FILE_SHARE_READ as DWORD,
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        OPEN_EXISTING as DWORD,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        return InvalidParameter;
    }
    if GetFileSizeEx(file, core::ptr::addr_of_mut!(size)) == 0 || size.u.HighPart != 0 {
        CloseHandle(file);
        return InvalidParameter;
    }
    mapping = CreateFileMappingW(
        file,
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        PAGE_READONLY as DWORD,
        0 as DWORD,
        0 as DWORD,
        ::core::ptr::null::<WCHAR>(),
    );
    CloseHandle(file);
    if mapping.is_null() {
        return InvalidParameter;
    }
    mem = MapViewOfFile(
        mapping,
        FILE_MAP_READ as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as SIZE_T,
    ) as *mut ::core::ffi::c_void;
    CloseHandle(mapping);
    if mem.is_null() {
        return InvalidParameter;
    }
    status = GdipPrivateAddMemoryFont(collection, mem, size.u.LowPart as INT);
    UnmapViewOfFile(mem as LPCVOID);
    return status;
}

unsafe extern "C" fn get_mac_code_page(name: *const tt_name_record) -> WORD {
    let mut encoding_id: WORD = GET_BE_WORD!((*name).encoding_id);
    if encoding_id as ::core::ffi::c_int == TT_MAC_ID_SIMPLIFIED_CHINESE {
        return 10008 as WORD;
    }
    return (10000 + encoding_id as ::core::ffi::c_int) as WORD;
}

unsafe extern "C" fn match_name_table_language(
    name: *const tt_name_record,
    lang: LANGID,
) -> ::core::ffi::c_int {
    let mut name_lang: LANGID = 0;

    match GET_BE_WORD!((*name).platform_id) as INT {
        TT_PLATFORM_MICROSOFT => {
            match GET_BE_WORD!((*name).encoding_id) as INT {
                TT_MS_ID_UNICODE_CS | TT_MS_ID_SYMBOL_CS => {
                    name_lang = GET_BE_WORD!((*name).language_id);
                }
                _ => {
                    return 0;
                }
            }
        }
        TT_PLATFORM_MACINTOSH => {
            if IsValidCodePage(get_mac_code_page(name) as UINT) == 0 {
                return 0;
            }
            name_lang = GET_BE_WORD!((*name).language_id);
            if name_lang as usize >= ARRAY_SIZE!(mac_langid_table) as usize {
                return 0;
            }
            name_lang = mac_langid_table[name_lang as usize];
        }
        TT_PLATFORM_APPLE_UNICODE => {
            match GET_BE_WORD!((*name).encoding_id) as INT {
                TT_APPLE_ID_DEFAULT | TT_APPLE_ID_ISO_10646 | TT_APPLE_ID_UNICODE_2_0 => {
                    name_lang = GET_BE_WORD!((*name).language_id);
                    if name_lang as usize >= ARRAY_SIZE!(mac_langid_table) as usize {
                        return 0;
                    }
                    name_lang = mac_langid_table[name_lang as usize];
                }
                _ => {
                    return 0;
                }
            }
        }
        _ => {
            return 0;
        }
    }

    if name_lang == lang {
        return 3;
    }
    if PRIMARYLANGID!(name_lang) == PRIMARYLANGID!(lang) {
        return 2;
    }
    if name_lang == MAKELANGID!(LANG_ENGLISH, SUBLANG_DEFAULT) {
        return 1;
    }
    return 0;
}

unsafe extern "C" fn copy_name_table_string(name: *const tt_name_record, data: *const BYTE) -> *mut WCHAR {
    let name_len: WORD = GET_BE_WORD!((*name).length);
    let mut codepage: WORD = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut len: ::core::ffi::c_int = 0;
    let platform: WORD = GET_BE_WORD!((*name).platform_id);
    if platform as INT == TT_PLATFORM_APPLE_UNICODE || platform as INT == TT_PLATFORM_MICROSOFT {
        ret = malloc(
            (((name_len as ::core::ffi::c_int / 2 + 1) as size_t))
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        len = 0;
        while len < name_len as ::core::ffi::c_int / 2 {
            *ret.offset(len as isize) = ((*data.offset((len * 2) as isize)
                as ::core::ffi::c_int)
                << 8
                | *data.offset((len * 2 + 1) as isize)
                    as ::core::ffi::c_int) as WCHAR;
            len += 1;
        }
        *ret.offset(len as isize) = 0 as WCHAR;
        return ret;
    } else if platform as INT == TT_PLATFORM_MACINTOSH {
        codepage = get_mac_code_page(name);
        len = MultiByteToWideChar(
            codepage as UINT,
            0 as DWORD,
            data as *mut ::core::ffi::c_char as LPCSTR,
            name_len as ::core::ffi::c_int,
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) + 1;
        if len == 0 {
            return core::ptr::null_mut::<WCHAR>();
        }
        ret = malloc(
            (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        len = MultiByteToWideChar(
            codepage as UINT,
            0 as DWORD,
            data as *mut ::core::ffi::c_char as LPCSTR,
            name_len as ::core::ffi::c_int,
            ret as LPWSTR,
            len - 1,
        );
        *ret.offset(len as isize) = 0 as WCHAR;
        return ret;
    }
    return core::ptr::null_mut::<WCHAR>();
}

unsafe extern "C" fn load_ttf_name_id(
    mem: *const BYTE,
    size: DWORD_PTR,
    id: DWORD,
) -> *mut WCHAR {
    static platform_id_table: [WORD; 3] = [
        TT_PLATFORM_MICROSOFT as WORD,
        TT_PLATFORM_MACINTOSH as WORD,
        TT_PLATFORM_APPLE_UNICODE as WORD,
    ];
    let lang: LANGID = GetSystemDefaultLangID();
    let mut header: *const tt_header = core::ptr::null();
    let mut name_table: *const tt_name_table = core::ptr::null();
    let mut name_record_table: *const tt_name_record = core::ptr::null();
    let mut name_record: *const tt_name_record = core::ptr::null();
    let mut pos: DWORD = 0;
    let mut ofs: DWORD = 0 as DWORD;
    let mut count: DWORD = 0;
    let mut i: core::ffi::c_int = 0;
    let mut j: core::ffi::c_int = 0;
    let mut res: core::ffi::c_int = 0;
    let mut best_lang: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut best_index: core::ffi::c_int = -(1 as core::ffi::c_int);

    if (core::mem::size_of::<tt_header>() as DWORD_PTR) > size {
        return core::ptr::null_mut();
    }
    header = mem as *const tt_header;
    count = GET_BE_WORD!((*header).tables_no) as DWORD;

    if GET_BE_DWORD!((*header).version) != TT_HEADER_VERSION_1 as LONG
        && GET_BE_DWORD!((*header).version) != TT_HEADER_VERSION_CFF as LONG
    {
        return core::ptr::null_mut();
    }

    pos = core::mem::size_of::<tt_header>() as DWORD;
    i = 0 as core::ffi::c_int;
    while (i as DWORD) < count {
        let table_directory: *const tt_table_directory =
            mem.add(pos as usize) as *const tt_table_directory;
        pos = pos.wrapping_add(core::mem::size_of::<tt_table_directory>() as DWORD);
        if memcmp(
            core::ptr::addr_of!((*table_directory).tag) as *const core::ffi::c_void,
            b"name\0".as_ptr() as *const core::ffi::c_void,
            4 as usize,
        ) == 0 as core::ffi::c_int
        {
            ofs = GET_BE_DWORD!((*table_directory).offset) as DWORD;
            break;
        }
        i += 1;
    }
    if (i as DWORD) >= count {
        return core::ptr::null_mut();
    }

    if (ofs as DWORD_PTR) >= size {
        return core::ptr::null_mut();
    }
    pos = ofs.wrapping_add(core::mem::size_of::<tt_name_table>() as DWORD);
    if (pos as DWORD_PTR) > size {
        return core::ptr::null_mut();
    }
    name_table = mem.add(ofs as usize) as *const tt_name_table;
    name_record_table = mem.add(pos as usize) as *const tt_name_record;
    count = GET_BE_WORD!((*name_table).count) as DWORD;
    if (GET_BE_WORD!((*name_table).string_offset) as DWORD_PTR) >= size.wrapping_sub(ofs as DWORD_PTR)
    {
        return core::ptr::null_mut();
    }
    ofs = ofs.wrapping_add(GET_BE_WORD!((*name_table).string_offset) as DWORD);

    i = 0 as core::ffi::c_int;
    while (i as usize) < ARRAY_SIZE!(platform_id_table) as usize {
        j = 0 as core::ffi::c_int;
        while (j as DWORD) < count {
            name_record = name_record_table.offset(j as isize);
            if ((name_record as *const BYTE).offset_from(mem) as DWORD_PTR) > size {
                return core::ptr::null_mut();
            }

            if GET_BE_WORD!((*name_record).platform_id) as core::ffi::c_int
                == platform_id_table[i as usize] as core::ffi::c_int
            {
                if GET_BE_WORD!((*name_record).name_id) as DWORD == id {
                    if GET_BE_WORD!((*name_record).offset) as DWORD_PTR
                        >= size.wrapping_sub(ofs as DWORD_PTR)
                    {
                        return core::ptr::null_mut();
                    }
                    if GET_BE_WORD!((*name_record).length) as DWORD_PTR
                        > size
                            .wrapping_sub(ofs as DWORD_PTR)
                            .wrapping_sub(GET_BE_WORD!((*name_record).offset) as DWORD_PTR)
                    {
                        return core::ptr::null_mut();
                    }

                    res = match_name_table_language(name_record, lang);
                    if res > best_lang {
                        best_lang = res;
                        best_index = j;
                    }
                }
            }
            j += 1;
        }

        if best_index != -(1 as core::ffi::c_int) {
            break;
        }
        i += 1;
    }

    if best_lang != 0 {
        let mut ret: *mut WCHAR = core::ptr::null_mut();
        name_record = (name_table.add(1 as usize) as *const tt_name_record)
            .offset(best_index as isize);
        ret = copy_name_table_string(
            name_record,
            mem.add(ofs as usize)
                .add(GET_BE_WORD!((*name_record).offset) as usize),
        );
        WINE_TRACE!("name %u found platform %u lang %04x %s\n", GET_BE_WORD!((*name_record).name_id) as core::ffi::c_int, GET_BE_WORD!((*name_record).platform_id) as core::ffi::c_int, GET_BE_WORD!((*name_record).language_id) as core::ffi::c_int, debugstr_w(ret));
        return ret;
    }
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn GdipPrivateAddMemoryFont(
    fontCollection: *mut GpFontCollection,
    memory: *const ::core::ffi::c_void,
    length: INT,
) -> GpStatus {
    let mut name: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut count: DWORD = 0;
    let mut font: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut ret: GpStatus = Ok_0;
    WINE_TRACE!("%p, %p, %d\n", fontCollection, memory, length);
    if fontCollection.is_null() || memory.is_null() || length == 0 {
        return InvalidParameter;
    }
    name = load_ttf_name_id(
        memory as *const BYTE,
        length as DWORD_PTR,
        NAME_ID_FULL_FONT_NAME as DWORD,
    );
    if name.is_null() {
        return OutOfMemory;
    }
    font = AddFontMemResourceEx(
        memory as PVOID,
        length as DWORD,
        core::ptr::null_mut(),
        &raw mut count,
    );
    WINE_TRACE!("%s: %p/%lu\n", debugstr_w(name), font, count);
    if font.is_null() || count == 0 {
        ret = InvalidParameter;
    } else {
        let mut param: add_font_param = add_font_param {
            collection: ::core::ptr::null_mut::<GpFontCollection>(),
            is_system: 0,
            stat: Ok_0,
            hdc: ::core::ptr::null_mut::<HDC__>(),
        };
        let mut lfw: LOGFONTW = tagLOGFONTW {
            lfHeight: 0,
            lfWidth: 0,
            lfEscapement: 0,
            lfOrientation: 0,
            lfWeight: 0,
            lfItalic: 0,
            lfUnderline: 0,
            lfStrikeOut: 0,
            lfCharSet: 0,
            lfOutPrecision: 0,
            lfClipPrecision: 0,
            lfQuality: 0,
            lfPitchAndFamily: 0,
            lfFaceName: [0; 32],
        };
        param.hdc = CreateCompatibleDC(core::ptr::null_mut());
        if lstrlenW(name as LPCWSTR) > LF_FACESIZE - 1 {
            *name.offset((LF_FACESIZE - 1) as isize) =
                0 as WCHAR;
        }
        lfw.lfCharSet = DEFAULT_CHARSET as BYTE;
        lstrcpyW(&raw mut lfw.lfFaceName as LPWSTR, name as LPCWSTR);
        lfw.lfPitchAndFamily = 0 as BYTE;
        param.collection = fontCollection;
        param.is_system = FALSE as BOOL;
        if EnumFontFamiliesExW(
            param.hdc,
            &raw mut lfw,
            Some(
                add_font_proc
                    as unsafe extern "system" fn(
                        *const LOGFONTW,
                        *const TEXTMETRICW,
                        DWORD,
                        LPARAM,
                    ) -> INT,
            ),
            &raw mut param as LPARAM,
            0 as DWORD,
        ) == 0
        {
            ret = param.stat;
        }
        DeleteDC(param.hdc);
    }
    free(name as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontCollectionFamilyCount(
    fontCollection: *mut GpFontCollection,
    numFound: *mut INT,
) -> GpStatus {
    if !(!fontCollection.is_null() && !numFound.is_null()) {
        return InvalidParameter;
    }
    *numFound = (*fontCollection).count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetFontCollectionFamilyList(
    mut fontCollection: *mut GpFontCollection,
    mut numSought: INT,
    mut gpfamilies: *mut *mut GpFontFamily,
    mut numFound: *mut INT,
) -> GpStatus {
    let mut i: INT = 0;
    WINE_TRACE!("%p, %d, %p, %p\n", fontCollection, numSought, gpfamilies, numFound);
    if !(!fontCollection.is_null() && !gpfamilies.is_null() && !numFound.is_null()) {
        return InvalidParameter;
    }
    memset(
        gpfamilies as *mut ::core::ffi::c_void,
        0,
        (::core::mem::size_of::<*mut GpFontFamily>() as usize).wrapping_mul(numSought as usize),
    );
    i = 0;
    while i < numSought && i < (*fontCollection).count {
        let ref mut fresh18 = *gpfamilies.offset(i as isize);
        *fresh18 = *(*fontCollection).FontFamilies.offset(i as isize);
        i += 1;
    }
    *numFound = i;
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn free_installed_fonts() {
    let mut i: INT = 0;
    while i < installedFontCollection.count {
        free(*installedFontCollection.FontFamilies.offset(i as isize) as *mut core::ffi::c_void);
        i += 1;
    }
    free(installedFontCollection.FontFamilies as *mut core::ffi::c_void);

    installedFontCollection.FontFamilies = core::ptr::null_mut();
    installedFontCollection.allocated = 0;
}
unsafe extern "system" fn add_font_proc(
    lfw: *const LOGFONTW,
    ntm: *const TEXTMETRICW,
    type_: DWORD,
    lParam: LPARAM,
) -> INT {
    let param: *mut add_font_param = lParam as *mut add_font_param;
    let fonts: *mut GpFontCollection = (*param).collection;
    let mut family: *mut GpFontFamily = core::ptr::null_mut();
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut old_hfont: HFONT = core::ptr::null_mut();
    let mut fm: font_metrics = font_metrics {
        facename: [0; 32],
        em_height: 0,
        ascent: 0,
        descent: 0,
        line_spacing: 0,
        dpi: 0,
    };
    let mut i: INT;

    (*param).stat = Ok_0;

    if type_ == RASTER_FONTTYPE as DWORD {
        return 1 as INT;
    }

    /* skip rotated fonts */
    if (*lfw).lfFaceName[0 as usize] as i32 == '@' as i32 {
        return 1 as INT;
    }

    if (*fonts).count != 0
        && wcsicmp(
            core::ptr::addr_of!((*lfw).lfFaceName) as *const wchar_t,
            core::ptr::addr_of_mut!(
                (**(*fonts)
                    .FontFamilies
                    .offset(((*fonts).count - 1) as isize))
                .FamilyName
            ) as *mut WCHAR,
        ) == 0
    {
        return 1 as INT;
    }

    if (*fonts).allocated == (*fonts).count {
        let new_alloc_count: INT = (*fonts).allocated + 50 as INT;
        let new_family_list: *mut *mut GpFontFamily = malloc(
            (new_alloc_count as usize).wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>()),
        ) as *mut *mut GpFontFamily;

        if new_family_list.is_null() {
            (*param).stat = OutOfMemory;
            return 0 as INT;
        }

        memcpy(
            new_family_list as *mut core::ffi::c_void,
            (*fonts).FontFamilies as *const core::ffi::c_void,
            ((*fonts).count as usize).wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>()),
        );
        free((*fonts).FontFamilies as *mut core::ffi::c_void);
        (*fonts).FontFamilies = new_family_list;
        (*fonts).allocated = new_alloc_count;
    }

    family = malloc(core::mem::size_of::<GpFontFamily>()) as *mut GpFontFamily;
    if family.is_null() {
        if (*param).is_system != 0 {
            return 1 as INT;
        }

        (*param).stat = OutOfMemory;
        return 0 as INT;
    }

    /* skip duplicates */
    i = 0 as INT;
    while i < (*fonts).count {
        if wcsicmp(
            core::ptr::addr_of!((*lfw).lfFaceName) as *const wchar_t,
            core::ptr::addr_of_mut!((**(*fonts).FontFamilies.offset(i as isize)).FamilyName)
                as *mut WCHAR,
        ) == 0
        {
            free(family as *mut core::ffi::c_void);
            return 1 as INT;
        }
        i += 1;
    }

    hfont = CreateFontIndirectW(lfw);
    old_hfont = SelectObject((*param).hdc, hfont as HGDIOBJ) as HFONT;

    if get_font_metrics((*param).hdc, core::ptr::addr_of_mut!(fm)) == 0 {
        SelectObject((*param).hdc, old_hfont as HGDIOBJ);
        DeleteObject(hfont as HGDIOBJ);

        free(family as *mut core::ffi::c_void);
        (*param).stat = OutOfMemory;
        return 0 as INT;
    }

    SelectObject((*param).hdc, old_hfont as HGDIOBJ);
    DeleteObject(hfont as HGDIOBJ);

    (*family).em_height = fm.em_height;
    (*family).ascent = fm.ascent;
    (*family).descent = fm.descent;
    (*family).line_spacing = fm.line_spacing;
    (*family).dpi = fm.dpi;
    (*family).installed = (*param).is_system;
    (*family).ref_ = 1 as LONG;

    lstrcpyW(
        core::ptr::addr_of_mut!((*family).FamilyName) as LPWSTR,
        core::ptr::addr_of!((*lfw).lfFaceName) as LPCWSTR,
    );

    let fresh16 = (*fonts).count;
    (*fonts).count = (*fonts).count + 1;
    *(*fonts).FontFamilies.offset(fresh16 as isize) = family;

    return 1 as INT;
}

#[no_mangle]
pub unsafe extern "system" fn GdipNewInstalledFontCollection(
    fontCollection: *mut *mut GpFontCollection,
) -> GpStatus {
    if fontCollection.is_null() {
        return InvalidParameter;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(font_cs));
    if installedFontCollection.count == 0 {
        let mut param: add_font_param = core::mem::zeroed();
        let mut lfw: LOGFONTW = core::mem::zeroed();

        param.hdc = CreateCompatibleDC(core::ptr::null_mut());

        lfw.lfCharSet = DEFAULT_CHARSET as BYTE;
        lfw.lfFaceName[0 as usize] = 0;
        lfw.lfPitchAndFamily = 0;

        param.collection = core::ptr::addr_of_mut!(installedFontCollection);
        param.is_system = TRUE;
        if EnumFontFamiliesExW(
            param.hdc,
            core::ptr::addr_of_mut!(lfw),
            Some(add_font_proc),
            core::ptr::addr_of_mut!(param) as LPARAM,
            0,
        ) == 0
        {
            free_installed_fonts();
            DeleteDC(param.hdc);
            LeaveCriticalSection(core::ptr::addr_of_mut!(font_cs));
            return param.stat;
        }

        DeleteDC(param.hdc);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(font_cs));

    *fontCollection = core::ptr::addr_of_mut!(installedFontCollection);

    return Ok_0;
}

// font.c declares these TrueType table images inside #include "pshpack2.h" and reads them
// from the font file by sizeof; sizes are the C's, measured with clang under pack(2).
const _: () = assert!(core::mem::size_of::<TT_HHEA>() == 36);
const _: () = assert!(core::mem::size_of::<TT_OS2_V2>() == 96);
