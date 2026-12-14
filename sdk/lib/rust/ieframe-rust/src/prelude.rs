//! ieframe-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const CLSCTX_SERVER: i32 = 0x15; // clang, iexplore.c
pub const CONNECT_E_CANNOTCONNECT: SCODE = -2147220990; // clang, events.c
pub const CONNECT_E_NOCONNECTION: SCODE = -2147220992; // clang, events.c
pub const OLECMDERR_E_NOTSUPPORTED: HRESULT = 0x80040100_u32 as HRESULT; // clang, webbrowser.c
pub const VT_BSTR: i32 = 8; // clang, dochost.c
pub const VT_BYREF: i32 = 0x4000; // clang, dochost.c
// ==== end port facts ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKELPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM) }; } // gen:b08956c0c0dd
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_ARRAYREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pparray }; } // gen:263b31f92694
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_BOOLREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pboolVal }; } // gen:fa4a4c58b635
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_BSTRREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pbstrVal }; } // gen:01ec1384c039
#[macro_export] macro_rules! V_BYREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.byref }; } // gen:e9db9ef45dee
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_ISBYREF { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((*$p0).n1.n2.vt, VT_BYREF)) }; } // gen:570cc3d27a80
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VARIANTREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pvarVal }; } // gen:b322dad263ec
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const DISP_E_UNKNOWNNAME: HRESULT = ((0x80020006u32) as HRESULT); // gen:73760490f905
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
#[inline] // gen:347622843527
pub unsafe fn IAdviseSink_AddRef(This: *mut IAdviseSink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0eac437d9735
pub unsafe fn IAdviseSink_Release(This: *mut IAdviseSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6db572cfeb13
pub unsafe fn IBindCtx_RegisterObjectParam(This: *mut IBindCtx, pszKey: LPOLESTR, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).RegisterObjectParam.unwrap_unchecked())(This, pszKey, punk) } // widl C wrapper
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:54f09c37d6ef
pub unsafe fn IBindStatusCallback_AddRef(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:985b4f5e2372
pub unsafe fn IBindStatusCallback_GetBindInfo(This: *mut IBindStatusCallback, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT { ((*(*This).lpVtbl).GetBindInfo.unwrap_unchecked())(This, grfBINDF, pbindinfo) } // widl C wrapper
#[inline] // gen:a6bd7bae2c10
pub unsafe fn IBindStatusCallback_QueryInterface(This: *mut IBindStatusCallback, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:11bd4094608a
pub unsafe fn IBindStatusCallback_Release(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:63069879aafa
pub unsafe fn IBinding_AddRef(This: *mut IBinding) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ff32aa02b5b4
pub unsafe fn IBinding_QueryInterface(This: *mut IBinding, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a9aec022a9e2
pub unsafe fn IBinding_Release(This: *mut IBinding) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:59f044686fe4
pub unsafe fn IConnectionPointContainer_AddRef(This: *mut IConnectionPointContainer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c61e27f1df65
pub unsafe fn IConnectionPointContainer_FindConnectionPoint(This: *mut IConnectionPointContainer, riid: *const IID, ppCP: *mut *mut IConnectionPoint) -> HRESULT { ((*(*This).lpVtbl).FindConnectionPoint.unwrap_unchecked())(This, riid, ppCP) } // widl C wrapper
#[inline] // gen:9735df059a4c
pub unsafe fn IConnectionPointContainer_Release(This: *mut IConnectionPointContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c4d34dd7b029
pub unsafe fn IConnectionPoint_AddRef(This: *mut IConnectionPoint) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ec11aabc41eb
pub unsafe fn IConnectionPoint_Advise(This: *mut IConnectionPoint, pUnkSink: *mut IUnknown, pdwCookie: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Advise.unwrap_unchecked())(This, pUnkSink, pdwCookie) } // widl C wrapper
#[inline] // gen:bec7969f18ef
pub unsafe fn IConnectionPoint_Release(This: *mut IConnectionPoint) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:481991cddfa5
pub unsafe fn IConnectionPoint_Unadvise(This: *mut IConnectionPoint, dwCookie: DWORD) -> HRESULT { ((*(*This).lpVtbl).Unadvise.unwrap_unchecked())(This, dwCookie) } // widl C wrapper
pub const IDC_ARROW: ULONG_PTR = ((((32512) as WORD)) as ULONG_PTR); // gen:1fd690149ef3
#[inline] // gen:26419aa8cc16
pub unsafe fn IDispatch_AddRef(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0e6599a31c2e
pub unsafe fn IDispatch_Invoke(This: *mut IDispatch, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:198c2412ad3e
pub unsafe fn IDocHostUIHandler2_GetOverrideKeyPath(This: *mut IDocHostUIHandler2, pchKey: *mut LPOLESTR, dw: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetOverrideKeyPath.unwrap_unchecked())(This, pchKey, dw) } // widl C wrapper
#[inline] // gen:43da8279b9f6
pub unsafe fn IDocHostUIHandler2_Release(This: *mut IDocHostUIHandler2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da987e4a4b2a
pub unsafe fn IDocHostUIHandler_GetExternal(This: *mut IDocHostUIHandler, ppDispatch: *mut *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).GetExternal.unwrap_unchecked())(This, ppDispatch) } // widl C wrapper
#[inline] // gen:d11ee7090de3
pub unsafe fn IDocHostUIHandler_GetHostInfo(This: *mut IDocHostUIHandler, pInfo: *mut DOCHOSTUIINFO) -> HRESULT { ((*(*This).lpVtbl).GetHostInfo.unwrap_unchecked())(This, pInfo) } // widl C wrapper
#[inline] // gen:faa02016611d
pub unsafe fn IDocHostUIHandler_GetOptionKeyPath(This: *mut IDocHostUIHandler, pchKey: *mut LPOLESTR, dw: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetOptionKeyPath.unwrap_unchecked())(This, pchKey, dw) } // widl C wrapper
#[inline] // gen:9e0a7aa12af1
pub unsafe fn IDocHostUIHandler_QueryInterface(This: *mut IDocHostUIHandler, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:15e5eaf6e7c6
pub unsafe fn IDocHostUIHandler_Release(This: *mut IDocHostUIHandler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cfa31a9c4d3d
pub unsafe fn IDocHostUIHandler_ShowContextMenu(This: *mut IDocHostUIHandler, dwID: DWORD, ppt: *mut POINT, pcmdtReserved: *mut IUnknown, pdispReserved: *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).ShowContextMenu.unwrap_unchecked())(This, dwID, ppt, pcmdtReserved, pdispReserved) } // widl C wrapper
#[inline] // gen:5d12f564207a
pub unsafe fn IDocHostUIHandler_TranslateAccelerator(This: *mut IDocHostUIHandler, lpMsg: LPMSG, pguidCmdGroup: *const GUID, nCmdID: DWORD) -> HRESULT { ((*(*This).lpVtbl).TranslateAccelerator.unwrap_unchecked())(This, lpMsg, pguidCmdGroup, nCmdID) } // widl C wrapper
#[inline] // gen:3b368c00f275
pub unsafe fn IDocHostUIHandler_TranslateUrl(This: *mut IDocHostUIHandler, dwTranslate: DWORD, pchURLIn: *mut OLECHAR, ppchURLOut: *mut *mut OLECHAR) -> HRESULT { ((*(*This).lpVtbl).TranslateUrl.unwrap_unchecked())(This, dwTranslate, pchURLIn, ppchURLOut) } // widl C wrapper
#[inline] // gen:3f43310888f0
pub unsafe fn IDocHostUIHandler_UpdateUI(This: *mut IDocHostUIHandler) -> HRESULT { ((*(*This).lpVtbl).UpdateUI.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1cb774043a62
pub unsafe fn IHTMLDocument2_Release(This: *mut IHTMLDocument2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93bbe5b05d5b
pub unsafe fn IHTMLDocument2_get_parentWindow(This: *mut IHTMLDocument2, p: *mut *mut IHTMLWindow2) -> HRESULT { ((*(*This).lpVtbl).get_parentWindow.unwrap_unchecked())(This, p) } // widl C wrapper
#[inline] // gen:f046c0e62200
pub unsafe fn IHTMLDocument2_get_title(This: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_title.unwrap_unchecked())(This, p) } // widl C wrapper
#[inline] // gen:f443e87b8c91
pub unsafe fn IHTMLPrivateWindow_GetAddressBarUrl(This: *mut IHTMLPrivateWindow, url: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetAddressBarUrl.unwrap_unchecked())(This, url) } // widl C wrapper
#[inline] // gen:6d93a39a5f68
pub unsafe fn IHTMLPrivateWindow_Release(This: *mut IHTMLPrivateWindow) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b282c02fee8
pub unsafe fn IHTMLPrivateWindow_SuperNavigate(This: *mut IHTMLPrivateWindow, url: BSTR, arg2: BSTR, arg3: BSTR, arg4: BSTR, post_data: *mut VARIANT, headers: *mut VARIANT, flags: ULONG) -> HRESULT { ((*(*This).lpVtbl).SuperNavigate.unwrap_unchecked())(This, url, arg2, arg3, arg4, post_data, headers, flags) } // widl C wrapper
#[inline] // gen:cff0730e1784
pub unsafe fn IHTMLWindow2_QueryInterface(This: *mut IHTMLWindow2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:d506bf8dd4e6
pub unsafe fn IHTMLWindow2_Release(This: *mut IHTMLWindow2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1972c00046b
pub unsafe fn IHTMLWindow2_get_document(This: *mut IHTMLWindow2, p: *mut *mut IHTMLDocument2) -> HRESULT { ((*(*This).lpVtbl).get_document.unwrap_unchecked())(This, p) } // widl C wrapper
#[inline] // gen:5dd813c5436d
pub unsafe fn IHTMLWindow2_get_name(This: *mut IHTMLWindow2, p: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_name.unwrap_unchecked())(This, p) } // widl C wrapper
#[inline] // gen:969b70c67546
pub unsafe fn IHlinkTarget_Navigate(This: *mut IHlinkTarget, grfHLNF: DWORD, pwzJumpLocation: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).Navigate.unwrap_unchecked())(This, grfHLNF, pwzJumpLocation) } // widl C wrapper
#[inline] // gen:8c6e7664faa6
pub unsafe fn IHlinkTarget_Release(This: *mut IHlinkTarget) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a7f65c64df2
pub unsafe fn IHlinkTarget_SetBrowseContext(This: *mut IHlinkTarget, pihlbc: *mut IHlinkBrowseContext) -> HRESULT { ((*(*This).lpVtbl).SetBrowseContext.unwrap_unchecked())(This, pihlbc) } // widl C wrapper
#[inline] // gen:63d2e570a551
pub unsafe fn IHlink_GetMonikerReference(This: *mut IHlink, dwWhichRef: DWORD, ppimkTarget: *mut *mut IMoniker, ppwzLocation: *mut LPWSTR) -> HRESULT { ((*(*This).lpVtbl).GetMonikerReference.unwrap_unchecked())(This, dwWhichRef, ppimkTarget, ppwzLocation) } // widl C wrapper
#[inline] // gen:bafbf2308e67
pub unsafe fn IHttpNegotiate_BeginningTransaction(This: *mut IHttpNegotiate, szURL: LPCWSTR, szHeaders: LPCWSTR, dwReserved: DWORD, pszAdditionalHeaders: *mut LPWSTR) -> HRESULT { ((*(*This).lpVtbl).BeginningTransaction.unwrap_unchecked())(This, szURL, szHeaders, dwReserved, pszAdditionalHeaders) } // widl C wrapper
#[inline] // gen:a55062ec5a4d
pub unsafe fn IHttpNegotiate_Release(This: *mut IHttpNegotiate) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:83f3aba57a73
pub unsafe fn IInternetExplorerManager_AddRef(This: *mut IInternetExplorerManager) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ab29a48b5594
pub unsafe fn IInternetExplorerManager_QueryInterface(This: *mut IInternetExplorerManager, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a84d58b573b8
pub unsafe fn IInternetExplorerManager_Release(This: *mut IInternetExplorerManager) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e4dd8fbc1708
pub unsafe fn IMoniker_BindToObject(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riidResult: *const IID, ppvResult: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToObject.unwrap_unchecked())(This, pbc, pmkToLeft, riidResult, ppvResult) } // widl C wrapper
#[inline] // gen:a73daeddcc95
pub unsafe fn IMoniker_GetDisplayName(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, ppszDisplayName: *mut LPOLESTR) -> HRESULT { ((*(*This).lpVtbl).GetDisplayName.unwrap_unchecked())(This, pbc, pmkToLeft, ppszDisplayName) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f58d59788e5a
pub unsafe fn INewWindowManager_QueryInterface(This: *mut INewWindowManager, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b989d10ef23c
pub unsafe fn IOleAdviseHolder_Advise(This: *mut IOleAdviseHolder, pAdvise: *mut IAdviseSink, pdwConnection: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Advise.unwrap_unchecked())(This, pAdvise, pdwConnection) } // widl C wrapper
#[inline] // gen:2e0da979312d
pub unsafe fn IOleAdviseHolder_Release(This: *mut IOleAdviseHolder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:795ba29cedf7
pub unsafe fn IOleAdviseHolder_SendOnClose(This: *mut IOleAdviseHolder) -> HRESULT { ((*(*This).lpVtbl).SendOnClose.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b77a217f2447
pub unsafe fn IOleAdviseHolder_Unadvise(This: *mut IOleAdviseHolder, dwConnection: DWORD) -> HRESULT { ((*(*This).lpVtbl).Unadvise.unwrap_unchecked())(This, dwConnection) } // widl C wrapper
#[inline] // gen:1c62146fe9c9
pub unsafe fn IOleClientSite_AddRef(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:80a75992f885
pub unsafe fn IOleClientSite_GetContainer(This: *mut IOleClientSite, ppContainer: *mut *mut IOleContainer) -> HRESULT { ((*(*This).lpVtbl).GetContainer.unwrap_unchecked())(This, ppContainer) } // widl C wrapper
#[inline] // gen:8b97da3aa306
pub unsafe fn IOleClientSite_QueryInterface(This: *mut IOleClientSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:67097c59366f
pub unsafe fn IOleClientSite_Release(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ed9e5164367
pub unsafe fn IOleClientSite_ShowObject(This: *mut IOleClientSite) -> HRESULT { ((*(*This).lpVtbl).ShowObject.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:176ed2a898c4
pub unsafe fn IOleCommandTarget_AddRef(This: *mut IOleCommandTarget) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:77df342103ff
pub unsafe fn IOleCommandTarget_Exec(This: *mut IOleCommandTarget, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Exec.unwrap_unchecked())(This, pguidCmdGroup, nCmdID, nCmdexecopt, pvaIn, pvaOut) } // widl C wrapper
#[inline] // gen:50de878d0c7c
pub unsafe fn IOleCommandTarget_QueryStatus(This: *mut IOleCommandTarget, pguidCmdGroup: *const GUID, cCmds: ULONG, prgCmds: *mut OLECMD, pCmdText: *mut OLECMDTEXT) -> HRESULT { ((*(*This).lpVtbl).QueryStatus.unwrap_unchecked())(This, pguidCmdGroup, cCmds, prgCmds, pCmdText) } // widl C wrapper
#[inline] // gen:3b56447766ad
pub unsafe fn IOleCommandTarget_Release(This: *mut IOleCommandTarget) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:47816fe5557a
pub unsafe fn IOleContainer_QueryInterface(This: *mut IOleContainer, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8c88d8e6699b
pub unsafe fn IOleContainer_Release(This: *mut IOleContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6b2ad61c3b6b
pub unsafe fn IOleControlSite_OnFocus(This: *mut IOleControlSite, fGotFocus: BOOL) -> HRESULT { ((*(*This).lpVtbl).OnFocus.unwrap_unchecked())(This, fGotFocus) } // widl C wrapper
#[inline] // gen:9ef08a005711
pub unsafe fn IOleControlSite_Release(This: *mut IOleControlSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4b96cf2f4d1c
pub unsafe fn IOleControlSite_TranslateAccelerator(This: *mut IOleControlSite, pMsg: *mut MSG, grfModifiers: DWORD) -> HRESULT { ((*(*This).lpVtbl).TranslateAccelerator.unwrap_unchecked())(This, pMsg, grfModifiers) } // widl C wrapper
#[inline] // gen:cabb555ff176
pub unsafe fn IOleDocumentView_CloseView(This: *mut IOleDocumentView, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).CloseView.unwrap_unchecked())(This, dwReserved) } // widl C wrapper
#[inline] // gen:965c280d1321
pub unsafe fn IOleDocumentView_Release(This: *mut IOleDocumentView) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cf9b0372cf42
pub unsafe fn IOleDocumentView_SetInPlaceSite(This: *mut IOleDocumentView, pIPSite: *mut IOleInPlaceSite) -> HRESULT { ((*(*This).lpVtbl).SetInPlaceSite.unwrap_unchecked())(This, pIPSite) } // widl C wrapper
#[inline] // gen:825c4449c0ea
pub unsafe fn IOleDocumentView_SetRect(This: *mut IOleDocumentView, prcView: LPRECT) -> HRESULT { ((*(*This).lpVtbl).SetRect.unwrap_unchecked())(This, prcView) } // widl C wrapper
#[inline] // gen:dc8b1923ca11
pub unsafe fn IOleDocumentView_Show(This: *mut IOleDocumentView, fShow: BOOL) -> HRESULT { ((*(*This).lpVtbl).Show.unwrap_unchecked())(This, fShow) } // widl C wrapper
#[inline] // gen:b73a6777cf03
pub unsafe fn IOleDocumentView_UIActivate(This: *mut IOleDocumentView, fUIActivate: BOOL) -> HRESULT { ((*(*This).lpVtbl).UIActivate.unwrap_unchecked())(This, fUIActivate) } // widl C wrapper
#[inline] // gen:3ecb0fd7e219
pub unsafe fn IOleDocument_CreateView(This: *mut IOleDocument, pIPSite: *mut IOleInPlaceSite, pstm: *mut IStream, dwReserved: DWORD, ppView: *mut *mut IOleDocumentView) -> HRESULT { ((*(*This).lpVtbl).CreateView.unwrap_unchecked())(This, pIPSite, pstm, dwReserved, ppView) } // widl C wrapper
#[inline] // gen:6c998a96f89f
pub unsafe fn IOleDocument_Release(This: *mut IOleDocument) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:80fa538cbd78
pub unsafe fn IOleInPlaceActiveObject_Release(This: *mut IOleInPlaceActiveObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:63df405d9408
pub unsafe fn IOleInPlaceActiveObject_TranslateAccelerator(This: *mut IOleInPlaceActiveObject, lpmsg: LPMSG) -> HRESULT { ((*(*This).lpVtbl).TranslateAccelerator.unwrap_unchecked())(This, lpmsg) } // widl C wrapper
#[inline] // gen:a1ced08e3f99
pub unsafe fn IOleInPlaceFrame_AddRef(This: *mut IOleInPlaceFrame) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:78c44960daf4
pub unsafe fn IOleInPlaceFrame_EnableModeless(This: *mut IOleInPlaceFrame, fEnable: BOOL) -> HRESULT { ((*(*This).lpVtbl).EnableModeless.unwrap_unchecked())(This, fEnable) } // widl C wrapper
#[inline] // gen:7d3db759f7cb
pub unsafe fn IOleInPlaceFrame_GetWindow(This: *mut IOleInPlaceFrame, phwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindow.unwrap_unchecked())(This, phwnd) } // widl C wrapper
#[inline] // gen:1d7556194f0c
pub unsafe fn IOleInPlaceFrame_Release(This: *mut IOleInPlaceFrame) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f1affce86d20
pub unsafe fn IOleInPlaceFrame_SetActiveObject(This: *mut IOleInPlaceFrame, pActiveObject: *mut IOleInPlaceActiveObject, pszObjName: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).SetActiveObject.unwrap_unchecked())(This, pActiveObject, pszObjName) } // widl C wrapper
#[inline] // gen:891f20575b48
pub unsafe fn IOleInPlaceFrame_SetMenu(This: *mut IOleInPlaceFrame, hmenuShared: HMENU, holemenu: HOLEMENU, hwndActiveObject: HWND) -> HRESULT { ((*(*This).lpVtbl).SetMenu.unwrap_unchecked())(This, hmenuShared, holemenu, hwndActiveObject) } // widl C wrapper
#[inline] // gen:bb67b4bc2c65
pub unsafe fn IOleInPlaceFrame_SetStatusText(This: *mut IOleInPlaceFrame, pszStatusText: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).SetStatusText.unwrap_unchecked())(This, pszStatusText) } // widl C wrapper
#[inline] // gen:628350303d65
pub unsafe fn IOleInPlaceObjectWindowless_InPlaceDeactivate(This: *mut IOleInPlaceObjectWindowless) -> HRESULT { ((*(*This).lpVtbl).InPlaceDeactivate.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f795e5aa3632
pub unsafe fn IOleInPlaceObjectWindowless_Release(This: *mut IOleInPlaceObjectWindowless) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1100a4cb7bb8
pub unsafe fn IOleInPlaceObject_ContextSensitiveHelp(This: *mut IOleInPlaceObject, fEnterMode: BOOL) -> HRESULT { ((*(*This).lpVtbl).ContextSensitiveHelp.unwrap_unchecked())(This, fEnterMode) } // widl C wrapper
#[inline] // gen:89be225d9cf9
pub unsafe fn IOleInPlaceObject_GetWindow(This: *mut IOleInPlaceObject, phwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindow.unwrap_unchecked())(This, phwnd) } // widl C wrapper
#[inline] // gen:0fa617fa2bdf
pub unsafe fn IOleInPlaceSiteEx_CanInPlaceActivate(This: *mut IOleInPlaceSiteEx) -> HRESULT { ((*(*This).lpVtbl).CanInPlaceActivate.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0424d2755d77
pub unsafe fn IOleInPlaceSiteEx_GetWindow(This: *mut IOleInPlaceSiteEx, phwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindow.unwrap_unchecked())(This, phwnd) } // widl C wrapper
#[inline] // gen:83aba826bdbd
pub unsafe fn IOleInPlaceSiteEx_GetWindowContext(This: *mut IOleInPlaceSiteEx, ppFrame: *mut *mut IOleInPlaceFrame, ppDoc: *mut *mut IOleInPlaceUIWindow, lprcPosRect: LPRECT, lprcClipRect: LPRECT, lpFrameInfo: LPOLEINPLACEFRAMEINFO) -> HRESULT { ((*(*This).lpVtbl).GetWindowContext.unwrap_unchecked())(This, ppFrame, ppDoc, lprcPosRect, lprcClipRect, lpFrameInfo) } // widl C wrapper
#[inline] // gen:7dbf3e44ff2d
pub unsafe fn IOleInPlaceSiteEx_OnInPlaceActivate(This: *mut IOleInPlaceSiteEx) -> HRESULT { ((*(*This).lpVtbl).OnInPlaceActivate.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e64bce443790
pub unsafe fn IOleInPlaceSiteEx_OnInPlaceDeactivate(This: *mut IOleInPlaceSiteEx) -> HRESULT { ((*(*This).lpVtbl).OnInPlaceDeactivate.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1e8b641f033
pub unsafe fn IOleInPlaceSiteEx_OnPosRectChange(This: *mut IOleInPlaceSiteEx, lprcPosRect: LPCRECT) -> HRESULT { ((*(*This).lpVtbl).OnPosRectChange.unwrap_unchecked())(This, lprcPosRect) } // widl C wrapper
#[inline] // gen:503eb14d8640
pub unsafe fn IOleInPlaceSiteEx_OnUIActivate(This: *mut IOleInPlaceSiteEx) -> HRESULT { ((*(*This).lpVtbl).OnUIActivate.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1c324738b0d
pub unsafe fn IOleInPlaceSiteEx_OnUIDeactivate(This: *mut IOleInPlaceSiteEx, fUndoable: BOOL) -> HRESULT { ((*(*This).lpVtbl).OnUIDeactivate.unwrap_unchecked())(This, fUndoable) } // widl C wrapper
#[inline] // gen:fa7afe3af808
pub unsafe fn IOleInPlaceSiteEx_Release(This: *mut IOleInPlaceSiteEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ba5212667b6
pub unsafe fn IOleInPlaceSite_GetWindow(This: *mut IOleInPlaceSite, phwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindow.unwrap_unchecked())(This, phwnd) } // widl C wrapper
#[inline] // gen:1dd2d64668b4
pub unsafe fn IOleInPlaceSite_Release(This: *mut IOleInPlaceSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:396c580d50e3
pub unsafe fn IOleInPlaceUIWindow_Release(This: *mut IOleInPlaceUIWindow) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:23ea46cd2a73
pub unsafe fn IOleInPlaceUIWindow_SetActiveObject(This: *mut IOleInPlaceUIWindow, pActiveObject: *mut IOleInPlaceActiveObject, pszObjName: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).SetActiveObject.unwrap_unchecked())(This, pActiveObject, pszObjName) } // widl C wrapper
#[inline] // gen:a8b33b55c68c
pub unsafe fn IOleObject_Close(This: *mut IOleObject, dwSaveOption: DWORD) -> HRESULT { ((*(*This).lpVtbl).Close.unwrap_unchecked())(This, dwSaveOption) } // widl C wrapper
#[inline] // gen:5d4f9f3e0d59
pub unsafe fn IOleObject_DoVerb(This: *mut IOleObject, iVerb: LONG, lpmsg: LPMSG, pActiveSite: *mut IOleClientSite, lindex: LONG, hwndParent: HWND, lprcPosRect: LPCRECT) -> HRESULT { ((*(*This).lpVtbl).DoVerb.unwrap_unchecked())(This, iVerb, lpmsg, pActiveSite, lindex, hwndParent, lprcPosRect) } // widl C wrapper
#[inline] // gen:afc49120c8e7
pub unsafe fn IOleObject_GetClientSite(This: *mut IOleObject, ppClientSite: *mut *mut IOleClientSite) -> HRESULT { ((*(*This).lpVtbl).GetClientSite.unwrap_unchecked())(This, ppClientSite) } // widl C wrapper
#[inline] // gen:3e89c07af941
pub unsafe fn IOleObject_GetUserClassID(This: *mut IOleObject, pClsid: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetUserClassID.unwrap_unchecked())(This, pClsid) } // widl C wrapper
#[inline] // gen:ad39217e203d
pub unsafe fn IOleObject_Release(This: *mut IOleObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b94ba76b0f2
pub unsafe fn IOleObject_SetClientSite(This: *mut IOleObject, pClientSite: *mut IOleClientSite) -> HRESULT { ((*(*This).lpVtbl).SetClientSite.unwrap_unchecked())(This, pClientSite) } // widl C wrapper
#[inline] // gen:8eb861c46bb5
pub unsafe fn IPersistFile_Load(This: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pszFileName, dwMode) } // widl C wrapper
#[inline] // gen:4cf3b6ef6c69
pub unsafe fn IPersistFile_Release(This: *mut IPersistFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:89e969699435
pub unsafe fn IPersistHistory_LoadHistory(This: *mut IPersistHistory, pStream: *mut IStream, pbc: *mut IBindCtx) -> HRESULT { ((*(*This).lpVtbl).LoadHistory.unwrap_unchecked())(This, pStream, pbc) } // widl C wrapper
#[inline] // gen:e77a2435c549
pub unsafe fn IPersistHistory_Release(This: *mut IPersistHistory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:88f60163acdc
pub unsafe fn IPersistHistory_SaveHistory(This: *mut IPersistHistory, pStream: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).SaveHistory.unwrap_unchecked())(This, pStream) } // widl C wrapper
#[inline] // gen:d9ee2db9067f
pub unsafe fn IPersistStorage_GetClassID(This: *mut IPersistStorage, pClassID: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetClassID.unwrap_unchecked())(This, pClassID) } // widl C wrapper
#[inline] // gen:2f0da90be23c
pub unsafe fn IPersistStorage_IsDirty(This: *mut IPersistStorage) -> HRESULT { ((*(*This).lpVtbl).IsDirty.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5443010d32b
pub unsafe fn IPropertySetStorage_Create(This: *mut IPropertySetStorage, rfmtid: *const FMTID, pclsid: *const CLSID, grfFlags: DWORD, grfMode: DWORD, ppprstg: *mut *mut IPropertyStorage) -> HRESULT { ((*(*This).lpVtbl).Create.unwrap_unchecked())(This, rfmtid, pclsid, grfFlags, grfMode, ppprstg) } // widl C wrapper
#[inline] // gen:ec62e73777ab
pub unsafe fn IPropertySetStorage_Delete(This: *mut IPropertySetStorage, rfmtid: *const FMTID) -> HRESULT { ((*(*This).lpVtbl).Delete.unwrap_unchecked())(This, rfmtid) } // widl C wrapper
#[inline] // gen:956b50968a68
pub unsafe fn IPropertySetStorage_Open(This: *mut IPropertySetStorage, rfmtid: *const FMTID, grfMode: DWORD, ppprstg: *mut *mut IPropertyStorage) -> HRESULT { ((*(*This).lpVtbl).Open.unwrap_unchecked())(This, rfmtid, grfMode, ppprstg) } // widl C wrapper
#[inline] // gen:1352ae6457ff
pub unsafe fn IPropertySetStorage_Release(This: *mut IPropertySetStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:21952311dd44
pub unsafe fn IPropertyStorage_ReadMultiple(This: *mut IPropertyStorage, cpspec: ULONG, rgpspec: *const PROPSPEC, rgpropvar: *mut PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).ReadMultiple.unwrap_unchecked())(This, cpspec, rgpspec, rgpropvar) } // widl C wrapper
#[inline] // gen:59a2789f9f74
pub unsafe fn IPropertyStorage_Release(This: *mut IPropertyStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6841c91048dd
pub unsafe fn IPropertyStorage_WriteMultiple(This: *mut IPropertyStorage, cpspec: ULONG, rgpspec: *const PROPSPEC, rgpropvar: *const PROPVARIANT, propidNameFirst: PROPID) -> HRESULT { ((*(*This).lpVtbl).WriteMultiple.unwrap_unchecked())(This, cpspec, rgpspec, rgpropvar, propidNameFirst) } // widl C wrapper
#[inline] // gen:f1a77cb9572a
pub unsafe fn IShellBrowser_AddRef(This: *mut IShellBrowser) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:58f122fd307c
pub unsafe fn IShellBrowser_QueryInterface(This: *mut IShellBrowser, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:67b4a494c36d
pub unsafe fn IShellBrowser_Release(This: *mut IShellBrowser) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6102835f10f4
pub unsafe fn IShellFolder_GetAttributesOf(This: *mut IShellFolder, cidl: UINT, apidl: PCUITEMID_CHILD_ARRAY, rgfInOut: *mut SFGAOF) -> HRESULT { ((*(*This).lpVtbl).GetAttributesOf.unwrap_unchecked())(This, cidl, apidl, rgfInOut) } // widl C wrapper
#[inline] // gen:f2847eb5f024
pub unsafe fn IShellUIHelper2_Release(This: *mut IShellUIHelper2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:048b9c59729e
pub unsafe fn ITargetContainer_Release(This: *mut ITargetContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:5f2092d45c2f
pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:990088eb9f80
pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bbc1ad4148eb
pub unsafe fn IUrlHistoryStg2_QueryInterface(This: *mut IUrlHistoryStg2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9f13da190b7e
pub unsafe fn IWebBrowser2_AddRef(This: *mut IWebBrowser2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e19db43fa33b
pub unsafe fn IWebBrowser2_GoBack(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoBack.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93679f4e4965
pub unsafe fn IWebBrowser2_GoForward(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoForward.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b453e4976bcd
pub unsafe fn IWebBrowser2_GoHome(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoHome.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:86803118f818
pub unsafe fn IWebBrowser2_Navigate2(This: *mut IWebBrowser2, URL: *mut VARIANT, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Navigate2.unwrap_unchecked())(This, URL, Flags, TargetFrameName, PostData, Headers) } // widl C wrapper
#[inline] // gen:df135258ff82
pub unsafe fn IWebBrowser2_QueryInterface(This: *mut IWebBrowser2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:6ed5a06ef417
pub unsafe fn IWebBrowser2_Refresh(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).Refresh.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3a80db585fc4
pub unsafe fn IWebBrowser2_Release(This: *mut IWebBrowser2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e932b8ff1bff
pub unsafe fn IWebBrowser2_Stop(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:78b01febffc5
pub unsafe fn IWebBrowser2_put_MenuBar(This: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_MenuBar.unwrap_unchecked())(This, Value) } // widl C wrapper
#[inline] // gen:182bf2bedca8
pub unsafe fn IWebBrowser2_put_Offline(This: *mut IWebBrowser2, bOffline: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_Offline.unwrap_unchecked())(This, bOffline) } // widl C wrapper
#[inline] // gen:21a7d9ae21a5
pub unsafe fn IWebBrowser2_put_Silent(This: *mut IWebBrowser2, bSilent: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_Silent.unwrap_unchecked())(This, bSilent) } // widl C wrapper
#[inline] // gen:fbccf4625e3d
pub unsafe fn IWebBrowser2_put_Visible(This: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_Visible.unwrap_unchecked())(This, Value) } // widl C wrapper
#[inline] // gen:2e7ebfbf5fc7
pub unsafe fn IWinInetHttpInfo_QueryInfo(This: *mut IWinInetHttpInfo, dwOption: DWORD, pBuffer: LPVOID, pcbBuf: *mut DWORD, pdwFlags: *mut DWORD, pdwReserved: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryInfo.unwrap_unchecked())(This, dwOption, pBuffer, pcbBuf, pdwFlags, pdwReserved) } // widl C wrapper
#[inline] // gen:6c0ce2c127a9
pub unsafe fn IWinInetHttpInfo_Release(This: *mut IWinInetHttpInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub const OLE_E_NOCONNECTION: HRESULT = ((0x80040004u32) as HRESULT); // gen:9741f7f85ff6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFFMTID = *const FMTID; // gen:d6c2fc62faf9
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub use crate::{IsEqualIID, MAKELPARAM, V_ARRAY, V_ARRAYREF, V_BOOL, V_BOOLREF, V_BSTR, V_BSTRREF, V_BYREF, V_DISPATCH, V_I4, V_ISBYREF, V_UNKNOWN, V_VARIANTREF, V_VT};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/ieframe/ieframe.h:358: header-inline `co_strdupAtoW` // gen:6529dd76e761
#[allow(dead_code)]
#[inline]
pub unsafe fn co_strdupAtoW(str: LPCSTR) -> LPWSTR {
    let len: INT;
    let ret: LPWSTR;
    len = MultiByteToWideChar(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0);
    ret = CoTaskMemAlloc((len as usize * core::mem::size_of::<WCHAR>()) as _) as LPWSTR;
    if !ret.is_null() {
        MultiByteToWideChar(CP_ACP, 0, str, -1, ret, len);
    }
    ret
}
// dll/win32/ieframe/ieframe.h:350: header-inline `co_strdupW` // gen:eeb565264734
#[allow(dead_code)]
#[inline]
pub unsafe fn co_strdupW(str: LPCWSTR) -> LPWSTR {
    let ret: LPWSTR = CoTaskMemAlloc(
        ((lstrlenW(str) + 1) as usize * core::mem::size_of::<WCHAR>()) as _,
    ) as LPWSTR;
    if !ret.is_null() {
        lstrcpyW(ret, str);
    }
    ret
}
// dll/win32/ieframe/ieframe.h:369: header-inline `co_strdupWtoA` // gen:90098eec9014
#[allow(dead_code)]
#[inline]
pub unsafe fn co_strdupWtoA(str: LPCWSTR) -> LPSTR {
    let len: INT;
    let ret: LPSTR;
    len = WideCharToMultiByte(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0, core::ptr::null(), core::ptr::null_mut());
    ret = CoTaskMemAlloc(len as _) as LPSTR;
    if !ret.is_null() {
        WideCharToMultiByte(CP_ACP, 0, str, -1, ret, len, core::ptr::null(), core::ptr::null_mut());
    }
    ret
}
// dll/win32/ieframe/ieframe.h:342: header-inline `lock_module` // gen:45fb021aa8bb
#[allow(dead_code)]
#[inline]
pub unsafe fn lock_module() {
    InterlockedIncrement(&raw mut module_ref);
}
// dll/win32/ieframe/ieframe.h:346: header-inline `unlock_module` // gen:0146112bfd23
#[allow(dead_code)]
#[inline]
pub unsafe fn unlock_module() {
    InterlockedDecrement(&raw mut module_ref);
}
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const BINDF_ASYNCHRONOUS: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ASYNCHRONOUS; // island enum // gen:c9173e59ac65
pub const BINDINFOF_URLENCODEDEXTRAINFO: __WIDL_urlmon_generated_name_0000000E = __WIDL_urlmon_generated_name_0000000E_BINDINFOF_URLENCODEDEXTRAINFO; // island enum // gen:0a65b1cd565a
pub const BINDSTATUS_BEGINDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA; // island enum // gen:95158e908733
pub const BINDSTATUS_BEGINSYNCOPERATION: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINSYNCOPERATION; // island enum // gen:eacfc6104122
pub const BINDSTATUS_CACHEFILENAMEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_CACHEFILENAMEAVAILABLE; // island enum // gen:6b6ce816d315
pub const BINDSTATUS_CLASSIDAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_CLASSIDAVAILABLE; // island enum // gen:20cdd84ddc94
pub const BINDSTATUS_CONNECTING: BINDSTATUS = BINDSTATUS_BINDSTATUS_CONNECTING; // island enum // gen:b6276c28ec62
pub const BINDSTATUS_ENDDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_ENDDOWNLOADDATA; // island enum // gen:0992be0221d0
pub const BINDSTATUS_ENDSYNCOPERATION: BINDSTATUS = BINDSTATUS_BINDSTATUS_ENDSYNCOPERATION; // island enum // gen:b7090ce5a0de
pub const BINDSTATUS_FINDINGRESOURCE: BINDSTATUS = BINDSTATUS_BINDSTATUS_FINDINGRESOURCE; // island enum // gen:8af54724c303
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const BINDSTATUS_REDIRECTING: BINDSTATUS = BINDSTATUS_BINDSTATUS_REDIRECTING; // island enum // gen:81a71ccccfbf
pub const BINDSTATUS_SENDINGREQUEST: BINDSTATUS = BINDSTATUS_BINDSTATUS_SENDINGREQUEST; // island enum // gen:db4eb119719c
pub const BINDVERB_CUSTOM: __WIDL_urlmon_generated_name_0000000D = __WIDL_urlmon_generated_name_0000000D_BINDVERB_CUSTOM; // island enum // gen:58a33dcf1d65
pub const BINDVERB_POST: __WIDL_urlmon_generated_name_0000000D = __WIDL_urlmon_generated_name_0000000D_BINDVERB_POST; // island enum // gen:7ee9cf4baf3b
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CSC_NAVIGATEBACK: CommandStateChangeConstants = CommandStateChangeConstants_CSC_NAVIGATEBACK; // island enum // gen:1edf45c4cda7
pub const CSC_NAVIGATEFORWARD: CommandStateChangeConstants = CommandStateChangeConstants_CSC_NAVIGATEFORWARD; // island enum // gen:176cd1d4ba16
pub const DOCHOSTUIFLAG_DISABLE_HELP_MENU: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_DISABLE_HELP_MENU; // island enum // gen:8809bcff7930
pub const DOCHOSTUIFLAG_ENABLE_INPLACE_NAVIGATION: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_ENABLE_INPLACE_NAVIGATION; // island enum // gen:b349d6e201fe
pub const DOCHOSTUIFLAG_IME_ENABLE_RECONVERSION: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_IME_ENABLE_RECONVERSION; // island enum // gen:474cc3fbc48d
pub const DOCHOSTUIFLAG_OPENNEWWIN: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_OPENNEWWIN; // island enum // gen:a6e840883c88
pub const DOCHOSTUIFLAG_URL_ENCODING_ENABLE_UTF8: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_URL_ENCODING_ENABLE_UTF8; // island enum // gen:539e12cb24c9
pub const EXTCONN_STRONG: DWORD = 0x0001; // ole32-rust/src/marshal/types.rs // gen:c22e15fb8ec2
pub const GUIDKIND_DEFAULT_SOURCE_DISP_IID: tagGUIDKIND = tagGUIDKIND_GUIDKIND_DEFAULT_SOURCE_DISP_IID; // island enum // gen:9aa83e17be59
pub const HLNF_OPENINNEWWINDOW: __WIDL_hlink_generated_name_0000001D = __WIDL_hlink_generated_name_0000001D_HLNF_OPENINNEWWINDOW; // island enum // gen:ad8a4383af4c
pub const INTERNET_MAX_URL_LENGTH: u32 = 0x824; // dwnl-rust/src/prelude.rs // gen:ffc595ff5afa
pub const IURL_INVOKECOMMAND_FL_USE_DEFAULT_VERB: iurl_invokecommand_flags = iurl_invokecommand_flags_IURL_INVOKECOMMAND_FL_USE_DEFAULT_VERB; // island enum // gen:41d981eb7b53
pub const IWebBrowser2_tid: tid_t = tid_t_IWebBrowser2_tid; // island enum // gen:1c5c034272e0
pub const OLECLOSE_NOSAVE: tagOLECLOSE = tagOLECLOSE_OLECLOSE_NOSAVE; // island enum // gen:0992d9d5125c
pub const OLECMDEXECOPT_DODEFAULT: OLECMDEXECOPT = OLECMDEXECOPT_OLECMDEXECOPT_DODEFAULT; // island enum // gen:34da31c4ee95
pub const OLECMDEXECOPT_PROMPTUSER: OLECMDEXECOPT = OLECMDEXECOPT_OLECMDEXECOPT_PROMPTUSER; // island enum // gen:ea7d6de4abbf
pub const OLECMDID_REFRESH: OLECMDID = OLECMDID_OLECMDID_REFRESH; // island enum // gen:bd567173e77a
pub const OLECMDID_SETDOWNLOADSTATE: OLECMDID = OLECMDID_OLECMDID_SETDOWNLOADSTATE; // island enum // gen:675f9504a321
pub const OLECMDID_UPDATECOMMANDS: OLECMDID = OLECMDID_OLECMDID_UPDATECOMMANDS; // island enum // gen:f00257c73cc1
pub const OLEMISC_ACTIVATEWHENVISIBLE: tagOLEMISC = tagOLEMISC_OLEMISC_ACTIVATEWHENVISIBLE; // island enum // gen:976a83faf953
pub const OLEMISC_CANTLINKINSIDE: tagOLEMISC = tagOLEMISC_OLEMISC_CANTLINKINSIDE; // island enum // gen:2383ad896ea1
pub const OLEMISC_INSIDEOUT: tagOLEMISC = tagOLEMISC_OLEMISC_INSIDEOUT; // island enum // gen:3a7b4e677bc3
pub const OLEMISC_RECOMPOSEONRESIZE: tagOLEMISC = tagOLEMISC_OLEMISC_RECOMPOSEONRESIZE; // island enum // gen:77844c1780f0
pub const OLEMISC_SETCLIENTSITEFIRST: tagOLEMISC = tagOLEMISC_OLEMISC_SETCLIENTSITEFIRST; // island enum // gen:7361ea2ad36a
pub const PARSE_SCHEMA: _tagPARSEACTION = _tagPARSEACTION_PARSE_SCHEMA; // island enum // gen:211ba71cb46d
pub const READYSTATE_COMPLETE: tagREADYSTATE = tagREADYSTATE_READYSTATE_COMPLETE; // island enum // gen:75b6700c4f79
pub const READYSTATE_LOADING: tagREADYSTATE = tagREADYSTATE_READYSTATE_LOADING; // island enum // gen:0aed7f2aeb01
pub const READYSTATE_UNINITIALIZED: tagREADYSTATE = tagREADYSTATE_READYSTATE_UNINITIALIZED; // island enum // gen:abd36c83a5b8
pub const REFRESH_NORMAL: RefreshConstants = RefreshConstants_REFRESH_NORMAL; // island enum // gen:0afc36682161
pub const REGCLS_MULTIPLEUSE: tagREGCLS = tagREGCLS_REGCLS_MULTIPLEUSE; // island enum // gen:c7a1bb1c9a61
pub const REGCLS_SINGLEUSE: tagREGCLS = tagREGCLS_REGCLS_SINGLEUSE; // island enum // gen:e89bced96e58
pub const SESSION_DECREMENT: SessionOp = SessionOp_SESSION_DECREMENT; // island enum // gen:5a1ff45f9fa6
pub const SESSION_INCREMENT: SessionOp = SessionOp_SESSION_INCREMENT; // island enum // gen:c9e4c54d9681
pub const SESSION_QUERY: SessionOp = SessionOp_SESSION_QUERY; // island enum // gen:f1b15fcc183b
pub const SHGFP_TYPE_CURRENT: SHGFP_TYPE = SHGFP_TYPE_SHGFP_TYPE_CURRENT; // island enum // gen:f0670d4b687c
pub const SHREGENUM_HKLM: SHREGENUM_FLAGS = SHREGENUM_FLAGS_SHREGENUM_HKLM; // island enum // gen:a5fbd8da10ad
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const STRRET_WSTR: tagSTRRET_TYPE = tagSTRRET_TYPE_STRRET_WSTR; // island enum // gen:da593b4e8e46
pub const TYMED_HGLOBAL: tagTYMED = tagTYMED_TYMED_HGLOBAL; // island enum // gen:5566862d27f7
pub const VT_ARRAY: VARTYPE = 0x2000; // activeds-rust/src/prelude.rs // gen:a9097ddff745
pub const VT_BOOL: u16 = 11; // mi-rust/src/sys.rs // gen:4b8e78df36cd
pub const VT_DISPATCH: u16 = 9; // mi-rust/src/sys.rs // gen:f8fbe78a9002
pub const VT_EMPTY: u16 = 0; // cabview-rust/src/prelude.rs // gen:cd816230e75b
pub const VT_ERROR: VARTYPE = 10; // oleaut32-rust/src/olesys.rs // gen:fcadcca102da
pub const VT_I4: DWORD = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VT_LPWSTR: u16 = 31; // mf-rust/src/prelude.rs // gen:c7067e218449
pub const VT_UI1: i32 = 0x11; // jscript-rust/src/prelude.rs // gen:f1e368706e09
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub const VT_VARIANT: u16 = 12; // activeds-rust/src/prelude.rs // gen:3d19dd1e00fe
pub const WebBrowser_V1_tid: tid_t = tid_t_WebBrowser_V1_tid; // island enum // gen:0516882aa571
pub const WebBrowser_tid: tid_t = tid_t_WebBrowser_tid; // island enum // gen:64f6dcea7bcd
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcsncmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a98bda7b6939
    pub fn wcstol( _Str: *const u16, _EndPtr: *mut *mut u16, _Radix: ::core::ffi::c_int, ) -> ::core::ffi::c_long; // tftpd-rust/src/types_i386.rs // gen:c32f4e6ed5cc
    pub static IID_IExternalConnection: GUID; // aclui-rust/src/types_amd64.rs // gen:c7bd43557ccd
    pub static IID_IMarshal: GUID; // aclui-rust/src/types_amd64.rs // gen:0e66a008cc4b
    pub static IID_IStdMarshalInfo: GUID; // aclui-rust/src/types_amd64.rs // gen:c9fe4288f8e7
}
extern "system" {
    pub fn ActivateActCtx(arg1: HANDLE, arg2: *mut ULONG_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:29ed4658ed7c
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoInitialize(lpReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d94f033775ad
    pub fn CoInternetParseUrl( pwzUrl: *const u16, ParseAction: u32, dwFlags: u32, pszResult: *mut u16, cchResult: u32, pcchResult: *mut DWORD, dwReserved: u32, ) -> HRESULT; // oleaut32-rust/src/olepicture.rs // gen:4b8c980b6f18
    pub fn CoRegisterClassObject( rclsid: *const CLSID, pUnk: LPUNKNOWN, dwClsContext: DWORD, flags: DWORD, lpdwRegister: LPDWORD, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5afc5d7f0690
    pub fn CoRevokeClassObject(dwRegister: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:e722e61309f6
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoTaskMemRealloc(ptr: LPVOID, size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:4860dc8f7b8c
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn CreateActCtxW(arg1: PCACTCTXW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:d695af8d3c6d
    pub fn CreateAsyncBindCtx( _: DWORD, _: *mut IBindStatusCallback, _: *mut IEnumFORMATETC, _: *mut *mut IBindCtx, ) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:15b6739e852e
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateOleAdviseHolder(ppOAHolder: *mut LPOLEADVISEHOLDER) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:c853e9f119b1
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn CreateProcessW( arg1: LPCWSTR, arg2: LPWSTR, arg3: LPSECURITY_ATTRIBUTES, arg4: LPSECURITY_ATTRIBUTES, arg5: BOOL, arg6: DWORD, arg7: PVOID, arg8: LPCWSTR, arg9: LPSTARTUPINFOW, arg10: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fd1fce13f31c
    pub fn CreateStatusWindowW(style: LONG, lpszText: LPCWSTR, hwndParent: HWND, wID: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:e2269de90591
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateURLMoniker( pMkCtx: *mut IMoniker, szURL: *const u16, ppmk: *mut *mut IMoniker, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:71fbeb681ff6
    pub fn CreateURLMonikerEx2( _: *mut IMoniker, _: *mut IUri, _: *mut *mut IMoniker, _: DWORD, ) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:30a86badaab2
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DdeCmpStringHandles(arg1: HSZ, arg2: HSZ) -> INT; // shell32-rust/src/island_i386.rs // gen:c818f08f5f35
    pub fn DdeCreateStringHandleW(arg1: u32, arg2: LPCWSTR, arg3: i32) -> HSZ; // shell32-rust/src/island_i386.rs // gen:78b2bb416f76
    pub fn DdeFreeStringHandle(arg1: u32, arg2: HSZ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:f66f38e7d44f
    pub fn DdeGetData(arg1: HDDEDATA, arg2: LPBYTE, arg3: u32, arg4: u32) -> DWORD; // shell32-rust/src/island_i386.rs // gen:0b10937a3c94
    pub fn DdeGetLastError(arg1: u32) -> UINT; // shell32-rust/src/island_i386.rs // gen:fd429fa01a2a
    pub fn DdeInitializeW(arg1: LPDWORD, arg2: PFNCALLBACK, arg3: u32, arg4: u32) -> UINT; // shell32-rust/src/island_i386.rs // gen:d40425057f6e
    pub fn DdeNameService(arg1: u32, arg2: HSZ, arg3: HSZ, arg4: u32) -> HDDEDATA; // shell32-rust/src/island_i386.rs // gen:ea89dcb703f1
    pub fn DdeUninitialize(arg1: u32) -> BOOL; // shell32-rust/src/island_i386.rs // gen:7074e4e0f85e
    pub fn DeactivateActCtx(arg1: DWORD, arg2: ULONG_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e27d03e160d
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DestroyIcon(arg1: HICON) -> BOOL; // aclui-rust/src/types_i386.rs // gen:958585eb5152
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DialogBoxParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:ff91da798971
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EnableWindow(arg1: HWND, arg2: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8d3790002bb6
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn ExitProcess(arg1: UINT) -> !; // aclui-rust/src/types_i386.rs // gen:d346b8e3eada
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMenuItemCount(arg1: HMENU) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:ef15aafc1058
    pub fn GetMenuItemInfoW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e4d6ffce0dd
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetPrivateProfileStringW( lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpDefault: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, lpFileName: LPCWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e751495e0765
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:cfdf49a723d0
    pub fn GetSubMenu(arg1: HMENU, arg2: ::core::ffi::c_int) -> HMENU; // aclui-rust/src/types_i386.rs // gen:96a3f8dc3fb9
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowTextLengthW(arg1: HWND) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:83c4756df742
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:26465c0666ad
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn ILGetNext(arg1: PCUIDLIST_RELATIVE) -> PUIDLIST_RELATIVE; // acppage-rust/src/types_i386.rs // gen:7e4cff641b54
    pub fn ImageList_Destroy(himl: HIMAGELIST) -> BOOL; // aclui-rust/src/types_i386.rs // gen:70aa3175c1d5
    pub fn ImageList_LoadImageW( hi: HINSTANCE, lpbmp: LPCWSTR, cx: ::core::ffi::c_int, cGrow: ::core::ffi::c_int, crMask: COLORREF, uType: UINT, uFlags: UINT, ) -> HIMAGELIST; // aclui-rust/src/types_i386.rs // gen:b07bcb9616cc
    pub fn InflateRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9abd4088e245
    pub fn InsertMenuItemW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPCMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f9b4501ef1c6
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:b8f760afa374
    pub fn LoadMenuW(arg1: HINSTANCE, arg2: LPCWSTR) -> HMENU; // aclui-rust/src/types_i386.rs // gen:48f45fc09854
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OleRegGetUserType( clsid: *const CLSID, dwFormOfType: DWORD, pszUserType: *mut LPOLESTR, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:be5bcb543788
    pub fn PathAppendW(arg1: LPWSTR, arg2: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:7aab5f3b4bfc
    pub fn PathCreateFromUrlW( pszUrl: LPCWSTR, pszPath: LPWSTR, pcchPath: LPDWORD, dwFlags: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:960cdb07f102
    pub fn PathFindExtensionW(pszPath: LPCWSTR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:6dbe6b8c8fc6
    pub fn PathIsURLW(arg1: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:99bce1c3dce9
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostQuitMessage(arg1: ::core::ffi::c_int); // aclui-rust/src/types_i386.rs // gen:e66160582a3c
    pub fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT; // mf-rust/src/prelude.rs // gen:29dd8f18153d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn ReleaseActCtx(arg1: HANDLE); // aclui-rust/src/types_i386.rs // gen:8ef81952d246
    pub fn ReleaseBindInfo(_: *mut BINDINFO); // itss-rust/src/prelude.rs // gen:f94675da3239
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn SHAlloc(arg1: SIZE_T) -> LPVOID; // acppage-rust/src/types_i386.rs // gen:20ecc1124a23
    pub fn SHAnsiToUnicodeCP( dwCp: DWORD, lpSrcStr: LPCSTR, lpDstStr: LPWSTR, iLen: ::core::ffi::c_int, ) -> DWORD; // fontext-rust/src/types_i386.rs // gen:43ada72c20c2
    pub fn SHFree(arg1: LPVOID); // acppage-rust/src/types_i386.rs // gen:cbd4203df447
    pub fn SHGetFolderPathW( hwnd: HWND, nFolder: ::core::ffi::c_int, hToken: HANDLE, dwFlags: DWORD, pszPath: LPWSTR, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:540c4cbc1403
    pub fn SHRegCloseUSKey(arg1: HUSKEY) -> LONG; // acppage-rust/src/types_i386.rs // gen:155f8a627d67
    pub fn SHRegEnumUSValueW( arg1: HUSKEY, arg2: DWORD, arg3: LPWSTR, pcchValueName: LPDWORD, arg4: LPDWORD, arg5: LPVOID, pcbData: LPDWORD, arg6: ::core::ffi::c_uint, ) -> LONG; // acppage-rust/src/types_i386.rs // gen:f89635369d7d
    pub fn SHRegOpenUSKeyW( arg1: LPCWSTR, arg2: REGSAM, arg3: HUSKEY, arg4: PHUSKEY, arg5: BOOL, ) -> LONG; // acppage-rust/src/types_i386.rs // gen:683e048b409b
    pub fn SHRegQueryUSValueW( arg1: HUSKEY, arg2: LPCWSTR, arg3: LPDWORD, arg4: LPVOID, pcbData: LPDWORD, arg5: BOOL, arg6: LPVOID, dwDefaultDataSize: DWORD, ) -> LONG; // acppage-rust/src/types_i386.rs // gen:81e04b7eea84
    pub fn SHSetParentHwnd(hWnd: HWND, hWndParent: HWND) -> HWND; // fontext-rust/src/types_i386.rs // gen:7cf44031b200
    pub fn SHStrDupW(psz: LPCWSTR, ppwsz: *mut *mut WCHAR) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:60fee15a9af5
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreateVector(arg1: ::core::ffi::c_ushort, arg2: LONG, arg3: ULONG) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:f479b416d4f8
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayGetDim(arg1: *mut SAFEARRAY) -> UINT; // msctf-rust/src/types_i386.rs // gen:b863a6b798a6
    pub fn SafeArrayGetElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:932313bd6183
    pub fn SafeArrayGetElemsize(arg1: *mut SAFEARRAY) -> UINT; // msctf-rust/src/types_i386.rs // gen:4fa356b464ea
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetMenu(arg1: HWND, arg2: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fe388272b3f9
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:543c23f38d91
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn ShellAboutW( hWnd: HWND, szApp: LPCWSTR, szOtherStuff: LPCWSTR, hIcon: HICON, ) -> ::core::ffi::c_int; // acppage-rust/src/types_i386.rs // gen:e8e731024143
    pub fn ShellExecuteExW(arg1: LPSHELLEXECUTEINFOW) -> BOOL; // acppage-rust/src/types_i386.rs // gen:03f45e880901
    pub fn ShellExecuteW( hwnd: HWND, lpOperation: LPCWSTR, lpFile: LPCWSTR, lpParameters: LPCWSTR, lpDirectory: LPCWSTR, nShowCmd: INT, ) -> HINSTANCE; // acppage-rust/src/types_i386.rs // gen:998d96e1c0bf
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn StgCreateStorageEx( arg1: *const WCHAR, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: *mut STGOPTIONS, arg6: *mut ::core::ffi::c_void, arg7: *const IID, arg8: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9271f5dea002
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UrlApplySchemeW(arg1: LPCWSTR, arg2: LPWSTR, pcchOut: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:3fed874ed944
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn Wow64DisableWow64FsRedirection(arg1: *mut PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6ca037e820c8
    pub fn Wow64RevertWow64FsRedirection(arg1: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1b56098f7334
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::ieframe::ieframe_main::get_typeinfo;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// HIMAGELIST: c2rust, iexplore.c
pub type HIMAGELIST = *mut _IMAGELIST;
// IFURLITEM: c2rust, inetfolder.c
pub type IFURLITEM = _IFURLITEM;
// _IFURLITEM: c2rust, inetfolder.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IFURLITEM {
    pub cb: WORD,
    pub Type: BYTE,
    pub Flags: BYTE,
    pub Unknown: UINT,
    pub Url: [WCHAR; 1],
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // classinfo.c
}
pub use crate::types::IID_IHTMLWindow2 as SID_SHTMLWindow; // sdk alias
pub use crate::types::IID_INewWindowManager as SID_SNewWindowManager; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_ieframe: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x69\x65\x66\x72\x61\x6d\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_ieframe };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_InternetExplorerManager: GUID = GUID { Data1: 0xdf4fcc34, Data2: 0x067a, Data3: 0x4e0a, Data4: [0x83, 0x52, 0x4a, 0x1a, 0x50, 0x95, 0x34, 0x6e] };
#[no_mangle]
pub static IID_IInternetExplorerManager: GUID = GUID { Data1: 0xacc84351, Data2: 0x04ff, Data3: 0x44f9, Data4: [0xb2, 0x3f, 0x65, 0x5e, 0xd1, 0x68, 0xc6, 0xd5] };
// ==== end INITGUID storage ====
// sdk/include/psdk/guiddef.h:98 `#define IID_NULL GUID_NULL`; GUID_NULL is the all-zero GUID.
pub static IID_NULL: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
