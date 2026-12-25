//! atl-rust prelude — the single import surface the translated modules use.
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

// ================= hand =======================================================================
// atlbase.h typedefs FUNCTION types (`typedef HRESULT (WINAPI _ATL_CREATORFUNC)(..)`), which
// bindgen drops; the C only ever uses them through a pointer (`_ATL_CREATORFUNC *`), so the
// Rust name is the fn-pointer type and a nullable C pointer is `Option<_ATL_CREATORFUNC>`.
pub type _ATL_CREATORFUNC =
    unsafe extern "system" fn(pv: *mut ::core::ffi::c_void, riid: REFIID, ppv: *mut LPVOID) -> HRESULT;
pub type _ATL_CREATORARGFUNC = unsafe extern "system" fn(
    pv: *mut ::core::ffi::c_void,
    riid: REFIID,
    ppv: *mut LPVOID,
    dw: DWORD_PTR,
) -> HRESULT;
pub type _ATL_TERMFUNC = unsafe extern "system" fn(dw: DWORD_PTR);
// `#define IID_NULL GUID_NULL` (cguid.h): the all-zero GUID, a value rather than uuid.lib's
// GUID_NULL symbol, which no cargo cell links.
pub const IID_NULL: IID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CO_E_CLASSSTRING: HRESULT = ((0x800401F3u32) as HRESULT); // gen:6540f65d9a83
pub const DISP_E_EXCEPTION: HRESULT = ((0x80020009u32) as HRESULT); // gen:ea4562a712b6
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_CONFIG: HKEY = ((((((0x80000005u32) as LONG)) as LONG_PTR)) as HKEY); // gen:9d32956405e7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_DYN_DATA: HKEY = ((((((0x80000006u32) as LONG)) as LONG_PTR)) as HKEY); // gen:7b1db82feb3f
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const HKEY_PERFORMANCE_DATA: HKEY = ((((((0x80000004u32) as LONG)) as LONG_PTR)) as HKEY); // gen:0a4f563aa909
pub const HKEY_USERS: HKEY = ((((((0x80000003u32) as LONG)) as LONG_PTR)) as HKEY); // gen:2df773c10cde
#[inline] // gen:f37f0d444397
pub unsafe fn ICatRegister_RegisterClassImplCategories(This: *mut ICatRegister, rclsid: *const CLSID, cCategories: ULONG, rgcatid: *mut CATID) -> HRESULT { ((*(*This).lpVtbl).RegisterClassImplCategories.unwrap_unchecked())(This, rclsid, cCategories, rgcatid) } // widl C wrapper
#[inline] // gen:b9d4840a12e8
pub unsafe fn ICatRegister_RegisterClassReqCategories(This: *mut ICatRegister, rclsid: *const CLSID, cCategories: ULONG, rgcatid: *mut CATID) -> HRESULT { ((*(*This).lpVtbl).RegisterClassReqCategories.unwrap_unchecked())(This, rclsid, cCategories, rgcatid) } // widl C wrapper
#[inline] // gen:b3c27d062035
pub unsafe fn ICatRegister_Release(This: *mut ICatRegister) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5af9dea494d2
pub unsafe fn ICatRegister_UnRegisterClassImplCategories(This: *mut ICatRegister, rclsid: *const CLSID, cCategories: ULONG, rgcatid: *mut CATID) -> HRESULT { ((*(*This).lpVtbl).UnRegisterClassImplCategories.unwrap_unchecked())(This, rclsid, cCategories, rgcatid) } // widl C wrapper
#[inline] // gen:d8cd1010068e
pub unsafe fn ICatRegister_UnRegisterClassReqCategories(This: *mut ICatRegister, rclsid: *const CLSID, cCategories: ULONG, rgcatid: *mut CATID) -> HRESULT { ((*(*This).lpVtbl).UnRegisterClassReqCategories.unwrap_unchecked())(This, rclsid, cCategories, rgcatid) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c61e27f1df65
pub unsafe fn IConnectionPointContainer_FindConnectionPoint(This: *mut IConnectionPointContainer, riid: *const IID, ppCP: *mut *mut IConnectionPoint) -> HRESULT { ((*(*This).lpVtbl).FindConnectionPoint.unwrap_unchecked())(This, riid, ppCP) } // widl C wrapper
#[inline] // gen:9735df059a4c
pub unsafe fn IConnectionPointContainer_Release(This: *mut IConnectionPointContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ec11aabc41eb
pub unsafe fn IConnectionPoint_Advise(This: *mut IConnectionPoint, pUnkSink: *mut IUnknown, pdwCookie: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Advise.unwrap_unchecked())(This, pUnkSink, pdwCookie) } // widl C wrapper
#[inline] // gen:bec7969f18ef
pub unsafe fn IConnectionPoint_Release(This: *mut IConnectionPoint) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:481991cddfa5
pub unsafe fn IConnectionPoint_Unadvise(This: *mut IConnectionPoint, dwCookie: DWORD) -> HRESULT { ((*(*This).lpVtbl).Unadvise.unwrap_unchecked())(This, dwCookie) } // widl C wrapper
#[inline] // gen:43b2850658ed
pub unsafe fn IDispatch_GetTypeInfo(This: *mut IDispatch, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfo.unwrap_unchecked())(This, iTInfo, lcid, ppTInfo) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1c62146fe9c9
pub unsafe fn IOleClientSite_AddRef(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b97da3aa306
pub unsafe fn IOleClientSite_QueryInterface(This: *mut IOleClientSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:67097c59366f
pub unsafe fn IOleClientSite_Release(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1ced08e3f99
pub unsafe fn IOleInPlaceFrame_AddRef(This: *mut IOleInPlaceFrame) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc210048bda9
pub unsafe fn IOleInPlaceObject_Release(This: *mut IOleInPlaceObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d788885ba79
pub unsafe fn IOleInPlaceObject_SetObjectRects(This: *mut IOleInPlaceObject, lprcPosRect: LPCRECT, lprcClipRect: LPCRECT) -> HRESULT { ((*(*This).lpVtbl).SetObjectRects.unwrap_unchecked())(This, lprcPosRect, lprcClipRect) } // widl C wrapper
#[inline] // gen:a8b33b55c68c
pub unsafe fn IOleObject_Close(This: *mut IOleObject, dwSaveOption: DWORD) -> HRESULT { ((*(*This).lpVtbl).Close.unwrap_unchecked())(This, dwSaveOption) } // widl C wrapper
#[inline] // gen:5d4f9f3e0d59
pub unsafe fn IOleObject_DoVerb(This: *mut IOleObject, iVerb: LONG, lpmsg: LPMSG, pActiveSite: *mut IOleClientSite, lindex: LONG, hwndParent: HWND, lprcPosRect: LPCRECT) -> HRESULT { ((*(*This).lpVtbl).DoVerb.unwrap_unchecked())(This, iVerb, lpmsg, pActiveSite, lindex, hwndParent, lprcPosRect) } // widl C wrapper
#[inline] // gen:bf3b58142347
pub unsafe fn IOleObject_QueryInterface(This: *mut IOleObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ad39217e203d
pub unsafe fn IOleObject_Release(This: *mut IOleObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b94ba76b0f2
pub unsafe fn IOleObject_SetClientSite(This: *mut IOleObject, pClientSite: *mut IOleClientSite) -> HRESULT { ((*(*This).lpVtbl).SetClientSite.unwrap_unchecked())(This, pClientSite) } // widl C wrapper
#[inline] // gen:6b9e5dd75b96
pub unsafe fn IOleObject_SetExtent(This: *mut IOleObject, dwDrawAspect: DWORD, psizel: *mut SIZEL) -> HRESULT { ((*(*This).lpVtbl).SetExtent.unwrap_unchecked())(This, dwDrawAspect, psizel) } // widl C wrapper
#[inline] // gen:f50a92e78065
pub unsafe fn IOleObject_SetHostNames(This: *mut IOleObject, szContainerApp: LPCOLESTR, szContainerObj: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).SetHostNames.unwrap_unchecked())(This, szContainerApp, szContainerObj) } // widl C wrapper
#[inline] // gen:f3f045200ab5
pub unsafe fn IPersistStreamInit_InitNew(This: *mut IPersistStreamInit) -> HRESULT { ((*(*This).lpVtbl).InitNew.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a9c253da850c
pub unsafe fn IPersistStreamInit_Load(This: *mut IPersistStreamInit, pStm: LPSTREAM) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:43d84d3dba3d
pub unsafe fn IPersistStreamInit_Release(This: *mut IPersistStreamInit) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f2801da44a6d
pub unsafe fn IPersist_GetClassID(This: *mut IPersist, pClassID: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetClassID.unwrap_unchecked())(This, pClassID) } // widl C wrapper
#[inline] // gen:022f3a02d470
pub unsafe fn IPersist_Release(This: *mut IPersist) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bac265a64e91
pub unsafe fn IProvideClassInfo2_GetGUID(This: *mut IProvideClassInfo2, dwGuidKind: DWORD, pGUID: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetGUID.unwrap_unchecked())(This, dwGuidKind, pGUID) } // widl C wrapper
#[inline] // gen:5be91caf3130
pub unsafe fn IProvideClassInfo2_Release(This: *mut IProvideClassInfo2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f57fd04073b8
pub unsafe fn IRegistrar_AddRef(This: *mut IRegistrar) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4e9898acd9b0
pub unsafe fn IRegistrar_AddReplacement(This: *mut IRegistrar, Key: LPCOLESTR, item: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).AddReplacement.unwrap_unchecked())(This, Key, item) } // widl C wrapper
#[inline] // gen:6ccd3ae95d1d
pub unsafe fn IRegistrar_ClearReplacements(This: *mut IRegistrar) -> HRESULT { ((*(*This).lpVtbl).ClearReplacements.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ba8d8a43e345
pub unsafe fn IRegistrar_QueryInterface(This: *mut IRegistrar, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7e18975d87c7
pub unsafe fn IRegistrar_Release(This: *mut IRegistrar) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:36b7a0ff8b0d
pub unsafe fn IRegistrar_ResourceRegisterSz(This: *mut IRegistrar, resFileName: LPCOLESTR, szID: LPCOLESTR, szType: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).ResourceRegisterSz.unwrap_unchecked())(This, resFileName, szID, szType) } // widl C wrapper
#[inline] // gen:21e5bf9ffa16
pub unsafe fn IRegistrar_ResourceUnregisterSz(This: *mut IRegistrar, resFileName: LPCOLESTR, szID: LPCOLESTR, szType: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).ResourceUnregisterSz.unwrap_unchecked())(This, resFileName, szID, szType) } // widl C wrapper
#[inline] // gen:4962025b1ceb
pub unsafe fn ITypeInfo_GetContainingTypeLib(This: *mut ITypeInfo, ppTLib: *mut *mut ITypeLib, pIndex: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetContainingTypeLib.unwrap_unchecked())(This, ppTLib, pIndex) } // widl C wrapper
#[inline] // gen:8d6ae19e2ebf
pub unsafe fn ITypeInfo_GetImplTypeFlags(This: *mut ITypeInfo, index: UINT, pImplTypeFlags: *mut INT) -> HRESULT { ((*(*This).lpVtbl).GetImplTypeFlags.unwrap_unchecked())(This, index, pImplTypeFlags) } // widl C wrapper
#[inline] // gen:82684c7111ef
pub unsafe fn ITypeInfo_GetRefTypeInfo(This: *mut ITypeInfo, hRefType: HREFTYPE, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetRefTypeInfo.unwrap_unchecked())(This, hRefType, ppTInfo) } // widl C wrapper
#[inline] // gen:269427c01e35
pub unsafe fn ITypeInfo_GetRefTypeOfImplType(This: *mut ITypeInfo, index: UINT, pRefType: *mut HREFTYPE) -> HRESULT { ((*(*This).lpVtbl).GetRefTypeOfImplType.unwrap_unchecked())(This, index, pRefType) } // widl C wrapper
#[inline] // gen:e590d0e2e432
pub unsafe fn ITypeInfo_GetTypeAttr(This: *mut ITypeInfo, ppTypeAttr: *mut *mut TYPEATTR) -> HRESULT { ((*(*This).lpVtbl).GetTypeAttr.unwrap_unchecked())(This, ppTypeAttr) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bd57d7e7a51b
pub unsafe fn ITypeInfo_ReleaseTypeAttr(This: *mut ITypeInfo, pTypeAttr: *mut TYPEATTR) { ((*(*This).lpVtbl).ReleaseTypeAttr.unwrap_unchecked())(This, pTypeAttr) } // widl C wrapper
#[inline] // gen:4388679dd29c
pub unsafe fn ITypeLib_GetLibAttr(This: *mut ITypeLib, ppTLibAttr: *mut *mut TLIBATTR) -> HRESULT { ((*(*This).lpVtbl).GetLibAttr.unwrap_unchecked())(This, ppTLibAttr) } // widl C wrapper
#[inline] // gen:990088eb9f80
pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fdd4a1e67dcb
pub unsafe fn ITypeLib_ReleaseTLibAttr(This: *mut ITypeLib, pTLibAttr: *mut TLIBATTR) { ((*(*This).lpVtbl).ReleaseTLibAttr.unwrap_unchecked())(This, pTLibAttr) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[cfg(target_arch = "x86_64")] // gen:c50514b0d9d3
#[inline]
pub unsafe fn IViewObject_Draw(This: *mut IViewObject, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut ::core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hdcTargetDev: HDC, hdcDraw: HDC, lprcBounds: LPCRECTL, lprcWBounds: LPCRECTL, pfnContinue: ::core::option::Option<unsafe extern "system" fn(dwContinue: ULONG_PTR) -> BOOL>, dwContinue: ULONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue) } // widl C wrapper
#[cfg(target_arch = "aarch64")]
#[inline]
pub unsafe fn IViewObject_Draw(This: *mut IViewObject, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut ::core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hdcTargetDev: HDC, hdcDraw: HDC, lprcBounds: LPCRECTL, lprcWBounds: LPCRECTL, pfnContinue: ::core::option::Option<unsafe extern "system" fn(dwContinue: ULONG_PTR) -> BOOL>, dwContinue: ULONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue) } // widl C wrapper
#[cfg(target_arch = "x86")]
#[inline]
pub unsafe fn IViewObject_Draw(This: *mut IViewObject, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut ::core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hdcTargetDev: HDC, hdcDraw: HDC, lprcBounds: LPCRECTL, lprcWBounds: LPCRECTL, pfnContinue: ::core::option::Option< unsafe extern "system" fn(dwContinue: ULONG_PTR) -> BOOL, >, dwContinue: ULONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue) } // widl C wrapper
#[inline] // gen:043ca49ccdbb
pub unsafe fn IViewObject_Release(This: *mut IViewObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:86803118f818
pub unsafe fn IWebBrowser2_Navigate2(This: *mut IWebBrowser2, URL: *mut VARIANT, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Navigate2.unwrap_unchecked())(This, URL, Flags, TargetFrameName, PostData, Headers) } // widl C wrapper
#[inline] // gen:3a80db585fc4
pub unsafe fn IWebBrowser2_Release(This: *mut IWebBrowser2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fbccf4625e3d
pub unsafe fn IWebBrowser2_put_Visible(This: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_Visible.unwrap_unchecked())(This, Value) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const RT_DIALOG: ULONG_PTR = ((((5) as WORD)) as ULONG_PTR); // gen:d2797238d133
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub use crate::{IsEqualCLSID, IsEqualIID, V_BSTR, V_VT};
// ==== end SDK header macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ACTIVATE_WINDOWLESS: tagACTIVATEFLAGS = tagACTIVATEFLAGS_ACTIVATE_WINDOWLESS; // island enum // gen:2a9b72eb503a
pub const CLSCTX_ALL: DWORD = 0x17; // appwiz-rust/src/prelude.rs // gen:268eceb591b9
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const DVASPECT_CONTENT: DWORD = 1; // acppage-rust/src/prelude.rs // gen:1b9ff62c6837
pub const GUIDKIND_DEFAULT_SOURCE_DISP_IID: tagGUIDKIND = tagGUIDKIND_GUIDKIND_DEFAULT_SOURCE_DISP_IID; // island enum // gen:9aa83e17be59
pub const NORMAL: u32 = 0; // winmine-rust/src/types_amd64.rs // gen:3e6459a2b876
pub const OLECLOSE_NOSAVE: tagOLECLOSE = tagOLECLOSE_OLECLOSE_NOSAVE; // island enum // gen:0992d9d5125c
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcstoul( _Str: *const u16, _EndPtr: *mut *mut u16, _Radix: ::core::ffi::c_int, ) -> ::core::ffi::c_ulong; // tftpd-rust/src/types_i386.rs // gen:5788f4464094
}
extern "system" {
    pub fn CLSIDFromProgID(progid: LPCOLESTR, riid: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7325bee7cc77
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CallWindowProcW( arg1: WNDPROC, arg2: HWND, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:e20f8c580dce
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoRegisterClassObject( rclsid: *const CLSID, pUnk: LPUNKNOWN, dwClsContext: DWORD, flags: DWORD, lpdwRegister: LPDWORD, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5afc5d7f0690
    pub fn CreateDCW( pszDriver: LPCWSTR, pszDevice: LPCWSTR, psz: LPCWSTR, pdmInit: *const DEVMODEW, ) -> HDC; // aclui-rust/src/types_i386.rs // gen:cc321e6e3d17
    pub fn CreateDialogIndirectParamW( arg1: HINSTANCE, arg2: LPCDLGTEMPLATE, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:4aa8fa9c4617
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DialogBoxIndirectParamW( arg1: HINSTANCE, arg2: LPCDLGTEMPLATE, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:ebf546c28772
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn FreeResource(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:304c3df78c3d
    pub fn GetClassInfoExA(arg1: HINSTANCE, arg2: LPCSTR, arg3: LPWNDCLASSEXA) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1090f539021b
    pub fn GetClassInfoExW(arg1: HINSTANCE, arg2: LPCWSTR, arg3: LPWNDCLASSEXW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6ef0ac73bf4d
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:cfdf49a723d0
    pub fn GetWindowTextLengthW(arg1: HWND) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:83c4756df742
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:26465c0666ad
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadCursorA(arg1: HINSTANCE, arg2: LPCSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:ca3ae8b0eca5
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LoadTypeLib(arg1: *const OLECHAR, arg2: *mut *mut ITypeLib) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:15ed9c22a714
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn MsgWaitForMultipleObjects( nCount: DWORD, pHandles: *const HANDLE, fWaitAll: BOOL, dwMilliseconds: DWORD, dwWakeMask: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a80b34e695dd
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OleInitialize(pvReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9dacd1b074bc
    pub fn PathIsURLW(arg1: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:99bce1c3dce9
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyW(hKey: HKEY, lpSubKey: LPCWSTR, phkResult: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d7a8638de5e7
    pub fn RegDeleteKeyW(hKey: HKEY, lpSubKey: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:76786a34a2a4
    pub fn RegDeleteTreeW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:7e9cdd05f4e1
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegisterClassExA(arg1: *const WNDCLASSEXA) -> ATOM; // aclui-rust/src/types_i386.rs // gen:d3c0fd7b3ff0
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn RegisterTypeLib(arg1: *mut ITypeLib, arg2: LPCOLESTR, arg3: LPCOLESTR) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:982c1fd36cf2
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn RemovePropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:4cad4e571740
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:543c23f38d91
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SizeofResource(arg1: HINSTANCE, arg2: HRSRC) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c7c25cdaea0f
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UrlApplySchemeW(arg1: LPCWSTR, arg2: LPWSTR, pcchOut: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:3fed874ed944
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::atl::registrar::AtlCreateRegistrar;
pub use crate::atl::registrar::AtlUpdateRegistryFromResourceD;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// _ATL_VER is not a fixed fact here: it depends on the DLL being built (ATL_VER below).
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// content: c2rust, atl_ax.c
pub type content = ::core::ffi::c_uint;
// rep_list_str: c2rust, registrar.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rep_list_str {
    pub key: LPOLESTR,
    pub item: LPOLESTR,
    pub key_len: ::core::ffi::c_int,
    pub next: *mut rep_list_str,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // atl.c
}
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_atl: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x61\x74\x6c\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_atl };
// ==== end wine debug channels ====

// ==== _ATL_VER: per DLL, chosen by cargo feature (hand-written) ====
// The CMakeLists each compiled atl.c/atl_ax.c/registrar.c with -D_ATL_VER=_ATL_VER_<n>; the
// values are wine/atlbase.h's `_ATL_VER_*` (the bindgen island's `_ATL_VER_30` etc.).
#[cfg(not(any(feature = "atl80", feature = "atl100")))]
pub const ATL_VER: u32 = _ATL_VER_30;
#[cfg(feature = "atl80")]
pub const ATL_VER: u32 = _ATL_VER_80;
#[cfg(feature = "atl100")]
pub const ATL_VER: u32 = _ATL_VER_100;

// The bindgen island was generated at _ATL_VER_30, and atlbase.h/atlcom.h (ab)use _ATL_VER for
// struct layout. These items shadow the island's glob-imported ones for the later versions.
// atlbase.h: `#if _ATL_VER >= _ATL_VER_70` the module structs are the 7.0 ones.
#[cfg(any(feature = "atl80", feature = "atl100"))]
pub type _ATL_MODULE = _ATL_MODULE70;
#[cfg(any(feature = "atl80", feature = "atl100"))]
pub type _ATL_WIN_MODULE = _ATL_WIN_MODULE70;
// atlbase.h: `#if _ATL_VER >= _ATL_VER_110` _ATL_COM_MODULE holds _ATL_OBJMAP_ENTRY_EX
// pointers; no feature builds 11.0, so the island's (pre-11.0) _ATL_COM_MODULE70 is right.
// atlcom.h: `#if _ATL_VER < _ATL_VER_100` is the island's layout; 10.0 reorders and adds.
#[cfg(feature = "atl100")]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ATL_PROPMAP_ENTRY {
    pub szDesc: LPCOLESTR,
    pub pclsidPropPage: *const CLSID,
    pub piidDispatch: *const IID,
    pub rgclsidAllowed: *mut ::core::ffi::c_void,
    pub cclsidAllowed: DWORD,
    pub dispid: DISPID,
    pub dwOffsetData: DWORD,
    pub dwSizeData: DWORD,
    pub vt: VARTYPE,
}
// ==== end _ATL_VER ====
