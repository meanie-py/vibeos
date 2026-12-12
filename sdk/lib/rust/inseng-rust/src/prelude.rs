//! inseng-rust prelude — the single import surface the translated modules use.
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
pub const ActionInstall: ComponentAction = ComponentAction_ActionInstall; // island enum // gen:b7cb35d492d8
pub const ActionNone: ComponentAction = ComponentAction_ActionNone; // island enum // gen:782f0d448e24
pub const BINDF_NEEDFILE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_NEEDFILE; // island enum // gen:ecf1a5de7c7c
pub const BINDF_PULLDATA: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_PULLDATA; // island enum // gen:307f468057a5
pub const BINDSTATUS_BEGINDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA; // island enum // gen:95158e908733
pub const BINDSTATUS_CACHEFILENAMEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_CACHEFILENAMEAVAILABLE; // island enum // gen:6b6ce816d315
pub const BINDSTATUS_CONNECTING: BINDSTATUS = BINDSTATUS_BINDSTATUS_CONNECTING; // island enum // gen:b6276c28ec62
pub const BINDSTATUS_DOWNLOADINGDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_DOWNLOADINGDATA; // island enum // gen:8c6ab5678fe3
pub const BINDSTATUS_ENDDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_ENDDOWNLOADDATA; // island enum // gen:0992be0221d0
pub const BINDSTATUS_FINDINGRESOURCE: BINDSTATUS = BINDSTATUS_BINDSTATUS_FINDINGRESOURCE; // island enum // gen:8af54724c303
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const BINDSTATUS_SENDINGREQUEST: BINDSTATUS = BINDSTATUS_BINDSTATUS_SENDINGREQUEST; // island enum // gen:db4eb119719c
pub const INSTALLSTATUS_CHECKINGTRUST: InstallStatus = InstallStatus_INSTALLSTATUS_CHECKINGTRUST; // island enum // gen:cfc89de3088d
pub const INSTALLSTATUS_DOWNLOADFINISHED: InstallStatus = InstallStatus_INSTALLSTATUS_DOWNLOADFINISHED; // island enum // gen:be3f2b550279
pub const INSTALLSTATUS_DOWNLOADING: InstallStatus = InstallStatus_INSTALLSTATUS_DOWNLOADING; // island enum // gen:56fb9b5104f9
pub const INSTALLSTATUS_INITIALIZING: InstallStatus = InstallStatus_INSTALLSTATUS_INITIALIZING; // island enum // gen:ce6c5938ee26
extern "C" {
    pub fn __wine_register_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:dc8ad721bc93
    pub fn __wine_unregister_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:b6b85bb09cf2
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CopyFileW( lpExistingFileName: LPCWSTR, lpNewFileName: LPCWSTR, bFailIfExists: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7c1b132336eb
    pub fn CreateAsyncBindCtx( _: u32, _: *mut IBindStatusCallback, _: *mut IEnumFORMATETC, _: *mut *mut IBindCtx, ) -> HRESULT; // inetcomm-rust/src/prelude.rs // gen:40b29fa5ef86
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateURLMoniker( pMkCtx: *mut IMoniker, szURL: *const u16, ppmk: *mut *mut IMoniker, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:71fbeb681ff6
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetTickCount64() -> ULONGLONG; // winsrv-sys/src/bindgen_i386.rs // gen:ed4b80778ce9
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _stricmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // icif.c
    pub fn _strnicmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // icif.c
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // icif.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // inseng_main.c
    pub fn strchr(
        _Str: *const ::core::ffi::c_char,
        _Val: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // inf.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // icif.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // icif.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // icif.c
    pub fn strrchr(
        _Str: *const ::core::ffi::c_char,
        _Ch: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // inseng_main.c
    pub fn strstr(
        _Str: *const ::core::ffi::c_char,
        _SubStr: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // icif.c
    pub fn strtol(
        _Str: *const ::core::ffi::c_char,
        _EndPtr: *mut *mut ::core::ffi::c_char,
        _Radix: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long; // icif.c
}
pub use crate::prelude::_stricmp as strcasecmp; // sdk alias
pub use crate::prelude::_strnicmp as strncasecmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_inseng: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x69\x6e\x73\x65\x6e\x67\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_inseng };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_ICifFile: GUID = GUID { Data1: 0x6e449688, Data2: 0xc509, Data3: 0x11cf, Data4: [0xaa, 0xfa, 0x00, 0xaa, 0x00, 0xb6, 0x01, 0x5c] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:11bd4094608a
pub unsafe fn IBindStatusCallback_Release(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1d2bff8b8641
pub unsafe fn ICifComponent_GetDependency(This: *mut ICifComponent, index: UINT, id: *mut ::core::ffi::c_char, buf: DWORD, type_: *mut ::core::ffi::c_char, ver: *mut DWORD, build: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetDependency.unwrap_unchecked())(This, index, id, buf, type_, ver, build) } // widl C wrapper
#[inline] // gen:b523169423d7
pub unsafe fn ICifComponent_GetDescription(This: *mut ICifComponent, desc: *mut ::core::ffi::c_char, size: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetDescription.unwrap_unchecked())(This, desc, size) } // widl C wrapper
#[inline] // gen:ab0bbf93502f
pub unsafe fn ICifComponent_GetDownloadSize(This: *mut ICifComponent) -> DWORD { ((*(*This).lpVtbl).GetDownloadSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bd089364c59a
pub unsafe fn ICifComponent_GetID(This: *mut ICifComponent, id: *mut ::core::ffi::c_char, size: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetID.unwrap_unchecked())(This, id, size) } // widl C wrapper
#[inline] // gen:a3fba54a22e5
pub unsafe fn ICifComponent_GetInstallQueueState(This: *mut ICifComponent) -> DWORD { ((*(*This).lpVtbl).GetInstallQueueState.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:03da62726fed
pub unsafe fn ICifComponent_GetUrl(This: *mut ICifComponent, index: UINT, url: *mut ::core::ffi::c_char, size: DWORD, flags: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetUrl.unwrap_unchecked())(This, index, url, size, flags) } // widl C wrapper
#[inline] // gen:45b3b56bfaca
pub unsafe fn ICifComponent_GetVersion(This: *mut ICifComponent, version: *mut DWORD, build: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetVersion.unwrap_unchecked())(This, version, build) } // widl C wrapper
#[inline] // gen:7f242366090f
pub unsafe fn ICifComponent_IsComponentDownloaded(This: *mut ICifComponent) -> HRESULT { ((*(*This).lpVtbl).IsComponentDownloaded.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c7281b8c4d2b
pub unsafe fn ICifComponent_IsComponentInstalled(This: *mut ICifComponent) -> DWORD { ((*(*This).lpVtbl).IsComponentInstalled.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:055c2ac34312
pub unsafe fn ICifComponent_SetCurrentPriority(This: *mut ICifComponent, priority: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCurrentPriority.unwrap_unchecked())(This, priority) } // widl C wrapper
#[inline] // gen:f0cb194853a0
pub unsafe fn ICifComponent_SetInstallQueueState(This: *mut ICifComponent, state: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetInstallQueueState.unwrap_unchecked())(This, state) } // widl C wrapper
#[inline] // gen:e5dd1a374f8d
pub unsafe fn ICifFile_AddRef(This: *mut ICifFile) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:18fe77b91b68
pub unsafe fn ICifFile_EnumComponents(This: *mut ICifFile, enum_components: *mut *mut IEnumCifComponents, filter: DWORD, pv: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).EnumComponents.unwrap_unchecked())(This, enum_components, filter, pv) } // widl C wrapper
#[inline] // gen:74af5a0e02b6
pub unsafe fn ICifFile_FindComponent(This: *mut ICifFile, id: *const ::core::ffi::c_char, p: *mut *mut ICifComponent) -> HRESULT { ((*(*This).lpVtbl).FindComponent.unwrap_unchecked())(This, id, p) } // widl C wrapper
#[inline] // gen:b253ecc4ac8e
pub unsafe fn ICifFile_Release(This: *mut ICifFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b983794a35f1
pub unsafe fn IEnumCifComponents_Next(This: *mut IEnumCifComponents, a: *mut *mut ICifComponent) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, a) } // widl C wrapper
#[inline] // gen:44e605a88127
pub unsafe fn IEnumCifComponents_Release(This: *mut IEnumCifComponents) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:88c24b22127a
pub unsafe fn IEnumCifComponents_Reset(This: *mut IEnumCifComponents) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:974ccd1e0682
pub unsafe fn IInstallEngine2_AddRef(This: *mut IInstallEngine2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5059832e6b0a
pub unsafe fn IInstallEngine2_QueryInterface(This: *mut IInstallEngine2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:fabad9e9a4a4
pub unsafe fn IInstallEngine2_Release(This: *mut IInstallEngine2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8f76b7d99801
pub unsafe fn IInstallEngineCallback_OnComponentProgress(This: *mut IInstallEngineCallback, id: *const ::core::ffi::c_char, phrase: DWORD, string: *const ::core::ffi::c_char, msg_string: *const ::core::ffi::c_char, progress: ULONG, max: ULONG) -> HRESULT { ((*(*This).lpVtbl).OnComponentProgress.unwrap_unchecked())(This, id, phrase, string, msg_string, progress, max) } // widl C wrapper
#[inline] // gen:efc0eaeb009d
pub unsafe fn IInstallEngineCallback_OnEngineProblem(This: *mut IInstallEngineCallback, problem: DWORD, action: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).OnEngineProblem.unwrap_unchecked())(This, problem, action) } // widl C wrapper
#[inline] // gen:0805fe822812
pub unsafe fn IInstallEngineCallback_OnEngineStatusChange(This: *mut IInstallEngineCallback, status: DWORD, substatus: DWORD) -> HRESULT { ((*(*This).lpVtbl).OnEngineStatusChange.unwrap_unchecked())(This, status, substatus) } // widl C wrapper
#[inline] // gen:2f34cf29ced4
pub unsafe fn IInstallEngineCallback_OnStartComponent(This: *mut IInstallEngineCallback, id: *const ::core::ffi::c_char, dl_size: DWORD, install_size: DWORD, string: *const ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).OnStartComponent.unwrap_unchecked())(This, id, dl_size, install_size, string) } // widl C wrapper
#[inline] // gen:c1c2f9830f37
pub unsafe fn IInstallEngineCallback_OnStartInstall(This: *mut IInstallEngineCallback, dl_size: DWORD, install_size: DWORD) -> HRESULT { ((*(*This).lpVtbl).OnStartInstall.unwrap_unchecked())(This, dl_size, install_size) } // widl C wrapper
#[inline] // gen:e8337c3bc756
pub unsafe fn IInstallEngineCallback_OnStopComponent(This: *mut IInstallEngineCallback, id: *const ::core::ffi::c_char, error: HRESULT, phrase: DWORD, string: *const ::core::ffi::c_char, status: DWORD) -> HRESULT { ((*(*This).lpVtbl).OnStopComponent.unwrap_unchecked())(This, id, error, phrase, string, status) } // widl C wrapper
#[inline] // gen:03398d75030e
pub unsafe fn IInstallEngineCallback_OnStopInstall(This: *mut IInstallEngineCallback, error: HRESULT, error_string: *const ::core::ffi::c_char, status: DWORD) -> HRESULT { ((*(*This).lpVtbl).OnStopInstall.unwrap_unchecked())(This, error, error_string, status) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{max};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/inseng/inseng_private.h:49: header-inline `strAtoW` // gen:48e0f4627957
#[allow(dead_code)]
#[inline]
pub unsafe fn strAtoW(str: *const ::core::ffi::c_char) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();

    if !str.is_null() {
        let len: DWORD = MultiByteToWideChar(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0) as DWORD;
        ret = (HeapAlloc(GetProcessHeap(), 0, (len * core::mem::size_of::<WCHAR>() as DWORD) as SIZE_T)).cast();
        if !ret.is_null() {
            MultiByteToWideChar(CP_ACP, 0, str, -1, ret, len as i32);
        }
    }

    ret
}
// dll/win32/inseng/inseng_private.h:33: header-inline `strdupA` // gen:54caf242c005
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupA(src: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let dest: *mut ::core::ffi::c_char = (heap_alloc(strlen(src) + 1)).cast();
    if !dest.is_null() {
        strcpy(dest, src);
    }
    dest
}
// dll/win32/inseng/inseng_private.h:40: header-inline `strdupW` // gen:36d4b79b7b2b
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupW(src: *const WCHAR) -> *mut WCHAR {
    let dest: *mut WCHAR;
    if src.is_null() {
        return core::ptr::null_mut();
    }
    dest = (HeapAlloc(
        GetProcessHeap(),
        0,
        ((lstrlenW(src) as usize + 1) * core::mem::size_of::<WCHAR>()) as SIZE_T,
    )).cast();
    if !dest.is_null() {
        lstrcpyW(dest, src);
    }
    dest
}
// ==== end port macros ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::inseng::inf::inf_file;
pub use crate::inseng::inf::inf_free;
pub use crate::inseng::inf::inf_get_value;
pub use crate::inseng::inf::inf_load;
pub use crate::inseng::inf::inf_next_section;
pub use crate::inseng::inf::inf_section;
pub use crate::inseng::inf::inf_section_get_name;
pub use crate::inseng::inf::inf_section_next_value;
pub use crate::inseng::inf::inf_value;
pub use crate::inseng::inf::inf_value_get_key;
pub use crate::inseng::inf::inf_value_get_value;
pub use crate::inseng::inf::trim;
// ==== end cross-TU definitions ====
