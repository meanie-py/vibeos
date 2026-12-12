//! mciqtz32-rust prelude — the single import surface the translated modules use.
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

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CreateWindowW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExW(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b7f7e1f8fe7d
#[macro_export] macro_rules! HWND_32 { ($p0:expr $(,)?) => { (((($p0) as ULONG_PTR)) as HWND) }; } // gen:e60cdcc949f9
#[macro_export] macro_rules! MAKEMCIRESOURCE { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LRESULT) }; } // gen:fc9149184b0a
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
#[inline] // gen:bd29ca5a1005
pub unsafe fn IBasicAudio_Release(This: *mut IBasicAudio) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:eaef2794c7b7
pub unsafe fn IBasicAudio_put_Volume(This: *mut IBasicAudio, lVolume: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Volume.unwrap_unchecked())(This, lVolume) } // widl C wrapper
#[inline] // gen:67cbfcb84d92
pub unsafe fn IBasicVideo_GetCurrentImage(This: *mut IBasicVideo, pBufferSize: *mut LONG, pDIBImage: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetCurrentImage.unwrap_unchecked())(This, pBufferSize, pDIBImage) } // widl C wrapper
#[inline] // gen:7e2e731a5fb7
pub unsafe fn IBasicVideo_GetDestinationPosition(This: *mut IBasicVideo, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetDestinationPosition.unwrap_unchecked())(This, pLeft, pTop, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:abad6c7778dc
pub unsafe fn IBasicVideo_GetSourcePosition(This: *mut IBasicVideo, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetSourcePosition.unwrap_unchecked())(This, pLeft, pTop, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:9fc60512f992
pub unsafe fn IBasicVideo_GetVideoSize(This: *mut IBasicVideo, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetVideoSize.unwrap_unchecked())(This, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:ec24249ee7d9
pub unsafe fn IBasicVideo_Release(This: *mut IBasicVideo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const IDC_ARROW: LPSTR = 0x7f00usize as LPSTR; // gen:cb083e51aa48
#[inline] // gen:e1c33778459b
pub unsafe fn IGraphBuilder_QueryInterface(This: *mut IGraphBuilder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7d16d9427de2
pub unsafe fn IGraphBuilder_Release(This: *mut IGraphBuilder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1adacd730de7
pub unsafe fn IGraphBuilder_RenderFile(This: *mut IGraphBuilder, lpcwstrFile: LPCWSTR, lpcwstrPlayList: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).RenderFile.unwrap_unchecked())(This, lpcwstrFile, lpcwstrPlayList) } // widl C wrapper
#[inline] // gen:000d6ff7bfe2
pub unsafe fn IMediaControl_GetState(This: *mut IMediaControl, msTimeout: LONG, pfs: *mut OAFilterState) -> HRESULT { ((*(*This).lpVtbl).GetState.unwrap_unchecked())(This, msTimeout, pfs) } // widl C wrapper
#[inline] // gen:af3b78df3037
pub unsafe fn IMediaControl_Pause(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Pause.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:052845765645
pub unsafe fn IMediaControl_Release(This: *mut IMediaControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:168d10313c70
pub unsafe fn IMediaControl_Run(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Run.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:51930ff33468
pub unsafe fn IMediaControl_Stop(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2fffdab18211
pub unsafe fn IMediaEvent_FreeEventParams(This: *mut IMediaEvent, lEvCode: LONG, lParam1: LONG_PTR, lParam2: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).FreeEventParams.unwrap_unchecked())(This, lEvCode, lParam1, lParam2) } // widl C wrapper
#[inline] // gen:c95dafa2913f
pub unsafe fn IMediaEvent_GetEvent(This: *mut IMediaEvent, lEventCode: *mut LONG, lParam1: *mut LONG_PTR, lParam2: *mut LONG_PTR, msTimeout: LONG) -> HRESULT { ((*(*This).lpVtbl).GetEvent.unwrap_unchecked())(This, lEventCode, lParam1, lParam2, msTimeout) } // widl C wrapper
#[inline] // gen:f5d27476cc19
pub unsafe fn IMediaEvent_GetEventHandle(This: *mut IMediaEvent, hEvent: *mut OAEVENT) -> HRESULT { ((*(*This).lpVtbl).GetEventHandle.unwrap_unchecked())(This, hEvent) } // widl C wrapper
#[inline] // gen:15a3ca56a8f7
pub unsafe fn IMediaEvent_Release(This: *mut IMediaEvent) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:acea297e6ecf
pub unsafe fn IMediaSeeking_GetCurrentPosition(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetCurrentPosition.unwrap_unchecked())(This, pCurrent) } // widl C wrapper
#[inline] // gen:31079dbbd068
pub unsafe fn IMediaSeeking_GetDuration(This: *mut IMediaSeeking, pDuration: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetDuration.unwrap_unchecked())(This, pDuration) } // widl C wrapper
#[inline] // gen:a560e5bc5364
pub unsafe fn IMediaSeeking_GetTimeFormat(This: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetTimeFormat.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:a1cd0419d8b3
pub unsafe fn IMediaSeeking_Release(This: *mut IMediaSeeking) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ff5130e7291
pub unsafe fn IMediaSeeking_SetPositions(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG, dwCurrentFlags: DWORD, pStop: *mut LONGLONG, dwStopFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetPositions.unwrap_unchecked())(This, pCurrent, dwCurrentFlags, pStop, dwStopFlags) } // widl C wrapper
#[inline] // gen:c2f61dd92a71
pub unsafe fn IMediaSeeking_SetTimeFormat(This: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).SetTimeFormat.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:22ea63caa8bb
pub unsafe fn IVideoWindow_Release(This: *mut IVideoWindow) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:21ff6019cfc7
pub unsafe fn IVideoWindow_SetWindowPosition(This: *mut IVideoWindow, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT { ((*(*This).lpVtbl).SetWindowPosition.unwrap_unchecked())(This, Left, Top, Width, Height) } // widl C wrapper
#[inline] // gen:627c4efb2935
pub unsafe fn IVideoWindow_get_Owner(This: *mut IVideoWindow, Owner: *mut OAHWND) -> HRESULT { ((*(*This).lpVtbl).get_Owner.unwrap_unchecked())(This, Owner) } // widl C wrapper
#[inline] // gen:2d08c712e036
pub unsafe fn IVideoWindow_get_Visible(This: *mut IVideoWindow, pVisible: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Visible.unwrap_unchecked())(This, pVisible) } // widl C wrapper
#[inline] // gen:42d5cf6116b8
pub unsafe fn IVideoWindow_put_AutoShow(This: *mut IVideoWindow, AutoShow: LONG) -> HRESULT { ((*(*This).lpVtbl).put_AutoShow.unwrap_unchecked())(This, AutoShow) } // widl C wrapper
#[inline] // gen:f51d1ea649a7
pub unsafe fn IVideoWindow_put_MessageDrain(This: *mut IVideoWindow, Drain: OAHWND) -> HRESULT { ((*(*This).lpVtbl).put_MessageDrain.unwrap_unchecked())(This, Drain) } // widl C wrapper
#[inline] // gen:fdc5adaec004
pub unsafe fn IVideoWindow_put_Owner(This: *mut IVideoWindow, Owner: OAHWND) -> HRESULT { ((*(*This).lpVtbl).put_Owner.unwrap_unchecked())(This, Owner) } // widl C wrapper
#[inline] // gen:8f8fcad8ebcd
pub unsafe fn IVideoWindow_put_Visible(This: *mut IVideoWindow, Visible: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Visible.unwrap_unchecked())(This, Visible) } // widl C wrapper
#[inline] // gen:4ee1ac6aa5b6
pub unsafe fn IVideoWindow_put_WindowStyle(This: *mut IVideoWindow, WindowStyle: LONG) -> HRESULT { ((*(*This).lpVtbl).put_WindowStyle.unwrap_unchecked())(This, WindowStyle) } // widl C wrapper
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{CreateWindowW, HWND_32, MAKEMCIRESOURCE, max};
// ==== end SDK header macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AM_SEEKING_AbsolutePositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_AbsolutePositioning; // island enum // gen:f57558033a9a
pub const AM_SEEKING_NoPositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_NoPositioning; // island enum // gen:b087562bf3bb
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const COINIT_MULTITHREADED: tagCOINIT = tagCOINIT_COINIT_MULTITHREADED; // island enum // gen:ebc1ee629743
pub const EC_COMPLETE: u32 = 1; // amstream-rust/src/prelude.rs // gen:2ee66ac0a61d
pub const MCI_FORMAT_RETURN_BASE: i32 = 0x215; // mciavi32-rust/src/prelude.rs // gen:1aafb9e1b497
pub const State_Paused: _FilterState = _FilterState_State_Paused; // island enum // gen:b14b70855898
pub const State_Running: _FilterState = _FilterState_State_Running; // island enum // gen:2413622763d1
pub const State_Stopped: _FilterState = _FilterState_State_Stopped; // island enum // gen:c1dc0b45a622
extern "C" {
    pub fn log10(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:9f652d43da42
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub static CLSID_FilterGraph: GUID; // amstream-rust/src/types_amd64.rs // gen:4079bdd5c1f0
    pub static TIME_FORMAT_FRAME: GUID; // amstream-rust/src/types_amd64.rs // gen:d028bbd64802
    pub static TIME_FORMAT_MEDIA_TIME: GUID; // amstream-rust/src/types_amd64.rs // gen:044dca817462
}
extern "system" {
    pub fn AdjustWindowRect(arg1: LPRECT, arg2: DWORD, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1fddd0365425
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn StretchDIBits( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, arg10: *const ::core::ffi::c_void, arg11: *const BITMAPINFO, arg12: UINT, arg13: DWORD, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:3a6d984457c1
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn mciDriverNotify(hwndCallback: HWND, uDeviceID: UINT, uStatus: UINT) -> BOOL; // dsound-rust/src/types_i386.rs // gen:010f3f20a15b
    pub fn mciFreeCommandResource(uTable: UINT) -> BOOL; // dsound-rust/src/types_i386.rs // gen:68254b06510e
    pub fn mciGetDriverData(uDeviceID: UINT) -> DWORD_PTR; // dsound-rust/src/types_i386.rs // gen:54ae9d2e177b
    pub fn mciLoadCommandResource(hInstance: HINSTANCE, lpResName: LPCWSTR, uType: UINT) -> UINT; // dsound-rust/src/types_i386.rs // gen:43b0467c0451
    pub fn mciSetDriverData(uDeviceID: UINT, dwData: DWORD_PTR) -> BOOL; // dsound-rust/src/types_i386.rs // gen:3b21111f65cc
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
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_mciqtz: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x63\x69\x71\x74\x7a\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_mciqtz };
// ==== end wine debug channels ====
