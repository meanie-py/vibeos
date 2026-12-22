//! msi-rust prelude — the single import surface the translated modules use.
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

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DISPID_DATABASE_OPENVIEW: i32 = 3; // clang, automation.c
pub const DISPID_DATABASE_SUMMARYINFORMATION: i32 = 2; // clang, automation.c
pub const DISPID_INSTALLER_CREATERECORD: i32 = 1; // clang, automation.c
pub const DISPID_INSTALLER_ENABLELOG: i32 = 7; // clang, automation.c
pub const DISPID_INSTALLER_ENVIRONMENT: i32 = 0xC; // clang, automation.c
pub const DISPID_INSTALLER_FILEATTRIBUTES: i32 = 0xD; // clang, automation.c
pub const DISPID_INSTALLER_FILESIZE: i32 = 0xF; // clang, automation.c
pub const DISPID_INSTALLER_FILEVERSION: i32 = 0x10; // clang, automation.c
pub const DISPID_INSTALLER_INSTALLPRODUCT: i32 = 8; // clang, automation.c
pub const DISPID_INSTALLER_LASTERRORRECORD: i32 = 0xA; // clang, automation.c
pub const DISPID_INSTALLER_OPENDATABASE: i32 = 4; // clang, automation.c
pub const DISPID_INSTALLER_OPENPACKAGE: i32 = 2; // clang, automation.c
pub const DISPID_INSTALLER_OPENPRODUCT: i32 = 3; // clang, automation.c
pub const DISPID_INSTALLER_PRODUCTINFO: i32 = 0x12; // clang, automation.c
pub const DISPID_INSTALLER_PRODUCTS: i32 = 0x23; // clang, automation.c
pub const DISPID_INSTALLER_PRODUCTSTATE: i32 = 0x11; // clang, automation.c
pub const DISPID_INSTALLER_REGISTRYVALUE: i32 = 0xB; // clang, automation.c
pub const DISPID_INSTALLER_RELATEDPRODUCTS: i32 = 0x28; // clang, automation.c
pub const DISPID_INSTALLER_SUMMARYINFORMATION: i32 = 5; // clang, automation.c
pub const DISPID_INSTALLER_UILEVEL: i32 = 6; // clang, automation.c
pub const DISPID_INSTALLER_VERSION: i32 = 9; // clang, automation.c
pub const DISPID_LIST_COUNT: i32 = 1; // clang, automation.c
pub const DISPID_LIST_ITEM: i32 = 0; // clang, automation.c
pub const DISPID_LIST__NEWENUM: i32 = 0xFFFFFFFC_u32 as i32; // clang, automation.c
pub const DISPID_RECORD_FIELDCOUNT: i32 = 0; // clang, automation.c
pub const DISPID_RECORD_INTEGERDATA: i32 = 2; // clang, automation.c
pub const DISPID_RECORD_STRINGDATA: i32 = 1; // clang, automation.c
pub const DISPID_SESSION_DATABASE: i32 = 5; // clang, automation.c
pub const DISPID_SESSION_DOACTION: i32 = 8; // clang, automation.c
pub const DISPID_SESSION_EVALUATECONDITION: i32 = 0xA; // clang, automation.c
pub const DISPID_SESSION_FEATURECURRENTSTATE: i32 = 0xD; // clang, automation.c
pub const DISPID_SESSION_FEATUREREQUESTSTATE: i32 = 0xE; // clang, automation.c
pub const DISPID_SESSION_INSTALLER: i32 = 1; // clang, automation.c
pub const DISPID_SESSION_LANGUAGE: i32 = 3; // clang, automation.c
pub const DISPID_SESSION_MESSAGE: i32 = 0xC; // clang, automation.c
pub const DISPID_SESSION_MODE: i32 = 4; // clang, automation.c
pub const DISPID_SESSION_PROPERTY: i32 = 2; // clang, automation.c
pub const DISPID_SESSION_SETINSTALLLEVEL: i32 = 0x13; // clang, automation.c
pub const DISPID_SUMMARYINFO_PROPERTY: i32 = 1; // clang, automation.c
pub const DISPID_SUMMARYINFO_PROPERTYCOUNT: i32 = 2; // clang, automation.c
pub const DISPID_VIEW_CLOSE: i32 = 4; // clang, automation.c
pub const DISPID_VIEW_EXECUTE: i32 = 1; // clang, automation.c
pub const DISPID_VIEW_FETCH: i32 = 2; // clang, automation.c
pub const DISPID_VIEW_MODIFY: i32 = 3; // clang, automation.c
pub const MSIDBOPEN_DIRECT: LPCWSTR = 0x2usize as LPCWSTR; // clang, suminfo.c
pub const MSIDBOPEN_PATCHFILE: u32 = 0x10; // clang, patch.c
pub const MSIDBOPEN_READONLY: LPCWSTR = 0x0usize as LPCWSTR; // clang, msi.c
pub const MSIDBOPEN_TRANSACT: LPCWSTR = 0x1usize as LPCWSTR; // clang, package.c
pub const STATUS_INVALID_IMAGE_WIN_64: NTSTATUS = 0xC000035A_u32 as NTSTATUS; // clang, custom.c
pub const STATUS_SUCCESS: NTSTATUS = 0; // clang, custom.c
// ==== end port facts ====

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn MSI_OpenQuery(db: *mut MSIDATABASE, view: *mut *mut MSIQUERY, fmt: LPCWSTR, ...) -> UINT;
    pub fn MSI_QueryGetRecord(db: *mut MSIDATABASE, fmt: LPCWSTR, ...) -> *mut MSIRECORD;
    pub fn msi_build_directory_name(count: DWORD, ...) -> *mut WCHAR;
}
// ==== end port variadic ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ASM_CACHE_GAC: __WIDL_fusion_generated_name_0000000C = __WIDL_fusion_generated_name_0000000C_ASM_CACHE_GAC; // island enum // gen:5f9a5d059740
pub const CANOF_PARSE_DISPLAY_NAME: __WIDL_fusion_generated_name_0000000E = __WIDL_fusion_generated_name_0000000E_CANOF_PARSE_DISPLAY_NAME; // island enum // gen:3209059ac613
pub const CLR_VERSION_MAX: clr_version = clr_version_CLR_VERSION_MAX; // island enum // gen:bda7f9c985d8
pub const CLR_VERSION_V10: clr_version = clr_version_CLR_VERSION_V10; // island enum // gen:9872db2872fa
pub const CLR_VERSION_V11: clr_version = clr_version_CLR_VERSION_V11; // island enum // gen:bccedef3d3b9
pub const CLR_VERSION_V20: clr_version = clr_version_CLR_VERSION_V20; // island enum // gen:698f77e5eb55
pub const CLR_VERSION_V40: clr_version = clr_version_CLR_VERSION_V40; // island enum // gen:7a374fd627eb
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const COINIT_MULTITHREADED: tagCOINIT = tagCOINIT_COINIT_MULTITHREADED; // island enum // gen:ebc1ee629743
pub const Database_tid: tid_t = tid_t_Database_tid; // island enum // gen:4dcaf5b86d13
pub const FOLDER_STATE_CREATED: folder_state = folder_state_FOLDER_STATE_CREATED; // island enum // gen:e275d2f7acc1
pub const FOLDER_STATE_REMOVED: folder_state = folder_state_FOLDER_STATE_REMOVED; // island enum // gen:387141d929ea
pub const FOLDER_STATE_UNINITIALIZED: folder_state = folder_state_FOLDER_STATE_UNINITIALIZED; // island enum // gen:20155949ff5d
pub const GUIDKIND_DEFAULT_SOURCE_DISP_IID: tagGUIDKIND = tagGUIDKIND_GUIDKIND_DEFAULT_SOURCE_DISP_IID; // island enum // gen:9aa83e17be59
pub const INSTALLFEATUREATTRIBUTE_DISALLOWADVERTISE: tagINSTALLFEATUREATTRIBUTE = tagINSTALLFEATUREATTRIBUTE_INSTALLFEATUREATTRIBUTE_DISALLOWADVERTISE; // island enum // gen:de2a469a1ca7
pub const INSTALLFEATUREATTRIBUTE_FAVORADVERTISE: tagINSTALLFEATUREATTRIBUTE = tagINSTALLFEATUREATTRIBUTE_INSTALLFEATUREATTRIBUTE_FAVORADVERTISE; // island enum // gen:93241b57ce53
pub const INSTALLFEATUREATTRIBUTE_FAVORLOCAL: tagINSTALLFEATUREATTRIBUTE = tagINSTALLFEATUREATTRIBUTE_INSTALLFEATUREATTRIBUTE_FAVORLOCAL; // island enum // gen:a726e41303eb
pub const INSTALLFEATUREATTRIBUTE_FAVORSOURCE: tagINSTALLFEATUREATTRIBUTE = tagINSTALLFEATUREATTRIBUTE_INSTALLFEATUREATTRIBUTE_FAVORSOURCE; // island enum // gen:b81011ad8efd
pub const INSTALLFEATUREATTRIBUTE_FOLLOWPARENT: tagINSTALLFEATUREATTRIBUTE = tagINSTALLFEATUREATTRIBUTE_INSTALLFEATUREATTRIBUTE_FOLLOWPARENT; // island enum // gen:9aeaa656b6d5
pub const INSTALLFEATUREATTRIBUTE_NOUNSUPPORTEDADVERTISE: tagINSTALLFEATUREATTRIBUTE = tagINSTALLFEATUREATTRIBUTE_INSTALLFEATUREATTRIBUTE_NOUNSUPPORTEDADVERTISE; // island enum // gen:42c0e0873f33
pub const INSTALLLEVEL_DEFAULT: tagINSTALLLEVEL = tagINSTALLLEVEL_INSTALLLEVEL_DEFAULT; // island enum // gen:651c00ab4a83
pub const INSTALLLOGATTRIBUTES_APPEND: tagINSTALLLOGATTRIBUTES = tagINSTALLLOGATTRIBUTES_INSTALLLOGATTRIBUTES_APPEND; // island enum // gen:96b0117bcadb
pub const INSTALLMESSAGE_ACTIONDATA: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_ACTIONDATA; // island enum // gen:69163f0a5369
pub const INSTALLMESSAGE_ACTIONSTART: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_ACTIONSTART; // island enum // gen:ee479890d3d0
pub const INSTALLMESSAGE_COMMONDATA: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_COMMONDATA; // island enum // gen:e9b8e0e2c9a1
pub const INSTALLMESSAGE_ERROR: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_ERROR; // island enum // gen:790a40c3e046
pub const INSTALLMESSAGE_FATALEXIT: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_FATALEXIT; // island enum // gen:615e35ca8793
pub const INSTALLMESSAGE_INFO: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_INFO; // island enum // gen:9b22a1c14399
pub const INSTALLMESSAGE_INITIALIZE: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_INITIALIZE; // island enum // gen:1aa5ba9a8106
pub const INSTALLMESSAGE_INSTALLEND: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_INSTALLEND; // island enum // gen:daee03b80b67
pub const INSTALLMESSAGE_INSTALLSTART: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_INSTALLSTART; // island enum // gen:605a23b834e2
pub const INSTALLMESSAGE_OUTOFDISKSPACE: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_OUTOFDISKSPACE; // island enum // gen:43d3a8e5ef15
pub const INSTALLMESSAGE_PROGRESS: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_PROGRESS; // island enum // gen:31f4c3d2c358
pub const INSTALLMESSAGE_SHOWDIALOG: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_SHOWDIALOG; // island enum // gen:fe9d6dc7e01e
pub const INSTALLMESSAGE_TERMINATE: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_TERMINATE; // island enum // gen:d5d3ff884d3e
pub const INSTALLMESSAGE_USER: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_USER; // island enum // gen:e9756942bf63
pub const INSTALLMESSAGE_WARNING: tagINSTALLMESSAGE = tagINSTALLMESSAGE_INSTALLMESSAGE_WARNING; // island enum // gen:4544bc3cbbbe
pub const INSTALLMODE_NODETECTION: tagINSTALLMODE = tagINSTALLMODE_INSTALLMODE_NODETECTION; // island enum // gen:3593fe071db6
pub const INSTALLSTATE_ABSENT: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_ABSENT; // island enum // gen:e54ca083e5ca
pub const INSTALLSTATE_ADVERTISED: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_ADVERTISED; // island enum // gen:e3c284b9efbd
pub const INSTALLSTATE_BADCONFIG: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_BADCONFIG; // island enum // gen:490be44309fc
pub const INSTALLSTATE_BROKEN: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_BROKEN; // island enum // gen:5ead4ac640f6
pub const INSTALLSTATE_DEFAULT: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_DEFAULT; // island enum // gen:1bf18a346953
pub const INSTALLSTATE_INVALIDARG: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_INVALIDARG; // island enum // gen:829794fab613
pub const INSTALLSTATE_LOCAL: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_LOCAL; // island enum // gen:ad8e16cb204a
pub const INSTALLSTATE_MOREDATA: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_MOREDATA; // island enum // gen:4cd9e07a6456
pub const INSTALLSTATE_NOTUSED: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_NOTUSED; // island enum // gen:d4cfa80f93d7
pub const INSTALLSTATE_SOURCE: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_SOURCE; // island enum // gen:29030fe08461
pub const INSTALLSTATE_UNKNOWN: tagINSTALLSTATE = tagINSTALLSTATE_INSTALLSTATE_UNKNOWN; // island enum // gen:105681747f4c
pub const INSTALLTYPE_NETWORK_IMAGE: tagINSTALLTYPE = tagINSTALLTYPE_INSTALLTYPE_NETWORK_IMAGE; // island enum // gen:9ddd048eb5c5
pub const INSTALLTYPE_SINGLE_INSTANCE: tagINSTALLTYPE = tagINSTALLTYPE_INSTALLTYPE_SINGLE_INSTANCE; // island enum // gen:4f35045a8835
pub const INSTALLUILEVEL_BASIC: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_BASIC; // island enum // gen:8984f37a8bac
pub const INSTALLUILEVEL_DEFAULT: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_DEFAULT; // island enum // gen:092de66464e6
pub const INSTALLUILEVEL_ENDDIALOG: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_ENDDIALOG; // island enum // gen:ccbeef278be1
pub const INSTALLUILEVEL_HIDECANCEL: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_HIDECANCEL; // island enum // gen:d02745b941d6
pub const INSTALLUILEVEL_NOCHANGE: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_NOCHANGE; // island enum // gen:8395cbbb2c0c
pub const INSTALLUILEVEL_NONE: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_NONE; // island enum // gen:81d40f47512e
pub const INSTALLUILEVEL_PROGRESSONLY: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_PROGRESSONLY; // island enum // gen:4d99b14d8591
pub const INSTALLUILEVEL_REDUCED: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_REDUCED; // island enum // gen:79d16d47c6c1
pub const INSTALLUILEVEL_SOURCERESONLY: tagINSTALLUILEVEL = tagINSTALLUILEVEL_INSTALLUILEVEL_SOURCERESONLY; // island enum // gen:828591892343
pub const Installer_tid: tid_t = tid_t_Installer_tid; // island enum // gen:8fc7a494a08d
pub const MSICODE_PATCH: tagMSICODE = tagMSICODE_MSICODE_PATCH; // island enum // gen:7039c3349df4
pub const MSICODE_PRODUCT: tagMSICODE = tagMSICODE_MSICODE_PRODUCT; // island enum // gen:8c5863f2cea8
pub const MSICOLINFO_NAMES: tagMSICOLINFO = tagMSICOLINFO_MSICOLINFO_NAMES; // island enum // gen:43282d6b6f88
pub const MSICOLINFO_TYPES: tagMSICOLINFO = tagMSICOLINFO_MSICOLINFO_TYPES; // island enum // gen:3f514ea2af95
pub const MSICONDITION_ERROR: tagMSICONDITION = tagMSICONDITION_MSICONDITION_ERROR; // island enum // gen:bf54a0740a7f
pub const MSICONDITION_FALSE: tagMSICONDITION = tagMSICONDITION_MSICONDITION_FALSE; // island enum // gen:fd7c38c7872a
pub const MSICONDITION_NONE: tagMSICONDITION = tagMSICONDITION_MSICONDITION_NONE; // island enum // gen:b4ad4acf1139
pub const MSICONDITION_TRUE: tagMSICONDITION = tagMSICONDITION_MSICONDITION_TRUE; // island enum // gen:e6733e882160
pub const MSICOSTTREE_CHILDREN: tagMSICOSTTREE = tagMSICOSTTREE_MSICOSTTREE_CHILDREN; // island enum // gen:bde07bad55da
pub const MSICOSTTREE_PARENTS: tagMSICOSTTREE = tagMSICOSTTREE_MSICOSTTREE_PARENTS; // island enum // gen:3d1379d4456e
pub const MSICOSTTREE_SELFONLY: tagMSICOSTTREE = tagMSICOSTTREE_MSICOSTTREE_SELFONLY; // island enum // gen:6e28009846d7
pub const MSIDBERROR_DUPLICATEKEY: tagMSIDBERROR = tagMSIDBERROR_MSIDBERROR_DUPLICATEKEY; // island enum // gen:df337de44d5f
pub const MSIDBERROR_FUNCTIONERROR: tagMSIDBERROR = tagMSIDBERROR_MSIDBERROR_FUNCTIONERROR; // island enum // gen:42c85e7ac522
pub const MSIDBERROR_INVALIDARG: tagMSIDBERROR = tagMSIDBERROR_MSIDBERROR_INVALIDARG; // island enum // gen:2160607c3403
pub const MSIDBERROR_MOREDATA: tagMSIDBERROR = tagMSIDBERROR_MSIDBERROR_MOREDATA; // island enum // gen:36c90c220f86
pub const MSIDBERROR_NOERROR: tagMSIDBERROR = tagMSIDBERROR_MSIDBERROR_NOERROR; // island enum // gen:be267117319c
pub const MSIDBSTATE_ERROR: tagMSIDBSTATE = tagMSIDBSTATE_MSIDBSTATE_ERROR; // island enum // gen:f0045866d040
pub const MSIDBSTATE_READ: tagMSIDBSTATE = tagMSIDBSTATE_MSIDBSTATE_READ; // island enum // gen:7713e998d37f
pub const MSIDBSTATE_WRITE: tagMSIDBSTATE = tagMSIDBSTATE_MSIDBSTATE_WRITE; // island enum // gen:0fc59a448c20
pub const MSIINSTALLCONTEXT_ALL: tagMSIINSTALLCONTEXT = tagMSIINSTALLCONTEXT_MSIINSTALLCONTEXT_ALL; // island enum // gen:c4cac9759c0a
pub const MSIINSTALLCONTEXT_MACHINE: tagMSIINSTALLCONTEXT = tagMSIINSTALLCONTEXT_MSIINSTALLCONTEXT_MACHINE; // island enum // gen:df33ad7aec31
pub const MSIINSTALLCONTEXT_NONE: tagMSIINSTALLCONTEXT = tagMSIINSTALLCONTEXT_MSIINSTALLCONTEXT_NONE; // island enum // gen:e966cb3867c0
pub const MSIINSTALLCONTEXT_USERMANAGED: tagMSIINSTALLCONTEXT = tagMSIINSTALLCONTEXT_MSIINSTALLCONTEXT_USERMANAGED; // island enum // gen:7247774a5c94
pub const MSIINSTALLCONTEXT_USERUNMANAGED: tagMSIINSTALLCONTEXT = tagMSIINSTALLCONTEXT_MSIINSTALLCONTEXT_USERUNMANAGED; // island enum // gen:edef93a25c62
pub const MSIMODIFY_ASSIGN: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_ASSIGN; // island enum // gen:0346210278e0
pub const MSIMODIFY_DELETE: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_DELETE; // island enum // gen:ac7ac34259aa
pub const MSIMODIFY_INSERT: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_INSERT; // island enum // gen:8d77d21143c2
pub const MSIMODIFY_INSERT_TEMPORARY: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_INSERT_TEMPORARY; // island enum // gen:f41d000e1b29
pub const MSIMODIFY_MERGE: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_MERGE; // island enum // gen:7e98eb66b7b6
pub const MSIMODIFY_REFRESH: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_REFRESH; // island enum // gen:1ba7d5940217
pub const MSIMODIFY_REPLACE: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_REPLACE; // island enum // gen:4007454be554
pub const MSIMODIFY_SEEK: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_SEEK; // island enum // gen:ba50f9ad8e4a
pub const MSIMODIFY_UPDATE: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_UPDATE; // island enum // gen:0005c5fecee6
pub const MSIMODIFY_VALIDATE: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_VALIDATE; // island enum // gen:e060716a8ccf
pub const MSIMODIFY_VALIDATE_DELETE: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_VALIDATE_DELETE; // island enum // gen:8b0ffc692964
pub const MSIMODIFY_VALIDATE_FIELD: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_VALIDATE_FIELD; // island enum // gen:346dbbf0d35b
pub const MSIMODIFY_VALIDATE_NEW: tagMSIMODIFY = tagMSIMODIFY_MSIMODIFY_VALIDATE_NEW; // island enum // gen:4a725b2645ed
pub const MSIPATCHSTATE_ALL: tagMSIPATCHSTATE = tagMSIPATCHSTATE_MSIPATCHSTATE_ALL; // island enum // gen:3b044aeee8b7
pub const MSIPATCHSTATE_APPLIED: tagMSIPATCHSTATE = tagMSIPATCHSTATE_MSIPATCHSTATE_APPLIED; // island enum // gen:b9724dc861a5
pub const MSIPATCHSTATE_INVALID: tagMSIPATCHSTATE = tagMSIPATCHSTATE_MSIPATCHSTATE_INVALID; // island enum // gen:91d7ca6f3d18
pub const MSIPATCHSTATE_REGISTERED: tagMSIPATCHSTATE = tagMSIPATCHSTATE_MSIPATCHSTATE_REGISTERED; // island enum // gen:d6ad91fb1229
pub const MSIPATCH_DATATYPE_PATCHFILE: tagMSIPATCHDATATYPE = tagMSIPATCHDATATYPE_MSIPATCH_DATATYPE_PATCHFILE; // island enum // gen:832825dbf430
pub const MSIPATCH_DATATYPE_XMLBLOB: tagMSIPATCHDATATYPE = tagMSIPATCHDATATYPE_MSIPATCH_DATATYPE_XMLBLOB; // island enum // gen:814555ad771c
pub const MSIPATCH_DATATYPE_XMLPATH: tagMSIPATCHDATATYPE = tagMSIPATCHDATATYPE_MSIPATCH_DATATYPE_XMLPATH; // island enum // gen:47f2481fcf39
pub const MSIRUNMODE_ADMIN: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_ADMIN; // island enum // gen:1368f1ea8025
pub const MSIRUNMODE_ADVERTISE: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_ADVERTISE; // island enum // gen:49e438d37f0f
pub const MSIRUNMODE_COMMIT: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_COMMIT; // island enum // gen:64143a2ccc14
pub const MSIRUNMODE_LOGENABLED: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_LOGENABLED; // island enum // gen:4907f4dc015f
pub const MSIRUNMODE_MAINTENANCE: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_MAINTENANCE; // island enum // gen:e2895302a981
pub const MSIRUNMODE_OPERATIONS: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_OPERATIONS; // island enum // gen:450981ed3691
pub const MSIRUNMODE_REBOOTATEND: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_REBOOTATEND; // island enum // gen:fa16c5ce4d12
pub const MSIRUNMODE_REBOOTNOW: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_REBOOTNOW; // island enum // gen:28f3614672be
pub const MSIRUNMODE_RESERVED11: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_RESERVED11; // island enum // gen:ac9dff1e558c
pub const MSIRUNMODE_RESERVED14: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_RESERVED14; // island enum // gen:e01019536e2a
pub const MSIRUNMODE_RESERVED15: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_RESERVED15; // island enum // gen:d1bb415fda54
pub const MSIRUNMODE_ROLLBACK: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_ROLLBACK; // island enum // gen:6c459ea48ed0
pub const MSIRUNMODE_ROLLBACKENABLED: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_ROLLBACKENABLED; // island enum // gen:e7da781d126a
pub const MSIRUNMODE_SCHEDULED: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_SCHEDULED; // island enum // gen:cfcecc6a9ac8
pub const MSIRUNMODE_WINDOWS9X: tagMSIRUNMODE = tagMSIRUNMODE_MSIRUNMODE_WINDOWS9X; // island enum // gen:1aeb50d3c1f3
pub const MSISOURCETYPE_MEDIA: tagMSISOURCETYPE = tagMSISOURCETYPE_MSISOURCETYPE_MEDIA; // island enum // gen:eb851a966e03
pub const MSISOURCETYPE_NETWORK: tagMSISOURCETYPE = tagMSISOURCETYPE_MSISOURCETYPE_NETWORK; // island enum // gen:0b2002a56558
pub const MSISOURCETYPE_URL: tagMSISOURCETYPE = tagMSISOURCETYPE_MSISOURCETYPE_URL; // island enum // gen:66ebda56b7e0
pub const MSITRANSFORM_ERROR_VIEWTRANSFORM: tagMSITRANSFORM_ERROR = tagMSITRANSFORM_ERROR_MSITRANSFORM_ERROR_VIEWTRANSFORM; // island enum // gen:14e65d045a7e
pub const MSITRANSFORM_VALIDATE_LANGUAGE: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_LANGUAGE; // island enum // gen:4dee27e5bbb6
pub const MSITRANSFORM_VALIDATE_MAJORVERSION: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_MAJORVERSION; // island enum // gen:fb3e37044f00
pub const MSITRANSFORM_VALIDATE_MINORVERSION: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_MINORVERSION; // island enum // gen:c4f07ad46647
pub const MSITRANSFORM_VALIDATE_PLATFORM: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_PLATFORM; // island enum // gen:8eeace415dea
pub const MSITRANSFORM_VALIDATE_PRODUCT: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_PRODUCT; // island enum // gen:e4d0a6d12d18
pub const MSITRANSFORM_VALIDATE_UPGRADECODE: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_UPGRADECODE; // island enum // gen:e757903fbe84
pub const MSITRANSFORM_VALIDATE_UPDATEVERSION: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_UPDATEVERSION; // hand: patch.rs check_transform_applicable (Wine 2d239a69); `port resolve` emits the same line but breaks the crate elsewhere (assert!/com_sys, owed)
pub const MSITRANSFORM_VALIDATE_NEWEQUALBASEVERSION: tagMSITRANSFORM_VALIDATE = tagMSITRANSFORM_VALIDATE_MSITRANSFORM_VALIDATE_NEWEQUALBASEVERSION; // hand: as UPDATEVERSION above
pub const PLATFORM_ARM64: platform = platform_PLATFORM_ARM64; // island enum // gen:79c6c2a6de8b
pub const PLATFORM_ARM: platform = platform_PLATFORM_ARM; // island enum // gen:4e9165080b4f
pub const PLATFORM_INTEL64: platform = platform_PLATFORM_INTEL64; // island enum // gen:6670e5b538ef
pub const PLATFORM_INTEL: platform = platform_PLATFORM_INTEL; // island enum // gen:99572efa779f
pub const PLATFORM_UNRECOGNIZED: platform = platform_PLATFORM_UNRECOGNIZED; // island enum // gen:ef2316bfc44f
pub const PLATFORM_X64: platform = platform_PLATFORM_X64; // island enum // gen:67fa276198a9
pub const REGKIND_REGISTER: tagREGKIND = tagREGKIND_REGKIND_REGISTER; // island enum // gen:321be1f27303
pub const REINSTALLMODE_FILEEQUALVERSION: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_FILEEQUALVERSION; // island enum // gen:14f93ab1bde2
pub const REINSTALLMODE_FILEEXACT: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_FILEEXACT; // island enum // gen:658fd2c42c04
pub const REINSTALLMODE_FILEMISSING: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_FILEMISSING; // island enum // gen:098ac5ac95e1
pub const REINSTALLMODE_FILEOLDERVERSION: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_FILEOLDERVERSION; // island enum // gen:820d04d0f986
pub const REINSTALLMODE_FILEREPLACE: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_FILEREPLACE; // island enum // gen:b8a0f71f1084
pub const REINSTALLMODE_FILEVERIFY: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_FILEVERIFY; // island enum // gen:4e6823ddf61c
pub const REINSTALLMODE_MACHINEDATA: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_MACHINEDATA; // island enum // gen:0a394006e7e8
pub const REINSTALLMODE_PACKAGE: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_PACKAGE; // island enum // gen:6bfcabb00fdf
pub const REINSTALLMODE_SHORTCUT: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_SHORTCUT; // island enum // gen:d3c4cee998db
pub const REINSTALLMODE_USERDATA: tagREINSTALLMODE = tagREINSTALLMODE_REINSTALLMODE_USERDATA; // island enum // gen:a99cbff2aaf0
pub const Record_tid: tid_t = tid_t_Record_tid; // island enum // gen:5aaa8d2f75d5
pub const SCRIPTSTATE_CLOSED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CLOSED; // island enum // gen:184f17be0d9d
pub const SCRIPTSTATE_CONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CONNECTED; // island enum // gen:1a5641009f74
pub const SCRIPTSTATE_DISCONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_DISCONNECTED; // island enum // gen:c6169c3ccf1e
pub const SCRIPTSTATE_INITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_INITIALIZED; // island enum // gen:350853ea95ad
pub const SCRIPTSTATE_STARTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_STARTED; // island enum // gen:29d0ddcfaa76
pub const SCRIPTSTATE_UNINITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_UNINITIALIZED; // island enum // gen:8f9c5b8c171c
pub const SCRIPT_COMMIT: script = script_SCRIPT_COMMIT; // island enum // gen:1464e7bff7f5
pub const SCRIPT_INSTALL: script = script_SCRIPT_INSTALL; // island enum // gen:df9f808e531a
pub const SCRIPT_MAX: script = script_SCRIPT_MAX; // island enum // gen:fdad6d64aac5
pub const SCRIPT_NONE: script = script_SCRIPT_NONE; // island enum // gen:135b9bb62f8a
pub const SCRIPT_ROLLBACK: script = script_SCRIPT_ROLLBACK; // island enum // gen:5752b1421cea
pub const SC_STATUS_PROCESS_INFO: _SC_STATUS_TYPE = _SC_STATUS_TYPE_SC_STATUS_PROCESS_INFO; // island enum // gen:4599b9613b11
pub const STATFLAG_NONAME: tagSTATFLAG = tagSTATFLAG_STATFLAG_NONAME; // island enum // gen:59d11b33bab1
pub const STGTY_STORAGE: tagSTGTY = tagSTGTY_STGTY_STORAGE; // island enum // gen:51e90c84010e
pub const STGTY_STREAM: tagSTGTY = tagSTGTY_STGTY_STREAM; // island enum // gen:1482e1c27697
pub const STREAM_SEEK_END: tagSTREAM_SEEK = tagSTREAM_SEEK_STREAM_SEEK_END; // island enum // gen:3e0fe9a07122
pub const STREAM_SEEK_SET: tagSTREAM_SEEK = tagSTREAM_SEEK_STREAM_SEEK_SET; // island enum // gen:81c4d98412a0
#[repr(C)]
pub struct STARTUPINFOEXW { pub StartupInfo: STARTUPINFOW, pub lpAttributeList: *mut ::core::ffi::c_void } // hand: winbase.h, for custom.rs (Wine a1e2ee08)
pub const PROC_THREAD_ATTRIBUTE_MACHINE_TYPE: usize = 25 | 0x0002_0000; // hand: ProcThreadAttributeMachineType | PROC_THREAD_ATTRIBUTE_INPUT (winbase.h)
pub const SYS_WIN32: tagSYSKIND = tagSYSKIND_SYS_WIN32; // hand: action.rs's !_WIN64 arm, which amd64-only resolve never saw
pub const SYS_WIN64: tagSYSKIND = tagSYSKIND_SYS_WIN64; // island enum // gen:71f2d5282877
pub const Session_tid: tid_t = tid_t_Session_tid; // island enum // gen:e7e97f52742f
pub const StringList_tid: tid_t = tid_t_StringList_tid; // island enum // gen:bfab10a8b5a5
pub const SummaryInfo_tid: tid_t = tid_t_SummaryInfo_tid; // island enum // gen:69cc650cb89a
pub const TK_ADD: sql_tokentype = sql_tokentype_TK_ADD; // island enum // gen:f2e428195d86
pub const TK_ALTER: sql_tokentype = sql_tokentype_TK_ALTER; // island enum // gen:a883960482c2
pub const TK_AND: sql_tokentype = sql_tokentype_TK_AND; // island enum // gen:2a0328fc73ba
pub const TK_BY: sql_tokentype = sql_tokentype_TK_BY; // island enum // gen:49bd9ff9b419
pub const TK_CHAR: sql_tokentype = sql_tokentype_TK_CHAR; // island enum // gen:a6fe1a4a286f
pub const TK_COMMA: sql_tokentype = sql_tokentype_TK_COMMA; // island enum // gen:f431e5ec1b37
pub const TK_CREATE: sql_tokentype = sql_tokentype_TK_CREATE; // island enum // gen:7ad6b0fa7d66
pub const TK_DELETE: sql_tokentype = sql_tokentype_TK_DELETE; // island enum // gen:9054f62e1c81
pub const TK_DISTINCT: sql_tokentype = sql_tokentype_TK_DISTINCT; // island enum // gen:38bed7680431
pub const TK_DOT: sql_tokentype = sql_tokentype_TK_DOT; // island enum // gen:8e04635d36b8
pub const TK_DROP: sql_tokentype = sql_tokentype_TK_DROP; // island enum // gen:32aed427c84b
pub const TK_EQ: sql_tokentype = sql_tokentype_TK_EQ; // island enum // gen:302b1afa1b4e
pub const TK_FREE: sql_tokentype = sql_tokentype_TK_FREE; // island enum // gen:4c440c5b50ba
pub const TK_FROM: sql_tokentype = sql_tokentype_TK_FROM; // island enum // gen:108a3ae7df2a
pub const TK_GE: sql_tokentype = sql_tokentype_TK_GE; // island enum // gen:0f3b510f9cd2
pub const TK_GT: sql_tokentype = sql_tokentype_TK_GT; // island enum // gen:df47f6acf048
pub const TK_HOLD: sql_tokentype = sql_tokentype_TK_HOLD; // island enum // gen:33ca6b695c6a
pub const TK_ID: sql_tokentype = sql_tokentype_TK_ID; // island enum // gen:4e27087e1b4d
pub const TK_ILLEGAL: sql_tokentype = sql_tokentype_TK_ILLEGAL; // island enum // gen:ada1870bc053
pub const TK_INSERT: sql_tokentype = sql_tokentype_TK_INSERT; // island enum // gen:f3b995454a81
pub const TK_INT: sql_tokentype = sql_tokentype_TK_INT; // island enum // gen:4c0630d41a54
pub const TK_INTEGER: sql_tokentype = sql_tokentype_TK_INTEGER; // island enum // gen:d5d32b2adde1
pub const TK_INTO: sql_tokentype = sql_tokentype_TK_INTO; // island enum // gen:7c5e5f869cf2
pub const TK_IS: sql_tokentype = sql_tokentype_TK_IS; // island enum // gen:bbce04631d1e
pub const TK_KEY: sql_tokentype = sql_tokentype_TK_KEY; // island enum // gen:57385fe17fe8
pub const TK_LE: sql_tokentype = sql_tokentype_TK_LE; // island enum // gen:eb78590134e3
pub const TK_LIKE: sql_tokentype = sql_tokentype_TK_LIKE; // island enum // gen:19bf32c4634d
pub const TK_LOCALIZABLE: sql_tokentype = sql_tokentype_TK_LOCALIZABLE; // island enum // gen:5dad58d8bbec
pub const TK_LONG: sql_tokentype = sql_tokentype_TK_LONG; // island enum // gen:143c78656ea2
pub const TK_LONGCHAR: sql_tokentype = sql_tokentype_TK_LONGCHAR; // island enum // gen:bc4f3ba46d3c
pub const TK_LP: sql_tokentype = sql_tokentype_TK_LP; // island enum // gen:a0473dcd85c2
pub const TK_LT: sql_tokentype = sql_tokentype_TK_LT; // island enum // gen:a687c2b016ec
pub const TK_MINUS: sql_tokentype = sql_tokentype_TK_MINUS; // island enum // gen:08f2b49c0f86
pub const TK_NE: sql_tokentype = sql_tokentype_TK_NE; // island enum // gen:5461749aa9d8
pub const TK_NOT: sql_tokentype = sql_tokentype_TK_NOT; // island enum // gen:c88c79a3482b
pub const TK_NULL: sql_tokentype = sql_tokentype_TK_NULL; // island enum // gen:ddb3d5b25f7c
pub const TK_OBJECT: sql_tokentype = sql_tokentype_TK_OBJECT; // island enum // gen:d240803ad054
pub const TK_OR: sql_tokentype = sql_tokentype_TK_OR; // island enum // gen:8aa172edb6ef
pub const TK_ORDER: sql_tokentype = sql_tokentype_TK_ORDER; // island enum // gen:91b642060810
pub const TK_PRIMARY: sql_tokentype = sql_tokentype_TK_PRIMARY; // island enum // gen:d8011c790429
pub const TK_RP: sql_tokentype = sql_tokentype_TK_RP; // island enum // gen:edbc49f90298
pub const TK_SELECT: sql_tokentype = sql_tokentype_TK_SELECT; // island enum // gen:98a37ebd9c7c
pub const TK_SET: sql_tokentype = sql_tokentype_TK_SET; // island enum // gen:1a8e9ac49ca4
pub const TK_SHORT: sql_tokentype = sql_tokentype_TK_SHORT; // island enum // gen:59f3949fda1c
pub const TK_SPACE: sql_tokentype = sql_tokentype_TK_SPACE; // island enum // gen:1ee2314cebe7
pub const TK_STAR: sql_tokentype = sql_tokentype_TK_STAR; // island enum // gen:cc4b68c70bf4
pub const TK_STRING: sql_tokentype = sql_tokentype_TK_STRING; // island enum // gen:fb0365efb1e0
pub const TK_TABLE: sql_tokentype = sql_tokentype_TK_TABLE; // island enum // gen:dd6d1db25c6c
pub const TK_TEMPORARY: sql_tokentype = sql_tokentype_TK_TEMPORARY; // island enum // gen:105337fd82b7
pub const TK_UPDATE: sql_tokentype = sql_tokentype_TK_UPDATE; // island enum // gen:c53006328d62
pub const TK_VALUES: sql_tokentype = sql_tokentype_TK_VALUES; // island enum // gen:bcf02d96db15
pub const TK_WHERE: sql_tokentype = sql_tokentype_TK_WHERE; // island enum // gen:0beee6d19dcc
pub const TK_WILDCARD: sql_tokentype = sql_tokentype_TK_WILDCARD; // island enum // gen:0bf6f60b4afb
pub const URLIS_URL: URLIS = URLIS_URLIS_URL; // island enum // gen:53f439c0c817
pub const USERINFOSTATE_ABSENT: tagUSERINFOSTATE = tagUSERINFOSTATE_USERINFOSTATE_ABSENT; // island enum // gen:c1b2189c6bdd
pub const USERINFOSTATE_INVALIDARG: tagUSERINFOSTATE = tagUSERINFOSTATE_USERINFOSTATE_INVALIDARG; // island enum // gen:c232538e8654
pub const USERINFOSTATE_MOREDATA: tagUSERINFOSTATE = tagUSERINFOSTATE_USERINFOSTATE_MOREDATA; // island enum // gen:bda8ef8f09a6
pub const USERINFOSTATE_PRESENT: tagUSERINFOSTATE = tagUSERINFOSTATE_USERINFOSTATE_PRESENT; // island enum // gen:ebbc07dd635a
pub const USERINFOSTATE_UNKNOWN: tagUSERINFOSTATE = tagUSERINFOSTATE_USERINFOSTATE_UNKNOWN; // island enum // gen:74e80f63a065
pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum // gen:c4d7afe1136c
pub const VT_BSTR: VARENUM = VARENUM_VT_BSTR; // island enum // gen:a461f7adde45
pub const VT_DATE: VARENUM = VARENUM_VT_DATE; // island enum // gen:8d037b28ccdb
pub const VT_DISPATCH: VARENUM = VARENUM_VT_DISPATCH; // island enum // gen:7be29f2c4786
pub const VT_EMPTY: VARENUM = VARENUM_VT_EMPTY; // island enum // gen:0c7d1552c581
pub const VT_FILETIME: VARENUM = VARENUM_VT_FILETIME; // island enum // gen:2166ce7ac299
pub const VT_I2: VARENUM = VARENUM_VT_I2; // island enum // gen:010912d91b32
pub const VT_I4: VARENUM = VARENUM_VT_I4; // island enum // gen:325d4c78ebc7
pub const VT_LPSTR: VARENUM = VARENUM_VT_LPSTR; // island enum // gen:647f31ed059f
pub const VT_UNKNOWN: VARENUM = VARENUM_VT_UNKNOWN; // island enum // gen:b467b4210365
pub const View_tid: tid_t = tid_t_View_tid; // island enum // gen:b4428167f86f
pub const __WINE_DBCL_TRACE: __wine_debug_class = __wine_debug_class___WINE_DBCL_TRACE; // island enum // gen:344450ff492f
pub const fdintCLOSE_FILE_INFO: FDINOTIFICATIONTYPE = FDINOTIFICATIONTYPE_fdintCLOSE_FILE_INFO; // island enum // gen:3a0b03bfad27
pub const fdintCOPY_FILE: FDINOTIFICATIONTYPE = FDINOTIFICATIONTYPE_fdintCOPY_FILE; // island enum // gen:edb8250eebe1
pub const fdintNEXT_CABINET: FDINOTIFICATIONTYPE = FDINOTIFICATIONTYPE_fdintNEXT_CABINET; // island enum // gen:8eb3c2c12106
pub const fdintPARTIAL_FILE: FDINOTIFICATIONTYPE = FDINOTIFICATIONTYPE_fdintPARTIAL_FILE; // island enum // gen:8a71be77f698
pub const msidbComponentAttributesNeverOverwrite: msidbComponentAttributes = msidbComponentAttributes_msidbComponentAttributesNeverOverwrite; // island enum // gen:2c65a35f988e
pub const msidbComponentAttributesODBCDataSource: msidbComponentAttributes = msidbComponentAttributes_msidbComponentAttributesODBCDataSource; // island enum // gen:dfa116070813
pub const msidbComponentAttributesOptional: msidbComponentAttributes = msidbComponentAttributes_msidbComponentAttributesOptional; // island enum // gen:4121cda58331
pub const msidbComponentAttributesRegistryKeyPath: msidbComponentAttributes = msidbComponentAttributes_msidbComponentAttributesRegistryKeyPath; // island enum // gen:1938618924e0
pub const msidbComponentAttributesSharedDllRefCount: msidbComponentAttributes = msidbComponentAttributes_msidbComponentAttributesSharedDllRefCount; // island enum // gen:590ff0626c47
pub const msidbComponentAttributesSourceOnly: msidbComponentAttributes = msidbComponentAttributes_msidbComponentAttributesSourceOnly; // island enum // gen:1fe30a3404c4
pub const msidbControlAttributesBitmap: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesBitmap; // island enum // gen:ca118d0b84b5
pub const msidbControlAttributesComboList: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesComboList; // island enum // gen:8259255f8a0b
pub const msidbControlAttributesEnabled: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesEnabled; // island enum // gen:0d7280182f8b
pub const msidbControlAttributesFixedSize: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesFixedSize; // island enum // gen:426188df8480
pub const msidbControlAttributesHasBorder: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesHasBorder; // island enum // gen:5c52e443ee05
pub const msidbControlAttributesIcon: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesIcon; // island enum // gen:866651a0f877
pub const msidbControlAttributesIconSize16: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesIconSize16; // island enum // gen:3c3871e8afb8
pub const msidbControlAttributesIconSize32: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesIconSize32; // island enum // gen:1dd862716af8
pub const msidbControlAttributesIndirect: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesIndirect; // island enum // gen:b32a440800fd
pub const msidbControlAttributesProgress95: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesProgress95; // island enum // gen:36bca693b8b6
pub const msidbControlAttributesSorted: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesSorted; // island enum // gen:6f971c5ccc27
pub const msidbControlAttributesSunken: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesSunken; // island enum // gen:a093d3d7797f
pub const msidbControlAttributesTransparent: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesTransparent; // island enum // gen:3a580059a3ae
pub const msidbControlAttributesVisible: msidbControlAttributes = msidbControlAttributes_msidbControlAttributesVisible; // island enum // gen:287cd123d7d4
pub const msidbCustomActionTypeClientRepeat: msidbCustomActionType = msidbCustomActionType_msidbCustomActionTypeClientRepeat; // island enum // gen:b3c50f01d0d9
pub const msidbCustomActionTypeCommit: msidbCustomActionType = msidbCustomActionType_msidbCustomActionTypeCommit; // island enum // gen:e03f5809f29b
pub const msidbCustomActionTypeFirstSequence: msidbCustomActionType = msidbCustomActionType_msidbCustomActionTypeFirstSequence; // island enum // gen:c0e743379db4
pub const msidbCustomActionTypeOncePerProcess: msidbCustomActionType = msidbCustomActionType_msidbCustomActionTypeOncePerProcess; // island enum // gen:a87f777212ac
pub const msidbCustomActionTypeRollback: msidbCustomActionType = msidbCustomActionType_msidbCustomActionTypeRollback; // island enum // gen:61fcfa67b6c7
pub const msidbDialogAttributesMinimize: msidbDialogAttributes = msidbDialogAttributes_msidbDialogAttributesMinimize; // island enum // gen:fbe91f3cafab
pub const msidbDialogAttributesModal: msidbDialogAttributes = msidbDialogAttributes_msidbDialogAttributesModal; // island enum // gen:d3bc6923d876
pub const msidbDialogAttributesVisible: msidbDialogAttributes = msidbDialogAttributes_msidbDialogAttributesVisible; // island enum // gen:7b563e72de13
pub const msidbFileAttributesPatchAdded: msidbFileAttributes = msidbFileAttributes_msidbFileAttributesPatchAdded; // island enum // gen:0a3c8ac51bf6
pub const msidbLocatorTypeDirectory: msidbLocatorType = msidbLocatorType_msidbLocatorTypeDirectory; // island enum // gen:05865fcb37e5
pub const msidbLocatorTypeFileName: msidbLocatorType = msidbLocatorType_msidbLocatorTypeFileName; // island enum // gen:98877ed8f486
pub const msidbLocatorTypeRawValue: msidbLocatorType = msidbLocatorType_msidbLocatorTypeRawValue; // island enum // gen:ca1b6fa97bfc
pub const msidbPatchAttributesNonVital: msidbPatchAttributes = msidbPatchAttributes_msidbPatchAttributesNonVital; // island enum // gen:db854f6b9fec
pub const msidbRemoveFileInstallModeOnBoth: msidbRemoveFileInstallMode = msidbRemoveFileInstallMode_msidbRemoveFileInstallModeOnBoth; // island enum // gen:de1d1e0758b0
pub const msidbRemoveFileInstallModeOnInstall: msidbRemoveFileInstallMode = msidbRemoveFileInstallMode_msidbRemoveFileInstallModeOnInstall; // island enum // gen:987350918e93
pub const msidbRemoveFileInstallModeOnRemove: msidbRemoveFileInstallMode = msidbRemoveFileInstallMode_msidbRemoveFileInstallModeOnRemove; // island enum // gen:e595df8c5f9c
pub const msidbServiceControlEventStop: msidbServiceControlEvent = msidbServiceControlEvent_msidbServiceControlEventStop; // island enum // gen:0c6280e5735c
pub const msidbServiceControlEventUninstallStop: msidbServiceControlEvent = msidbServiceControlEvent_msidbServiceControlEventUninstallStop; // island enum // gen:e27f47facf2e
pub const msidbSumInfoSourceTypeSFN: msidbSumInfoSourceType = msidbSumInfoSourceType_msidbSumInfoSourceTypeSFN; // island enum // gen:7e584c7fd839
pub const msidbTextStyleStyleBitsBold: msidbTextStyleStyleBits = msidbTextStyleStyleBits_msidbTextStyleStyleBitsBold; // island enum // gen:04ae29e9e9b9
pub const msidbTextStyleStyleBitsItalic: msidbTextStyleStyleBits = msidbTextStyleStyleBits_msidbTextStyleStyleBitsItalic; // island enum // gen:c15c91d1cbab
pub const msidbTextStyleStyleBitsStrike: msidbTextStyleStyleBits = msidbTextStyleStyleBits_msidbTextStyleStyleBitsStrike; // island enum // gen:ef68db9c269e
pub const msidbTextStyleStyleBitsUnderline: msidbTextStyleStyleBits = msidbTextStyleStyleBits_msidbTextStyleStyleBitsUnderline; // island enum // gen:8676121f682f
pub const msidbUpgradeAttributesMigrateFeatures: msidbUpgradeAttributes = msidbUpgradeAttributes_msidbUpgradeAttributesMigrateFeatures; // island enum // gen:3b1ce2a2f70b
pub const msidbUpgradeAttributesVersionMaxInclusive: msidbUpgradeAttributes = msidbUpgradeAttributes_msidbUpgradeAttributesVersionMaxInclusive; // island enum // gen:2f865a9f0df6
pub const msidbUpgradeAttributesVersionMinInclusive: msidbUpgradeAttributes = msidbUpgradeAttributes_msidbUpgradeAttributesVersionMinInclusive; // island enum // gen:14baaccd4b93
pub const msifs_hashmatch: _msi_file_state = _msi_file_state_msifs_hashmatch; // island enum // gen:f05c80fe6932
pub const msifs_installed: _msi_file_state = _msi_file_state_msifs_installed; // island enum // gen:bd47a48f95c6
pub const msifs_invalid: _msi_file_state = _msi_file_state_msifs_invalid; // island enum // gen:d436f1009e40
pub const msifs_missing: _msi_file_state = _msi_file_state_msifs_missing; // island enum // gen:8efdfa5d484e
pub const msifs_overwrite: _msi_file_state = _msi_file_state_msifs_overwrite; // island enum // gen:5f9b0fb0444a
pub const msifs_present: _msi_file_state = _msi_file_state_msifs_present; // island enum // gen:e0e8334782f0
pub const msifs_skipped: _msi_file_state = _msi_file_state_msifs_skipped; // island enum // gen:4663d157594b
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn FDICopy( arg1: *mut ::core::ffi::c_void, arg2: *mut ::core::ffi::c_char, arg3: *mut ::core::ffi::c_char, arg4: ::core::ffi::c_int, arg5: PFNFDINOTIFY, arg6: PFNFDIDECRYPT, pvUser: *mut ::core::ffi::c_void, ) -> BOOL; // cabview-rust/src/types_i386.rs // gen:a139adeda8a7
    pub fn FDICreate( arg1: PFNALLOC, arg2: PFNFREE, arg3: PFNOPEN, arg4: PFNREAD, arg5: PFNWRITE, arg6: PFNCLOSE, arg7: PFNSEEK, arg8: ::core::ffi::c_int, arg9: PERF, ) -> HFDI; // cabview-rust/src/types_i386.rs // gen:27c867faf115
    pub fn FDIDestroy(arg1: *mut ::core::ffi::c_void) -> BOOL; // cabview-rust/src/types_i386.rs // gen:fd634639388b
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn _snwprintf(buf: *mut u16, count: usize, format: *const u16, ...) -> c_int; // browser-rust/src/prelude.rs // gen:209f4d1c4b82
    pub fn _wtoi(s: *const u16) -> i32; // chcp-rust/src/prelude.rs // gen:5780a4605643
    pub fn bsearch( key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>, ) -> *mut c_void; // evr-rust/src/prelude.rs // gen:e735ea7b3337
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn qsort(base: *mut c_void, num: usize, width: usize, comp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>); // cmd-rust/src/prelude.rs // gen:038a9bc4bb3d
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
    pub fn towupper(c: wint_t) -> wint_t; // at-rust/src/prelude.rs // gen:5ec8b0002df2
    pub fn wcscat(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:587742793a2c
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcsdup(s: *const u16) -> *mut u16; // mf-rust/src/prelude.rs // gen:ed586c0aebe1
    pub fn wcsicmp(a: *const u16, b: *const u16) -> c_int; // browser-rust/src/prelude.rs // gen:d9102022f7d3
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcsncmp(a: *const u16, b: *const u16, n: usize) -> c_int; // apphelp-rust/src/prelude.rs // gen:12a747e973fa
    pub fn wcsnicmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> c_int; // crt-shared-rust/src/prelude.rs // gen:1a5324f4d6fe
    pub fn wcsstr(haystack: LPCWSTR, needle: LPCWSTR) -> LPWSTR; // appwiz-rust/src/prelude.rs // gen:27e3f6f3f416
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wcsupr(_Str: *mut wchar_t) -> *mut wchar_t; // wbemprox-rust/src/prelude.rs // gen:06c4d646ac3c
    pub fn wsprintfA(arg1: LPSTR, arg2: LPCSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6bfc374dbdc8
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn AdjustWindowRect(arg1: LPRECT, arg2: DWORD, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1fddd0365425
    pub fn AppendMenuA(arg1: HMENU, arg2: UINT, arg3: UINT_PTR, arg4: LPCSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d7d992c09481
    pub fn ApphelpCheckRunAppEx(FileHandle: HANDLE, Unk1: PVOID, Unk2: PVOID, ApplicationName: PCWSTR, Environment: PVOID, ExeType: USHORT, Reason: PULONG, SdbQueryAppCompatData: *mut PVOID, SdbQueryAppCompatDataSize: PULONG, SxsData: *mut PVOID, SxsDataSize: PULONG, FusionFlags: PULONG, SomeFlag1: PULONG64, SomeFlag2: PULONG,) -> BOOL; // apphelp-rust/src/apphelp/apphelp.rs // gen:6ba16d673d7f
    pub fn BindImage(ImageName: PCSTR, DllPath: PCSTR, SymbolPath: PCSTR,) -> BOOL; // imagehlp-rust/src/imagehlp/modify.rs // gen:52cdb5dac576
    pub fn CLSIDFromProgID(progid: LPCOLESTR, riid: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7325bee7cc77
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CallWindowProcW( arg1: WNDPROC, arg2: HWND, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:e20f8c580dce
    pub fn CertDuplicateCertificateContext(pCertContext: PCCERT_CONTEXT) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:d94e1bef0026
    pub fn ChangeServiceConfig2W(arg1: SC_HANDLE, arg2: DWORD, arg3: LPVOID) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:96882f2cd435
    pub fn CharUpperW(arg1: LPWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:cc3f6c88a241
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CloseServiceHandle(arg1: SC_HANDLE) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:6e654d4a374c
    pub fn CoCreateGuid(pguid: *mut GUID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:a67315aa927e
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoInitialize(lpReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d94f033775ad
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn ConnectNamedPipe(arg1: HANDLE, arg2: LPOVERLAPPED) -> BOOL; // aclui-rust/src/types_i386.rs // gen:91789f1afd2b
    pub fn ControlService(arg1: SC_HANDLE, arg2: DWORD, arg3: LPSERVICE_STATUS) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:788d16b8acec
    pub fn ConvertSidToStringSidW(arg1: PSID, arg2: *mut LPWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:35cc22b041d1
    pub fn CopyFileW( lpExistingFileName: LPCWSTR, lpNewFileName: LPCWSTR, bFailIfExists: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7c1b132336eb
    pub fn CreateAssemblyCache(obj: *mut *mut IAssemblyCache, reserved: DWORD,) -> HRESULT; // sxs-rust/src/sxs/cache.rs // gen:047a64dd406d
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: INT, cy: INT) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:5b439b6d8159
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateDirectoryW( lpPathName: LPCWSTR, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24e1a381207a
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn CreateILockBytesOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, pplkbyt: *mut LPLOCKBYTES, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:955490a5e3c7
    pub fn CreateNamedPipeW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: DWORD, arg7: DWORD, arg8: LPSECURITY_ATTRIBUTES, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:2d28175cc822
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn CreateProcessAsUserW( arg1: HANDLE, arg2: LPCWSTR, arg3: LPWSTR, arg4: LPSECURITY_ATTRIBUTES, arg5: LPSECURITY_ATTRIBUTES, arg6: BOOL, arg7: DWORD, arg8: PVOID, arg9: LPCWSTR, arg10: LPSTARTUPINFOW, arg11: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0c86a34ed4d
    pub fn CreateProcessW( arg1: LPCWSTR, arg2: LPWSTR, arg3: LPSECURITY_ATTRIBUTES, arg4: LPSECURITY_ATTRIBUTES, arg5: BOOL, arg6: DWORD, arg7: PVOID, arg8: LPCWSTR, arg9: LPSTARTUPINFOW, arg10: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fd1fce13f31c
    pub fn CreateServiceW( arg1: SC_HANDLE, arg2: LPCWSTR, arg3: LPCWSTR, arg4: DWORD, arg5: DWORD, arg6: DWORD, arg7: DWORD, arg8: LPCWSTR, arg9: LPCWSTR, arg10: PDWORD, arg11: LPCWSTR, arg12: LPCWSTR, arg13: LPCWSTR, ) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:25c09a3632f5
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DebugBreak(); // aclui-rust/src/types_i386.rs // gen:f423611c3e66
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteFileW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:da3ff769de8e
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DeleteService(arg1: SC_HANDLE) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:f838716d02b5
    pub fn DestroyIcon(arg1: HICON) -> BOOL; // aclui-rust/src/types_i386.rs // gen:958585eb5152
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispGetParam( arg1: *mut DISPPARAMS, arg2: UINT, arg3: ::core::ffi::c_ushort, arg4: *mut VARIANT, arg5: *mut UINT, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:209f4348ad3a
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn DosDateTimeToFileTime(arg1: WORD, arg2: WORD, arg3: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:580fa0325cb5
    pub fn DuplicateHandle( arg1: HANDLE, arg2: HANDLE, arg3: HANDLE, arg4: PHANDLE, arg5: DWORD, arg6: BOOL, arg7: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:adcab531758b
    pub fn EnableWindow(arg1: HWND, arg2: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8d3790002bb6
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EnumChildWindows(arg1: HWND, arg2: WNDENUMPROC, arg3: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:15c6f8ba6002
    pub fn EnumDependentServicesW( hService: SC_HANDLE, dwServiceState: DWORD, lpServices: LPENUM_SERVICE_STATUSW, cbBufSize: DWORD, pcbBytesNeeded: LPDWORD, lpServicesReturned: LPDWORD, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:29133e62f058
    pub fn EnumResourceNamesW( arg1: HMODULE, arg2: LPCWSTR, arg3: ENUMRESNAMEPROCW, arg4: LONG_PTR, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:dfb464c6713a
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FileTimeToLocalFileTime(arg1: *const FILETIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a287c77c8b41
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn FindResourceExW(arg1: HINSTANCE, arg2: LPCWSTR, arg3: LPCWSTR, arg4: WORD) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:a66b6dd4f8c2
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetComputerNameW(lpBuffer: LPWSTR, nSize: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e1c183be5b2a
    pub fn GetCurrentDirectoryW(arg1: DWORD, arg2: LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:843f2810e1a0
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDateFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:e5a81696b92f
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetDiskFreeSpaceExW( arg1: LPCWSTR, arg2: PULARGE_INTEGER, arg3: PULARGE_INTEGER, arg4: PULARGE_INTEGER, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:97f360d11314
    pub fn GetDriveTypeW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:94e1e8f87ab0
    pub fn GetEnvironmentVariableW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:320968944414
    pub fn GetExitCodeProcess(arg1: HANDLE, arg2: PDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9879f9442dc5
    pub fn GetExitCodeThread(arg1: HANDLE, arg2: PDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d154c6afd001
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetFileVersionInfoSizeW(arg1: LPCWSTR, arg2: PDWORD) -> DWORD; // devmgr-rust/src/types_i386.rs // gen:8fce872bc005
    pub fn GetFileVersionInfoW(arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: PVOID) -> BOOL; // devmgr-rust/src/types_i386.rs // gen:8e99df02daed
    pub fn GetFocus() -> HWND; // aclui-rust/src/types_i386.rs // gen:000a8244204a
    pub fn GetFullPathNameW(arg1: LPCWSTR, arg2: DWORD, arg3: LPWSTR, arg4: *mut LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:496f60eb8c23
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLocalTime(arg1: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:12c71e2e89e2
    pub fn GetLogicalDriveStringsW(arg1: DWORD, arg2: LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8587bb349b5a
    pub fn GetLogicalDrives() -> DWORD; // aclui-rust/src/types_i386.rs // gen:368b62fffa79
    pub fn GetNativeSystemInfo(arg1: LPSYSTEM_INFO); // aclui-rust/src/types_i386.rs // gen:b26ce9df5d2e
    pub fn GetNextDlgTabItem(arg1: HWND, arg2: HWND, arg3: BOOL) -> HWND; // aclui-rust/src/types_i386.rs // gen:5df3aa43f9c9
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetPrivateProfileStringW( lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpDefault: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, lpFileName: LPCWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e751495e0765
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:cfdf49a723d0
    pub fn GetServiceDisplayNameW( hSCManager: SC_HANDLE, lpServiceName: LPCWSTR, lpDisplayName: LPWSTR, lpcchBuffer: LPDWORD, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:8fbe7f775d82
    pub fn GetShortPathNameW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:87afe7a3e216
    pub fn GetStockObject(arg1: ::core::ffi::c_int) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:8772d4db357e
    pub fn GetSystemDefaultLangID() -> LANGID; // desk-rust/src/types_i386.rs // gen:8f5f3baecf12
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetSystemWow64DirectoryW(lpBuffer: LPWSTR, uSize: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:017dbfe25834
    pub fn GetTempFileNameW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: UINT, arg4: LPWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:8301f5dedab4
    pub fn GetTempPathW(arg1: DWORD, arg2: LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:f4e2a5f33faa
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetTickCount64() -> ULONGLONG; // shell32-rust/src/island_i386.rs // gen:782015570092
    pub fn GetTimeFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:86df0163d090
    pub fn GetTokenInformation( arg1: HANDLE, arg2: TOKEN_INFORMATION_CLASS, arg3: PVOID, arg4: DWORD, arg5: PDWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b5f5325287e0
    pub fn GetUserDefaultLangID() -> LANGID; // desk-rust/src/types_i386.rs // gen:1971fa04c5c7
    pub fn GetUserNameW(lpBuffer: LPWSTR, pcbBuffer: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1e2aae1e0aa2
    pub fn GetVersion() -> DWORD; // aclui-rust/src/types_i386.rs // gen:4652a0b3e9c8
    pub fn GetVolumeInformationW( arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD, arg4: PDWORD, arg5: PDWORD, arg6: PDWORD, arg7: LPWSTR, arg8: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8adf48b45860
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:26465c0666ad
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn GlobalMemoryStatusEx(arg1: LPMEMORYSTATUSEX) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8cb4f652cb9e
    pub fn I_RpcExceptionFilter(ExceptionCode: u32) -> c_int; // ole32-rust/src/user32.rs // gen:119afefb895a
    pub fn ImageList_Add( himl: HIMAGELIST, hbmImage: HBITMAP, hbmMask: HBITMAP, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:ad2ca87c0183
    pub fn ImageList_Create( cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, flags: UINT, cInitial: ::core::ffi::c_int, cGrow: ::core::ffi::c_int, ) -> HIMAGELIST; // aclui-rust/src/types_i386.rs // gen:df417a9da654
    pub fn ImageList_Destroy(himl: HIMAGELIST) -> BOOL; // aclui-rust/src/types_i386.rs // gen:70aa3175c1d5
    pub fn InvalidateRect(arg1: HWND, arg2: LPCRECT, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:614a217ea4ab
    pub fn IsDialogMessageW(arg1: HWND, arg2: LPMSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6f42c35eec82
    pub fn IsValidCodePage(arg1: UINT) -> BOOL; // desk-rust/src/types_i386.rs // gen:e8a32f7ae3a7
    pub fn IsValidLocale(arg1: LCID, arg2: DWORD) -> BOOL; // desk-rust/src/types_i386.rs // gen:da6ddf7bf167
    pub fn IsWow64Process(arg1: HANDLE, arg2: PBOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6144d25fd435
    pub fn IsWow64Process2(process: HANDLE, process_machine: *mut USHORT, native_machine: *mut USHORT) -> BOOL; // hand: custom.rs custom_start_server (Wine a1e2ee08)
    pub fn InitializeProcThreadAttributeList(list: *mut ::core::ffi::c_void, count: DWORD, flags: DWORD, size: *mut SIZE_T) -> BOOL; // hand: as IsWow64Process2
    pub fn UpdateProcThreadAttribute(list: *mut ::core::ffi::c_void, flags: DWORD, attribute: usize, value: *mut ::core::ffi::c_void, size: SIZE_T, previous: *mut ::core::ffi::c_void, return_size: *mut SIZE_T) -> BOOL; // hand: as IsWow64Process2
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:acaecfe97ea7
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:b8f760afa374
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LoadTypeLib(arg1: *const OLECHAR, arg2: *mut *mut ITypeLib) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:15ed9c22a714
    pub fn LoadTypeLibEx(arg1: LPCOLESTR, arg2: REGKIND, arg3: *mut *mut ITypeLib) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:1171548468b3
    pub fn LocalFileTimeToFileTime(arg1: *const FILETIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0c11229d4ae8
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn LookupAccountNameW( lpSystemName: LPCWSTR, lpAccountName: LPCWSTR, Sid: PSID, cbSid: LPDWORD, ReferencedDomainName: LPWSTR, cchReferencedDomainName: LPDWORD, peUse: PSID_NAME_USE, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:627abe98f3d1
    pub fn MD5Final(ctx: *mut MD5_CTX); // advapi32-rust/src/externs.rs // gen:8d3316c57ea5
    pub fn MD5Init(ctx: *mut MD5_CTX); // advapi32-rust/src/externs.rs // gen:05437ffb598b
    pub fn MD5Update(ctx: *mut MD5_CTX, buf: *const u8, len: c_uint); // advapi32-rust/src/externs.rs // gen:24851474d2f0
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MapWindowPoints( hWndFrom: HWND, hWndTo: HWND, lpPoints: LPPOINT, cPoints: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9c84986486a6
    pub fn MessageBoxExA( hWnd: HWND, lpText: LPCSTR, lpCaption: LPCSTR, uType: UINT, wLanguageId: WORD, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9b97fec147b3
    pub fn MessageBoxExW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, wLanguageId: WORD, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cf1748fb9c08
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn MoveFileExW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5ab1066850e6
    pub fn MsgWaitForMultipleObjects( nCount: DWORD, pHandles: *const HANDLE, fWaitAll: BOOL, dwMilliseconds: DWORD, dwWakeMask: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a80b34e695dd
    pub fn MsgWaitForMultipleObjectsEx( nCount: DWORD, pHandles: *const HANDLE, dwMilliseconds: DWORD, dwWakeMask: DWORD, dwFlags: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:aff79228c265
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OleLoadPicture( lpstream: LPSTREAM, lSize: LONG, fRunmode: BOOL, riid: *const IID, lplpvObj: *mut LPVOID, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:871b7f4a0c45
    pub fn OpenProcessToken(arg1: HANDLE, arg2: DWORD, arg3: PHANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b240d6950849
    pub fn OpenSCManagerW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:9db8bd5c5349
    pub fn OpenServiceW(arg1: SC_HANDLE, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:f69ee0f3e04d
    pub fn PathAddBackslashW(arg1: LPWSTR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:a978e1ac2f89
    pub fn PathAppendW(arg1: LPWSTR, arg2: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:7aab5f3b4bfc
    pub fn PathFindFileNameW(pszPath: LPCWSTR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:d6ab0f1b8dce
    pub fn PathIsRelativeW(arg1: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:1b18aa3464e1
    pub fn PathRemoveBackslashW(arg1: LPWSTR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:462a6b488991
    pub fn PathRemoveFileSpecW(arg1: LPWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:6a04c8e39cb7
    pub fn PathStripPathW(arg1: LPWSTR); // acppage-rust/src/types_i386.rs // gen:c8fb5d3ec584
    pub fn PathStripToRootW(arg1: LPWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:b0fc1684e320
    pub fn PeekMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8662c61ca102
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn QueryServiceStatusEx( hService: SC_HANDLE, InfoLevel: SC_STATUS_TYPE, lpBuffer: LPBYTE, cbBufSize: DWORD, pcbBytesNeeded: LPDWORD, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:1c84c672bd8c
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegCreateKeyW(hKey: HKEY, lpSubKey: LPCWSTR, phkResult: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d7a8638de5e7
    pub fn RegDeleteKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, samDesired: REGSAM, Reserved: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e5cfb6a60264
    pub fn RegDeleteKeyW(hKey: HKEY, lpSubKey: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:76786a34a2a4
    pub fn RegDeleteTreeW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:7e9cdd05f4e1
    pub fn RegDeleteValueW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:305078a7d5c4
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8762af9c2c00
    pub fn RegEnumKeyW(hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, cchName: DWORD) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:28185a2f7567
    pub fn RegEnumValueW( hKey: HKEY, dwIndex: DWORD, lpValueName: LPWSTR, lpcchValueName: LPDWORD, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:9e72c4863aed
    pub fn RegGetValueW( hkey: HKEY, lpSubKey: LPCWSTR, lpValue: LPCWSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6b953dafc98b
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    pub fn RegisterTypeLib(arg1: *mut ITypeLib, arg2: LPCOLESTR, arg3: LPCOLESTR) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:982c1fd36cf2
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn RemoveDirectoryW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f76e8add31ac
    pub fn RemovePropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:4cad4e571740
    pub fn RpcBindingFree(Binding: *mut RPC_BINDING_HANDLE) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:ec62a7136b32
    pub fn RpcBindingFromStringBindingW( StringBinding: *mut ::core::ffi::c_ushort, Binding: *mut RPC_BINDING_HANDLE, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:2a9474b61f98
    pub fn RpcServerRegisterIfEx( IfSpec: *mut ::core::ffi::c_void, MgrTypeUuid: *mut UUID, MgrEpv: *mut ::core::ffi::c_void, Flags: ::core::ffi::c_uint, MaxCalls: ::core::ffi::c_uint, IfCallbackFn: ::core::option::Option< unsafe extern "system" fn( arg1: *mut ::core::ffi::c_void, arg2: *mut ::core::ffi::c_void, ) -> RPC_STATUS, >, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:ee2c80b12dbc
    pub fn RpcServerUnregisterIf( IfSpec: *mut ::core::ffi::c_void, MgrTypeUuid: *mut UUID, WaitForCallsToComplete: ::core::ffi::c_uint, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:6ae32db90d8d
    pub fn RpcServerUseProtseqEpW( Protseq: *mut ::core::ffi::c_ushort, MaxCalls: ::core::ffi::c_uint, Endpoint: *mut ::core::ffi::c_ushort, SecurityDescriptor: *mut ::core::ffi::c_void, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:76a0c0af7f09
    pub fn RpcStringBindingComposeW( ObjUuid: *mut ::core::ffi::c_ushort, Protseq: *mut ::core::ffi::c_ushort, NetworkAddr: *mut ::core::ffi::c_ushort, Endpoint: *mut ::core::ffi::c_ushort, Options: *mut ::core::ffi::c_ushort, StringBinding: *mut RPC_WSTR, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:d5d95a571739
    pub fn RpcStringFreeW(String: *mut RPC_WSTR) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:7ff4ee45c90b
    pub fn SHCreateStreamOnFileW(arg1: LPCWSTR, arg2: DWORD, arg3: *mut *mut IStream) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:e06e5ddb5de3
    pub fn SHGetFolderPathW( hwnd: HWND, nFolder: ::core::ffi::c_int, hToken: HANDLE, dwFlags: DWORD, pszPath: LPWSTR, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:540c4cbc1403
    pub fn SearchPathW( lpPath: LPCWSTR, lpFileName: LPCWSTR, lpExtension: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:48975d036414
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetBkMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9b06fd5ac7e7
    pub fn SetFileAttributesW(lpFileName: LPCWSTR, dwFileAttributes: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:81c6ae746086
    pub fn SetFilePointer(arg1: HANDLE, arg2: LONG, arg3: PLONG, arg4: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5bf26683f6db
    pub fn SetFileTime( arg1: HANDLE, arg2: *const FILETIME, arg3: *const FILETIME, arg4: *const FILETIME, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fa1d6ec52eac
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:543c23f38d91
    pub fn SetTextColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:fdf2d6a2a524
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShellExecuteW( hwnd: HWND, lpOperation: LPCWSTR, lpFile: LPCWSTR, lpParameters: LPCWSTR, lpDirectory: LPCWSTR, nShowCmd: INT, ) -> HINSTANCE; // acppage-rust/src/types_i386.rs // gen:998d96e1c0bf
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn StartServiceW( hService: SC_HANDLE, dwNumServiceArgs: DWORD, lpServiceArgVectors: *mut LPCWSTR, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:b8bcf0ee53ce
    pub fn StgCreateDocfile( pwcsName: LPCOLESTR, grfMode: DWORD, reserved: DWORD, ppstgOpen: *mut *mut IStorage, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:418365536629
    pub fn StgOpenStorage( pwcsName: *const OLECHAR, pstgPriority: *mut IStorage, grfMode: DWORD, snbExclude: SNB, reserved: DWORD, ppstgOpen: *mut *mut IStorage, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:4b047a6077c8
    pub fn StgOpenStorageOnILockBytes( plkbyt: *mut ILockBytes, pstgPriority: *mut IStorage, grfMode: DWORD, snbExclude: SNB, reserved: DWORD, ppstgOpen: *mut *mut IStorage, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:a51a4e979ea5
    pub fn StrFormatByteSizeW(arg1: LONGLONG, arg2: LPWSTR, cchBuf: UINT) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:bee20f42ed62
    pub fn StretchBlt( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HDC, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, arg10: ::core::ffi::c_int, arg11: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5c0e097bf9d2
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringByteLen(arg1: LPCSTR, arg2: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7136119ce302
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SystemTimeToFileTime(arg1: *const SYSTEMTIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0739554715e5
    pub fn SystemTimeToVariantTime(arg1: LPSYSTEMTIME, arg2: *mut f64) -> INT; // msctf-rust/src/types_i386.rs // gen:bbace311c434
    pub fn TrackPopupMenu( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HWND, arg7: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61823a6c41db
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn TzSpecificLocalTimeToSystemTime( arg1: LPTIME_ZONE_INFORMATION, arg2: LPSYSTEMTIME, arg3: LPSYSTEMTIME, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bcd15803edc6
    pub fn UnRegisterTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: SYSKIND, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:247304c2ffb1
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn UrlIsW(arg1: LPCWSTR, arg2: ::core::ffi::c_uint) -> BOOL; // acppage-rust/src/types_i386.rs // gen:a7cc3554947b
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantCopyInd(arg1: *mut VARIANT, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:f8a0096d5002
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn VariantTimeToSystemTime(arg1: DOUBLE, arg2: LPSYSTEMTIME) -> INT; // msctf-rust/src/types_i386.rs // gen:60a5f4b8b181
    pub fn VerQueryValueW(arg1: LPCVOID, arg2: LPCWSTR, arg3: *mut LPVOID, arg4: PUINT) -> BOOL; // devmgr-rust/src/types_i386.rs // gen:badba334abb8
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn Wow64DisableWow64FsRedirection(arg1: *mut PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6ca037e820c8
    pub fn Wow64RevertWow64FsRedirection(arg1: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1b56098f7334
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn WritePrivateProfileStringW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPCWSTR, arg4: LPCWSTR, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a228bf4cf3d5
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyA(lpString1: LPSTR, lpString2: LPCSTR) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:035558f8c98c
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynA(arg1: LPSTR, arg2: LPCSTR, arg3: ::core::ffi::c_int) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:dcf787d63821
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::msi::appsearch::ACTION_AppSearch;
pub use crate::msi::appsearch::ACTION_CCPSearch;
pub use crate::msi::custom::ACTION_CustomAction;
pub use crate::msi::files::ACTION_DuplicateFiles;
pub use crate::msi::upgrade::ACTION_FindRelatedProducts;
pub use crate::msi::custom::ACTION_FinishCustomActions;
pub use crate::msi::files::ACTION_InstallFiles;
pub use crate::msi::files::ACTION_MoveFiles;
pub use crate::msi::assembly::ACTION_MsiPublishAssemblies;
pub use crate::msi::assembly::ACTION_MsiUnpublishAssemblies;
pub use crate::msi::files::ACTION_PatchFiles;
pub use crate::msi::classes::ACTION_RegisterClassInfo;
pub use crate::msi::classes::ACTION_RegisterExtensionInfo;
pub use crate::msi::font::ACTION_RegisterFonts;
pub use crate::msi::classes::ACTION_RegisterMIMEInfo;
pub use crate::msi::classes::ACTION_RegisterProgIdInfo;
pub use crate::msi::files::ACTION_RemoveDuplicateFiles;
pub use crate::msi::files::ACTION_RemoveFiles;
pub use crate::msi::dialog::ACTION_ShowDialog;
pub use crate::msi::classes::ACTION_UnregisterClassInfo;
pub use crate::msi::classes::ACTION_UnregisterExtensionInfo;
pub use crate::msi::font::ACTION_UnregisterFonts;
pub use crate::msi::classes::ACTION_UnregisterMIMEInfo;
pub use crate::msi::classes::ACTION_UnregisterProgIdInfo;
pub use crate::msi::install::ACTION_UpdateComponentStates;
pub use crate::msi::action::C2RustUnnamed_25;
pub use crate::msi::msi_main::DllGetVersion;
pub use crate::msi::registry::MSIREG_DeleteClassesUpgradeCodesKey;
pub use crate::msi::registry::MSIREG_DeleteLocalClassesFeaturesKey;
pub use crate::msi::registry::MSIREG_DeleteLocalClassesProductKey;
pub use crate::msi::registry::MSIREG_DeleteProductKey;
pub use crate::msi::registry::MSIREG_DeleteUninstallKey;
pub use crate::msi::registry::MSIREG_DeleteUpgradeCodesKey;
pub use crate::msi::registry::MSIREG_DeleteUserDataComponentKey;
pub use crate::msi::registry::MSIREG_DeleteUserDataPatchKey;
pub use crate::msi::registry::MSIREG_DeleteUserDataProductKey;
pub use crate::msi::registry::MSIREG_DeleteUserFeaturesKey;
pub use crate::msi::registry::MSIREG_DeleteUserProductKey;
pub use crate::msi::registry::MSIREG_DeleteUserUpgradeCodesKey;
pub use crate::msi::registry::MSIREG_OpenClassesUpgradeCodesKey;
pub use crate::msi::registry::MSIREG_OpenFeaturesKey;
pub use crate::msi::registry::MSIREG_OpenInstallProps;
pub use crate::msi::registry::MSIREG_OpenProductKey;
pub use crate::msi::registry::MSIREG_OpenUninstallKey;
pub use crate::msi::registry::MSIREG_OpenUpgradeCodesKey;
pub use crate::msi::registry::MSIREG_OpenUserComponentsKey;
pub use crate::msi::registry::MSIREG_OpenUserDataComponentKey;
pub use crate::msi::registry::MSIREG_OpenUserDataFeaturesKey;
pub use crate::msi::registry::MSIREG_OpenUserDataPatchKey;
pub use crate::msi::registry::MSIREG_OpenUserDataProductKey;
pub use crate::msi::registry::MSIREG_OpenUserDataProductPatchesKey;
pub use crate::msi::registry::MSIREG_OpenUserUpgradeCodesKey;
pub use crate::msi::record::MSI_CloneRecord;
pub use crate::msi::table::MSI_CommitTables;
pub use crate::msi::package::MSI_CreatePackage;
pub use crate::msi::record::MSI_CreateRecord;
pub use crate::msi::msiquery::MSI_DatabaseGetPrimaryKeys;
pub use crate::msi::table::MSI_DatabaseIsTablePersistent;
pub use crate::msi::msiquery::MSI_DatabaseOpenViewW;
pub use crate::msi::install::MSI_GetFeatureCost;
pub use crate::msi::msiquery::MSI_IterateRecords;
pub use crate::msi::package::MSI_OpenPackageW;
pub use crate::msi::package::MSI_ProcessMessage;
pub use crate::msi::package::MSI_ProcessMessageVerbatim;
pub use crate::msi::record::MSI_RecordCopyField;
pub use crate::msi::record::MSI_RecordGetFieldCount;
pub use crate::msi::record::MSI_RecordGetIStream;
pub use crate::msi::record::MSI_RecordGetInteger;
pub use crate::msi::record::MSI_RecordGetString;
pub use crate::msi::record::MSI_RecordGetStringA;
pub use crate::msi::record::MSI_RecordGetStringW;
pub use crate::msi::record::MSI_RecordIsNull;
pub use crate::msi::record::MSI_RecordReadStream;
pub use crate::msi::record::MSI_RecordSetIStream;
pub use crate::msi::record::MSI_RecordSetInteger;
pub use crate::msi::record::MSI_RecordSetStreamFromFileW;
pub use crate::msi::record::MSI_RecordSetStringW;
pub use crate::msi::record::MSI_RecordStreamToFile;
pub use crate::msi::record::MSI_RecordsAreEqual;
pub use crate::msi::install::MSI_SetFeatureStateW;
pub use crate::msi::install::MSI_SetInstallLevel;
pub use crate::msi::install::MSI_SetTargetPathW;
pub use crate::msi::msiquery::MSI_ViewClose;
pub use crate::msi::msiquery::MSI_ViewExecute;
pub use crate::msi::msiquery::MSI_ViewFetch;
pub use crate::msi::msiquery::MSI_ViewGetColumnInfo;
pub use crate::msi::msiquery::MSI_ViewModify;
pub use crate::msi::handle::MsiCloseHandle;
pub use crate::msi::record::MsiCreateRecord;
pub use crate::msi::msiquery::MsiDatabaseGetPrimaryKeysW;
pub use crate::msi::msiquery::MsiDatabaseIsTablePersistentW;
pub use crate::msi::msiquery::MsiDatabaseOpenViewW;
pub use crate::msi::registry::MsiDecomposeDescriptorW;
pub use crate::msi::install::MsiDoActionW;
pub use crate::msi::registry::MsiEnumPatchesExW;
pub use crate::msi::registry::MsiEnumProductsW;
pub use crate::msi::registry::MsiEnumRelatedProductsW;
pub use crate::msi::package::MsiGetActiveDatabase;
pub use crate::msi::install::MsiGetFeatureStateW;
pub use crate::msi::install::MsiGetLanguage;
pub use crate::msi::install::MsiGetMode;
pub use crate::msi::msi::MsiGetProductInfoW;
pub use crate::msi::package::MsiGetPropertyW;
pub use crate::msi::suminfo::MsiGetSummaryInformationW;
pub use crate::msi::msi::MsiInstallProductW;
pub use crate::msi::msi::MsiLocateComponentW;
pub use crate::msi::database::MsiOpenDatabaseW;
pub use crate::msi::package::MsiOpenPackageExW;
pub use crate::msi::package::MsiProcessMessage;
pub use crate::msi::msi::MsiQueryComponentStateW;
pub use crate::msi::msi::MsiQueryFeatureStateW;
pub use crate::msi::msi::MsiQueryProductStateW;
pub use crate::msi::record::MsiRecordGetFieldCount;
pub use crate::msi::record::MsiRecordGetInteger;
pub use crate::msi::record::MsiRecordGetStringW;
pub use crate::msi::record::MsiRecordSetInteger;
pub use crate::msi::record::MsiRecordSetStringW;
pub use crate::msi::install::MsiSetFeatureStateW;
pub use crate::msi::install::MsiSetInstallLevel;
pub use crate::msi::msi::MsiSetInternalUI;
pub use crate::msi::install::MsiSetMode;
pub use crate::msi::package::MsiSetPropertyW;
pub use crate::msi::source::MsiSourceListAddMediaDiskW;
pub use crate::msi::source::MsiSourceListEnumMediaDisksW;
pub use crate::msi::source::MsiSourceListEnumSourcesW;
pub use crate::msi::source::MsiSourceListGetInfoW;
pub use crate::msi::source::MsiSourceListSetInfoW;
pub use crate::msi::suminfo::MsiSummaryInfoGetPropertyCount;
pub use crate::msi::suminfo::MsiSummaryInfoGetPropertyW;
pub use crate::msi::suminfo::MsiSummaryInfoSetPropertyW;
pub use crate::msi::msiquery::MsiViewClose;
pub use crate::msi::msiquery::MsiViewExecute;
pub use crate::msi::msiquery::MsiViewFetch;
pub use crate::msi::msiquery::MsiViewModify;
pub use crate::msi::select::SELECT_CreateView;
pub use crate::msi::table::TABLE_CreateView;
pub use crate::msi::table::TABLE_Exists;
pub use crate::msi::r#where::WHERE_CreateView;
pub use crate::msi::handle::alloc_msihandle;
pub use crate::msi::handle::alloc_msiobject;
pub use crate::msi::record::copy_remote_record;
pub use crate::msi::custom::custom_stop_server;
pub use crate::msi::registry::decode_base85_guid;
pub use crate::msi::table::decode_streamname;
pub use crate::msi::format::deformat_string;
pub use crate::msi::record::dump_record;
pub use crate::msi::registry::encode_base85_guid;
pub use crate::msi::table::encode_streamname;
pub use crate::msi::table::enum_stream_names;
pub use crate::msi::table::free_cached_tables;
pub use crate::msi::record::free_remote_record;
pub use crate::msi::record::marshal_record;
pub use crate::msi::custom::msi_action_is_unique;
pub use crate::msi::media::msi_add_cabinet_stream;
pub use crate::msi::string::msi_add_string;
pub use crate::msi::suminfo::msi_add_suminfo;
pub use crate::msi::package::msi_adjust_privilege_properties;
pub use crate::msi::patch::msi_apply_patches;
pub use crate::msi::patch::msi_apply_registered_patch;
pub use crate::msi::patch::msi_apply_transforms;
pub use crate::msi::media::msi_cabextract;
pub use crate::msi::patch::msi_check_patch_applicable;
pub use crate::msi::streams::msi_commit_streams;
pub use crate::msi::files::msi_copy_file;
pub use crate::msi::files::msi_create_file;
pub use crate::msi::files::msi_create_full_path;
pub use crate::msi::table::msi_create_table;
pub use crate::msi::custom::msi_create_temp_file;
pub use crate::msi::files::msi_delete_file;
pub use crate::msi::string::msi_destroy_stringtable;
pub use crate::msi::dialog::msi_dialog_check_messages;
pub use crate::msi::package::msi_download_file;
pub use crate::msi::package::msi_dup_property;
pub use crate::msi::record::msi_dup_record_field;
pub use crate::msi::suminfo::msi_export_suminfo;
pub use crate::msi::files::msi_find_first_file;
pub use crate::msi::files::msi_find_next_file;
pub use crate::msi::package::msi_free_action_script;
pub use crate::msi::media::msi_free_media_info;
pub use crate::msi::patch::msi_free_patchinfo;
pub use crate::msi::suminfo::msi_get_db_suminfo;
pub use crate::msi::files::msi_get_disk_file_size;
pub use crate::msi::files::msi_get_disk_file_version;
pub use crate::msi::package::msi_get_error_message;
pub use crate::msi::files::msi_get_file_attributes;
pub use crate::msi::files::msi_get_file_version_info;
pub use crate::msi::msi::msi_get_filehash;
pub use crate::msi::font::msi_get_font_file_version;
pub use crate::msi::package::msi_get_package_code;
pub use crate::msi::package::msi_get_property;
pub use crate::msi::package::msi_get_property_int;
pub use crate::msi::handle::msi_get_remote;
pub use crate::msi::streams::msi_get_stream;
pub use crate::msi::string::msi_get_string_table_codepage;
pub use crate::msi::suminfo::msi_get_suminfo;
pub use crate::msi::suminfo::msi_get_suminfo_product;
pub use crate::msi::install::msi_get_target_folder;
pub use crate::msi::files::msi_get_temp_file_name;
pub use crate::msi::string::msi_init_string_table;
pub use crate::msi::assembly::msi_install_assembly;
pub use crate::msi::assembly::msi_load_assembly;
pub use crate::msi::media::msi_load_media_info;
pub use crate::msi::string::msi_load_string_table;
pub use crate::msi::suminfo::msi_load_suminfo_properties;
pub use crate::msi::msi::msi_locate_product;
pub use crate::msi::package::msi_package_add_info;
pub use crate::msi::package::msi_package_add_media_disk;
pub use crate::msi::appsearch::msi_parse_version_string;
pub use crate::msi::files::msi_patch_assembly;
pub use crate::msi::record::msi_record_get_string;
pub use crate::msi::record::msi_record_set_string;
pub use crate::msi::files::msi_reduce_to_long_filename;
pub use crate::msi::registry::msi_reg_get_val_dword;
pub use crate::msi::registry::msi_reg_get_val_str;
pub use crate::msi::registry::msi_reg_set_subkey_val;
pub use crate::msi::registry::msi_reg_set_val_dword;
pub use crate::msi::registry::msi_reg_set_val_multi_str;
pub use crate::msi::registry::msi_reg_set_val_str;
pub use crate::msi::custom::msi_register_unique_action;
pub use crate::msi::files::msi_remove_directory;
pub use crate::msi::package::msi_reset_source_folders;
pub use crate::msi::files::msi_resolve_file_source;
pub use crate::msi::install::msi_resolve_source_folder;
pub use crate::msi::custom::msi_schedule_action;
pub use crate::msi::source::msi_set_last_used_source;
pub use crate::msi::package::msi_set_original_database_property;
pub use crate::msi::package::msi_set_property;
pub use crate::msi::string::msi_set_string_table_codepage;
pub use crate::msi::record::msi_strdupW;
pub use crate::msi::string::msi_string2id;
pub use crate::msi::string::msi_string_lookup;
pub use crate::msi::install::msi_strncpyW;
pub use crate::msi::install::msi_strncpyWtoA;
pub use crate::msi::suminfo::msi_suminfo_dup_string;
pub use crate::msi::suminfo::msi_suminfo_get_int32;
pub use crate::msi::suminfo::msi_suminfo_get_prop;
pub use crate::msi::suminfo::msi_suminfo_persist;
pub use crate::msi::suminfo::msi_suminfo_set_prop;
pub use crate::msi::table::msi_table_apply_transform;
pub use crate::msi::registry::msi_version_str_to_dword;
pub use crate::msi::files::msidbComponentAttributesPermanent;
pub use crate::msi::install::msidbFeatureAttributesFavorAdvertise;
pub use crate::msi::install::msidbFeatureAttributesFavorSource;
pub use crate::msi::install::msidbFeatureAttributesFollowParent;
pub use crate::msi::action::msidbSumInfoSourceTypeAdminImage;
pub use crate::msi::action::msidbSumInfoSourceTypeCompressed;
pub use crate::msi::handle::msihandle2msiinfo;
pub use crate::msi::handle::msiobj_addref;
pub use crate::msi::handle::msiobj_release;
pub use crate::msi::string::msistring;
pub use crate::msi::table::read_stream_data;
pub use crate::msi::media::ready_media;
pub use crate::msi::custom::rpc_filter;
pub use crate::msi::registry::squash_guid;
pub use crate::msi::record::unmarshal_record;
pub use crate::msi::registry::unsquash_guid;
pub use crate::msi::table::write_stream_data;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// HIMAGELIST: c2rust, dialog.c
pub type HIMAGELIST = *mut _IMAGELIST;
// HTREEITEM: c2rust, dialog.c
pub type HTREEITEM = *mut _TREEITEM;
// LPINTERNET_CACHE_ENTRY_INFOW: c2rust, package.c
pub type LPINTERNET_CACHE_ENTRY_INFOW = *mut _INTERNET_CACHE_ENTRY_INFOW;
// msi_dialog_tag: c2rust, dialog.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct msi_dialog_tag {
    pub package: *mut MSIPACKAGE,
    pub parent: *mut msi_dialog,
    pub event_handler:
        Option<unsafe extern "C" fn(*mut msi_dialog, *const WCHAR, *const WCHAR) -> UINT>,
    pub finished: BOOL,
    pub scale: INT,
    pub attributes: DWORD,
    pub size: SIZE,
    pub hwnd: HWND,
    pub default_font: LPWSTR,
    pub fonts: list,
    pub controls: list,
    pub hWndFocus: HWND,
    pub control_default: LPWSTR,
    pub control_cancel: LPWSTR,
    pub pending_event: Option<unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT>,
    pub pending_argument: LPWSTR,
    pub retval: INT,
    pub name: [WCHAR; 1],
}
// string_table: c2rust, string.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct string_table {
    pub maxcount: UINT,
    pub freeslot: UINT,
    pub codepage: UINT,
    pub sortcount: UINT,
    pub strings: *mut msistring,
    pub sorted: *mut UINT,
}
// tagMSITABLE: c2rust, table.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagMSITABLE {
    pub data: *mut *mut BYTE,
    pub data_persistent: *mut BOOL,
    pub row_count: UINT,
    pub entry: list,
    pub colinfo: *mut crate::msi::table::column_info_tag,
    pub col_count: UINT,
    pub persistent: MSICONDITION,
    pub ref_count: LONG,
    pub name: [WCHAR; 1],
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn MSI_EvaluateConditionW(_: *mut MSIPACKAGE, _: LPCWSTR) -> MSICONDITION; // action.c
    pub fn MSI_ParseSQL(
        db: *mut MSIDATABASE,
        command: LPCWSTR,
        phview: *mut *mut MSIVIEW,
        mem: *mut list,
    ) -> UINT; // msiquery.c
    pub fn RtlSehTryExcept(
        Body: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        BodyContext: *mut ::core::ffi::c_void,
        Filter: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_long,
        >,
        FilterContext: *mut ::core::ffi::c_void,
        ExceptionCode: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_uchar; // custom.c
    pub fn remote_CloseHandle(handle: MSIHANDLE) -> UINT; // handle.c
    pub fn remote_DatabaseGetPrimaryKeys_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        db: MSIHANDLE,
        table: LPCWSTR,
        keys: *mut *mut wire_record,
    ) -> BOOL; // msiquery.c
    pub fn remote_DatabaseGetSummaryInformation_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        db: MSIHANDLE,
        updatecount: UINT,
        suminfo: *mut MSIHANDLE,
    ) -> BOOL; // suminfo.c
    pub fn remote_DatabaseIsTablePersistent_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut MSICONDITION,
        db: MSIHANDLE,
        table: LPCWSTR,
    ) -> BOOL; // msiquery.c
    pub fn remote_DatabaseOpenView_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        db: MSIHANDLE,
        query: LPCWSTR,
        view: *mut MSIHANDLE,
    ) -> BOOL; // msiquery.c
    pub fn remote_DoAction_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        action: LPCWSTR,
    ) -> BOOL; // install.c
    pub fn remote_EnumComponentCosts_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        component: LPCWSTR,
        index: DWORD,
        state: INSTALLSTATE,
        drive: LPWSTR,
        cost: *mut INT,
        temp: *mut INT,
    ) -> BOOL; // msi.c
    pub fn remote_FormatRecord_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        record: *mut wire_record,
        value: *mut LPWSTR,
    ) -> BOOL; // format.c
    pub fn remote_GetActionInfo(
        guid: *const GUID,
        action: *mut *mut WCHAR,
        type_0: *mut ::core::ffi::c_int,
        dllname: *mut *mut WCHAR,
        function: *mut *mut ::core::ffi::c_char,
        hinst: *mut MSIHANDLE,
    ) -> UINT; // custom.c
    pub fn remote_GetActiveDatabase_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut MSIHANDLE,
        hinst: MSIHANDLE,
    ) -> BOOL; // package.c
    pub fn remote_GetComponentState_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        component: LPCWSTR,
        installed: *mut INSTALLSTATE,
        action: *mut INSTALLSTATE,
    ) -> BOOL; // install.c
    pub fn remote_GetFeatureCost_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        feature: LPCWSTR,
        cost_tree: MSICOSTTREE,
        state: INSTALLSTATE,
        cost: *mut INT,
    ) -> BOOL; // install.c
    pub fn remote_GetFeatureState_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        feature: LPCWSTR,
        installed: *mut INSTALLSTATE,
        action: *mut INSTALLSTATE,
    ) -> BOOL; // install.c
    pub fn remote_GetLanguage_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut LANGID,
        hinst: MSIHANDLE,
    ) -> BOOL; // install.c
    pub fn remote_GetMode_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut BOOL,
        hinst: MSIHANDLE,
        mode: MSIRUNMODE_T,
    ) -> BOOL; // install.c
    pub fn remote_GetProperty_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        property: LPCWSTR,
        value: *mut LPWSTR,
        size: *mut DWORD,
    ) -> BOOL; // package.c
    pub fn remote_GetSourcePath_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        folder: LPCWSTR,
        value: *mut LPWSTR,
    ) -> BOOL; // install.c
    pub fn remote_GetTargetPath_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        folder: LPCWSTR,
        value: *mut LPWSTR,
    ) -> BOOL; // install.c
    pub fn remote_ProcessMessage_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut ::core::ffi::c_int,
        hinst: MSIHANDLE,
        message: INSTALLMESSAGE,
        record: *mut wire_record,
    ) -> BOOL; // package.c
    pub fn remote_Sequence_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        table: LPCWSTR,
        sequence: ::core::ffi::c_int,
    ) -> BOOL; // install.c
    pub fn remote_SetComponentState_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        component: LPCWSTR,
        state: INSTALLSTATE,
    ) -> BOOL; // install.c
    pub fn remote_SetFeatureState_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        feature: LPCWSTR,
        state: INSTALLSTATE,
    ) -> BOOL; // install.c
    pub fn remote_SetInstallLevel_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        level: ::core::ffi::c_int,
    ) -> BOOL; // install.c
    pub fn remote_SetMode_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        mode: MSIRUNMODE_T,
        state: BOOL,
    ) -> BOOL; // install.c
    pub fn remote_SetProperty_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        property: LPCWSTR,
        value: LPCWSTR,
    ) -> BOOL; // package.c
    pub fn remote_SetTargetPath_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        hinst: MSIHANDLE,
        folder: LPCWSTR,
        value: LPCWSTR,
    ) -> BOOL; // install.c
    pub fn remote_SummaryInfoGetPropertyCount_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        suminfo: MSIHANDLE,
        count: *mut UINT,
    ) -> BOOL; // suminfo.c
    pub fn remote_SummaryInfoGetProperty_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        suminfo: MSIHANDLE,
        property: UINT,
        type_0: *mut UINT,
        value: *mut INT,
        ft: *mut FILETIME,
        buf: *mut LPWSTR,
    ) -> BOOL; // suminfo.c
    pub fn remote_ViewClose_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        view: MSIHANDLE,
    ) -> BOOL; // msiquery.c
    pub fn remote_ViewExecute_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        view: MSIHANDLE,
        record: *mut wire_record,
    ) -> BOOL; // msiquery.c
    pub fn remote_ViewFetch_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        view: MSIHANDLE,
        record: *mut *mut wire_record,
    ) -> BOOL; // msiquery.c
    pub fn remote_ViewGetColumnInfo_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        view: MSIHANDLE,
        info: MSICOLINFO,
        record: *mut *mut wire_record,
    ) -> BOOL; // msiquery.c
    pub fn remote_ViewGetError_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut MSIDBERROR,
        view: MSIHANDLE,
        column: *mut LPWSTR,
    ) -> BOOL; // msiquery.c
    pub fn remote_ViewModify_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        guard_ret: *mut UINT,
        view: MSIHANDLE,
        mode: MSIMODIFY,
        record: *mut wire_record,
        refreshed: *mut *mut wire_record,
    ) -> BOOL; // msiquery.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // database.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // media.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // database.c
    pub fn strtol(
        _Str: *const ::core::ffi::c_char,
        _EndPtr: *mut *mut ::core::ffi::c_char,
        _Radix: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long; // action.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // action.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // action.c
}
extern "system" {
    pub fn ApplyPatchToFileW(
        PatchFileName: LPCWSTR,
        OldFileName: LPCWSTR,
        NewFileName: LPCWSTR,
        ApplyOptionFlags: ULONG,
    ) -> BOOL; // files.c
    pub fn GetUrlCacheEntryInfoW(
        lpszUrlName: LPCWSTR,
        lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
        lpcbCacheEntryInfo: LPDWORD,
    ) -> BOOL; // package.c
    pub fn MIDL_user_allocate(_: SIZE_T) -> *mut ::core::ffi::c_void; // msiquery.c
    pub fn MIDL_user_free(_: *mut ::core::ffi::c_void); // format.c
    pub fn MsiEvaluateConditionW(_: MSIHANDLE, _: LPCWSTR) -> MSICONDITION; // automation.c
    pub fn SE_DynamicShim(
        ProcessImage: LPCWSTR,
        hsdb: PVOID,
        pQueryResult: PVOID,
        Module: LPCSTR,
        lpdwDynamicToken: LPDWORD,
    ) -> BOOL; // package.c
    pub fn SQLConfigDataSourceW(_: HWND, _: WORD, _: LPCWSTR, _: LPCWSTR) -> BOOL; // action.c
    pub fn SQLInstallDriverExW(
        _: LPCWSTR,
        _: LPCWSTR,
        _: LPWSTR,
        _: WORD,
        _: *mut WORD,
        _: WORD,
        _: LPDWORD,
    ) -> BOOL; // action.c
    pub fn SQLInstallTranslatorExW(
        _: LPCWSTR,
        _: LPCWSTR,
        _: LPWSTR,
        _: WORD,
        _: *mut WORD,
        _: WORD,
        _: LPDWORD,
    ) -> BOOL; // action.c
    pub fn SQLRemoveDriverW(_: LPCWSTR, _: BOOL, _: LPDWORD) -> BOOL; // action.c
    pub fn SQLRemoveTranslatorW(_: LPCWSTR, _: LPDWORD) -> BOOL; // action.c
    pub fn SdbInitDatabase(flags: DWORD, path: LPCWSTR) -> PVOID; // package.c
    pub fn SdbReleaseDatabase(hsdb: PVOID) -> PVOID; // package.c
    pub fn URLDownloadToCacheFileW(
        _: LPUNKNOWN,
        _: LPCWSTR,
        _: LPWSTR,
        _: DWORD,
        _: DWORD,
        _: LPBINDSTATUSCALLBACK,
    ) -> HRESULT; // package.c
    pub fn WTHelperGetProvCertFromChain(
        pSgnr: *mut CRYPT_PROVIDER_SGNR,
        idxCert: DWORD,
    ) -> *mut CRYPT_PROVIDER_CERT; // msi.c
    pub fn WTHelperGetProvSignerFromChain(
        pProvData: *mut CRYPT_PROVIDER_DATA,
        idxSigner: DWORD,
        fCounterSigner: BOOL,
        idxCounterSigner: DWORD,
    ) -> *mut CRYPT_PROVIDER_SGNR; // msi.c
    pub fn WinVerifyTrustEx(_: HWND, _: *mut GUID, _: *mut WINTRUST_DATA) -> HRESULT; // msi.c
}
pub use crate::types::GUID_NULL as IID_NULL; // sdk alias
pub use crate::prelude::MIDL_user_allocate as midl_user_allocate; // sdk alias
pub use crate::prelude::MIDL_user_free as midl_user_free; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_msi: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x73\x69\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_msidb: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x73\x69\x64\x62\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_msi };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CreateWindowW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExW(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b7f7e1f8fe7d
#[macro_export] macro_rules! INDEXTOSTATEIMAGEMASK { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_shl($p0, 12i32)) }; } // gen:ec07598e104c
#[macro_export] macro_rules! ImageList_AddIcon { ($p0:expr, $p1:expr $(,)?) => { ImageList_ReplaceIcon((($p0) as _), (((-(1 as c_int))) as _), (($p1) as _)) }; } // gen:7a52bda87b04
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKELPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM) }; } // gen:b08956c0c0dd
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const DISP_E_BADINDEX: HRESULT = ((0x8002000Bu32) as HRESULT); // gen:6eb8a8ce45bb
pub const DISP_E_EXCEPTION: HRESULT = ((0x80020009u32) as HRESULT); // gen:ea4562a712b6
pub const DISP_E_MEMBERNOTFOUND: HRESULT = ((0x80020003u32) as HRESULT); // gen:55554da60ac3
pub const DISP_E_PARAMNOTFOUND: HRESULT = ((0x80020004u32) as HRESULT); // gen:69908e8e1203
pub const DISP_E_PARAMNOTOPTIONAL: HRESULT = ((0x8002000Fu32) as HRESULT); // gen:18616cc891cf
pub const DISP_E_TYPEMISMATCH: HRESULT = ((0x80020005u32) as HRESULT); // gen:beebef7fa6c9
pub const DISP_E_UNKNOWNNAME: HRESULT = ((0x80020006u32) as HRESULT); // gen:73760490f905
pub const EXCEPTION_ACCESS_VIOLATION: DWORD = ((0xC0000005u32) as DWORD); // gen:7d1283dfb26d
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const HKEY_USERS: HKEY = ((((((0x80000003u32) as LONG)) as LONG_PTR)) as HKEY); // gen:2df773c10cde
pub const HWND_TOP: HWND = 0x0usize as HWND; // gen:1312707d72c6
#[inline] // gen:cdbdfdd07d35
pub unsafe fn IActiveScriptError_GetExceptionInfo(This: *mut IActiveScriptError, pexcepinfo: *mut EXCEPINFO) -> HRESULT { ((*(*This).lpVtbl).GetExceptionInfo.unwrap_unchecked())(This, pexcepinfo) } // widl C wrapper
#[inline] // gen:91066cfce4cd
pub unsafe fn IActiveScriptSite_AddRef(This: *mut IActiveScriptSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:814e03ce7647
pub unsafe fn IActiveScriptSite_Release(This: *mut IActiveScriptSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d9ae3aa8d2e3
pub unsafe fn IActiveScript_AddNamedItem(This: *mut IActiveScript, pstrName: LPCOLESTR, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).AddNamedItem.unwrap_unchecked())(This, pstrName, dwFlags) } // widl C wrapper
#[inline] // gen:e3556806a156
pub unsafe fn IActiveScript_GetScriptDispatch(This: *mut IActiveScript, pstrItemName: LPCOLESTR, ppdisp: *mut *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).GetScriptDispatch.unwrap_unchecked())(This, pstrItemName, ppdisp) } // widl C wrapper
#[inline] // gen:a8aa151fdfb5
pub unsafe fn IActiveScript_QueryInterface(This: *mut IActiveScript, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:66052458aa6b
pub unsafe fn IActiveScript_Release(This: *mut IActiveScript) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d8f9eabf531f
pub unsafe fn IActiveScript_SetScriptSite(This: *mut IActiveScript, pass: *mut IActiveScriptSite) -> HRESULT { ((*(*This).lpVtbl).SetScriptSite.unwrap_unchecked())(This, pass) } // widl C wrapper
#[inline] // gen:c1a62fe6e4ba
pub unsafe fn IActiveScript_SetScriptState(This: *mut IActiveScript, ss: SCRIPTSTATE) -> HRESULT { ((*(*This).lpVtbl).SetScriptState.unwrap_unchecked())(This, ss) } // widl C wrapper
#[inline] // gen:996a93586e2a
pub unsafe fn IAssemblyCache_InstallAssembly(This: *mut IAssemblyCache, dwFlags: DWORD, pszManifestFilePath: LPCWSTR, pRefData: LPCFUSION_INSTALL_REFERENCE) -> HRESULT { ((*(*This).lpVtbl).InstallAssembly.unwrap_unchecked())(This, dwFlags, pszManifestFilePath, pRefData) } // widl C wrapper
#[inline] // gen:35c3d301fcd1
pub unsafe fn IAssemblyCache_QueryAssemblyInfo(This: *mut IAssemblyCache, dwFlags: DWORD, pszAssemblyName: LPCWSTR, pAsmInfo: *mut ASSEMBLY_INFO) -> HRESULT { ((*(*This).lpVtbl).QueryAssemblyInfo.unwrap_unchecked())(This, dwFlags, pszAssemblyName, pAsmInfo) } // widl C wrapper
#[inline] // gen:290f925ce9c6
pub unsafe fn IAssemblyCache_Release(This: *mut IAssemblyCache) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2aadcf802d93
pub unsafe fn IAssemblyCache_UninstallAssembly(This: *mut IAssemblyCache, dwFlags: DWORD, pszAssemblyName: LPCWSTR, pRefData: LPCFUSION_INSTALL_REFERENCE, pulDisposition: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).UninstallAssembly.unwrap_unchecked())(This, dwFlags, pszAssemblyName, pRefData, pulDisposition) } // widl C wrapper
#[inline] // gen:b81865497c38
pub unsafe fn IAssemblyEnum_GetNextAssembly(This: *mut IAssemblyEnum, pvReserved: LPVOID, ppName: *mut *mut IAssemblyName, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetNextAssembly.unwrap_unchecked())(This, pvReserved, ppName, dwFlags) } // widl C wrapper
#[inline] // gen:39ed4c402825
pub unsafe fn IAssemblyEnum_Release(This: *mut IAssemblyEnum) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:caa1ea60274b
pub unsafe fn IAssemblyName_GetDisplayName(This: *mut IAssemblyName, szDisplayName: LPOLESTR, pccDisplayName: LPDWORD, dwDisplayFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetDisplayName.unwrap_unchecked())(This, szDisplayName, pccDisplayName, dwDisplayFlags) } // widl C wrapper
#[inline] // gen:923e4dec9c61
pub unsafe fn IAssemblyName_GetName(This: *mut IAssemblyName, lpcwBuffer: LPDWORD, pwzName: *mut WCHAR) -> HRESULT { ((*(*This).lpVtbl).GetName.unwrap_unchecked())(This, lpcwBuffer, pwzName) } // widl C wrapper
#[inline] // gen:c14099b1141d
pub unsafe fn IAssemblyName_Release(This: *mut IAssemblyName) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub const IDC_ARROW: ULONG_PTR = ((((32512) as WORD)) as ULONG_PTR); // gen:1fd690149ef3
pub const IDI_APPLICATION: ULONG_PTR = ((((32512) as WORD)) as ULONG_PTR); // gen:77dc2730459e
#[inline] // gen:26419aa8cc16
pub unsafe fn IDispatch_AddRef(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:56d170a628cb
pub unsafe fn IDispatch_GetIDsOfNames(This: *mut IDispatch, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:0e6599a31c2e
pub unsafe fn IDispatch_Invoke(This: *mut IDispatch, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ceb1a69e47c2
pub unsafe fn IEnumSTATSTG_Next(This: *mut IEnumSTATSTG, celt: ULONG, rgelt: *mut STATSTG, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:442212abd767
pub unsafe fn IEnumSTATSTG_Release(This: *mut IEnumSTATSTG) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:240c52cef6bf
pub unsafe fn IEnumVARIANT_AddRef(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d2a9357e309b
pub unsafe fn IEnumVARIANT_Release(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4538711b5531
pub unsafe fn ILockBytes_Release(This: *mut ILockBytes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9b3f0923a8ca
pub unsafe fn ILockBytes_WriteAt(This: *mut ILockBytes, ulOffset: ULARGE_INTEGER, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).WriteAt.unwrap_unchecked())(This, ulOffset, pv, cb, pcbWritten) } // widl C wrapper
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
#[inline] // gen:8eb861c46bb5
pub unsafe fn IPersistFile_Load(This: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pszFileName, dwMode) } // widl C wrapper
#[inline] // gen:b0cd189c539e
pub unsafe fn IPersistFile_QueryInterface(This: *mut IPersistFile, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4cf3b6ef6c69
pub unsafe fn IPersistFile_Release(This: *mut IPersistFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e4dffe325fc7
pub unsafe fn IPersistFile_Save(This: *mut IPersistFile, pszFileName: LPCOLESTR, fRemember: BOOL) -> HRESULT { ((*(*This).lpVtbl).Save.unwrap_unchecked())(This, pszFileName, fRemember) } // widl C wrapper
#[inline] // gen:d41b2802bacf
pub unsafe fn IPicture_Release(This: *mut IPicture) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0eb3077c4719
pub unsafe fn IPicture_get_Handle(This: *mut IPicture, pHandle: *mut OLE_HANDLE) -> HRESULT { ((*(*This).lpVtbl).get_Handle.unwrap_unchecked())(This, pHandle) } // widl C wrapper
#[inline] // gen:769e8bbe3bd8
pub unsafe fn IShellLinkDataList_CopyDataBlock(This: *mut IShellLinkDataList, dwSig: DWORD, ppDataBlock: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CopyDataBlock.unwrap_unchecked())(This, dwSig, ppDataBlock) } // widl C wrapper
#[inline] // gen:e29558bf82ba
pub unsafe fn IShellLinkDataList_Release(This: *mut IShellLinkDataList) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b6fae0d9b58e
pub unsafe fn IShellLinkW_QueryInterface(This: *mut IShellLinkW, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b4d707d1e197
pub unsafe fn IShellLinkW_Release(This: *mut IShellLinkW) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c00e42ecf963
pub unsafe fn IShellLinkW_SetArguments(This: *mut IShellLinkW, pszArgs: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetArguments.unwrap_unchecked())(This, pszArgs) } // widl C wrapper
#[inline] // gen:aed4e2dc6cec
pub unsafe fn IShellLinkW_SetDescription(This: *mut IShellLinkW, pszName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetDescription.unwrap_unchecked())(This, pszName) } // widl C wrapper
#[inline] // gen:47db68d6071a
pub unsafe fn IShellLinkW_SetHotkey(This: *mut IShellLinkW, wHotkey: WORD) -> HRESULT { ((*(*This).lpVtbl).SetHotkey.unwrap_unchecked())(This, wHotkey) } // widl C wrapper
#[inline] // gen:fc4b0fb30c89
pub unsafe fn IShellLinkW_SetIconLocation(This: *mut IShellLinkW, pszIconPath: LPCWSTR, iIcon: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).SetIconLocation.unwrap_unchecked())(This, pszIconPath, iIcon) } // widl C wrapper
#[inline] // gen:1e3abf42361e
pub unsafe fn IShellLinkW_SetPath(This: *mut IShellLinkW, pszFile: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetPath.unwrap_unchecked())(This, pszFile) } // widl C wrapper
#[inline] // gen:e53b2fcb51cb
pub unsafe fn IShellLinkW_SetShowCmd(This: *mut IShellLinkW, iShowCmd: ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).SetShowCmd.unwrap_unchecked())(This, iShowCmd) } // widl C wrapper
#[inline] // gen:80baabd2651b
pub unsafe fn IShellLinkW_SetWorkingDirectory(This: *mut IShellLinkW, pszDir: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).SetWorkingDirectory.unwrap_unchecked())(This, pszDir) } // widl C wrapper
#[inline] // gen:c9b331d30869
pub unsafe fn IStorage_AddRef(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6cd55639b54e
pub unsafe fn IStorage_Commit(This: *mut IStorage, grfCommitFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This, grfCommitFlags) } // widl C wrapper
#[inline] // gen:051b175d5cbf
pub unsafe fn IStorage_CopyTo(This: *mut IStorage, ciidExclude: DWORD, rgiidExclude: *const IID, snbExclude: SNB, pstgDest: *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).CopyTo.unwrap_unchecked())(This, ciidExclude, rgiidExclude, snbExclude, pstgDest) } // widl C wrapper
#[inline] // gen:d721e16ce171
pub unsafe fn IStorage_CreateStorage(This: *mut IStorage, pwcsName: LPCOLESTR, grfMode: DWORD, dwStgFmt: DWORD, reserved2: DWORD, ppstg: *mut *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).CreateStorage.unwrap_unchecked())(This, pwcsName, grfMode, dwStgFmt, reserved2, ppstg) } // widl C wrapper
#[inline] // gen:0d5e41f5028d
pub unsafe fn IStorage_CreateStream(This: *mut IStorage, pwcsName: LPCOLESTR, grfMode: DWORD, reserved1: DWORD, reserved2: DWORD, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, pwcsName, grfMode, reserved1, reserved2, ppstm) } // widl C wrapper
#[inline] // gen:014606a85f7d
pub unsafe fn IStorage_DestroyElement(This: *mut IStorage, pwcsName: LPCOLESTR) -> HRESULT { ((*(*This).lpVtbl).DestroyElement.unwrap_unchecked())(This, pwcsName) } // widl C wrapper
#[inline] // gen:26245d5cf379
pub unsafe fn IStorage_EnumElements(This: *mut IStorage, reserved1: DWORD, reserved2: *mut ::core::ffi::c_void, reserved3: DWORD, ppenum: *mut *mut IEnumSTATSTG) -> HRESULT { ((*(*This).lpVtbl).EnumElements.unwrap_unchecked())(This, reserved1, reserved2, reserved3, ppenum) } // widl C wrapper
#[inline] // gen:3a0975db5f72
pub unsafe fn IStorage_OpenStorage(This: *mut IStorage, pwcsName: LPCOLESTR, pstgPriority: *mut IStorage, grfMode: DWORD, snbExclude: SNB, reserved: DWORD, ppstg: *mut *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).OpenStorage.unwrap_unchecked())(This, pwcsName, pstgPriority, grfMode, snbExclude, reserved, ppstg) } // widl C wrapper
#[inline] // gen:f71eab8c5ed0
pub unsafe fn IStorage_OpenStream(This: *mut IStorage, pwcsName: LPCOLESTR, reserved1: *mut ::core::ffi::c_void, grfMode: DWORD, reserved2: DWORD, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).OpenStream.unwrap_unchecked())(This, pwcsName, reserved1, grfMode, reserved2, ppstm) } // widl C wrapper
#[inline] // gen:03ba0b2f93c4
pub unsafe fn IStorage_Release(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2270da0290a5
pub unsafe fn IStorage_SetClass(This: *mut IStorage, clsid: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).SetClass.unwrap_unchecked())(This, clsid) } // widl C wrapper
#[inline] // gen:897f0c51e632
pub unsafe fn IStorage_Stat(This: *mut IStorage, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f65aad61261f
pub unsafe fn IStream_Clone(This: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppstm) } // widl C wrapper
#[inline] // gen:342e5154971c
pub unsafe fn IStream_Commit(This: *mut IStream, grfCommitFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This, grfCommitFlags) } // widl C wrapper
#[inline] // gen:fdb0ba981cd0
pub unsafe fn IStream_CopyTo(This: *mut IStream, pstm: *mut IStream, cb: ULARGE_INTEGER, pcbRead: *mut ULARGE_INTEGER, pcbWritten: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).CopyTo.unwrap_unchecked())(This, pstm, cb, pcbRead, pcbWritten) } // widl C wrapper
#[inline] // gen:9ae2265f34c0
pub unsafe fn IStream_QueryInterface(This: *mut IStream, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:8aca45de820e
pub unsafe fn IStream_SetSize(This: *mut IStream, libNewSize: ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).SetSize.unwrap_unchecked())(This, libNewSize) } // widl C wrapper
#[inline] // gen:3226c366765c
pub unsafe fn IStream_Stat(This: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:beaaa87989d4
pub unsafe fn ITypeInfo_GetDocumentation(This: *mut ITypeInfo, memid: MEMBERID, pBstrName: *mut BSTR, pBstrDocString: *mut BSTR, pdwHelpContext: *mut DWORD, pBstrHelpFile: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetDocumentation.unwrap_unchecked())(This, memid, pBstrName, pBstrDocString, pdwHelpContext, pBstrHelpFile) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:477c53219a8c
pub unsafe fn ITypeInfo_GetNames(This: *mut ITypeInfo, memid: MEMBERID, rgBstrNames: *mut BSTR, cMaxNames: UINT, pcNames: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetNames.unwrap_unchecked())(This, memid, rgBstrNames, cMaxNames, pcNames) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4388679dd29c
pub unsafe fn ITypeLib_GetLibAttr(This: *mut ITypeLib, ppTLibAttr: *mut *mut TLIBATTR) -> HRESULT { ((*(*This).lpVtbl).GetLibAttr.unwrap_unchecked())(This, ppTLibAttr) } // widl C wrapper
#[inline] // gen:990088eb9f80
pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fdd4a1e67dcb
pub unsafe fn ITypeLib_ReleaseTLibAttr(This: *mut ITypeLib, pTLibAttr: *mut TLIBATTR) { ((*(*This).lpVtbl).ReleaseTLibAttr.unwrap_unchecked())(This, pTLibAttr) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:903cd70d4a1b
pub unsafe fn IXMLDOMDocument_Release(This: *mut IXMLDOMDocument) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73e77cfbd004
pub unsafe fn IXMLDOMDocument_load(This: *mut IXMLDOMDocument, xmlSource: VARIANT, isSuccessful: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).load.unwrap_unchecked())(This, xmlSource, isSuccessful) } // widl C wrapper
#[inline] // gen:cbb74c43aeeb
pub unsafe fn IXMLDOMDocument_loadXML(This: *mut IXMLDOMDocument, bstrXML: BSTR, isSuccessful: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).loadXML.unwrap_unchecked())(This, bstrXML, isSuccessful) } // widl C wrapper
#[inline] // gen:189fb348c5e0
pub unsafe fn IXMLDOMDocument_selectNodes(This: *mut IXMLDOMDocument, queryString: BSTR, resultList: *mut *mut IXMLDOMNodeList) -> HRESULT { ((*(*This).lpVtbl).selectNodes.unwrap_unchecked())(This, queryString, resultList) } // widl C wrapper
#[inline] // gen:47d3c939ea61
pub unsafe fn IXMLDOMNodeList_Release(This: *mut IXMLDOMNodeList) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f48d98d2873
pub unsafe fn IXMLDOMNodeList_nextNode(This: *mut IXMLDOMNodeList, nextItem: *mut *mut IXMLDOMNode) -> HRESULT { ((*(*This).lpVtbl).nextNode.unwrap_unchecked())(This, nextItem) } // widl C wrapper
#[inline] // gen:b8d526e2e916
pub unsafe fn IXMLDOMNode_Release(This: *mut IXMLDOMNode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f3120347d9a0
pub unsafe fn IXMLDOMNode_get_text(This: *mut IXMLDOMNode, text: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_text.unwrap_unchecked())(This, text) } // widl C wrapper
pub const LOCALE_NEUTRAL: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x00) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:a7635abb06b7
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub type MSIRUNMODE = MSIRUNMODE_T; // gen:13c52c4436d3
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const RT_STRING: ULONG_PTR = ((((6) as WORD)) as ULONG_PTR); // gen:35374cdb6a6c
pub const STG_E_FILEALREADYEXISTS: HRESULT = ((0x80030050u32) as HRESULT); // gen:4440a21ddfa3
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const TRUST_E_NOSIGNATURE: HRESULT = ((0x800B0100u32) as HRESULT); // gen:f43fafa868b1
pub const TRUST_E_PROVIDER_UNKNOWN: HRESULT = ((0x800B0001u32) as HRESULT); // gen:093539425469
pub const TVI_LAST: HTREEITEM = (((((-(0xfffe as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:67ea6250a108
pub const TYPE_E_ELEMENTNOTFOUND: HRESULT = ((0x8002802Bu32) as HRESULT); // gen:2f00df1404e1
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub const WINTRUST_ACTION_GENERIC_VERIFY_V2: GUID = GUID { Data1: 0xaac56b, Data2: 0xcd44, Data3: 0x11d0, Data4: [0x8c, 0xc2, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:f078ebd1fa38
pub use crate::{CreateWindowW, INDEXTOSTATEIMAGEMASK, ImageList_AddIcon, IsEqualCLSID, IsEqualIID, MAKELPARAM, V_BSTR, V_DISPATCH, V_I4, V_VT, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/msi/custom.c:628: #define GetCurrentProcessToken() ((HANDLE)~(ULONG_PTR)3) // gen:79aefed74d63
#[allow(unused_macros)]
macro_rules! GetCurrentProcessToken {
    () => {
        ((!(3 as ULONG_PTR)) as HANDLE)
    };
}
#[allow(unused_imports)]
pub(crate) use GetCurrentProcessToken;
// dll/win32/msi/custom.c:629: #define GetCurrentThreadEffectiveToken() GetCurrentProcessToken() // gen:4151625b67f4
#[allow(unused_macros)]
macro_rules! GetCurrentThreadEffectiveToken {
    () => {
        (GetCurrentProcessToken!())
    };
}
#[allow(unused_imports)]
pub(crate) use GetCurrentThreadEffectiveToken;
// dll/win32/msi/database.c:53: #define IS_INTMSIDBOPEN(x) (((ULONG_PTR)(x) >> 16) == 0) // gen:4f68cad4a8bb
#[allow(unused_macros)]
macro_rules! IS_INTMSIDBOPEN {
    ($x:expr $(,)?) => {
        ((($x as ULONG_PTR) >> 16) == 0)
    };
}
#[allow(unused_imports)]
pub(crate) use IS_INTMSIDBOPEN;
// dll/win32/msi/msipriv.h:64: #define MSITYPE_IS_BINARY(type) (((type) & ~MSITYPE_NULLABLE) == (MSITYPE_STRING|MSITYPE_VALID)) // gen:d4268446e5de
#[allow(unused_macros)]
macro_rules! MSITYPE_IS_BINARY {
    ($t:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_eq((::win32macros_rust::c_arith::c_and(($t), !MSITYPE_NULLABLE)), (MSITYPE_STRING | MSITYPE_VALID)))
    };
}
#[allow(unused_imports)]
pub(crate) use MSITYPE_IS_BINARY;
// dll/win32/msi/font.c:70: #define SWAPLONG(x) MAKELONG(SWAPWORD(HIWORD(x)), SWAPWORD(LOWORD(x))) // gen:e25586d9ff6a
#[allow(unused_macros)]
macro_rules! SWAPLONG {
    ($x:expr $(,)?) => {
        (MAKELONG!(SWAPWORD!(HIWORD!($x)), SWAPWORD!(LOWORD!($x))))
    };
}
#[allow(unused_imports)]
pub(crate) use SWAPLONG;
// dll/win32/msi/font.c:69: #define SWAPWORD(x) MAKEWORD(HIBYTE(x), LOBYTE(x)) // gen:4bf374c7ae80
#[allow(unused_macros)]
macro_rules! SWAPWORD {
    ($x:expr $(,)?) => {
        (MAKEWORD!(HIBYTE!($x), LOBYTE!($x)))
    };
}
#[allow(unused_imports)]
pub(crate) use SWAPWORD;
// dll/win32/msi/action.c:6751: #define check_flag_combo(x, y) ((x) & ~(y)) == (y) // gen:0c4a620b2e9f
#[allow(unused_macros)]
macro_rules! check_flag_combo {
    ($x:expr, $y:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_eq((::win32macros_rust::c_arith::c_and(($x), ::win32macros_rust::c_arith::c_not(($y)))), ($y)))
    };
}
#[allow(unused_imports)]
pub(crate) use check_flag_combo;
// dll/win32/msi/msipriv.h:1228: header-inline `cost_from_size` // gen:6ceebec202fa
#[allow(dead_code)]
#[inline]
pub unsafe fn cost_from_size(size: INT) -> INT {
    ((size + 4095) & !4095) / 512
}
// dll/win32/msi/msipriv.h:1101: header-inline `msi_disable_fs_redirection` // gen:fca7cb8671c9
#[allow(dead_code)]
#[inline]
pub unsafe fn msi_disable_fs_redirection(package: *mut MSIPACKAGE) {
    if ((is_wow64) != 0) && is_platform_64bit((*package).platform) {
        Wow64DisableWow64FsRedirection(&mut (*package).cookie);
    }
}
// dll/win32/msi/msipriv.h:1105: header-inline `msi_revert_fs_redirection` // gen:c863dbac1127
#[allow(dead_code)]
#[inline]
pub unsafe fn msi_revert_fs_redirection(package: *mut MSIPACKAGE) {
    if ((is_wow64) != 0) && is_platform_64bit((*package).platform) {
        Wow64RevertWow64FsRedirection((*package).cookie);
    }
}
// dll/win32/msi/msipriv.h:1189: header-inline `strdupAtoW` // gen:360a6ca214a5
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupAtoW(str: LPCSTR) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();
    if str.is_null() {
        return ret;
    }
    let len: DWORD = (MultiByteToWideChar(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0)) as DWORD;
    ret = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    if !ret.is_null() {
        MultiByteToWideChar(CP_ACP, 0, str, -1, ret, (len) as i32);
    }
    ret
}
// dll/win32/msi/msipriv.h:1215: header-inline `strdupUtoW` // gen:e595254e86ce
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupUtoW(str: LPCSTR) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();
    if str.is_null() {
        return ret;
    }
    let len: DWORD = (MultiByteToWideChar(CP_UTF8, 0, str, -1, core::ptr::null_mut(), 0)) as DWORD;
    ret = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    if !ret.is_null() {
        MultiByteToWideChar(CP_UTF8, 0, str, -1, ret, (len) as i32);
    }
    ret
}
// dll/win32/msi/msipriv.h:1176: header-inline `strdupWtoA` // gen:b7148e723194
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupWtoA(str: LPCWSTR) -> *mut char {
    let mut ret: *mut char = core::ptr::null_mut();
    if str.is_null() {
        return ret;
    }
    let len: DWORD = (WideCharToMultiByte(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut())) as DWORD;
    ret = malloc(len as usize) as *mut char;
    if !ret.is_null() {
        WideCharToMultiByte(CP_ACP, 0, str, -1, ret as *mut i8, (len) as i32, core::ptr::null_mut(), core::ptr::null_mut());
    }
    ret
}
// dll/win32/msi/msipriv.h:1202: header-inline `strdupWtoU` // gen:854039e00227
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupWtoU(str: LPCWSTR) -> *mut char {
    let mut ret: *mut char = core::ptr::null_mut();
    if str.is_null() {
        return ret;
    }
    let len: DWORD = (WideCharToMultiByte(CP_UTF8, 0, str, -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut())) as DWORD;
    ret = malloc(len as usize) as *mut char;
    if !ret.is_null() {
        WideCharToMultiByte(CP_UTF8, 0, str, -1, ret as LPSTR, (len) as i32, core::ptr::null_mut(), core::ptr::null_mut());
    }
    ret
}
// ==== end port macros ====

// The island declares these module-private structs OPAQUE (msipriv.h only forward-declares
// them; each is defined in its own .c), and its typedefs point at the opaque one: an access
// through `MSITABLE *` or `msi_dialog *` found `_unused: [u8; 0]` (E0609 x400+). Local items
// beat the `types::*` glob, so the typedefs are re-pointed at the full c2rust structs above.
pub type MSITABLE = tagMSITABLE;
pub type msi_dialog = msi_dialog_tag;
// where.c's `struct join_table` (forward-declared in query.h, so opaque in the island).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct join_table {
    pub next: *mut join_table,
    pub view: *mut MSIVIEW,
    pub col_count: UINT,
    pub row_count: UINT,
    pub table_index: UINT,
}

// ---- hand-ported residue (2026-12-05), each against the C named beside it ----

// msi.c's `struct md5_ctx`, which the advapi32 MD5* prototypes copied from tree consensus
// spell MD5_CTX (advapi32-rust's name for the same layout).
pub type MD5_CTX = crate::msi::msi::md5_ctx;

// wininet.h; package.c reads lpszLocalFileName from GetUrlCacheEntryInfoW's buffer.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _INTERNET_CACHE_ENTRY_INFOW {
    pub dwStructSize: DWORD,
    pub lpszSourceUrlName: LPWSTR,
    pub lpszLocalFileName: LPWSTR,
    pub CacheEntryType: DWORD,
    pub dwUseCount: DWORD,
    pub dwHitRate: DWORD,
    pub dwSizeLow: DWORD,
    pub dwSizeHigh: DWORD,
    pub LastModifiedTime: FILETIME,
    pub ExpireTime: FILETIME,
    pub LastAccessTime: FILETIME,
    pub LastSyncTime: FILETIME,
    pub lpHeaderInfo: LPBYTE,
    pub dwHeaderInfoSize: DWORD,
    pub lpszFileExtension: LPWSTR,
    pub dwReserved: DWORD, // union { dwReserved; dwExemptDelta; }: both DWORD
}

// winerror.h: HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER).
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007_007A_u32 as HRESULT;

// msipriv.h's static inline.
#[inline]
pub fn is_platform_64bit(platform: platform) -> bool {
    matches!(platform, PLATFORM_INTEL64 | PLATFORM_X64 | PLATFORM_ARM64)
}

// stdio.h:991's static inline: the counted vswprintf IS _vsnwprintf.
extern "C" {
    pub fn _vsnwprintf(buf: *mut WCHAR, count: usize, fmt: *const WCHAR, args: va_list) -> c_int;
}
#[inline]
pub unsafe fn vswprintf(buf: *mut WCHAR, count: usize, fmt: *const WCHAR, args: va_list) -> c_int {
    _vsnwprintf(buf, count, fmt, args)
}

// commctrl.h; ImageList_AddIcon(himl, hicon) is ImageList_ReplaceIcon(himl, -1, hicon).
extern "system" {
    pub fn ImageList_ReplaceIcon(himl: HIMAGELIST, i: c_int, hicon: HICON) -> c_int;
}

// script.c: IActiveScriptParse is IActiveScriptParse64 under _WIN64, else ...32. The island
// already picks PIActiveScriptParse per arch; the IID and the three call macros follow it.
#[cfg(target_pointer_width = "64")]
pub use crate::types::IID_IActiveScriptParse64 as IID_IActiveScriptParse;
#[cfg(target_pointer_width = "32")]
pub use crate::types::IID_IActiveScriptParse32 as IID_IActiveScriptParse;
pub unsafe fn IActiveScriptParse_Release(This: PIActiveScriptParse) -> ULONG {
    ((*(*This).lpVtbl).Release.unwrap_unchecked())(This)
}
pub unsafe fn IActiveScriptParse_InitNew(This: PIActiveScriptParse) -> HRESULT {
    ((*(*This).lpVtbl).InitNew.unwrap_unchecked())(This)
}
#[allow(clippy::too_many_arguments)]
pub unsafe fn IActiveScriptParse_ParseScriptText(
    This: PIActiveScriptParse,
    pstrCode: LPCOLESTR,
    pstrItemName: LPCOLESTR,
    punkContext: *mut IUnknown,
    pstrDelimiter: LPCOLESTR,
    dwSourceContextCookie: DWORDLONG, // DWORD on the 32-bit interface: the C passes 0
    ulStartingLineNumber: ULONG,
    dwFlags: DWORD,
    pvarResult: *mut VARIANT,
    pexcepinfo: *mut EXCEPINFO,
) -> HRESULT {
    ((*(*This).lpVtbl).ParseScriptText.unwrap_unchecked())(
        This,
        pstrCode,
        pstrItemName,
        punkContext,
        pstrDelimiter,
        dwSourceContextCookie as _,
        ulStartingLineNumber,
        dwFlags,
        pvarResult,
        pexcepinfo,
    )
}
