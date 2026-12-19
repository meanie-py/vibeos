//! bluetoothapis-rust prelude — the single import surface the translated modules use.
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
pub const SDP_ST_INT128: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_INT128; // island enum // gen:1fc4f704f5c6
pub const SDP_ST_INT16: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_INT16; // island enum // gen:a806b42980d9
pub const SDP_ST_INT32: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_INT32; // island enum // gen:827b6a165402
pub const SDP_ST_INT64: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_INT64; // island enum // gen:757e2b91de1c
pub const SDP_ST_INT8: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_INT8; // island enum // gen:7404e66a0746
pub const SDP_ST_NONE: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_NONE; // island enum // gen:609bf08ad2fa
pub const SDP_ST_UINT128: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UINT128; // island enum // gen:467a96263ef5
pub const SDP_ST_UINT16: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UINT16; // island enum // gen:c5e7190242dd
pub const SDP_ST_UINT32: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UINT32; // island enum // gen:2dfa41933b36
pub const SDP_ST_UINT64: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UINT64; // island enum // gen:6b1bd1ec223e
pub const SDP_ST_UINT8: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UINT8; // island enum // gen:f53f2c620d63
pub const SDP_ST_UUID128: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UUID128; // island enum // gen:7610a446b2d0
pub const SDP_ST_UUID16: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UUID16; // island enum // gen:dfe2ac956bc9
pub const SDP_ST_UUID32: SDP_SPECIFICTYPE = SDP_SPECIFICTYPE_SDP_ST_UUID32; // island enum // gen:503aec1d9dc3
pub const SDP_TYPE_ALTERNATIVE: SDP_TYPE = SDP_TYPE_SDP_TYPE_ALTERNATIVE; // island enum // gen:cbee5415233c
pub const SDP_TYPE_BOOLEAN: SDP_TYPE = SDP_TYPE_SDP_TYPE_BOOLEAN; // island enum // gen:e91b27de2886
pub const SDP_TYPE_INT: SDP_TYPE = SDP_TYPE_SDP_TYPE_INT; // island enum // gen:2466be96a199
pub const SDP_TYPE_NIL: SDP_TYPE = SDP_TYPE_SDP_TYPE_NIL; // island enum // gen:2bc9e4de385d
pub const SDP_TYPE_SEQUENCE: SDP_TYPE = SDP_TYPE_SDP_TYPE_SEQUENCE; // island enum // gen:34c18cee6ef0
pub const SDP_TYPE_STRING: SDP_TYPE = SDP_TYPE_SDP_TYPE_STRING; // island enum // gen:2453234a06e9
pub const SDP_TYPE_UINT: SDP_TYPE = SDP_TYPE_SDP_TYPE_UINT; // island enum // gen:48e63e913497
pub const SDP_TYPE_URL: SDP_TYPE = SDP_TYPE_SDP_TYPE_URL; // island enum // gen:0c71720f9571
pub const SDP_TYPE_UUID: SDP_TYPE = SDP_TYPE_SDP_TYPE_UUID; // island enum // gen:3fbfbee2d3af
#[inline(always)] // gen:c3d11e3ec3cb
pub fn RtlUlongByteSwap(source: u32) -> u32 {
    source.swap_bytes()
}
extern "C" {
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
}
extern "system" {
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn GetHandleInformation(arg1: HANDLE, arg2: PDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:723364c1f194
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetupDiDestroyDeviceInfoList(arg1: HDEVINFO) -> BOOL; // desk-rust/src/types_i386.rs // gen:15e76b552f4a
    pub fn SetupDiEnumDeviceInterfaces( arg1: HDEVINFO, arg2: PSP_DEVINFO_DATA, arg3: *const GUID, arg4: DWORD, arg5: PSP_DEVICE_INTERFACE_DATA, ) -> BOOL; // desk-rust/src/types_i386.rs // gen:9f937051c89b
    pub fn SetupDiGetClassDevsW( arg1: *const GUID, arg2: PCWSTR, arg3: HWND, arg4: DWORD, ) -> HDEVINFO; // desk-rust/src/types_i386.rs // gen:5941b69d4116
    pub fn SetupDiGetDeviceInterfaceDetailW( DeviceInfoSet: HDEVINFO, DeviceInterfaceData: PSP_DEVICE_INTERFACE_DATA, DeviceInterfaceDetailData: PSP_DEVICE_INTERFACE_DETAIL_DATA_W, DeviceInterfaceDetailDataSize: DWORD, RequiredSize: PDWORD, DeviceInfoData: PSP_DEVINFO_DATA, ) -> BOOL; // desk-rust/src/types_i386.rs // gen:dcdfb736e141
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
extern "C" {
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // gatt.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_bluetoothapis: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x62\x6c\x75\x65\x74\x6f\x6f\x74\x68\x61\x70\x69\x73\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_bluetoothapis };
// ==== end wine debug channels ====

// ==== port resolve: UNICODE TCHAR family (generated) ====
pub type TCHAR = WCHAR;
pub type PTCHAR = *mut WCHAR;
pub type TBYTE = WCHAR;
pub type PTBYTE = *mut WCHAR;
pub type LPTSTR = LPWSTR;
pub type LPCTSTR = LPCWSTR;
pub type PTSTR = LPWSTR;
pub type PCTSTR = LPCWSTR;
pub type LPTCH = LPWSTR;
pub type PTCH = LPWSTR;
// ==== end UNICODE TCHAR family ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const E_HANDLE: HRESULT = ((0x80070006u32) as HRESULT); // gen:66b5f70fc222
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/bluetoothapis/sdp.c:33: #define BTH_READ_UINT16(s) RtlUshortByteSwap( *(USHORT *)(s) ) // gen:a992c2e9169a
#[allow(unused_macros)]
macro_rules! BTH_READ_UINT16 {
    ($s:expr $(,)?) => {
        (unsafe { RtlUshortByteSwap(*(($s) as *const USHORT)) })
    };
}
#[allow(unused_imports)]
pub(crate) use BTH_READ_UINT16;
// dll/win32/bluetoothapis/sdp.c:34: #define BTH_READ_UINT32(s) RtlUlongByteSwap( *(ULONG *)(s) ) // gen:5a294a98b17a
#[allow(unused_macros)]
macro_rules! BTH_READ_UINT32 {
    ($s:expr $(,)?) => {
        (unsafe { RtlUlongByteSwap(*(($s) as *const ULONG)) })
    };
}
#[allow(unused_imports)]
pub(crate) use BTH_READ_UINT32;
// dll/win32/bluetoothapis/sdp.c:35: #define BTH_READ_UINT64(s) RtlUlonglongByteSwap( *(ULONGLONG *)(s) ) // gen:dbe2405d5d2d
#[allow(unused_macros)]
macro_rules! BTH_READ_UINT64 {
    ($s:expr $(,)?) => {
        (unsafe { RtlUlonglongByteSwap(*(($s) as *const ULONGLONG)) })
    };
}
#[allow(unused_imports)]
pub(crate) use BTH_READ_UINT64;
// dll/win32/bluetoothapis/sdp.c:56: #define SDP_ELEMENT_IS_ATTRID(d) SDP_ELEMENT_IS_UINT16((d)) // gen:517f0f379d1f
#[allow(unused_macros)]
macro_rules! SDP_ELEMENT_IS_ATTRID {
    ($d:expr $(,)?) => {
        (SDP_ELEMENT_IS_UINT16!(($d)))
    };
}
#[allow(unused_imports)]
pub(crate) use SDP_ELEMENT_IS_ATTRID;
// dll/win32/bluetoothapis/sdp.c:55: #define SDP_ELEMENT_IS_UINT16(d) ( (d)->type == SDP_TYPE_UINT && (d)->specificType == SDP_ST_UINT16 ) // gen:548a812f1ec6
#[allow(unused_macros)]
macro_rules! SDP_ELEMENT_IS_UINT16 {
    ($d:expr $(,)?) => {
        ((*($d)).type_ == SDP_TYPE_UINT && (*($d)).specificType == SDP_ST_UINT16)
    };
}
#[allow(unused_imports)]
pub(crate) use SDP_ELEMENT_IS_UINT16;
// ==== end port macros ====

// ---- hand-ported ----
// rtlfuncs.h: RtlUshortByteSwap/RtlUlonglongByteSwap are the `_byteswap_ushort`/`_byteswap_uint64`
// intrinsics (like RtlUlongByteSwap above), not imports.
#[inline(always)]
pub fn RtlUshortByteSwap(source: u16) -> u16 {
    source.swap_bytes()
}
#[inline(always)]
pub fn RtlUlonglongByteSwap(source: u64) -> u64 {
    source.swap_bytes()
}
