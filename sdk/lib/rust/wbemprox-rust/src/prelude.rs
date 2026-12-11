//! wbemprox-rust prelude — the single import surface the translated modules use.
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
pub const SECURITY_MAX_SID_SIZE: u32 = 0x44; // clang, security.c
pub const VT_BOOL: i32 = 0xB; // clang, query.c
pub const VT_BSTR: i32 = 8; // clang, process.c
pub const VT_I1: i32 = 0x10; // clang, query.c
pub const VT_I2: i32 = 2; // clang, query.c
pub const VT_I4: i32 = 3; // clang, query.c
pub const VT_I8: i32 = 0x14; // clang, query.c
pub const VT_NULL: i32 = 1; // clang, query.c
pub const VT_R4: i32 = 4; // clang, query.c
pub const VT_UI1: i32 = 0x11; // clang, query.c
pub const VT_UI2: i32 = 0x12; // clang, query.c
pub const VT_UI4: i32 = 0x13; // clang, process.c
pub const VT_UI8: i32 = 0x15; // clang, query.c
// ==== end port facts ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ADS_RIGHT_ACTRL_DS_LIST: __WIDL_iads_generated_name_0000000D = __WIDL_iads_generated_name_0000000D_ADS_RIGHT_ACTRL_DS_LIST; // island enum // gen:48847d673429
pub const ADS_RIGHT_DS_CREATE_CHILD: __WIDL_iads_generated_name_0000000D = __WIDL_iads_generated_name_0000000D_ADS_RIGHT_DS_CREATE_CHILD; // island enum // gen:8813eead9269
pub const ADS_RIGHT_DS_DELETE_CHILD: __WIDL_iads_generated_name_0000000D = __WIDL_iads_generated_name_0000000D_ADS_RIGHT_DS_DELETE_CHILD; // island enum // gen:98d9a473530a
pub const ADS_RIGHT_DS_READ_PROP: __WIDL_iads_generated_name_0000000D = __WIDL_iads_generated_name_0000000D_ADS_RIGHT_DS_READ_PROP; // island enum // gen:35cec2e85e46
pub const ADS_RIGHT_DS_SELF: __WIDL_iads_generated_name_0000000D = __WIDL_iads_generated_name_0000000D_ADS_RIGHT_DS_SELF; // island enum // gen:f59fea9e0855
pub const ADS_RIGHT_DS_WRITE_PROP: __WIDL_iads_generated_name_0000000D = __WIDL_iads_generated_name_0000000D_ADS_RIGHT_DS_WRITE_PROP; // island enum // gen:9ecdd180ac4b
pub const AF_INET6: u32 = 23; // dnsapi-rust/src/types_amd64.rs // gen:67b841f443c8
pub const AF_INET: u32 = 2; // dnsapi-rust/src/types_amd64.rs // gen:ebef48e13cd0
pub const AF_UNSPEC: u32 = 0; // dnsapi-rust/src/types_amd64.rs // gen:c823b5674028
pub const BITSPIXEL: u32 = 12; // access-rust/src/types_amd64.rs // gen:f453dd3e71c5
pub const CIM_BOOLEAN: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_BOOLEAN; // island enum // gen:c581be499508
pub const CIM_DATETIME: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_DATETIME; // island enum // gen:aa5459f82b50
pub const CIM_FLAG_ARRAY: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_FLAG_ARRAY; // island enum // gen:baecc51c888d
pub const CIM_ILLEGAL: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_ILLEGAL; // island enum // gen:d66a297a53f1
pub const CIM_REAL32: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_REAL32; // island enum // gen:44b49b21370b
pub const CIM_REFERENCE: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_REFERENCE; // island enum // gen:c7a2db333bfb
pub const CIM_SINT16: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_SINT16; // island enum // gen:3f5850fc9847
pub const CIM_SINT32: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_SINT32; // island enum // gen:7a27c11e10e8
pub const CIM_SINT64: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_SINT64; // island enum // gen:143d533e4756
pub const CIM_SINT8: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_SINT8; // island enum // gen:3144ef9de7a6
pub const CIM_STRING: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_STRING; // island enum // gen:c3cfbb154b76
pub const CIM_UINT16: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_UINT16; // island enum // gen:fff02c512c6e
pub const CIM_UINT32: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_UINT32; // island enum // gen:0aba4c6c774c
pub const CIM_UINT64: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_UINT64; // island enum // gen:ff6b6f2b8070
pub const CIM_UINT8: tag_CIMTYPE_ENUMERATION = tag_CIMTYPE_ENUMERATION_CIM_UINT8; // island enum // gen:09226f6f6711
pub const DEVPROP_TYPE_STRING: u32 = 18; // setupapi-rust/src/types_amd64.rs // gen:abdefcc78f34
pub const DEVPROP_TYPE_STRING_LIST: u32 = 8210; // setupapi-rust/src/types_amd64.rs // gen:f7e8cb23fcf1
pub const EXPR_BVAL: expr_type = expr_type_EXPR_BVAL; // island enum // gen:61174d49d016
pub const EXPR_COMPLEX: expr_type = expr_type_EXPR_COMPLEX; // island enum // gen:8c8bcf10bf33
pub const EXPR_IVAL: expr_type = expr_type_EXPR_IVAL; // island enum // gen:8345975fc8d7
pub const EXPR_PROPVAL: expr_type = expr_type_EXPR_PROPVAL; // island enum // gen:7319bda515e1
pub const EXPR_SVAL: expr_type = expr_type_EXPR_SVAL; // island enum // gen:18e9d0240305
pub const EXPR_UNARY: expr_type = expr_type_EXPR_UNARY; // island enum // gen:1f6f3a3ad43a
pub const FILE_ALL_ACCESS: u32 = 2032127; // autochk-rust/src/prelude.rs // gen:c3b2e0bbf111
pub const FILL_STATUS_FAILED: fill_status = fill_status_FILL_STATUS_FAILED; // island enum // gen:248d8eb1eaa7
pub const FILL_STATUS_FILTERED: fill_status = fill_status_FILL_STATUS_FILTERED; // island enum // gen:c7f2e1db52c8
pub const FILL_STATUS_UNFILTERED: fill_status = fill_status_FILL_STATUS_UNFILTERED; // island enum // gen:576a4c4260d0
pub const HORZRES: u32 = 8; // access-rust/src/types_amd64.rs // gen:546670a79e04
pub const INET_ADDRSTRLEN: u32 = 22; // iphlpapi-rust/src/types_amd64.rs // gen:ba463a2daa05
pub const IfOperStatusDown: IF_OPER_STATUS = IF_OPER_STATUS_IfOperStatusDown; // island enum // gen:51b87bfd0a66
pub const IfOperStatusUp: IF_OPER_STATUS = IF_OPER_STATUS_IfOperStatusUp; // island enum // gen:2de74fe2af2d
pub const LOGPIXELSX: u32 = 88; // access-rust/src/types_amd64.rs // gen:b5d0fc7f5c8d
pub const NI_MAXHOST: u32 = 1025; // dnsapi-rust/src/types_amd64.rs // gen:f4c52f0ee5a0
pub const NI_NAMEREQD: u32 = 4; // dnsapi-rust/src/types_amd64.rs // gen:c078e8944a4a
pub const OP_AND: operator = operator_OP_AND; // island enum // gen:caf994c8e1f0
pub const OP_EQ: operator = operator_OP_EQ; // island enum // gen:cf65804f93ae
pub const OP_GE: operator = operator_OP_GE; // island enum // gen:192d4e6538dd
pub const OP_GT: operator = operator_OP_GT; // island enum // gen:5503a2f856de
pub const OP_ISNULL: operator = operator_OP_ISNULL; // island enum // gen:aade45b4f15e
pub const OP_LE: operator = operator_OP_LE; // island enum // gen:d05fc1446b36
pub const OP_LIKE: operator = operator_OP_LIKE; // island enum // gen:d73bc1368194
pub const OP_LT: operator = operator_OP_LT; // island enum // gen:b2bd8e5b2ee2
pub const OP_NE: operator = operator_OP_NE; // island enum // gen:59c037c530aa
pub const OP_NOT: operator = operator_OP_NOT; // island enum // gen:c3765b594a0a
pub const OP_NOTNULL: operator = operator_OP_NOTNULL; // island enum // gen:16c10c45d1fe
pub const OP_OR: operator = operator_OP_OR; // island enum // gen:9a2f7db557e5
pub const PARAM_IN: param_direction = param_direction_PARAM_IN; // island enum // gen:469d03ebf17d
pub const PARAM_OUT: param_direction = param_direction_PARAM_OUT; // island enum // gen:acf663211244
pub const POLICY_ALL_ACCESS: u32 = 987135; // advapi32-sys/src/bindgen_amd64.rs // gen:c9e9ac1eb058
pub const PropertyStandardQuery: _STORAGE_QUERY_TYPE = _STORAGE_QUERY_TYPE_PropertyStandardQuery; // island enum // gen:7fe150332ba5
pub const RPC_C_AUTHN_LEVEL_NONE: u32 = 1; // credui-rust/src/types_amd64.rs // gen:eeca90e2c27e
pub const RPC_C_AUTHN_NONE: u32 = 0; // credui-rust/src/types_amd64.rs // gen:80b39b5d343e
pub const RPC_C_AUTHZ_NONE: u32 = 0; // credui-rust/src/types_amd64.rs // gen:120d6ba70d49
pub const RPC_C_IMP_LEVEL_DEFAULT: u32 = 0; // credui-rust/src/types_amd64.rs // gen:1bc48d214f93
pub const RRF_SUBKEY_WOW6432KEY: u32 = 131072; // mfplat-rust/src/types_amd64.rs // gen:92f703b67f9b
pub const RRF_SUBKEY_WOW6464KEY: u32 = 65536; // mfplat-rust/src/types_amd64.rs // gen:dd35766aec9a
pub const SC_ENUM_PROCESS_INFO: _SC_ENUM_TYPE = _SC_ENUM_TYPE_SC_ENUM_PROCESS_INFO; // island enum // gen:1b6f302baf6b
pub const StorageDeviceProperty: _STORAGE_PROPERTY_ID = _STORAGE_PROPERTY_ID_StorageDeviceProperty; // island enum // gen:f18c490f5aa3
pub const VERTRES: u32 = 10; // access-rust/src/types_amd64.rs // gen:f4c8539c1a2b
pub const VIEW_TYPE_ASSOCIATORS: view_type = view_type_VIEW_TYPE_ASSOCIATORS; // island enum // gen:71f631100923
pub const VIEW_TYPE_SELECT: view_type = view_type_VIEW_TYPE_SELECT; // island enum // gen:d1ce1edfebec
pub const VT_ARRAY: VARTYPE = 0x2000; // activeds-rust/src/prelude.rs // gen:a9097ddff745
pub const VT_EMPTY: u16 = 0; // cabview-rust/src/prelude.rs // gen:cd816230e75b
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub const WBEMPROX_NAMESPACE_CIMV2: wbm_namespace = wbm_namespace_WBEMPROX_NAMESPACE_CIMV2; // island enum // gen:7e046f1d75f2
pub const WBEMPROX_NAMESPACE_LAST: wbm_namespace = wbm_namespace_WBEMPROX_NAMESPACE_LAST; // island enum // gen:4c69998c7b9e
pub const WBEM_E_FAILED: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_FAILED; // island enum // gen:9ccec16ed4b7
pub const WBEM_E_INVALID_CLASS: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_CLASS; // island enum // gen:5d3be0e9f4f5
pub const WBEM_E_INVALID_METHOD: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_METHOD; // island enum // gen:310a948e396a
pub const WBEM_E_INVALID_NAMESPACE: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_NAMESPACE; // island enum // gen:b898e63706bd
pub const WBEM_E_INVALID_OBJECT_PATH: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_OBJECT_PATH; // island enum // gen:fe344ab59011
pub const WBEM_E_INVALID_PARAMETER: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_PARAMETER; // island enum // gen:8cd25351c0aa
pub const WBEM_E_INVALID_QUERY: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_QUERY; // island enum // gen:fe29be0e4db5
pub const WBEM_E_INVALID_QUERY_TYPE: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_INVALID_QUERY_TYPE; // island enum // gen:853fcf65c12c
pub const WBEM_E_NOT_FOUND: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_NOT_FOUND; // island enum // gen:6ffe4e0cec5e
pub const WBEM_E_NOT_SUPPORTED: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_NOT_SUPPORTED; // island enum // gen:ef7a574752a9
pub const WBEM_E_TRANSPORT_FAILURE: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_TRANSPORT_FAILURE; // island enum // gen:b991e14bc5f3
pub const WBEM_E_TYPE_MISMATCH: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_E_TYPE_MISMATCH; // island enum // gen:077ac80a319f
pub const WBEM_FLAG_ALWAYS: tag_WBEM_CONDITION_FLAG_TYPE = tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_ALWAYS; // island enum // gen:7b3b32c2a706
pub const WBEM_FLAG_NONSYSTEM_ONLY: tag_WBEM_CONDITION_FLAG_TYPE = tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_NONSYSTEM_ONLY; // island enum // gen:51d534bbb7bd
pub const WBEM_FLAG_SYSTEM_ONLY: tag_WBEM_CONDITION_FLAG_TYPE = tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_SYSTEM_ONLY; // island enum // gen:640379220ac5
pub const WBEM_FLAVOR_FLAG_PROPAGATE_TO_INSTANCE: tag_WBEM_FLAVOR_TYPE = tag_WBEM_FLAVOR_TYPE_WBEM_FLAVOR_FLAG_PROPAGATE_TO_INSTANCE; // island enum // gen:ed9d55104e5b
pub const WBEM_FLAVOR_NOT_OVERRIDABLE: tag_WBEM_FLAVOR_TYPE = tag_WBEM_FLAVOR_TYPE_WBEM_FLAVOR_NOT_OVERRIDABLE; // island enum // gen:9e47c081d1b2
pub const WBEM_FLAVOR_ORIGIN_PROPAGATED: tag_WBEM_FLAVOR_TYPE = tag_WBEM_FLAVOR_TYPE_WBEM_FLAVOR_ORIGIN_PROPAGATED; // island enum // gen:ab75f827b608
pub const WBEM_FLAVOR_ORIGIN_SYSTEM: tag_WBEM_FLAVOR_TYPE = tag_WBEM_FLAVOR_TYPE_WBEM_FLAVOR_ORIGIN_SYSTEM; // island enum // gen:e5d467f40066
pub const WBEM_GENUS_INSTANCE: tag_WBEM_GENUS_TYPE = tag_WBEM_GENUS_TYPE_WBEM_GENUS_INSTANCE; // island enum // gen:001f5563efc2
pub const WBEM_INFINITE: tag_WBEM_TIMEOUT_TYPE = tag_WBEM_TIMEOUT_TYPE_WBEM_INFINITE; // island enum // gen:bb9345498c29
pub const WBEM_MASK_CONDITION_ORIGIN: tag_WBEM_CONDITION_FLAG_TYPE = tag_WBEM_CONDITION_FLAG_TYPE_WBEM_MASK_CONDITION_ORIGIN; // island enum // gen:a252d309db7d
pub const WBEM_NO_ERROR: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_NO_ERROR; // island enum // gen:68a0f2ddf684
pub const WBEM_STATUS_COMPLETE: tag_WBEM_STATUS_TYPE = tag_WBEM_STATUS_TYPE_WBEM_STATUS_COMPLETE; // island enum // gen:cc25d3d4e25d
pub const WBEM_S_FALSE: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_S_FALSE; // island enum // gen:0bc9c9d6ed2a
pub const WBEM_S_NO_ERROR: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_S_NO_ERROR; // island enum // gen:d2b0e9a9e2a8
pub const WBEM_S_NO_MORE_DATA: tag_WBEMSTATUS = tag_WBEMSTATUS_WBEM_S_NO_MORE_DATA; // island enum // gen:514e141d41b9
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn __wine_register_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:dc8ad721bc93
    pub fn __wine_unregister_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:b6b85bb09cf2
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
    pub fn swscanf(_Src: *const wchar_t, _Format: *const wchar_t, ...) -> ::core::ffi::c_int; // winsrv-sys/src/bindgen_i386.rs // gen:95d2dbe95ced
    pub fn towupper(c: wint_t) -> wint_t; // at-rust/src/prelude.rs // gen:5ec8b0002df2
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcsdup(s: *const u16) -> *mut u16; // mf-rust/src/prelude.rs // gen:ed586c0aebe1
    pub fn wcsicmp(a: *const u16, b: *const u16) -> c_int; // browser-rust/src/prelude.rs // gen:d9102022f7d3
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcslwr(_Str: *mut wchar_t) -> *mut wchar_t; // crypt32-rust/src/prelude.rs // gen:ff73eb7f3321
    pub fn wcsnicmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> c_int; // crt-shared-rust/src/prelude.rs // gen:1a5324f4d6fe
    pub fn wcsstr(haystack: LPCWSTR, needle: LPCWSTR) -> LPWSTR; // appwiz-rust/src/prelude.rs // gen:27e3f6f3f416
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static IID_IClientSecurity: GUID; // aclui-rust/src/types_amd64.rs // gen:cf9efe7e43ee
}
extern "system" {
    pub fn AddAccessAllowedAceEx( arg1: PACL, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: PSID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6affab193d07
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CloseServiceHandle(arg1: SC_HANDLE) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:6e654d4a374c
    pub fn ControlService(arg1: SC_HANDLE, arg2: DWORD, arg3: LPSERVICE_STATUS) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:788d16b8acec
    pub fn ConvertInterfaceLuidToGuid(InterfaceLuid: *const u64, InterfaceGuid: *mut GUID,) -> u32; // iphlpapi-rust/src/iphlpapi/luid.rs // gen:c076f0bcafe7
    pub fn ConvertLengthToIpv4Mask(MaskLength: u32, Mask: *mut u32) -> u32; // iphlpapi-rust/src/iphlpapi/luid.rs // gen:38e060802c86
    pub fn ConvertStringSidToSidW(arg1: LPCWSTR, arg2: *mut PSID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e46858de8642
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateProcessW( arg1: LPCWSTR, arg2: LPWSTR, arg3: LPSECURITY_ATTRIBUTES, arg4: LPSECURITY_ATTRIBUTES, arg5: BOOL, arg6: DWORD, arg7: PVOID, arg8: LPCWSTR, arg9: LPSTARTUPINFOW, arg10: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fd1fce13f31c
    pub fn CreateToolhelp32Snapshot(arg1: DWORD, arg2: DWORD) -> HANDLE; // drwtsn32-rust/src/types_i386.rs // gen:038d0c3643e5
    pub fn CreateWellKnownSid( arg1: WELL_KNOWN_SID_TYPE, arg2: PSID, arg3: PSID, arg4: *mut DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:337ea3ca0e86
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeviceIoControl( hDevice: *mut c_void, dwIoControlCode: u32, lpInBuffer: *mut c_void, nInBufferSize: u32, lpOutBuffer: *mut c_void, nOutBufferSize: u32, lpBytesReturned: LPDWORD, lpOverlapped: LPOVERLAPPED, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:523363eea6c6
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EnumPrintersW( Flags: DWORD, Name: LPWSTR, Level: DWORD, pPrinterEnum: LPBYTE, cbBuf: DWORD, pcbNeeded: LPDWORD, pcReturned: LPDWORD, ) -> WINBOOL; // setupapi-rust/src/types_i386.rs // gen:386bd3eb7136
    pub fn EnumServicesStatusExW( hSCManager: SC_HANDLE, InfoLevel: SC_ENUM_TYPE, dwServiceType: DWORD, dwServiceState: DWORD, lpServices: LPBYTE, cbBufSize: DWORD, pcbBytesNeeded: LPDWORD, lpServicesReturned: LPDWORD, lpResumeHandle: LPDWORD, pszGroupName: LPCWSTR, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:49cf29ffe8ee
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindFirstVolumeW(arg1: LPWSTR, arg2: DWORD) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1a221917bf67
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn FindNextVolumeW(arg1: HANDLE, arg2: LPWSTR, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9370e44b0390
    pub fn FindVolumeClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6aad45b95d86
    pub fn GetACP() -> UINT; // desk-rust/src/types_i386.rs // gen:5a3b24df4650
    pub fn GetAdaptersAddresses( arg1: ULONG, arg2: ULONG, arg3: PVOID, arg4: PIP_ADAPTER_ADDRESSES, arg5: PULONG, ) -> DWORD; // tracert-rust/src/types_i386.rs // gen:7c01f255ae09
    pub fn GetCommandLineW() -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:127f73cc1f5f
    pub fn GetComputerNameW(lpBuffer: LPWSTR, nSize: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e1c183be5b2a
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetDiskFreeSpaceExW( arg1: LPCWSTR, arg2: PULARGE_INTEGER, arg3: PULARGE_INTEGER, arg4: PULARGE_INTEGER, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:97f360d11314
    pub fn GetDriveTypeW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:94e1e8f87ab0
    pub fn GetEnvironmentVariableW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:320968944414
    pub fn GetFileTime(arg1: HANDLE, arg2: LPFILETIME, arg3: LPFILETIME, arg4: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b57e38b02ea4
    pub fn GetFileVersionInfoSizeW(arg1: LPCWSTR, arg2: PDWORD) -> DWORD; // drwtsn32-rust/src/types_i386.rs // gen:900d32fd18f5
    pub fn GetFileVersionInfoW(arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: PVOID) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:30676ff976f3
    pub fn GetIpForwardTable(arg1: PMIB_IPFORWARDTABLE, arg2: PULONG, arg3: BOOL) -> DWORD; // netshell-rust/src/types_i386.rs // gen:4f49eeb8dde2
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLengthSid(arg1: PSID) -> DWORD; // aclui-rust/src/types_i386.rs // gen:858c800d61a4
    pub fn GetLocalTime(arg1: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:12c71e2e89e2
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetLogicalDrives() -> DWORD; // aclui-rust/src/types_i386.rs // gen:368b62fffa79
    pub fn GetLogicalProcessorInformationEx(RelationshipType: u32, Buffer: *mut c_void, ReturnedLength: *mut DWORD,) -> BOOL; // kernel32-rust/src/client/vista_ex.rs // gen:860fb2c1f0d8
    pub fn GetNameInfoW( pSockaddr: *const SOCKADDR, SockaddrLength: ::core::ffi::c_int, pNodeBuffer: PWCHAR, NodeBufferSize: DWORD, pServiceBuffer: PWCHAR, ServiceBufferSize: DWORD, Flags: INT, ) -> INT; // tracert-rust/src/types_i386.rs // gen:727c4c661994
    pub fn GetSecurityDescriptorLength(arg1: PSECURITY_DESCRIPTOR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:bbdee9516bb7
    pub fn GetSystemDefaultLangID() -> LANGID; // desk-rust/src/types_i386.rs // gen:8f5f3baecf12
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetSystemFirmwareTable( FirmwareTableProviderSignature: DWORD, FirmwareTableID: DWORD, pFirmwareTableBuffer: PVOID, BufferSize: DWORD, ) -> UINT; // aclui-rust/src/types_i386.rs // gen:f9f590d1f612
    pub fn GetTimeZoneInformation(arg1: LPTIME_ZONE_INFORMATION) -> DWORD; // aclui-rust/src/types_i386.rs // gen:69f9498952bb
    pub fn GetUserNameW(lpBuffer: LPWSTR, pcbBuffer: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1e2aae1e0aa2
    pub fn GetVolumeInformationW( arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD, arg4: PDWORD, arg5: PDWORD, arg6: PDWORD, arg7: LPWSTR, arg8: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8adf48b45860
    pub fn GetVolumePathNamesForVolumeNameW( arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD, arg4: PDWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d76e040e081f
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn GlobalMemoryStatusEx(arg1: LPMEMORYSTATUSEX) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8cb4f652cb9e
    pub fn InitializeAcl(arg1: PACL, arg2: DWORD, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6b99e1f6f8f
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn InitializeSecurityDescriptor(arg1: PSECURITY_DESCRIPTOR, arg2: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:729c1a54fbfc
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn LsaClose(arg1: LSA_HANDLE) -> NTSTATUS; // aclui-rust/src/types_i386.rs // gen:1264a9ae8d2b
    pub fn LsaFreeMemory(arg1: PVOID) -> NTSTATUS; // aclui-rust/src/types_i386.rs // gen:5cc88fe1e6ec
    pub fn LsaLookupSids( arg1: LSA_HANDLE, arg2: ULONG, arg3: *mut PSID, arg4: *mut PLSA_REFERENCED_DOMAIN_LIST, arg5: *mut PLSA_TRANSLATED_NAME, ) -> NTSTATUS; // aclui-rust/src/types_i386.rs // gen:9da26c0d1b2c
    pub fn LsaOpenPolicy( arg1: PLSA_UNICODE_STRING, arg2: PLSA_OBJECT_ATTRIBUTES, arg3: ACCESS_MASK, arg4: PLSA_HANDLE, ) -> NTSTATUS; // aclui-rust/src/types_i386.rs // gen:1e358fe4626f
    pub fn MakeSelfRelativeSD( arg1: PSECURITY_DESCRIPTOR, arg2: PSECURITY_DESCRIPTOR, arg3: PDWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0bb31b7c1a62
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OpenProcess(arg1: DWORD, arg2: BOOL, arg3: DWORD) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1a246a26c648
    pub fn OpenSCManagerW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:9db8bd5c5349
    pub fn OpenServiceW(arg1: SC_HANDLE, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:f69ee0f3e04d
    pub fn Process32FirstW(arg1: HANDLE, arg2: LPPROCESSENTRY32W) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:d044ce34bff4
    pub fn Process32NextW(arg1: HANDLE, arg2: LPPROCESSENTRY32W) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:6c066951fcf0
    pub fn QueryFullProcessImageNameW(hProcess: HANDLE, dwFlags: DWORD, lpExeName: LPWSTR, lpdwSize: PDWORD,) -> BOOL; // kernel32-vista-rust/src/vista.rs // gen:d98ce2e0336f
    pub fn QueryServiceConfigW( hService: SC_HANDLE, lpServiceConfig: LPQUERY_SERVICE_CONFIGW, cbBufSize: DWORD, pcbBytesNeeded: LPDWORD, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:15958d819838
    pub fn QueueUserWorkItem(arg1: LPTHREAD_START_ROUTINE, arg2: PVOID, arg3: ULONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ce48ecbbe986
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, samDesired: REGSAM, Reserved: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e5cfb6a60264
    pub fn RegEnumKeyW(hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, cchName: DWORD) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:28185a2f7567
    pub fn RegEnumValueW( hKey: HKEY, dwIndex: DWORD, lpValueName: LPWSTR, lpcchValueName: LPDWORD, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:9e72c4863aed
    pub fn RegGetValueW( hkey: HKEY, lpSubKey: LPCWSTR, lpValue: LPCWSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6b953dafc98b
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetKeyValueW( hKey: HKEY, lpSubKey: LPCWSTR, lpValueName: LPCWSTR, dwType: DWORD, lpData: LPCVOID, cbData: DWORD, ) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:a278e5201b04
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreateVector(arg1: ::core::ffi::c_ushort, arg2: LONG, arg3: ULONG) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:f479b416d4f8
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayGetElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:932313bd6183
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayGetVartype(arg1: *mut SAFEARRAY, arg2: *mut VARTYPE) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:c372f24fd93d
    pub fn SafeArrayPutElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:1d9ade71e88e
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetSecurityDescriptorDacl( arg1: PSECURITY_DESCRIPTOR, arg2: BOOL, arg3: PACL, arg4: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f3432952b9cd
    pub fn SetSecurityDescriptorGroup(arg1: PSECURITY_DESCRIPTOR, arg2: PSID, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:059b271f394c
    pub fn SetSecurityDescriptorOwner(arg1: PSECURITY_DESCRIPTOR, arg2: PSID, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:35c910704961
    pub fn SetupDiDestroyDeviceInfoList(arg1: HDEVINFO) -> BOOL; // desk-rust/src/types_i386.rs // gen:15e76b552f4a
    pub fn SetupDiEnumDeviceInfo(arg1: HDEVINFO, arg2: DWORD, arg3: PSP_DEVINFO_DATA) -> BOOL; // desk-rust/src/types_i386.rs // gen:027fbaaa4508
    pub fn SetupDiGetClassDevsW( arg1: *const GUID, arg2: PCWSTR, arg3: HWND, arg4: DWORD, ) -> HDEVINFO; // desk-rust/src/types_i386.rs // gen:5941b69d4116
    pub fn SetupDiGetDeviceInstanceIdW( DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, DeviceInstanceId: PWSTR, DeviceInstanceIdSize: DWORD, RequiredSize: PDWORD, ) -> BOOL; // desk-rust/src/types_i386.rs // gen:14abf7e7739d
    pub fn SetupDiGetDevicePropertyW( DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, PropertyKey: *const DEVPROPKEY, PropertyType: *mut DEVPROPTYPE, PropertyBuffer: PBYTE, PropertyBufferSize: DWORD, RequiredSize: PDWORD, Flags: DWORD, ) -> BOOL; // netshell-rust/src/types_i386.rs // gen:a7a7cabc2e5e
    pub fn StartServiceW( hService: SC_HANDLE, dwNumServiceArgs: DWORD, lpServiceArgVectors: *mut LPCWSTR, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:b8bcf0ee53ce
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn VerQueryValueW(arg1: LPCVOID, arg2: LPCWSTR, arg3: *mut LPVOID, arg4: PUINT) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:259caf971476
    pub fn WSAAddressToStringW( lpsaAddress: LPSOCKADDR, dwAddressLength: DWORD, lpProtocolInfo: LPWSAPROTOCOL_INFOW, lpszAddressString: LPWSTR, lpdwAddressStringLength: LPDWORD, ) -> INT; // tracert-rust/src/types_i386.rs // gen:f42a5366c755
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn Wow64DisableWow64FsRedirection(arg1: *mut PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6ca037e820c8
    pub fn Wow64RevertWow64FsRedirection(arg1: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1b56098f7334
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn ntohl(arg1: ::core::ffi::c_ulong) -> u_long; // netshell-rust/src/types_i386.rs // gen:7ab0896062bb
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::wbemprox::services::WbemContext_create;
pub use crate::wbemprox::wbemlocator::WbemLocator_create;
pub use crate::wbemprox::qualifier::WbemQualifierSet_create;
pub use crate::wbemprox::table::add_table;
pub use crate::wbemprox::query::addref_query;
pub use crate::wbemprox::table::alloc_table;
pub use crate::wbemprox::services::client_security;
pub use crate::wbemprox::table::create_table;
pub use crate::wbemprox::query::exec_query;
pub use crate::wbemprox::table::free_columns;
pub use crate::wbemprox::builtin::free_dynamic_tables;
pub use crate::wbemprox::services::free_path;
pub use crate::wbemprox::table::get_column_index;
pub use crate::wbemprox::table::get_first_key_property;
pub use crate::wbemprox::table::get_method;
pub use crate::wbemprox::table::get_method_name;
pub use crate::wbemprox::builtin::get_namespace_from_string;
pub use crate::wbemprox::services::get_object;
pub use crate::wbemprox::query::get_properties;
pub use crate::wbemprox::query::get_propval;
pub use crate::wbemprox::table::get_type_size;
pub use crate::wbemprox::table::get_value;
pub use crate::wbemprox::table::get_value_bstr;
pub use crate::wbemprox::query::get_view_table;
pub use crate::wbemprox::table::grab_table;
pub use crate::wbemprox::builtin::init_table_list;
pub use crate::wbemprox::query::is_method;
pub use crate::wbemprox::query::is_result_prop;
pub use crate::wbemprox::services::parse_path;
pub use crate::wbemprox::query::put_propval;
pub use crate::wbemprox::services::query_from_path;
pub use crate::wbemprox::query::release_query;
pub use crate::wbemprox::table::release_table;
pub use crate::wbemprox::table::set_value;
pub use crate::wbemprox::query::set_variant;
pub use crate::wbemprox::query::system_props;
pub use crate::wbemprox::query::to_longlong;
pub use crate::wbemprox::query::to_safearray;
pub use crate::wbemprox::query::to_vartype;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// MIB_IPFORWARDTABLE: c2rust, builtin.c
pub type MIB_IPFORWARDTABLE = _MIB_IPFORWARDTABLE;
// smbios_type: c2rust, builtin.c
pub type smbios_type = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn parse_query(_: wbm_namespace, _: *const WCHAR, _: *mut *mut view, _: *mut list) -> HRESULT; // builtin.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // builtin.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // builtin.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // builtin.c
    pub fn wcsupr(_Str: *mut wchar_t) -> *mut wchar_t; // builtin.c
}
extern "system" {
    pub fn GetProductInfo(_: DWORD, _: DWORD, _: DWORD, _: DWORD, _: PDWORD) -> BOOL; // builtin.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_wbemprox: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x62\x65\x6d\x70\x72\x6f\x78\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_wbemprox };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_WbemAdministrativeLocator: GUID = GUID { Data1: 0xcb8555cc, Data2: 0x9128, Data3: 0x11d1, Data4: [0xad, 0x9b, 0x00, 0xc0, 0x4f, 0xd8, 0xfd, 0xff] };
#[no_mangle]
pub static CLSID_WbemLocator: GUID = GUID { Data1: 0x4590f811, Data2: 0x1d3a, Data3: 0x11d0, Data4: [0x89, 0x1f, 0x00, 0xaa, 0x00, 0x4b, 0x2e, 0x24] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_I2 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.iVal }; } // gen:de2ee070a5e0
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_UI2 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.uiVal }; } // gen:107b1969f865
#[macro_export] macro_rules! V_UI4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ulVal }; } // gen:419fb51bc82e
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const COLE_DEFAULT_PRINCIPAL: *mut OLECHAR = (((-(1 as c_int))) as *mut OLECHAR); // gen:e74507ca2926
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:850fb098816d
pub unsafe fn IClientSecurity_AddRef(This: *mut IClientSecurity) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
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
#[inline] // gen:b84d8348dc9a
pub unsafe fn IWbemClassObject_AddRef(This: *mut IWbemClassObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c2e50052c406
pub unsafe fn IWbemClassObject_Get(This: *mut IWbemClassObject, wszName: LPCWSTR, lFlags: LONG, pVal: *mut VARIANT, pType: *mut CIMTYPE, plFlavor: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Get.unwrap_unchecked())(This, wszName, lFlags, pVal, pType, plFlavor) } // widl C wrapper
#[inline] // gen:91e49e776f97
pub unsafe fn IWbemClassObject_GetNames(This: *mut IWbemClassObject, wszQualifierName: LPCWSTR, lFlags: LONG, pQualifierVal: *mut VARIANT, pNames: *mut *mut SAFEARRAY) -> HRESULT { ((*(*This).lpVtbl).GetNames.unwrap_unchecked())(This, wszQualifierName, lFlags, pQualifierVal, pNames) } // widl C wrapper
#[inline] // gen:2942e2c65472
pub unsafe fn IWbemClassObject_Put(This: *mut IWbemClassObject, wszName: LPCWSTR, lFlags: LONG, pVal: *mut VARIANT, Type: CIMTYPE) -> HRESULT { ((*(*This).lpVtbl).Put.unwrap_unchecked())(This, wszName, lFlags, pVal, Type) } // widl C wrapper
#[inline] // gen:4e1d94f7c552
pub unsafe fn IWbemClassObject_Release(This: *mut IWbemClassObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f889040d6c23
pub unsafe fn IWbemClassObject_SpawnInstance(This: *mut IWbemClassObject, lFlags: LONG, ppNewInstance: *mut *mut IWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).SpawnInstance.unwrap_unchecked())(This, lFlags, ppNewInstance) } // widl C wrapper
#[inline] // gen:1088f79d498a
pub unsafe fn IWbemContext_AddRef(This: *mut IWbemContext) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:245ff2c75bbf
pub unsafe fn IWbemContext_Clone(This: *mut IWbemContext, ppNewCopy: *mut *mut IWbemContext) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppNewCopy) } // widl C wrapper
#[inline] // gen:a73e1222fb13
pub unsafe fn IWbemContext_GetValue(This: *mut IWbemContext, wszName: LPCWSTR, lFlags: LONG, pValue: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, wszName, lFlags, pValue) } // widl C wrapper
#[inline] // gen:759877642c82
pub unsafe fn IWbemContext_Release(This: *mut IWbemContext) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6f02945ff431
pub unsafe fn IWbemContext_SetValue(This: *mut IWbemContext, wszName: LPCWSTR, lFlags: LONG, pValue: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).SetValue.unwrap_unchecked())(This, wszName, lFlags, pValue) } // widl C wrapper
#[inline] // gen:9567ce83f6d9
pub unsafe fn IWbemLocator_AddRef(This: *mut IWbemLocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5392afb8112
pub unsafe fn IWbemObjectSink_AddRef(This: *mut IWbemObjectSink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ceec51d414e7
pub unsafe fn IWbemObjectSink_Indicate(This: *mut IWbemObjectSink, lObjectCount: LONG, apObjArray: *mut *mut IWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).Indicate.unwrap_unchecked())(This, lObjectCount, apObjArray) } // widl C wrapper
#[inline] // gen:627156196804
pub unsafe fn IWbemObjectSink_QueryInterface(This: *mut IWbemObjectSink, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:282c739de3bb
pub unsafe fn IWbemObjectSink_Release(This: *mut IWbemObjectSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0c831aa043e7
pub unsafe fn IWbemObjectSink_SetStatus(This: *mut IWbemObjectSink, lFlags: LONG, hResult: HRESULT, strParam: BSTR, pObjParam: *mut IWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).SetStatus.unwrap_unchecked())(This, lFlags, hResult, strParam, pObjParam) } // widl C wrapper
#[inline] // gen:6a200c1b70d5
pub unsafe fn IWbemQualifierSet_AddRef(This: *mut IWbemQualifierSet) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4664015d6755
pub unsafe fn IWbemServices_AddRef(This: *mut IWbemServices) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const STATUS_NONE_MAPPED: NTSTATUS = 0xc0000073usize as NTSTATUS; // gen:a337113d7133
pub const STATUS_SOME_NOT_MAPPED: NTSTATUS = 0x107usize as NTSTATUS; // gen:eaadc8640958
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{V_ARRAY, V_BOOL, V_BSTR, V_I2, V_I4, V_UI2, V_UI4, V_UNKNOWN, V_VT, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/wbemprox/wbemprox_private.h:283: header-inline `heap_strdupAW` // gen:864672197c17
#[allow(dead_code)]
#[inline]
pub unsafe fn heap_strdupAW(src: *const char) -> *mut WCHAR {
    let mut len: INT;
    let mut dst: *mut WCHAR;
    if src.is_null() {
        return core::ptr::null_mut();
    }
    len = MultiByteToWideChar(CP_ACP, 0, src as *const i8, -1, core::ptr::null_mut(), 0);
    dst = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if !dst.is_null() {
        MultiByteToWideChar(CP_ACP, 0, src as *const i8, -1, dst, len);
    }
    dst
}
// dll/win32/wbemprox/wbemprox_private.h:293: header-inline `is_digit` // gen:170045b3a61f
#[allow(dead_code)]
#[inline]
pub unsafe fn is_digit(c: WCHAR) -> BOOL {
    ((b'0' as WCHAR) <= c && c <= (b'9' as WCHAR)) as BOOL
}
// ==== end port macros ====

// winioctl.h CTL_CODEs the island does not carry (values checked against the headers'
// own expansion: CTL_CODE(IOCTL_DISK_BASE=7, 0x28, METHOD_BUFFERED, FILE_ANY_ACCESS) and
// CTL_CODE(IOCTL_STORAGE_BASE=0x2d, 0x500, METHOD_BUFFERED, FILE_ANY_ACCESS)).
pub const IOCTL_DISK_GET_DRIVE_GEOMETRY_EX: DWORD = 0x0007_00A0;
pub const IOCTL_STORAGE_QUERY_PROPERTY: DWORD = 0x002D_1400;
