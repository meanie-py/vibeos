//! actxprxy-rust prelude — the single import surface the translated modules use.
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
pub static mut __wine_dbch_actxprxy: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x61\x63\x74\x78\x70\x72\x78\x79\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_actxprxy };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[inline] // gen:34844ea66e1c
pub unsafe fn ICatInformation_EnumClassesOfCategories(This: *mut ICatInformation, cImplemented: ULONG, rgcatidImpl: *mut CATID, cRequired: ULONG, rgcatidReq: *mut CATID, ppenumClsid: *mut *mut IEnumGUID) -> HRESULT { ((*(*This).lpVtbl).EnumClassesOfCategories.unwrap_unchecked())(This, cImplemented, rgcatidImpl, cRequired, rgcatidReq, ppenumClsid) } // widl C wrapper
#[inline] // gen:50384549f692
pub unsafe fn ICatInformation_IsClassOfCategories(This: *mut ICatInformation, rclsid: *const CLSID, cImplemented: ULONG, rgcatidImpl: *mut CATID, cRequired: ULONG, rgcatidReq: *mut CATID) -> HRESULT { ((*(*This).lpVtbl).IsClassOfCategories.unwrap_unchecked())(This, rclsid, cImplemented, rgcatidImpl, cRequired, rgcatidReq) } // widl C wrapper
pub type IEnumCLSID = IEnumGUID; // gen:cc15a80d2025
#[inline] // gen:cd64e3f641b2
pub unsafe fn IEnumExplorerCommand_Next(This: *mut IEnumExplorerCommand, celt: ULONG, pUICommand: *mut *mut IExplorerCommand, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, pUICommand, pceltFetched) } // widl C wrapper
#[inline] // gen:581ff4686b4b
pub unsafe fn IEnumOleDocumentViews_Next(This: *mut IEnumOleDocumentViews, cViews: ULONG, rgpView: *mut *mut IOleDocumentView, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cViews, rgpView, pcFetched) } // widl C wrapper
#[inline] // gen:84795efdd2fe
pub unsafe fn IEnumShellItems_Next(This: *mut IEnumShellItems, celt: ULONG, rgelt: *mut *mut IShellItem, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:ef163caa9aab
pub unsafe fn IFolderView2_GetGroupBy(This: *mut IFolderView2, pkey: *mut PROPERTYKEY, ascending: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).GetGroupBy.unwrap_unchecked())(This, pkey, ascending) } // widl C wrapper
#[inline] // gen:29965e83b99f
pub unsafe fn IModalWindow_Show(This: *mut IModalWindow, hwndOwner: HWND) -> HRESULT { ((*(*This).lpVtbl).Show.unwrap_unchecked())(This, hwndOwner) } // widl C wrapper
#[inline] // gen:917620a71c84
pub unsafe fn IParentAndItem_GetParentAndItem(This: *mut IParentAndItem, parent: *mut PIDLIST_ABSOLUTE, folder: *mut *mut IShellFolder, child: *mut PITEMID_CHILD) -> HRESULT { ((*(*This).lpVtbl).GetParentAndItem.unwrap_unchecked())(This, parent, folder, child) } // widl C wrapper
#[inline] // gen:543922b7f5ba
pub unsafe fn IPrint_Print(This: *mut IPrint, grfFlags: DWORD, pptd: *mut *mut DVTARGETDEVICE, ppPageSet: *mut *mut PAGESET, pstgmOptions: *mut STGMEDIUM, pcallback: *mut IContinueCallback, nFirstPage: LONG, pcPagesPrinted: *mut LONG, pnLastPage: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Print.unwrap_unchecked())(This, grfFlags, pptd, ppPageSet, pstgmOptions, pcallback, nFirstPage, pcPagesPrinted, pnLastPage) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
// ==== end SDK header macros ====

// ---- hand-ported ----
// The widl `*_Remote*_Proxy` entry points: defined by the generated actxprxy_*_p.c that stays C
// and links alongside, declared STDMETHODCALLTYPE in the widl headers (servprov.h, comcat.h,
// docobj.h, shobjidl.h). `port resolve` left its externs section empty, so they are carried here.
extern "system" {
    pub fn IServiceProvider_RemoteQueryService_Proxy(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut IUnknown) -> HRESULT;
    pub fn ICatInformation_RemoteEnumClassesOfCategories_Proxy(This: *mut ICatInformation, cImplemented: ULONG, rgcatidImpl: *mut CATID, cRequired: ULONG, rgcatidReq: *mut CATID, ppenumClsid: *mut *mut IEnumGUID) -> HRESULT;
    pub fn ICatInformation_RemoteIsClassOfCategories_Proxy(This: *mut ICatInformation, rclsid: *const CLSID, cImplemented: ULONG, rgcatidImpl: *mut CATID, cRequired: ULONG, rgcatidReq: *mut CATID) -> HRESULT;
    pub fn IPrint_RemotePrint_Proxy(This: *mut IPrint, grfFlags: DWORD, pptd: *mut *mut DVTARGETDEVICE, pppageset: *mut *mut PAGESET, pstgmOptions: *mut RemSTGMEDIUM, pcallback: *mut IContinueCallback, nFirstPage: LONG, pcPagesPrinted: *mut LONG, pnLastPage: *mut LONG) -> HRESULT;
    pub fn IEnumOleDocumentViews_RemoteNext_Proxy(This: *mut IEnumOleDocumentViews, cViews: ULONG, rgpView: *mut *mut IOleDocumentView, pcFetched: *mut ULONG) -> HRESULT;
    pub fn IEnumShellItems_RemoteNext_Proxy(This: *mut IEnumShellItems, celt: ULONG, rgelt: *mut *mut IShellItem, pceltFetched: *mut ULONG) -> HRESULT;
    pub fn IEnumExplorerCommand_RemoteNext_Proxy(This: *mut IEnumExplorerCommand, celt: ULONG, pUICommand: *mut *mut IExplorerCommand, pceltFetched: *mut ULONG) -> HRESULT;
    pub fn IModalWindow_RemoteShow_Proxy(This: *mut IModalWindow, hwndOwner: HWND) -> HRESULT;
    pub fn IFolderView2_RemoteGetGroupBy_Proxy(This: *mut IFolderView2, pkey: *mut PROPERTYKEY, ascending: *mut BOOL) -> HRESULT;
    pub fn IParentAndItem_RemoteGetParentAndItem_Proxy(This: *mut IParentAndItem, parent: *mut PIDLIST_ABSOLUTE, folder: *mut *mut IShellFolder, child: *mut PITEMID_CHILD) -> HRESULT;
}
