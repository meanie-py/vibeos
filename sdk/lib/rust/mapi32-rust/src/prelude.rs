//! mapi32-rust prelude — the single import surface the translated modules use.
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
// <assert.h>: forwarded by textual scope; a `pub use` would be ambiguous (E0659).
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}
// The Win32 header macros, ported once in win32macros-rust, not per module.
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// util.c includes wine/winternl.h, which defines these `static inline`: the C never imports
// them, and no DLL exports them on every arch (ntdll's are fastcall, i386 only). Hand-written
// here so resolve stops copying byteswap-rs's kernel definition in as an `extern` (undefined
// at link on arm64).
#[inline]
pub fn RtlUlongByteSwap(source: ULONG) -> ULONG {
    source.swap_bytes()
}
#[inline]
pub fn RtlUshortByteSwap(source: USHORT) -> USHORT {
    source.swap_bytes()
}

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CHANGE_PROP_TYPE { ($p0:expr, $p1:expr $(,)?) => { (::win32macros_rust::c_arith::c_or((::win32macros_rust::c_arith::c_and(0xFFFF0000u32, $p0)), $p1)) }; } // gen:86d019c537c6
#[macro_export] macro_rules! CbNewSPropTagArray { ($p0:expr $(,)?) => { ((((core::mem::offset_of!(SPropTagArray, aulPropTag))) as usize) + ((($p0) as usize) * core::mem::size_of::<ULONG>())) }; } // gen:ed96b5514591
#[macro_export] macro_rules! CbSPropTagArray { ($p0:expr $(,)?) => { ((((core::mem::offset_of!(SPropTagArray, aulPropTag))) as usize) + ((((*$p0).cValues) as usize) * core::mem::size_of::<ULONG>())) }; } // gen:7759292d9a48
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! PROP_ID { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_shr($p0, 16i32)) }; } // gen:27cd59e82f62
#[macro_export] macro_rules! PROP_TYPE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0xFFFFi32)) }; } // gen:07fe99fa3699
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const FL_IGNORECASE: ULONG = ((0x10000) as ULONG); // gen:2ccbd3f27920
pub const FL_IGNORENONSPACE: ULONG = ((0x20000) as ULONG); // gen:d17206341b99
pub const FL_LOOSE: ULONG = ((0x40000) as ULONG); // gen:9f35a152689a
pub const FL_PREFIX: ULONG = ((0x00002) as ULONG); // gen:23a81511b5b1
pub const FL_SUBSTRING: ULONG = ((0x00001) as ULONG); // gen:2f1b56239278
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:3cb3dcbfef47
pub unsafe fn IAttach_OpenProperty(This: *mut IAttach, ulPropTag: ULONG, lpIid: LPCIID, ulOpts: ULONG, ulFlags: ULONG, lppUnk: *mut LPUNKNOWN) -> HRESULT { ((*(*This).lpVtbl).OpenProperty.unwrap_unchecked())(This, ulPropTag, lpIid, ulOpts, ulFlags, lppUnk) } // widl C wrapper
#[inline] // gen:cea81809b2a5
pub unsafe fn IAttach_Release(This: *mut IAttach) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ed2ae4bc95b
pub unsafe fn IAttach_SaveChanges(This: *mut IAttach, ulFlags: ULONG) -> HRESULT { ((*(*This).lpVtbl).SaveChanges.unwrap_unchecked())(This, ulFlags) } // widl C wrapper
#[inline] // gen:a23c751d7eed
pub unsafe fn IAttach_SetProps(This: *mut IAttach, cValues: ULONG, lpProps: LPSPropValue, lppProbs: *mut LPSPropProblemArray) -> HRESULT { ((*(*This).lpVtbl).SetProps.unwrap_unchecked())(This, cValues, lpProps, lppProbs) } // widl C wrapper
#[inline] // gen:580ad45d0fdd
pub unsafe fn IMAPIAdviseSink_AddRef(This: *mut IMAPIAdviseSink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b720d9a2f2d
pub unsafe fn IMAPIFolder_CreateMessage(This: *mut IMAPIFolder, lpInterface: LPCIID, ulFlags: ULONG, lppMessage: *mut LPMESSAGE) -> HRESULT { ((*(*This).lpVtbl).CreateMessage.unwrap_unchecked())(This, lpInterface, ulFlags, lppMessage) } // widl C wrapper
#[inline] // gen:04be9fcb0831
pub unsafe fn IMAPIFolder_GetProps(This: *mut IMAPIFolder, lpPropTags: LPSPropTagArray, ulFlags: ULONG, lpValues: *mut ULONG, lppProps: *mut LPSPropValue) -> HRESULT { ((*(*This).lpVtbl).GetProps.unwrap_unchecked())(This, lpPropTags, ulFlags, lpValues, lppProps) } // widl C wrapper
#[inline] // gen:3ea51368fc80
pub unsafe fn IMAPIFolder_Release(This: *mut IMAPIFolder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:482bb26be203
pub unsafe fn IMAPIProp_GetPropList(This: *mut IMAPIProp, ulFlags: ULONG, lppPropTagArray: *mut LPSPropTagArray) -> HRESULT { ((*(*This).lpVtbl).GetPropList.unwrap_unchecked())(This, ulFlags, lppPropTagArray) } // widl C wrapper
#[inline] // gen:fa740650a2cc
pub unsafe fn IMAPIProp_GetProps(This: *mut IMAPIProp, lpPropTags: LPSPropTagArray, ulFlags: ULONG, lpValues: *mut ULONG, lppProps: *mut LPSPropValue) -> HRESULT { ((*(*This).lpVtbl).GetProps.unwrap_unchecked())(This, lpPropTags, ulFlags, lpValues, lppProps) } // widl C wrapper
#[inline] // gen:75bb1e17e68c
pub unsafe fn IMAPIProp_SetProps(This: *mut IMAPIProp, cValues: ULONG, lpProps: LPSPropValue, lppProbs: *mut LPSPropProblemArray) -> HRESULT { ((*(*This).lpVtbl).SetProps.unwrap_unchecked())(This, cValues, lpProps, lppProbs) } // widl C wrapper
#[inline] // gen:2f90bd4482a8
pub unsafe fn IMAPISession_GetMsgStoresTable(This: *mut IMAPISession, ulFlags: ULONG, lppTable: *mut LPMAPITABLE) -> HRESULT { ((*(*This).lpVtbl).GetMsgStoresTable.unwrap_unchecked())(This, ulFlags, lppTable) } // widl C wrapper
#[inline] // gen:373751a92e6f
pub unsafe fn IMAPISession_Logoff(This: *mut IMAPISession, ulUIParam: ULONG_PTR, ulFlags: ULONG, ulReserved: ULONG) -> HRESULT { ((*(*This).lpVtbl).Logoff.unwrap_unchecked())(This, ulUIParam, ulFlags, ulReserved) } // widl C wrapper
#[inline] // gen:d6c03ecb55f4
pub unsafe fn IMAPISession_OpenMsgStore(This: *mut IMAPISession, ulUIParam: ULONG_PTR, cbId: ULONG, lpId: LPENTRYID, lpIFace: LPCIID, ulFlags: ULONG, lppMDB: *mut LPMDB) -> HRESULT { ((*(*This).lpVtbl).OpenMsgStore.unwrap_unchecked())(This, ulUIParam, cbId, lpId, lpIFace, ulFlags, lppMDB) } // widl C wrapper
#[inline] // gen:608630795a6c
pub unsafe fn IMAPISession_PrepareForm(This: *mut IMAPISession, lpIFace: LPCIID, lpMsg: LPMESSAGE, lpToken: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).PrepareForm.unwrap_unchecked())(This, lpIFace, lpMsg, lpToken) } // widl C wrapper
#[inline] // gen:ff956a701e88
pub unsafe fn IMAPISession_Release(This: *mut IMAPISession) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a39c032a17e3
pub unsafe fn IMAPISession_ShowForm(This: *mut IMAPISession, ulUIParam: ULONG_PTR, lpStore: LPMDB, lpParent: LPMAPIFOLDER, iid: LPCIID, ulToken: ULONG, lpSent: LPMESSAGE, ulFlags: ULONG, ulStatus: ULONG, ulMsgFlags: ULONG, ulAccess: ULONG, lpszClass: LPSTR) -> HRESULT { ((*(*This).lpVtbl).ShowForm.unwrap_unchecked())(This, ulUIParam, lpStore, lpParent, iid, ulToken, lpSent, ulFlags, ulStatus, ulMsgFlags, ulAccess, lpszClass) } // widl C wrapper
#[inline] // gen:5ddfc8ab80de
pub unsafe fn IMAPITable_QueryRows(This: *mut IMAPITable, lRows: LONG, ulFlags: ULONG, lppRows: *mut LPSRowSet) -> HRESULT { ((*(*This).lpVtbl).QueryRows.unwrap_unchecked())(This, lRows, ulFlags, lppRows) } // widl C wrapper
#[inline] // gen:45b81af0e6c6
pub unsafe fn IMAPITable_Release(This: *mut IMAPITable) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:663a7f3582c5
pub unsafe fn IMAPITable_SetColumns(This: *mut IMAPITable, lpProps: LPSPropTagArray, ulFlags: ULONG) -> HRESULT { ((*(*This).lpVtbl).SetColumns.unwrap_unchecked())(This, lpProps, ulFlags) } // widl C wrapper
#[inline] // gen:30be18c77763
pub unsafe fn IMalloc_AddRef(This: *mut IMalloc) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:47ee00ef6fc9
pub unsafe fn IMessage_CreateAttach(This: *mut IMessage, lpInterface: LPCIID, ulFlags: ULONG, lpulAttachmentNum: *mut ULONG, lppAttach: *mut LPATTACH) -> HRESULT { ((*(*This).lpVtbl).CreateAttach.unwrap_unchecked())(This, lpInterface, ulFlags, lpulAttachmentNum, lppAttach) } // widl C wrapper
#[inline] // gen:257b17ba8890
pub unsafe fn IMessage_GetProps(This: *mut IMessage, lpPropTags: LPSPropTagArray, ulFlags: ULONG, lpValues: *mut ULONG, lppProps: *mut LPSPropValue) -> HRESULT { ((*(*This).lpVtbl).GetProps.unwrap_unchecked())(This, lpPropTags, ulFlags, lpValues, lppProps) } // widl C wrapper
#[inline] // gen:a739d9d7f492
pub unsafe fn IMessage_OpenProperty(This: *mut IMessage, ulPropTag: ULONG, lpIid: LPCIID, ulOpts: ULONG, ulFlags: ULONG, lppUnk: *mut LPUNKNOWN) -> HRESULT { ((*(*This).lpVtbl).OpenProperty.unwrap_unchecked())(This, ulPropTag, lpIid, ulOpts, ulFlags, lppUnk) } // widl C wrapper
#[inline] // gen:a21fb41efdca
pub unsafe fn IMessage_Release(This: *mut IMessage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ec870342eb2f
pub unsafe fn IMessage_SaveChanges(This: *mut IMessage, ulFlags: ULONG) -> HRESULT { ((*(*This).lpVtbl).SaveChanges.unwrap_unchecked())(This, ulFlags) } // widl C wrapper
#[inline] // gen:6875877264e4
pub unsafe fn IMessage_SetProps(This: *mut IMessage, cValues: ULONG, lpProps: LPSPropValue, lppProbs: *mut LPSPropProblemArray) -> HRESULT { ((*(*This).lpVtbl).SetProps.unwrap_unchecked())(This, cValues, lpProps, lppProbs) } // widl C wrapper
#[inline] // gen:6b83bae85750
pub unsafe fn IMsgStore_GetProps(This: *mut IMsgStore, lpPropTags: LPSPropTagArray, ulFlags: ULONG, lpValues: *mut ULONG, lppProps: *mut LPSPropValue) -> HRESULT { ((*(*This).lpVtbl).GetProps.unwrap_unchecked())(This, lpPropTags, ulFlags, lpValues, lppProps) } // widl C wrapper
#[inline] // gen:0f21af524adc
pub unsafe fn IMsgStore_GetReceiveFolder(This: *mut IMsgStore, lpszMessageClass: LPSTR, ulFlags: ULONG, lpcbEntryID: *mut ULONG, lppEntryID: *mut LPENTRYID, lppszExplicitClass: *mut LPSTR) -> HRESULT { ((*(*This).lpVtbl).GetReceiveFolder.unwrap_unchecked())(This, lpszMessageClass, ulFlags, lpcbEntryID, lppEntryID, lppszExplicitClass) } // widl C wrapper
#[inline] // gen:f44ae7c5d021
pub unsafe fn IMsgStore_OpenEntry(This: *mut IMsgStore, cbEntryID: ULONG, lpEntryID: LPENTRYID, lpInterface: LPCIID, ulFlags: ULONG, lpulObjType: *mut ULONG, lppUnk: *mut LPUNKNOWN) -> HRESULT { ((*(*This).lpVtbl).OpenEntry.unwrap_unchecked())(This, cbEntryID, lpEntryID, lpInterface, ulFlags, lpulObjType, lppUnk) } // widl C wrapper
#[inline] // gen:d5a83c628920
pub unsafe fn IMsgStore_Release(This: *mut IMsgStore) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f941adfdc548
pub unsafe fn IPropData_AddRef(This: *mut IPropData) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:342e5154971c
pub unsafe fn IStream_Commit(This: *mut IStream, grfCommitFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This, grfCommitFlags) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub const MAPI_E_CALL_FAILED: HRESULT = ((0x80004005u32) as HRESULT); // gen:68ca766e6f80
pub const MAPI_E_INTERFACE_NOT_SUPPORTED: HRESULT = ((0x80004002u32) as HRESULT); // gen:6560971d887a
pub const MAPI_E_INVALID_PARAMETER: HRESULT = ((0x80070057u32) as HRESULT); // gen:0686567c502d
pub const MAPI_E_NOT_ENOUGH_MEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:5a4d5492558d
pub const MAPI_E_NOT_FOUND: SCODE = 0x8004010fusize as SCODE; // gen:6830105cb960
pub const MAPI_E_NOT_INITIALIZED: SCODE = 0x80040605usize as SCODE; // gen:23d12a5f1c6b
pub const MAPI_E_NO_SUPPORT: SCODE = 0x80040102usize as SCODE; // gen:ff2c7dba6431
pub const MAPI_W_ERRORS_RETURNED: SCODE = 0x40380usize as SCODE; // gen:8e71b5c983d6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{CHANGE_PROP_TYPE, CbNewSPropTagArray, CbSPropTagArray, IsEqualIID, PROP_ID, PROP_TYPE, min};
// ==== end SDK header macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const INSTALLMODE_DEFAULT: tagINSTALLMODE = tagINSTALLMODE_INSTALLMODE_DEFAULT; // island enum // gen:e05e27b8bea5
pub const INSTALLMODE_EXISTING: tagINSTALLMODE = tagINSTALLMODE_INSTALLMODE_EXISTING; // island enum // gen:5c744811fb69
pub const STGC_DEFAULT: tagSTGC = tagSTGC_STGC_DEFAULT; // island enum // gen:0067a4a2a0ed
extern "C" {
    pub fn memchr( _Buf: *const ::core::ffi::c_void, _Val: ::core::ffi::c_int, _MaxCount: usize, ) -> *const ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:c31862bc5f19
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub static IID_IMalloc: GUID; // aclui-rust/src/types_amd64.rs // gen:5890749e5741
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CompareFileTime(arg1: *const FILETIME, arg2: *const FILETIME) -> LONG; // aclui-rust/src/types_i386.rs // gen:01018ee28ba8
    pub fn CompareStringA( Locale: LCID, dwCmpFlags: DWORD, lpString1: LPCSTR, cchCount1: ::core::ffi::c_int, lpString2: LPCSTR, cchCount2: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:8863f3372ac1
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetUserDefaultUILanguage() -> LANGID; // desk-rust/src/types_i386.rs // gen:0a7a5ee21a72
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn IsBadReadPtr(arg1: *const ::core::ffi::c_void, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8480f7ee53e5
    pub fn IsBadStringPtrA(arg1: LPCSTR, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:570c69b1d448
    pub fn IsBadStringPtrW(arg1: LPCWSTR, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ed0df7d3f454
    pub fn IsBadWritePtr(arg1: PVOID, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:51ceeac7b1ed
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn LocalReAlloc(arg1: HLOCAL, arg2: SIZE_T, arg3: UINT) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:bb008ec0b758
    pub fn LocalSize(arg1: HLOCAL) -> SIZE_T; // aclui-rust/src/types_i386.rs // gen:3936c9775728
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn SHCreateStreamOnFileEx( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: BOOL, arg5: *mut IStream, arg6: *mut *mut IStream, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:449e379bb66b
    pub fn StrChrA(arg1: LPCSTR, arg2: WORD) -> LPSTR; // acppage-rust/src/types_i386.rs // gen:364a3123842f
    pub fn StrChrIA(arg1: LPCSTR, arg2: WORD) -> LPSTR; // acppage-rust/src/types_i386.rs // gen:99e329223b55
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpA(arg1: LPCSTR, arg2: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6254df28289b
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::mapi32::util::FBadEntryList;
pub use crate::mapi32::prop::FreeProws;
pub use crate::mapi32::util::MAPIAllocateBuffer;
pub use crate::mapi32::util::MAPIFreeBuffer;
pub use crate::mapi32::util::load_mapi_providers;
pub use crate::mapi32::util::unload_mapi_providers;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const CMC_E_NOT_SUPPORTED: CMC_return_code = 0x15; // clang, util.c
pub const MAPI_E_USER_CANCEL: SCODE = -2147221229; // clang, sendmail.c
pub const PR_ACCESS: u32 = 0xFF40003; // clang, sendmail.c
pub const PR_ATTACH_DATA_BIN: u32 = 0x37010102; // clang, sendmail.c
pub const PR_ATTACH_FILENAME_A: u32 = 0x3704001E; // clang, sendmail.c
pub const PR_ATTACH_FILENAME_W: u32 = 0x3704001F; // clang, sendmail.c
pub const PR_ATTACH_LONG_FILENAME_A: u32 = 0x3707001E; // clang, sendmail.c
pub const PR_ATTACH_LONG_FILENAME_W: u32 = 0x3707001F; // clang, sendmail.c
pub const PR_ATTACH_METHOD: u32 = 0x37050003; // clang, sendmail.c
pub const PR_ATTACH_SIZE: u32 = 0xE200003; // clang, sendmail.c
pub const PR_BODY_A: u32 = 0x1000001E; // clang, sendmail.c
pub const PR_BODY_W: u32 = 0x1000001F; // clang, sendmail.c
pub const PR_DEFAULT_STORE: u32 = 0x3400000B; // clang, sendmail.c
pub const PR_ENTRYID: u32 = 0xFFF0102; // clang, sendmail.c
pub const PR_IPM_DRAFTS_ENTRYID: u32 = 0x36D70102; // clang, sendmail.c
pub const PR_IPM_OUTBOX_ENTRYID: u32 = 0x35E20102; // clang, sendmail.c
pub const PR_MESSAGE_CLASS_A: u32 = 0x1A001E; // clang, sendmail.c
pub const PR_MESSAGE_FLAGS: u32 = 0xE070003; // clang, sendmail.c
pub const PR_MSG_STATUS: u32 = 0xE170003; // clang, sendmail.c
pub const PR_RENDERING_POSITION: u32 = 0x370B0003; // clang, sendmail.c
pub const PR_SENTMAIL_ENTRYID: u32 = 0xE0A0102; // clang, sendmail.c
pub const PR_STORE_SUPPORT_MASK: u32 = 0x340D0003; // clang, sendmail.c
pub const PR_SUBJECT_A: u32 = 0x37001E; // clang, sendmail.c
pub const PR_SUBJECT_W: u32 = 0x37001F; // clang, sendmail.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// LPMAPIPROGRESS: c2rust, prop.c
pub type LPMAPIPROGRESS = *mut IMAPIProgress;
// LPPROFADMIN: c2rust, mapi32_main.c
pub type LPPROFADMIN = *mut IProfAdmin;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_mapi: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x61\x70\x69\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_mapi };
// ==== end wine debug channels ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/mapi32/prop.c:1491: #define CbNewSPropProblemArray(c) (offsetof(SPropProblemArray,aProblem)+(c)*sizeof(SPropProblem))
#[allow(unused_macros)]
macro_rules! CbNewSPropProblemArray {
    ($c:expr $(,)?) => {
        (core::mem::offset_of!(SPropProblemArray, aProblem)
            + ($c) as usize * core::mem::size_of::<SPropProblem>())
    };
}
#[allow(unused_imports)]
pub(crate) use CbNewSPropProblemArray;

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/mapi32/prop.c:962: #define RELOC_PTR(p) (((char*)(p)) - (char*)lpOld + (char*)lpNew) // gen:9d66cb7cee61
#[allow(unused_macros)]
macro_rules! RELOC_PTR {
    ($p:expr $(,)?) => {
        (lpNew.cast::<u8>()).wrapping_offset(
            (($p).cast::<u8>() as isize).wrapping_sub(lpOld.cast::<u8>() as isize),
        )
    };
}
#[allow(unused_imports)]
pub(crate) use RELOC_PTR;
// ==== end port macros ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IMAPIProp: GUID = GUID { Data1: 0x20303, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IMAPIPropData: GUID = GUID { Data1: 0x2031a, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
// ==== end INITGUID storage ====
