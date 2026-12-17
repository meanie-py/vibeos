//! ddrawex-rust prelude — the single import surface the translated modules use.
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
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
}
extern "system" {
    pub fn DirectDrawCreate( lpGUID: *mut GUID, lplpDD: *mut LPDIRECTDRAW, pUnkOuter: *mut IUnknown, ) -> HRESULT; // amstream-rust/src/prelude.rs // gen:69212f603a31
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
    ) -> ::core::ffi::c_int; // ddraw.c
}
pub use crate::types::IID_IDirectDrawSurface4 as IID_DDrawexPriv; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_ddrawex: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x64\x72\x61\x77\x65\x78\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_ddrawex };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DDERR_INVALIDPARAMS: HRESULT = ((0x80070057u32) as HRESULT); // gen:bc28897fef7d
pub const DD_OK: HRESULT = ((0) as HRESULT); // gen:dbfa6c658ffc
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:716d709b4c99
pub unsafe fn IDirectDraw4_Compact(This: *mut IDirectDraw4) -> HRESULT { ((*(*This).lpVtbl).Compact.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ba2b79991058
pub unsafe fn IDirectDraw4_CreateClipper(This: *mut IDirectDraw4, arg1: DWORD, arg2: *mut LPDIRECTDRAWCLIPPER, arg3: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateClipper.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:4c970678338b
pub unsafe fn IDirectDraw4_CreatePalette(This: *mut IDirectDraw4, arg1: DWORD, arg2: LPPALETTEENTRY, arg3: *mut LPDIRECTDRAWPALETTE, arg4: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreatePalette.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:1a9fbd97f73b
pub unsafe fn IDirectDraw4_CreateSurface(This: *mut IDirectDraw4, arg1: LPDDSURFACEDESC2, arg2: *mut LPDIRECTDRAWSURFACE4, arg3: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSurface.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:8f9442037f67
pub unsafe fn IDirectDraw4_DuplicateSurface(This: *mut IDirectDraw4, arg1: LPDIRECTDRAWSURFACE4, arg2: *mut LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).DuplicateSurface.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:dc395500d0fe
pub unsafe fn IDirectDraw4_EnumDisplayModes(This: *mut IDirectDraw4, arg1: DWORD, arg2: LPDDSURFACEDESC2, arg3: LPVOID, arg4: LPDDENUMMODESCALLBACK2) -> HRESULT { ((*(*This).lpVtbl).EnumDisplayModes.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:2f54ef6a39ef
pub unsafe fn IDirectDraw4_EnumSurfaces(This: *mut IDirectDraw4, arg1: DWORD, arg2: LPDDSURFACEDESC2, arg3: LPVOID, arg4: LPDDENUMSURFACESCALLBACK2) -> HRESULT { ((*(*This).lpVtbl).EnumSurfaces.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:e5481ac55819
pub unsafe fn IDirectDraw4_FlipToGDISurface(This: *mut IDirectDraw4) -> HRESULT { ((*(*This).lpVtbl).FlipToGDISurface.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a81601f338c8
pub unsafe fn IDirectDraw4_GetAvailableVidMem(This: *mut IDirectDraw4, arg1: LPDDSCAPS2, arg2: LPDWORD, arg3: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetAvailableVidMem.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:81d0fee65b74
pub unsafe fn IDirectDraw4_GetCaps(This: *mut IDirectDraw4, arg1: LPDDCAPS, arg2: LPDDCAPS) -> HRESULT { ((*(*This).lpVtbl).GetCaps.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:3d9a96ee7c5c
pub unsafe fn IDirectDraw4_GetDeviceIdentifier(This: *mut IDirectDraw4, arg1: LPDDDEVICEIDENTIFIER, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetDeviceIdentifier.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:113a17c574d7
pub unsafe fn IDirectDraw4_GetDisplayMode(This: *mut IDirectDraw4, arg1: LPDDSURFACEDESC2) -> HRESULT { ((*(*This).lpVtbl).GetDisplayMode.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:1164d3f711a3
pub unsafe fn IDirectDraw4_GetFourCCCodes(This: *mut IDirectDraw4, arg1: LPDWORD, arg2: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetFourCCCodes.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:f55b9755e898
pub unsafe fn IDirectDraw4_GetGDISurface(This: *mut IDirectDraw4, arg1: *mut LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).GetGDISurface.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:d81da32d8f46
pub unsafe fn IDirectDraw4_GetMonitorFrequency(This: *mut IDirectDraw4, arg1: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetMonitorFrequency.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:557712ca6fbf
pub unsafe fn IDirectDraw4_GetScanLine(This: *mut IDirectDraw4, arg1: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetScanLine.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:acb31f4792bf
pub unsafe fn IDirectDraw4_GetSurfaceFromDC(This: *mut IDirectDraw4, arg1: HDC, arg2: *mut LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceFromDC.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:921243b87aea
pub unsafe fn IDirectDraw4_GetVerticalBlankStatus(This: *mut IDirectDraw4, arg1: LPBOOL) -> HRESULT { ((*(*This).lpVtbl).GetVerticalBlankStatus.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:093dd9c7cebb
pub unsafe fn IDirectDraw4_Initialize(This: *mut IDirectDraw4, arg1: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:1146258492c6
pub unsafe fn IDirectDraw4_QueryInterface(This: *mut IDirectDraw4, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObj) } // widl C wrapper
#[inline] // gen:7792365d6e44
pub unsafe fn IDirectDraw4_Release(This: *mut IDirectDraw4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7e555f4809e5
pub unsafe fn IDirectDraw4_RestoreAllSurfaces(This: *mut IDirectDraw4) -> HRESULT { ((*(*This).lpVtbl).RestoreAllSurfaces.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d783705eb20
pub unsafe fn IDirectDraw4_RestoreDisplayMode(This: *mut IDirectDraw4) -> HRESULT { ((*(*This).lpVtbl).RestoreDisplayMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:45483ba54159
pub unsafe fn IDirectDraw4_SetCooperativeLevel(This: *mut IDirectDraw4, arg1: HWND, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:23535b7c2766
pub unsafe fn IDirectDraw4_SetDisplayMode(This: *mut IDirectDraw4, arg1: DWORD, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetDisplayMode.unwrap_unchecked())(This, arg1, arg2, arg3, arg4, arg5) } // widl C wrapper
#[inline] // gen:c90a43750694
pub unsafe fn IDirectDraw4_TestCooperativeLevel(This: *mut IDirectDraw4) -> HRESULT { ((*(*This).lpVtbl).TestCooperativeLevel.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:604078d0f3c8
pub unsafe fn IDirectDraw4_WaitForVerticalBlank(This: *mut IDirectDraw4, arg1: DWORD, arg2: HANDLE) -> HRESULT { ((*(*This).lpVtbl).WaitForVerticalBlank.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:6b909bd2e4cc
pub unsafe fn IDirectDrawSurface3_AddRef(This: *mut IDirectDrawSurface3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:720c4b4fd069
pub unsafe fn IDirectDrawSurface3_Release(This: *mut IDirectDrawSurface3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:94b4f328e78d
pub unsafe fn IDirectDrawSurface4_AddAttachedSurface(This: *mut IDirectDrawSurface4, arg1: LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).AddAttachedSurface.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:a24c5238d4f3
pub unsafe fn IDirectDrawSurface4_AddOverlayDirtyRect(This: *mut IDirectDrawSurface4, arg1: LPRECT) -> HRESULT { ((*(*This).lpVtbl).AddOverlayDirtyRect.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:8828451c1e46
pub unsafe fn IDirectDrawSurface4_AddRef(This: *mut IDirectDrawSurface4) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3e77baf98f41
pub unsafe fn IDirectDrawSurface4_Blt(This: *mut IDirectDrawSurface4, arg1: LPRECT, arg2: LPDIRECTDRAWSURFACE4, arg3: LPRECT, arg4: DWORD, arg5: LPDDBLTFX) -> HRESULT { ((*(*This).lpVtbl).Blt.unwrap_unchecked())(This, arg1, arg2, arg3, arg4, arg5) } // widl C wrapper
#[inline] // gen:8a76c48ab413
pub unsafe fn IDirectDrawSurface4_BltBatch(This: *mut IDirectDrawSurface4, arg1: LPDDBLTBATCH, arg2: DWORD, arg3: DWORD) -> HRESULT { ((*(*This).lpVtbl).BltBatch.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:c95bfe2514e6
pub unsafe fn IDirectDrawSurface4_BltFast(This: *mut IDirectDrawSurface4, arg1: DWORD, arg2: DWORD, arg3: LPDIRECTDRAWSURFACE4, arg4: LPRECT, arg5: DWORD) -> HRESULT { ((*(*This).lpVtbl).BltFast.unwrap_unchecked())(This, arg1, arg2, arg3, arg4, arg5) } // widl C wrapper
#[inline] // gen:3c86ff592ba3
pub unsafe fn IDirectDrawSurface4_ChangeUniquenessValue(This: *mut IDirectDrawSurface4) -> HRESULT { ((*(*This).lpVtbl).ChangeUniquenessValue.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a02ce69f795
pub unsafe fn IDirectDrawSurface4_DeleteAttachedSurface(This: *mut IDirectDrawSurface4, arg1: DWORD, arg2: LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).DeleteAttachedSurface.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:cb00b738685d
pub unsafe fn IDirectDrawSurface4_EnumAttachedSurfaces(This: *mut IDirectDrawSurface4, arg1: LPVOID, arg2: LPDDENUMSURFACESCALLBACK2) -> HRESULT { ((*(*This).lpVtbl).EnumAttachedSurfaces.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:91125c01547b
pub unsafe fn IDirectDrawSurface4_EnumOverlayZOrders(This: *mut IDirectDrawSurface4, arg1: DWORD, arg2: LPVOID, arg3: LPDDENUMSURFACESCALLBACK2) -> HRESULT { ((*(*This).lpVtbl).EnumOverlayZOrders.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:36cd3b87fdca
pub unsafe fn IDirectDrawSurface4_Flip(This: *mut IDirectDrawSurface4, arg1: LPDIRECTDRAWSURFACE4, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).Flip.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:e078e93299b4
pub unsafe fn IDirectDrawSurface4_FreePrivateData(This: *mut IDirectDrawSurface4, arg1: *const GUID) -> HRESULT { ((*(*This).lpVtbl).FreePrivateData.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:47a1a8a75737
pub unsafe fn IDirectDrawSurface4_GetAttachedSurface(This: *mut IDirectDrawSurface4, arg1: LPDDSCAPS2, arg2: *mut LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).GetAttachedSurface.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:3d5dbb240b0e
pub unsafe fn IDirectDrawSurface4_GetBltStatus(This: *mut IDirectDrawSurface4, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetBltStatus.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:8a1550b980bf
pub unsafe fn IDirectDrawSurface4_GetCaps(This: *mut IDirectDrawSurface4, arg1: LPDDSCAPS2) -> HRESULT { ((*(*This).lpVtbl).GetCaps.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:c37092b2855a
pub unsafe fn IDirectDrawSurface4_GetClipper(This: *mut IDirectDrawSurface4, arg1: *mut LPDIRECTDRAWCLIPPER) -> HRESULT { ((*(*This).lpVtbl).GetClipper.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:9cc8ecd2fa48
pub unsafe fn IDirectDrawSurface4_GetColorKey(This: *mut IDirectDrawSurface4, arg1: DWORD, arg2: LPDDCOLORKEY) -> HRESULT { ((*(*This).lpVtbl).GetColorKey.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:c564ff1e24b8
pub unsafe fn IDirectDrawSurface4_GetDC(This: *mut IDirectDrawSurface4, arg1: *mut HDC) -> HRESULT { ((*(*This).lpVtbl).GetDC.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:36c9ac24e443
pub unsafe fn IDirectDrawSurface4_GetFlipStatus(This: *mut IDirectDrawSurface4, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetFlipStatus.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:aa56be43719c
pub unsafe fn IDirectDrawSurface4_GetOverlayPosition(This: *mut IDirectDrawSurface4, arg1: LPLONG, arg2: LPLONG) -> HRESULT { ((*(*This).lpVtbl).GetOverlayPosition.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:5f71a044ade4
pub unsafe fn IDirectDrawSurface4_GetPalette(This: *mut IDirectDrawSurface4, arg1: *mut LPDIRECTDRAWPALETTE) -> HRESULT { ((*(*This).lpVtbl).GetPalette.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:8c3602fb256c
pub unsafe fn IDirectDrawSurface4_GetPixelFormat(This: *mut IDirectDrawSurface4, arg1: LPDDPIXELFORMAT) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:dd1014991436
pub unsafe fn IDirectDrawSurface4_GetPrivateData(This: *mut IDirectDrawSurface4, arg1: *const GUID, arg2: LPVOID, arg3: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetPrivateData.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:bee100f3ac92
pub unsafe fn IDirectDrawSurface4_GetSurfaceDesc(This: *mut IDirectDrawSurface4, arg1: LPDDSURFACEDESC2) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceDesc.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:5d7ec1a573b6
pub unsafe fn IDirectDrawSurface4_GetUniquenessValue(This: *mut IDirectDrawSurface4, arg1: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetUniquenessValue.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:0134e630774b
pub unsafe fn IDirectDrawSurface4_Initialize(This: *mut IDirectDrawSurface4, arg1: LPDIRECTDRAW, arg2: LPDDSURFACEDESC2) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:62948e5f6389
pub unsafe fn IDirectDrawSurface4_IsLost(This: *mut IDirectDrawSurface4) -> HRESULT { ((*(*This).lpVtbl).IsLost.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:630233d69c71
pub unsafe fn IDirectDrawSurface4_Lock(This: *mut IDirectDrawSurface4, arg1: LPRECT, arg2: LPDDSURFACEDESC2, arg3: DWORD, arg4: HANDLE) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:2dd584b78c1d
pub unsafe fn IDirectDrawSurface4_PageLock(This: *mut IDirectDrawSurface4, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).PageLock.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:db4a812e8158
pub unsafe fn IDirectDrawSurface4_PageUnlock(This: *mut IDirectDrawSurface4, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).PageUnlock.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:d5d37d7d6ea5
pub unsafe fn IDirectDrawSurface4_QueryInterface(This: *mut IDirectDrawSurface4, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObj) } // widl C wrapper
#[inline] // gen:ebde23976a29
pub unsafe fn IDirectDrawSurface4_Release(This: *mut IDirectDrawSurface4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:99afaeb39b84
pub unsafe fn IDirectDrawSurface4_ReleaseDC(This: *mut IDirectDrawSurface4, arg1: HDC) -> HRESULT { ((*(*This).lpVtbl).ReleaseDC.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:f6dd777fd44b
pub unsafe fn IDirectDrawSurface4_Restore(This: *mut IDirectDrawSurface4) -> HRESULT { ((*(*This).lpVtbl).Restore.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4b2b681cfdb3
pub unsafe fn IDirectDrawSurface4_SetClipper(This: *mut IDirectDrawSurface4, arg1: LPDIRECTDRAWCLIPPER) -> HRESULT { ((*(*This).lpVtbl).SetClipper.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:3f35e9612215
pub unsafe fn IDirectDrawSurface4_SetColorKey(This: *mut IDirectDrawSurface4, arg1: DWORD, arg2: LPDDCOLORKEY) -> HRESULT { ((*(*This).lpVtbl).SetColorKey.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:ed8128f57a5a
pub unsafe fn IDirectDrawSurface4_SetOverlayPosition(This: *mut IDirectDrawSurface4, arg1: LONG, arg2: LONG) -> HRESULT { ((*(*This).lpVtbl).SetOverlayPosition.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:b53a2528368a
pub unsafe fn IDirectDrawSurface4_SetPalette(This: *mut IDirectDrawSurface4, arg1: LPDIRECTDRAWPALETTE) -> HRESULT { ((*(*This).lpVtbl).SetPalette.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:d5718b38e333
pub unsafe fn IDirectDrawSurface4_SetPrivateData(This: *mut IDirectDrawSurface4, arg1: *const GUID, arg2: LPVOID, arg3: DWORD, arg4: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetPrivateData.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:0e79209cf2f5
pub unsafe fn IDirectDrawSurface4_SetSurfaceDesc(This: *mut IDirectDrawSurface4, arg1: LPDDSURFACEDESC2, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetSurfaceDesc.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:17d7b5e68105
pub unsafe fn IDirectDrawSurface4_Unlock(This: *mut IDirectDrawSurface4, arg1: LPRECT) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:38fe3e5a6613
pub unsafe fn IDirectDrawSurface4_UpdateOverlay(This: *mut IDirectDrawSurface4, arg1: LPRECT, arg2: LPDIRECTDRAWSURFACE4, arg3: LPRECT, arg4: DWORD, arg5: LPDDOVERLAYFX) -> HRESULT { ((*(*This).lpVtbl).UpdateOverlay.unwrap_unchecked())(This, arg1, arg2, arg3, arg4, arg5) } // widl C wrapper
#[inline] // gen:243eebcc3283
pub unsafe fn IDirectDrawSurface4_UpdateOverlayDisplay(This: *mut IDirectDrawSurface4, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).UpdateOverlayDisplay.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:9c9126dfd323
pub unsafe fn IDirectDrawSurface4_UpdateOverlayZOrder(This: *mut IDirectDrawSurface4, arg1: DWORD, arg2: LPDIRECTDRAWSURFACE4) -> HRESULT { ((*(*This).lpVtbl).UpdateOverlayZOrder.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:d356fcd98ae4
pub unsafe fn IDirectDrawSurface_QueryInterface(This: *mut IDirectDrawSurface, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObj) } // widl C wrapper
#[inline] // gen:27675f20eea2
pub unsafe fn IDirectDrawSurface_Release(This: *mut IDirectDrawSurface) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b7584acf0ad0
pub unsafe fn IDirectDraw_QueryInterface(This: *mut IDirectDraw, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObj) } // widl C wrapper
#[inline] // gen:e38f8805f4c0
pub unsafe fn IDirectDraw_Release(This: *mut IDirectDraw) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ef76cfa38f13
pub unsafe fn IDirectDraw_SetCooperativeLevel(This: *mut IDirectDraw, arg1: HWND, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/ddrawex/ddrawex_private.h:40: #define IDirectDrawFactory_AddRef(p) (p)->lpVtbl->AddRef(p) // gen:70779b4e19df
#[allow(unused_macros)]
macro_rules! IDirectDrawFactory_AddRef {
    ($p:expr $(,)?) => {
        ((*(*$p).lpVtbl).AddRef.unwrap_unchecked())($p)
    };
}
#[allow(unused_imports)]
pub(crate) use IDirectDrawFactory_AddRef;
// ==== end port macros ====
