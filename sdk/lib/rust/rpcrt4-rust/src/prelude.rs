//! rpcrt4-rust prelude — the single import surface the translated modules use.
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
pub const EPT_NT_CANT_CREATE: NTSTATUS = 0xC002004C_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const EPT_NT_CANT_PERFORM_OP: NTSTATUS = 0xC0020035_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const EPT_NT_INVALID_ENTRY: NTSTATUS = 0xC0020034_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const EPT_NT_NOT_REGISTERED: NTSTATUS = 0xC0020036_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const EXCEPTION_ILLEGAL_INSTRUCTION: DWORD = 0xC000001D; // clang, rpc_epmap.c
pub const FC_CONSTANT_CONFORMANCE: u8 = 0x40; // clang, ndr_marshall.c
pub const FC_NORMAL_CONFORMANCE: u8 = 0; // clang, ndr_marshall.c
pub const FC_POINTER_CONFORMANCE: u8 = 0x10; // clang, ndr_marshall.c
pub const FC_TOP_LEVEL_CONFORMANCE: u8 = 0x20; // clang, ndr_marshall.c
pub const FC_TOP_LEVEL_MULTID_CONFORMANCE: u8 = 0x80; // clang, ndr_marshall.c
pub const RPC_NT_ADDRESS_ERROR: NTSTATUS = 0xC0020045_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_ALREADY_LISTENING: NTSTATUS = 0xC002000E_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_ALREADY_REGISTERED: NTSTATUS = 0xC002000C_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_BAD_STUB_DATA: NTSTATUS = 0xC003000C_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_BINDING_HAS_NO_AUTH: NTSTATUS = 0xC002002F_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_BYTE_COUNT_TOO_SMALL: NTSTATUS = 0xC003000B_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_CALL_CANCELLED: NTSTATUS = 0xC0020050_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_CALL_FAILED: NTSTATUS = 0xC002001B_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_CALL_FAILED_DNE: NTSTATUS = 0xC002001C_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_CALL_IN_PROGRESS: NTSTATUS = 0xC0020049_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_CANNOT_SUPPORT: NTSTATUS = 0xC0020041_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_CANT_CREATE_ENDPOINT: NTSTATUS = 0xC0020015_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_DUPLICATE_ENDPOINT: NTSTATUS = 0xC0020029_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_ENTRY_ALREADY_EXISTS: NTSTATUS = 0xC002003D_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_ENTRY_NOT_FOUND: NTSTATUS = 0xC002003E_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_ENUM_VALUE_OUT_OF_RANGE: NTSTATUS = 0xC003000A_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_FP_DIV_ZERO: NTSTATUS = 0xC0020046_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_FP_OVERFLOW: NTSTATUS = 0xC0020048_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_FP_UNDERFLOW: NTSTATUS = 0xC0020047_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_GROUP_MEMBER_NOT_FOUND: NTSTATUS = 0xC002004B_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INCOMPLETE_NAME: NTSTATUS = 0xC0020038_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INTERFACE_NOT_FOUND: NTSTATUS = 0xC002003C_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INTERNAL_ERROR: NTSTATUS = 0xC0020043_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_ASYNC_CALL: NTSTATUS = 0xC0020063_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_ASYNC_HANDLE: NTSTATUS = 0xC0020062_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_AUTH_IDENTITY: NTSTATUS = 0xC0020032_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_BINDING: NTSTATUS = 0xC0020003_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_BOUND: NTSTATUS = 0xC0020023_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_ENDPOINT_FORMAT: NTSTATUS = 0xC0020007_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_NAF_ID: NTSTATUS = 0xC0020040_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_NAME_SYNTAX: NTSTATUS = 0xC0020025_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_NETWORK_OPTIONS: NTSTATUS = 0xC0020019_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_NET_ADDR: NTSTATUS = 0xC0020008_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_OBJECT: NTSTATUS = 0xC002004D_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_RPC_PROTSEQ: NTSTATUS = 0xC0020005_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_STRING_BINDING: NTSTATUS = 0xC0020001_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_STRING_UUID: NTSTATUS = 0xC0020006_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_TAG: NTSTATUS = 0xC0020022_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_TIMEOUT: NTSTATUS = 0xC002000A_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_INVALID_VERS_OPTION: NTSTATUS = 0xC0020039_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_MAX_CALLS_TOO_SMALL: NTSTATUS = 0xC002002B_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NAME_SERVICE_UNAVAILABLE: NTSTATUS = 0xC002003F_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NOTHING_TO_EXPORT: NTSTATUS = 0xC0020037_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NOT_ALL_OBJS_UNEXPORTED: NTSTATUS = 0xC002003B_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NOT_LISTENING: NTSTATUS = 0xC0020010_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_BINDINGS: NTSTATUS = 0xC0020013_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_CALL_ACTIVE: NTSTATUS = 0xC002001A_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_CONTEXT_AVAILABLE: NTSTATUS = 0xC0020042_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_ENDPOINT_FOUND: NTSTATUS = 0xC0020009_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_ENTRY_NAME: NTSTATUS = 0xC0020024_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_MORE_BINDINGS: NTSTATUS = 0xC002004A_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_MORE_ENTRIES: NTSTATUS = 0xC0030001_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_MORE_MEMBERS: NTSTATUS = 0xC002003A_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_PROTSEQS: NTSTATUS = 0xC0020014_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NO_PROTSEQS_REGISTERED: NTSTATUS = 0xC002000F_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_NULL_REF_POINTER: NTSTATUS = 0xC0030009_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_OBJECT_NOT_FOUND: NTSTATUS = 0xC002000B_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_OUT_OF_RESOURCES: NTSTATUS = 0xC0020016_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PIPE_CLOSED: NTSTATUS = 0xC003005F_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PIPE_DISCIPLINE_ERROR: NTSTATUS = 0xC0030060_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PIPE_EMPTY: NTSTATUS = 0xC0030061_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PROCNUM_OUT_OF_RANGE: NTSTATUS = 0xC002002E_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PROTOCOL_ERROR: NTSTATUS = 0xC002001D_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PROTSEQ_NOT_FOUND: NTSTATUS = 0xC002002D_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_PROTSEQ_NOT_SUPPORTED: NTSTATUS = 0xC0020004_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SERVER_TOO_BUSY: NTSTATUS = 0xC0020018_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_CANNOT_GET_CALL_HANDLE: NTSTATUS = 0xC0030008_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_CHAR_TRANS_OPEN_FAIL: NTSTATUS = 0xC0030002_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_CHAR_TRANS_SHORT_FILE: NTSTATUS = 0xC0030003_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_CONTEXT_DAMAGED: NTSTATUS = 0xC0030006_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_CONTEXT_MISMATCH: NTSTATUS = 0xC0030005_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_HANDLES_MISMATCH: NTSTATUS = 0xC0030007_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_SS_IN_NULL_CONTEXT: NTSTATUS = 0xC0030004_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_STRING_TOO_LONG: NTSTATUS = 0xC002002C_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_TYPE_ALREADY_REGISTERED: NTSTATUS = 0xC002000D_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNKNOWN_AUTHN_LEVEL: NTSTATUS = 0xC0020031_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNKNOWN_AUTHN_SERVICE: NTSTATUS = 0xC0020030_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNKNOWN_AUTHN_TYPE: NTSTATUS = 0xC002002A_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNKNOWN_AUTHZ_SERVICE: NTSTATUS = 0xC0020033_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNKNOWN_IF: NTSTATUS = 0xC0020012_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNKNOWN_MGR_TYPE: NTSTATUS = 0xC0020011_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNSUPPORTED_NAME_SYNTAX: NTSTATUS = 0xC0020026_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNSUPPORTED_TRANS_SYN: NTSTATUS = 0xC002001F_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UNSUPPORTED_TYPE: NTSTATUS = 0xC0020021_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_UUID_NO_ADDRESS: NTSTATUS = 0xC0020028_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_WRONG_KIND_OF_BINDING: NTSTATUS = 0xC0020002_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const RPC_NT_ZERO_DIVIDE: NTSTATUS = 0xC0020044_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const SECURITY_ANONYMOUS: i32 = 0; // clang, rpc_transport.c
pub const SECURITY_DELEGATION: i32 = 0x30000; // clang, rpc_transport.c
pub const SECURITY_IDENTIFICATION: i32 = 0x10000; // clang, rpc_transport.c
pub const SECURITY_IMPERSONATION: i32 = 0x20000; // clang, rpc_transport.c
pub const STATUS_ACCESS_VIOLATION: NTSTATUS = 0xC0000005_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_BREAKPOINT: NTSTATUS = 0x80000003_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_DATATYPE_MISALIGNMENT: NTSTATUS = 0x80000002_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_FLOAT_DIVIDE_BY_ZERO: DWORD = 0xC000008E; // clang, rpc_message.c
pub const STATUS_FLOAT_INVALID_OPERATION: DWORD = 0xC0000090; // clang, rpc_message.c
pub const STATUS_FLOAT_OVERFLOW: DWORD = 0xC0000091; // clang, rpc_message.c
pub const STATUS_FLOAT_UNDERFLOW: DWORD = 0xC0000093; // clang, rpc_message.c
pub const STATUS_ILLEGAL_INSTRUCTION: NTSTATUS = 0xC000001D_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_INSTRUCTION_MISALIGNMENT: NTSTATUS = 0xC00000AA_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_INSUFF_SERVER_RESOURCES: NTSTATUS = 0xC0000205_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_INTEGER_DIVIDE_BY_ZERO: DWORD = 0xC0000094; // clang, rpc_message.c
pub const STATUS_INTEGER_OVERFLOW: DWORD = 0xC0000095; // clang, rpc_message.c
pub const STATUS_PIPE_CONNECTED: NTSTATUS = 0xC00000B2_u32 as NTSTATUS; // clang, rpc_transport.c
pub const STATUS_POSSIBLE_DEADLOCK: NTSTATUS = 0xC0000194_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_PRIVILEGED_INSTRUCTION: NTSTATUS = 0xC0000096_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STATUS_STACK_OVERFLOW: NTSTATUS = 0xC00000FD_u32 as NTSTATUS; // clang, rpcrt4_main.c
pub const STREAM_SEEK_CUR: i32 = 1; // clang, ndr_ole.c
pub const STREAM_SEEK_END: i32 = 2; // clang, ndr_ole.c
pub const STREAM_SEEK_SET: i32 = 0; // clang, ndr_ole.c
pub const USER_MARSHAL_CB_SIGNATURE: DWORD = 0x55535243; // clang, ndr_marshall.c
// ==== end port facts ====

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn NdrMesProcEncodeDecode(Handle: handle_t, pStubDesc: *const MIDL_STUB_DESC, pFormat: PFORMAT_STRING, ...);
}
// ==== end port variadic ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AF_INET6: u32 = 23; // dnsapi-rust/src/types_amd64.rs // gen:67b841f443c8
pub const AF_INET: u32 = 2; // dnsapi-rust/src/types_amd64.rs // gen:ebef48e13cd0
pub const AI_NUMERICHOST: u32 = 4; // dnsapi-rust/src/types_amd64.rs // gen:af3f9418e4f8
pub const AI_PASSIVE: u32 = 1; // dnsapi-rust/src/types_amd64.rs // gen:a2156723f524
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const FC_ADD_1: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ADD_1; // island enum // gen:9498d3cddedb
pub const FC_ALIGNM2: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ALIGNM2; // island enum // gen:d92f5968844d
pub const FC_ALIGNM4: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ALIGNM4; // island enum // gen:518e821292bc
pub const FC_ALIGNM8: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ALIGNM8; // island enum // gen:088a053eda93
pub const FC_AUTO_HANDLE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_AUTO_HANDLE; // island enum // gen:bf9b6a66cbce
pub const FC_BIND_CONTEXT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_BIND_CONTEXT; // island enum // gen:dd320bf5ef6d
pub const FC_BIND_GENERIC: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_BIND_GENERIC; // island enum // gen:eef884e81b6e
pub const FC_BIND_PRIMITIVE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_BIND_PRIMITIVE; // island enum // gen:7ce3bade2054
pub const FC_BOGUS_ARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_BOGUS_ARRAY; // island enum // gen:e956303a73e6
pub const FC_BOGUS_STRUCT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_BOGUS_STRUCT; // island enum // gen:2a1746f7fb4a
pub const FC_BYTE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_BYTE; // island enum // gen:ded24eb39069
pub const FC_CALLBACK: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CALLBACK; // island enum // gen:c60a06101569
pub const FC_CALLBACK_HANDLE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CALLBACK_HANDLE; // island enum // gen:9f18a3100669
pub const FC_CARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CARRAY; // island enum // gen:885db000e3ad
pub const FC_CHAR: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CHAR; // island enum // gen:50b57fc551f0
pub const FC_CONSTANT_IID: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CONSTANT_IID; // island enum // gen:9ff25e74f3ef
pub const FC_CPSTRUCT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CPSTRUCT; // island enum // gen:92f4849755ae
pub const FC_CSTRING: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CSTRING; // island enum // gen:f149bd031adc
pub const FC_CSTRUCT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CSTRUCT; // island enum // gen:89c587ad63dd
pub const FC_CVARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CVARRAY; // island enum // gen:8023b67b3ac7
pub const FC_CVSTRUCT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_CVSTRUCT; // island enum // gen:a8e0ee9889e7
pub const FC_C_CSTRING: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_C_CSTRING; // island enum // gen:09f4eea506b0
pub const FC_C_WSTRING: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_C_WSTRING; // island enum // gen:6f1d8bd9538e
pub const FC_DEREFERENCE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_DEREFERENCE; // island enum // gen:adb60320dd88
pub const FC_DIV_2: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_DIV_2; // island enum // gen:9a151ec3e680
pub const FC_DOUBLE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_DOUBLE; // island enum // gen:0ad8ad1786a2
pub const FC_EMBEDDED_COMPLEX: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_EMBEDDED_COMPLEX; // island enum // gen:d68b4ba67ab7
pub const FC_END: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_END; // island enum // gen:2ac3856bd569
pub const FC_ENUM16: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ENUM16; // island enum // gen:0a6246a82bfc
pub const FC_ENUM32: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ENUM32; // island enum // gen:30cba5559a19
pub const FC_ERROR_STATUS_T: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ERROR_STATUS_T; // island enum // gen:becd3df14fbb
pub const FC_FIXED_REPEAT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_FIXED_REPEAT; // island enum // gen:bd831fa1f800
pub const FC_FLOAT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_FLOAT; // island enum // gen:f9c86fc79061
pub const FC_FP: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_FP; // island enum // gen:f69c15969ea5
pub const FC_HYPER: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_HYPER; // island enum // gen:1165c27d457b
pub const FC_IGNORE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_IGNORE; // island enum // gen:140ad1b6db5a
pub const FC_INT3264: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_INT3264; // island enum // gen:54539c2ffdce
pub const FC_IN_OUT_PARAM: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_IN_OUT_PARAM; // island enum // gen:631dffd710d2
pub const FC_IN_PARAM: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_IN_PARAM; // island enum // gen:4693549138a7
pub const FC_IN_PARAM_BASETYPE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_IN_PARAM_BASETYPE; // island enum // gen:4656be4a099e
pub const FC_IN_PARAM_NO_FREE_INST: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_IN_PARAM_NO_FREE_INST; // island enum // gen:380b745372bf
pub const FC_IP: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_IP; // island enum // gen:06aa8e003e97
pub const FC_LGFARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_LGFARRAY; // island enum // gen:2577cc186f27
pub const FC_LGVARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_LGVARRAY; // island enum // gen:1e387adc2e2b
pub const FC_LONG: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_LONG; // island enum // gen:8d833cd7dac0
pub const FC_MULT_2: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_MULT_2; // island enum // gen:57542577208b
pub const FC_NON_ENCAPSULATED_UNION: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_NON_ENCAPSULATED_UNION; // island enum // gen:4730dc024500
pub const FC_NO_REPEAT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_NO_REPEAT; // island enum // gen:1502258a2c89
pub const FC_OP: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_OP; // island enum // gen:38056738f1f2
pub const FC_OUT_PARAM: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_OUT_PARAM; // island enum // gen:6d4151d53730
pub const FC_PAD: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_PAD; // island enum // gen:63da9a32d391
pub const FC_POINTER: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_POINTER; // island enum // gen:9f45713575d4
pub const FC_PP: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_PP; // island enum // gen:6dece441a521
pub const FC_PSTRUCT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_PSTRUCT; // island enum // gen:ffb5118affdb
pub const FC_RANGE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_RANGE; // island enum // gen:60e397f823ca
pub const FC_RETURN_PARAM: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_RETURN_PARAM; // island enum // gen:2f08946b9610
pub const FC_RETURN_PARAM_BASETYPE: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_RETURN_PARAM_BASETYPE; // island enum // gen:da8925c0c899
pub const FC_RP: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_RP; // island enum // gen:72668f088377
pub const FC_SHORT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_SHORT; // island enum // gen:e1ed694eef36
pub const FC_SMALL: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_SMALL; // island enum // gen:6fc3970d92a1
pub const FC_SMFARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_SMFARRAY; // island enum // gen:6b603eb2ae2b
pub const FC_SMVARRAY: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_SMVARRAY; // island enum // gen:abaf1134d7fa
pub const FC_STRING_SIZED: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRING_SIZED; // island enum // gen:1835bd1d86df
pub const FC_STRUCT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCT; // island enum // gen:703d0a2fe76d
pub const FC_STRUCTPAD1: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD1; // island enum // gen:807c90838167
pub const FC_STRUCTPAD2: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD2; // island enum // gen:c6678ddbafc6
pub const FC_STRUCTPAD3: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD3; // island enum // gen:fc3d13f8ed70
pub const FC_STRUCTPAD4: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD4; // island enum // gen:cb79e378ec36
pub const FC_STRUCTPAD5: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD5; // island enum // gen:0f6e558d7c56
pub const FC_STRUCTPAD6: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD6; // island enum // gen:4ad266c6af2f
pub const FC_STRUCTPAD7: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_STRUCTPAD7; // island enum // gen:c7759a0bbedc
pub const FC_SUB_1: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_SUB_1; // island enum // gen:dee6cb77a003
pub const FC_UINT3264: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_UINT3264; // island enum // gen:70f53f7372d0
pub const FC_ULONG: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_ULONG; // island enum // gen:ed89cd78e5fd
pub const FC_UP: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_UP; // island enum // gen:3d10ab2474af
pub const FC_USER_MARSHAL: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_USER_MARSHAL; // island enum // gen:bd6e8101a6d8
pub const FC_USHORT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_USHORT; // island enum // gen:59420b675fed
pub const FC_USMALL: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_USMALL; // island enum // gen:1daf50adbb43
pub const FC_VARIABLE_OFFSET: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_VARIABLE_OFFSET; // island enum // gen:d5753530877a
pub const FC_VARIABLE_REPEAT: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_VARIABLE_REPEAT; // island enum // gen:93d096338f1f
pub const FC_WCHAR: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_WCHAR; // island enum // gen:18b78ec68a1c
pub const FC_WSTRING: FORMAT_CHARACTER = FORMAT_CHARACTER_FC_WSTRING; // island enum // gen:d424f27bfd68
pub const FIONBIO: DWORD = 0x8004667E; // msafd-rust/src/glue.rs // gen:037e55baf82f
pub const INET6_ADDRSTRLEN: u32 = 65; // iphlpapi-rust/src/types_amd64.rs // gen:19b40b1ad573
pub const INET_ADDRSTRLEN: u32 = 22; // iphlpapi-rust/src/types_amd64.rs // gen:ba463a2daa05
pub const IPPROTO_TCP: u32 = 6; // ftp-rust/src/types_amd64.rs // gen:be550cad3c18
pub const MES_DECODE: MIDL_ES_CODE = MIDL_ES_CODE_MES_DECODE; // island enum // gen:af6836844cfc
pub const MES_DYNAMIC_BUFFER_HANDLE: MIDL_ES_HANDLE_STYLE = MIDL_ES_HANDLE_STYLE_MES_DYNAMIC_BUFFER_HANDLE; // island enum // gen:97ef96aa41ec
pub const MES_ENCODE: MIDL_ES_CODE = MIDL_ES_CODE_MES_ENCODE; // island enum // gen:c5e41367d2b2
pub const MES_ENCODE_NDR64: MIDL_ES_CODE = MIDL_ES_CODE_MES_ENCODE_NDR64; // island enum // gen:7d7e3cf04d63
pub const MES_FIXED_BUFFER_HANDLE: MIDL_ES_HANDLE_STYLE = MIDL_ES_HANDLE_STYLE_MES_FIXED_BUFFER_HANDLE; // island enum // gen:475300cfe505
pub const MES_INCREMENTAL_HANDLE: MIDL_ES_HANDLE_STYLE = MIDL_ES_HANDLE_STYLE_MES_INCREMENTAL_HANDLE; // island enum // gen:bbd81582396c
pub const MSHCTX_DIFFERENTMACHINE: tagMSHCTX = tagMSHCTX_MSHCTX_DIFFERENTMACHINE; // island enum // gen:81277752a1a1
pub const MSHLFLAGS_NORMAL: tagMSHLFLAGS = tagMSHLFLAGS_MSHLFLAGS_NORMAL; // island enum // gen:c140ed965f43
pub const NI_MAXSERV: u32 = 32; // dnsapi-rust/src/types_amd64.rs // gen:75ed473dbade
pub const NI_NUMERICHOST: u32 = 2; // dnsapi-rust/src/types_amd64.rs // gen:d63d2d37c564
pub const NI_NUMERICSERV: u32 = 8; // dnsapi-rust/src/types_amd64.rs // gen:4ce64a24fe19
pub const NameSamCompatible: EXTENDED_NAME_FORMAT = EXTENDED_NAME_FORMAT_NameSamCompatible; // island enum // gen:58e5cf3d1b47
pub const PKT_ALTER_CONTEXT: rpc_packet_type = rpc_packet_type_PKT_ALTER_CONTEXT; // island enum // gen:cb264388e2a1
pub const PKT_ALTER_CONTEXT_RESP: rpc_packet_type = rpc_packet_type_PKT_ALTER_CONTEXT_RESP; // island enum // gen:dfe1707ca786
pub const PKT_AUTH3: rpc_packet_type = rpc_packet_type_PKT_AUTH3; // island enum // gen:59f1b43fb66f
pub const PKT_BIND: rpc_packet_type = rpc_packet_type_PKT_BIND; // island enum // gen:847cf8aa1023
pub const PKT_BIND_ACK: rpc_packet_type = rpc_packet_type_PKT_BIND_ACK; // island enum // gen:3807badd9ef3
pub const PKT_BIND_NACK: rpc_packet_type = rpc_packet_type_PKT_BIND_NACK; // island enum // gen:89f22071b8a4
pub const PKT_FAULT: rpc_packet_type = rpc_packet_type_PKT_FAULT; // island enum // gen:a894561488dd
pub const PKT_HTTP: rpc_packet_type = rpc_packet_type_PKT_HTTP; // island enum // gen:a5e1e37d90fa
pub const PKT_REQUEST: rpc_packet_type = rpc_packet_type_PKT_REQUEST; // island enum // gen:b9ed1e314715
pub const PKT_RESPONSE: rpc_packet_type = rpc_packet_type_PKT_RESPONSE; // island enum // gen:d5c5d28ea9e5
pub const PKT_SHUTDOWN: rpc_packet_type = rpc_packet_type_PKT_SHUTDOWN; // island enum // gen:d1681f7c22a8
pub const PROXY_GETBUFFER: PROXY_PHASE = PROXY_PHASE_PROXY_GETBUFFER; // island enum // gen:ada8bd027de8
pub const PROXY_MARSHAL: PROXY_PHASE = PROXY_PHASE_PROXY_MARSHAL; // island enum // gen:33d0b5d18373
pub const PROXY_SENDRECEIVE: PROXY_PHASE = PROXY_PHASE_PROXY_SENDRECEIVE; // island enum // gen:c36caac1fec2
pub const PROXY_UNMARSHAL: PROXY_PHASE = PROXY_PHASE_PROXY_UNMARSHAL; // island enum // gen:aee3395da5b5
pub const RPC_NT_SERVER_UNAVAILABLE: NTSTATUS = 0xC002_0017u32 as i32; // advapi32-rust/src/prelude.rs // gen:d55679670463
pub const RPC_S_ACCESS_DENIED: u32 = 5; // advapi32-sys/src/bindgen_amd64.rs // gen:a91ca5902bef
pub const RPC_S_INVALID_ARG: u32 = 87; // advapi32-sys/src/bindgen_amd64.rs // gen:d5b5aa8450cb
pub const RPC_S_OK: RPC_STATUS = 0; // advapi32-rust/src/prelude.rs // gen:2cf5bd2da631
pub const RPC_S_OUT_OF_MEMORY: u32 = 14; // advapi32-sys/src/bindgen_amd64.rs // gen:32bc7aa36dbd
pub const RPC_X_INVALID_BUFFER: u32 = 1784; // msi-rust/src/types_amd64.rs // gen:2e5d547cd74a
pub const RPC_X_NO_MEMORY: u32 = 14; // msi-rust/src/types_amd64.rs // gen:ba14bea72be7
pub const RPC_X_SS_CONTEXT_MISMATCH: u32 = 6; // msi-rust/src/types_amd64.rs // gen:4c155abc56d6
pub const RpcCallComplete: _RPC_ASYNC_EVENT = _RPC_ASYNC_EVENT_RpcCallComplete; // island enum // gen:6bb0a8e33a63
pub const RpcNotificationTypeApc: _RPC_NOTIFICATION_TYPES = _RPC_NOTIFICATION_TYPES_RpcNotificationTypeApc; // island enum // gen:e67a3b5c5e31
pub const RpcNotificationTypeCallback: _RPC_NOTIFICATION_TYPES = _RPC_NOTIFICATION_TYPES_RpcNotificationTypeCallback; // island enum // gen:7631ceedac53
pub const RpcNotificationTypeEvent: _RPC_NOTIFICATION_TYPES = _RPC_NOTIFICATION_TYPES_RpcNotificationTypeEvent; // island enum // gen:3d7a2544bf7e
pub const RpcNotificationTypeHwnd: _RPC_NOTIFICATION_TYPES = _RPC_NOTIFICATION_TYPES_RpcNotificationTypeHwnd; // island enum // gen:8e5511eff26f
pub const RpcNotificationTypeIoc: _RPC_NOTIFICATION_TYPES = _RPC_NOTIFICATION_TYPES_RpcNotificationTypeIoc; // island enum // gen:25ee5e726d27
pub const RpcNotificationTypeNone: _RPC_NOTIFICATION_TYPES = _RPC_NOTIFICATION_TYPES_RpcNotificationTypeNone; // island enum // gen:25deb55c813c
pub const SC_STATUS_PROCESS_INFO: _SC_STATUS_TYPE = _SC_STATUS_TYPE_SC_STATUS_PROCESS_INFO; // island enum // gen:4599b9613b11
pub const SECURE_PACKET_RECEIVE: secure_packet_direction = secure_packet_direction_SECURE_PACKET_RECEIVE; // island enum // gen:efdc8873a126
pub const SECURE_PACKET_SEND: secure_packet_direction = secure_packet_direction_SECURE_PACKET_SEND; // island enum // gen:495d482b7981
// winnt.h's SID authorities are 6-byte initializers for SID_IDENTIFIER_AUTHORITY.Value. (resolve had
// copied `SECURITY_NT_AUTHORITY: i32 = 5` from msctfime's prelude: right digit, wrong shape.)
pub const SECURITY_NT_AUTHORITY: [BYTE; 6] = [0, 0, 0, 0, 0, 5];
pub const SECURITY_WORLD_SID_AUTHORITY: [BYTE; 6] = [0, 0, 0, 0, 0, 1];
pub const SHRT_MAX: u32 = 32767; // msi-rust/src/types_amd64.rs // gen:c3af90c4d9aa
pub const SOCK_STREAM: u32 = 1; // dnsapi-rust/src/types_amd64.rs // gen:7ae81dff6399
pub const STATUS_ACCOUNT_DISABLED: NTSTATUS = 0xC0000072u32 as NTSTATUS; // msgina-rust/src/msgina_consts.rs // gen:dffba41b2c7c
pub const STATUS_ACCOUNT_LOCKED_OUT: NTSTATUS = 0xC0000234u32 as NTSTATUS; // msgina-rust/src/msgina_consts.rs // gen:b2f3bda543e3
pub const STATUS_INVALID_LOGON_HOURS: NTSTATUS = 0xC000006Fu32 as NTSTATUS; // msgina-rust/src/msgina_consts.rs // gen:59b09772130d
pub const STATUS_PASSWORD_EXPIRED: NTSTATUS = 0xC0000071u32 as NTSTATUS; // msgina-rust/src/msgina_consts.rs // gen:1e596ff94879
pub const STATUS_PASSWORD_MUST_CHANGE: NTSTATUS = 0xC0000224u32 as NTSTATUS; // msgina-rust/src/msgina_consts.rs // gen:b4d0570093e7
pub const STATUS_WRONG_PASSWORD: NTSTATUS = 0xC000006Au32 as NTSTATUS; // msv1_0-rust/src/prelude.rs // gen:8c194233c028
pub const STUBLESS_CALCSIZE: stubless_phase = stubless_phase_STUBLESS_CALCSIZE; // island enum // gen:f774ab8d6dac
pub const STUBLESS_CALLSERVER: stubless_phase = stubless_phase_STUBLESS_CALLSERVER; // island enum // gen:6e56764586c4
pub const STUBLESS_FREE: stubless_phase = stubless_phase_STUBLESS_FREE; // island enum // gen:ce581848d38f
pub const STUBLESS_GETBUFFER: stubless_phase = stubless_phase_STUBLESS_GETBUFFER; // island enum // gen:188ec818ae6b
pub const STUBLESS_INITOUT: stubless_phase = stubless_phase_STUBLESS_INITOUT; // island enum // gen:09b8ea35b087
pub const STUBLESS_MARSHAL: stubless_phase = stubless_phase_STUBLESS_MARSHAL; // island enum // gen:e3731a017626
pub const STUBLESS_MUSTFREE: stubless_phase = stubless_phase_STUBLESS_MUSTFREE; // island enum // gen:97e7ca276f64
pub const STUBLESS_UNMARSHAL: stubless_phase = stubless_phase_STUBLESS_UNMARSHAL; // island enum // gen:13cb2afed2de
pub const STUB_UNMARSHAL: STUB_PHASE = STUB_PHASE_STUB_UNMARSHAL; // island enum // gen:e9240efc1a25
pub const SYS_WIN64: tagSYSKIND = tagSYSKIND_SYS_WIN64; // island enum // gen:71f2d5282877
pub const TCP_NODELAY: u32 = 1; // dnsapi-rust/src/types_amd64.rs // gen:8ac33d6bc4ee
pub const TKIND_ALIAS: tagTYPEKIND = tagTYPEKIND_TKIND_ALIAS; // island enum // gen:212c13549fbb
pub const TKIND_COCLASS: tagTYPEKIND = tagTYPEKIND_TKIND_COCLASS; // island enum // gen:d753ede08cb4
pub const TKIND_DISPATCH: tagTYPEKIND = tagTYPEKIND_TKIND_DISPATCH; // island enum // gen:10d973a9eaa4
pub const TKIND_ENUM: tagTYPEKIND = tagTYPEKIND_TKIND_ENUM; // island enum // gen:35b89e9739eb
pub const TKIND_INTERFACE: tagTYPEKIND = tagTYPEKIND_TKIND_INTERFACE; // island enum // gen:58b5676aa132
pub const TKIND_RECORD: tagTYPEKIND = tagTYPEKIND_TKIND_RECORD; // island enum // gen:84f330029c0e
pub const USER_MARSHAL_CB_BUFFER_SIZE: USER_MARSHAL_CB_TYPE = USER_MARSHAL_CB_TYPE_USER_MARSHAL_CB_BUFFER_SIZE; // island enum // gen:3e2cb491ebc9
pub const USER_MARSHAL_CB_FREE: USER_MARSHAL_CB_TYPE = USER_MARSHAL_CB_TYPE_USER_MARSHAL_CB_FREE; // island enum // gen:c7a379b0a5b4
pub const USER_MARSHAL_CB_MARSHALL: USER_MARSHAL_CB_TYPE = USER_MARSHAL_CB_TYPE_USER_MARSHAL_CB_MARSHALL; // island enum // gen:3527224549a8
pub const USER_MARSHAL_CB_UNMARSHALL: USER_MARSHAL_CB_TYPE = USER_MARSHAL_CB_TYPE_USER_MARSHAL_CB_UNMARSHALL; // island enum // gen:0eceddb20fb3
pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum // gen:c4d7afe1136c
pub const VT_BSTR: VARENUM = VARENUM_VT_BSTR; // island enum // gen:a461f7adde45
pub const VT_CARRAY: VARENUM = VARENUM_VT_CARRAY; // island enum // gen:0c107a230fd8
pub const VT_CY: VARENUM = VARENUM_VT_CY; // island enum // gen:d83851890950
pub const VT_DATE: VARENUM = VARENUM_VT_DATE; // island enum // gen:8d037b28ccdb
pub const VT_DISPATCH: VARENUM = VARENUM_VT_DISPATCH; // island enum // gen:7be29f2c4786
pub const VT_ERROR: VARENUM = VARENUM_VT_ERROR; // island enum // gen:be14332cb7e1
pub const VT_HRESULT: VARENUM = VARENUM_VT_HRESULT; // island enum // gen:358b439c1fab
pub const VT_I1: VARENUM = VARENUM_VT_I1; // island enum // gen:e08015b695e2
pub const VT_I2: VARENUM = VARENUM_VT_I2; // island enum // gen:010912d91b32
pub const VT_I4: VARENUM = VARENUM_VT_I4; // island enum // gen:325d4c78ebc7
pub const VT_I8: VARENUM = VARENUM_VT_I8; // island enum // gen:d31a054fa518
pub const VT_INT: VARENUM = VARENUM_VT_INT; // island enum // gen:93871240d62f
pub const VT_PTR: VARENUM = VARENUM_VT_PTR; // island enum // gen:9c9b2f8fa746
pub const VT_R4: VARENUM = VARENUM_VT_R4; // island enum // gen:98fb144f74a6
pub const VT_R8: VARENUM = VARENUM_VT_R8; // island enum // gen:9236ca0d94f6
pub const VT_SAFEARRAY: VARENUM = VARENUM_VT_SAFEARRAY; // island enum // gen:d25524abfff6
pub const VT_UI1: VARENUM = VARENUM_VT_UI1; // island enum // gen:0a4d59b8f3a6
pub const VT_UI2: VARENUM = VARENUM_VT_UI2; // island enum // gen:8ae9edefb88c
pub const VT_UI4: VARENUM = VARENUM_VT_UI4; // island enum // gen:339d5b7c5b19
pub const VT_UI8: VARENUM = VARENUM_VT_UI8; // island enum // gen:795e6f0b03ec
pub const VT_UINT: VARENUM = VARENUM_VT_UINT; // island enum // gen:63fbbe6a7c88
pub const VT_UNKNOWN: VARENUM = VARENUM_VT_UNKNOWN; // island enum // gen:b467b4210365
pub const VT_USERDEFINED: VARENUM = VARENUM_VT_USERDEFINED; // island enum // gen:4a36291b0c64
pub const VT_VARIANT: VARENUM = VARENUM_VT_VARIANT; // island enum // gen:b425b37ebd95
pub const XLAT_CLIENT: XLAT_SIDE = XLAT_SIDE_XLAT_CLIENT; // island enum // gen:57e15c07cb95
pub const XLAT_SERVER: XLAT_SIDE = XLAT_SIDE_XLAT_SERVER; // island enum // gen:b4b0a01aad21
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn _wcsnicmp(s1: *const u16, s2: *const u16, n: usize) -> i32; // activeds-rust/src/prelude.rs // gen:1e75f90b8cc3
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn rand() -> c_int; // cmd-rust/src/prelude.rs // gen:7eba232c6ec5
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn strdup(s: *const c_char) -> *mut c_char; // crt-shared-rust/src/prelude.rs // gen:edf6026ca4a7
    pub fn stricmp(a: *const c_char, b: *const c_char) -> c_int; // d3dwine-rust/src/prelude.rs // gen:b740f9408c11
    pub fn swprintf(buffer: *mut u16, format: *const u16, ...) -> i32; // advapi32-rust/src/misc/hwprofiles.rs // gen:4fc36c415fcb
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcsdup(s: *const u16) -> *mut u16; // mf-rust/src/prelude.rs // gen:ed586c0aebe1
    pub fn wcsncmp(a: *const u16, b: *const u16, n: usize) -> c_int; // apphelp-rust/src/prelude.rs // gen:12a747e973fa
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub static IID_IPSFactoryBuffer: GUID; // aclui-rust/src/types_amd64.rs // gen:3781279d8221
    pub static IID_IRpcProxyBuffer: GUID; // aclui-rust/src/types_amd64.rs // gen:da27c6488f2a
    pub static IID_IRpcStubBuffer: GUID; // aclui-rust/src/types_amd64.rs // gen:de782ff851df
    pub static IID_ISequentialStream: GUID; // aclui-rust/src/types_amd64.rs // gen:c9c0decb2394
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn AcceptSecurityContext( phCredential: PCredHandle, phContext: PCtxtHandle, pInput: PSecBufferDesc, fContextReq: ULONG, TargetDataRep: ULONG, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut ULONG, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:b4deaf81b357
    pub fn AcquireCredentialsHandleA( pszPrincipal: *mut SEC_CHAR, pszPackage: *mut SEC_CHAR, fCredentialsUse: ULONG, pvLogonID: PLUID, pAuthData: PVOID, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: PVOID, phCredential: PCredHandle, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:9e17cfcc2e7d
    pub fn AcquireCredentialsHandleW( pszPrincipal: *mut SEC_WCHAR, pszPackage: *mut SEC_WCHAR, fCredentialsUse: ULONG, pvLogonID: PLUID, pAuthData: PVOID, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: PVOID, phCredential: PCredHandle, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:562203feb055
    pub fn AddAccessAllowedAce(arg1: PACL, arg2: DWORD, arg3: DWORD, arg4: PSID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3568d495adae
    pub fn AllocateAndInitializeSid( arg1: PSID_IDENTIFIER_AUTHORITY, arg2: BYTE, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: DWORD, arg7: DWORD, arg8: DWORD, arg9: DWORD, arg10: DWORD, arg11: *mut PSID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5b2895e03b1d
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CloseServiceHandle(arg1: SC_HANDLE) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:6e654d4a374c
    pub fn CoGetClassObject( rclsid: *const CLSID, dwClsContext: DWORD, pServerInfo: *mut COSERVERINFO, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5b93887992d0
    pub fn CoGetMarshalSizeMax( pulSize: *mut ULONG, riid: *const IID, pUnk: LPUNKNOWN, dwDestContext: DWORD, pvDestContext: LPVOID, mshlflags: DWORD, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:c813492289f8
    pub fn CoGetPSClsid(riid: *const IID, pclsid: *mut CLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:0a84b05edc6e
    pub fn CoMarshalInterface( pStm: LPSTREAM, riid: *const IID, pUnk: LPUNKNOWN, dwDestContext: DWORD, pvDestContext: LPVOID, mshlflags: DWORD, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:032823153f70
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoUnmarshalInterface(pStm: LPSTREAM, riid: *const IID, ppv: *mut LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7a8dca515b1f
    pub fn CompleteAuthToken(phContext: PCtxtHandle, pToken: PSecBufferDesc) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:af2ca726525a
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateMutexW(arg1: LPSECURITY_ATTRIBUTES, arg2: BOOL, arg3: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:11d3acc96de6
    pub fn CreateNamedPipeA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: DWORD, arg7: DWORD, arg8: LPSECURITY_ATTRIBUTES, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:662fe88f5201
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DecryptMessage( phContext: PCtxtHandle, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, pfQOP: PULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:40e8bd2723b8
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e385964f060b
    pub fn EncryptMessage( phContext: PCtxtHandle, fQOP: ULONG, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:a789b474b127
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EnumerateSecurityPackagesA( pcPackages: PULONG, ppPackageInfo: *mut PSecPkgInfoA, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:62379f82753c
    pub fn EnumerateSecurityPackagesW( pcPackages: PULONG, ppPackageInfo: *mut PSecPkgInfoW, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:ef00fd05ed39
    pub fn ExitProcess(arg1: UINT) -> !; // aclui-rust/src/types_i386.rs // gen:d346b8e3eada
    pub fn FlushFileBuffers(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e259d8c5e392
    pub fn FormatMessageW( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPWSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a7412a9e388e
    pub fn FreeContextBuffer(pv: PVOID) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:adf989cd622c
    pub fn FreeCredentialsHandle(phCredential: PCredHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e0a4b0723a1d
    pub fn FreeSid(arg1: PSID) -> PVOID; // aclui-rust/src/types_i386.rs // gen:2c57e8cd9b64
    pub fn GetAdaptersInfo(arg1: PIP_ADAPTER_INFO, arg2: PULONG) -> DWORD; // netshell-rust/src/types_i386.rs // gen:10c24c2e593f
    pub fn GetComputerNameA(lpBuffer: LPSTR, nSize: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c1400b67c076
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetNamedPipeClientProcessId(Pipe: HANDLE, ClientProcessId: PULONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:33ce9e64e5c6
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSystemTimeAsFileTime(arg1: LPFILETIME); // aclui-rust/src/types_i386.rs // gen:ee31e2d67b51
    pub fn GetThreadId(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e3833e28d9e1
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetTickCount64() -> ULONGLONG; // shell32-rust/src/island_i386.rs // gen:782015570092
    pub fn GetUserNameExW(arg1: ::core::ffi::c_uint, arg2: LPWSTR, arg3: PULONG) -> BOOLEAN; // shell32-rust/src/island_i386.rs // gen:85c2c900503c
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HttpAddRequestHeadersW( hRequest: HINTERNET, lpszHeaders: LPCWSTR, dwHeadersLength: u32, dwModifiers: u32, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:72742fefdfa1
    pub fn HttpOpenRequestW( hConnect: HINTERNET, lpszVerb: LPCWSTR, lpszObjectName: LPCWSTR, lpszVersion: LPCWSTR, lpszReferrer: LPCWSTR, lplpszAcceptTypes: *mut LPCWSTR, dwFlags: u32, dwContext: DWORD_PTR, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:74150b886d8b
    pub fn HttpQueryInfoW( hRequest: HINTERNET, dwInfoLevel: u32, lpBuffer: *mut c_void, lpdwBufferLength: LPDWORD, lpdwIndex: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:bb86009c54e1
    pub fn HttpSendRequestExW( arg1: HINTERNET, arg2: LPINTERNET_BUFFERSW, arg3: LPINTERNET_BUFFERSW, arg4: u32, arg5: DWORD_PTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:2ef7a2399085
    pub fn HttpSendRequestW( hRequest: HINTERNET, lpszHeaders: LPCWSTR, dwHeadersLength: u32, lpOptional: *mut c_void, dwOptionalLength: u32, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:3a16267e6b1c
    pub fn ImpersonateNamedPipeClient(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2c01eea1dc95
    pub fn ImpersonateSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:b62b82b45c0e
    pub fn InitializeAcl(arg1: PACL, arg2: DWORD, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6b99e1f6f8f
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn InitializeSecurityContextW( phCredential: PCredHandle, phContext: PCtxtHandle, pszTargetName: *mut SEC_WCHAR, fContextReq: ULONG, Reserved1: ULONG, TargetDataRep: ULONG, pInput: PSecBufferDesc, Reserved2: ULONG, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut ULONG, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:0ac011e2f7e1
    pub fn InitializeSecurityDescriptor(arg1: PSECURITY_DESCRIPTOR, arg2: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:729c1a54fbfc
    pub fn InternetCloseHandle(arg1: HINTERNET) -> BOOL; // rapps-rust/src/types_i386.rs // gen:574a9a17c2a5
    pub fn InternetConnectW( arg1: HINTERNET, arg2: LPCWSTR, arg3: INTERNET_PORT, arg4: LPCWSTR, arg5: LPCWSTR, arg6: u32, arg7: u32, arg8: DWORD_PTR, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:bc8a3e5fdd17
    pub fn InternetCreateUrlW( lpUrlComponents: LPURL_COMPONENTSW, dwFlags: u32, lpszUrl: LPWSTR, lpdwUrlLength: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:9560171b1892
    pub fn InternetOpenW( arg1: LPCWSTR, arg2: u32, arg3: LPCWSTR, arg4: LPCWSTR, arg5: u32, ) -> HINTERNET; // shell32-rust/src/island_i386.rs // gen:9763218a9f8d
    pub fn InternetQueryDataAvailable( hFile: HINTERNET, lpdwNumberOfBytesAvailable: LPDWORD, dwFlags: u32, dwContext: DWORD_PTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:7545a6f5c361
    pub fn InternetReadFileExW( hFile: HINTERNET, lpBuffersOut: LPINTERNET_BUFFERSW, dwFlags: u32, dwContext: DWORD_PTR, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:003d7526b01b
    pub fn InternetSetCookieW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPCWSTR) -> BOOL; // rapps-rust/src/types_i386.rs // gen:03efc8446824
    pub fn InternetSetStatusCallbackW( arg1: HINTERNET, arg2: INTERNET_STATUS_CALLBACK, ) -> INTERNET_STATUS_CALLBACK; // rapps-rust/src/types_i386.rs // gen:f43454b9c426
    pub fn InternetWriteFile( hFile: HINTERNET, lpBuffer: *const c_void, dwNumberOfBytesToWrite: u32, lpdwNumberOfBytesWritten: LPDWORD, ) -> BOOL; // shell32-rust/src/island_i386.rs // gen:25dbc170a591
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MakeSelfRelativeSD( arg1: PSECURITY_DESCRIPTOR, arg2: PSECURITY_DESCRIPTOR, arg3: PDWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0bb31b7c1a62
    pub fn MakeSignature( phContext: PCtxtHandle, fQOP: ULONG, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e5f2656da22a
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OpenSCManagerW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:9db8bd5c5349
    pub fn OpenServiceW(arg1: SC_HANDLE, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:f69ee0f3e04d
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostQueuedCompletionStatus( CompletionPort: *mut ::core::ffi::c_void, dwNumberOfBytesTransferred: ::core::ffi::c_ulong, dwCompletionKey: ULONG_PTR, lpOverlapped: LPOVERLAPPED, ) -> BOOL; // winlogon-sys/src/bindgen_i386.rs // gen:4f24e4808499
    pub fn QueryContextAttributesA( phContext: PCtxtHandle, ulAttribute: ULONG, pBuffer: *mut ::core::ffi::c_void, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e636b1262f6c
    pub fn QuerySecurityPackageInfoW( pszPackageName: *mut SEC_WCHAR, ppPackageInfo: *mut PSecPkgInfoW, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:7a544aa68d68
    pub fn QueryServiceStatusEx( hService: SC_HANDLE, InfoLevel: SC_STATUS_TYPE, lpBuffer: LPBYTE, cbBufSize: DWORD, pcbBytesNeeded: LPDWORD, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:1c84c672bd8c
    pub fn QueueUserAPC(arg1: PAPCFUNC, arg2: HANDLE, arg3: ULONG_PTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a85294ec92b3
    pub fn QueueUserWorkItem(arg1: LPTHREAD_START_ROUTINE, arg2: PVOID, arg3: ULONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ce48ecbbe986
    pub fn RaiseException(arg1: DWORD, arg2: DWORD, arg3: DWORD, arg4: *const ULONG_PTR); // aclui-rust/src/types_i386.rs // gen:d3770d46ce89
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyW(hKey: HKEY, lpSubKey: LPCWSTR, phkResult: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d7a8638de5e7
    pub fn RegDeleteTreeW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:7e9cdd05f4e1
    pub fn RegSetValueExA( hKey: HKEY, lpValueName: LPCSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:dc4e7a64bf23
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegSetValueW( hKey: HKEY, lpSubKey: LPCWSTR, dwType: DWORD, lpData: LPCWSTR, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:c14f2d91175c
    pub fn ReleaseMutex(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6a12a8f4cfce
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn RevertSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:8cc8dde85dc9
    pub fn RevertToSelf() -> BOOL; // aclui-rust/src/types_i386.rs // gen:d027622d9110
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetNamedPipeHandleState(arg1: HANDLE, arg2: PDWORD, arg3: PDWORD, arg4: PDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3fb86f1093a2
    pub fn SetSecurityDescriptorDacl( arg1: PSECURITY_DESCRIPTOR, arg2: BOOL, arg3: PACL, arg4: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f3432952b9cd
    pub fn SetSecurityDescriptorGroup(arg1: PSECURITY_DESCRIPTOR, arg2: PSID, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:059b271f394c
    pub fn SetSecurityDescriptorOwner(arg1: PSECURITY_DESCRIPTOR, arg2: PSID, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:35c910704961
    pub fn SetThreadDescription(hThread: *mut ::core::ffi::c_void, lpThreadDescription: PCWSTR) -> HRESULT; // winlogon-sys/src/bindgen_i386.rs // gen:071c8128c0c9
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn StartServiceW( hService: SC_HANDLE, dwNumServiceArgs: DWORD, lpServiceArgVectors: *mut LPCWSTR, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:b8bcf0ee53ce
    pub fn VerifySignature( phContext: PCtxtHandle, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, pfQOP: PULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:f89fb96b42bb
    pub fn WSAEventSelect( s: SOCKET, hEventObject: HANDLE, lNetworkEvents: ::core::ffi::c_long, ) -> ::core::ffi::c_int; // tracert-rust/src/types_i386.rs // gen:1456400e4154
    pub fn WSAGetLastError() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4736618eefd8
    pub fn WSAStartup(wVersionRequired: WORD, lpWSAData: LPWSADATA) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:2bc062edf0e3
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn WaitForMultipleObjectsEx( arg1: DWORD, arg2: *const HANDLE, arg3: BOOL, arg4: DWORD, arg5: BOOL, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:355f33cca919
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WaitNamedPipeA(arg1: LPCSTR, arg2: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1f53009a1c3a
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn accept(s: SOCKET, addr: *mut sockaddr, addrlen: *mut ::core::ffi::c_int) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:22cde2ad19d5
    pub fn bind( s: SOCKET, addr: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:1734ce5e1b79
    pub fn closesocket(s: SOCKET) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8be542d496f1
    pub fn connect( s: SOCKET, name: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8b68ec0ce263
    pub fn freeaddrinfo(pAddrInfo: PADDRINFOA); // tracert-rust/src/types_i386.rs // gen:4c03e013ca81
    pub fn getaddrinfo( pNodeName: PCSTR, pServiceName: PCSTR, pHints: *const ADDRINFOA, ppResult: *mut PADDRINFOA, ) -> INT; // tracert-rust/src/types_i386.rs // gen:a43e25191d6a
    pub fn getnameinfo( pSockaddr: *const SOCKADDR, SockaddrLength: ::core::ffi::c_int, pNodeBuffer: PCHAR, NodeBufferSize: DWORD, pServiceBuffer: PCHAR, ServiceBufferSize: DWORD, Flags: INT, ) -> INT; // tracert-rust/src/types_i386.rs // gen:8c79f472be21
    pub fn getsockname( s: SOCKET, name: *mut sockaddr, namelen: *mut ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:772c379dc775
    pub fn inet_ntoa(in_: in_addr) -> *mut ::core::ffi::c_char; // netshell-rust/src/types_i386.rs // gen:da72be6530f9
    pub fn ioctlsocket( s: SOCKET, cmd: ::core::ffi::c_long, argp: *mut u_long, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:22dc45f1d5ee
    pub fn listen(s: SOCKET, backlog: ::core::ffi::c_int) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:ac51ca5b9b7e
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn ntohs(arg1: ::core::ffi::c_ushort) -> u_short; // netshell-rust/src/types_i386.rs // gen:11d3cefa114c
    pub fn recv( s: SOCKET, buf: *mut ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:854b4fc62ac0
    pub fn send( s: SOCKET, buf: *const ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:07d033104839
    pub fn setsockopt( s: SOCKET, level: ::core::ffi::c_int, optname: ::core::ffi::c_int, optval: *const ::core::ffi::c_char, optlen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8afd014bab96
    pub fn shutdown(s: SOCKET, how: ::core::ffi::c_int) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:b4663d6f24c9
    pub fn socket( af: ::core::ffi::c_int, type_: ::core::ffi::c_int, protocol: ::core::ffi::c_int, ) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:c85dde08eeaa
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::rpcrt4::cstub::CStdStubBuffer_Construct;
pub use crate::rpcrt4::cstub::CStdStubBuffer_Delegating_Construct;
pub use crate::rpcrt4::rpcrt4_main::I_RpcAllocate;
pub use crate::rpcrt4::rpcrt4_main::I_RpcFree;
pub use crate::rpcrt4::rpc_message::I_RpcFreeBuffer;
pub use crate::rpcrt4::rpc_message::I_RpcGetBuffer;
pub use crate::rpcrt4::rpc_server::I_RpcGetCurrentCallHandle;
pub use crate::rpcrt4::rpc_message::I_RpcSendReceive;
pub use crate::rpcrt4::ndr_marshall::NdrBufferSizer;
pub use crate::rpcrt4::ndr_clientserver::NdrClientInitializeNew;
pub use crate::rpcrt4::ndr_marshall::NdrFreer;
pub use crate::rpcrt4::ndr_fullpointer::NdrFullPointerXlatFree;
pub use crate::rpcrt4::ndr_fullpointer::NdrFullPointerXlatInit;
pub use crate::rpcrt4::ndr_ole::NdrInterfacePointerBufferSize;
pub use crate::rpcrt4::ndr_ole::NdrInterfacePointerFree;
pub use crate::rpcrt4::ndr_ole::NdrInterfacePointerMarshall;
pub use crate::rpcrt4::ndr_ole::NdrInterfacePointerMemorySize;
pub use crate::rpcrt4::ndr_ole::NdrInterfacePointerUnmarshall;
pub use crate::rpcrt4::ndr_marshall::NdrMarshaller;
pub use crate::rpcrt4::ndr_marshall::NdrMemorySizer;
pub use crate::rpcrt4::ndr_stubless::NdrStubCall2;
pub use crate::rpcrt4::ndr_marshall::NdrUnmarshaller;
pub use crate::rpcrt4::ndr_stubless::NdrpCompleteAsyncClientCall;
pub use crate::rpcrt4::ndr_stubless::NdrpCompleteAsyncServerCall;
pub use crate::rpcrt4::rpc_message::RPCRT4_BuildBindHeader;
pub use crate::rpcrt4::rpc_message::RPCRT4_ClientConnectionAuth;
pub use crate::rpcrt4::rpc_transport::RPCRT4_CreateConnection;
pub use crate::rpcrt4::rpcrt4_main::RPCRT4_GetThreadCurrentCallHandle;
pub use crate::rpcrt4::rpc_transport::RPCRT4_OpenClientConnection;
pub use crate::rpcrt4::rpcrt4_main::RPCRT4_PushThreadContextHandle;
pub use crate::rpcrt4::rpc_message::RPCRT4_ReceiveWithAuth;
pub use crate::rpcrt4::rpc_transport::RPCRT4_ReleaseConnection;
pub use crate::rpcrt4::rpcrt4_main::RPCRT4_RemoveThreadContextHandle;
pub use crate::rpcrt4::rpc_message::RPCRT4_Send;
pub use crate::rpcrt4::rpc_server::RPCRT4_ServerFreeAllRegisteredAuthInfo;
pub use crate::rpcrt4::rpc_server::RPCRT4_ServerGetRegisteredAuthInfo;
pub use crate::rpcrt4::rpcrt4_main::RPCRT4_SetThreadCurrentConnection;
pub use crate::rpcrt4::rpc_server::RPCRT4_destroy_all_protseqs;
pub use crate::rpcrt4::rpc_server::RPCRT4_new_client;
pub use crate::rpcrt4::rpc_binding::RpcAuthInfo_IsEqual;
pub use crate::rpcrt4::rpc_binding::RpcBindingCopy;
pub use crate::rpcrt4::rpc_binding::RpcBindingFree;
pub use crate::rpcrt4::rpc_assoc::RpcContextHandle_GetUuid;
pub use crate::rpcrt4::rpc_assoc::RpcContextHandle_IsGuardCorrect;
pub use crate::rpcrt4::rpc_epmap::RpcEpResolveBinding;
pub use crate::rpcrt4::rpc_binding::RpcQualityOfService_IsEqual;
pub use crate::rpcrt4::rpcrt4_main::RpcRaiseException;
pub use crate::rpcrt4::rpc_assoc::RpcServerAssoc_AllocateContextHandle;
pub use crate::rpcrt4::rpc_assoc::RpcServerAssoc_FindContextHandle;
pub use crate::rpcrt4::rpc_assoc::RpcServerAssoc_ReleaseContextHandle;
pub use crate::rpcrt4::rpc_assoc::RpcServerAssoc_UpdateContextHandle;
pub use crate::rpcrt4::rpcrt4_main::RpcStringFreeA;
pub use crate::rpcrt4::rpcrt4_main::RpcStringFreeW;
pub use crate::rpcrt4::rpcrt4_main::UuidCreate;
pub use crate::rpcrt4::rpcrt4_main::UuidCreateNil;
pub use crate::rpcrt4::rpcrt4_main::UuidFromStringA;
pub use crate::rpcrt4::rpcrt4_main::UuidFromStringW;
pub use crate::rpcrt4::rpcrt4_main::UuidIsNil;
pub use crate::rpcrt4::rpcrt4_main::UuidToStringA;
pub use crate::rpcrt4::ndr_stubless::client_do_args;
pub use crate::rpcrt4::ndr_stubless::convert_old_args;
pub use crate::rpcrt4::ndr_ole::create_proxy;
pub use crate::rpcrt4::cstub::fill_delegated_proxy_table;
pub use crate::rpcrt4::unix_func::inet_ntop;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// LPRPCCHANNELBUFFER: c2rust, cproxy.c
pub type LPRPCCHANNELBUFFER = *mut IRpcChannelBuffer;
// PRPCOLEMESSAGE: c2rust, cstub.c
pub type PRPCOLEMESSAGE = *mut RPCOLEMESSAGE;
// epm_endpoints: c2rust, rpc_epmap.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct epm_endpoints {
    pub protseq: *const ::core::ffi::c_char,
    pub endpoint: *const ::core::ffi::c_char,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn NdrProxyForwardingFunction10(); // thunks.c
    pub fn NdrProxyForwardingFunction100(); // thunks.c
    pub fn NdrProxyForwardingFunction1000(); // thunks.c
    pub fn NdrProxyForwardingFunction1001(); // thunks.c
    pub fn NdrProxyForwardingFunction1002(); // thunks.c
    pub fn NdrProxyForwardingFunction1003(); // thunks.c
    pub fn NdrProxyForwardingFunction1004(); // thunks.c
    pub fn NdrProxyForwardingFunction1005(); // thunks.c
    pub fn NdrProxyForwardingFunction1006(); // thunks.c
    pub fn NdrProxyForwardingFunction1007(); // thunks.c
    pub fn NdrProxyForwardingFunction1008(); // thunks.c
    pub fn NdrProxyForwardingFunction1009(); // thunks.c
    pub fn NdrProxyForwardingFunction101(); // thunks.c
    pub fn NdrProxyForwardingFunction1010(); // thunks.c
    pub fn NdrProxyForwardingFunction1011(); // thunks.c
    pub fn NdrProxyForwardingFunction1012(); // thunks.c
    pub fn NdrProxyForwardingFunction1013(); // thunks.c
    pub fn NdrProxyForwardingFunction1014(); // thunks.c
    pub fn NdrProxyForwardingFunction1015(); // thunks.c
    pub fn NdrProxyForwardingFunction1016(); // thunks.c
    pub fn NdrProxyForwardingFunction1017(); // thunks.c
    pub fn NdrProxyForwardingFunction1018(); // thunks.c
    pub fn NdrProxyForwardingFunction1019(); // thunks.c
    pub fn NdrProxyForwardingFunction102(); // thunks.c
    pub fn NdrProxyForwardingFunction1020(); // thunks.c
    pub fn NdrProxyForwardingFunction1021(); // thunks.c
    pub fn NdrProxyForwardingFunction1022(); // thunks.c
    pub fn NdrProxyForwardingFunction1023(); // thunks.c
    pub fn NdrProxyForwardingFunction103(); // thunks.c
    pub fn NdrProxyForwardingFunction104(); // thunks.c
    pub fn NdrProxyForwardingFunction105(); // thunks.c
    pub fn NdrProxyForwardingFunction106(); // thunks.c
    pub fn NdrProxyForwardingFunction107(); // thunks.c
    pub fn NdrProxyForwardingFunction108(); // thunks.c
    pub fn NdrProxyForwardingFunction109(); // thunks.c
    pub fn NdrProxyForwardingFunction11(); // thunks.c
    pub fn NdrProxyForwardingFunction110(); // thunks.c
    pub fn NdrProxyForwardingFunction111(); // thunks.c
    pub fn NdrProxyForwardingFunction112(); // thunks.c
    pub fn NdrProxyForwardingFunction113(); // thunks.c
    pub fn NdrProxyForwardingFunction114(); // thunks.c
    pub fn NdrProxyForwardingFunction115(); // thunks.c
    pub fn NdrProxyForwardingFunction116(); // thunks.c
    pub fn NdrProxyForwardingFunction117(); // thunks.c
    pub fn NdrProxyForwardingFunction118(); // thunks.c
    pub fn NdrProxyForwardingFunction119(); // thunks.c
    pub fn NdrProxyForwardingFunction12(); // thunks.c
    pub fn NdrProxyForwardingFunction120(); // thunks.c
    pub fn NdrProxyForwardingFunction121(); // thunks.c
    pub fn NdrProxyForwardingFunction122(); // thunks.c
    pub fn NdrProxyForwardingFunction123(); // thunks.c
    pub fn NdrProxyForwardingFunction124(); // thunks.c
    pub fn NdrProxyForwardingFunction125(); // thunks.c
    pub fn NdrProxyForwardingFunction126(); // thunks.c
    pub fn NdrProxyForwardingFunction127(); // thunks.c
    pub fn NdrProxyForwardingFunction128(); // thunks.c
    pub fn NdrProxyForwardingFunction129(); // thunks.c
    pub fn NdrProxyForwardingFunction13(); // thunks.c
    pub fn NdrProxyForwardingFunction130(); // thunks.c
    pub fn NdrProxyForwardingFunction131(); // thunks.c
    pub fn NdrProxyForwardingFunction132(); // thunks.c
    pub fn NdrProxyForwardingFunction133(); // thunks.c
    pub fn NdrProxyForwardingFunction134(); // thunks.c
    pub fn NdrProxyForwardingFunction135(); // thunks.c
    pub fn NdrProxyForwardingFunction136(); // thunks.c
    pub fn NdrProxyForwardingFunction137(); // thunks.c
    pub fn NdrProxyForwardingFunction138(); // thunks.c
    pub fn NdrProxyForwardingFunction139(); // thunks.c
    pub fn NdrProxyForwardingFunction14(); // thunks.c
    pub fn NdrProxyForwardingFunction140(); // thunks.c
    pub fn NdrProxyForwardingFunction141(); // thunks.c
    pub fn NdrProxyForwardingFunction142(); // thunks.c
    pub fn NdrProxyForwardingFunction143(); // thunks.c
    pub fn NdrProxyForwardingFunction144(); // thunks.c
    pub fn NdrProxyForwardingFunction145(); // thunks.c
    pub fn NdrProxyForwardingFunction146(); // thunks.c
    pub fn NdrProxyForwardingFunction147(); // thunks.c
    pub fn NdrProxyForwardingFunction148(); // thunks.c
    pub fn NdrProxyForwardingFunction149(); // thunks.c
    pub fn NdrProxyForwardingFunction15(); // thunks.c
    pub fn NdrProxyForwardingFunction150(); // thunks.c
    pub fn NdrProxyForwardingFunction151(); // thunks.c
    pub fn NdrProxyForwardingFunction152(); // thunks.c
    pub fn NdrProxyForwardingFunction153(); // thunks.c
    pub fn NdrProxyForwardingFunction154(); // thunks.c
    pub fn NdrProxyForwardingFunction155(); // thunks.c
    pub fn NdrProxyForwardingFunction156(); // thunks.c
    pub fn NdrProxyForwardingFunction157(); // thunks.c
    pub fn NdrProxyForwardingFunction158(); // thunks.c
    pub fn NdrProxyForwardingFunction159(); // thunks.c
    pub fn NdrProxyForwardingFunction16(); // thunks.c
    pub fn NdrProxyForwardingFunction160(); // thunks.c
    pub fn NdrProxyForwardingFunction161(); // thunks.c
    pub fn NdrProxyForwardingFunction162(); // thunks.c
    pub fn NdrProxyForwardingFunction163(); // thunks.c
    pub fn NdrProxyForwardingFunction164(); // thunks.c
    pub fn NdrProxyForwardingFunction165(); // thunks.c
    pub fn NdrProxyForwardingFunction166(); // thunks.c
    pub fn NdrProxyForwardingFunction167(); // thunks.c
    pub fn NdrProxyForwardingFunction168(); // thunks.c
    pub fn NdrProxyForwardingFunction169(); // thunks.c
    pub fn NdrProxyForwardingFunction17(); // thunks.c
    pub fn NdrProxyForwardingFunction170(); // thunks.c
    pub fn NdrProxyForwardingFunction171(); // thunks.c
    pub fn NdrProxyForwardingFunction172(); // thunks.c
    pub fn NdrProxyForwardingFunction173(); // thunks.c
    pub fn NdrProxyForwardingFunction174(); // thunks.c
    pub fn NdrProxyForwardingFunction175(); // thunks.c
    pub fn NdrProxyForwardingFunction176(); // thunks.c
    pub fn NdrProxyForwardingFunction177(); // thunks.c
    pub fn NdrProxyForwardingFunction178(); // thunks.c
    pub fn NdrProxyForwardingFunction179(); // thunks.c
    pub fn NdrProxyForwardingFunction18(); // thunks.c
    pub fn NdrProxyForwardingFunction180(); // thunks.c
    pub fn NdrProxyForwardingFunction181(); // thunks.c
    pub fn NdrProxyForwardingFunction182(); // thunks.c
    pub fn NdrProxyForwardingFunction183(); // thunks.c
    pub fn NdrProxyForwardingFunction184(); // thunks.c
    pub fn NdrProxyForwardingFunction185(); // thunks.c
    pub fn NdrProxyForwardingFunction186(); // thunks.c
    pub fn NdrProxyForwardingFunction187(); // thunks.c
    pub fn NdrProxyForwardingFunction188(); // thunks.c
    pub fn NdrProxyForwardingFunction189(); // thunks.c
    pub fn NdrProxyForwardingFunction19(); // thunks.c
    pub fn NdrProxyForwardingFunction190(); // thunks.c
    pub fn NdrProxyForwardingFunction191(); // thunks.c
    pub fn NdrProxyForwardingFunction192(); // thunks.c
    pub fn NdrProxyForwardingFunction193(); // thunks.c
    pub fn NdrProxyForwardingFunction194(); // thunks.c
    pub fn NdrProxyForwardingFunction195(); // thunks.c
    pub fn NdrProxyForwardingFunction196(); // thunks.c
    pub fn NdrProxyForwardingFunction197(); // thunks.c
    pub fn NdrProxyForwardingFunction198(); // thunks.c
    pub fn NdrProxyForwardingFunction199(); // thunks.c
    pub fn NdrProxyForwardingFunction20(); // thunks.c
    pub fn NdrProxyForwardingFunction200(); // thunks.c
    pub fn NdrProxyForwardingFunction201(); // thunks.c
    pub fn NdrProxyForwardingFunction202(); // thunks.c
    pub fn NdrProxyForwardingFunction203(); // thunks.c
    pub fn NdrProxyForwardingFunction204(); // thunks.c
    pub fn NdrProxyForwardingFunction205(); // thunks.c
    pub fn NdrProxyForwardingFunction206(); // thunks.c
    pub fn NdrProxyForwardingFunction207(); // thunks.c
    pub fn NdrProxyForwardingFunction208(); // thunks.c
    pub fn NdrProxyForwardingFunction209(); // thunks.c
    pub fn NdrProxyForwardingFunction21(); // thunks.c
    pub fn NdrProxyForwardingFunction210(); // thunks.c
    pub fn NdrProxyForwardingFunction211(); // thunks.c
    pub fn NdrProxyForwardingFunction212(); // thunks.c
    pub fn NdrProxyForwardingFunction213(); // thunks.c
    pub fn NdrProxyForwardingFunction214(); // thunks.c
    pub fn NdrProxyForwardingFunction215(); // thunks.c
    pub fn NdrProxyForwardingFunction216(); // thunks.c
    pub fn NdrProxyForwardingFunction217(); // thunks.c
    pub fn NdrProxyForwardingFunction218(); // thunks.c
    pub fn NdrProxyForwardingFunction219(); // thunks.c
    pub fn NdrProxyForwardingFunction22(); // thunks.c
    pub fn NdrProxyForwardingFunction220(); // thunks.c
    pub fn NdrProxyForwardingFunction221(); // thunks.c
    pub fn NdrProxyForwardingFunction222(); // thunks.c
    pub fn NdrProxyForwardingFunction223(); // thunks.c
    pub fn NdrProxyForwardingFunction224(); // thunks.c
    pub fn NdrProxyForwardingFunction225(); // thunks.c
    pub fn NdrProxyForwardingFunction226(); // thunks.c
    pub fn NdrProxyForwardingFunction227(); // thunks.c
    pub fn NdrProxyForwardingFunction228(); // thunks.c
    pub fn NdrProxyForwardingFunction229(); // thunks.c
    pub fn NdrProxyForwardingFunction23(); // thunks.c
    pub fn NdrProxyForwardingFunction230(); // thunks.c
    pub fn NdrProxyForwardingFunction231(); // thunks.c
    pub fn NdrProxyForwardingFunction232(); // thunks.c
    pub fn NdrProxyForwardingFunction233(); // thunks.c
    pub fn NdrProxyForwardingFunction234(); // thunks.c
    pub fn NdrProxyForwardingFunction235(); // thunks.c
    pub fn NdrProxyForwardingFunction236(); // thunks.c
    pub fn NdrProxyForwardingFunction237(); // thunks.c
    pub fn NdrProxyForwardingFunction238(); // thunks.c
    pub fn NdrProxyForwardingFunction239(); // thunks.c
    pub fn NdrProxyForwardingFunction24(); // thunks.c
    pub fn NdrProxyForwardingFunction240(); // thunks.c
    pub fn NdrProxyForwardingFunction241(); // thunks.c
    pub fn NdrProxyForwardingFunction242(); // thunks.c
    pub fn NdrProxyForwardingFunction243(); // thunks.c
    pub fn NdrProxyForwardingFunction244(); // thunks.c
    pub fn NdrProxyForwardingFunction245(); // thunks.c
    pub fn NdrProxyForwardingFunction246(); // thunks.c
    pub fn NdrProxyForwardingFunction247(); // thunks.c
    pub fn NdrProxyForwardingFunction248(); // thunks.c
    pub fn NdrProxyForwardingFunction249(); // thunks.c
    pub fn NdrProxyForwardingFunction25(); // thunks.c
    pub fn NdrProxyForwardingFunction250(); // thunks.c
    pub fn NdrProxyForwardingFunction251(); // thunks.c
    pub fn NdrProxyForwardingFunction252(); // thunks.c
    pub fn NdrProxyForwardingFunction253(); // thunks.c
    pub fn NdrProxyForwardingFunction254(); // thunks.c
    pub fn NdrProxyForwardingFunction255(); // thunks.c
    pub fn NdrProxyForwardingFunction256(); // thunks.c
    pub fn NdrProxyForwardingFunction257(); // thunks.c
    pub fn NdrProxyForwardingFunction258(); // thunks.c
    pub fn NdrProxyForwardingFunction259(); // thunks.c
    pub fn NdrProxyForwardingFunction26(); // thunks.c
    pub fn NdrProxyForwardingFunction260(); // thunks.c
    pub fn NdrProxyForwardingFunction261(); // thunks.c
    pub fn NdrProxyForwardingFunction262(); // thunks.c
    pub fn NdrProxyForwardingFunction263(); // thunks.c
    pub fn NdrProxyForwardingFunction264(); // thunks.c
    pub fn NdrProxyForwardingFunction265(); // thunks.c
    pub fn NdrProxyForwardingFunction266(); // thunks.c
    pub fn NdrProxyForwardingFunction267(); // thunks.c
    pub fn NdrProxyForwardingFunction268(); // thunks.c
    pub fn NdrProxyForwardingFunction269(); // thunks.c
    pub fn NdrProxyForwardingFunction27(); // thunks.c
    pub fn NdrProxyForwardingFunction270(); // thunks.c
    pub fn NdrProxyForwardingFunction271(); // thunks.c
    pub fn NdrProxyForwardingFunction272(); // thunks.c
    pub fn NdrProxyForwardingFunction273(); // thunks.c
    pub fn NdrProxyForwardingFunction274(); // thunks.c
    pub fn NdrProxyForwardingFunction275(); // thunks.c
    pub fn NdrProxyForwardingFunction276(); // thunks.c
    pub fn NdrProxyForwardingFunction277(); // thunks.c
    pub fn NdrProxyForwardingFunction278(); // thunks.c
    pub fn NdrProxyForwardingFunction279(); // thunks.c
    pub fn NdrProxyForwardingFunction28(); // thunks.c
    pub fn NdrProxyForwardingFunction280(); // thunks.c
    pub fn NdrProxyForwardingFunction281(); // thunks.c
    pub fn NdrProxyForwardingFunction282(); // thunks.c
    pub fn NdrProxyForwardingFunction283(); // thunks.c
    pub fn NdrProxyForwardingFunction284(); // thunks.c
    pub fn NdrProxyForwardingFunction285(); // thunks.c
    pub fn NdrProxyForwardingFunction286(); // thunks.c
    pub fn NdrProxyForwardingFunction287(); // thunks.c
    pub fn NdrProxyForwardingFunction288(); // thunks.c
    pub fn NdrProxyForwardingFunction289(); // thunks.c
    pub fn NdrProxyForwardingFunction29(); // thunks.c
    pub fn NdrProxyForwardingFunction290(); // thunks.c
    pub fn NdrProxyForwardingFunction291(); // thunks.c
    pub fn NdrProxyForwardingFunction292(); // thunks.c
    pub fn NdrProxyForwardingFunction293(); // thunks.c
    pub fn NdrProxyForwardingFunction294(); // thunks.c
    pub fn NdrProxyForwardingFunction295(); // thunks.c
    pub fn NdrProxyForwardingFunction296(); // thunks.c
    pub fn NdrProxyForwardingFunction297(); // thunks.c
    pub fn NdrProxyForwardingFunction298(); // thunks.c
    pub fn NdrProxyForwardingFunction299(); // thunks.c
    pub fn NdrProxyForwardingFunction3(); // thunks.c
    /// thunks.c `call_server_func`, defined in asm (rpcrt4::thunks_asm).
    pub fn call_server_func(func: SERVER_ROUTINE, args: *mut ::core::ffi::c_uchar, stack_size: ::core::ffi::c_uint, header: *const NDR_PROC_PARTIAL_OIF_HEADER) -> LONG_PTR;
    pub fn NdrProxyForwardingFunction30(); // thunks.c
    pub fn NdrProxyForwardingFunction300(); // thunks.c
    pub fn NdrProxyForwardingFunction301(); // thunks.c
    pub fn NdrProxyForwardingFunction302(); // thunks.c
    pub fn NdrProxyForwardingFunction303(); // thunks.c
    pub fn NdrProxyForwardingFunction304(); // thunks.c
    pub fn NdrProxyForwardingFunction305(); // thunks.c
    pub fn NdrProxyForwardingFunction306(); // thunks.c
    pub fn NdrProxyForwardingFunction307(); // thunks.c
    pub fn NdrProxyForwardingFunction308(); // thunks.c
    pub fn NdrProxyForwardingFunction309(); // thunks.c
    pub fn NdrProxyForwardingFunction31(); // thunks.c
    pub fn NdrProxyForwardingFunction310(); // thunks.c
    pub fn NdrProxyForwardingFunction311(); // thunks.c
    pub fn NdrProxyForwardingFunction312(); // thunks.c
    pub fn NdrProxyForwardingFunction313(); // thunks.c
    pub fn NdrProxyForwardingFunction314(); // thunks.c
    pub fn NdrProxyForwardingFunction315(); // thunks.c
    pub fn NdrProxyForwardingFunction316(); // thunks.c
    pub fn NdrProxyForwardingFunction317(); // thunks.c
    pub fn NdrProxyForwardingFunction318(); // thunks.c
    pub fn NdrProxyForwardingFunction319(); // thunks.c
    pub fn NdrProxyForwardingFunction32(); // thunks.c
    pub fn NdrProxyForwardingFunction320(); // thunks.c
    pub fn NdrProxyForwardingFunction321(); // thunks.c
    pub fn NdrProxyForwardingFunction322(); // thunks.c
    pub fn NdrProxyForwardingFunction323(); // thunks.c
    pub fn NdrProxyForwardingFunction324(); // thunks.c
    pub fn NdrProxyForwardingFunction325(); // thunks.c
    pub fn NdrProxyForwardingFunction326(); // thunks.c
    pub fn NdrProxyForwardingFunction327(); // thunks.c
    pub fn NdrProxyForwardingFunction328(); // thunks.c
    pub fn NdrProxyForwardingFunction329(); // thunks.c
    pub fn NdrProxyForwardingFunction33(); // thunks.c
    pub fn NdrProxyForwardingFunction330(); // thunks.c
    pub fn NdrProxyForwardingFunction331(); // thunks.c
    pub fn NdrProxyForwardingFunction332(); // thunks.c
    pub fn NdrProxyForwardingFunction333(); // thunks.c
    pub fn NdrProxyForwardingFunction334(); // thunks.c
    pub fn NdrProxyForwardingFunction335(); // thunks.c
    pub fn NdrProxyForwardingFunction336(); // thunks.c
    pub fn NdrProxyForwardingFunction337(); // thunks.c
    pub fn NdrProxyForwardingFunction338(); // thunks.c
    pub fn NdrProxyForwardingFunction339(); // thunks.c
    pub fn NdrProxyForwardingFunction34(); // thunks.c
    pub fn NdrProxyForwardingFunction340(); // thunks.c
    pub fn NdrProxyForwardingFunction341(); // thunks.c
    pub fn NdrProxyForwardingFunction342(); // thunks.c
    pub fn NdrProxyForwardingFunction343(); // thunks.c
    pub fn NdrProxyForwardingFunction344(); // thunks.c
    pub fn NdrProxyForwardingFunction345(); // thunks.c
    pub fn NdrProxyForwardingFunction346(); // thunks.c
    pub fn NdrProxyForwardingFunction347(); // thunks.c
    pub fn NdrProxyForwardingFunction348(); // thunks.c
    pub fn NdrProxyForwardingFunction349(); // thunks.c
    pub fn NdrProxyForwardingFunction35(); // thunks.c
    pub fn NdrProxyForwardingFunction350(); // thunks.c
    pub fn NdrProxyForwardingFunction351(); // thunks.c
    pub fn NdrProxyForwardingFunction352(); // thunks.c
    pub fn NdrProxyForwardingFunction353(); // thunks.c
    pub fn NdrProxyForwardingFunction354(); // thunks.c
    pub fn NdrProxyForwardingFunction355(); // thunks.c
    pub fn NdrProxyForwardingFunction356(); // thunks.c
    pub fn NdrProxyForwardingFunction357(); // thunks.c
    pub fn NdrProxyForwardingFunction358(); // thunks.c
    pub fn NdrProxyForwardingFunction359(); // thunks.c
    pub fn NdrProxyForwardingFunction36(); // thunks.c
    pub fn NdrProxyForwardingFunction360(); // thunks.c
    pub fn NdrProxyForwardingFunction361(); // thunks.c
    pub fn NdrProxyForwardingFunction362(); // thunks.c
    pub fn NdrProxyForwardingFunction363(); // thunks.c
    pub fn NdrProxyForwardingFunction364(); // thunks.c
    pub fn NdrProxyForwardingFunction365(); // thunks.c
    pub fn NdrProxyForwardingFunction366(); // thunks.c
    pub fn NdrProxyForwardingFunction367(); // thunks.c
    pub fn NdrProxyForwardingFunction368(); // thunks.c
    pub fn NdrProxyForwardingFunction369(); // thunks.c
    pub fn NdrProxyForwardingFunction37(); // thunks.c
    pub fn NdrProxyForwardingFunction370(); // thunks.c
    pub fn NdrProxyForwardingFunction371(); // thunks.c
    pub fn NdrProxyForwardingFunction372(); // thunks.c
    pub fn NdrProxyForwardingFunction373(); // thunks.c
    pub fn NdrProxyForwardingFunction374(); // thunks.c
    pub fn NdrProxyForwardingFunction375(); // thunks.c
    pub fn NdrProxyForwardingFunction376(); // thunks.c
    pub fn NdrProxyForwardingFunction377(); // thunks.c
    pub fn NdrProxyForwardingFunction378(); // thunks.c
    pub fn NdrProxyForwardingFunction379(); // thunks.c
    pub fn NdrProxyForwardingFunction38(); // thunks.c
    pub fn NdrProxyForwardingFunction380(); // thunks.c
    pub fn NdrProxyForwardingFunction381(); // thunks.c
    pub fn NdrProxyForwardingFunction382(); // thunks.c
    pub fn NdrProxyForwardingFunction383(); // thunks.c
    pub fn NdrProxyForwardingFunction384(); // thunks.c
    pub fn NdrProxyForwardingFunction385(); // thunks.c
    pub fn NdrProxyForwardingFunction386(); // thunks.c
    pub fn NdrProxyForwardingFunction387(); // thunks.c
    pub fn NdrProxyForwardingFunction388(); // thunks.c
    pub fn NdrProxyForwardingFunction389(); // thunks.c
    pub fn NdrProxyForwardingFunction39(); // thunks.c
    pub fn NdrProxyForwardingFunction390(); // thunks.c
    pub fn NdrProxyForwardingFunction391(); // thunks.c
    pub fn NdrProxyForwardingFunction392(); // thunks.c
    pub fn NdrProxyForwardingFunction393(); // thunks.c
    pub fn NdrProxyForwardingFunction394(); // thunks.c
    pub fn NdrProxyForwardingFunction395(); // thunks.c
    pub fn NdrProxyForwardingFunction396(); // thunks.c
    pub fn NdrProxyForwardingFunction397(); // thunks.c
    pub fn NdrProxyForwardingFunction398(); // thunks.c
    pub fn NdrProxyForwardingFunction399(); // thunks.c
    pub fn NdrProxyForwardingFunction4(); // thunks.c
    pub fn NdrProxyForwardingFunction40(); // thunks.c
    pub fn NdrProxyForwardingFunction400(); // thunks.c
    pub fn NdrProxyForwardingFunction401(); // thunks.c
    pub fn NdrProxyForwardingFunction402(); // thunks.c
    pub fn NdrProxyForwardingFunction403(); // thunks.c
    pub fn NdrProxyForwardingFunction404(); // thunks.c
    pub fn NdrProxyForwardingFunction405(); // thunks.c
    pub fn NdrProxyForwardingFunction406(); // thunks.c
    pub fn NdrProxyForwardingFunction407(); // thunks.c
    pub fn NdrProxyForwardingFunction408(); // thunks.c
    pub fn NdrProxyForwardingFunction409(); // thunks.c
    pub fn NdrProxyForwardingFunction41(); // thunks.c
    pub fn NdrProxyForwardingFunction410(); // thunks.c
    pub fn NdrProxyForwardingFunction411(); // thunks.c
    pub fn NdrProxyForwardingFunction412(); // thunks.c
    pub fn NdrProxyForwardingFunction413(); // thunks.c
    pub fn NdrProxyForwardingFunction414(); // thunks.c
    pub fn NdrProxyForwardingFunction415(); // thunks.c
    pub fn NdrProxyForwardingFunction416(); // thunks.c
    pub fn NdrProxyForwardingFunction417(); // thunks.c
    pub fn NdrProxyForwardingFunction418(); // thunks.c
    pub fn NdrProxyForwardingFunction419(); // thunks.c
    pub fn NdrProxyForwardingFunction42(); // thunks.c
    pub fn NdrProxyForwardingFunction420(); // thunks.c
    pub fn NdrProxyForwardingFunction421(); // thunks.c
    pub fn NdrProxyForwardingFunction422(); // thunks.c
    pub fn NdrProxyForwardingFunction423(); // thunks.c
    pub fn NdrProxyForwardingFunction424(); // thunks.c
    pub fn NdrProxyForwardingFunction425(); // thunks.c
    pub fn NdrProxyForwardingFunction426(); // thunks.c
    pub fn NdrProxyForwardingFunction427(); // thunks.c
    pub fn NdrProxyForwardingFunction428(); // thunks.c
    pub fn NdrProxyForwardingFunction429(); // thunks.c
    pub fn NdrProxyForwardingFunction43(); // thunks.c
    pub fn NdrProxyForwardingFunction430(); // thunks.c
    pub fn NdrProxyForwardingFunction431(); // thunks.c
    pub fn NdrProxyForwardingFunction432(); // thunks.c
    pub fn NdrProxyForwardingFunction433(); // thunks.c
    pub fn NdrProxyForwardingFunction434(); // thunks.c
    pub fn NdrProxyForwardingFunction435(); // thunks.c
    pub fn NdrProxyForwardingFunction436(); // thunks.c
    pub fn NdrProxyForwardingFunction437(); // thunks.c
    pub fn NdrProxyForwardingFunction438(); // thunks.c
    pub fn NdrProxyForwardingFunction439(); // thunks.c
    pub fn NdrProxyForwardingFunction44(); // thunks.c
    pub fn NdrProxyForwardingFunction440(); // thunks.c
    pub fn NdrProxyForwardingFunction441(); // thunks.c
    pub fn NdrProxyForwardingFunction442(); // thunks.c
    pub fn NdrProxyForwardingFunction443(); // thunks.c
    pub fn NdrProxyForwardingFunction444(); // thunks.c
    pub fn NdrProxyForwardingFunction445(); // thunks.c
    pub fn NdrProxyForwardingFunction446(); // thunks.c
    pub fn NdrProxyForwardingFunction447(); // thunks.c
    pub fn NdrProxyForwardingFunction448(); // thunks.c
    pub fn NdrProxyForwardingFunction449(); // thunks.c
    pub fn NdrProxyForwardingFunction45(); // thunks.c
    pub fn NdrProxyForwardingFunction450(); // thunks.c
    pub fn NdrProxyForwardingFunction451(); // thunks.c
    pub fn NdrProxyForwardingFunction452(); // thunks.c
    pub fn NdrProxyForwardingFunction453(); // thunks.c
    pub fn NdrProxyForwardingFunction454(); // thunks.c
    pub fn NdrProxyForwardingFunction455(); // thunks.c
    pub fn NdrProxyForwardingFunction456(); // thunks.c
    pub fn NdrProxyForwardingFunction457(); // thunks.c
    pub fn NdrProxyForwardingFunction458(); // thunks.c
    pub fn NdrProxyForwardingFunction459(); // thunks.c
    pub fn NdrProxyForwardingFunction46(); // thunks.c
    pub fn NdrProxyForwardingFunction460(); // thunks.c
    pub fn NdrProxyForwardingFunction461(); // thunks.c
    pub fn NdrProxyForwardingFunction462(); // thunks.c
    pub fn NdrProxyForwardingFunction463(); // thunks.c
    pub fn NdrProxyForwardingFunction464(); // thunks.c
    pub fn NdrProxyForwardingFunction465(); // thunks.c
    pub fn NdrProxyForwardingFunction466(); // thunks.c
    pub fn NdrProxyForwardingFunction467(); // thunks.c
    pub fn NdrProxyForwardingFunction468(); // thunks.c
    pub fn NdrProxyForwardingFunction469(); // thunks.c
    pub fn NdrProxyForwardingFunction47(); // thunks.c
    pub fn NdrProxyForwardingFunction470(); // thunks.c
    pub fn NdrProxyForwardingFunction471(); // thunks.c
    pub fn NdrProxyForwardingFunction472(); // thunks.c
    pub fn NdrProxyForwardingFunction473(); // thunks.c
    pub fn NdrProxyForwardingFunction474(); // thunks.c
    pub fn NdrProxyForwardingFunction475(); // thunks.c
    pub fn NdrProxyForwardingFunction476(); // thunks.c
    pub fn NdrProxyForwardingFunction477(); // thunks.c
    pub fn NdrProxyForwardingFunction478(); // thunks.c
    pub fn NdrProxyForwardingFunction479(); // thunks.c
    pub fn NdrProxyForwardingFunction48(); // thunks.c
    pub fn NdrProxyForwardingFunction480(); // thunks.c
    pub fn NdrProxyForwardingFunction481(); // thunks.c
    pub fn NdrProxyForwardingFunction482(); // thunks.c
    pub fn NdrProxyForwardingFunction483(); // thunks.c
    pub fn NdrProxyForwardingFunction484(); // thunks.c
    pub fn NdrProxyForwardingFunction485(); // thunks.c
    pub fn NdrProxyForwardingFunction486(); // thunks.c
    pub fn NdrProxyForwardingFunction487(); // thunks.c
    pub fn NdrProxyForwardingFunction488(); // thunks.c
    pub fn NdrProxyForwardingFunction489(); // thunks.c
    pub fn NdrProxyForwardingFunction49(); // thunks.c
    pub fn NdrProxyForwardingFunction490(); // thunks.c
    pub fn NdrProxyForwardingFunction491(); // thunks.c
    pub fn NdrProxyForwardingFunction492(); // thunks.c
    pub fn NdrProxyForwardingFunction493(); // thunks.c
    pub fn NdrProxyForwardingFunction494(); // thunks.c
    pub fn NdrProxyForwardingFunction495(); // thunks.c
    pub fn NdrProxyForwardingFunction496(); // thunks.c
    pub fn NdrProxyForwardingFunction497(); // thunks.c
    pub fn NdrProxyForwardingFunction498(); // thunks.c
    pub fn NdrProxyForwardingFunction499(); // thunks.c
    pub fn NdrProxyForwardingFunction5(); // thunks.c
    pub fn NdrProxyForwardingFunction50(); // thunks.c
    pub fn NdrProxyForwardingFunction500(); // thunks.c
    pub fn NdrProxyForwardingFunction501(); // thunks.c
    pub fn NdrProxyForwardingFunction502(); // thunks.c
    pub fn NdrProxyForwardingFunction503(); // thunks.c
    pub fn NdrProxyForwardingFunction504(); // thunks.c
    pub fn NdrProxyForwardingFunction505(); // thunks.c
    pub fn NdrProxyForwardingFunction506(); // thunks.c
    pub fn NdrProxyForwardingFunction507(); // thunks.c
    pub fn NdrProxyForwardingFunction508(); // thunks.c
    pub fn NdrProxyForwardingFunction509(); // thunks.c
    pub fn NdrProxyForwardingFunction51(); // thunks.c
    pub fn NdrProxyForwardingFunction510(); // thunks.c
    pub fn NdrProxyForwardingFunction511(); // thunks.c
    pub fn NdrProxyForwardingFunction512(); // thunks.c
    pub fn NdrProxyForwardingFunction513(); // thunks.c
    pub fn NdrProxyForwardingFunction514(); // thunks.c
    pub fn NdrProxyForwardingFunction515(); // thunks.c
    pub fn NdrProxyForwardingFunction516(); // thunks.c
    pub fn NdrProxyForwardingFunction517(); // thunks.c
    pub fn NdrProxyForwardingFunction518(); // thunks.c
    pub fn NdrProxyForwardingFunction519(); // thunks.c
    pub fn NdrProxyForwardingFunction52(); // thunks.c
    pub fn NdrProxyForwardingFunction520(); // thunks.c
    pub fn NdrProxyForwardingFunction521(); // thunks.c
    pub fn NdrProxyForwardingFunction522(); // thunks.c
    pub fn NdrProxyForwardingFunction523(); // thunks.c
    pub fn NdrProxyForwardingFunction524(); // thunks.c
    pub fn NdrProxyForwardingFunction525(); // thunks.c
    pub fn NdrProxyForwardingFunction526(); // thunks.c
    pub fn NdrProxyForwardingFunction527(); // thunks.c
    pub fn NdrProxyForwardingFunction528(); // thunks.c
    pub fn NdrProxyForwardingFunction529(); // thunks.c
    pub fn NdrProxyForwardingFunction53(); // thunks.c
    pub fn NdrProxyForwardingFunction530(); // thunks.c
    pub fn NdrProxyForwardingFunction531(); // thunks.c
    pub fn NdrProxyForwardingFunction532(); // thunks.c
    pub fn NdrProxyForwardingFunction533(); // thunks.c
    pub fn NdrProxyForwardingFunction534(); // thunks.c
    pub fn NdrProxyForwardingFunction535(); // thunks.c
    pub fn NdrProxyForwardingFunction536(); // thunks.c
    pub fn NdrProxyForwardingFunction537(); // thunks.c
    pub fn NdrProxyForwardingFunction538(); // thunks.c
    pub fn NdrProxyForwardingFunction539(); // thunks.c
    pub fn NdrProxyForwardingFunction54(); // thunks.c
    pub fn NdrProxyForwardingFunction540(); // thunks.c
    pub fn NdrProxyForwardingFunction541(); // thunks.c
    pub fn NdrProxyForwardingFunction542(); // thunks.c
    pub fn NdrProxyForwardingFunction543(); // thunks.c
    pub fn NdrProxyForwardingFunction544(); // thunks.c
    pub fn NdrProxyForwardingFunction545(); // thunks.c
    pub fn NdrProxyForwardingFunction546(); // thunks.c
    pub fn NdrProxyForwardingFunction547(); // thunks.c
    pub fn NdrProxyForwardingFunction548(); // thunks.c
    pub fn NdrProxyForwardingFunction549(); // thunks.c
    pub fn NdrProxyForwardingFunction55(); // thunks.c
    pub fn NdrProxyForwardingFunction550(); // thunks.c
    pub fn NdrProxyForwardingFunction551(); // thunks.c
    pub fn NdrProxyForwardingFunction552(); // thunks.c
    pub fn NdrProxyForwardingFunction553(); // thunks.c
    pub fn NdrProxyForwardingFunction554(); // thunks.c
    pub fn NdrProxyForwardingFunction555(); // thunks.c
    pub fn NdrProxyForwardingFunction556(); // thunks.c
    pub fn NdrProxyForwardingFunction557(); // thunks.c
    pub fn NdrProxyForwardingFunction558(); // thunks.c
    pub fn NdrProxyForwardingFunction559(); // thunks.c
    pub fn NdrProxyForwardingFunction56(); // thunks.c
    pub fn NdrProxyForwardingFunction560(); // thunks.c
    pub fn NdrProxyForwardingFunction561(); // thunks.c
    pub fn NdrProxyForwardingFunction562(); // thunks.c
    pub fn NdrProxyForwardingFunction563(); // thunks.c
    pub fn NdrProxyForwardingFunction564(); // thunks.c
    pub fn NdrProxyForwardingFunction565(); // thunks.c
    pub fn NdrProxyForwardingFunction566(); // thunks.c
    pub fn NdrProxyForwardingFunction567(); // thunks.c
    pub fn NdrProxyForwardingFunction568(); // thunks.c
    pub fn NdrProxyForwardingFunction569(); // thunks.c
    pub fn NdrProxyForwardingFunction57(); // thunks.c
    pub fn NdrProxyForwardingFunction570(); // thunks.c
    pub fn NdrProxyForwardingFunction571(); // thunks.c
    pub fn NdrProxyForwardingFunction572(); // thunks.c
    pub fn NdrProxyForwardingFunction573(); // thunks.c
    pub fn NdrProxyForwardingFunction574(); // thunks.c
    pub fn NdrProxyForwardingFunction575(); // thunks.c
    pub fn NdrProxyForwardingFunction576(); // thunks.c
    pub fn NdrProxyForwardingFunction577(); // thunks.c
    pub fn NdrProxyForwardingFunction578(); // thunks.c
    pub fn NdrProxyForwardingFunction579(); // thunks.c
    pub fn NdrProxyForwardingFunction58(); // thunks.c
    pub fn NdrProxyForwardingFunction580(); // thunks.c
    pub fn NdrProxyForwardingFunction581(); // thunks.c
    pub fn NdrProxyForwardingFunction582(); // thunks.c
    pub fn NdrProxyForwardingFunction583(); // thunks.c
    pub fn NdrProxyForwardingFunction584(); // thunks.c
    pub fn NdrProxyForwardingFunction585(); // thunks.c
    pub fn NdrProxyForwardingFunction586(); // thunks.c
    pub fn NdrProxyForwardingFunction587(); // thunks.c
    pub fn NdrProxyForwardingFunction588(); // thunks.c
    pub fn NdrProxyForwardingFunction589(); // thunks.c
    pub fn NdrProxyForwardingFunction59(); // thunks.c
    pub fn NdrProxyForwardingFunction590(); // thunks.c
    pub fn NdrProxyForwardingFunction591(); // thunks.c
    pub fn NdrProxyForwardingFunction592(); // thunks.c
    pub fn NdrProxyForwardingFunction593(); // thunks.c
    pub fn NdrProxyForwardingFunction594(); // thunks.c
    pub fn NdrProxyForwardingFunction595(); // thunks.c
    pub fn NdrProxyForwardingFunction596(); // thunks.c
    pub fn NdrProxyForwardingFunction597(); // thunks.c
    pub fn NdrProxyForwardingFunction598(); // thunks.c
    pub fn NdrProxyForwardingFunction599(); // thunks.c
    pub fn NdrProxyForwardingFunction6(); // thunks.c
    pub fn NdrProxyForwardingFunction60(); // thunks.c
    pub fn NdrProxyForwardingFunction600(); // thunks.c
    pub fn NdrProxyForwardingFunction601(); // thunks.c
    pub fn NdrProxyForwardingFunction602(); // thunks.c
    pub fn NdrProxyForwardingFunction603(); // thunks.c
    pub fn NdrProxyForwardingFunction604(); // thunks.c
    pub fn NdrProxyForwardingFunction605(); // thunks.c
    pub fn NdrProxyForwardingFunction606(); // thunks.c
    pub fn NdrProxyForwardingFunction607(); // thunks.c
    pub fn NdrProxyForwardingFunction608(); // thunks.c
    pub fn NdrProxyForwardingFunction609(); // thunks.c
    pub fn NdrProxyForwardingFunction61(); // thunks.c
    pub fn NdrProxyForwardingFunction610(); // thunks.c
    pub fn NdrProxyForwardingFunction611(); // thunks.c
    pub fn NdrProxyForwardingFunction612(); // thunks.c
    pub fn NdrProxyForwardingFunction613(); // thunks.c
    pub fn NdrProxyForwardingFunction614(); // thunks.c
    pub fn NdrProxyForwardingFunction615(); // thunks.c
    pub fn NdrProxyForwardingFunction616(); // thunks.c
    pub fn NdrProxyForwardingFunction617(); // thunks.c
    pub fn NdrProxyForwardingFunction618(); // thunks.c
    pub fn NdrProxyForwardingFunction619(); // thunks.c
    pub fn NdrProxyForwardingFunction62(); // thunks.c
    pub fn NdrProxyForwardingFunction620(); // thunks.c
    pub fn NdrProxyForwardingFunction621(); // thunks.c
    pub fn NdrProxyForwardingFunction622(); // thunks.c
    pub fn NdrProxyForwardingFunction623(); // thunks.c
    pub fn NdrProxyForwardingFunction624(); // thunks.c
    pub fn NdrProxyForwardingFunction625(); // thunks.c
    pub fn NdrProxyForwardingFunction626(); // thunks.c
    pub fn NdrProxyForwardingFunction627(); // thunks.c
    pub fn NdrProxyForwardingFunction628(); // thunks.c
    pub fn NdrProxyForwardingFunction629(); // thunks.c
    pub fn NdrProxyForwardingFunction63(); // thunks.c
    pub fn NdrProxyForwardingFunction630(); // thunks.c
    pub fn NdrProxyForwardingFunction631(); // thunks.c
    pub fn NdrProxyForwardingFunction632(); // thunks.c
    pub fn NdrProxyForwardingFunction633(); // thunks.c
    pub fn NdrProxyForwardingFunction634(); // thunks.c
    pub fn NdrProxyForwardingFunction635(); // thunks.c
    pub fn NdrProxyForwardingFunction636(); // thunks.c
    pub fn NdrProxyForwardingFunction637(); // thunks.c
    pub fn NdrProxyForwardingFunction638(); // thunks.c
    pub fn NdrProxyForwardingFunction639(); // thunks.c
    pub fn NdrProxyForwardingFunction64(); // thunks.c
    pub fn NdrProxyForwardingFunction640(); // thunks.c
    pub fn NdrProxyForwardingFunction641(); // thunks.c
    pub fn NdrProxyForwardingFunction642(); // thunks.c
    pub fn NdrProxyForwardingFunction643(); // thunks.c
    pub fn NdrProxyForwardingFunction644(); // thunks.c
    pub fn NdrProxyForwardingFunction645(); // thunks.c
    pub fn NdrProxyForwardingFunction646(); // thunks.c
    pub fn NdrProxyForwardingFunction647(); // thunks.c
    pub fn NdrProxyForwardingFunction648(); // thunks.c
    pub fn NdrProxyForwardingFunction649(); // thunks.c
    pub fn NdrProxyForwardingFunction65(); // thunks.c
    pub fn NdrProxyForwardingFunction650(); // thunks.c
    pub fn NdrProxyForwardingFunction651(); // thunks.c
    pub fn NdrProxyForwardingFunction652(); // thunks.c
    pub fn NdrProxyForwardingFunction653(); // thunks.c
    pub fn NdrProxyForwardingFunction654(); // thunks.c
    pub fn NdrProxyForwardingFunction655(); // thunks.c
    pub fn NdrProxyForwardingFunction656(); // thunks.c
    pub fn NdrProxyForwardingFunction657(); // thunks.c
    pub fn NdrProxyForwardingFunction658(); // thunks.c
    pub fn NdrProxyForwardingFunction659(); // thunks.c
    pub fn NdrProxyForwardingFunction66(); // thunks.c
    pub fn NdrProxyForwardingFunction660(); // thunks.c
    pub fn NdrProxyForwardingFunction661(); // thunks.c
    pub fn NdrProxyForwardingFunction662(); // thunks.c
    pub fn NdrProxyForwardingFunction663(); // thunks.c
    pub fn NdrProxyForwardingFunction664(); // thunks.c
    pub fn NdrProxyForwardingFunction665(); // thunks.c
    pub fn NdrProxyForwardingFunction666(); // thunks.c
    pub fn NdrProxyForwardingFunction667(); // thunks.c
    pub fn NdrProxyForwardingFunction668(); // thunks.c
    pub fn NdrProxyForwardingFunction669(); // thunks.c
    pub fn NdrProxyForwardingFunction67(); // thunks.c
    pub fn NdrProxyForwardingFunction670(); // thunks.c
    pub fn NdrProxyForwardingFunction671(); // thunks.c
    pub fn NdrProxyForwardingFunction672(); // thunks.c
    pub fn NdrProxyForwardingFunction673(); // thunks.c
    pub fn NdrProxyForwardingFunction674(); // thunks.c
    pub fn NdrProxyForwardingFunction675(); // thunks.c
    pub fn NdrProxyForwardingFunction676(); // thunks.c
    pub fn NdrProxyForwardingFunction677(); // thunks.c
    pub fn NdrProxyForwardingFunction678(); // thunks.c
    pub fn NdrProxyForwardingFunction679(); // thunks.c
    pub fn NdrProxyForwardingFunction68(); // thunks.c
    pub fn NdrProxyForwardingFunction680(); // thunks.c
    pub fn NdrProxyForwardingFunction681(); // thunks.c
    pub fn NdrProxyForwardingFunction682(); // thunks.c
    pub fn NdrProxyForwardingFunction683(); // thunks.c
    pub fn NdrProxyForwardingFunction684(); // thunks.c
    pub fn NdrProxyForwardingFunction685(); // thunks.c
    pub fn NdrProxyForwardingFunction686(); // thunks.c
    pub fn NdrProxyForwardingFunction687(); // thunks.c
    pub fn NdrProxyForwardingFunction688(); // thunks.c
    pub fn NdrProxyForwardingFunction689(); // thunks.c
    pub fn NdrProxyForwardingFunction69(); // thunks.c
    pub fn NdrProxyForwardingFunction690(); // thunks.c
    pub fn NdrProxyForwardingFunction691(); // thunks.c
    pub fn NdrProxyForwardingFunction692(); // thunks.c
    pub fn NdrProxyForwardingFunction693(); // thunks.c
    pub fn NdrProxyForwardingFunction694(); // thunks.c
    pub fn NdrProxyForwardingFunction695(); // thunks.c
    pub fn NdrProxyForwardingFunction696(); // thunks.c
    pub fn NdrProxyForwardingFunction697(); // thunks.c
    pub fn NdrProxyForwardingFunction698(); // thunks.c
    pub fn NdrProxyForwardingFunction699(); // thunks.c
    pub fn NdrProxyForwardingFunction7(); // thunks.c
    pub fn NdrProxyForwardingFunction70(); // thunks.c
    pub fn NdrProxyForwardingFunction700(); // thunks.c
    pub fn NdrProxyForwardingFunction701(); // thunks.c
    pub fn NdrProxyForwardingFunction702(); // thunks.c
    pub fn NdrProxyForwardingFunction703(); // thunks.c
    pub fn NdrProxyForwardingFunction704(); // thunks.c
    pub fn NdrProxyForwardingFunction705(); // thunks.c
    pub fn NdrProxyForwardingFunction706(); // thunks.c
    pub fn NdrProxyForwardingFunction707(); // thunks.c
    pub fn NdrProxyForwardingFunction708(); // thunks.c
    pub fn NdrProxyForwardingFunction709(); // thunks.c
    pub fn NdrProxyForwardingFunction71(); // thunks.c
    pub fn NdrProxyForwardingFunction710(); // thunks.c
    pub fn NdrProxyForwardingFunction711(); // thunks.c
    pub fn NdrProxyForwardingFunction712(); // thunks.c
    pub fn NdrProxyForwardingFunction713(); // thunks.c
    pub fn NdrProxyForwardingFunction714(); // thunks.c
    pub fn NdrProxyForwardingFunction715(); // thunks.c
    pub fn NdrProxyForwardingFunction716(); // thunks.c
    pub fn NdrProxyForwardingFunction717(); // thunks.c
    pub fn NdrProxyForwardingFunction718(); // thunks.c
    pub fn NdrProxyForwardingFunction719(); // thunks.c
    pub fn NdrProxyForwardingFunction72(); // thunks.c
    pub fn NdrProxyForwardingFunction720(); // thunks.c
    pub fn NdrProxyForwardingFunction721(); // thunks.c
    pub fn NdrProxyForwardingFunction722(); // thunks.c
    pub fn NdrProxyForwardingFunction723(); // thunks.c
    pub fn NdrProxyForwardingFunction724(); // thunks.c
    pub fn NdrProxyForwardingFunction725(); // thunks.c
    pub fn NdrProxyForwardingFunction726(); // thunks.c
    pub fn NdrProxyForwardingFunction727(); // thunks.c
    pub fn NdrProxyForwardingFunction728(); // thunks.c
    pub fn NdrProxyForwardingFunction729(); // thunks.c
    pub fn NdrProxyForwardingFunction73(); // thunks.c
    pub fn NdrProxyForwardingFunction730(); // thunks.c
    pub fn NdrProxyForwardingFunction731(); // thunks.c
    pub fn NdrProxyForwardingFunction732(); // thunks.c
    pub fn NdrProxyForwardingFunction733(); // thunks.c
    pub fn NdrProxyForwardingFunction734(); // thunks.c
    pub fn NdrProxyForwardingFunction735(); // thunks.c
    pub fn NdrProxyForwardingFunction736(); // thunks.c
    pub fn NdrProxyForwardingFunction737(); // thunks.c
    pub fn NdrProxyForwardingFunction738(); // thunks.c
    pub fn NdrProxyForwardingFunction739(); // thunks.c
    pub fn NdrProxyForwardingFunction74(); // thunks.c
    pub fn NdrProxyForwardingFunction740(); // thunks.c
    pub fn NdrProxyForwardingFunction741(); // thunks.c
    pub fn NdrProxyForwardingFunction742(); // thunks.c
    pub fn NdrProxyForwardingFunction743(); // thunks.c
    pub fn NdrProxyForwardingFunction744(); // thunks.c
    pub fn NdrProxyForwardingFunction745(); // thunks.c
    pub fn NdrProxyForwardingFunction746(); // thunks.c
    pub fn NdrProxyForwardingFunction747(); // thunks.c
    pub fn NdrProxyForwardingFunction748(); // thunks.c
    pub fn NdrProxyForwardingFunction749(); // thunks.c
    pub fn NdrProxyForwardingFunction75(); // thunks.c
    pub fn NdrProxyForwardingFunction750(); // thunks.c
    pub fn NdrProxyForwardingFunction751(); // thunks.c
    pub fn NdrProxyForwardingFunction752(); // thunks.c
    pub fn NdrProxyForwardingFunction753(); // thunks.c
    pub fn NdrProxyForwardingFunction754(); // thunks.c
    pub fn NdrProxyForwardingFunction755(); // thunks.c
    pub fn NdrProxyForwardingFunction756(); // thunks.c
    pub fn NdrProxyForwardingFunction757(); // thunks.c
    pub fn NdrProxyForwardingFunction758(); // thunks.c
    pub fn NdrProxyForwardingFunction759(); // thunks.c
    pub fn NdrProxyForwardingFunction76(); // thunks.c
    pub fn NdrProxyForwardingFunction760(); // thunks.c
    pub fn NdrProxyForwardingFunction761(); // thunks.c
    pub fn NdrProxyForwardingFunction762(); // thunks.c
    pub fn NdrProxyForwardingFunction763(); // thunks.c
    pub fn NdrProxyForwardingFunction764(); // thunks.c
    pub fn NdrProxyForwardingFunction765(); // thunks.c
    pub fn NdrProxyForwardingFunction766(); // thunks.c
    pub fn NdrProxyForwardingFunction767(); // thunks.c
    pub fn NdrProxyForwardingFunction768(); // thunks.c
    pub fn NdrProxyForwardingFunction769(); // thunks.c
    pub fn NdrProxyForwardingFunction77(); // thunks.c
    pub fn NdrProxyForwardingFunction770(); // thunks.c
    pub fn NdrProxyForwardingFunction771(); // thunks.c
    pub fn NdrProxyForwardingFunction772(); // thunks.c
    pub fn NdrProxyForwardingFunction773(); // thunks.c
    pub fn NdrProxyForwardingFunction774(); // thunks.c
    pub fn NdrProxyForwardingFunction775(); // thunks.c
    pub fn NdrProxyForwardingFunction776(); // thunks.c
    pub fn NdrProxyForwardingFunction777(); // thunks.c
    pub fn NdrProxyForwardingFunction778(); // thunks.c
    pub fn NdrProxyForwardingFunction779(); // thunks.c
    pub fn NdrProxyForwardingFunction78(); // thunks.c
    pub fn NdrProxyForwardingFunction780(); // thunks.c
    pub fn NdrProxyForwardingFunction781(); // thunks.c
    pub fn NdrProxyForwardingFunction782(); // thunks.c
    pub fn NdrProxyForwardingFunction783(); // thunks.c
    pub fn NdrProxyForwardingFunction784(); // thunks.c
    pub fn NdrProxyForwardingFunction785(); // thunks.c
    pub fn NdrProxyForwardingFunction786(); // thunks.c
    pub fn NdrProxyForwardingFunction787(); // thunks.c
    pub fn NdrProxyForwardingFunction788(); // thunks.c
    pub fn NdrProxyForwardingFunction789(); // thunks.c
    pub fn NdrProxyForwardingFunction79(); // thunks.c
    pub fn NdrProxyForwardingFunction790(); // thunks.c
    pub fn NdrProxyForwardingFunction791(); // thunks.c
    pub fn NdrProxyForwardingFunction792(); // thunks.c
    pub fn NdrProxyForwardingFunction793(); // thunks.c
    pub fn NdrProxyForwardingFunction794(); // thunks.c
    pub fn NdrProxyForwardingFunction795(); // thunks.c
    pub fn NdrProxyForwardingFunction796(); // thunks.c
    pub fn NdrProxyForwardingFunction797(); // thunks.c
    pub fn NdrProxyForwardingFunction798(); // thunks.c
    pub fn NdrProxyForwardingFunction799(); // thunks.c
    pub fn NdrProxyForwardingFunction8(); // thunks.c
    pub fn NdrProxyForwardingFunction80(); // thunks.c
    pub fn NdrProxyForwardingFunction800(); // thunks.c
    pub fn NdrProxyForwardingFunction801(); // thunks.c
    pub fn NdrProxyForwardingFunction802(); // thunks.c
    pub fn NdrProxyForwardingFunction803(); // thunks.c
    pub fn NdrProxyForwardingFunction804(); // thunks.c
    pub fn NdrProxyForwardingFunction805(); // thunks.c
    pub fn NdrProxyForwardingFunction806(); // thunks.c
    pub fn NdrProxyForwardingFunction807(); // thunks.c
    pub fn NdrProxyForwardingFunction808(); // thunks.c
    pub fn NdrProxyForwardingFunction809(); // thunks.c
    pub fn NdrProxyForwardingFunction81(); // thunks.c
    pub fn NdrProxyForwardingFunction810(); // thunks.c
    pub fn NdrProxyForwardingFunction811(); // thunks.c
    pub fn NdrProxyForwardingFunction812(); // thunks.c
    pub fn NdrProxyForwardingFunction813(); // thunks.c
    pub fn NdrProxyForwardingFunction814(); // thunks.c
    pub fn NdrProxyForwardingFunction815(); // thunks.c
    pub fn NdrProxyForwardingFunction816(); // thunks.c
    pub fn NdrProxyForwardingFunction817(); // thunks.c
    pub fn NdrProxyForwardingFunction818(); // thunks.c
    pub fn NdrProxyForwardingFunction819(); // thunks.c
    pub fn NdrProxyForwardingFunction82(); // thunks.c
    pub fn NdrProxyForwardingFunction820(); // thunks.c
    pub fn NdrProxyForwardingFunction821(); // thunks.c
    pub fn NdrProxyForwardingFunction822(); // thunks.c
    pub fn NdrProxyForwardingFunction823(); // thunks.c
    pub fn NdrProxyForwardingFunction824(); // thunks.c
    pub fn NdrProxyForwardingFunction825(); // thunks.c
    pub fn NdrProxyForwardingFunction826(); // thunks.c
    pub fn NdrProxyForwardingFunction827(); // thunks.c
    pub fn NdrProxyForwardingFunction828(); // thunks.c
    pub fn NdrProxyForwardingFunction829(); // thunks.c
    pub fn NdrProxyForwardingFunction83(); // thunks.c
    pub fn NdrProxyForwardingFunction830(); // thunks.c
    pub fn NdrProxyForwardingFunction831(); // thunks.c
    pub fn NdrProxyForwardingFunction832(); // thunks.c
    pub fn NdrProxyForwardingFunction833(); // thunks.c
    pub fn NdrProxyForwardingFunction834(); // thunks.c
    pub fn NdrProxyForwardingFunction835(); // thunks.c
    pub fn NdrProxyForwardingFunction836(); // thunks.c
    pub fn NdrProxyForwardingFunction837(); // thunks.c
    pub fn NdrProxyForwardingFunction838(); // thunks.c
    pub fn NdrProxyForwardingFunction839(); // thunks.c
    pub fn NdrProxyForwardingFunction84(); // thunks.c
    pub fn NdrProxyForwardingFunction840(); // thunks.c
    pub fn NdrProxyForwardingFunction841(); // thunks.c
    pub fn NdrProxyForwardingFunction842(); // thunks.c
    pub fn NdrProxyForwardingFunction843(); // thunks.c
    pub fn NdrProxyForwardingFunction844(); // thunks.c
    pub fn NdrProxyForwardingFunction845(); // thunks.c
    pub fn NdrProxyForwardingFunction846(); // thunks.c
    pub fn NdrProxyForwardingFunction847(); // thunks.c
    pub fn NdrProxyForwardingFunction848(); // thunks.c
    pub fn NdrProxyForwardingFunction849(); // thunks.c
    pub fn NdrProxyForwardingFunction85(); // thunks.c
    pub fn NdrProxyForwardingFunction850(); // thunks.c
    pub fn NdrProxyForwardingFunction851(); // thunks.c
    pub fn NdrProxyForwardingFunction852(); // thunks.c
    pub fn NdrProxyForwardingFunction853(); // thunks.c
    pub fn NdrProxyForwardingFunction854(); // thunks.c
    pub fn NdrProxyForwardingFunction855(); // thunks.c
    pub fn NdrProxyForwardingFunction856(); // thunks.c
    pub fn NdrProxyForwardingFunction857(); // thunks.c
    pub fn NdrProxyForwardingFunction858(); // thunks.c
    pub fn NdrProxyForwardingFunction859(); // thunks.c
    pub fn NdrProxyForwardingFunction86(); // thunks.c
    pub fn NdrProxyForwardingFunction860(); // thunks.c
    pub fn NdrProxyForwardingFunction861(); // thunks.c
    pub fn NdrProxyForwardingFunction862(); // thunks.c
    pub fn NdrProxyForwardingFunction863(); // thunks.c
    pub fn NdrProxyForwardingFunction864(); // thunks.c
    pub fn NdrProxyForwardingFunction865(); // thunks.c
    pub fn NdrProxyForwardingFunction866(); // thunks.c
    pub fn NdrProxyForwardingFunction867(); // thunks.c
    pub fn NdrProxyForwardingFunction868(); // thunks.c
    pub fn NdrProxyForwardingFunction869(); // thunks.c
    pub fn NdrProxyForwardingFunction87(); // thunks.c
    pub fn NdrProxyForwardingFunction870(); // thunks.c
    pub fn NdrProxyForwardingFunction871(); // thunks.c
    pub fn NdrProxyForwardingFunction872(); // thunks.c
    pub fn NdrProxyForwardingFunction873(); // thunks.c
    pub fn NdrProxyForwardingFunction874(); // thunks.c
    pub fn NdrProxyForwardingFunction875(); // thunks.c
    pub fn NdrProxyForwardingFunction876(); // thunks.c
    pub fn NdrProxyForwardingFunction877(); // thunks.c
    pub fn NdrProxyForwardingFunction878(); // thunks.c
    pub fn NdrProxyForwardingFunction879(); // thunks.c
    pub fn NdrProxyForwardingFunction88(); // thunks.c
    pub fn NdrProxyForwardingFunction880(); // thunks.c
    pub fn NdrProxyForwardingFunction881(); // thunks.c
    pub fn NdrProxyForwardingFunction882(); // thunks.c
    pub fn NdrProxyForwardingFunction883(); // thunks.c
    pub fn NdrProxyForwardingFunction884(); // thunks.c
    pub fn NdrProxyForwardingFunction885(); // thunks.c
    pub fn NdrProxyForwardingFunction886(); // thunks.c
    pub fn NdrProxyForwardingFunction887(); // thunks.c
    pub fn NdrProxyForwardingFunction888(); // thunks.c
    pub fn NdrProxyForwardingFunction889(); // thunks.c
    pub fn NdrProxyForwardingFunction89(); // thunks.c
    pub fn NdrProxyForwardingFunction890(); // thunks.c
    pub fn NdrProxyForwardingFunction891(); // thunks.c
    pub fn NdrProxyForwardingFunction892(); // thunks.c
    pub fn NdrProxyForwardingFunction893(); // thunks.c
    pub fn NdrProxyForwardingFunction894(); // thunks.c
    pub fn NdrProxyForwardingFunction895(); // thunks.c
    pub fn NdrProxyForwardingFunction896(); // thunks.c
    pub fn NdrProxyForwardingFunction897(); // thunks.c
    pub fn NdrProxyForwardingFunction898(); // thunks.c
    pub fn NdrProxyForwardingFunction899(); // thunks.c
    pub fn NdrProxyForwardingFunction9(); // thunks.c
    pub fn NdrProxyForwardingFunction90(); // thunks.c
    pub fn NdrProxyForwardingFunction900(); // thunks.c
    pub fn NdrProxyForwardingFunction901(); // thunks.c
    pub fn NdrProxyForwardingFunction902(); // thunks.c
    pub fn NdrProxyForwardingFunction903(); // thunks.c
    pub fn NdrProxyForwardingFunction904(); // thunks.c
    pub fn NdrProxyForwardingFunction905(); // thunks.c
    pub fn NdrProxyForwardingFunction906(); // thunks.c
    pub fn NdrProxyForwardingFunction907(); // thunks.c
    pub fn NdrProxyForwardingFunction908(); // thunks.c
    pub fn NdrProxyForwardingFunction909(); // thunks.c
    pub fn NdrProxyForwardingFunction91(); // thunks.c
    pub fn NdrProxyForwardingFunction910(); // thunks.c
    pub fn NdrProxyForwardingFunction911(); // thunks.c
    pub fn NdrProxyForwardingFunction912(); // thunks.c
    pub fn NdrProxyForwardingFunction913(); // thunks.c
    pub fn NdrProxyForwardingFunction914(); // thunks.c
    pub fn NdrProxyForwardingFunction915(); // thunks.c
    pub fn NdrProxyForwardingFunction916(); // thunks.c
    pub fn NdrProxyForwardingFunction917(); // thunks.c
    pub fn NdrProxyForwardingFunction918(); // thunks.c
    pub fn NdrProxyForwardingFunction919(); // thunks.c
    pub fn NdrProxyForwardingFunction92(); // thunks.c
    pub fn NdrProxyForwardingFunction920(); // thunks.c
    pub fn NdrProxyForwardingFunction921(); // thunks.c
    pub fn NdrProxyForwardingFunction922(); // thunks.c
    pub fn NdrProxyForwardingFunction923(); // thunks.c
    pub fn NdrProxyForwardingFunction924(); // thunks.c
    pub fn NdrProxyForwardingFunction925(); // thunks.c
    pub fn NdrProxyForwardingFunction926(); // thunks.c
    pub fn NdrProxyForwardingFunction927(); // thunks.c
    pub fn NdrProxyForwardingFunction928(); // thunks.c
    pub fn NdrProxyForwardingFunction929(); // thunks.c
    pub fn NdrProxyForwardingFunction93(); // thunks.c
    pub fn NdrProxyForwardingFunction930(); // thunks.c
    pub fn NdrProxyForwardingFunction931(); // thunks.c
    pub fn NdrProxyForwardingFunction932(); // thunks.c
    pub fn NdrProxyForwardingFunction933(); // thunks.c
    pub fn NdrProxyForwardingFunction934(); // thunks.c
    pub fn NdrProxyForwardingFunction935(); // thunks.c
    pub fn NdrProxyForwardingFunction936(); // thunks.c
    pub fn NdrProxyForwardingFunction937(); // thunks.c
    pub fn NdrProxyForwardingFunction938(); // thunks.c
    pub fn NdrProxyForwardingFunction939(); // thunks.c
    pub fn NdrProxyForwardingFunction94(); // thunks.c
    pub fn NdrProxyForwardingFunction940(); // thunks.c
    pub fn NdrProxyForwardingFunction941(); // thunks.c
    pub fn NdrProxyForwardingFunction942(); // thunks.c
    pub fn NdrProxyForwardingFunction943(); // thunks.c
    pub fn NdrProxyForwardingFunction944(); // thunks.c
    pub fn NdrProxyForwardingFunction945(); // thunks.c
    pub fn NdrProxyForwardingFunction946(); // thunks.c
    pub fn NdrProxyForwardingFunction947(); // thunks.c
    pub fn NdrProxyForwardingFunction948(); // thunks.c
    pub fn NdrProxyForwardingFunction949(); // thunks.c
    pub fn NdrProxyForwardingFunction95(); // thunks.c
    pub fn NdrProxyForwardingFunction950(); // thunks.c
    pub fn NdrProxyForwardingFunction951(); // thunks.c
    pub fn NdrProxyForwardingFunction952(); // thunks.c
    pub fn NdrProxyForwardingFunction953(); // thunks.c
    pub fn NdrProxyForwardingFunction954(); // thunks.c
    pub fn NdrProxyForwardingFunction955(); // thunks.c
    pub fn NdrProxyForwardingFunction956(); // thunks.c
    pub fn NdrProxyForwardingFunction957(); // thunks.c
    pub fn NdrProxyForwardingFunction958(); // thunks.c
    pub fn NdrProxyForwardingFunction959(); // thunks.c
    pub fn NdrProxyForwardingFunction96(); // thunks.c
    pub fn NdrProxyForwardingFunction960(); // thunks.c
    pub fn NdrProxyForwardingFunction961(); // thunks.c
    pub fn NdrProxyForwardingFunction962(); // thunks.c
    pub fn NdrProxyForwardingFunction963(); // thunks.c
    pub fn NdrProxyForwardingFunction964(); // thunks.c
    pub fn NdrProxyForwardingFunction965(); // thunks.c
    pub fn NdrProxyForwardingFunction966(); // thunks.c
    pub fn NdrProxyForwardingFunction967(); // thunks.c
    pub fn NdrProxyForwardingFunction968(); // thunks.c
    pub fn NdrProxyForwardingFunction969(); // thunks.c
    pub fn NdrProxyForwardingFunction97(); // thunks.c
    pub fn NdrProxyForwardingFunction970(); // thunks.c
    pub fn NdrProxyForwardingFunction971(); // thunks.c
    pub fn NdrProxyForwardingFunction972(); // thunks.c
    pub fn NdrProxyForwardingFunction973(); // thunks.c
    pub fn NdrProxyForwardingFunction974(); // thunks.c
    pub fn NdrProxyForwardingFunction975(); // thunks.c
    pub fn NdrProxyForwardingFunction976(); // thunks.c
    pub fn NdrProxyForwardingFunction977(); // thunks.c
    pub fn NdrProxyForwardingFunction978(); // thunks.c
    pub fn NdrProxyForwardingFunction979(); // thunks.c
    pub fn NdrProxyForwardingFunction98(); // thunks.c
    pub fn NdrProxyForwardingFunction980(); // thunks.c
    pub fn NdrProxyForwardingFunction981(); // thunks.c
    pub fn NdrProxyForwardingFunction982(); // thunks.c
    pub fn NdrProxyForwardingFunction983(); // thunks.c
    pub fn NdrProxyForwardingFunction984(); // thunks.c
    pub fn NdrProxyForwardingFunction985(); // thunks.c
    pub fn NdrProxyForwardingFunction986(); // thunks.c
    pub fn NdrProxyForwardingFunction987(); // thunks.c
    pub fn NdrProxyForwardingFunction988(); // thunks.c
    pub fn NdrProxyForwardingFunction989(); // thunks.c
    pub fn NdrProxyForwardingFunction99(); // thunks.c
    pub fn NdrProxyForwardingFunction990(); // thunks.c
    pub fn NdrProxyForwardingFunction991(); // thunks.c
    pub fn NdrProxyForwardingFunction992(); // thunks.c
    pub fn NdrProxyForwardingFunction993(); // thunks.c
    pub fn NdrProxyForwardingFunction994(); // thunks.c
    pub fn NdrProxyForwardingFunction995(); // thunks.c
    pub fn NdrProxyForwardingFunction996(); // thunks.c
    pub fn NdrProxyForwardingFunction997(); // thunks.c
    pub fn NdrProxyForwardingFunction998(); // thunks.c
    pub fn NdrProxyForwardingFunction999(); // thunks.c
    pub fn ObjectStublessClient3(); // cproxy.c
    pub fn ObjectStublessClient4(); // cproxy.c
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // rpc_transport.c
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // rpc_transport.c
    pub fn ept_insert_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        h: handle_t,
        num_ents: unsigned32,
        entries: *mut ept_entry_t,
        replace: boolean32,
        status: *mut error_status_t,
    ) -> BOOL; // rpc_epmap.c
    pub fn ept_map_guarded(
        guard_filter: RPC_GUARD_FILTER,
        guard_code: *mut DWORD,
        h: handle_t,
        object: uuid_p_t,
        map_tower: twr_p_t,
        entry_handle: *mut ept_lookup_handle_t,
        max_towers: unsigned32,
        num_towers: *mut unsigned32,
        towers: *mut twr_p_t,
        status: *mut error_status_t,
    ) -> BOOL; // rpc_epmap.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // cproxy.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // rpcrt4_main.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // rpc_transport.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // rpc_assoc.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // rpc_message.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // cpsf.c
    pub fn strncmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // rpc_binding.c
    pub fn strncpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
        _Count: size_t,
    ) -> *mut ::core::ffi::c_char; // unix_func.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // rpc_transport.c
}
extern "system" {
    pub fn SystemFunction036(_: PVOID, _: ULONG) -> BOOLEAN; // rpcrt4_main.c
}
pub use crate::rpcrt4::rpc_transport::CancelIoEx_ as CancelIoEx; // dll/win32/rpcrt4/rpc_transport.c:71
pub use crate::types::GUID_NULL as IID_NULL; // sdk alias
pub use crate::prelude::SystemFunction036 as RtlGenRandom; // sdk alias
pub use crate::prelude::_snprintf as snprintf; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_ole: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6f\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_rpc: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x72\x70\x63\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_ole };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GetExceptionCode { () => { 0 }; } // gen:3a8587e5d833
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! NDRSContextValue { ($p0:expr $(,)?) => { core::ptr::addr_of_mut!((*$p0).userContext) }; } // gen:1aeed7b0d134
#[macro_export] macro_rules! SecIsValidHandle { ($p0:expr $(,)?) => { ((((((((*(($p0) as PSecHandle)).dwLower != (((((-(1 as c_int))) as INT_PTR)) as ULONG_PTR)) as c_int)) as isize) != 0) && ((((((*(($p0) as PSecHandle)).dwUpper != (((((-(1 as c_int))) as INT_PTR)) as ULONG_PTR)) as c_int)) as isize) != 0)) as c_int) }; } // gen:5412af251053
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
#[macro_export] macro_rules! va_arg { ($p0:expr, $p1:expr $(,)?) => { __builtin_va_arg((($p0) as _), (($p1) as _)) }; } // gen:f8865847fa95
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CO_E_OBJNOTCONNECTED: HRESULT = ((0x800401FDu32) as HRESULT); // gen:3232d73b9b5c
pub const EXCEPTION_ACCESS_VIOLATION: DWORD = ((0xC0000005u32) as DWORD); // gen:7d1283dfb26d
pub const E_HANDLE: HRESULT = ((0x80070006u32) as HRESULT); // gen:66b5f70fc222
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
#[inline] // gen:2227494e4076
pub unsafe fn IPSFactoryBuffer_AddRef(This: *mut IPSFactoryBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a63cf4c59ad
pub unsafe fn IPSFactoryBuffer_CreateProxy(This: *mut IPSFactoryBuffer, pUnkOuter: *mut IUnknown, riid: *const IID, ppProxy: *mut *mut IRpcProxyBuffer, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateProxy.unwrap_unchecked())(This, pUnkOuter, riid, ppProxy, ppv) } // widl C wrapper
#[inline] // gen:7d746ea11cc1
pub unsafe fn IPSFactoryBuffer_CreateStub(This: *mut IPSFactoryBuffer, riid: *const IID, pUnkServer: *mut IUnknown, ppStub: *mut *mut IRpcStubBuffer) -> HRESULT { ((*(*This).lpVtbl).CreateStub.unwrap_unchecked())(This, riid, pUnkServer, ppStub) } // widl C wrapper
#[inline] // gen:86086b25d41e
pub unsafe fn IPSFactoryBuffer_QueryInterface(This: *mut IPSFactoryBuffer, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8c1d5b4bdd5b
pub unsafe fn IPSFactoryBuffer_Release(This: *mut IPSFactoryBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c33ae7929543
pub unsafe fn IRpcChannelBuffer_AddRef(This: *mut IRpcChannelBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2d0b975c3f04
pub unsafe fn IRpcChannelBuffer_FreeBuffer(This: *mut IRpcChannelBuffer, pMessage: *mut RPCOLEMESSAGE) -> HRESULT { ((*(*This).lpVtbl).FreeBuffer.unwrap_unchecked())(This, pMessage) } // widl C wrapper
#[inline] // gen:c767f4798a63
pub unsafe fn IRpcChannelBuffer_GetBuffer(This: *mut IRpcChannelBuffer, pMessage: *mut RPCOLEMESSAGE, riid: *const IID) -> HRESULT { ((*(*This).lpVtbl).GetBuffer.unwrap_unchecked())(This, pMessage, riid) } // widl C wrapper
#[inline] // gen:cab1955f3c54
pub unsafe fn IRpcChannelBuffer_GetDestCtx(This: *mut IRpcChannelBuffer, pdwDestContext: *mut DWORD, ppvDestContext: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetDestCtx.unwrap_unchecked())(This, pdwDestContext, ppvDestContext) } // widl C wrapper
#[inline] // gen:fc77d2865851
pub unsafe fn IRpcChannelBuffer_Release(This: *mut IRpcChannelBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f00acb454b78
pub unsafe fn IRpcChannelBuffer_SendReceive(This: *mut IRpcChannelBuffer, pMessage: *mut RPCOLEMESSAGE, pStatus: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).SendReceive.unwrap_unchecked())(This, pMessage, pStatus) } // widl C wrapper
#[inline] // gen:7daa29ffe761
pub unsafe fn IRpcProxyBuffer_Connect(This: *mut IRpcProxyBuffer, pRpcChannelBuffer: *mut IRpcChannelBuffer) -> HRESULT { ((*(*This).lpVtbl).Connect.unwrap_unchecked())(This, pRpcChannelBuffer) } // widl C wrapper
#[inline] // gen:8ea85fe007b8
pub unsafe fn IRpcProxyBuffer_Disconnect(This: *mut IRpcProxyBuffer) { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:de85862574a2
pub unsafe fn IRpcProxyBuffer_Release(This: *mut IRpcProxyBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95494d18dc03
pub unsafe fn IRpcStubBuffer_AddRef(This: *mut IRpcStubBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fbf3109247dd
pub unsafe fn IRpcStubBuffer_Connect(This: *mut IRpcStubBuffer, pUnkServer: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).Connect.unwrap_unchecked())(This, pUnkServer) } // widl C wrapper
#[inline] // gen:466b9f3e1c07
pub unsafe fn IRpcStubBuffer_CountRefs(This: *mut IRpcStubBuffer) -> ULONG { ((*(*This).lpVtbl).CountRefs.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b82cd2c9807
pub unsafe fn IRpcStubBuffer_Disconnect(This: *mut IRpcStubBuffer) { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bfb2a22efae5
pub unsafe fn IRpcStubBuffer_Invoke(This: *mut IRpcStubBuffer, _prpcmsg: *mut RPCOLEMESSAGE, _pRpcChannelBuffer: *mut IRpcChannelBuffer) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, _prpcmsg, _pRpcChannelBuffer) } // widl C wrapper
#[inline] // gen:b6eb044b58cf
pub unsafe fn IRpcStubBuffer_Release(This: *mut IRpcStubBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4962025b1ceb
pub unsafe fn ITypeInfo_GetContainingTypeLib(This: *mut ITypeInfo, ppTLib: *mut *mut ITypeLib, pIndex: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetContainingTypeLib.unwrap_unchecked())(This, ppTLib, pIndex) } // widl C wrapper
#[inline] // gen:cc9f6088a104
pub unsafe fn ITypeInfo_GetFuncDesc(This: *mut ITypeInfo, index: UINT, ppFuncDesc: *mut *mut FUNCDESC) -> HRESULT { ((*(*This).lpVtbl).GetFuncDesc.unwrap_unchecked())(This, index, ppFuncDesc) } // widl C wrapper
#[inline] // gen:8d6ae19e2ebf
pub unsafe fn ITypeInfo_GetImplTypeFlags(This: *mut ITypeInfo, index: UINT, pImplTypeFlags: *mut INT) -> HRESULT { ((*(*This).lpVtbl).GetImplTypeFlags.unwrap_unchecked())(This, index, pImplTypeFlags) } // widl C wrapper
#[inline] // gen:82684c7111ef
pub unsafe fn ITypeInfo_GetRefTypeInfo(This: *mut ITypeInfo, hRefType: HREFTYPE, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetRefTypeInfo.unwrap_unchecked())(This, hRefType, ppTInfo) } // widl C wrapper
#[inline] // gen:269427c01e35
pub unsafe fn ITypeInfo_GetRefTypeOfImplType(This: *mut ITypeInfo, index: UINT, pRefType: *mut HREFTYPE) -> HRESULT { ((*(*This).lpVtbl).GetRefTypeOfImplType.unwrap_unchecked())(This, index, pRefType) } // widl C wrapper
#[inline] // gen:e590d0e2e432
pub unsafe fn ITypeInfo_GetTypeAttr(This: *mut ITypeInfo, ppTypeAttr: *mut *mut TYPEATTR) -> HRESULT { ((*(*This).lpVtbl).GetTypeAttr.unwrap_unchecked())(This, ppTypeAttr) } // widl C wrapper
#[inline] // gen:c9a20f409f3c
pub unsafe fn ITypeInfo_GetVarDesc(This: *mut ITypeInfo, index: UINT, ppVarDesc: *mut *mut VARDESC) -> HRESULT { ((*(*This).lpVtbl).GetVarDesc.unwrap_unchecked())(This, index, ppVarDesc) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b74bd070afb
pub unsafe fn ITypeInfo_ReleaseFuncDesc(This: *mut ITypeInfo, pFuncDesc: *mut FUNCDESC) { ((*(*This).lpVtbl).ReleaseFuncDesc.unwrap_unchecked())(This, pFuncDesc) } // widl C wrapper
#[inline] // gen:bd57d7e7a51b
pub unsafe fn ITypeInfo_ReleaseTypeAttr(This: *mut ITypeInfo, pTypeAttr: *mut TYPEATTR) { ((*(*This).lpVtbl).ReleaseTypeAttr.unwrap_unchecked())(This, pTypeAttr) } // widl C wrapper
#[inline] // gen:ee9116c290d5
pub unsafe fn ITypeInfo_ReleaseVarDesc(This: *mut ITypeInfo, pVarDesc: *mut VARDESC) { ((*(*This).lpVtbl).ReleaseVarDesc.unwrap_unchecked())(This, pVarDesc) } // widl C wrapper
#[inline] // gen:4388679dd29c
pub unsafe fn ITypeLib_GetLibAttr(This: *mut ITypeLib, ppTLibAttr: *mut *mut TLIBATTR) -> HRESULT { ((*(*This).lpVtbl).GetLibAttr.unwrap_unchecked())(This, ppTLibAttr) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fdd4a1e67dcb
pub unsafe fn ITypeLib_ReleaseTLibAttr(This: *mut ITypeLib, pTLibAttr: *mut TLIBATTR) { ((*(*This).lpVtbl).ReleaseTLibAttr.unwrap_unchecked())(This, pTLibAttr) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const NDR_LOCAL_DATA_REPRESENTATION: ULONG = ((0x0010) as ULONG); // gen:5331ed22b27e
pub const NMPWAIT_WAIT_FOREVER: DWORD = (((-(1 as c_int))) as DWORD); // gen:ca917b8bb578
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const RPC_E_DISCONNECTED: HRESULT = ((0x80010108u32) as HRESULT); // gen:4bd577761d02
pub const RPC_E_UNEXPECTED: HRESULT = ((0x8001FFFFu32) as HRESULT); // gen:4199242e4a22
pub const SEC_E_NO_IMPERSONATION: HRESULT = ((0x8009030Bu32) as HRESULT); // gen:8659f789a5fd
pub const SEC_E_OK: HRESULT = ((0) as HRESULT); // gen:5bf5445d7666
pub const SEC_E_UNSUPPORTED_FUNCTION: HRESULT = ((0x80090302u32) as HRESULT); // gen:676972fce3c7
pub const SEC_I_COMPLETE_AND_CONTINUE: HRESULT = ((0x00090314) as HRESULT); // gen:c9199417acc2
pub const SEC_I_COMPLETE_NEEDED: HRESULT = ((0x00090313) as HRESULT); // gen:fdb95acd9b6c
pub const SEC_I_CONTINUE_NEEDED: HRESULT = ((0x00090312) as HRESULT); // gen:68d65f745599
pub const STG_E_INVALIDFUNCTION: HRESULT = ((0x80030001u32) as HRESULT); // gen:208886da942c
pub const STG_E_MEDIUMFULL: HRESULT = ((0x80030070u32) as HRESULT); // gen:31f72f527c59
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const WAIT_FAILED: DWORD = ((0xFFFFFFFFu32) as DWORD); // gen:ea17c6def621
pub use crate::{GetExceptionCode, IsEqualIID, NDRSContextValue, SecIsValidHandle, max, min, va_arg};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/rpcrt4/ndr_stubless.c:277: #define ARG_FROM_OFFSET(args, offset) ((args) + (offset)) // gen:d5187ea032eb
#[allow(unused_macros)]
macro_rules! ARG_FROM_OFFSET {
    ($args:expr, $offset:expr $(,)?) => {
        (($args).cast::<u8>().add(($offset) as usize))
    };
}
#[allow(unused_imports)]
pub(crate) use ARG_FROM_OFFSET;
// dll/win32/rpcrt4/ndr_misc.h:37: header-inline `ComputeConformance` // gen:13bbe9721f59
#[allow(dead_code)]
#[inline]
pub unsafe fn ComputeConformance(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
    def: ULONG,
) -> PFORMAT_STRING {
    crate::rpcrt4::ndr_marshall::ComputeConformanceOrVariance(pStubMsg, pMemory, pFormat, def as ULONG_PTR, &mut (*pStubMsg).MaxCount)
}
// dll/win32/rpcrt4/ndr_misc.h:42: header-inline `ComputeVariance` // gen:9714e639d393
#[allow(dead_code)]
#[inline]
pub unsafe fn ComputeVariance(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
    def: ULONG,
) -> PFORMAT_STRING {
    let ret: PFORMAT_STRING;
    let mut ActualCount: ULONG_PTR = ((*pStubMsg).ActualCount) as ULONG_PTR;

    (*pStubMsg).Offset = 0;
    ret = crate::rpcrt4::ndr_marshall::ComputeConformanceOrVariance(pStubMsg, pMemory, pFormat, def as ULONG_PTR, &mut ActualCount);
    (*pStubMsg).ActualCount = ActualCount as ULONG;
    ret
}
// dll/win32/rpcrt4/rpc_message.c:559: #define GET_HTTP_PAYLOAD_FIELD_DATA(data) ((data) + sizeof(ULONG)) // gen:58b8652b1dcf
#[allow(unused_macros)]
macro_rules! GET_HTTP_PAYLOAD_FIELD_DATA {
    ($data:expr $(,)?) => {
        (($data).cast::<u8>().add(core::mem::size_of::<ULONG>()))
    };
}
#[allow(unused_imports)]
pub(crate) use GET_HTTP_PAYLOAD_FIELD_DATA;
// dll/win32/rpcrt4/ndr_marshall.c:129: #define NDR_POINTER_ID(pStubMsg) (NDR_POINTER_ID_BASE + ((pStubMsg)->UniquePtrCount++) * 4) // gen:922c02d356f4
#[allow(unused_macros)]
macro_rules! NDR_POINTER_ID {
    ($pStubMsg:expr $(,)?) => {{
        let old = (*$pStubMsg).UniquePtrCount;
        (*$pStubMsg).UniquePtrCount = old.wrapping_add(1);
        (NDR_POINTER_ID_BASE as u32).wrapping_add((old as u32).wrapping_mul(4))
    }};
}
#[allow(unused_imports)]
pub(crate) use NDR_POINTER_ID;
// dll/win32/rpcrt4/rpc_message.c:558: #define READ_HTTP_PAYLOAD_FIELD_TYPE(data) *(ULONG *)(data) // gen:e13fa1593f13
#[allow(unused_macros)]
macro_rules! READ_HTTP_PAYLOAD_FIELD_TYPE {
    ($data:expr $(,)?) => {
        (*(($data) as *mut ULONG))
    };
}
#[allow(unused_imports)]
pub(crate) use READ_HTTP_PAYLOAD_FIELD_TYPE;
// dll/win32/rpcrt4/ndr_typelib.c:49: #define ROUND_SIZE(size, alignment) (((size) + ((alignment) - 1)) & ~((alignment) - 1)) // gen:e126fb5fe886
#[allow(unused_macros)]
macro_rules! ROUND_SIZE {
    ($size:expr, $alignment:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_add(($size), (::win32macros_rust::c_arith::c_sub(($alignment), 1i32)))), ::win32macros_rust::c_arith::c_not((::win32macros_rust::c_arith::c_sub(($alignment), 1i32)))))
    };
}
#[allow(unused_imports)]
pub(crate) use ROUND_SIZE;
// dll/win32/rpcrt4/rpc_assoc.c:227: #define ROUND_UP(value, alignment) (((value) + ((alignment) - 1)) & ~((alignment)-1)) // gen:7649438e2f5b
#[allow(unused_macros)]
macro_rules! ROUND_UP {
    ($value:expr, $alignment:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_add(($value), (::win32macros_rust::c_arith::c_sub(($alignment), 1i32)))), ::win32macros_rust::c_arith::c_not((::win32macros_rust::c_arith::c_sub(($alignment), 1i32)))))
    };
}
#[allow(unused_imports)]
pub(crate) use ROUND_UP;
// dll/win32/rpcrt4/rpc_message.c:52: #define ROUND_UP_AMOUNT(value, alignment) (((alignment) - (((value) % (alignment)))) % (alignment)) // gen:8ead7b44e591
#[allow(unused_macros)]
macro_rules! ROUND_UP_AMOUNT {
    ($value:expr, $alignment:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_rem((::win32macros_rust::c_arith::c_sub(($alignment), (::win32macros_rust::c_arith::c_rem(($value), ($alignment))))), ($alignment)))
    };
}
#[allow(unused_imports)]
pub(crate) use ROUND_UP_AMOUNT;
// dll/win32/rpcrt4/rpc_defs.h:173: #define RPC_AUTH_VERIFIER_LEN(common_hdr) ((common_hdr)->auth_len ? (common_hdr)->auth_len + sizeof(RpcAuthVerifier) : 0) // gen:3c56d31cf5dc
#[allow(unused_macros)]
macro_rules! RPC_AUTH_VERIFIER_LEN {
    ($common_hdr:expr $(,)?) => {
        (if (*$common_hdr).auth_len != 0 {
            (*$common_hdr).auth_len as usize + core::mem::size_of::<RpcAuthVerifier>()
        } else {
            0
        })
    };
}
#[allow(unused_imports)]
pub(crate) use RPC_AUTH_VERIFIER_LEN;
// dll/win32/rpcrt4/ndr_marshall.c:122: #define STD_OVERFLOW_CHECK(_Msg) do { TRACE("buffer=%Id/%ld\n", _Msg->Buffer - (unsigned char *)_Msg->RpcMsg->Buffer, _Msg->BufferLength); if (_Msg->Buffer > (unsigned char *)_Msg->RpcMsg->Buffer + _Msg->BufferLength) ERR("buffer overflow %Id bytes\n", _Msg->Buffer - ((unsigned char *)_Msg->RpcMsg->Buffer + _Msg->BufferLength)); } while (0) // gen:d9d9f8a239f4
#[allow(unused_macros)]
macro_rules! STD_OVERFLOW_CHECK {
    ($msg:expr $(,)?) => {{
        TRACE!(
            "buffer=%Id/%ld\n",
            (*$msg).Buffer.offset_from((*(*$msg).RpcMsg).Buffer.cast::<u8>()),
            (*$msg).BufferLength
        );
        if (*$msg).Buffer > (*(*$msg).RpcMsg).Buffer.cast::<u8>().add(((*$msg).BufferLength) as usize) {
            ERR!(
                "buffer overflow %Id bytes\n",
                (*$msg).Buffer.offset_from(
                    (*(*$msg).RpcMsg).Buffer.cast::<u8>().add(((*$msg).BufferLength) as usize)
                )
            );
        }
    }};
}
#[allow(unused_imports)]
pub(crate) use STD_OVERFLOW_CHECK;
// dll/win32/rpcrt4/ndr_typelib.c:43: #define WRITE_CHAR(str, len, val) do { if ((str)) (str)[(len)] = (val); (len)++; } while (0) // gen:5035eadfa119
#[allow(unused_macros)]
macro_rules! WRITE_CHAR {
    ($str:expr, $len:expr, $val:expr $(,)?) => {{
        if !($str).is_null() {
            *($str).add(($len) as usize) = ($val);
        }
        $len += 1;
    }};
}
#[allow(unused_imports)]
pub(crate) use WRITE_CHAR;
// dll/win32/rpcrt4/ndr_typelib.c:47: #define WRITE_INT(str, len, val) do { if ((str)) *((int *)((str) + (len))) = (val); (len) += 4; } while (0) // gen:53a436a802e0
#[allow(unused_macros)]
macro_rules! WRITE_INT {
    ($str:expr, $len:expr, $val:expr $(,)?) => {{
        if !($str).is_null() {
            (($str).cast::<u8>().add(($len) as usize) as *mut i32).write_unaligned(($val) as i32);
        }
        $len += 4;
    }};
}
#[allow(unused_imports)]
pub(crate) use WRITE_INT;
// dll/win32/rpcrt4/ndr_typelib.c:45: #define WRITE_SHORT(str, len, val) do { if ((str)) *((short *)((str) + (len))) = (val); (len) += 2; } while (0) // gen:6b5c03acd782
#[allow(unused_macros)]
macro_rules! WRITE_SHORT {
    ($str:expr, $len:expr, $val:expr $(,)?) => {{
        if !($str).is_null() {
            (($str).cast::<u8>().add(($len) as usize) as *mut i16).write_unaligned(($val) as i16);
        }
        $len += 2;
    }};
}
#[allow(unused_imports)]
pub(crate) use WRITE_SHORT;
// dll/win32/rpcrt4/rpc_binding.h:221: header-inline `rpcrt4_conn_authorize` // gen:346b58dd42f2
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_authorize(
    conn: *mut RpcConnection,
    first_time: BOOL,
    in_buffer: *mut u8,
    in_len: core::ffi::c_uint,
    out_buffer: *mut u8,
    out_len: *mut core::ffi::c_uint,
) -> RPC_STATUS {
    ((*(*conn).ops).authorize.unwrap_unchecked())(conn, first_time, in_buffer, in_len, out_buffer, out_len)
}
// dll/win32/rpcrt4/rpc_binding.h:206: header-inline `rpcrt4_conn_cancel_call` // gen:18d83968331b
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_cancel_call(Connection: *mut RpcConnection) {
    ((*(*Connection).ops).cancel_call.unwrap_unchecked())(Connection)
}
// dll/win32/rpcrt4/rpc_binding.h:196: header-inline `rpcrt4_conn_close` // gen:2c5633e13732
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_close(Connection: *mut RpcConnection) -> core::ffi::c_int {
    ((*(*Connection).ops).close.unwrap_unchecked())(Connection)
}
// dll/win32/rpcrt4/rpc_binding.h:201: header-inline `rpcrt4_conn_close_read` // gen:9eb3cacbdc95
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_close_read(connection: *mut RpcConnection) {
    ((*(*connection).ops).close_read.unwrap_unchecked())(connection)
}
// dll/win32/rpcrt4/rpc_binding.h:179: header-inline `rpcrt4_conn_get_name` // gen:c308a3dc1044
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_get_name(Connection: *const RpcConnection) -> *const core::ffi::c_char {
    (*(*Connection).ops).name
}
// dll/win32/rpcrt4/rpc_binding.h:211: header-inline `rpcrt4_conn_handoff` // gen:4348816489f4
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_handoff(
    old_conn: *mut RpcConnection,
    new_conn: *mut RpcConnection,
) -> RPC_STATUS {
    ((*(*old_conn).ops).handoff.unwrap_unchecked())(old_conn, new_conn)
}
// dll/win32/rpcrt4/rpc_binding.h:237: header-inline `rpcrt4_conn_impersonate_client` // gen:203c1385c2da
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_impersonate_client(conn: *mut RpcConnection) -> RPC_STATUS {
    ((*(*conn).ops).impersonate_client.unwrap_unchecked())(conn)
}
// dll/win32/rpcrt4/rpc_binding.h:249: header-inline `rpcrt4_conn_inquire_auth_client` // gen:fbb42814bdc5
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_inquire_auth_client(
    conn: *mut RpcConnection,
    privs: *mut RPC_AUTHZ_HANDLE,
    server_princ_name: *mut RPC_WSTR,
    authn_level: *mut ULONG,
    authn_svc: *mut ULONG,
    authz_svc: *mut ULONG,
    flags: ULONG,
) -> RPC_STATUS {
    ((*(*conn).ops).inquire_auth_client.unwrap_unchecked())(
        conn,
        privs,
        server_princ_name,
        authn_level,
        authn_svc,
        authz_svc,
        flags,
    )
}
// dll/win32/rpcrt4/rpc_binding.h:216: header-inline `rpcrt4_conn_is_authorized` // gen:214cc8d66bbc
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_is_authorized(Connection: *mut RpcConnection) -> BOOL {
    ((*(*Connection).ops).is_authorized.unwrap_unchecked())(Connection)
}
// dll/win32/rpcrt4/rpc_binding.h:184: header-inline `rpcrt4_conn_read` // gen:f0c7eae7ed96
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_read(
    Connection: *mut RpcConnection,
    buffer: *mut core::ffi::c_void,
    len: core::ffi::c_uint,
) -> core::ffi::c_int {
    ((*(*Connection).ops).read.unwrap_unchecked())(Connection, buffer, len)
}
// dll/win32/rpcrt4/rpc_binding.h:243: header-inline `rpcrt4_conn_revert_to_self` // gen:98a3c4fb83d2
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_revert_to_self(conn: *mut RpcConnection) -> RPC_STATUS {
    ((*(*conn).ops).revert_to_self.unwrap_unchecked())(conn)
}
// dll/win32/rpcrt4/rpc_binding.h:228: header-inline `rpcrt4_conn_secure_packet` // gen:578584e384fb
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_secure_packet(
    conn: *mut RpcConnection,
    dir: secure_packet_direction,
    hdr: *mut RpcPktHdr,
    hdr_size: core::ffi::c_uint,
    stub_data: *mut u8,
    stub_data_size: core::ffi::c_uint,
    auth_hdr: *mut RpcAuthVerifier,
    auth_value: *mut u8,
    auth_value_size: core::ffi::c_uint,
) -> RPC_STATUS {
    ((*(*conn).ops).secure_packet.unwrap_unchecked())(
        conn,
        dir,
        hdr,
        hdr_size,
        stub_data,
        stub_data_size,
        auth_hdr,
        auth_value,
        auth_value_size,
    )
}
// dll/win32/rpcrt4/rpc_binding.h:190: header-inline `rpcrt4_conn_write` // gen:f4baa035528f
#[allow(dead_code)]
#[inline]
pub unsafe fn rpcrt4_conn_write(
    Connection: *mut RpcConnection,
    buffer: *const core::ffi::c_void,
    len: core::ffi::c_uint,
) -> core::ffi::c_int {
    ((*(*Connection).ops).write.unwrap_unchecked())(Connection, buffer, len)
}
// ==== end port macros ====


// ---- hand-added header residue (rpcrt4) ----

/// rpcdce.h `#define RPC_MGR_EPV void`.
pub type RPC_MGR_EPV = ::core::ffi::c_void;

/// winioctl.h `CTL_CODE(FILE_DEVICE_NAMED_PIPE, 2, METHOD_BUFFERED, FILE_ANY_ACCESS)`.
pub const FSCTL_PIPE_LISTEN: ULONG = (0x11 << 16) | (2 << 2);

/// ndr_contexthandle.c's private `ndr_context_handle { ULONG attributes; GUID uuid; }`. rpcndr.h
/// declares a struct with the same tag and DIFFERENT field names (context_handle_attributes /
/// context_handle_uuid); the island's copy came in through `types::*`, and this local one wins.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ndr_context_handle {
    pub attributes: ULONG,
    pub uuid: GUID,
}

/// sspi.h `SecInvalidateHandle(x)`: both halves of the handle to (ULONG_PTR)-1.
#[inline(always)]
pub unsafe fn SecInvalidateHandle(x: *mut SecHandle) {
    (*x).dwLower = usize::MAX as ULONG_PTR;
    (*x).dwUpper = usize::MAX as ULONG_PTR;
}

/// rpcdce.h `RPC_IF_CALLBACK_FN`; i386's island inlines it into the struct field only.
#[cfg(target_arch = "x86")]
pub type RPC_IF_CALLBACK_FN = ::core::option::Option<
    unsafe extern "system" fn(InterfaceUuid: RPC_IF_HANDLE, Context: *mut ::core::ffi::c_void) -> RPC_STATUS,
>;

/// winbase.h `InterlockedExchangeAdd`: atomic add, returns the old value (LONG is 32-bit on every target).
#[inline(always)]
pub unsafe fn InterlockedExchangeAdd(addend: *mut ::core::ffi::c_long, value: ::core::ffi::c_long) -> ::core::ffi::c_long {
    (*(addend as *const core::sync::atomic::AtomicI32)).fetch_add(value as i32, core::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_long
}

// rpc_defs.h / ndr_stubless.h declare these under pshpack1.h; bindgen emits them as plain
// #[repr(C)] because packing changes nothing: two bytes, and an explicit 3-byte pad before a
// 4-aligned array. The sizes prove it (scan_pack_drift baselines them on this evidence).
const _: () = assert!(core::mem::size_of::<NDR_PARAM_OI_BASETYPE>() == 2);
const _: () = assert!(core::mem::offset_of!(RpcResultList, results) == 4);
const _: () = assert!(core::mem::size_of::<RpcResult>() == 24);
