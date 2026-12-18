//! uiautomationcore-rust prelude — the single import surface the translated modules use.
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
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust), expanded against this island's rb_entry/rb_tree.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};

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
pub const EVENT_OBJECT_INVOKED: i32 = 0x8013; // clang, uia_provider.c
// ==== end port facts ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CreateWindowW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExW(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b7f7e1f8fe7d
#[macro_export] macro_rules! FAILED { ($p0:expr $(,)?) => { (((($p0) as HRESULT) < 0) as c_int) }; } // gen:af2d4585e0cf
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HWND_MESSAGE: HWND = (((-(3 as c_int))) as HWND); // gen:c12d02e5242d
#[inline] // gen:e87655ee83d1
pub unsafe fn IAccessible2_Release(This: *mut IAccessible2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2cfae7136ea6
pub unsafe fn IAccessible2_get_uniqueID(This: *mut IAccessible2, uniqueID: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_uniqueID.unwrap_unchecked())(This, uniqueID) } // widl C wrapper
#[inline] // gen:38e6cbd5f3ba
pub unsafe fn IAccessible_AddRef(This: *mut IAccessible) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a8dc866b6cc9
pub unsafe fn IAccessible_QueryInterface(This: *mut IAccessible, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:90a76ea53351
pub unsafe fn IAccessible_Release(This: *mut IAccessible) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0040aaf05c21
pub unsafe fn IAccessible_accLocation(This: *mut IAccessible, left: *mut LONG, top: *mut LONG, width: *mut LONG, height: *mut LONG, varID: VARIANT) -> HRESULT { ((*(*This).lpVtbl).accLocation.unwrap_unchecked())(This, left, top, width, height, varID) } // widl C wrapper
#[inline] // gen:b86f6d00f0fb
pub unsafe fn IAccessible_get_accChild(This: *mut IAccessible, varChildID: VARIANT, ppdispChild: *mut *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).get_accChild.unwrap_unchecked())(This, varChildID, ppdispChild) } // widl C wrapper
#[inline] // gen:63ea9cd3ad33
pub unsafe fn IAccessible_get_accChildCount(This: *mut IAccessible, pcountChildren: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_accChildCount.unwrap_unchecked())(This, pcountChildren) } // widl C wrapper
#[inline] // gen:a71fbd0e5b50
pub unsafe fn IAccessible_get_accFocus(This: *mut IAccessible, pvarID: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_accFocus.unwrap_unchecked())(This, pvarID) } // widl C wrapper
#[inline] // gen:c7c841a980aa
pub unsafe fn IAccessible_get_accName(This: *mut IAccessible, varID: VARIANT, pszName: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_accName.unwrap_unchecked())(This, varID, pszName) } // widl C wrapper
#[inline] // gen:df123f3311ef
pub unsafe fn IAccessible_get_accParent(This: *mut IAccessible, ppdispParent: *mut *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).get_accParent.unwrap_unchecked())(This, ppdispParent) } // widl C wrapper
#[inline] // gen:cdd7bf6129a6
pub unsafe fn IAccessible_get_accRole(This: *mut IAccessible, varID: VARIANT, role: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_accRole.unwrap_unchecked())(This, varID, role) } // widl C wrapper
#[inline] // gen:6549cee82949
pub unsafe fn IAccessible_get_accState(This: *mut IAccessible, varID: VARIANT, state: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_accState.unwrap_unchecked())(This, varID, state) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:766761f8085d
pub unsafe fn IClassFactory_Release(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1539d41a3d0
pub unsafe fn IGlobalInterfaceTable_GetInterfaceFromGlobal(This: *mut IGlobalInterfaceTable, dwCookie: DWORD, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetInterfaceFromGlobal.unwrap_unchecked())(This, dwCookie, riid, ppv) } // widl C wrapper
#[inline] // gen:d450d5e9feda
pub unsafe fn IGlobalInterfaceTable_RegisterInterfaceInGlobal(This: *mut IGlobalInterfaceTable, pUnk: *mut IUnknown, riid: *const IID, pdwCookie: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).RegisterInterfaceInGlobal.unwrap_unchecked())(This, pUnk, riid, pdwCookie) } // widl C wrapper
#[inline] // gen:84ada80e530f
pub unsafe fn IGlobalInterfaceTable_RevokeInterfaceFromGlobal(This: *mut IGlobalInterfaceTable, dwCookie: DWORD) -> HRESULT { ((*(*This).lpVtbl).RevokeInterfaceFromGlobal.unwrap_unchecked())(This, dwCookie) } // widl C wrapper
#[inline] // gen:69359611c50b
pub unsafe fn ILegacyIAccessibleProvider_get_ChildId(This: *mut ILegacyIAccessibleProvider, pRetVal: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).get_ChildId.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:fcdd55e04abc
pub unsafe fn ILegacyIAccessibleProvider_get_Role(This: *mut ILegacyIAccessibleProvider, pdwRole: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).get_Role.unwrap_unchecked())(This, pdwRole) } // widl C wrapper
#[inline] // gen:cbf4205386ae
pub unsafe fn IProxyProviderWinEventHandler_Release(This: *mut IProxyProviderWinEventHandler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8ea798fcc0d3
pub unsafe fn IProxyProviderWinEventHandler_RespondToWinEvent(This: *mut IProxyProviderWinEventHandler, idWinEvent: DWORD, hwnd: HWND, idObject: LONG, idChild: LONG, pSink: *mut IProxyProviderWinEventSink) -> HRESULT { ((*(*This).lpVtbl).RespondToWinEvent.unwrap_unchecked())(This, idWinEvent, hwnd, idObject, idChild, pSink) } // widl C wrapper
#[inline] // gen:d02f4e43b4ed
pub unsafe fn IProxyProviderWinEventSink_AddAutomationEvent(This: *mut IProxyProviderWinEventSink, pProvider: *mut IRawElementProviderSimple, id: EVENTID) -> HRESULT { ((*(*This).lpVtbl).AddAutomationEvent.unwrap_unchecked())(This, pProvider, id) } // widl C wrapper
#[inline] // gen:c3d81bde5ff3
pub unsafe fn IProxyProviderWinEventSink_AddRef(This: *mut IProxyProviderWinEventSink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:653eb81fda0e
pub unsafe fn IProxyProviderWinEventSink_Release(This: *mut IProxyProviderWinEventSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e803694de032
pub unsafe fn IRawElementProviderAdviseEvents_AddRef(This: *mut IRawElementProviderAdviseEvents) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:08473109fdde
pub unsafe fn IRawElementProviderAdviseEvents_AdviseEventAdded(This: *mut IRawElementProviderAdviseEvents, eventId: EVENTID, propertyIDs: *mut SAFEARRAY) -> HRESULT { ((*(*This).lpVtbl).AdviseEventAdded.unwrap_unchecked())(This, eventId, propertyIDs) } // widl C wrapper
#[inline] // gen:42483ed1f5a4
pub unsafe fn IRawElementProviderAdviseEvents_AdviseEventRemoved(This: *mut IRawElementProviderAdviseEvents, eventId: EVENTID, propertyIDs: *mut SAFEARRAY) -> HRESULT { ((*(*This).lpVtbl).AdviseEventRemoved.unwrap_unchecked())(This, eventId, propertyIDs) } // widl C wrapper
#[inline] // gen:e44faf4f416b
pub unsafe fn IRawElementProviderAdviseEvents_QueryInterface(This: *mut IRawElementProviderAdviseEvents, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e70dae6843e3
pub unsafe fn IRawElementProviderAdviseEvents_Release(This: *mut IRawElementProviderAdviseEvents) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:979f3018e4b7
pub unsafe fn IRawElementProviderFragmentRoot_GetFocus(This: *mut IRawElementProviderFragmentRoot, pRetVal: *mut *mut IRawElementProviderFragment) -> HRESULT { ((*(*This).lpVtbl).GetFocus.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:013e5ba814bd
pub unsafe fn IRawElementProviderFragmentRoot_QueryInterface(This: *mut IRawElementProviderFragmentRoot, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9aef6350fc7a
pub unsafe fn IRawElementProviderFragmentRoot_Release(This: *mut IRawElementProviderFragmentRoot) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6f89ca0908e5
pub unsafe fn IRawElementProviderFragment_GetEmbeddedFragmentRoots(This: *mut IRawElementProviderFragment, pRetVal: *mut *mut SAFEARRAY) -> HRESULT { ((*(*This).lpVtbl).GetEmbeddedFragmentRoots.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:c0628e85dbe1
pub unsafe fn IRawElementProviderFragment_GetRuntimeId(This: *mut IRawElementProviderFragment, pRetVal: *mut *mut SAFEARRAY) -> HRESULT { ((*(*This).lpVtbl).GetRuntimeId.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:91429b844ab4
pub unsafe fn IRawElementProviderFragment_Navigate(This: *mut IRawElementProviderFragment, direction: NavigateDirection, pRetVal: *mut *mut IRawElementProviderFragment) -> HRESULT { ((*(*This).lpVtbl).Navigate.unwrap_unchecked())(This, direction, pRetVal) } // widl C wrapper
#[inline] // gen:f235e761227e
pub unsafe fn IRawElementProviderFragment_QueryInterface(This: *mut IRawElementProviderFragment, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:f896ed8db966
pub unsafe fn IRawElementProviderFragment_Release(This: *mut IRawElementProviderFragment) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fd073b9cce9
pub unsafe fn IRawElementProviderFragment_get_BoundingRectangle(This: *mut IRawElementProviderFragment, pRetVal: *mut UiaRect) -> HRESULT { ((*(*This).lpVtbl).get_BoundingRectangle.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:6c5b16f5f505
pub unsafe fn IRawElementProviderFragment_get_FragmentRoot(This: *mut IRawElementProviderFragment, pRetVal: *mut *mut IRawElementProviderFragmentRoot) -> HRESULT { ((*(*This).lpVtbl).get_FragmentRoot.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:10ad0980910a
pub unsafe fn IRawElementProviderSimple_AddRef(This: *mut IRawElementProviderSimple) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c6a41624f0d5
pub unsafe fn IRawElementProviderSimple_GetPatternProvider(This: *mut IRawElementProviderSimple, patternId: PATTERNID, pRetVal: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).GetPatternProvider.unwrap_unchecked())(This, patternId, pRetVal) } // widl C wrapper
#[inline] // gen:4b40cd43cb6f
pub unsafe fn IRawElementProviderSimple_GetPropertyValue(This: *mut IRawElementProviderSimple, propertyId: PROPERTYID, pRetVal: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).GetPropertyValue.unwrap_unchecked())(This, propertyId, pRetVal) } // widl C wrapper
#[inline] // gen:d6ef4326257a
pub unsafe fn IRawElementProviderSimple_QueryInterface(This: *mut IRawElementProviderSimple, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:d61d96cddb0e
pub unsafe fn IRawElementProviderSimple_Release(This: *mut IRawElementProviderSimple) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9ed2dba1f68e
pub unsafe fn IRawElementProviderSimple_get_HostRawElementProvider(This: *mut IRawElementProviderSimple, pRetVal: *mut *mut IRawElementProviderSimple) -> HRESULT { ((*(*This).lpVtbl).get_HostRawElementProvider.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:5a163cad152d
pub unsafe fn IRawElementProviderSimple_get_ProviderOptions(This: *mut IRawElementProviderSimple, pRetVal: *mut ProviderOptions) -> HRESULT { ((*(*This).lpVtbl).get_ProviderOptions.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8748b95f2e30
pub unsafe fn IServiceProvider_Release(This: *mut IServiceProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1633703c2cd
pub unsafe fn IUIAutomation6_AddRef(This: *mut IUIAutomation6) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b73f085e8a5
pub unsafe fn IUIAutomation6_GetRootElement(This: *mut IUIAutomation6, root: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).GetRootElement.unwrap_unchecked())(This, root) } // widl C wrapper
#[inline] // gen:799f42b9a84e
pub unsafe fn IUIAutomationBoolCondition_AddRef(This: *mut IUIAutomationBoolCondition) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0ec15cd58dd
pub unsafe fn IUIAutomationCacheRequest_AddProperty(This: *mut IUIAutomationCacheRequest, propertyId: PROPERTYID) -> HRESULT { ((*(*This).lpVtbl).AddProperty.unwrap_unchecked())(This, propertyId) } // widl C wrapper
#[inline] // gen:0246235ea751
pub unsafe fn IUIAutomationCacheRequest_AddRef(This: *mut IUIAutomationCacheRequest) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:87243f97bfba
pub unsafe fn IUIAutomationCacheRequest_Release(This: *mut IUIAutomationCacheRequest) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3752312b4857
pub unsafe fn IUIAutomationCondition_AddRef(This: *mut IUIAutomationCondition) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0e7e3f741e75
pub unsafe fn IUIAutomationCondition_Release(This: *mut IUIAutomationCondition) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5e3984a3e33
pub unsafe fn IUIAutomationElement9_AddRef(This: *mut IUIAutomationElement9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1693ea8080f9
pub unsafe fn IUIAutomationElement9_FindAllBuildCache(This: *mut IUIAutomationElement9, scope: TreeScope, condition: *mut IUIAutomationCondition, cacheRequest: *mut IUIAutomationCacheRequest, found: *mut *mut IUIAutomationElementArray) -> HRESULT { ((*(*This).lpVtbl).FindAllBuildCache.unwrap_unchecked())(This, scope, condition, cacheRequest, found) } // widl C wrapper
#[inline] // gen:6723b2cd9563
pub unsafe fn IUIAutomationElement9_FindFirstBuildCache(This: *mut IUIAutomationElement9, scope: TreeScope, condition: *mut IUIAutomationCondition, cacheRequest: *mut IUIAutomationCacheRequest, found: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).FindFirstBuildCache.unwrap_unchecked())(This, scope, condition, cacheRequest, found) } // widl C wrapper
#[inline] // gen:2f66fd1e0688
pub unsafe fn IUIAutomationElementArray_AddRef(This: *mut IUIAutomationElementArray) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f7d7e6d689ef
pub unsafe fn IUIAutomationElementArray_Release(This: *mut IUIAutomationElementArray) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:94cf7f80517a
pub unsafe fn IUIAutomationElement_AddRef(This: *mut IUIAutomationElement) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8d1d968a8871
pub unsafe fn IUIAutomationElement_Release(This: *mut IUIAutomationElement) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0bf36d44e9b3
pub unsafe fn IUIAutomationEventHandler_HandleAutomationEvent(This: *mut IUIAutomationEventHandler, sender: *mut IUIAutomationElement, eventId: EVENTID) -> HRESULT { ((*(*This).lpVtbl).HandleAutomationEvent.unwrap_unchecked())(This, sender, eventId) } // widl C wrapper
#[inline] // gen:18e5826bd53b
pub unsafe fn IUIAutomationEventHandler_QueryInterface(This: *mut IUIAutomationEventHandler, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a96cf1e8e500
pub unsafe fn IUIAutomationEventHandler_Release(This: *mut IUIAutomationEventHandler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:365ca94b5326
pub unsafe fn IUIAutomationFocusChangedEventHandler_HandleFocusChangedEvent(This: *mut IUIAutomationFocusChangedEventHandler, sender: *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).HandleFocusChangedEvent.unwrap_unchecked())(This, sender) } // widl C wrapper
#[inline] // gen:f86b09a5b9f4
pub unsafe fn IUIAutomationFocusChangedEventHandler_QueryInterface(This: *mut IUIAutomationFocusChangedEventHandler, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ed0b0bc0538d
pub unsafe fn IUIAutomationFocusChangedEventHandler_Release(This: *mut IUIAutomationFocusChangedEventHandler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:717789a2f7d9
pub unsafe fn IUIAutomationNotCondition_AddRef(This: *mut IUIAutomationNotCondition) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f835792ebc11
pub unsafe fn IUIAutomationOrCondition_AddRef(This: *mut IUIAutomationOrCondition) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8cfe6c923907
pub unsafe fn IUIAutomationOrCondition_Release(This: *mut IUIAutomationOrCondition) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0c90efc7c559
pub unsafe fn IUIAutomationPropertyCondition_AddRef(This: *mut IUIAutomationPropertyCondition) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6671d7ad7bb6
pub unsafe fn IUIAutomationTreeWalker_AddRef(This: *mut IUIAutomationTreeWalker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8577d2d6d471
pub unsafe fn IUIAutomationTreeWalker_GetFirstChildElementBuildCache(This: *mut IUIAutomationTreeWalker, element: *mut IUIAutomationElement, cacheRequest: *mut IUIAutomationCacheRequest, first: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).GetFirstChildElementBuildCache.unwrap_unchecked())(This, element, cacheRequest, first) } // widl C wrapper
#[inline] // gen:e585c6a8fe47
pub unsafe fn IUIAutomationTreeWalker_GetLastChildElementBuildCache(This: *mut IUIAutomationTreeWalker, element: *mut IUIAutomationElement, cacheRequest: *mut IUIAutomationCacheRequest, last: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).GetLastChildElementBuildCache.unwrap_unchecked())(This, element, cacheRequest, last) } // widl C wrapper
#[inline] // gen:65c6501d90fc
pub unsafe fn IUIAutomationTreeWalker_GetNextSiblingElementBuildCache(This: *mut IUIAutomationTreeWalker, element: *mut IUIAutomationElement, cacheRequest: *mut IUIAutomationCacheRequest, next: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).GetNextSiblingElementBuildCache.unwrap_unchecked())(This, element, cacheRequest, next) } // widl C wrapper
#[inline] // gen:687b3265a8fe
pub unsafe fn IUIAutomationTreeWalker_GetParentElementBuildCache(This: *mut IUIAutomationTreeWalker, element: *mut IUIAutomationElement, cacheRequest: *mut IUIAutomationCacheRequest, parent: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).GetParentElementBuildCache.unwrap_unchecked())(This, element, cacheRequest, parent) } // widl C wrapper
#[inline] // gen:3a48079c3624
pub unsafe fn IUIAutomationTreeWalker_GetPreviousSiblingElementBuildCache(This: *mut IUIAutomationTreeWalker, element: *mut IUIAutomationElement, cacheRequest: *mut IUIAutomationCacheRequest, previous: *mut *mut IUIAutomationElement) -> HRESULT { ((*(*This).lpVtbl).GetPreviousSiblingElementBuildCache.unwrap_unchecked())(This, element, cacheRequest, previous) } // widl C wrapper
#[inline] // gen:c8f7b8cf09db
pub unsafe fn IUIAutomationTreeWalker_Release(This: *mut IUIAutomationTreeWalker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:28b77b0b45b3
pub unsafe fn IValueProvider_get_IsReadOnly(This: *mut IValueProvider, pRetVal: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).get_IsReadOnly.unwrap_unchecked())(This, pRetVal) } // widl C wrapper
#[inline] // gen:932d444b57d0
pub unsafe fn IWineUiaEventAdviser_AddRef(This: *mut IWineUiaEventAdviser) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2bcc33d00a25
pub unsafe fn IWineUiaEventAdviser_Release(This: *mut IWineUiaEventAdviser) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bccc46b2b741
pub unsafe fn IWineUiaEventAdviser_advise(This: *mut IWineUiaEventAdviser, advise_added: BOOL, huiaevent: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).advise.unwrap_unchecked())(This, advise_added, huiaevent) } // widl C wrapper
#[inline] // gen:0c64e8cedb12
pub unsafe fn IWineUiaEvent_AddRef(This: *mut IWineUiaEvent) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:00917790b4fe
pub unsafe fn IWineUiaEvent_Release(This: *mut IWineUiaEvent) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:63e7f0334d0e
pub unsafe fn IWineUiaEvent_advise_events(This: *mut IWineUiaEvent, advise_added: BOOL, adviser_start_idx: LONG) -> HRESULT { ((*(*This).lpVtbl).advise_events.unwrap_unchecked())(This, advise_added, adviser_start_idx) } // widl C wrapper
#[inline] // gen:53ece462ca53
pub unsafe fn IWineUiaEvent_raise_event(This: *mut IWineUiaEvent, in_node: VARIANT, in_nav_start_node: VARIANT) -> HRESULT { ((*(*This).lpVtbl).raise_event.unwrap_unchecked())(This, in_node, in_nav_start_node) } // widl C wrapper
#[inline] // gen:95fafc2b394f
pub unsafe fn IWineUiaEvent_set_event_data(This: *mut IWineUiaEvent, event_guid: *const GUID, scope: LONG, runtime_id: VARIANT, event_iface: *mut IWineUiaEvent) -> HRESULT { ((*(*This).lpVtbl).set_event_data.unwrap_unchecked())(This, event_guid, scope, runtime_id, event_iface) } // widl C wrapper
#[inline] // gen:a9abce271c50
pub unsafe fn IWineUiaNode_AddRef(This: *mut IWineUiaNode) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:06b2708a1742
pub unsafe fn IWineUiaNode_Release(This: *mut IWineUiaNode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5da91e1d6f9
pub unsafe fn IWineUiaNode_attach_event(This: *mut IWineUiaNode, proc_id: LONG, event_cookie: LONG, ret_event: *mut *mut IWineUiaEvent) -> HRESULT { ((*(*This).lpVtbl).attach_event.unwrap_unchecked())(This, proc_id, event_cookie, ret_event) } // widl C wrapper
#[inline] // gen:d2c7e2a7e3d1
pub unsafe fn IWineUiaNode_disconnect(This: *mut IWineUiaNode) -> HRESULT { ((*(*This).lpVtbl).disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4bce7659895f
pub unsafe fn IWineUiaNode_get_hwnd(This: *mut IWineUiaNode, out_hwnd: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).get_hwnd.unwrap_unchecked())(This, out_hwnd) } // widl C wrapper
#[inline] // gen:d6b679550a31
pub unsafe fn IWineUiaNode_get_prop_val(This: *mut IWineUiaNode, prop_guid: *const GUID, ret_val: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_prop_val.unwrap_unchecked())(This, prop_guid, ret_val) } // widl C wrapper
#[inline] // gen:234823af9570
pub unsafe fn IWineUiaNode_get_provider(This: *mut IWineUiaNode, idx: ::core::ffi::c_int, out_prov: *mut *mut IWineUiaProvider) -> HRESULT { ((*(*This).lpVtbl).get_provider.unwrap_unchecked())(This, idx, out_prov) } // widl C wrapper
#[inline] // gen:1907671c6e87
pub unsafe fn IWineUiaProvider_AddRef(This: *mut IWineUiaProvider) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:24cd08a2aafa
pub unsafe fn IWineUiaProvider_Release(This: *mut IWineUiaProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:99f4d74e1aba
pub unsafe fn IWineUiaProvider_attach_event(This: *mut IWineUiaProvider, huiaevent: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).attach_event.unwrap_unchecked())(This, huiaevent) } // widl C wrapper
#[inline] // gen:cf136381ab23
pub unsafe fn IWineUiaProvider_create_node_from_prov(This: *mut IWineUiaProvider, flags: LONG, ret_val: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).create_node_from_prov.unwrap_unchecked())(This, flags, ret_val) } // widl C wrapper
#[inline] // gen:3e77e66427f9
pub unsafe fn IWineUiaProvider_get_focus(This: *mut IWineUiaProvider, flags: LONG, ret_val: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_focus.unwrap_unchecked())(This, flags, ret_val) } // widl C wrapper
#[inline] // gen:11deb60be399
pub unsafe fn IWineUiaProvider_get_prop_val(This: *mut IWineUiaProvider, prop_info: *const uia_prop_info, ret_val: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_prop_val.unwrap_unchecked())(This, prop_info, ret_val) } // widl C wrapper
#[inline] // gen:7adee2544d8a
pub unsafe fn IWineUiaProvider_get_prov_opts(This: *mut IWineUiaProvider, out_opts: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).get_prov_opts.unwrap_unchecked())(This, out_opts) } // widl C wrapper
#[inline] // gen:0ce7bce4b7ef
pub unsafe fn IWineUiaProvider_has_parent(This: *mut IWineUiaProvider, out_val: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).has_parent.unwrap_unchecked())(This, out_val) } // widl C wrapper
#[inline] // gen:f517009b3299
pub unsafe fn IWineUiaProvider_navigate(This: *mut IWineUiaProvider, nav_dir: ::core::ffi::c_int, ret_val: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).navigate.unwrap_unchecked())(This, nav_dir, ret_val) } // widl C wrapper
#[inline] // gen:84f58d4e6e1b
pub unsafe fn IWineUiaProvider_respond_to_win_event(This: *mut IWineUiaProvider, win_event: DWORD, hwnd: ULONG, obj_id: LONG, child_id: LONG, sink: *mut IProxyProviderWinEventSink) -> HRESULT { ((*(*This).lpVtbl).respond_to_win_event.unwrap_unchecked())(This, win_event, hwnd, obj_id, child_id, sink) } // widl C wrapper
pub const NOERROR: HRESULT = ((0) as HRESULT); // gen:e8f751a60ae6
pub const OBJID_CLIENT: LONG = ((0xFFFFFFFCu32) as LONG); // gen:4d69ac8b63fd
pub const OBJID_WINDOW: LONG = ((0x00000000) as LONG); // gen:c0f408bfe1bb
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub use crate::{CreateWindowW, FAILED, IsEqualIID, V_ARRAY, V_BOOL, V_DISPATCH, V_I4, V_UNKNOWN, V_VT};
// ==== end SDK header macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AutomationElementMode_Full: AutomationElementMode = AutomationElementMode_AutomationElementMode_Full; // island enum // gen:3e1d912c6906
pub const AutomationElementMode_None: AutomationElementMode = AutomationElementMode_AutomationElementMode_None; // island enum // gen:8e96f8f31148
pub const AutomationIdentifierType_Event: AutomationIdentifierType = AutomationIdentifierType_AutomationIdentifierType_Event; // island enum // gen:1d0e59045fd2
pub const AutomationIdentifierType_Property: AutomationIdentifierType = AutomationIdentifierType_AutomationIdentifierType_Property; // island enum // gen:916e74a9e455
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const COINIT_MULTITHREADED: tagCOINIT = tagCOINIT_COINIT_MULTITHREADED; // island enum // gen:ebc1ee629743
pub const ConditionType_And: ConditionType = ConditionType_ConditionType_And; // island enum // gen:69b89eebdbe9
pub const ConditionType_False: ConditionType = ConditionType_ConditionType_False; // island enum // gen:2fd1f12eb05d
pub const ConditionType_Not: ConditionType = ConditionType_ConditionType_Not; // island enum // gen:3aed58d732c9
pub const ConditionType_Or: ConditionType = ConditionType_ConditionType_Or; // island enum // gen:a9de12517ef2
pub const ConditionType_Property: ConditionType = ConditionType_ConditionType_Property; // island enum // gen:10c8fdbe0812
pub const ConditionType_True: ConditionType = ConditionType_ConditionType_True; // island enum // gen:f4bdd67adf89
pub const EVENT_TYPE_CLIENTSIDE: uia_event_type = uia_event_type_EVENT_TYPE_CLIENTSIDE; // island enum // gen:52a8f991064e
pub const EVENT_TYPE_SERVERSIDE: uia_event_type = uia_event_type_EVENT_TYPE_SERVERSIDE; // island enum // gen:2cb68e9283f5
pub const EventArgsType_AsyncContentLoaded: EventArgsType = EventArgsType_EventArgsType_AsyncContentLoaded; // island enum // gen:18bf933ef12f
pub const EventArgsType_Changes: EventArgsType = EventArgsType_EventArgsType_Changes; // island enum // gen:e5339cf40f28
pub const EventArgsType_Notification: EventArgsType = EventArgsType_EventArgsType_Notification; // island enum // gen:09812c2d6206
pub const EventArgsType_PropertyChanged: EventArgsType = EventArgsType_EventArgsType_PropertyChanged; // island enum // gen:5e8ba714b0a5
pub const EventArgsType_Simple: EventArgsType = EventArgsType_EventArgsType_Simple; // island enum // gen:f6fa97b135ad
pub const EventArgsType_StructureChanged: EventArgsType = EventArgsType_EventArgsType_StructureChanged; // island enum // gen:3ab80aeb0fec
pub const EventArgsType_TextEditTextChanged: EventArgsType = EventArgsType_EventArgsType_TextEditTextChanged; // island enum // gen:8b2fa891a6ca
pub const EventArgsType_WindowClosed: EventArgsType = EventArgsType_EventArgsType_WindowClosed; // island enum // gen:df53c2756983
pub const NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS: uia_node_flags = uia_node_flags_NODE_FLAG_IGNORE_CLIENTSIDE_HWND_PROVS; // island enum // gen:ff22602991d1
pub const NODE_FLAG_IGNORE_COM_THREADING: uia_node_flags = uia_node_flags_NODE_FLAG_IGNORE_COM_THREADING; // island enum // gen:543712ff4178
pub const NODE_FLAG_NO_PREPARE: uia_node_flags = uia_node_flags_NODE_FLAG_NO_PREPARE; // island enum // gen:257077fef504
pub const NavigateDirection_FirstChild: NavigateDirection = NavigateDirection_NavigateDirection_FirstChild; // island enum // gen:4f2c2249da08
pub const NavigateDirection_LastChild: NavigateDirection = NavigateDirection_NavigateDirection_LastChild; // island enum // gen:8e0a2ab39026
pub const NavigateDirection_NextSibling: NavigateDirection = NavigateDirection_NavigateDirection_NextSibling; // island enum // gen:341cf2810989
pub const NavigateDirection_Parent: NavigateDirection = NavigateDirection_NavigateDirection_Parent; // island enum // gen:7ea298c3a31f
pub const NavigateDirection_PreviousSibling: NavigateDirection = NavigateDirection_NavigateDirection_PreviousSibling; // island enum // gen:f37a6f0d3d9b
pub const NormalizeState_None: NormalizeState = NormalizeState_NormalizeState_None; // island enum // gen:c6bf5aa5706b
pub const NormalizeState_View: NormalizeState = NormalizeState_NormalizeState_View; // island enum // gen:d7c929aea908
pub const PROP_TYPE_ELEM_PROP: uia_prop_type = uia_prop_type_PROP_TYPE_ELEM_PROP; // island enum // gen:e391cc25be2f
pub const PROP_TYPE_PATTERN_PROP: uia_prop_type = uia_prop_type_PROP_TYPE_PATTERN_PROP; // island enum // gen:2e3eeab3fcb3
pub const PROP_TYPE_SPECIAL: uia_prop_type = uia_prop_type_PROP_TYPE_SPECIAL; // island enum // gen:2b7a6a6f8d3a
pub const PROV_METHOD_FLAG_RETURN_NODE_LRES: provider_method_flags = provider_method_flags_PROV_METHOD_FLAG_RETURN_NODE_LRES; // island enum // gen:86a1dd1bdb2c
pub const PROV_TYPE_COUNT: uia_node_prov_type = uia_node_prov_type_PROV_TYPE_COUNT; // island enum // gen:f800c617795b
pub const PROV_TYPE_HWND: uia_node_prov_type = uia_node_prov_type_PROV_TYPE_HWND; // island enum // gen:e46352af8168
pub const PROV_TYPE_MAIN: uia_node_prov_type = uia_node_prov_type_PROV_TYPE_MAIN; // island enum // gen:fed107515468
pub const PROV_TYPE_NONCLIENT: uia_node_prov_type = uia_node_prov_type_PROV_TYPE_NONCLIENT; // island enum // gen:63ba44dfd53c
pub const PROV_TYPE_OVERRIDE: uia_node_prov_type = uia_node_prov_type_PROV_TYPE_OVERRIDE; // island enum // gen:9dbdb9f4daca
pub const PropertyConditionFlags_None: PropertyConditionFlags = PropertyConditionFlags_PropertyConditionFlags_None; // island enum // gen:0392d842da88
pub const ProviderOptions_ClientSideProvider: ProviderOptions = ProviderOptions_ProviderOptions_ClientSideProvider; // island enum // gen:b6145c7ed3ce
pub const ProviderOptions_HasNativeIAccessible: ProviderOptions = ProviderOptions_ProviderOptions_HasNativeIAccessible; // island enum // gen:85ecb21a9581
pub const ProviderOptions_NonClientAreaProvider: ProviderOptions = ProviderOptions_ProviderOptions_NonClientAreaProvider; // island enum // gen:5b4213febfc3
pub const ProviderOptions_OverrideProvider: ProviderOptions = ProviderOptions_ProviderOptions_OverrideProvider; // island enum // gen:c6c684316d18
pub const ProviderOptions_ProviderOwnsSetFocus: ProviderOptions = ProviderOptions_ProviderOptions_ProviderOwnsSetFocus; // island enum // gen:429e2cf8e84a
pub const ProviderOptions_ServerSideProvider: ProviderOptions = ProviderOptions_ProviderOptions_ServerSideProvider; // island enum // gen:6f7220a37a4d
pub const ProviderOptions_UseClientCoordinates: ProviderOptions = ProviderOptions_ProviderOptions_UseClientCoordinates; // island enum // gen:6f3b8ef13032
pub const ProviderOptions_UseComThreading: ProviderOptions = ProviderOptions_ProviderOptions_UseComThreading; // island enum // gen:a98074ff31cf
pub const ProviderType_BaseHwnd: ProviderType = ProviderType_ProviderType_BaseHwnd; // island enum // gen:6b319d9de285
pub const ProviderType_NonClientArea: ProviderType = ProviderType_ProviderType_NonClientArea; // island enum // gen:4d04a83be8d2
pub const ProviderType_Proxy: ProviderType = ProviderType_ProviderType_Proxy; // island enum // gen:a9b06f22b74a
pub const TreeScope_Children: TreeScope = TreeScope_TreeScope_Children; // island enum // gen:f078dd1ff393
pub const TreeScope_Descendants: TreeScope = TreeScope_TreeScope_Descendants; // island enum // gen:8a7fadaf9040
pub const TreeScope_Element: TreeScope = TreeScope_TreeScope_Element; // island enum // gen:d4104ef9f9cc
pub const TreeScope_Subtree: TreeScope = TreeScope_TreeScope_Subtree; // island enum // gen:2c99bda81a3e
pub const TreeTraversalOptions_Default: TreeTraversalOptions = TreeTraversalOptions_TreeTraversalOptions_Default; // island enum // gen:88a45dc71f3a
pub const TreeTraversalOptions_LastToFirstOrder: TreeTraversalOptions = TreeTraversalOptions_TreeTraversalOptions_LastToFirstOrder; // island enum // gen:52cdf22a65f4
pub const UIAutomationType_Array: UIAutomationType = UIAutomationType_UIAutomationType_Array; // island enum // gen:108b07502c66
pub const UIAutomationType_Bool: UIAutomationType = UIAutomationType_UIAutomationType_Bool; // island enum // gen:40352ced0213
pub const UIAutomationType_Double: UIAutomationType = UIAutomationType_UIAutomationType_Double; // island enum // gen:cfe87f8abe92
pub const UIAutomationType_DoubleArray: UIAutomationType = UIAutomationType_UIAutomationType_DoubleArray; // island enum // gen:bb2d9f46f576
pub const UIAutomationType_Element: UIAutomationType = UIAutomationType_UIAutomationType_Element; // island enum // gen:b1699c7f760f
pub const UIAutomationType_ElementArray: UIAutomationType = UIAutomationType_UIAutomationType_ElementArray; // island enum // gen:272ca2c40207
pub const UIAutomationType_Int: UIAutomationType = UIAutomationType_UIAutomationType_Int; // island enum // gen:683d3149bf7d
pub const UIAutomationType_IntArray: UIAutomationType = UIAutomationType_UIAutomationType_IntArray; // island enum // gen:0af0a3e1e959
pub const UIAutomationType_Rect: UIAutomationType = UIAutomationType_UIAutomationType_Rect; // island enum // gen:908537bd70b0
pub const UIAutomationType_String: UIAutomationType = UIAutomationType_UIAutomationType_String; // island enum // gen:14a6c82ad670
pub const VT_ARRAY: VARENUM = VARENUM_VT_ARRAY; // island enum // gen:b7cf6ea32767
pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum // gen:c4d7afe1136c
pub const VT_BSTR: VARENUM = VARENUM_VT_BSTR; // island enum // gen:a461f7adde45
pub const VT_DISPATCH: VARENUM = VARENUM_VT_DISPATCH; // island enum // gen:7be29f2c4786
pub const VT_EMPTY: VARENUM = VARENUM_VT_EMPTY; // island enum // gen:0c7d1552c581
pub const VT_I4: VARENUM = VARENUM_VT_I4; // island enum // gen:325d4c78ebc7
pub const VT_I8: VARENUM = VARENUM_VT_I8; // island enum // gen:d31a054fa518
pub const VT_R8: VARENUM = VARENUM_VT_R8; // island enum // gen:9236ca0d94f6
pub const VT_UINT_PTR: VARENUM = VARENUM_VT_UINT_PTR; // island enum // gen:6ea328e560ec
pub const VT_UNKNOWN: VARENUM = VARENUM_VT_UNKNOWN; // island enum // gen:b467b4210365
pub const VT_VARIANT: VARENUM = VARENUM_VT_VARIANT; // island enum // gen:b425b37ebd95
// (tree-consensus `pub const V_BSTR: DWORD = 8` dropped: it is shell32's, not oleauto.h's V_BSTR macro)
// pub const V_BSTR: DWORD = 8; // shell32-rust/src/shell32/sdk_consts.rs // gen:a731cb8b2474
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn _recalloc( _Memory: *mut ::core::ffi::c_void, _Count: usize, _Size: usize, ) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:3c23b2bbb227
    pub fn bsearch( _Key: *const ::core::ffi::c_void, _Base: *const ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:b704bd64482a
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static CLSID_StdGlobalInterfaceTable: CLSID; // evr-rust/src/types_amd64.rs // gen:1dfc0c33b49a
}
extern "system" {
    pub fn AccessibleObjectFromWindow( arg1: HWND, arg2: DWORD, arg3: *const IID, arg4: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msutb-rust/src/types_i386.rs // gen:e22b7318853e
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateFreeThreadedMarshaler( punkOuter: LPUNKNOWN, ppunkMarshal: *mut LPUNKNOWN, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:aed1cc79a798
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoDecrementMTAUsage(cookie: CO_MTA_USAGE_COOKIE) -> HRESULT; // dinput-rust/src/types_i386.rs // gen:b76ed01702d5
    pub fn CoIncrementMTAUsage(cookie: *mut CO_MTA_USAGE_COOKIE) -> HRESULT; // dinput-rust/src/types_i386.rs // gen:bcd50b5b2400
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EnumWindows(lpEnumFunc: WNDENUMPROC, lParam: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f83927fc162
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn FreeLibraryAndExitThread(arg1: HMODULE, arg2: DWORD) -> !; // aclui-rust/src/types_i386.rs // gen:ee650b60881b
    pub fn GetAncestor(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:15ff8f922c6e
    pub fn GetClassNameW( hWnd: HWND, lpClassName: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:3686ab1265e3
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetGUIThreadInfo(arg1: DWORD, arg2: LPGUITHREADINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:df801c0401b5
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetModuleHandleExW(arg1: DWORD, arg2: LPCWSTR, arg3: *mut HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e24f313d56d9
    pub fn GetWindow(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:76e43ccd4ee7
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6e6ec69d00ea
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn IntersectRect(arg1: LPRECT, arg2: LPCRECT, arg3: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:63e50b34f63a
    pub fn IsIconic(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5d7ff7f90413
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LresultFromObject(arg1: *const IID, arg2: WPARAM, arg3: LPUNKNOWN) -> LRESULT; // msutb-rust/src/types_i386.rs // gen:a7905200c1c6
    pub fn MapWindowPoints( hWndFrom: HWND, hWndTo: HWND, lpPoints: LPPOINT, cPoints: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9c84986486a6
    pub fn ObjectFromLresult( arg1: LRESULT, arg2: *const IID, arg3: WPARAM, arg4: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msutb-rust/src/types_i386.rs // gen:113ae0ffaa18
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCopy(arg1: *mut SAFEARRAY, arg2: *mut *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:3ead26379c97
    pub fn SafeArrayCreate(arg1: ::core::ffi::c_ushort, arg2: UINT, arg3: *mut SAFEARRAYBOUND) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:0be7f8c96e97
    pub fn SafeArrayCreateVector(arg1: ::core::ffi::c_ushort, arg2: LONG, arg3: ULONG) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:f479b416d4f8
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayGetDim(arg1: *mut SAFEARRAY) -> UINT; // msctf-rust/src/types_i386.rs // gen:b863a6b798a6
    pub fn SafeArrayGetElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:932313bd6183
    pub fn SafeArrayGetLBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:41abbb0c0670
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayGetVartype(arg1: *mut SAFEARRAY, arg2: *mut VARTYPE) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:c372f24fd93d
    pub fn SafeArrayPutElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:1d9ade71e88e
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SendMessageTimeoutW( arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM, arg5: UINT, arg6: UINT, arg7: PDWORD_PTR, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:5c8462911a8d
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetWinEventHook( arg1: UINT, arg2: UINT, arg3: HMODULE, arg4: WINEVENTPROC, arg5: DWORD, arg6: DWORD, arg7: UINT, ) -> HWINEVENTHOOK; // aclui-rust/src/types_i386.rs // gen:4c5755aac51c
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // atl-rust/src/prelude.rs // gen:a60d4a8df9f7
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysReAllocStringLen( pbstr: *mut BSTR, arg1: *const OLECHAR, len: UINT, ) -> ::core::ffi::c_int; // msctf-rust/src/types_i386.rs // gen:7cff9b617824
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UnhookWinEvent(arg1: HWINEVENTHOOK) -> BOOL; // aclui-rust/src/types_i386.rs // gen:678dc527bab2
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn WindowFromAccessibleObject(arg1: *mut IAccessible, arg2: *mut HWND) -> HRESULT; // msutb-rust/src/types_i386.rs // gen:f54547fc3dd6
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// uia_event_handler_event_id_map_entry: c2rust, uia_com_client.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uia_event_handler_event_id_map_entry {
    pub entry: rb_entry,
    pub event_id: ::core::ffi::c_int,
    pub handlers_list: list,
}
// uia_event_handler_map_entry: c2rust, uia_com_client.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uia_event_handler_map_entry {
    pub entry: rb_entry,
    pub handler_iface: *mut IUnknown,
    pub runtime_id: *mut SAFEARRAY,
    pub event_id: ::core::ffi::c_int,
    pub handlers_list: list,
    pub handler_event_id_map: *mut uia_event_handler_event_id_map_entry,
    pub handler_event_id_map_list_entry: list,
}
// uia_hwnd_map_entry: c2rust, uia_utils.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uia_hwnd_map_entry {
    pub entry: rb_entry,
    pub hwnd: HWND,
}
// uia_provider_thread_map_entry: c2rust, uia_provider.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct uia_provider_thread_map_entry {
    pub entry: rb_entry,
    pub runtime_id: *mut SAFEARRAY,
    pub nodes_list: list,
}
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
    ) -> ::core::ffi::c_int; // uia_client.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_uiautomation: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x75\x69\x61\x75\x74\x6f\x6d\x61\x74\x69\x6f\x6e\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_uiautomation };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static AcceleratorKey_Property_GUID: GUID = GUID { Data1: 0x514865df, Data2: 0x2557, Data3: 0x4cb9, Data4: [0xae, 0xed, 0x6c, 0xed, 0x08, 0x4c, 0xe5, 0x2c] };
#[no_mangle]
pub static AccessKey_Property_GUID: GUID = GUID { Data1: 0x06827b12, Data2: 0xa7f9, Data3: 0x4a15, Data4: [0x91, 0x7c, 0xff, 0xa5, 0xad, 0x3e, 0xb0, 0xa7] };
#[no_mangle]
pub static AnnotationObjects_Property_GUID: GUID = GUID { Data1: 0x310910c8, Data2: 0x7c6e, Data3: 0x4f20, Data4: [0xbe, 0xcd, 0x4a, 0xaf, 0x6d, 0x19, 0x11, 0x56] };
#[no_mangle]
pub static AnnotationTypes_Property_GUID: GUID = GUID { Data1: 0x64b71f76, Data2: 0x53c4, Data3: 0x4696, Data4: [0xa2, 0x19, 0x20, 0xe9, 0x40, 0xc9, 0xa1, 0x76] };
#[no_mangle]
pub static Annotation_AnnotationTypeId_Property_GUID: GUID = GUID { Data1: 0x20ae484f, Data2: 0x69ef, Data3: 0x4c48, Data4: [0x8f, 0x5b, 0xc4, 0x93, 0x8b, 0x20, 0x6a, 0xc7] };
#[no_mangle]
pub static Annotation_AnnotationTypeName_Property_GUID: GUID = GUID { Data1: 0x9b818892, Data2: 0x5ac9, Data3: 0x4af9, Data4: [0xaa, 0x96, 0xf5, 0x8a, 0x77, 0xb0, 0x58, 0xe3] };
#[no_mangle]
pub static Annotation_Author_Property_GUID: GUID = GUID { Data1: 0x7a528462, Data2: 0x9c5c, Data3: 0x4a03, Data4: [0xa9, 0x74, 0x8b, 0x30, 0x7a, 0x99, 0x37, 0xf2] };
#[no_mangle]
pub static Annotation_DateTime_Property_GUID: GUID = GUID { Data1: 0x99b5ca5d, Data2: 0x1acf, Data3: 0x414b, Data4: [0xa4, 0xd0, 0x6b, 0x35, 0x0b, 0x04, 0x75, 0x78] };
#[no_mangle]
pub static Annotation_Pattern_GUID: GUID = GUID { Data1: 0xf6c72ad7, Data2: 0x356c, Data3: 0x4850, Data4: [0x92, 0x91, 0x31, 0x6f, 0x60, 0x8a, 0x8c, 0x84] };
#[no_mangle]
pub static Annotation_Target_Property_GUID: GUID = GUID { Data1: 0xb71b302d, Data2: 0x2104, Data3: 0x44ad, Data4: [0x9c, 0x5c, 0x09, 0x2b, 0x49, 0x07, 0xd7, 0x0f] };
#[no_mangle]
pub static AppBar_Control_GUID: GUID = GUID { Data1: 0x6114908d, Data2: 0xcc02, Data3: 0x4d37, Data4: [0x87, 0x5b, 0xb5, 0x30, 0xc7, 0x13, 0x95, 0x54] };
#[no_mangle]
pub static AriaProperties_Property_GUID: GUID = GUID { Data1: 0x4213678c, Data2: 0xe025, Data3: 0x4922, Data4: [0xbe, 0xb5, 0xe4, 0x3b, 0xa0, 0x8e, 0x62, 0x21] };
#[no_mangle]
pub static AriaRole_Property_GUID: GUID = GUID { Data1: 0xdd207b95, Data2: 0xbe4a, Data3: 0x4e0d, Data4: [0xb7, 0x27, 0x63, 0xac, 0xe9, 0x4b, 0x69, 0x16] };
#[no_mangle]
pub static AsyncContentLoaded_Event_GUID: GUID = GUID { Data1: 0x5fdee11c, Data2: 0xd2fa, Data3: 0x4fb9, Data4: [0x90, 0x4e, 0x5c, 0xbe, 0xe8, 0x94, 0xd5, 0xef] };
#[no_mangle]
pub static AutomationFocusChanged_Event_GUID: GUID = GUID { Data1: 0xb68a1f17, Data2: 0xf60d, Data3: 0x41a7, Data4: [0xa3, 0xcc, 0xb0, 0x52, 0x92, 0x15, 0x5f, 0xe0] };
#[no_mangle]
pub static AutomationId_Property_GUID: GUID = GUID { Data1: 0xc82c0500, Data2: 0xb60e, Data3: 0x4310, Data4: [0xa2, 0x67, 0x30, 0x3c, 0x53, 0x1f, 0x8e, 0xe5] };
#[no_mangle]
pub static AutomationPropertyChanged_Event_GUID: GUID = GUID { Data1: 0x2527fba1, Data2: 0x8d7a, Data3: 0x4630, Data4: [0xa4, 0xcc, 0xe6, 0x63, 0x15, 0x94, 0x2f, 0x52] };
#[no_mangle]
pub static BoundingRectangle_Property_GUID: GUID = GUID { Data1: 0x7bbfe8b2, Data2: 0x3bfc, Data3: 0x48dd, Data4: [0xb7, 0x29, 0xc7, 0x94, 0xb8, 0x46, 0xe9, 0xa1] };
#[no_mangle]
pub static Button_Control_GUID: GUID = GUID { Data1: 0x5a78e369, Data2: 0xc6a1, Data3: 0x4f33, Data4: [0xa9, 0xd7, 0x79, 0xf2, 0x0d, 0x0c, 0x78, 0x8e] };
#[no_mangle]
pub static Calendar_Control_GUID: GUID = GUID { Data1: 0x8913eb88, Data2: 0x00e5, Data3: 0x46bc, Data4: [0x8e, 0x4e, 0x14, 0xa7, 0x86, 0xe1, 0x65, 0xa1] };
#[no_mangle]
pub static CenterPoint_Property_GUID: GUID = GUID { Data1: 0x0cb00c08, Data2: 0x540c, Data3: 0x4edb, Data4: [0x94, 0x45, 0x26, 0x35, 0x9e, 0xa6, 0x97, 0x85] };
#[no_mangle]
pub static Changes_Event_GUID: GUID = GUID { Data1: 0x7df26714, Data2: 0x614f, Data3: 0x4e05, Data4: [0x94, 0x88, 0x71, 0x6c, 0x5b, 0xa1, 0x94, 0x36] };
#[no_mangle]
pub static CheckBox_Control_GUID: GUID = GUID { Data1: 0xfb50f922, Data2: 0xa3db, Data3: 0x49c0, Data4: [0x8b, 0xc3, 0x06, 0xda, 0xd5, 0x57, 0x78, 0xe2] };
#[no_mangle]
pub static ClassName_Property_GUID: GUID = GUID { Data1: 0x157b7215, Data2: 0x894f, Data3: 0x4b65, Data4: [0x84, 0xe2, 0xaa, 0xc0, 0xda, 0x08, 0xb1, 0x6b] };
#[no_mangle]
pub static ClickablePoint_Property_GUID: GUID = GUID { Data1: 0x0196903b, Data2: 0xb203, Data3: 0x4818, Data4: [0xa9, 0xf3, 0xf0, 0x8e, 0x67, 0x5f, 0x23, 0x41] };
#[no_mangle]
pub static ComboBox_Control_GUID: GUID = GUID { Data1: 0x54cb426c, Data2: 0x2f33, Data3: 0x4fff, Data4: [0xaa, 0xa1, 0xae, 0xf6, 0x0d, 0xac, 0x5d, 0xeb] };
#[no_mangle]
pub static ControlType_Property_GUID: GUID = GUID { Data1: 0xca774fea, Data2: 0x28ac, Data3: 0x4bc2, Data4: [0x94, 0xca, 0xac, 0xec, 0x6d, 0x6c, 0x10, 0xa3] };
#[no_mangle]
pub static ControllerFor_Property_GUID: GUID = GUID { Data1: 0x51124c8a, Data2: 0xa5d2, Data3: 0x4f13, Data4: [0x9b, 0xe6, 0x7f, 0xa8, 0xba, 0x9d, 0x3a, 0x90] };
#[no_mangle]
pub static Culture_Property_GUID: GUID = GUID { Data1: 0xe2d74f27, Data2: 0x3d79, Data3: 0x4dc2, Data4: [0xb8, 0x8b, 0x30, 0x44, 0x96, 0x3a, 0x8a, 0xfb] };
#[no_mangle]
pub static CustomNavigation_Pattern_GUID: GUID = GUID { Data1: 0xafea938a, Data2: 0x621e, Data3: 0x4054, Data4: [0xbb, 0x2c, 0x2f, 0x46, 0x11, 0x4d, 0xac, 0x3f] };
#[no_mangle]
pub static Custom_Control_GUID: GUID = GUID { Data1: 0xf29ea0c3, Data2: 0xadb7, Data3: 0x430a, Data4: [0xba, 0x90, 0xe5, 0x2c, 0x73, 0x13, 0xe6, 0xed] };
#[no_mangle]
pub static DataGrid_Control_GUID: GUID = GUID { Data1: 0x84b783af, Data2: 0xd103, Data3: 0x4b0a, Data4: [0x84, 0x15, 0xe7, 0x39, 0x42, 0x41, 0x0f, 0x4b] };
#[no_mangle]
pub static DataItem_Control_GUID: GUID = GUID { Data1: 0xa0177842, Data2: 0xd94f, Data3: 0x42a5, Data4: [0x81, 0x4b, 0x60, 0x68, 0xad, 0xdc, 0x8d, 0xa5] };
#[no_mangle]
pub static DescribedBy_Property_GUID: GUID = GUID { Data1: 0x7c5865b8, Data2: 0x9992, Data3: 0x40fd, Data4: [0x8d, 0xb0, 0x6b, 0xf1, 0xd3, 0x17, 0xf9, 0x98] };
#[no_mangle]
pub static Dock_DockPosition_Property_GUID: GUID = GUID { Data1: 0x6d67f02e, Data2: 0xc0b0, Data3: 0x4b10, Data4: [0xb5, 0xb9, 0x18, 0xd6, 0xec, 0xf9, 0x87, 0x60] };
#[no_mangle]
pub static Dock_Pattern_GUID: GUID = GUID { Data1: 0x9cbaa846, Data2: 0x83c8, Data3: 0x428d, Data4: [0x82, 0x7f, 0x7e, 0x60, 0x63, 0xfe, 0x06, 0x20] };
#[no_mangle]
pub static Document_Control_GUID: GUID = GUID { Data1: 0x3cd6bb6f, Data2: 0x6f08, Data3: 0x4562, Data4: [0xb2, 0x29, 0xe4, 0xe2, 0xfc, 0x7a, 0x9e, 0xb4] };
#[no_mangle]
pub static Drag_DragCancel_Event_GUID: GUID = GUID { Data1: 0xc3ede6fa, Data2: 0x3451, Data3: 0x4e0f, Data4: [0x9e, 0x71, 0xdf, 0x9c, 0x28, 0x0a, 0x46, 0x57] };
#[no_mangle]
pub static Drag_DragComplete_Event_GUID: GUID = GUID { Data1: 0x38e96188, Data2: 0xef1f, Data3: 0x463e, Data4: [0x91, 0xca, 0x3a, 0x77, 0x92, 0xc2, 0x9c, 0xaf] };
#[no_mangle]
pub static Drag_DragStart_Event_GUID: GUID = GUID { Data1: 0x883a480b, Data2: 0x3aa9, Data3: 0x429d, Data4: [0x95, 0xe4, 0xd9, 0xc8, 0xd0, 0x11, 0xf0, 0xdd] };
#[no_mangle]
pub static Drag_DropEffect_Property_GUID: GUID = GUID { Data1: 0x646f2779, Data2: 0x48d3, Data3: 0x4b23, Data4: [0x89, 0x02, 0x4b, 0xf1, 0x00, 0x00, 0x5d, 0xf3] };
#[no_mangle]
pub static Drag_DropEffects_Property_GUID: GUID = GUID { Data1: 0xf5d61156, Data2: 0x7ce6, Data3: 0x49be, Data4: [0xa8, 0x36, 0x92, 0x69, 0xdc, 0xec, 0x92, 0x0f] };
#[no_mangle]
pub static Drag_GrabbedItems_Property_GUID: GUID = GUID { Data1: 0x77c1562c, Data2: 0x7b86, Data3: 0x4b21, Data4: [0x9e, 0xd7, 0x3c, 0xef, 0xda, 0x6f, 0x4c, 0x43] };
#[no_mangle]
pub static Drag_IsGrabbed_Property_GUID: GUID = GUID { Data1: 0x45f206f3, Data2: 0x75cc, Data3: 0x4cca, Data4: [0xa9, 0xb9, 0xfc, 0xdf, 0xb9, 0x82, 0xd8, 0xa2] };
#[no_mangle]
pub static Drag_Pattern_GUID: GUID = GUID { Data1: 0xc0bee21f, Data2: 0xccb3, Data3: 0x4fed, Data4: [0x99, 0x5b, 0x11, 0x4f, 0x6e, 0x3d, 0x27, 0x28] };
#[no_mangle]
pub static DropTarget_DragEnter_Event_GUID: GUID = GUID { Data1: 0xaad9319b, Data2: 0x032c, Data3: 0x4a88, Data4: [0x96, 0x1d, 0x1c, 0xf5, 0x79, 0x58, 0x1e, 0x34] };
#[no_mangle]
pub static DropTarget_DragLeave_Event_GUID: GUID = GUID { Data1: 0x0f82eb15, Data2: 0x24a2, Data3: 0x4988, Data4: [0x92, 0x17, 0xde, 0x16, 0x2a, 0xee, 0x27, 0x2b] };
#[no_mangle]
pub static DropTarget_DropTargetEffect_Property_GUID: GUID = GUID { Data1: 0x8bb75975, Data2: 0xa0ca, Data3: 0x4981, Data4: [0xb8, 0x18, 0x87, 0xfc, 0x66, 0xe9, 0x50, 0x9d] };
#[no_mangle]
pub static DropTarget_DropTargetEffects_Property_GUID: GUID = GUID { Data1: 0xbc1dd4ed, Data2: 0xcb89, Data3: 0x45f1, Data4: [0xa5, 0x92, 0xe0, 0x3b, 0x08, 0xae, 0x79, 0x0f] };
#[no_mangle]
pub static DropTarget_Dropped_Event_GUID: GUID = GUID { Data1: 0x622cead8, Data2: 0x1edb, Data3: 0x4a3d, Data4: [0xab, 0xbc, 0xbe, 0x22, 0x11, 0xff, 0x68, 0xb5] };
#[no_mangle]
pub static DropTarget_Pattern_GUID: GUID = GUID { Data1: 0x0bcbec56, Data2: 0xbd34, Data3: 0x4b7b, Data4: [0x9f, 0xd5, 0x26, 0x59, 0x90, 0x5e, 0xa3, 0xdc] };
#[no_mangle]
pub static Edit_Control_GUID: GUID = GUID { Data1: 0x6504a5c8, Data2: 0x2c86, Data3: 0x4f87, Data4: [0xae, 0x7b, 0x1a, 0xbd, 0xdc, 0x81, 0x0c, 0xf9] };
#[no_mangle]
pub static ExpandCollapse_ExpandCollapseState_Property_GUID: GUID = GUID { Data1: 0x275a4c48, Data2: 0x85a7, Data3: 0x4f69, Data4: [0xab, 0xa0, 0xaf, 0x15, 0x76, 0x10, 0x00, 0x2b] };
#[no_mangle]
pub static ExpandCollapse_Pattern_GUID: GUID = GUID { Data1: 0xae05efa2, Data2: 0xf9d1, Data3: 0x428a, Data4: [0x83, 0x4c, 0x53, 0xa5, 0xc5, 0x2f, 0x9b, 0x8b] };
#[no_mangle]
pub static FillColor_Property_GUID: GUID = GUID { Data1: 0x6e0ec4d0, Data2: 0xe2a8, Data3: 0x4a56, Data4: [0x9d, 0xe7, 0x95, 0x33, 0x89, 0x93, 0x3b, 0x39] };
#[no_mangle]
pub static FillType_Property_GUID: GUID = GUID { Data1: 0xc6fc74e4, Data2: 0x8cb9, Data3: 0x429c, Data4: [0xa9, 0xe1, 0x9b, 0xc4, 0xac, 0x37, 0x2b, 0x62] };
#[no_mangle]
pub static FlowsFrom_Property_GUID: GUID = GUID { Data1: 0x05c6844f, Data2: 0x19de, Data3: 0x48f8, Data4: [0x95, 0xfa, 0x88, 0x0d, 0x5b, 0x0f, 0xd6, 0x15] };
#[no_mangle]
pub static FlowsTo_Property_GUID: GUID = GUID { Data1: 0xe4f33d20, Data2: 0x559a, Data3: 0x47fb, Data4: [0xa8, 0x30, 0xf9, 0xcb, 0x4f, 0xf1, 0xa7, 0x0a] };
#[no_mangle]
pub static FrameworkId_Property_GUID: GUID = GUID { Data1: 0xdbfd9900, Data2: 0x7e1a, Data3: 0x4f58, Data4: [0xb6, 0x1b, 0x70, 0x63, 0x12, 0x0f, 0x77, 0x3b] };
#[no_mangle]
pub static FullDescription_Property_GUID: GUID = GUID { Data1: 0x0d4450ff, Data2: 0x6aef, Data3: 0x4f33, Data4: [0x95, 0xdd, 0x7b, 0xef, 0xa7, 0x2a, 0x43, 0x91] };
#[no_mangle]
pub static GridItem_ColumnSpan_Property_GUID: GUID = GUID { Data1: 0x583ea3f5, Data2: 0x86d0, Data3: 0x4b08, Data4: [0xa6, 0xec, 0x2c, 0x54, 0x63, 0xff, 0xc1, 0x09] };
#[no_mangle]
pub static GridItem_Column_Property_GUID: GUID = GUID { Data1: 0xc774c15c, Data2: 0x62c0, Data3: 0x4519, Data4: [0x8b, 0xdc, 0x47, 0xbe, 0x57, 0x3c, 0x8a, 0xd5] };
#[no_mangle]
pub static GridItem_Parent_Property_GUID: GUID = GUID { Data1: 0x9d912252, Data2: 0xb97f, Data3: 0x4ecc, Data4: [0x85, 0x10, 0xea, 0x0e, 0x33, 0x42, 0x7c, 0x72] };
#[no_mangle]
pub static GridItem_Pattern_GUID: GUID = GUID { Data1: 0xf2d5c877, Data2: 0xa462, Data3: 0x4957, Data4: [0xa2, 0xa5, 0x2c, 0x96, 0xb3, 0x03, 0xbc, 0x63] };
#[no_mangle]
pub static GridItem_RowSpan_Property_GUID: GUID = GUID { Data1: 0x4582291c, Data2: 0x466b, Data3: 0x4e93, Data4: [0x8e, 0x83, 0x3d, 0x17, 0x15, 0xec, 0x0c, 0x5e] };
#[no_mangle]
pub static GridItem_Row_Property_GUID: GUID = GUID { Data1: 0x6223972a, Data2: 0xc945, Data3: 0x4563, Data4: [0x93, 0x29, 0xfd, 0xc9, 0x74, 0xaf, 0x25, 0x53] };
#[no_mangle]
pub static Grid_ColumnCount_Property_GUID: GUID = GUID { Data1: 0xfe96f375, Data2: 0x44aa, Data3: 0x4536, Data4: [0xac, 0x7a, 0x2a, 0x75, 0xd7, 0x1a, 0x3e, 0xfc] };
#[no_mangle]
pub static Grid_Pattern_GUID: GUID = GUID { Data1: 0x260a2ccb, Data2: 0x93a8, Data3: 0x4e44, Data4: [0xa4, 0xc1, 0x3d, 0xf3, 0x97, 0xf2, 0xb0, 0x2b] };
#[no_mangle]
pub static Grid_RowCount_Property_GUID: GUID = GUID { Data1: 0x2a9505bf, Data2: 0xc2eb, Data3: 0x4fb6, Data4: [0xb3, 0x56, 0x82, 0x45, 0xae, 0x53, 0x70, 0x3e] };
#[no_mangle]
pub static Group_Control_GUID: GUID = GUID { Data1: 0xad50aa1c, Data2: 0xe8c8, Data3: 0x4774, Data4: [0xae, 0x1b, 0xdd, 0x86, 0xdf, 0x0b, 0x3b, 0xdc] };
#[no_mangle]
pub static HasKeyboardFocus_Property_GUID: GUID = GUID { Data1: 0xcf8afd39, Data2: 0x3f46, Data3: 0x4800, Data4: [0x96, 0x56, 0xb2, 0xbf, 0x12, 0x52, 0x99, 0x05] };
#[no_mangle]
pub static HeaderItem_Control_GUID: GUID = GUID { Data1: 0xe6bc12cb, Data2: 0x7c8e, Data3: 0x49cf, Data4: [0xb1, 0x68, 0x4a, 0x93, 0xa3, 0x2b, 0xeb, 0xb0] };
#[no_mangle]
pub static Header_Control_GUID: GUID = GUID { Data1: 0x5b90cbce, Data2: 0x78fb, Data3: 0x4614, Data4: [0x82, 0xb6, 0x55, 0x4d, 0x74, 0x71, 0x8e, 0x67] };
#[no_mangle]
pub static HeadingLevel_Property_GUID: GUID = GUID { Data1: 0x29084272, Data2: 0xaaaf, Data3: 0x4a30, Data4: [0x87, 0x96, 0x3c, 0x12, 0xf6, 0x2b, 0x6b, 0xbb] };
#[no_mangle]
pub static HelpText_Property_GUID: GUID = GUID { Data1: 0x08555685, Data2: 0x0977, Data3: 0x45c7, Data4: [0xa7, 0xa6, 0xab, 0xaf, 0x56, 0x84, 0x12, 0x1a] };
#[no_mangle]
pub static HostedFragmentRootsInvalidated_Event_GUID: GUID = GUID { Data1: 0xe6bdb03e, Data2: 0x0921, Data3: 0x4ec5, Data4: [0x8d, 0xcf, 0xea, 0xe8, 0x77, 0xb0, 0x42, 0x6b] };
#[no_mangle]
pub static Hyperlink_Control_GUID: GUID = GUID { Data1: 0x8a56022c, Data2: 0xb00d, Data3: 0x4d15, Data4: [0x8f, 0xf0, 0x5b, 0x6b, 0x26, 0x6e, 0x5e, 0x02] };
#[no_mangle]
pub static IID_IAnnotationProvider: GUID = GUID { Data1: 0xf95c7e80, Data2: 0xbd63, Data3: 0x4601, Data4: [0x97, 0x82, 0x44, 0x5e, 0xbf, 0xf0, 0x11, 0xfc] };
#[no_mangle]
pub static IID_ICustomNavigationProvider: GUID = GUID { Data1: 0x2062a28a, Data2: 0x8c07, Data3: 0x4b94, Data4: [0x8e, 0x12, 0x70, 0x37, 0xc6, 0x22, 0xae, 0xb8] };
#[no_mangle]
pub static IID_IDockProvider: GUID = GUID { Data1: 0x159bc72c, Data2: 0x4ad3, Data3: 0x485e, Data4: [0x96, 0x37, 0xd7, 0x05, 0x2e, 0xdf, 0x01, 0x46] };
#[no_mangle]
pub static IID_IDragProvider: GUID = GUID { Data1: 0x6aa7bbbb, Data2: 0x7ff9, Data3: 0x497d, Data4: [0x90, 0x4f, 0xd2, 0x0b, 0x89, 0x79, 0x29, 0xd8] };
#[no_mangle]
pub static IID_IDropTargetProvider: GUID = GUID { Data1: 0xbae82bfd, Data2: 0x358a, Data3: 0x481c, Data4: [0x85, 0xa0, 0xd8, 0xb4, 0xd9, 0x0a, 0x5d, 0x61] };
#[no_mangle]
pub static IID_IExpandCollapseProvider: GUID = GUID { Data1: 0xd847d3a5, Data2: 0xcab0, Data3: 0x4a98, Data4: [0x8c, 0x32, 0xec, 0xb4, 0x5c, 0x59, 0xad, 0x24] };
#[no_mangle]
pub static IID_IGridItemProvider: GUID = GUID { Data1: 0xd02541f1, Data2: 0xfb81, Data3: 0x4d64, Data4: [0xae, 0x32, 0xf5, 0x20, 0xf8, 0xa6, 0xdb, 0xd1] };
#[no_mangle]
pub static IID_IGridProvider: GUID = GUID { Data1: 0xb17d6187, Data2: 0x0907, Data3: 0x464b, Data4: [0xa1, 0x68, 0x0e, 0xf1, 0x7a, 0x15, 0x72, 0xb1] };
#[no_mangle]
pub static IID_IInvokeProvider: GUID = GUID { Data1: 0x54fcb24b, Data2: 0xe18e, Data3: 0x47a2, Data4: [0xb4, 0xd3, 0xec, 0xcb, 0xe7, 0x75, 0x99, 0xa2] };
#[no_mangle]
pub static IID_IItemContainerProvider: GUID = GUID { Data1: 0xe747770b, Data2: 0x39ce, Data3: 0x4382, Data4: [0xab, 0x30, 0xd8, 0xfb, 0x3f, 0x33, 0x6f, 0x24] };
#[no_mangle]
pub static IID_ILegacyIAccessibleProvider: GUID = GUID { Data1: 0xe44c3566, Data2: 0x915d, Data3: 0x4070, Data4: [0x99, 0xc6, 0x04, 0x7b, 0xff, 0x5a, 0x08, 0xf5] };
#[no_mangle]
pub static IID_IMultipleViewProvider: GUID = GUID { Data1: 0x6278cab1, Data2: 0xb556, Data3: 0x4a1a, Data4: [0xb4, 0xe0, 0x41, 0x8a, 0xcc, 0x52, 0x32, 0x01] };
#[no_mangle]
pub static IID_IObjectModelProvider: GUID = GUID { Data1: 0x3ad86ebd, Data2: 0xf5ef, Data3: 0x483d, Data4: [0xbb, 0x18, 0xb1, 0x04, 0x2a, 0x47, 0x5d, 0x64] };
#[no_mangle]
pub static IID_IProxyProviderWinEventHandler: GUID = GUID { Data1: 0x89592ad4, Data2: 0xf4e0, Data3: 0x43d5, Data4: [0xa3, 0xb6, 0xba, 0xd7, 0xe1, 0x11, 0xb4, 0x35] };
#[no_mangle]
pub static IID_IProxyProviderWinEventSink: GUID = GUID { Data1: 0x4fd82b78, Data2: 0xa43e, Data3: 0x46ac, Data4: [0x98, 0x03, 0x0a, 0x69, 0x69, 0xc7, 0xc1, 0x83] };
#[no_mangle]
pub static IID_IRangeValueProvider: GUID = GUID { Data1: 0x36dc7aef, Data2: 0x33e6, Data3: 0x4691, Data4: [0xaf, 0xe1, 0x2b, 0xe7, 0x27, 0x4b, 0x3d, 0x33] };
#[no_mangle]
pub static IID_IRawElementProviderAdviseEvents: GUID = GUID { Data1: 0xa407b27b, Data2: 0x0f6d, Data3: 0x4427, Data4: [0x92, 0x92, 0x47, 0x3c, 0x7b, 0xf9, 0x32, 0x58] };
#[no_mangle]
pub static IID_IRawElementProviderFragment: GUID = GUID { Data1: 0xf7063da8, Data2: 0x8359, Data3: 0x439c, Data4: [0x92, 0x97, 0xbb, 0xc5, 0x29, 0x9a, 0x7d, 0x87] };
#[no_mangle]
pub static IID_IRawElementProviderFragmentRoot: GUID = GUID { Data1: 0x620ce2a5, Data2: 0xab8f, Data3: 0x40a9, Data4: [0x86, 0xcb, 0xde, 0x3c, 0x75, 0x59, 0x9b, 0x58] };
#[no_mangle]
pub static IID_IScrollItemProvider: GUID = GUID { Data1: 0x2360c714, Data2: 0x4bf1, Data3: 0x4b26, Data4: [0xba, 0x65, 0x9b, 0x21, 0x31, 0x61, 0x27, 0xeb] };
#[no_mangle]
pub static IID_IScrollProvider: GUID = GUID { Data1: 0xb38b8077, Data2: 0x1fc3, Data3: 0x42a5, Data4: [0x8c, 0xae, 0xd4, 0x0c, 0x22, 0x15, 0x05, 0x5a] };
#[no_mangle]
pub static IID_ISelectionItemProvider: GUID = GUID { Data1: 0x2acad808, Data2: 0xb2d4, Data3: 0x452d, Data4: [0xa4, 0x07, 0x91, 0xff, 0x1a, 0xd1, 0x67, 0xb2] };
#[no_mangle]
pub static IID_ISelectionProvider: GUID = GUID { Data1: 0xfb8b03af, Data2: 0x3bdf, Data3: 0x48d4, Data4: [0xbd, 0x36, 0x1a, 0x65, 0x79, 0x3b, 0xe1, 0x68] };
#[no_mangle]
pub static IID_ISpreadsheetItemProvider: GUID = GUID { Data1: 0xeaed4660, Data2: 0x7b3d, Data3: 0x4879, Data4: [0xa2, 0xe6, 0x36, 0x5c, 0xe6, 0x03, 0xf3, 0xd0] };
#[no_mangle]
pub static IID_ISpreadsheetProvider: GUID = GUID { Data1: 0x6f6b5d35, Data2: 0x5525, Data3: 0x4f80, Data4: [0xb7, 0x58, 0x85, 0x47, 0x38, 0x32, 0xff, 0xc7] };
#[no_mangle]
pub static IID_IStylesProvider: GUID = GUID { Data1: 0x19b6b649, Data2: 0xf5d7, Data3: 0x4a6d, Data4: [0xbd, 0xcb, 0x12, 0x92, 0x52, 0xbe, 0x58, 0x8a] };
#[no_mangle]
pub static IID_ISynchronizedInputProvider: GUID = GUID { Data1: 0x29db1a06, Data2: 0x02ce, Data3: 0x4cf7, Data4: [0x9b, 0x42, 0x56, 0x5d, 0x4f, 0xab, 0x20, 0xee] };
#[no_mangle]
pub static IID_ITableItemProvider: GUID = GUID { Data1: 0xb9734fa6, Data2: 0x771f, Data3: 0x4d78, Data4: [0x9c, 0x90, 0x25, 0x17, 0x99, 0x93, 0x49, 0xcd] };
#[no_mangle]
pub static IID_ITableProvider: GUID = GUID { Data1: 0x9c860395, Data2: 0x97b3, Data3: 0x490a, Data4: [0xb5, 0x2a, 0x85, 0x8c, 0xc2, 0x2a, 0xf1, 0x66] };
#[no_mangle]
pub static IID_ITextChildProvider: GUID = GUID { Data1: 0x4c2de2b9, Data2: 0xc88f, Data3: 0x4f88, Data4: [0xa1, 0x11, 0xf1, 0xd3, 0x36, 0xb7, 0xd1, 0xa9] };
#[no_mangle]
pub static IID_ITextEditProvider: GUID = GUID { Data1: 0xea3605b4, Data2: 0x3a05, Data3: 0x400e, Data4: [0xb5, 0xf9, 0x4e, 0x91, 0xb4, 0x0f, 0x61, 0x76] };
#[no_mangle]
pub static IID_ITextProvider: GUID = GUID { Data1: 0x3589c92c, Data2: 0x63f3, Data3: 0x4367, Data4: [0x99, 0xbb, 0xad, 0xa6, 0x53, 0xb7, 0x7c, 0xf2] };
#[no_mangle]
pub static IID_ITextProvider2: GUID = GUID { Data1: 0x0dc5e6ed, Data2: 0x3e16, Data3: 0x4bf1, Data4: [0x8f, 0x9a, 0xa9, 0x79, 0x87, 0x8b, 0xc1, 0x95] };
#[no_mangle]
pub static IID_IToggleProvider: GUID = GUID { Data1: 0x56d00bd0, Data2: 0xc4f4, Data3: 0x433c, Data4: [0xa8, 0x36, 0x1a, 0x52, 0xa5, 0x7e, 0x08, 0x92] };
#[no_mangle]
pub static IID_ITransformProvider: GUID = GUID { Data1: 0x6829ddc4, Data2: 0x4f91, Data3: 0x4ffa, Data4: [0xb8, 0x6f, 0xbd, 0x3e, 0x29, 0x87, 0xcb, 0x4c] };
#[no_mangle]
pub static IID_ITransformProvider2: GUID = GUID { Data1: 0x4758742f, Data2: 0x7ac2, Data3: 0x460c, Data4: [0xbc, 0x48, 0x09, 0xfc, 0x09, 0x30, 0x8a, 0x93] };
#[no_mangle]
pub static IID_IUIAutomation: GUID = GUID { Data1: 0x30cbe57d, Data2: 0xd9d0, Data3: 0x452a, Data4: [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee] };
#[no_mangle]
pub static IID_IUIAutomation2: GUID = GUID { Data1: 0x34723aff, Data2: 0x0c9d, Data3: 0x49d0, Data4: [0x98, 0x96, 0x7a, 0xb5, 0x2d, 0xf8, 0xcd, 0x8a] };
#[no_mangle]
pub static IID_IUIAutomation3: GUID = GUID { Data1: 0x73d768da, Data2: 0x9b51, Data3: 0x4b89, Data4: [0x93, 0x6e, 0xc2, 0x09, 0x29, 0x09, 0x73, 0xe7] };
#[no_mangle]
pub static IID_IUIAutomation4: GUID = GUID { Data1: 0x1189c02a, Data2: 0x05f8, Data3: 0x4319, Data4: [0x8e, 0x21, 0xe8, 0x17, 0xe3, 0xdb, 0x28, 0x60] };
#[no_mangle]
pub static IID_IUIAutomation5: GUID = GUID { Data1: 0x25f700c8, Data2: 0xd816, Data3: 0x4057, Data4: [0xa9, 0xdc, 0x3c, 0xbd, 0xee, 0x77, 0xe2, 0x56] };
#[no_mangle]
pub static IID_IUIAutomation6: GUID = GUID { Data1: 0xaae072da, Data2: 0x29e3, Data3: 0x413d, Data4: [0x87, 0xa7, 0x19, 0x2d, 0xbf, 0x81, 0xed, 0x10] };
#[no_mangle]
pub static IID_IUIAutomationBoolCondition: GUID = GUID { Data1: 0x1b4e1f2e, Data2: 0x75eb, Data3: 0x4d0b, Data4: [0x89, 0x52, 0x5a, 0x69, 0x98, 0x8e, 0x23, 0x07] };
#[no_mangle]
pub static IID_IUIAutomationCacheRequest: GUID = GUID { Data1: 0xb32a92b5, Data2: 0xbc25, Data3: 0x4078, Data4: [0x9c, 0x08, 0xd7, 0xee, 0x95, 0xc4, 0x8e, 0x03] };
#[no_mangle]
pub static IID_IUIAutomationCondition: GUID = GUID { Data1: 0x352ffba8, Data2: 0x0973, Data3: 0x437c, Data4: [0xa6, 0x1f, 0xf6, 0x4c, 0xaf, 0xd8, 0x1d, 0xf9] };
#[no_mangle]
pub static IID_IUIAutomationElement: GUID = GUID { Data1: 0xd22108aa, Data2: 0x8ac5, Data3: 0x49a5, Data4: [0x83, 0x7b, 0x37, 0xbb, 0xb3, 0xd7, 0x59, 0x1e] };
#[no_mangle]
pub static IID_IUIAutomationElement2: GUID = GUID { Data1: 0x6749c683, Data2: 0xf70d, Data3: 0x4487, Data4: [0xa6, 0x98, 0x5f, 0x79, 0xd5, 0x52, 0x90, 0xd6] };
#[no_mangle]
pub static IID_IUIAutomationElement3: GUID = GUID { Data1: 0x8471df34, Data2: 0xaee0, Data3: 0x4a01, Data4: [0xa7, 0xde, 0x7d, 0xb9, 0xaf, 0x12, 0xc2, 0x96] };
#[no_mangle]
pub static IID_IUIAutomationElement4: GUID = GUID { Data1: 0x3b6e233c, Data2: 0x52fb, Data3: 0x4063, Data4: [0xa4, 0xc9, 0x77, 0xc0, 0x75, 0xc2, 0xa0, 0x6b] };
#[no_mangle]
pub static IID_IUIAutomationElement5: GUID = GUID { Data1: 0x98141c1d, Data2: 0x0d0e, Data3: 0x4175, Data4: [0xbb, 0xe2, 0x6b, 0xff, 0x45, 0x58, 0x42, 0xa7] };
#[no_mangle]
pub static IID_IUIAutomationElement6: GUID = GUID { Data1: 0x4780d450, Data2: 0x8bca, Data3: 0x4977, Data4: [0xaf, 0xa5, 0xa4, 0xa5, 0x17, 0xf5, 0x55, 0xe3] };
#[no_mangle]
pub static IID_IUIAutomationElement7: GUID = GUID { Data1: 0x204e8572, Data2: 0xcfc3, Data3: 0x4c11, Data4: [0xb0, 0xc8, 0x7d, 0xa7, 0x42, 0x07, 0x50, 0xb7] };
#[no_mangle]
pub static IID_IUIAutomationElement8: GUID = GUID { Data1: 0x8c60217d, Data2: 0x5411, Data3: 0x4cde, Data4: [0xbc, 0xc0, 0x1c, 0xed, 0xa2, 0x23, 0x83, 0x0c] };
#[no_mangle]
pub static IID_IUIAutomationElement9: GUID = GUID { Data1: 0x39325fac, Data2: 0x039d, Data3: 0x440e, Data4: [0xa3, 0xa3, 0x5e, 0xb8, 0x1a, 0x5c, 0xec, 0xc3] };
#[no_mangle]
pub static IID_IUIAutomationElementArray: GUID = GUID { Data1: 0x14314595, Data2: 0xb4bc, Data3: 0x4055, Data4: [0x95, 0xf2, 0x58, 0xf2, 0xe4, 0x2c, 0x98, 0x55] };
#[no_mangle]
pub static IID_IUIAutomationEventHandler: GUID = GUID { Data1: 0x146c3c17, Data2: 0xf12e, Data3: 0x4e22, Data4: [0x8c, 0x27, 0xf8, 0x94, 0xb9, 0xb7, 0x9c, 0x69] };
#[no_mangle]
pub static IID_IUIAutomationFocusChangedEventHandler: GUID = GUID { Data1: 0xc270f6b5, Data2: 0x5c69, Data3: 0x4290, Data4: [0x97, 0x45, 0x7a, 0x7f, 0x97, 0x16, 0x94, 0x68] };
#[no_mangle]
pub static IID_IUIAutomationNotCondition: GUID = GUID { Data1: 0xf528b657, Data2: 0x847b, Data3: 0x498c, Data4: [0x88, 0x96, 0xd5, 0x2b, 0x56, 0x54, 0x07, 0xa1] };
#[no_mangle]
pub static IID_IUIAutomationOrCondition: GUID = GUID { Data1: 0x8753f032, Data2: 0x3db1, Data3: 0x47b5, Data4: [0xa1, 0xfc, 0x6e, 0x34, 0xa2, 0x66, 0xc7, 0x12] };
#[no_mangle]
pub static IID_IUIAutomationPropertyCondition: GUID = GUID { Data1: 0x99ebf2cb, Data2: 0x5578, Data3: 0x4267, Data4: [0x9a, 0xd4, 0xaf, 0xd6, 0xea, 0x77, 0xe9, 0x4b] };
#[no_mangle]
pub static IID_IUIAutomationTreeWalker: GUID = GUID { Data1: 0x4042c624, Data2: 0x389c, Data3: 0x4afc, Data4: [0xa6, 0x30, 0x9d, 0xf8, 0x54, 0xa5, 0x41, 0xfc] };
#[no_mangle]
pub static IID_IValueProvider: GUID = GUID { Data1: 0xc7935180, Data2: 0x6fb3, Data3: 0x4201, Data4: [0xb1, 0x74, 0x7d, 0xf7, 0x3a, 0xdb, 0xf6, 0x4a] };
#[no_mangle]
pub static IID_IVirtualizedItemProvider: GUID = GUID { Data1: 0xcb98b665, Data2: 0x2d35, Data3: 0x4fac, Data4: [0xad, 0x35, 0xf3, 0xc6, 0x0d, 0x0c, 0x0b, 0x8b] };
#[no_mangle]
pub static IID_IWindowProvider: GUID = GUID { Data1: 0x987df77b, Data2: 0xdb06, Data3: 0x4d77, Data4: [0x8f, 0x8a, 0x86, 0xa9, 0xc3, 0xbb, 0x90, 0xb9] };
#[no_mangle]
pub static IID_IWineUiaEvent: GUID = GUID { Data1: 0x5e60162c, Data2: 0xab0e, Data3: 0x4e22, Data4: [0xa6, 0x1d, 0x3a, 0x3a, 0xcd, 0x44, 0x2a, 0xba] };
#[no_mangle]
pub static IID_IWineUiaEventAdviser: GUID = GUID { Data1: 0x9a754e12, Data2: 0xe570, Data3: 0x49ab, Data4: [0xb2, 0x23, 0x6f, 0x68, 0x71, 0x00, 0x7d, 0x28] };
#[no_mangle]
pub static IID_IWineUiaNode: GUID = GUID { Data1: 0xbccb6799, Data2: 0xd831, Data3: 0x4057, Data4: [0xbd, 0x50, 0x64, 0x25, 0x82, 0x3f, 0xf1, 0xa3] };
#[no_mangle]
pub static IID_IWineUiaProvider: GUID = GUID { Data1: 0x57865755, Data2: 0x6c05, Data3: 0x4522, Data4: [0x98, 0xdf, 0x4c, 0xa6, 0x58, 0xb7, 0x68, 0xef] };
#[no_mangle]
pub static IIS_IsOleaccProxy: GUID = GUID { Data1: 0x902697fa, Data2: 0x80e4, Data3: 0x4560, Data4: [0x80, 0x2a, 0xa1, 0x3f, 0x22, 0xa6, 0x47, 0x09] };
#[no_mangle]
pub static Image_Control_GUID: GUID = GUID { Data1: 0x2d3736e4, Data2: 0x6b16, Data3: 0x4c57, Data4: [0xa9, 0x62, 0xf9, 0x32, 0x60, 0xa7, 0x52, 0x43] };
#[no_mangle]
pub static InputDiscarded_Event_GUID: GUID = GUID { Data1: 0x7f36c367, Data2: 0x7b18, Data3: 0x417c, Data4: [0x97, 0xe3, 0x9d, 0x58, 0xdd, 0xc9, 0x44, 0xab] };
#[no_mangle]
pub static InputReachedOtherElement_Event_GUID: GUID = GUID { Data1: 0xed201d8a, Data2: 0x4e6c, Data3: 0x415e, Data4: [0xa8, 0x74, 0x24, 0x60, 0xc9, 0xb6, 0x6b, 0xa8] };
#[no_mangle]
pub static InputReachedTarget_Event_GUID: GUID = GUID { Data1: 0x93ed549a, Data2: 0x0549, Data3: 0x40f0, Data4: [0xbe, 0xdb, 0x28, 0xe4, 0x4f, 0x7d, 0xe2, 0xa3] };
#[no_mangle]
pub static Invoke_Invoked_Event_GUID: GUID = GUID { Data1: 0xdfd699f0, Data2: 0xc915, Data3: 0x49dd, Data4: [0xb4, 0x22, 0xdd, 0xe7, 0x85, 0xc3, 0xd2, 0x4b] };
#[no_mangle]
pub static Invoke_Pattern_GUID: GUID = GUID { Data1: 0xd976c2fc, Data2: 0x66ea, Data3: 0x4a6e, Data4: [0xb2, 0x8f, 0xc2, 0x4c, 0x75, 0x46, 0xad, 0x37] };
#[no_mangle]
pub static IsAnnotationPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x0b5b3238, Data2: 0x6d5c, Data3: 0x41b6, Data4: [0xbc, 0xc4, 0x5e, 0x80, 0x7f, 0x65, 0x51, 0xc4] };
#[no_mangle]
pub static IsContentElement_Property_GUID: GUID = GUID { Data1: 0x4bda64a8, Data2: 0xf5d8, Data3: 0x480b, Data4: [0x81, 0x55, 0xef, 0x2e, 0x89, 0xad, 0xb6, 0x72] };
#[no_mangle]
pub static IsControlElement_Property_GUID: GUID = GUID { Data1: 0x95f35085, Data2: 0xabcc, Data3: 0x4afd, Data4: [0xa5, 0xf4, 0xdb, 0xb4, 0x6c, 0x23, 0x0f, 0xdb] };
#[no_mangle]
pub static IsCustomNavigationPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x8f8e80d4, Data2: 0x2351, Data3: 0x48e0, Data4: [0x87, 0x4a, 0x54, 0xaa, 0x73, 0x13, 0x88, 0x9a] };
#[no_mangle]
pub static IsDataValidForForm_Property_GUID: GUID = GUID { Data1: 0x445ac684, Data2: 0xc3fc, Data3: 0x4dd9, Data4: [0xac, 0xf8, 0x84, 0x5a, 0x57, 0x92, 0x96, 0xba] };
#[no_mangle]
pub static IsDialog_Property_GUID: GUID = GUID { Data1: 0x9d0dfb9b, Data2: 0x8436, Data3: 0x4501, Data4: [0xbb, 0xbb, 0xe5, 0x34, 0xa4, 0xfb, 0x3b, 0x3f] };
#[no_mangle]
pub static IsDockPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x2600a4c4, Data2: 0x2ff8, Data3: 0x4c96, Data4: [0xae, 0x31, 0x8f, 0xe6, 0x19, 0xa1, 0x3c, 0x6c] };
#[no_mangle]
pub static IsDragPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xe997a7b7, Data2: 0x1d39, Data3: 0x4ca7, Data4: [0xbe, 0x0f, 0x27, 0x7f, 0xcf, 0x56, 0x05, 0xcc] };
#[no_mangle]
pub static IsDropTargetPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x0686b62e, Data2: 0x8e19, Data3: 0x4aaf, Data4: [0x87, 0x3d, 0x38, 0x4f, 0x6d, 0x3b, 0x92, 0xbe] };
#[no_mangle]
pub static IsEnabled_Property_GUID: GUID = GUID { Data1: 0x2109427f, Data2: 0xda60, Data3: 0x4fed, Data4: [0xbf, 0x1b, 0x26, 0x4b, 0xdc, 0xe6, 0xeb, 0x3a] };
#[no_mangle]
pub static IsExpandCollapsePatternAvailable_Property_GUID: GUID = GUID { Data1: 0x929d3806, Data2: 0x5287, Data3: 0x4725, Data4: [0xaa, 0x16, 0x22, 0x2a, 0xfc, 0x63, 0xd5, 0x95] };
#[no_mangle]
pub static IsGridItemPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x5a43e524, Data2: 0xf9a2, Data3: 0x4b12, Data4: [0x84, 0xc8, 0xb4, 0x8a, 0x3e, 0xfe, 0xdd, 0x34] };
#[no_mangle]
pub static IsGridPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x5622c26c, Data2: 0xf0ef, Data3: 0x4f3b, Data4: [0x97, 0xcb, 0x71, 0x4c, 0x08, 0x68, 0x58, 0x8b] };
#[no_mangle]
pub static IsInvokePatternAvailable_Property_GUID: GUID = GUID { Data1: 0x4e725738, Data2: 0x8364, Data3: 0x4679, Data4: [0xaa, 0x6c, 0xf3, 0xf4, 0x19, 0x31, 0xf7, 0x50] };
#[no_mangle]
pub static IsItemContainerPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x624b5ca7, Data2: 0xfe40, Data3: 0x4957, Data4: [0xa0, 0x19, 0x20, 0xc4, 0xcf, 0x11, 0x92, 0x0f] };
#[no_mangle]
pub static IsKeyboardFocusable_Property_GUID: GUID = GUID { Data1: 0xf7b8552a, Data2: 0x0859, Data3: 0x4b37, Data4: [0xb9, 0xcb, 0x51, 0xe7, 0x20, 0x92, 0xf2, 0x9f] };
#[no_mangle]
pub static IsLegacyIAccessiblePatternAvailable_Property_GUID: GUID = GUID { Data1: 0xd8ebd0c7, Data2: 0x929a, Data3: 0x4ee7, Data4: [0x8d, 0x3a, 0xd3, 0xd9, 0x44, 0x13, 0x02, 0x7b] };
#[no_mangle]
pub static IsMultipleViewPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xff0a31eb, Data2: 0x8e25, Data3: 0x469d, Data4: [0x8d, 0x6e, 0xe7, 0x71, 0xa2, 0x7c, 0x1b, 0x90] };
#[no_mangle]
pub static IsObjectModelPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x6b21d89b, Data2: 0x2841, Data3: 0x412f, Data4: [0x8e, 0xf2, 0x15, 0xca, 0x95, 0x23, 0x18, 0xba] };
#[no_mangle]
pub static IsOffscreen_Property_GUID: GUID = GUID { Data1: 0x03c3d160, Data2: 0xdb79, Data3: 0x42db, Data4: [0xa2, 0xef, 0x1c, 0x23, 0x1e, 0xed, 0xe5, 0x07] };
#[no_mangle]
pub static IsPassword_Property_GUID: GUID = GUID { Data1: 0xe8482eb1, Data2: 0x687c, Data3: 0x497b, Data4: [0xbe, 0xbc, 0x03, 0xbe, 0x53, 0xec, 0x14, 0x54] };
#[no_mangle]
pub static IsPeripheral_Property_GUID: GUID = GUID { Data1: 0xda758276, Data2: 0x7ed5, Data3: 0x49d4, Data4: [0x8e, 0x68, 0xec, 0xc9, 0xa2, 0xd3, 0x00, 0xdd] };
#[no_mangle]
pub static IsRangeValuePatternAvailable_Property_GUID: GUID = GUID { Data1: 0xfda4244a, Data2: 0xeb4d, Data3: 0x43ff, Data4: [0xb5, 0xad, 0xed, 0x36, 0xd3, 0x73, 0xec, 0x4c] };
#[no_mangle]
pub static IsRequiredForForm_Property_GUID: GUID = GUID { Data1: 0x4f5f43cf, Data2: 0x59fb, Data3: 0x4bde, Data4: [0xa2, 0x70, 0x60, 0x2e, 0x5e, 0x11, 0x41, 0xe9] };
#[no_mangle]
pub static IsScrollItemPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x1cad1a05, Data2: 0x0927, Data3: 0x4b76, Data4: [0x97, 0xe1, 0x0f, 0xcd, 0xb2, 0x09, 0xb9, 0x8a] };
#[no_mangle]
pub static IsScrollPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x3ebb7b4a, Data2: 0x828a, Data3: 0x4b57, Data4: [0x9d, 0x22, 0x2f, 0xea, 0x16, 0x32, 0xed, 0x0d] };
#[no_mangle]
pub static IsSelectionItemPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x8becd62d, Data2: 0x0bc3, Data3: 0x4109, Data4: [0xbe, 0xe2, 0x8e, 0x67, 0x15, 0x29, 0x0e, 0x68] };
#[no_mangle]
pub static IsSelectionPattern2Available_Property_GUID: GUID = GUID { Data1: 0x490806fb, Data2: 0x6e89, Data3: 0x4a47, Data4: [0x83, 0x19, 0xd2, 0x66, 0xe5, 0x11, 0xf0, 0x21] };
#[no_mangle]
pub static IsSelectionPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xf588acbe, Data2: 0xc769, Data3: 0x4838, Data4: [0x9a, 0x60, 0x26, 0x86, 0xdc, 0x11, 0x88, 0xc4] };
#[no_mangle]
pub static IsSpreadsheetItemPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x9fe79b2a, Data2: 0x2f94, Data3: 0x43fd, Data4: [0x99, 0x6b, 0x54, 0x9e, 0x31, 0x6f, 0x4a, 0xcd] };
#[no_mangle]
pub static IsSpreadsheetPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x6ff43732, Data2: 0xe4b4, Data3: 0x4555, Data4: [0x97, 0xbc, 0xec, 0xdb, 0xbc, 0x4d, 0x18, 0x88] };
#[no_mangle]
pub static IsStylesPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x27f353d3, Data2: 0x459c, Data3: 0x4b59, Data4: [0xa4, 0x90, 0x50, 0x61, 0x1d, 0xac, 0xaf, 0xb5] };
#[no_mangle]
pub static IsSynchronizedInputPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x75d69cc5, Data2: 0xd2bf, Data3: 0x4943, Data4: [0x87, 0x6e, 0xb4, 0x5b, 0x62, 0xa6, 0xcc, 0x66] };
#[no_mangle]
pub static IsTableItemPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xeb36b40d, Data2: 0x8ea4, Data3: 0x489b, Data4: [0xa0, 0x13, 0xe6, 0x0d, 0x59, 0x51, 0xfe, 0x34] };
#[no_mangle]
pub static IsTablePatternAvailable_Property_GUID: GUID = GUID { Data1: 0xcb83575f, Data2: 0x45c2, Data3: 0x4048, Data4: [0x9c, 0x76, 0x15, 0x97, 0x15, 0xa1, 0x39, 0xdf] };
#[no_mangle]
pub static IsTextChildPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x559e65df, Data2: 0x30ff, Data3: 0x43b5, Data4: [0xb5, 0xed, 0x5b, 0x28, 0x3b, 0x80, 0xc7, 0xe9] };
#[no_mangle]
pub static IsTextEditPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x7843425c, Data2: 0x8b32, Data3: 0x484c, Data4: [0x9a, 0xb5, 0xe3, 0x20, 0x05, 0x71, 0xff, 0xda] };
#[no_mangle]
pub static IsTextPattern2Available_Property_GUID: GUID = GUID { Data1: 0x41cf921d, Data2: 0xe3f1, Data3: 0x4b22, Data4: [0x9c, 0x81, 0xe1, 0xc3, 0xed, 0x33, 0x1c, 0x22] };
#[no_mangle]
pub static IsTextPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xfbe2d69d, Data2: 0xaff6, Data3: 0x4a45, Data4: [0x82, 0xe2, 0xfc, 0x92, 0xa8, 0x2f, 0x59, 0x17] };
#[no_mangle]
pub static IsTogglePatternAvailable_Property_GUID: GUID = GUID { Data1: 0x78686d53, Data2: 0xfcd0, Data3: 0x4b83, Data4: [0x9b, 0x78, 0x58, 0x32, 0xce, 0x63, 0xbb, 0x5b] };
#[no_mangle]
pub static IsTransformPattern2Available_Property_GUID: GUID = GUID { Data1: 0x25980b4b, Data2: 0xbe04, Data3: 0x4710, Data4: [0xab, 0x4a, 0xfd, 0xa3, 0x1d, 0xbd, 0x28, 0x95] };
#[no_mangle]
pub static IsTransformPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xa7f78804, Data2: 0xd68b, Data3: 0x4077, Data4: [0xa5, 0xc6, 0x7a, 0x5e, 0xa1, 0xac, 0x31, 0xc5] };
#[no_mangle]
pub static IsValuePatternAvailable_Property_GUID: GUID = GUID { Data1: 0x0b5020a7, Data2: 0x2119, Data3: 0x473b, Data4: [0xbe, 0x37, 0x5c, 0xeb, 0x98, 0xbb, 0xfb, 0x22] };
#[no_mangle]
pub static IsVirtualizedItemPatternAvailable_Property_GUID: GUID = GUID { Data1: 0x302cb151, Data2: 0x2ac8, Data3: 0x45d6, Data4: [0x97, 0x7b, 0xd2, 0xb3, 0xa5, 0xa5, 0x3f, 0x20] };
#[no_mangle]
pub static IsWindowPatternAvailable_Property_GUID: GUID = GUID { Data1: 0xe7a57bb1, Data2: 0x5888, Data3: 0x4155, Data4: [0x98, 0xdc, 0xb4, 0x22, 0xfd, 0x57, 0xf2, 0xbc] };
#[no_mangle]
pub static ItemContainer_Pattern_GUID: GUID = GUID { Data1: 0x3d13da0f, Data2: 0x8b9a, Data3: 0x4a99, Data4: [0x85, 0xfa, 0xc5, 0xc9, 0xa6, 0x9f, 0x1e, 0xd4] };
#[no_mangle]
pub static ItemStatus_Property_GUID: GUID = GUID { Data1: 0x51de0321, Data2: 0x3973, Data3: 0x43e7, Data4: [0x89, 0x13, 0x0b, 0x08, 0xe8, 0x13, 0xc3, 0x7f] };
#[no_mangle]
pub static ItemType_Property_GUID: GUID = GUID { Data1: 0xcdda434d, Data2: 0x6222, Data3: 0x413b, Data4: [0xa6, 0x8a, 0x32, 0x5d, 0xd1, 0xd4, 0x0f, 0x39] };
#[no_mangle]
pub static LabeledBy_Property_GUID: GUID = GUID { Data1: 0xe5b8924b, Data2: 0xfc8a, Data3: 0x4a35, Data4: [0x80, 0x31, 0xcf, 0x78, 0xac, 0x43, 0xe5, 0x5e] };
#[no_mangle]
pub static LandmarkType_Property_GUID: GUID = GUID { Data1: 0x454045f2, Data2: 0x6f61, Data3: 0x49f7, Data4: [0xa4, 0xf8, 0xb5, 0xf0, 0xcf, 0x82, 0xda, 0x1e] };
#[no_mangle]
pub static LayoutInvalidated_Event_GUID: GUID = GUID { Data1: 0xed7d6544, Data2: 0xa6bd, Data3: 0x4595, Data4: [0x9b, 0xae, 0x3d, 0x28, 0x94, 0x6c, 0xc7, 0x15] };
#[no_mangle]
pub static LegacyIAccessible_ChildId_Property_GUID: GUID = GUID { Data1: 0x9a191b5d, Data2: 0x9ef2, Data3: 0x4787, Data4: [0xa4, 0x59, 0xdc, 0xde, 0x88, 0x5d, 0xd4, 0xe8] };
#[no_mangle]
pub static LegacyIAccessible_DefaultAction_Property_GUID: GUID = GUID { Data1: 0x3b331729, Data2: 0xeaad, Data3: 0x4502, Data4: [0xb8, 0x5f, 0x92, 0x61, 0x56, 0x22, 0x91, 0x3c] };
#[no_mangle]
pub static LegacyIAccessible_Description_Property_GUID: GUID = GUID { Data1: 0x46448418, Data2: 0x7d70, Data3: 0x4ea9, Data4: [0x9d, 0x27, 0xb7, 0xe7, 0x75, 0xcf, 0x2a, 0xd7] };
#[no_mangle]
pub static LegacyIAccessible_Help_Property_GUID: GUID = GUID { Data1: 0x94402352, Data2: 0x161c, Data3: 0x4b77, Data4: [0xa9, 0x8d, 0xa8, 0x72, 0xcc, 0x33, 0x94, 0x7a] };
#[no_mangle]
pub static LegacyIAccessible_KeyboardShortcut_Property_GUID: GUID = GUID { Data1: 0x8f6909ac, Data2: 0x00b8, Data3: 0x4259, Data4: [0xa4, 0x1c, 0x96, 0x62, 0x66, 0xd4, 0x3a, 0x8a] };
#[no_mangle]
pub static LegacyIAccessible_Name_Property_GUID: GUID = GUID { Data1: 0xcaeb063d, Data2: 0x40ae, Data3: 0x4869, Data4: [0xaa, 0x5a, 0x1b, 0x8e, 0x5d, 0x66, 0x67, 0x39] };
#[no_mangle]
pub static LegacyIAccessible_Pattern_GUID: GUID = GUID { Data1: 0x54cc0a9f, Data2: 0x3395, Data3: 0x48af, Data4: [0xba, 0x8d, 0x73, 0xf8, 0x56, 0x90, 0xf3, 0xe0] };
#[no_mangle]
pub static LegacyIAccessible_Role_Property_GUID: GUID = GUID { Data1: 0x6856e59f, Data2: 0xcbaf, Data3: 0x4e31, Data4: [0x93, 0xe8, 0xbc, 0xbf, 0x6f, 0x7e, 0x49, 0x1c] };
#[no_mangle]
pub static LegacyIAccessible_Selection_Property_GUID: GUID = GUID { Data1: 0x8aa8b1e0, Data2: 0x0891, Data3: 0x40cc, Data4: [0x8b, 0x06, 0x90, 0xd7, 0xd4, 0x16, 0x62, 0x19] };
#[no_mangle]
pub static LegacyIAccessible_State_Property_GUID: GUID = GUID { Data1: 0xdf985854, Data2: 0x2281, Data3: 0x4340, Data4: [0xab, 0x9c, 0xc6, 0x0e, 0x2c, 0x58, 0x03, 0xf6] };
#[no_mangle]
pub static LegacyIAccessible_Value_Property_GUID: GUID = GUID { Data1: 0xb5c5b0b6, Data2: 0x8217, Data3: 0x4a77, Data4: [0x97, 0xa5, 0x19, 0x0a, 0x85, 0xed, 0x01, 0x56] };
#[no_mangle]
pub static Level_Property_GUID: GUID = GUID { Data1: 0x242ac529, Data2: 0xcd36, Data3: 0x400f, Data4: [0xaa, 0xd9, 0x78, 0x76, 0xef, 0x3a, 0xf6, 0x27] };
#[no_mangle]
pub static ListItem_Control_GUID: GUID = GUID { Data1: 0x7b3717f2, Data2: 0x44d1, Data3: 0x4a58, Data4: [0x98, 0xa8, 0xf1, 0x2a, 0x9b, 0x8f, 0x78, 0xe2] };
#[no_mangle]
pub static List_Control_GUID: GUID = GUID { Data1: 0x9b149ee1, Data2: 0x7cca, Data3: 0x4cfc, Data4: [0x9a, 0xf1, 0xca, 0xc7, 0xbd, 0xdd, 0x30, 0x31] };
#[no_mangle]
pub static LiveRegionChanged_Event_GUID: GUID = GUID { Data1: 0x102d5e90, Data2: 0xe6a9, Data3: 0x41b6, Data4: [0xb1, 0xc5, 0xa9, 0xb1, 0x92, 0x9d, 0x95, 0x10] };
#[no_mangle]
pub static LiveSetting_Property_GUID: GUID = GUID { Data1: 0xc12bcd8e, Data2: 0x2a8e, Data3: 0x4950, Data4: [0x8a, 0xe7, 0x36, 0x25, 0x11, 0x1d, 0x58, 0xeb] };
#[no_mangle]
pub static LocalizedControlType_Property_GUID: GUID = GUID { Data1: 0x8763404f, Data2: 0xa1bd, Data3: 0x452a, Data4: [0x89, 0xc4, 0x3f, 0x01, 0xd3, 0x83, 0x38, 0x06] };
#[no_mangle]
pub static LocalizedLandmarkType_Property_GUID: GUID = GUID { Data1: 0x7ac81980, Data2: 0xeafb, Data3: 0x4fb2, Data4: [0xbf, 0x91, 0xf4, 0x85, 0xbe, 0xf5, 0xe8, 0xe1] };
#[no_mangle]
pub static MenuBar_Control_GUID: GUID = GUID { Data1: 0xcc384250, Data2: 0x0e7b, Data3: 0x4ae8, Data4: [0x95, 0xae, 0xa0, 0x8f, 0x26, 0x1b, 0x52, 0xee] };
#[no_mangle]
pub static MenuClosed_Event_GUID: GUID = GUID { Data1: 0x3cf1266e, Data2: 0x1582, Data3: 0x4041, Data4: [0xac, 0xd7, 0x88, 0xa3, 0x5a, 0x96, 0x52, 0x97] };
#[no_mangle]
pub static MenuItem_Control_GUID: GUID = GUID { Data1: 0xf45225d3, Data2: 0xd0a0, Data3: 0x49d8, Data4: [0x98, 0x34, 0x9a, 0x00, 0x0d, 0x2a, 0xed, 0xdc] };
#[no_mangle]
pub static MenuModeEnd_Event_GUID: GUID = GUID { Data1: 0x9ecd4c9f, Data2: 0x80dd, Data3: 0x47b8, Data4: [0x82, 0x67, 0x5a, 0xec, 0x06, 0xbb, 0x2c, 0xff] };
#[no_mangle]
pub static MenuModeStart_Event_GUID: GUID = GUID { Data1: 0x18d7c631, Data2: 0x166a, Data3: 0x4ac9, Data4: [0xae, 0x3b, 0xef, 0x4b, 0x54, 0x20, 0xe6, 0x81] };
#[no_mangle]
pub static MenuOpened_Event_GUID: GUID = GUID { Data1: 0xebe2e945, Data2: 0x66ca, Data3: 0x4ed1, Data4: [0x9f, 0xf8, 0x2a, 0xd7, 0xdf, 0x0a, 0x1b, 0x08] };
#[no_mangle]
pub static Menu_Control_GUID: GUID = GUID { Data1: 0x2e9b1440, Data2: 0x0ea8, Data3: 0x41fd, Data4: [0xb3, 0x74, 0xc1, 0xea, 0x6f, 0x50, 0x3c, 0xd1] };
#[no_mangle]
pub static MultipleView_CurrentView_Property_GUID: GUID = GUID { Data1: 0x7a81a67a, Data2: 0xb94f, Data3: 0x4875, Data4: [0x91, 0x8b, 0x65, 0xc8, 0xd2, 0xf9, 0x98, 0xe5] };
#[no_mangle]
pub static MultipleView_Pattern_GUID: GUID = GUID { Data1: 0x547a6ae4, Data2: 0x113f, Data3: 0x47c4, Data4: [0x85, 0x0f, 0xdb, 0x4d, 0xfa, 0x46, 0x6b, 0x1d] };
#[no_mangle]
pub static MultipleView_SupportedViews_Property_GUID: GUID = GUID { Data1: 0x8d5db9fd, Data2: 0xce3c, Data3: 0x4ae7, Data4: [0xb7, 0x88, 0x40, 0x0a, 0x3c, 0x64, 0x55, 0x47] };
#[no_mangle]
pub static Name_Property_GUID: GUID = GUID { Data1: 0xc3a6921b, Data2: 0x4a99, Data3: 0x44f1, Data4: [0xbc, 0xa6, 0x61, 0x18, 0x70, 0x52, 0xc4, 0x31] };
#[no_mangle]
pub static NewNativeWindowHandle_Property_GUID: GUID = GUID { Data1: 0x5196b33b, Data2: 0x380a, Data3: 0x4982, Data4: [0x95, 0xe1, 0x91, 0xf3, 0xef, 0x60, 0xe0, 0x24] };
#[no_mangle]
pub static Notification_Event_GUID: GUID = GUID { Data1: 0x72c5a2f7, Data2: 0x9788, Data3: 0x480f, Data4: [0xb8, 0xeb, 0x4d, 0xee, 0x00, 0xf6, 0x18, 0x6f] };
#[no_mangle]
pub static ObjectModel_Pattern_GUID: GUID = GUID { Data1: 0x3e04acfe, Data2: 0x08fc, Data3: 0x47ec, Data4: [0x96, 0xbc, 0x35, 0x3f, 0xa3, 0xb3, 0x4a, 0xa7] };
#[no_mangle]
pub static OptimizeForVisualContent_Property_GUID: GUID = GUID { Data1: 0x6a852250, Data2: 0xc75a, Data3: 0x4e5d, Data4: [0xb8, 0x58, 0xe3, 0x81, 0xb0, 0xf7, 0x88, 0x61] };
#[no_mangle]
pub static Orientation_Property_GUID: GUID = GUID { Data1: 0xa01eee62, Data2: 0x3884, Data3: 0x4415, Data4: [0x88, 0x7e, 0x67, 0x8e, 0xc2, 0x1e, 0x39, 0xba] };
#[no_mangle]
pub static OutlineColor_Property_GUID: GUID = GUID { Data1: 0xc395d6c0, Data2: 0x4b55, Data3: 0x4762, Data4: [0xa0, 0x73, 0xfd, 0x30, 0x3a, 0x63, 0x4f, 0x52] };
#[no_mangle]
pub static OutlineThickness_Property_GUID: GUID = GUID { Data1: 0x13e67cc7, Data2: 0xdac2, Data3: 0x4888, Data4: [0xbd, 0xd3, 0x37, 0x5c, 0x62, 0xfa, 0x96, 0x18] };
#[no_mangle]
pub static Pane_Control_GUID: GUID = GUID { Data1: 0x5c2b3f5b, Data2: 0x9182, Data3: 0x42a3, Data4: [0x8d, 0xec, 0x8c, 0x04, 0xc1, 0xee, 0x63, 0x4d] };
#[no_mangle]
pub static PositionInSet_Property_GUID: GUID = GUID { Data1: 0x33d1dc54, Data2: 0x641e, Data3: 0x4d76, Data4: [0xa6, 0xb1, 0x13, 0xf3, 0x41, 0xc1, 0xf8, 0x96] };
#[no_mangle]
pub static ProcessId_Property_GUID: GUID = GUID { Data1: 0x40499998, Data2: 0x9c31, Data3: 0x4245, Data4: [0xa4, 0x03, 0x87, 0x32, 0x0e, 0x59, 0xea, 0xf6] };
#[no_mangle]
pub static ProgressBar_Control_GUID: GUID = GUID { Data1: 0x228c9f86, Data2: 0xc36c, Data3: 0x47bb, Data4: [0x9f, 0xb6, 0xa5, 0x83, 0x4b, 0xfc, 0x53, 0xa4] };
#[no_mangle]
pub static ProviderDescription_Property_GUID: GUID = GUID { Data1: 0xdca5708a, Data2: 0xc16b, Data3: 0x4cd9, Data4: [0xb8, 0x89, 0xbe, 0xb1, 0x6a, 0x80, 0x49, 0x04] };
#[no_mangle]
pub static RadioButton_Control_GUID: GUID = GUID { Data1: 0x3bdb49db, Data2: 0xfe2c, Data3: 0x4483, Data4: [0xb3, 0xe1, 0xe5, 0x7f, 0x21, 0x94, 0x40, 0xc6] };
#[no_mangle]
pub static RangeValue_IsReadOnly_Property_GUID: GUID = GUID { Data1: 0x25fa1055, Data2: 0xdebf, Data3: 0x4373, Data4: [0xa7, 0x9e, 0x1f, 0x1a, 0x19, 0x08, 0xd3, 0xc4] };
#[no_mangle]
pub static RangeValue_LargeChange_Property_GUID: GUID = GUID { Data1: 0xa1f96325, Data2: 0x3a3d, Data3: 0x4b44, Data4: [0x8e, 0x1f, 0x4a, 0x46, 0xd9, 0x84, 0x40, 0x19] };
#[no_mangle]
pub static RangeValue_Maximum_Property_GUID: GUID = GUID { Data1: 0x19319914, Data2: 0xf979, Data3: 0x4b35, Data4: [0xa1, 0xa6, 0xd3, 0x7e, 0x05, 0x43, 0x34, 0x73] };
#[no_mangle]
pub static RangeValue_Minimum_Property_GUID: GUID = GUID { Data1: 0x78cbd3b2, Data2: 0x684d, Data3: 0x4860, Data4: [0xaf, 0x93, 0xd1, 0xf9, 0x5c, 0xb0, 0x22, 0xfd] };
#[no_mangle]
pub static RangeValue_Pattern_GUID: GUID = GUID { Data1: 0x18b00d87, Data2: 0xb1c9, Data3: 0x476a, Data4: [0xbf, 0xbd, 0x5f, 0x0b, 0xdb, 0x92, 0x6f, 0x63] };
#[no_mangle]
pub static RangeValue_SmallChange_Property_GUID: GUID = GUID { Data1: 0x81c2c457, Data2: 0x3941, Data3: 0x4107, Data4: [0x99, 0x75, 0x13, 0x97, 0x60, 0xf7, 0xc0, 0x72] };
#[no_mangle]
pub static RangeValue_Value_Property_GUID: GUID = GUID { Data1: 0x131f5d98, Data2: 0xc50c, Data3: 0x489d, Data4: [0xab, 0xe5, 0xae, 0x22, 0x08, 0x98, 0xc5, 0xf7] };
#[no_mangle]
pub static Rotation_Property_GUID: GUID = GUID { Data1: 0x767cdc7d, Data2: 0xaec0, Data3: 0x4110, Data4: [0xad, 0x32, 0x30, 0xed, 0xd4, 0x03, 0x49, 0x2e] };
#[no_mangle]
pub static RuntimeId_Property_GUID: GUID = GUID { Data1: 0xa39eebfa, Data2: 0x7fba, Data3: 0x4c89, Data4: [0xb4, 0xd4, 0xb9, 0x9e, 0x2d, 0xe7, 0xd1, 0x60] };
#[no_mangle]
pub static ScrollBar_Control_GUID: GUID = GUID { Data1: 0xdaf34b36, Data2: 0x5065, Data3: 0x4946, Data4: [0xb2, 0x2f, 0x92, 0x59, 0x5f, 0xc0, 0x75, 0x1a] };
#[no_mangle]
pub static ScrollItem_Pattern_GUID: GUID = GUID { Data1: 0x4591d005, Data2: 0xa803, Data3: 0x4d5c, Data4: [0xb4, 0xd5, 0x8d, 0x28, 0x00, 0xf9, 0x06, 0xa7] };
#[no_mangle]
pub static Scroll_HorizontalScrollPercent_Property_GUID: GUID = GUID { Data1: 0xc7c13c0e, Data2: 0xeb21, Data3: 0x47ff, Data4: [0xac, 0xc4, 0xb5, 0xa3, 0x35, 0x0f, 0x51, 0x91] };
#[no_mangle]
pub static Scroll_HorizontalViewSize_Property_GUID: GUID = GUID { Data1: 0x70c2e5d4, Data2: 0xfcb0, Data3: 0x4713, Data4: [0xa9, 0xaa, 0xaf, 0x92, 0xff, 0x79, 0xe4, 0xcd] };
#[no_mangle]
pub static Scroll_HorizontallyScrollable_Property_GUID: GUID = GUID { Data1: 0x8b925147, Data2: 0x28cd, Data3: 0x49ae, Data4: [0xbd, 0x63, 0xf4, 0x41, 0x18, 0xd2, 0xe7, 0x19] };
#[no_mangle]
pub static Scroll_Pattern_GUID: GUID = GUID { Data1: 0x895fa4b4, Data2: 0x759d, Data3: 0x4c50, Data4: [0x8e, 0x15, 0x03, 0x46, 0x06, 0x72, 0x00, 0x3c] };
#[no_mangle]
pub static Scroll_VerticalScrollPercent_Property_GUID: GUID = GUID { Data1: 0x6c8d7099, Data2: 0xb2a8, Data3: 0x4948, Data4: [0xbf, 0xf7, 0x3c, 0xf9, 0x05, 0x8b, 0xfe, 0xfb] };
#[no_mangle]
pub static Scroll_VerticalViewSize_Property_GUID: GUID = GUID { Data1: 0xde6a2e22, Data2: 0xd8c7, Data3: 0x40c5, Data4: [0x83, 0xba, 0xe5, 0xf6, 0x81, 0xd5, 0x31, 0x08] };
#[no_mangle]
pub static Scroll_VerticallyScrollable_Property_GUID: GUID = GUID { Data1: 0x89164798, Data2: 0x0068, Data3: 0x4315, Data4: [0xb8, 0x9a, 0x1e, 0x7c, 0xfb, 0xbc, 0x3d, 0xfc] };
#[no_mangle]
pub static Selection2_CurrentSelectedItem_Property_GUID: GUID = GUID { Data1: 0x34257c26, Data2: 0x83b5, Data3: 0x41a6, Data4: [0x93, 0x9c, 0xae, 0x84, 0x1c, 0x13, 0x62, 0x36] };
#[no_mangle]
pub static Selection2_FirstSelectedItem_Property_GUID: GUID = GUID { Data1: 0xcc24ea67, Data2: 0x369c, Data3: 0x4e55, Data4: [0x9f, 0xf7, 0x38, 0xda, 0x69, 0x54, 0x0c, 0x29] };
#[no_mangle]
pub static Selection2_ItemCount_Property_GUID: GUID = GUID { Data1: 0xbb49eb9f, Data2: 0x456d, Data3: 0x4048, Data4: [0xb5, 0x91, 0x9c, 0x20, 0x26, 0xb8, 0x46, 0x36] };
#[no_mangle]
pub static Selection2_LastSelectedItem_Property_GUID: GUID = GUID { Data1: 0xcf7bda90, Data2: 0x2d83, Data3: 0x49f8, Data4: [0x86, 0x0c, 0x9c, 0xe3, 0x94, 0xcf, 0x89, 0xb4] };
#[no_mangle]
pub static SelectionItem_ElementAddedToSelectionEvent_Event_GUID: GUID = GUID { Data1: 0x3c822dd1, Data2: 0xc407, Data3: 0x4dba, Data4: [0x91, 0xdd, 0x79, 0xd4, 0xae, 0xd0, 0xae, 0xc6] };
#[no_mangle]
pub static SelectionItem_ElementRemovedFromSelectionEvent_Event_GUID: GUID = GUID { Data1: 0x097fa8a9, Data2: 0x7079, Data3: 0x41af, Data4: [0x8b, 0x9c, 0x09, 0x34, 0xd8, 0x30, 0x5e, 0x5c] };
#[no_mangle]
pub static SelectionItem_ElementSelectedEvent_Event_GUID: GUID = GUID { Data1: 0xb9c7dbfb, Data2: 0x4ebe, Data3: 0x4532, Data4: [0xaa, 0xf4, 0x00, 0x8c, 0xf6, 0x47, 0x23, 0x3c] };
#[no_mangle]
pub static SelectionItem_IsSelected_Property_GUID: GUID = GUID { Data1: 0xf122835f, Data2: 0xcd5f, Data3: 0x43df, Data4: [0xb7, 0x9d, 0x4b, 0x84, 0x9e, 0x9e, 0x60, 0x20] };
#[no_mangle]
pub static SelectionItem_Pattern_GUID: GUID = GUID { Data1: 0x9bc64eeb, Data2: 0x87c7, Data3: 0x4b28, Data4: [0x94, 0xbb, 0x4d, 0x9f, 0xa4, 0x37, 0xb6, 0xef] };
#[no_mangle]
pub static SelectionItem_SelectionContainer_Property_GUID: GUID = GUID { Data1: 0xa4365b6e, Data2: 0x9c1e, Data3: 0x4b63, Data4: [0x8b, 0x53, 0xc2, 0x42, 0x1d, 0xd1, 0xe8, 0xfb] };
#[no_mangle]
pub static Selection_CanSelectMultiple_Property_GUID: GUID = GUID { Data1: 0x49d73da5, Data2: 0xc883, Data3: 0x4500, Data4: [0x88, 0x3d, 0x8f, 0xcf, 0x8d, 0xaf, 0x6c, 0xbe] };
#[no_mangle]
pub static Selection_InvalidatedEvent_Event_GUID: GUID = GUID { Data1: 0xcac14904, Data2: 0x16b4, Data3: 0x4b53, Data4: [0x8e, 0x47, 0x4c, 0xb1, 0xdf, 0x26, 0x7b, 0xb7] };
#[no_mangle]
pub static Selection_IsSelectionRequired_Property_GUID: GUID = GUID { Data1: 0xb1ae4422, Data2: 0x63fe, Data3: 0x44e7, Data4: [0xa5, 0xa5, 0xa7, 0x38, 0xc8, 0x29, 0xb1, 0x9a] };
#[no_mangle]
pub static Selection_Pattern_GUID: GUID = GUID { Data1: 0x66e3b7e8, Data2: 0xd821, Data3: 0x4d25, Data4: [0x87, 0x61, 0x43, 0x5d, 0x2c, 0x8b, 0x25, 0x3f] };
#[no_mangle]
pub static Selection_Selection_Property_GUID: GUID = GUID { Data1: 0xaa6dc2a2, Data2: 0x0e2b, Data3: 0x4d38, Data4: [0x96, 0xd5, 0x34, 0xe4, 0x70, 0xb8, 0x18, 0x53] };
#[no_mangle]
pub static SemanticZoom_Control_GUID: GUID = GUID { Data1: 0x5fd34a43, Data2: 0x061e, Data3: 0x42c8, Data4: [0xb5, 0x89, 0x9d, 0xcc, 0xf7, 0x4b, 0xc4, 0x3a] };
#[no_mangle]
pub static Separator_Control_GUID: GUID = GUID { Data1: 0x8767eba3, Data2: 0x2a63, Data3: 0x4ab0, Data4: [0xac, 0x8d, 0xaa, 0x50, 0xe2, 0x3d, 0xe9, 0x78] };
#[no_mangle]
pub static SizeOfSet_Property_GUID: GUID = GUID { Data1: 0x1600d33c, Data2: 0x3b9f, Data3: 0x4369, Data4: [0x94, 0x31, 0xaa, 0x29, 0x3f, 0x34, 0x4c, 0xf1] };
#[no_mangle]
pub static Size_Property_GUID: GUID = GUID { Data1: 0x2b5f761d, Data2: 0xf885, Data3: 0x4404, Data4: [0x97, 0x3f, 0x9b, 0x1d, 0x98, 0xe3, 0x6d, 0x8f] };
#[no_mangle]
pub static Slider_Control_GUID: GUID = GUID { Data1: 0xb033c24b, Data2: 0x3b35, Data3: 0x4cea, Data4: [0xb6, 0x09, 0x76, 0x36, 0x82, 0xfa, 0x66, 0x0b] };
#[no_mangle]
pub static Spinner_Control_GUID: GUID = GUID { Data1: 0x60cc4b38, Data2: 0x3cb1, Data3: 0x4161, Data4: [0xb4, 0x42, 0xc6, 0xb7, 0x26, 0xc1, 0x78, 0x25] };
#[no_mangle]
pub static SplitButton_Control_GUID: GUID = GUID { Data1: 0x7011f01f, Data2: 0x4ace, Data3: 0x4901, Data4: [0xb4, 0x61, 0x92, 0x0a, 0x6f, 0x1c, 0xa6, 0x50] };
#[no_mangle]
pub static SpreadsheetItem_AnnotationObjects_Property_GUID: GUID = GUID { Data1: 0xa3194c38, Data2: 0xc9bc, Data3: 0x4604, Data4: [0x93, 0x96, 0xae, 0x3f, 0x9f, 0x45, 0x7f, 0x7b] };
#[no_mangle]
pub static SpreadsheetItem_AnnotationTypes_Property_GUID: GUID = GUID { Data1: 0xc70c51d0, Data2: 0xd602, Data3: 0x4b45, Data4: [0xaf, 0xbc, 0xb4, 0x71, 0x2b, 0x96, 0xd7, 0x2b] };
#[no_mangle]
pub static SpreadsheetItem_Formula_Property_GUID: GUID = GUID { Data1: 0xe602e47d, Data2: 0x1b47, Data3: 0x4bea, Data4: [0x87, 0xcf, 0x3b, 0x0b, 0x0b, 0x5c, 0x15, 0xb6] };
#[no_mangle]
pub static SpreadsheetItem_Pattern_GUID: GUID = GUID { Data1: 0x32cf83ff, Data2: 0xf1a8, Data3: 0x4a8c, Data4: [0x86, 0x58, 0xd4, 0x7b, 0xa7, 0x4e, 0x20, 0xba] };
#[no_mangle]
pub static Spreadsheet_Pattern_GUID: GUID = GUID { Data1: 0x6a5b24c9, Data2: 0x9d1e, Data3: 0x4b85, Data4: [0x9e, 0x44, 0xc0, 0x2e, 0x31, 0x69, 0xb1, 0x0b] };
#[no_mangle]
pub static StatusBar_Control_GUID: GUID = GUID { Data1: 0xd45e7d1b, Data2: 0x5873, Data3: 0x475f, Data4: [0x95, 0xa4, 0x04, 0x33, 0xe1, 0xf1, 0xb0, 0x0a] };
#[no_mangle]
pub static StructureChanged_Event_GUID: GUID = GUID { Data1: 0x59977961, Data2: 0x3edd, Data3: 0x4b11, Data4: [0xb1, 0x3b, 0x67, 0x6b, 0x2a, 0x2a, 0x6c, 0xa9] };
#[no_mangle]
pub static Styles_ExtendedProperties_Property_GUID: GUID = GUID { Data1: 0xf451cda0, Data2: 0xba0a, Data3: 0x4681, Data4: [0xb0, 0xb0, 0x0d, 0xbd, 0xb5, 0x3e, 0x58, 0xf3] };
#[no_mangle]
pub static Styles_FillColor_Property_GUID: GUID = GUID { Data1: 0x63eff97a, Data2: 0xa1c5, Data3: 0x4b1d, Data4: [0x84, 0xeb, 0xb7, 0x65, 0xf2, 0xed, 0xd6, 0x32] };
#[no_mangle]
pub static Styles_FillPatternColor_Property_GUID: GUID = GUID { Data1: 0x939a59fe, Data2: 0x8fbd, Data3: 0x4e75, Data4: [0xa2, 0x71, 0xac, 0x45, 0x95, 0x19, 0x51, 0x63] };
#[no_mangle]
pub static Styles_FillPatternStyle_Property_GUID: GUID = GUID { Data1: 0x81cf651f, Data2: 0x482b, Data3: 0x4451, Data4: [0xa3, 0x0a, 0xe1, 0x54, 0x5e, 0x55, 0x4f, 0xb8] };
#[no_mangle]
pub static Styles_Pattern_GUID: GUID = GUID { Data1: 0x1ae62655, Data2: 0xda72, Data3: 0x4d60, Data4: [0xa1, 0x53, 0xe5, 0xaa, 0x69, 0x88, 0xe3, 0xbf] };
#[no_mangle]
pub static Styles_Shape_Property_GUID: GUID = GUID { Data1: 0xc71a23f8, Data2: 0x778c, Data3: 0x400d, Data4: [0x84, 0x58, 0x3b, 0x54, 0x3e, 0x52, 0x69, 0x84] };
#[no_mangle]
pub static Styles_StyleId_Property_GUID: GUID = GUID { Data1: 0xda82852f, Data2: 0x3817, Data3: 0x4233, Data4: [0x82, 0xaf, 0x02, 0x27, 0x9e, 0x72, 0xcc, 0x77] };
#[no_mangle]
pub static Styles_StyleName_Property_GUID: GUID = GUID { Data1: 0x1c12b035, Data2: 0x05d1, Data3: 0x4f55, Data4: [0x9e, 0x8e, 0x14, 0x89, 0xf3, 0xff, 0x55, 0x0d] };
#[no_mangle]
pub static SynchronizedInput_Pattern_GUID: GUID = GUID { Data1: 0x05c288a6, Data2: 0xc47b, Data3: 0x488b, Data4: [0xb6, 0x53, 0x33, 0x97, 0x7a, 0x55, 0x1b, 0x8b] };
#[no_mangle]
pub static SystemAlert_Event_GUID: GUID = GUID { Data1: 0xd271545d, Data2: 0x7a3a, Data3: 0x47a7, Data4: [0x84, 0x74, 0x81, 0xd2, 0x9a, 0x24, 0x51, 0xc9] };
#[no_mangle]
pub static TabItem_Control_GUID: GUID = GUID { Data1: 0x2c6a634f, Data2: 0x921b, Data3: 0x4e6e, Data4: [0xb2, 0x6e, 0x08, 0xfc, 0xb0, 0x79, 0x8f, 0x4c] };
#[no_mangle]
pub static Tab_Control_GUID: GUID = GUID { Data1: 0x38cd1f2d, Data2: 0x337a, Data3: 0x4bd2, Data4: [0xa5, 0xe3, 0xad, 0xb4, 0x69, 0xe3, 0x0b, 0xd3] };
#[no_mangle]
pub static TableItem_ColumnHeaderItems_Property_GUID: GUID = GUID { Data1: 0x967a56a3, Data2: 0x74b6, Data3: 0x431e, Data4: [0x8d, 0xe6, 0x99, 0xc4, 0x11, 0x03, 0x1c, 0x58] };
#[no_mangle]
pub static TableItem_Pattern_GUID: GUID = GUID { Data1: 0xdf1343bd, Data2: 0x1888, Data3: 0x4a29, Data4: [0xa5, 0x0c, 0xb9, 0x2e, 0x6d, 0xe3, 0x7f, 0x6f] };
#[no_mangle]
pub static TableItem_RowHeaderItems_Property_GUID: GUID = GUID { Data1: 0xb3f853a0, Data2: 0x0574, Data3: 0x4cd8, Data4: [0xbc, 0xd7, 0xed, 0x59, 0x23, 0x57, 0x2d, 0x97] };
#[no_mangle]
pub static Table_ColumnHeaders_Property_GUID: GUID = GUID { Data1: 0xaff1d72b, Data2: 0x968d, Data3: 0x42b1, Data4: [0xb4, 0x59, 0x15, 0x0b, 0x29, 0x9d, 0xa6, 0x64] };
#[no_mangle]
pub static Table_Control_GUID: GUID = GUID { Data1: 0x773bfa0e, Data2: 0x5bc4, Data3: 0x4deb, Data4: [0x92, 0x1b, 0xde, 0x7b, 0x32, 0x06, 0x22, 0x9e] };
#[no_mangle]
pub static Table_Pattern_GUID: GUID = GUID { Data1: 0xc415218e, Data2: 0xa028, Data3: 0x461e, Data4: [0xaa, 0x92, 0x8f, 0x92, 0x5c, 0xf7, 0x93, 0x51] };
#[no_mangle]
pub static Table_RowHeaders_Property_GUID: GUID = GUID { Data1: 0xd9e35b87, Data2: 0x6eb8, Data3: 0x4562, Data4: [0xaa, 0xc6, 0xa8, 0xa9, 0x07, 0x52, 0x36, 0xa8] };
#[no_mangle]
pub static Table_RowOrColumnMajor_Property_GUID: GUID = GUID { Data1: 0x83be75c3, Data2: 0x29fe, Data3: 0x4a30, Data4: [0x85, 0xe1, 0x2a, 0x62, 0x77, 0xfd, 0x10, 0x6e] };
#[no_mangle]
pub static TextChild_Pattern_GUID: GUID = GUID { Data1: 0x7533cab7, Data2: 0x3bfe, Data3: 0x41ef, Data4: [0x9e, 0x85, 0xe2, 0x63, 0x8c, 0xbe, 0x16, 0x9e] };
#[no_mangle]
pub static TextEdit_ConversionTargetChanged_Event_GUID: GUID = GUID { Data1: 0x3388c183, Data2: 0xed4f, Data3: 0x4c8b, Data4: [0x9b, 0xaa, 0x36, 0x4d, 0x51, 0xd8, 0x84, 0x7f] };
#[no_mangle]
pub static TextEdit_Pattern_GUID: GUID = GUID { Data1: 0x69f3ff89, Data2: 0x5af9, Data3: 0x4c75, Data4: [0x93, 0x40, 0xf2, 0xde, 0x29, 0x2e, 0x45, 0x91] };
#[no_mangle]
pub static TextEdit_TextChanged_Event_GUID: GUID = GUID { Data1: 0x120b0308, Data2: 0xec22, Data3: 0x4eb8, Data4: [0x9c, 0x98, 0x98, 0x67, 0xcd, 0xa1, 0xb1, 0x65] };
#[no_mangle]
pub static Text_Control_GUID: GUID = GUID { Data1: 0xae9772dc, Data2: 0xd331, Data3: 0x4f09, Data4: [0xbe, 0x20, 0x7e, 0x6d, 0xfa, 0xf0, 0x7b, 0x0a] };
#[no_mangle]
pub static Text_Pattern2_GUID: GUID = GUID { Data1: 0x498479a2, Data2: 0x5b22, Data3: 0x448d, Data4: [0xb6, 0xe4, 0x64, 0x74, 0x90, 0x86, 0x06, 0x98] };
#[no_mangle]
pub static Text_Pattern_GUID: GUID = GUID { Data1: 0x8615f05d, Data2: 0x7de5, Data3: 0x44fd, Data4: [0xa6, 0x79, 0x2c, 0xa4, 0xb4, 0x60, 0x33, 0xa8] };
#[no_mangle]
pub static Text_TextChangedEvent_Event_GUID: GUID = GUID { Data1: 0x4a342082, Data2: 0xf483, Data3: 0x48c4, Data4: [0xac, 0x11, 0xa8, 0x4b, 0x43, 0x5e, 0x2a, 0x84] };
#[no_mangle]
pub static Text_TextSelectionChangedEvent_Event_GUID: GUID = GUID { Data1: 0x918edaa1, Data2: 0x71b3, Data3: 0x49ae, Data4: [0x97, 0x41, 0x79, 0xbe, 0xb8, 0xd3, 0x58, 0xf3] };
#[no_mangle]
pub static Thumb_Control_GUID: GUID = GUID { Data1: 0x701ca877, Data2: 0xe310, Data3: 0x4dd6, Data4: [0xb6, 0x44, 0x79, 0x7e, 0x4f, 0xae, 0xa2, 0x13] };
#[no_mangle]
pub static TitleBar_Control_GUID: GUID = GUID { Data1: 0x98aa55bf, Data2: 0x3bb0, Data3: 0x4b65, Data4: [0x83, 0x6e, 0x2e, 0xa3, 0x0d, 0xbc, 0x17, 0x1f] };
#[no_mangle]
pub static Toggle_Pattern_GUID: GUID = GUID { Data1: 0x0b419760, Data2: 0xe2f4, Data3: 0x43ff, Data4: [0x8c, 0x5f, 0x94, 0x57, 0xc8, 0x2b, 0x56, 0xe9] };
#[no_mangle]
pub static Toggle_ToggleState_Property_GUID: GUID = GUID { Data1: 0xb23cdc52, Data2: 0x22c2, Data3: 0x4c6c, Data4: [0x9d, 0xed, 0xf5, 0xc4, 0x22, 0x47, 0x9e, 0xde] };
#[no_mangle]
pub static ToolBar_Control_GUID: GUID = GUID { Data1: 0x8f06b751, Data2: 0xe182, Data3: 0x4e98, Data4: [0x88, 0x93, 0x22, 0x84, 0x54, 0x3a, 0x7d, 0xce] };
#[no_mangle]
pub static ToolTipClosed_Event_GUID: GUID = GUID { Data1: 0x276d71ef, Data2: 0x24a9, Data3: 0x49b6, Data4: [0x8e, 0x97, 0xda, 0x98, 0xb4, 0x01, 0xbb, 0xcd] };
#[no_mangle]
pub static ToolTipOpened_Event_GUID: GUID = GUID { Data1: 0x3f4b97ff, Data2: 0x2edc, Data3: 0x451d, Data4: [0xbc, 0xa4, 0x95, 0xa3, 0x18, 0x8d, 0x5b, 0x03] };
#[no_mangle]
pub static ToolTip_Control_GUID: GUID = GUID { Data1: 0x05ddc6d1, Data2: 0x2137, Data3: 0x4768, Data4: [0x98, 0xea, 0x73, 0xf5, 0x2f, 0x71, 0x34, 0xf3] };
#[no_mangle]
pub static Tranform_Pattern2_GUID: GUID = GUID { Data1: 0x8afcfd07, Data2: 0xa369, Data3: 0x44de, Data4: [0x98, 0x8b, 0x2f, 0x7f, 0xf4, 0x9f, 0xb8, 0xa8] };
#[no_mangle]
pub static Transform2_CanZoom_Property_GUID: GUID = GUID { Data1: 0xf357e890, Data2: 0xa756, Data3: 0x4359, Data4: [0x9c, 0xa6, 0x86, 0x70, 0x2b, 0xf8, 0xf3, 0x81] };
#[no_mangle]
pub static Transform2_ZoomLevel_Property_GUID: GUID = GUID { Data1: 0xeee29f1a, Data2: 0xf4a2, Data3: 0x4b5b, Data4: [0xac, 0x65, 0x95, 0xcf, 0x93, 0x28, 0x33, 0x87] };
#[no_mangle]
pub static Transform2_ZoomMaximum_Property_GUID: GUID = GUID { Data1: 0x42ab6b77, Data2: 0xceb0, Data3: 0x4eca, Data4: [0xb8, 0x2a, 0x6c, 0xfa, 0x5f, 0xa1, 0xfc, 0x08] };
#[no_mangle]
pub static Transform2_ZoomMinimum_Property_GUID: GUID = GUID { Data1: 0x742ccc16, Data2: 0x4ad1, Data3: 0x4e07, Data4: [0x96, 0xfe, 0xb1, 0x22, 0xc6, 0xe6, 0xb2, 0x2b] };
#[no_mangle]
pub static Transform_CanMove_Property_GUID: GUID = GUID { Data1: 0x1b75824d, Data2: 0x208b, Data3: 0x4fdf, Data4: [0xbc, 0xcd, 0xf1, 0xf4, 0xe5, 0x74, 0x1f, 0x4f] };
#[no_mangle]
pub static Transform_CanResize_Property_GUID: GUID = GUID { Data1: 0xbb98dca5, Data2: 0x4c1a, Data3: 0x41d4, Data4: [0xa4, 0xf6, 0xeb, 0xc1, 0x28, 0x64, 0x41, 0x80] };
#[no_mangle]
pub static Transform_CanRotate_Property_GUID: GUID = GUID { Data1: 0x10079b48, Data2: 0x3849, Data3: 0x476f, Data4: [0xac, 0x96, 0x44, 0xa9, 0x5c, 0x84, 0x40, 0xd9] };
#[no_mangle]
pub static Transform_Pattern_GUID: GUID = GUID { Data1: 0x24b46fdb, Data2: 0x587e, Data3: 0x49f1, Data4: [0x9c, 0x4a, 0xd8, 0xe9, 0x8b, 0x66, 0x4b, 0x7b] };
#[no_mangle]
pub static TreeItem_Control_GUID: GUID = GUID { Data1: 0x62c9feb9, Data2: 0x8ffc, Data3: 0x4878, Data4: [0xa3, 0xa4, 0x96, 0xb0, 0x30, 0x31, 0x5c, 0x18] };
#[no_mangle]
pub static Tree_Control_GUID: GUID = GUID { Data1: 0x7561349c, Data2: 0xd241, Data3: 0x43f4, Data4: [0x99, 0x08, 0xb5, 0xf0, 0x91, 0xbe, 0xe6, 0x11] };
#[no_mangle]
pub static Value_IsReadOnly_Property_GUID: GUID = GUID { Data1: 0xeb090f30, Data2: 0xe24c, Data3: 0x4799, Data4: [0xa7, 0x05, 0x0d, 0x24, 0x7b, 0xc0, 0x37, 0xf8] };
#[no_mangle]
pub static Value_Pattern_GUID: GUID = GUID { Data1: 0x17faad9e, Data2: 0xc877, Data3: 0x475b, Data4: [0xb9, 0x33, 0x77, 0x33, 0x27, 0x79, 0xb6, 0x37] };
#[no_mangle]
pub static Value_Value_Property_GUID: GUID = GUID { Data1: 0xe95f5e64, Data2: 0x269f, Data3: 0x4a85, Data4: [0xba, 0x99, 0x40, 0x92, 0xc3, 0xea, 0x29, 0x86] };
#[no_mangle]
pub static VirtualizedItem_Pattern_GUID: GUID = GUID { Data1: 0xf510173e, Data2: 0x2e71, Data3: 0x45e9, Data4: [0xa6, 0xe5, 0x62, 0xf6, 0xed, 0x82, 0x89, 0xd5] };
#[no_mangle]
pub static VisualEffects_Property_GUID: GUID = GUID { Data1: 0xe61a8565, Data2: 0xaad9, Data3: 0x46d7, Data4: [0x9e, 0x70, 0x4e, 0x8a, 0x84, 0x20, 0xd4, 0x20] };
#[no_mangle]
pub static Window_CanMaximize_Property_GUID: GUID = GUID { Data1: 0x64fff53f, Data2: 0x635d, Data3: 0x41c1, Data4: [0x95, 0x0c, 0xcb, 0x5a, 0xdf, 0xbe, 0x28, 0xe3] };
#[no_mangle]
pub static Window_CanMinimize_Property_GUID: GUID = GUID { Data1: 0xb73b4625, Data2: 0x5988, Data3: 0x4b97, Data4: [0xb4, 0xc2, 0xa6, 0xfe, 0x6e, 0x78, 0xc8, 0xc6] };
#[no_mangle]
pub static Window_Control_GUID: GUID = GUID { Data1: 0xe13a7242, Data2: 0xf462, Data3: 0x4f4d, Data4: [0xae, 0xc1, 0x53, 0xb2, 0x8d, 0x6c, 0x32, 0x90] };
#[no_mangle]
pub static Window_IsModal_Property_GUID: GUID = GUID { Data1: 0xff4e6892, Data2: 0x37b9, Data3: 0x4fca, Data4: [0x85, 0x32, 0xff, 0xe6, 0x74, 0xec, 0xfe, 0xed] };
#[no_mangle]
pub static Window_IsTopmost_Property_GUID: GUID = GUID { Data1: 0xef7d85d3, Data2: 0x0937, Data3: 0x4962, Data4: [0x92, 0x41, 0xb6, 0x23, 0x45, 0xf2, 0x40, 0x41] };
#[no_mangle]
pub static Window_Pattern_GUID: GUID = GUID { Data1: 0x27901735, Data2: 0xc760, Data3: 0x4994, Data4: [0xad, 0x11, 0x59, 0x19, 0xe6, 0x06, 0xb1, 0x10] };
#[no_mangle]
pub static Window_WindowClosed_Event_GUID: GUID = GUID { Data1: 0xedf141f8, Data2: 0xfa67, Data3: 0x4e22, Data4: [0xbb, 0xf7, 0x94, 0x4e, 0x05, 0x73, 0x5e, 0xe2] };
#[no_mangle]
pub static Window_WindowInteractionState_Property_GUID: GUID = GUID { Data1: 0x4fed26a4, Data2: 0x0455, Data3: 0x4fa2, Data4: [0xb2, 0x1c, 0xc4, 0xda, 0x2d, 0xb1, 0xff, 0x9c] };
#[no_mangle]
pub static Window_WindowOpened_Event_GUID: GUID = GUID { Data1: 0xd3e81d06, Data2: 0xde45, Data3: 0x4f2f, Data4: [0x96, 0x33, 0xde, 0x9e, 0x02, 0xfb, 0x65, 0xaf] };
#[no_mangle]
pub static Window_WindowVisualState_Property_GUID: GUID = GUID { Data1: 0x4ab7905f, Data2: 0xe860, Data3: 0x453e, Data4: [0xa3, 0x0a, 0xf6, 0x43, 0x1e, 0x5d, 0xaa, 0xd5] };
// ==== end INITGUID storage ====

