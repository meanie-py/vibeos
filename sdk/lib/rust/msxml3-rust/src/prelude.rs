//! msxml3-rust prelude — the single import surface the translated modules use.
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
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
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

// ================= libxml2 per-thread globals =================================================
// xmlversion.h defines LIBXML_THREAD_ENABLED, so xmlexports.h makes every XML_OP global an
// accessor: `xmlFree` is `(*__xmlFree())`, a per-thread slot holding the function pointer
// (XML_DECLARE_GLOBAL / XML_GLOBAL_MACRO). bindgen sees neither the macro nor, since nothing
// allowlists them, the accessors. Calling through an empty slot faults in the C, and does
// here too: `unwrap_unchecked`, as the widl wrappers do.
pub type xmlMallocFunc_ = Option<unsafe extern "C" fn(size: usize) -> *mut c_void>;
extern "C" {
    pub fn __xmlFree() -> *mut xmlFreeFunc;
    pub fn __xmlMalloc() -> *mut xmlMallocFunc_;
    pub fn __xmlTreeIndentString() -> *mut *const c_char;
}
#[inline(always)]
pub unsafe fn xmlFree(mem: *mut c_void) {
    ((*__xmlFree()).unwrap_unchecked())(mem)
}
#[inline(always)]
pub unsafe fn xmlMalloc(size: usize) -> *mut c_void {
    ((*__xmlMalloc()).unwrap_unchecked())(size)
}

// xpathInternals.h `xmlXPathSetArityError(ctxt)` is xmlXPathSetError: a STATEMENT macro that
// reports through xmlXPatherror with the caller's __FILE__/__LINE__, then latches ctxt->error.
// `port macros` refuses it (the __FILE__ literal), so it is ported here, as a macro so the
// file and line stay the caller's.
#[macro_export] macro_rules! xmlXPathSetArityError {
    ($ctxt:expr $(,)?) => {{
        let __ctxt: xmlXPathParserContextPtr = $ctxt;
        xmlXPatherror(
            __ctxt,
            concat!(file!(), "\0").as_ptr() as *const c_char,
            line!() as c_int,
            XPATH_INVALID_ARITY as c_int,
        );
        if !__ctxt.is_null() {
            (*__ctxt).error = XPATH_INVALID_ARITY as c_int;
        }
    }};
}
pub use crate::xmlXPathSetArityError;

