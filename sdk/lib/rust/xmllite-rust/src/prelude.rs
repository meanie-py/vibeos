//! xmllite-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const DtdProcessing_Prohibit: DtdProcessing = DtdProcessing_DtdProcessing_Prohibit; // island enum // gen:a5675d77e47d
pub const MX_E_ENCODING: XmlError = XmlError_MX_E_ENCODING; // island enum // gen:26a65a4e1266
pub const MX_E_INPUTEND: XmlError = XmlError_MX_E_INPUTEND; // island enum // gen:7bc9400aa469
pub const NC_E_NAMECOLON: XmlError = XmlError_NC_E_NAMECOLON; // island enum // gen:fc7f045f2c46
pub const NC_E_QNAMECHARACTER: XmlError = XmlError_NC_E_QNAMECHARACTER; // island enum // gen:f45d17faabbb
pub const NC_E_QNAMECOLON: XmlError = XmlError_NC_E_QNAMECOLON; // island enum // gen:11c9636d7b64
pub const SC_E_MAXELEMENTDEPTH: XmlError = XmlError_SC_E_MAXELEMENTDEPTH; // island enum // gen:b8aa733307ce
pub const WC_E_CDSECTEND: XmlError = XmlError_WC_E_CDSECTEND; // island enum // gen:0c8532f82c7d
pub const WC_E_COMMENT: XmlError = XmlError_WC_E_COMMENT; // island enum // gen:cc7748b884f5
pub const WC_E_DECLDOCTYPE: XmlError = XmlError_WC_E_DECLDOCTYPE; // island enum // gen:00e2a05fccaa
pub const WC_E_DIGIT: XmlError = XmlError_WC_E_DIGIT; // island enum // gen:f676ebd89b8f
pub const WC_E_DTDPROHIBITED: XmlError = XmlError_WC_E_DTDPROHIBITED; // island enum // gen:a68fecde66f6
pub const WC_E_ELEMENTMATCH: XmlError = XmlError_WC_E_ELEMENTMATCH; // island enum // gen:6ba7318c2a1c
pub const WC_E_ENCNAME: XmlError = XmlError_WC_E_ENCNAME; // island enum // gen:87d820c853ad
pub const WC_E_EQUAL: XmlError = XmlError_WC_E_EQUAL; // island enum // gen:0ae4981f1d11
pub const WC_E_GREATERTHAN: XmlError = XmlError_WC_E_GREATERTHAN; // island enum // gen:7405d97e4841
pub const WC_E_HEXDIGIT: XmlError = XmlError_WC_E_HEXDIGIT; // island enum // gen:95fb88daae86
pub const WC_E_LEADINGXML: XmlError = XmlError_WC_E_LEADINGXML; // island enum // gen:a68f8f682176
pub const WC_E_LESSTHAN: XmlError = XmlError_WC_E_LESSTHAN; // island enum // gen:b18fcc42eca4
pub const WC_E_NAMECHARACTER: XmlError = XmlError_WC_E_NAMECHARACTER; // island enum // gen:09965b8c6a97
pub const WC_E_PI: XmlError = XmlError_WC_E_PI; // island enum // gen:0ed36d1627f4
pub const WC_E_PUBLICID: XmlError = XmlError_WC_E_PUBLICID; // island enum // gen:21505ddec4dd
pub const WC_E_QUOTE: XmlError = XmlError_WC_E_QUOTE; // island enum // gen:36e6ec32dca1
pub const WC_E_SEMICOLON: XmlError = XmlError_WC_E_SEMICOLON; // island enum // gen:f4ee1c347b3e
pub const WC_E_SYNTAX: XmlError = XmlError_WC_E_SYNTAX; // island enum // gen:31d200301b97
pub const WC_E_UNDECLAREDENTITY: XmlError = XmlError_WC_E_UNDECLAREDENTITY; // island enum // gen:a0f2da9207d6
pub const WC_E_WHITESPACE: XmlError = XmlError_WC_E_WHITESPACE; // island enum // gen:a3f7c83dd291
pub const WC_E_XMLCHARACTER: XmlError = XmlError_WC_E_XMLCHARACTER; // island enum // gen:769e7c4edebd
pub const WC_E_XMLDECL: XmlError = XmlError_WC_E_XMLDECL; // island enum // gen:3c44c605ace5
pub const WR_E_INVALIDACTION: XmlError = XmlError_WR_E_INVALIDACTION; // island enum // gen:eb579152c591
pub const WR_E_INVALIDSURROGATEPAIR: XmlError = XmlError_WR_E_INVALIDSURROGATEPAIR; // island enum // gen:0f460547af1b
pub const WR_E_INVALIDXMLSPACE: XmlError = XmlError_WR_E_INVALIDXMLSPACE; // island enum // gen:9ef998bf5b52
pub const WR_E_NONWHITESPACE: XmlError = XmlError_WR_E_NONWHITESPACE; // island enum // gen:483874028c89
pub const WR_E_NSPREFIXDECLARED: XmlError = XmlError_WR_E_NSPREFIXDECLARED; // island enum // gen:51d9e1b6d261
pub const WR_E_NSPREFIXWITHEMPTYNSURI: XmlError = XmlError_WR_E_NSPREFIXWITHEMPTYNSURI; // island enum // gen:e617b1dc854c
pub const WR_E_XMLNSPREFIXDECLARATION: XmlError = XmlError_WR_E_XMLNSPREFIXDECLARATION; // island enum // gen:484e2c04db8d
pub const WR_E_XMLNSURIDECLARATION: XmlError = XmlError_WR_E_XMLNSURIDECLARATION; // island enum // gen:afdfbe158bf7
pub const WR_E_XMLPREFIXDECLARATION: XmlError = XmlError_WR_E_XMLPREFIXDECLARATION; // island enum // gen:3d18d928dc56
pub const XmlConformanceLevel_Document: XmlConformanceLevel = XmlConformanceLevel_XmlConformanceLevel_Document; // island enum // gen:b4108ee90703
pub const XmlEncoding_USASCII: xml_encoding = xml_encoding_XmlEncoding_USASCII; // island enum // gen:8d1e4e07ba9e
pub const XmlEncoding_UTF16: xml_encoding = xml_encoding_XmlEncoding_UTF16; // island enum // gen:643b8be3102f
pub const XmlEncoding_UTF8: xml_encoding = xml_encoding_XmlEncoding_UTF8; // island enum // gen:04be041cd700
pub const XmlEncoding_Unknown: xml_encoding = xml_encoding_XmlEncoding_Unknown; // island enum // gen:a1232940457f
pub const XmlNodeType_Attribute: XmlNodeType = XmlNodeType_XmlNodeType_Attribute; // island enum // gen:67b4c48529c8
pub const XmlNodeType_CDATA: XmlNodeType = XmlNodeType_XmlNodeType_CDATA; // island enum // gen:371089dc62ee
pub const XmlNodeType_Comment: XmlNodeType = XmlNodeType_XmlNodeType_Comment; // island enum // gen:2e67a20214f0
pub const XmlNodeType_DocumentType: XmlNodeType = XmlNodeType_XmlNodeType_DocumentType; // island enum // gen:8cede913825a
pub const XmlNodeType_Element: XmlNodeType = XmlNodeType_XmlNodeType_Element; // island enum // gen:9a1953184bdb
pub const XmlNodeType_EndElement: XmlNodeType = XmlNodeType_XmlNodeType_EndElement; // island enum // gen:fed647ba25a6
pub const XmlNodeType_None: XmlNodeType = XmlNodeType_XmlNodeType_None; // island enum // gen:229687422a99
pub const XmlNodeType_ProcessingInstruction: XmlNodeType = XmlNodeType_XmlNodeType_ProcessingInstruction; // island enum // gen:2b7cffa3e47a
pub const XmlNodeType_Text: XmlNodeType = XmlNodeType_XmlNodeType_Text; // island enum // gen:669674ebb7a8
pub const XmlNodeType_Whitespace: XmlNodeType = XmlNodeType_XmlNodeType_Whitespace; // island enum // gen:4bf38d008f8d
pub const XmlNodeType_XmlDeclaration: XmlNodeType = XmlNodeType_XmlNodeType_XmlDeclaration; // island enum // gen:afdde7caa9fa
pub const XmlReadState_Closed: XmlReadState = XmlReadState_XmlReadState_Closed; // island enum // gen:6d1f011e05f4
pub const XmlReadState_EndOfFile: XmlReadState = XmlReadState_XmlReadState_EndOfFile; // island enum // gen:276bed4f9695
pub const XmlReadState_Error: XmlReadState = XmlReadState_XmlReadState_Error; // island enum // gen:3f57b0b2b856
pub const XmlReadState_Initial: XmlReadState = XmlReadState_XmlReadState_Initial; // island enum // gen:a83c59914208
pub const XmlReadState_Interactive: XmlReadState = XmlReadState_XmlReadState_Interactive; // island enum // gen:545b5612da66
pub const XmlReaderProperty_DtdProcessing: XmlReaderProperty = XmlReaderProperty_XmlReaderProperty_DtdProcessing; // island enum // gen:19fbdbf1ddbf
pub const XmlReaderProperty_MaxElementDepth: XmlReaderProperty = XmlReaderProperty_XmlReaderProperty_MaxElementDepth; // island enum // gen:58e902b1388e
pub const XmlReaderProperty_MultiLanguage: XmlReaderProperty = XmlReaderProperty_XmlReaderProperty_MultiLanguage; // island enum // gen:83fc1763b19a
pub const XmlReaderProperty_ReadState: XmlReaderProperty = XmlReaderProperty_XmlReaderProperty_ReadState; // island enum // gen:87e9b11b9dd9
pub const XmlReaderProperty_XmlResolver: XmlReaderProperty = XmlReaderProperty_XmlReaderProperty_XmlResolver; // island enum // gen:cbff623ce134
pub const XmlStandalone_No: XmlStandalone = XmlStandalone_XmlStandalone_No; // island enum // gen:fadc2fb3006f
pub const XmlStandalone_Omit: XmlStandalone = XmlStandalone_XmlStandalone_Omit; // island enum // gen:65735c9c748c
pub const XmlStandalone_Yes: XmlStandalone = XmlStandalone_XmlStandalone_Yes; // island enum // gen:71d558c1d6f1
pub const XmlWriterProperty_ByteOrderMark: XmlWriterProperty = XmlWriterProperty_XmlWriterProperty_ByteOrderMark; // island enum // gen:007f4da1d749
pub const XmlWriterProperty_ConformanceLevel: XmlWriterProperty = XmlWriterProperty_XmlWriterProperty_ConformanceLevel; // island enum // gen:3cf1f7164b48
pub const XmlWriterProperty_Indent: XmlWriterProperty = XmlWriterProperty_XmlWriterProperty_Indent; // island enum // gen:ba7a42b23d13
pub const XmlWriterProperty_OmitXmlDeclaration: XmlWriterProperty = XmlWriterProperty_XmlWriterProperty_OmitXmlDeclaration; // island enum // gen:703d5642a6ea
pub const _DtdProcessing_Last: DtdProcessing = DtdProcessing__DtdProcessing_Last; // island enum // gen:91b16a3e2477
pub const _XmlNodeType_Last: XmlNodeType = XmlNodeType__XmlNodeType_Last; // island enum // gen:edc849cb8c7f
extern "C" {
    pub fn abs(_X: ::core::ffi::c_int) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a913ac49f5b9
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcsstr(_Str: *const u16, _SubStr: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:7cf3c8c98827
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
}
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_xmllite: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x78\x6d\x6c\x6c\x69\x74\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_xmllite };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IS_HIGH_SURROGATE { ($p0:expr $(,)?) => { ((((((($p0 >= 0xd800) as c_int)) as isize) != 0) && ((((($p0 <= 0xdbff) as c_int)) as isize) != 0)) as c_int) }; } // gen:d716917c6255
#[macro_export] macro_rules! IS_LOW_SURROGATE { ($p0:expr $(,)?) => { ((((((($p0 >= 0xdc00) as c_int)) as isize) != 0) && ((((($p0 <= 0xdfff) as c_int)) as isize) != 0)) as c_int) }; } // gen:dd812ae7fbfd
#[macro_export] macro_rules! IS_SURROGATE_PAIR { ($p0:expr, $p1:expr $(,)?) => { (((((((((((($p0 >= 0xd800) as c_int)) as isize) != 0) && ((((($p0 <= 0xdbff) as c_int)) as isize) != 0)) as c_int)) as isize) != 0) && (((((((((($p1 >= 0xdc00) as c_int)) as isize) != 0) && ((((($p1 <= 0xdfff) as c_int)) as isize) != 0)) as c_int)) as isize) != 0)) as c_int) }; } // gen:f78ada504503
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_PENDING: HRESULT = ((0x8000000Au32) as HRESULT); // gen:4bb18c9e0f1c
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:30be18c77763
pub unsafe fn IMalloc_AddRef(This: *mut IMalloc) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e0593c970dd4
pub unsafe fn IMalloc_Release(This: *mut IMalloc) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cae3e2464e61
pub unsafe fn ISequentialStream_Read(This: *mut ISequentialStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:e4494f9957e2
pub unsafe fn ISequentialStream_Release(This: *mut ISequentialStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:32180efa9531
pub unsafe fn ISequentialStream_Write(This: *mut ISequentialStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9b6b390def8a
pub unsafe fn IXmlReader_AddRef(This: *mut IXmlReader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a3ccff54b368
pub unsafe fn IXmlReader_GetDepth(This: *mut IXmlReader, depth: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetDepth.unwrap_unchecked())(This, depth) } // widl C wrapper
#[inline] // gen:fc1875650999
pub unsafe fn IXmlReader_GetLocalName(This: *mut IXmlReader, local_name: *mut LPCWSTR, locale_name_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetLocalName.unwrap_unchecked())(This, local_name, locale_name_length) } // widl C wrapper
#[inline] // gen:2fbdddacb47b
pub unsafe fn IXmlReader_GetNamespaceUri(This: *mut IXmlReader, namespaceUri: *mut LPCWSTR, nnamespaceUri_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetNamespaceUri.unwrap_unchecked())(This, namespaceUri, nnamespaceUri_length) } // widl C wrapper
#[inline] // gen:88d9be795fcb
pub unsafe fn IXmlReader_GetNodeType(This: *mut IXmlReader, node_type: *mut XmlNodeType) -> HRESULT { ((*(*This).lpVtbl).GetNodeType.unwrap_unchecked())(This, node_type) } // widl C wrapper
#[inline] // gen:b1c758acbe34
pub unsafe fn IXmlReader_GetPrefix(This: *mut IXmlReader, prefix: *mut LPCWSTR, prefix_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetPrefix.unwrap_unchecked())(This, prefix, prefix_length) } // widl C wrapper
#[inline] // gen:9c33d724b9dd
pub unsafe fn IXmlReader_GetValue(This: *mut IXmlReader, value: *mut LPCWSTR, value_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, value, value_length) } // widl C wrapper
#[inline] // gen:bd7abaa31f6c
pub unsafe fn IXmlReader_IsDefault(This: *mut IXmlReader) -> BOOL { ((*(*This).lpVtbl).IsDefault.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8552fdbad34f
pub unsafe fn IXmlReader_IsEmptyElement(This: *mut IXmlReader) -> BOOL { ((*(*This).lpVtbl).IsEmptyElement.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ef8452e50651
pub unsafe fn IXmlReader_MoveToElement(This: *mut IXmlReader) -> HRESULT { ((*(*This).lpVtbl).MoveToElement.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8fc77f6eee0c
pub unsafe fn IXmlReader_MoveToFirstAttribute(This: *mut IXmlReader) -> HRESULT { ((*(*This).lpVtbl).MoveToFirstAttribute.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e92d6f8e6132
pub unsafe fn IXmlReader_MoveToNextAttribute(This: *mut IXmlReader) -> HRESULT { ((*(*This).lpVtbl).MoveToNextAttribute.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a2279917754e
pub unsafe fn IXmlReader_QueryInterface(This: *mut IXmlReader, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:57fc2ef0cf64
pub unsafe fn IXmlReader_Read(This: *mut IXmlReader, node_type: *mut XmlNodeType) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, node_type) } // widl C wrapper
#[inline] // gen:4a28a4e433b3
pub unsafe fn IXmlReader_Release(This: *mut IXmlReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8104d1201c20
pub unsafe fn IXmlResolver_AddRef(This: *mut IXmlResolver) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f7c01ca390bb
pub unsafe fn IXmlResolver_Release(This: *mut IXmlResolver) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:71356faab13a
pub unsafe fn IXmlWriter_AddRef(This: *mut IXmlWriter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:050c0f2e0fd5
pub unsafe fn IXmlWriter_QueryInterface(This: *mut IXmlWriter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:97a75cd8d819
pub unsafe fn IXmlWriter_Release(This: *mut IXmlWriter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:18ef6da41340
pub unsafe fn IXmlWriter_WriteAttributeString(This: *mut IXmlWriter, pwszPrefix: LPCWSTR, pwszLocalName: LPCWSTR, pwszNamespaceUri: LPCWSTR, pwszValue: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteAttributeString.unwrap_unchecked())(This, pwszPrefix, pwszLocalName, pwszNamespaceUri, pwszValue) } // widl C wrapper
#[inline] // gen:4732b379d20c
pub unsafe fn IXmlWriter_WriteAttributes(This: *mut IXmlWriter, pReader: *mut IXmlReader, fWriteDefaultAttributes: BOOL) -> HRESULT { ((*(*This).lpVtbl).WriteAttributes.unwrap_unchecked())(This, pReader, fWriteDefaultAttributes) } // widl C wrapper
#[inline] // gen:0fa4ebed3071
pub unsafe fn IXmlWriter_WriteCData(This: *mut IXmlWriter, pwszText: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteCData.unwrap_unchecked())(This, pwszText) } // widl C wrapper
#[inline] // gen:6ec844d35de2
pub unsafe fn IXmlWriter_WriteComment(This: *mut IXmlWriter, pwszComment: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteComment.unwrap_unchecked())(This, pwszComment) } // widl C wrapper
#[inline] // gen:8745182eaf95
pub unsafe fn IXmlWriter_WriteEndElement(This: *mut IXmlWriter) -> HRESULT { ((*(*This).lpVtbl).WriteEndElement.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8eb0a7fbccef
pub unsafe fn IXmlWriter_WriteFullEndElement(This: *mut IXmlWriter) -> HRESULT { ((*(*This).lpVtbl).WriteFullEndElement.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9429eab4d727
pub unsafe fn IXmlWriter_WriteProcessingInstruction(This: *mut IXmlWriter, pwszName: LPCWSTR, pwszText: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteProcessingInstruction.unwrap_unchecked())(This, pwszName, pwszText) } // widl C wrapper
#[inline] // gen:c9294bfdb14a
pub unsafe fn IXmlWriter_WriteRaw(This: *mut IXmlWriter, pwszData: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteRaw.unwrap_unchecked())(This, pwszData) } // widl C wrapper
#[inline] // gen:9192110ca591
pub unsafe fn IXmlWriter_WriteStartDocument(This: *mut IXmlWriter, standalone: XmlStandalone) -> HRESULT { ((*(*This).lpVtbl).WriteStartDocument.unwrap_unchecked())(This, standalone) } // widl C wrapper
#[inline] // gen:4ad5fcf74b3b
pub unsafe fn IXmlWriter_WriteStartElement(This: *mut IXmlWriter, pwszPrefix: LPCWSTR, pwszLocalName: LPCWSTR, pwszNamespaceUri: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteStartElement.unwrap_unchecked())(This, pwszPrefix, pwszLocalName, pwszNamespaceUri) } // widl C wrapper
#[inline] // gen:d9488349b147
pub unsafe fn IXmlWriter_WriteWhitespace(This: *mut IXmlWriter, pwszWhitespace: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).WriteWhitespace.unwrap_unchecked())(This, pwszWhitespace) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IS_HIGH_SURROGATE, IS_LOW_SURROGATE, IS_SURROGATE_PAIR, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/xmllite/xmllite_private.h:67: header-inline `is_char` // gen:93a9fe0020e4
#[allow(dead_code)]
#[inline]
pub unsafe fn is_char(ch: WCHAR) -> BOOL {
    ((ch == 0x09) || (ch == 0x0d) || (ch == 0x0a) ||
     (ch >= 0x20 && ch <= 0xd7ff) ||
     (ch >= 0xd800 && ch <= 0xdbff) ||
     (ch >= 0xdc00 && ch <= 0xdfff) ||
     (ch >= 0xe000 && ch <= 0xfffd)) as BOOL
}
// dll/win32/xmllite/xmllite_private.h:77: header-inline `is_wchar_space` // gen:5fc3204ec4f1
#[allow(dead_code)]
#[inline]
pub unsafe fn is_wchar_space(ch: WCHAR) -> BOOL {
    (ch == 0x20 || ch == 0x09 || ch == 0x0d || ch == 0x0a) as BOOL
}
// The three allocators below are HAND-PORTED (were generated; gen tags dropped so a later
// `port macros` keeps them): IMalloc_* are COBJMACROS vtable calls, and the CRT fallbacks
// are msvcrt's, which the cell already imports.
extern "C" {
    fn malloc(size: size_t) -> *mut core::ffi::c_void;
    fn realloc(mem: *mut core::ffi::c_void, size: size_t) -> *mut core::ffi::c_void;
    fn free(mem: *mut core::ffi::c_void);
}
// The IMalloc_* macros call through the vtable slot as C does: a COM vtable has no empty
// slots, so `unwrap_unchecked` (the tree's form for vtable calls), never a panic.
// dll/win32/xmllite/xmllite_private.h:24: header-inline `m_alloc`
#[allow(dead_code)]
#[inline]
pub unsafe fn m_alloc(imalloc: *mut IMalloc, len: size_t) -> *mut core::ffi::c_void {
    if !imalloc.is_null() {
        ((*(*imalloc).lpVtbl).Alloc.unwrap_unchecked())(imalloc, len as _)
    } else {
        malloc(len)
    }
}
// dll/win32/xmllite/xmllite_private.h:40: header-inline `m_free`
#[allow(dead_code)]
#[inline]
pub unsafe fn m_free(imalloc: *mut IMalloc, mem: *mut core::ffi::c_void) {
    if !imalloc.is_null() {
        ((*(*imalloc).lpVtbl).Free.unwrap_unchecked())(imalloc, mem);
    } else {
        free(mem);
    }
}
// dll/win32/xmllite/xmllite_private.h:32: header-inline `m_realloc`
#[allow(dead_code)]
#[inline]
pub unsafe fn m_realloc(
    imalloc: *mut IMalloc,
    mem: *mut core::ffi::c_void,
    len: size_t,
) -> *mut core::ffi::c_void {
    if !imalloc.is_null() {
        ((*(*imalloc).lpVtbl).Realloc.unwrap_unchecked())(imalloc, mem, len as _)
    } else {
        realloc(mem, len)
    }
}
// ==== end port macros ====
