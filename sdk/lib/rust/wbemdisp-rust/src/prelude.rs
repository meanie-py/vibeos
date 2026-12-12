//! wbemdisp-rust prelude — the single import surface the translated modules use.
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

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const VT_DISPATCH: u16 = 9; // mi-rust/src/sys.rs // gen:f8fbe78a9002
pub const WBEMPATH_CREATE_ACCEPT_ALL: tag_WBEM_PATH_CREATE_FLAG = tag_WBEM_PATH_CREATE_FLAG_WBEMPATH_CREATE_ACCEPT_ALL; // island enum // gen:0dccc2c081b5
pub const WBEMPATH_GET_NAMESPACE_ONLY: tag_WBEM_GET_TEXT_FLAGS = tag_WBEM_GET_TEXT_FLAGS_WBEMPATH_GET_NAMESPACE_ONLY; // island enum // gen:8c325f0f56e9
pub const WBEMPATH_GET_RELATIVE_ONLY: tag_WBEM_GET_TEXT_FLAGS = tag_WBEM_GET_TEXT_FLAGS_WBEMPATH_GET_RELATIVE_ONLY; // island enum // gen:5c686a9c5c3e
pub const WBEM_E_NOT_FOUND: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_NOT_FOUND; // island enum // gen:6ffe4e0cec5e
pub const WBEM_INFINITE: tag_WBEM_TIMEOUT_TYPE = tag_WBEM_TIMEOUT_TYPE_WBEM_INFINITE; // island enum // gen:bb9345498c29
pub const wbemAuthenticationLevelPktPrivacy: WbemAuthenticationLevelEnum = WbemAuthenticationLevelEnum_wbemAuthenticationLevelPktPrivacy; // island enum // gen:30815abcc5d2
pub const wbemImpersonationLevelImpersonate: WbemImpersonationLevelEnum = WbemImpersonationLevelEnum_wbemImpersonationLevelImpersonate; // island enum // gen:cf490a9bdd00
extern "C" {
    pub fn __wine_register_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:dc8ad721bc93
    pub fn __wine_unregister_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:b6b85bb09cf2
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:43be29a22958
}
extern "system" {
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// type_id: c2rust, locator.c
pub type type_id = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // locator.c
}
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_wbemdisp: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x62\x65\x6d\x64\x69\x73\x70\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_wbemdisp };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_SWbemLocator: GUID = GUID { Data1: 0x76a64158, Data2: 0xcb41, Data3: 0x11d1, Data4: [0x8b, 0x02, 0x00, 0x60, 0x08, 0x06, 0xd9, 0xb6] };
#[no_mangle]
pub static CLSID_WbemDefPath: GUID = GUID { Data1: 0xcf4cc405, Data2: 0xe2c5, Data3: 0x4ddd, Data4: [0xb3, 0xce, 0x5e, 0x75, 0x82, 0xd8, 0xc9, 0xfa] };
#[no_mangle]
pub static CLSID_WinMGMTS: GUID = GUID { Data1: 0x172bddf8, Data2: 0xceea, Data3: 0x11d1, Data4: [0x8b, 0x05, 0x00, 0x60, 0x08, 0x06, 0xd9, 0xb6] };
#[no_mangle]
pub static IID_IWbemPath: GUID = GUID { Data1: 0x3bc15af2, Data2: 0x736c, Data3: 0x477e, Data4: [0x9e, 0x51, 0x23, 0x8a, 0xf8, 0x66, 0x7d, 0xcc] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DISP_E_MEMBERNOTFOUND: HRESULT = ((0x80020003u32) as HRESULT); // gen:55554da60ac3
pub const DISP_E_UNKNOWNNAME: HRESULT = ((0x80020006u32) as HRESULT); // gen:73760490f905
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:240c52cef6bf
pub unsafe fn IEnumVARIANT_AddRef(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1acdbf888797
pub unsafe fn IEnumVARIANT_Next(This: *mut IEnumVARIANT, celt: ULONG, rgVar: *mut VARIANT, pCeltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgVar, pCeltFetched) } // widl C wrapper
#[inline] // gen:d2a9357e309b
pub unsafe fn IEnumVARIANT_Release(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:82f5169c4c8a
pub unsafe fn IEnumVARIANT_Reset(This: *mut IEnumVARIANT) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:44b82376cef5
pub unsafe fn IEnumVARIANT_Skip(This: *mut IEnumVARIANT, celt: ULONG) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, celt) } // widl C wrapper
#[inline] // gen:e277d406aa37
pub unsafe fn IEnumWbemClassObject_AddRef(This: *mut IEnumWbemClassObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e00a857919b2
pub unsafe fn IEnumWbemClassObject_Clone(This: *mut IEnumWbemClassObject, ppEnum: *mut *mut IEnumWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:4c8356664507
pub unsafe fn IEnumWbemClassObject_Next(This: *mut IEnumWbemClassObject, lTimeout: LONG, uCount: ULONG, apObjects: *mut *mut IWbemClassObject, puReturned: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, lTimeout, uCount, apObjects, puReturned) } // widl C wrapper
#[inline] // gen:0a7f139e124c
pub unsafe fn IEnumWbemClassObject_Release(This: *mut IEnumWbemClassObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:55feef26f3db
pub unsafe fn IEnumWbemClassObject_Reset(This: *mut IEnumWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7dcc4e500268
pub unsafe fn IEnumWbemClassObject_Skip(This: *mut IEnumWbemClassObject, lTimeout: LONG, nCount: ULONG) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, lTimeout, nCount) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0fcd65930fd5
pub unsafe fn ISWbemLocator_AddRef(This: *mut ISWbemLocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4bbc3ff32e4e
pub unsafe fn ISWbemLocator_ConnectServer(This: *mut ISWbemLocator, strServer: BSTR, strNamespace: BSTR, strUser: BSTR, strPassword: BSTR, strLocale: BSTR, strAuthority: BSTR, iSecurityFlags: LONG, objWbemNamedValueSet: *mut IDispatch, objWbemServices: *mut *mut ISWbemServices) -> HRESULT { ((*(*This).lpVtbl).ConnectServer.unwrap_unchecked())(This, strServer, strNamespace, strUser, strPassword, strLocale, strAuthority, iSecurityFlags, objWbemNamedValueSet, objWbemServices) } // widl C wrapper
#[inline] // gen:40a7e1f2701e
pub unsafe fn ISWbemLocator_Release(This: *mut ISWbemLocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a98a2e3f1cac
pub unsafe fn ISWbemObjectSet_AddRef(This: *mut ISWbemObjectSet) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ce0e2aac6dc2
pub unsafe fn ISWbemObjectSet_get_Count(This: *mut ISWbemObjectSet, iCount: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Count.unwrap_unchecked())(This, iCount) } // widl C wrapper
#[inline] // gen:abfef6e9b10e
pub unsafe fn ISWbemObjectSet_get__NewEnum(This: *mut ISWbemObjectSet, pUnk: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).get__NewEnum.unwrap_unchecked())(This, pUnk) } // widl C wrapper
#[inline] // gen:f95fe2c5b584
pub unsafe fn ISWbemObject_AddRef(This: *mut ISWbemObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7595d336f600
pub unsafe fn ISWbemObject_Release(This: *mut ISWbemObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da5acb741b10
pub unsafe fn ISWbemPropertySet_AddRef(This: *mut ISWbemPropertySet) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bf0d238ce166
pub unsafe fn ISWbemProperty_AddRef(This: *mut ISWbemProperty) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:120d60233d44
pub unsafe fn ISWbemSecurity_AddRef(This: *mut ISWbemSecurity) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bc26daa25822
pub unsafe fn ISWbemServices_AddRef(This: *mut ISWbemServices) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f6678980bac8
pub unsafe fn ISWbemServices_ExecQuery(This: *mut ISWbemServices, strQuery: BSTR, strQueryLanguage: BSTR, iFlags: LONG, objWbemNamedValueSet: *mut IDispatch, objWbemObjectSet: *mut *mut ISWbemObjectSet) -> HRESULT { ((*(*This).lpVtbl).ExecQuery.unwrap_unchecked())(This, strQuery, strQueryLanguage, iFlags, objWbemNamedValueSet, objWbemObjectSet) } // widl C wrapper
#[inline] // gen:692057c54f5e
pub unsafe fn ISWbemServices_Get(This: *mut ISWbemServices, strObjectPath: BSTR, iFlags: LONG, objWbemNamedValueSet: *mut IDispatch, objWbemObject: *mut *mut ISWbemObject) -> HRESULT { ((*(*This).lpVtbl).Get.unwrap_unchecked())(This, strObjectPath, iFlags, objWbemNamedValueSet, objWbemObject) } // widl C wrapper
#[inline] // gen:7e27a4b1d573
pub unsafe fn ISWbemServices_Release(This: *mut ISWbemServices) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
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
#[inline] // gen:b84d8348dc9a
pub unsafe fn IWbemClassObject_AddRef(This: *mut IWbemClassObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:35bbd4bee045
pub unsafe fn IWbemClassObject_BeginEnumeration(This: *mut IWbemClassObject, lEnumFlags: LONG) -> HRESULT { ((*(*This).lpVtbl).BeginEnumeration.unwrap_unchecked())(This, lEnumFlags) } // widl C wrapper
#[inline] // gen:8d3f64fdba19
pub unsafe fn IWbemClassObject_BeginMethodEnumeration(This: *mut IWbemClassObject, lEnumFlags: LONG) -> HRESULT { ((*(*This).lpVtbl).BeginMethodEnumeration.unwrap_unchecked())(This, lEnumFlags) } // widl C wrapper
#[inline] // gen:07fcde3b337f
pub unsafe fn IWbemClassObject_EndEnumeration(This: *mut IWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).EndEnumeration.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:44c5e1409256
pub unsafe fn IWbemClassObject_EndMethodEnumeration(This: *mut IWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).EndMethodEnumeration.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c2e50052c406
pub unsafe fn IWbemClassObject_Get(This: *mut IWbemClassObject, wszName: LPCWSTR, lFlags: LONG, pVal: *mut VARIANT, pType: *mut CIMTYPE, plFlavor: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Get.unwrap_unchecked())(This, wszName, lFlags, pVal, pType, plFlavor) } // widl C wrapper
#[inline] // gen:313e4cd5e0e9
pub unsafe fn IWbemClassObject_Next(This: *mut IWbemClassObject, lFlags: LONG, strName: *mut BSTR, pVal: *mut VARIANT, pType: *mut CIMTYPE, plFlavor: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, lFlags, strName, pVal, pType, plFlavor) } // widl C wrapper
#[inline] // gen:6f336c9b6aad
pub unsafe fn IWbemClassObject_NextMethod(This: *mut IWbemClassObject, lFlags: LONG, pstrName: *mut BSTR, ppInSignature: *mut *mut IWbemClassObject, ppOutSignature: *mut *mut IWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).NextMethod.unwrap_unchecked())(This, lFlags, pstrName, ppInSignature, ppOutSignature) } // widl C wrapper
#[inline] // gen:4e1d94f7c552
pub unsafe fn IWbemClassObject_Release(This: *mut IWbemClassObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0279b7c07efd
pub unsafe fn IWbemLocator_ConnectServer(This: *mut IWbemLocator, strNetworkResource: BSTR, strUser: BSTR, strPassword: BSTR, strLocale: BSTR, lSecurityFlags: LONG, strAuthority: BSTR, pCtx: *mut IWbemContext, ppNamespace: *mut *mut IWbemServices) -> HRESULT { ((*(*This).lpVtbl).ConnectServer.unwrap_unchecked())(This, strNetworkResource, strUser, strPassword, strLocale, lSecurityFlags, strAuthority, pCtx, ppNamespace) } // widl C wrapper
#[inline] // gen:0134d766cd98
pub unsafe fn IWbemLocator_Release(This: *mut IWbemLocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:44cb00b52b0a
pub unsafe fn IWbemPath_GetServer(This: *mut IWbemPath, puNameBufLength: *mut ULONG, pName: LPWSTR) -> HRESULT { ((*(*This).lpVtbl).GetServer.unwrap_unchecked())(This, puNameBufLength, pName) } // widl C wrapper
#[inline] // gen:307202e054bb
pub unsafe fn IWbemPath_GetText(This: *mut IWbemPath, lFlags: LONG, puBuffLength: *mut ULONG, pszText: LPWSTR) -> HRESULT { ((*(*This).lpVtbl).GetText.unwrap_unchecked())(This, lFlags, puBuffLength, pszText) } // widl C wrapper
#[inline] // gen:d228c2aa6146
pub unsafe fn IWbemPath_Release(This: *mut IWbemPath) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f3a75042fb7d
pub unsafe fn IWbemPath_SetText(This: *mut IWbemPath, uMode: ULONG, pszPath: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetText.unwrap_unchecked())(This, uMode, pszPath) } // widl C wrapper
#[inline] // gen:4664015d6755
pub unsafe fn IWbemServices_AddRef(This: *mut IWbemServices) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e0f55e7d87c7
pub unsafe fn IWbemServices_ExecQuery(This: *mut IWbemServices, strQueryLanguage: BSTR, strQuery: BSTR, lFlags: LONG, pCtx: *mut IWbemContext, ppEnum: *mut *mut IEnumWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).ExecQuery.unwrap_unchecked())(This, strQueryLanguage, strQuery, lFlags, pCtx, ppEnum) } // widl C wrapper
#[inline] // gen:a9fbe77bf3af
pub unsafe fn IWbemServices_GetObject(This: *mut IWbemServices, strObjectPath: BSTR, lFlags: LONG, pCtx: *mut IWbemContext, ppObject: *mut *mut IWbemClassObject, ppCallResult: *mut *mut IWbemCallResult) -> HRESULT { ((*(*This).lpVtbl).GetObject.unwrap_unchecked())(This, strObjectPath, lFlags, pCtx, ppObject, ppCallResult) } // widl C wrapper
#[inline] // gen:899bf66b42b0
pub unsafe fn IWbemServices_Release(This: *mut IWbemServices) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub const MK_E_SYNTAX: HRESULT = ((0x800401E4u32) as HRESULT); // gen:6cdf4aa23f4b
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{V_DISPATCH, V_I4, V_VT};
// ==== end SDK header macros ====
