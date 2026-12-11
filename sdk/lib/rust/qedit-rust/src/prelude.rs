//! qedit-rust prelude — the single import surface the translated modules use.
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
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const PINDIR_INPUT: _PinDirection = _PinDirection_PINDIR_INPUT; // island enum // gen:2902775cbcf7
pub const PINDIR_OUTPUT: _PinDirection = _PinDirection_PINDIR_OUTPUT; // island enum // gen:2fd95f9ee6ea
pub const State_Running: _FilterState = _FilterState_State_Running; // island enum // gen:2413622763d1
pub const TIMELINE_MAJOR_TYPE_COMPOSITE: __WIDL_qedit_generated_name_0000002F = __WIDL_qedit_generated_name_0000002F_TIMELINE_MAJOR_TYPE_COMPOSITE; // island enum // gen:486bb9a812cd
pub const TIMELINE_MAJOR_TYPE_EFFECT: __WIDL_qedit_generated_name_0000002F = __WIDL_qedit_generated_name_0000002F_TIMELINE_MAJOR_TYPE_EFFECT; // island enum // gen:8862e721a825
pub const TIMELINE_MAJOR_TYPE_GROUP: __WIDL_qedit_generated_name_0000002F = __WIDL_qedit_generated_name_0000002F_TIMELINE_MAJOR_TYPE_GROUP; // island enum // gen:fb757982f781
pub const TIMELINE_MAJOR_TYPE_SOURCE: __WIDL_qedit_generated_name_0000002F = __WIDL_qedit_generated_name_0000002F_TIMELINE_MAJOR_TYPE_SOURCE; // island enum // gen:2a644a1993e1
pub const TIMELINE_MAJOR_TYPE_TRACK: __WIDL_qedit_generated_name_0000002F = __WIDL_qedit_generated_name_0000002F_TIMELINE_MAJOR_TYPE_TRACK; // island enum // gen:0f73b3e20c26
pub const TIMELINE_MAJOR_TYPE_TRANSITION: __WIDL_qedit_generated_name_0000002F = __WIDL_qedit_generated_name_0000002F_TIMELINE_MAJOR_TYPE_TRANSITION; // island enum // gen:5b07358fb09a
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn strmbase_dump_media_type(mt: *const AM_MEDIA_TYPE); // quartz-rust/src/prelude.rs // gen:9f1ebbaa1a0d
    pub fn strmbase_release_typelibs(); // evr-rust/src/prelude.rs // gen:44808a479f6f
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub fn wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:868ab359eed4
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CopyMediaType(dest: *mut AM_MEDIA_TYPE, src: *const AM_MEDIA_TYPE) -> HRESULT; // strmbase-rust/src/strmbase/mediatype.rs // gen:9c933841c3b5
    pub fn DeleteMediaType(pMediaType: *mut AM_MEDIA_TYPE); // quartz-rust/src/prelude.rs // gen:3dd5c51995c3
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FreeMediaType(pMediaType: *mut AM_MEDIA_TYPE); // quartz-rust/src/prelude.rs // gen:bcddae8e537d
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::qedit::mediadet::media_detector_create;
pub use crate::qedit::nullrenderer::null_renderer_create;
pub use crate::qedit::samplegrabber::sample_grabber_create;
pub use crate::qedit::timeline::timeline_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_register_resources_new() -> HRESULT; // main.c
    pub fn __wine_unregister_resources_new() -> HRESULT; // main.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // main.c
    pub fn strmbase_filter_cleanup(filter: *mut strmbase_filter); // samplegrabber.c
    pub fn strmbase_filter_init(
        filter: *mut strmbase_filter,
        outer: *mut IUnknown,
        clsid: *const CLSID,
        func_table: *const strmbase_filter_ops,
    ); // samplegrabber.c
    pub fn strmbase_passthrough_cleanup(passthrough: *mut strmbase_passthrough); // samplegrabber.c
    pub fn strmbase_passthrough_init(passthrough: *mut strmbase_passthrough, outer: *mut IUnknown); // samplegrabber.c
    pub fn strmbase_renderer_cleanup(filter: *mut strmbase_renderer); // nullrenderer.c
    pub fn strmbase_renderer_init(
        filter: *mut strmbase_renderer,
        outer: *mut IUnknown,
        clsid: *const CLSID,
        sink_name: *const WCHAR,
        ops: *const strmbase_renderer_ops,
    ); // nullrenderer.c
    pub fn strmbase_sink_cleanup(pin: *mut strmbase_sink); // samplegrabber.c
    pub fn strmbase_sink_init(
        pin: *mut strmbase_sink,
        filter: *mut strmbase_filter,
        name: *const WCHAR,
        ops: *const strmbase_sink_ops,
        allocator: *mut IMemAllocator,
    ); // samplegrabber.c
    pub fn strmbase_source_cleanup(pin: *mut strmbase_source); // samplegrabber.c
    pub fn strmbase_source_init(
        pin: *mut strmbase_source,
        filter: *mut strmbase_filter,
        name: *const WCHAR,
        func_table: *const strmbase_source_ops,
    ); // samplegrabber.c
}
extern "system" {
    pub fn BaseOutputPinImpl_AttemptConnection(
        pin: *mut strmbase_source,
        peer: *mut IPin,
        mt: *const AM_MEDIA_TYPE,
    ) -> HRESULT; // samplegrabber.c
}
pub use crate::prelude::__wine_register_resources_new as __wine_register_resources; // sdk alias
pub use crate::prelude::__wine_unregister_resources_new as __wine_unregister_resources; // sdk alias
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
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:8f0dd8e23bad
pub unsafe fn IAMTimelineObj_AddRef(This: *mut IAMTimelineObj) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:53c1e045a65e
pub unsafe fn IAMTimelineObj_QueryInterface(This: *mut IAMTimelineObj, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:3c203a947ab5
pub unsafe fn IAMTimelineObj_Release(This: *mut IAMTimelineObj) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fd176083aab
pub unsafe fn IBaseFilter_AddRef(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:58943aad6c87
pub unsafe fn IBaseFilter_EnumPins(This: *mut IBaseFilter, ppEnum: *mut *mut IEnumPins) -> HRESULT { ((*(*This).lpVtbl).EnumPins.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:cf9c7cfd4955
pub unsafe fn IBaseFilter_Release(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e1d275be3439
pub unsafe fn IEnumMediaTypes_Next(This: *mut IEnumMediaTypes, cMediaTypes: ULONG, ppMediaTypes: *mut *mut AM_MEDIA_TYPE, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cMediaTypes, ppMediaTypes, pcFetched) } // widl C wrapper
#[inline] // gen:c7c483144e7f
pub unsafe fn IEnumMediaTypes_Release(This: *mut IEnumMediaTypes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:464c9affa59a
pub unsafe fn IEnumMediaTypes_Skip(This: *mut IEnumMediaTypes, cMediaTypes: ULONG) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, cMediaTypes) } // widl C wrapper
#[inline] // gen:d698f3022267
pub unsafe fn IEnumMoniker_Next(This: *mut IEnumMoniker, celt: ULONG, rgelt: *mut *mut IMoniker, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:a81ab1aa6edb
pub unsafe fn IEnumMoniker_Release(This: *mut IEnumMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1f1f5561228
pub unsafe fn IEnumPins_Next(This: *mut IEnumPins, cPins: ULONG, ppPins: *mut *mut IPin, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cPins, ppPins, pcFetched) } // widl C wrapper
#[inline] // gen:7778fa45b19f
pub unsafe fn IEnumPins_Release(This: *mut IEnumPins) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b9a40a42bb29
pub unsafe fn IFilterGraph2_ReconnectEx(This: *mut IFilterGraph2, ppin: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ReconnectEx.unwrap_unchecked())(This, ppin, pmt) } // widl C wrapper
#[inline] // gen:d2d4d8c68be7
pub unsafe fn IFilterGraph2_Release(This: *mut IFilterGraph2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:761d063f076e
pub unsafe fn IFilterGraph_QueryInterface(This: *mut IFilterGraph, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b10f879c5f80
pub unsafe fn IFilterMapper2_EnumMatchingFilters(This: *mut IFilterMapper2, ppEnum: *mut *mut IEnumMoniker, dwFlags: DWORD, bExactMatch: BOOL, dwMerit: DWORD, bInputNeeded: BOOL, cInputTypes: DWORD, pInputTypes: *const GUID, pMedIn: *const REGPINMEDIUM, pPinCategoryIn: *const CLSID, bRender: BOOL, bOutputNeeded: BOOL, cOutputTypes: DWORD, pOutputTypes: *const GUID, pMedOut: *const REGPINMEDIUM, pPinCategoryOut: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).EnumMatchingFilters.unwrap_unchecked())(This, ppEnum, dwFlags, bExactMatch, dwMerit, bInputNeeded, cInputTypes, pInputTypes, pMedIn, pPinCategoryIn, bRender, bOutputNeeded, cOutputTypes, pOutputTypes, pMedOut, pPinCategoryOut) } // widl C wrapper
#[inline] // gen:3edf64f19bd7
pub unsafe fn IFilterMapper2_RegisterFilter(This: *mut IFilterMapper2, clsidFilter: *const CLSID, Name: LPCWSTR, ppMoniker: *mut *mut IMoniker, pclsidCategory: *const CLSID, szInstance: LPCOLESTR, prf2: *const REGFILTER2) -> HRESULT { ((*(*This).lpVtbl).RegisterFilter.unwrap_unchecked())(This, clsidFilter, Name, ppMoniker, pclsidCategory, szInstance, prf2) } // widl C wrapper
#[inline] // gen:24265bd162a3
pub unsafe fn IFilterMapper2_Release(This: *mut IFilterMapper2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1a7ecd92b0d
pub unsafe fn IFilterMapper2_UnregisterFilter(This: *mut IFilterMapper2, pclsidCategory: *const CLSID, szInstance: LPCOLESTR, Filter: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).UnregisterFilter.unwrap_unchecked())(This, pclsidCategory, szInstance, Filter) } // widl C wrapper
#[inline] // gen:af7522f52663
pub unsafe fn IGraphBuilder_AddFilter(This: *mut IGraphBuilder, pFilter: *mut IBaseFilter, pName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).AddFilter.unwrap_unchecked())(This, pFilter, pName) } // widl C wrapper
#[inline] // gen:c0c7dc94a49b
pub unsafe fn IGraphBuilder_AddSourceFilter(This: *mut IGraphBuilder, lpcwstrFileName: LPCWSTR, lpcwstrFilterName: LPCWSTR, ppFilter: *mut *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).AddSourceFilter.unwrap_unchecked())(This, lpcwstrFileName, lpcwstrFilterName, ppFilter) } // widl C wrapper
#[inline] // gen:7d16d9427de2
pub unsafe fn IGraphBuilder_Release(This: *mut IGraphBuilder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6091b2749cc4
pub unsafe fn IGraphBuilder_RemoveFilter(This: *mut IGraphBuilder, pFilter: *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).RemoveFilter.unwrap_unchecked())(This, pFilter) } // widl C wrapper
#[inline] // gen:d678b4f3eb14
pub unsafe fn IMediaDet_get_StreamMediaType(This: *mut IMediaDet, pVal: *mut AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).get_StreamMediaType.unwrap_unchecked())(This, pVal) } // widl C wrapper
#[inline] // gen:6d864687ef91
pub unsafe fn IMediaDet_get_StreamType(This: *mut IMediaDet, pVal: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).get_StreamType.unwrap_unchecked())(This, pVal) } // widl C wrapper
#[inline] // gen:ec8f29fe90ec
pub unsafe fn IMediaDet_put_CurrentStream(This: *mut IMediaDet, newVal: LONG) -> HRESULT { ((*(*This).lpVtbl).put_CurrentStream.unwrap_unchecked())(This, newVal) } // widl C wrapper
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
#[inline] // gen:a1cd0419d8b3
pub unsafe fn IMediaSeeking_Release(This: *mut IMediaSeeking) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c7d906687c86
pub unsafe fn IMemAllocator_AddRef(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7211da6f6c74
pub unsafe fn IMemAllocator_Release(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:55aec7c9e97d
pub unsafe fn IMemInputPin_GetAllocatorRequirements(This: *mut IMemInputPin, pProps: *mut ALLOCATOR_PROPERTIES) -> HRESULT { ((*(*This).lpVtbl).GetAllocatorRequirements.unwrap_unchecked())(This, pProps) } // widl C wrapper
#[inline] // gen:c4371a4b6fdb
pub unsafe fn IMemInputPin_Receive(This: *mut IMemInputPin, pSample: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).Receive.unwrap_unchecked())(This, pSample) } // widl C wrapper
#[inline] // gen:6d547280c998
pub unsafe fn IMemInputPin_ReceiveCanBlock(This: *mut IMemInputPin) -> HRESULT { ((*(*This).lpVtbl).ReceiveCanBlock.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5a66810e9788
pub unsafe fn IMemInputPin_ReceiveMultiple(This: *mut IMemInputPin, pSamples: *mut *mut IMediaSample, nSamples: LONG, nSamplesProcessed: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).ReceiveMultiple.unwrap_unchecked())(This, pSamples, nSamples, nSamplesProcessed) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c21039cb289d
pub unsafe fn IPin_AddRef(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4986722facd4
pub unsafe fn IPin_Connect(This: *mut IPin, pReceivePin: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).Connect.unwrap_unchecked())(This, pReceivePin, pmt) } // widl C wrapper
#[inline] // gen:61311070fc22
pub unsafe fn IPin_EndOfStream(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).EndOfStream.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f234ece8668
pub unsafe fn IPin_EnumMediaTypes(This: *mut IPin, ppEnum: *mut *mut IEnumMediaTypes) -> HRESULT { ((*(*This).lpVtbl).EnumMediaTypes.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:1876dda2ab9d
pub unsafe fn IPin_QueryAccept(This: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).QueryAccept.unwrap_unchecked())(This, pmt) } // widl C wrapper
#[inline] // gen:2040501a8c37
pub unsafe fn IPin_QueryDirection(This: *mut IPin, pPinDir: *mut PIN_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).QueryDirection.unwrap_unchecked())(This, pPinDir) } // widl C wrapper
#[inline] // gen:9c1e5b15e80e
pub unsafe fn IPin_QueryInterface(This: *mut IPin, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:dbbb41c5d551
pub unsafe fn IPin_Release(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fc8c1efeb41
pub unsafe fn IPropertyBag_Read(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pszPropName, pVar, pErrorLog) } // widl C wrapper
#[inline] // gen:649f7e739631
pub unsafe fn IPropertyBag_Release(This: *mut IPropertyBag) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:888a5a966d46
pub unsafe fn ISampleGrabberCB_AddRef(This: *mut ISampleGrabberCB) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9f5576d50b44
pub unsafe fn ISampleGrabberCB_BufferCB(This: *mut ISampleGrabberCB, SampleTime: f64, pBuffer: *mut BYTE, BufferLen: LONG) -> HRESULT { ((*(*This).lpVtbl).BufferCB.unwrap_unchecked())(This, SampleTime, pBuffer, BufferLen) } // widl C wrapper
#[inline] // gen:a7574246a49b
pub unsafe fn ISampleGrabberCB_Release(This: *mut ISampleGrabberCB) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a6818cb5d358
pub unsafe fn ISampleGrabberCB_SampleCB(This: *mut ISampleGrabberCB, SampleTime: f64, pSample: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).SampleCB.unwrap_unchecked())(This, SampleTime, pSample) } // widl C wrapper
#[inline] // gen:81bca1b2b876
pub unsafe fn ISeekingPassThru_Init(This: *mut ISeekingPassThru, bSupportRendering: BOOL, pPin: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, bSupportRendering, pPin) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VFW_E_INVALIDMEDIATYPE: HRESULT = ((0x80040200u32) as HRESULT); // gen:b6c0db19d55e
pub const VFW_E_NOT_CONNECTED: HRESULT = ((0x80040209u32) as HRESULT); // gen:6f0710f9a94d
pub const VFW_E_NO_ALLOCATOR: HRESULT = ((0x8004020Au32) as HRESULT); // gen:bad36a564433
pub const VFW_E_WRONG_STATE: HRESULT = ((0x80040227u32) as HRESULT); // gen:52d1a15b3ca5
pub const VFW_S_NO_MORE_ITEMS: HRESULT = ((0x00040103) as HRESULT); // gen:acb1e74c7aec
pub use crate::{IsEqualIID, V_BSTR, V_VT};
// ==== end SDK header macros ====
