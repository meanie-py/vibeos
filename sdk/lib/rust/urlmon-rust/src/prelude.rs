//! urlmon-rust prelude — the single import surface the translated modules use.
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
// wchar.h's wmemchr is a header inline, not an msvcrt export (win32macros-rust says why).
pub use win32macros_rust::wmemchr;

// Hand-transcribed names the urlmon C reaches through headers the bindgen island does not carry.
// Values are the SDK header values (E_NOT_SUFFICIENT_BUFFER = HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER)).
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007_007Au32 as HRESULT; // winerror.h
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() }; // winbase.h
pub static IID_NULL: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] }; // guiddef.h GUID_NULL
pub static CLSID_NULL: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] }; // guiddef.h GUID_NULL
pub const GMEM_FIXED: u32 = 0; // winbase.h
pub const TYMED_ISTORAGE: tagTYMED = tagTYMED_TYMED_ISTORAGE; // objidl.h
extern "system" {
    pub fn GlobalAlloc(uFlags: u32, dwBytes: SIZE_T) -> HGLOBAL;
    pub fn GlobalLock(hMem: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(hMem: HGLOBAL) -> BOOL;
    pub fn GlobalSize(hMem: HGLOBAL) -> SIZE_T;
}
// bindctx.c:28 `extern IID IID_IBindStatusCallbackHolder` -- defined in sdk/lib/uuid/ieguids.c.
pub static IID_IBindStatusCallbackHolder: IID = GUID { Data1: 0x79eac9cc, Data2: 0xbaf9, Data3: 0x11ce, Data4: [0x8c, 0x82, 0x00, 0xaa, 0x00, 0x4b, 0xa9, 0x0b] };
// urlmon.idl cpp_quote: Uri_HAS_X is (1 << Uri_PROPERTY_X). Only the ones the crate uses are carried here.
pub const Uri_HAS_PASSWORD: DWORD = 1 << (Uri_PROPERTY_PASSWORD as DWORD);
pub const Uri_HAS_SCHEME_NAME: DWORD = 1 << (Uri_PROPERTY_SCHEME_NAME as DWORD);
pub const Uri_HAS_PATH: DWORD = 1 << (Uri_PROPERTY_PATH as DWORD);
pub const Uri_HAS_PORT: DWORD = 1 << (Uri_PROPERTY_PORT as DWORD);
pub const Uri_HAS_QUERY: DWORD = 1 << (Uri_PROPERTY_QUERY as DWORD);
pub const Uri_HAS_USER_NAME: DWORD = 1 << (Uri_PROPERTY_USER_NAME as DWORD);
// objidl.h IStorage_AddRef: the widl C wrapper, same shape as IStream_AddRef above.
#[inline]
pub unsafe fn IStorage_AddRef(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const BINDF_ASYNCHRONOUS: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ASYNCHRONOUS; // island enum // gen:c9173e59ac65
pub const BINDF_ASYNCSTORAGE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ASYNCSTORAGE; // island enum // gen:5873db9b69c7
pub const BINDF_ENFORCERESTRICTED: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ENFORCERESTRICTED; // island enum // gen:7f53a3f8f699
pub const BINDF_FROMURLMON: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_FROMURLMON; // island enum // gen:51da04cf5888
pub const BINDF_NEEDFILE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_NEEDFILE; // island enum // gen:ecf1a5de7c7c
pub const BINDF_NOWRITECACHE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_NOWRITECACHE; // island enum // gen:c24526a571b2
pub const BINDF_NO_UI: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_NO_UI; // island enum // gen:bd2515ea5ee2
pub const BINDF_PULLDATA: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_PULLDATA; // island enum // gen:307f468057a5
pub const BINDINFOF_URLENCODEDEXTRAINFO: __WIDL_urlmon_generated_name_0000000E = __WIDL_urlmon_generated_name_0000000E_BINDINFOF_URLENCODEDEXTRAINFO; // island enum // gen:0a65b1cd565a
pub const BINDINFO_OPTIONS_DISABLEAUTOREDIRECTS: __WIDL_urlmon_generated_name_00000011 = __WIDL_urlmon_generated_name_00000011_BINDINFO_OPTIONS_DISABLEAUTOREDIRECTS; // island enum // gen:01a74aa2d752
pub const BINDSTATUS_ACCEPTRANGES: BINDSTATUS = BINDSTATUS_BINDSTATUS_ACCEPTRANGES; // island enum // gen:f045bbc00c5b
pub const BINDSTATUS_BEGINDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA; // island enum // gen:95158e908733
pub const BINDSTATUS_BEGINSYNCOPERATION: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINSYNCOPERATION; // island enum // gen:eacfc6104122
pub const BINDSTATUS_CACHEFILENAMEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_CACHEFILENAMEAVAILABLE; // island enum // gen:6b6ce816d315
pub const BINDSTATUS_CLASSIDAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_CLASSIDAVAILABLE; // island enum // gen:20cdd84ddc94
pub const BINDSTATUS_CONNECTING: BINDSTATUS = BINDSTATUS_BINDSTATUS_CONNECTING; // island enum // gen:b6276c28ec62
pub const BINDSTATUS_DECODING: BINDSTATUS = BINDSTATUS_BINDSTATUS_DECODING; // island enum // gen:ed7eef53506a
pub const BINDSTATUS_DIRECTBIND: BINDSTATUS = BINDSTATUS_BINDSTATUS_DIRECTBIND; // island enum // gen:4193d4c1c9bb
pub const BINDSTATUS_DOWNLOADINGDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_DOWNLOADINGDATA; // island enum // gen:8c6ab5678fe3
pub const BINDSTATUS_ENDDOWNLOADCOMPONENTS: BINDSTATUS = BINDSTATUS_BINDSTATUS_ENDDOWNLOADCOMPONENTS; // island enum // gen:f654f4d3fb6e
pub const BINDSTATUS_ENDDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_ENDDOWNLOADDATA; // island enum // gen:0992be0221d0
pub const BINDSTATUS_ENDSYNCOPERATION: BINDSTATUS = BINDSTATUS_BINDSTATUS_ENDSYNCOPERATION; // island enum // gen:b7090ce5a0de
pub const BINDSTATUS_FINDINGRESOURCE: BINDSTATUS = BINDSTATUS_BINDSTATUS_FINDINGRESOURCE; // island enum // gen:8af54724c303
pub const BINDSTATUS_INSTALLINGCOMPONENTS: BINDSTATUS = BINDSTATUS_BINDSTATUS_INSTALLINGCOMPONENTS; // island enum // gen:21a9a51c3cd9
pub const BINDSTATUS_LOADINGMIMEHANDLER: BINDSTATUS = BINDSTATUS_BINDSTATUS_LOADINGMIMEHANDLER; // island enum // gen:b157540d3363
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const BINDSTATUS_PROTOCOLCLASSID: BINDSTATUS = BINDSTATUS_BINDSTATUS_PROTOCOLCLASSID; // island enum // gen:acf8996d6f48
pub const BINDSTATUS_RAWMIMETYPE: BINDSTATUS = BINDSTATUS_BINDSTATUS_RAWMIMETYPE; // island enum // gen:9d196396225b
pub const BINDSTATUS_REDIRECTING: BINDSTATUS = BINDSTATUS_BINDSTATUS_REDIRECTING; // island enum // gen:81a71ccccfbf
pub const BINDSTATUS_SENDINGREQUEST: BINDSTATUS = BINDSTATUS_BINDSTATUS_SENDINGREQUEST; // island enum // gen:db4eb119719c
pub const BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE; // island enum // gen:37e64bb456fe
pub const BINDSTRING_ACCEPT_MIMES: tagBINDSTRING = tagBINDSTRING_BINDSTRING_ACCEPT_MIMES; // island enum // gen:95275bf96e2d
pub const BINDSTRING_POST_COOKIE: tagBINDSTRING = tagBINDSTRING_BINDSTRING_POST_COOKIE; // island enum // gen:5ffcc032e85d
pub const BINDSTRING_ROOTDOC_URL: tagBINDSTRING = tagBINDSTRING_BINDSTRING_ROOTDOC_URL; // island enum // gen:054183109d0a
pub const BINDSTRING_URL: tagBINDSTRING = tagBINDSTRING_BINDSTRING_URL; // island enum // gen:1692ed7b5588
pub const BINDSTRING_USER_AGENT: tagBINDSTRING = tagBINDSTRING_BINDSTRING_USER_AGENT; // island enum // gen:f869f0bba9b8
pub const BINDVERB_CUSTOM: __WIDL_urlmon_generated_name_0000000D = __WIDL_urlmon_generated_name_0000000D_BINDVERB_CUSTOM; // island enum // gen:58a33dcf1d65
pub const BINDVERB_GET: __WIDL_urlmon_generated_name_0000000D = __WIDL_urlmon_generated_name_0000000D_BINDVERB_GET; // island enum // gen:3af4cdda834e
pub const BINDVERB_POST: __WIDL_urlmon_generated_name_0000000D = __WIDL_urlmon_generated_name_0000000D_BINDVERB_POST; // island enum // gen:7ee9cf4baf3b
pub const BIND_MAYBOTHERUSER: tagBIND_FLAGS = tagBIND_FLAGS_BIND_MAYBOTHERUSER; // island enum // gen:a9b1b4104077
pub const BSCF_DATAFULLYAVAILABLE: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_DATAFULLYAVAILABLE; // island enum // gen:f71ef5cc8891
pub const BSCF_FIRSTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_FIRSTDATANOTIFICATION; // island enum // gen:b093660276ea
pub const BSCF_INTERMEDIATEDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_INTERMEDIATEDATANOTIFICATION; // island enum // gen:dc451f73c991
pub const BSCF_LASTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_LASTDATANOTIFICATION; // island enum // gen:f990d07af297
pub const CLASSIDPROP: __WIDL_urlmon_generated_name_00000016 = __WIDL_urlmon_generated_name_00000016_CLASSIDPROP; // island enum // gen:ade5b4404af8
pub const CLSCTX_INPROC_HANDLER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_HANDLER; // island enum // gen:77545683b7f0
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const FEATURE_ENTRY_COUNT: _tagINTERNETFEATURELIST = _tagINTERNETFEATURELIST_FEATURE_ENTRY_COUNT; // island enum // gen:3271e13ba463
pub const FEATURE_MIME_SNIFFING: _tagINTERNETFEATURELIST = _tagINTERNETFEATURELIST_FEATURE_MIME_SNIFFING; // island enum // gen:ee1b97f818c1
pub const FEATURE_WINDOW_RESTRICTIONS: _tagINTERNETFEATURELIST = _tagINTERNETFEATURELIST_FEATURE_WINDOW_RESTRICTIONS; // island enum // gen:af6b1d5b59f9
pub const FEATURE_ZONE_ELEVATION: _tagINTERNETFEATURELIST = _tagINTERNETFEATURELIST_FEATURE_ZONE_ELEVATION; // island enum // gen:9e13283c0f11
pub const HLNF_OPENINNEWWINDOW: __WIDL_hlink_generated_name_0000001D = __WIDL_hlink_generated_name_0000001D_HLNF_OPENINNEWWINDOW; // island enum // gen:ad8a4383af4c
pub const MIMETYPEPROP: __WIDL_urlmon_generated_name_00000016 = __WIDL_urlmon_generated_name_00000016_MIMETYPEPROP; // island enum // gen:7cc92458f5da
pub const MSHCTX_INPROC: tagMSHCTX = tagMSHCTX_MSHCTX_INPROC; // island enum // gen:3e6bd6803c73
pub const MSHCTX_LOCAL: tagMSHCTX = tagMSHCTX_MSHCTX_LOCAL; // island enum // gen:b8e1186f2fa0
pub const MSHCTX_NOSHAREDMEM: tagMSHCTX = tagMSHCTX_MSHCTX_NOSHAREDMEM; // island enum // gen:b468b6fcf0f2
pub const MSHLFLAGS_NORMAL: tagMSHLFLAGS = tagMSHLFLAGS_MSHLFLAGS_NORMAL; // island enum // gen:c140ed965f43
pub const OIC_WARNING: u32 = 32515; // more-rust/src/types_amd64.rs // gen:5d6a94b0f96b
pub const PARSE_ANCHOR: _tagPARSEACTION = _tagPARSEACTION_PARSE_ANCHOR; // island enum // gen:251cd9c947a6
pub const PARSE_CANONICALIZE: _tagPARSEACTION = _tagPARSEACTION_PARSE_CANONICALIZE; // island enum // gen:8c2a8278ca0b
pub const PARSE_DOCUMENT: _tagPARSEACTION = _tagPARSEACTION_PARSE_DOCUMENT; // island enum // gen:588d46c448d3
pub const PARSE_DOMAIN: _tagPARSEACTION = _tagPARSEACTION_PARSE_DOMAIN; // island enum // gen:09f03c3a0c4a
pub const PARSE_ENCODE: _tagPARSEACTION = _tagPARSEACTION_PARSE_ENCODE; // island enum // gen:192ca7ab0860
pub const PARSE_FRIENDLY: _tagPARSEACTION = _tagPARSEACTION_PARSE_FRIENDLY; // island enum // gen:744bcdb0f12c
pub const PARSE_LOCATION: _tagPARSEACTION = _tagPARSEACTION_PARSE_LOCATION; // island enum // gen:55868b331f35
pub const PARSE_MIME: _tagPARSEACTION = _tagPARSEACTION_PARSE_MIME; // island enum // gen:cd761f174af0
pub const PARSE_PATH_FROM_URL: _tagPARSEACTION = _tagPARSEACTION_PARSE_PATH_FROM_URL; // island enum // gen:d31c3cbb3b65
pub const PARSE_ROOTDOCUMENT: _tagPARSEACTION = _tagPARSEACTION_PARSE_ROOTDOCUMENT; // island enum // gen:1bcb8237dbf6
pub const PARSE_SCHEMA: _tagPARSEACTION = _tagPARSEACTION_PARSE_SCHEMA; // island enum // gen:211ba71cb46d
pub const PARSE_SECURITY_DOMAIN: _tagPARSEACTION = _tagPARSEACTION_PARSE_SECURITY_DOMAIN; // island enum // gen:7171dd722f45
pub const PARSE_SECURITY_URL: _tagPARSEACTION = _tagPARSEACTION_PARSE_SECURITY_URL; // island enum // gen:bb5af0ead942
pub const PARSE_SERVER: _tagPARSEACTION = _tagPARSEACTION_PARSE_SERVER; // island enum // gen:f47b1e4d7527
pub const PARSE_SITE: _tagPARSEACTION = _tagPARSEACTION_PARSE_SITE; // island enum // gen:b2812414203e
pub const PARSE_UNESCAPE: _tagPARSEACTION = _tagPARSEACTION_PARSE_UNESCAPE; // island enum // gen:de4b0c37d898
pub const PARSE_URL_FROM_PATH: _tagPARSEACTION = _tagPARSEACTION_PARSE_URL_FROM_PATH; // island enum // gen:9dcecf77c9d3
pub const PI_APARTMENTTHREADED: _tagPI_FLAGS = _tagPI_FLAGS_PI_APARTMENTTHREADED; // island enum // gen:99214d91d268
pub const PI_FILTER_MODE: _tagPI_FLAGS = _tagPI_FLAGS_PI_FILTER_MODE; // island enum // gen:cd6e4a526a38
pub const PI_FORCE_ASYNC: _tagPI_FLAGS = _tagPI_FLAGS_PI_FORCE_ASYNC; // island enum // gen:b64c95a9cdfe
pub const PI_MIMEVERIFICATION: _tagPI_FLAGS = _tagPI_FLAGS_PI_MIMEVERIFICATION; // island enum // gen:ea9a15ede059
pub const PSU_DEFAULT: _tagPSUACTION = _tagPSUACTION_PSU_DEFAULT; // island enum // gen:027238a0c192
pub const PSU_SECURITY_URL_ONLY: _tagPSUACTION = _tagPSUACTION_PSU_SECURITY_URL_ONLY; // island enum // gen:362e5652ac6a
pub const PUAF_NOUI: __WIDL_urlmon_generated_name_00000017 = __WIDL_urlmon_generated_name_00000017_PUAF_NOUI; // island enum // gen:93e817ef6e24
pub const QUERY_USES_NETWORK: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_USES_NETWORK; // island enum // gen:16ac86d5c0e7
pub const STATFLAG_NONAME: tagSTATFLAG = tagSTATFLAG_STATFLAG_NONAME; // island enum // gen:59d11b33bab1
pub const STGM_READWRITE: u32 = 2; // activeds-rust/src/types_amd64.rs // gen:bc4097f202b7
pub const STGM_SHARE_EXCLUSIVE: u32 = 16; // activeds-rust/src/types_amd64.rs // gen:48f2c2657c83
pub const STGTY_STREAM: DWORD = 2; // ole32-rust/src/consts.rs // gen:cd07357387d8
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const STRSAFE_E_INSUFFICIENT_BUFFER: HRESULT = 0x8007007Au32 as HRESULT; // mfplat-rust/src/prelude.rs // gen:e7377e932754
pub const TYMED_FILE: tagTYMED = tagTYMED_TYMED_FILE; // island enum // gen:46c792dc63b2
pub const TYMED_HGLOBAL: tagTYMED = tagTYMED_TYMED_HGLOBAL; // island enum // gen:5566862d27f7
pub const TYMED_ISTREAM: tagTYMED = tagTYMED_TYMED_ISTREAM; // island enum // gen:949fee98a491
pub const TYMED_NULL: tagTYMED = tagTYMED_TYMED_NULL; // island enum // gen:a414cbefb326
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const URLZONEREG_DEFAULT: _URLZONEREG = _URLZONEREG_URLZONEREG_DEFAULT; // island enum // gen:4588b598d86a
pub const URLZONEREG_HKCU: _URLZONEREG = _URLZONEREG_URLZONEREG_HKCU; // island enum // gen:3b71ba0c30f7
pub const URLZONEREG_HKLM: _URLZONEREG = _URLZONEREG_URLZONEREG_HKLM; // island enum // gen:3b77a9169947
pub const URLZONE_INTERNET: tagURLZONE = tagURLZONE_URLZONE_INTERNET; // island enum // gen:8819cf505262
pub const URLZONE_INVALID: tagURLZONE = tagURLZONE_URLZONE_INVALID; // island enum // gen:27a1a3424958
pub const URLZONE_LOCAL_MACHINE: tagURLZONE = tagURLZONE_URLZONE_LOCAL_MACHINE; // island enum // gen:9b1d19ff499b
pub const URL_ENCODING_DISABLE_UTF8: __WIDL_urlmon_generated_name_00000010 = __WIDL_urlmon_generated_name_00000010_URL_ENCODING_DISABLE_UTF8; // island enum // gen:ce97854fae3a
pub const URL_ENCODING_ENABLE_UTF8: __WIDL_urlmon_generated_name_00000010 = __WIDL_urlmon_generated_name_00000010_URL_ENCODING_ENABLE_UTF8; // island enum // gen:a8aaf674831d
pub const URL_PART_HOSTNAME: URL_PART = URL_PART_URL_PART_HOSTNAME; // island enum // gen:5548ecdbcc00
pub const URL_SCHEME_ABOUT: URL_SCHEME = URL_SCHEME_URL_SCHEME_ABOUT; // island enum // gen:e99508888a7e
pub const URL_SCHEME_FILE: URL_SCHEME = URL_SCHEME_URL_SCHEME_FILE; // island enum // gen:ba297e24a7dc
pub const URL_SCHEME_FTP: URL_SCHEME = URL_SCHEME_URL_SCHEME_FTP; // island enum // gen:aba2ca2c1799
pub const URL_SCHEME_GOPHER: URL_SCHEME = URL_SCHEME_URL_SCHEME_GOPHER; // island enum // gen:5896d86fcc45
pub const URL_SCHEME_HTTP: URL_SCHEME = URL_SCHEME_URL_SCHEME_HTTP; // island enum // gen:e27f8ef8e570
pub const URL_SCHEME_HTTPS: URL_SCHEME = URL_SCHEME_URL_SCHEME_HTTPS; // island enum // gen:4e2f5656f685
pub const URL_SCHEME_JAVASCRIPT: URL_SCHEME = URL_SCHEME_URL_SCHEME_JAVASCRIPT; // island enum // gen:63c76d58b0c1
pub const URL_SCHEME_LOCAL: URL_SCHEME = URL_SCHEME_URL_SCHEME_LOCAL; // island enum // gen:f95b73a2d671
pub const URL_SCHEME_MAILTO: URL_SCHEME = URL_SCHEME_URL_SCHEME_MAILTO; // island enum // gen:d9b6163a4f41
pub const URL_SCHEME_MK: URL_SCHEME = URL_SCHEME_URL_SCHEME_MK; // island enum // gen:d96c1f09cf97
pub const URL_SCHEME_MSHELP: URL_SCHEME = URL_SCHEME_URL_SCHEME_MSHELP; // island enum // gen:92b56cb0e52c
pub const URL_SCHEME_MSSHELLIDLIST: URL_SCHEME = URL_SCHEME_URL_SCHEME_MSSHELLIDLIST; // island enum // gen:b60317d08353
pub const URL_SCHEME_MSSHELLROOTED: URL_SCHEME = URL_SCHEME_URL_SCHEME_MSSHELLROOTED; // island enum // gen:da674856c330
pub const URL_SCHEME_NEWS: URL_SCHEME = URL_SCHEME_URL_SCHEME_NEWS; // island enum // gen:2c332d259235
pub const URL_SCHEME_NNTP: URL_SCHEME = URL_SCHEME_URL_SCHEME_NNTP; // island enum // gen:47f64061ded8
pub const URL_SCHEME_RES: URL_SCHEME = URL_SCHEME_URL_SCHEME_RES; // island enum // gen:b722e8f798f8
pub const URL_SCHEME_SHELL: URL_SCHEME = URL_SCHEME_URL_SCHEME_SHELL; // island enum // gen:7233c4d8e9ae
pub const URL_SCHEME_SNEWS: URL_SCHEME = URL_SCHEME_URL_SCHEME_SNEWS; // island enum // gen:f9acaa156e66
pub const URL_SCHEME_TELNET: URL_SCHEME = URL_SCHEME_URL_SCHEME_TELNET; // island enum // gen:a5f25fb02644
pub const URL_SCHEME_UNKNOWN: URL_SCHEME = URL_SCHEME_URL_SCHEME_UNKNOWN; // island enum // gen:584e783dd43a
pub const URL_SCHEME_VBSCRIPT: URL_SCHEME = URL_SCHEME_URL_SCHEME_VBSCRIPT; // island enum // gen:985773b1923e
pub const URL_SCHEME_WAIS: URL_SCHEME = URL_SCHEME_URL_SCHEME_WAIS; // island enum // gen:02723d79245b
pub const URL_SCHEME_WILDCARD: URL_SCHEME = URL_SCHEME_URL_SCHEME_WILDCARD; // island enum // gen:3a818f00eaac
pub const USHRT_MAX: u32 = 65535; // calc-rust/src/prelude.rs // gen:bd2e945a04d2
pub const Uri_HOST_DNS: __WIDL_urlmon_generated_name_0000001B = __WIDL_urlmon_generated_name_0000001B_Uri_HOST_DNS; // island enum // gen:19eb31dd4798
pub const Uri_HOST_IDN: __WIDL_urlmon_generated_name_0000001B = __WIDL_urlmon_generated_name_0000001B_Uri_HOST_IDN; // island enum // gen:f37dfb20541a
pub const Uri_HOST_IPV4: __WIDL_urlmon_generated_name_0000001B = __WIDL_urlmon_generated_name_0000001B_Uri_HOST_IPV4; // island enum // gen:e142f63e9d51
pub const Uri_HOST_IPV6: __WIDL_urlmon_generated_name_0000001B = __WIDL_urlmon_generated_name_0000001B_Uri_HOST_IPV6; // island enum // gen:56aa5383f526
pub const Uri_HOST_UNKNOWN: __WIDL_urlmon_generated_name_0000001B = __WIDL_urlmon_generated_name_0000001B_Uri_HOST_UNKNOWN; // island enum // gen:03d7392149d4
pub const Uri_PROPERTY_ABSOLUTE_URI: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_ABSOLUTE_URI; // island enum // gen:a88557dd4d1c
pub const Uri_PROPERTY_AUTHORITY: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_AUTHORITY; // island enum // gen:f55f476fea9f
pub const Uri_PROPERTY_DISPLAY_URI: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_DISPLAY_URI; // island enum // gen:288641e8da89
pub const Uri_PROPERTY_DOMAIN: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_DOMAIN; // island enum // gen:f7ef1672943a
pub const Uri_PROPERTY_DWORD_START: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_DWORD_START; // island enum // gen:33c5982a2576
pub const Uri_PROPERTY_EXTENSION: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_EXTENSION; // island enum // gen:ca87f3507a60
pub const Uri_PROPERTY_FRAGMENT: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_FRAGMENT; // island enum // gen:55baaf9bc815
pub const Uri_PROPERTY_HOST: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_HOST; // island enum // gen:50cfc6dd6a1b
pub const Uri_PROPERTY_HOST_TYPE: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_HOST_TYPE; // island enum // gen:f141fa4a4900
pub const Uri_PROPERTY_PASSWORD: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_PASSWORD; // island enum // gen:f5a653edebef
pub const Uri_PROPERTY_PATH: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_PATH; // island enum // gen:017e48ecb0ef
pub const Uri_PROPERTY_PATH_AND_QUERY: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_PATH_AND_QUERY; // island enum // gen:6b1ab589b26e
pub const Uri_PROPERTY_PORT: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_PORT; // island enum // gen:0f841f485469
pub const Uri_PROPERTY_QUERY: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_QUERY; // island enum // gen:46948bf9ac48
pub const Uri_PROPERTY_RAW_URI: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_RAW_URI; // island enum // gen:1aae4c1499b0
pub const Uri_PROPERTY_SCHEME: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_SCHEME; // island enum // gen:5a756415d4c4
pub const Uri_PROPERTY_SCHEME_NAME: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_SCHEME_NAME; // island enum // gen:743c03044a3d
pub const Uri_PROPERTY_STRING_LAST: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_STRING_LAST; // island enum // gen:b70dbe9f40e6
pub const Uri_PROPERTY_USER_INFO: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_USER_INFO; // island enum // gen:c536f41ea1ce
pub const Uri_PROPERTY_USER_NAME: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_USER_NAME; // island enum // gen:b37718253c1c
pub const Uri_PROPERTY_ZONE: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_ZONE; // island enum // gen:c6881f6de47a
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
extern "C" {
    // msvcrt has no `_recalloc` export here: <malloc.h> makes it dllimport, satisfied by
    // msvcrtex's recalloc.c `__imp__recalloc` pointer to its own `recalloc`. A plain call
    // links that function directly.
    #[link_name = "recalloc"]
    pub fn _recalloc(block: *mut c_void, count: usize, size: usize) -> *mut c_void;
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
    pub fn towlower(c: u16) -> u16; // cleanmgr-rust/src/prelude.rs // gen:fc55c20856b2
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcsdup(s: *const u16) -> *mut u16; // jscript-rust/src/prelude.rs // gen:30eb4ffb85d3
    pub fn wcsicmp(a: *const u16, b: *const u16) -> c_int; // browser-rust/src/prelude.rs // gen:d9102022f7d3
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcsnicmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> c_int; // crt-shared-rust/src/prelude.rs // gen:1a5324f4d6fe
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static IID_IMarshal: GUID; // aclui-rust/src/types_amd64.rs // gen:0e66a008cc4b
    pub static IID_ISequentialStream: GUID; // aclui-rust/src/types_amd64.rs // gen:c9c0decb2394
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CLSIDFromProgID(progid: LPCOLESTR, riid: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7325bee7cc77
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoGetClassObject( rclsid: *const CLSID, dwClsContext: DWORD, pServerInfo: *mut COSERVERINFO, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5b93887992d0
    pub fn CoMarshalInterface( pStm: LPSTREAM, riid: *const IID, pUnk: LPUNKNOWN, dwDestContext: DWORD, pvDestContext: LPVOID, mshlflags: DWORD, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:032823153f70
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoTaskMemRealloc(ptr: LPVOID, size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:4860dc8f7b8c
    pub fn CoUnmarshalInterface(pStm: LPSTREAM, riid: *const IID, ppv: *mut LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7a8dca515b1f
    pub fn CommitUrlCacheEntryW( lpszUrlName: LPCWSTR, lpszLocalFileName: LPCWSTR, ExpireTime: FILETIME, LastModifiedTime: FILETIME, CacheEntryType: u32, lpszHeaderInfo: LPWSTR, cchHeaderInfo: u32, lpszFileExtension: LPCWSTR, lpszOriginalUrl: LPCWSTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:8cbb09cac43e
    pub fn CopyFileW( lpExistingFileName: LPCWSTR, lpNewFileName: LPCWSTR, bFailIfExists: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7c1b132336eb
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn CreateDirectoryW( lpPathName: LPCWSTR, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24e1a381207a
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateGenericComposite( pmkFirst: LPMONIKER, pmkRest: LPMONIKER, ppmkComposite: *mut LPMONIKER, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:f2b2076569ab
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateUrlCacheEntryW( lpszUrlName: LPCWSTR, dwExpectedFileSize: u32, lpszFileExtension: LPCWSTR, lpszFileName: LPWSTR, dwReserved: u32, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:74e537a770d6
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DialogBoxParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:ff91da798971
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EnableWindow(arg1: HWND, arg2: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8d3790002bb6
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn FtpGetFileSize(arg1: HINTERNET, arg2: LPDWORD) -> DWORD; // rapps-rust/src/types_i386.rs // gen:de24b8a374a0
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetDriveTypeW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:94e1e8f87ab0
    pub fn GetFileAttributesA(lpFileName: LPCSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c3caa0621a20
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetFileTime(arg1: HANDLE, arg2: LPFILETIME, arg3: LPFILETIME, arg4: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b57e38b02ea4
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetPrivateProfileStringW( lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpDefault: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, lpFileName: LPCWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e751495e0765
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:cfdf49a723d0
    pub fn GetTempFileNameW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: UINT, arg4: LPWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:8301f5dedab4
    pub fn GetTempPathW(arg1: DWORD, arg2: LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:f4e2a5f33faa
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetVersionExW(arg1: LPOSVERSIONINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a5a1b9e0a808
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HttpEndRequestW( arg1: HINTERNET, arg2: LPINTERNET_BUFFERSW, arg3: u32, arg4: DWORD_PTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:88232b37247c
    pub fn HttpOpenRequestW( hConnect: HINTERNET, lpszVerb: LPCWSTR, lpszObjectName: LPCWSTR, lpszVersion: LPCWSTR, lpszReferrer: LPCWSTR, lplpszAcceptTypes: *mut LPCWSTR, dwFlags: u32, dwContext: DWORD_PTR, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:74150b886d8b
    pub fn HttpQueryInfoA( hRequest: HINTERNET, dwInfoLevel: u32, lpBuffer: *mut c_void, lpdwBufferLength: LPDWORD, lpdwIndex: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:45f80e902abe
    pub fn HttpQueryInfoW( hRequest: HINTERNET, dwInfoLevel: u32, lpBuffer: *mut c_void, lpdwBufferLength: LPDWORD, lpdwIndex: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:bb86009c54e1
    pub fn HttpSendRequestExW( arg1: HINTERNET, arg2: LPINTERNET_BUFFERSW, arg3: LPINTERNET_BUFFERSW, arg4: u32, arg5: DWORD_PTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:2ef7a2399085
    pub fn HttpSendRequestW( hRequest: HINTERNET, lpszHeaders: LPCWSTR, dwHeadersLength: u32, lpOptional: *mut c_void, dwOptionalLength: u32, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:3a16267e6b1c
    pub fn IdnToAscii( dwFlags: DWORD, lpUnicodeCharStr: LPCWSTR, cchUnicodeChar: ::core::ffi::c_int, lpASCIICharStr: LPWSTR, cchASCIIChar: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:331f0afb9d6a
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn InternetCloseHandle(arg1: HINTERNET) -> BOOL; // rapps-rust/src/types_i386.rs // gen:574a9a17c2a5
    pub fn InternetConnectW( arg1: HINTERNET, arg2: LPCWSTR, arg3: INTERNET_PORT, arg4: LPCWSTR, arg5: LPCWSTR, arg6: u32, arg7: u32, arg8: DWORD_PTR, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:bc8a3e5fdd17
    pub fn InternetErrorDlg( arg1: HWND, arg2: HINTERNET, arg3: u32, arg4: u32, arg5: *mut LPVOID, ) -> DWORD; // shell32-rust/src/island_i386.rs // gen:b019a3fc6371
    pub fn InternetLockRequestFile(arg1: HINTERNET, arg2: *mut HANDLE) -> BOOL; // rapps-rust/src/types_i386.rs // gen:2636030bd4a2
    pub fn InternetOpenUrlW( hInternet: HINTERNET, lpszUrl: LPCWSTR, lpszHeaders: LPCWSTR, dwHeadersLength: u32, dwFlags: u32, dwContext: DWORD_PTR, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:95840beb6883
    pub fn InternetOpenW( arg1: LPCWSTR, arg2: u32, arg3: LPCWSTR, arg4: LPCWSTR, arg5: u32, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:9763218a9f8d
    pub fn InternetQueryDataAvailable( hFile: HINTERNET, lpdwNumberOfBytesAvailable: LPDWORD, dwFlags: u32, dwContext: DWORD_PTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:7545a6f5c361
    pub fn InternetQueryOptionW( hInternet: HINTERNET, dwOption: u32, lpBuffer: *mut c_void, lpdwBufferLength: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:e357a9354da5
    pub fn InternetReadFile( hFile: HINTERNET, lpBuffer: *mut c_void, dwNumberOfBytesToRead: u32, lpdwNumberOfBytesRead: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:14af8796f80a
    pub fn InternetSetOptionW(arg1: HINTERNET, arg2: u32, arg3: *mut c_void, arg4: u32) -> BOOL; // shell32-rust/src/island_i386.rs // gen:be6c159fa2bf
    pub fn InternetSetStatusCallbackW( arg1: HINTERNET, arg2: INTERNET_STATUS_CALLBACK, ) -> INTERNET_STATUS_CALLBACK; // rapps-rust/src/types_i386.rs // gen:f43454b9c426
    pub fn InternetUnlockRequestFile(arg1: *mut c_void) -> BOOL; // shell32-rust/src/island_i386.rs // gen:129cb835d5fe
    pub fn InternetWriteFile( hFile: HINTERNET, lpBuffer: *const c_void, dwNumberOfBytesToWrite: u32, lpdwNumberOfBytesWritten: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:25dbc170a591
    pub fn IsWow64Process(arg1: HANDLE, arg2: PBOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6144d25fd435
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn MkParseDisplayName( pbc: LPBC, szUserName: LPCOLESTR, pchEaten: *mut ULONG, ppmk: *mut LPMONIKER, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:79e0edfa0e0b
    pub fn MsgWaitForMultipleObjects( nCount: DWORD, pHandles: *const HANDLE, fWaitAll: BOOL, dwMilliseconds: DWORD, dwWakeMask: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a80b34e695dd
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ParseURLW(pszUrl: LPCWSTR, ppu: *mut PARSEDURLW) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:7dd7b06bf698
    pub fn PathCreateFromUrlW( pszUrl: LPCWSTR, pszPath: LPWSTR, pcchPath: LPDWORD, dwFlags: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:960cdb07f102
    pub fn PathFindExtensionW(pszPath: LPCWSTR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:6dbe6b8c8fc6
    pub fn PeekMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8662c61ca102
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8762af9c2c00
    pub fn RegEnumValueW( hKey: HKEY, dwIndex: DWORD, lpValueName: LPWSTR, lpcchValueName: LPDWORD, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:9e72c4863aed
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn RegisterClipboardFormatW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:d22f8eb6b2db
    pub fn ReleaseStgMedium(arg1: LPSTGMEDIUM); // aclui-rust/src/types_i386.rs // gen:827070544624
    pub fn RemoveDirectoryW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f76e8add31ac
    pub fn SendDlgItemMessageW( arg1: HWND, arg2: ::core::ffi::c_int, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:450c63aa5336
    pub fn SetDlgItemTextW(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fad8ba8c12fb
    pub fn SetFilePointerEx( arg1: HANDLE, arg2: LARGE_INTEGER, arg3: PLARGE_INTEGER, arg4: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:714a68e003fa
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:543c23f38d91
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    pub fn ShellExecuteExW(arg1: LPSHELLEXECUTEINFOW) -> BOOL; // acppage-rust/src/types_i386.rs // gen:03f45e880901
    pub fn StrChrW(arg1: LPCWSTR, arg2: WCHAR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:288998a28d6a
    pub fn StrCmpNIW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: INT) -> ::core::ffi::c_int; // acppage-rust/src/types_i386.rs // gen:7a0e22d1f99b
    pub fn StrCmpNW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: INT) -> ::core::ffi::c_int; // acppage-rust/src/types_i386.rs // gen:3715f005175a
    pub fn StringFromCLSID(id: *const CLSID, arg1: *mut LPOLESTR) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:0946afa6da89
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn UrlCanonicalizeW( arg1: LPCWSTR, arg2: LPWSTR, pcchCanonicalized: LPDWORD, arg3: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:0ce55199b78f
    pub fn UrlCombineW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPWSTR, pcchCombined: LPDWORD, arg4: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:cc179e24f834
    pub fn UrlCompareW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: BOOL) -> ::core::ffi::c_int; // acppage-rust/src/types_i386.rs // gen:26494b1cdda1
    pub fn UrlGetPartW( arg1: LPCWSTR, arg2: LPWSTR, pcchOut: LPDWORD, arg3: DWORD, arg4: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:ce5e71194d72
    pub fn UrlUnescapeW(arg1: LPWSTR, arg2: LPWSTR, pcchUnescaped: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:c60a469dfff6
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyA(lpString1: LPSTR, lpString2: LPCSTR) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:035558f8c98c
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::urlmon::uri::CoInternetCombineIUri;
pub use crate::urlmon::uri::CoInternetCombineUrlEx;
pub use crate::urlmon::uri::CoInternetParseIUri;
pub use crate::urlmon::umon::CreateURLMoniker;
pub use crate::urlmon::umon::CreateURLMonikerEx2;
pub use crate::urlmon::uri::CreateUri;
pub use crate::urlmon::mimefilter::FindMimeFromData;
pub use crate::urlmon::sec_mgr::__WINE_DBCL_TRACE;
pub use crate::urlmon::bindctx::bsc_from_bctx;
pub use crate::urlmon::bindprot::create_binding_protocol;
pub use crate::urlmon::download::create_default_callback;
pub use crate::urlmon::download::download_to_cache;
pub use crate::urlmon::uri::find_domain_name;
pub use crate::urlmon::mimefilter::find_mime_from_ext;
pub use crate::urlmon::session::get_mime_filter;
pub use crate::urlmon::bindprot::get_notif_hwnd;
pub use crate::urlmon::session::get_protocol_handler;
pub use crate::urlmon::session::get_protocol_info;
pub use crate::urlmon::session::get_useragent;
pub use crate::urlmon::protocol::protocol_abort;
pub use crate::urlmon::protocol::protocol_close_connection;
pub use crate::urlmon::protocol::protocol_continue;
pub use crate::urlmon::protocol::protocol_lock_request;
pub use crate::urlmon::protocol::protocol_read;
pub use crate::urlmon::protocol::protocol_start;
pub use crate::urlmon::protocol::protocol_syncbinding;
pub use crate::urlmon::protocol::protocol_unlock_request;
pub use crate::urlmon::bindprot::release_notif_hwnd;
pub use crate::urlmon::bindprot::set_binding_sink;
pub use crate::urlmon::bindprot::task_proc_t;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const STREAM_SEEK_END: i32 = 2; // clang, binding.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// IMarshal: c2rust, uri.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IMarshal {
    pub lpVtbl: *const IMarshalVtbl,
}
// IMarshalVtbl: c2rust, uri.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IMarshalVtbl {
    pub QueryInterface: Option<
        unsafe extern "system" fn(*mut IMarshal, *const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
    >,
    pub AddRef: Option<unsafe extern "system" fn(*mut IMarshal) -> ULONG>,
    pub Release: Option<unsafe extern "system" fn(*mut IMarshal) -> ULONG>,
    pub GetUnmarshalClass: Option<
        unsafe extern "system" fn(
            *mut IMarshal,
            *const IID,
            *mut ::core::ffi::c_void,
            DWORD,
            *mut ::core::ffi::c_void,
            DWORD,
            *mut CLSID,
        ) -> HRESULT,
    >,
    pub GetMarshalSizeMax: Option<
        unsafe extern "system" fn(
            *mut IMarshal,
            *const IID,
            *mut ::core::ffi::c_void,
            DWORD,
            *mut ::core::ffi::c_void,
            DWORD,
            *mut DWORD,
        ) -> HRESULT,
    >,
    pub MarshalInterface: Option<
        unsafe extern "system" fn(
            *mut IMarshal,
            *mut IStream,
            *const IID,
            *mut ::core::ffi::c_void,
            DWORD,
            *mut ::core::ffi::c_void,
            DWORD,
        ) -> HRESULT,
    >,
    pub UnmarshalInterface: Option<
        unsafe extern "system" fn(
            *mut IMarshal,
            *mut IStream,
            *const IID,
            *mut *mut ::core::ffi::c_void,
        ) -> HRESULT,
    >,
    pub ReleaseMarshalData: Option<unsafe extern "system" fn(*mut IMarshal, *mut IStream) -> HRESULT>,
    pub DisconnectObject: Option<unsafe extern "system" fn(*mut IMarshal, DWORD) -> HRESULT>,
}
// _task_header_t: c2rust, bindprot.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _task_header_t {
    pub proc_0: task_proc_t,
    pub next: *mut task_header_t,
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
    ) -> ::core::ffi::c_int; // axinstall.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // axinstall.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // axinstall.c
}
extern "system" {
    pub fn IBindHost_RemoteMonikerBindToObject_Proxy(
        This: *mut IBindHost,
        pMk: *mut IMoniker,
        pBC: *mut IBindCtx,
        pBSC: *mut IBindStatusCallback,
        riid: *const IID,
        ppvObj: *mut *mut IUnknown,
    ) -> HRESULT; // usrmarshal.c
    pub fn IBindHost_RemoteMonikerBindToStorage_Proxy(
        This: *mut IBindHost,
        pMk: *mut IMoniker,
        pBC: *mut IBindCtx,
        pBSC: *mut IBindStatusCallback,
        riid: *const IID,
        ppvObj: *mut *mut IUnknown,
    ) -> HRESULT; // usrmarshal.c
    pub fn IBindStatusCallbackEx_RemoteGetBindInfoEx_Proxy(
        This: *mut IBindStatusCallbackEx,
        grfBINDF: *mut DWORD,
        pbindinfo: *mut RemBINDINFO,
        pstgmed: *mut RemSTGMEDIUM,
        grfBINDF2: *mut DWORD,
        pdwReserved: *mut DWORD,
    ) -> HRESULT; // usrmarshal.c
    pub fn IBindStatusCallback_RemoteGetBindInfo_Proxy(
        This: *mut IBindStatusCallback,
        grfBINDF: *mut DWORD,
        pbindinfo: *mut RemBINDINFO,
        pstgmed: *mut RemSTGMEDIUM,
    ) -> HRESULT; // usrmarshal.c
    pub fn IBindStatusCallback_RemoteOnDataAvailable_Proxy(
        This: *mut IBindStatusCallback,
        grfBSCF: DWORD,
        dwSize: DWORD,
        pformatetc: *mut RemFORMATETC,
        pstgmed: *mut RemSTGMEDIUM,
    ) -> HRESULT; // usrmarshal.c
    pub fn IWinInetHttpInfo_RemoteQueryInfo_Proxy(
        This: *mut IWinInetHttpInfo,
        dwOption: DWORD,
        pBuffer: *mut BYTE,
        pcbBuf: *mut DWORD,
        pdwFlags: *mut DWORD,
        pdwReserved: *mut DWORD,
    ) -> HRESULT; // usrmarshal.c
    pub fn IWinInetInfo_RemoteQueryOption_Proxy(
        This: *mut IWinInetInfo,
        dwOption: DWORD,
        pBuffer: *mut BYTE,
        pcbBuf: *mut DWORD,
    ) -> HRESULT; // usrmarshal.c
    pub fn RunSetupCommandW(
        hWnd: HWND,
        szCmdName: LPCWSTR,
        szInfSection: LPCWSTR,
        szDir: LPCWSTR,
        lpszTitle: LPCWSTR,
        phEXE: *mut HANDLE,
        dwFlags: DWORD,
        pvReserved: LPVOID,
    ) -> HRESULT; // axinstall.c
}
pub use crate::types::IID_IInternetSecurityManager as SID_SInternetSecurityManager; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_urlmon: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x75\x72\x6c\x6d\x6f\x6e\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_urlmon };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_CUri: GUID = GUID { Data1: 0xdf2fce13, Data2: 0x25ec, Data3: 0x45bb, Data4: [0x9d, 0x4c, 0xce, 0xcd, 0x47, 0xc2, 0x43, 0x0c] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GetUrlPolicyPermissions { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0x0fi32)) }; } // gen:c4d805816b20
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_ABORT: HRESULT = ((0x80004004u32) as HRESULT); // gen:aace7783eaab
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_PENDING: HRESULT = ((0x8000000Au32) as HRESULT); // gen:4bb18c9e0f1c
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const HWND_MESSAGE: HWND = (((-(3 as c_int))) as HWND); // gen:c12d02e5242d
#[inline] // gen:d0b72db05f06
pub unsafe fn IBindCallbackRedirect_Redirect(This: *mut IBindCallbackRedirect, lpcUrl: LPCWSTR, vbCancel: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).Redirect.unwrap_unchecked())(This, lpcUrl, vbCancel) } // widl C wrapper
#[inline] // gen:b1a5127403f9
pub unsafe fn IBindCallbackRedirect_Release(This: *mut IBindCallbackRedirect) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:76f4c5a3aed9
pub unsafe fn IBindCtx_AddRef(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7d068dfad2a8
pub unsafe fn IBindCtx_EnumObjectParam(This: *mut IBindCtx, ppenum: *mut *mut IEnumString) -> HRESULT { ((*(*This).lpVtbl).EnumObjectParam.unwrap_unchecked())(This, ppenum) } // widl C wrapper
#[inline] // gen:0cfb9d68838f
pub unsafe fn IBindCtx_GetBindOptions(This: *mut IBindCtx, pbindopts: *mut BIND_OPTS) -> HRESULT { ((*(*This).lpVtbl).GetBindOptions.unwrap_unchecked())(This, pbindopts) } // widl C wrapper
#[inline] // gen:ac6dac8d11ae
pub unsafe fn IBindCtx_GetObjectParam(This: *mut IBindCtx, pszKey: LPOLESTR, ppunk: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).GetObjectParam.unwrap_unchecked())(This, pszKey, ppunk) } // widl C wrapper
#[inline] // gen:6e94f73c10c2
pub unsafe fn IBindCtx_GetRunningObjectTable(This: *mut IBindCtx, pprot: *mut *mut IRunningObjectTable) -> HRESULT { ((*(*This).lpVtbl).GetRunningObjectTable.unwrap_unchecked())(This, pprot) } // widl C wrapper
#[inline] // gen:6b2bbf9a7236
pub unsafe fn IBindCtx_RegisterObjectBound(This: *mut IBindCtx, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).RegisterObjectBound.unwrap_unchecked())(This, punk) } // widl C wrapper
#[inline] // gen:6db572cfeb13
pub unsafe fn IBindCtx_RegisterObjectParam(This: *mut IBindCtx, pszKey: LPOLESTR, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).RegisterObjectParam.unwrap_unchecked())(This, pszKey, punk) } // widl C wrapper
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cb7c01ffb366
pub unsafe fn IBindCtx_ReleaseBoundObjects(This: *mut IBindCtx) -> HRESULT { ((*(*This).lpVtbl).ReleaseBoundObjects.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f69b2b1fce87
pub unsafe fn IBindCtx_RevokeObjectBound(This: *mut IBindCtx, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).RevokeObjectBound.unwrap_unchecked())(This, punk) } // widl C wrapper
#[inline] // gen:a4bd1e65c663
pub unsafe fn IBindCtx_RevokeObjectParam(This: *mut IBindCtx, pszKey: LPOLESTR) -> HRESULT { ((*(*This).lpVtbl).RevokeObjectParam.unwrap_unchecked())(This, pszKey) } // widl C wrapper
#[inline] // gen:6300572b767d
pub unsafe fn IBindCtx_SetBindOptions(This: *mut IBindCtx, pbindopts: *mut BIND_OPTS) -> HRESULT { ((*(*This).lpVtbl).SetBindOptions.unwrap_unchecked())(This, pbindopts) } // widl C wrapper
#[inline] // gen:7e7f89b6134f
pub unsafe fn IBindHost_MonikerBindToObject(This: *mut IBindHost, pMk: *mut IMoniker, pBC: *mut IBindCtx, pBSC: *mut IBindStatusCallback, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).MonikerBindToObject.unwrap_unchecked())(This, pMk, pBC, pBSC, riid, ppvObj) } // widl C wrapper
#[inline] // gen:4807394225ea
pub unsafe fn IBindHost_MonikerBindToStorage(This: *mut IBindHost, pMk: *mut IMoniker, pBC: *mut IBindCtx, pBSC: *mut IBindStatusCallback, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).MonikerBindToStorage.unwrap_unchecked())(This, pMk, pBC, pBSC, riid, ppvObj) } // widl C wrapper
#[inline] // gen:9a72ff2a1abe
pub unsafe fn IBindStatusCallbackEx_AddRef(This: *mut IBindStatusCallbackEx) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0d9eda5f1705
pub unsafe fn IBindStatusCallbackEx_GetBindInfoEx(This: *mut IBindStatusCallbackEx, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO, grfBINDF2: *mut DWORD, pdwReserved: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetBindInfoEx.unwrap_unchecked())(This, grfBINDF, pbindinfo, grfBINDF2, pdwReserved) } // widl C wrapper
#[inline] // gen:5b9e776fe7e0
pub unsafe fn IBindStatusCallbackEx_QueryInterface(This: *mut IBindStatusCallbackEx, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:79ff847666a1
pub unsafe fn IBindStatusCallbackEx_Release(This: *mut IBindStatusCallbackEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:54f09c37d6ef
pub unsafe fn IBindStatusCallback_AddRef(This: *mut IBindStatusCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:985b4f5e2372
pub unsafe fn IBindStatusCallback_GetBindInfo(This: *mut IBindStatusCallback, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT { ((*(*This).lpVtbl).GetBindInfo.unwrap_unchecked())(This, grfBINDF, pbindinfo) } // widl C wrapper
#[inline] // gen:895c75794b98
pub unsafe fn IBindStatusCallback_GetPriority(This: *mut IBindStatusCallback, pnPriority: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetPriority.unwrap_unchecked())(This, pnPriority) } // widl C wrapper
#[inline] // gen:4d6758cf95dc
pub unsafe fn IBindStatusCallback_OnDataAvailable(This: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT { ((*(*This).lpVtbl).OnDataAvailable.unwrap_unchecked())(This, grfBSCF, dwSize, pformatetc, pstgmed) } // widl C wrapper
#[inline] // gen:0ede0f972490
pub unsafe fn IBindStatusCallback_OnLowResource(This: *mut IBindStatusCallback, reserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).OnLowResource.unwrap_unchecked())(This, reserved) } // widl C wrapper
#[inline] // gen:b39998da1b49
pub unsafe fn IBindStatusCallback_OnObjectAvailable(This: *mut IBindStatusCallback, riid: *const IID, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).OnObjectAvailable.unwrap_unchecked())(This, riid, punk) } // widl C wrapper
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
#[inline] // gen:ff32aa02b5b4
pub unsafe fn IBinding_QueryInterface(This: *mut IBinding, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a9aec022a9e2
pub unsafe fn IBinding_Release(This: *mut IBinding) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:753028696ce2
pub unsafe fn IClassFactory_CreateInstance(This: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, pUnkOuter, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:766761f8085d
pub unsafe fn IClassFactory_Release(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bc6cde64cf01
pub unsafe fn IEnumFORMATETC_AddRef(This: *mut IEnumFORMATETC) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5a508f076f74
pub unsafe fn IHttpNegotiate2_GetRootSecurityId(This: *mut IHttpNegotiate2, pbSecurityId: *mut BYTE, pcbSecurityId: *mut DWORD, dwReserved: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).GetRootSecurityId.unwrap_unchecked())(This, pbSecurityId, pcbSecurityId, dwReserved) } // widl C wrapper
#[inline] // gen:6597d89898e9
pub unsafe fn IHttpNegotiate2_Release(This: *mut IHttpNegotiate2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bafbf2308e67
pub unsafe fn IHttpNegotiate_BeginningTransaction(This: *mut IHttpNegotiate, szURL: LPCWSTR, szHeaders: LPCWSTR, dwReserved: DWORD, pszAdditionalHeaders: *mut LPWSTR) -> HRESULT { ((*(*This).lpVtbl).BeginningTransaction.unwrap_unchecked())(This, szURL, szHeaders, dwReserved, pszAdditionalHeaders) } // widl C wrapper
#[inline] // gen:1cfa9c81dde3
pub unsafe fn IHttpNegotiate_OnResponse(This: *mut IHttpNegotiate, dwResponseCode: DWORD, szResponseHeaders: LPCWSTR, szRequestHeaders: LPCWSTR, pszAdditionalRequestHeaders: *mut LPWSTR) -> HRESULT { ((*(*This).lpVtbl).OnResponse.unwrap_unchecked())(This, dwResponseCode, szResponseHeaders, szRequestHeaders, pszAdditionalRequestHeaders) } // widl C wrapper
#[inline] // gen:a55062ec5a4d
pub unsafe fn IHttpNegotiate_Release(This: *mut IHttpNegotiate) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:162468f31866
pub unsafe fn IHttpSecurity_OnSecurityProblem(This: *mut IHttpSecurity, dwProblem: DWORD) -> HRESULT { ((*(*This).lpVtbl).OnSecurityProblem.unwrap_unchecked())(This, dwProblem) } // widl C wrapper
#[inline] // gen:4ade3879a602
pub unsafe fn IHttpSecurity_Release(This: *mut IHttpSecurity) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c2076f6ab2b3
pub unsafe fn IInternetBindInfo_AddRef(This: *mut IInternetBindInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1edaf6f1420
pub unsafe fn IInternetBindInfo_GetBindInfo(This: *mut IInternetBindInfo, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT { ((*(*This).lpVtbl).GetBindInfo.unwrap_unchecked())(This, grfBINDF, pbindinfo) } // widl C wrapper
#[inline] // gen:837c7ea2b43b
pub unsafe fn IInternetBindInfo_GetBindString(This: *mut IInternetBindInfo, ulStringType: ULONG, ppwzStr: *mut LPOLESTR, cEl: ULONG, pcElFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).GetBindString.unwrap_unchecked())(This, ulStringType, ppwzStr, cEl, pcElFetched) } // widl C wrapper
#[inline] // gen:bc3c97a70b06
pub unsafe fn IInternetBindInfo_Release(This: *mut IInternetBindInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:84c4482f7437
pub unsafe fn IInternetPriority_Release(This: *mut IInternetPriority) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c0e809a3639a
pub unsafe fn IInternetPriority_SetPriority(This: *mut IInternetPriority, nPriority: LONG) -> HRESULT { ((*(*This).lpVtbl).SetPriority.unwrap_unchecked())(This, nPriority) } // widl C wrapper
#[inline] // gen:4d596d2b4c72
pub unsafe fn IInternetProtocolEx_Abort(This: *mut IInternetProtocolEx, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).Abort.unwrap_unchecked())(This, hrReason, dwOptions) } // widl C wrapper
#[inline] // gen:7bc06085e6d0
pub unsafe fn IInternetProtocolEx_AddRef(This: *mut IInternetProtocolEx) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2054f1c52c38
pub unsafe fn IInternetProtocolEx_LockRequest(This: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRequest.unwrap_unchecked())(This, dwOptions) } // widl C wrapper
#[inline] // gen:58ce4690b5d9
pub unsafe fn IInternetProtocolEx_QueryInterface(This: *mut IInternetProtocolEx, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a1a331afb1db
pub unsafe fn IInternetProtocolEx_Read(This: *mut IInternetProtocolEx, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:35b47de46e10
pub unsafe fn IInternetProtocolEx_Release(This: *mut IInternetProtocolEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2ecb66aad80f
pub unsafe fn IInternetProtocolEx_Start(This: *mut IInternetProtocolEx, szUrl: LPCWSTR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT { ((*(*This).lpVtbl).Start.unwrap_unchecked())(This, szUrl, pOIProtSink, pOIBindInfo, grfPI, dwReserved) } // widl C wrapper
#[inline] // gen:e4ab8ac77a97
pub unsafe fn IInternetProtocolEx_StartEx(This: *mut IInternetProtocolEx, pUri: *mut IUri, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).StartEx.unwrap_unchecked())(This, pUri, pOIProtSink, pOIBindInfo, grfPI, dwReserved) } // widl C wrapper
#[inline] // gen:2fe122fa72c8
pub unsafe fn IInternetProtocolEx_Terminate(This: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).Terminate.unwrap_unchecked())(This, dwOptions) } // widl C wrapper
#[inline] // gen:9c63744f700f
pub unsafe fn IInternetProtocolEx_UnlockRequest(This: *mut IInternetProtocolEx) -> HRESULT { ((*(*This).lpVtbl).UnlockRequest.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5b7e05081a7a
pub unsafe fn IInternetProtocolInfo_CombineUrl(This: *mut IInternetProtocolInfo, pwzBaseUrl: LPCWSTR, pwzRelativeUrl: LPCWSTR, dwCombineFlags: DWORD, pwzResult: LPWSTR, cchResult: DWORD, pcchResult: *mut DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).CombineUrl.unwrap_unchecked())(This, pwzBaseUrl, pwzRelativeUrl, dwCombineFlags, pwzResult, cchResult, pcchResult, dwReserved) } // widl C wrapper
#[inline] // gen:2a7208b5f74e
pub unsafe fn IInternetProtocolInfo_CompareUrl(This: *mut IInternetProtocolInfo, pwzUrl1: LPCWSTR, pwzUrl2: LPCWSTR, dwCompareFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).CompareUrl.unwrap_unchecked())(This, pwzUrl1, pwzUrl2, dwCompareFlags) } // widl C wrapper
#[inline] // gen:ef83f8636127
pub unsafe fn IInternetProtocolInfo_ParseUrl(This: *mut IInternetProtocolInfo, pwzUrl: LPCWSTR, ParseAction: PARSEACTION, dwParseFlags: DWORD, pwzResult: LPWSTR, cchResult: DWORD, pcchResult: *mut DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).ParseUrl.unwrap_unchecked())(This, pwzUrl, ParseAction, dwParseFlags, pwzResult, cchResult, pcchResult, dwReserved) } // widl C wrapper
#[inline] // gen:95f50200173d
pub unsafe fn IInternetProtocolInfo_QueryInfo(This: *mut IInternetProtocolInfo, pwzUrl: LPCWSTR, OueryOption: QUERYOPTION, dwQueryFlags: DWORD, pBuffer: LPVOID, cbBuffer: DWORD, pcbBuf: *mut DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryInfo.unwrap_unchecked())(This, pwzUrl, OueryOption, dwQueryFlags, pBuffer, cbBuffer, pcbBuf, dwReserved) } // widl C wrapper
#[inline] // gen:56f6f40d0828
pub unsafe fn IInternetProtocolInfo_Release(This: *mut IInternetProtocolInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:df7169ca11b9
pub unsafe fn IInternetProtocolSink_AddRef(This: *mut IInternetProtocolSink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:780f7380b1d7
pub unsafe fn IInternetProtocolSink_QueryInterface(This: *mut IInternetProtocolSink, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:885193bbd638
pub unsafe fn IInternetProtocolSink_Release(This: *mut IInternetProtocolSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8c33a64ed0fd
pub unsafe fn IInternetProtocolSink_ReportData(This: *mut IInternetProtocolSink, grfBSCF: DWORD, ulProgress: ULONG, ulProgressMax: ULONG) -> HRESULT { ((*(*This).lpVtbl).ReportData.unwrap_unchecked())(This, grfBSCF, ulProgress, ulProgressMax) } // widl C wrapper
#[inline] // gen:3d506e02ba64
pub unsafe fn IInternetProtocolSink_ReportProgress(This: *mut IInternetProtocolSink, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).ReportProgress.unwrap_unchecked())(This, ulStatusCode, szStatusText) } // widl C wrapper
#[inline] // gen:928fa1611c07
pub unsafe fn IInternetProtocolSink_ReportResult(This: *mut IInternetProtocolSink, hrResult: HRESULT, dwError: DWORD, szResult: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).ReportResult.unwrap_unchecked())(This, hrResult, dwError, szResult) } // widl C wrapper
#[inline] // gen:919c1b21f7bc
pub unsafe fn IInternetProtocolSink_Switch(This: *mut IInternetProtocolSink, pProtocolData: *mut PROTOCOLDATA) -> HRESULT { ((*(*This).lpVtbl).Switch.unwrap_unchecked())(This, pProtocolData) } // widl C wrapper
#[inline] // gen:637094b00dcf
pub unsafe fn IInternetProtocol_Abort(This: *mut IInternetProtocol, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).Abort.unwrap_unchecked())(This, hrReason, dwOptions) } // widl C wrapper
#[inline] // gen:ec6118064b61
pub unsafe fn IInternetProtocol_AddRef(This: *mut IInternetProtocol) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:34cdd472ea66
pub unsafe fn IInternetProtocol_Continue(This: *mut IInternetProtocol, pProtocolData: *mut PROTOCOLDATA) -> HRESULT { ((*(*This).lpVtbl).Continue.unwrap_unchecked())(This, pProtocolData) } // widl C wrapper
#[inline] // gen:86fa78262f29
pub unsafe fn IInternetProtocol_LockRequest(This: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRequest.unwrap_unchecked())(This, dwOptions) } // widl C wrapper
#[inline] // gen:88db4a5d074b
pub unsafe fn IInternetProtocol_QueryInterface(This: *mut IInternetProtocol, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:d01fc6d7416f
pub unsafe fn IInternetProtocol_Read(This: *mut IInternetProtocol, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:63a0a3f1e29c
pub unsafe fn IInternetProtocol_Release(This: *mut IInternetProtocol) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:80f93ffce0bd
pub unsafe fn IInternetProtocol_Start(This: *mut IInternetProtocol, szUrl: LPCWSTR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT { ((*(*This).lpVtbl).Start.unwrap_unchecked())(This, szUrl, pOIProtSink, pOIBindInfo, grfPI, dwReserved) } // widl C wrapper
#[inline] // gen:0c509762b7e6
pub unsafe fn IInternetProtocol_Terminate(This: *mut IInternetProtocol, dwOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).Terminate.unwrap_unchecked())(This, dwOptions) } // widl C wrapper
#[inline] // gen:7913babd03e2
pub unsafe fn IInternetProtocol_UnlockRequest(This: *mut IInternetProtocol) -> HRESULT { ((*(*This).lpVtbl).UnlockRequest.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cc1ab1adc6e7
pub unsafe fn IInternetSecurityManagerEx2_AddRef(This: *mut IInternetSecurityManagerEx2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fa8aee26295a
pub unsafe fn IInternetSecurityManagerEx2_MapUrlToZoneEx2(This: *mut IInternetSecurityManagerEx2, pUri: *mut IUri, pdwZone: *mut DWORD, dwFlags: DWORD, ppwszMappedUrl: *mut LPWSTR, pdwOutFlags: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).MapUrlToZoneEx2.unwrap_unchecked())(This, pUri, pdwZone, dwFlags, ppwszMappedUrl, pdwOutFlags) } // widl C wrapper
#[inline] // gen:ab47380dbec0
pub unsafe fn IInternetSecurityManagerEx2_Release(This: *mut IInternetSecurityManagerEx2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d3932225d27
pub unsafe fn IInternetSecurityManager_GetSecurityId(This: *mut IInternetSecurityManager, pwszUrl: LPCWSTR, pbSecurityId: *mut BYTE, pcbSecurityId: *mut DWORD, dwReserved: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).GetSecurityId.unwrap_unchecked())(This, pwszUrl, pbSecurityId, pcbSecurityId, dwReserved) } // widl C wrapper
#[inline] // gen:02e4a7a4612a
pub unsafe fn IInternetSecurityManager_GetZoneMappings(This: *mut IInternetSecurityManager, dwZone: DWORD, ppenumString: *mut *mut IEnumString, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetZoneMappings.unwrap_unchecked())(This, dwZone, ppenumString, dwFlags) } // widl C wrapper
#[inline] // gen:f1c9ca903264
pub unsafe fn IInternetSecurityManager_MapUrlToZone(This: *mut IInternetSecurityManager, pwszUrl: LPCWSTR, pdwZone: *mut DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).MapUrlToZone.unwrap_unchecked())(This, pwszUrl, pdwZone, dwFlags) } // widl C wrapper
#[inline] // gen:3f290becb92e
pub unsafe fn IInternetSecurityManager_ProcessUrlAction(This: *mut IInternetSecurityManager, pwszUrl: LPCWSTR, dwAction: DWORD, pPolicy: *mut BYTE, cbPolicy: DWORD, pContext: *mut BYTE, cbContext: DWORD, dwFlags: DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).ProcessUrlAction.unwrap_unchecked())(This, pwszUrl, dwAction, pPolicy, cbPolicy, pContext, cbContext, dwFlags, dwReserved) } // widl C wrapper
#[inline] // gen:64c57d8f1d9b
pub unsafe fn IInternetSecurityManager_QueryCustomPolicy(This: *mut IInternetSecurityManager, pwszUrl: LPCWSTR, guidKey: *const GUID, ppPolicy: *mut *mut BYTE, pcbPolicy: *mut DWORD, pContext: *mut BYTE, cbContext: DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryCustomPolicy.unwrap_unchecked())(This, pwszUrl, guidKey, ppPolicy, pcbPolicy, pContext, cbContext, dwReserved) } // widl C wrapper
#[inline] // gen:baa2f793c662
pub unsafe fn IInternetSecurityManager_QueryInterface(This: *mut IInternetSecurityManager, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:86ed9463e787
pub unsafe fn IInternetSecurityManager_Release(This: *mut IInternetSecurityManager) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7cdbcceb8c71
pub unsafe fn IInternetSecurityManager_SetZoneMapping(This: *mut IInternetSecurityManager, dwZone: DWORD, lpszPattern: LPCWSTR, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetZoneMapping.unwrap_unchecked())(This, dwZone, lpszPattern, dwFlags) } // widl C wrapper
#[inline] // gen:ee4a350bcc80
pub unsafe fn IInternetSecurityMgrSite_AddRef(This: *mut IInternetSecurityMgrSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b13ee03ef5a3
pub unsafe fn IInternetSecurityMgrSite_QueryInterface(This: *mut IInternetSecurityMgrSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:da1f8fb4bcd3
pub unsafe fn IInternetSecurityMgrSite_Release(This: *mut IInternetSecurityMgrSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b32febee3b04
pub unsafe fn IInternetSession_AddRef(This: *mut IInternetSession) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a63a1469cf5
pub unsafe fn IInternetZoneManagerEx2_AddRef(This: *mut IInternetZoneManagerEx2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b2f7f4c97743
pub unsafe fn IInternetZoneManagerEx2_GetZoneAttributes(This: *mut IInternetZoneManagerEx2, dwZone: DWORD, pZoneAttributes: *mut ZONEATTRIBUTES) -> HRESULT { ((*(*This).lpVtbl).GetZoneAttributes.unwrap_unchecked())(This, dwZone, pZoneAttributes) } // widl C wrapper
#[inline] // gen:ef661ae452ee
pub unsafe fn IMonikerProp_PutProperty(This: *mut IMonikerProp, mkp: MONIKERPROPERTY, val: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).PutProperty.unwrap_unchecked())(This, mkp, val) } // widl C wrapper
#[inline] // gen:6569863ca9f5
pub unsafe fn IMonikerProp_Release(This: *mut IMonikerProp) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e4dd8fbc1708
pub unsafe fn IMoniker_BindToObject(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riidResult: *const IID, ppvResult: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToObject.unwrap_unchecked())(This, pbc, pmkToLeft, riidResult, ppvResult) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:03078e2abb39
pub unsafe fn IMoniker_GetClassID(This: *mut IMoniker, pClassID: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetClassID.unwrap_unchecked())(This, pClassID) } // widl C wrapper
#[inline] // gen:a73daeddcc95
pub unsafe fn IMoniker_GetDisplayName(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, ppszDisplayName: *mut LPOLESTR) -> HRESULT { ((*(*This).lpVtbl).GetDisplayName.unwrap_unchecked())(This, pbc, pmkToLeft, ppszDisplayName) } // widl C wrapper
#[inline] // gen:1a73284c7b43
pub unsafe fn IMoniker_QueryInterface(This: *mut IMoniker, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const INET_E_CANNOT_CONNECT: HRESULT = ((0x800C0004u32) as HRESULT); // gen:e15c965201a1
pub const INET_E_CANNOT_INSTANTIATE_OBJECT: HRESULT = ((0x800C0010u32) as HRESULT); // gen:720c8b0b4985
pub const INET_E_DATA_NOT_AVAILABLE: HRESULT = ((0x800C0007u32) as HRESULT); // gen:3434e53bc143
pub const INET_E_DEFAULT_ACTION: HRESULT = ((0x800C0011u32) as HRESULT); // gen:2d93e5c86e16
pub const INET_E_DOWNLOAD_FAILURE: HRESULT = ((0x800C0008u32) as HRESULT); // gen:e9988fed4387
pub const INET_E_INVALID_CERTIFICATE: HRESULT = ((0x800C0019u32) as HRESULT); // gen:5100169ef51a
pub const INET_E_INVALID_URL: HRESULT = ((0x800C0002u32) as HRESULT); // gen:04ce563c104e
pub const INET_E_NO_SESSION: HRESULT = ((0x800C0003u32) as HRESULT); // gen:56a6c992a288
pub const INET_E_NO_VALID_MEDIA: HRESULT = ((0x800C000Au32) as HRESULT); // gen:d0b2d2d4dd4a
pub const INET_E_REDIRECT_FAILED: HRESULT = ((0x800C0014u32) as HRESULT); // gen:488afda7de09
pub const INET_E_RESOURCE_NOT_FOUND: HRESULT = ((0x800C0005u32) as HRESULT); // gen:afb6011c824e
pub const INET_E_RESULT_DISPATCHED: HRESULT = ((0x800C0200u32) as HRESULT); // gen:a6e213761232
pub const INET_E_USE_DEFAULT_SETTING: HRESULT = ((0x800C0012u32) as HRESULT); // gen:4d4867a9d750
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
#[inline] // gen:2d2a8f29212a
pub unsafe fn IParseDisplayName_ParseDisplayName(This: *mut IParseDisplayName, pbc: *mut IBindCtx, pszDisplayName: LPOLESTR, pchEaten: *mut ULONG, ppmkOut: *mut *mut IMoniker) -> HRESULT { ((*(*This).lpVtbl).ParseDisplayName.unwrap_unchecked())(This, pbc, pszDisplayName, pchEaten, ppmkOut) } // widl C wrapper
#[inline] // gen:68e5ba5444e3
pub unsafe fn IParseDisplayName_Release(This: *mut IParseDisplayName) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f08e00e09f2f
pub unsafe fn IPersistMoniker_Load(This: *mut IPersistMoniker, fFullyAvailable: BOOL, pimkName: *mut IMoniker, pibc: LPBC, grfMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, fFullyAvailable, pimkName, pibc, grfMode) } // widl C wrapper
#[inline] // gen:c9b916d18370
pub unsafe fn IPersistMoniker_QueryInterface(This: *mut IPersistMoniker, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:60406537ed07
pub unsafe fn IPersistMoniker_Release(This: *mut IPersistMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b76803f9569
pub unsafe fn IPersistStream_GetSizeMax(This: *mut IPersistStream, pcbSize: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).GetSizeMax.unwrap_unchecked())(This, pcbSize) } // widl C wrapper
#[inline] // gen:13bcdecdceff
pub unsafe fn IPersistStream_Load(This: *mut IPersistStream, pStm: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:1e34b913db2e
pub unsafe fn IRunningObjectTable_GetObject(This: *mut IRunningObjectTable, pmkObjectName: *mut IMoniker, ppunkObject: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).GetObject.unwrap_unchecked())(This, pmkObjectName, ppunkObject) } // widl C wrapper
#[inline] // gen:79db09419bd3
pub unsafe fn IRunningObjectTable_IsRunning(This: *mut IRunningObjectTable, pmkObjectName: *mut IMoniker) -> HRESULT { ((*(*This).lpVtbl).IsRunning.unwrap_unchecked())(This, pmkObjectName) } // widl C wrapper
#[inline] // gen:1742adf6e68e
pub unsafe fn IRunningObjectTable_Release(This: *mut IRunningObjectTable) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8748b95f2e30
pub unsafe fn IServiceProvider_Release(This: *mut IServiceProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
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
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3e352e2d2e80
pub unsafe fn IUriContainer_GetIUri(This: *mut IUriContainer, ppIUri: *mut *mut IUri) -> HRESULT { ((*(*This).lpVtbl).GetIUri.unwrap_unchecked())(This, ppIUri) } // widl C wrapper
#[inline] // gen:88f666d1f77f
pub unsafe fn IUriContainer_Release(This: *mut IUriContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fe841f2f4159
pub unsafe fn IUri_AddRef(This: *mut IUri) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:917792e78508
pub unsafe fn IUri_GetAbsoluteUri(This: *mut IUri, pbstrAbsoluteUri: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetAbsoluteUri.unwrap_unchecked())(This, pbstrAbsoluteUri) } // widl C wrapper
#[inline] // gen:8e7cae2fa6c9
pub unsafe fn IUri_GetDisplayUri(This: *mut IUri, pbstrDisplayString: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetDisplayUri.unwrap_unchecked())(This, pbstrDisplayString) } // widl C wrapper
#[inline] // gen:17b4de2fc5ac
pub unsafe fn IUri_GetDomain(This: *mut IUri, pbstrDomain: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetDomain.unwrap_unchecked())(This, pbstrDomain) } // widl C wrapper
#[inline] // gen:6a6e0630fdef
pub unsafe fn IUri_GetExtension(This: *mut IUri, pbstrExtension: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetExtension.unwrap_unchecked())(This, pbstrExtension) } // widl C wrapper
#[inline] // gen:44de9411b1b9
pub unsafe fn IUri_GetFragment(This: *mut IUri, pbstrFragment: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetFragment.unwrap_unchecked())(This, pbstrFragment) } // widl C wrapper
#[inline] // gen:77c3e441deeb
pub unsafe fn IUri_GetHost(This: *mut IUri, pbstrHost: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetHost.unwrap_unchecked())(This, pbstrHost) } // widl C wrapper
#[inline] // gen:2695eb511ea3
pub unsafe fn IUri_GetPassword(This: *mut IUri, pbstrPassword: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetPassword.unwrap_unchecked())(This, pbstrPassword) } // widl C wrapper
#[inline] // gen:dcc179c8cfbc
pub unsafe fn IUri_GetPath(This: *mut IUri, pbstrPath: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetPath.unwrap_unchecked())(This, pbstrPath) } // widl C wrapper
#[inline] // gen:08fb4cd64d68
pub unsafe fn IUri_GetPathAndQuery(This: *mut IUri, pbstrPathAndQuery: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetPathAndQuery.unwrap_unchecked())(This, pbstrPathAndQuery) } // widl C wrapper
#[inline] // gen:c54ed94b9d9f
pub unsafe fn IUri_GetPort(This: *mut IUri, pdwPort: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetPort.unwrap_unchecked())(This, pdwPort) } // widl C wrapper
#[inline] // gen:4c27253bc110
pub unsafe fn IUri_GetPropertyBSTR(This: *mut IUri, uriProp: Uri_PROPERTY, pbstrProperty: *mut BSTR, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetPropertyBSTR.unwrap_unchecked())(This, uriProp, pbstrProperty, dwFlags) } // widl C wrapper
#[inline] // gen:b5e5b99d6632
pub unsafe fn IUri_GetPropertyDWORD(This: *mut IUri, uriProp: Uri_PROPERTY, pdwProperty: *mut DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetPropertyDWORD.unwrap_unchecked())(This, uriProp, pdwProperty, dwFlags) } // widl C wrapper
#[inline] // gen:8b341ea1448e
pub unsafe fn IUri_GetPropertyLength(This: *mut IUri, uriProp: Uri_PROPERTY, pcchProperty: *mut DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetPropertyLength.unwrap_unchecked())(This, uriProp, pcchProperty, dwFlags) } // widl C wrapper
#[inline] // gen:940c2b48cde7
pub unsafe fn IUri_GetRawUri(This: *mut IUri, pbstrRawUri: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetRawUri.unwrap_unchecked())(This, pbstrRawUri) } // widl C wrapper
#[inline] // gen:aa77d834f652
pub unsafe fn IUri_GetScheme(This: *mut IUri, pdwScheme: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetScheme.unwrap_unchecked())(This, pdwScheme) } // widl C wrapper
#[inline] // gen:2601027ccabf
pub unsafe fn IUri_GetSchemeName(This: *mut IUri, pbstrSchemeName: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetSchemeName.unwrap_unchecked())(This, pbstrSchemeName) } // widl C wrapper
#[inline] // gen:fbed48ed85fb
pub unsafe fn IUri_GetUserName(This: *mut IUri, pbstrUserName: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetUserName.unwrap_unchecked())(This, pbstrUserName) } // widl C wrapper
#[inline] // gen:0ab6539c9e18
pub unsafe fn IUri_QueryInterface(This: *mut IUri, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:599d481a5021
pub unsafe fn IUri_Release(This: *mut IUri) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2e7ebfbf5fc7
pub unsafe fn IWinInetHttpInfo_QueryInfo(This: *mut IWinInetHttpInfo, dwOption: DWORD, pBuffer: LPVOID, pcbBuf: *mut DWORD, pdwFlags: *mut DWORD, pdwReserved: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryInfo.unwrap_unchecked())(This, dwOption, pBuffer, pcbBuf, pdwFlags, pdwReserved) } // widl C wrapper
#[inline] // gen:6c0ce2c127a9
pub unsafe fn IWinInetHttpInfo_Release(This: *mut IWinInetHttpInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6b17030f48c4
pub unsafe fn IWinInetInfo_QueryOption(This: *mut IWinInetInfo, dwOption: DWORD, pBuffer: LPVOID, pcbBuf: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryOption.unwrap_unchecked())(This, dwOption, pBuffer, pcbBuf) } // widl C wrapper
#[inline] // gen:1346a02be8d4
pub unsafe fn IWinInetInfo_Release(This: *mut IWinInetInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93a6b84822db
pub unsafe fn IWindowForBindingUI_GetWindow(This: *mut IWindowForBindingUI, rguidReason: *const GUID, phwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindow.unwrap_unchecked())(This, rguidReason, phwnd) } // widl C wrapper
#[inline] // gen:cfde1019fa90
pub unsafe fn IWindowForBindingUI_Release(This: *mut IWindowForBindingUI) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const MK_E_NEEDGENERIC: HRESULT = ((0x800401E2u32) as HRESULT); // gen:daf6c6b0d2ee
pub const MK_E_NOINVERSE: HRESULT = ((0x800401ECu32) as HRESULT); // gen:a873e8e5e7c8
pub const MK_E_SYNTAX: HRESULT = ((0x800401E4u32) as HRESULT); // gen:6cdf4aa23f4b
pub const MK_S_ASYNCHRONOUS: HRESULT = ((0x000401E8) as HRESULT); // gen:6645716c582e
pub const MK_S_REDUCED_TO_SELF: HRESULT = ((0x000401E2) as HRESULT); // gen:c6c216c208f0
pub const NOERROR: HRESULT = ((0) as HRESULT); // gen:e8f751a60ae6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const REGDB_E_CLASSNOTREG: HRESULT = ((0x80040154u32) as HRESULT); // gen:b3928eb86c06
pub const RPC_E_RETRY: HRESULT = ((0x80010109u32) as HRESULT); // gen:0c5479b8cae8
pub const STG_E_ACCESSDENIED: HRESULT = ((0x80030005u32) as HRESULT); // gen:273b6a1444cc
pub const STG_E_INSUFFICIENTMEMORY: HRESULT = ((0x80030008u32) as HRESULT); // gen:3e00ce984444
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub use crate::{GetUrlPolicyPermissions, IsEqualCLSID, IsEqualIID, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/urlmon/urlmon_main.h:64: header-inline `URLMON_LockModule` // gen:04bf241e92fe
#[allow(dead_code)]
#[inline]
pub unsafe fn URLMON_LockModule() {
    InterlockedIncrement(core::ptr::addr_of_mut!(URLMON_refCount));
}
// dll/win32/urlmon/urlmon_main.h:65: header-inline `URLMON_UnlockModule` // gen:511180b6c294
#[allow(dead_code)]
#[inline]
pub unsafe fn URLMON_UnlockModule() {
    InterlockedDecrement(core::ptr::addr_of_mut!(URLMON_refCount));
}
// dll/win32/urlmon/urlmon_main.h:251: header-inline `strdupAtoW` // gen:ee9b2b3b9802
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupAtoW(str: *const ::core::ffi::c_char) -> *mut WCHAR {
    let mut ret: LPWSTR = core::ptr::null_mut();

    if !str.is_null() {
        let len: DWORD = MultiByteToWideChar(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0) as DWORD;
        ret = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !ret.is_null() {
            MultiByteToWideChar(CP_ACP, 0, str, -1, ret, len as ::core::ffi::c_int);
        }
    }

    ret
}
// dll/win32/urlmon/urlmon_main.h:236: header-inline `strndupW` // gen:d07549e21fac
#[allow(dead_code)]
#[inline]
pub unsafe fn strndupW(str: LPCWSTR, len: ::core::ffi::c_int) -> *mut WCHAR {
    let mut ret: LPWSTR = core::ptr::null_mut();

    if !str.is_null() {
        ret = malloc(((len + 1) as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !ret.is_null() {
            memcpy(
                ret as *mut _,
                str as *const _,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            *ret.add(len as usize) = 0;
        }
    }

    ret
}
// ==== end port macros ====
