//! usp10-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_double, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
// <stdint.h>/<stddef.h> names: no island allowlists those headers (ddraw used 26 of them).
// Fixed-width, so identical on every target; an island that does carry one shadows nothing
// (a glob import never conflicts with an item the prelude defines).
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type ptrdiff_t = isize;
pub use core::ptr::{addr_of, addr_of_mut};

// ================= debug ======================================================================
// The wine/debug.h channel (TRACE/ERR/WARN/FIXME): wine's own flag test on the default
// channel, then ros_dbg_log -- win32macros-rust's WINE_*! macros, which expand HERE (the
// channel storage and the ros_dbg_log extern are this crate's; `port resolve` writes them).
// MACROS, never out-of-line fns: an out-of-line wrapper is an optimization barrier that
// uncloaks latent ABI mismatches into ud2 (field manual §9.65).
#[macro_export] macro_rules! TRACE { ($($arg:tt)*) => { win32macros_rust::WINE_TRACE!($($arg)*) }; }
#[macro_export] macro_rules! ERR   { ($($arg:tt)*) => { win32macros_rust::WINE_ERR!($($arg)*) }; }
#[macro_export] macro_rules! WARN  { ($($arg:tt)*) => { win32macros_rust::WINE_WARN!($($arg)*) }; }
#[macro_export] macro_rules! FIXME { ($($arg:tt)*) => { win32macros_rust::WINE_FIXME!($($arg)*) }; }
pub use crate::{ERR, FIXME, TRACE, WARN};
// A Wine module's ReactOS-only TUs use reactos/debug.h too (crypt32's unixlib.c:
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS no-ops as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::WINE_UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= CRT ========================================================================
// NEVER hand-write memcpy/memset/memmove/memcmp in Rust: LLVM folds any byte-copy loop back into
// a call to the function itself → infinite self-recursion → silent hang. Import them (AGENTS.md).
extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

