//! mshtml-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { ($($arg:tt)*) => {{}}; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { ($($arg:tt)*) => {{}}; }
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, assert, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const CONNECT_E_CANNOTCONNECT: i32 = 0x80040202_u32 as i32; // clang, conpoint.c
pub const CONNECT_E_NOCONNECTION: i32 = 0x80040200_u32 as i32; // clang, conpoint.c
pub const DISPID_EVMETH_ONABORT: i32 = 0x3E8; // clang, htmlevent.c
pub const DISPID_EVMETH_ONBEFOREUNLOAD: i32 = 0x3F9; // clang, htmlevent.c
pub const DISPID_EVMETH_ONCHANGE: i32 = 0x3E9; // clang, htmlevent.c
pub const DISPID_EVMETH_ONCONTEXTMENU: i32 = 0x3FF; // clang, htmlevent.c
pub const DISPID_EVMETH_ONERROR: i32 = 0x3EA; // clang, htmlevent.c
pub const DISPID_EVMETH_ONFOCUSIN: i32 = 0x418; // clang, htmlevent.c
pub const DISPID_EVMETH_ONLOAD: i32 = 0x3EB; // clang, htmlevent.c
pub const DISPID_EVMETH_ONMOUSEWHEEL: i32 = 0x409; // clang, htmlevent.c
pub const DISPID_EVMETH_ONRESIZE: i32 = 0x3F8; // clang, htmlevent.c
pub const DISPID_EVMETH_ONSCROLL: i32 = 0x3F6; // clang, htmlevent.c
pub const DISPID_EVMETH_ONSUBMIT: i32 = 0x3EF; // clang, htmlevent.c
pub const E_ABORT: HRESULT = 0x80004004_u32 as HRESULT; // clang, navigate.c
pub const NS_BINDING_ABORTED: nsresult = -2142568446; // clang, navigate.c
pub const NS_ERROR_FAILURE: nsresult = -2147467259; // clang, mutation.c
pub const NS_ERROR_INVALID_ARG: nsresult = -2147024809; // clang, nsembed.c
pub const NS_ERROR_INVALID_POINTER: nsresult = -2147467261; // clang, nsembed.c
pub const NS_ERROR_NOT_AVAILABLE: nsresult = -2147221231; // clang, nsio.c
pub const NS_ERROR_NOT_IMPLEMENTED: nsresult = -2147467263; // clang, navigate.c
pub const NS_ERROR_NULL_POINTER: nsresult = -2147467261; // clang, nsembed.c
pub const NS_ERROR_OUT_OF_MEMORY: nsresult = -2147024882; // clang, nsembed.c
pub const NS_ERROR_UNEXPECTED: nsresult = -2147418113; // clang, nsembed.c
pub const NS_NOINTERFACE: nsresult = -2147467262; // clang, mutation.c
pub const NS_OK: nsresult = 0; // clang, htmlanchor.c
pub const OLECMDERR_E_CANCELED: i32 = 0x80040103_u32 as i32; // clang, editor.c
pub const OLECMDERR_E_NOTSUPPORTED: i32 = 0x80040100_u32 as i32; // clang, htmldoc.c
pub const OLECMDERR_E_UNKNOWNGROUP: i32 = 0x80040104_u32 as i32; // clang, olecmd.c
pub const S_OK: HRESULT = 0; // clang, conpoint.c
pub const VT_ARRAY: i32 = 0x2000; // clang, htmlwindow.c
pub const VT_BOOL: i32 = 0xB; // clang, dispex.c
pub const VT_BSTR: i32 = 8; // clang, dispex.c
pub const VT_BYREF: i32 = 0x4000; // clang, dispex.c
pub const VT_DISPATCH: i32 = 9; // clang, dispex.c
pub const VT_EMPTY: i32 = 0; // clang, dispex.c
pub const VT_ERROR: i32 = 0xA; // clang, dispex.c
pub const VT_I2: i32 = 2; // clang, dispex.c
pub const VT_I4: i32 = 3; // clang, dispex.c
pub const VT_INT: i32 = 0x16; // clang, htmlelemcol.c
pub const VT_NULL: i32 = 1; // clang, htmlelem.c
pub const VT_R4: i32 = 4; // clang, dispex.c
pub const VT_R8: i32 = 5; // clang, htmltable.c
pub const VT_UI4: i32 = 0x13; // clang, htmlelemcol.c
pub const VT_UINT: i32 = 0x17; // clang, htmlelemcol.c
// ==== end port facts ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub use crate::{V_BSTR, V_VT};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/mshtml/mshtml_private.h:83: #define NS_FAILED(res) ((res) & 0x80000000) // gen:64d5b533681f
#[allow(unused_macros)]
macro_rules! NS_FAILED {
    ($res:expr $(,)?) => {
        (($res) & 0x80000000)
    };
}
#[allow(unused_imports)]
pub(crate) use NS_FAILED;
// dll/win32/mshtml/mshtml_private.h:84: #define NS_SUCCEEDED(res) (!NS_FAILED(res)) // gen:7809c51b6e04
#[allow(unused_macros)]
macro_rules! NS_SUCCEEDED {
    ($res:expr $(,)?) => {
        (NS_FAILED!($res) == 0)
    };
}
#[allow(unused_imports)]
pub(crate) use NS_SUCCEEDED;
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ADVF_PRIMEFIRST: tagADVF = tagADVF_ADVF_PRIMEFIRST; // island enum // gen:4db239551a17
pub const ATTRIBUTE_NODE: NSNODETYPE = NSNODETYPE_ATTRIBUTE_NODE; // island enum // gen:0e975a112611
pub const BINDF_ASYNCHRONOUS: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ASYNCHRONOUS; // island enum // gen:c9173e59ac65
pub const BINDF_ASYNCSTORAGE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_ASYNCSTORAGE; // island enum // gen:5873db9b69c7
pub const BINDF_FORMS_SUBMIT: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_FORMS_SUBMIT; // island enum // gen:b1a3141bf0f1
pub const BINDF_GETNEWESTVERSION: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_GETNEWESTVERSION; // island enum // gen:11b4ee8de27f
pub const BINDF_HYPERLINK: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_HYPERLINK; // island enum // gen:85d3c684934b
pub const BINDF_PRAGMA_NO_CACHE: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_PRAGMA_NO_CACHE; // island enum // gen:6d34aefb66cf
pub const BINDF_PULLDATA: __WIDL_urlmon_generated_name_0000000F = __WIDL_urlmon_generated_name_0000000F_BINDF_PULLDATA; // island enum // gen:307f468057a5
pub const BINDSTATUS_BEGINDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA; // island enum // gen:95158e908733
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const BINDSTATUS_REDIRECTING: BINDSTATUS = BINDSTATUS_BINDSTATUS_REDIRECTING; // island enum // gen:81a71ccccfbf
pub const BINDVERB_POST: __WIDL_urlmon_generated_name_0000000D = __WIDL_urlmon_generated_name_0000000D_BINDVERB_POST; // island enum // gen:7ee9cf4baf3b
pub const BOM_NONE: binding_bom_t = binding_bom_t_BOM_NONE; // island enum // gen:b5c374ac6f11
pub const BOM_UTF16: binding_bom_t = binding_bom_t_BOM_UTF16; // island enum // gen:11bfafa32bb6
pub const BOM_UTF8: binding_bom_t = binding_bom_t_BOM_UTF8; // island enum // gen:04396d093e78
pub const BROWSEMODE: USERMODE = USERMODE_BROWSEMODE; // island enum // gen:bdacbe692b43
pub const BSCF_DATAFULLYAVAILABLE: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_DATAFULLYAVAILABLE; // island enum // gen:f71ef5cc8891
pub const BSCF_FIRSTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_FIRSTDATANOTIFICATION; // island enum // gen:b093660276ea
pub const BSCF_LASTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_LASTDATANOTIFICATION; // island enum // gen:f990d07af297
pub const CC_STDCALL: tagCALLCONV = tagCALLCONV_CC_STDCALL; // island enum // gen:f1d14783859d
pub const CLASSIDPROP: __WIDL_urlmon_generated_name_00000016 = __WIDL_urlmon_generated_name_00000016_CLASSIDPROP; // island enum // gen:ade5b4404af8
pub const CLSCTX_INPROC_HANDLER: DWORD = 0x2; // jsproxy-rust/src/prelude.rs // gen:67ed6a384669
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CLSCTX_LOCAL_SERVER: DWORD = 0x4; // jscript-rust/src/prelude.rs // gen:2046e55f353f
pub const COMMENT_NODE: NSNODETYPE = NSNODETYPE_COMMENT_NODE; // island enum // gen:52f242078d80
pub const DISPEXPROP_BUILTIN: dispex_prop_type_t = dispex_prop_type_t_DISPEXPROP_BUILTIN; // island enum // gen:373d49150da7
pub const DISPEXPROP_CUSTOM: dispex_prop_type_t = dispex_prop_type_t_DISPEXPROP_CUSTOM; // island enum // gen:bcc1dfe81117
pub const DISPEXPROP_DYNAMIC: dispex_prop_type_t = dispex_prop_type_t_DISPEXPROP_DYNAMIC; // island enum // gen:f55c4783678b
pub const DOCHOSTUIFLAG_NO3DBORDER: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_NO3DBORDER; // island enum // gen:47b9516d10bb
pub const DOCHOSTUIFLAG_NO3DOUTERBORDER: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_NO3DOUTERBORDER; // island enum // gen:42594085b1d1
pub const DOCHOSTUIFLAG_SCROLL_NO: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_SCROLL_NO; // island enum // gen:a26f9f43c473
pub const DOCHOSTUITYPE_AUTHOR: tagDOCHOSTUITYPE = tagDOCHOSTUITYPE_DOCHOSTUITYPE_AUTHOR; // island enum // gen:12f5400c89eb
pub const DOCHOSTUITYPE_BROWSE: tagDOCHOSTUITYPE = tagDOCHOSTUITYPE_DOCHOSTUITYPE_BROWSE; // island enum // gen:29cfddb045af
pub const DOCUMENT_FRAGMENT_NODE: NSNODETYPE = NSNODETYPE_DOCUMENT_FRAGMENT_NODE; // island enum // gen:202bcf175411
pub const DOCUMENT_NODE: NSNODETYPE = NSNODETYPE_DOCUMENT_NODE; // island enum // gen:35c4acc17594
pub const DOCUMENT_TYPE_NODE: NSNODETYPE = NSNODETYPE_DOCUMENT_TYPE_NODE; // island enum // gen:fddc21508844
pub const DVASPECT_CONTENT: DWORD = 1; // acppage-rust/src/prelude.rs // gen:1b9ff62c6837
pub const DispCEventObj_tid: tid_t = tid_t_DispCEventObj_tid; // island enum // gen:9c98ca9ab486
pub const DispCPlugins_tid: tid_t = tid_t_DispCPlugins_tid; // island enum // gen:72999b52fed2
pub const DispDOMChildrenCollection_tid: tid_t = tid_t_DispDOMChildrenCollection_tid; // island enum // gen:89fc57f75686
pub const DispHTMLAnchorElement_tid: tid_t = tid_t_DispHTMLAnchorElement_tid; // island enum // gen:3f7204746eff
pub const DispHTMLAreaElement_tid: tid_t = tid_t_DispHTMLAreaElement_tid; // island enum // gen:807861644ed9
pub const DispHTMLAttributeCollection_tid: tid_t = tid_t_DispHTMLAttributeCollection_tid; // island enum // gen:1db6f7be95ae
pub const DispHTMLBody_tid: tid_t = tid_t_DispHTMLBody_tid; // island enum // gen:ce00d3db4c78
pub const DispHTMLButtonElement_tid: tid_t = tid_t_DispHTMLButtonElement_tid; // island enum // gen:e8437a4339d2
pub const DispHTMLCommentElement_tid: tid_t = tid_t_DispHTMLCommentElement_tid; // island enum // gen:a8f66aa1a1e3
pub const DispHTMLCurrentStyle_tid: tid_t = tid_t_DispHTMLCurrentStyle_tid; // island enum // gen:8abb2e9e067b
pub const DispHTMLDOMAttribute_tid: tid_t = tid_t_DispHTMLDOMAttribute_tid; // island enum // gen:e69724887b0d
pub const DispHTMLDOMTextNode_tid: tid_t = tid_t_DispHTMLDOMTextNode_tid; // island enum // gen:ae69579d25b3
pub const DispHTMLDocument_tid: tid_t = tid_t_DispHTMLDocument_tid; // island enum // gen:724a41b490e9
pub const DispHTMLElementCollection_tid: tid_t = tid_t_DispHTMLElementCollection_tid; // island enum // gen:0ce5a284c3ff
pub const DispHTMLEmbed_tid: tid_t = tid_t_DispHTMLEmbed_tid; // island enum // gen:91d0520d9da5
pub const DispHTMLFormElement_tid: tid_t = tid_t_DispHTMLFormElement_tid; // island enum // gen:a7fbf844acec
pub const DispHTMLFrameElement_tid: tid_t = tid_t_DispHTMLFrameElement_tid; // island enum // gen:0efef4bdcaca
pub const DispHTMLGenericElement_tid: tid_t = tid_t_DispHTMLGenericElement_tid; // island enum // gen:2aa350138128
pub const DispHTMLHeadElement_tid: tid_t = tid_t_DispHTMLHeadElement_tid; // island enum // gen:aff318034ecf
pub const DispHTMLHistory_tid: tid_t = tid_t_DispHTMLHistory_tid; // island enum // gen:0ed8ecedd5bc
pub const DispHTMLIFrame_tid: tid_t = tid_t_DispHTMLIFrame_tid; // island enum // gen:1850577e3155
pub const DispHTMLImg_tid: tid_t = tid_t_DispHTMLImg_tid; // island enum // gen:c6f6a1402596
pub const DispHTMLInputElement_tid: tid_t = tid_t_DispHTMLInputElement_tid; // island enum // gen:829a27495f0c
pub const DispHTMLLabelElement_tid: tid_t = tid_t_DispHTMLLabelElement_tid; // island enum // gen:5def3baa1fd7
pub const DispHTMLLinkElement_tid: tid_t = tid_t_DispHTMLLinkElement_tid; // island enum // gen:968db77968b8
pub const DispHTMLLocation_tid: tid_t = tid_t_DispHTMLLocation_tid; // island enum // gen:4604e1e5b636
pub const DispHTMLMetaElement_tid: tid_t = tid_t_DispHTMLMetaElement_tid; // island enum // gen:5ac9c18c566d
pub const DispHTMLNavigator_tid: tid_t = tid_t_DispHTMLNavigator_tid; // island enum // gen:12eaa05b8ddc
pub const DispHTMLObjectElement_tid: tid_t = tid_t_DispHTMLObjectElement_tid; // island enum // gen:501b93f50bb6
pub const DispHTMLOptionElement_tid: tid_t = tid_t_DispHTMLOptionElement_tid; // island enum // gen:5a4e60a6f893
pub const DispHTMLScreen_tid: tid_t = tid_t_DispHTMLScreen_tid; // island enum // gen:62d8dfdb17d0
pub const DispHTMLScriptElement_tid: tid_t = tid_t_DispHTMLScriptElement_tid; // island enum // gen:8d29ac995225
pub const DispHTMLSelectElement_tid: tid_t = tid_t_DispHTMLSelectElement_tid; // island enum // gen:929a0d0a4f62
pub const DispHTMLStyleElement_tid: tid_t = tid_t_DispHTMLStyleElement_tid; // island enum // gen:6d05a4b62ac8
pub const DispHTMLStyleSheetRulesCollection_tid: tid_t = tid_t_DispHTMLStyleSheetRulesCollection_tid; // island enum // gen:30c7a1b1fd17
pub const DispHTMLStyleSheet_tid: tid_t = tid_t_DispHTMLStyleSheet_tid; // island enum // gen:37a8046267ec
pub const DispHTMLStyleSheetsCollection_tid: tid_t = tid_t_DispHTMLStyleSheetsCollection_tid; // island enum // gen:b7d1c2438134
pub const DispHTMLStyle_tid: tid_t = tid_t_DispHTMLStyle_tid; // island enum // gen:38384f15d3aa
pub const DispHTMLTableCell_tid: tid_t = tid_t_DispHTMLTableCell_tid; // island enum // gen:ea973684039d
pub const DispHTMLTableRow_tid: tid_t = tid_t_DispHTMLTableRow_tid; // island enum // gen:f72e8b987d6c
pub const DispHTMLTable_tid: tid_t = tid_t_DispHTMLTable_tid; // island enum // gen:d0b63b861ec9
pub const DispHTMLTextAreaElement_tid: tid_t = tid_t_DispHTMLTextAreaElement_tid; // island enum // gen:9062c36c6418
pub const DispHTMLTitleElement_tid: tid_t = tid_t_DispHTMLTitleElement_tid; // island enum // gen:2a6e008f8c86
pub const DispHTMLUnknownElement_tid: tid_t = tid_t_DispHTMLUnknownElement_tid; // island enum // gen:95e9042921ac
pub const DispHTMLWindow2_tid: tid_t = tid_t_DispHTMLWindow2_tid; // island enum // gen:bf4e408a4b57
pub const DispHTMLXMLHttpRequest_tid: tid_t = tid_t_DispHTMLXMLHttpRequest_tid; // island enum // gen:5a4e62a9625f
pub const EDITMODE: USERMODE = USERMODE_EDITMODE; // island enum // gen:da86c603743f
pub const ELEMENT_NODE: NSNODETYPE = NSNODETYPE_ELEMENT_NODE; // island enum // gen:068a8a0e036c
pub const EVENTID_ABORT: eventid_t = eventid_t_EVENTID_ABORT; // island enum // gen:d3c30b235015
pub const EVENTID_BEFOREUNLOAD: eventid_t = eventid_t_EVENTID_BEFOREUNLOAD; // island enum // gen:da54c350ed3d
pub const EVENTID_BLUR: eventid_t = eventid_t_EVENTID_BLUR; // island enum // gen:b8d1f11b053a
pub const EVENTID_CHANGE: eventid_t = eventid_t_EVENTID_CHANGE; // island enum // gen:6b3eba4d3cb4
pub const EVENTID_CLICK: eventid_t = eventid_t_EVENTID_CLICK; // island enum // gen:47ee1b7a1b84
pub const EVENTID_CONTEXTMENU: eventid_t = eventid_t_EVENTID_CONTEXTMENU; // island enum // gen:a90d2859ea0d
pub const EVENTID_DATAAVAILABLE: eventid_t = eventid_t_EVENTID_DATAAVAILABLE; // island enum // gen:14998ba062c8
pub const EVENTID_DBLCLICK: eventid_t = eventid_t_EVENTID_DBLCLICK; // island enum // gen:fec6e7b57ea9
pub const EVENTID_DRAG: eventid_t = eventid_t_EVENTID_DRAG; // island enum // gen:ee63c42b8aef
pub const EVENTID_DRAGSTART: eventid_t = eventid_t_EVENTID_DRAGSTART; // island enum // gen:6a9dc803e979
pub const EVENTID_ERROR: eventid_t = eventid_t_EVENTID_ERROR; // island enum // gen:8c5fd5e7445f
pub const EVENTID_FOCUS: eventid_t = eventid_t_EVENTID_FOCUS; // island enum // gen:33c37316813a
pub const EVENTID_FOCUSIN: eventid_t = eventid_t_EVENTID_FOCUSIN; // island enum // gen:b564795cfba6
pub const EVENTID_HELP: eventid_t = eventid_t_EVENTID_HELP; // island enum // gen:2c0bbb253231
pub const EVENTID_KEYDOWN: eventid_t = eventid_t_EVENTID_KEYDOWN; // island enum // gen:e77ec088835e
pub const EVENTID_KEYPRESS: eventid_t = eventid_t_EVENTID_KEYPRESS; // island enum // gen:32a1bbe78a6a
pub const EVENTID_KEYUP: eventid_t = eventid_t_EVENTID_KEYUP; // island enum // gen:c7df90db6dd8
pub const EVENTID_LAST: eventid_t = eventid_t_EVENTID_LAST; // island enum // gen:91152813ad60
pub const EVENTID_LOAD: eventid_t = eventid_t_EVENTID_LOAD; // island enum // gen:b743a1365ea7
pub const EVENTID_MOUSEDOWN: eventid_t = eventid_t_EVENTID_MOUSEDOWN; // island enum // gen:96e33e472f69
pub const EVENTID_MOUSEMOVE: eventid_t = eventid_t_EVENTID_MOUSEMOVE; // island enum // gen:264abc842386
pub const EVENTID_MOUSEOUT: eventid_t = eventid_t_EVENTID_MOUSEOUT; // island enum // gen:aadd3398fc98
pub const EVENTID_MOUSEOVER: eventid_t = eventid_t_EVENTID_MOUSEOVER; // island enum // gen:f5f70cfa66de
pub const EVENTID_MOUSEUP: eventid_t = eventid_t_EVENTID_MOUSEUP; // island enum // gen:ed40d6af0bf4
pub const EVENTID_MOUSEWHEEL: eventid_t = eventid_t_EVENTID_MOUSEWHEEL; // island enum // gen:1337511e1fcd
pub const EVENTID_PASTE: eventid_t = eventid_t_EVENTID_PASTE; // island enum // gen:200568b8d1e2
pub const EVENTID_READYSTATECHANGE: eventid_t = eventid_t_EVENTID_READYSTATECHANGE; // island enum // gen:270c4c2476c4
pub const EVENTID_RESIZE: eventid_t = eventid_t_EVENTID_RESIZE; // island enum // gen:a890bbb867d3
pub const EVENTID_SCROLL: eventid_t = eventid_t_EVENTID_SCROLL; // island enum // gen:9a21bfbbb55c
pub const EVENTID_SELECTSTART: eventid_t = eventid_t_EVENTID_SELECTSTART; // island enum // gen:6aced119d023
pub const EVENTID_SUBMIT: eventid_t = eventid_t_EVENTID_SUBMIT; // island enum // gen:5e61a9923f3a
pub const FUNC_DISPATCH: tagFUNCKIND = tagFUNCKIND_FUNC_DISPATCH; // island enum // gen:16397fbe9ef1
pub const GLOBAL_DISPEXVAR: global_prop_type_t = global_prop_type_t_GLOBAL_DISPEXVAR; // island enum // gen:a6a208a3dfe2
pub const GLOBAL_ELEMENTVAR: global_prop_type_t = global_prop_type_t_GLOBAL_ELEMENTVAR; // island enum // gen:8e69628637ab
pub const GLOBAL_FRAMEVAR: global_prop_type_t = global_prop_type_t_GLOBAL_FRAMEVAR; // island enum // gen:c7281f4cdf70
pub const GLOBAL_SCRIPTVAR: global_prop_type_t = global_prop_type_t_GLOBAL_SCRIPTVAR; // island enum // gen:b45a941bbe64
pub const HLINKSETF_TARGET: __WIDL_hlink_generated_name_00000021 = __WIDL_hlink_generated_name_00000021_HLINKSETF_TARGET; // island enum // gen:7733245f7371
pub const HLNF_OPENINNEWWINDOW: __WIDL_hlink_generated_name_0000001D = __WIDL_hlink_generated_name_0000001D_HLNF_OPENINNEWWINDOW; // island enum // gen:ad8a4383af4c
pub const HTMLDocumentEvents_tid: tid_t = tid_t_HTMLDocumentEvents_tid; // island enum // gen:ecf19993826e
pub const HTMLElementEvents2_tid: tid_t = tid_t_HTMLElementEvents2_tid; // island enum // gen:ac2c74af4b9c
pub const IHTMLAnchorElement_tid: tid_t = tid_t_IHTMLAnchorElement_tid; // island enum // gen:7786890784e0
pub const IHTMLAreaElement_tid: tid_t = tid_t_IHTMLAreaElement_tid; // island enum // gen:045803159f93
pub const IHTMLAttributeCollection2_tid: tid_t = tid_t_IHTMLAttributeCollection2_tid; // island enum // gen:49212df75864
pub const IHTMLAttributeCollection3_tid: tid_t = tid_t_IHTMLAttributeCollection3_tid; // island enum // gen:079a9ea6647f
pub const IHTMLAttributeCollection_tid: tid_t = tid_t_IHTMLAttributeCollection_tid; // island enum // gen:042d48cc7bac
pub const IHTMLBodyElement2_tid: tid_t = tid_t_IHTMLBodyElement2_tid; // island enum // gen:2a53a22ce2b6
pub const IHTMLBodyElement_tid: tid_t = tid_t_IHTMLBodyElement_tid; // island enum // gen:01f1bd0ee33b
pub const IHTMLButtonElement_tid: tid_t = tid_t_IHTMLButtonElement_tid; // island enum // gen:6cd547666b05
pub const IHTMLCommentElement_tid: tid_t = tid_t_IHTMLCommentElement_tid; // island enum // gen:9dbe5be80339
pub const IHTMLCurrentStyle2_tid: tid_t = tid_t_IHTMLCurrentStyle2_tid; // island enum // gen:251aa8a88373
pub const IHTMLCurrentStyle3_tid: tid_t = tid_t_IHTMLCurrentStyle3_tid; // island enum // gen:ed705366f4f9
pub const IHTMLCurrentStyle4_tid: tid_t = tid_t_IHTMLCurrentStyle4_tid; // island enum // gen:28b05d1c0748
pub const IHTMLCurrentStyle_tid: tid_t = tid_t_IHTMLCurrentStyle_tid; // island enum // gen:e2d7e4ade8a7
pub const IHTMLDOMAttribute2_tid: tid_t = tid_t_IHTMLDOMAttribute2_tid; // island enum // gen:4f9c90c23fcf
pub const IHTMLDOMAttribute_tid: tid_t = tid_t_IHTMLDOMAttribute_tid; // island enum // gen:5921930f023d
pub const IHTMLDOMChildrenCollection_tid: tid_t = tid_t_IHTMLDOMChildrenCollection_tid; // island enum // gen:651e5d85f4c0
pub const IHTMLDOMImplementation_tid: tid_t = tid_t_IHTMLDOMImplementation_tid; // island enum // gen:62b6b698ce6e
pub const IHTMLDOMNode2_tid: tid_t = tid_t_IHTMLDOMNode2_tid; // island enum // gen:25a756260041
pub const IHTMLDOMNode_tid: tid_t = tid_t_IHTMLDOMNode_tid; // island enum // gen:8f32f1a4372a
pub const IHTMLDOMTextNode2_tid: tid_t = tid_t_IHTMLDOMTextNode2_tid; // island enum // gen:95b22792e658
pub const IHTMLDOMTextNode_tid: tid_t = tid_t_IHTMLDOMTextNode_tid; // island enum // gen:78a22064f83f
pub const IHTMLDocument2_tid: tid_t = tid_t_IHTMLDocument2_tid; // island enum // gen:3923ae49b9ac
pub const IHTMLDocument3_tid: tid_t = tid_t_IHTMLDocument3_tid; // island enum // gen:686e8e9821a5
pub const IHTMLDocument4_tid: tid_t = tid_t_IHTMLDocument4_tid; // island enum // gen:109bef4190a4
pub const IHTMLDocument5_tid: tid_t = tid_t_IHTMLDocument5_tid; // island enum // gen:825e6ed6f821
pub const IHTMLElement2_tid: tid_t = tid_t_IHTMLElement2_tid; // island enum // gen:b9b90a854a79
pub const IHTMLElement3_tid: tid_t = tid_t_IHTMLElement3_tid; // island enum // gen:ec522749d5cc
pub const IHTMLElement4_tid: tid_t = tid_t_IHTMLElement4_tid; // island enum // gen:b7302a3c266f
pub const IHTMLElementCollection_tid: tid_t = tid_t_IHTMLElementCollection_tid; // island enum // gen:9598d13bd94e
pub const IHTMLElement_tid: tid_t = tid_t_IHTMLElement_tid; // island enum // gen:122274eebc08
pub const IHTMLEmbedElement_tid: tid_t = tid_t_IHTMLEmbedElement_tid; // island enum // gen:01e0bb4d4cf3
pub const IHTMLEventObj_tid: tid_t = tid_t_IHTMLEventObj_tid; // island enum // gen:c0ea69314658
pub const IHTMLFiltersCollection_tid: tid_t = tid_t_IHTMLFiltersCollection_tid; // island enum // gen:6223fedae790
pub const IHTMLFormElement_tid: tid_t = tid_t_IHTMLFormElement_tid; // island enum // gen:b4f12f10b2ab
pub const IHTMLFrameBase2_tid: tid_t = tid_t_IHTMLFrameBase2_tid; // island enum // gen:d9c4953e44bc
pub const IHTMLFrameBase_tid: tid_t = tid_t_IHTMLFrameBase_tid; // island enum // gen:7650660ce79d
pub const IHTMLFrameElement3_tid: tid_t = tid_t_IHTMLFrameElement3_tid; // island enum // gen:beeec6eaad3d
pub const IHTMLGenericElement_tid: tid_t = tid_t_IHTMLGenericElement_tid; // island enum // gen:80af9356a201
pub const IHTMLHeadElement_tid: tid_t = tid_t_IHTMLHeadElement_tid; // island enum // gen:b83702444a41
pub const IHTMLIFrameElement2_tid: tid_t = tid_t_IHTMLIFrameElement2_tid; // island enum // gen:98cb2d95691a
pub const IHTMLIFrameElement3_tid: tid_t = tid_t_IHTMLIFrameElement3_tid; // island enum // gen:1cfb448e1a79
pub const IHTMLIFrameElement_tid: tid_t = tid_t_IHTMLIFrameElement_tid; // island enum // gen:4ac228fa4e50
pub const IHTMLImageElementFactory_tid: tid_t = tid_t_IHTMLImageElementFactory_tid; // island enum // gen:c0fdcc0fb6b2
pub const IHTMLImgElement_tid: tid_t = tid_t_IHTMLImgElement_tid; // island enum // gen:f0da46bc1c5e
pub const IHTMLInputElement_tid: tid_t = tid_t_IHTMLInputElement_tid; // island enum // gen:aab821d53e4a
pub const IHTMLLabelElement_tid: tid_t = tid_t_IHTMLLabelElement_tid; // island enum // gen:3c65dfa5441f
pub const IHTMLLinkElement_tid: tid_t = tid_t_IHTMLLinkElement_tid; // island enum // gen:80f6ff898adc
pub const IHTMLLocation_tid: tid_t = tid_t_IHTMLLocation_tid; // island enum // gen:65bb3a4cb5a0
pub const IHTMLMetaElement_tid: tid_t = tid_t_IHTMLMetaElement_tid; // island enum // gen:2036940f2b35
pub const IHTMLMimeTypesCollection_tid: tid_t = tid_t_IHTMLMimeTypesCollection_tid; // island enum // gen:fcb6337db3d9
pub const IHTMLObjectElement2_tid: tid_t = tid_t_IHTMLObjectElement2_tid; // island enum // gen:00c381a65c2d
pub const IHTMLObjectElement_tid: tid_t = tid_t_IHTMLObjectElement_tid; // island enum // gen:acf5aca71fa7
pub const IHTMLOptionElementFactory_tid: tid_t = tid_t_IHTMLOptionElementFactory_tid; // island enum // gen:60e3ddfec64c
pub const IHTMLOptionElement_tid: tid_t = tid_t_IHTMLOptionElement_tid; // island enum // gen:a2c0dcf88f52
pub const IHTMLPluginsCollection_tid: tid_t = tid_t_IHTMLPluginsCollection_tid; // island enum // gen:a56f719682be
pub const IHTMLRect_tid: tid_t = tid_t_IHTMLRect_tid; // island enum // gen:fea310437e80
pub const IHTMLScreen_tid: tid_t = tid_t_IHTMLScreen_tid; // island enum // gen:0bfca8d71d35
pub const IHTMLScriptElement_tid: tid_t = tid_t_IHTMLScriptElement_tid; // island enum // gen:0a4f62cd9c8c
pub const IHTMLSelectElement_tid: tid_t = tid_t_IHTMLSelectElement_tid; // island enum // gen:2d45612facc8
pub const IHTMLSelectionObject2_tid: tid_t = tid_t_IHTMLSelectionObject2_tid; // island enum // gen:d490ffbe10c4
pub const IHTMLSelectionObject_tid: tid_t = tid_t_IHTMLSelectionObject_tid; // island enum // gen:d3d81ba65c9b
pub const IHTMLStorage_tid: tid_t = tid_t_IHTMLStorage_tid; // island enum // gen:5470f52ee1d7
pub const IHTMLStyle2_tid: tid_t = tid_t_IHTMLStyle2_tid; // island enum // gen:6b228d3a6f69
pub const IHTMLStyle3_tid: tid_t = tid_t_IHTMLStyle3_tid; // island enum // gen:f99ddb46c6c9
pub const IHTMLStyle4_tid: tid_t = tid_t_IHTMLStyle4_tid; // island enum // gen:2e58c16ba8fe
pub const IHTMLStyle5_tid: tid_t = tid_t_IHTMLStyle5_tid; // island enum // gen:8f717b6ea2c5
pub const IHTMLStyle6_tid: tid_t = tid_t_IHTMLStyle6_tid; // island enum // gen:0fd462c7274f
pub const IHTMLStyleElement_tid: tid_t = tid_t_IHTMLStyleElement_tid; // island enum // gen:43c5e83c2ccf
pub const IHTMLStyleSheetRulesCollection_tid: tid_t = tid_t_IHTMLStyleSheetRulesCollection_tid; // island enum // gen:60bfd4ecaf32
pub const IHTMLStyleSheet_tid: tid_t = tid_t_IHTMLStyleSheet_tid; // island enum // gen:cf6b1ee8bd9d
pub const IHTMLStyleSheetsCollection_tid: tid_t = tid_t_IHTMLStyleSheetsCollection_tid; // island enum // gen:21f64214a2f7
pub const IHTMLStyle_tid: tid_t = tid_t_IHTMLStyle_tid; // island enum // gen:cd5e55e7db61
pub const IHTMLTable2_tid: tid_t = tid_t_IHTMLTable2_tid; // island enum // gen:7ac8b36ee547
pub const IHTMLTable3_tid: tid_t = tid_t_IHTMLTable3_tid; // island enum // gen:2c04d2afab5d
pub const IHTMLTableCell_tid: tid_t = tid_t_IHTMLTableCell_tid; // island enum // gen:f0f105bf3825
pub const IHTMLTableRow_tid: tid_t = tid_t_IHTMLTableRow_tid; // island enum // gen:63879c1d0e29
pub const IHTMLTable_tid: tid_t = tid_t_IHTMLTable_tid; // island enum // gen:48e8c1e94cc5
pub const IHTMLTextAreaElement_tid: tid_t = tid_t_IHTMLTextAreaElement_tid; // island enum // gen:6935bf54ac16
pub const IHTMLTextContainer_tid: tid_t = tid_t_IHTMLTextContainer_tid; // island enum // gen:e2931861dd48
pub const IHTMLTitleElement_tid: tid_t = tid_t_IHTMLTitleElement_tid; // island enum // gen:7a835854bc9e
pub const IHTMLTxtRange_tid: tid_t = tid_t_IHTMLTxtRange_tid; // island enum // gen:8c0c2f79142b
pub const IHTMLUniqueName_tid: tid_t = tid_t_IHTMLUniqueName_tid; // island enum // gen:d71280881639
pub const IHTMLWindow2_tid: tid_t = tid_t_IHTMLWindow2_tid; // island enum // gen:6bbec9995d24
pub const IHTMLWindow3_tid: tid_t = tid_t_IHTMLWindow3_tid; // island enum // gen:803bb6f22397
pub const IHTMLWindow4_tid: tid_t = tid_t_IHTMLWindow4_tid; // island enum // gen:0eb59b468bc2
pub const IHTMLWindow6_tid: tid_t = tid_t_IHTMLWindow6_tid; // island enum // gen:6e4ed2d7aba7
pub const IHTMLXMLHttpRequestFactory_tid: tid_t = tid_t_IHTMLXMLHttpRequestFactory_tid; // island enum // gen:03701465339a
pub const IHTMLXMLHttpRequest_tid: tid_t = tid_t_IHTMLXMLHttpRequest_tid; // island enum // gen:b227e1c56ac6
pub const INTERNET_MAX_URL_LENGTH: u32 = 0x824; // dwnl-rust/src/prelude.rs // gen:ffc595ff5afa
pub const INTERNET_SCHEME_DEFAULT: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_DEFAULT; // island enum // gen:941efc13bbed
pub const INTERNET_SCHEME_FILE: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_FILE; // island enum // gen:4723dce63607
pub const INTERNET_SCHEME_FTP: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_FTP; // island enum // gen:01403a09baf5
pub const INTERNET_SCHEME_HTTP: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_HTTP; // island enum // gen:f5af22e2414b
pub const INTERNET_SCHEME_HTTPS: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_HTTPS; // island enum // gen:bb568959197c
pub const INT_MAX: u32 = 2147483647; // comctl32-rust/src/prelude.rs // gen:e4589e538318
pub const IOmHistory_tid: tid_t = tid_t_IOmHistory_tid; // island enum // gen:fd929467a584
pub const IOmNavigator_tid: tid_t = tid_t_IOmNavigator_tid; // island enum // gen:69e9b2777f8a
pub const METHOD_GET: REQUEST_METHOD = REQUEST_METHOD_METHOD_GET; // island enum // gen:29a3ae0fb860
pub const METHOD_POST: REQUEST_METHOD = REQUEST_METHOD_METHOD_POST; // island enum // gen:2f4be35ba354
pub const MIMETYPEPROP: __WIDL_urlmon_generated_name_00000016 = __WIDL_urlmon_generated_name_00000016_MIMETYPEPROP; // island enum // gen:7cc92458f5da
pub const NULL_tid: tid_t = tid_t_NULL_tid; // island enum // gen:598e1bd808eb
pub const NWMF_FIRST: tagNWMF = tagNWMF_NWMF_FIRST; // island enum // gen:6e39897c2b21
pub const OLECLOSE_NOSAVE: tagOLECLOSE = tagOLECLOSE_OLECLOSE_NOSAVE; // island enum // gen:0992d9d5125c
pub const OLECLOSE_PROMPTSAVE: tagOLECLOSE = tagOLECLOSE_OLECLOSE_PROMPTSAVE; // island enum // gen:0fc9360803b3
pub const OLECMDEXECOPT_DONTPROMPTUSER: OLECMDEXECOPT = OLECMDEXECOPT_OLECMDEXECOPT_DONTPROMPTUSER; // island enum // gen:58e4cf115d24
pub const OLECMDF_ENABLED: OLECMDF = OLECMDF_OLECMDF_ENABLED; // island enum // gen:3142cd443edc
pub const OLECMDF_LATCHED: OLECMDF = OLECMDF_OLECMDF_LATCHED; // island enum // gen:dbdfaf0f81cc
pub const OLECMDF_SUPPORTED: OLECMDF = OLECMDF_OLECMDF_SUPPORTED; // island enum // gen:c87df49d9a4a
pub const OLECMDID_CLEARSELECTION: OLECMDID = OLECMDID_OLECMDID_CLEARSELECTION; // island enum // gen:0d9c1b66c9c5
pub const OLECMDID_HTTPEQUIV_DONE: OLECMDID = OLECMDID_OLECMDID_HTTPEQUIV_DONE; // island enum // gen:52c06831741e
pub const OLECMDID_NEW: OLECMDID = OLECMDID_OLECMDID_NEW; // island enum // gen:2bae37d2ab02
pub const OLECMDID_OPEN: OLECMDID = OLECMDID_OLECMDID_OPEN; // island enum // gen:50c10277aa7e
pub const OLECMDID_REDO: OLECMDID = OLECMDID_OLECMDID_REDO; // island enum // gen:543bae2d3962
pub const OLECMDID_SETDOWNLOADSTATE: OLECMDID = OLECMDID_OLECMDID_SETDOWNLOADSTATE; // island enum // gen:675f9504a321
pub const OLECMDID_SETPROGRESSMAX: OLECMDID = OLECMDID_OLECMDID_SETPROGRESSMAX; // island enum // gen:b13e4adb6d41
pub const OLECMDID_SETPROGRESSPOS: OLECMDID = OLECMDID_OLECMDID_SETPROGRESSPOS; // island enum // gen:01e963771beb
pub const OLECMDID_SETPROGRESSTEXT: OLECMDID = OLECMDID_OLECMDID_SETPROGRESSTEXT; // island enum // gen:ff1f05ae8322
pub const OLECMDID_SETTITLE: OLECMDID = OLECMDID_OLECMDID_SETTITLE; // island enum // gen:9cfc606dbd5a
pub const OLECMDID_UNDO: OLECMDID = OLECMDID_OLECMDID_UNDO; // island enum // gen:75be9ca61e67
pub const OLECMDID_UPDATECOMMANDS: OLECMDID = OLECMDID_OLECMDID_UPDATECOMMANDS; // island enum // gen:f00257c73cc1
pub const OLECMDID_ZOOM: OLECMDID = OLECMDID_OLECMDID_ZOOM; // island enum // gen:b99a27aa065e
pub const OLEWHICHMK_CONTAINER: tagOLEWHICHMK = tagOLEWHICHMK_OLEWHICHMK_CONTAINER; // island enum // gen:e5ef144cf6d8
pub const PARSE_DOMAIN: _tagPARSEACTION = _tagPARSEACTION_PARSE_DOMAIN; // island enum // gen:09f03c3a0c4a
pub const PARSE_ENCODE: _tagPARSEACTION = _tagPARSEACTION_PARSE_ENCODE; // island enum // gen:192ca7ab0860
pub const PARSE_PATH_FROM_URL: _tagPARSEACTION = _tagPARSEACTION_PARSE_PATH_FROM_URL; // island enum // gen:d31c3cbb3b65
pub const PARSE_SECURITY_URL: _tagPARSEACTION = _tagPARSEACTION_PARSE_SECURITY_URL; // island enum // gen:bb5af0ead942
pub const QACONTAINER_MESSAGEREFLECT: tagQACONTAINERFLAGS = tagQACONTAINERFLAGS_QACONTAINER_MESSAGEREFLECT; // island enum // gen:24825174382b
pub const QACONTAINER_SUPPORTSMNEMONICS: tagQACONTAINERFLAGS = tagQACONTAINERFLAGS_QACONTAINER_SUPPORTSMNEMONICS; // island enum // gen:381700be6f91
pub const QACONTAINER_USERMODE: tagQACONTAINERFLAGS = tagQACONTAINERFLAGS_QACONTAINER_USERMODE; // island enum // gen:18dc8054f241
pub const QUERY_CAN_NAVIGATE: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_CAN_NAVIGATE; // island enum // gen:545319bbebe7
pub const QUERY_IS_CACHED: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_IS_CACHED; // island enum // gen:7482c90122a8
pub const QUERY_IS_CACHED_AND_USABLE_OFFLINE: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_IS_CACHED_AND_USABLE_OFFLINE; // island enum // gen:d2f4da611b2c
pub const QUERY_IS_CACHED_OR_MAPPED: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_IS_CACHED_OR_MAPPED; // island enum // gen:3ccb41ecde15
pub const QUERY_IS_INSTALLEDENTRY: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_IS_INSTALLEDENTRY; // island enum // gen:14a670725eb8
pub const QUERY_IS_SAFE: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_IS_SAFE; // island enum // gen:5eb73f906576
pub const QUERY_IS_SECURE: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_IS_SECURE; // island enum // gen:fa2ec669c095
pub const QUERY_USES_HISTORYFOLDER: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_USES_HISTORYFOLDER; // island enum // gen:fb8e069ff325
pub const QUERY_USES_NETWORK: _tagQUERYOPTION = _tagQUERYOPTION_QUERY_USES_NETWORK; // island enum // gen:16ac86d5c0e7
pub const READYSTATE_COMPLETE: tagREADYSTATE = tagREADYSTATE_READYSTATE_COMPLETE; // island enum // gen:75b6700c4f79
pub const READYSTATE_INTERACTIVE: tagREADYSTATE = tagREADYSTATE_READYSTATE_INTERACTIVE; // island enum // gen:f9b0bbf84736
pub const READYSTATE_LOADED: tagREADYSTATE = tagREADYSTATE_READYSTATE_LOADED; // island enum // gen:8b5de4e894a6
pub const READYSTATE_LOADING: tagREADYSTATE = tagREADYSTATE_READYSTATE_LOADING; // island enum // gen:0aed7f2aeb01
pub const READYSTATE_UNINITIALIZED: tagREADYSTATE = tagREADYSTATE_READYSTATE_UNINITIALIZED; // island enum // gen:abd36c83a5b8
pub const REGKIND_REGISTER: tagREGKIND = tagREGKIND_REGKIND_REGISTER; // island enum // gen:321be1f27303
pub const SCRIPTMODE_ACTIVESCRIPT: SCRIPTMODE = SCRIPTMODE_SCRIPTMODE_ACTIVESCRIPT; // island enum // gen:311632e5f015
pub const SCRIPTMODE_GECKO: SCRIPTMODE = SCRIPTMODE_SCRIPTMODE_GECKO; // island enum // gen:023c63e27407
pub const SCRIPTSTATE_CONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CONNECTED; // island enum // gen:1a5641009f74
pub const SCRIPTSTATE_DISCONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_DISCONNECTED; // island enum // gen:c6169c3ccf1e
pub const SCRIPTSTATE_INITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_INITIALIZED; // island enum // gen:350853ea95ad
pub const SCRIPTSTATE_STARTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_STARTED; // island enum // gen:29d0ddcfaa76
pub const SCRIPTSTATE_UNINITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_UNINITIALIZED; // island enum // gen:8f9c5b8c171c
pub const SCRIPTUICHANDLING_ALLOW: tagSCRIPTUICHANDLING = tagSCRIPTUICHANDLING_SCRIPTUICHANDLING_ALLOW; // island enum // gen:c113a0efdc26
pub const SHGFP_TYPE_CURRENT: SHGFP_TYPE = SHGFP_TYPE_SHGFP_TYPE_CURRENT; // island enum // gen:f0670d4b687c
pub const STYLEID_BACKGROUND: styleid_t = styleid_t_STYLEID_BACKGROUND; // island enum // gen:85eeb1343a77
pub const STYLEID_BACKGROUND_ATTACHMENT: styleid_t = styleid_t_STYLEID_BACKGROUND_ATTACHMENT; // island enum // gen:cf1bacc391c2
pub const STYLEID_BACKGROUND_COLOR: styleid_t = styleid_t_STYLEID_BACKGROUND_COLOR; // island enum // gen:9dda7b6b8d97
pub const STYLEID_BACKGROUND_IMAGE: styleid_t = styleid_t_STYLEID_BACKGROUND_IMAGE; // island enum // gen:39bad6729da0
pub const STYLEID_BACKGROUND_POSITION: styleid_t = styleid_t_STYLEID_BACKGROUND_POSITION; // island enum // gen:e106c9b550d6
pub const STYLEID_BACKGROUND_REPEAT: styleid_t = styleid_t_STYLEID_BACKGROUND_REPEAT; // island enum // gen:841a71279b64
pub const STYLEID_BORDER: styleid_t = styleid_t_STYLEID_BORDER; // island enum // gen:f0bf02ded213
pub const STYLEID_BORDER_BOTTOM: styleid_t = styleid_t_STYLEID_BORDER_BOTTOM; // island enum // gen:693f6f0ba04a
pub const STYLEID_BORDER_BOTTOM_COLOR: styleid_t = styleid_t_STYLEID_BORDER_BOTTOM_COLOR; // island enum // gen:4f908e7dddd5
pub const STYLEID_BORDER_BOTTOM_STYLE: styleid_t = styleid_t_STYLEID_BORDER_BOTTOM_STYLE; // island enum // gen:a82e51b86ac7
pub const STYLEID_BORDER_BOTTOM_WIDTH: styleid_t = styleid_t_STYLEID_BORDER_BOTTOM_WIDTH; // island enum // gen:764b80c1bb95
pub const STYLEID_BORDER_COLOR: styleid_t = styleid_t_STYLEID_BORDER_COLOR; // island enum // gen:e172cbb72743
pub const STYLEID_BORDER_LEFT: styleid_t = styleid_t_STYLEID_BORDER_LEFT; // island enum // gen:15431a38cd0e
pub const STYLEID_BORDER_LEFT_COLOR: styleid_t = styleid_t_STYLEID_BORDER_LEFT_COLOR; // island enum // gen:549bae6be52e
pub const STYLEID_BORDER_LEFT_STYLE: styleid_t = styleid_t_STYLEID_BORDER_LEFT_STYLE; // island enum // gen:218b51ff75c3
pub const STYLEID_BORDER_LEFT_WIDTH: styleid_t = styleid_t_STYLEID_BORDER_LEFT_WIDTH; // island enum // gen:6cc8f0aee4d1
pub const STYLEID_BORDER_RIGHT: styleid_t = styleid_t_STYLEID_BORDER_RIGHT; // island enum // gen:dfe44e71a79e
pub const STYLEID_BORDER_RIGHT_COLOR: styleid_t = styleid_t_STYLEID_BORDER_RIGHT_COLOR; // island enum // gen:56e9407c21c7
pub const STYLEID_BORDER_RIGHT_STYLE: styleid_t = styleid_t_STYLEID_BORDER_RIGHT_STYLE; // island enum // gen:0775793d2662
pub const STYLEID_BORDER_RIGHT_WIDTH: styleid_t = styleid_t_STYLEID_BORDER_RIGHT_WIDTH; // island enum // gen:541a12adb790
pub const STYLEID_BORDER_STYLE: styleid_t = styleid_t_STYLEID_BORDER_STYLE; // island enum // gen:8170e0fab820
pub const STYLEID_BORDER_TOP: styleid_t = styleid_t_STYLEID_BORDER_TOP; // island enum // gen:272718d101f1
pub const STYLEID_BORDER_TOP_COLOR: styleid_t = styleid_t_STYLEID_BORDER_TOP_COLOR; // island enum // gen:d558f1408614
pub const STYLEID_BORDER_TOP_STYLE: styleid_t = styleid_t_STYLEID_BORDER_TOP_STYLE; // island enum // gen:457555fd57ce
pub const STYLEID_BORDER_TOP_WIDTH: styleid_t = styleid_t_STYLEID_BORDER_TOP_WIDTH; // island enum // gen:1a99c9509c65
pub const STYLEID_BORDER_WIDTH: styleid_t = styleid_t_STYLEID_BORDER_WIDTH; // island enum // gen:2609c37a3f98
pub const STYLEID_BOTTOM: styleid_t = styleid_t_STYLEID_BOTTOM; // island enum // gen:05b01533f4bf
pub const STYLEID_BOX_SIZING: styleid_t = styleid_t_STYLEID_BOX_SIZING; // island enum // gen:a1ae932327ae
pub const STYLEID_CLEAR: styleid_t = styleid_t_STYLEID_CLEAR; // island enum // gen:db4d2307316d
pub const STYLEID_CLIP: styleid_t = styleid_t_STYLEID_CLIP; // island enum // gen:56ec0049a468
pub const STYLEID_COLOR: styleid_t = styleid_t_STYLEID_COLOR; // island enum // gen:1058bed214a0
pub const STYLEID_CURSOR: styleid_t = styleid_t_STYLEID_CURSOR; // island enum // gen:7a430cf5130c
pub const STYLEID_DIRECTION: styleid_t = styleid_t_STYLEID_DIRECTION; // island enum // gen:e0522dbbfda8
pub const STYLEID_DISPLAY: styleid_t = styleid_t_STYLEID_DISPLAY; // island enum // gen:1e4269d27e46
pub const STYLEID_FLOAT: styleid_t = styleid_t_STYLEID_FLOAT; // island enum // gen:d3e07ed7e436
pub const STYLEID_FONT_FAMILY: styleid_t = styleid_t_STYLEID_FONT_FAMILY; // island enum // gen:6333c1432e0d
pub const STYLEID_FONT_SIZE: styleid_t = styleid_t_STYLEID_FONT_SIZE; // island enum // gen:c866bcbb7653
pub const STYLEID_FONT_STYLE: styleid_t = styleid_t_STYLEID_FONT_STYLE; // island enum // gen:6b262c30a720
pub const STYLEID_FONT_VARIANT: styleid_t = styleid_t_STYLEID_FONT_VARIANT; // island enum // gen:c54255cad494
pub const STYLEID_FONT_WEIGHT: styleid_t = styleid_t_STYLEID_FONT_WEIGHT; // island enum // gen:1b8d4edf0652
pub const STYLEID_HEIGHT: styleid_t = styleid_t_STYLEID_HEIGHT; // island enum // gen:5ba492ce82ec
pub const STYLEID_LEFT: styleid_t = styleid_t_STYLEID_LEFT; // island enum // gen:dcaba7fe7c09
pub const STYLEID_LETTER_SPACING: styleid_t = styleid_t_STYLEID_LETTER_SPACING; // island enum // gen:7b079ee03b9d
pub const STYLEID_LINE_HEIGHT: styleid_t = styleid_t_STYLEID_LINE_HEIGHT; // island enum // gen:b5b89303cdbc
pub const STYLEID_LISTSTYLEPOSITION: styleid_t = styleid_t_STYLEID_LISTSTYLEPOSITION; // island enum // gen:8f9ff6fd84b7
pub const STYLEID_LISTSTYLETYPE: styleid_t = styleid_t_STYLEID_LISTSTYLETYPE; // island enum // gen:403a4ed5067e
pub const STYLEID_LIST_STYLE: styleid_t = styleid_t_STYLEID_LIST_STYLE; // island enum // gen:7453ca9fdd58
pub const STYLEID_MARGIN: styleid_t = styleid_t_STYLEID_MARGIN; // island enum // gen:8e38402093cb
pub const STYLEID_MARGIN_BOTTOM: styleid_t = styleid_t_STYLEID_MARGIN_BOTTOM; // island enum // gen:edb6575ae184
pub const STYLEID_MARGIN_LEFT: styleid_t = styleid_t_STYLEID_MARGIN_LEFT; // island enum // gen:4aab5c3402b2
pub const STYLEID_MARGIN_RIGHT: styleid_t = styleid_t_STYLEID_MARGIN_RIGHT; // island enum // gen:cc8a9ce98466
pub const STYLEID_MARGIN_TOP: styleid_t = styleid_t_STYLEID_MARGIN_TOP; // island enum // gen:f9f3efa773fc
pub const STYLEID_MAX_HEIGHT: styleid_t = styleid_t_STYLEID_MAX_HEIGHT; // island enum // gen:f5de2839edfc
pub const STYLEID_MAX_WIDTH: styleid_t = styleid_t_STYLEID_MAX_WIDTH; // island enum // gen:32c24c222f06
pub const STYLEID_MIN_HEIGHT: styleid_t = styleid_t_STYLEID_MIN_HEIGHT; // island enum // gen:025b24b9dd2e
pub const STYLEID_MIN_WIDTH: styleid_t = styleid_t_STYLEID_MIN_WIDTH; // island enum // gen:1c7bffba5c93
pub const STYLEID_OUTLINE: styleid_t = styleid_t_STYLEID_OUTLINE; // island enum // gen:13694b2e2da7
pub const STYLEID_OVERFLOW: styleid_t = styleid_t_STYLEID_OVERFLOW; // island enum // gen:3ea688dffd92
pub const STYLEID_OVERFLOW_X: styleid_t = styleid_t_STYLEID_OVERFLOW_X; // island enum // gen:a3f0345deaf0
pub const STYLEID_OVERFLOW_Y: styleid_t = styleid_t_STYLEID_OVERFLOW_Y; // island enum // gen:e8c25586e5de
pub const STYLEID_PADDING: styleid_t = styleid_t_STYLEID_PADDING; // island enum // gen:c4ae786f499d
pub const STYLEID_PADDING_BOTTOM: styleid_t = styleid_t_STYLEID_PADDING_BOTTOM; // island enum // gen:2c0f1148c536
pub const STYLEID_PADDING_LEFT: styleid_t = styleid_t_STYLEID_PADDING_LEFT; // island enum // gen:90f075da9e84
pub const STYLEID_PADDING_RIGHT: styleid_t = styleid_t_STYLEID_PADDING_RIGHT; // island enum // gen:062b9535a307
pub const STYLEID_PADDING_TOP: styleid_t = styleid_t_STYLEID_PADDING_TOP; // island enum // gen:6919a2d6c1ac
pub const STYLEID_PAGE_BREAK_AFTER: styleid_t = styleid_t_STYLEID_PAGE_BREAK_AFTER; // island enum // gen:8c55c57b25ed
pub const STYLEID_PAGE_BREAK_BEFORE: styleid_t = styleid_t_STYLEID_PAGE_BREAK_BEFORE; // island enum // gen:c01569c0c124
pub const STYLEID_POSITION: styleid_t = styleid_t_STYLEID_POSITION; // island enum // gen:a0ac9a6efb03
pub const STYLEID_RIGHT: styleid_t = styleid_t_STYLEID_RIGHT; // island enum // gen:a792a8c6e2c5
pub const STYLEID_TABLE_LAYOUT: styleid_t = styleid_t_STYLEID_TABLE_LAYOUT; // island enum // gen:822e194d7d9d
pub const STYLEID_TEXT_ALIGN: styleid_t = styleid_t_STYLEID_TEXT_ALIGN; // island enum // gen:41ddfbe65732
pub const STYLEID_TEXT_DECORATION: styleid_t = styleid_t_STYLEID_TEXT_DECORATION; // island enum // gen:1e3928f29e60
pub const STYLEID_TEXT_INDENT: styleid_t = styleid_t_STYLEID_TEXT_INDENT; // island enum // gen:98017adb85c2
pub const STYLEID_TEXT_TRANSFORM: styleid_t = styleid_t_STYLEID_TEXT_TRANSFORM; // island enum // gen:80312359f797
pub const STYLEID_TOP: styleid_t = styleid_t_STYLEID_TOP; // island enum // gen:a06b4a824507
pub const STYLEID_VERTICAL_ALIGN: styleid_t = styleid_t_STYLEID_VERTICAL_ALIGN; // island enum // gen:04a3428b2309
pub const STYLEID_VISIBILITY: styleid_t = styleid_t_STYLEID_VISIBILITY; // island enum // gen:668d0ebe080d
pub const STYLEID_WHITE_SPACE: styleid_t = styleid_t_STYLEID_WHITE_SPACE; // island enum // gen:501b56e6d1a0
pub const STYLEID_WIDTH: styleid_t = styleid_t_STYLEID_WIDTH; // island enum // gen:cc81e003e1f2
pub const STYLEID_WORD_SPACING: styleid_t = styleid_t_STYLEID_WORD_SPACING; // island enum // gen:c9f693b6fed2
pub const STYLEID_WORD_WRAP: styleid_t = styleid_t_STYLEID_WORD_WRAP; // island enum // gen:12c6f117794e
pub const STYLEID_Z_INDEX: styleid_t = styleid_t_STYLEID_Z_INDEX; // island enum // gen:0ae7ca73d1b5
pub const SYS_WIN32: tagSYSKIND = tagSYSKIND_SYS_WIN32; // island enum // gen:f354117133bd
pub const TEXT_NODE: NSNODETYPE = NSNODETYPE_TEXT_NODE; // island enum // gen:858b9aab17a4
pub const TKIND_COCLASS: tagTYPEKIND = tagTYPEKIND_TKIND_COCLASS; // island enum // gen:d753ede08cb4
pub const TKIND_DISPATCH: tagTYPEKIND = tagTYPEKIND_TKIND_DISPATCH; // island enum // gen:10d973a9eaa4
pub const TKIND_INTERFACE: tagTYPEKIND = tagTYPEKIND_TKIND_INTERFACE; // island enum // gen:58b5676aa132
pub const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF; // comdlg32-rust/src/prelude.rs // gen:a6cc0b016cdf
pub const TYMED_HGLOBAL: tagTYMED = tagTYMED_TYMED_HGLOBAL; // island enum // gen:5566862d27f7
pub const UNKNOWN_USERMODE: USERMODE = USERMODE_UNKNOWN_USERMODE; // island enum // gen:c75884a5aaf9
pub const URLZONE_UNTRUSTED: tagURLZONE = tagURLZONE_URLZONE_UNTRUSTED; // island enum // gen:3c205b88aa94
pub const URL_SCHEME_ABOUT: URL_SCHEME = URL_SCHEME_URL_SCHEME_ABOUT; // island enum // gen:e99508888a7e
pub const URL_SCHEME_FILE: URL_SCHEME = URL_SCHEME_URL_SCHEME_FILE; // island enum // gen:ba297e24a7dc
pub const URL_SCHEME_HTTP: URL_SCHEME = URL_SCHEME_URL_SCHEME_HTTP; // island enum // gen:e27f8ef8e570
pub const URL_SCHEME_HTTPS: URL_SCHEME = URL_SCHEME_URL_SCHEME_HTTPS; // island enum // gen:4e2f5656f685
pub const URL_SCHEME_JAVASCRIPT: URL_SCHEME = URL_SCHEME_URL_SCHEME_JAVASCRIPT; // island enum // gen:63c76d58b0c1
pub const URL_SCHEME_UNKNOWN: URL_SCHEME = URL_SCHEME_URL_SCHEME_UNKNOWN; // island enum // gen:584e783dd43a
pub const Uri_PROPERTY_DISPLAY_URI: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_DISPLAY_URI; // island enum // gen:288641e8da89
pub const Uri_PROPERTY_EXTENSION: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_EXTENSION; // island enum // gen:ca87f3507a60
pub const Uri_PROPERTY_FRAGMENT: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_FRAGMENT; // island enum // gen:55baaf9bc815
pub const Uri_PROPERTY_HOST: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_HOST; // island enum // gen:50cfc6dd6a1b
pub const Uri_PROPERTY_PASSWORD: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_PASSWORD; // island enum // gen:f5a653edebef
pub const Uri_PROPERTY_PATH: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_PATH; // island enum // gen:017e48ecb0ef
pub const Uri_PROPERTY_QUERY: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_QUERY; // island enum // gen:46948bf9ac48
pub const Uri_PROPERTY_SCHEME_NAME: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_SCHEME_NAME; // island enum // gen:743c03044a3d
pub const Uri_PROPERTY_USER_NAME: __WIDL_urlmon_generated_name_0000001A = __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_USER_NAME; // island enum // gen:b37718253c1c
pub const VT_PTR: i32 = 26; // msvcrt-crt-rust/src/printf.rs // gen:5c44e2c6d5e6
pub const VT_UI1: i32 = 0x11; // jscript-rust/src/prelude.rs // gen:f1e368706e09
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub const VT_VARIANT: u16 = 12; // activeds-rust/src/prelude.rs // gen:3d19dd1e00fe
pub const VT_VOID: u16 = 24; // oleaut32-rust/src/consts.rs // gen:7a6d966bb3ce
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const navHyperlink: BrowserNavConstants = BrowserNavConstants_navHyperlink; // island enum // gen:67d455c51ec8
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn __wine_register_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:dc8ad721bc93
    pub fn __wine_unregister_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:b6b85bb09cf2
    pub fn floor(x: f64) -> f64; // cnt-rust/src/cabi/math.rs // gen:76be2167a6a3
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub fn strncmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, _MaxCount: usize, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a59498802d20
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IClientSecurity: GUID; // aclui-rust/src/types_amd64.rs // gen:cf9efe7e43ee
    pub static IID_IEnumUnknown: GUID; // aclui-rust/src/types_amd64.rs // gen:0b52c2fe2496
    pub static IID_IExternalConnection: GUID; // aclui-rust/src/types_amd64.rs // gen:c7bd43557ccd
    pub static IID_IMarshal: GUID; // aclui-rust/src/types_amd64.rs // gen:0e66a008cc4b
    pub static IID_IStdMarshalInfo: GUID; // aclui-rust/src/types_amd64.rs // gen:c9fe4288f8e7
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn AsyncInstallDistributionUnit(szDistUnit: *const WCHAR, szTYPE: *const WCHAR, szExt: *const WCHAR, dwFileVersionMS: DWORD, dwFileVersionLS: DWORD, szURL: *const WCHAR, pbc: *mut IBindCtx, pvReserved: *mut ::core::ffi::c_void, flags: DWORD,) -> HRESULT; // urlmon-rust/src/urlmon/axinstall.rs // gen:6fd6af2ea0e5
    pub fn BeginPaint(arg1: HWND, arg2: LPPAINTSTRUCT) -> HDC; // aclui-rust/src/types_i386.rs // gen:378b50814f67
    pub fn CLSIDFromProgID(progid: LPCOLESTR, riid: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7325bee7cc77
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CallWindowProcW( arg1: WNDPROC, arg2: HWND, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:e20f8c580dce
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoGetClassObject( rclsid: *const CLSID, dwClsContext: DWORD, pServerInfo: *mut COSERVERINFO, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5b93887992d0
    pub fn CoInternetCombineUrlEx( _: *mut IUri, _: LPCWSTR, _: DWORD, _: *mut *mut IUri, _: DWORD_PTR, ) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:f2f5ca72dbe1
    pub fn CoInternetCreateSecurityManager( _: *mut IServiceProvider, _: *mut *mut IInternetSecurityManager, _: DWORD, ) -> HRESULT; // inetcpl-rust/src/prelude.rs // gen:350f3bb9a02d
    pub fn CoInternetParseIUri(pIUri: *mut IUri, ParseAction: PARSEACTION, dwFlags: DWORD, pwzResult: LPWSTR, cchResult: DWORD, pcchResult: *mut DWORD, dwReserved: DWORD_PTR,) -> HRESULT; // urlmon-rust/src/urlmon/uri.rs // gen:3bcdfd2275f4
    pub fn CoInternetParseUrl( pwzUrl: *const u16, ParseAction: u32, dwFlags: u32, pszResult: *mut u16, cchResult: u32, pcchResult: *mut DWORD, dwReserved: u32, ) -> HRESULT; // oleaut32-rust/src/olepicture.rs // gen:4b8c980b6f18
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CompareStringW( Locale: LCID, dwCmpFlags: DWORD, lpString1: LPCWSTR, cchCount1: ::core::ffi::c_int, lpString2: LPCWSTR, cchCount2: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:56e947675cd0
    pub fn CreateAsyncBindCtx( _: DWORD, _: *mut IBindStatusCallback, _: *mut IEnumFORMATETC, _: *mut *mut IBindCtx, ) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:15b6739e852e
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateICW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPCWSTR, arg4: *const DEVMODEW) -> HDC; // aclui-rust/src/types_i386.rs // gen:27573eb0a36e
    pub fn CreateIUriBuilder(_: *mut IUri, _: DWORD, _: DWORD_PTR, _: *mut *mut IUriBuilder) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:296e1dc282be
    pub fn CreateOleAdviseHolder(ppOAHolder: *mut LPOLEADVISEHOLDER) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:c853e9f119b1
    pub fn CreateURLMoniker( pMkCtx: *mut IMoniker, szURL: *const u16, ppmk: *mut *mut IMoniker, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:71fbeb681ff6
    pub fn CreateURLMonikerEx2( _: *mut IMoniker, _: *mut IUri, _: *mut *mut IMoniker, _: DWORD, ) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:30a86badaab2
    pub fn CreateUri(_: LPCWSTR, _: DWORD, _: DWORD_PTR, _: *mut *mut IUri) -> HRESULT; // msxml3-rust/src/prelude.rs // gen:1ae29e448e17
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DialogBoxParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:ff91da798971
    pub fn DispCallFunc( arg1: *mut ::core::ffi::c_void, arg2: ULONG_PTR, arg3: CALLCONV, arg4: ::core::ffi::c_ushort, arg5: UINT, arg6: *mut VARTYPE, arg7: *mut *mut VARIANTARG, arg8: *mut VARIANT, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:f317a2e5ce34
    pub fn DrawEdge(arg1: HDC, arg2: LPRECT, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8f7568b73769
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn EndPaint(arg1: HWND, arg2: *const PAINTSTRUCT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:18adc222a446
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FindMimeFromData(pBC: LPBC, pwzUrl: LPCWSTR, pBuffer: LPVOID, cbSize: DWORD, pwzMimeProposed: LPCWSTR, dwMimeFlags: DWORD, ppwzMimeOut: *mut LPWSTR, dwReserved: DWORD,) -> HRESULT; // urlmon-rust/src/urlmon/mimefilter.rs // gen:0a88c82145a3
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetDateFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:e5a81696b92f
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetEnvironmentVariableW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:320968944414
    pub fn GetFocus() -> HWND; // aclui-rust/src/types_i386.rs // gen:000a8244204a
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLocalTime(arg1: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:12c71e2e89e2
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:cfdf49a723d0
    pub fn GetSubMenu(arg1: HMENU, arg2: ::core::ffi::c_int) -> HMENU; // aclui-rust/src/types_i386.rs // gen:96a3f8dc3fb9
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetUserDefaultLCID() -> LCID; // desk-rust/src/types_i386.rs // gen:4bcb488108d7
    pub fn GetUserDefaultUILanguage() -> LANGID; // desk-rust/src/types_i386.rs // gen:0a7a5ee21a72
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GetWindowTextLengthW(arg1: HWND) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:83c4756df742
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:26465c0666ad
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn InternetCrackUrlW( lpszUrl: LPCWSTR, dwUrlLength: u32, dwFlags: u32, lpUrlComponents: LPURL_COMPONENTSW, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:130356d572d6
    pub fn InternetCreateUrlW( lpUrlComponents: LPURL_COMPONENTSW, dwFlags: u32, lpszUrl: LPWSTR, lpdwUrlLength: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:9560171b1892
    pub fn InternetGetCookieExW( lpszUrl: LPCWSTR, lpszCookieName: LPCWSTR, lpszCookieData: LPWSTR, lpdwSize: LPDWORD, dwFlags: u32, lpReserved: *mut c_void, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:412cd4aafe5f
    pub fn InternetSetCookieExW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPCWSTR, arg4: u32, arg5: DWORD_PTR, ) -> DWORD; // shell32-rust/src/island_i386.rs // gen:7249fd4fb5c4
    pub fn InvalidateRect(arg1: HWND, arg2: LPCRECT, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:614a217ea4ab
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadMenuW(arg1: HINSTANCE, arg2: LPCWSTR) -> HMENU; // aclui-rust/src/types_i386.rs // gen:48f45fc09854
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LoadTypeLibEx(arg1: LPCOLESTR, arg2: REGKIND, arg3: *mut *mut ITypeLib) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:1171548468b3
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ObtainUserAgentString(option: DWORD, ret: *mut CHAR, ret_size: *mut DWORD) -> HRESULT; // urlmon-rust/src/urlmon/session.rs // gen:647cb7ebdf8b
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RedrawWindow(arg1: HWND, arg2: LPCRECT, arg3: HRGN, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:64f80ad809d1
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegGetValueW( hkey: HKEY, lpSubKey: LPCWSTR, lpValue: LPCWSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6b953dafc98b
    pub fn RegOpenKeyA(arg1: HKEY, arg2: LPCSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:86e841a4c587
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegisterBindStatusCallback( pbc: *mut IBindCtx, pbsc: *mut IBindStatusCallback, ppbsc: *mut *mut IBindStatusCallback, dwReserved: DWORD, ) -> HRESULT; // hlink-rust/src/prelude.rs // gen:be75c07a5eb9
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn SHGetFolderPathW( hwnd: HWND, nFolder: ::core::ffi::c_int, hToken: HANDLE, dwFlags: DWORD, pszPath: LPWSTR, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:540c4cbc1403
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreate(arg1: ::core::ffi::c_ushort, arg2: UINT, arg3: *mut SAFEARRAYBOUND) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:0be7f8c96e97
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayPutElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:1d9ade71e88e
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SearchPathW( lpPath: LPCWSTR, lpFileName: LPCWSTR, lpExtension: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:48975d036414
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetEnvironmentVariableW(arg1: LPCWSTR, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6fe3bfff9e9d
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetParent(arg1: HWND, arg2: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:64886cd53ce0
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:543c23f38d91
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn SizeofResource(arg1: HINSTANCE, arg2: HRSRC) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c7c25cdaea0f
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn SystemParametersInfoW( uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4749b0b0b1c0
    pub fn TlsAlloc() -> DWORD; // aclui-rust/src/types_i386.rs // gen:67961a36e037
    pub fn TlsFree(arg1: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c939accad583
    pub fn TlsGetValue(arg1: DWORD) -> PVOID; // aclui-rust/src/types_i386.rs // gen:b6c80b186b22
    pub fn TlsSetValue(arg1: DWORD, arg2: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3adc17cda88c
    pub fn TrackPopupMenu( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HWND, arg7: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61823a6c41db
    pub fn UnRegisterTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: SYSKIND, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:247304c2ffb1
    pub fn UrlUnescapeW(arg1: LPWSTR, arg2: LPWSTR, pcchUnescaped: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:c60a469dfff6
    pub fn VarBstrFromI4(arg1: LONG, arg2: LCID, arg3: ULONG, arg4: *mut BSTR) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:862d8747dda2
    pub fn VarBstrFromR4(arg1: FLOAT, arg2: LCID, arg3: ULONG, arg4: *mut BSTR) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a5a54fb2e393
    pub fn VarBstrFromR8(arg1: DOUBLE, arg2: LCID, arg3: ULONG, arg4: *mut BSTR) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4b7fcdf97e25
    pub fn VarI4FromStr(arg1: *const OLECHAR, arg2: LCID, arg3: ULONG, arg4: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a6452ef2da2a
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantChangeTypeEx( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: LCID, arg4: USHORT, arg5: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:deaca2e35318
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::mshtml::htmlanchor::HTMLAnchorElement_Create;
pub use crate::mshtml::htmlarea::HTMLAreaElement_Create;
pub use crate::mshtml::htmlbody::HTMLBodyElement_Create;
pub use crate::mshtml::htmlinput::HTMLButtonElement_Create;
pub use crate::mshtml::htmlcomment::HTMLCommentElement_Create;
pub use crate::mshtml::htmlcurstyle::HTMLCurrentStyle_Create;
pub use crate::mshtml::htmlattr::HTMLDOMAttribute_Create;
pub use crate::mshtml::htmlnode::HTMLDOMNode_Init;
pub use crate::mshtml::htmlnode::HTMLDOMNode_QI;
pub use crate::mshtml::htmlnode::HTMLDOMNode_destructor;
pub use crate::mshtml::htmltextnode::HTMLDOMTextNode_Create;
pub use crate::mshtml::secmgr::HTMLDocumentNode_SecMgr_Init;
pub use crate::mshtml::olecmd::HTMLDocument_OleCmd_Init;
pub use crate::mshtml::oleobj::HTMLDocument_OleObj_Init;
pub use crate::mshtml::persist::HTMLDocument_Persist_Init;
pub use crate::mshtml::service::HTMLDocument_Service_Init;
pub use crate::mshtml::view::HTMLDocument_View_Init;
pub use crate::mshtml::olewnd::HTMLDocument_Window_Init;
pub use crate::mshtml::htmlelem::HTMLElement_cpc;
pub use crate::mshtml::htmlembed::HTMLEmbedElement_Create;
pub use crate::mshtml::htmlform::HTMLFormElement_Create;
pub use crate::mshtml::htmlframebase::HTMLFrameBase_Init;
pub use crate::mshtml::htmlframebase::HTMLFrameBase_QI;
pub use crate::mshtml::htmlframebase::HTMLFrameBase_destructor;
pub use crate::mshtml::htmlframe::HTMLFrameElement_Create;
pub use crate::mshtml::htmlgeneric::HTMLGenericElement_Create;
pub use crate::mshtml::htmlhead::HTMLHeadElement_Create;
pub use crate::mshtml::htmliframe::HTMLIFrame_Create;
pub use crate::mshtml::htmlimg::HTMLImageElementFactory_Create;
pub use crate::mshtml::htmlimg::HTMLImgElement_Create;
pub use crate::mshtml::htmlinput::HTMLInputElement_Create;
pub use crate::mshtml::htmlinput::HTMLLabelElement_Create;
pub use crate::mshtml::htmllink::HTMLLinkElement_Create;
pub use crate::mshtml::loadopts::HTMLLoadOptions_Create;
pub use crate::mshtml::htmllocation::HTMLLocation_Create;
pub use crate::mshtml::htmlmeta::HTMLMetaElement_Create;
pub use crate::mshtml::htmlobject::HTMLObjectElement_Create;
pub use crate::mshtml::htmloption::HTMLOptionElementFactory_Create;
pub use crate::mshtml::htmloption::HTMLOptionElement_Create;
pub use crate::mshtml::htmlwindow::HTMLOuterWindow_Create;
pub use crate::mshtml::htmlscreen::HTMLScreen_Create;
pub use crate::mshtml::htmlscript::HTMLScriptElement_Create;
pub use crate::mshtml::htmlselect::HTMLSelectElement_Create;
pub use crate::mshtml::selection::HTMLSelectionObject_Create;
pub use crate::mshtml::htmlstyle2::HTMLStyle2_Init;
pub use crate::mshtml::htmlstyle3::HTMLStyle3_Init;
pub use crate::mshtml::htmlstyleelem::HTMLStyleElement_Create;
pub use crate::mshtml::htmlstylesheet::HTMLStyleSheet_Create;
pub use crate::mshtml::htmlstylesheet::HTMLStyleSheetsCollection_Create;
pub use crate::mshtml::htmlstyle::HTMLStyle_Create;
pub use crate::mshtml::htmltablecell::HTMLTableCell_Create;
pub use crate::mshtml::htmltablerow::HTMLTableRow_Create;
pub use crate::mshtml::htmltable::HTMLTable_Create;
pub use crate::mshtml::htmltextarea::HTMLTextAreaElement_Create;
pub use crate::mshtml::htmltextcont::HTMLTextContainer_Init;
pub use crate::mshtml::htmlhead::HTMLTitleElement_Create;
pub use crate::mshtml::txtrange::HTMLTxtRange_Create;
pub use crate::mshtml::xmlhttprequest::HTMLXMLHttpRequestFactory_Create;
pub use crate::mshtml::nsembed::NSContainer_Release;
pub use crate::mshtml::omnavigator::OmNavigator_Create;
pub use crate::mshtml::script::ScriptHost;
pub use crate::mshtml::oleobj::TargetContainer_Init;
pub use crate::mshtml::navigate::abort_window_bindings;
pub use crate::mshtml::navigate::async_start_doc_binding;
pub use crate::mshtml::htmlevent::attach_event;
pub use crate::mshtml::script::bind_event_scripts;
pub use crate::mshtml::htmlevent::call_fire_event;
pub use crate::mshtml::view::call_set_active_object;
pub use crate::mshtml::navigate::channelbsc_load_stream;
pub use crate::mshtml::navigate::channelbsc_set_channel;
pub use crate::mshtml::nsembed::close_gecko;
pub use crate::mshtml::script::connect_scripts;
pub use crate::mshtml::main::cp_from_charset_string;
pub use crate::mshtml::htmlelemcol::create_all_collection;
pub use crate::mshtml::navigate::create_channelbsc;
pub use crate::mshtml::htmlelemcol::create_collection_from_htmlcol;
pub use crate::mshtml::htmlelemcol::create_collection_from_nodelist;
pub use crate::mshtml::omnavigator::create_dom_implementation;
pub use crate::mshtml::htmlelem::create_element;
pub use crate::mshtml::htmlevent::create_event_obj;
pub use crate::mshtml::omnavigator::create_history;
pub use crate::mshtml::nsembed::create_nscommand_params;
pub use crate::mshtml::nsembed::create_nscontainer;
pub use crate::mshtml::htmlelem::create_nselem;
pub use crate::mshtml::nsembed::create_nsvariant;
pub use crate::mshtml::propbag::create_param_prop_bag;
pub use crate::mshtml::pluginhost::create_plugin_host;
pub use crate::mshtml::persist::create_relative_uri;
pub use crate::mshtml::htmlstorage::create_storage;
pub use crate::mshtml::persist::create_uri;
pub use crate::mshtml::main::debugstr_mshtml_guid;
pub use crate::mshtml::htmlevent::detach_event;
pub use crate::mshtml::htmlevent::detach_events;
pub use crate::mshtml::pluginhost::detach_plugin_host;
pub use crate::mshtml::txtrange::detach_ranges;
pub use crate::mshtml::selection::detach_selection;
pub use crate::mshtml::htmlevent::dispatch_event;
pub use crate::mshtml::dispex::dispex_data_t;
pub use crate::mshtml::olecmd::do_ns_command;
pub use crate::mshtml::main::do_query_service;
pub use crate::mshtml::htmlevent::doc_init_events;
pub use crate::mshtml::script::doc_insert_script;
pub use crate::mshtml::editor::editmode_cmds;
pub use crate::mshtml::htmlevent::ensure_doc_nsevent_handler;
pub use crate::mshtml::htmlevent::event_target_t;
pub use crate::mshtml::script::exec_script;
pub use crate::mshtml::script::find_global_prop;
pub use crate::mshtml::htmlevent::fire_event;
pub use crate::mshtml::task::flush_pending_tasks;
pub use crate::mshtml::mutation::get_context_from_document;
pub use crate::mshtml::main::get_display_dc;
pub use crate::mshtml::nsembed::get_editor_controller;
pub use crate::mshtml::htmlelem::get_elem;
pub use crate::mshtml::htmlelem::get_elem_attr_value;
pub use crate::mshtml::htmlelemcol::get_elem_source_index;
pub use crate::mshtml::htmlnode::get_node;
pub use crate::mshtml::txtrange::get_node_text;
pub use crate::mshtml::nsembed::get_nsinterface;
pub use crate::mshtml::htmlelem::get_readystate_string;
pub use crate::mshtml::script::get_script_disp;
pub use crate::mshtml::main::get_shdoclc;
pub use crate::mshtml::view::hide_tooltip;
pub use crate::mshtml::navigate::hlink_frame_navigate;
pub use crate::mshtml::view::init_binding_ui;
pub use crate::mshtml::navigate::init_bscallback;
pub use crate::mshtml::mutation::init_document_mutation;
pub use crate::mshtml::nsio::init_nsio;
pub use crate::mshtml::nsembed::load_gecko;
pub use crate::mshtml::navigate::load_uri;
pub use crate::mshtml::navigate::navigate_new_window;
pub use crate::mshtml::navigate::navigate_url;
pub use crate::mshtml::view::notif_focus;
pub use crate::mshtml::nsembed::nsAString_Finish;
pub use crate::mshtml::nsembed::nsAString_GetData;
pub use crate::mshtml::nsembed::nsAString_Init;
pub use crate::mshtml::nsembed::nsAString_InitDepend;
pub use crate::mshtml::nsio::nsWineURI;
pub use crate::mshtml::nsembed::nsfree;
pub use crate::mshtml::nsembed::nsnode_to_nsstring;
pub use crate::mshtml::nsio::nsuri_to_url;
pub use crate::mshtml::htmlwindow::nswindow_to_window;
pub use crate::mshtml::nsio::on_start_uri_open;
pub use crate::mshtml::navigate::read_stream;
pub use crate::mshtml::nsservice::register_nsservice;
pub use crate::mshtml::mutation::release_document_mutation;
pub use crate::mshtml::htmlevent::release_event_target;
pub use crate::mshtml::nsio::release_nsio;
pub use crate::mshtml::script::release_script_hosts;
pub use crate::mshtml::task::remove_target_tasks;
pub use crate::mshtml::nsembed::return_nsstr;
pub use crate::mshtml::script::script_parse_event;
pub use crate::mshtml::persist::set_current_mon;
pub use crate::mshtml::persist::set_download_state;
pub use crate::mshtml::htmlframebase::set_frame_doc;
pub use crate::mshtml::persist::set_ready_state;
pub use crate::mshtml::script::set_script_mode;
pub use crate::mshtml::main::set_statustext;
pub use crate::mshtml::olecmd::show_context_menu;
pub use crate::mshtml::view::show_tooltip;
pub use crate::mshtml::navigate::start_binding;
pub use crate::mshtml::htmlevent::str_to_eid;
pub use crate::mshtml::navigate::submit_form;
pub use crate::mshtml::navigate::super_navigate;
pub use crate::mshtml::view::update_doc;
pub use crate::mshtml::htmlevent::update_doc_cp_events;
pub use crate::mshtml::pluginhost::update_plugin_window;
pub use crate::mshtml::view::update_title;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// HTMLDOMImplementation: c2rust, omnavigator.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct HTMLDOMImplementation {
    pub dispex: DispatchEx,
    pub IHTMLDOMImplementation_iface: IHTMLDOMImplementation,
    pub ref_: LONG,
}
// HTMLMimeTypesCollection: c2rust, omnavigator.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct HTMLMimeTypesCollection {
    pub dispex: DispatchEx,
    pub IHTMLMimeTypesCollection_iface: IHTMLMimeTypesCollection,
    pub ref_: LONG,
    pub navigator: *mut OmNavigator,
}
// HTMLPluginsCollection: c2rust, omnavigator.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct HTMLPluginsCollection {
    pub dispex: DispatchEx,
    pub IHTMLPluginsCollection_iface: IHTMLPluginsCollection,
    pub ref_: LONG,
    pub navigator: *mut OmNavigator,
}
// IClientSecurity: c2rust, pluginhost.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IClientSecurity {
    pub lpVtbl: *const IClientSecurityVtbl,
}
// OmNavigator: c2rust, omnavigator.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OmNavigator {
    pub dispex: DispatchEx,
    pub IOmNavigator_iface: IOmNavigator,
    pub ref_: LONG,
    pub plugins: *mut HTMLPluginsCollection,
    pub mime_types: *mut HTMLMimeTypesCollection,
}
// nsProtocolStream: c2rust, navigate.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct nsProtocolStream {
    pub nsIInputStream_iface: nsIInputStream,
    pub ref_: LONG,
    pub buf: [::core::ffi::c_char; 1024],
    pub buf_size: DWORD,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _snwprintf(
        _Dest: *mut wchar_t,
        _Count: size_t,
        _Format: *const wchar_t,
        ...
    ) -> ::core::ffi::c_int; // htmllocation.c
    pub fn _stricmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // nsio.c
    pub fn _strnicmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // nsio.c
    pub fn _swprintf(_Dest: *mut wchar_t, _Format: *const wchar_t, ...) -> ::core::ffi::c_int; // htmlbody.c
    pub fn wine_dbg_printf(format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int; // nsembed.c
}
extern "system" {
    pub fn ReleaseBindInfo(_: *mut BINDINFO); // protocol.c
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use crate::mshtml::omnavigator::LCIDToLocaleName_ as LCIDToLocaleName; // dll/win32/mshtml/omnavigator.c:29
pub use crate::prelude::wine_dbg_printf as MESSAGE; // sdk alias
pub use crate::types::IID_IBindHost as SID_SBindHost; // sdk alias
pub use crate::types::IID_IHTMLWindow2 as SID_SHTMLWindow; // sdk alias
pub use crate::types::IID_IInternetHostSecurityManager as SID_SInternetHostSecurityManager; // sdk alias
pub use crate::types::IID_INewWindowManager as SID_SNewWindowManager; // sdk alias
pub use crate::types::IID_IOleUndoManager as SID_SOleUndoManager; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::_snwprintf as snprintfW; // sdk alias
pub use crate::prelude::_swprintf as sprintfW; // sdk alias
pub use crate::prelude::_stricmp as strcasecmp; // sdk alias
pub use crate::prelude::_strnicmp as strncasecmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
pub static mut __wine_dbch_mshtml: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x73\x68\x74\x6d\x6c\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_gecko: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x67\x65\x63\x6b\x6f\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_mshtml };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CATID_ActiveScriptParse: GUID = GUID { Data1: 0xf0b7a1a2, Data2: 0x9847, Data3: 0x11cf, Data4: [0x8f, 0x20, 0x00, 0x80, 0x5f, 0x2c, 0xd0, 0x64] };
#[no_mangle]
pub static IID_nsCycleCollectionISupports: GUID = GUID { Data1: 0xc61eac14, Data2: 0x5f7a, Data3: 0x4481, Data4: [0x96, 0x5e, 0x7e, 0xaa, 0x6e, 0xff, 0xa8, 0x5f] };
#[no_mangle]
pub static IID_nsIAsyncVerifyRedirectCallback: GUID = GUID { Data1: 0x8d171460, Data2: 0xa716, Data3: 0x41f1, Data4: [0x92, 0xbe, 0x8c, 0x65, 0x9d, 0xb3, 0x9b, 0x45] };
#[no_mangle]
pub static IID_nsIBaseWindow: GUID = GUID { Data1: 0x9da319f3, Data2: 0xeee6, Data3: 0x4504, Data4: [0x81, 0xa5, 0x6a, 0x19, 0xcf, 0x62, 0x15, 0xbf] };
#[no_mangle]
pub static IID_nsICategoryManager: GUID = GUID { Data1: 0x3275b2cd, Data2: 0xaf6d, Data3: 0x429a, Data4: [0x80, 0xd7, 0xf0, 0xc5, 0x12, 0x03, 0x42, 0xac] };
#[no_mangle]
pub static IID_nsIChannel: GUID = GUID { Data1: 0x1bc48693, Data2: 0xc45d, Data3: 0x45f4, Data4: [0x8a, 0xb1, 0x46, 0xe3, 0x23, 0x03, 0x7f, 0xe1] };
#[no_mangle]
pub static IID_nsIChannelEventSink: GUID = GUID { Data1: 0x0197720d, Data2: 0x37ed, Data3: 0x4e75, Data4: [0x89, 0x56, 0xd0, 0xd2, 0x96, 0xe4, 0xd8, 0xa6] };
#[no_mangle]
pub static IID_nsIClipboardCommands: GUID = GUID { Data1: 0xb8100c90, Data2: 0x73be, Data3: 0x11d2, Data4: [0x92, 0xa5, 0x00, 0x10, 0x5a, 0x1b, 0x0d, 0x64] };
#[no_mangle]
pub static IID_nsICommandManager: GUID = GUID { Data1: 0x080d2001, Data2: 0xf91e, Data3: 0x11d4, Data4: [0xa7, 0x3c, 0xf9, 0x24, 0x29, 0x28, 0x20, 0x7c] };
#[no_mangle]
pub static IID_nsICommandParams: GUID = GUID { Data1: 0xb1fdf3c4, Data2: 0x74e3, Data3: 0x4f7d, Data4: [0xa1, 0x4d, 0x2b, 0x76, 0xbc, 0xf5, 0x34, 0x82] };
#[no_mangle]
pub static IID_nsIComponentManager: GUID = GUID { Data1: 0xd604ffc3, Data2: 0x1ba3, Data3: 0x4f6c, Data4: [0xb6, 0x5f, 0x1e, 0xd4, 0x19, 0x93, 0x64, 0xc3] };
#[no_mangle]
pub static IID_nsIContent: GUID = GUID { Data1: 0x70f7e9ea, Data2: 0xa9bf, Data3: 0x48cc, Data4: [0xad, 0x9d, 0x8a, 0xca, 0xee, 0xd2, 0x9b, 0x68] };
#[no_mangle]
pub static IID_nsIContentSerializer: GUID = GUID { Data1: 0xb1ee32f2, Data2: 0xb8c4, Data3: 0x49b9, Data4: [0x93, 0xdf, 0xb6, 0xfa, 0xb5, 0xd5, 0x46, 0x88] };
#[no_mangle]
pub static IID_nsIContentUtils: GUID = GUID { Data1: 0x3682dd99, Data2: 0x8560, Data3: 0x44f4, Data4: [0x9b, 0x8f, 0xcc, 0xce, 0x9d, 0x7b, 0x96, 0xfb] };
#[no_mangle]
pub static IID_nsIContextMenuListener: GUID = GUID { Data1: 0x3478b6b0, Data2: 0x3875, Data3: 0x11d4, Data4: [0x94, 0xef, 0x00, 0x20, 0x18, 0x3b, 0xf1, 0x81] };
#[no_mangle]
pub static IID_nsIController: GUID = GUID { Data1: 0xd5b61b82, Data2: 0x1da4, Data3: 0x11d3, Data4: [0xbf, 0x87, 0x00, 0x10, 0x5a, 0x1b, 0x06, 0x27] };
#[no_mangle]
pub static IID_nsIControllerContext: GUID = GUID { Data1: 0x47b82b60, Data2: 0xa36f, Data3: 0x4167, Data4: [0x80, 0x72, 0x6f, 0x42, 0x11, 0x51, 0xed, 0x50] };
#[no_mangle]
pub static IID_nsIDOMCSSStyleSheet: GUID = GUID { Data1: 0xa6cf90c2, Data2: 0x15b3, Data3: 0x11d2, Data4: [0x93, 0x2e, 0x00, 0x80, 0x5f, 0x8a, 0xdd, 0x32] };
#[no_mangle]
pub static IID_nsIDOMComment: GUID = GUID { Data1: 0xe7866ff8, Data2: 0xb7fc, Data3: 0x494f, Data4: [0x87, 0xc0, 0xfb, 0x01, 0x7d, 0x8a, 0x4d, 0x30] };
#[no_mangle]
pub static IID_nsIDOMElement: GUID = GUID { Data1: 0x6289999b, Data2: 0x1008, Data3: 0x4269, Data4: [0xb4, 0x2a, 0x41, 0x3e, 0xc5, 0xa9, 0xd3, 0xf4] };
#[no_mangle]
pub static IID_nsIDOMElementCSSInlineStyle: GUID = GUID { Data1: 0x99715845, Data2: 0x95fc, Data3: 0x4a56, Data4: [0xaa, 0x53, 0x21, 0x4b, 0x65, 0xc2, 0x6e, 0x22] };
#[no_mangle]
pub static IID_nsIDOMEventListener: GUID = GUID { Data1: 0xdf31c120, Data2: 0xded6, Data3: 0x11d1, Data4: [0xbd, 0x85, 0x00, 0x80, 0x5f, 0x8a, 0xe3, 0xf4] };
#[no_mangle]
pub static IID_nsIDOMEventTarget: GUID = GUID { Data1: 0x9a78ac3c, Data2: 0x9507, Data3: 0x4d00, Data4: [0xb2, 0xd6, 0x10, 0xb5, 0x08, 0xd2, 0xec, 0x31] };
#[no_mangle]
pub static IID_nsIDOMHTMLAnchorElement: GUID = GUID { Data1: 0x339c01c8, Data2: 0x2d41, Data3: 0x4626, Data4: [0xb2, 0x31, 0xee, 0xc6, 0x3f, 0x02, 0x41, 0xb6] };
#[no_mangle]
pub static IID_nsIDOMHTMLAreaElement: GUID = GUID { Data1: 0x40c78026, Data2: 0x36dc, Data3: 0x40ca, Data4: [0x92, 0x21, 0xde, 0x73, 0x26, 0x7e, 0x9e, 0x99] };
#[no_mangle]
pub static IID_nsIDOMHTMLBodyElement: GUID = GUID { Data1: 0x068630db, Data2: 0x2c00, Data3: 0x43dd, Data4: [0xb1, 0x67, 0x49, 0x57, 0x57, 0xa8, 0x82, 0x36] };
#[no_mangle]
pub static IID_nsIDOMHTMLButtonElement: GUID = GUID { Data1: 0x44b7a468, Data2: 0x7dba, Data3: 0x4f0c, Data4: [0x9b, 0x4e, 0xee, 0x46, 0xdc, 0x0f, 0x26, 0xc7] };
#[no_mangle]
pub static IID_nsIDOMHTMLDocument: GUID = GUID { Data1: 0xbd2a0a46, Data2: 0x17e4, Data3: 0x46ea, Data4: [0x9e, 0x5d, 0x6a, 0x97, 0xcf, 0x5e, 0x3b, 0x28] };
#[no_mangle]
pub static IID_nsIDOMHTMLElement: GUID = GUID { Data1: 0xb0c42392, Data2: 0xd0e7, Data3: 0x4f6a, Data4: [0xbe, 0xb5, 0xa6, 0x98, 0xce, 0x64, 0x89, 0x45] };
#[no_mangle]
pub static IID_nsIDOMHTMLFormElement: GUID = GUID { Data1: 0xad9b2ad0, Data2: 0x9d29, Data3: 0x43f6, Data4: [0xb1, 0xa2, 0xa1, 0xfd, 0x24, 0x62, 0x7e, 0x6b] };
#[no_mangle]
pub static IID_nsIDOMHTMLFrameElement: GUID = GUID { Data1: 0x60ab25b9, Data2: 0x3246, Data3: 0x4f50, Data4: [0xb0, 0xd4, 0x21, 0xe7, 0x3b, 0xa8, 0x8c, 0xd6] };
#[no_mangle]
pub static IID_nsIDOMHTMLIFrameElement: GUID = GUID { Data1: 0x9fd7b656, Data2: 0x1055, Data3: 0x4cb2, Data4: [0xb8, 0xb1, 0xed, 0x13, 0xef, 0xe2, 0x44, 0x57] };
#[no_mangle]
pub static IID_nsIDOMHTMLImageElement: GUID = GUID { Data1: 0xec18e71c, Data2: 0x4f5c, Data3: 0x4cc3, Data4: [0xaa, 0x36, 0x52, 0x73, 0x16, 0x86, 0x44, 0xdc] };
#[no_mangle]
pub static IID_nsIDOMHTMLInputElement: GUID = GUID { Data1: 0x64aeda0b, Data2: 0xe9b5, Data3: 0x4868, Data4: [0xa4, 0xf9, 0xe4, 0x77, 0x6e, 0x32, 0xe7, 0x33] };
#[no_mangle]
pub static IID_nsIDOMHTMLLinkElement: GUID = GUID { Data1: 0xee50b7ab, Data2: 0x0015, Data3: 0x4fbe, Data4: [0x89, 0xe0, 0xe3, 0xfe, 0xac, 0xd4, 0xff, 0xde] };
#[no_mangle]
pub static IID_nsIDOMHTMLObjectElement: GUID = GUID { Data1: 0xbaf443d2, Data2: 0xda5d, Data3: 0x40c9, Data4: [0xbe, 0x3c, 0xc6, 0x5a, 0x69, 0xa2, 0x52, 0x50] };
#[no_mangle]
pub static IID_nsIDOMHTMLOptionElement: GUID = GUID { Data1: 0xc2b3e9ff, Data2: 0x6b36, Data3: 0x4158, Data4: [0xac, 0xe3, 0x05, 0xa9, 0xc5, 0xb8, 0xe1, 0xc1] };
#[no_mangle]
pub static IID_nsIDOMHTMLScriptElement: GUID = GUID { Data1: 0xfe96dc1c, Data2: 0x40e4, Data3: 0x4974, Data4: [0x93, 0x54, 0xe3, 0xfc, 0xe6, 0x63, 0xc3, 0xd5] };
#[no_mangle]
pub static IID_nsIDOMHTMLSelectElement: GUID = GUID { Data1: 0xd8914a2d, Data2: 0x3556, Data3: 0x4b66, Data4: [0x91, 0x1c, 0xa8, 0x4c, 0x43, 0x94, 0xe7, 0xfa] };
#[no_mangle]
pub static IID_nsIDOMHTMLStyleElement: GUID = GUID { Data1: 0xfa326d22, Data2: 0x8739, Data3: 0x4eef, Data4: [0xa8, 0x0e, 0x64, 0x49, 0xbd, 0xe6, 0x05, 0xd2] };
#[no_mangle]
pub static IID_nsIDOMHTMLTableCellElement: GUID = GUID { Data1: 0x3203c36f, Data2: 0x33fd, Data3: 0x4628, Data4: [0x8c, 0x88, 0x77, 0xe8, 0x2d, 0x38, 0xdf, 0x1e] };
#[no_mangle]
pub static IID_nsIDOMHTMLTableElement: GUID = GUID { Data1: 0x135a30ee, Data2: 0x0374, Data3: 0x4ee7, Data4: [0x9d, 0x36, 0x91, 0x73, 0x6b, 0xff, 0x5f, 0xb1] };
#[no_mangle]
pub static IID_nsIDOMHTMLTableRowElement: GUID = GUID { Data1: 0x02094366, Data2: 0x0d3d, Data3: 0x47e3, Data4: [0x94, 0x9c, 0x89, 0x11, 0x3a, 0x9b, 0xcc, 0x15] };
#[no_mangle]
pub static IID_nsIDOMHTMLTextAreaElement: GUID = GUID { Data1: 0x7a4aeb2e, Data2: 0xfcf3, Data3: 0x443e, Data4: [0xb0, 0x02, 0xca, 0x1c, 0x8e, 0xa3, 0x22, 0xe9] };
#[no_mangle]
pub static IID_nsIDOMKeyEvent: GUID = GUID { Data1: 0xd2b3e35f, Data2: 0x8627, Data3: 0x4732, Data4: [0xa9, 0x2d, 0xcd, 0xa5, 0x4c, 0x8f, 0x80, 0x54] };
#[no_mangle]
pub static IID_nsIDOMMouseEvent: GUID = GUID { Data1: 0xdf068636, Data2: 0x9a5b, Data3: 0x11e3, Data4: [0xb7, 0x1f, 0x2c, 0x27, 0xd7, 0x28, 0xe7, 0xf9] };
#[no_mangle]
pub static IID_nsIDOMNode: GUID = GUID { Data1: 0xcc35b412, Data2: 0x009b, Data3: 0x46a3, Data4: [0x9b, 0xe0, 0x76, 0x44, 0x8f, 0x12, 0x54, 0x8d] };
#[no_mangle]
pub static IID_nsIDOMText: GUID = GUID { Data1: 0x67273994, Data2: 0x6aff, Data3: 0x4091, Data4: [0x9d, 0xe9, 0xb7, 0x88, 0xa2, 0x49, 0xf7, 0x83] };
#[no_mangle]
pub static IID_nsIDOMUIEvent: GUID = GUID { Data1: 0xd73852f8, Data2: 0x7bd6, Data3: 0x477d, Data4: [0x82, 0x33, 0x11, 0x7d, 0xbf, 0x83, 0x86, 0x0b] };
#[no_mangle]
pub static IID_nsIDOMWindow: GUID = GUID { Data1: 0x8146f3fc, Data2: 0x9fc1, Data3: 0x47c5, Data4: [0x85, 0xef, 0x95, 0xd6, 0x86, 0xe4, 0xca, 0x6d] };
#[no_mangle]
pub static IID_nsIDOMWindowUtils: GUID = GUID { Data1: 0x1a75c351, Data2: 0xd115, Data3: 0x4d51, Data4: [0x94, 0xdf, 0x73, 0x1d, 0xd1, 0x72, 0x3a, 0x1f] };
#[no_mangle]
pub static IID_nsIDirectoryServiceProvider: GUID = GUID { Data1: 0xbbf8cab0, Data2: 0xd43a, Data3: 0x11d3, Data4: [0x8c, 0xc2, 0x00, 0x60, 0x97, 0x92, 0x27, 0x8c] };
#[no_mangle]
pub static IID_nsIDirectoryServiceProvider2: GUID = GUID { Data1: 0x2f977d4b, Data2: 0x5485, Data3: 0x11d4, Data4: [0x87, 0xe2, 0x00, 0x10, 0xa4, 0xe7, 0x5e, 0xf2] };
#[no_mangle]
pub static IID_nsIDocShell: GUID = GUID { Data1: 0x696b32a1, Data2: 0x3cf1, Data3: 0x4909, Data4: [0xb5, 0x01, 0x47, 0x4b, 0x25, 0xfc, 0x79, 0x54] };
#[no_mangle]
pub static IID_nsIDocument: GUID = GUID { Data1: 0x0b78eabe, Data2: 0x8b94, Data3: 0x4ea1, Data4: [0x93, 0x31, 0x5d, 0x48, 0xe8, 0x3a, 0xda, 0x95] };
#[no_mangle]
pub static IID_nsIDocumentObserver: GUID = GUID { Data1: 0x900bc4bc, Data2: 0x8b6c, Data3: 0x4cba, Data4: [0x82, 0xfa, 0x56, 0x8a, 0x80, 0xff, 0xfd, 0x3e] };
#[no_mangle]
pub static IID_nsIEditingSession: GUID = GUID { Data1: 0x24f3f4da, Data2: 0x18a4, Data3: 0x448d, Data4: [0x87, 0x6d, 0x73, 0x60, 0xfe, 0xfa, 0xc0, 0x29] };
#[no_mangle]
pub static IID_nsIEmbeddingSiteWindow: GUID = GUID { Data1: 0x0b976267, Data2: 0x4aaa, Data3: 0x4f36, Data4: [0xa2, 0xd4, 0x27, 0xb5, 0xca, 0x8d, 0x73, 0xbb] };
#[no_mangle]
pub static IID_nsIExternalProtocolHandler: GUID = GUID { Data1: 0x0e61f3b2, Data2: 0x34d7, Data3: 0x4c79, Data4: [0xbf, 0xdc, 0x48, 0x60, 0xbc, 0x73, 0x41, 0xb7] };
#[no_mangle]
pub static IID_nsIFactory: GUID = GUID { Data1: 0x00000001, Data2: 0x0000, Data3: 0x0000, Data4: [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };
#[no_mangle]
pub static IID_nsIFileURL: GUID = GUID { Data1: 0x7750029c, Data2: 0x1b0a, Data3: 0x414e, Data4: [0x83, 0x59, 0xa7, 0x7f, 0x24, 0xa2, 0xa0, 0xa6] };
#[no_mangle]
pub static IID_nsIGlobalObject: GUID = GUID { Data1: 0x11afa8be, Data2: 0xd997, Data3: 0x4e07, Data4: [0xa6, 0xa3, 0x6f, 0x87, 0x2e, 0xc3, 0xee, 0x7f] };
#[no_mangle]
pub static IID_nsIHTMLEditor: GUID = GUID { Data1: 0x87ee993e, Data2: 0x985f, Data3: 0x4a43, Data4: [0xa9, 0x74, 0x0d, 0x95, 0x12, 0xda, 0x2f, 0xb0] };
#[no_mangle]
pub static IID_nsIHttpChannel: GUID = GUID { Data1: 0x86ad7e1f, Data2: 0x3a64, Data3: 0x4e0f, Data4: [0xa1, 0x04, 0x39, 0x5e, 0xbe, 0xcd, 0x7d, 0x5c] };
#[no_mangle]
pub static IID_nsIHttpChannelInternal: GUID = GUID { Data1: 0x26833ec7, Data2: 0x4555, Data3: 0x4f23, Data4: [0x92, 0x81, 0x3a, 0x12, 0xd4, 0xb7, 0x6d, 0xb1] };
#[no_mangle]
pub static IID_nsIIOService: GUID = GUID { Data1: 0x4286de5a, Data2: 0xb2ea, Data3: 0x446f, Data4: [0x8f, 0x70, 0xe2, 0xa4, 0x61, 0xf4, 0x26, 0x94] };
#[no_mangle]
pub static IID_nsIInputStream: GUID = GUID { Data1: 0x53cdbc97, Data2: 0xc2d7, Data3: 0x4e30, Data4: [0xb2, 0xc3, 0x45, 0xb2, 0xee, 0x79, 0xdb, 0x18] };
#[no_mangle]
pub static IID_nsIInterfaceRequestor: GUID = GUID { Data1: 0x033a1470, Data2: 0x8b2a, Data3: 0x11d3, Data4: [0xaf, 0x88, 0x00, 0xa0, 0x24, 0xff, 0xc0, 0x8c] };
#[no_mangle]
pub static IID_nsIMutable: GUID = GUID { Data1: 0x321578d0, Data2: 0x03c1, Data3: 0x4d95, Data4: [0x88, 0x21, 0x02, 0x1a, 0xc6, 0x12, 0xd1, 0x8d] };
#[no_mangle]
pub static IID_nsIMutationObserver: GUID = GUID { Data1: 0x16fe5e3e, Data2: 0xeadc, Data3: 0x4312, Data4: [0x9d, 0x44, 0xb6, 0xbe, 0xdd, 0x6b, 0x54, 0x74] };
#[no_mangle]
pub static IID_nsINetUtil: GUID = GUID { Data1: 0xca68c485, Data2: 0x9db3, Data3: 0x4c12, Data4: [0x82, 0xa6, 0x4f, 0xab, 0x79, 0x48, 0xe2, 0xd5] };
#[no_mangle]
pub static IID_nsIParser: GUID = GUID { Data1: 0x2c4ad90a, Data2: 0x740e, Data3: 0x4212, Data4: [0xba, 0x3f, 0xfe, 0xac, 0xda, 0x4b, 0x92, 0x9e] };
#[no_mangle]
pub static IID_nsIPluginInstance: GUID = GUID { Data1: 0x8f672000, Data2: 0xbab9, Data3: 0x4c60, Data4: [0xaa, 0xaf, 0x26, 0x73, 0xc4, 0xe2, 0xa4, 0xc6] };
#[no_mangle]
pub static IID_nsIPrefBranch: GUID = GUID { Data1: 0x55d25e49, Data2: 0x793f, Data3: 0x4727, Data4: [0xa6, 0x9f, 0xde, 0x8b, 0x15, 0xf4, 0xb9, 0x85] };
#[no_mangle]
pub static IID_nsIPromptService: GUID = GUID { Data1: 0x1630c61a, Data2: 0x325e, Data3: 0x49ca, Data4: [0x87, 0x59, 0xa3, 0x1b, 0x16, 0xc4, 0x7a, 0xa5] };
#[no_mangle]
pub static IID_nsIProtocolHandler: GUID = GUID { Data1: 0xa7aad716, Data2: 0xe72c, Data3: 0x435d, Data4: [0x82, 0xf1, 0x75, 0x82, 0xdf, 0xfa, 0xe6, 0x61] };
#[no_mangle]
pub static IID_nsIRequest: GUID = GUID { Data1: 0xef6bfbd2, Data2: 0xfd46, Data3: 0x48d8, Data4: [0x96, 0xb7, 0x9f, 0x8f, 0x0f, 0xd3, 0x87, 0xfe] };
#[no_mangle]
pub static IID_nsIRunnable: GUID = GUID { Data1: 0x4a2abaf0, Data2: 0x6886, Data3: 0x11d3, Data4: [0x93, 0x82, 0x00, 0x10, 0x4b, 0xa0, 0xfd, 0x40] };
#[no_mangle]
pub static IID_nsIScriptSecurityManager: GUID = GUID { Data1: 0xba602ca6, Data2: 0xdc7a, Data3: 0x457e, Data4: [0xa5, 0x7a, 0xee, 0x5b, 0x34, 0x3f, 0xd8, 0x63] };
#[no_mangle]
pub static IID_nsIScrollable: GUID = GUID { Data1: 0x3507fc93, Data2: 0x313e, Data3: 0x4a4c, Data4: [0x8c, 0xa8, 0x4d, 0x0e, 0xa0, 0xf9, 0x73, 0x15] };
#[no_mangle]
pub static IID_nsISeekableStream: GUID = GUID { Data1: 0x8429d350, Data2: 0x1040, Data3: 0x4661, Data4: [0x8b, 0x71, 0xf2, 0xa6, 0xba, 0x45, 0x59, 0x80] };
#[no_mangle]
pub static IID_nsISimpleEnumerator: GUID = GUID { Data1: 0xd1899240, Data2: 0xf9d2, Data3: 0x11d2, Data4: [0xbd, 0xd6, 0x00, 0x00, 0x64, 0x65, 0x73, 0x74] };
#[no_mangle]
pub static IID_nsIStandardURL: GUID = GUID { Data1: 0xbabd6cca, Data2: 0xebe7, Data3: 0x4329, Data4: [0x96, 0x7c, 0xd6, 0xb9, 0xe3, 0x3c, 0xaa, 0x81] };
#[no_mangle]
pub static IID_nsISupports: GUID = GUID { Data1: 0x00000000, Data2: 0x0000, Data3: 0x0000, Data4: [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };
#[no_mangle]
pub static IID_nsISupportsWeakReference: GUID = GUID { Data1: 0x9188bc86, Data2: 0xf92e, Data3: 0x11d2, Data4: [0x81, 0xef, 0x00, 0x60, 0x08, 0x3a, 0x0b, 0xcf] };
#[no_mangle]
pub static IID_nsITooltipListener: GUID = GUID { Data1: 0x44b78386, Data2: 0x1dd2, Data3: 0x11b2, Data4: [0x9a, 0xd2, 0xe4, 0xee, 0xe2, 0xca, 0x19, 0x16] };
#[no_mangle]
pub static IID_nsITooltipTextProvider: GUID = GUID { Data1: 0xb128a1e6, Data2: 0x44f3, Data3: 0x4331, Data4: [0x8f, 0xbe, 0x5a, 0xf3, 0x60, 0xff, 0x21, 0xee] };
#[no_mangle]
pub static IID_nsIURI: GUID = GUID { Data1: 0x395fe045, Data2: 0x7d18, Data3: 0x4adb, Data4: [0xa3, 0xfd, 0xaf, 0x98, 0xc8, 0xa1, 0xaf, 0x11] };
#[no_mangle]
pub static IID_nsIURIContentListener: GUID = GUID { Data1: 0x10a28f38, Data2: 0x32e8, Data3: 0x4c63, Data4: [0x8a, 0xa1, 0x12, 0xea, 0xae, 0xbc, 0x36, 0x9a] };
#[no_mangle]
pub static IID_nsIURL: GUID = GUID { Data1: 0x1419aa16, Data2: 0xf134, Data3: 0x4154, Data4: [0x98, 0x86, 0x00, 0xc7, 0xc5, 0x14, 0x7a, 0x13] };
#[no_mangle]
pub static IID_nsIUploadChannel: GUID = GUID { Data1: 0x5cfe15bd, Data2: 0x5adb, Data3: 0x4a7f, Data4: [0x9e, 0x55, 0x4f, 0x5a, 0x67, 0xd1, 0x57, 0x94] };
#[no_mangle]
pub static IID_nsIWeakReference: GUID = GUID { Data1: 0x9188bc85, Data2: 0xf92e, Data3: 0x11d2, Data4: [0x81, 0xef, 0x00, 0x60, 0x08, 0x3a, 0x0b, 0xcf] };
#[no_mangle]
pub static IID_nsIWebBrowser: GUID = GUID { Data1: 0x33e9d001, Data2: 0xcaab, Data3: 0x4ba9, Data4: [0x89, 0x61, 0x54, 0x90, 0x2f, 0x19, 0x72, 0x02] };
#[no_mangle]
pub static IID_nsIWebBrowserChrome: GUID = GUID { Data1: 0xe8c414c4, Data2: 0xdc38, Data3: 0x4ba3, Data4: [0xab, 0x4e, 0xec, 0x4c, 0xbb, 0xe2, 0x29, 0x07] };
#[no_mangle]
pub static IID_nsIWebBrowserFocus: GUID = GUID { Data1: 0x9c5d3c58, Data2: 0x1dd1, Data3: 0x11b2, Data4: [0xa1, 0xc9, 0xf3, 0x69, 0x92, 0x84, 0x65, 0x7a] };
#[no_mangle]
pub static IID_nsIWebBrowserPrint: GUID = GUID { Data1: 0x9a7ca4b0, Data2: 0xfbba, Data3: 0x11d4, Data4: [0xa8, 0x69, 0x00, 0x10, 0x5a, 0x18, 0x34, 0x19] };
#[no_mangle]
pub static IID_nsIWebBrowserSetup: GUID = GUID { Data1: 0xf15398a0, Data2: 0x8018, Data3: 0x11d3, Data4: [0xaf, 0x70, 0x00, 0xa0, 0x24, 0xff, 0xc0, 0x8c] };
#[no_mangle]
pub static IID_nsIWebNavigation: GUID = GUID { Data1: 0x0e92d522, Data2: 0x53a5, Data3: 0x4af6, Data4: [0x9a, 0x24, 0x4e, 0xcc, 0xdc, 0xbf, 0x4f, 0x91] };
#[no_mangle]
pub static IID_nsIWebProgress: GUID = GUID { Data1: 0xbd0efb3b, Data2: 0x1c81, Data3: 0x4fb0, Data4: [0xb1, 0x6d, 0x57, 0x6a, 0x2b, 0xe4, 0x8a, 0x95] };
#[no_mangle]
pub static IID_nsIWritableVariant: GUID = GUID { Data1: 0x5586a590, Data2: 0x8c82, Data3: 0x11d5, Data4: [0x90, 0xf3, 0x00, 0x10, 0xa4, 0xe7, 0x3d, 0x9a] };
#[no_mangle]
pub static IID_nsIXMLHttpRequest: GUID = GUID { Data1: 0x6f54214c, Data2: 0x7175, Data3: 0x498d, Data4: [0x9d, 0x2d, 0x04, 0x29, 0xe3, 0x8c, 0x28, 0x69] };
// ==== end INITGUID storage ====
