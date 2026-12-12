//! wmvcore-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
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
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS debug macros as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: they come
// from win32macros-rust with the other macros. DPRINT is off, but its arguments still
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
extern "C" {
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
}
extern "system" {
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_wmvcore: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x6d\x76\x63\x6f\x72\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_wmvcore };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IReferenceClock: GUID = GUID { Data1: 0x56a86897, Data2: 0x0ad4, Data3: 0x11ce, Data4: [0xb0, 0x3a, 0x00, 0x20, 0xaf, 0x0b, 0xa7, 0x70] };
#[no_mangle]
pub static IID_IWMHeaderInfo: GUID = GUID { Data1: 0x96406bda, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMHeaderInfo2: GUID = GUID { Data1: 0x15cf9781, Data2: 0x454e, Data3: 0x482e, Data4: [0xb3, 0x93, 0x85, 0xfa, 0xe4, 0x87, 0xa8, 0x10] };
#[no_mangle]
pub static IID_IWMHeaderInfo3: GUID = GUID { Data1: 0x15cc68e3, Data2: 0x27cc, Data3: 0x4ecd, Data4: [0xb2, 0x22, 0x3f, 0x5d, 0x02, 0xd8, 0x0b, 0xd5] };
#[no_mangle]
pub static IID_IWMLanguageList: GUID = GUID { Data1: 0xdf683f00, Data2: 0x2d49, Data3: 0x4d8e, Data4: [0x92, 0xb7, 0xfb, 0x19, 0xf6, 0xa0, 0xdc, 0x57] };
#[no_mangle]
pub static IID_IWMPacketSize: GUID = GUID { Data1: 0xcdfb97ab, Data2: 0x188f, Data3: 0x40b3, Data4: [0xb6, 0x43, 0x5b, 0x79, 0x03, 0x97, 0x5c, 0x59] };
#[no_mangle]
pub static IID_IWMPacketSize2: GUID = GUID { Data1: 0x8bfc2b9e, Data2: 0xb646, Data3: 0x4233, Data4: [0xa8, 0x77, 0x1c, 0x6a, 0x07, 0x96, 0x69, 0xdc] };
#[no_mangle]
pub static IID_IWMProfile: GUID = GUID { Data1: 0x96406bdb, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMProfile2: GUID = GUID { Data1: 0x07e72d33, Data2: 0xd94e, Data3: 0x4be7, Data4: [0x88, 0x43, 0x60, 0xae, 0x5f, 0xf7, 0xe5, 0xf5] };
#[no_mangle]
pub static IID_IWMProfile3: GUID = GUID { Data1: 0x00ef96cc, Data2: 0xa461, Data3: 0x4546, Data4: [0x8b, 0xcd, 0xc9, 0xa2, 0x8f, 0x0e, 0x06, 0xf5] };
#[no_mangle]
pub static IID_IWMReader: GUID = GUID { Data1: 0x96406bd6, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMReaderAccelerator: GUID = GUID { Data1: 0xbddc4d08, Data2: 0x944d, Data3: 0x4d52, Data4: [0xa6, 0x12, 0x46, 0xc3, 0xfd, 0xa0, 0x7d, 0xd4] };
#[no_mangle]
pub static IID_IWMReaderAdvanced: GUID = GUID { Data1: 0x96406bea, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMReaderAdvanced2: GUID = GUID { Data1: 0xae14a945, Data2: 0xb90c, Data3: 0x4d0d, Data4: [0x91, 0x27, 0x80, 0xd6, 0x65, 0xf7, 0xd7, 0x3e] };
#[no_mangle]
pub static IID_IWMReaderAdvanced3: GUID = GUID { Data1: 0x5dc0674b, Data2: 0xf04b, Data3: 0x4a4e, Data4: [0x9f, 0x2a, 0xb1, 0xaf, 0xde, 0x2c, 0x81, 0x00] };
#[no_mangle]
pub static IID_IWMReaderAdvanced4: GUID = GUID { Data1: 0x945a76a2, Data2: 0x12ae, Data3: 0x4d48, Data4: [0xbd, 0x3c, 0xcd, 0x1d, 0x90, 0x39, 0x9b, 0x85] };
#[no_mangle]
pub static IID_IWMReaderAdvanced5: GUID = GUID { Data1: 0x24c44db0, Data2: 0x55d1, Data3: 0x49ae, Data4: [0xa5, 0xcc, 0xf1, 0x38, 0x15, 0xe3, 0x63, 0x63] };
#[no_mangle]
pub static IID_IWMReaderAdvanced6: GUID = GUID { Data1: 0x18a2e7f8, Data2: 0x428f, Data3: 0x4acd, Data4: [0x8a, 0x00, 0xe6, 0x46, 0x39, 0xbc, 0x93, 0xde] };
#[no_mangle]
pub static IID_IWMReaderNetworkConfig: GUID = GUID { Data1: 0x96406bec, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMReaderNetworkConfig2: GUID = GUID { Data1: 0xd979a853, Data2: 0x042b, Data3: 0x4050, Data4: [0x83, 0x87, 0xc9, 0x39, 0xdb, 0x22, 0x01, 0x3f] };
#[no_mangle]
pub static IID_IWMReaderPlaylistBurn: GUID = GUID { Data1: 0xf28c0300, Data2: 0x9baa, Data3: 0x4477, Data4: [0xa8, 0x46, 0x17, 0x44, 0xd9, 0xcb, 0xf5, 0x33] };
#[no_mangle]
pub static IID_IWMReaderStreamClock: GUID = GUID { Data1: 0x96406bed, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMReaderTimecode: GUID = GUID { Data1: 0xf369e2f0, Data2: 0xe081, Data3: 0x4fe6, Data4: [0x84, 0x50, 0xb8, 0x10, 0xb2, 0xf4, 0x10, 0xd1] };
#[no_mangle]
pub static IID_IWMReaderTypeNegotiation: GUID = GUID { Data1: 0xfdbe5592, Data2: 0x81a1, Data3: 0x41ea, Data4: [0x93, 0xbd, 0x73, 0x5c, 0xad, 0x1a, 0xdc, 0x05] };
#[no_mangle]
pub static IID_IWMSyncReader: GUID = GUID { Data1: 0x9397f121, Data2: 0x7705, Data3: 0x4dc9, Data4: [0xb0, 0x49, 0x98, 0xb6, 0x98, 0x18, 0x84, 0x14] };
#[no_mangle]
pub static IID_IWMWriter: GUID = GUID { Data1: 0x96406bd4, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMWriterAdvanced: GUID = GUID { Data1: 0x96406be3, Data2: 0x2b2b, Data3: 0x11d3, Data4: [0xb3, 0x6b, 0x00, 0xc0, 0x4f, 0x61, 0x08, 0xff] };
#[no_mangle]
pub static IID_IWMWriterAdvanced2: GUID = GUID { Data1: 0x962dc1ec, Data2: 0xc046, Data3: 0x4db8, Data4: [0x9c, 0xc7, 0x26, 0xce, 0xae, 0x50, 0x08, 0x17] };
#[no_mangle]
pub static IID_IWMWriterAdvanced3: GUID = GUID { Data1: 0x2cd6492d, Data2: 0x7c37, Data3: 0x4e76, Data4: [0x9d, 0x3b, 0x59, 0x26, 0x11, 0x83, 0xa2, 0x2e] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5b5914f0abf0
pub unsafe fn IWMReader_AddRef(This: *mut IWMReader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:895053d9f650
pub unsafe fn IWMReader_QueryInterface(This: *mut IWMReader, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:bef416a08f37
pub unsafe fn IWMReader_Release(This: *mut IWMReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dd34d18773b8
pub unsafe fn IWMWriter_AddRef(This: *mut IWMWriter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ba670173391
pub unsafe fn IWMWriter_QueryInterface(This: *mut IWMWriter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:39055e1ccd74
pub unsafe fn IWMWriter_Release(This: *mut IWMWriter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const NS_E_INVALID_NAME: HRESULT = ((0xc00d001cu32) as HRESULT); // gen:a49a54c2a3a1
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
// ==== end SDK header macros ====