// bindgen does not emit NULL (a macro) nor NT_SUCCESS (an inline).
pub const NULL: *mut c_void = core::ptr::null_mut();
#[inline(always)]
pub fn NT_SUCCESS(s: NTSTATUS) -> bool {
    s >= 0
}
// Translations reach for the C MACRO forms too (`NT_SUCCESS!(st)`, `CONTAINING_RECORD!(p, T, f)`)
// and a fresh crate otherwise starts with `cannot find macro` in every module that walks a list.
// Address arithmetic, so neither needs an `unsafe` context of its own.
#[macro_export] macro_rules! NT_SUCCESS { ($s:expr) => { (($s) as i32) >= 0 }; }
#[macro_export] macro_rules! CONTAINING_RECORD {
    // An indexed member (`Tail.Overlay.DriverContext[0]`): offsetof the array plus the
    // element stride, as clang folds it -- offset_of! refuses an index.
    ($addr:expr, $ty:ty, $($field:ident).+ [ $idx:expr ] $(,)?) => {{
        const fn __elem<T, const N: usize>(_: *const [T; N]) -> usize {
            core::mem::size_of::<T>()
        }
        let slot = core::mem::MaybeUninit::<$ty>::uninit();
        let stride = __elem(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($field).+) });
        (($addr) as usize - (core::mem::offset_of!($ty, $($field).+) + ($idx) as usize * stride))
            as *mut $ty
    }};
    // C's field argument is a member PATH (`Tail.Overlay.ListEntry`), and the model
    // often leaves a trailing comma after a multi-line call.
    ($addr:expr, $ty:ty, $($field:ident).+ $(,)?) => {
        (($addr) as usize - core::mem::offset_of!($ty, $($field).+)) as *mut $ty
    };
}
pub use crate::{CONTAINING_RECORD, NT_SUCCESS};
// The Win32 header macros, ported once in win32macros-rust, not per module.
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const SCRIPT_JUSTIFY_ARABIC_ALEF: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_ALEF; // island enum // gen:072fd11b1f40
pub const SCRIPT_JUSTIFY_ARABIC_BA: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_BA; // island enum // gen:6019dc0244db
pub const SCRIPT_JUSTIFY_ARABIC_BARA: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_BARA; // island enum // gen:f9ebee28a3b6
pub const SCRIPT_JUSTIFY_ARABIC_BLANK: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_BLANK; // island enum // gen:5daa46b76ff0
pub const SCRIPT_JUSTIFY_ARABIC_HA: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_HA; // island enum // gen:ed9b1f87cd6b
pub const SCRIPT_JUSTIFY_ARABIC_KASHIDA: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_KASHIDA; // island enum // gen:247f4d79dd84
pub const SCRIPT_JUSTIFY_ARABIC_NORMAL: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_NORMAL; // island enum // gen:177f19fafb72
pub const SCRIPT_JUSTIFY_ARABIC_RA: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_RA; // island enum // gen:6273fc729e00
pub const SCRIPT_JUSTIFY_ARABIC_SEEN: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_SEEN; // island enum // gen:e61fa96092cc
pub const SCRIPT_JUSTIFY_ARABIC_SEEN_M: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_ARABIC_SEEN_M; // island enum // gen:998e51e0767a
pub const SCRIPT_JUSTIFY_BLANK: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_BLANK; // island enum // gen:cd5327f6f62f
pub const SCRIPT_JUSTIFY_CHARACTER: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_CHARACTER; // island enum // gen:768a60195d04
pub const SCRIPT_JUSTIFY_NONE: tag_SCRIPT_JUSTIFY = tag_SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_NONE; // island enum // gen:62ca62e8002f
pub const Script_Arabic: usp10_script = usp10_script_Script_Arabic; // island enum // gen:b29a4527e2d2
pub const Script_Arabic_Numeric: usp10_script = usp10_script_Script_Arabic_Numeric; // island enum // gen:4192aea8de41
pub const Script_Armenian: usp10_script = usp10_script_Script_Armenian; // island enum // gen:f47442f3c05a
pub const Script_Bengali: usp10_script = usp10_script_Script_Bengali; // island enum // gen:92f4bcd98cc1
pub const Script_Bengali_Currency: usp10_script = usp10_script_Script_Bengali_Currency; // island enum // gen:9a16009d57c0
pub const Script_Bengali_Numeric: usp10_script = usp10_script_Script_Bengali_Numeric; // island enum // gen:a293f52052d8
pub const Script_Bopomofo: usp10_script = usp10_script_Script_Bopomofo; // island enum // gen:97db4f54c2c4
pub const Script_Braille: usp10_script = usp10_script_Script_Braille; // island enum // gen:6d962114a6f9
pub const Script_CJK_Han: usp10_script = usp10_script_Script_CJK_Han; // island enum // gen:6286f742cdc5
pub const Script_CR: usp10_script = usp10_script_Script_CR; // island enum // gen:dbde006d8256
pub const Script_Canadian: usp10_script = usp10_script_Script_Canadian; // island enum // gen:3cc4b17f9551
pub const Script_Cherokee: usp10_script = usp10_script_Script_Cherokee; // island enum // gen:f536c3d15541
pub const Script_Control: usp10_script = usp10_script_Script_Control; // island enum // gen:884ac264b64f
pub const Script_Cyrillic: usp10_script = usp10_script_Script_Cyrillic; // island enum // gen:9892a553e7cf
pub const Script_Deseret: usp10_script = usp10_script_Script_Deseret; // island enum // gen:766dea60d68b
pub const Script_Devanagari: usp10_script = usp10_script_Script_Devanagari; // island enum // gen:307acfbaf56c
pub const Script_Devanagari_Numeric: usp10_script = usp10_script_Script_Devanagari_Numeric; // island enum // gen:057afe095304
pub const Script_Diacritical: usp10_script = usp10_script_Script_Diacritical; // island enum // gen:2a1c3fc4677d
pub const Script_Ethiopic: usp10_script = usp10_script_Script_Ethiopic; // island enum // gen:8fb5ed10a0a8
pub const Script_Ethiopic_Numeric: usp10_script = usp10_script_Script_Ethiopic_Numeric; // island enum // gen:8b6b0eb6bac6
pub const Script_Georgian: usp10_script = usp10_script_Script_Georgian; // island enum // gen:b83eb0d219bb
pub const Script_Greek: usp10_script = usp10_script_Script_Greek; // island enum // gen:a3d03fb76bff
pub const Script_Gujarati: usp10_script = usp10_script_Script_Gujarati; // island enum // gen:6b609fb4cc84
pub const Script_Gujarati_Currency: usp10_script = usp10_script_Script_Gujarati_Currency; // island enum // gen:6c651c6da7db
pub const Script_Gujarati_Numeric: usp10_script = usp10_script_Script_Gujarati_Numeric; // island enum // gen:872d18d96e65
pub const Script_Gurmukhi: usp10_script = usp10_script_Script_Gurmukhi; // island enum // gen:8c6892d9fb10
pub const Script_Gurmukhi_Numeric: usp10_script = usp10_script_Script_Gurmukhi_Numeric; // island enum // gen:3b203ce7461c
pub const Script_Hangul: usp10_script = usp10_script_Script_Hangul; // island enum // gen:270a435baed3
pub const Script_Hebrew: usp10_script = usp10_script_Script_Hebrew; // island enum // gen:688607bbce95
pub const Script_Hebrew_Currency: usp10_script = usp10_script_Script_Hebrew_Currency; // island enum // gen:1859e72ba658
pub const Script_Ideograph: usp10_script = usp10_script_Script_Ideograph; // island enum // gen:b6bbc0b4fd41
pub const Script_Kana: usp10_script = usp10_script_Script_Kana; // island enum // gen:b7ad987c6812
pub const Script_Kannada: usp10_script = usp10_script_Script_Kannada; // island enum // gen:a902b39eff37
pub const Script_Kannada_Numeric: usp10_script = usp10_script_Script_Kannada_Numeric; // island enum // gen:04dc3382f5c9
pub const Script_Khmer: usp10_script = usp10_script_Script_Khmer; // island enum // gen:da4f8e8af683
pub const Script_Khmer_Numeric: usp10_script = usp10_script_Script_Khmer_Numeric; // island enum // gen:6a815bc46f3b
pub const Script_Lao: usp10_script = usp10_script_Script_Lao; // island enum // gen:72cd1388866c
pub const Script_Lao_Numeric: usp10_script = usp10_script_Script_Lao_Numeric; // island enum // gen:62aa090a7b68
pub const Script_Latin: usp10_script = usp10_script_Script_Latin; // island enum // gen:03f195d8025f
pub const Script_Malayalam: usp10_script = usp10_script_Script_Malayalam; // island enum // gen:809b82dc9d23
pub const Script_Malayalam_Numeric: usp10_script = usp10_script_Script_Malayalam_Numeric; // island enum // gen:c43970e84114
pub const Script_MathAlpha: usp10_script = usp10_script_Script_MathAlpha; // island enum // gen:79011969f6e6
pub const Script_Mongolian: usp10_script = usp10_script_Script_Mongolian; // island enum // gen:f17d060b2aee
pub const Script_Mongolian_Numeric: usp10_script = usp10_script_Script_Mongolian_Numeric; // island enum // gen:21525031cf4e
pub const Script_Myanmar: usp10_script = usp10_script_Script_Myanmar; // island enum // gen:235abe22c8c3
pub const Script_Myanmar_Numeric: usp10_script = usp10_script_Script_Myanmar_Numeric; // island enum // gen:4cde3d92afe6
pub const Script_NKo: usp10_script = usp10_script_Script_NKo; // island enum // gen:5af7c9d273ab
pub const Script_New_Tai_Lue: usp10_script = usp10_script_Script_New_Tai_Lue; // island enum // gen:c4f05be4f808
pub const Script_New_Tai_Lue_Numeric: usp10_script = usp10_script_Script_New_Tai_Lue_Numeric; // island enum // gen:8919f6c2a140
pub const Script_Numeric2: usp10_script = usp10_script_Script_Numeric2; // island enum // gen:fa8e83656d92
pub const Script_Numeric: usp10_script = usp10_script_Script_Numeric; // island enum // gen:47c79aa26c4d
pub const Script_Ogham: usp10_script = usp10_script_Script_Ogham; // island enum // gen:99e0ba73a9d6
pub const Script_Oriya: usp10_script = usp10_script_Script_Oriya; // island enum // gen:c3c3e38d926f
pub const Script_Oriya_Numeric: usp10_script = usp10_script_Script_Oriya_Numeric; // island enum // gen:2c01093ee736
pub const Script_Osmanya: usp10_script = usp10_script_Script_Osmanya; // island enum // gen:b20a8dd309b4
pub const Script_Osmanya_Numeric: usp10_script = usp10_script_Script_Osmanya_Numeric; // island enum // gen:d438a2226eac
pub const Script_Persian: usp10_script = usp10_script_Script_Persian; // island enum // gen:41366dd5bf6f
pub const Script_Phags_pa: usp10_script = usp10_script_Script_Phags_pa; // island enum // gen:e399c0e43831
pub const Script_Private: usp10_script = usp10_script_Script_Private; // island enum // gen:6b3a98b26914
pub const Script_Punctuation2: usp10_script = usp10_script_Script_Punctuation2; // island enum // gen:72616f8983c6
pub const Script_Punctuation: usp10_script = usp10_script_Script_Punctuation; // island enum // gen:9f4b15b178d0
pub const Script_Runic: usp10_script = usp10_script_Script_Runic; // island enum // gen:fbe6089ef0db
pub const Script_Sinhala: usp10_script = usp10_script_Script_Sinhala; // island enum // gen:d8ba4bd6e82e
pub const Script_Surrogates: usp10_script = usp10_script_Script_Surrogates; // island enum // gen:cab03fbb1f41
pub const Script_Syriac: usp10_script = usp10_script_Script_Syriac; // island enum // gen:0da59bdf1272
pub const Script_Tai_Le: usp10_script = usp10_script_Script_Tai_Le; // island enum // gen:ed8c4e1be873
pub const Script_Tamil: usp10_script = usp10_script_Script_Tamil; // island enum // gen:ea8fec158d3d
pub const Script_Tamil_Numeric: usp10_script = usp10_script_Script_Tamil_Numeric; // island enum // gen:620dc9babb1b
pub const Script_Telugu: usp10_script = usp10_script_Script_Telugu; // island enum // gen:e218beca6c10
pub const Script_Telugu_Numeric: usp10_script = usp10_script_Script_Telugu_Numeric; // island enum // gen:79f23831f24d
pub const Script_Thaana: usp10_script = usp10_script_Script_Thaana; // island enum // gen:f768f0a28016
pub const Script_Thai: usp10_script = usp10_script_Script_Thai; // island enum // gen:3240a2886ab1
pub const Script_Thai_Currency: usp10_script = usp10_script_Script_Thai_Currency; // island enum // gen:1680c60f0b48
pub const Script_Thai_Numeric: usp10_script = usp10_script_Script_Thai_Numeric; // island enum // gen:17274b13e4a8
pub const Script_Tibetan: usp10_script = usp10_script_Script_Tibetan; // island enum // gen:1aceaa14b679
pub const Script_Tibetan_Numeric: usp10_script = usp10_script_Script_Tibetan_Numeric; // island enum // gen:b9a45676649f
pub const Script_Tifinagh: usp10_script = usp10_script_Script_Tifinagh; // island enum // gen:8594b972f84e
pub const Script_Undefined: usp10_script = usp10_script_Script_Undefined; // island enum // gen:f1540023461b
pub const Script_Vai: usp10_script = usp10_script_Script_Vai; // island enum // gen:b3c5bf113bee
pub const Script_Vai_Numeric: usp10_script = usp10_script_Script_Vai_Numeric; // island enum // gen:5b1033a56c77
pub const Script_Vietnamese_Currency: usp10_script = usp10_script_Script_Vietnamese_Currency; // island enum // gen:094ab48616c8
pub const Script_Yi: usp10_script = usp10_script_Script_Yi; // island enum // gen:f3426da62021
pub const USP10_LANGUAGE_TABLE_GPOS: usp10_language_table = usp10_language_table_USP10_LANGUAGE_TABLE_GPOS; // island enum // gen:2dff2ae2f909
pub const USP10_LANGUAGE_TABLE_GSUB: usp10_language_table = usp10_language_table_USP10_LANGUAGE_TABLE_GSUB; // island enum // gen:3a1265511d14
pub const USP10_SCRIPT_TABLE_GPOS: usp10_script_table = usp10_script_table_USP10_SCRIPT_TABLE_GPOS; // island enum // gen:3ad006a4e94c
pub const USP10_SCRIPT_TABLE_GSUB: usp10_script_table = usp10_script_table_USP10_SCRIPT_TABLE_GSUB; // island enum // gen:9f2794ea2644
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn bsearch( key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>, ) -> *mut c_void; // evr-rust/src/prelude.rs // gen:e735ea7b3337
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn fabs(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:e1ed7df7f860
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn qsort(base: *mut c_void, num: usize, width: usize, comp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>); // cmd-rust/src/prelude.rs // gen:038a9bc4bb3d
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
}
extern "system" {
    pub fn ConvertDefaultLocale(arg1: LCID) -> LCID; // desk-rust/src/types_i386.rs // gen:1cae47d85aba
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExtTextOutW( hdc: HDC, x: ::core::ffi::c_int, y: ::core::ffi::c_int, options: UINT, lprect: *const RECT, lpString: LPCWSTR, c: UINT, lpDx: *const INT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b6ac83351df
    pub fn GetBkColor(arg1: HDC) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:b4936793c2ea
    pub fn GetBkMode(arg1: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:a4914b34c8ac
    pub fn GetCharABCWidthsI(hdc: HDC, giFirst: UINT, cgi: UINT, pgi: LPWORD, pabc: LPABC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2e109b53f2bc
    pub fn GetCharABCWidthsW(hdc: HDC, wFirst: UINT, wLast: UINT, lpABC: LPABC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c79887eb314e
    pub fn GetCharWidth32W(hdc: HDC, iFirst: UINT, iLast: UINT, lpBuffer: LPINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f6219f37e085
    pub fn GetCharWidthI(hdc: HDC, giFirst: UINT, cgi: UINT, pgi: LPWORD, piWidths: LPINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:584fb1658c28
    pub fn GetCurrentObject(arg1: HDC, arg2: UINT) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:44fc77ede19d
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetOutlineTextMetricsW(hdc: HDC, cjCopy: UINT, potm: LPOUTLINETEXTMETRICW) -> UINT; // aclui-rust/src/types_i386.rs // gen:887721068de4
    pub fn GetStringTypeW( dwInfoType: DWORD, lpSrcStr: LPCWSTR, cchSrc: ::core::ffi::c_int, lpCharType: LPWORD, ) -> BOOL; // desk-rust/src/types_i386.rs // gen:28898547624c
    pub fn GetTextColor(arg1: HDC) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:a6ca70c20c1b
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn IsValidLocale(arg1: LCID, arg2: DWORD) -> BOOL; // desk-rust/src/types_i386.rs // gen:da6ddf7bf167
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyA(arg1: HKEY, arg2: LPCSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:86e841a4c587
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SetBkColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:22a8c2b814b1
    pub fn SetBkMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9b06fd5ac7e7
    pub fn SetTextColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:fdf2d6a2a524
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::usp10::shape::ContextualShapingProc;
pub use crate::usp10::shape::SHAPE_does_GSUB_feature_apply_to_chars;
pub use crate::usp10::shape::ShapeCharGlyphPropProc;
pub use crate::usp10::usp10::USP10_FindGlyphInLogClust;
pub use crate::usp10::bracket::bidi_bracket_table;
pub use crate::usp10::direction::bidi_direction_table;
pub use crate::usp10::usp10::scriptInformation;
pub use crate::usp10::usp10::usp10_array_reserve;
pub use crate::usp10::linebreak::wine_linebreak_table;
pub use crate::usp10::shaping::wine_shaping_forms;
pub use crate::usp10::shaping::wine_shaping_table;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const B: i32 = 0xD; // clang, bidi.c
pub const ON: i32 = 0; // clang, bidi.c
pub const ZWJ: i32 = 0x200D; // clang, usp10.c
pub const ZWNJ: i32 = 0x200C; // clang, usp10.c
pub const ZWSP: i32 = 0x200B; // clang, usp10.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ScriptShapeDataTag: c2rust, shape.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ScriptShapeDataTag {
    pub defaultTextRange: TEXTRANGE_PROPERTIES,
    pub defaultGPOSTextRange: TEXTRANGE_PROPERTIES,
    pub requiredFeatures: *const *const ::core::ffi::c_char,
    pub newOtTag: OPENTYPE_TAG,
    pub contextProc: ContextualShapingProc,
    pub charGlyphPropProc: ShapeCharGlyphPropProc,
}
// tagConsonantComponents: c2rust, shape.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagConsonantComponents {
    pub parts: [WCHAR; 3],
    pub output: WCHAR,
}
// tagVowelComponents: c2rust, shape.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagVowelComponents {
    pub base: WCHAR,
    pub parts: [WCHAR; 3],
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // bidi.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // bidi.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // bidi.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // usp10.c
}
// ==== end port externs ====

// ==== hand: gdi32/user32 imports the wine-compat.h NtGdi*/NtUser* macros forward to, and
// winnt.h's VOID (a `void` typedef the macro lowering cannot express as an alias of a type) ====
pub type VOID = c_void;
extern "system" {
    pub fn GetFontData(hdc: HDC, dwTable: DWORD, dwOffset: DWORD, pvBuffer: LPVOID, cjBuffer: DWORD) -> DWORD;
    pub fn GetGlyphIndicesW(hdc: HDC, lpstr: LPCWSTR, c: c_int, pgi: LPWORD, fl: DWORD) -> DWORD;
    pub fn GetTextCharsetInfo(hdc: HDC, lpSig: LPFONTSIGNATURE, dwFlags: DWORD) -> c_int;
    pub fn GetSysColor(nIndex: c_int) -> DWORD;
}

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_bidi: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x62\x69\x64\x69\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_uniscribe: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x75\x6e\x69\x73\x63\x72\x69\x62\x65\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_bidi };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GET_BE_DWORD { ($p0:expr $(,)?) => { ((($p0) as u32).swap_bytes()) }; } // gen:6d54c573d931
#[macro_export] macro_rules! GET_BE_WORD { ($p0:expr $(,)?) => { ((($p0) as u16).swap_bytes()) }; } // gen:5a5ad0c607de
#[macro_export] macro_rules! IS_SURROGATE_PAIR { ($p0:expr, $p1:expr $(,)?) => { (((((((((((($p0 >= 0xd800) as c_int)) as isize) != 0) && ((((($p0 <= 0xdbff) as c_int)) as isize) != 0)) as c_int)) as isize) != 0) && (((((((((($p1 >= 0xdc00) as c_int)) as isize) != 0) && ((((($p1 <= 0xdfff) as c_int)) as isize) != 0)) as c_int)) as isize) != 0)) as c_int) }; } // gen:f78ada504503
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_PENDING: HRESULT = ((0x8000000Au32) as HRESULT); // gen:4bb18c9e0f1c
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const USP_E_SCRIPT_NOT_IN_FONT: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | ((0x200) as c_uint))) as HRESULT); // gen:68ea5c851414
pub use crate::{GET_BE_DWORD, GET_BE_WORD, IS_SURROGATE_PAIR, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/usp10/usp10_internal.h:26: #define MS_MAKE_TAG(_x1, _x2, _x3, _x4) ( ( (ULONG)_x4 << 24 ) | ( (ULONG)_x3 << 16 ) | ( (ULONG)_x2 << 8 ) | (ULONG)_x1 ) // gen:8761d6849920
#[allow(unused_macros)]
macro_rules! MS_MAKE_TAG {
    ($_x1:expr, $_x2:expr, $_x3:expr, $_x4:expr $(,)?) => {
        (((($_x4) as u32) << 24) | ((($_x3) as u32) << 16) | ((($_x2) as u32) << 8) | (($_x1) as u32))
    };
}
#[allow(unused_imports)]
pub(crate) use MS_MAKE_TAG;
// dll/win32/usp10/bidi.c:713: #define N0_TYPE(a) ((a == AN || a == EN)?R:a) // gen:2e243c2328d7
#[allow(unused_macros)]
macro_rules! N0_TYPE {
    ($a:expr $(,)?) => {
        (if ($a == AN || $a == EN) { R } else { $a })
    };
}
#[allow(unused_imports)]
pub(crate) use N0_TYPE;
// dll/win32/usp10/wine-compat.h:4: #define NtGdiGetFontData(A, B, C, D, E) GetFontData(A, B, C, D, E) // gen:6d59bf99ec95
#[allow(unused_macros)]
macro_rules! NtGdiGetFontData {
    ($A:expr, $B:expr, $C:expr, $D:expr, $E:expr $(,)?) => {
        GetFontData($A, $B, $C, $D, $E)
    };
}
#[allow(unused_imports)]
pub(crate) use NtGdiGetFontData;
// dll/win32/usp10/wine-compat.h:3: #define NtGdiGetGlyphIndicesW(A, B, C, D, E) GetGlyphIndicesW(A, B, C, D, E) // gen:f8b0e29bb9d8
#[allow(unused_macros)]
macro_rules! NtGdiGetGlyphIndicesW {
    ($A:expr, $B:expr, $C:expr, $D:expr, $E:expr $(,)?) => {
        GetGlyphIndicesW($A, $B, $C, $D, $E)
    };
}
#[allow(unused_imports)]
pub(crate) use NtGdiGetGlyphIndicesW;
// dll/win32/usp10/wine-compat.h:6: #define NtGdiGetTextCharsetInfo(A, B, C) GetTextCharsetInfo(A, B, C) // gen:7a77bf080925
#[allow(unused_macros)]
macro_rules! NtGdiGetTextCharsetInfo {
    ($A:expr, $B:expr, $C:expr $(,)?) => {
        GetTextCharsetInfo($A, $B, $C)
    };
}
#[allow(unused_imports)]
pub(crate) use NtGdiGetTextCharsetInfo;
// dll/win32/usp10/wine-compat.h:5: #define NtUserGetSysColor(A) GetSysColor(A) // gen:31093d84d2ba
#[allow(unused_macros)]
macro_rules! NtUserGetSysColor {
    ($A:expr $(,)?) => {
        GetSysColor($A)
    };
}
#[allow(unused_imports)]
pub(crate) use NtUserGetSysColor;
// dll/win32/usp10/usp10_internal.h:238: header-inline `get_table_entry_16` // gen:f241e4a79b6a
#[allow(dead_code)]
#[inline]
pub unsafe fn get_table_entry_16(table: *const USHORT, ch: WCHAR) -> USHORT {
    let i = *table.add((ch >> 8) as usize) as usize + ((ch >> 4) & 0x0f) as usize;
    let j = *table.add(i) as usize + (ch & 0xf) as usize;
    *table.add(j)
}
// dll/win32/usp10/usp10_internal.h:243: header-inline `get_table_entry_32` // gen:af4481c3a5de
#[allow(dead_code)]
#[inline]
pub unsafe fn get_table_entry_32(table: *const USHORT, ch: UINT) -> USHORT {
    let a = *table.add((ch >> 12) as usize) as usize;
    let b = *table.add(a + ((ch >> 8) & 0x0f) as usize) as usize;
    let c = *table.add(b + ((ch >> 4) & 0x0f) as usize) as usize;
    *table.add(c + (ch & 0xf) as usize)
}
// dll/win32/usp10/usp10_internal.h:233: header-inline `is_consonant` // gen:2ec70c91b98b
#[allow(dead_code)]
#[inline]
pub unsafe fn is_consonant(r#type: INT) -> BOOL {
    (r#type == (lex_Ra as INT) || r#type == (lex_Consonant as INT)) as i32
}
// dll/win32/usp10/usp10_internal.h:251: #define odd(x) ((x) & 1) // gen:342becb40ef9
#[allow(unused_macros)]
macro_rules! odd {
    ($x:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and(($x), 1i32))
    };
}
#[allow(unused_imports)]
pub(crate) use odd;
// dll/win32/usp10/bidi.c:222: #define pop_stack() do { stack_top++; } while(0) // gen:d67716685dae
#[allow(unused_macros)]
macro_rules! pop_stack {
    ($(,)?) => {{
        stack_top += 1;
    }};
}
#[allow(unused_imports)]
pub(crate) use pop_stack;
// dll/win32/usp10/bidi.c:216: #define push_stack(l, o, i) do { stack_top--; stack[stack_top].level = l; stack[stack_top].override = o; stack[stack_top].isolate = i;} while(0) // gen:0396f2bfd4d0
#[allow(unused_macros)]
macro_rules! push_stack {
    ($l:expr, $o:expr, $i:expr $(,)?) => {{
        stack_top -= 1;
        stack[stack_top].level = $l;
        stack[stack_top].r#override = $o;
        stack[stack_top].isolate = $i;
    }};
}
#[allow(unused_imports)]
pub(crate) use push_stack;
// dll/win32/usp10/opentype.c:51: #define round(x) (((x) < 0) ? (int)((x) - 0.5) : (int)((x) + 0.5)) // gen:3820d97d2c74
#[allow(unused_macros)]
macro_rules! round {
    ($x:expr $(,)?) => {
        (if ($x) < 0.0 { (::win32macros_rust::c_arith::c_sub(($x), 0.5f64)) as i32 } else { (::win32macros_rust::c_arith::c_add(($x), 0.5f64)) as i32 })
    };
}
#[allow(unused_imports)]
pub(crate) use round;
// dll/win32/usp10/bidi.c:224: #define valid_level(x) (x <= MAX_DEPTH && overflow_isolate_count == 0 && overflow_embedding_count == 0) // gen:d3165a89ca88
#[allow(unused_macros)]
macro_rules! valid_level {
    ($x:expr $(,)?) => {
        (($x) <= MAX_DEPTH && overflow_isolate_count == 0 && overflow_embedding_count == 0)
    };
}
#[allow(unused_imports)]
pub(crate) use valid_level;
// ==== end port macros ====
