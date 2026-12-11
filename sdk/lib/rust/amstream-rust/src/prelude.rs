//! amstream-rust prelude — the single import surface the translated modules use.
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
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS no-ops as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — no-op MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 PRINTS in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
// UNIMPLEMENTED prints under DBG=1 like debug.h, so it forwards rather than vanishing.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AM_MEDIAEVENT_NONOTIFY: tagAM_MEDIAEVENT_FLAGS = tagAM_MEDIAEVENT_FLAGS_AM_MEDIAEVENT_NONOTIFY; // island enum // gen:0eeba6a87a5f
pub const AM_RENDEREX_RENDERTOEXISTINGRENDERERS: _AM_RENSDEREXFLAGS = _AM_RENSDEREXFLAGS_AM_RENDEREX_RENDERTOEXISTINGRENDERERS; // island enum // gen:c4ff6964f518
pub const AM_SEEKING_AbsolutePositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_AbsolutePositioning; // island enum // gen:f57558033a9a
pub const AM_SEEKING_NoPositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_NoPositioning; // island enum // gen:b087562bf3bb
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const COMPSTAT_ABORT: __WIDL_mmstream_generated_name_0000000C = __WIDL_mmstream_generated_name_0000000C_COMPSTAT_ABORT; // island enum // gen:a70e7427490f
pub const COMPSTAT_NOUPDATEOK: __WIDL_mmstream_generated_name_0000000C = __WIDL_mmstream_generated_name_0000000C_COMPSTAT_NOUPDATEOK; // island enum // gen:23d024dc78fb
pub const COMPSTAT_WAIT: __WIDL_mmstream_generated_name_0000000C = __WIDL_mmstream_generated_name_0000000C_COMPSTAT_WAIT; // island enum // gen:f2325ca7a5dd
pub const EC_COMPLETE: u32 = 1; // evr-rust/src/types_amd64.rs // gen:fd41c63a2ab7
pub const Famine: tagQualityMessageType = tagQualityMessageType_Famine; // island enum // gen:3d8e2bfb12fa
pub const PINDIR_INPUT: _PinDirection = _PinDirection_PINDIR_INPUT; // island enum // gen:2902775cbcf7
pub const PINDIR_OUTPUT: _PinDirection = _PinDirection_PINDIR_OUTPUT; // island enum // gen:2fd95f9ee6ea
pub const STREAMSTATE_RUN: __WIDL_mmstream_generated_name_0000000B = __WIDL_mmstream_generated_name_0000000B_STREAMSTATE_RUN; // island enum // gen:e42ecf6f057a
pub const STREAMSTATE_STOP: __WIDL_mmstream_generated_name_0000000B = __WIDL_mmstream_generated_name_0000000B_STREAMSTATE_STOP; // island enum // gen:9f33eac01e3c
pub const STREAMTYPE_READ: __WIDL_mmstream_generated_name_0000000A = __WIDL_mmstream_generated_name_0000000A_STREAMTYPE_READ; // island enum // gen:c95cdb28ad9f
pub const State_Paused: _FilterState = _FilterState_State_Paused; // island enum // gen:b14b70855898
pub const State_Running: _FilterState = _FilterState_State_Running; // island enum // gen:2413622763d1
pub const State_Stopped: _FilterState = _FilterState_State_Stopped; // island enum // gen:c1dc0b45a622
pub const WAVE_FORMAT_PCM: u32 = 1; // audiosrv-rust/src/types_amd64.rs // gen:a714b3b1550a
extern "C" {
    pub fn abs(_X: ::core::ffi::c_int) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a913ac49f5b9
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn strmbase_dump_media_type(mt: *const AM_MEDIA_TYPE); // quartz-rust/src/prelude.rs // gen:9f1ebbaa1a0d
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CopyMediaType(dest: *mut AM_MEDIA_TYPE, src: *const AM_MEDIA_TYPE) -> HRESULT; // strmbase-rust/src/strmbase/mediatype.rs // gen:9c933841c3b5
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DirectDrawCreate( lpGUID: *mut GUID, lplpDD: *mut LPDIRECTDRAW, pUnkOuter: *mut IUnknown, ) -> HRESULT; // dxdiag-rust/src/prelude.rs // gen:f002fb00b442
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FreeMediaType(pMediaType: *mut AM_MEDIA_TYPE); // quartz-rust/src/prelude.rs // gen:bcddae8e537d
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn InitializeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:2e9ad6da207d
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SleepConditionVariableCS(ConditionVariable: PRTL_CONDITION_VARIABLE, CriticalSection: PRTL_CRITICAL_SECTION, Timeout: DWORD,) -> BOOL; // kernel32-vista-rust/src/sync.rs // gen:a1992efda5d9
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WakeAllConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:e164de514767
    pub fn WakeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:328d4f042ce9
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::amstream::multimedia::multimedia_stream_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// CONDITION_VARIABLE: c2rust, ddrawstream.c
pub type CONDITION_VARIABLE = RTL_CONDITION_VARIABLE;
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
    ) -> ::core::ffi::c_int; // audiodata.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_quartz: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x71\x75\x61\x72\x74\x7a\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_quartz };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DDERR_INVALIDSURFACETYPE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((592) as c_uint))) as HRESULT); // gen:3f174a63b705
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:f8a660e93f8e
pub unsafe fn IAMMediaStream_AddRef(This: *mut IAMMediaStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6d0e7438c1c3
pub unsafe fn IAMMediaStream_AllocateSample(This: *mut IAMMediaStream, dwFlags: DWORD, ppSample: *mut *mut IStreamSample) -> HRESULT { ((*(*This).lpVtbl).AllocateSample.unwrap_unchecked())(This, dwFlags, ppSample) } // widl C wrapper
#[inline] // gen:206f404f52e9
pub unsafe fn IAMMediaStream_CreateSharedSample(This: *mut IAMMediaStream, pExistingSample: *mut IStreamSample, dwFlags: DWORD, ppNewSample: *mut *mut IStreamSample) -> HRESULT { ((*(*This).lpVtbl).CreateSharedSample.unwrap_unchecked())(This, pExistingSample, dwFlags, ppNewSample) } // widl C wrapper
#[inline] // gen:06e358c34ee6
pub unsafe fn IAMMediaStream_GetInformation(This: *mut IAMMediaStream, pPurposeId: *mut MSPID, pType: *mut STREAM_TYPE) -> HRESULT { ((*(*This).lpVtbl).GetInformation.unwrap_unchecked())(This, pPurposeId, pType) } // widl C wrapper
#[inline] // gen:6419721e277f
pub unsafe fn IAMMediaStream_GetMultiMediaStream(This: *mut IAMMediaStream, ppMultiMediaStream: *mut *mut IMultiMediaStream) -> HRESULT { ((*(*This).lpVtbl).GetMultiMediaStream.unwrap_unchecked())(This, ppMultiMediaStream) } // widl C wrapper
#[inline] // gen:2481983ecd0f
pub unsafe fn IAMMediaStream_Initialize(This: *mut IAMMediaStream, pSourceObject: *mut IUnknown, dwFlags: DWORD, PurposeId: REFMSPID, StreamType: STREAM_TYPE) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pSourceObject, dwFlags, PurposeId, StreamType) } // widl C wrapper
#[inline] // gen:cfdb5f6263c9
pub unsafe fn IAMMediaStream_JoinAMMultiMediaStream(This: *mut IAMMediaStream, pAMMultiMediaStream: *mut IAMMultiMediaStream) -> HRESULT { ((*(*This).lpVtbl).JoinAMMultiMediaStream.unwrap_unchecked())(This, pAMMultiMediaStream) } // widl C wrapper
#[inline] // gen:331d46d3ead1
pub unsafe fn IAMMediaStream_JoinFilter(This: *mut IAMMediaStream, pMediaStreamFilter: *mut IMediaStreamFilter) -> HRESULT { ((*(*This).lpVtbl).JoinFilter.unwrap_unchecked())(This, pMediaStreamFilter) } // widl C wrapper
#[inline] // gen:17fd593d411d
pub unsafe fn IAMMediaStream_JoinFilterGraph(This: *mut IAMMediaStream, pFilterGraph: *mut IFilterGraph) -> HRESULT { ((*(*This).lpVtbl).JoinFilterGraph.unwrap_unchecked())(This, pFilterGraph) } // widl C wrapper
#[inline] // gen:0630abb9546b
pub unsafe fn IAMMediaStream_QueryInterface(This: *mut IAMMediaStream, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b021a5bb6fb5
pub unsafe fn IAMMediaStream_Release(This: *mut IAMMediaStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0f58fe55df45
pub unsafe fn IAMMediaStream_SendEndOfStream(This: *mut IAMMediaStream, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SendEndOfStream.unwrap_unchecked())(This, dwFlags) } // widl C wrapper
#[inline] // gen:270f8dbac5be
pub unsafe fn IAMMediaStream_SetSameFormat(This: *mut IAMMediaStream, pStreamThatHasDesiredFormat: *mut IMediaStream, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetSameFormat.unwrap_unchecked())(This, pStreamThatHasDesiredFormat, dwFlags) } // widl C wrapper
#[inline] // gen:8c43d0bbcd4b
pub unsafe fn IAMMediaStream_SetState(This: *mut IAMMediaStream, State: FILTER_STATE) -> HRESULT { ((*(*This).lpVtbl).SetState.unwrap_unchecked())(This, State) } // widl C wrapper
#[inline] // gen:575d843cfbe8
pub unsafe fn IAMMultiMediaStream_AddRef(This: *mut IAMMultiMediaStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7616bdb2ea82
pub unsafe fn IAMMultiMediaStream_Initialize(This: *mut IAMMultiMediaStream, StreamType: STREAM_TYPE, dwFlags: DWORD, pFilterGraph: *mut IGraphBuilder) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, StreamType, dwFlags, pFilterGraph) } // widl C wrapper
#[inline] // gen:cdf300546a51
pub unsafe fn IAMMultiMediaStream_SetState(This: *mut IAMMultiMediaStream, NewState: STREAM_STATE) -> HRESULT { ((*(*This).lpVtbl).SetState.unwrap_unchecked())(This, NewState) } // widl C wrapper
#[inline] // gen:0f2104776bf0
pub unsafe fn IAudioData_AddRef(This: *mut IAudioData) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fab4537c4dba
pub unsafe fn IAudioData_GetInfo(This: *mut IAudioData, pdwLength: *mut DWORD, ppbData: *mut *mut BYTE, pcbActualData: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetInfo.unwrap_unchecked())(This, pdwLength, ppbData, pcbActualData) } // widl C wrapper
#[inline] // gen:57e8b0ae9d57
pub unsafe fn IAudioData_Release(This: *mut IAudioData) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8eb86248ae0b
pub unsafe fn IAudioData_SetActual(This: *mut IAudioData, cbDataValid: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetActual.unwrap_unchecked())(This, cbDataValid) } // widl C wrapper
#[inline] // gen:25a4e17d8dc4
pub unsafe fn IAudioStreamSample_AddRef(This: *mut IAudioStreamSample) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fd176083aab
pub unsafe fn IBaseFilter_AddRef(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:58943aad6c87
pub unsafe fn IBaseFilter_EnumPins(This: *mut IBaseFilter, ppEnum: *mut *mut IEnumPins) -> HRESULT { ((*(*This).lpVtbl).EnumPins.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:cf9c7cfd4955
pub unsafe fn IBaseFilter_Release(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4afeca0fb7e3
pub unsafe fn IDirectDrawMediaStream_GetDirectDraw(This: *mut IDirectDrawMediaStream, ppDirectDraw: *mut *mut IDirectDraw) -> HRESULT { ((*(*This).lpVtbl).GetDirectDraw.unwrap_unchecked())(This, ppDirectDraw) } // widl C wrapper
#[inline] // gen:1ece24f97a2e
pub unsafe fn IDirectDrawMediaStream_SetFormat(This: *mut IDirectDrawMediaStream, pDDSurfaceDesc: *const DDSURFACEDESC, pDirectDrawPalette: *mut IDirectDrawPalette) -> HRESULT { ((*(*This).lpVtbl).SetFormat.unwrap_unchecked())(This, pDDSurfaceDesc, pDirectDrawPalette) } // widl C wrapper
#[inline] // gen:071003a2b71e
pub unsafe fn IDirectDrawStreamSample_AddRef(This: *mut IDirectDrawStreamSample) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4ae628d59607
pub unsafe fn IDirectDrawStreamSample_Release(This: *mut IDirectDrawStreamSample) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b0b37b514295
pub unsafe fn IDirectDrawSurface_AddRef(This: *mut IDirectDrawSurface) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:76b4924e8ef8
pub unsafe fn IDirectDrawSurface_GetSurfaceDesc(This: *mut IDirectDrawSurface, arg1: LPDDSURFACEDESC) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceDesc.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:7c0f227c7159
pub unsafe fn IDirectDrawSurface_Lock(This: *mut IDirectDrawSurface, arg1: LPRECT, arg2: LPDDSURFACEDESC, arg3: DWORD, arg4: HANDLE) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:27675f20eea2
pub unsafe fn IDirectDrawSurface_Release(This: *mut IDirectDrawSurface) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a39e344e00c5
pub unsafe fn IDirectDrawSurface_Unlock(This: *mut IDirectDrawSurface, arg1: LPVOID) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:568f677ee1f2
pub unsafe fn IDirectDraw_AddRef(This: *mut IDirectDraw) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c9d67c414dc1
pub unsafe fn IDirectDraw_CreateSurface(This: *mut IDirectDraw, arg1: LPDDSURFACEDESC, arg2: *mut LPDIRECTDRAWSURFACE, arg3: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSurface.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:895026269e5b
pub unsafe fn IDirectDraw_GetDisplayMode(This: *mut IDirectDraw, arg1: LPDDSURFACEDESC) -> HRESULT { ((*(*This).lpVtbl).GetDisplayMode.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:e38f8805f4c0
pub unsafe fn IDirectDraw_Release(This: *mut IDirectDraw) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ef76cfa38f13
pub unsafe fn IDirectDraw_SetCooperativeLevel(This: *mut IDirectDraw, arg1: HWND, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:ca77a65d2411
pub unsafe fn IEnumMediaTypes_AddRef(This: *mut IEnumMediaTypes) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b8b805f79e9e
pub unsafe fn IEnumPins_AddRef(This: *mut IEnumPins) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1f1f5561228
pub unsafe fn IEnumPins_Next(This: *mut IEnumPins, cPins: ULONG, ppPins: *mut *mut IPin, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cPins, ppPins, pcFetched) } // widl C wrapper
#[inline] // gen:7778fa45b19f
pub unsafe fn IEnumPins_Release(This: *mut IEnumPins) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d2d4d8c68be7
pub unsafe fn IFilterGraph2_Release(This: *mut IFilterGraph2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ef826043c5b
pub unsafe fn IFilterGraph2_RenderEx(This: *mut IFilterGraph2, pPinOut: *mut IPin, dwFlags: DWORD, pvContext: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).RenderEx.unwrap_unchecked())(This, pPinOut, dwFlags, pvContext) } // widl C wrapper
#[inline] // gen:682686eeeae4
pub unsafe fn IFilterGraph_AddRef(This: *mut IFilterGraph) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f7b809959760
pub unsafe fn IFilterGraph_ConnectDirect(This: *mut IFilterGraph, ppinOut: *mut IPin, ppinIn: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ConnectDirect.unwrap_unchecked())(This, ppinOut, ppinIn, pmt) } // widl C wrapper
#[inline] // gen:23c10b879ed3
pub unsafe fn IFilterGraph_Disconnect(This: *mut IFilterGraph, ppin: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This, ppin) } // widl C wrapper
#[inline] // gen:761d063f076e
pub unsafe fn IFilterGraph_QueryInterface(This: *mut IFilterGraph, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:af7522f52663
pub unsafe fn IGraphBuilder_AddFilter(This: *mut IGraphBuilder, pFilter: *mut IBaseFilter, pName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).AddFilter.unwrap_unchecked())(This, pFilter, pName) } // widl C wrapper
#[inline] // gen:1d93781f384f
pub unsafe fn IGraphBuilder_AddRef(This: *mut IGraphBuilder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c0c7dc94a49b
pub unsafe fn IGraphBuilder_AddSourceFilter(This: *mut IGraphBuilder, lpcwstrFileName: LPCWSTR, lpcwstrFilterName: LPCWSTR, ppFilter: *mut *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).AddSourceFilter.unwrap_unchecked())(This, lpcwstrFileName, lpcwstrFilterName, ppFilter) } // widl C wrapper
#[inline] // gen:e1c33778459b
pub unsafe fn IGraphBuilder_QueryInterface(This: *mut IGraphBuilder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7d16d9427de2
pub unsafe fn IGraphBuilder_Release(This: *mut IGraphBuilder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ecd0b5a633c5
pub unsafe fn IGraphBuilder_Render(This: *mut IGraphBuilder, ppinOut: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Render.unwrap_unchecked())(This, ppinOut) } // widl C wrapper
#[inline] // gen:000d6ff7bfe2
pub unsafe fn IMediaControl_GetState(This: *mut IMediaControl, msTimeout: LONG, pfs: *mut OAFilterState) -> HRESULT { ((*(*This).lpVtbl).GetState.unwrap_unchecked())(This, msTimeout, pfs) } // widl C wrapper
#[inline] // gen:052845765645
pub unsafe fn IMediaControl_Release(This: *mut IMediaControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:168d10313c70
pub unsafe fn IMediaControl_Run(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Run.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:51930ff33468
pub unsafe fn IMediaControl_Stop(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41bd1e2488ee
pub unsafe fn IMediaEventEx_GetEventHandle(This: *mut IMediaEventEx, hEvent: *mut OAEVENT) -> HRESULT { ((*(*This).lpVtbl).GetEventHandle.unwrap_unchecked())(This, hEvent) } // widl C wrapper
#[inline] // gen:ff29c29d0446
pub unsafe fn IMediaEventEx_Release(This: *mut IMediaEventEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:457aa2f76af1
pub unsafe fn IMediaEventEx_SetNotifyFlags(This: *mut IMediaEventEx, lNoNotifyFlags: LONG) -> HRESULT { ((*(*This).lpVtbl).SetNotifyFlags.unwrap_unchecked())(This, lNoNotifyFlags) } // widl C wrapper
#[inline] // gen:e7f5d49ad562
pub unsafe fn IMediaEventSink_Notify(This: *mut IMediaEventSink, EventCode: LONG, EventParam1: LONG_PTR, EventParam2: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, EventCode, EventParam1, EventParam2) } // widl C wrapper
#[inline] // gen:294f12e8e0ee
pub unsafe fn IMediaEventSink_Release(This: *mut IMediaEventSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:31af2a616547
pub unsafe fn IMediaFilter_Release(This: *mut IMediaFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:406a336c41c6
pub unsafe fn IMediaFilter_SetSyncSource(This: *mut IMediaFilter, pClock: *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).SetSyncSource.unwrap_unchecked())(This, pClock) } // widl C wrapper
#[inline] // gen:e9ce682e5d25
pub unsafe fn IMediaSample_AddRef(This: *mut IMediaSample) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9e11368b184f
pub unsafe fn IMediaSample_GetActualDataLength(This: *mut IMediaSample) -> LONG { ((*(*This).lpVtbl).GetActualDataLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ada4286f22b
pub unsafe fn IMediaSample_GetPointer(This: *mut IMediaSample, ppBuffer: *mut *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).GetPointer.unwrap_unchecked())(This, ppBuffer) } // widl C wrapper
#[inline] // gen:3951092866d0
pub unsafe fn IMediaSample_GetTime(This: *mut IMediaSample, pTimeStart: *mut REFERENCE_TIME, pTimeEnd: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:da2b06d851cc
pub unsafe fn IMediaSample_Release(This: *mut IMediaSample) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:31079dbbd068
pub unsafe fn IMediaSeeking_GetDuration(This: *mut IMediaSeeking, pDuration: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetDuration.unwrap_unchecked())(This, pDuration) } // widl C wrapper
#[inline] // gen:bbb75a59a859
pub unsafe fn IMediaSeeking_GetStopPosition(This: *mut IMediaSeeking, pStop: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetStopPosition.unwrap_unchecked())(This, pStop) } // widl C wrapper
#[inline] // gen:4640a5e50c05
pub unsafe fn IMediaSeeking_IsFormatSupported(This: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).IsFormatSupported.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:a1cd0419d8b3
pub unsafe fn IMediaSeeking_Release(This: *mut IMediaSeeking) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ff5130e7291
pub unsafe fn IMediaSeeking_SetPositions(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG, dwCurrentFlags: DWORD, pStop: *mut LONGLONG, dwStopFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetPositions.unwrap_unchecked())(This, pCurrent, dwCurrentFlags, pStop, dwStopFlags) } // widl C wrapper
#[inline] // gen:f0123c0e611e
pub unsafe fn IMediaStreamFilter_AddMediaStream(This: *mut IMediaStreamFilter, pAMMediaStream: *mut IAMMediaStream) -> HRESULT { ((*(*This).lpVtbl).AddMediaStream.unwrap_unchecked())(This, pAMMediaStream) } // widl C wrapper
#[inline] // gen:94dda4227054
pub unsafe fn IMediaStreamFilter_AddRef(This: *mut IMediaStreamFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:352347a492cd
pub unsafe fn IMediaStreamFilter_EndOfStream(This: *mut IMediaStreamFilter) -> HRESULT { ((*(*This).lpVtbl).EndOfStream.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ef208394e50
pub unsafe fn IMediaStreamFilter_EnumMediaStreams(This: *mut IMediaStreamFilter, Index: LONG, ppMediaStream: *mut *mut IMediaStream) -> HRESULT { ((*(*This).lpVtbl).EnumMediaStreams.unwrap_unchecked())(This, Index, ppMediaStream) } // widl C wrapper
#[inline] // gen:96681ebca22b
pub unsafe fn IMediaStreamFilter_Flush(This: *mut IMediaStreamFilter, bCancelEOS: BOOL) -> HRESULT { ((*(*This).lpVtbl).Flush.unwrap_unchecked())(This, bCancelEOS) } // widl C wrapper
#[inline] // gen:0c00ca20ad11
pub unsafe fn IMediaStreamFilter_GetCurrentStreamTime(This: *mut IMediaStreamFilter, pCurrentStreamTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetCurrentStreamTime.unwrap_unchecked())(This, pCurrentStreamTime) } // widl C wrapper
#[inline] // gen:cc84e45b4f7b
pub unsafe fn IMediaStreamFilter_GetMediaStream(This: *mut IMediaStreamFilter, idPurpose: REFMSPID, ppMediaStream: *mut *mut IMediaStream) -> HRESULT { ((*(*This).lpVtbl).GetMediaStream.unwrap_unchecked())(This, idPurpose, ppMediaStream) } // widl C wrapper
#[inline] // gen:309a63d34755
pub unsafe fn IMediaStreamFilter_QueryInterface(This: *mut IMediaStreamFilter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:11142ed10663
pub unsafe fn IMediaStreamFilter_Release(This: *mut IMediaStreamFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6f85562b1978
pub unsafe fn IMediaStreamFilter_SupportSeeking(This: *mut IMediaStreamFilter, bRenderer: BOOL) -> HRESULT { ((*(*This).lpVtbl).SupportSeeking.unwrap_unchecked())(This, bRenderer) } // widl C wrapper
#[inline] // gen:337a2ec2c045
pub unsafe fn IMediaStreamFilter_WaitUntil(This: *mut IMediaStreamFilter, WaitStreamTime: REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).WaitUntil.unwrap_unchecked())(This, WaitStreamTime) } // widl C wrapper
#[inline] // gen:86c4a845f436
pub unsafe fn IMediaStream_AddRef(This: *mut IMediaStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1605bb670b47
pub unsafe fn IMediaStream_Release(This: *mut IMediaStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c7d906687c86
pub unsafe fn IMemAllocator_AddRef(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7211da6f6c74
pub unsafe fn IMemAllocator_Release(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:03f5c94ac9b5
pub unsafe fn IMultiMediaStream_AddRef(This: *mut IMultiMediaStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:350786c492f2
pub unsafe fn IMultiMediaStream_Release(This: *mut IMultiMediaStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c21039cb289d
pub unsafe fn IPin_AddRef(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:edb8751cdd1a
pub unsafe fn IPin_ConnectedTo(This: *mut IPin, pPin: *mut *mut IPin) -> HRESULT { ((*(*This).lpVtbl).ConnectedTo.unwrap_unchecked())(This, pPin) } // widl C wrapper
#[inline] // gen:1876dda2ab9d
pub unsafe fn IPin_QueryAccept(This: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).QueryAccept.unwrap_unchecked())(This, pmt) } // widl C wrapper
#[inline] // gen:2040501a8c37
pub unsafe fn IPin_QueryDirection(This: *mut IPin, pPinDir: *mut PIN_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).QueryDirection.unwrap_unchecked())(This, pPinDir) } // widl C wrapper
#[inline] // gen:e628a2cc481e
pub unsafe fn IPin_QueryId(This: *mut IPin, Id: *mut LPWSTR) -> HRESULT { ((*(*This).lpVtbl).QueryId.unwrap_unchecked())(This, Id) } // widl C wrapper
#[inline] // gen:9c1e5b15e80e
pub unsafe fn IPin_QueryInterface(This: *mut IPin, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:dbbb41c5d551
pub unsafe fn IPin_Release(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bf92d30dd1d1
pub unsafe fn IQualityControl_Notify(This: *mut IQualityControl, pSelf: *mut IBaseFilter, q: Quality) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, pSelf, q) } // widl C wrapper
#[inline] // gen:c2fe7e05d81f
pub unsafe fn IQualityControl_Release(This: *mut IQualityControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73d8cdb9c42d
pub unsafe fn IReferenceClock_AddRef(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d098bc113e1b
pub unsafe fn IReferenceClock_AdviseTime(This: *mut IReferenceClock, baseTime: REFERENCE_TIME, streamTime: REFERENCE_TIME, hEvent: HEVENT, pdwAdviseCookie: *mut DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).AdviseTime.unwrap_unchecked())(This, baseTime, streamTime, hEvent, pdwAdviseCookie) } // widl C wrapper
#[inline] // gen:1137c42638f3
pub unsafe fn IReferenceClock_GetTime(This: *mut IReferenceClock, pTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTime) } // widl C wrapper
#[inline] // gen:10d7957abd0b
pub unsafe fn IReferenceClock_Release(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c67879103b55
pub unsafe fn IReferenceClock_Unadvise(This: *mut IReferenceClock, dwAdviseCookie: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).Unadvise.unwrap_unchecked())(This, dwAdviseCookie) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const MS_E_BUSY: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | (((6 + 0x400)) as c_uint))) as HRESULT); // gen:99700ef7be72
pub const MS_E_NOSTREAM: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | (((3 + 0x400)) as c_uint))) as HRESULT); // gen:3eec9c60f45c
pub const MS_E_NOTINIT: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | (((7 + 0x400)) as c_uint))) as HRESULT); // gen:ba70e0322c17
pub const MS_E_NOTRUNNING: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | (((10 + 0x400)) as c_uint))) as HRESULT); // gen:50b30059f8c9
pub const MS_E_PURPOSEID: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | (((2 + 0x400)) as c_uint))) as HRESULT); // gen:969756954e18
pub const MS_E_SAMPLEALLOC: HRESULT = (((((((1) as c_uint) << 31) | (((4) as c_uint) << 16)) | (((1 + 0x400)) as c_uint))) as HRESULT); // gen:9dd5b12e76aa
pub const MS_S_ENDOFSTREAM: HRESULT = (((((((0) as c_uint) << 31) | (((4) as c_uint) << 16)) | ((3) as c_uint))) as HRESULT); // gen:ff3244298786
pub const MS_S_NOUPDATE: HRESULT = (((((((0) as c_uint) << 31) | (((4) as c_uint) << 16)) | ((2) as c_uint))) as HRESULT); // gen:02a815391223
pub const MS_S_PENDING: HRESULT = (((((((0) as c_uint) << 31) | (((4) as c_uint) << 16)) | ((1) as c_uint))) as HRESULT); // gen:195c028a3b73
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VFW_E_ALREADY_COMMITTED: HRESULT = ((0x8004020Fu32) as HRESULT); // gen:9cf327580e19
pub const VFW_E_ALREADY_CONNECTED: HRESULT = ((0x80040204u32) as HRESULT); // gen:24efc6923c04
pub const VFW_E_BADALIGN: HRESULT = ((0x8004020Eu32) as HRESULT); // gen:5d7add34d1b0
pub const VFW_E_CANNOT_CONNECT: HRESULT = ((0x80040217u32) as HRESULT); // gen:ad10955d7878
pub const VFW_E_CANNOT_RENDER: HRESULT = ((0x80040218u32) as HRESULT); // gen:62b2e8331744
pub const VFW_E_INVALID_DIRECTION: HRESULT = ((0x80040208u32) as HRESULT); // gen:a471c8598eab
pub const VFW_E_NOT_COMMITTED: HRESULT = ((0x80040211u32) as HRESULT); // gen:a245d0ec36bf
pub const VFW_E_NOT_CONNECTED: HRESULT = ((0x80040209u32) as HRESULT); // gen:6f0710f9a94d
pub const VFW_E_NOT_FOUND: HRESULT = ((0x80040216u32) as HRESULT); // gen:ff922b6f09eb
pub const VFW_E_NO_ALLOCATOR: HRESULT = ((0x8004020Au32) as HRESULT); // gen:bad36a564433
pub const VFW_E_TYPE_NOT_ACCEPTED: HRESULT = ((0x8004022Au32) as HRESULT); // gen:43dd54fc9c89
pub const VFW_E_WRONG_STATE: HRESULT = ((0x80040227u32) as HRESULT); // gen:52d1a15b3ca5
pub const VFW_S_PARTIAL_RENDER: HRESULT = ((0x00040242) as HRESULT); // gen:016a9e8b24de
pub use crate::{IsEqualIID, max, min};
// ==== end SDK header macros ====
