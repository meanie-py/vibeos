//! combase-rust prelude — the single import surface the translated modules use.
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

// ================= hand =======================================================================
// rpc.c's RPC client stubs. widl generates them (irot_c.c / irpcss_c.c, which ole32 links as
// C in ole32_shims); the island blocklists prototypes, so they are declared here, `__cdecl`
// as the generated headers say. IROT types come from rpc.c's own island (`types_1`, lib.rs
// says why there are two); MInterfacePointer is the dcom.h twin of irpcss.h's, same layout.
extern "C" {
    pub fn IrotRegister(
        h: crate::types_1::IrotHandle,
        moniker_data: *const crate::types_1::MonikerComparisonData,
        object: *const crate::types_1::InterfaceData,
        moniker: *const crate::types_1::InterfaceData,
        time: *const FILETIME,
        grfFlags: DWORD,
        cookie: *mut crate::types_1::IrotCookie,
        ctxt_handle: *mut crate::types_1::IrotContextHandle,
    ) -> HRESULT;
    pub fn IrotRevoke(
        h: crate::types_1::IrotHandle,
        cookie: crate::types_1::IrotCookie,
        ctxt_handle: *mut crate::types_1::IrotContextHandle,
        object: *mut crate::types_1::PInterfaceData,
        moniker: *mut crate::types_1::PInterfaceData,
    ) -> HRESULT;
    pub fn IrotIsRunning(
        h: crate::types_1::IrotHandle,
        moniker_data: *const crate::types_1::MonikerComparisonData,
    ) -> HRESULT;
    pub fn IrotGetObject(
        h: crate::types_1::IrotHandle,
        moniker_data: *const crate::types_1::MonikerComparisonData,
        obj: *mut crate::types_1::PInterfaceData,
        cookie: *mut crate::types_1::IrotCookie,
    ) -> HRESULT;
    pub fn IrotNoteChangeTime(
        h: crate::types_1::IrotHandle,
        cookie: crate::types_1::IrotCookie,
        time: *const FILETIME,
    ) -> HRESULT;
    pub fn IrotGetTimeOfLastChange(
        h: crate::types_1::IrotHandle,
        moniker_data: *const crate::types_1::MonikerComparisonData,
        time: *mut FILETIME,
    ) -> HRESULT;
    pub fn IrotEnumRunning(
        h: crate::types_1::IrotHandle,
        list: *mut crate::types_1::PInterfaceList,
    ) -> HRESULT;
    pub fn irpcss_server_register(
        handle: handle_t,
        clsid: *const GUID,
        flags: ::core::ffi::c_uint,
        object: PMInterfacePointer,
        cookie: *mut ::core::ffi::c_uint,
    ) -> HRESULT;
    pub fn irpcss_server_revoke(handle: handle_t, cookie: ::core::ffi::c_uint) -> HRESULT;
    pub fn irpcss_get_class_object(
        handle: handle_t,
        clsid: *const GUID,
        object: *mut PMInterfacePointer,
    ) -> HRESULT;
    pub fn irpcss_get_thread_seq_id(handle: handle_t, sequence_id: *mut DWORD) -> HRESULT;
}
// winbase.h `INIT_ONCE_STATIC_INIT` = RTL_RUN_ONCE_INIT `{0}`: all zeroes (as dpnet/mfplat).
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() };
// winnt.h `InterlockedExchangeAdd`: returns the OLD value; an intrinsic (no export to import).
#[inline(always)]
pub unsafe fn InterlockedExchangeAdd(target: *mut LONG, value: LONG) -> LONG {
    (*(target as *const core::sync::atomic::AtomicI32)).fetch_add(value, core::sync::atomic::Ordering::SeqCst)
}
// xdk/memaccess.h `ReadNoFence`: a plain volatile 32-bit load.
#[inline(always)]
pub unsafe fn ReadNoFence(source: *const LONG) -> LONG {
    core::ptr::read_volatile(source)
}
// winerror.h `static __inline long __ros_HRESULT_FROM_WIN32(unsigned long x)`.
#[inline(always)]
pub fn __ros_HRESULT_FROM_WIN32(x: ::core::ffi::c_ulong) -> HRESULT {
    HRESULT_FROM_WIN32!(x)
}
// wine/debug.h `debugstr_hstring` -> `wine_dbgstr_hstring`: the raw buffer and its length.
pub unsafe fn debugstr_hstring(s: HSTRING) -> *const ::core::ffi::c_char {
    let mut len: UINT32 = 0;
    let str = crate::combase::string::WindowsGetStringRawBuffer(s, &mut len);
    debugstr_wn(str, len as i32)
}
// rpcdce.h `typedef RPC_STATUS RPC_ENTRY RPC_IF_CALLBACK_FN(RPC_IF_HANDLE, void *)`: a function
// (not pointer) typedef, which bindgen drops; C uses `RPC_IF_CALLBACK_FN *`, i.e. Option<this>.
pub type RPC_IF_CALLBACK_FN = unsafe extern "system" fn(InterfaceUuid: RPC_IF_HANDLE, Context: *mut ::core::ffi::c_void) -> RPC_STATUS;
// `#define IID_NULL GUID_NULL` (cguid.h): the all-zero GUID as a value.
pub static IID_NULL: IID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
// irpcss.h / irot.h `#define IRPCSS_PROTSEQ {'n','c','a','l','r','p','c',0}` and friends:
// brace initializers, so no constant evaluator sees them.
pub const IRPCSS_PROTSEQ: [u16; 8] = [b'n' as u16, b'c' as u16, b'a' as u16, b'l' as u16, b'r' as u16, b'p' as u16, b'c' as u16, 0];
pub const IRPCSS_ENDPOINT: [u16; 7] = [b'i' as u16, b'r' as u16, b'p' as u16, b'c' as u16, b's' as u16, b's' as u16, 0];
pub const IROT_PROTSEQ: [u16; 8] = IRPCSS_PROTSEQ;
pub const IROT_ENDPOINT: [u16; 5] = [b'i' as u16, b'r' as u16, b'o' as u16, b't' as u16, 0];

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const AGILEREFERENCE_DEFAULT: i32 = 0; // clang, roapi.c
pub const AGILEREFERENCE_DELAYEDMARSHAL: i32 = 1; // clang, roapi.c
pub const APTTYPE_CURRENT: i32 = 0xFFFFFFFF_u32 as i32; // clang, combase.c
pub const CLASS_REG_ACTCTX: i32 = 0; // clang, combase.c
pub const CLASS_REG_REGISTRY: i32 = 1; // clang, apartment.c
pub const CLSCTX_PS_DLL: u32 = 0x80000000; // clang, apartment.c
pub const COMGLB_EXCEPTION_HANDLING: i32 = 1; // clang, combase.c
pub const COMGLB_PROPERTIES_RESERVED3: i32 = 8; // clang, combase.c
pub const MSHCTX_CROSSCTX: i32 = 4; // clang, marshal.c
pub const MSHCTX_DIFFERENTMACHINE: i32 = 2; // clang, marshal.c
pub const MSHCTX_INPROC: i32 = 3; // clang, apartment.c
pub const MSHCTX_LOCAL: i32 = 0; // clang, apartment.c
pub const MSHCTX_NOSHAREDMEM: i32 = 1; // clang, marshal.c
pub const PENDINGMSG_CANCELCALL: i32 = 0; // clang, combase.c
pub const RO_INIT_MULTITHREADED: i32 = 1; // clang, roapi.c
pub const RO_INIT_SINGLETHREADED: i32 = 0; // clang, roapi.c
pub const SERVERCALL_REJECTED: i32 = 1; // clang, rpc.c
pub const SERVERCALL_RETRYLATER: i32 = 2; // clang, rpc.c
pub const STREAM_SEEK_CUR: i32 = 1; // clang, hglobalstream.c
pub const STREAM_SEEK_END: i32 = 2; // clang, hglobalstream.c
pub const VT_ARRAY: i32 = 0x2000; // clang, combase.c
pub const VT_BLOB: i32 = 0x41; // clang, combase.c
pub const VT_BLOB_OBJECT: i32 = 0x46; // clang, combase.c
pub const VT_BOOL: i32 = 0xB; // clang, combase.c
pub const VT_BSTR: i32 = 8; // clang, combase.c
pub const VT_CF: i32 = 0x47; // clang, combase.c
pub const VT_CLSID: i32 = 0x48; // clang, combase.c
pub const VT_CY: i32 = 6; // clang, combase.c
pub const VT_DATE: i32 = 7; // clang, combase.c
pub const VT_DECIMAL: i32 = 0xE; // clang, combase.c
pub const VT_DISPATCH: i32 = 9; // clang, combase.c
pub const VT_EMPTY: i32 = 0; // clang, combase.c
pub const VT_ERROR: i32 = 0xA; // clang, combase.c
pub const VT_FILETIME: i32 = 0x40; // clang, combase.c
pub const VT_I1: i32 = 0x10; // clang, combase.c
pub const VT_I2: i32 = 2; // clang, combase.c
pub const VT_I4: i32 = 3; // clang, combase.c
pub const VT_I8: i32 = 0x14; // clang, combase.c
pub const VT_INT: i32 = 0x16; // clang, combase.c
pub const VT_LPSTR: i32 = 0x1E; // clang, combase.c
pub const VT_LPWSTR: i32 = 0x1F; // clang, combase.c
pub const VT_NULL: i32 = 1; // clang, combase.c
pub const VT_R4: i32 = 4; // clang, combase.c
pub const VT_R8: i32 = 5; // clang, combase.c
pub const VT_STORAGE: i32 = 0x43; // clang, combase.c
pub const VT_STORED_OBJECT: i32 = 0x45; // clang, combase.c
pub const VT_STREAM: i32 = 0x42; // clang, combase.c
pub const VT_STREAMED_OBJECT: i32 = 0x44; // clang, combase.c
pub const VT_UI1: i32 = 0x11; // clang, combase.c
pub const VT_UI2: i32 = 0x12; // clang, combase.c
pub const VT_UI4: i32 = 0x13; // clang, combase.c
pub const VT_UI8: i32 = 0x15; // clang, combase.c
pub const VT_UINT: i32 = 0x17; // clang, combase.c
pub const VT_UNKNOWN: i32 = 0xD; // clang, combase.c
pub const VT_VARIANT: i32 = 0xC; // clang, combase.c
pub const VT_VECTOR: i32 = 0x1000; // clang, combase.c
pub const WAIT_FAILED: DWORD = 0xFFFFFFFF; // clang, combase.c
// ==== end port facts ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CreateWindowW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExW(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b7f7e1f8fe7d
#[macro_export] macro_rules! HandleToULong { ($p0:expr $(,)?) => { win32macros_rust::HandleToUlong!($p0) }; } // gen:2ed06a915110
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CO_E_CANCEL_DISABLED: HRESULT = ((0x80010140u32) as HRESULT); // gen:ca6bc56dee8c
pub const CO_E_CLASSSTRING: HRESULT = ((0x800401F3u32) as HRESULT); // gen:6540f65d9a83
pub const CO_E_DLLNOTFOUND: HRESULT = ((0x800401F8u32) as HRESULT); // gen:e1dde8389940
pub const CO_E_IIDSTRING: HRESULT = ((0x800401F4u32) as HRESULT); // gen:4ce022af4835
pub const CO_E_NOTINITIALIZED: HRESULT = ((0x800401F0u32) as HRESULT); // gen:f1208a85983a
pub const CO_E_NOT_SUPPORTED: HRESULT = ((0x80004021u32) as HRESULT); // gen:e623b2ee10e3
pub const CO_E_OBJISREG: HRESULT = ((0x800401FCu32) as HRESULT); // gen:baa556feb37d
pub const CO_E_OBJNOTCONNECTED: HRESULT = ((0x800401FDu32) as HRESULT); // gen:3232d73b9b5c
pub const CO_E_OBJNOTREG: HRESULT = ((0x800401FBu32) as HRESULT); // gen:e331f8bed434
pub const CO_S_NOTALLINTERFACES: HRESULT = ((0x00080012) as HRESULT); // gen:be25e4b1c014
pub const DISP_E_BADVARTYPE: HRESULT = ((0x80020008u32) as HRESULT); // gen:fe6e0ba7c0f1
pub const DV_E_CLIPFORMAT: HRESULT = ((0x8004006Au32) as HRESULT); // gen:3181f01ca2c5
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_BOUNDS: HRESULT = ((0x8000000Bu32) as HRESULT); // gen:838548d333e1
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const HWND_MESSAGE: HWND = (((-(3 as c_int))) as HWND); // gen:c12d02e5242d
#[inline] // gen:4d3b17c6fb37
pub unsafe fn IActivationFactory_ActivateInstance(This: *mut IActivationFactory, instance: *mut *mut IInspectable) -> HRESULT { ((*(*This).lpVtbl).ActivateInstance.unwrap_unchecked())(This, instance) } // widl C wrapper
#[inline] // gen:23f1cc720e05
pub unsafe fn IActivationFactory_QueryInterface(This: *mut IActivationFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a9fa97c781bb
pub unsafe fn IActivationFactory_Release(This: *mut IActivationFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3002ea1aff8c
pub unsafe fn IChannelHook_AddRef(This: *mut IChannelHook) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:128dbb590965
pub unsafe fn IChannelHook_ClientFillBuffer(This: *mut IChannelHook, uExtent: *const GUID, riid: *const IID, pDataSize: *mut ULONG, pDataBuffer: *mut ::core::ffi::c_void) { ((*(*This).lpVtbl).ClientFillBuffer.unwrap_unchecked())(This, uExtent, riid, pDataSize, pDataBuffer) } // widl C wrapper
#[inline] // gen:e7144d022d91
pub unsafe fn IChannelHook_ClientGetSize(This: *mut IChannelHook, uExtent: *const GUID, riid: *const IID, pDataSize: *mut ULONG) { ((*(*This).lpVtbl).ClientGetSize.unwrap_unchecked())(This, uExtent, riid, pDataSize) } // widl C wrapper
#[inline] // gen:87e7c2cdafe0
pub unsafe fn IChannelHook_ClientNotify(This: *mut IChannelHook, uExtent: *const GUID, riid: *const IID, cbDataSize: ULONG, pDataBuffer: *mut ::core::ffi::c_void, lDataRep: DWORD, hrFault: HRESULT) { ((*(*This).lpVtbl).ClientNotify.unwrap_unchecked())(This, uExtent, riid, cbDataSize, pDataBuffer, lDataRep, hrFault) } // widl C wrapper
#[inline] // gen:4758ed98a523
pub unsafe fn IChannelHook_ServerFillBuffer(This: *mut IChannelHook, uExtent: *const GUID, riid: *const IID, pDataSize: *mut ULONG, pDataBuffer: *mut ::core::ffi::c_void, hrFault: HRESULT) { ((*(*This).lpVtbl).ServerFillBuffer.unwrap_unchecked())(This, uExtent, riid, pDataSize, pDataBuffer, hrFault) } // widl C wrapper
#[inline] // gen:5abcfef7e813
pub unsafe fn IChannelHook_ServerGetSize(This: *mut IChannelHook, uExtent: *const GUID, riid: *const IID, hrFault: HRESULT, pDataSize: *mut ULONG) { ((*(*This).lpVtbl).ServerGetSize.unwrap_unchecked())(This, uExtent, riid, hrFault, pDataSize) } // widl C wrapper
#[inline] // gen:11614046f804
pub unsafe fn IChannelHook_ServerNotify(This: *mut IChannelHook, uExtent: *const GUID, riid: *const IID, cbDataSize: ULONG, pDataBuffer: *mut ::core::ffi::c_void, lDataRep: DWORD) { ((*(*This).lpVtbl).ServerNotify.unwrap_unchecked())(This, uExtent, riid, cbDataSize, pDataBuffer, lDataRep) } // widl C wrapper
#[inline] // gen:753028696ce2
pub unsafe fn IClassFactory_CreateInstance(This: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, pUnkOuter, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:766761f8085d
pub unsafe fn IClassFactory_Release(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:850fb098816d
pub unsafe fn IClientSecurity_AddRef(This: *mut IClientSecurity) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6813db9da5f0
pub unsafe fn IClientSecurity_CopyProxy(This: *mut IClientSecurity, pProxy: *mut IUnknown, ppCopy: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CopyProxy.unwrap_unchecked())(This, pProxy, ppCopy) } // widl C wrapper
#[inline] // gen:a6d1090f2009
pub unsafe fn IClientSecurity_QueryBlanket(This: *mut IClientSecurity, pProxy: *mut IUnknown, pAuthnSvc: *mut DWORD, pAuthzSvc: *mut DWORD, pServerPrincName: *mut *mut OLECHAR, pAuthnLevel: *mut DWORD, pImpLevel: *mut DWORD, pAuthInfo: *mut *mut ::core::ffi::c_void, pCapabilities: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryBlanket.unwrap_unchecked())(This, pProxy, pAuthnSvc, pAuthzSvc, pServerPrincName, pAuthnLevel, pImpLevel, pAuthInfo, pCapabilities) } // widl C wrapper
#[inline] // gen:a0bbc95379d2
pub unsafe fn IClientSecurity_Release(This: *mut IClientSecurity) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8e3a96211a7c
pub unsafe fn IClientSecurity_SetBlanket(This: *mut IClientSecurity, pProxy: *mut IUnknown, AuthnSvc: DWORD, AuthzSvc: DWORD, pServerPrincName: *mut OLECHAR, AuthnLevel: DWORD, ImpLevel: DWORD, pAuthInfo: *mut ::core::ffi::c_void, Capabilities: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetBlanket.unwrap_unchecked())(This, pProxy, AuthnSvc, AuthzSvc, pServerPrincName, AuthnLevel, ImpLevel, pAuthInfo, Capabilities) } // widl C wrapper
#[inline] // gen:5b29c5763faa
pub unsafe fn IComThreadingInfo_AddRef(This: *mut IComThreadingInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d974b19e449
pub unsafe fn IComThreadingInfo_QueryInterface(This: *mut IComThreadingInfo, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c10bf9812fc5
pub unsafe fn IComThreadingInfo_Release(This: *mut IComThreadingInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:591fe7dac2ef
pub unsafe fn IErrorInfo_AddRef(This: *mut IErrorInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b84e79b69c37
pub unsafe fn IErrorInfo_QueryInterface(This: *mut IErrorInfo, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:db6bb13970ff
pub unsafe fn IErrorInfo_Release(This: *mut IErrorInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7481c514fe76
pub unsafe fn IExternalConnection_AddConnection(This: *mut IExternalConnection, extconn: DWORD, reserved: DWORD) -> DWORD { ((*(*This).lpVtbl).AddConnection.unwrap_unchecked())(This, extconn, reserved) } // widl C wrapper
#[inline] // gen:f7b44e3aa443
pub unsafe fn IExternalConnection_Release(This: *mut IExternalConnection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ebfb2f65bb5a
pub unsafe fn IExternalConnection_ReleaseConnection(This: *mut IExternalConnection, extconn: DWORD, reserved: DWORD, fLastReleaseCloses: BOOL) -> DWORD { ((*(*This).lpVtbl).ReleaseConnection.unwrap_unchecked())(This, extconn, reserved, fLastReleaseCloses) } // widl C wrapper
#[inline] // gen:f2a222d4356e
pub unsafe fn IGlobalOptions_QueryInterface(This: *mut IGlobalOptions, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9dffa8b5c114
pub unsafe fn IGlobalOptions_Release(This: *mut IGlobalOptions) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:21ee2632598a
pub unsafe fn IInitializeSpy_PostInitialize(This: *mut IInitializeSpy, hrCoInit: HRESULT, dwCoInit: DWORD, dwNewThreadAptRefs: DWORD) -> HRESULT { ((*(*This).lpVtbl).PostInitialize.unwrap_unchecked())(This, hrCoInit, dwCoInit, dwNewThreadAptRefs) } // widl C wrapper
#[inline] // gen:16753d4ef112
pub unsafe fn IInitializeSpy_PostUninitialize(This: *mut IInitializeSpy, dwNewThreadAptRefs: DWORD) -> HRESULT { ((*(*This).lpVtbl).PostUninitialize.unwrap_unchecked())(This, dwNewThreadAptRefs) } // widl C wrapper
#[inline] // gen:b868a5084af4
pub unsafe fn IInitializeSpy_PreInitialize(This: *mut IInitializeSpy, dwCoInit: DWORD, dwCurThreadAptRefs: DWORD) -> HRESULT { ((*(*This).lpVtbl).PreInitialize.unwrap_unchecked())(This, dwCoInit, dwCurThreadAptRefs) } // widl C wrapper
#[inline] // gen:8728bfe89ce9
pub unsafe fn IInitializeSpy_PreUninitialize(This: *mut IInitializeSpy, dwCurThreadAptRefs: DWORD) -> HRESULT { ((*(*This).lpVtbl).PreUninitialize.unwrap_unchecked())(This, dwCurThreadAptRefs) } // widl C wrapper
#[inline] // gen:3c96f9955769
pub unsafe fn IInitializeSpy_QueryInterface(This: *mut IInitializeSpy, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:380daf3251bd
pub unsafe fn IInitializeSpy_Release(This: *mut IInitializeSpy) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:035e48c922f8
pub unsafe fn IMallocSpy_PostAlloc(This: *mut IMallocSpy, pActual: LPVOID) -> LPVOID { ((*(*This).lpVtbl).PostAlloc.unwrap_unchecked())(This, pActual) } // widl C wrapper
#[inline] // gen:e1fcddb80b2a
pub unsafe fn IMallocSpy_PostDidAlloc(This: *mut IMallocSpy, pRequest: LPVOID, fSpyed: BOOL, fActual: ::core::ffi::c_int) -> ::core::ffi::c_int { ((*(*This).lpVtbl).PostDidAlloc.unwrap_unchecked())(This, pRequest, fSpyed, fActual) } // widl C wrapper
#[inline] // gen:9500af74af36
pub unsafe fn IMallocSpy_PostFree(This: *mut IMallocSpy, fSpyed: BOOL) { ((*(*This).lpVtbl).PostFree.unwrap_unchecked())(This, fSpyed) } // widl C wrapper
#[inline] // gen:c423feedaa28
pub unsafe fn IMallocSpy_PostGetSize(This: *mut IMallocSpy, cbActual: SIZE_T, fSpyed: BOOL) -> SIZE_T { ((*(*This).lpVtbl).PostGetSize.unwrap_unchecked())(This, cbActual, fSpyed) } // widl C wrapper
#[inline] // gen:af29e962e306
pub unsafe fn IMallocSpy_PostHeapMinimize(This: *mut IMallocSpy) { ((*(*This).lpVtbl).PostHeapMinimize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:66a296247d41
pub unsafe fn IMallocSpy_PostRealloc(This: *mut IMallocSpy, pActual: LPVOID, fSpyed: BOOL) -> LPVOID { ((*(*This).lpVtbl).PostRealloc.unwrap_unchecked())(This, pActual, fSpyed) } // widl C wrapper
#[inline] // gen:99c18ab45094
pub unsafe fn IMallocSpy_PreAlloc(This: *mut IMallocSpy, cbRequest: SIZE_T) -> SIZE_T { ((*(*This).lpVtbl).PreAlloc.unwrap_unchecked())(This, cbRequest) } // widl C wrapper
#[inline] // gen:50f11a07964c
pub unsafe fn IMallocSpy_PreDidAlloc(This: *mut IMallocSpy, pRequest: LPVOID, fSpyed: BOOL) -> LPVOID { ((*(*This).lpVtbl).PreDidAlloc.unwrap_unchecked())(This, pRequest, fSpyed) } // widl C wrapper
#[inline] // gen:e66694e5d28a
pub unsafe fn IMallocSpy_PreFree(This: *mut IMallocSpy, pRequest: LPVOID, fSpyed: BOOL) -> LPVOID { ((*(*This).lpVtbl).PreFree.unwrap_unchecked())(This, pRequest, fSpyed) } // widl C wrapper
#[inline] // gen:f7f263ab2ba1
pub unsafe fn IMallocSpy_PreGetSize(This: *mut IMallocSpy, pRequest: LPVOID, fSpyed: BOOL) -> LPVOID { ((*(*This).lpVtbl).PreGetSize.unwrap_unchecked())(This, pRequest, fSpyed) } // widl C wrapper
#[inline] // gen:c9f8f254fc55
pub unsafe fn IMallocSpy_PreHeapMinimize(This: *mut IMallocSpy) { ((*(*This).lpVtbl).PreHeapMinimize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:03f0c4d628d8
pub unsafe fn IMallocSpy_PreRealloc(This: *mut IMallocSpy, pRequest: LPVOID, cbRequest: SIZE_T, ppNewRequest: *mut LPVOID, fSpyed: BOOL) -> SIZE_T { ((*(*This).lpVtbl).PreRealloc.unwrap_unchecked())(This, pRequest, cbRequest, ppNewRequest, fSpyed) } // widl C wrapper
#[inline] // gen:606c5abe047e
pub unsafe fn IMallocSpy_QueryInterface(This: *mut IMallocSpy, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7919885cf6a2
pub unsafe fn IMallocSpy_Release(This: *mut IMallocSpy) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d5f45c470e23
pub unsafe fn IMalloc_Alloc(This: *mut IMalloc, cb: SIZE_T) -> LPVOID { ((*(*This).lpVtbl).Alloc.unwrap_unchecked())(This, cb) } // widl C wrapper
#[inline] // gen:47a98985f497
pub unsafe fn IMalloc_Free(This: *mut IMalloc, pv: LPVOID) { ((*(*This).lpVtbl).Free.unwrap_unchecked())(This, pv) } // widl C wrapper
#[inline] // gen:82d7ed64433c
pub unsafe fn IMalloc_Realloc(This: *mut IMalloc, pv: LPVOID, cb: SIZE_T) -> LPVOID { ((*(*This).lpVtbl).Realloc.unwrap_unchecked())(This, pv, cb) } // widl C wrapper
#[inline] // gen:f964090361b8
pub unsafe fn IMarshal_AddRef(This: *mut IMarshal) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9eeb6fbcef51
pub unsafe fn IMarshal_DisconnectObject(This: *mut IMarshal, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).DisconnectObject.unwrap_unchecked())(This, dwReserved) } // widl C wrapper
#[inline] // gen:533cf7027852
pub unsafe fn IMarshal_GetMarshalSizeMax(This: *mut IMarshal, riid: *const IID, pv: *mut ::core::ffi::c_void, dwDestContext: DWORD, pvDestContext: *mut ::core::ffi::c_void, mshlflags: DWORD, pSize: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetMarshalSizeMax.unwrap_unchecked())(This, riid, pv, dwDestContext, pvDestContext, mshlflags, pSize) } // widl C wrapper
#[inline] // gen:1fee49aa4c58
pub unsafe fn IMarshal_GetUnmarshalClass(This: *mut IMarshal, riid: *const IID, pv: *mut ::core::ffi::c_void, dwDestContext: DWORD, pvDestContext: *mut ::core::ffi::c_void, mshlflags: DWORD, pCid: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetUnmarshalClass.unwrap_unchecked())(This, riid, pv, dwDestContext, pvDestContext, mshlflags, pCid) } // widl C wrapper
#[inline] // gen:1ca3f9ed0e48
pub unsafe fn IMarshal_MarshalInterface(This: *mut IMarshal, pStm: *mut IStream, riid: *const IID, pv: *mut ::core::ffi::c_void, dwDestContext: DWORD, pvDestContext: *mut ::core::ffi::c_void, mshlflags: DWORD) -> HRESULT { ((*(*This).lpVtbl).MarshalInterface.unwrap_unchecked())(This, pStm, riid, pv, dwDestContext, pvDestContext, mshlflags) } // widl C wrapper
#[inline] // gen:038bca887ea1
pub unsafe fn IMarshal_QueryInterface(This: *mut IMarshal, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:83e968d3b0d9
pub unsafe fn IMarshal_Release(This: *mut IMarshal) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6dafa57942fe
pub unsafe fn IMarshal_ReleaseMarshalData(This: *mut IMarshal, pStm: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).ReleaseMarshalData.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:fa4420d53b31
pub unsafe fn IMarshal_UnmarshalInterface(This: *mut IMarshal, pStm: *mut IStream, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).UnmarshalInterface.unwrap_unchecked())(This, pStm, riid, ppv) } // widl C wrapper
#[inline] // gen:3e1ea8745080
pub unsafe fn IMessageFilter_AddRef(This: *mut IMessageFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5e42273a30a4
pub unsafe fn IMessageFilter_HandleInComingCall(This: *mut IMessageFilter, dwCallType: DWORD, htaskCaller: HTASK, dwTickCount: DWORD, lpInterfaceInfo: LPINTERFACEINFO) -> DWORD { ((*(*This).lpVtbl).HandleInComingCall.unwrap_unchecked())(This, dwCallType, htaskCaller, dwTickCount, lpInterfaceInfo) } // widl C wrapper
#[inline] // gen:c10f90bbdc20
pub unsafe fn IMessageFilter_MessagePending(This: *mut IMessageFilter, htaskCallee: HTASK, dwTickCount: DWORD, dwPendingType: DWORD) -> DWORD { ((*(*This).lpVtbl).MessagePending.unwrap_unchecked())(This, htaskCallee, dwTickCount, dwPendingType) } // widl C wrapper
#[inline] // gen:70b8fb94a31b
pub unsafe fn IMessageFilter_Release(This: *mut IMessageFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1bccf7c7ae6a
pub unsafe fn IMultiQI_AddRef(This: *mut IMultiQI) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:423434ac264e
pub unsafe fn IMultiQI_QueryInterface(This: *mut IMultiQI, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:555beb6a5d2b
pub unsafe fn IMultiQI_QueryMultipleInterfaces(This: *mut IMultiQI, cMQIs: ULONG, pMQIs: *mut MULTI_QI) -> HRESULT { ((*(*This).lpVtbl).QueryMultipleInterfaces.unwrap_unchecked())(This, cMQIs, pMQIs) } // widl C wrapper
#[inline] // gen:308341767f0e
pub unsafe fn IMultiQI_Release(This: *mut IMultiQI) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5800f3c1a1ba
pub unsafe fn IObjContext_QueryInterface(This: *mut IObjContext, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8c8006b5baa0
pub unsafe fn IObjContext_Release(This: *mut IObjContext) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a63cf4c59ad
pub unsafe fn IPSFactoryBuffer_CreateProxy(This: *mut IPSFactoryBuffer, pUnkOuter: *mut IUnknown, riid: *const IID, ppProxy: *mut *mut IRpcProxyBuffer, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateProxy.unwrap_unchecked())(This, pUnkOuter, riid, ppProxy, ppv) } // widl C wrapper
#[inline] // gen:7d746ea11cc1
pub unsafe fn IPSFactoryBuffer_CreateStub(This: *mut IPSFactoryBuffer, riid: *const IID, pUnkServer: *mut IUnknown, ppStub: *mut *mut IRpcStubBuffer) -> HRESULT { ((*(*This).lpVtbl).CreateStub.unwrap_unchecked())(This, riid, pUnkServer, ppStub) } // widl C wrapper
#[inline] // gen:8c1d5b4bdd5b
pub unsafe fn IPSFactoryBuffer_Release(This: *mut IPSFactoryBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8eb861c46bb5
pub unsafe fn IPersistFile_Load(This: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pszFileName, dwMode) } // widl C wrapper
#[inline] // gen:4cf3b6ef6c69
pub unsafe fn IPersistFile_Release(This: *mut IPersistFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4ebd72d62b85
pub unsafe fn IPersistStorage_Load(This: *mut IPersistStorage, pStg: *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStg) } // widl C wrapper
#[inline] // gen:213a7b9d061d
pub unsafe fn IPersistStorage_Release(This: *mut IPersistStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d2e1efe8c1f
pub unsafe fn IRemUnknown_AddRef(This: *mut IRemUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ba81ec145bfc
pub unsafe fn IRemUnknown_Release(This: *mut IRemUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e8599e0e25f4
pub unsafe fn IRemUnknown_RemAddRef(This: *mut IRemUnknown, cInterfaceRefs: ::core::ffi::c_ushort, InterfaceRefs: *mut REMINTERFACEREF, pResults: *mut HRESULT) -> HRESULT { ((*(*This).lpVtbl).RemAddRef.unwrap_unchecked())(This, cInterfaceRefs, InterfaceRefs, pResults) } // widl C wrapper
#[inline] // gen:3ee4c70d3607
pub unsafe fn IRemUnknown_RemQueryInterface(This: *mut IRemUnknown, ripid: REFIPID, cRefs: ULONG, cIids: ::core::ffi::c_ushort, iids: *mut IID, ppQIResults: *mut *mut REMQIRESULT) -> HRESULT { ((*(*This).lpVtbl).RemQueryInterface.unwrap_unchecked())(This, ripid, cRefs, cIids, iids, ppQIResults) } // widl C wrapper
#[inline] // gen:e74339278d22
pub unsafe fn IRemUnknown_RemRelease(This: *mut IRemUnknown, cInterfaceRefs: ::core::ffi::c_ushort, InterfaceRefs: *mut REMINTERFACEREF) -> HRESULT { ((*(*This).lpVtbl).RemRelease.unwrap_unchecked())(This, cInterfaceRefs, InterfaceRefs) } // widl C wrapper
#[inline] // gen:c33ae7929543
pub unsafe fn IRpcChannelBuffer_AddRef(This: *mut IRpcChannelBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cab1955f3c54
pub unsafe fn IRpcChannelBuffer_GetDestCtx(This: *mut IRpcChannelBuffer, pdwDestContext: *mut DWORD, ppvDestContext: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetDestCtx.unwrap_unchecked())(This, pdwDestContext, ppvDestContext) } // widl C wrapper
#[inline] // gen:fc77d2865851
pub unsafe fn IRpcChannelBuffer_Release(This: *mut IRpcChannelBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7daa29ffe761
pub unsafe fn IRpcProxyBuffer_Connect(This: *mut IRpcProxyBuffer, pRpcChannelBuffer: *mut IRpcChannelBuffer) -> HRESULT { ((*(*This).lpVtbl).Connect.unwrap_unchecked())(This, pRpcChannelBuffer) } // widl C wrapper
#[inline] // gen:8ea85fe007b8
pub unsafe fn IRpcProxyBuffer_Disconnect(This: *mut IRpcProxyBuffer) { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:de85862574a2
pub unsafe fn IRpcProxyBuffer_Release(This: *mut IRpcProxyBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95494d18dc03
pub unsafe fn IRpcStubBuffer_AddRef(This: *mut IRpcStubBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bfb2a22efae5
pub unsafe fn IRpcStubBuffer_Invoke(This: *mut IRpcStubBuffer, _prpcmsg: *mut RPCOLEMESSAGE, _pRpcChannelBuffer: *mut IRpcChannelBuffer) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, _prpcmsg, _pRpcChannelBuffer) } // widl C wrapper
#[inline] // gen:b6eb044b58cf
pub unsafe fn IRpcStubBuffer_Release(This: *mut IRpcStubBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1e4d462f7d30
pub unsafe fn IServerSecurity_ImpersonateClient(This: *mut IServerSecurity) -> HRESULT { ((*(*This).lpVtbl).ImpersonateClient.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9b26f5ee5a80
pub unsafe fn IServerSecurity_QueryBlanket(This: *mut IServerSecurity, pAuthnSvc: *mut DWORD, pAuthzSvc: *mut DWORD, pServerPrincName: *mut *mut OLECHAR, pAuthnLevel: *mut DWORD, pImpLevel: *mut DWORD, pPrivs: *mut *mut ::core::ffi::c_void, pCapabilities: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryBlanket.unwrap_unchecked())(This, pAuthnSvc, pAuthzSvc, pServerPrincName, pAuthnLevel, pImpLevel, pPrivs, pCapabilities) } // widl C wrapper
#[inline] // gen:0c1696334f21
pub unsafe fn IServerSecurity_Release(This: *mut IServerSecurity) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:39094cbb85d0
pub unsafe fn IServerSecurity_RevertToSelf(This: *mut IServerSecurity) -> HRESULT { ((*(*This).lpVtbl).RevertToSelf.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8748b95f2e30
pub unsafe fn IServiceProvider_Release(This: *mut IServiceProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:897f0c51e632
pub unsafe fn IStorage_Stat(This: *mut IStorage, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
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
#[inline] // gen:8aca45de820e
pub unsafe fn IStream_SetSize(This: *mut IStream, libNewSize: ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).SetSize.unwrap_unchecked())(This, libNewSize) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const NDR_LOCAL_DATA_REPRESENTATION: ULONG = ((0x0010) as ULONG); // gen:5331ed22b27e
pub const NOERROR: HRESULT = ((0) as HRESULT); // gen:e8f751a60ae6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const REGDB_E_CLASSNOTREG: HRESULT = ((0x80040154u32) as HRESULT); // gen:b3928eb86c06
pub const REGDB_E_IIDNOTREG: HRESULT = ((0x80040155u32) as HRESULT); // gen:ec3833ab32e8
pub const REGDB_E_KEYMISSING: HRESULT = ((0x80040152u32) as HRESULT); // gen:4817b70ced29
pub const REGDB_E_READREGDB: HRESULT = ((0x80040150u32) as HRESULT); // gen:b80e7a194333
pub const RPC_E_CALL_CANCELED: HRESULT = ((0x80010002u32) as HRESULT); // gen:7dca7c9e4b55
pub const RPC_E_CALL_COMPLETE: HRESULT = ((0x80010117u32) as HRESULT); // gen:b6182106658a
pub const RPC_E_CALL_REJECTED: HRESULT = ((0x80010001u32) as HRESULT); // gen:0aa95f2b2c3a
pub const RPC_E_CANTCALLOUT_ININPUTSYNCCALL: HRESULT = ((0x8001010Du32) as HRESULT); // gen:eb3931337034
pub const RPC_E_CHANGED_MODE: HRESULT = ((0x80010106u32) as HRESULT); // gen:b5a0f222d47c
pub const RPC_E_DISCONNECTED: HRESULT = ((0x80010108u32) as HRESULT); // gen:4bd577761d02
pub const RPC_E_INVALID_HEADER: HRESULT = ((0x80010111u32) as HRESULT); // gen:7dc87d35f3a0
pub const RPC_E_INVALID_OBJECT: HRESULT = ((0x80010114u32) as HRESULT); // gen:718ef8176f53
pub const RPC_E_INVALID_OBJREF: HRESULT = ((0x8001011Du32) as HRESULT); // gen:645067166a11
pub const RPC_E_NO_SYNC: HRESULT = ((0x80010120u32) as HRESULT); // gen:f07865d9f6e7
pub const RPC_E_VERSION_MISMATCH: HRESULT = ((0x80010110u32) as HRESULT); // gen:69b0a838690a
pub const RPC_E_WRONG_THREAD: HRESULT = ((0x8001010Eu32) as HRESULT); // gen:c243e098a7f1
pub const RPC_S_CALLPENDING: HRESULT = ((0x80010115u32) as HRESULT); // gen:fe73af223920
pub const STG_E_INVALIDFUNCTION: HRESULT = ((0x80030001u32) as HRESULT); // gen:208886da942c
pub const STG_E_INVALIDPARAMETER: HRESULT = ((0x80030057u32) as HRESULT); // gen:792298eeff11
pub const STG_E_INVALIDPOINTER: HRESULT = ((0x80030009u32) as HRESULT); // gen:f6fa9efa2e9d
pub const STG_E_MEDIUMFULL: HRESULT = ((0x80030070u32) as HRESULT); // gen:31f72f527c59
pub const STG_E_READFAULT: HRESULT = ((0x8003001Eu32) as HRESULT); // gen:6de8dd7ad009
pub const STG_E_SEEKERROR: HRESULT = ((0x80030019u32) as HRESULT); // gen:434f7ef2b51b
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{CreateWindowW, HandleToULong, IsEqualCLSID, IsEqualIID, min};
// ==== end SDK header macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const APTTYPEQUALIFIER_IMPLICIT_MTA: APTTYPEQUALIFIER = 1; // ole32-rust/src/compobj/com.rs // gen:cf488331acbb
pub const APTTYPEQUALIFIER_NONE: APTTYPEQUALIFIER = 0; // ole32-rust/src/compobj/com.rs // gen:7bf191a6bc37
pub const APTTYPE_MAINSTA: APTTYPE = 3; // ole32-rust/src/compobj/com.rs // gen:47bedbba79c7
pub const APTTYPE_MTA: APTTYPE = 1; // ole32-rust/src/compobj/com.rs // gen:0552cea661f5
pub const APTTYPE_STA: APTTYPE = 0; // ole32-rust/src/compobj/com.rs // gen:92e0f974db0c
pub const CALLTYPE_NESTED: CALLTYPE = 2; // ole32-rust/src/marshal/types.rs // gen:cf858ed6856f
pub const CALLTYPE_TOPLEVEL: CALLTYPE = 1; // ole32-rust/src/marshal/types.rs // gen:bffe5382e39b
pub const CALLTYPE_TOPLEVEL_CALLPENDING: CALLTYPE = 4; // ole32-rust/src/marshal/types.rs // gen:ecb04c17f48c
pub const CLSCTX_APPCONTAINER: DWORD = 0x40_0000; // ole32-rust/src/compobj/com.rs // gen:6007f8d187f6
pub const CLSCTX_INPROC: u32 = 3; // cleanmgr-rust/src/prelude.rs // gen:cb5fecedc5ff
pub const CLSCTX_INPROC_HANDLER: DWORD = 0x2; // jsproxy-rust/src/prelude.rs // gen:67ed6a384669
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CLSCTX_LOCAL_SERVER: DWORD = 0x4; // jscript-rust/src/prelude.rs // gen:2046e55f353f
pub const CLSCTX_REMOTE_SERVER: DWORD = 0x10; // ole32-rust/src/compobj/com.rs // gen:4bd397d7726a
pub const COINIT_APARTMENTTHREADED: DWORD = 0x2; // imm32-rust/src/prelude.rs // gen:cf2010e58c45
pub const COINIT_DISABLE_OLE1DDE: DWORD = 0x4; // ole32-rust/src/compobj/com.rs // gen:9307b455263a
pub const COINIT_MULTITHREADED: DWORD = 0; // appwiz-rust/src/prelude.rs // gen:109120391577
pub const COWAIT_ALERTABLE: DWORD = 2; // ole32-rust/src/compobj/com.rs // gen:10ff535df20d
pub const COWAIT_WAITALL: DWORD = 1; // ole32-rust/src/compobj/com.rs // gen:1fb187dd05fd
pub const CSTR_EQUAL: u32 = 2; // advpack-rust/src/types_amd64.rs // gen:9e5ba2c1cddf
pub const EOAC_NONE: DWORD = 0; // mi-rust/src/sys.rs // gen:6551948efda3
pub const EXTCONN_STRONG: DWORD = 0x0001; // ole32-rust/src/marshal/types.rs // gen:c22e15fb8ec2
pub const MEMCTX_TASK: DWORD = 1; // ole32-rust/src/consts.rs // gen:68f59d2e17f6
pub const MSHLFLAGS_NOPING: MSHLFLAGS = 4; // ole32-rust/src/marshal/types.rs // gen:c0c4a6900d3d
pub const MSHLFLAGS_NORMAL: DWORD = 0; // ole32-rust/src/compobj/com.rs // gen:10f1da7e4ca5
pub const MSHLFLAGS_TABLESTRONG: DWORD = 1; // ole32-rust/src/compobj/com.rs // gen:8d34706d5e19
pub const MSHLFLAGS_TABLEWEAK: DWORD = 2; // ole32-rust/src/compobj/com.rs // gen:da584a4966c1
pub const OLETLS_APARTMENTTHREADED: DWORD = 0x80; // ole32-rust/src/compobj/types.rs // gen:06c8c8d7cddc
pub const OLETLS_DISABLE_OLE1DDE: DWORD = 0x40; // ole32-rust/src/compobj/types.rs // gen:132c3d365f4b
pub const OLETLS_MULTITHREADED: DWORD = 0x100; // ole32-rust/src/compobj/types.rs // gen:2472d4a676ca
pub const OLETLS_UUIDINITIALIZED: DWORD = 0x2; // ole32-rust/src/compobj/types.rs // gen:21d6b138ca0c
pub const PENDINGMSG_WAITDEFPROCESS: DWORD = 2; // ole32-rust/src/compobj/com.rs // gen:cc0b0f267a4d
pub const PENDINGMSG_WAITNOPROCESS: DWORD = 1; // ole32-rust/src/compobj/com.rs // gen:5801cbb10bd0
pub const PENDINGTYPE_NESTED: DWORD = 2; // ole32-rust/src/compobj/com.rs // gen:fc7b71213d32
pub const PENDINGTYPE_TOPLEVEL: DWORD = 1; // ole32-rust/src/compobj/com.rs // gen:8da71daa078b
pub const REGCLS_MULTIPLEUSE: DWORD = 1; // mmc_new-rust/src/prelude.rs // gen:1880f143038c
pub const RPC_S_OK: RPC_STATUS = 0; // advapi32-rust/src/prelude.rs // gen:2cf5bd2da631
pub const RPC_X_NO_MEMORY: u32 = 14; // itss-rust/src/types_amd64.rs // gen:d8d307851555
pub const SERVERCALL_ISHANDLED: DWORD = 0; // ole32-rust/src/marshal/types.rs // gen:5d267043f8b6
pub const STATFLAG_NONAME: DWORD = 1; // dmusic-rust/src/prelude.rs // gen:d87e9b46cf4f
pub const STGTY_STREAM: DWORD = 2; // ole32-rust/src/consts.rs // gen:cd07357387d8
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const THDTYPE_BLOCKMESSAGES: THDTYPE = 0; // ole32-rust/src/compobj/com.rs // gen:9fa8a8e3276a
pub const THDTYPE_PROCESSMESSAGES: THDTYPE = 1; // ole32-rust/src/compobj/com.rs // gen:1f39f5b8db04
pub const ULONG_MAX: u32 = 4294967295; // calc-rust/src/prelude.rs // gen:a0a19a93bced
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // atl-rust/src/prelude.rs // gen:b5ea34b54a21
    pub fn wcscat(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:767b1e10ba3e
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static CLSID_GlobalOptions: CLSID; // evr-rust/src/types_amd64.rs // gen:2298dbe3d70d
    pub static CLSID_InProcFreeMarshaler: CLSID; // evr-rust/src/types_amd64.rs // gen:c497f35f3684
    pub static CLSID_ManualResetEvent: CLSID; // evr-rust/src/types_amd64.rs // gen:6ab3d4dfa53e
    pub static CLSID_StdGlobalInterfaceTable: CLSID; // evr-rust/src/types_amd64.rs // gen:1dfc0c33b49a
    pub static CLSID_StdMarshal: CLSID; // evr-rust/src/types_amd64.rs // gen:94aad9075b6e
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn ActivateActCtx(arg1: HANDLE, arg2: *mut ULONG_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:29ed4658ed7c
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CloseServiceHandle(arg1: SC_HANDLE) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:6e654d4a374c
    pub fn CompareStringOrdinal( arg1: *const WCHAR, arg2: INT, arg3: *const WCHAR, arg4: INT, arg5: BOOL, ) -> INT; // desk-rust/src/types_i386.rs // gen:d6f957a9a1e2
    pub fn CreateBitmapIndirect(pbm: *const BITMAP) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:c63dd4ebd016
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateMutexW(arg1: LPSECURITY_ATTRIBUTES, arg2: BOOL, arg3: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:11d3acc96de6
    pub fn CreateProcessW( arg1: LPCWSTR, arg2: LPWSTR, arg3: LPSECURITY_ATTRIBUTES, arg4: LPSECURITY_ATTRIBUTES, arg5: BOOL, arg6: DWORD, arg7: PVOID, arg8: LPCWSTR, arg9: LPSTARTUPINFOW, arg10: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fd1fce13f31c
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DeactivateActCtx(arg1: DWORD, arg2: ULONG_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e27d03e160d
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FindActCtxSectionGuid( arg1: DWORD, arg2: *const GUID, arg3: ULONG, arg4: *const GUID, arg5: PACTCTX_SECTION_KEYED_DATA, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef1e6f10c06d
    pub fn FindActCtxSectionStringW( arg1: DWORD, arg2: *const GUID, arg3: ULONG, arg4: LPCWSTR, arg5: PACTCTX_SECTION_KEYED_DATA, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2099336f6ca0
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetBitmapBits(hbit: HBITMAP, cb: LONG, lpvBits: LPVOID) -> LONG; // aclui-rust/src/types_i386.rs // gen:799e39913271
    pub fn GetClassFile(filePathName: LPCOLESTR, pclsid: *mut CLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:8b5b1792cd91
    pub fn GetClipboardFormatNameW( format: UINT, lpszFormatName: LPWSTR, cchMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:c402e75c239a
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetSystemTimeAsFileTime(arg1: LPFILETIME); // aclui-rust/src/types_i386.rs // gen:ee31e2d67b51
    pub fn GetSystemWow64DirectoryW(lpBuffer: LPWSTR, uSize: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:017dbfe25834
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetTickCount64() -> ULONGLONG; // shell32-rust/src/island_i386.rs // gen:782015570092
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn GlobalLock(arg1: HGLOBAL) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:d2174921f32f
    pub fn GlobalReAlloc(arg1: HGLOBAL, arg2: SIZE_T, arg3: UINT) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:4dcfc98c8342
    pub fn GlobalSize(arg1: HGLOBAL) -> SIZE_T; // aclui-rust/src/types_i386.rs // gen:fd5f06ab96e4
    pub fn GlobalUnlock(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:004d9f695d6d
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:13245079d396
    pub fn HeapSize(arg1: HANDLE, arg2: DWORD, arg3: LPCVOID) -> SIZE_T; // aclui-rust/src/types_i386.rs // gen:749ecdac3976
    pub fn HeapValidate(arg1: HANDLE, arg2: DWORD, arg3: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0a3670ddec6
    pub fn I_RpcExceptionFilter(ExceptionCode: u32) -> c_int; // msi-rust/src/prelude.rs // gen:825db31fb128
    pub fn I_RpcFreeBuffer(pMsg: PRPC_MESSAGE) -> RPC_STATUS; // rpcrt4-rust/src/rpcrt4/rpc_message.rs // gen:20addf74bc25
    pub fn I_RpcGetBuffer(pMsg: PRPC_MESSAGE) -> RPC_STATUS; // rpcrt4-rust/src/rpcrt4/rpc_message.rs // gen:77a1dc12a8e1
    pub fn I_RpcSendReceive(pMsg: PRPC_MESSAGE) -> RPC_STATUS; // rpcrt4-rust/src/rpcrt4/rpc_message.rs // gen:8d5293dbefdc
    pub fn InSendMessage() -> BOOL; // aclui-rust/src/types_i386.rs // gen:845128399137
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn IsWow64Process(arg1: HANDLE, arg2: PBOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6144d25fd435
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalReAlloc(arg1: HLOCAL, arg2: SIZE_T, arg3: UINT) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:bb008ec0b758
    pub fn MsgWaitForMultipleObjectsEx( nCount: DWORD, pHandles: *const HANDLE, dwMilliseconds: DWORD, dwWakeMask: DWORD, dwFlags: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:aff79228c265
    pub fn OpenSCManagerW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:9db8bd5c5349
    pub fn OpenServiceW(arg1: SC_HANDLE, arg2: LPCWSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs // gen:f69ee0f3e04d
    pub fn PeekMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8662c61ca102
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostQuitMessage(arg1: ::core::ffi::c_int); // aclui-rust/src/types_i386.rs // gen:e66160582a3c
    pub fn PostThreadMessageW(arg1: DWORD, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:715d31b9109d
    pub fn QueryServiceStatusEx( hService: SC_HANDLE, InfoLevel: SC_STATUS_TYPE, lpBuffer: LPBYTE, cbBufSize: DWORD, pcbBytesNeeded: LPDWORD, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:1c84c672bd8c
    pub fn QueueUserWorkItem(arg1: LPTHREAD_START_ROUTINE, arg2: PVOID, arg3: ULONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ce48ecbbe986
    pub fn RaiseException(arg1: DWORD, arg2: DWORD, arg3: DWORD, arg4: *const ULONG_PTR); // aclui-rust/src/types_i386.rs // gen:d3770d46ce89
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegQueryValueW( hKey: HKEY, lpSubKey: LPCWSTR, lpData: LPWSTR, lpcbData: PLONG, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:c8c3a21443d5
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    pub fn RegisterClipboardFormatW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:d22f8eb6b2db
    pub fn ReleaseActCtx(arg1: HANDLE); // aclui-rust/src/types_i386.rs // gen:8ef81952d246
    pub fn ReleaseMutex(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6a12a8f4cfce
    pub fn RpcBindingFree(Binding: *mut RPC_BINDING_HANDLE) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:ec62a7136b32
    pub fn RpcBindingFromStringBindingW( StringBinding: *mut ::core::ffi::c_ushort, Binding: *mut RPC_BINDING_HANDLE, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:2a9474b61f98
    pub fn RpcRaiseException(exception: ::core::ffi::c_long) -> !; // syssetup-rust/src/types_i386.rs // gen:1d86f90ea7ee
    pub fn RpcServerUseProtseqEpW( Protseq: *mut ::core::ffi::c_ushort, MaxCalls: ::core::ffi::c_uint, Endpoint: *mut ::core::ffi::c_ushort, SecurityDescriptor: *mut ::core::ffi::c_void, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:76a0c0af7f09
    pub fn RpcStringBindingComposeW( ObjUuid: *mut ::core::ffi::c_ushort, Protseq: *mut ::core::ffi::c_ushort, NetworkAddr: *mut ::core::ffi::c_ushort, Endpoint: *mut ::core::ffi::c_ushort, Options: *mut ::core::ffi::c_ushort, StringBinding: *mut RPC_WSTR, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:d5d95a571739
    pub fn RpcStringFreeW(String: *mut RPC_WSTR) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:7ff4ee45c90b
    pub fn SafeArrayCopy(arg1: *mut SAFEARRAY, arg2: *mut *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:3ead26379c97
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SearchPathW( lpPath: LPCWSTR, lpFileName: LPCWSTR, lpExtension: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:48975d036414
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn StartServiceW( hService: SC_HANDLE, dwNumServiceArgs: DWORD, lpServiceArgVectors: *mut LPCWSTR, ) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:b8bcf0ee53ce
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn WaitForMultipleObjectsEx( arg1: DWORD, arg2: *const HANDLE, arg3: BOOL, arg4: DWORD, arg5: BOOL, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:355f33cca919
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn Wow64DisableWow64FsRedirection(arg1: *mut PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6ca037e820c8
    pub fn Wow64RevertWow64FsRedirection(arg1: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1b56098f7334
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::combase::combase::CoInitializeEx;
pub use crate::combase::combase::CoUninitialize;
pub use crate::combase::combase::InternalTlsAllocData;
pub use crate::combase::rpc::WIRE_ORPCTHAT;
pub use crate::combase::combase::apartment_revoke_all_classes;
pub use crate::combase::combase::com_get_registered_class_object;
pub use crate::combase::rpc::rpc_create_clientchannel;
pub use crate::combase::rpc::rpc_create_serverchannel;
pub use crate::combase::rpc::rpc_execute_call;
pub use crate::combase::rpc::rpc_get_local_class_object;
pub use crate::combase::rpc::rpc_register_channel_hook;
pub use crate::combase::rpc::rpc_register_interface;
pub use crate::combase::rpc::rpc_register_local_server;
pub use crate::combase::rpc::rpc_resolve_oxid;
pub use crate::combase::rpc::rpc_revoke_local_server;
pub use crate::combase::rpc::rpc_start_remoting;
pub use crate::combase::rpc::rpc_unregister_channel_hooks;
pub use crate::combase::rpc::rpc_unregister_interface;
pub use crate::combase::rpc::rpcss_get_next_seqid;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// OR_STANDARD: c2rust, marshal.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OR_STANDARD {
    pub std: STDOBJREF,
    pub saResAddr: DUALSTRINGARRAY,
}
// RO_REGISTRATION_COOKIE: c2rust, roapi.c
pub type RO_REGISTRATION_COOKIE = *mut _RO_REGISTRATION_COOKIE;
// comclass_threadingmodel: c2rust, apartment.c
pub type comclass_threadingmodel = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsdup(_Str: *const wchar_t) -> *mut wchar_t; // errorinfo.c
    pub fn _wcsicmp(_Str1: *const wchar_t, _Str2: *const wchar_t) -> ::core::ffi::c_int; // apartment.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // apartment.c
}
extern "system" {
    pub fn DestroyRunningObjectTable(); // combase.c
    pub fn Ole32DllGetClassObject(
        rclsid: *const CLSID,
        riid: *const IID,
        obj: *mut *mut ::core::ffi::c_void,
    ) -> HRESULT; // combase.c
    pub fn RpcBindingInqObject(Binding: RPC_BINDING_HANDLE, ObjectUuid: *mut UUID) -> RPC_STATUS; // rpc.c
    pub fn RpcBindingSetObject(Binding: RPC_BINDING_HANDLE, ObjectUuid: *mut UUID) -> RPC_STATUS; // rpc.c
    pub fn RpcServerRegisterIfEx(
        IfSpec: RPC_IF_HANDLE,
        MgrTypeUuid: *mut UUID,
        MgrEpv: *mut ::core::ffi::c_void,
        Flags: ::core::ffi::c_uint,
        MaxCalls: ::core::ffi::c_uint,
        IfCallbackFn: Option<RPC_IF_CALLBACK_FN>,
    ) -> RPC_STATUS; // rpc.c
    pub fn RpcServerUnregisterIf(
        IfSpec: RPC_IF_HANDLE,
        MgrTypeUuid: *mut UUID,
        WaitForCallsToComplete: ::core::ffi::c_uint,
    ) -> RPC_STATUS; // rpc.c
    pub fn UuidCreate(Uuid: *mut UUID) -> RPC_STATUS; // combase.c
    pub fn UuidCreateNil(Uuid: *mut UUID) -> RPC_STATUS; // stubmanager.c
}
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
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
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_ole };
// ==== end wine debug channels ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/combase/combase_private.h:107: header-inline `com_get_current_apt` // gen:494288ccf20d
#[allow(dead_code)]
#[inline]
pub unsafe fn com_get_current_apt() -> *mut apartment {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    com_get_tlsdata(&mut tlsdata);
    (*tlsdata).apt
}
// dll/win32/combase/combase_private.h:101: header-inline `com_get_tlsdata` // gen:9ed05521f04f
#[allow(dead_code)]
#[inline]
pub unsafe fn com_get_tlsdata(data: *mut *mut tlsdata) -> HRESULT {
    *data = (*NtCurrentTeb()).ReservedForOle as *mut tlsdata;
    if !(*data).is_null() { S_OK } else { InternalTlsAllocData(data) }
}
// ==== end port macros ====
