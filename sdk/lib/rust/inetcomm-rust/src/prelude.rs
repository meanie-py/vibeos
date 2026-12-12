//! inetcomm-rust prelude — the single import surface the translated modules use.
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
pub const IET_DECODED: i32 = 0; // clang, protocol.c
pub const OID_ALLOW_8BIT_HEADER: i32 = 0x1000B; // clang, mimeole.c
pub const OID_CLEANUP_TREE_ON_SAVE: i32 = 0xF000B; // clang, mimeole.c
pub const OID_HIDE_TNEF_ATTACHMENTS: i32 = 0xE000B; // clang, mimeole.c
pub const OID_SAVEBODY_KEEPBOUNDARY: i32 = 0x40000B; // clang, mimeole.c
pub const OID_SECURITY_2KEY_CERT_BAG_64: i32 = 0x591015; // clang, mimeole.c
pub const OID_SECURITY_HWND_OWNER: i32 = 0x320013; // clang, mimeole.c
pub const OID_SHOW_MACBINARY: i32 = 0x39000B; // clang, mimeole.c
pub const OID_TRANSMIT_BODY_ENCODING: i32 = 0x60013; // clang, mimeole.c
pub const VT_LPSTR: i32 = 0x1E; // clang, mimeintl.c
pub const VT_LPWSTR: i32 = 0x1F; // clang, mimeintl.c
// ==== end port facts ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CreateWindowW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExW(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b7f7e1f8fe7d
#[macro_export] macro_rules! ISPIDSTR { ($p0:expr $(,)?) => { ((((($p0) as DWORD_PTR) >> 16) == 0) as c_int) }; } // gen:ccbef642cfeb
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp(((($p0) as *const _) as _), ((($p1) as *const _) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:3ff780b081ca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp(((($p0) as *const _) as _), ((($p1) as *const _) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:bbd416b25dcd
#[macro_export] macro_rules! STRTOPID { ($p0:expr $(,)?) => { (((($p0) as DWORD_PTR)) as DWORD) }; } // gen:ee028b057a82
#[macro_export] macro_rules! TYPEDID_ID { ($p0:expr $(,)?) => { ((($p0) as ULONG) >> 16) }; } // gen:6a956a7ce33a
#[macro_export] macro_rules! TYPEDID_TYPE { ($p0:expr $(,)?) => { (((::win32macros_rust::c_arith::c_and($p0, ((0xffff) as ULONG)))) as VARTYPE) }; } // gen:6d8bb7082251
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_PENDING: HRESULT = ((0x8000000Au32) as HRESULT); // gen:4bb18c9e0f1c
pub const HBODY_ROOT: HBODY = (((-(1 as c_int))) as HBODY); // gen:9808ec600878
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:11bd4094608a
pub unsafe fn IBindStatusCallback_Release(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4bbbb6cc5ba7
pub unsafe fn IIMAPCallback_AddRef(This: *mut IIMAPCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2ecbac62d35e
pub unsafe fn IIMAPTransport_AddRef(This: *mut IIMAPTransport) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:83541c9d6d0a
pub unsafe fn IIMAPTransport_QueryInterface(This: *mut IIMAPTransport, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7faa2d4d5558
pub unsafe fn IIMAPTransport_Release(This: *mut IIMAPTransport) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1edaf6f1420
pub unsafe fn IInternetBindInfo_GetBindInfo(This: *mut IInternetBindInfo, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT { ((*(*This).lpVtbl).GetBindInfo.unwrap_unchecked())(This, grfBINDF, pbindinfo) } // widl C wrapper
#[inline] // gen:df7169ca11b9
pub unsafe fn IInternetProtocolSink_AddRef(This: *mut IInternetProtocolSink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:885193bbd638
pub unsafe fn IInternetProtocolSink_Release(This: *mut IInternetProtocolSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8c33a64ed0fd
pub unsafe fn IInternetProtocolSink_ReportData(This: *mut IInternetProtocolSink, grfBSCF: DWORD, ulProgress: ULONG, ulProgressMax: ULONG) -> HRESULT { ((*(*This).lpVtbl).ReportData.unwrap_unchecked())(This, grfBSCF, ulProgress, ulProgressMax) } // widl C wrapper
#[inline] // gen:3d506e02ba64
pub unsafe fn IInternetProtocolSink_ReportProgress(This: *mut IInternetProtocolSink, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).ReportProgress.unwrap_unchecked())(This, ulStatusCode, szStatusText) } // widl C wrapper
#[inline] // gen:928fa1611c07
pub unsafe fn IInternetProtocolSink_ReportResult(This: *mut IInternetProtocolSink, hrResult: HRESULT, dwError: DWORD, szResult: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).ReportResult.unwrap_unchecked())(This, hrResult, dwError, szResult) } // widl C wrapper
#[inline] // gen:ec6118064b61
pub unsafe fn IInternetProtocol_AddRef(This: *mut IInternetProtocol) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:63a0a3f1e29c
pub unsafe fn IInternetProtocol_Release(This: *mut IInternetProtocol) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c92e9f13a601
pub unsafe fn IMimeAllocator_AddRef(This: *mut IMimeAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f3cb257970a5
pub unsafe fn IMimeAllocator_Alloc(This: *mut IMimeAllocator, cb: SIZE_T) -> LPVOID { ((*(*This).lpVtbl).Alloc.unwrap_unchecked())(This, cb) } // widl C wrapper
#[inline] // gen:9420dc593a8e
pub unsafe fn IMimeAllocator_Free(This: *mut IMimeAllocator, pv: LPVOID) { ((*(*This).lpVtbl).Free.unwrap_unchecked())(This, pv) } // widl C wrapper
#[inline] // gen:e1096f073ab6
pub unsafe fn IMimeAllocator_FreeParamInfoArray(This: *mut IMimeAllocator, cParams: ULONG, prgParam: LPMIMEPARAMINFO, fFreeArray: boolean) -> HRESULT { ((*(*This).lpVtbl).FreeParamInfoArray.unwrap_unchecked())(This, cParams, prgParam, fFreeArray) } // widl C wrapper
#[inline] // gen:180361737397
pub unsafe fn IMimeAllocator_Release(This: *mut IMimeAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4369374e06d8
pub unsafe fn IMimeBody_AddRef(This: *mut IMimeBody) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:643467518578
pub unsafe fn IMimeBody_GetData(This: *mut IMimeBody, ietEncoding: ENCODINGTYPE, ppStream: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).GetData.unwrap_unchecked())(This, ietEncoding, ppStream) } // widl C wrapper
#[inline] // gen:483d22a863aa
pub unsafe fn IMimeBody_GetParameters(This: *mut IMimeBody, pszName: LPCSTR, pcParams: *mut ULONG, pprgParam: *mut LPMIMEPARAMINFO) -> HRESULT { ((*(*This).lpVtbl).GetParameters.unwrap_unchecked())(This, pszName, pcParams, pprgParam) } // widl C wrapper
#[inline] // gen:cc515da4b0f9
pub unsafe fn IMimeBody_GetProp(This: *mut IMimeBody, pszName: LPCSTR, dwFlags: DWORD, pValue: LPPROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetProp.unwrap_unchecked())(This, pszName, dwFlags, pValue) } // widl C wrapper
#[inline] // gen:73174d3d4ba5
pub unsafe fn IMimeBody_IsContentType(This: *mut IMimeBody, pszPriType: LPCSTR, pszSubType: LPCSTR) -> HRESULT { ((*(*This).lpVtbl).IsContentType.unwrap_unchecked())(This, pszPriType, pszSubType) } // widl C wrapper
#[inline] // gen:950be4b7dbe8
pub unsafe fn IMimeBody_IsType(This: *mut IMimeBody, bodytype: IMSGBODYTYPE) -> HRESULT { ((*(*This).lpVtbl).IsType.unwrap_unchecked())(This, bodytype) } // widl C wrapper
#[inline] // gen:b2f08d557506
pub unsafe fn IMimeBody_Load(This: *mut IMimeBody, pStm: LPSTREAM) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:18e32a0f4707
pub unsafe fn IMimeBody_Release(This: *mut IMimeBody) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3e5ea9ac7c78
pub unsafe fn IMimeBody_SetCurrentEncoding(This: *mut IMimeBody, ietEncoding: ENCODINGTYPE) -> HRESULT { ((*(*This).lpVtbl).SetCurrentEncoding.unwrap_unchecked())(This, ietEncoding) } // widl C wrapper
#[inline] // gen:6fc664604b14
pub unsafe fn IMimeInternational_AddRef(This: *mut IMimeInternational) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b71489713443
pub unsafe fn IMimeInternational_FindCharset(This: *mut IMimeInternational, pszCharset: LPCSTR, phCharset: LPHCHARSET) -> HRESULT { ((*(*This).lpVtbl).FindCharset.unwrap_unchecked())(This, pszCharset, phCharset) } // widl C wrapper
#[inline] // gen:916c3a71da71
pub unsafe fn IMimeInternational_GetCharsetInfo(This: *mut IMimeInternational, hCharset: HCHARSET, pCsetInfo: LPINETCSETINFO) -> HRESULT { ((*(*This).lpVtbl).GetCharsetInfo.unwrap_unchecked())(This, hCharset, pCsetInfo) } // widl C wrapper
#[inline] // gen:a19b9a4d3c3f
pub unsafe fn IMimeInternational_GetCodePageCharset(This: *mut IMimeInternational, cpiCodePage: CODEPAGEID, ctCsetType: CHARSETTYPE, phCharset: LPHCHARSET) -> HRESULT { ((*(*This).lpVtbl).GetCodePageCharset.unwrap_unchecked())(This, cpiCodePage, ctCsetType, phCharset) } // widl C wrapper
#[inline] // gen:5b2c6b4cc1b7
pub unsafe fn IMimeInternational_GetDefaultCharset(This: *mut IMimeInternational, phCharset: LPHCHARSET) -> HRESULT { ((*(*This).lpVtbl).GetDefaultCharset.unwrap_unchecked())(This, phCharset) } // widl C wrapper
#[inline] // gen:79a181e84c64
pub unsafe fn IMimeInternational_Release(This: *mut IMimeInternational) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8ff24d39ec35
pub unsafe fn IMimeMessage_AddRef(This: *mut IMimeMessage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:81c3642130e0
pub unsafe fn IMimeMessage_BindToObject(This: *mut IMimeMessage, hBody: HBODY, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToObject.unwrap_unchecked())(This, hBody, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a2d405fc7d03
pub unsafe fn IMimeMessage_FindFirst(This: *mut IMimeMessage, pFindBody: LPFINDBODY, phBody: LPHBODY) -> HRESULT { ((*(*This).lpVtbl).FindFirst.unwrap_unchecked())(This, pFindBody, phBody) } // widl C wrapper
#[inline] // gen:089518f2fd7c
pub unsafe fn IMimeMessage_FindNext(This: *mut IMimeMessage, pFindBody: LPFINDBODY, phBody: LPHBODY) -> HRESULT { ((*(*This).lpVtbl).FindNext.unwrap_unchecked())(This, pFindBody, phBody) } // widl C wrapper
#[inline] // gen:a9749187c499
pub unsafe fn IMimeMessage_GetBodyProp(This: *mut IMimeMessage, hBody: HBODY, pszName: LPCSTR, dwFlags: DWORD, pValue: LPPROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetBodyProp.unwrap_unchecked())(This, hBody, pszName, dwFlags, pValue) } // widl C wrapper
#[inline] // gen:66207f9524cd
pub unsafe fn IMimeMessage_InitNew(This: *mut IMimeMessage) -> HRESULT { ((*(*This).lpVtbl).InitNew.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:890539a327c7
pub unsafe fn IMimeMessage_IsContentType(This: *mut IMimeMessage, hBody: HBODY, pszPriType: LPCSTR, pszSubType: LPCSTR) -> HRESULT { ((*(*This).lpVtbl).IsContentType.unwrap_unchecked())(This, hBody, pszPriType, pszSubType) } // widl C wrapper
#[inline] // gen:7d99128ad2ab
pub unsafe fn IMimeMessage_Load(This: *mut IMimeMessage, pStm: LPSTREAM) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:62fc6783557a
pub unsafe fn IMimeMessage_Release(This: *mut IMimeMessage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0a34c465c7f
pub unsafe fn IMimePropertySchema_AddRef(This: *mut IMimePropertySchema) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f057659bee35
pub unsafe fn IMimeSecurity_AddRef(This: *mut IMimeSecurity) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:a73daeddcc95
pub unsafe fn IMoniker_GetDisplayName(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, ppszDisplayName: *mut LPOLESTR) -> HRESULT { ((*(*This).lpVtbl).GetDisplayName.unwrap_unchecked())(This, pbc, pmkToLeft, ppszDisplayName) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:644603e0d985
pub unsafe fn IMultiLanguage_ConvertString(This: *mut IMultiLanguage, pdwMode: *mut DWORD, dwSrcEncoding: DWORD, dwDstEncoding: DWORD, pSrcStr: *mut BYTE, pcSrcSize: *mut UINT, pDstStr: *mut BYTE, pcDstSize: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).ConvertString.unwrap_unchecked())(This, pdwMode, dwSrcEncoding, dwDstEncoding, pSrcStr, pcSrcSize, pDstStr, pcDstSize) } // widl C wrapper
#[inline] // gen:1d72b4c96a94
pub unsafe fn IMultiLanguage_GetCharsetInfo(This: *mut IMultiLanguage, Charset: BSTR, pCharsetInfo: PMIMECSETINFO) -> HRESULT { ((*(*This).lpVtbl).GetCharsetInfo.unwrap_unchecked())(This, Charset, pCharsetInfo) } // widl C wrapper
#[inline] // gen:a47dd7a105a0
pub unsafe fn IMultiLanguage_GetCodePageInfo(This: *mut IMultiLanguage, uiCodePage: UINT, pCodePageInfo: PMIMECPINFO) -> HRESULT { ((*(*This).lpVtbl).GetCodePageInfo.unwrap_unchecked())(This, uiCodePage, pCodePageInfo) } // widl C wrapper
#[inline] // gen:4d074422ad9a
pub unsafe fn IMultiLanguage_IsConvertible(This: *mut IMultiLanguage, dwSrcEncoding: DWORD, dwDstEncoding: DWORD) -> HRESULT { ((*(*This).lpVtbl).IsConvertible.unwrap_unchecked())(This, dwSrcEncoding, dwDstEncoding) } // widl C wrapper
#[inline] // gen:58d348962b45
pub unsafe fn IMultiLanguage_Release(This: *mut IMultiLanguage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const INET_E_DEFAULT_ACTION: HRESULT = ((0x800C0011u32) as HRESULT); // gen:2d93e5c86e16
pub const INET_E_USE_DEFAULT_PROTOCOLHANDLER: HRESULT = ((0x800C0011u32) as HRESULT); // gen:2552cedc95f6
#[inline] // gen:5db215202ab7
pub unsafe fn IPOP3Callback_AddRef(This: *mut IPOP3Callback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c8a63601accf
pub unsafe fn IPOP3Callback_OnResponse(This: *mut IPOP3Callback, pResponse: LPPOP3RESPONSE) -> HRESULT { ((*(*This).lpVtbl).OnResponse.unwrap_unchecked())(This, pResponse) } // widl C wrapper
#[inline] // gen:92d0349588ac
pub unsafe fn IPOP3Transport_AddRef(This: *mut IPOP3Transport) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b30e579a5066
pub unsafe fn IPOP3Transport_CommandQUIT(This: *mut IPOP3Transport) -> HRESULT { ((*(*This).lpVtbl).CommandQUIT.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b03608b9f4d3
pub unsafe fn IPOP3Transport_QueryInterface(This: *mut IPOP3Transport, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9f7d32ceb246
pub unsafe fn IPOP3Transport_Release(This: *mut IPOP3Transport) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:066c1713ccff
pub unsafe fn ISMTPCallback_AddRef(This: *mut ISMTPCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:956d49028db7
pub unsafe fn ISMTPCallback_OnResponse(This: *mut ISMTPCallback, pResponse: LPSMTPRESPONSE) -> HRESULT { ((*(*This).lpVtbl).OnResponse.unwrap_unchecked())(This, pResponse) } // widl C wrapper
#[inline] // gen:7c723791fc11
pub unsafe fn ISMTPTransport2_AddRef(This: *mut ISMTPTransport2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f6d12c74b964
pub unsafe fn ISMTPTransport2_CommandQUIT(This: *mut ISMTPTransport2) -> HRESULT { ((*(*This).lpVtbl).CommandQUIT.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e94d719231bc
pub unsafe fn ISMTPTransport_AddRef(This: *mut ISMTPTransport) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0ca3de701e96
pub unsafe fn ISMTPTransport_QueryInterface(This: *mut ISMTPTransport, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:eae86a28820f
pub unsafe fn ISMTPTransport_Release(This: *mut ISMTPTransport) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:3226c366765c
pub unsafe fn IStream_Stat(This: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:3111350b3266
pub unsafe fn ITransportCallback_OnCommand(This: *mut ITransportCallback, cmdtype: CMDTYPE, pszLine: LPSTR, hrResponse: HRESULT, pTransport: *mut IInternetTransport) -> HRESULT { ((*(*This).lpVtbl).OnCommand.unwrap_unchecked())(This, cmdtype, pszLine, hrResponse, pTransport) } // widl C wrapper
#[inline] // gen:639ddd9d1d75
pub unsafe fn ITransportCallback_OnStatus(This: *mut ITransportCallback, ixpstatus: IXPSTATUS, pTransport: *mut IInternetTransport) -> HRESULT { ((*(*This).lpVtbl).OnStatus.unwrap_unchecked())(This, ixpstatus, pTransport) } // widl C wrapper
#[inline] // gen:b812fff78e19
pub unsafe fn ITransportCallback_Release(This: *mut ITransportCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const IXP_E_ALREADY_CONNECTED: SCODE = 0x800ccc03usize as SCODE; // gen:1ae4ef7af79e
pub const IXP_E_BUSY: SCODE = 0x800ccc0busize as SCODE; // gen:51291c04fa5f
pub const IXP_E_CANT_FIND_HOST: SCODE = 0x800ccc0dusize as SCODE; // gen:02215d5f8e9c
pub const IXP_E_NOT_CONNECTED: SCODE = 0x800ccc05usize as SCODE; // gen:2d1185e68609
pub const IXP_E_SMTP_211_SYSTEM_STATUS: SCODE = 0xccc70usize as SCODE; // gen:1caaa62a1ea7
pub const IXP_E_SMTP_214_HELP_MESSAGE: SCODE = 0xccc71usize as SCODE; // gen:5ab0ebc91e62
pub const IXP_E_SMTP_220_READY: SCODE = 0xccc72usize as SCODE; // gen:665bcd9a74c5
pub const IXP_E_SMTP_221_CLOSING: SCODE = 0xccc73usize as SCODE; // gen:b71a4d053e46
pub const IXP_E_SMTP_245_AUTH_SUCCESS: SCODE = 0xccc79usize as SCODE; // gen:49c854057c3a
pub const IXP_E_SMTP_250_MAIL_ACTION_OKAY: SCODE = 0xccc74usize as SCODE; // gen:8201e6dc2202
pub const IXP_E_SMTP_251_FORWARDING_MAIL: SCODE = 0xccc75usize as SCODE; // gen:3203ad224533
pub const IXP_E_SMTP_334_AUTH_READY_RESPONSE: SCODE = 0xccc78usize as SCODE; // gen:0090972da82b
pub const IXP_E_SMTP_354_START_MAIL_INPUT: SCODE = 0xccc76usize as SCODE; // gen:cd9bfb89f756
pub const IXP_E_SMTP_421_NOT_AVAILABLE: SCODE = 0x800ccc67usize as SCODE; // gen:8b0ca6f171df
pub const IXP_E_SMTP_450_MAILBOX_BUSY: SCODE = 0x800ccc68usize as SCODE; // gen:2b47e98e3d05
pub const IXP_E_SMTP_451_ERROR_PROCESSING: SCODE = 0x800ccc6ausize as SCODE; // gen:de9f5e64ffa1
pub const IXP_E_SMTP_452_NO_SYSTEM_STORAGE: SCODE = 0x800ccc6cusize as SCODE; // gen:93152ed545bd
pub const IXP_E_SMTP_454_STARTTLS_FAILED: SCODE = 0x800ccc7fusize as SCODE; // gen:8e16cc175fbe
pub const IXP_E_SMTP_500_SYNTAX_ERROR: SCODE = 0x800ccc62usize as SCODE; // gen:f342c8968a8e
pub const IXP_E_SMTP_501_PARAM_SYNTAX: SCODE = 0x800ccc63usize as SCODE; // gen:b0edef4cbd47
pub const IXP_E_SMTP_502_COMMAND_NOTIMPL: SCODE = 0x800ccc64usize as SCODE; // gen:28a36b7d5058
pub const IXP_E_SMTP_503_COMMAND_SEQ: SCODE = 0x800ccc65usize as SCODE; // gen:a37997958233
pub const IXP_E_SMTP_504_COMMAND_PARAM_NOTIMPL: SCODE = 0x800ccc66usize as SCODE; // gen:167be0319378
pub const IXP_E_SMTP_530_STARTTLS_REQUIRED: SCODE = 0x800ccc7cusize as SCODE; // gen:9e86ae28c6d9
pub const IXP_E_SMTP_550_MAILBOX_NOT_FOUND: SCODE = 0x800ccc69usize as SCODE; // gen:9939b1fbd9ae
pub const IXP_E_SMTP_551_USER_NOT_LOCAL: SCODE = 0x800ccc6busize as SCODE; // gen:99dce7db9cd7
pub const IXP_E_SMTP_552_STORAGE_OVERFLOW: SCODE = 0x800ccc6dusize as SCODE; // gen:478d413ca5de
pub const IXP_E_SMTP_553_MAILBOX_NAME_SYNTAX: SCODE = 0x800ccc6eusize as SCODE; // gen:2336f10a3974
pub const IXP_E_SMTP_554_TRANSACT_FAILED: SCODE = 0x800ccc6fusize as SCODE; // gen:26d6e8cc87a2
pub const IXP_E_SMTP_NO_SENDER: SCODE = 0x800ccc7ausize as SCODE; // gen:103b3972d7fe
pub const IXP_E_SMTP_RESPONSE_ERROR: SCODE = 0x800ccc60usize as SCODE; // gen:a0c1e10169d6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const STG_E_INVALIDFUNCTION: HRESULT = ((0x80030001u32) as HRESULT); // gen:208886da942c
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{CreateWindowW, ISPIDSTR, IsEqualCLSID, IsEqualIID, STRTOPID, TYPEDID_ID, TYPEDID_TYPE};
// ==== end SDK header macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ADDR_FROM: tagINETADDRTYPE = tagINETADDRTYPE_ADDR_FROM; // island enum // gen:c4f70e17cf16
pub const ADDR_TO: tagINETADDRTYPE = tagINETADDRTYPE_ADDR_TO; // island enum // gen:8ea3041d99a9
pub const BINDF_ASYNCHRONOUS: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ASYNCHRONOUS; // island enum // gen:c9173e59ac65
pub const BINDF_FROMURLMON: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_FROMURLMON; // island enum // gen:51da04cf5888
pub const BINDF_NEEDFILE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_NEEDFILE; // island enum // gen:ecf1a5de7c7c
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const BSCF_AVAILABLEDATASIZEUNKNOWN: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_AVAILABLEDATASIZEUNKNOWN; // island enum // gen:d507b3f3a948
pub const BSCF_DATAFULLYAVAILABLE: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_DATAFULLYAVAILABLE; // island enum // gen:f71ef5cc8891
pub const BSCF_FIRSTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_FIRSTDATANOTIFICATION; // island enum // gen:b093660276ea
pub const BSCF_INTERMEDIATEDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_INTERMEDIATEDATANOTIFICATION; // island enum // gen:dc451f73c991
pub const BSCF_LASTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_LASTDATANOTIFICATION; // island enum // gen:f990d07af297
pub const CHARSET_BODY: tagCHARSETTYPE = tagCHARSETTYPE_CHARSET_BODY; // island enum // gen:1134986732c1
pub const CHARSET_HEADER: tagCHARSETTYPE = tagCHARSETTYPE_CHARSET_HEADER; // island enum // gen:f2359f804f55
pub const CHARSET_WEB: tagCHARSETTYPE = tagCHARSETTYPE_CHARSET_WEB; // island enum // gen:34034d45eca4
pub const CLSCTX_INPROC_HANDLER: DWORD = 0x2; // jsproxy-rust/src/prelude.rs // gen:67ed6a384669
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CMD_RESP: tagCMDTYPE = tagCMDTYPE_CMD_RESP; // island enum // gen:ab2d9873bcb2
pub const CMD_SEND: tagCMDTYPE = tagCMDTYPE_CMD_SEND; // island enum // gen:26c98c7f0277
pub const IBL_FIRST: tagBODYLOCATION = tagBODYLOCATION_IBL_FIRST; // island enum // gen:e9ab14327c34
pub const IBL_LAST: tagBODYLOCATION = tagBODYLOCATION_IBL_LAST; // island enum // gen:2579a3c77092
pub const IBL_NEXT: tagBODYLOCATION = tagBODYLOCATION_IBL_NEXT; // island enum // gen:5f672f4a84bd
pub const IBL_PARENT: tagBODYLOCATION = tagBODYLOCATION_IBL_PARENT; // island enum // gen:226ba68666ac
pub const IBL_PREVIOUS: tagBODYLOCATION = tagBODYLOCATION_IBL_PREVIOUS; // island enum // gen:68e0ca5b2fed
pub const IBL_ROOT: tagBODYLOCATION = tagBODYLOCATION_IBL_ROOT; // island enum // gen:68f3ea072fee
pub const IBT_EMPTY: tagIMSGBODYTYPE = tagIMSGBODYTYPE_IBT_EMPTY; // island enum // gen:1a6cca16a54e
pub const IET_7BIT: tagENCODINGTYPE = tagENCODINGTYPE_IET_7BIT; // island enum // gen:f811a0bf4913
pub const IET_8BIT: tagENCODINGTYPE = tagENCODINGTYPE_IET_8BIT; // island enum // gen:e2a548a15d65
pub const IET_BASE64: tagENCODINGTYPE = tagENCODINGTYPE_IET_BASE64; // island enum // gen:602957bcb022
pub const IET_BINARY: tagENCODINGTYPE = tagENCODINGTYPE_IET_BINARY; // island enum // gen:c8c95edfed92
pub const IET_QP: tagENCODINGTYPE = tagENCODINGTYPE_IET_QP; // island enum // gen:37fd9f1ebf62
pub const IPPROTO_TCP: IPPROTO = IPPROTO_IPPROTO_TCP; // island enum // gen:8a548d300e8b
pub const IXP_AUTHORIZED: tagIXPSTATUS = tagIXPSTATUS_IXP_AUTHORIZED; // island enum // gen:6769d9980a4a
pub const IXP_CONNECTED: tagIXPSTATUS = tagIXPSTATUS_IXP_CONNECTED; // island enum // gen:922afd8786a9
pub const IXP_CONNECTING: tagIXPSTATUS = tagIXPSTATUS_IXP_CONNECTING; // island enum // gen:850e8a5cfb15
pub const IXP_DISCONNECTED: tagIXPSTATUS = tagIXPSTATUS_IXP_DISCONNECTED; // island enum // gen:3baa7fa6037a
pub const IXP_DISCONNECTING: tagIXPSTATUS = tagIXPSTATUS_IXP_DISCONNECTING; // island enum // gen:42b9f1fdde7e
pub const IXP_FINDINGHOST: tagIXPSTATUS = tagIXPSTATUS_IXP_FINDINGHOST; // island enum // gen:7463f31217aa
pub const IXP_IMAP: tagIXPTYPE = tagIXPTYPE_IXP_IMAP; // island enum // gen:6839149b130f
pub const IXP_POP3: tagIXPTYPE = tagIXPTYPE_IXP_POP3; // island enum // gen:fba75b0e0743
pub const IXP_SMTP: tagIXPTYPE = tagIXPTYPE_IXP_SMTP; // island enum // gen:752b00f60902
pub const MPF_ADDRESS: tagMIMEPROPFLAGS = tagMIMEPROPFLAGS_MPF_ADDRESS; // island enum // gen:b1742022dee3
pub const MPF_HASPARAMS: tagMIMEPROPFLAGS = tagMIMEPROPFLAGS_MPF_HASPARAMS; // island enum // gen:924c46d025ee
pub const MPF_MIME: tagMIMEPROPFLAGS = tagMIMEPROPFLAGS_MPF_MIME; // island enum // gen:d5c288ad920e
pub const PID_ATT_ACCOUNT: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_ACCOUNT; // island enum // gen:59c08bf2440f
pub const PID_ATT_ACCOUNTNAME: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_ACCOUNTNAME; // island enum // gen:aa5aa91c9f88
pub const PID_ATT_AUTOINLINED: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_AUTOINLINED; // island enum // gen:ddf70227fe69
pub const PID_ATT_COMBINED: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_COMBINED; // island enum // gen:cb082c2b7712
pub const PID_ATT_FILENAME: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_FILENAME; // island enum // gen:2a58f6aab17c
pub const PID_ATT_FORMAT: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_FORMAT; // island enum // gen:aed4630341d1
pub const PID_ATT_FORWARDTO: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_FORWARDTO; // island enum // gen:3b338e228c57
pub const PID_ATT_GHOSTED: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_GHOSTED; // island enum // gen:b27118c28115
pub const PID_ATT_ILLEGAL: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_ILLEGAL; // island enum // gen:1545488091dc
pub const PID_ATT_PRIORITY: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_PRIORITY; // island enum // gen:712e5470d6e8
pub const PID_ATT_PRITYPE: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_PRITYPE; // island enum // gen:ec9936d14ceb
pub const PID_ATT_RENDERED: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_RENDERED; // island enum // gen:27f09b32d2cd
pub const PID_ATT_SENTTIME: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_SENTTIME; // island enum // gen:712b407b6194
pub const PID_ATT_SERVER: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_SERVER; // island enum // gen:402423aad9a1
pub const PID_ATT_STOREFOLDERID: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_STOREFOLDERID; // island enum // gen:e16ea9d9dce8
pub const PID_ATT_STOREMSGID: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_STOREMSGID; // island enum // gen:c23733ad2e84
pub const PID_ATT_SUBTYPE: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_SUBTYPE; // island enum // gen:2695e22efc60
pub const PID_ATT_UIDL: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_UIDL; // island enum // gen:9119ac7bb5b2
pub const PID_ATT_UNCACHEDSIZE: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_UNCACHEDSIZE; // island enum // gen:493877209bb4
pub const PID_ATT_USERNAME: tagMIMEPROPID = tagMIMEPROPID_PID_ATT_USERNAME; // island enum // gen:5334efceb031
pub const PID_HDR_APPARTO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_APPARTO; // island enum // gen:eb09da29dc38
pub const PID_HDR_APPROVED: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_APPROVED; // island enum // gen:9cdbb9c55cfe
pub const PID_HDR_ARTICLEID: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_ARTICLEID; // island enum // gen:8ebb79cd9f9f
pub const PID_HDR_BCC: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_BCC; // island enum // gen:7cfcea21dc3e
pub const PID_HDR_CC: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CC; // island enum // gen:f3934fa4023d
pub const PID_HDR_CNTBASE: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTBASE; // island enum // gen:4ba13ade90d4
pub const PID_HDR_CNTDESC: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTDESC; // island enum // gen:8104d01acce8
pub const PID_HDR_CNTDISP: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTDISP; // island enum // gen:fba258476f73
pub const PID_HDR_CNTID: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTID; // island enum // gen:153132f09731
pub const PID_HDR_CNTLOC: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTLOC; // island enum // gen:811cb90bd149
pub const PID_HDR_CNTTYPE: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTTYPE; // island enum // gen:fd22ce5a337c
pub const PID_HDR_CNTXFER: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CNTXFER; // island enum // gen:6e44705102ad
pub const PID_HDR_COMMENT: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_COMMENT; // island enum // gen:3929255eb64b
pub const PID_HDR_CONTROL: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_CONTROL; // island enum // gen:c8f22a49d0ed
pub const PID_HDR_DATE: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_DATE; // island enum // gen:80de6a92b0c6
pub const PID_HDR_DISP_NOTIFICATION_TO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_DISP_NOTIFICATION_TO; // island enum // gen:829f8010ef18
pub const PID_HDR_DISTRIB: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_DISTRIB; // island enum // gen:54410669548f
pub const PID_HDR_ENCODING: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_ENCODING; // island enum // gen:4f86fa774e6c
pub const PID_HDR_ENCRYPTED: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_ENCRYPTED; // island enum // gen:242b3c38d9bd
pub const PID_HDR_EXPIRES: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_EXPIRES; // island enum // gen:be0fdb19dda5
pub const PID_HDR_FOLLOWUPTO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_FOLLOWUPTO; // island enum // gen:89d9cb98a519
pub const PID_HDR_FROM: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_FROM; // island enum // gen:990b9ec8c355
pub const PID_HDR_INREPLYTO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_INREPLYTO; // island enum // gen:0b8f30576191
pub const PID_HDR_KEYWORDS: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_KEYWORDS; // island enum // gen:a5f808e15f57
pub const PID_HDR_LINES: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_LINES; // island enum // gen:12d1d3197499
pub const PID_HDR_MESSAGEID: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_MESSAGEID; // island enum // gen:8b4e7feb9f27
pub const PID_HDR_MIMEVER: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_MIMEVER; // island enum // gen:166c9ae8d8ac
pub const PID_HDR_NEWSGROUP: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_NEWSGROUP; // island enum // gen:6448090e35b3
pub const PID_HDR_NEWSGROUPS: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_NEWSGROUPS; // island enum // gen:1d2749453feb
pub const PID_HDR_OFFSETS: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_OFFSETS; // island enum // gen:d564c73a9220
pub const PID_HDR_ORG: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_ORG; // island enum // gen:ea4eb0517a13
pub const PID_HDR_PATH: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_PATH; // island enum // gen:1b506f29c965
pub const PID_HDR_RECEIVED: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_RECEIVED; // island enum // gen:caba3e36312c
pub const PID_HDR_REFS: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_REFS; // island enum // gen:311f4606fcca
pub const PID_HDR_REPLYTO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_REPLYTO; // island enum // gen:86d4c6dbf189
pub const PID_HDR_RETRCPTO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_RETRCPTO; // island enum // gen:22ea012fdbe2
pub const PID_HDR_RETURNPATH: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_RETURNPATH; // island enum // gen:06ca67289e4d
pub const PID_HDR_RR: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_RR; // island enum // gen:e6ac9e168096
pub const PID_HDR_SENDER: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_SENDER; // island enum // gen:69b2c1d6346f
pub const PID_HDR_SUBJECT: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_SUBJECT; // island enum // gen:0aed14de75b7
pub const PID_HDR_SUMMARY: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_SUMMARY; // island enum // gen:7bfc7975e0b7
pub const PID_HDR_TO: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_TO; // island enum // gen:6e4ec2751000
pub const PID_HDR_XMAILER: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_XMAILER; // island enum // gen:a083e6d493b4
pub const PID_HDR_XMSPRI: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_XMSPRI; // island enum // gen:f6fc3042a7d0
pub const PID_HDR_XNEWSRDR: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_XNEWSRDR; // island enum // gen:cfe737ec8fb8
pub const PID_HDR_XPRI: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_XPRI; // island enum // gen:66c9b8c61e59
pub const PID_HDR_XREF: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_XREF; // island enum // gen:45d041228d77
pub const PID_HDR_XUNSENT: tagMIMEPROPID = tagMIMEPROPID_PID_HDR_XUNSENT; // island enum // gen:0cb9998f83ae
pub const PID_PAR_BOUNDARY: tagMIMEPROPID = tagMIMEPROPID_PID_PAR_BOUNDARY; // island enum // gen:d73d8505e35b
pub const PID_PAR_CHARSET: tagMIMEPROPID = tagMIMEPROPID_PID_PAR_CHARSET; // island enum // gen:2bc9d29c038d
pub const PID_PAR_FILENAME: tagMIMEPROPID = tagMIMEPROPID_PID_PAR_FILENAME; // island enum // gen:bb43a60c038f
pub const PID_PAR_FORMAT: tagMIMEPROPID = tagMIMEPROPID_PID_PAR_FORMAT; // island enum // gen:ad9c49490afa
pub const PID_PAR_NAME: tagMIMEPROPID = tagMIMEPROPID_PID_PAR_NAME; // island enum // gen:e502b4a105c3
pub const PID_PAR_REPLYTYPE: tagMIMEPROPID = tagMIMEPROPID_PID_PAR_REPLYTYPE; // island enum // gen:d8ed8f8e9360
pub const PIM_CHARSET: tagPROPINFOMASK = tagPROPINFOMASK_PIM_CHARSET; // island enum // gen:22942e009597
pub const PIM_ENCODINGTYPE: tagPROPINFOMASK = tagPROPINFOMASK_PIM_ENCODINGTYPE; // island enum // gen:c05d907cb1ec
pub const PIM_FLAGS: tagPROPINFOMASK = tagPROPINFOMASK_PIM_FLAGS; // island enum // gen:c19a2c6d0021
pub const PIM_PROPID: tagPROPINFOMASK = tagPROPINFOMASK_PIM_PROPID; // island enum // gen:82ce6344fedd
pub const PIM_ROWNUMBER: tagPROPINFOMASK = tagPROPINFOMASK_PIM_ROWNUMBER; // island enum // gen:3f689a7d6a27
pub const PIM_VALUES: tagPROPINFOMASK = tagPROPINFOMASK_PIM_VALUES; // island enum // gen:d9bd14794c89
pub const PIM_VTCURRENT: tagPROPINFOMASK = tagPROPINFOMASK_PIM_VTCURRENT; // island enum // gen:4b1afae71e05
pub const PIM_VTDEFAULT: tagPROPINFOMASK = tagPROPINFOMASK_PIM_VTDEFAULT; // island enum // gen:697b8285d59d
pub const POP3CMD_GET_POPID: tagPOP3CMDTYPE = tagPOP3CMDTYPE_POP3CMD_GET_POPID; // island enum // gen:412d7b6783b6
pub const POP3_DELE: tagPOP3COMMAND = tagPOP3COMMAND_POP3_DELE; // island enum // gen:edeecb56ee67
pub const POP3_LIST: tagPOP3COMMAND = tagPOP3COMMAND_POP3_LIST; // island enum // gen:294ce2fa6d91
pub const POP3_NONE: tagPOP3COMMAND = tagPOP3COMMAND_POP3_NONE; // island enum // gen:3b6b0439a113
pub const POP3_NOOP: tagPOP3COMMAND = tagPOP3COMMAND_POP3_NOOP; // island enum // gen:6ecc7c13c544
pub const POP3_PASS: tagPOP3COMMAND = tagPOP3COMMAND_POP3_PASS; // island enum // gen:47935790166b
pub const POP3_QUIT: tagPOP3COMMAND = tagPOP3COMMAND_POP3_QUIT; // island enum // gen:2bcd50700294
pub const POP3_RETR: tagPOP3COMMAND = tagPOP3COMMAND_POP3_RETR; // island enum // gen:8c09382d30cd
pub const POP3_RSET: tagPOP3COMMAND = tagPOP3COMMAND_POP3_RSET; // island enum // gen:a6215a5046e9
pub const POP3_STAT: tagPOP3COMMAND = tagPOP3COMMAND_POP3_STAT; // island enum // gen:9cbfd0973dff
pub const POP3_TOP: tagPOP3COMMAND = tagPOP3COMMAND_POP3_TOP; // island enum // gen:c0a26a31cf4b
pub const POP3_UIDL: tagPOP3COMMAND = tagPOP3COMMAND_POP3_UIDL; // island enum // gen:43d22eeb1ac0
pub const POP3_USER: tagPOP3COMMAND = tagPOP3COMMAND_POP3_USER; // island enum // gen:f098ba6dbfe8
pub const SMTP_BANNER: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_BANNER; // island enum // gen:be634f781354
pub const SMTP_CONNECTED: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_CONNECTED; // island enum // gen:2eb72252ceff
pub const SMTP_DATA: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_DATA; // island enum // gen:eeee82709681
pub const SMTP_EHLO: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_EHLO; // island enum // gen:0add18dd0949
pub const SMTP_HELO: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_HELO; // island enum // gen:9c5c68869602
pub const SMTP_MAIL: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_MAIL; // island enum // gen:789b525549f9
pub const SMTP_RCPT: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_RCPT; // island enum // gen:81fadf162918
pub const SMTP_SEND_MESSAGE: tagSMTPCOMMAND = tagSMTPCOMMAND_SMTP_SEND_MESSAGE; // island enum // gen:11dfb3897c99
pub const STATFLAG_NONAME: DWORD = 1; // dmusic-rust/src/prelude.rs // gen:d87e9b46cf4f
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_END: DWORD = 2; // dmloader-rust/src/prelude.rs // gen:886928ec8578
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const TYMED_ISTREAM: tagTYMED = tagTYMED_TYMED_ISTREAM; // island enum // gen:949fee98a491
extern "C" {
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn wcsncmp(a: *const u16, b: *const u16, n: usize) -> c_int; // apphelp-rust/src/prelude.rs // gen:12a747e973fa
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IMalloc: GUID; // aclui-rust/src/types_amd64.rs // gen:5890749e5741
    pub static IID_ISequentialStream: GUID; // aclui-rust/src/types_amd64.rs // gen:c9c0decb2394
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoTaskMemRealloc(ptr: LPVOID, size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:4860dc8f7b8c
    pub fn CreateAsyncBindCtx( _: DWORD, _: *mut IBindStatusCallback, _: *mut IEnumFORMATETC, _: *mut *mut IBindCtx, ) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:15b6739e852e
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateURLMoniker( pMkCtx: *mut IMoniker, szURL: *const u16, ppmk: *mut *mut IMoniker, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:71fbeb681ff6
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetACP() -> UINT; // desk-rust/src/types_i386.rs // gen:5a3b24df4650
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT; // mf-rust/src/prelude.rs // gen:29dd8f18153d
    pub fn PropVariantCopy(pvarDest: *mut PROPVARIANT, pvarSrc: *const PROPVARIANT,) -> HRESULT; // mf-rust/src/prelude.rs // gen:8bbe5d4f164f
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // activeds-rust/src/prelude.rs // gen:418ec14b9fd7
    pub fn SysFreeString(arg1: BSTR); // activeds-rust/src/prelude.rs // gen:452c92741609
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn WSAAsyncSelect(s: SOCKET, hWnd: HWND, wMsg: u32, lEvent: i32,) -> i32; // ws2_32-rust/src/src/select.rs // gen:298f908bcd32
    pub fn WSACleanup() -> ::core::ffi::c_int; // dpnet-rust/src/prelude.rs // gen:fa8300641a32
    pub fn WSAGetLastError() -> ::core::ffi::c_int; // dpwsockx-rust/src/prelude.rs // gen:36d396096659
    pub fn WSAStartup(wVersionRequired: WORD, lpWSAData: LPWSADATA) -> ::core::ffi::c_int; // dpnet-rust/src/prelude.rs // gen:25c6738bddfa
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn closesocket(s: SOCKET) -> ::core::ffi::c_int; // dpwsockx-rust/src/prelude.rs // gen:c18a8980ba77
    pub fn connect( s: SOCKET, name: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // dpwsockx-rust/src/prelude.rs // gen:ae30f40cddc0
    pub fn freeaddrinfo(pAddrInfo: PADDRINFOA); // jsproxy-rust/src/prelude.rs // gen:f97a92204acb
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiA(arg1: LPCSTR, arg2: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:2950b2f3c515
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn shutdown(s: SOCKET, how: ::core::ffi::c_int) -> ::core::ffi::c_int; // ftp-rust/src/prelude.rs // gen:98a5be122175
    pub fn socket( af: ::core::ffi::c_int, type_: ::core::ffi::c_int, protocol: ::core::ffi::c_int, ) -> SOCKET; // dpwsockx-rust/src/prelude.rs // gen:89705458f41a
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::inetcomm::mimeintl::MimeInternational_Construct;
pub use crate::inetcomm::pop3transport::POP3TransportCF_Create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// SMTPTransport: c2rust, smtptransport.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SMTPTransport {
    pub InetTransport: InternetTransport,
    pub refs: ULONG,
    pub fESMTP: BOOL,
    pub pending_message: SMTPMESSAGE,
    pub addrlist: *mut INETADDR,
    pub ulCurrentAddressIndex: ULONG,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // internettransport.c
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // internettransport.c
    pub fn _strdup(str_: *const c_char) -> *mut c_char; // calc-rust/src/prelude.rs
    pub fn _wcsdup(arg1: *const wchar_t) -> *mut wchar_t; // msvcrt-sys/src/bindgen_i386.rs
    pub fn _wcsnicmp(s1: *const u16, s2: *const u16, n: usize) -> i32; // activeds-rust/src/prelude.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // imaptransport.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // pop3transport.c
    pub fn sscanf(
        _Src: *const ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // pop3transport.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // pop3transport.c
    pub fn strchr(
        _Str: *const ::core::ffi::c_char,
        _Val: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // mimeole.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // mimeole.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // internettransport.c
    pub fn strstr(
        _Str: *const ::core::ffi::c_char,
        _SubStr: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // mimeole.c
    pub fn strtol(
        _Str: *const ::core::ffi::c_char,
        _EndPtr: *mut *mut ::core::ffi::c_char,
        _Radix: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long; // smtptransport.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // protocol.c
}
extern "system" {
    pub fn PropVariantChangeType(
        ppropvarDest: *mut PROPVARIANT,
        propvarSrc: *const PROPVARIANT,
        flags: PROPVAR_CHANGE_FLAGS,
        vt: VARTYPE,
    ) -> HRESULT; // mimeole.c
    pub fn getaddrinfo(
        pNodeName: PCSTR,
        pServiceName: PCSTR,
        pHints: *const ADDRINFOA,
        ppResult: *mut PADDRINFOA,
    ) -> INT; // internettransport.c
    pub fn getnameinfo(
        pSockaddr: *const SOCKADDR,
        SockaddrLength: socklen_t,
        pNodeBuffer: PCHAR,
        NodeBufferSize: DWORD,
        pServiceBuffer: PCHAR,
        ServiceBufferSize: DWORD,
        Flags: INT,
    ) -> INT; // internettransport.c
    pub fn recv(
        s: SOCKET,
        buf: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // internettransport.c
    pub fn send(
        s: SOCKET,
        buf: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // internettransport.c
}
pub use crate::prelude::_snprintf as snprintf; // sdk alias
pub use crate::prelude::_strdup as strdup; // sdk alias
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
pub static mut __wine_dbch_inetcomm: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x69\x6e\x65\x74\x63\x6f\x6d\x6d\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_inetcomm };
// ==== end wine debug channels ====