// Windows' va_list is a `char *` on every target, so this declares on stable (msiexec's copy).
extern "C" {
    pub fn vsnprintf(buf: *mut c_char, count: usize, format: *const c_char, args: va_list) -> c_int;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const BINDF_ASYNCHRONOUS: i32 = 1; // clang, httprequest.c
pub const BINDF_GETNEWESTVERSION: i32 = 0x10; // clang, bsc.c
pub const BINDF_PRAGMA_NO_CACHE: i32 = 0x2000; // clang, bsc.c
pub const BINDF_PULLDATA: i32 = 0x80; // clang, bsc.c
pub const BINDF_RESYNCHRONIZE: i32 = 0x200; // clang, bsc.c
pub const BINDVERB_CUSTOM: i32 = 3; // clang, httprequest.c
pub const BINDVERB_GET: i32 = 0; // clang, httprequest.c
pub const BINDVERB_POST: i32 = 1; // clang, httprequest.c
pub const BINDVERB_PUT: i32 = 2; // clang, httprequest.c
pub const BSCF_FIRSTDATANOTIFICATION: i32 = 1; // clang, xmlview.c
pub const BSCF_LASTDATANOTIFICATION: i32 = 4; // clang, xmlview.c
pub const VT_ARRAY: i32 = 0x2000; // clang, domdoc.c
pub const VT_BSTR: i32 = 8; // clang, domdoc.c
pub const VT_BYREF: i32 = 0x4000; // clang, domdoc.c
pub const VT_DISPATCH: i32 = 9; // clang, domdoc.c
pub const VT_EMPTY: i32 = 0; // clang, domdoc.c
pub const VT_ERROR: i32 = 0xA; // clang, httprequest.c
pub const VT_NULL: i32 = 1; // clang, domdoc.c
pub const VT_UI1: i32 = 0x11; // clang, domdoc.c
pub const VT_UNKNOWN: i32 = 0xD; // clang, domdoc.c
pub const VT_INT: i32 = 22; // wtypes.h VARENUM; node.c (11.23) switches on it
pub const XMLPARSER_IDLE: i32 = 0; // clang, xmlparser.c
pub const XML_E_BADCHARINSTRING: u32 = 0xC00CE506; // clang, pi.c
pub const XML_E_MISSINGEQUALS: u32 = 0xC00CE501; // clang, pi.c
pub const XML_E_MISSINGNAME: u32 = 0xC00CE583; // clang, pi.c
pub const XML_E_MISSINGQUOTE: u32 = 0xC00CE502; // clang, pi.c
pub const XML_E_UNEXPECTED_ATTRIBUTE: u32 = 0xC00CE56C; // clang, pi.c
pub const XML_E_XMLDECLSYNTAX: u32 = 0xC00CE507; // clang, pi.c
// ==== end port facts ====

// ==== port variadic: C-variadic entry points, trampolines in the module's rust_varargs_shim.c (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn domdoc__validate_error(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn domdoc__validate_warning(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn libxmlFatalError(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn parser_error(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn parser_warning(ctx: *mut core::ffi::c_void, msg: *const core::ffi::c_char, ...);
    pub fn sax_error(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn sax_warning(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn schema__validate_error(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
    pub fn schema__validate_warning(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ...);
}
// ==== end port variadic ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const BINDSTATUS_BEGINDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA; // island enum // gen:95158e908733
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CONNECT_E_CANNOTCONNECT: i32 = 0x80040202_u32 as i32; // msctf-rust/src/prelude.rs // gen:515ff15e9ddb
pub const CONNECT_E_NOCONNECTION: i32 = 0x80040200_u32 as i32; // msctf-rust/src/prelude.rs // gen:b05c675ad2b9
pub const DT_BIN_BASE64: _XDR_DT = _XDR_DT_DT_BIN_BASE64; // island enum // gen:e4881c33eb5b
pub const DT_BIN_HEX: _XDR_DT = _XDR_DT_DT_BIN_HEX; // island enum // gen:f6a27d3cb468
pub const DT_BOOLEAN: _XDR_DT = _XDR_DT_DT_BOOLEAN; // island enum // gen:56fbd4209cc7
pub const DT_CHAR: _XDR_DT = _XDR_DT_DT_CHAR; // island enum // gen:919c5a3e4dd0
pub const DT_DATE: _XDR_DT = _XDR_DT_DT_DATE; // island enum // gen:34871275e8f4
pub const DT_DATETIME: _XDR_DT = _XDR_DT_DT_DATETIME; // island enum // gen:bf30a04a05a9
pub const DT_DATETIME_TZ: _XDR_DT = _XDR_DT_DT_DATETIME_TZ; // island enum // gen:cab65dacdb48
pub const DT_DATE_TZ: _XDR_DT = _XDR_DT_DT_DATE_TZ; // island enum // gen:2ac00c54dd48
pub const DT_ENTITIES: _XDR_DT = _XDR_DT_DT_ENTITIES; // island enum // gen:c36b1586fdda
pub const DT_ENTITY: _XDR_DT = _XDR_DT_DT_ENTITY; // island enum // gen:3cbce9a2596d
pub const DT_ENUMERATION: _XDR_DT = _XDR_DT_DT_ENUMERATION; // island enum // gen:b9012087f08d
pub const DT_FIXED_14_4: _XDR_DT = _XDR_DT_DT_FIXED_14_4; // island enum // gen:e66379af9e49
pub const DT_FLOAT: _XDR_DT = _XDR_DT_DT_FLOAT; // island enum // gen:be377a222077
pub const DT_I1: _XDR_DT = _XDR_DT_DT_I1; // island enum // gen:873fa0c4779b
pub const DT_I2: _XDR_DT = _XDR_DT_DT_I2; // island enum // gen:0ce8ac0b19d7
pub const DT_I4: _XDR_DT = _XDR_DT_DT_I4; // island enum // gen:cc2782e183af
pub const DT_I8: _XDR_DT = _XDR_DT_DT_I8; // island enum // gen:1f5edeaf4bae
pub const DT_ID: _XDR_DT = _XDR_DT_DT_ID; // island enum // gen:d9cadbc052cd
pub const DT_IDREF: _XDR_DT = _XDR_DT_DT_IDREF; // island enum // gen:11fc9ef71143
pub const DT_IDREFS: _XDR_DT = _XDR_DT_DT_IDREFS; // island enum // gen:480514411eee
pub const DT_INT: _XDR_DT = _XDR_DT_DT_INT; // island enum // gen:dc1dbeac0e43
pub const DT_INVALID: _XDR_DT = _XDR_DT_DT_INVALID; // island enum // gen:74a12aeb6a5f
pub const DT_NMTOKEN: _XDR_DT = _XDR_DT_DT_NMTOKEN; // island enum // gen:ff9a19852a71
pub const DT_NMTOKENS: _XDR_DT = _XDR_DT_DT_NMTOKENS; // island enum // gen:6ff954d95dd4
pub const DT_NOTATION: _XDR_DT = _XDR_DT_DT_NOTATION; // island enum // gen:9162accfc38f
pub const DT_NUMBER: _XDR_DT = _XDR_DT_DT_NUMBER; // island enum // gen:e396b9bcbc5f
pub const DT_R4: _XDR_DT = _XDR_DT_DT_R4; // island enum // gen:a9c42a2c9086
pub const DT_R8: _XDR_DT = _XDR_DT_DT_R8; // island enum // gen:bb5f92e11afe
pub const DT_STRING: _XDR_DT = _XDR_DT_DT_STRING; // island enum // gen:affcea7de4ba
pub const DT_TIME: _XDR_DT = _XDR_DT_DT_TIME; // island enum // gen:edffba81b17b
pub const DT_TIME_TZ: _XDR_DT = _XDR_DT_DT_TIME_TZ; // island enum // gen:8daf66a5390b
pub const DT_UI1: _XDR_DT = _XDR_DT_DT_UI1; // island enum // gen:55c7da37cfda
pub const DT_UI2: _XDR_DT = _XDR_DT_DT_UI2; // island enum // gen:91817bb75ae9
pub const DT_UI4: _XDR_DT = _XDR_DT_DT_UI4; // island enum // gen:8e92d8b67d9f
pub const DT_UI8: _XDR_DT = _XDR_DT_DT_UI8; // island enum // gen:790399ab0344
pub const DT_URI: _XDR_DT = _XDR_DT_DT_URI; // island enum // gen:ccba20284ea9
pub const DT_UUID: _XDR_DT = _XDR_DT_DT_UUID; // island enum // gen:2f5a5945d6fa
pub const IMXAttributes_tid: tid_t = tid_t_IMXAttributes_tid; // island enum // gen:dc7f660924e7
pub const IMXWriter_tid: tid_t = tid_t_IMXWriter_tid; // island enum // gen:fa84cf3671cd
pub const INTERNET_MAX_URL_LENGTH: u32 = 0x824; // dwnl-rust/src/prelude.rs // gen:ffc595ff5afa
pub const INTERNET_SCHEME_UNKNOWN: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_UNKNOWN; // island enum // gen:dc055992d826
pub const INVOKE_PROPERTYGET: tagINVOKEKIND = tagINVOKEKIND_INVOKE_PROPERTYGET; // island enum // gen:e24d2cc0647f
pub const IServerXMLHTTPRequest_tid: tid_t = tid_t_IServerXMLHTTPRequest_tid; // island enum // gen:70c566f38510
pub const IVBMXNamespaceManager_tid: tid_t = tid_t_IVBMXNamespaceManager_tid; // island enum // gen:880d8c33a74a
pub const IVBSAXAttributes_tid: tid_t = tid_t_IVBSAXAttributes_tid; // island enum // gen:431f4211c334
pub const IVBSAXLocator_tid: tid_t = tid_t_IVBSAXLocator_tid; // island enum // gen:0fcfb2ee67ec
pub const IVBSAXXMLReader_tid: tid_t = tid_t_IVBSAXXMLReader_tid; // island enum // gen:ee1750fddad5
pub const IXMLDOMAttribute_tid: tid_t = tid_t_IXMLDOMAttribute_tid; // island enum // gen:97a5bece5582
pub const IXMLDOMCDATASection_tid: tid_t = tid_t_IXMLDOMCDATASection_tid; // island enum // gen:785fa9acd569
pub const IXMLDOMComment_tid: tid_t = tid_t_IXMLDOMComment_tid; // island enum // gen:ec3bbf619409
pub const IXMLDOMDocument2_tid: tid_t = tid_t_IXMLDOMDocument2_tid; // island enum // gen:85a865a4f566
pub const IXMLDOMDocument3_tid: tid_t = tid_t_IXMLDOMDocument3_tid; // island enum // gen:b271d2c19a28
pub const IXMLDOMDocumentFragment_tid: tid_t = tid_t_IXMLDOMDocumentFragment_tid; // island enum // gen:7e0e516e2174
pub const IXMLDOMDocumentType_tid: tid_t = tid_t_IXMLDOMDocumentType_tid; // island enum // gen:eec3ed8297a4
pub const IXMLDOMDocument_tid: tid_t = tid_t_IXMLDOMDocument_tid; // island enum // gen:ce093e4ac0ee
pub const IXMLDOMElement_tid: tid_t = tid_t_IXMLDOMElement_tid; // island enum // gen:e2c6240ce9f2
pub const IXMLDOMEntityReference_tid: tid_t = tid_t_IXMLDOMEntityReference_tid; // island enum // gen:e8974f64d3e4
pub const IXMLDOMImplementation_tid: tid_t = tid_t_IXMLDOMImplementation_tid; // island enum // gen:6dcaeb057308
pub const IXMLDOMNamedNodeMap_tid: tid_t = tid_t_IXMLDOMNamedNodeMap_tid; // island enum // gen:9ab26c42ea52
pub const IXMLDOMNodeList_tid: tid_t = tid_t_IXMLDOMNodeList_tid; // island enum // gen:22ef988b6b50
pub const IXMLDOMNode_tid: tid_t = tid_t_IXMLDOMNode_tid; // island enum // gen:5cb652da5144
pub const IXMLDOMParseError2_tid: tid_t = tid_t_IXMLDOMParseError2_tid; // island enum // gen:18fa0b3f735f
pub const IXMLDOMProcessingInstruction_tid: tid_t = tid_t_IXMLDOMProcessingInstruction_tid; // island enum // gen:7bf53c8c1027
pub const IXMLDOMSchemaCollection2_tid: tid_t = tid_t_IXMLDOMSchemaCollection2_tid; // island enum // gen:e2da13f36dd8
pub const IXMLDOMSchemaCollection_tid: tid_t = tid_t_IXMLDOMSchemaCollection_tid; // island enum // gen:8bba0ad1d83c
pub const IXMLDOMSelection_tid: tid_t = tid_t_IXMLDOMSelection_tid; // island enum // gen:58ca69a42171
pub const IXMLDOMText_tid: tid_t = tid_t_IXMLDOMText_tid; // island enum // gen:79a39a7f5c3e
pub const IXMLDocument_tid: tid_t = tid_t_IXMLDocument_tid; // island enum // gen:88ab39d630d3
pub const IXMLElement_tid: tid_t = tid_t_IXMLElement_tid; // island enum // gen:11b817b3b82f
pub const IXMLHTTPRequest_tid: tid_t = tid_t_IXMLHTTPRequest_tid; // island enum // gen:d471407211fe
pub const IXSLProcessor_tid: tid_t = tid_t_IXSLProcessor_tid; // island enum // gen:a4d1deceb372
pub const IXSLTemplate_tid: tid_t = tid_t_IXSLTemplate_tid; // island enum // gen:1cd8c7709c7f
pub const MSXML26: MSXML_VERSION = MSXML_VERSION_MSXML26; // island enum // gen:02ca1846e227
pub const MSXML2: MSXML_VERSION = MSXML_VERSION_MSXML2; // island enum // gen:2c0ddee0e3ae
pub const MSXML3: MSXML_VERSION = MSXML_VERSION_MSXML3; // island enum // gen:84eb722ffe8a
pub const MSXML4: MSXML_VERSION = MSXML_VERSION_MSXML4; // island enum // gen:1ed096d9f3b7
pub const MSXML6: MSXML_VERSION = MSXML_VERSION_MSXML6; // island enum // gen:85117e679858
pub const MSXML_DEFAULT: MSXML_VERSION = MSXML_VERSION_MSXML_DEFAULT; // island enum // gen:48d7ad35c629
pub const NODE_ATTRIBUTE: tagDOMNodeType = tagDOMNodeType_NODE_ATTRIBUTE; // island enum // gen:ca8042935cf0
pub const NODE_CDATA_SECTION: tagDOMNodeType = tagDOMNodeType_NODE_CDATA_SECTION; // island enum // gen:4b4e4d224b89
pub const NODE_COMMENT: tagDOMNodeType = tagDOMNodeType_NODE_COMMENT; // island enum // gen:01ce990687bc
pub const NODE_DOCUMENT: tagDOMNodeType = tagDOMNodeType_NODE_DOCUMENT; // island enum // gen:3cdefcfb043f
pub const NODE_DOCUMENT_FRAGMENT: tagDOMNodeType = tagDOMNodeType_NODE_DOCUMENT_FRAGMENT; // island enum // gen:d07d4da91548
pub const NODE_DOCUMENT_TYPE: tagDOMNodeType = tagDOMNodeType_NODE_DOCUMENT_TYPE; // island enum // gen:dd018db21ed2
pub const NODE_ELEMENT: tagDOMNodeType = tagDOMNodeType_NODE_ELEMENT; // island enum // gen:daf1d84018f4
pub const NODE_ENTITY: tagDOMNodeType = tagDOMNodeType_NODE_ENTITY; // island enum // gen:2231fee4a38d
pub const NODE_ENTITY_REFERENCE: tagDOMNodeType = tagDOMNodeType_NODE_ENTITY_REFERENCE; // island enum // gen:815a89ac15c5
pub const NODE_INVALID: tagDOMNodeType = tagDOMNodeType_NODE_INVALID; // island enum // gen:f90b3defdf6e
pub const NODE_NOTATION: tagDOMNodeType = tagDOMNodeType_NODE_NOTATION; // island enum // gen:94654cefc8ef
pub const NODE_PROCESSING_INSTRUCTION: tagDOMNodeType = tagDOMNodeType_NODE_PROCESSING_INSTRUCTION; // island enum // gen:80a59d648349
pub const NODE_TEXT: tagDOMNodeType = tagDOMNodeType_NODE_TEXT; // island enum // gen:a056887d068d
pub const NULL_tid: tid_t = tid_t_NULL_tid; // island enum // gen:598e1bd808eb
pub const READYSTATE_COMPLETE: tagREADYSTATE = tagREADYSTATE_READYSTATE_COMPLETE; // island enum // gen:75b6700c4f79
pub const READYSTATE_INTERACTIVE: tagREADYSTATE = tagREADYSTATE_READYSTATE_INTERACTIVE; // island enum // gen:f9b0bbf84736
pub const READYSTATE_LOADED: tagREADYSTATE = tagREADYSTATE_READYSTATE_LOADED; // island enum // gen:8b5de4e894a6
pub const READYSTATE_LOADING: tagREADYSTATE = tagREADYSTATE_READYSTATE_LOADING; // island enum // gen:0aed7f2aeb01
pub const READYSTATE_UNINITIALIZED: tagREADYSTATE = tagREADYSTATE_READYSTATE_UNINITIALIZED; // island enum // gen:abd36c83a5b8
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const TYMED_HGLOBAL: tagTYMED = tagTYMED_TYMED_HGLOBAL; // island enum // gen:5566862d27f7
pub const TYMED_ISTREAM: tagTYMED = tagTYMED_TYMED_ISTREAM; // island enum // gen:949fee98a491
pub const Uri_PROPERTY_ABSOLUTE_URI: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_ABSOLUTE_URI; // island enum // gen:a88557dd4d1c
pub const VT_BOOL: u16 = 11; // mi-rust/src/sys.rs // gen:4b8e78df36cd
pub const VT_CY: u16 = 6; // oleaut32-rust/src/consts.rs // gen:1ca7e773c168
pub const VT_DATE: DWORD = 7; // cabview-rust/src/prelude.rs // gen:b4ba3c57c58f
pub const VT_I1: u16 = 16; // mi-rust/src/sys.rs // gen:50f4f18f311d
pub const VT_I2: u16 = 2; // mi-rust/src/sys.rs // gen:4a4e8d7858f0
pub const VT_I4: DWORD = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VT_I8: DWORD = 0x14; // mf-rust/src/prelude.rs // gen:baecb5acacd9
pub const VT_R4: u16 = 4; // mf-rust/src/prelude.rs // gen:367a677abac8
pub const VT_R8: i32 = 5; // mfplat-rust/src/prelude.rs // gen:1e9bd0c8b011
pub const VT_UI2: u16 = 18; // mi-rust/src/sys.rs // gen:bb1a71c9c9ae
pub const VT_UI4: DWORD = 19; // cabview-rust/src/prelude.rs // gen:4447d78cda82
pub const VT_UI8: DWORD = 0x15; // mfplat-rust/src/prelude.rs // gen:0b7fa5163fdf
pub const VT_VARIANT: u16 = 12; // activeds-rust/src/prelude.rs // gen:3d19dd1e00fe
pub const XMLELEMTYPE_COMMENT: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_COMMENT; // island enum // gen:1382fc000fa2
pub const XMLELEMTYPE_DOCUMENT: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_DOCUMENT; // island enum // gen:ae44152e8260
pub const XMLELEMTYPE_DTD: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_DTD; // island enum // gen:7a1c0395e169
pub const XMLELEMTYPE_ELEMENT: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_ELEMENT; // island enum // gen:8f0cd259559a
pub const XMLELEMTYPE_OTHER: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_OTHER; // island enum // gen:3e1a8309f683
pub const XMLELEMTYPE_PI: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_PI; // island enum // gen:ef42a5169897
pub const XMLELEMTYPE_TEXT: tagXMLEMEM_TYPE = tagXMLEMEM_TYPE_XMLELEMTYPE_TEXT; // island enum // gen:f75bf576aa93
pub const XML_ATTRIBUTE_NODE: xmlElementType = xmlElementType_XML_ATTRIBUTE_NODE; // island enum // gen:bf56ef429721
pub const XML_CDATA_SECTION_NODE: xmlElementType = xmlElementType_XML_CDATA_SECTION_NODE; // island enum // gen:fc5651bcbc4d
pub const XML_CHAR_ENCODING_NONE: xmlCharEncoding = xmlCharEncoding_XML_CHAR_ENCODING_NONE; // island enum // gen:c1c9475c75ef
pub const XML_CHAR_ENCODING_UTF16LE: xmlCharEncoding = xmlCharEncoding_XML_CHAR_ENCODING_UTF16LE; // island enum // gen:0e2d6c2bb560
pub const XML_CHAR_ENCODING_UTF8: xmlCharEncoding = xmlCharEncoding_XML_CHAR_ENCODING_UTF8; // island enum // gen:56e24952ed2d
pub const XML_COMMENT_NODE: xmlElementType = xmlElementType_XML_COMMENT_NODE; // island enum // gen:9e8264274bf6
pub const XML_DOCUMENT_FRAG_NODE: xmlElementType = xmlElementType_XML_DOCUMENT_FRAG_NODE; // island enum // gen:1ab44f99193a
pub const XML_DOCUMENT_NODE: xmlElementType = xmlElementType_XML_DOCUMENT_NODE; // island enum // gen:f80c41ad230a
pub const XML_DOCUMENT_TYPE_NODE: xmlElementType = xmlElementType_XML_DOCUMENT_TYPE_NODE; // island enum // gen:d4575b126f0e
pub const XML_DOC_WELLFORMED: xmlDocProperties = xmlDocProperties_XML_DOC_WELLFORMED; // island enum // gen:6eb4bd671683
pub const XML_DTD_NODE: xmlElementType = xmlElementType_XML_DTD_NODE; // island enum // gen:1e37a7844fac
pub const XML_ELEMENT_NODE: xmlElementType = xmlElementType_XML_ELEMENT_NODE; // island enum // gen:036188cc34cd
pub const XML_ENTITY_DECL: xmlElementType = xmlElementType_XML_ENTITY_DECL; // island enum // gen:b5e16593b858
pub const XML_ENTITY_NODE: xmlElementType = xmlElementType_XML_ENTITY_NODE; // island enum // gen:0f6ec71ed446
pub const XML_ENTITY_REF_NODE: xmlElementType = xmlElementType_XML_ENTITY_REF_NODE; // island enum // gen:865a4a44e7ed
pub const XML_ERR_ERROR: xmlErrorLevel = xmlErrorLevel_XML_ERR_ERROR; // island enum // gen:9b141d856b0e
pub const XML_ERR_NONE: xmlErrorLevel = xmlErrorLevel_XML_ERR_NONE; // island enum // gen:81fdba79a795
pub const XML_ERR_OK: xmlParserErrors = xmlParserErrors_XML_ERR_OK; // island enum // gen:e6df24a60ae8
pub const XML_ERR_WARNING: xmlErrorLevel = xmlErrorLevel_XML_ERR_WARNING; // island enum // gen:b1c421d4cca5
pub const XML_HTML_DOCUMENT_NODE: xmlElementType = xmlElementType_XML_HTML_DOCUMENT_NODE; // island enum // gen:b5b7477d3495
pub const XML_NAMESPACE_DECL: xmlElementType = xmlElementType_XML_NAMESPACE_DECL; // island enum // gen:3a3a3b68132f
pub const XML_NOTATION_NODE: xmlElementType = xmlElementType_XML_NOTATION_NODE; // island enum // gen:43ac1f26b3a3
pub const XML_PARSE_NOBLANKS: xmlParserOption = xmlParserOption_XML_PARSE_NOBLANKS; // island enum // gen:c02ccbf0f768
pub const XML_PARSE_NOERROR: xmlParserOption = xmlParserOption_XML_PARSE_NOERROR; // island enum // gen:0ca4153f1158
pub const XML_PARSE_NOWARNING: xmlParserOption = xmlParserOption_XML_PARSE_NOWARNING; // island enum // gen:ca8f34b1acc8
pub const XML_PI_NODE: xmlElementType = xmlElementType_XML_PI_NODE; // island enum // gen:b1e32324b749
pub const XML_SAVE_FORMAT: xmlSaveOption = xmlSaveOption_XML_SAVE_FORMAT; // island enum // gen:a4bb5b845bde
pub const XML_SAVE_NO_DECL: xmlSaveOption = xmlSaveOption_XML_SAVE_NO_DECL; // island enum // gen:7d0198fa8cff
pub const XML_TEXT_NODE: xmlElementType = xmlElementType_XML_TEXT_NODE; // island enum // gen:3fda1840c788
pub const XPATH_INVALID_ARITY: xmlXPathError = xmlXPathError_XPATH_INVALID_ARITY; // island enum // gen:06ad572b8e60
pub const XPATH_NODESET: xmlXPathObjectType = xmlXPathObjectType_XPATH_NODESET; // island enum // gen:d56409b48986
pub const XSLT_LOAD_STYLESHEET: xsltLoadType = xsltLoadType_XSLT_LOAD_STYLESHEET; // island enum // gen:32acefdd9899
pub const __WINE_DBCL_ERR: __wine_debug_class = 1; // appwiz-rust/src/prelude.rs // gen:dac17581090a
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const __WINE_DBCL_WARN: __wine_debug_class = 2; // appwiz-rust/src/prelude.rs // gen:c0e447c40572
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn _assert(message: *const i8, file: *const i8, line: u32); // comctl32-rust/src/prelude.rs // gen:babfe4f9f3dc
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn isalpha(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:81307123678d
    pub fn isspace(c: i32) -> i32; // cnt-ctype/src/lib.rs // gen:bd320cdfba63
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn qsort(base: *mut c_void, num: usize, width: usize, comp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>); // cmd-rust/src/prelude.rs // gen:038a9bc4bb3d
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn vsprintf(buf: *mut c_char, fmt: *const c_char, ap: *mut c_char) -> c_int; // autochk-rust/src/prelude.rs // gen:8ca61bb0961c
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcsncmp(a: *const u16, b: *const u16, n: usize) -> c_int; // apphelp-rust/src/prelude.rs // gen:12a747e973fa
    pub fn wcsstr(haystack: LPCWSTR, needle: LPCWSTR) -> LPWSTR; // appwiz-rust/src/prelude.rs // gen:27e3f6f3f416
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_ISequentialStream: GUID; // aclui-rust/src/types_amd64.rs // gen:c9c0decb2394
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CharUpperBuffW(lpsz: LPWSTR, cchLength: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:51f5883a53fe
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateURLMoniker( pMkCtx: *mut IMoniker, szURL: *const u16, ppmk: *mut *mut IMoniker, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:71fbeb681ff6
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FindResourceA(arg1: HMODULE, arg2: LPCSTR, arg3: LPCSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:651a45575f6c
    pub fn FormatMessageW( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPWSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a7412a9e388e
    pub fn GetHGlobalFromStream(pstm: LPSTREAM, phglobal: *mut HGLOBAL) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d85eafa29221
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn GlobalLock(arg1: HGLOBAL) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:d2174921f32f
    pub fn GlobalSize(arg1: HGLOBAL) -> SIZE_T; // aclui-rust/src/types_i386.rs // gen:fd5f06ab96e4
    pub fn GlobalUnlock(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:004d9f695d6d
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn PathIsURLW(arg1: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:99bce1c3dce9
    pub fn PathSearchAndQualifyW(arg1: LPCWSTR, arg2: LPWSTR, cchBuf: UINT) -> BOOL; // acppage-rust/src/types_i386.rs // gen:c91376b4c989
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegisterBindStatusCallback( pbc: *mut IBindCtx, pbsc: *mut IBindStatusCallback, ppbsc: *mut *mut IBindStatusCallback, dwReserved: DWORD, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:be75c07a5eb9
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreate(arg1: ::core::ffi::c_ushort, arg2: UINT, arg3: *mut SAFEARRAYBOUND) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:0be7f8c96e97
    pub fn SafeArrayGetDim(arg1: *mut SAFEARRAY) -> UINT; // msctf-rust/src/types_i386.rs // gen:b863a6b798a6
    pub fn SafeArrayGetElemsize(arg1: *mut SAFEARRAY) -> UINT; // msctf-rust/src/types_i386.rs // gen:4fa356b464ea
    pub fn SafeArrayGetLBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:41abbb0c0670
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SizeofResource(arg1: HINSTANCE, arg2: HRSRC) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c7c25cdaea0f
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringByteLen(arg1: LPCSTR, arg2: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7136119ce302
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysReAllocString(pbstr: LPBSTR, psz: *const OLECHAR) -> INT; // msctf-rust/src/types_i386.rs // gen:116457dbc27b
    pub fn SysStringByteLen(bstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:196184160c9f
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn SystemTimeToVariantTime(arg1: LPSYSTEMTIME, arg2: *mut f64) -> INT; // msctf-rust/src/types_i386.rs // gen:bbace311c434
    pub fn UrlApplySchemeW(arg1: LPCWSTR, arg2: LPWSTR, pcchOut: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:3fed874ed944
    pub fn UrlCreateFromPathW( arg1: LPCWSTR, arg2: LPWSTR, pcchUrl: LPDWORD, arg3: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:f2d6e3d35e2f
    pub fn UrlUnescapeW(arg1: LPWSTR, arg2: LPWSTR, pcchUnescaped: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:c60a469dfff6
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantChangeTypeEx( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: LCID, arg4: USHORT, arg5: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:deaca2e35318
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpA(arg1: LPCSTR, arg2: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6254df28289b
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::msxml3::main::DOMDocument_version;
pub use crate::msxml3::node::EnsureCorrectEOL;
pub use crate::msxml3::mxwriter::MXWriter_create;
pub use crate::msxml3::mxwriter::SAXAttributes_create;
pub use crate::msxml3::schema::SchemaCache_create;
pub use crate::msxml3::schema::SchemaCache_get_node_dt;
pub use crate::msxml3::schema::SchemaCache_validate_tree;
pub use crate::msxml3::xdr::XDR_to_XSD_doc;
pub use crate::msxml3::xmldoc::XMLDocument_create;
pub use crate::msxml3::bsc::bsc_vtbl;
pub use crate::msxml3::schema::bstr_to_dt;
pub use crate::msxml3::schema::cache_from_doc_ns;
pub use crate::msxml3::nodelist::create_children_nodelist;
pub use crate::msxml3::domimpl::create_dom_implementation;
pub use crate::msxml3::selection::create_enumvariant;
pub use crate::msxml3::node::create_node;
pub use crate::msxml3::nodemap::create_nodemap;
pub use crate::msxml3::parseerror::create_parseError;
pub use crate::msxml3::pi::create_pi;
pub use crate::msxml3::selection::create_selection;
pub use crate::msxml3::text::create_text;
pub use crate::msxml3::schema::debugstr_dt;
pub use crate::msxml3::node::destroy_xmlnode;
pub use crate::msxml3::pi::dom_pi_put_xml_decl;
pub use crate::msxml3::schema::dt_to_bstr;
pub use crate::msxml3::schema::dt_to_str;
pub use crate::msxml3::schema::dt_validate;
pub use crate::msxml3::dispex::func_info_t;
pub use crate::msxml3::httprequest::get_base_uri;
pub use crate::msxml3::node::get_node_obj;
pub use crate::msxml3::node::init_xmlnode;
pub use crate::msxml3::node::node_append_child;
pub use crate::msxml3::node::node_clone;
pub use crate::msxml3::node::node_create_supporterrorinfo;
pub use crate::msxml3::node::node_get_base_name;
pub use crate::msxml3::node::node_get_child_nodes;
pub use crate::msxml3::node::node_get_content;
pub use crate::msxml3::node::node_get_first_child;
pub use crate::msxml3::node::node_get_last_child;
pub use crate::msxml3::node::node_get_namespaceURI;
pub use crate::msxml3::node::node_get_next_sibling;
pub use crate::msxml3::node::node_get_nodeName;
pub use crate::msxml3::node::node_get_owner_doc;
pub use crate::msxml3::node::node_get_parent;
pub use crate::msxml3::node::node_get_prefix;
pub use crate::msxml3::node::node_get_previous_sibling;
pub use crate::msxml3::node::node_get_text;
pub use crate::msxml3::node::node_get_xml;
pub use crate::msxml3::node::node_has_childnodes;
pub use crate::msxml3::node::node_insert_before;
pub use crate::msxml3::node::node_put_text;
pub use crate::msxml3::node::node_put_value;
pub use crate::msxml3::node::node_put_value_escaped;
pub use crate::msxml3::node::node_query_interface;
pub use crate::msxml3::node::node_remove_child;
pub use crate::msxml3::node::node_replace_child;
pub use crate::msxml3::node::node_select_nodes;
pub use crate::msxml3::node::node_select_singlenode;
pub use crate::msxml3::node::node_set_content;
pub use crate::msxml3::node::node_transform_node;
pub use crate::msxml3::node::node_transform_node_params;
pub use crate::msxml3::schema::schemasCleanup;
pub use crate::msxml3::schema::schemasInit;
pub use crate::msxml3::schema::str_to_dt;
pub use crate::msxml3::main::wineXmlCallbackError;
pub use crate::msxml3::main::wineXmlCallbackLog;
pub use crate::msxml3::domdoc::xmldoc_version;
pub use crate::msxml3::node::xmlnode_get_inst_cnt;
pub use crate::msxml3::node::xslt_doc_default_loader;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// XMLView: c2rust, xmlview.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XMLView {
    pub IPersistMoniker_iface: IPersistMoniker,
    pub IPersistHistory_iface: IPersistHistory,
    pub IOleCommandTarget_iface: IOleCommandTarget,
    pub IOleObject_iface: IOleObject,
    pub ref_: LONG,
    pub html_doc: *mut IUnknown,
    pub mon: *mut IMoniker,
}
// __wine_debug_class: c2rust, main.c
pub type __wine_debug_class = ::core::ffi::c_uint;
// bsc_t: c2rust, bsc.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bsc_t {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub ref_: LONG,
    pub obj: *mut ::core::ffi::c_void,
    pub onDataAvailable: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, DWORD) -> HRESULT,
    >,
    pub binding: *mut IBinding,
    pub memstream: *mut IStream,
    pub hres: HRESULT,
}
// dispex_data_t: c2rust, dispex.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dispex_data_t {
    pub func_cnt: DWORD,
    pub funcs: *mut func_info_t,
    pub name_table: *mut *mut func_info_t,
    pub entry: list,
}
// output_type: c2rust, stylesheet.c
pub type output_type = ::core::ffi::c_uint;
// xmlValidCtxtPtr: c2rust, domdoc.c
pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn XSLPattern_to_XPath(ctxt: xmlXPathContextPtr, xslpat_str: *const xmlChar) -> *mut xmlChar; // selection.c
    pub fn _wcsicmp(s1: *const u16, s2: *const u16) -> i32; // acppage-rust/src/prelude.rs
    pub fn htmlDocContentDumpOutput(
        buf: xmlOutputBufferPtr,
        cur: xmlDocPtr,
        encoding: *const ::core::ffi::c_char,
    ); // node.c
    pub fn htmlNodeDumpFormatOutput(
        buf: xmlOutputBufferPtr,
        doc: xmlDocPtr,
        cur: xmlNodePtr,
        encoding: *const ::core::ffi::c_char,
        format: ::core::ffi::c_int,
    ); // node.c
    pub fn htmlSetMetaEncoding(doc: htmlDocPtr, encoding: *const xmlChar) -> ::core::ffi::c_int; // node.c
    pub fn inputPush(ctxt: xmlParserCtxtPtr, value: xmlParserInputPtr) -> ::core::ffi::c_int; // node.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // attribute.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // domdoc.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // domdoc.c
    pub fn strncmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // pi.c
    pub fn valuePush(ctxt: xmlXPathParserContextPtr, value: xmlXPathObjectPtr) -> ::core::ffi::c_int; // selection.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // httprequest.c
    pub fn wine_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        func: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // main.c
    pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr; // element.c
    pub fn xmlAddNextSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr; // xmlelem.c
    pub fn xmlAddPrevSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr; // domdoc.c
    pub fn xmlAllocOutputBuffer(encoder: xmlCharEncodingHandlerPtr) -> xmlOutputBufferPtr; // node.c
    pub fn xmlBufContent(buf: *const xmlBuf) -> *mut xmlChar; // node.c
    pub fn xmlBufUse(buf: xmlBufPtr) -> size_t; // node.c
    pub fn xmlBufferAdd(
        buf: xmlBufferPtr,
        str: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlBufferContent(buf: *const xmlBuffer) -> *const xmlChar; // domdoc.c
    pub fn xmlBufferCreate() -> xmlBufferPtr; // domdoc.c
    pub fn xmlBufferFree(buf: xmlBufferPtr); // domdoc.c
    pub fn xmlBufferLength(buf: *const xmlBuffer) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlBuildQName(
        ncname: *const xmlChar,
        prefix: *const xmlChar,
        memory: *mut xmlChar,
        len: ::core::ffi::c_int,
    ) -> *mut xmlChar; // element.c
    pub fn xmlCleanupInputCallbacks(); // main.c
    pub fn xmlCleanupParser(); // main.c
    pub fn xmlCopyDoc(doc: xmlDocPtr, recursive: ::core::ffi::c_int) -> xmlDocPtr; // domdoc.c
    pub fn xmlCopyNode(node: xmlNodePtr, recursive: ::core::ffi::c_int) -> xmlNodePtr; // domdoc.c
    pub fn xmlCopyProp(target: xmlNodePtr, cur: xmlAttrPtr) -> xmlAttrPtr; // xdr.c
    pub fn xmlCreateMemoryParserCtxt(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> xmlParserCtxtPtr; // domdoc.c
    pub fn xmlCreatePushParserCtxt(
        sax: xmlSAXHandlerPtr,
        user_data: *mut ::core::ffi::c_void,
        chunk: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
        filename: *const ::core::ffi::c_char,
    ) -> xmlParserCtxtPtr; // saxreader.c
    pub fn xmlCtxtUseOptions(ctxt: xmlParserCtxtPtr, options: ::core::ffi::c_int)
        -> ::core::ffi::c_int; // node.c
    pub fn xmlDetectCharEncoding(
        in_0: *const ::core::ffi::c_uchar,
        len: ::core::ffi::c_int,
    ) -> xmlCharEncoding; // saxreader.c
    pub fn xmlDictFree(dict: xmlDictPtr); // node.c
    pub fn xmlDictReference(dict: xmlDictPtr) -> ::core::ffi::c_int; // node.c
    pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr; // domdoc.c
    pub fn xmlDocSetRootElement(doc: xmlDocPtr, root: xmlNodePtr) -> xmlNodePtr; // domdoc.c
    pub fn xmlEncodeEntitiesReentrant(doc: xmlDocPtr, input: *const xmlChar) -> *mut xmlChar; // node.c
    pub fn xmlEncodeSpecialChars(doc: *const xmlDoc, input: *const xmlChar) -> *mut xmlChar; // node.c
    pub fn xmlFindCharEncodingHandler(name: *const ::core::ffi::c_char) -> xmlCharEncodingHandlerPtr; // main.c
    pub fn xmlFirstElementChild(parent: xmlNodePtr) -> xmlNodePtr; // schema.c
    pub fn xmlFreeDoc(cur: xmlDocPtr); // domdoc.c
    pub fn xmlFreeNode(cur: xmlNodePtr); // attribute.c
    pub fn xmlFreeNs(cur: xmlNsPtr); // attribute.c
    pub fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr); // domdoc.c
    pub fn xmlFreeParserInputBuffer(in_0: xmlParserInputBufferPtr); // node.c
    pub fn xmlFreeProp(cur: xmlAttrPtr); // element.c
    pub fn xmlFreePropList(cur: xmlAttrPtr); // pi.c
    pub fn xmlFreeValidCtxt(_: xmlValidCtxtPtr); // domdoc.c
    pub fn xmlGetCharEncodingName(enc: xmlCharEncoding) -> *const ::core::ffi::c_char; // saxreader.c
    pub fn xmlGetExternalEntityLoader() -> xmlExternalEntityLoader; // schema.c
    pub fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr; // domdoc.c
    pub fn xmlGetNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> *mut xmlChar; // element.c
    pub fn xmlGetProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar; // xdr.c
    pub fn xmlHasNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> xmlAttrPtr; // element.c
    pub fn xmlHasProp(node: *const xmlNode, name: *const xmlChar) -> xmlAttrPtr; // element.c
    pub fn xmlHashAddEntry(
        hash: xmlHashTablePtr,
        name: *const xmlChar,
        userdata: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int; // schema.c
    pub fn xmlHashCreate(size: ::core::ffi::c_int) -> xmlHashTablePtr; // schema.c
    pub fn xmlHashFree(hash: xmlHashTablePtr, dealloc: xmlHashDeallocator); // schema.c
    pub fn xmlHashLookup(hash: xmlHashTablePtr, name: *const xmlChar) -> *mut ::core::ffi::c_void; // schema.c
    pub fn xmlHashRemoveEntry(
        hash: xmlHashTablePtr,
        name: *const xmlChar,
        dealloc: xmlHashDeallocator,
    ) -> ::core::ffi::c_int; // schema.c
    pub fn xmlHashScan(hash: xmlHashTablePtr, scan: xmlHashScanner, data: *mut ::core::ffi::c_void); // schema.c
    pub fn xmlHashSize(hash: xmlHashTablePtr) -> ::core::ffi::c_int; // schema.c
    pub fn xmlInitParser(); // main.c
    pub fn xmlNewCDataBlock(
        doc: xmlDocPtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewCharEncodingHandler(
        name: *const ::core::ffi::c_char,
        input: xmlCharEncodingInputFunc,
        output: xmlCharEncodingOutputFunc,
    ) -> xmlCharEncodingHandlerPtr; // main.c
    pub fn xmlNewChild(
        parent: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr; // schema.c
    pub fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr; // domdoc.c
    pub fn xmlNewDocComment(doc: xmlDocPtr, content: *const xmlChar) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewDocPI(doc: xmlDocPtr, name: *const xmlChar, content: *const xmlChar) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewDocProp(doc: xmlDocPtr, name: *const xmlChar, value: *const xmlChar) -> xmlAttrPtr; // domdoc.c
    pub fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewIOInputStream(
        ctxt: xmlParserCtxtPtr,
        input: xmlParserInputBufferPtr,
        enc: xmlCharEncoding,
    ) -> xmlParserInputPtr; // node.c
    pub fn xmlNewNode(ns: xmlNsPtr, name: *const xmlChar) -> xmlNodePtr; // xmldoc.c
    pub fn xmlNewNs(node: xmlNodePtr, href: *const xmlChar, prefix: *const xmlChar) -> xmlNsPtr; // domdoc.c
    pub fn xmlNewNsProp(
        node: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr; // element.c
    pub fn xmlNewParserCtxt() -> xmlParserCtxtPtr; // node.c
    pub fn xmlNewProp(node: xmlNodePtr, name: *const xmlChar, value: *const xmlChar) -> xmlAttrPtr; // element.c
    pub fn xmlNewReference(doc: *const xmlDoc, name: *const xmlChar) -> xmlNodePtr; // domdoc.c
    pub fn xmlNewStringInputStream(ctxt: xmlParserCtxtPtr, buffer: *const xmlChar)
        -> xmlParserInputPtr; // schema.c
    pub fn xmlNewValidCtxt() -> xmlValidCtxtPtr; // domdoc.c
    pub fn xmlNodeAddContent(cur: xmlNodePtr, content: *const xmlChar) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlNodeDump(
        buf: xmlBufferPtr,
        doc: xmlDocPtr,
        cur: xmlNodePtr,
        level: ::core::ffi::c_int,
        format: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // node.c
    pub fn xmlNodeDumpOutput(
        buf: xmlOutputBufferPtr,
        doc: xmlDocPtr,
        cur: xmlNodePtr,
        level: ::core::ffi::c_int,
        format: ::core::ffi::c_int,
        encoding: *const ::core::ffi::c_char,
    ); // node.c
    pub fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar; // element.c
    pub fn xmlNodeGetSpacePreserve(cur: *const xmlNode) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlNodeListGetString(
        doc: xmlDocPtr,
        list: *const xmlNode,
        inLine: ::core::ffi::c_int,
    ) -> *mut xmlChar; // xmlelem.c
    pub fn xmlNodeSetContent(cur: xmlNodePtr, content: *const xmlChar) -> ::core::ffi::c_int; // node.c
    pub fn xmlOutputBufferClose(out: xmlOutputBufferPtr) -> ::core::ffi::c_int; // node.c
    pub fn xmlOutputBufferCreateIO(
        iowrite: xmlOutputWriteCallback,
        ioclose: xmlOutputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        encoder: xmlCharEncodingHandlerPtr,
    ) -> xmlOutputBufferPtr; // node.c
    pub fn xmlOutputBufferFlush(out: xmlOutputBufferPtr) -> ::core::ffi::c_int; // node.c
    pub fn xmlOutputBufferWrite(
        out: xmlOutputBufferPtr,
        len: ::core::ffi::c_int,
        buf: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // node.c
    pub fn xmlOutputBufferWriteString(
        out: xmlOutputBufferPtr,
        str: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // node.c
    pub fn xmlParseChunk(
        ctxt: xmlParserCtxtPtr,
        chunk: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
        terminate: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // saxreader.c
    pub fn xmlParseDocument(ctxt: xmlParserCtxtPtr) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlParserInputBufferCreateIO(
        ioread: xmlInputReadCallback,
        ioclose: xmlInputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        enc: xmlCharEncoding,
    ) -> xmlParserInputBufferPtr; // node.c
    pub fn xmlReadMemory(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
        URL: *const ::core::ffi::c_char,
        encoding: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> xmlDocPtr; // xmldoc.c
    pub fn xmlRegisterDefaultInputCallbacks(); // main.c
    pub fn xmlRegisterInputCallbacks(
        matchFunc: xmlInputMatchCallback,
        openFunc: xmlInputOpenCallback,
        readFunc: xmlInputReadCallback,
        closeFunc: xmlInputCloseCallback,
    ) -> ::core::ffi::c_int; // main.c
    pub fn xmlRemoveProp(cur: xmlAttrPtr) -> ::core::ffi::c_int; // element.c
    pub fn xmlReplaceNode(old: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr; // node.c
    pub fn xmlSAX2AttributeDecl(
        ctx: *mut ::core::ffi::c_void,
        elem: *const xmlChar,
        fullname: *const xmlChar,
        type_0: ::core::ffi::c_int,
        def: ::core::ffi::c_int,
        defaultValue: *const xmlChar,
        tree: xmlEnumerationPtr,
    ); // domdoc.c
    pub fn xmlSAX2CDataBlock(
        ctx: *mut ::core::ffi::c_void,
        value: *const xmlChar,
        len: ::core::ffi::c_int,
    ); // domdoc.c
    pub fn xmlSAX2Characters(
        ctx: *mut ::core::ffi::c_void,
        ch: *const xmlChar,
        len: ::core::ffi::c_int,
    ); // domdoc.c
    pub fn xmlSAX2Comment(ctx: *mut ::core::ffi::c_void, value: *const xmlChar); // domdoc.c
    pub fn xmlSAX2ElementDecl(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
        type_0: ::core::ffi::c_int,
        content: xmlElementContentPtr,
    ); // domdoc.c
    pub fn xmlSAX2EndDocument(ctx: *mut ::core::ffi::c_void); // domdoc.c
    pub fn xmlSAX2EndElement(ctx: *mut ::core::ffi::c_void, name: *const xmlChar); // domdoc.c
    pub fn xmlSAX2EndElementNs(
        ctx: *mut ::core::ffi::c_void,
        localname: *const xmlChar,
        prefix: *const xmlChar,
        URI: *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2EntityDecl(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
        type_0: ::core::ffi::c_int,
        publicId: *const xmlChar,
        systemId: *const xmlChar,
        content: *mut xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2ExternalSubset(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
        ExternalID: *const xmlChar,
        SystemID: *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2GetColumnNumber(ctx: *mut ::core::ffi::c_void) -> ::core::ffi::c_int; // saxreader.c
    pub fn xmlSAX2GetEntity(ctx: *mut ::core::ffi::c_void, name: *const xmlChar) -> xmlEntityPtr; // domdoc.c
    pub fn xmlSAX2GetLineNumber(ctx: *mut ::core::ffi::c_void) -> ::core::ffi::c_int; // saxreader.c
    pub fn xmlSAX2GetParameterEntity(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
    ) -> xmlEntityPtr; // domdoc.c
    pub fn xmlSAX2GetPublicId(ctx: *mut ::core::ffi::c_void) -> *const xmlChar; // saxreader.c
    pub fn xmlSAX2GetSystemId(ctx: *mut ::core::ffi::c_void) -> *const xmlChar; // saxreader.c
    pub fn xmlSAX2HasExternalSubset(ctx: *mut ::core::ffi::c_void) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlSAX2HasInternalSubset(ctx: *mut ::core::ffi::c_void) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlSAX2InternalSubset(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
        ExternalID: *const xmlChar,
        SystemID: *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2IsStandalone(ctx: *mut ::core::ffi::c_void) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlSAX2NotationDecl(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
        publicId: *const xmlChar,
        systemId: *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2ProcessingInstruction(
        ctx: *mut ::core::ffi::c_void,
        target: *const xmlChar,
        data: *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2Reference(ctx: *mut ::core::ffi::c_void, name: *const xmlChar); // domdoc.c
    pub fn xmlSAX2ResolveEntity(
        ctx: *mut ::core::ffi::c_void,
        publicId: *const xmlChar,
        systemId: *const xmlChar,
    ) -> xmlParserInputPtr; // domdoc.c
    pub fn xmlSAX2SetDocumentLocator(ctx: *mut ::core::ffi::c_void, loc: xmlSAXLocatorPtr); // domdoc.c
    pub fn xmlSAX2StartDocument(ctx: *mut ::core::ffi::c_void); // domdoc.c
    pub fn xmlSAX2StartElement(
        ctx: *mut ::core::ffi::c_void,
        fullname: *const xmlChar,
        atts: *mut *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2StartElementNs(
        ctx: *mut ::core::ffi::c_void,
        localname: *const xmlChar,
        prefix: *const xmlChar,
        URI: *const xmlChar,
        nb_namespaces: ::core::ffi::c_int,
        namespaces: *mut *const xmlChar,
        nb_attributes: ::core::ffi::c_int,
        nb_defaulted: ::core::ffi::c_int,
        attributes: *mut *const xmlChar,
    ); // domdoc.c
    pub fn xmlSAX2UnparsedEntityDecl(
        ctx: *mut ::core::ffi::c_void,
        name: *const xmlChar,
        publicId: *const xmlChar,
        systemId: *const xmlChar,
        notationName: *const xmlChar,
    ); // domdoc.c
    pub fn xmlSaveClose(ctxt: xmlSaveCtxtPtr) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlSaveDoc(ctxt: xmlSaveCtxtPtr, doc: xmlDocPtr) -> ::core::ffi::c_long; // domdoc.c
    pub fn xmlSaveToIO(
        iowrite: xmlOutputWriteCallback,
        ioclose: xmlOutputCloseCallback,
        ioctx: *mut ::core::ffi::c_void,
        encoding: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> xmlSaveCtxtPtr; // domdoc.c
    pub fn xmlSchemaFree(schema: xmlSchemaPtr); // schema.c
    pub fn xmlSchemaFreeParserCtxt(ctxt: xmlSchemaParserCtxtPtr); // schema.c
    pub fn xmlSchemaFreeValidCtxt(ctxt: xmlSchemaValidCtxtPtr); // schema.c
    pub fn xmlSchemaNewDocParserCtxt(doc: xmlDocPtr) -> xmlSchemaParserCtxtPtr; // schema.c
    pub fn xmlSchemaNewMemParserCtxt(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> xmlSchemaParserCtxtPtr; // schema.c
    pub fn xmlSchemaNewValidCtxt(schema: xmlSchemaPtr) -> xmlSchemaValidCtxtPtr; // schema.c
    pub fn xmlSchemaParse(ctxt: xmlSchemaParserCtxtPtr) -> xmlSchemaPtr; // schema.c
    pub fn xmlSchemaSetParserErrors(
        ctxt: xmlSchemaParserCtxtPtr,
        err: xmlSchemaValidityErrorFunc,
        warn: xmlSchemaValidityWarningFunc,
        ctx: *mut ::core::ffi::c_void,
    ); // schema.c
    pub fn xmlSchemaSetParserStructuredErrors(
        ctxt: xmlSchemaParserCtxtPtr,
        serror: xmlStructuredErrorFunc,
        ctx: *mut ::core::ffi::c_void,
    ); // schema.c
    pub fn xmlSchemaSetValidErrors(
        ctxt: xmlSchemaValidCtxtPtr,
        err: xmlSchemaValidityErrorFunc,
        warn: xmlSchemaValidityWarningFunc,
        ctx: *mut ::core::ffi::c_void,
    ); // schema.c
    pub fn xmlSchemaSetValidStructuredErrors(
        ctxt: xmlSchemaValidCtxtPtr,
        serror: xmlStructuredErrorFunc,
        ctx: *mut ::core::ffi::c_void,
    ); // schema.c
    pub fn xmlSchemaValidateDoc(ctxt: xmlSchemaValidCtxtPtr, instance: xmlDocPtr)
        -> ::core::ffi::c_int; // schema.c
    pub fn xmlSchemaValidateOneElement(
        ctxt: xmlSchemaValidCtxtPtr,
        elem: xmlNodePtr,
    ) -> ::core::ffi::c_int; // schema.c
    pub fn xmlSearchNs(doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar) -> xmlNsPtr; // element.c
    pub fn xmlSetExternalEntityLoader(f: xmlExternalEntityLoader); // schema.c
    pub fn xmlSetNs(node: xmlNodePtr, ns: xmlNsPtr); // domdoc.c
    pub fn xmlSetNsProp(
        node: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr; // element.c
    pub fn xmlSetProp(node: xmlNodePtr, name: *const xmlChar, value: *const xmlChar) -> xmlAttrPtr; // schema.c
    pub fn xmlSetTreeDoc(tree: xmlNodePtr, doc: xmlDocPtr) -> ::core::ffi::c_int; // node.c
    pub fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar; // domdoc.c
    pub fn xmlStopParser(ctxt: xmlParserCtxtPtr); // saxreader.c
    pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int; // attribute.c
    pub fn xmlStrcasecmp(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int; // schema.c
    pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar; // domdoc.c
    pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar; // node.c
    pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar; // domdoc.c
    pub fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int; // attribute.c
    pub fn xmlStrncat(cur: *mut xmlChar, add: *const xmlChar, len: ::core::ffi::c_int) -> *mut xmlChar; // domdoc.c
    pub fn xmlStrncmp(
        str1: *const xmlChar,
        str2: *const xmlChar,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlStrndup(cur: *const xmlChar, len: ::core::ffi::c_int) -> *mut xmlChar; // node.c
    pub fn xmlSwitchEncoding(ctxt: xmlParserCtxtPtr, enc: xmlCharEncoding) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlThrDefTreeIndentString(v: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char; // main.c
    pub fn xmlUnlinkNode(cur: xmlNodePtr); // domdoc.c
    pub fn xmlUnsetProp(node: xmlNodePtr, name: *const xmlChar) -> ::core::ffi::c_int; // xdr.c
    pub fn xmlValidateDocument(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlValidateElement(
        ctxt: xmlValidCtxtPtr,
        doc: xmlDocPtr,
        elem: xmlNodePtr,
    ) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlValidateNameValue(value: *const xmlChar) -> ::core::ffi::c_int; // element.c
    pub fn xmlXPathBooleanFunction(ctxt: xmlXPathParserContextPtr, nargs: ::core::ffi::c_int); // selection.c
    pub fn xmlXPathContextSetCache(
        ctxt: xmlXPathContextPtr,
        active: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // selection.c
    pub fn xmlXPathEvalExpression(str: *const xmlChar, ctxt: xmlXPathContextPtr) -> xmlXPathObjectPtr; // schema.c
    pub fn xmlXPathFreeContext(ctxt: xmlXPathContextPtr); // domdoc.c
    pub fn xmlXPathFreeObject(obj: xmlXPathObjectPtr); // schema.c
    pub fn xmlXPathLastFunction(ctxt: xmlXPathParserContextPtr, nargs: ::core::ffi::c_int); // selection.c
    pub fn xmlXPathNewBoolean(val: ::core::ffi::c_int) -> xmlXPathObjectPtr; // selection.c
    pub fn xmlXPathNewContext(doc: xmlDocPtr) -> xmlXPathContextPtr; // domdoc.c
    pub fn xmlXPathNewFloat(val: ::core::ffi::c_double) -> xmlXPathObjectPtr; // selection.c
    pub fn xmlXPathNotFunction(ctxt: xmlXPathParserContextPtr, nargs: ::core::ffi::c_int); // selection.c
    pub fn xmlXPathPopNumber(ctxt: xmlXPathParserContextPtr) -> ::core::ffi::c_double; // selection.c
    pub fn xmlXPathPopString(ctxt: xmlXPathParserContextPtr) -> *mut xmlChar; // selection.c
    pub fn xmlXPathPositionFunction(ctxt: xmlXPathParserContextPtr, nargs: ::core::ffi::c_int); // selection.c
    pub fn xmlXPathRegisterAllFunctions(ctxt: xmlXPathContextPtr); // selection.c
    pub fn xmlXPathRegisterFunc(
        ctxt: xmlXPathContextPtr,
        name: *const xmlChar,
        f: xmlXPathFunction,
    ) -> ::core::ffi::c_int; // selection.c
    pub fn xmlXPathRegisterNs(
        ctxt: xmlXPathContextPtr,
        prefix: *const xmlChar,
        ns_uri: *const xmlChar,
    ) -> ::core::ffi::c_int; // domdoc.c
    pub fn xmlXPatherror(
        ctxt: xmlXPathParserContextPtr,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        no: ::core::ffi::c_int,
    ); // selection.c
    pub fn xsltApplyStylesheet(
        style: xsltStylesheetPtr,
        doc: xmlDocPtr,
        params: *mut *const ::core::ffi::c_char,
    ) -> xmlDocPtr; // node.c
    pub fn xsltApplyStylesheetUser(
        style: xsltStylesheetPtr,
        doc: xmlDocPtr,
        params: *mut *const ::core::ffi::c_char,
        output: *const ::core::ffi::c_char,
        profile: *mut FILE,
        userCtxt: xsltTransformContextPtr,
    ) -> xmlDocPtr; // node.c
    pub fn xsltCleanupGlobals(); // main.c
    pub fn xsltFreeStylesheet(style: xsltStylesheetPtr); // node.c
    pub fn xsltFreeTransformContext(ctxt: xsltTransformContextPtr); // node.c
    pub fn xsltFunctionNodeSet(ctxt: xmlXPathParserContextPtr, nargs: ::core::ffi::c_int); // main.c
    pub fn xsltInit(); // main.c
    pub fn xsltNewTransformContext(style: xsltStylesheetPtr, doc: xmlDocPtr)
        -> xsltTransformContextPtr; // node.c
    pub fn xsltNextImport(style: xsltStylesheetPtr) -> xsltStylesheetPtr; // node.c
    pub fn xsltParseStylesheetDoc(doc: xmlDocPtr) -> xsltStylesheetPtr; // node.c
    pub fn xsltQuoteUserParams(
        ctxt: xsltTransformContextPtr,
        params: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // node.c
    pub fn xsltRegisterExtModuleFunction(
        name: *const xmlChar,
        URI: *const xmlChar,
        function: xmlXPathFunction,
    ) -> ::core::ffi::c_int; // main.c
    pub fn xsltSetLoaderFunc(f: xsltDocLoaderFunc); // main.c
}
extern "system" {
    pub fn CoInternetCombineIUri(
        _: *mut IUri,
        _: *mut IUri,
        _: DWORD,
        _: *mut *mut IUri,
        _: DWORD_PTR,
    ) -> HRESULT; // bsc.c
    pub fn CoInternetCombineUrlEx(
        _: *mut IUri,
        _: LPCWSTR,
        _: DWORD,
        _: *mut *mut IUri,
        _: DWORD_PTR,
    ) -> HRESULT; // httprequest.c
    pub fn CreateAsyncBindCtx(
        _: DWORD,
        _: *mut IBindStatusCallback,
        _: *mut IEnumFORMATETC,
        _: *mut *mut IBindCtx,
    ) -> HRESULT; // xmldoc.c
    pub fn CreateIUriBuilder(_: *mut IUri, _: DWORD, _: DWORD_PTR, _: *mut *mut IUriBuilder)
        -> HRESULT; // httprequest.c
    pub fn CreateURLMonikerEx(_: *mut IMoniker, _: LPCWSTR, _: *mut *mut IMoniker, _: DWORD)
        -> HRESULT; // xmlview.c
    pub fn CreateURLMonikerEx2(
        _: *mut IMoniker,
        _: *mut IUri,
        _: *mut *mut IMoniker,
        _: DWORD,
    ) -> HRESULT; // bsc.c
    pub fn CreateUri(_: LPCWSTR, _: DWORD, _: DWORD_PTR, _: *mut *mut IUri) -> HRESULT; // bsc.c
}
pub use crate::types::IID_IInternetHostSecurityManager as SID_SInternetHostSecurityManager; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_msxml: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x73\x78\x6d\x6c\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_msxml };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_DOMDocument26: GUID = GUID { Data1: 0xf5078f1b, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_DOMDocument30: GUID = GUID { Data1: 0xf5078f32, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_DOMDocument40: GUID = GUID { Data1: 0x88d969c0, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_DOMDocument60: GUID = GUID { Data1: 0x88d96a05, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_FreeThreadedDOMDocument: GUID = GUID { Data1: 0xf6d90f12, Data2: 0x9c73, Data3: 0x11d3, Data4: [0xb3, 0x2e, 0x00, 0xc0, 0x4f, 0x99, 0x0b, 0xb4] };
#[no_mangle]
pub static CLSID_FreeThreadedDOMDocument26: GUID = GUID { Data1: 0xf5078f1c, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_FreeThreadedDOMDocument30: GUID = GUID { Data1: 0xf5078f33, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_FreeThreadedDOMDocument40: GUID = GUID { Data1: 0x88d969c1, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_FreeThreadedDOMDocument60: GUID = GUID { Data1: 0x88d96a06, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_MXNamespaceManager: GUID = GUID { Data1: 0x88d969d5, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_MXNamespaceManager40: GUID = GUID { Data1: 0x88d969d6, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_MXNamespaceManager60: GUID = GUID { Data1: 0x88d96a11, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_MXXMLWriter: GUID = GUID { Data1: 0xfc220ad8, Data2: 0xa72a, Data3: 0x4ee8, Data4: [0x92, 0x6e, 0x0b, 0x7a, 0xd1, 0x52, 0xa0, 0x20] };
#[no_mangle]
pub static CLSID_MXXMLWriter30: GUID = GUID { Data1: 0x3d813dfe, Data2: 0x6c91, Data3: 0x4a4e, Data4: [0x8f, 0x41, 0x04, 0x34, 0x6a, 0x84, 0x1d, 0x9c] };
#[no_mangle]
pub static CLSID_MXXMLWriter40: GUID = GUID { Data1: 0x88d969c8, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_MXXMLWriter60: GUID = GUID { Data1: 0x88d96a0f, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_SAXAttributes: GUID = GUID { Data1: 0x4dd441ad, Data2: 0x526d, Data3: 0x4a77, Data4: [0x9f, 0x1b, 0x98, 0x41, 0xed, 0x80, 0x2f, 0xb0] };
#[no_mangle]
pub static CLSID_SAXAttributes30: GUID = GUID { Data1: 0x3e784a01, Data2: 0xf3ae, Data3: 0x4dc0, Data4: [0x93, 0x54, 0x95, 0x26, 0xb9, 0x37, 0x0e, 0xba] };
#[no_mangle]
pub static CLSID_SAXAttributes40: GUID = GUID { Data1: 0x88d969ca, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_SAXAttributes60: GUID = GUID { Data1: 0x88d96a0e, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_SAXXMLReader: GUID = GUID { Data1: 0x079aa557, Data2: 0x4a18, Data3: 0x424a, Data4: [0x8e, 0xee, 0xe3, 0x9f, 0x0a, 0x8d, 0x41, 0xb9] };
#[no_mangle]
pub static CLSID_SAXXMLReader30: GUID = GUID { Data1: 0x3124c396, Data2: 0xfb13, Data3: 0x4836, Data4: [0xa6, 0xad, 0x13, 0x17, 0xf1, 0x71, 0x36, 0x88] };
#[no_mangle]
pub static CLSID_SAXXMLReader40: GUID = GUID { Data1: 0x7c6e29bc, Data2: 0x8b8b, Data3: 0x4c3d, Data4: [0x85, 0x9e, 0xaf, 0x6c, 0xd1, 0x58, 0xbe, 0x0f] };
#[no_mangle]
pub static CLSID_SAXXMLReader60: GUID = GUID { Data1: 0x88d96a0c, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_ServerXMLHTTP: GUID = GUID { Data1: 0xafba6b42, Data2: 0x5692, Data3: 0x48ea, Data4: [0x81, 0x41, 0xdc, 0x51, 0x7d, 0xcf, 0x0e, 0xf1] };
#[no_mangle]
pub static CLSID_ServerXMLHTTP30: GUID = GUID { Data1: 0xafb40ffd, Data2: 0xb609, Data3: 0x40a3, Data4: [0x98, 0x28, 0xf8, 0x8b, 0xbe, 0x11, 0xe4, 0xe3] };
#[no_mangle]
pub static CLSID_ServerXMLHTTP40: GUID = GUID { Data1: 0x88d969c6, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_ServerXMLHTTP60: GUID = GUID { Data1: 0x88d96a0b, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_XMLHTTP: GUID = GUID { Data1: 0xf6d90f16, Data2: 0x9c73, Data3: 0x11d3, Data4: [0xb3, 0x2e, 0x00, 0xc0, 0x4f, 0x99, 0x0b, 0xb4] };
#[no_mangle]
pub static CLSID_XMLHTTP26: GUID = GUID { Data1: 0xf5078f1e, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLHTTP30: GUID = GUID { Data1: 0xf5078f35, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLHTTP40: GUID = GUID { Data1: 0x88d969c5, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_XMLHTTP60: GUID = GUID { Data1: 0x88d96a0a, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_XMLParser: GUID = GUID { Data1: 0xf5078f19, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLParser26: GUID = GUID { Data1: 0xf5078f20, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLParser30: GUID = GUID { Data1: 0xf5078f31, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLSchemaCache: GUID = GUID { Data1: 0x373984c9, Data2: 0xb845, Data3: 0x449b, Data4: [0x91, 0xe7, 0x45, 0xac, 0x83, 0x03, 0x6a, 0xde] };
#[no_mangle]
pub static CLSID_XMLSchemaCache26: GUID = GUID { Data1: 0xf5078f1d, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLSchemaCache30: GUID = GUID { Data1: 0xf5078f34, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XMLSchemaCache40: GUID = GUID { Data1: 0x88d969c2, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_XMLView: GUID = GUID { Data1: 0x48123bc4, Data2: 0x99d9, Data3: 0x11d1, Data4: [0xa6, 0xb3, 0x00, 0xc0, 0x4f, 0xd9, 0x15, 0x55] };
#[no_mangle]
pub static CLSID_XSLTemplate: GUID = GUID { Data1: 0x2933bf94, Data2: 0x7b36, Data3: 0x11d2, Data4: [0xb2, 0x0e, 0x00, 0xc0, 0x4f, 0x98, 0x3e, 0x60] };
#[no_mangle]
pub static CLSID_XSLTemplate26: GUID = GUID { Data1: 0xf5078f21, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XSLTemplate30: GUID = GUID { Data1: 0xf5078f36, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
#[no_mangle]
pub static CLSID_XSLTemplate40: GUID = GUID { Data1: 0x88d969c3, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static CLSID_XSLTemplate60: GUID = GUID { Data1: 0x88d96a08, Data2: 0xf192, Data3: 0x11d4, Data4: [0xa6, 0x5f, 0x00, 0x40, 0x96, 0x32, 0x51, 0xe5] };
#[no_mangle]
pub static IID_IMXAttributes: GUID = GUID { Data1: 0xf10d27cc, Data2: 0x3ec0, Data3: 0x415c, Data4: [0x8e, 0xd8, 0x77, 0xab, 0x1c, 0x5e, 0x72, 0x62] };
#[no_mangle]
pub static IID_IMXNamespaceManager: GUID = GUID { Data1: 0xc90352f6, Data2: 0x643c, Data3: 0x4fbc, Data4: [0xbb, 0x23, 0xe9, 0x96, 0xeb, 0x2d, 0x51, 0xfd] };
#[no_mangle]
pub static IID_IMXReaderControl: GUID = GUID { Data1: 0x808f4e35, Data2: 0x8d5a, Data3: 0x4fbe, Data4: [0x84, 0x66, 0x33, 0xa4, 0x12, 0x79, 0xed, 0x30] };
#[no_mangle]
pub static IID_IMXWriter: GUID = GUID { Data1: 0x4d7ff4ba, Data2: 0x1565, Data3: 0x4ea8, Data4: [0x94, 0xe1, 0x6e, 0x72, 0x4a, 0x46, 0xf9, 0x8d] };
#[no_mangle]
pub static IID_ISAXAttributes: GUID = GUID { Data1: 0xf078abe1, Data2: 0x45d2, Data3: 0x4832, Data4: [0x91, 0xea, 0x44, 0x66, 0xce, 0x2f, 0x25, 0xc9] };
#[no_mangle]
pub static IID_ISAXContentHandler: GUID = GUID { Data1: 0x1545cdfa, Data2: 0x9e4e, Data3: 0x4497, Data4: [0xa8, 0xa4, 0x2b, 0xf7, 0xd0, 0x11, 0x2c, 0x44] };
#[no_mangle]
pub static IID_ISAXDTDHandler: GUID = GUID { Data1: 0xe15c1baf, Data2: 0xafb3, Data3: 0x4d60, Data4: [0x8c, 0x36, 0x19, 0xa8, 0xc4, 0x5d, 0xef, 0xed] };
#[no_mangle]
pub static IID_ISAXDeclHandler: GUID = GUID { Data1: 0x862629ac, Data2: 0x771a, Data3: 0x47b2, Data4: [0x83, 0x37, 0x4e, 0x68, 0x43, 0xc1, 0xbe, 0x90] };
#[no_mangle]
pub static IID_ISAXErrorHandler: GUID = GUID { Data1: 0xa60511c4, Data2: 0xccf5, Data3: 0x479e, Data4: [0x98, 0xa3, 0xdc, 0x8d, 0xc5, 0x45, 0xb7, 0xd0] };
#[no_mangle]
pub static IID_ISAXLexicalHandler: GUID = GUID { Data1: 0x7f85d5f5, Data2: 0x47a8, Data3: 0x4497, Data4: [0xbd, 0xa5, 0x84, 0xba, 0x04, 0x81, 0x9e, 0xa6] };
#[no_mangle]
pub static IID_ISAXLocator: GUID = GUID { Data1: 0x9b7e472a, Data2: 0x0de4, Data3: 0x4640, Data4: [0xbf, 0xf3, 0x84, 0xd3, 0x8a, 0x05, 0x1c, 0x31] };
#[no_mangle]
pub static IID_ISAXXMLReader: GUID = GUID { Data1: 0xa4f96ed0, Data2: 0xf829, Data3: 0x476e, Data4: [0x81, 0xc0, 0xcd, 0xc7, 0xbd, 0x2a, 0x08, 0x02] };
#[no_mangle]
pub static IID_IServerXMLHTTPRequest: GUID = GUID { Data1: 0x2e9196bf, Data2: 0x13ba, Data3: 0x4dd4, Data4: [0x91, 0xca, 0x6c, 0x57, 0x1f, 0x28, 0x14, 0x95] };
#[no_mangle]
pub static IID_IVBMXNamespaceManager: GUID = GUID { Data1: 0xc90352f5, Data2: 0x643c, Data3: 0x4fbc, Data4: [0xbb, 0x23, 0xe9, 0x96, 0xeb, 0x2d, 0x51, 0xfd] };
#[no_mangle]
pub static IID_IVBSAXAttributes: GUID = GUID { Data1: 0x10dc0586, Data2: 0x132b, Data3: 0x4cac, Data4: [0x8b, 0xb3, 0xdb, 0x00, 0xac, 0x8b, 0x7e, 0xe0] };
#[no_mangle]
pub static IID_IVBSAXContentHandler: GUID = GUID { Data1: 0x2ed7290a, Data2: 0x4dd5, Data3: 0x4b46, Data4: [0xbb, 0x26, 0x4e, 0x41, 0x55, 0xe7, 0x7f, 0xaa] };
#[no_mangle]
pub static IID_IVBSAXDTDHandler: GUID = GUID { Data1: 0x24fb3297, Data2: 0x302d, Data3: 0x4620, Data4: [0xba, 0x39, 0x3a, 0x73, 0x2d, 0x85, 0x05, 0x58] };
#[no_mangle]
pub static IID_IVBSAXDeclHandler: GUID = GUID { Data1: 0xe8917260, Data2: 0x7579, Data3: 0x4be1, Data4: [0xb5, 0xdd, 0x7a, 0xfb, 0xfa, 0x6f, 0x07, 0x7b] };
#[no_mangle]
pub static IID_IVBSAXEntityResolver: GUID = GUID { Data1: 0x0c05d096, Data2: 0xf45b, Data3: 0x4aca, Data4: [0xad, 0x1a, 0xaa, 0x0b, 0xc2, 0x55, 0x18, 0xdc] };
#[no_mangle]
pub static IID_IVBSAXErrorHandler: GUID = GUID { Data1: 0xd963d3fe, Data2: 0x173c, Data3: 0x4862, Data4: [0x90, 0x95, 0xb9, 0x2f, 0x66, 0x99, 0x5f, 0x52] };
#[no_mangle]
pub static IID_IVBSAXLexicalHandler: GUID = GUID { Data1: 0x032aac35, Data2: 0x8c0e, Data3: 0x4d9d, Data4: [0x97, 0x9f, 0xe3, 0xb7, 0x02, 0x93, 0x55, 0x76] };
#[no_mangle]
pub static IID_IVBSAXLocator: GUID = GUID { Data1: 0x796e7ac5, Data2: 0x5aa2, Data3: 0x4eff, Data4: [0xac, 0xad, 0x3f, 0xaa, 0xf0, 0x1a, 0x32, 0x88] };
#[no_mangle]
pub static IID_IVBSAXXMLFilter: GUID = GUID { Data1: 0x1299eb1b, Data2: 0x5b88, Data3: 0x433e, Data4: [0x82, 0xde, 0x82, 0xca, 0x75, 0xad, 0x4e, 0x04] };
#[no_mangle]
pub static IID_IVBSAXXMLReader: GUID = GUID { Data1: 0x8c033caa, Data2: 0x6cd6, Data3: 0x4f73, Data4: [0xb7, 0x28, 0x45, 0x31, 0xaf, 0x74, 0x94, 0x5f] };
#[no_mangle]
pub static IID_IXMLDOMDocument2: GUID = GUID { Data1: 0x2933bf95, Data2: 0x7b36, Data3: 0x11d2, Data4: [0xb2, 0x0e, 0x00, 0xc0, 0x4f, 0x98, 0x3e, 0x60] };
#[no_mangle]
pub static IID_IXMLDOMDocument3: GUID = GUID { Data1: 0x2933bf96, Data2: 0x7b36, Data3: 0x11d2, Data4: [0xb2, 0x0e, 0x00, 0xc0, 0x4f, 0x98, 0x3e, 0x60] };
#[no_mangle]
pub static IID_IXMLDOMParseError2: GUID = GUID { Data1: 0x3efaa428, Data2: 0x272f, Data3: 0x11d2, Data4: [0x83, 0x6f, 0x00, 0x00, 0xf8, 0x7a, 0x77, 0x82] };
#[no_mangle]
pub static IID_IXMLDOMSchemaCollection: GUID = GUID { Data1: 0x373984c8, Data2: 0xb845, Data3: 0x449b, Data4: [0x91, 0xe7, 0x45, 0xac, 0x83, 0x03, 0x6a, 0xde] };
#[no_mangle]
pub static IID_IXMLDOMSchemaCollection2: GUID = GUID { Data1: 0x50ea08b0, Data2: 0xdd1b, Data3: 0x4664, Data4: [0x9a, 0x50, 0xc2, 0xf4, 0x0f, 0x4b, 0xd7, 0x9a] };
#[no_mangle]
pub static IID_IXMLDOMSelection: GUID = GUID { Data1: 0xaa634fc7, Data2: 0x5888, Data3: 0x44a7, Data4: [0xa2, 0x57, 0x3a, 0x47, 0x15, 0x0d, 0x3a, 0x0e] };
#[no_mangle]
pub static IID_IXMLHTTPRequest: GUID = GUID { Data1: 0xed8c108d, Data2: 0x4349, Data3: 0x11d2, Data4: [0x91, 0xa4, 0x00, 0xc0, 0x4f, 0x79, 0x69, 0xe8] };
#[no_mangle]
pub static IID_IXSLProcessor: GUID = GUID { Data1: 0x2933bf92, Data2: 0x7b36, Data3: 0x11d2, Data4: [0xb2, 0x0e, 0x00, 0xc0, 0x4f, 0x98, 0x3e, 0x60] };
#[no_mangle]
pub static IID_IXSLTemplate: GUID = GUID { Data1: 0x2933bf93, Data2: 0x7b36, Data3: 0x11d2, Data4: [0xb2, 0x0e, 0x00, 0xc0, 0x4f, 0x98, 0x3e, 0x60] };
#[no_mangle]
pub static LIBID_MSXML2: GUID = GUID { Data1: 0xf5078f18, Data2: 0xc551, Data3: 0x11d3, Data4: [0x89, 0xb9, 0x00, 0x00, 0xf8, 0x1f, 0xe2, 0x21] };
// ==== end INITGUID storage ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! InterlockedExchangeAdd { ($p0:expr, $p1:expr $(,)?) => { core::sync::atomic::AtomicI32::from_ptr(($p0) as *mut i32).fetch_add(($p1) as i32, core::sync::atomic::Ordering::SeqCst) as c_long }; }
pub use crate::InterlockedExchangeAdd;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as *const _ as *const c_void), (($p1) as *const _ as *const c_void), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; }
pub use crate::IsEqualCLSID;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! V_ISBYREF { ($p0:expr $(,)?) => { ((*$p0).n1.n2.vt & (VT_BYREF as VARTYPE)) }; }
pub use crate::V_ISBYREF;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! xmlXPathNodeSetItem { ($p0:expr, $p1:expr $(,)?) => { (if !($p0).is_null() && ($p1) >= 0 && ($p1) < (*$p0).nodeNr { *(*$p0).nodeTab.offset(($p1) as isize) } else { core::ptr::null_mut() }) }; }
pub use crate::xmlXPathNodeSetItem;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_BSTRREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pbstrVal }; } // gen:01ec1384c039
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I1 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.cVal }; } // gen:74fdc44e5de0
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VARIANTREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pvarVal }; } // gen:b322dad263ec
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
#[macro_export] macro_rules! xmlXPathNodeSetGetLength { ($p0:expr $(,)?) => { (if ($p0) as isize != 0 { (*$p0).nodeNr } else { 0 }) }; } // gen:435f9f6020b2
#[macro_export] macro_rules! xmlXPathReturnBoolean { ($p0:expr, $p1:expr $(,)?) => { valuePush((($p0) as _), ((xmlXPathNewBoolean((($p1) as _))) as _)) }; } // gen:dd0c88670294
#[macro_export] macro_rules! xmlXPathReturnNumber { ($p0:expr, $p1:expr $(,)?) => { valuePush((($p0) as _), ((xmlXPathNewFloat((($p1) as _))) as _)) }; } // gen:bd2d1cb36c80
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DISP_E_BADPARAMCOUNT: HRESULT = ((0x8002000Eu32) as HRESULT); // gen:d806c8c10a46
pub const DISP_E_TYPEMISMATCH: HRESULT = ((0x80020005u32) as HRESULT); // gen:beebef7fa6c9
pub const DISP_E_UNKNOWNNAME: HRESULT = ((0x80020006u32) as HRESULT); // gen:73760490f905
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_PENDING: HRESULT = ((0x8000000Au32) as HRESULT); // gen:4bb18c9e0f1c
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:ac6dac8d11ae
pub unsafe fn IBindCtx_GetObjectParam(This: *mut IBindCtx, pszKey: LPOLESTR, ppunk: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).GetObjectParam.unwrap_unchecked())(This, pszKey, ppunk) } // widl C wrapper
#[inline] // gen:6db572cfeb13
pub unsafe fn IBindCtx_RegisterObjectParam(This: *mut IBindCtx, pszKey: LPOLESTR, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).RegisterObjectParam.unwrap_unchecked())(This, pszKey, punk) } // widl C wrapper
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:54f09c37d6ef
pub unsafe fn IBindStatusCallback_AddRef(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:985b4f5e2372
pub unsafe fn IBindStatusCallback_GetBindInfo(This: *mut IBindStatusCallback, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT { ((*(*This).lpVtbl).GetBindInfo.unwrap_unchecked())(This, grfBINDF, pbindinfo) } // widl C wrapper
#[inline] // gen:4d6758cf95dc
pub unsafe fn IBindStatusCallback_OnDataAvailable(This: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT { ((*(*This).lpVtbl).OnDataAvailable.unwrap_unchecked())(This, grfBSCF, dwSize, pformatetc, pstgmed) } // widl C wrapper
#[inline] // gen:b8bc17fb05fa
pub unsafe fn IBindStatusCallback_OnProgress(This: *mut IBindStatusCallback, ulProgress: ULONG, ulProgressMax: ULONG, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).OnProgress.unwrap_unchecked())(This, ulProgress, ulProgressMax, ulStatusCode, szStatusText) } // widl C wrapper
#[inline] // gen:6944af63ec23
pub unsafe fn IBindStatusCallback_OnStartBinding(This: *mut IBindStatusCallback, dwReserved: DWORD, pib: *mut IBinding) -> HRESULT { ((*(*This).lpVtbl).OnStartBinding.unwrap_unchecked())(This, dwReserved, pib) } // widl C wrapper
#[inline] // gen:eacb33d15cb1
pub unsafe fn IBindStatusCallback_OnStopBinding(This: *mut IBindStatusCallback, hresult: HRESULT, szError: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).OnStopBinding.unwrap_unchecked())(This, hresult, szError) } // widl C wrapper
#[inline] // gen:a6bd7bae2c10
pub unsafe fn IBindStatusCallback_QueryInterface(This: *mut IBindStatusCallback, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:11bd4094608a
pub unsafe fn IBindStatusCallback_Release(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1d81a050d892
pub unsafe fn IBinding_Abort(This: *mut IBinding) -> HRESULT { ((*(*This).lpVtbl).Abort.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:63069879aafa
pub unsafe fn IBinding_AddRef(This: *mut IBinding) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6f2cf2711f28
pub unsafe fn IBinding_GetPriority(This: *mut IBinding, pnPriority: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetPriority.unwrap_unchecked())(This, pnPriority) } // widl C wrapper
#[inline] // gen:a9aec022a9e2
pub unsafe fn IBinding_Release(This: *mut IBinding) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f634459b65cf
pub unsafe fn IBinding_SetPriority(This: *mut IBinding, nPriority: LONG) -> HRESULT { ((*(*This).lpVtbl).SetPriority.unwrap_unchecked())(This, nPriority) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:59f044686fe4
pub unsafe fn IConnectionPointContainer_AddRef(This: *mut IConnectionPointContainer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9735df059a4c
pub unsafe fn IConnectionPointContainer_Release(This: *mut IConnectionPointContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c4d34dd7b029
pub unsafe fn IConnectionPoint_AddRef(This: *mut IConnectionPoint) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ce2e1583c751
pub unsafe fn IDispatchEx_GetDispID(This: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD, pid: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetDispID.unwrap_unchecked())(This, bstrName, grfdex, pid) } // widl C wrapper
#[inline] // gen:275113fa42e1
pub unsafe fn IDispatchEx_GetIDsOfNames(This: *mut IDispatchEx, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:7ec9163d00cd
pub unsafe fn IDispatchEx_GetTypeInfo(This: *mut IDispatchEx, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfo.unwrap_unchecked())(This, iTInfo, lcid, ppTInfo) } // widl C wrapper
#[inline] // gen:f6d49bb51e92
pub unsafe fn IDispatchEx_GetTypeInfoCount(This: *mut IDispatchEx, pctinfo: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoCount.unwrap_unchecked())(This, pctinfo) } // widl C wrapper
#[inline] // gen:ef27c97a2dc7
pub unsafe fn IDispatchEx_Invoke(This: *mut IDispatchEx, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:c93bd308af8f
pub unsafe fn IDispatchEx_InvokeEx(This: *mut IDispatchEx, id: DISPID, lcid: LCID, wFlags: WORD, pdp: *mut DISPPARAMS, pvarRes: *mut VARIANT, pei: *mut EXCEPINFO, pspCaller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).InvokeEx.unwrap_unchecked())(This, id, lcid, wFlags, pdp, pvarRes, pei, pspCaller) } // widl C wrapper
#[inline] // gen:26419aa8cc16
pub unsafe fn IDispatch_AddRef(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0e6599a31c2e
pub unsafe fn IDispatch_Invoke(This: *mut IDispatch, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:240c52cef6bf
pub unsafe fn IEnumVARIANT_AddRef(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5b606141b385
pub unsafe fn IEnumVARIANT_QueryInterface(This: *mut IEnumVARIANT, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:d2a9357e309b
pub unsafe fn IEnumVARIANT_Release(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1cb774043a62
pub unsafe fn IHTMLDocument2_Release(This: *mut IHTMLDocument2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d234cb1dac2d
pub unsafe fn IHTMLDocument2_get_URL(This: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_URL.unwrap_unchecked())(This, p) } // widl C wrapper
#[inline] // gen:5f2b0c90a3d2
pub unsafe fn IMXAttributes_AddRef(This: *mut IMXAttributes) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:026c060fe744
pub unsafe fn IMXAttributes_QueryInterface(This: *mut IMXAttributes, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7f6bdbd7119b
pub unsafe fn IMXAttributes_Release(This: *mut IMXAttributes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2496c1fca86f
pub unsafe fn IMXNamespaceManager_declarePrefix(This: *mut IMXNamespaceManager, prefix: *const WCHAR, namespaceURI: *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).declarePrefix.unwrap_unchecked())(This, prefix, namespaceURI) } // widl C wrapper
#[inline] // gen:04c15306e2ba
pub unsafe fn IMXWriter_AddRef(This: *mut IMXWriter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8dc0244f8d5c
pub unsafe fn IMXWriter_GetIDsOfNames(This: *mut IMXWriter, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:fcc14ea9c2ab
pub unsafe fn IMXWriter_GetTypeInfo(This: *mut IMXWriter, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfo.unwrap_unchecked())(This, iTInfo, lcid, ppTInfo) } // widl C wrapper
#[inline] // gen:432ced868e20
pub unsafe fn IMXWriter_GetTypeInfoCount(This: *mut IMXWriter, pctinfo: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoCount.unwrap_unchecked())(This, pctinfo) } // widl C wrapper
#[inline] // gen:063ee6ee2733
pub unsafe fn IMXWriter_Invoke(This: *mut IMXWriter, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:65d506594ceb
pub unsafe fn IMXWriter_QueryInterface(This: *mut IMXWriter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:3490f047e389
pub unsafe fn IMXWriter_Release(This: *mut IMXWriter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:a73daeddcc95
pub unsafe fn IMoniker_GetDisplayName(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, ppszDisplayName: *mut LPOLESTR) -> HRESULT { ((*(*This).lpVtbl).GetDisplayName.unwrap_unchecked())(This, pbc, pmkToLeft, ppszDisplayName) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:70a305e22dd1
pub unsafe fn IPersistMoniker_AddRef(This: *mut IPersistMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f08e00e09f2f
pub unsafe fn IPersistMoniker_Load(This: *mut IPersistMoniker, fFullyAvailable: BOOL, pimkName: *mut IMoniker, pibc: LPBC, grfMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, fFullyAvailable, pimkName, pibc, grfMode) } // widl C wrapper
#[inline] // gen:c9b916d18370
pub unsafe fn IPersistMoniker_QueryInterface(This: *mut IPersistMoniker, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:60406537ed07
pub unsafe fn IPersistMoniker_Release(This: *mut IPersistMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a9c253da850c
pub unsafe fn IPersistStreamInit_Load(This: *mut IPersistStreamInit, pStm: LPSTREAM) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:43d84d3dba3d
pub unsafe fn IPersistStreamInit_Release(This: *mut IPersistStreamInit) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:13bcdecdceff
pub unsafe fn IPersistStream_Load(This: *mut IPersistStream, pStm: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:02bc077604a3
pub unsafe fn IResponse_BinaryWrite(This: *mut IResponse, input: VARIANT) -> HRESULT { ((*(*This).lpVtbl).BinaryWrite.unwrap_unchecked())(This, input) } // widl C wrapper
#[inline] // gen:dc80d31924be
pub unsafe fn ISAXAttributes_AddRef(This: *mut ISAXAttributes) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:044e4107d46b
pub unsafe fn ISAXAttributes_QueryInterface(This: *mut ISAXAttributes, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:615416259213
pub unsafe fn ISAXAttributes_Release(This: *mut ISAXAttributes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b8b17738e97b
pub unsafe fn ISAXAttributes_getIndexFromName(This: *mut ISAXAttributes, pUri: *const WCHAR, cUriLength: ::core::ffi::c_int, pLocalName: *const WCHAR, cocalNameLength: ::core::ffi::c_int, index: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getIndexFromName.unwrap_unchecked())(This, pUri, cUriLength, pLocalName, cocalNameLength, index) } // widl C wrapper
#[inline] // gen:e45b4741ffc9
pub unsafe fn ISAXAttributes_getIndexFromQName(This: *mut ISAXAttributes, pQName: *const WCHAR, nQNameLength: ::core::ffi::c_int, index: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getIndexFromQName.unwrap_unchecked())(This, pQName, nQNameLength, index) } // widl C wrapper
#[inline] // gen:8649bf1f2e3d
pub unsafe fn ISAXAttributes_getLength(This: *mut ISAXAttributes, length: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getLength.unwrap_unchecked())(This, length) } // widl C wrapper
#[inline] // gen:a2bab4b050f6
pub unsafe fn ISAXAttributes_getLocalName(This: *mut ISAXAttributes, nIndex: ::core::ffi::c_int, pLocalName: *mut *const WCHAR, pLocalNameLength: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getLocalName.unwrap_unchecked())(This, nIndex, pLocalName, pLocalNameLength) } // widl C wrapper
#[inline] // gen:6c05ec4f4ace
pub unsafe fn ISAXAttributes_getQName(This: *mut ISAXAttributes, nIndex: ::core::ffi::c_int, pQName: *mut *const WCHAR, pQNameLength: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getQName.unwrap_unchecked())(This, nIndex, pQName, pQNameLength) } // widl C wrapper
#[inline] // gen:bc536cdff8d7
pub unsafe fn ISAXAttributes_getType(This: *mut ISAXAttributes, nIndex: ::core::ffi::c_int, pType: *mut *const WCHAR, pTypeLength: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getType.unwrap_unchecked())(This, nIndex, pType, pTypeLength) } // widl C wrapper
#[inline] // gen:6cc525413721
pub unsafe fn ISAXAttributes_getTypeFromName(This: *mut ISAXAttributes, pUri: *const WCHAR, nUri: ::core::ffi::c_int, pLocalName: *const WCHAR, nLocalName: ::core::ffi::c_int, pType: *mut *const WCHAR, nType: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getTypeFromName.unwrap_unchecked())(This, pUri, nUri, pLocalName, nLocalName, pType, nType) } // widl C wrapper
#[inline] // gen:0f5140718278
pub unsafe fn ISAXAttributes_getTypeFromQName(This: *mut ISAXAttributes, pQName: *const WCHAR, nQName: ::core::ffi::c_int, pType: *mut *const WCHAR, nType: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getTypeFromQName.unwrap_unchecked())(This, pQName, nQName, pType, nType) } // widl C wrapper
#[inline] // gen:29fd8c930b29
pub unsafe fn ISAXAttributes_getURI(This: *mut ISAXAttributes, nIndex: ::core::ffi::c_int, pUrl: *mut *const WCHAR, pUriSize: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getURI.unwrap_unchecked())(This, nIndex, pUrl, pUriSize) } // widl C wrapper
#[inline] // gen:8e6b6a5fa40f
pub unsafe fn ISAXAttributes_getValue(This: *mut ISAXAttributes, nIndex: ::core::ffi::c_int, pValue: *mut *const WCHAR, nValue: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getValue.unwrap_unchecked())(This, nIndex, pValue, nValue) } // widl C wrapper
#[inline] // gen:67cc9cb70692
pub unsafe fn ISAXAttributes_getValueFromName(This: *mut ISAXAttributes, pUri: *const WCHAR, nUri: ::core::ffi::c_int, pLocalName: *const WCHAR, nLocalName: ::core::ffi::c_int, pValue: *mut *const WCHAR, nValue: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getValueFromName.unwrap_unchecked())(This, pUri, nUri, pLocalName, nLocalName, pValue, nValue) } // widl C wrapper
#[inline] // gen:bce5a840bf6b
pub unsafe fn ISAXAttributes_getValueFromQName(This: *mut ISAXAttributes, pQName: *const WCHAR, nQName: ::core::ffi::c_int, pValue: *mut *const WCHAR, nValue: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getValueFromQName.unwrap_unchecked())(This, pQName, nQName, pValue, nValue) } // widl C wrapper
#[inline] // gen:80fc188bc1c9
pub unsafe fn ISAXContentHandler_characters(This: *mut ISAXContentHandler, pChars: *const WCHAR, nChars: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).characters.unwrap_unchecked())(This, pChars, nChars) } // widl C wrapper
#[inline] // gen:1cfa67db16c1
pub unsafe fn ISAXContentHandler_endDocument(This: *mut ISAXContentHandler) -> HRESULT { ((*(*This).lpVtbl).endDocument.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7323dfed1722
pub unsafe fn ISAXContentHandler_endElement(This: *mut ISAXContentHandler, pNamespaceUri: *const WCHAR, nNamespaceUri: ::core::ffi::c_int, pLocalName: *const WCHAR, nLocalName: ::core::ffi::c_int, pQName: *const WCHAR, nQName: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).endElement.unwrap_unchecked())(This, pNamespaceUri, nNamespaceUri, pLocalName, nLocalName, pQName, nQName) } // widl C wrapper
#[inline] // gen:8077c1754d11
pub unsafe fn ISAXContentHandler_endPrefixMapping(This: *mut ISAXContentHandler, pPrefix: *const WCHAR, nPrefix: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).endPrefixMapping.unwrap_unchecked())(This, pPrefix, nPrefix) } // widl C wrapper
#[inline] // gen:3c52a858ebf3
pub unsafe fn ISAXContentHandler_ignorableWhitespace(This: *mut ISAXContentHandler, pChars: *const WCHAR, nChars: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).ignorableWhitespace.unwrap_unchecked())(This, pChars, nChars) } // widl C wrapper
#[inline] // gen:5ba51e1bbf74
pub unsafe fn ISAXContentHandler_processingInstruction(This: *mut ISAXContentHandler, pTarget: *const WCHAR, nTarget: ::core::ffi::c_int, pData: *const WCHAR, nData: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).processingInstruction.unwrap_unchecked())(This, pTarget, nTarget, pData, nData) } // widl C wrapper
#[inline] // gen:edb121ad40e6
pub unsafe fn ISAXContentHandler_putDocumentLocator(This: *mut ISAXContentHandler, pLocator: *mut ISAXLocator) -> HRESULT { ((*(*This).lpVtbl).putDocumentLocator.unwrap_unchecked())(This, pLocator) } // widl C wrapper
#[inline] // gen:b0204640e581
pub unsafe fn ISAXContentHandler_skippedEntity(This: *mut ISAXContentHandler, pName: *const WCHAR, nName: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).skippedEntity.unwrap_unchecked())(This, pName, nName) } // widl C wrapper
#[inline] // gen:f02c824f250a
pub unsafe fn ISAXContentHandler_startDocument(This: *mut ISAXContentHandler) -> HRESULT { ((*(*This).lpVtbl).startDocument.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:028652cb086c
pub unsafe fn ISAXContentHandler_startElement(This: *mut ISAXContentHandler, pNamespaceUri: *const WCHAR, nNamespaceUri: ::core::ffi::c_int, pLocalName: *const WCHAR, nLocalName: ::core::ffi::c_int, pQName: *const WCHAR, nQName: ::core::ffi::c_int, pAttr: *mut ISAXAttributes) -> HRESULT { ((*(*This).lpVtbl).startElement.unwrap_unchecked())(This, pNamespaceUri, nNamespaceUri, pLocalName, nLocalName, pQName, nQName, pAttr) } // widl C wrapper
#[inline] // gen:05f9ec18b4b6
pub unsafe fn ISAXContentHandler_startPrefixMapping(This: *mut ISAXContentHandler, pPrefix: *const WCHAR, nPrefix: ::core::ffi::c_int, pUri: *const WCHAR, nUri: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).startPrefixMapping.unwrap_unchecked())(This, pPrefix, nPrefix, pUri, nUri) } // widl C wrapper
#[inline] // gen:90cd9a34027c
pub unsafe fn ISAXDTDHandler_notationDecl(This: *mut ISAXDTDHandler, pName: *const WCHAR, nName: ::core::ffi::c_int, pPublicId: *const WCHAR, nPublicId: ::core::ffi::c_int, pSystemId: *const WCHAR, nSystemId: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).notationDecl.unwrap_unchecked())(This, pName, nName, pPublicId, nPublicId, pSystemId, nSystemId) } // widl C wrapper
#[inline] // gen:dd7b85544036
pub unsafe fn ISAXDTDHandler_unparsedEntityDecl(This: *mut ISAXDTDHandler, pName: *const WCHAR, nName: ::core::ffi::c_int, pPublicId: *const WCHAR, nPublicId: ::core::ffi::c_int, pSystemId: *const WCHAR, nSystemId: ::core::ffi::c_int, pNotationName: *const WCHAR, nNotationName: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).unparsedEntityDecl.unwrap_unchecked())(This, pName, nName, pPublicId, nPublicId, pSystemId, nSystemId, pNotationName, nNotationName) } // widl C wrapper
#[inline] // gen:2c452813a472
pub unsafe fn ISAXDeclHandler_attributeDecl(This: *mut ISAXDeclHandler, pElementName: *const WCHAR, nElementName: ::core::ffi::c_int, pAttributeName: *const WCHAR, nAttributeName: ::core::ffi::c_int, pType: *const WCHAR, nType: ::core::ffi::c_int, pValueDefault: *const WCHAR, nValueDefault: ::core::ffi::c_int, pValue: *const WCHAR, nValue: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).attributeDecl.unwrap_unchecked())(This, pElementName, nElementName, pAttributeName, nAttributeName, pType, nType, pValueDefault, nValueDefault, pValue, nValue) } // widl C wrapper
#[inline] // gen:ea110686c3b7
pub unsafe fn ISAXDeclHandler_elementDecl(This: *mut ISAXDeclHandler, pName: *const WCHAR, nName: ::core::ffi::c_int, pModel: *const WCHAR, nModel: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).elementDecl.unwrap_unchecked())(This, pName, nName, pModel, nModel) } // widl C wrapper
#[inline] // gen:9f0e3a6823dc
pub unsafe fn ISAXDeclHandler_externalEntityDecl(This: *mut ISAXDeclHandler, pName: *const WCHAR, nName: ::core::ffi::c_int, pPublicId: *const WCHAR, nPublicId: ::core::ffi::c_int, pSystemId: *const WCHAR, nSystemId: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).externalEntityDecl.unwrap_unchecked())(This, pName, nName, pPublicId, nPublicId, pSystemId, nSystemId) } // widl C wrapper
#[inline] // gen:e171ab2a999c
pub unsafe fn ISAXDeclHandler_internalEntityDecl(This: *mut ISAXDeclHandler, pName: *const WCHAR, nName: ::core::ffi::c_int, pValue: *const WCHAR, nValue: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).internalEntityDecl.unwrap_unchecked())(This, pName, nName, pValue, nValue) } // widl C wrapper
#[inline] // gen:922d5cd31ef7
pub unsafe fn ISAXErrorHandler_fatalError(This: *mut ISAXErrorHandler, pLocator: *mut ISAXLocator, pErrorMessage: *const WCHAR, hrErrorCode: HRESULT) -> HRESULT { ((*(*This).lpVtbl).fatalError.unwrap_unchecked())(This, pLocator, pErrorMessage, hrErrorCode) } // widl C wrapper
#[inline] // gen:b5319417120e
pub unsafe fn ISAXLexicalHandler_comment(This: *mut ISAXLexicalHandler, pChars: *const WCHAR, nChars: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).comment.unwrap_unchecked())(This, pChars, nChars) } // widl C wrapper
#[inline] // gen:0d803db39265
pub unsafe fn ISAXLexicalHandler_endCDATA(This: *mut ISAXLexicalHandler) -> HRESULT { ((*(*This).lpVtbl).endCDATA.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fe527484059b
pub unsafe fn ISAXLexicalHandler_endDTD(This: *mut ISAXLexicalHandler) -> HRESULT { ((*(*This).lpVtbl).endDTD.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:20f6e629cb0d
pub unsafe fn ISAXLexicalHandler_endEntity(This: *mut ISAXLexicalHandler, pName: *const WCHAR, nName: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).endEntity.unwrap_unchecked())(This, pName, nName) } // widl C wrapper
#[inline] // gen:ef0b8e2f9405
pub unsafe fn ISAXLexicalHandler_startCDATA(This: *mut ISAXLexicalHandler) -> HRESULT { ((*(*This).lpVtbl).startCDATA.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b68930477fc0
pub unsafe fn ISAXLexicalHandler_startDTD(This: *mut ISAXLexicalHandler, pName: *const WCHAR, nName: ::core::ffi::c_int, pPublicId: *const WCHAR, nPublicId: ::core::ffi::c_int, pSystemId: *const WCHAR, nSystemId: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).startDTD.unwrap_unchecked())(This, pName, nName, pPublicId, nPublicId, pSystemId, nSystemId) } // widl C wrapper
#[inline] // gen:46fa987c9f38
pub unsafe fn ISAXLexicalHandler_startEntity(This: *mut ISAXLexicalHandler, pName: *const WCHAR, nName: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).startEntity.unwrap_unchecked())(This, pName, nName) } // widl C wrapper
#[inline] // gen:49a4e40414ef
pub unsafe fn ISAXLocator_AddRef(This: *mut ISAXLocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4dbbdf8f47bf
pub unsafe fn ISAXLocator_QueryInterface(This: *mut ISAXLocator, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7e0f6a9cf6d5
pub unsafe fn ISAXLocator_Release(This: *mut ISAXLocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:637eee03ceee
pub unsafe fn ISAXLocator_getColumnNumber(This: *mut ISAXLocator, nColumn: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getColumnNumber.unwrap_unchecked())(This, nColumn) } // widl C wrapper
#[inline] // gen:94d42b7b5450
pub unsafe fn ISAXLocator_getLineNumber(This: *mut ISAXLocator, nLine: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getLineNumber.unwrap_unchecked())(This, nLine) } // widl C wrapper
#[inline] // gen:7a1324fa7dee
pub unsafe fn ISAXLocator_getPublicId(This: *mut ISAXLocator, publicId: *mut *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).getPublicId.unwrap_unchecked())(This, publicId) } // widl C wrapper
#[inline] // gen:f1a20fb3ce2e
pub unsafe fn ISAXLocator_getSystemId(This: *mut ISAXLocator, systemId: *mut *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).getSystemId.unwrap_unchecked())(This, systemId) } // widl C wrapper
#[inline] // gen:d85955289b8a
pub unsafe fn ISAXXMLReader_AddRef(This: *mut ISAXXMLReader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:546e4e45e736
pub unsafe fn ISAXXMLReader_Release(This: *mut ISAXXMLReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6322fb22276b
pub unsafe fn ISAXXMLReader_getFeature(This: *mut ISAXXMLReader, pFeature: *const WCHAR, pValue: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).getFeature.unwrap_unchecked())(This, pFeature, pValue) } // widl C wrapper
#[inline] // gen:5aef3096803f
pub unsafe fn ISAXXMLReader_putBaseURL(This: *mut ISAXXMLReader, pBaseUrl: *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).putBaseURL.unwrap_unchecked())(This, pBaseUrl) } // widl C wrapper
#[inline] // gen:d93deb57fd7a
pub unsafe fn ISAXXMLReader_putFeature(This: *mut ISAXXMLReader, pFeature: *const WCHAR, vfValue: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).putFeature.unwrap_unchecked())(This, pFeature, vfValue) } // widl C wrapper
#[inline] // gen:556b76a455ff
pub unsafe fn ISAXXMLReader_putSecureBaseURL(This: *mut ISAXXMLReader, secureBaseUrl: *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).putSecureBaseURL.unwrap_unchecked())(This, secureBaseUrl) } // widl C wrapper
#[inline] // gen:08e2ac9e2916
pub unsafe fn ISequentialStream_AddRef(This: *mut ISequentialStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cae3e2464e61
pub unsafe fn ISequentialStream_Read(This: *mut ISequentialStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:e4494f9957e2
pub unsafe fn ISequentialStream_Release(This: *mut ISequentialStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:32180efa9531
pub unsafe fn ISequentialStream_Write(This: *mut ISequentialStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8748b95f2e30
pub unsafe fn IServiceProvider_Release(This: *mut IServiceProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f65aad61261f
pub unsafe fn IStream_Clone(This: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppstm) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:91f93ee7e43d
pub unsafe fn ISupportErrorInfo_AddRef(This: *mut ISupportErrorInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:beaaa87989d4
pub unsafe fn ITypeInfo_GetDocumentation(This: *mut ITypeInfo, memid: MEMBERID, pBstrName: *mut BSTR, pBstrDocString: *mut BSTR, pdwHelpContext: *mut DWORD, pBstrHelpFile: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetDocumentation.unwrap_unchecked())(This, memid, pBstrName, pBstrDocString, pdwHelpContext, pBstrHelpFile) } // widl C wrapper
#[inline] // gen:cc9f6088a104
pub unsafe fn ITypeInfo_GetFuncDesc(This: *mut ITypeInfo, index: UINT, ppFuncDesc: *mut *mut FUNCDESC) -> HRESULT { ((*(*This).lpVtbl).GetFuncDesc.unwrap_unchecked())(This, index, ppFuncDesc) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:5f2092d45c2f
pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b74bd070afb
pub unsafe fn ITypeInfo_ReleaseFuncDesc(This: *mut ITypeInfo, pFuncDesc: *mut FUNCDESC) { ((*(*This).lpVtbl).ReleaseFuncDesc.unwrap_unchecked())(This, pFuncDesc) } // widl C wrapper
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
#[inline] // gen:f50e464d1e14
pub unsafe fn IUriBuilder_CreateUri(This: *mut IUriBuilder, dwCreateFlags: DWORD, dwAllowEncodingPropertyMask: DWORD, dwReserved: DWORD_PTR, ppIUri: *mut *mut IUri) -> HRESULT { ((*(*This).lpVtbl).CreateUri.unwrap_unchecked())(This, dwCreateFlags, dwAllowEncodingPropertyMask, dwReserved, ppIUri) } // widl C wrapper
#[inline] // gen:f6d714db3d2a
pub unsafe fn IUriBuilder_Release(This: *mut IUriBuilder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:85643e78c6ac
pub unsafe fn IUriBuilder_SetPassword(This: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetPassword.unwrap_unchecked())(This, pwzNewValue) } // widl C wrapper
#[inline] // gen:972442c5a537
pub unsafe fn IUriBuilder_SetUserName(This: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetUserName.unwrap_unchecked())(This, pwzNewValue) } // widl C wrapper
#[inline] // gen:fe841f2f4159
pub unsafe fn IUri_AddRef(This: *mut IUri) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:77c3e441deeb
pub unsafe fn IUri_GetHost(This: *mut IUri, pbstrHost: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetHost.unwrap_unchecked())(This, pbstrHost) } // widl C wrapper
#[inline] // gen:4c27253bc110
pub unsafe fn IUri_GetPropertyBSTR(This: *mut IUri, uriProp: Uri_PROPERTY, pbstrProperty: *mut BSTR, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetPropertyBSTR.unwrap_unchecked())(This, uriProp, pbstrProperty, dwFlags) } // widl C wrapper
#[inline] // gen:940c2b48cde7
pub unsafe fn IUri_GetRawUri(This: *mut IUri, pbstrRawUri: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetRawUri.unwrap_unchecked())(This, pbstrRawUri) } // widl C wrapper
#[inline] // gen:aa77d834f652
pub unsafe fn IUri_GetScheme(This: *mut IUri, pdwScheme: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetScheme.unwrap_unchecked())(This, pdwScheme) } // widl C wrapper
#[inline] // gen:599d481a5021
pub unsafe fn IUri_Release(This: *mut IUri) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:33873ca71053
pub unsafe fn IVBMXNamespaceManager_AddRef(This: *mut IVBMXNamespaceManager) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d802b18f88c6
pub unsafe fn IVBMXNamespaceManager_QueryInterface(This: *mut IVBMXNamespaceManager, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aea957959b52
pub unsafe fn IVBMXNamespaceManager_Release(This: *mut IVBMXNamespaceManager) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:70c5f1aaf20a
pub unsafe fn IVBMXNamespaceManager_get_allowOverride(This: *mut IVBMXNamespaceManager, fOverride: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).get_allowOverride.unwrap_unchecked())(This, fOverride) } // widl C wrapper
#[inline] // gen:858fdac6acfe
pub unsafe fn IVBMXNamespaceManager_popContext(This: *mut IVBMXNamespaceManager) -> HRESULT { ((*(*This).lpVtbl).popContext.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4f1b39d68a66
pub unsafe fn IVBMXNamespaceManager_pushContext(This: *mut IVBMXNamespaceManager) -> HRESULT { ((*(*This).lpVtbl).pushContext.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cd216b6d99cf
pub unsafe fn IVBMXNamespaceManager_pushNodeContext(This: *mut IVBMXNamespaceManager, contextNode: *mut IXMLDOMNode, fDeep: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).pushNodeContext.unwrap_unchecked())(This, contextNode, fDeep) } // widl C wrapper
#[inline] // gen:b26d7b039c26
pub unsafe fn IVBMXNamespaceManager_put_allowOverride(This: *mut IVBMXNamespaceManager, fOverride: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_allowOverride.unwrap_unchecked())(This, fOverride) } // widl C wrapper
#[inline] // gen:438399d973ce
pub unsafe fn IVBMXNamespaceManager_reset(This: *mut IVBMXNamespaceManager) -> HRESULT { ((*(*This).lpVtbl).reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2a38e5bef940
pub unsafe fn IVBSAXAttributes_getQName(This: *mut IVBSAXAttributes, nIndex: ::core::ffi::c_int, QName: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).getQName.unwrap_unchecked())(This, nIndex, QName) } // widl C wrapper
#[inline] // gen:b52334e929c9
pub unsafe fn IVBSAXAttributes_getValue(This: *mut IVBSAXAttributes, nIndex: ::core::ffi::c_int, value: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).getValue.unwrap_unchecked())(This, nIndex, value) } // widl C wrapper
#[inline] // gen:51a3228ea0d7
pub unsafe fn IVBSAXAttributes_get_length(This: *mut IVBSAXAttributes, nLength: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).get_length.unwrap_unchecked())(This, nLength) } // widl C wrapper
#[inline] // gen:d3e68b2d885b
pub unsafe fn IVBSAXContentHandler_characters(This: *mut IVBSAXContentHandler, chars: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).characters.unwrap_unchecked())(This, chars) } // widl C wrapper
#[inline] // gen:8fe061776a78
pub unsafe fn IVBSAXContentHandler_endDocument(This: *mut IVBSAXContentHandler) -> HRESULT { ((*(*This).lpVtbl).endDocument.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95eafb64144e
pub unsafe fn IVBSAXContentHandler_endElement(This: *mut IVBSAXContentHandler, namespaceURI: *mut BSTR, localName: *mut BSTR, strQName: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).endElement.unwrap_unchecked())(This, namespaceURI, localName, strQName) } // widl C wrapper
#[inline] // gen:ea678ea66c9e
pub unsafe fn IVBSAXContentHandler_endPrefixMapping(This: *mut IVBSAXContentHandler, prefix: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).endPrefixMapping.unwrap_unchecked())(This, prefix) } // widl C wrapper
#[inline] // gen:f9fcd90131db
pub unsafe fn IVBSAXContentHandler_putref_documentLocator(This: *mut IVBSAXContentHandler, oLocator: *mut IVBSAXLocator) -> HRESULT { ((*(*This).lpVtbl).putref_documentLocator.unwrap_unchecked())(This, oLocator) } // widl C wrapper
#[inline] // gen:3b40cd251ef0
pub unsafe fn IVBSAXContentHandler_startDocument(This: *mut IVBSAXContentHandler) -> HRESULT { ((*(*This).lpVtbl).startDocument.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:83ffa2990255
pub unsafe fn IVBSAXContentHandler_startElement(This: *mut IVBSAXContentHandler, namespaceURI: *mut BSTR, localName: *mut BSTR, QName: *mut BSTR, oAttributes: *mut IVBSAXAttributes) -> HRESULT { ((*(*This).lpVtbl).startElement.unwrap_unchecked())(This, namespaceURI, localName, QName, oAttributes) } // widl C wrapper
#[inline] // gen:b75ec1c9f0f8
pub unsafe fn IVBSAXContentHandler_startPrefixMapping(This: *mut IVBSAXContentHandler, prefix: *mut BSTR, uri: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).startPrefixMapping.unwrap_unchecked())(This, prefix, uri) } // widl C wrapper
#[inline] // gen:a4aabea61da9
pub unsafe fn IVBSAXErrorHandler_fatalError(This: *mut IVBSAXErrorHandler, locator: *mut IVBSAXLocator, errorMessage: *mut BSTR, errorCode: LONG) -> HRESULT { ((*(*This).lpVtbl).fatalError.unwrap_unchecked())(This, locator, errorMessage, errorCode) } // widl C wrapper
#[inline] // gen:ab7accddcb2f
pub unsafe fn IVBSAXLexicalHandler_comment(This: *mut IVBSAXLexicalHandler, chars: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).comment.unwrap_unchecked())(This, chars) } // widl C wrapper
#[inline] // gen:21ecb28f2d71
pub unsafe fn IVBSAXLexicalHandler_endCDATA(This: *mut IVBSAXLexicalHandler) -> HRESULT { ((*(*This).lpVtbl).endCDATA.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9094fb364673
pub unsafe fn IVBSAXLexicalHandler_startCDATA(This: *mut IVBSAXLexicalHandler) -> HRESULT { ((*(*This).lpVtbl).startCDATA.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d7bb1c4256d
pub unsafe fn IVBSAXLocator_AddRef(This: *mut IVBSAXLocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:01affbbb4d81
pub unsafe fn IVBSAXLocator_QueryInterface(This: *mut IVBSAXLocator, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:d39e83608085
pub unsafe fn IVBSAXLocator_Release(This: *mut IVBSAXLocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ad0a047d45c
pub unsafe fn IVBSAXXMLReader_AddRef(This: *mut IVBSAXXMLReader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6c260105f8d3
pub unsafe fn IVBSAXXMLReader_QueryInterface(This: *mut IVBSAXXMLReader, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cf2e8de1ad59
pub unsafe fn IVBSAXXMLReader_Release(This: *mut IVBSAXXMLReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f5d2f99a67c1
pub unsafe fn IXMLDOMAttribute_AddRef(This: *mut IXMLDOMAttribute) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ae4fb3379908
pub unsafe fn IXMLDOMAttribute_get_nodeName(This: *mut IXMLDOMAttribute, name: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_nodeName.unwrap_unchecked())(This, name) } // widl C wrapper
#[inline] // gen:0a0197aedae5
pub unsafe fn IXMLDOMAttribute_get_nodeValue(This: *mut IXMLDOMAttribute, value: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_nodeValue.unwrap_unchecked())(This, value) } // widl C wrapper
#[inline] // gen:555f2eb8322f
pub unsafe fn IXMLDOMAttribute_get_ownerDocument(This: *mut IXMLDOMAttribute, DOMDocument: *mut *mut IXMLDOMDocument) -> HRESULT { ((*(*This).lpVtbl).get_ownerDocument.unwrap_unchecked())(This, DOMDocument) } // widl C wrapper
#[inline] // gen:f42f0ae4d0ba
pub unsafe fn IXMLDOMAttribute_get_prefix(This: *mut IXMLDOMAttribute, prefixString: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_prefix.unwrap_unchecked())(This, prefixString) } // widl C wrapper
#[inline] // gen:0aeb1df7ef4b
pub unsafe fn IXMLDOMAttribute_get_value(This: *mut IXMLDOMAttribute, attributeValue: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_value.unwrap_unchecked())(This, attributeValue) } // widl C wrapper
#[inline] // gen:122d3edf586c
pub unsafe fn IXMLDOMCDATASection_AddRef(This: *mut IXMLDOMCDATASection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f830dd00bd2a
pub unsafe fn IXMLDOMCDATASection_appendData(This: *mut IXMLDOMCDATASection, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).appendData.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:4ced7de9b5b2
pub unsafe fn IXMLDOMCDATASection_deleteData(This: *mut IXMLDOMCDATASection, offset: LONG, count: LONG) -> HRESULT { ((*(*This).lpVtbl).deleteData.unwrap_unchecked())(This, offset, count) } // widl C wrapper
#[inline] // gen:16151dba5227
pub unsafe fn IXMLDOMCDATASection_get_data(This: *mut IXMLDOMCDATASection, data: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_data.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:505149fc7c77
pub unsafe fn IXMLDOMCDATASection_get_length(This: *mut IXMLDOMCDATASection, dataLength: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_length.unwrap_unchecked())(This, dataLength) } // widl C wrapper
#[inline] // gen:1454ac307c90
pub unsafe fn IXMLDOMCDATASection_get_nodeValue(This: *mut IXMLDOMCDATASection, value: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_nodeValue.unwrap_unchecked())(This, value) } // widl C wrapper
#[inline] // gen:965cdd9fe738
pub unsafe fn IXMLDOMCDATASection_get_ownerDocument(This: *mut IXMLDOMCDATASection, DOMDocument: *mut *mut IXMLDOMDocument) -> HRESULT { ((*(*This).lpVtbl).get_ownerDocument.unwrap_unchecked())(This, DOMDocument) } // widl C wrapper
#[inline] // gen:8e95bb573afe
pub unsafe fn IXMLDOMCDATASection_get_parentNode(This: *mut IXMLDOMCDATASection, parent: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).get_parentNode.unwrap_unchecked())(This, parent) } // widl C wrapper
#[inline] // gen:25ea5493d5fe
pub unsafe fn IXMLDOMCDATASection_insertData(This: *mut IXMLDOMCDATASection, offset: LONG, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).insertData.unwrap_unchecked())(This, offset, data) } // widl C wrapper
#[inline] // gen:c1b90aa80192
pub unsafe fn IXMLDOMCDATASection_put_data(This: *mut IXMLDOMCDATASection, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).put_data.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:fb25d67fed88
pub unsafe fn IXMLDOMCDATASection_substringData(This: *mut IXMLDOMCDATASection, offset: LONG, count: LONG, data: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).substringData.unwrap_unchecked())(This, offset, count, data) } // widl C wrapper
#[inline] // gen:b20583f63e5f
pub unsafe fn IXMLDOMComment_AddRef(This: *mut IXMLDOMComment) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a53f1ab6da3e
pub unsafe fn IXMLDOMComment_appendData(This: *mut IXMLDOMComment, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).appendData.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:b07093c0b849
pub unsafe fn IXMLDOMComment_deleteData(This: *mut IXMLDOMComment, offset: LONG, count: LONG) -> HRESULT { ((*(*This).lpVtbl).deleteData.unwrap_unchecked())(This, offset, count) } // widl C wrapper
#[inline] // gen:7a37201dedd1
pub unsafe fn IXMLDOMComment_get_data(This: *mut IXMLDOMComment, data: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_data.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:cbcf5cbf6829
pub unsafe fn IXMLDOMComment_get_length(This: *mut IXMLDOMComment, dataLength: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_length.unwrap_unchecked())(This, dataLength) } // widl C wrapper
#[inline] // gen:8edb599298ac
pub unsafe fn IXMLDOMComment_get_nodeValue(This: *mut IXMLDOMComment, value: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_nodeValue.unwrap_unchecked())(This, value) } // widl C wrapper
#[inline] // gen:f0c981a2aa9d
pub unsafe fn IXMLDOMComment_insertData(This: *mut IXMLDOMComment, offset: LONG, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).insertData.unwrap_unchecked())(This, offset, data) } // widl C wrapper
#[inline] // gen:0bdc2e1e5790
pub unsafe fn IXMLDOMComment_put_data(This: *mut IXMLDOMComment, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).put_data.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:4221c1454ad4
pub unsafe fn IXMLDOMComment_substringData(This: *mut IXMLDOMComment, offset: LONG, count: LONG, data: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).substringData.unwrap_unchecked())(This, offset, count, data) } // widl C wrapper
#[inline] // gen:afe5282f01f4
pub unsafe fn IXMLDOMDocument3_AddRef(This: *mut IXMLDOMDocument3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2a78bcb70225
pub unsafe fn IXMLDOMDocument3_QueryInterface(This: *mut IXMLDOMDocument3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e1ec40001021
pub unsafe fn IXMLDOMDocument3_Release(This: *mut IXMLDOMDocument3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7809156b3654
pub unsafe fn IXMLDOMDocument3_createNode(This: *mut IXMLDOMDocument3, var: VARIANT, name: BSTR, uri: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).createNode.unwrap_unchecked())(This, var, name, uri, node) } // widl C wrapper
#[inline] // gen:631cfb5efca5
pub unsafe fn IXMLDOMDocument3_get_firstChild(This: *mut IXMLDOMDocument3, domNode: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).get_firstChild.unwrap_unchecked())(This, domNode) } // widl C wrapper
#[inline] // gen:1e574e66bdf9
pub unsafe fn IXMLDOMDocument3_get_readyState(This: *mut IXMLDOMDocument3, value: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_readyState.unwrap_unchecked())(This, value) } // widl C wrapper
#[inline] // gen:a9bb849acdd4
pub unsafe fn IXMLDOMDocument3_get_schemas(This: *mut IXMLDOMDocument3, var1: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_schemas.unwrap_unchecked())(This, var1) } // widl C wrapper
#[inline] // gen:7ea239f0f372
pub unsafe fn IXMLDOMDocument3_get_xml(This: *mut IXMLDOMDocument3, p: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_xml.unwrap_unchecked())(This, p) } // widl C wrapper
#[inline] // gen:7bf8fb5ad1d9
pub unsafe fn IXMLDOMDocument3_load(This: *mut IXMLDOMDocument3, var1: VARIANT, pbool: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).load.unwrap_unchecked())(This, var1, pbool) } // widl C wrapper
#[inline] // gen:e547ed8a3afa
pub unsafe fn IXMLDOMDocument3_loadXML(This: *mut IXMLDOMDocument3, p: BSTR, pbool: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).loadXML.unwrap_unchecked())(This, p, pbool) } // widl C wrapper
#[inline] // gen:b2f28a99ca4f
pub unsafe fn IXMLDOMDocument3_selectSingleNode(This: *mut IXMLDOMDocument3, p: BSTR, outNode: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).selectSingleNode.unwrap_unchecked())(This, p, outNode) } // widl C wrapper
#[inline] // gen:1250af8827d3
pub unsafe fn IXMLDOMDocument3_transformNode(This: *mut IXMLDOMDocument3, domNode: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).transformNode.unwrap_unchecked())(This, domNode, p) } // widl C wrapper
#[inline] // gen:a742e0584cd7
pub unsafe fn IXMLDOMDocument3_validateNode(This: *mut IXMLDOMDocument3, node: *mut IXMLDOMNode, error: *mut *mut IXMLDOMParseError) -> HRESULT { ((*(*This).lpVtbl).validateNode.unwrap_unchecked())(This, node, error) } // widl C wrapper
#[inline] // gen:2bf3eef19cf2
pub unsafe fn IXMLDOMDocumentFragment_AddRef(This: *mut IXMLDOMDocumentFragment) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:295bef9b42e6
pub unsafe fn IXMLDOMDocument_QueryInterface(This: *mut IXMLDOMDocument, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:903cd70d4a1b
pub unsafe fn IXMLDOMDocument_Release(This: *mut IXMLDOMDocument) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d687b037f0c3
pub unsafe fn IXMLDOMDocument_createTextNode(This: *mut IXMLDOMDocument, data: BSTR, text: *mut *mut IXMLDOMText) -> HRESULT { ((*(*This).lpVtbl).createTextNode.unwrap_unchecked())(This, data, text) } // widl C wrapper
#[inline] // gen:bb664d884746
pub unsafe fn IXMLDOMDocument_get_xml(This: *mut IXMLDOMDocument, xmlString: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_xml.unwrap_unchecked())(This, xmlString) } // widl C wrapper
#[inline] // gen:73e77cfbd004
pub unsafe fn IXMLDOMDocument_load(This: *mut IXMLDOMDocument, xmlSource: VARIANT, isSuccessful: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).load.unwrap_unchecked())(This, xmlSource, isSuccessful) } // widl C wrapper
#[inline] // gen:cbb74c43aeeb
pub unsafe fn IXMLDOMDocument_loadXML(This: *mut IXMLDOMDocument, bstrXML: BSTR, isSuccessful: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).loadXML.unwrap_unchecked())(This, bstrXML, isSuccessful) } // widl C wrapper
#[inline] // gen:a6b4b2dd8d44
pub unsafe fn IXMLDOMElement_QueryInterface(This: *mut IXMLDOMElement, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7885d5f63bb7
pub unsafe fn IXMLDOMElement_get_attributes(This: *mut IXMLDOMElement, attributeMap: *mut *mut IXMLDOMNamedNodeMap) -> HRESULT { ((*(*This).lpVtbl).get_attributes.unwrap_unchecked())(This, attributeMap) } // widl C wrapper
#[inline] // gen:872e76df7430
pub unsafe fn IXMLDOMImplementation_AddRef(This: *mut IXMLDOMImplementation) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6a6532c14273
pub unsafe fn IXMLDOMNamedNodeMap_AddRef(This: *mut IXMLDOMNamedNodeMap) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:78173549ec54
pub unsafe fn IXMLDOMNamedNodeMap_QueryInterface(This: *mut IXMLDOMNamedNodeMap, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:217f53d01d67
pub unsafe fn IXMLDOMNamedNodeMap_Release(This: *mut IXMLDOMNamedNodeMap) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4429ee08b35b
pub unsafe fn IXMLDOMNamedNodeMap_getNamedItem(This: *mut IXMLDOMNamedNodeMap, name: BSTR, namedItem: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).getNamedItem.unwrap_unchecked())(This, name, namedItem) } // widl C wrapper
#[inline] // gen:dee9b038dc24
pub unsafe fn IXMLDOMNamedNodeMap_get_item(This: *mut IXMLDOMNamedNodeMap, index: LONG, listItem: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).get_item.unwrap_unchecked())(This, index, listItem) } // widl C wrapper
#[inline] // gen:30a4c9c5ebea
pub unsafe fn IXMLDOMNamedNodeMap_removeNamedItem(This: *mut IXMLDOMNamedNodeMap, name: BSTR, namedItem: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).removeNamedItem.unwrap_unchecked())(This, name, namedItem) } // widl C wrapper
#[inline] // gen:77ff2ae4527e
pub unsafe fn IXMLDOMNodeList_AddRef(This: *mut IXMLDOMNodeList) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:47d3c939ea61
pub unsafe fn IXMLDOMNodeList_Release(This: *mut IXMLDOMNodeList) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d7923cddcf1b
pub unsafe fn IXMLDOMNodeList_get_item(This: *mut IXMLDOMNodeList, index: LONG, listItem: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).get_item.unwrap_unchecked())(This, index, listItem) } // widl C wrapper
#[inline] // gen:2f48d98d2873
pub unsafe fn IXMLDOMNodeList_nextNode(This: *mut IXMLDOMNodeList, nextItem: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).nextNode.unwrap_unchecked())(This, nextItem) } // widl C wrapper
#[inline] // gen:1da9292c28c3
pub unsafe fn IXMLDOMNode_AddRef(This: *mut IXMLDOMNode) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a80b17edcb2b
pub unsafe fn IXMLDOMNode_QueryInterface(This: *mut IXMLDOMNode, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b8d526e2e916
pub unsafe fn IXMLDOMNode_Release(This: *mut IXMLDOMNode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:312d62099dff
pub unsafe fn IXMLDOMNode_appendChild(This: *mut IXMLDOMNode, newChild: *mut IXMLDOMNode, outNewChild: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).appendChild.unwrap_unchecked())(This, newChild, outNewChild) } // widl C wrapper
#[inline] // gen:3c3e75c7dbc1
pub unsafe fn IXMLDOMNode_get_attributes(This: *mut IXMLDOMNode, attributeMap: *mut *mut IXMLDOMNamedNodeMap) -> HRESULT { ((*(*This).lpVtbl).get_attributes.unwrap_unchecked())(This, attributeMap) } // widl C wrapper
#[inline] // gen:1dc9c95ff83e
pub unsafe fn IXMLDOMNode_get_dataType(This: *mut IXMLDOMNode, dataTypeName: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_dataType.unwrap_unchecked())(This, dataTypeName) } // widl C wrapper
#[inline] // gen:7e2b8e3c3430
pub unsafe fn IXMLDOMNode_get_nodeType(This: *mut IXMLDOMNode, type_: *mut DOMNodeType) -> HRESULT { ((*(*This).lpVtbl).get_nodeType.unwrap_unchecked())(This, type_) } // widl C wrapper
#[inline] // gen:4bd699fc7eb0
pub unsafe fn IXMLDOMNode_get_nodeTypedValue(This: *mut IXMLDOMNode, typedValue: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_nodeTypedValue.unwrap_unchecked())(This, typedValue) } // widl C wrapper
#[inline] // gen:5df632dc0fd7
pub unsafe fn IXMLDOMNode_get_nodeValue(This: *mut IXMLDOMNode, value: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_nodeValue.unwrap_unchecked())(This, value) } // widl C wrapper
#[inline] // gen:064e26b07421
pub unsafe fn IXMLDOMNode_get_xml(This: *mut IXMLDOMNode, xmlString: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_xml.unwrap_unchecked())(This, xmlString) } // widl C wrapper
#[inline] // gen:f808d224efb9
pub unsafe fn IXMLDOMNode_insertBefore(This: *mut IXMLDOMNode, newChild: *mut IXMLDOMNode, refChild: VARIANT, outNewChild: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).insertBefore.unwrap_unchecked())(This, newChild, refChild, outNewChild) } // widl C wrapper
#[inline] // gen:5e3ba20ca6e1
pub unsafe fn IXMLDOMNode_put_dataType(This: *mut IXMLDOMNode, dataTypeName: BSTR) -> HRESULT { ((*(*This).lpVtbl).put_dataType.unwrap_unchecked())(This, dataTypeName) } // widl C wrapper
#[inline] // gen:0cda46b6ec60
pub unsafe fn IXMLDOMNode_put_nodeTypedValue(This: *mut IXMLDOMNode, typedValue: VARIANT) -> HRESULT { ((*(*This).lpVtbl).put_nodeTypedValue.unwrap_unchecked())(This, typedValue) } // widl C wrapper
#[inline] // gen:6adcc37a76d1
pub unsafe fn IXMLDOMNode_removeChild(This: *mut IXMLDOMNode, childNode: *mut IXMLDOMNode, oldChild: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).removeChild.unwrap_unchecked())(This, childNode, oldChild) } // widl C wrapper
#[inline] // gen:ed884220e833
pub unsafe fn IXMLDOMParseError2_AddRef(This: *mut IXMLDOMParseError2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:47f511d563a6
pub unsafe fn IXMLDOMProcessingInstruction_Release(This: *mut IXMLDOMProcessingInstruction) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9714a7d0478a
pub unsafe fn IXMLDOMProcessingInstruction_get_nodeName(This: *mut IXMLDOMProcessingInstruction, name: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_nodeName.unwrap_unchecked())(This, name) } // widl C wrapper
#[inline] // gen:caff461fc44f
pub unsafe fn IXMLDOMProcessingInstruction_get_nodeValue(This: *mut IXMLDOMProcessingInstruction, value: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_nodeValue.unwrap_unchecked())(This, value) } // widl C wrapper
#[inline] // gen:06254224adb2
pub unsafe fn IXMLDOMSchemaCollection2_AddRef(This: *mut IXMLDOMSchemaCollection2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:473091ebe7da
pub unsafe fn IXMLDOMSchemaCollection2_QueryInterface(This: *mut IXMLDOMSchemaCollection2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:bc582826ba1d
pub unsafe fn IXMLDOMSchemaCollection2_Release(This: *mut IXMLDOMSchemaCollection2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:549bee814e0c
pub unsafe fn IXMLDOMSchemaCollection2_get_namespaceURI(This: *mut IXMLDOMSchemaCollection2, index: LONG, len: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_namespaceURI.unwrap_unchecked())(This, index, len) } // widl C wrapper
#[inline] // gen:0763e947a56f
pub unsafe fn IXMLDOMSelection_AddRef(This: *mut IXMLDOMSelection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ce0cea87f018
pub unsafe fn IXMLDOMSelection_Release(This: *mut IXMLDOMSelection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:254507d95486
pub unsafe fn IXMLDOMSelection_get_item(This: *mut IXMLDOMSelection, lIndex: LONG, outNode: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).get_item.unwrap_unchecked())(This, lIndex, outNode) } // widl C wrapper
#[inline] // gen:3d3734d20c61
pub unsafe fn IXMLDOMSelection_nextNode(This: *mut IXMLDOMSelection, outNode: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).nextNode.unwrap_unchecked())(This, outNode) } // widl C wrapper
#[inline] // gen:6f9e6eaaeac8
pub unsafe fn IXMLDOMText_AddRef(This: *mut IXMLDOMText) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6695132161c3
pub unsafe fn IXMLDOMText_appendData(This: *mut IXMLDOMText, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).appendData.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:2e371549816b
pub unsafe fn IXMLDOMText_deleteData(This: *mut IXMLDOMText, offset: LONG, count: LONG) -> HRESULT { ((*(*This).lpVtbl).deleteData.unwrap_unchecked())(This, offset, count) } // widl C wrapper
#[inline] // gen:56dd220e4663
pub unsafe fn IXMLDOMText_get_data(This: *mut IXMLDOMText, data: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_data.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:4599af169923
pub unsafe fn IXMLDOMText_get_length(This: *mut IXMLDOMText, dataLength: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_length.unwrap_unchecked())(This, dataLength) } // widl C wrapper
#[inline] // gen:e3f05abe7a5d
pub unsafe fn IXMLDOMText_get_parentNode(This: *mut IXMLDOMText, parent: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).get_parentNode.unwrap_unchecked())(This, parent) } // widl C wrapper
#[inline] // gen:801966d870a3
pub unsafe fn IXMLDOMText_insertData(This: *mut IXMLDOMText, offset: LONG, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).insertData.unwrap_unchecked())(This, offset, data) } // widl C wrapper
#[inline] // gen:c6b94ccd9239
pub unsafe fn IXMLDOMText_put_data(This: *mut IXMLDOMText, data: BSTR) -> HRESULT { ((*(*This).lpVtbl).put_data.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:061ad86be089
pub unsafe fn IXMLDOMText_substringData(This: *mut IXMLDOMText, offset: LONG, count: LONG, data: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).substringData.unwrap_unchecked())(This, offset, count, data) } // widl C wrapper
#[inline] // gen:9ec2ee9861f7
pub unsafe fn IXMLDocument_AddRef(This: *mut IXMLDocument) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:15168663f13b
pub unsafe fn IXMLDocument_QueryInterface(This: *mut IXMLDocument, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:84baf01d9a94
pub unsafe fn IXMLDocument_Release(This: *mut IXMLDocument) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7d54129974f9
pub unsafe fn IXMLElementCollection_AddRef(This: *mut IXMLElementCollection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e660c35096b5
pub unsafe fn IXMLElementCollection_Release(This: *mut IXMLElementCollection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f0afcfe65b8d
pub unsafe fn IXMLElement_AddRef(This: *mut IXMLElement) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b4e6663fb7e2
pub unsafe fn IXMLHTTPRequest_AddRef(This: *mut IXMLHTTPRequest) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:92d64eeb7a71
pub unsafe fn IXMLHTTPRequest_QueryInterface(This: *mut IXMLHTTPRequest, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:25507b59316d
pub unsafe fn IXMLHTTPRequest_Release(This: *mut IXMLHTTPRequest) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fcec1894b74a
pub unsafe fn IXMLNodeFactory_AddRef(This: *mut IXMLNodeFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1fc5db3fae98
pub unsafe fn IXMLNodeFactory_Release(This: *mut IXMLNodeFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:19e5cc32bb6d
pub unsafe fn IXMLParser_AddRef(This: *mut IXMLParser) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8e3a0aee0f1d
pub unsafe fn IXSLTemplate_AddRef(This: *mut IXSLTemplate) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a26a02aae07
pub unsafe fn IXSLTemplate_Release(This: *mut IXSLTemplate) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_ASYNCHRONOUS: HRESULT = ((0x000401E8) as HRESULT); // gen:b03da2c8724e
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub use crate::{IsEqualIID, V_ARRAY, V_BOOL, V_BSTR, V_BSTRREF, V_DISPATCH, V_I1, V_I4, V_UNKNOWN, V_VARIANTREF, V_VT, max, min, xmlXPathNodeSetGetLength, xmlXPathReturnBoolean, xmlXPathReturnNumber};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_private.h:249: header-inline `bstr_from_xmlChar`
#[allow(dead_code)]
#[inline]
pub unsafe fn bstr_from_xmlChar(str: *const xmlChar) -> BSTR {
    let mut ret: BSTR = core::ptr::null_mut();

    if !str.is_null() {
        let len: DWORD = (MultiByteToWideChar(CP_UTF8, 0, str as LPCSTR, -1, core::ptr::null_mut(), 0)) as u32;
        ret = SysAllocStringLen(core::ptr::null_mut(), len - 1);
        if !ret.is_null() {
            MultiByteToWideChar(CP_UTF8, 0, str as LPCSTR, -1, ret, (len) as i32);
        }
    } else {
        ret = SysAllocStringLen(core::ptr::null_mut(), 0);
    }

    ret
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_private.h:315: header-inline `return_null_var`
#[allow(dead_code)]
#[inline]
pub unsafe fn return_null_var(p: *mut VARIANT) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }

    V_VT!(p) = (VT_NULL as u16);
    S_FALSE
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_private.h:279: header-inline `xmlchar_from_wchar`
#[allow(dead_code)]
#[inline]
pub unsafe fn xmlchar_from_wchar(str: *const WCHAR) -> *mut xmlChar {
    xmlchar_from_wcharn(str, -1, (FALSE) as BOOL)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_private.h:265: header-inline `xmlchar_from_wcharn`
#[allow(dead_code)]
#[inline]
pub unsafe fn xmlchar_from_wcharn(str: *const WCHAR, nchars: c_int, use_xml_alloc: BOOL) -> *mut xmlChar {
    let len: DWORD = (WideCharToMultiByte(CP_UTF8, 0, str, nchars, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut())) as u32;

    let xmlstr: *mut xmlChar = if use_xml_alloc != (FALSE as BOOL) {
        xmlMalloc((len + 1) as usize) as *mut xmlChar
    } else {
        malloc((len + 1) as usize) as *mut xmlChar
    };
    if !xmlstr.is_null() {
        WideCharToMultiByte(CP_UTF8, 0, str, nchars, xmlstr as LPSTR, (len + 1) as i32, core::ptr::null_mut(), core::ptr::null_mut());
        *xmlstr.add(len as usize) = 0;
    }
    xmlstr
}

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/selection.c:653: #define XSLPATTERN_CHECK_ARGS(n) if (nargs != n) { FIXME("XSLPattern syntax error: Expected %i arguments, got %i\n", n, nargs); xmlXPathSetArityError(pctx); return; }
#[allow(unused_macros)]
// The C names the CALLER's `nargs` and `pctx`; macro_rules hygiene cannot see a caller's
// locals, so they are parameters here (call sites: `XSLPATTERN_CHECK_ARGS!(2, nargs, pctx)`).
macro_rules! XSLPATTERN_CHECK_ARGS {
    ($n:expr, $nargs:ident, $pctx:ident $(,)?) => {{
        if $nargs != $n {
            FIXME!("XSLPattern syntax error: Expected %i arguments, got %i\n", $n, $nargs);
            xmlXPathSetArityError!($pctx);
            return;
        }
    }};
}
#[allow(unused_imports)]
pub(crate) use XSLPATTERN_CHECK_ARGS;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_dispex.h:132: header-inline `return_bstrn`
#[allow(dead_code)]
#[inline]
pub unsafe fn return_bstrn(value: *const WCHAR, len: c_int, p: *mut BSTR) -> HRESULT {
    if !value.is_null() {
        *p = SysAllocStringLen(value, (len) as UINT);
        if (*p).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        *p = core::ptr::null_mut();
    }

    S_OK
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_private.h:307: header-inline `return_null_ptr`
#[allow(dead_code)]
#[inline]
pub unsafe fn return_null_ptr(p: *mut *mut c_void) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }
    *p = core::ptr::null_mut();
    S_FALSE
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/msxml3/msxml_private.h:284: header-inline `strdupxmlChar`
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupxmlChar(str: *const xmlChar) -> *mut xmlChar {
    let mut ret: *mut xmlChar = core::ptr::null_mut();

    if !str.is_null() {
        let size: DWORD = ((xmlStrlen(str) + 1) as DWORD)
            * (core::mem::size_of::<xmlChar>() as DWORD);
        ret = malloc(size as usize) as *mut xmlChar;
        memcpy(ret as *mut c_void, str as *const c_void, size as usize);
    }

    ret
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/msxml3/msxml_private.h:178: #define LIBXML2_CALLBACK_WARN(caller, msg, ap) wineXmlCallbackLog(#caller, XML_ERR_WARNING, msg, ap) // gen:974ba6ee398d
#[allow(unused_macros)]
macro_rules! LIBXML2_CALLBACK_WARN {
    ($caller:expr, $msg:expr, $ap:expr $(,)?) => {
        (wineXmlCallbackLog(concat!(stringify!($caller), "\0").as_ptr() as *const c_char, XML_ERR_WARNING, $msg, $ap))
    };
}
#[allow(unused_imports)]
pub(crate) use LIBXML2_CALLBACK_WARN;
// dll/win32/msxml3/msxml_dispex.h:115: header-inline `return_bstr` // gen:426ef5a5236d
#[allow(dead_code)]
#[inline]
pub unsafe fn return_bstr(value: *const WCHAR, p: *mut BSTR) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }

    if !value.is_null() {
        *p = SysAllocString(value);
        if (*p).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        *p = core::ptr::null_mut();
    }

    S_OK
}
// dll/win32/msxml3/msxml_private.h:324: header-inline `return_null_bstr` // gen:2e256e7c981f
#[allow(dead_code)]
#[inline]
pub unsafe fn return_null_bstr(p: *mut BSTR) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();
    S_FALSE
}
// dll/win32/msxml3/msxml_private.h:299: header-inline `return_null_node` // gen:2802d989758c
#[allow(dead_code)]
#[inline]
pub unsafe fn return_null_node(p: *mut *mut IXMLDOMNode) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }
    *p = core::ptr::null_mut();
    S_FALSE
}
// dll/win32/msxml3/msxml_private.h:333: header-inline `return_var_false` // gen:a5c189070cbd
#[allow(dead_code)]
#[inline]
pub unsafe fn return_var_false(p: *mut VARIANT_BOOL) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = VARIANT_FALSE;
    S_FALSE
}
// ==== end port macros ====