// winbase.h `INIT_ONCE_STATIC_INIT` = RTL_RUN_ONCE_INIT `{0}`: all zeroes.
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() };
// oleauto.h `V_BSTR(v)`: a tree-consensus `pub const V_BSTR: DWORD = 8` (shell32's) shadowed the macro.
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; }
pub use crate::V_BSTR;

// uiautomationcoreapi.h function typedefs (`typedef SAFEARRAY * WINAPI UiaProviderCallback(..)`):
// bindgen drops a function (not pointer) typedef, and the C only ever uses `UiaProviderCallback *`,
// so the Rust name is the bare fn pointer and every C pointer to it is `Option<..>`.
pub type UiaProviderCallback = unsafe extern "system" fn(hwnd: HWND, providerType: ProviderType) -> *mut SAFEARRAY;
pub type UiaEventCallback = unsafe extern "system" fn(pArgs: *mut UiaEventArgs, pRequestedData: *mut SAFEARRAY, pTreeStructure: BSTR);

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/uiautomationcore/uia_private.h:169: header-inline `variant_init_i4`
#[allow(dead_code)]
#[inline]
pub unsafe fn variant_init_i4(v: *mut VARIANT, val: ::core::ffi::c_int) {
    V_VT!(v) = (VT_I4) as u16;
    V_I4!(v) = val as LONG;
}

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/uiautomationcore/uia_private.h:175: header-inline `get_variant_for_node`
#[allow(dead_code)]
#[inline]
pub unsafe fn get_variant_for_node(node: HUIANODE, v: *mut VARIANT) {
    #[cfg(target_pointer_width = "64")]
    {
        V_VT!(v) = (VT_I8) as u16;
        (*v).n1.n2.n3.llVal = (node as UINT64) as LONGLONG; // V_I8
    }
    #[cfg(not(target_pointer_width = "64"))]
    {
        V_VT!(v) = (VT_I4) as u16;
        V_I4!(v) = ((node as usize) as UINT32) as LONG;
    }
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/uiautomationcore/uia_private.h:186: header-inline `uia_array_reserve`
#[allow(dead_code)]
#[inline]
pub unsafe fn uia_array_reserve(
    elements: *mut *mut c_void,
    capacity: *mut SIZE_T,
    count: SIZE_T,
    size: SIZE_T,
) -> BOOL {
    let max_capacity: SIZE_T;
    let mut new_capacity: SIZE_T;
    let new_elements: *mut c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = !(0 as SIZE_T) / size;
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = core::cmp::max(1, *capacity);
    while new_capacity < count && new_capacity <= max_capacity / 2 {
        new_capacity *= 2;
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = _recalloc(*elements, new_capacity as usize, size as usize);
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/uiautomationcore/uia_private.h:163: header-inline `variant_init_bool`
#[allow(dead_code)]
#[inline]
pub unsafe fn variant_init_bool(v: *mut VARIANT, val: BOOL) {
    V_VT!(v) = (VT_BOOL) as u16;
    V_BOOL!(v) = if val != (FALSE as BOOL) { VARIANT_TRUE } else { VARIANT_FALSE };
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/uiautomationcore/uia_private.h:87: header-inline `impl_from_IWineUiaNode` // gen:cbac059e13e0
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_IWineUiaNode(iface: *mut IWineUiaNode) -> *mut uia_node {
    CONTAINING_RECORD!(iface, uia_node, IWineUiaNode_iface)
}
// dll/win32/uiautomationcore/uia_private.h:104: header-inline `impl_from_IWineUiaProvider` // gen:157afc81cdb9
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_IWineUiaProvider(iface: *mut IWineUiaProvider) -> *mut uia_provider {
    CONTAINING_RECORD!(iface, uia_provider, IWineUiaProvider_iface)
}
// ==== end port macros ====
