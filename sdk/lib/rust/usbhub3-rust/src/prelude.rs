//! usbhub3-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= ATL ========================================================================
// ATL's CStringW/CComPtr/containers, ported once in atlclasses-rust.
pub use atl_rust::{atl_format, atl_format_id, CA2WEX, CW2AEX, CAtlArray, CAtlList, CComPtr, CHeapPtr, CSimpleArray, CLocalAllocator, CSimpleMap, CStringA, CStringW, POSITION, _AtlBaseModule};
pub use atl_rust::CStringW as CSimpleString;
pub use atl_rust::CStringW as CString;
pub use atl_rust::CStringW as CAtlStringW;
pub use atl_rust::CStringW as CAtlString;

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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedDecrement64, InterlockedExchange, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, assert, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// A kernel island's `use ntkrnl_sys::ddk::*;` is private: glob it here.
pub use ntkrnl_sys::ddk::*;
// KMDF: the Wdf* calls (FORCEINLINE dispatch through WdfFunctions[]) and the WDF
// types the island re-exports from kmdf-sys rather than defining a second copy.
pub use kmdf_sys::*;

// ================= PnP / resource constants the -sys glob does not carry ===================
// The C switches on these. ntkrnl-sys has them only in `driver_ddk` (hand-written, every
// arch) and, on x86, `hal_ddk` -- neither is reached by the `ddk` glob the island
// re-exports, so a bare name in a match arm would bind everything (§9.112). Values: wdm.h.
pub use ntkrnl_sys::driver_ddk::{
    IRP_MN_CANCEL_REMOVE_DEVICE, IRP_MN_CANCEL_STOP_DEVICE, IRP_MN_DEVICE_USAGE_NOTIFICATION,
    IRP_MN_QUERY_CAPABILITIES, IRP_MN_QUERY_DEVICE_RELATIONS, IRP_MN_QUERY_DEVICE_TEXT,
    IRP_MN_QUERY_ID, IRP_MN_QUERY_INTERFACE, IRP_MN_QUERY_PNP_DEVICE_STATE, IRP_MN_QUERY_POWER,
    IRP_MN_QUERY_REMOVE_DEVICE, IRP_MN_QUERY_RESOURCES, IRP_MN_QUERY_RESOURCE_REQUIREMENTS,
    IRP_MN_QUERY_STOP_DEVICE, IRP_MN_REMOVE_DEVICE, IRP_MN_SET_POWER, IRP_MN_START_DEVICE,
    IRP_MN_STOP_DEVICE, IRP_MN_SURPRISE_REMOVAL,
};
// CM_PARTIAL_RESOURCE_DESCRIPTOR.Type is a UCHAR.
pub const CmResourceTypePort: u8 = 1;
pub const CmResourceTypeInterrupt: u8 = 2;
pub const CmResourceTypeMemory: u8 = 3;

// ================= kernel header helpers ======================================================
// ntdef.h's `#define VOID void`: a macro, so no island carries it, and `const VOID*` is how
// the DDK spells an untyped pointer (usbhub3's IsAllZero, 17 E0412).
pub type VOID = core::ffi::c_void;
// wdm.h/ntddk.h MACROS and MSVC intrinsics the C calls as functions. ntkrnl-sys has portable
// wrappers for them outside the `ddk` glob (ke, inline::tier1, inline::ke, interlocked), so
// they are re-exported here BY NAME -- the C's `_`-prefixed intrinsic spellings included.
// ntkrnl_sys::ke's spin-lock helpers take ITS `PKSPIN_LOCK` (`*mut usize`); a driver's lock
// fields are the island's (`*mut c_ulonglong` on 64-bit) -- the same width, a distinct Rust
// type, so a bare re-export made every call site E0308 (16 in atapi). Thin wrappers over the
// island's type instead.
#[inline]
pub unsafe fn KeAcquireSpinLock(SpinLock: PKSPIN_LOCK, OldIrql: *mut KIRQL) {
    ntkrnl_sys::ke::KeAcquireSpinLock(SpinLock.cast(), OldIrql)
}
#[inline]
pub unsafe fn KeReleaseSpinLock(SpinLock: PKSPIN_LOCK, NewIrql: KIRQL) {
    ntkrnl_sys::ke::KeReleaseSpinLock(SpinLock.cast(), NewIrql)
}
#[inline]
pub unsafe fn KeAcquireSpinLockAtDpcLevel(SpinLock: PKSPIN_LOCK) {
    ntkrnl_sys::ke::KeAcquireSpinLockAtDpcLevel(SpinLock.cast())
}
#[inline]
pub unsafe fn KeReleaseSpinLockFromDpcLevel(SpinLock: PKSPIN_LOCK) {
    ntkrnl_sys::ke::KeReleaseSpinLockFromDpcLevel(SpinLock.cast())
}
#[inline]
pub unsafe fn KeInitializeSpinLock(SpinLock: PKSPIN_LOCK) {
    ntkrnl_sys::inline::ke::KeInitializeSpinLock(SpinLock.cast())
}
pub use ntkrnl_sys::inline::tier1::{
    IoCopyCurrentIrpStackLocationToNext, IoGetCurrentIrpStackLocation, IoGetNextIrpStackLocation,
    IoMarkIrpPending, IoSetCancelRoutine, IoSetCompletionRoutine, IoSetNextIrpStackLocation,
    IoSkipCurrentIrpStackLocation,
};
// KeRaiseIrql/KeLowerIrql are wdm.h MACROS over KfRaiseIrql/KfLowerIrql: x86 has wrappers in
// inline::tier1; amd64 writes CR8 inline (inline::mm); arm64 calls the HAL exports.
#[cfg(target_arch = "x86")]
pub use ntkrnl_sys::inline::tier1::{KeLowerIrql, KeRaiseIrql};
#[cfg(target_arch = "x86_64")]
#[inline]
pub unsafe fn KeRaiseIrql(NewIrql: KIRQL, OldIrql: *mut KIRQL) {
    *OldIrql = ntkrnl_sys::inline::mm::KfRaiseIrql(NewIrql);
}
#[cfg(target_arch = "x86_64")]
#[inline]
pub unsafe fn KeLowerIrql(NewIrql: KIRQL) {
    ntkrnl_sys::inline::mm::KfLowerIrql(NewIrql);
}
#[cfg(target_arch = "aarch64")]
extern "C" {
    fn KfRaiseIrql(NewIrql: KIRQL) -> KIRQL;
    fn KfLowerIrql(NewIrql: KIRQL);
}
#[cfg(target_arch = "aarch64")]
#[inline]
pub unsafe fn KeRaiseIrql(NewIrql: KIRQL, OldIrql: *mut KIRQL) {
    *OldIrql = KfRaiseIrql(NewIrql);
}
#[cfg(target_arch = "aarch64")]
#[inline]
pub unsafe fn KeLowerIrql(NewIrql: KIRQL) {
    KfLowerIrql(NewIrql);
}
// ntbasedef.h: `__assume(e)` is an optimiser promise; `RTL_BITS_OF(t)` is sizeof(t) * 8.
#[inline(always)]
pub unsafe fn __assume(cond: bool) {
    core::hint::assert_unchecked(cond)
}
// C applies it to an expression too (usbhub3: `RTL_BITS_OF(Child->m_ValidationBits)`). A
// `ty` fragment that fails to parse aborts the macro instead of trying the next arm, so a
// plain path goes to `ty` first and a parenthesised place never reaches the `ty` parser.
#[macro_export] macro_rules! RTL_BITS_OF {
    ($($p:ident)::+ $(,)?) => { (core::mem::size_of::<$($p)::+>() * 8) };
    (($($x:tt)*) $($rest:tt)*) => { (core::mem::size_of_val(&(($($x)*) $($rest)*)) * 8) };
    ($t:ty $(,)?) => { (core::mem::size_of::<$t>() * 8) };
    ($e:expr $(,)?) => { (core::mem::size_of_val(&$e) * 8) };
}
pub use crate::RTL_BITS_OF;
pub use ntkrnl_sys::inline::common::InterlockedCompareExchange;
pub use ntkrnl_sys::inline::common::InterlockedCompareExchange as _InterlockedCompareExchange;
pub use ntkrnl_sys::inline::ke::{BitScanForward, BitScanReverse};
// wdm.h: KeQuerySystemTime is a MACRO on amd64/arm64 (a KSYSTEM_TIME read that retries
// until High1Time == High2Time) and an export on i386. portcls's PcGetTimeInterval came back
// with the amd64 expansion hand-inlined -- one plain 64-bit load, torn on i386 and a 64-bit
// literal that does not fit its usize. ntkrnl-sys's ke_query_system_time is every arch.
#[inline]
pub unsafe fn KeQuerySystemTime(CurrentTime: PLARGE_INTEGER) {
    (*CurrentTime).QuadPart = ntkrnl_sys::ke::ke_query_system_time();
}
pub use ntkrnl_sys::inline::ke::{
    BitScanForward as _BitScanForward, BitScanReverse as _BitScanReverse,
};
pub use ntkrnl_sys::interlocked::{
    InterlockedAnd, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedExchangeAdd,
    InterlockedExchangePointer, InterlockedIncrement, InterlockedOr, InterlockedXor,
};
pub use ntkrnl_sys::interlocked::{
    InterlockedAnd as _InterlockedAnd, InterlockedDecrement as _InterlockedDecrement,
    InterlockedExchangeAdd as _InterlockedExchangeAdd,
    InterlockedIncrement as _InterlockedIncrement,
    InterlockedOr as _InterlockedOr, InterlockedXor as _InterlockedXor,
};

/// wdm.h: `IoAcquireRemoveLockEx(RemoveLock, Tag, __FILE__, __LINE__, sizeof(IO_REMOVE_LOCK))`.
#[inline]
pub unsafe fn IoAcquireRemoveLock(RemoveLock: PIO_REMOVE_LOCK, Tag: PVOID) -> NTSTATUS {
    IoAcquireRemoveLockEx(
        RemoveLock,
        Tag,
        concat!(file!(), "\0").as_ptr() as PCSTR,
        line!(),
        core::mem::size_of::<IO_REMOVE_LOCK>() as ULONG,
    )
}
/// wdm.h: `IoReleaseRemoveLockEx(RemoveLock, Tag, sizeof(IO_REMOVE_LOCK))`.
#[inline]
pub unsafe fn IoReleaseRemoveLock(RemoveLock: PIO_REMOVE_LOCK, Tag: PVOID) {
    IoReleaseRemoveLockEx(RemoveLock, Tag, core::mem::size_of::<IO_REMOVE_LOCK>() as ULONG)
}
/// wdm.h: `IoReleaseRemoveLockAndWaitEx(RemoveLock, Tag, sizeof(IO_REMOVE_LOCK))`.
#[inline]
pub unsafe fn IoReleaseRemoveLockAndWait(RemoveLock: PIO_REMOVE_LOCK, Tag: PVOID) {
    IoReleaseRemoveLockAndWaitEx(RemoveLock, Tag, core::mem::size_of::<IO_REMOVE_LOCK>() as ULONG)
}

// PAGED_CODE() asserts IRQL < DISPATCH_LEVEL in checked builds and is empty otherwise.
#[macro_export] macro_rules! PAGED_CODE { () => {{}}; }
// NT_VERIFY(exp) is `((exp) ? TRUE : FALSE)` in a free build: the expression is evaluated.
#[macro_export] macro_rules! NT_VERIFY { ($e:expr $(,)?) => { ($e) }; }
// ntbasedef.h: UNREACHABLE is `__builtin_unreachable()`, so reaching it is UB in C too.
#[macro_export] macro_rules! UNREACHABLE {
    () => { core::hint::unreachable_unchecked() }; // nolint: assert-to-ub (__builtin_unreachable)
}
pub use crate::{NT_VERIFY, PAGED_CODE, UNREACHABLE};

// HAL port/register I/O (hal.dll exports on i386/arm64, inline on amd64). By name, not by
// glob: an i386 island declares some of these as externs too, and two globs naming one item
// are ambiguous (E0659, e1000's WRITE_PORT_ULONG); an explicit import beats any glob.
pub use ntkrnl_sys::portio::{
    READ_PORT_UCHAR, READ_PORT_USHORT, READ_PORT_ULONG, READ_PORT_BUFFER_UCHAR,
    READ_PORT_BUFFER_USHORT, READ_PORT_BUFFER_ULONG, WRITE_PORT_UCHAR, WRITE_PORT_USHORT,
    WRITE_PORT_ULONG, WRITE_PORT_BUFFER_UCHAR, WRITE_PORT_BUFFER_USHORT,
    WRITE_PORT_BUFFER_ULONG, READ_REGISTER_UCHAR, READ_REGISTER_USHORT, READ_REGISTER_ULONG,
    READ_REGISTER_BUFFER_UCHAR, READ_REGISTER_BUFFER_USHORT, READ_REGISTER_BUFFER_ULONG,
    WRITE_REGISTER_UCHAR, WRITE_REGISTER_USHORT, WRITE_REGISTER_ULONG,
    WRITE_REGISTER_BUFFER_UCHAR, WRITE_REGISTER_BUFFER_USHORT, WRITE_REGISTER_BUFFER_ULONG,
};
// C's TRUE/FALSE are ints; in kernel code they land in BOOLEAN (UCHAR) far more than BOOL.
pub const TRUE: BOOLEAN = 1;
pub const FALSE: BOOLEAN = 0;

// C's min()/max() macros (`((a) < (b) ? (a) : (b))`): both operands already share a type in
// a translation that compiles, and the C evaluates the winner twice, which no caller here
// relies on.
#[inline]
pub fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}
#[inline]
pub fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const ACPI_ENUM_CHILDREN_INPUT_BUFFER_SIGNATURE: u32 = 0x48696541; // clang, portacpi.cpp
pub const ACPI_ENUM_CHILDREN_OUTPUT_BUFFER_SIGNATURE: u32 = 0x47696541; // clang, portacpi.cpp
pub const ACPI_EVAL_INPUT_BUFFER_COMPLEX_SIGNATURE_EX: u32 = 0x46696541; // clang, portacpi.cpp
pub const BANDWIDTH_RETRY_DELAY_MS: u32 = 0x3E8; // clang, devhcd.cpp
pub const BCD_USB_25: u32 = 0x250; // clang, devconfig.cpp
pub const CLIENT_INTERVAL_CAP: u32 = 6; // clang, devconfig.cpp
pub const COMPANION_LENGTH: u32 = 6; // clang, devconfig.cpp
pub const DESC_CLASS_MISCELLANEOUS: u32 = 0xEF; // clang, devdesc.cpp
pub const DESC_FIRST_READ_KEEP: u32 = 8; // clang, devdesc.cpp
pub const DESC_MODE_CONFIGURED: u32 = 3; // clang, devdesc.cpp
pub const DESC_PROTOCOL_IAD: u32 = 1; // clang, devdesc.cpp
pub const DESC_PROTOCOL_UAS: u32 = 0x62; // clang, devdesc.cpp
pub const DESC_SLOW_ENUM_PRODUCT: u32 = 0x5200; // clang, devdesc.cpp
pub const DESC_SLOW_ENUM_VENDOR: u32 = 0x13FE; // clang, devdesc.cpp
pub const DESC_SUBCLASS_COMMON: u32 = 2; // clang, devdesc.cpp
pub const DESC_SUBCLASS_SCSI: u32 = 6; // clang, devdesc.cpp
pub const DEVICE_DEFAULT_LANGUAGE: u32 = 0x409; // clang, hubchild.cpp
pub const DEVICE_DUPLICATE_POLL_TIME: u32 = 0x1F4; // clang, hubchild.cpp
pub const DEVICE_DUPLICATE_RETRY_LIMIT: u32 = 0xA; // clang, devmisc.cpp
pub const DEVICE_ENUM_RETRY_LIMIT: u32 = 3; // clang, devmisc.cpp
pub const DEVICE_ENUM_RETRY_TIME: u32 = 0x1F4; // clang, hubchild.cpp
pub const DEVICE_FAST_RESET_WINDOW: i64 = 0x989680; // clang, devmisc.cpp
pub const DEVICE_POST_ADDRESS_TIME: u32 = 0xA; // clang, hubchild.cpp
pub const DEVICE_POST_RESET_TIME_20: u32 = 0x20; // clang, hubchild.cpp
pub const DEVICE_POST_RESET_TIME_30: u32 = 0xF; // clang, hubchild.cpp
pub const DEVICE_POST_RESET_TIME_LONG: u32 = 0x64; // clang, hubchild.cpp
pub const DROM_ENTRY_ADAPTER: u32 = 0x80; // clang, hubdrom.cpp
pub const DROM_ENTRY_HEADER: u32 = 2; // clang, hubdrom.cpp
pub const DROM_ENTRY_TYPE_IDENTITY: u32 = 9; // clang, hubdrom.cpp
pub const DROM_ENTRY_TYPE_MASK: u32 = 0x3F; // clang, hubdrom.cpp
pub const DROM_FIRST_ENTRY: u32 = 0x16; // clang, hubdrom.cpp
pub const DROM_IDENTITY_BCD: u32 = 8; // clang, hubdrom.cpp
pub const DROM_IDENTITY_LENGTH: u32 = 0xF; // clang, hubdrom.cpp
pub const DROM_IDENTITY_PRODUCT: u32 = 6; // clang, hubdrom.cpp
pub const DROM_IDENTITY_REVISION: u32 = 0xE; // clang, hubdrom.cpp
pub const DROM_IDENTITY_VENDOR: u32 = 4; // clang, hubdrom.cpp
pub const DROM_LENGTH_MASK: u32 = 0xFFF; // clang, hubdrom.cpp
pub const DROM_LENGTH_OFFSET: u32 = 0xE; // clang, hubdrom.cpp
pub const DROM_VERSION_OFFSET: u32 = 0xD; // clang, hubdrom.cpp
pub const EP0_PACKET_HIGH_FULL: u32 = 0x40; // clang, devhcd.cpp
pub const EP0_PACKET_LOW: u32 = 8; // clang, devhcd.cpp
pub const EP0_PACKET_SUPER: u32 = 0x200; // clang, devhcd.cpp
pub const HUB_30_MAX_STATUS_PACKET: u32 = 2; // clang, upstream.cpp
pub const HUB_ACPI_METHOD_SUFFIX: u32 = 6; // clang, portacpi.cpp
pub const HUB_ACPI_RESULT_BYTES: u32 = 0x414; // clang, portacpi.cpp
pub const HUB_BOOT_REGISTRATION_VERSION: u32 = 1; // clang, bootdev.cpp
pub const HUB_BUS_POWERED_PORT_POWER: u32 = 0x64; // clang, hubioctl.cpp
pub const HUB_CLASS_CODE: u32 = 9; // clang, upstream.cpp
pub const HUB_D3COLD_RECONNECT_DEFAULT: u32 = 0x3E8; // clang, hubregistry.cpp
pub const HUB_DEFAULT_IDLE_TIMEOUT: u32 = 0x32; // clang, fdo.cpp
pub const HUB_DEFAULT_LANGUAGE: u32 = 0x409; // clang, hubid.cpp
pub const HUB_DESCRIPTOR_RETRY_TIME: u32 = 0x64; // clang, fdo.cpp
pub const HUB_DEVICE_CHARACTERISTICS_SIZE: u32 = 0x18; // clang, childpdo.cpp
pub const HUB_DSD_ENTRY_MIN_BYTES: u32 = 0x10; // clang, portacpi.cpp
pub const HUB_DSM_DISABLE_U2: u32 = 5; // clang, portacpi.cpp
pub const HUB_DSM_INPUT_BYTES: u32 = 0x138; // clang, portacpi.cpp
pub const HUB_DSM_INTERCONNECT_TYPE: u32 = 2; // clang, portacpi.cpp
pub const HUB_DSM_REVISION: u32 = 0; // clang, portacpi.cpp
pub const HUB_DUAL_ROLE_FUNCTIONS: u32 = 0xE; // clang, hubregistry.cpp
pub const HUB_DUAL_ROLE_IP_OVER_USB: u32 = 4; // clang, hubregistry.cpp
pub const HUB_DUAL_ROLE_MTP: u32 = 2; // clang, hubregistry.cpp
pub const HUB_DUAL_ROLE_UCM_PRESENT: u32 = 0x80000000; // clang, hubregistry.cpp
pub const HUB_DUAL_ROLE_VIDEO: u32 = 8; // clang, hubregistry.cpp
pub const HUB_FORWARD_PROGRESS_CONTROL: u32 = 0x1000; // clang, ucxlink.cpp
pub const HUB_INSTANCE_ID_CHARS: u32 = 0x1C; // clang, hubid.cpp
pub const HUB_INTERFACE_CLASS: u32 = 9; // clang, ucxlink.cpp
pub const HUB_IOCTL_GET_DEVICE_CHARACTERISTICS: u32 = 0x220480; // clang, childpdo.cpp
pub const HUB_IOCTL_GET_TIME_SYNC: u32 = 0x220478; // clang, childpdo.cpp
pub const HUB_IOCTL_GET_TRANSPORT_CHARACTERISTICS: u32 = 0x220464; // clang, childpdo.cpp
pub const HUB_IOCTL_MEDIA_SERIAL_NUMBER: u32 = 0x2D0C10; // clang, childpdo.cpp
pub const HUB_IOCTL_NOTIFY_TRANSPORT_CHANGE: u32 = 0x22046C; // clang, childpdo.cpp
pub const HUB_IOCTL_REGISTER_TRANSPORT_CHANGE: u32 = 0x220468; // clang, childpdo.cpp
pub const HUB_IOCTL_START_TIME_SYNC: u32 = 0x220474; // clang, childpdo.cpp
pub const HUB_IOCTL_STOP_TIME_SYNC: u32 = 0x22047C; // clang, childpdo.cpp
pub const HUB_IOCTL_UNREGISTER_TRANSPORT_CHANGE: u32 = 0x220470; // clang, childpdo.cpp
pub const HUB_IO_ATTRIBUTES_SIZE: u32 = 0xC; // clang, hubioctl.cpp
pub const HUB_IO_CONNECTION_SIZE: i32 = 0x23; // clang, hubioctl.cpp
pub const HUB_IO_CONNECTION_V2_SIZE: u32 = 0x10; // clang, hubioctl.cpp
pub const HUB_IO_CONNECTOR_SIZE: u32 = 0x12; // clang, hubioctl.cpp
pub const HUB_IO_CYCLE_SIZE: u32 = 8; // clang, hubioctl.cpp
pub const HUB_IO_DESCRIPTOR_HEADER: i32 = 0xC; // clang, hubioctl.cpp
pub const HUB_IO_HUB_INFO_EX_SIZE: u32 = 0x4D; // clang, hubioctl.cpp
pub const HUB_IO_NAME_HEADER: i32 = 8; // clang, hubioctl.cpp
pub const HUB_IO_NAME_SIZE: u32 = 0xA; // clang, hubioctl.cpp
pub const HUB_IO_NODE_INFO_SIZE: u32 = 0x4C; // clang, hubioctl.cpp
pub const HUB_LANGID_US_ENGLISH: u32 = 0x409; // clang, hubioctl.cpp
pub const HUB_LOCATION_TEXT_BYTES: u32 = 0x2A; // clang, hubid.cpp
pub const HUB_LPM_POLICY_LINK_BITS: u32 = 0x3F; // clang, childpdo.cpp
pub const HUB_MAILBOX_READ_REQUEST: u32 = 0x40; // clang, hubdrom.cpp
pub const HUB_MAILBOX_READ_TYPE: u32 = 0xC0; // clang, hubdrom.cpp
pub const HUB_MAILBOX_SPACE: u32 = 0x400; // clang, hubdrom.cpp
pub const HUB_MAILBOX_WRITE_REQUEST: u32 = 0x41; // clang, hubdrom.cpp
pub const HUB_MAILBOX_WRITE_TYPE: u32 = 0x40; // clang, hubdrom.cpp
pub const HUB_MSG_HUB_RESET_FAILED: u32 = 0x40020003; // clang, fdo.cpp
pub const HUB_MSG_SET_ADDRESS_FAILED: u32 = 0x40010001; // clang, devhcd.cpp
pub const HUB_MSOS20_MAX_DEPTH: u32 = 8; // clang, desccheck.cpp
pub const HUB_MSOS20_NEWEST_VERSION: u32 = 0xA000010; // clang, desccheck.cpp
pub const HUB_MSOS20_SET_INDEX: u32 = 7; // clang, childpdo.cpp
pub const HUB_MSOS20_TYPE_CCGP: u32 = 7; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_COMPATIBLE_ID: u32 = 3; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_CONFIG_SUBSET: u32 = 1; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_FUNCTION_SUBSET: u32 = 2; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_MODEL_ID: u32 = 6; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_REGISTRY: u32 = 4; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_RESUME_TIME: u32 = 5; // clang, desccheck.cpp
pub const HUB_MSOS20_TYPE_SET_HEADER: u32 = 0; // clang, desccheck.cpp
pub const HUB_OVERCURRENT_TIME: u32 = 0x1F4; // clang, fdo.cpp
pub const HUB_PDO_DRIVER_WAIT_TIME: u32 = 0x2710; // clang, childpdo.cpp
pub const HUB_PLD_BYTES: u32 = 0x10; // clang, portacpi.cpp
pub const HUB_PORT_RESUME_WAIT_MS: u32 = 0x1F4; // clang, hubport.cpp
pub const HUB_PROTOCOL_ANY: i32 = 0xFFFFFFFF_u32 as i32; // clang, upstream.cpp
pub const HUB_PROTOCOL_MULTI_TT: u32 = 2; // clang, ucxlink.cpp
pub const HUB_PROTOCOL_SINGLE_TT: u32 = 1; // clang, upstream.cpp
pub const HUB_PROTOCOL_USB20: u32 = 0x200; // clang, portconn.cpp
pub const HUB_PROTOCOL_USB30: u32 = 0x300; // clang, portconn.cpp
pub const HUB_RECOVERY_LIMIT: u32 = 0xA; // clang, fdo.cpp
pub const HUB_RECOVERY_WINDOW: i64 = 0x23C34600; // clang, fdo.cpp
pub const HUB_RESET_LIMIT: u32 = 3; // clang, fdo.cpp
pub const HUB_RESET_RETRY_TIME: u32 = 0x1F4; // clang, fdo.cpp
pub const HUB_ROOT_MAX_PORT_POWER: u32 = 0x1F4; // clang, fdo.cpp
pub const HUB_ROOT_PORT_MAX_SPEEDS: u32 = 0x30; // clang, ucxlink.cpp
pub const HUB_ROOT_RESUME_SIGNAL_MS: u32 = 0x14; // clang, devhcd.cpp
pub const HUB_SERIAL_PREFIX_BYTES: u32 = 0xC; // clang, hubid.cpp
pub const HUB_STAMPED_HANDLE_OFFSET: u32 = 4; // clang, childpdo.cpp
pub const HUB_START_FAIL_MAX: u32 = 0x1000; // clang, childpdo.cpp
pub const HUB_TAG_DEVICE: u32 = 0x64334855; // clang, childpdo.cpp
pub const HUB_TAG_DRIVER: u32 = 0x77334855; // clang, entry.cpp
pub const HUB_TAG_HUB: u32 = 0x68334855; // clang, devdesc.cpp
pub const HUB_TAG_PORT: u32 = 0x70334855; // clang, portacpi.cpp
pub const HUB_UPC_ELEMENTS: u32 = 4; // clang, portacpi.cpp
pub const HUB_UPC_TYPE_C_NO_SWITCH: u32 = 0xA; // clang, hubioctl.cpp
pub const HUB_UPC_TYPE_C_SWITCH: u32 = 9; // clang, hubioctl.cpp
pub const HUB_UPC_TYPE_C_USB2: u32 = 8; // clang, hubioctl.cpp
pub const HUB_URB_FUNCTION_FAST_PATH_1: u32 = 0x39; // clang, childpdo.cpp
pub const HUB_URB_FUNCTION_FAST_PATH_2: u32 = 0x3A; // clang, childpdo.cpp
pub const HUB_URB_FUNCTION_LAST: u32 = 0x3C; // clang, childpdo.cpp
pub const HUB_URB_FUNCTION_SELECT_LIKE: u32 = 0x3B; // clang, childpdo.cpp
pub const HUB_USB4_DVSEC_NAME_CHARS: u32 = 0x14; // clang, hubtunnel.cpp
pub const HUB_USB4_FIELD_SEPARATOR: wchar_t = 0x5E; // clang, hubtunnel.cpp
pub const HUB_USB4_HOST_INDEX_MASK: u32 = 7; // clang, hubtunnel.cpp
pub const HUB_USB4_LINK_CHARS: u32 = 0x100; // clang, hubtunnel.cpp
pub const HUB_USB4_MAPPING_EXTRA_BYTES: u32 = 0xE; // clang, hubtunnel.cpp
pub const HUB_USB4_NO_HOST: u32 = 7; // clang, hubtunnel.cpp
pub const HUB_USB4_OPEN_NAME_CHARS: u32 = 0x100; // clang, hubtunnel.cpp
pub const HUB_USB4_REFERENCE_CHARS: u32 = 0x100; // clang, hubtunnel.cpp
pub const HUB_USB4_REFERENCE_PREFIX_CHARS: u32 = 0x14; // clang, hubtunnel.cpp
pub const HUB_USER_PORT_STATUS_OFFSET: u32 = 4; // clang, hubreq.cpp
pub const HUB_USER_PORT_STATUS_SIZE: u32 = 8; // clang, hubreq.cpp
pub const HUB_VALIDATION_DUPLICATE_SERIAL: u32 = 0xEA; // clang, devmisc.cpp
pub const HUB_WMI_MIN_ACQUIRE_SIZE: u32 = 0xA; // clang, hubwmi.cpp
pub const INTERRUPT_USAGE_PERIODIC: u32 = 0; // clang, devlpm.cpp
pub const IOCTL_ACPI_ENUM_CHILDREN: u32 = 0x32C020; // clang, portacpi.cpp
pub const IOCTL_ACPI_EVAL_METHOD_EX: u32 = 0x32C018; // clang, portacpi.cpp
pub const IOCTL_INTERNAL_USB_CYCLE_PORT: u32 = 0x22001F; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_ENABLE_PORT: u32 = 0x220017; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_FAIL_GET_STATUS_FROM_DEVICE: u32 = 0x220463; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_BUS_INFO: u32 = 0x220420; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_CONTROLLER_NAME: u32 = 0x220424; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_DEVICE_CONFIG_INFO: u32 = 0x22044F; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_DEVICE_HANDLE: u32 = 0x220433; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_DEVICE_HANDLE_EX: u32 = 0x220437; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_HUB_COUNT: u32 = 0x22001B; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_HUB_NAME: u32 = 0x220020; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_PARENT_HUB_INFO: u32 = 0x22042C; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_PORT_STATUS: u32 = 0x220013; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_ROOTHUB_PDO: u32 = 0x22000F; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_TOPOLOGY_ADDRESS: u32 = 0x22043F; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_GET_TT_DEVICE_HANDLE: u32 = 0x22043B; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_NOTIFY_IDLE_READY: u32 = 0x220443; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_RECORD_FAILURE: u32 = 0x22002B; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_REGISTER_COMPOSITE_DEVICE: u32 = 0x490003; // clang, childpdo.cpp
pub const IOCTL_INTERNAL_USB_SUBMIT_IDLE_NOTIFICATION: u32 = 0x220027; // clang, childpdo.cpp
pub const IOCTL_UCXHUB_FREE_DUMP_DATA: u32 = 0x491408; // clang, childpdo.cpp
pub const IOCTL_UCXHUB_GET_DUMP_DATA: u32 = 0x491404; // clang, childpdo.cpp
pub const IOCTL_UCXHUB_GET_HUB_INFO: u32 = 0x491043; // clang, childpdo.cpp
pub const IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION: u32 = 0x220410; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_HUB_CAPABILITIES: u32 = 0x22043C; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_HUB_CAPABILITIES_EX: u32 = 0x220450; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_HUB_INFORMATION_EX: u32 = 0x220454; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_CONNECTION_ATTRIBUTES: u32 = 0x220440; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_CONNECTION_DRIVERKEY_NAME: u32 = 0x220420; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_CONNECTION_INFORMATION: u32 = 0x22040C; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX: u32 = 0x220448; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX_V2: u32 = 0x22045C; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_CONNECTION_NAME: u32 = 0x220414; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_NODE_INFORMATION: u32 = 0x220408; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_PORT_CONNECTOR_PROPERTIES: u32 = 0x220458; // clang, hubioctl.cpp
pub const IOCTL_USB_GET_PORT_STATUS: u32 = 0x220010; // clang, hubioctl.cpp
pub const IOCTL_USB_HUB_CYCLE_PORT: u32 = 0x220444; // clang, hubioctl.cpp
pub const IOCTL_USB_RESET_HUB: u32 = 0x22044C; // clang, hubioctl.cpp
pub const KSE_DONT_SKIP_MS_OS: u32 = 1; // clang, hubregistry.cpp
pub const KSE_KEEP_ON_SOFT_REMOVE: u32 = 3; // clang, hubregistry.cpp
pub const KSE_LPM_OFF_DOWNSTREAM: u32 = 0x1A; // clang, hubregistry.cpp
pub const KSE_LPM_OFF_FOR_CHAINED_HUBS: u32 = 0x10; // clang, hubregistry.cpp
pub const KSE_NO_U2_FOR_TUNNELED_DEVICES: u32 = 0x30; // clang, hubregistry.cpp
pub const KSE_POLLING_TO_COMPLIANCE: u32 = 0x23; // clang, hubregistry.cpp
pub const KSE_SKIP_MS_OS: u32 = 0; // clang, hubregistry.cpp
pub const LATENCY_TIMEOUT_FACTOR: u32 = 5; // clang, devlpm.cpp
pub const LPM20_DEFAULT_BESL: u32 = 4; // clang, devhcd.cpp
pub const MAX_PACKET_FORWARD_NS: u32 = 0x834; // clang, devlpm.cpp
pub const MICROFRAME_US: u32 = 0x7D; // clang, devlpm.cpp
pub const MIN_LINK_SPEED_BPS: u64 = 0x2FAF080; // clang, devlpm.cpp
pub const MSOS20_TYPE_REGISTRY_PROPERTY: u32 = 4; // clang, hubmsos.cpp
pub const MSOS_CUSTOM_PROPERTY_FIXED: u32 = 0xE; // clang, hubmsos.cpp
pub const MSOS_EXT_PROPERTIES_INDEX: u32 = 5; // clang, hubmsos.cpp
pub const MSOS_EXT_PROPERTIES_MAX: u32 = 0x1000; // clang, hubmsos.cpp
pub const MSOS_EXT_PROPERTIES_VERSION: u32 = 0x100; // clang, hubmsos.cpp
pub const MSOS_FLAG_CONTAINER_ID: u32 = 2; // clang, hubmsos.cpp
pub const NO_PING_FIRST_PERCENT: u32 = 0xA; // clang, devlpm.cpp
pub const NO_PING_LAST_PERCENT: u32 = 0xA0; // clang, devlpm.cpp
pub const PING_RESPONSE_NS: u32 = 0x190; // clang, devlpm.cpp
pub const PORT_DEBOUNCE_TIME: u32 = 0x64; // clang, hubport.cpp
pub const PORT_OVERCURRENT_TIME: u32 = 0x1F4; // clang, hubport.cpp
pub const PORT_OVER_CURRENT_LIMIT: u32 = 5; // clang, portxfer.cpp
pub const PORT_OVER_CURRENT_WINDOW: i64 = 0x1C9C380; // clang, portxfer.cpp
pub const PORT_POWER_ON_TIME: u32 = 0x12C; // clang, hubport.cpp
pub const PORT_POWER_ON_TIME_ROOT: u32 = 0x64; // clang, hubport.cpp
pub const PORT_RECONNECT_TIME: u32 = 0x3E8; // clang, hubport.cpp
pub const PORT_RECONNECT_TIME_BOOT: u32 = 0x7D0; // clang, hubport.cpp
pub const PORT_RESET_POLL_TIME: u32 = 0x1F4; // clang, hubport.cpp
pub const PORT_RESET_TIME: u32 = 0xBB8; // clang, hubport.cpp
pub const PORT_RESUME_RECOVERY_TIME: u32 = 0xA; // clang, hubport.cpp
pub const PORT_SUPERSPEED_DISABLE_TIME: u32 = 0x1388; // clang, hubport.cpp
pub const PSM_CRIT: u32 = 4; // clang, portsm_frames.cpp
pub const PSM_PASSIVE: u32 = 2; // clang, portsm_frames.cpp
pub const PSM_YIELDS: u32 = 8; // clang, portsm_frames.cpp
pub const PS_HIGH_SPEED: u32 = 0x400; // clang, devmisc.cpp
pub const PS_LOW_SPEED: u32 = 0x200; // clang, devmisc.cpp
pub const SSP_COMPANION_LENGTH: u32 = 8; // clang, devconfig.cpp
pub const STATUS_CANCELLED: i32 = 0xC0000120_u32 as i32; // clang, childpdo.cpp
pub const STATUS_DEVICE_NOT_CONNECTED: i32 = 0xC000009D_u32 as i32; // clang, childpdo.cpp
pub const STATUS_INSUFFICIENT_RESOURCES: i32 = 0xC000009A_u32 as i32; // clang, childpdo.cpp
pub const STATUS_NOT_SUPPORTED: i32 = 0xC00000BB_u32 as i32; // clang, bootdev.cpp
pub const STATUS_NO_SUCH_DEVICE: i32 = 0xC000000E_u32 as i32; // clang, bootdev.cpp
pub const STATUS_SUCCESS: i32 = 0; // clang, bootdev.cpp
pub const TIMEOUT_ACCEPT_ONLY: u32 = 0xFF; // clang, devlpm.cpp
pub const TIMEOUT_DISABLED: u32 = 0; // clang, devlpm.cpp
pub const TIMEOUT_SHORTEST: u32 = 1; // clang, devlpm.cpp
pub const TP_DELAY_5GBPS_NS: u32 = 0x28; // clang, devlpm.cpp
pub const TP_SYMBOL_NS_SCALE: u64 = 0x2E90EDD000; // clang, devlpm.cpp
pub const U1_TIMEOUT_LONGEST: u32 = 0x7F; // clang, devlpm.cpp
pub const U2_TIMEOUT_LONGEST: u32 = 0xFE; // clang, devlpm.cpp
pub const U2_TIMEOUT_UNIT: u32 = 0x100; // clang, devlpm.cpp
pub const USB3_URB_RESERVED_RESOURCES: u32 = 0x10; // clang, hubreq.cpp
pub const USBD_STATUS_BAD_START_FRAME: i32 = 0xC0000A00_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_CANCELED: i32 = 0xC0010000_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_DEVICE_GONE: i32 = 0xC0007000_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_INSUFFICIENT_RESOURCES: i32 = 0xC0001000_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_INVALID_PARAMETER: i32 = 0x80000300_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_INVALID_PIPE_HANDLE: i32 = 0x80000600_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_INVALID_URB_FUNCTION: i32 = 0x80000200_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_NOT_SUPPORTED: i32 = 0xC0000E00_u32 as i32; // clang, childpdo.cpp
pub const USBD_STATUS_PORT_OPERATION_PENDING: i32 = 1; // clang, childpdo.cpp
pub const USBD_STATUS_SUCCESS: i32 = 0; // clang, childpdo.cpp
pub const WDF_REMOVE_LOCK_OPTION_ACQUIRE_FOR_IO: _WDF_REMOVE_LOCK_OPTIONS_FLAGS = 1; // clang, childpdo.cpp
pub const WDF_REQUEST_SEND_OPTION_SEND_AND_FORGET: _WDF_REQUEST_SEND_OPTIONS_FLAGS = 8; // clang, hubioctl.cpp
pub const XFER_CLASS_FROM_PORT: u32 = 0xA3; // clang, devreq.cpp
pub const XFER_EXT_PROPERTIES_HEADER: u32 = 0xA; // clang, devreq.cpp
pub const XFER_FUNCTION_SUSPEND_WAKE: u32 = 0x300; // clang, devreq.cpp
pub const XFER_HEADER_READ: u32 = 0xFF; // clang, devreq.cpp
pub const XFER_LOW_POWER_PORT: u32 = 0x64; // clang, devreq.cpp
pub const XFER_SERIAL_LANGUAGE: u32 = 0x409; // clang, devreq.cpp
pub const XFER_STD_FROM_DEVICE: u32 = 0x80; // clang, devreq.cpp
pub const XFER_STD_TO_DEVICE: u32 = 0; // clang, devreq.cpp
pub const XFER_STD_TO_ENDPOINT: u32 = 2; // clang, devreq.cpp
pub const XFER_STD_TO_INTERFACE: u32 = 1; // clang, devreq.cpp
pub const XFER_TYPE_STANDARD: u32 = 0; // clang, devreq.cpp
pub const XFER_TYPE_VENDOR: u32 = 2; // clang, devreq.cpp
pub const XFER_VENDOR_FROM_DEVICE: u32 = 0xC0; // clang, devreq.cpp
pub const XFER_VENDOR_FROM_INTERFACE: u32 = 0xC1; // clang, devreq.cpp
pub const XFER_VENDOR_TO_DEVICE: u32 = 0x40; // clang, devreq.cpp
// ==== end port facts ====

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::usbhub3::cpp_classes::*;
pub use crate::usbhub3::cpp_classes::{BootDiscards, BosWalk, BosWalk__delete, BosWalk__make_0, BosWalk__new_0, BosWalk__new_in_0, BosWalk__zeroed, ConfigLpmDiscards, ConfigWalk, ConfigWalk__delete, ConfigWalk__make_0, ConfigWalk__new_0, ConfigWalk__new_in_0, ConfigWalk__zeroed, D3_PENDING, D3_PENDING_D3PendingHubReset, D3_PENDING_D3PendingOverCurrent, D3_PENDING_D3PendingOverCurrentCleared, D3_PENDING_D3PendingReattach, D3_PENDING_D3PendingStop, DSM_ACTION, DSM_NEXT, DSM_THEN, DeleteDiscards, DetachedEventDiscards, DeviceMachine, DeviceMachine__AddressingAgain, DeviceMachine__AddressingInEnum, DeviceMachine__AtAddressZero, DeviceMachine__AtAddressZeroAgain, DeviceMachine__AwaitingAttach, DeviceMachine__AwaitingDelete, DeviceMachine__AwaitingDetachOrRemove, DeviceMachine__AwaitingMsOsInstall, DeviceMachine__AwaitingPort, DeviceMachine__AwaitingPortYielding, DeviceMachine__AwaitingPowerUpAfterWake, DeviceMachine__AwaitingPowerUpForReset, DeviceMachine__AwaitingRemove, DeviceMachine__BootDeviceAwaitingReset, DeviceMachine__BootDeviceDetached, DeviceMachine__BootDeviceDetachedContextGone, DeviceMachine__BootDeviceEvents, DeviceMachine__BootDeviceResetPending, DeviceMachine__BootDeviceSuspended, DeviceMachine__BootDeviceSuspending, DeviceMachine__BugChecking, DeviceMachine__CancelingClaimAgain, DeviceMachine__CancelingClaimForHub, DeviceMachine__CancelingTransfer, DeviceMachine__ClaimingAddressZero, DeviceMachine__ClaimingAddressZeroAgain, DeviceMachine__CollectingDescriptors, DeviceMachine__Configured, DeviceMachine__ConfiguredHubSuspended, DeviceMachine__ConfiguredNotStarted, DeviceMachine__ConfiguredOn, DeviceMachine__Configuring, DeviceMachine__Delaying, DeviceMachine__DetachedEvents, DeviceMachine__DetachedMissing, DeviceMachine__DetachedReported, DeviceMachine__DetachedReportedConfigured, DeviceMachine__DeviceSuspended, DeviceMachine__DisablingDevice, DeviceMachine__DisablingEndpoints, DeviceMachine__DisablingPort, DeviceMachine__DisablingSuperSpeed, DeviceMachine__EnablingDevice, DeviceMachine__Ending, DeviceMachine__Enumerating, DeviceMachine__EventInfo, DeviceMachine__FailedDevice, DeviceMachine__FailedDeviceEvents, DeviceMachine__FailedDeviceGone, DeviceMachine__FailedHubSuspended, DeviceMachine__ForwardingStreams, DeviceMachine__HubSuspended, DeviceMachine__HubSuspendedPortOff, DeviceMachine__IgnoringHub, DeviceMachine__IoctlAfterDetach, DeviceMachine__LinkPowerAgain, DeviceMachine__LinkPowerInEnum, DeviceMachine__NotifyingReset, DeviceMachine__OffAfterD3Cold, DeviceMachine__ParkedForHubAgain, DeviceMachine__ParkedForHubInEnum, DeviceMachine__ParkedPortOff, DeviceMachine__ParkedPortOn, DeviceMachine__PassiveStep, DeviceMachine__PortOffEvents, DeviceMachine__PortOnEvents, DeviceMachine__PreparingHibernation, DeviceMachine__ProgrammingEndpoints, DeviceMachine__ReadingBos, DeviceMachine__ReadingConfigDescriptor, DeviceMachine__ReadingDescriptors, DeviceMachine__ReadingDeviceDescriptor, DeviceMachine__ReadingDeviceText, DeviceMachine__ReadingFirstDescriptor, DeviceMachine__ReadingLanguages, DeviceMachine__ReadingMsOs, DeviceMachine__ReadingProductName, DeviceMachine__ReadingQualifier, DeviceMachine__Reenumerating, DeviceMachine__ReenumeratingForHubStart, DeviceMachine__ReenumeratingForPower, DeviceMachine__RemainingDescriptors, DeviceMachine__RemovedPortOff, DeviceMachine__RemovedPortOn, DeviceMachine__ReportingToPnp, DeviceMachine__ReportingUnknown, DeviceMachine__Requesting, DeviceMachine__RequestingCritical, DeviceMachine__RequestingCriticalPassive, DeviceMachine__RequestingYielding, DeviceMachine__ResettingPort, DeviceMachine__ResettingSuperSpeed, DeviceMachine__ResumingPort, DeviceMachine__SettingAddress, DeviceMachine__SettingInterface, DeviceMachine__SettingPdCharging, DeviceMachine__SettingU2Timeout, DeviceMachine__SmCompletionsFirst, DeviceMachine__SmTimerEventId, DeviceMachine__Starting, DeviceMachine__Stopped, DeviceMachine__StoppedAddressed, DeviceMachine__StoppedEnumeratedHubSuspended, DeviceMachine__StoppedHubSuspended, DeviceMachine__StoppedReady, DeviceMachine__SuspendedConfigured, DeviceMachine__SuspendedHubSuspended, DeviceMachine__SuspendedUnconfigured, DeviceMachine__SuspendingConfigured, DeviceMachine__SuspendingPort, DeviceMachine__SuspendingUnconfigured, DeviceMachine__TimerAfterDetach, DeviceMachine__UnconfiguredHubSuspended, DeviceMachine__UnconfiguredOn, DeviceMachine__UpdatingDefaultEndpoint, DeviceMachine__UpdatingDevice, DeviceMachine__UpdatingLinkPower, DeviceMachine__WaitingForController, DeviceMachine__delete, DeviceMachine__make_0, DeviceMachine__new_0, DeviceMachine__new_in_0, DeviceMachine__zeroed, DisconnectedDrops, DrainDrops, DrainEmptyDrops20, DrainEmptyDrops30, DromPhase, DromPhase_Full, DromPhase_Header, FrameGoneOnly, FrameRemovedOnly, Gate, Gate_Always, Gate_Cap20, Gate_CapSs, Gate_CapSsp, Gate_Legacy, Gate_LogOnly, Gate_NewRule, Gate_Reserved, Gate_Versioned, Gate_Warning, GoneOnly, HubAcpiPld__delete, HubAcpiPld__make_0, HubAcpiPld__new_0, HubAcpiPld__new_in_0, HubAcpiPld__zeroed, HubAcpiUpc__delete, HubAcpiUpc__make_0, HubAcpiUpc__new_0, HubAcpiUpc__new_in_0, HubAcpiUpc__zeroed, HubAltSettingFilter__Entries, HubAltSettingFilter__Entries__delete, HubAltSettingFilter__Entries__make_0, HubAltSettingFilter__Entries__new_0, HubAltSettingFilter__Entries__new_in_0, HubAltSettingFilter__Entries__zeroed, HubAltSettingFilter__delete, HubAltSettingFilter__make_0, HubAltSettingFilter__new_0, HubAltSettingFilter__new_in_0, HubAltSettingFilter__zeroed, HubBillboardHeader, HubBillboardHeader__delete, HubBillboardHeader__make_0, HubBillboardHeader__new_0, HubBillboardHeader__new_in_0, HubBillboardHeader__zeroed, HubBillboardId, HubBillboardInfo__delete, HubBillboardInfo__make_0, HubBillboardInfo__new_0, HubBillboardInfo__new_in_0, HubBillboardInfo__zeroed, HubBillboardMode, HubBillboardMode__delete, HubBillboardMode__make_0, HubBillboardMode__new_0, HubBillboardMode__new_in_0, HubBillboardMode__zeroed, HubBootRegistration, HubBootRegistration__delete, HubBootRegistration__make_0, HubBootRegistration__new_0, HubBootRegistration__new_in_0, HubBootRegistration__zeroed, HubBosInfo__delete, HubBosInfo__make_0, HubBosInfo__new_0, HubBosInfo__new_in_0, HubBosInfo__zeroed, HubCapFullSpeedCompatible, HubCapLowSpeedCompatible, HubChild, HubChild__delete, HubChild__m_Sel, HubChild__m_Sel__delete, HubChild__m_Sel__make_0, HubChild__m_Sel__new_0, HubChild__m_Sel__new_in_0, HubChild__m_Sel__zeroed, HubChild__make_0, HubChild__new_0, HubChild__new_in_0, HubChild__zeroed, HubClassUnknown, HubConfiguration__delete, HubConfiguration__make_0, HubConfiguration__new_0, HubConfiguration__new_in_0, HubConfiguration__zeroed, HubConnectorId__delete, HubConnectorId__make_0, HubConnectorId__new_0, HubConnectorId__new_in_0, HubConnectorId__zeroed, HubConnectorNode, HubConnectorNode__delete, HubConnectorNode__make_0, HubConnectorNode__new_0, HubConnectorNode__new_in_0, HubConnectorNode__zeroed, HubContainerIdNamespace, HubControlRequest, HubControlRequest__delete, HubControlRequest__make_0, HubControlRequest__new_0, HubControlRequest__new_in_0, HubControlRequest__zeroed, HubD3ColdSubkey, HubDescContext__delete, HubDescContext__make_0, HubDescContext__new_0, HubDescContext__new_in_0, HubDescContext__zeroed, HubDeviceErrata, HubDeviceErrataAfterSoftRemove, HubDeviceErrataBeforeSoftRemove, HubDeviceErrata__delete, HubDeviceErrata__make_0, HubDeviceErrata__new_0, HubDeviceErrata__new_in_0, HubDeviceErrata__zeroed, HubDriver, HubDriverState, HubDriverState__delete, HubDriverState__make_0, HubDriverState__new_0, HubDriverState__new_in_0, HubDriverState__zeroed, HubDsdPropertiesGuid, HubErrataGate, HubErrataGate_BehindExternalHub, HubErrataGate_None, HubErrataGate_NotHub, HubEventDiscards, HubFailureId, HubFailureId__delete, HubFailureId__make_0, HubFailureId__new_0, HubFailureId__new_in_0, HubFailureId__zeroed, HubFailureIds, HubFdo, HubFdo__delete, HubFdo__m_HubDescriptor__delete, HubFdo__m_HubDescriptor__make_0, HubFdo__m_HubDescriptor__new_0, HubFdo__m_HubDescriptor__new_in_0, HubFdo__m_HubDescriptor__zeroed, HubFdo__make_0, HubFdo__new_0, HubFdo__new_in_0, HubFdo__zeroed, HubGlobalCeipPath, HubGlobalPolicy, HubHubErrata, HubHubErrataFirst, HubHubErrataSecond, HubHubErrata__delete, HubHubErrata__make_0, HubHubErrata__new_0, HubHubErrata__new_in_0, HubHubErrata__zeroed, HubIdKind, HubIdKind_Compatible, HubIdKind_Container, HubIdKind_Device, HubIdKind_Hardware, HubIdSink, HubIdSink__delete, HubIdSink__make_0, HubIdSink__new_0, HubIdSink__new_in_0, HubIdSink__zeroed, HubIdStrings__delete, HubIdStrings__make_0, HubIdStrings__new_0, HubIdStrings__new_in_0, HubIdStrings__zeroed, HubIdText, HubIdText__delete, HubIdText__make_0, HubIdText__new_0, HubIdText__new_in_0, HubIdText__zeroed, HubInterface__delete, HubInterface__make_0, HubInterface__new_0, HubInterface__new_in_0, HubInterface__zeroed, HubInterruptRequest__delete, HubInterruptRequest__make_0, HubInterruptRequest__new_0, HubInterruptRequest__new_in_0, HubInterruptRequest__zeroed, HubKeyBillboardInfo, HubKeyDualRoleFeatures, HubKeyPciSerialNumber, HubKeyPciUsb4PortAttributes, HubKeyUsb4PortMappings, HubKeyUsb4TunnelState, HubLpmDeviceSettings, HubLpmHubSettings, HubLpmInfo__delete, HubLpmInfo__make_0, HubLpmInfo__new_0, HubLpmInfo__new_in_0, HubLpmInfo__zeroed, HubLpmPolicy, HubLpmSlot, HubLpmSlot_HubLpmPolicy, HubLpmSlot_HubLpmU1Enable, HubLpmSlot_HubLpmU1Timeout, HubLpmSlot_HubLpmU2Enable, HubLpmSlot_HubLpmU2Timeout, HubLpmU1Enable, HubLpmU1Timeout, HubLpmU2Enable, HubLpmU2Timeout, HubMachine, HubMachine__AckingHubChange, HubMachine__Asleep, HubMachine__AwaitingAddDevice, HubMachine__AwaitingD0, HubMachine__AwaitingDescriptorRetry, HubMachine__AwaitingInterruptEnable, HubMachine__AwaitingInterruptRefs, HubMachine__AwaitingOverCurrentTimer, HubMachine__AwaitingReleaseAfterFailure, HubMachine__AwaitingReleaseHardware, HubMachine__AwaitingResetRetry, HubMachine__AwaitingStop, HubMachine__AwaitingStopAfterSuspend, HubMachine__CancelingInterrupt, HubMachine__CheckingPowerLoss, HubMachine__CheckingRecoveryLimit, HubMachine__Configuring, HubMachine__Deleted, HubMachine__DevicesAcquiring, HubMachine__DevicesReleasing, HubMachine__Down, HubMachine__DrainingInterruptRefs, HubMachine__DromRead, HubMachine__DromReadingFirstStatus, HubMachine__DromReadingStatus, HubMachine__DromReadingWord, HubMachine__DromSendingCommand, HubMachine__DromWritingMetadata, HubMachine__EventInfo, HubMachine__FinishingConfiguration, HubMachine__Halted, HubMachine__HubResetting, HubMachine__Listening, HubMachine__LoggingReset, HubMachine__NotListening, HubMachine__PortsAcquiring, HubMachine__PortsReleasing, HubMachine__PortsResetting, HubMachine__ProgrammingHubDepth, HubMachine__QueryingErrata, HubMachine__QueryingParentInfo, HubMachine__ReadingConfigDescriptor, HubMachine__ReadingHubDescriptor, HubMachine__ReadingHubStatus, HubMachine__ReadingPortStatus, HubMachine__ReadingRootHub20Ports, HubMachine__ReadingRootHub30Ports, HubMachine__ReadingRootHubInfo, HubMachine__ReadingStandardStatus, HubMachine__Reconfiguring, HubMachine__ReconfiguringAfterReset, HubMachine__ReconfiguringAfterResume, HubMachine__RecycleSuspended, HubMachine__ReportingFailure, HubMachine__ResetDiscards, HubMachine__ResettingOnResume, HubMachine__ResettingPipe, HubMachine__SettingConfiguration, HubMachine__SmCompletionsFirst, HubMachine__Stopped, HubMachine__SurpriseRemoved, HubMachine__Suspended, HubMachine__SuspendedResetPending, HubMachine__Unconfigured, HubMachine__UpdatingController, HubMachine__delete, HubMachine__make_0, HubMachine__new_0, HubMachine__new_in_0, HubMachine__zeroed, HubMsOs20Ccgp__delete, HubMsOs20Ccgp__make_0, HubMsOs20Ccgp__new_0, HubMsOs20Ccgp__new_in_0, HubMsOs20Ccgp__zeroed, HubMsOs20Common__delete, HubMsOs20Common__make_0, HubMsOs20Common__new_0, HubMsOs20Common__new_in_0, HubMsOs20Common__zeroed, HubMsOs20CompatibleId__delete, HubMsOs20CompatibleId__make_0, HubMsOs20CompatibleId__new_0, HubMsOs20CompatibleId__new_in_0, HubMsOs20CompatibleId__zeroed, HubMsOs20Info__delete, HubMsOs20Info__make_0, HubMsOs20Info__new_0, HubMsOs20Info__new_in_0, HubMsOs20Info__zeroed, HubMsOs20ModelId__delete, HubMsOs20ModelId__make_0, HubMsOs20ModelId__new_0, HubMsOs20ModelId__new_in_0, HubMsOs20ModelId__zeroed, HubMsOs20PlatformUuid, HubMsOs20Registry__delete, HubMsOs20Registry__make_0, HubMsOs20Registry__new_0, HubMsOs20Registry__new_in_0, HubMsOs20Registry__zeroed, HubMsOs20ResumeTime__delete, HubMsOs20ResumeTime__make_0, HubMsOs20ResumeTime__new_0, HubMsOs20ResumeTime__new_in_0, HubMsOs20ResumeTime__zeroed, HubMsOs20SetHeader__delete, HubMsOs20SetHeader__make_0, HubMsOs20SetHeader__new_0, HubMsOs20SetHeader__new_in_0, HubMsOs20SetHeader__zeroed, HubMsOs20SetInfo__delete, HubMsOs20SetInfo__make_0, HubMsOs20SetInfo__new_0, HubMsOs20SetInfo__new_in_0, HubMsOs20SetInfo__zeroed, HubMsOs20Subset__delete, HubMsOs20Subset__make_0, HubMsOs20Subset__new_0, HubMsOs20Subset__new_in_0, HubMsOs20Subset__zeroed, HubMsOsContainerId__delete, HubMsOsContainerId__make_0, HubMsOsContainerId__new_0, HubMsOsContainerId__new_in_0, HubMsOsContainerId__zeroed, HubMsOsCustomProperty, HubMsOsCustomProperty__delete, HubMsOsCustomProperty__make_0, HubMsOsCustomProperty__new_0, HubMsOsCustomProperty__new_in_0, HubMsOsCustomProperty__zeroed, HubMsOsExtConfigFunction__delete, HubMsOsExtConfigFunction__make_0, HubMsOsExtConfigFunction__new_0, HubMsOsExtConfigFunction__new_in_0, HubMsOsExtConfigFunction__zeroed, HubMsOsExtConfigHeader__delete, HubMsOsExtConfigHeader__make_0, HubMsOsExtConfigHeader__new_0, HubMsOsExtConfigHeader__new_in_0, HubMsOsExtConfigHeader__zeroed, HubMsOsExtConfig__delete, HubMsOsExtConfig__make_0, HubMsOsExtConfig__new_0, HubMsOsExtConfig__new_in_0, HubMsOsExtConfig__zeroed, HubMsOsExtPropHeader, HubMsOsExtPropHeader__delete, HubMsOsExtPropHeader__make_0, HubMsOsExtPropHeader__new_0, HubMsOsExtPropHeader__new_in_0, HubMsOsExtPropHeader__zeroed, HubMsOsHeader__delete, HubMsOsHeader__make_0, HubMsOsHeader__new_0, HubMsOsHeader__new_in_0, HubMsOsHeader__zeroed, HubMsOsString__delete, HubMsOsString__make_0, HubMsOsString__new_0, HubMsOsString__new_in_0, HubMsOsString__zeroed, HubMux__delete, HubMux__make_0, HubMux__new_0, HubMux__new_in_0, HubMux__zeroed, HubNonFunctionalDescription, HubParentInfo__delete, HubParentInfo__make_0, HubParentInfo__new_0, HubParentInfo__new_in_0, HubParentInfo__zeroed, HubPdo, HubPdoIrpWork, HubPdoIrpWork__delete, HubPdoIrpWork__make_0, HubPdoIrpWork__new_0, HubPdoIrpWork__new_in_0, HubPdoIrpWork__zeroed, HubPdo__delete, HubPdo__make_0, HubPdo__new_0, HubPdo__new_in_0, HubPdo__zeroed, HubPipe__delete, HubPipe__make_0, HubPipe__new_0, HubPipe__new_in_0, HubPipe__zeroed, HubPlatformFeaturesUuid, HubPlatformFeatures__delete, HubPlatformFeatures__make_0, HubPlatformFeatures__new_0, HubPlatformFeatures__new_in_0, HubPlatformFeatures__zeroed, HubPolicyValue, HubPolicyValue__delete, HubPolicyValue__make_0, HubPolicyValue__new_0, HubPolicyValue__new_in_0, HubPolicyValue__zeroed, HubPort, HubPortInfo__delete, HubPortInfo__make_0, HubPortInfo__new_0, HubPortInfo__new_in_0, HubPortInfo__zeroed, HubPortStatus__delete, HubPortStatus__make_0, HubPortStatus__new_0, HubPortStatus__new_in_0, HubPortStatus__zeroed, HubPort__delete, HubPort__make_0, HubPort__new_0, HubPort__new_in_0, HubPort__zeroed, HubQueueContext__delete, HubQueueContext__make_0, HubQueueContext__new_0, HubQueueContext__new_in_0, HubQueueContext__zeroed, HubReportWork, HubReportWork__delete, HubReportWork__make_0, HubReportWork__new_0, HubReportWork__new_in_0, HubReportWork__zeroed, HubRouterIdentity__delete, HubRouterIdentity__make_0, HubRouterIdentity__new_0, HubRouterIdentity__new_in_0, HubRouterIdentity__zeroed, HubSha1__delete, HubSha1__make_0, HubSha1__new_0, HubSha1__new_in_0, HubSha1__zeroed, HubSpinLockGuard, HubSpinLockGuard__delete, HubSpinLockGuard__make_0, HubSpinLockGuard__new_0, HubSpinLockGuard__new_in_0, HubSpinLockGuard__zeroed, HubStartFailHeader, HubStartFailHeader__delete, HubStartFailHeader__make_0, HubStartFailHeader__new_0, HubStartFailHeader__new_in_0, HubStartFailHeader__zeroed, HubTimer, HubTimer__delete, HubTimer__make_0, HubTimer__new_0, HubTimer__new_in_0, HubTimer__zeroed, HubTtClear, HubTtClear__delete, HubTtClear__make_0, HubTtClear__new_0, HubTtClear__new_in_0, HubTtClear__zeroed, HubU2Verdict, HubU2Verdict_AcceptOnly, HubU2Verdict_Computed, HubU2Verdict_Off, HubUcxPayload__delete, HubUcxPayload__make_0, HubUcxPayload__new_0, HubUcxPayload__new_in_0, HubUcxPayload__zeroed, HubUnknownDeviceId, HubUsb20Lpm, HubUsb20Lpm__delete, HubUsb20Lpm__make_0, HubUsb20Lpm__new_0, HubUsb20Lpm__new_in_0, HubUsb20Lpm__zeroed, HubUsb4Host, HubUsb4Host__delete, HubUsb4Host__make_0, HubUsb4Host__new_0, HubUsb4Host__new_in_0, HubUsb4Host__zeroed, HubUsb4OpenContext, HubUsb4OpenContext__delete, HubUsb4OpenContext__make_0, HubUsb4OpenContext__new_0, HubUsb4OpenContext__new_in_0, HubUsb4OpenContext__zeroed, HubUsb4PowerPdoInterface, HubUsb4TargetContext, HubUsb4TargetContext__delete, HubUsb4TargetContext__make_0, HubUsb4TargetContext__new_0, HubUsb4TargetContext__new_in_0, HubUsb4TargetContext__zeroed, HubUsb4TargetState, HubUsb4TargetState_Closed, HubUsb4TargetState_Closing, HubUsb4TargetState_Idle, HubUsb4TargetState_Open, HubUsb4TargetState_Opening, HubUsbControlPath, HubUsbDsmGuid, HubUsbFnConfigPath, HubUsbFnDefaultPath, HubUsbFnPath, HubUsbflagsPath, HubUserPortStatus, HubUserPortStatus__delete, HubUserPortStatus__make_0, HubUserPortStatus__new_0, HubUserPortStatus__new_in_0, HubUserPortStatus__zeroed, HubUxdDevicesPath, HubUxdPnpPath, HubUxdSettings__delete, HubUxdSettings__make_0, HubUxdSettings__new_0, HubUxdSettings__new_in_0, HubUxdSettings__zeroed, HubVerifierPath, HubWaitLockGuard, HubWaitLockGuard__delete, HubWaitLockGuard__make_0, HubWaitLockGuard__new_0, HubWaitLockGuard__new_in_0, HubWaitLockGuard__zeroed, HubWmiSurpriseRemovalGuid, IDLE_FOLLOW_UP, IDLE_FOLLOW_UP_FollowUpCallback, IDLE_FOLLOW_UP_FollowUpCompleteHeld, IDLE_FOLLOW_UP_FollowUpNone, IDLE_FOLLOW_UP_FollowUpRejectNew, IDLE_FOLLOW_UP_FollowUpWorkItem, IDLE_POWER_CHANGE, IDLE_POWER_CHANGE_PowerDown, IDLE_POWER_CHANGE_PowerUnchanged, IDLE_POWER_CHANGE_PowerUp, IdleMachine, IdleMachine__AwaitingCancel, IdleMachine__AwaitingCancelRemoved, IdleMachine__AwaitingWorkItem, IdleMachine__CallbackDone, IdleMachine__CallbackRemoved, IdleMachine__CallbackRunning, IdleMachine__EventInfo, IdleMachine__Gone, IdleMachine__Holding, IdleMachine__NoRequest, IdleMachine__Parked, IdleMachine__Pending, IdleMachine__Present, IdleMachine__Ready, IdleMachine__Removed, IdleMachine__Starting, IdleMachine__SuspendUnsupported, IdleMachine__delete, IdleMachine__make_0, IdleMachine__new_0, IdleMachine__new_in_0, IdleMachine__zeroed, IdleRequests, KIND_SmResultCall, KIND_SmResultHandled, KIND_SmResultPaused, KIND_SmResultReturn, KIND_SmResultTransition, KIND_SmResultUnhandled, KIND_SmTraceCalled, KIND_SmTraceDiscarded, KIND_SmTraceDispatched, KIND_SmTraceEntered, KIND_SmTracePaused, KIND_SmTracePosted, KIND_SmTraceRejected, KIND_SmTraceResumed, KIND_SmTraceReturned, KIND_SmTraceUnhandled, KIND_SmTraceWaitPassive, KIND_SmTraceWaitTimer, LpmDiscards, MissingDiscards, OLD_DEVICE_KIND, OLD_DEVICE_KIND_OldDevicePlain, OLD_DEVICE_KIND_OldDeviceResetInProgress, OLD_DEVICE_KIND_OldDeviceResetNeeded, OffAttachedDrops, PFN_HUB_TIMER_FIRED, PortChangeOrder, PortChangeOrder__delete, PortChangeOrder__make_0, PortChangeOrder__new_0, PortChangeOrder__new_in_0, PortChangeOrder__zeroed, PortChanges, PortMachine, PortMachine__ArmingWake, PortMachine__AttachFailedWait, PortMachine__Attached, PortMachine__AttachedDisabled, PortMachine__ChangeAcking20, PortMachine__ChangeChecking30, PortMachine__ChangeIdle20, PortMachine__ChangeIdle30, PortMachine__ChangeParked20, PortMachine__ChangeReading20, PortMachine__ChangeReporting20, PortMachine__CleaningUp, PortMachine__D3DebounceFlush, PortMachine__D3Debouncing, PortMachine__D3FlushThenReturn, PortMachine__D3Idle, PortMachine__D3PoweredOff, PortMachine__D3PoweringUp, PortMachine__D3ReconnectFlush, PortMachine__D3ReconnectWait, PortMachine__D3ResumeAckWait, PortMachine__Debouncing, PortMachine__DebouncingUsb2, PortMachine__DebouncingUsb3, PortMachine__Deleted, PortMachine__DisabledInSuspend, PortMachine__DisablingBeforeConnect, PortMachine__DisablingForCycle, PortMachine__DisablingForCycleTimed, PortMachine__DisablingOnRequest, PortMachine__DisablingOnResetTimeout, PortMachine__DisablingOnSuspendTimed, PortMachine__DisablingSuperSpeed, PortMachine__DisablingSuperSpeedOnRequest, PortMachine__Disconnected, PortMachine__DrainAcking, PortMachine__DrainChecking, PortMachine__DrainEmptyIdleUsb2, PortMachine__DrainEmptyIdleUsb3, PortMachine__DrainIdle, PortMachine__DrainReading, PortMachine__DrainRearming, PortMachine__Empty, PortMachine__EmptyHubResetTimerWait, PortMachine__EmptyHubResetWait, PortMachine__Enabled, PortMachine__EnablingSuperSpeedOnStop, PortMachine__EnablingSuperSpeedOnTimer, PortMachine__ErrorRestarting, PortMachine__EventInfo, PortMachine__FlushBeforeOffAttached, PortMachine__FlushBeforeOffEmpty, PortMachine__FlushBeforeSuperSpeedOff, PortMachine__HubResetIssued, PortMachine__HubResetTimerWait, PortMachine__HubResetWait, PortMachine__NotifyingOverCurrent, PortMachine__Off, PortMachine__OffAttached, PortMachine__OffEmpty, PortMachine__OffInitial, PortMachine__OffResetNeeded, PortMachine__OffSuperSpeedDisabled, PortMachine__OffSuspendedUsb2, PortMachine__OffSuspendedUsb3, PortMachine__OldDeviceWait, PortMachine__OverCurrentWait, PortMachine__PowerOnSending, PortMachine__PowerOnSettling, PortMachine__PowerUpRearming, PortMachine__PowerUpResetHub, PortMachine__PoweringPort, PortMachine__QueryingOverCurrent, PortMachine__QuiescingForHubSuspend, PortMachine__ReadingAfterResumeTimeout, PortMachine__ReadingForResume, PortMachine__ReconnectAcking, PortMachine__ReconnectFlush, PortMachine__ReconnectReading, PortMachine__ReconnectRearming, PortMachine__ReconnectWait, PortMachine__ResetChangeChecking, PortMachine__ResetChangeIdle, PortMachine__ResetEnabledWait, PortMachine__ResetFlush, PortMachine__ResetPollChecking, PortMachine__ResetPollWait, PortMachine__ResetRequestWait, PortMachine__ResetTimeoutStatus, PortMachine__ResetWait, PortMachine__ResumeAckWait, PortMachine__ResumeAckWaitStopped, PortMachine__ResumeAckingConnect, PortMachine__ResumeChangeChecking, PortMachine__ResumeChangeIdle, PortMachine__ResumeFlush, PortMachine__ResumePowering, PortMachine__ResumeReading, PortMachine__ResumeRecovery, PortMachine__ResumeRereading, PortMachine__ResumeSettling, PortMachine__ResumeWait, PortMachine__ResumingAttached, PortMachine__ResumingDisabled, PortMachine__Returning, PortMachine__SendingReset, PortMachine__SendingResume, PortMachine__SendingSuspend, PortMachine__SendingWarmReset, PortMachine__SettingLpmTimeout, PortMachine__SmCompletionsFirst, PortMachine__SsLinkDisabled, PortMachine__StartReading20, PortMachine__StartReading30, PortMachine__StartReadingFirst, PortMachine__StartingAttached, PortMachine__StartingEmpty, PortMachine__StatusAcking, PortMachine__StatusFailing, PortMachine__StatusReading, PortMachine__StatusReporting, PortMachine__SuperSpeedOffWait, PortMachine__SuspendAcking, PortMachine__SuspendIdle, PortMachine__SuspendReading, PortMachine__SuspendRecovery, PortMachine__SuspendReporting, PortMachine__Suspended, PortMachine__SuspendedD3Cold, PortMachine__SystemReconnectWait, PortMachine__SystemResumeReading, PortMachine__SystemResumeRereading, PortMachine__SystemResuming, PortMachine__Timed, PortMachine__TimerFlush, PortMachine__Transfer, PortMachine__UserResetWait, PortMachine__WakeArming, PortMachine__delete, PortMachine__make_0, PortMachine__new_0, PortMachine__new_in_0, PortMachine__zeroed, PortOffDiscards, PortStatusAndRemoved, PowerLpmDiscards, PowerUp, PowerUp_PostReset, PowerUp_Resume, PowerUp_ResumeInS0, PowerUp_ResumeResetFailed, PowerUp_ResumeWithReset, PowerUp_Start, READ_KIND, READ_KIND_ReadNoChange, READ_KIND_ReadPlain, READ_KIND_ReadStartResume, ReenumLpmDiscards, ReenumQuietDiscards, RemovedAndGone, RemovedAndLpm, RemovedAndStopped, RemovedOnly, ReportLpmDiscards, SmMachine_DeviceMachine_DsmEvent, SmMachine_DeviceMachine_DsmEvent__SmCompletionsFirst, SmMachine_DeviceMachine_DsmEvent__SmTimerEventId, SmMachine_DeviceMachine_DsmEvent__delete, SmMachine_DeviceMachine_DsmEvent__make_0, SmMachine_DeviceMachine_DsmEvent__new_0, SmMachine_DeviceMachine_DsmEvent__new_in_0, SmMachine_DeviceMachine_DsmEvent__zeroed, SmMachine_HubMachine_HubEvent, SmMachine_HubMachine_HubEvent__SmCompletionsFirst, SmMachine_HubMachine_HubEvent__SmTimerEventId, SmMachine_HubMachine_HubEvent__delete, SmMachine_HubMachine_HubEvent__make_0, SmMachine_HubMachine_HubEvent__new_0, SmMachine_HubMachine_HubEvent__new_in_0, SmMachine_HubMachine_HubEvent__zeroed, SmMachine_IdleMachine_IdleEvent, SmMachine_IdleMachine_IdleEvent__SmCompletionsFirst, SmMachine_IdleMachine_IdleEvent__SmTimerEventId, SmMachine_IdleMachine_IdleEvent__delete, SmMachine_IdleMachine_IdleEvent__make_0, SmMachine_IdleMachine_IdleEvent__new_0, SmMachine_IdleMachine_IdleEvent__new_in_0, SmMachine_IdleMachine_IdleEvent__zeroed, SmMachine_PortMachine_PortEvent, SmMachine_PortMachine_PortEvent__SmCompletionsFirst, SmMachine_PortMachine_PortEvent__SmTimerEventId, SmMachine_PortMachine_PortEvent__delete, SmMachine_PortMachine_PortEvent__make_0, SmMachine_PortMachine_PortEvent__new_0, SmMachine_PortMachine_PortEvent__new_in_0, SmMachine_PortMachine_PortEvent__zeroed, SmState_DeviceMachine_DsmEvent, SmState_DeviceMachine_DsmEvent__delete, SmState_DeviceMachine_DsmEvent__make_0, SmState_DeviceMachine_DsmEvent__new_0, SmState_DeviceMachine_DsmEvent__new_in_0, SmState_DeviceMachine_DsmEvent__zeroed, SmState_HubMachine_HubEvent, SmState_HubMachine_HubEvent__delete, SmState_HubMachine_HubEvent__make_0, SmState_HubMachine_HubEvent__new_0, SmState_HubMachine_HubEvent__new_in_0, SmState_HubMachine_HubEvent__zeroed, SmState_IdleMachine_IdleEvent, SmState_IdleMachine_IdleEvent__delete, SmState_IdleMachine_IdleEvent__make_0, SmState_IdleMachine_IdleEvent__new_0, SmState_IdleMachine_IdleEvent__new_in_0, SmState_IdleMachine_IdleEvent__zeroed, SmState_PortMachine_PortEvent, SmState_PortMachine_PortEvent__delete, SmState_PortMachine_PortEvent__make_0, SmState_PortMachine_PortEvent__new_0, SmState_PortMachine_PortEvent__new_in_0, SmState_PortMachine_PortEvent__zeroed, SmTimerEventId, StatusAndRemoved, StatusRead, StatusRead_Change, StatusRead_LostChanges, StatusRead_OverCurrent, StoppedLpmDiscards, TIMER_FOLLOW_UP, TIMER_FOLLOW_UP_FollowConnect, TIMER_FOLLOW_UP_FollowCycle, TIMER_FOLLOW_UP_FollowOverCurrent, TIMER_FOLLOW_UP_FollowOverCurrentCleared, Teardown, Teardown_Fatal, Teardown_Recover, Teardown_ResumeFailed, Teardown_Stop, Teardown_StopAfterReset, Teardown_Suspend, Verdict, Verdict_Failed, Verdict_Fatal, Verdict_Ok, _PSM_PORT_BITS__delete, _PSM_PORT_BITS__make_0, _PSM_PORT_BITS__new_0, _PSM_PORT_BITS__new_in_0, _PSM_PORT_BITS__zeroed, _SM_EVENT_INFO__delete, _SM_EVENT_INFO__make_0, _SM_EVENT_INFO__new_0, _SM_EVENT_INFO__new_in_0, _SM_EVENT_INFO__zeroed, _SM_RESULT__delete, _SM_RESULT__make_0, _SM_RESULT__new_0, _SM_RESULT__new_in_0, _SM_RESULT__zeroed, _SM_TRACE__delete, _SM_TRACE__make_0, _SM_TRACE__new_0, _SM_TRACE__new_in_0, _SM_TRACE__zeroed, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ACPI_EVAL_OUTPUT_BUFFER_SIGNATURE: u32 = 0x426F6541; // atapi-rust/src/prelude.rs // gen:650c9def3660
pub const AcquireBusInfo: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_AcquireBusInfo; // island enum // gen:c7ae44574a1d
pub const AcquireControllerName: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_AcquireControllerName; // island enum // gen:6f8e3c805cf6
pub const AcquireHubName: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_AcquireHubName; // island enum // gen:bcd90ac7843a
pub const AlternateOutOfOrder: HubDescCode = HubDescCode_AlternateOutOfOrder; // island enum // gen:9b955c2376fb
pub const BaselineBeslZero: HubDescCode = HubDescCode_BaselineBeslZero; // island enum // gen:21ebbd73263a
pub const BeslWithoutLpm: HubDescCode = HubDescCode_BeslWithoutLpm; // island enum // gen:bb4eb58c8fea
pub const BillboardBufferTooSmall: HubDescCode = HubDescCode_BillboardBufferTooSmall; // island enum // gen:c257fb211e65
pub const BillboardDeviceVersion: HubDescCode = HubDescCode_BillboardDeviceVersion; // island enum // gen:664a0b40a4d3
pub const BillboardLengthInvalid: HubDescCode = HubDescCode_BillboardLengthInvalid; // island enum // gen:dae6f5593ed2
pub const BillboardLengthTooSmall: HubDescCode = HubDescCode_BillboardLengthTooSmall; // island enum // gen:83dfbcb4de94
pub const BillboardNoModes: HubDescCode = HubDescCode_BillboardNoModes; // island enum // gen:15eda731ae65
pub const BillboardPreferredInvalid: HubDescCode = HubDescCode_BillboardPreferredInvalid; // island enum // gen:3b2085f033c3
pub const BillboardTooManyModes: HubDescCode = HubDescCode_BillboardTooManyModes; // island enum // gen:9c780a40048f
pub const BosBufferLargerThanTotal: HubDescCode = HubDescCode_BosBufferLargerThanTotal; // island enum // gen:8a64b37c9d2c
pub const BosBufferTooSmall: HubDescCode = HubDescCode_BosBufferTooSmall; // island enum // gen:bab4baf643bc
pub const BosCapCountMismatch: HubDescCode = HubDescCode_BosCapCountMismatch; // island enum // gen:daa2871d2625
pub const BosContainerIdZero: HubDescCode = HubDescCode_BosContainerIdZero; // island enum // gen:b41b51c391eb
pub const BosLengthTooLarge: HubDescCode = HubDescCode_BosLengthTooLarge; // island enum // gen:d777f7acae7f
pub const BosLengthTooSmall: HubDescCode = HubDescCode_BosLengthTooSmall; // island enum // gen:d35dedbcaa63
pub const BosNoSuperSpeedCap: HubDescCode = HubDescCode_BosNoSuperSpeedCap; // island enum // gen:b89dacb8b8b1
pub const BosNull: HubDescCode = HubDescCode_BosNull; // island enum // gen:90bf490b2798
pub const BosTotalLengthTooSmall: HubDescCode = HubDescCode_BosTotalLengthTooSmall; // island enum // gen:62f2b5f50df8
pub const BosUnknownType: HubDescCode = HubDescCode_BosUnknownType; // island enum // gen:b1873e07ecb1
pub const BosWrongType: HubDescCode = HubDescCode_BosWrongType; // island enum // gen:f62c6b59ac8c
pub const BulkAtLowSpeed: HubDescCode = HubDescCode_BulkAtLowSpeed; // island enum // gen:65d3ae6a0513
pub const BulkAttributesReserved: HubDescCode = HubDescCode_BulkAttributesReserved; // island enum // gen:fdcfadf7040f
pub const BulkMaxPacket: HubDescCode = HubDescCode_BulkMaxPacket; // island enum // gen:434307d20462
pub const BusQueryDeviceID: _BUS_QUERY_ID_TYPE = _BUS_QUERY_ID_TYPE_BusQueryDeviceID; // island enum // gen:690c815dd0c2
pub const CapBufferTooSmall: HubDescCode = HubDescCode_CapBufferTooSmall; // island enum // gen:ae66bc5f60df
pub const CapLengthTooSmall: HubDescCode = HubDescCode_CapLengthTooSmall; // island enum // gen:478bc91639c5
pub const CapMultipleBillboard: HubDescCode = HubDescCode_CapMultipleBillboard; // island enum // gen:b47cb3d48e43
pub const CapMultipleContainerId: HubDescCode = HubDescCode_CapMultipleContainerId; // island enum // gen:a981a43468bc
pub const CapMultipleSuperSpeed: HubDescCode = HubDescCode_CapMultipleSuperSpeed; // island enum // gen:06d2810d5473
pub const CapMultipleSuperSpeedPlus: HubDescCode = HubDescCode_CapMultipleSuperSpeedPlus; // island enum // gen:e88fd7937f31
pub const CapMultipleUsb20: HubDescCode = HubDescCode_CapMultipleUsb20; // island enum // gen:8f9a6ea9dbb6
pub const CompanionBufferTooSmall: HubDescCode = HubDescCode_CompanionBufferTooSmall; // island enum // gen:06274636abb7
pub const CompanionBulkBurst: HubDescCode = HubDescCode_CompanionBulkBurst; // island enum // gen:e8053d543301
pub const CompanionBulkBytesPerInterval: HubDescCode = HubDescCode_CompanionBulkBytesPerInterval; // island enum // gen:189a77189f74
pub const CompanionBulkReserved: HubDescCode = HubDescCode_CompanionBulkReserved; // island enum // gen:35760fcb1c56
pub const CompanionBulkStreams: HubDescCode = HubDescCode_CompanionBulkStreams; // island enum // gen:c0937ae73fda
pub const CompanionControlAttributes: HubDescCode = HubDescCode_CompanionControlAttributes; // island enum // gen:d0873d1957d5
pub const CompanionControlBurst: HubDescCode = HubDescCode_CompanionControlBurst; // island enum // gen:d73bb574b932
pub const CompanionControlBytesPerInterval: HubDescCode = HubDescCode_CompanionControlBytesPerInterval; // island enum // gen:6297a5da643c
pub const CompanionInterruptAttributes: HubDescCode = HubDescCode_CompanionInterruptAttributes; // island enum // gen:ce018f4992af
pub const CompanionInterruptBurst: HubDescCode = HubDescCode_CompanionInterruptBurst; // island enum // gen:424705c7084c
pub const CompanionInterruptBurstPacket: HubDescCode = HubDescCode_CompanionInterruptBurstPacket; // island enum // gen:f559e5982a50
pub const CompanionInterruptBytesPerInterval: HubDescCode = HubDescCode_CompanionInterruptBytesPerInterval; // island enum // gen:06c6e2ad5953
pub const CompanionIsochBurst: HubDescCode = HubDescCode_CompanionIsochBurst; // island enum // gen:8544fe3e0bb4
pub const CompanionIsochBurstPacket: HubDescCode = HubDescCode_CompanionIsochBurstPacket; // island enum // gen:7973e2600067
pub const CompanionIsochBytesNotOne: HubDescCode = HubDescCode_CompanionIsochBytesNotOne; // island enum // gen:0bd1efddde93
pub const CompanionIsochBytesPerInterval: HubDescCode = HubDescCode_CompanionIsochBytesPerInterval; // island enum // gen:fd81ef941fc9
pub const CompanionIsochMult: HubDescCode = HubDescCode_CompanionIsochMult; // island enum // gen:c001553b71fd
pub const CompanionIsochReserved: HubDescCode = HubDescCode_CompanionIsochReserved; // island enum // gen:a18f19764cca
pub const CompanionLengthTooLarge: HubDescCode = HubDescCode_CompanionLengthTooLarge; // island enum // gen:51b18d0e8118
pub const CompanionLengthTooSmall: HubDescCode = HubDescCode_CompanionLengthTooSmall; // island enum // gen:2ef41efba873
pub const CompanionNotSuperSpeed: HubDescCode = HubDescCode_CompanionNotSuperSpeed; // island enum // gen:c3435b7cd1e2
pub const CompanionUnexpected: HubDescCode = HubDescCode_CompanionUnexpected; // island enum // gen:24c518ff7d7d
pub const ConfigBufferTooSmall: HubDescCode = HubDescCode_ConfigBufferTooSmall; // island enum // gen:28e0c062e736
pub const ConfigBufferTooSmallForInterfaces: HubDescCode = HubDescCode_ConfigBufferTooSmallForInterfaces; // island enum // gen:dcb0689e62a9
pub const ConfigLengthTooLarge: HubDescCode = HubDescCode_ConfigLengthTooLarge; // island enum // gen:db07ea2250d2
pub const ConfigLengthTooSmall: HubDescCode = HubDescCode_ConfigLengthTooSmall; // island enum // gen:a123ad0d3030
pub const ConfigMissingCompanion: HubDescCode = HubDescCode_ConfigMissingCompanion; // island enum // gen:54a80a2076ce
pub const ConfigMissingSspCompanion: HubDescCode = HubDescCode_ConfigMissingSspCompanion; // island enum // gen:0b69f6195370
pub const ConfigNull: HubDescCode = HubDescCode_ConfigNull; // island enum // gen:c199b7ef21d2
pub const ConfigSubsetFeatureLength: HubDescCode = HubDescCode_ConfigSubsetFeatureLength; // island enum // gen:15d46aa83834
pub const ConfigSubsetLength: HubDescCode = HubDescCode_ConfigSubsetLength; // island enum // gen:1f7746d5adbd
pub const ConfigSubsetMisplacedFeature: HubDescCode = HubDescCode_ConfigSubsetMisplacedFeature; // island enum // gen:6d6b7bc479d8
pub const ConfigSubsetTotalTooLarge: HubDescCode = HubDescCode_ConfigSubsetTotalTooLarge; // island enum // gen:600346527d56
pub const ConfigSubsetTotalTooSmall: HubDescCode = HubDescCode_ConfigSubsetTotalTooSmall; // island enum // gen:4d8442c20835
pub const ConfigTotalLengthTooLarge: HubDescCode = HubDescCode_ConfigTotalLengthTooLarge; // island enum // gen:2d39f628eb67
pub const ConfigTotalLengthTooSmall: HubDescCode = HubDescCode_ConfigTotalLengthTooSmall; // island enum // gen:a42d7975dbf3
pub const ConfigWrongType: HubDescCode = HubDescCode_ConfigWrongType; // island enum // gen:2b78c14d2e2f
pub const ContainerIdBufferTooSmall: HubDescCode = HubDescCode_ContainerIdBufferTooSmall; // island enum // gen:272a83dc3dc8
pub const ContainerIdLengthTooLarge: HubDescCode = HubDescCode_ContainerIdLengthTooLarge; // island enum // gen:3d38f30240ed
pub const ContainerIdLengthTooSmall: HubDescCode = HubDescCode_ContainerIdLengthTooSmall; // island enum // gen:59521985a40a
pub const ContainerIdReserved: HubDescCode = HubDescCode_ContainerIdReserved; // island enum // gen:6375c65a167e
pub const ControlAttributesReserved: HubDescCode = HubDescCode_ControlAttributesReserved; // island enum // gen:477e35a64a3e
pub const ControlMaxPacket: HubDescCode = HubDescCode_ControlMaxPacket; // island enum // gen:d24f39c22fbc
pub const CycleRequest: PortEvent = PortEvent_CycleRequest; // island enum // gen:a68f66f153ff
pub const DeepBeslNotAboveBaseline: HubDescCode = HubDescCode_DeepBeslNotAboveBaseline; // island enum // gen:0e32a112f278
pub const DeepBeslZero: HubDescCode = HubDescCode_DeepBeslZero; // island enum // gen:2fd6f089174f
pub const DeviceBufferTooSmall: HubDescCode = HubDescCode_DeviceBufferTooSmall; // island enum // gen:324cdc094afe
pub const DeviceCausedOvercurrent: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceCausedOvercurrent; // island enum // gen:7bcc0ab8aadb
pub const DeviceEnumerating: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceEnumerating; // island enum // gen:7ac09eaf2dd6
pub const DeviceFailedEnumeration: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceFailedEnumeration; // island enum // gen:fdf7027923d8
pub const DeviceGeneralFailure: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceGeneralFailure; // island enum // gen:92c6e533798c
pub const DeviceHubNestedTooDeeply: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceHubNestedTooDeeply; // island enum // gen:a376f0489efe
pub const DeviceLengthTooSmall: HubDescCode = HubDescCode_DeviceLengthTooSmall; // island enum // gen:e8131d3dfc7d
pub const DeviceMaxPacket0: HubDescCode = HubDescCode_DeviceMaxPacket0; // island enum // gen:168ba059eb56
pub const DeviceNotEnoughPower: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceNotEnoughPower; // island enum // gen:0694b6ca760d
pub const DeviceNull: HubDescCode = HubDescCode_DeviceNull; // island enum // gen:091ce000ba6a
pub const DevicePowerState: _POWER_STATE_TYPE = _POWER_STATE_TYPE_DevicePowerState; // island enum // gen:ab2f327946d9
pub const DevicePropertyCompatibleIDs: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyCompatibleIDs; // island enum // gen:ec130536b2c4
pub const DevicePropertyContainerID: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyContainerID; // island enum // gen:0381825aaeba
pub const DevicePropertyDeviceDescription: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyDeviceDescription; // island enum // gen:6268161bd14f
pub const DevicePropertyDriverKeyName: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyDriverKeyName; // island enum // gen:507e825e9042
pub const DevicePropertyHardwareID: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyHardwareID; // island enum // gen:706ba9f4e8a8
pub const DeviceReset: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_DeviceReset; // island enum // gen:bf254a2b58d0
pub const DeviceTextDescription: _DEVICE_TEXT_TYPE = _DEVICE_TEXT_TYPE_DeviceTextDescription; // island enum // gen:9b00a65af67a
pub const DeviceTextLocationInformation: _DEVICE_TEXT_TYPE = _DEVICE_TEXT_TYPE_DeviceTextLocationInformation; // island enum // gen:6cab9204e2a2
pub const DeviceVersionNotBcd: HubDescCode = HubDescCode_DeviceVersionNotBcd; // island enum // gen:a6064a510c67
pub const DeviceWakeDepthD2: _DEVICE_WAKE_DEPTH = _DEVICE_WAKE_DEPTH_DeviceWakeDepthD2; // island enum // gen:9835b92f9dcb
pub const DeviceWakeDepthNotWakeable: _DEVICE_WAKE_DEPTH = _DEVICE_WAKE_DEPTH_DeviceWakeDepthNotWakeable; // island enum // gen:7102a1be48a1
pub const DeviceWrongType: HubDescCode = HubDescCode_DeviceWrongType; // island enum // gen:b6a0043de6f4
pub const DisableRequest: PortEvent = PortEvent_DisableRequest; // island enum // gen:6cae098f5445
pub const DisableSuperSpeedRequest: PortEvent = PortEvent_DisableSuperSpeedRequest; // island enum // gen:988230c0ef38
pub const DsmAddChildDone: _DSM_ADD_CHILD = _DSM_ADD_CHILD_DsmAddChildDone; // island enum // gen:1679e192bd25
pub const DsmAddChildDuplicate: _DSM_ADD_CHILD = _DSM_ADD_CHILD_DsmAddChildDuplicate; // island enum // gen:f36a35ac68bb
pub const DsmAddChildFailed: _DSM_ADD_CHILD = _DSM_ADD_CHILD_DsmAddChildFailed; // island enum // gen:216b87696634
pub const DsmDelayDuplicate: _DSM_DELAY = _DSM_DELAY_DsmDelayDuplicate; // island enum // gen:7dbf9dbf87c1
pub const DsmDelayEnumRetry: _DSM_DELAY = _DSM_DELAY_DsmDelayEnumRetry; // island enum // gen:93c056cfd633
pub const DsmDelayPostAddress: _DSM_DELAY = _DSM_DELAY_DsmDelayPostAddress; // island enum // gen:8025c16a7356
pub const DsmDelayPostReset: _DSM_DELAY = _DSM_DELAY_DsmDelayPostReset; // island enum // gen:2653c11a3334
pub const DsmDelayPostResetLong: _DSM_DELAY = _DSM_DELAY_DsmDelayPostResetLong; // island enum // gen:0f9686341d91
pub const DsmDelayPostResetSuperSpeed: _DSM_DELAY = _DSM_DELAY_DsmDelayPostResetSuperSpeed; // island enum // gen:b82e4001ff06
pub const DsmFeatureDisable: _DSM_FEATURE_CHANGE = _DSM_FEATURE_CHANGE_DsmFeatureDisable; // island enum // gen:7572b977ce4c
pub const DsmFeatureEnable: _DSM_FEATURE_CHANGE = _DSM_FEATURE_CHANGE_DsmFeatureEnable; // island enum // gen:89caee2d4331
pub const DsmFeatureKeep: _DSM_FEATURE_CHANGE = _DSM_FEATURE_CHANGE_DsmFeatureKeep; // island enum // gen:b09a7f8b223e
pub const DsmReenumConfigured: _DSM_REENUM = _DSM_REENUM_DsmReenumConfigured; // island enum // gen:1593eea6e3d6
pub const DsmReenumRestart: _DSM_REENUM = _DSM_REENUM_DsmReenumRestart; // island enum // gen:ea65340eb939
pub const DsmReenumUnconfigured: _DSM_REENUM = _DSM_REENUM_DsmReenumUnconfigured; // island enum // gen:5b3a8f5b21f6
pub const DsmResetHot: _DSM_RESET_KIND = _DSM_RESET_KIND_DsmResetHot; // island enum // gen:a384b578b3f2
pub const DsmResetNone: _DSM_RESET_KIND = _DSM_RESET_KIND_DsmResetNone; // island enum // gen:12edc20939c3
pub const DsmResetWarm: _DSM_RESET_KIND = _DSM_RESET_KIND_DsmResetWarm; // island enum // gen:ab665d72708c
pub const DuplicateAlternate: HubDescCode = HubDescCode_DuplicateAlternate; // island enum // gen:3165e2fe39ba
pub const DuplicateEndpoint: HubDescCode = HubDescCode_DuplicateEndpoint; // island enum // gen:9a38533ca5f3
pub const DuplicateInterface: HubDescCode = HubDescCode_DuplicateInterface; // island enum // gen:4fd4ad8556c1
pub const DuplicateSerialNumber: HubDescCode = HubDescCode_DuplicateSerialNumber; // island enum // gen:573eee05c3bd
pub const EndpointAddressReserved: HubDescCode = HubDescCode_EndpointAddressReserved; // island enum // gen:a46fff4bb324
pub const EndpointAttributesReserved: HubDescCode = HubDescCode_EndpointAttributesReserved; // island enum // gen:a8e30718d23e
pub const EndpointBeforeInterface: HubDescCode = HubDescCode_EndpointBeforeInterface; // island enum // gen:cfa4fbed204b
pub const EndpointBufferTooSmall: HubDescCode = HubDescCode_EndpointBufferTooSmall; // island enum // gen:52b8393e41af
pub const EndpointCountMismatch: HubDescCode = HubDescCode_EndpointCountMismatch; // island enum // gen:37245b3c9976
pub const EndpointLengthTooLarge: HubDescCode = HubDescCode_EndpointLengthTooLarge; // island enum // gen:3f573c48191b
pub const EndpointLengthTooSmall: HubDescCode = HubDescCode_EndpointLengthTooSmall; // island enum // gen:0e1585b49db0
pub const EndpointNumberZero: HubDescCode = HubDescCode_EndpointNumberZero; // island enum // gen:bd08ffa3400b
pub const EnumerationFailure: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_EnumerationFailure; // island enum // gen:31889b796d94
pub const EventCategoryDeviceInterfaceChange: _IO_NOTIFICATION_EVENT_CATEGORY = _IO_NOTIFICATION_EVENT_CATEGORY_EventCategoryDeviceInterfaceChange; // island enum // gen:8de97c606185
pub const FirstAlternateNotZero: HubDescCode = HubDescCode_FirstAlternateNotZero; // island enum // gen:37fd8415c754
pub const FlagEndpointResetPreserveTransferState: _ENDPOINT_RESET_FLAGS = _ENDPOINT_RESET_FLAGS_FlagEndpointResetPreserveTransferState; // island enum // gen:a0b6dc6bbd4e
pub const FunctionSubsetFeatureLength: HubDescCode = HubDescCode_FunctionSubsetFeatureLength; // island enum // gen:dc4ce708ebdd
pub const FunctionSubsetLength: HubDescCode = HubDescCode_FunctionSubsetLength; // island enum // gen:12b24e605fb6
pub const FunctionSubsetMisplacedFeature: HubDescCode = HubDescCode_FunctionSubsetMisplacedFeature; // island enum // gen:9f95c2c92402
pub const FunctionSubsetTotalTooLarge: HubDescCode = HubDescCode_FunctionSubsetTotalTooLarge; // island enum // gen:0508c6190a3b
pub const FunctionSubsetTotalTooSmall: HubDescCode = HubDescCode_FunctionSubsetTotalTooSmall; // island enum // gen:c4a51fe56730
pub const HeaderBufferTooSmall: HubDescCode = HubDescCode_HeaderBufferTooSmall; // island enum // gen:274e327ae8b3
pub const HeaderLengthTooSmall: HubDescCode = HubDescCode_HeaderLengthTooSmall; // island enum // gen:60bc3db5cbcf
pub const HeaderLengthZero: HubDescCode = HubDescCode_HeaderLengthZero; // island enum // gen:950241b65076
pub const HeaderPastBuffer: HubDescCode = HubDescCode_HeaderPastBuffer; // island enum // gen:1863bb128245
pub const HeaderPastTotalLength: HubDescCode = HubDescCode_HeaderPastTotalLength; // island enum // gen:7e89ef3c62ed
pub const HibernateRequest: PortEvent = PortEvent_HibernateRequest; // island enum // gen:efdd77b6275f
pub const Hub20BufferTooSmall: HubDescCode = HubDescCode_Hub20BufferTooSmall; // island enum // gen:7c79a86299f5
pub const Hub20CharacteristicsReserved: HubDescCode = HubDescCode_Hub20CharacteristicsReserved; // island enum // gen:0e0f51d994dc
pub const Hub20LengthTooLarge: HubDescCode = HubDescCode_Hub20LengthTooLarge; // island enum // gen:fa30b6967ee7
pub const Hub20LengthTooSmall: HubDescCode = HubDescCode_Hub20LengthTooSmall; // island enum // gen:66fc1417a8aa
pub const Hub20NoPorts: HubDescCode = HubDescCode_Hub20NoPorts; // island enum // gen:001405e8af51
pub const Hub20Null: HubDescCode = HubDescCode_Hub20Null; // island enum // gen:8ede5d242f58
pub const Hub20PowerMaskNotOnes: HubDescCode = HubDescCode_Hub20PowerMaskNotOnes; // island enum // gen:b235dcf07155
pub const Hub20RemovableMissingPort: HubDescCode = HubDescCode_Hub20RemovableMissingPort; // island enum // gen:33b86239cc38
pub const Hub20RemovableReserved: HubDescCode = HubDescCode_Hub20RemovableReserved; // island enum // gen:54ca51fd484f
pub const Hub20WrongType: HubDescCode = HubDescCode_Hub20WrongType; // island enum // gen:d4e09e8c47c1
pub const Hub30BufferTooSmall: HubDescCode = HubDescCode_Hub30BufferTooSmall; // island enum // gen:1590f1d5d8a0
pub const Hub30CharacteristicsReserved: HubDescCode = HubDescCode_Hub30CharacteristicsReserved; // island enum // gen:c86775265f04
pub const Hub30DecodeLatencyReserved: HubDescCode = HubDescCode_Hub30DecodeLatencyReserved; // island enum // gen:be9ba3c3538e
pub const Hub30LengthTooLarge: HubDescCode = HubDescCode_Hub30LengthTooLarge; // island enum // gen:fd800d11206d
pub const Hub30LengthTooSmall: HubDescCode = HubDescCode_Hub30LengthTooSmall; // island enum // gen:bde5e6e726ab
pub const Hub30NoPorts: HubDescCode = HubDescCode_Hub30NoPorts; // island enum // gen:214ef93c08fd
pub const Hub30RemovableMissingPort: HubDescCode = HubDescCode_Hub30RemovableMissingPort; // island enum // gen:353d96841382
pub const Hub30RemovableReserved: HubDescCode = HubDescCode_Hub30RemovableReserved; // island enum // gen:db4eb543dd2a
pub const Hub30TooManyPorts: HubDescCode = HubDescCode_Hub30TooManyPorts; // island enum // gen:6623b53e4ac9
pub const Hub30WrongType: HubDescCode = HubDescCode_Hub30WrongType; // island enum // gen:45aa097987d4
pub const HubNestedTooDeeply: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_HubNestedTooDeeply; // island enum // gen:600e8275c352
pub const HubRemoved: PortEvent = PortEvent_HubRemoved; // island enum // gen:0d6071cecde5
pub const IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION: u32 = 0x49000B; // ucx01000-rust/src/prelude.rs // gen:2fa960709672
pub const IOCTL_INTERNAL_USB_RESET_PORT: u32 = 0x00220007; // usbccgp-rust/src/pdo.rs // gen:3866e18d15d1
pub const IOCTL_INTERNAL_USB_SUBMIT_URB: ULONG = 0x220003; // ucx01000-rust/src/prelude.rs // gen:7c5ffb98aaa3
pub const IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE: u32 = 0x490007; // ucx01000-rust/src/prelude.rs // gen:c9e8f3193400
pub const IOCTL_UCXHUB_ADDRESS0_OWNERSHIP_ACQUIRE: u32 = 0x491007; // ucx01000-rust/src/prelude.rs // gen:1095ebf85b20
pub const IOCTL_UCXHUB_DEFAULT_ENDPOINT_UPDATE: u32 = 0x49103B; // ucx01000-rust/src/prelude.rs // gen:358233e288fa
pub const IOCTL_UCXHUB_DEVICE_ABORT_IO: u32 = 0x491057; // ucx01000-rust/src/prelude.rs // gen:fc24d7ef614d
pub const IOCTL_UCXHUB_DEVICE_ADDRESS: u32 = 0x49101F; // ucx01000-rust/src/prelude.rs // gen:5f5a8c62b147
pub const IOCTL_UCXHUB_DEVICE_DISABLE: u32 = 0x49102B; // ucx01000-rust/src/prelude.rs // gen:72f31e6669fa
pub const IOCTL_UCXHUB_DEVICE_ENABLE: u32 = 0x491017; // ucx01000-rust/src/prelude.rs // gen:497e035caf0c
pub const IOCTL_UCXHUB_DEVICE_HUB_INFO: u32 = 0x491027; // ucx01000-rust/src/prelude.rs // gen:aca33664a823
pub const IOCTL_UCXHUB_DEVICE_PURGE_IO: u32 = 0x49102F; // ucx01000-rust/src/prelude.rs // gen:34e10d572d81
pub const IOCTL_UCXHUB_DEVICE_RESET: u32 = 0x49101B; // ucx01000-rust/src/prelude.rs // gen:5987cc6cc6ed
pub const IOCTL_UCXHUB_DEVICE_START_IO: u32 = 0x491033; // ucx01000-rust/src/prelude.rs // gen:1b91ff9030ed
pub const IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO: u32 = 0x491053; // ucx01000-rust/src/prelude.rs // gen:32e78d6c1f11
pub const IOCTL_UCXHUB_DEVICE_UPDATE: u32 = 0x491023; // ucx01000-rust/src/prelude.rs // gen:2278be63b5f6
pub const IOCTL_UCXHUB_ENDPOINTS_CONFIGURE: u32 = 0x491037; // ucx01000-rust/src/prelude.rs // gen:5b1da4a547a6
pub const IOCTL_UCXHUB_ENDPOINT_RESET: u32 = 0x49103F; // ucx01000-rust/src/prelude.rs // gen:dd7b40cf6f0d
pub const IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS: u32 = 0x49140F; // ucx01000-rust/src/prelude.rs // gen:ddb452381b7b
pub const IOCTL_UCXHUB_QUERY_USB_CAPABILITY: u32 = 0x49104B; // ucx01000-rust/src/prelude.rs // gen:9097692d9a8d
pub const IOCTL_UCXHUB_RESET_PORT_ASYNC: u32 = 0x220FB3; // ucx01000-rust/src/prelude.rs // gen:4636033451b6
pub const IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO: u32 = 0x49100F; // ucx01000-rust/src/prelude.rs // gen:8ac1e166e3e1
pub const IOCTL_UCXHUB_ROOTHUB_GET_30PORT_INFO: u32 = 0x491013; // ucx01000-rust/src/prelude.rs // gen:ef87b95ebd3e
pub const IOCTL_UCXHUB_ROOTHUB_GET_INFO: u32 = 0x49100B; // ucx01000-rust/src/prelude.rs // gen:60e98bba7b99
pub const IOCTL_UCXHUB_SET_FUNCTION_HANDLE_DATA: u32 = 0x49104F; // ucx01000-rust/src/prelude.rs // gen:a150243e8c51
pub const IadBufferTooSmall: HubDescCode = HubDescCode_IadBufferTooSmall; // island enum // gen:ee462cbc6cba
pub const IadCountTooLarge: HubDescCode = HubDescCode_IadCountTooLarge; // island enum // gen:5be5f3fefa00
pub const IadCountZero: HubDescCode = HubDescCode_IadCountZero; // island enum // gen:6dd9239608e1
pub const IadFirstInterfaceTooLarge: HubDescCode = HubDescCode_IadFirstInterfaceTooLarge; // island enum // gen:7a4b48518f5b
pub const IadLengthTooLarge: HubDescCode = HubDescCode_IadLengthTooLarge; // island enum // gen:be97f40e7ba4
pub const IadLengthTooSmall: HubDescCode = HubDescCode_IadLengthTooSmall; // island enum // gen:094f3d9612c4
pub const InsufficentBandwidth: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_InsufficentBandwidth; // island enum // gen:e53ae63aadaa
pub const InsufficentPower: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_InsufficentPower; // island enum // gen:c7f801817933
pub const InterfaceBufferTooSmall: HubDescCode = HubDescCode_InterfaceBufferTooSmall; // island enum // gen:eab1252e4028
pub const InterfaceLengthTooLarge: HubDescCode = HubDescCode_InterfaceLengthTooLarge; // island enum // gen:0a8cff4d0003
pub const InterfaceLengthTooSmall: HubDescCode = HubDescCode_InterfaceLengthTooSmall; // island enum // gen:7b66bca291fd
pub const InterfaceOutOfOrder: HubDescCode = HubDescCode_InterfaceOutOfOrder; // island enum // gen:9a908b1a546d
pub const InterruptAttributesReserved: HubDescCode = HubDescCode_InterruptAttributesReserved; // island enum // gen:95035674b8a7
pub const InterruptInterval: HubDescCode = HubDescCode_InterruptInterval; // island enum // gen:07aa5b842c0e
pub const InterruptMaxPacket: HubDescCode = HubDescCode_InterruptMaxPacket; // island enum // gen:0fe9d9952afc
pub const IsochAtLowSpeed: HubDescCode = HubDescCode_IsochAtLowSpeed; // island enum // gen:e94010484f85
pub const IsochInterval: HubDescCode = HubDescCode_IsochInterval; // island enum // gen:9ce9a5fe23b1
pub const IsochMaxPacket: HubDescCode = HubDescCode_IsochMaxPacket; // island enum // gen:4f42db2d6396
pub const IsochPacketInAlternate0: HubDescCode = HubDescCode_IsochPacketInAlternate0; // island enum // gen:968ce7bd78e6
pub const KeyValueBasicInformation: _KEY_VALUE_INFORMATION_CLASS = _KEY_VALUE_INFORMATION_CLASS_KeyValueBasicInformation; // island enum // gen:53ba8bd7deca
pub const KeyValuePartialInformation: _KEY_VALUE_INFORMATION_CLASS = _KEY_VALUE_INFORMATION_CLASS_KeyValuePartialInformation; // island enum // gen:4cf48db49d43
pub const LastDStateTransitionD3cold: _D3COLD_LAST_TRANSITION_STATUS = _D3COLD_LAST_TRANSITION_STATUS_LastDStateTransitionD3cold; // island enum // gen:18f051fc99d5
pub const LastDStateTransitionD3hot: _D3COLD_LAST_TRANSITION_STATUS = _D3COLD_LAST_TRANSITION_STATUS_LastDStateTransitionD3hot; // island enum // gen:65cc071049a7
pub const LpmSettingChanged: DsmEvent = DsmEvent_LpmSettingChanged; // island enum // gen:131dc993e4ef
pub const MsOs20BytesTooSmall: HubDescCode = HubDescCode_MsOs20BytesTooSmall; // island enum // gen:219bfefd16b4
pub const MsOs20BytesVsSetInfo: HubDescCode = HubDescCode_MsOs20BytesVsSetInfo; // island enum // gen:89d46a271b58
pub const MsOs20CcgpLength: HubDescCode = HubDescCode_MsOs20CcgpLength; // island enum // gen:12a08db312e9
pub const MsOs20CompatibleIdAfterNull: HubDescCode = HubDescCode_MsOs20CompatibleIdAfterNull; // island enum // gen:dc293a3154bb
pub const MsOs20CompatibleIdLength: HubDescCode = HubDescCode_MsOs20CompatibleIdLength; // island enum // gen:de873bfa82f0
pub const MsOs20DuplicateVersion: HubDescCode = HubDescCode_MsOs20DuplicateVersion; // island enum // gen:740013fe3731
pub const MsOs20FeatureOutOfOrder: HubDescCode = HubDescCode_MsOs20FeatureOutOfOrder; // island enum // gen:de95548d8509
pub const MsOs20HeaderLength: HubDescCode = HubDescCode_MsOs20HeaderLength; // island enum // gen:b40e591b9438
pub const MsOs20ModelIdLength: HubDescCode = HubDescCode_MsOs20ModelIdLength; // island enum // gen:8ab0e1a76534
pub const MsOs20ModelIdZero: HubDescCode = HubDescCode_MsOs20ModelIdZero; // island enum // gen:47840c157e31
pub const MsOs20MultipleCcgp: HubDescCode = HubDescCode_MsOs20MultipleCcgp; // island enum // gen:659f77bb03ee
pub const MsOs20MultipleCompatibleId: HubDescCode = HubDescCode_MsOs20MultipleCompatibleId; // island enum // gen:5cd63e69877a
pub const MsOs20MultipleModelId: HubDescCode = HubDescCode_MsOs20MultipleModelId; // island enum // gen:d017a05ca153
pub const MsOs20MultiplePlatform: HubDescCode = HubDescCode_MsOs20MultiplePlatform; // island enum // gen:5699d4842743
pub const MsOs20MultipleResumeTime: HubDescCode = HubDescCode_MsOs20MultipleResumeTime; // island enum // gen:a03d97a9a960
pub const MsOs20MultipleSetHeaders: HubDescCode = HubDescCode_MsOs20MultipleSetHeaders; // island enum // gen:ec48e8f5fe8f
pub const MsOs20NoVersionMatch: HubDescCode = HubDescCode_MsOs20NoVersionMatch; // island enum // gen:1ab197d461ff
pub const MsOs20PastEnd: HubDescCode = HubDescCode_MsOs20PastEnd; // island enum // gen:9ad53be25ade
pub const MsOs20PlatformLength: HubDescCode = HubDescCode_MsOs20PlatformLength; // island enum // gen:22a166dbdac9
pub const MsOs20RegistryDataTooLarge: HubDescCode = HubDescCode_MsOs20RegistryDataTooLarge; // island enum // gen:4c775c931245
pub const MsOs20RegistryDataZero: HubDescCode = HubDescCode_MsOs20RegistryDataZero; // island enum // gen:2aa6ed2a3b53
pub const MsOs20RegistryNameOddOrZero: HubDescCode = HubDescCode_MsOs20RegistryNameOddOrZero; // island enum // gen:830360fadf03
pub const MsOs20RegistryNameTooLarge: HubDescCode = HubDescCode_MsOs20RegistryNameTooLarge; // island enum // gen:84005c4db656
pub const MsOs20RegistryTooSmall: HubDescCode = HubDescCode_MsOs20RegistryTooSmall; // island enum // gen:ca80a7755d0e
pub const MsOs20RegistryType: HubDescCode = HubDescCode_MsOs20RegistryType; // island enum // gen:95290b49021f
pub const MsOs20ResumeRecovery: HubDescCode = HubDescCode_MsOs20ResumeRecovery; // island enum // gen:b168f1c7c6b8
pub const MsOs20ResumeSignaling: HubDescCode = HubDescCode_MsOs20ResumeSignaling; // island enum // gen:d1ee52d55e44
pub const MsOs20ResumeTimeLength: HubDescCode = HubDescCode_MsOs20ResumeTimeLength; // island enum // gen:6408025aa7b1
pub const MsOs20SetHeaderLength: HubDescCode = HubDescCode_MsOs20SetHeaderLength; // island enum // gen:9351adbd7577
pub const MsOs20TotalLengthMismatch: HubDescCode = HubDescCode_MsOs20TotalLengthMismatch; // island enum // gen:38e0a6b2984d
pub const MsOs20VersionMismatch: HubDescCode = HubDescCode_MsOs20VersionMismatch; // island enum // gen:f5a34df3316f
pub const MsOsContainerIdBufferSize: HubDescCode = HubDescCode_MsOsContainerIdBufferSize; // island enum // gen:4b05f0d3bd16
pub const MsOsContainerIdIndex: HubDescCode = HubDescCode_MsOsContainerIdIndex; // island enum // gen:1a0e5a1119f8
pub const MsOsContainerIdLength: HubDescCode = HubDescCode_MsOsContainerIdLength; // island enum // gen:a9e434c422e3
pub const MsOsContainerIdVersion: HubDescCode = HubDescCode_MsOsContainerIdVersion; // island enum // gen:96fb5563e68b
pub const MsOsContainerIdZero: HubDescCode = HubDescCode_MsOsContainerIdZero; // island enum // gen:68bcbd56a729
pub const MsOsExtConfigBufferSize: HubDescCode = HubDescCode_MsOsExtConfigBufferSize; // island enum // gen:abc7f7c89d24
pub const MsOsExtConfigBufferVsLength: HubDescCode = HubDescCode_MsOsExtConfigBufferVsLength; // island enum // gen:51f4e9d5be48
pub const MsOsExtConfigCompatibleId: HubDescCode = HubDescCode_MsOsExtConfigCompatibleId; // island enum // gen:566d518df3fc
pub const MsOsExtConfigFirstInterface: HubDescCode = HubDescCode_MsOsExtConfigFirstInterface; // island enum // gen:aabca834e5b1
pub const MsOsExtConfigIndex: HubDescCode = HubDescCode_MsOsExtConfigIndex; // island enum // gen:c5e290735306
pub const MsOsExtConfigSubCompatibleId: HubDescCode = HubDescCode_MsOsExtConfigSubCompatibleId; // island enum // gen:f71649f17068
pub const MsOsExtConfigVersion: HubDescCode = HubDescCode_MsOsExtConfigVersion; // island enum // gen:8070963bc96e
pub const NoDeviceConnected: _USB_CONNECTION_STATUS = _USB_CONNECTION_STATUS_NoDeviceConnected; // island enum // gen:61cbc03534cb
pub const NoPingResponse: DsmEvent = DsmEvent_NoPingResponse; // island enum // gen:926679fd9868
pub const NormalPagePriority: _MM_PAGE_PRIORITY = _MM_PAGE_PRIORITY_NormalPagePriority; // island enum // gen:1d260ee721fc
pub const PNPBus: _INTERFACE_TYPE = _INTERFACE_TYPE_PNPBus; // island enum // gen:b47ab72ce0ce
pub const PNP_LOCATION_INTERFACE_VERSION: u32 = 1; // legide-rust/src/types_amd64.rs // gen:a616829d32ba
pub const PdBufferTooSmall: HubDescCode = HubDescCode_PdBufferTooSmall; // island enum // gen:3af32660fadb
pub const PdLengthTooLarge: HubDescCode = HubDescCode_PdLengthTooLarge; // island enum // gen:2b235425f517
pub const PdLengthTooSmall: HubDescCode = HubDescCode_PdLengthTooSmall; // island enum // gen:b2b75ba53b24
pub const PdReserved: HubDescCode = HubDescCode_PdReserved; // island enum // gen:b48b6a5019ba
pub const PdoReportedMissing: DsmEvent = DsmEvent_PdoReportedMissing; // island enum // gen:fd334438aaea
pub const PlatformBufferTooSmall: HubDescCode = HubDescCode_PlatformBufferTooSmall; // island enum // gen:bb26edeb0a47
pub const PlatformFeaturesLength: HubDescCode = HubDescCode_PlatformFeaturesLength; // island enum // gen:81def7ffb452
pub const PlatformFeaturesMultiple: HubDescCode = HubDescCode_PlatformFeaturesMultiple; // island enum // gen:8edfbab6ed3f
pub const PlatformFeaturesTooSmall: HubDescCode = HubDescCode_PlatformFeaturesTooSmall; // island enum // gen:348868679322
pub const PlatformFeaturesVersion: HubDescCode = HubDescCode_PlatformFeaturesVersion; // island enum // gen:d2c8df606d4d
pub const PlatformLengthTooSmall: HubDescCode = HubDescCode_PlatformLengthTooSmall; // island enum // gen:1a2a05a6870e
pub const PlatformReserved: HubDescCode = HubDescCode_PlatformReserved; // island enum // gen:c6eb38866623
pub const PlatformUuidZero: HubDescCode = HubDescCode_PlatformUuidZero; // island enum // gen:b90b8044cfaf
pub const PortDisableDone: DsmEvent = DsmEvent_PortDisableDone; // island enum // gen:51842e089e07
pub const PortNowDisabled: DsmEvent = DsmEvent_PortNowDisabled; // island enum // gen:0ff060ee0ff5
pub const PortResetAbortedForSuspend: DsmEvent = DsmEvent_PortResetAbortedForSuspend; // island enum // gen:9c62a595d207
pub const PortResetDone: DsmEvent = DsmEvent_PortResetDone; // island enum // gen:cc058fb40840
pub const PortSuspendDone: DsmEvent = DsmEvent_PortSuspendDone; // island enum // gen:820378f57841
pub const PowerActionHibernate: POWER_ACTION = POWER_ACTION_PowerActionHibernate; // island enum // gen:5b22050e1e29
pub const PowerActionNone: POWER_ACTION = POWER_ACTION_PowerActionNone; // island enum // gen:4f999572feac
pub const PowerActionShutdown: POWER_ACTION = POWER_ACTION_PowerActionShutdown; // island enum // gen:e731593d8e12
pub const PowerActionShutdownOff: POWER_ACTION = POWER_ACTION_PowerActionShutdownOff; // island enum // gen:de539db09aa1
pub const PowerActionShutdownReset: POWER_ACTION = POWER_ACTION_PowerActionShutdownReset; // island enum // gen:4b95b4a337ca
pub const PowerActionSleep: POWER_ACTION = POWER_ACTION_PowerActionSleep; // island enum // gen:d1dc7eb03a15
pub const PowerDeviceD0: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD0; // island enum // gen:62f823c36cb8
pub const PowerDeviceD2: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD2; // island enum // gen:44da9d22c979
pub const PowerDeviceD3: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD3; // island enum // gen:d960128db132
pub const PowerSystemShutdown: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemShutdown; // island enum // gen:2a445e1d4702
pub const PowerSystemSleeping1: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemSleeping1; // island enum // gen:6ed4eae14166
pub const PowerSystemWorking: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemWorking; // island enum // gen:b717fcb39eb9
pub const PsmNoticeDisabled: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeDisabled; // island enum // gen:db2f6b844625
pub const PsmNoticeEnabledOnReconnect: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeEnabledOnReconnect; // island enum // gen:2cd710bfeb16
pub const PsmNoticeFailed: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeFailed; // island enum // gen:14621b0a9c02
pub const PsmNoticeResetComplete: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeResetComplete; // island enum // gen:d8b44ca2386f
pub const PsmNoticeResetRefused: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeResetRefused; // island enum // gen:a904ac15788e
pub const PsmNoticeResetTimedOut: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeResetTimedOut; // island enum // gen:fcde84d36a9e
pub const PsmNoticeResumeRefused: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeResumeRefused; // island enum // gen:612367445b01
pub const PsmNoticeResumeTimedOut: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeResumeTimedOut; // island enum // gen:42bad81ec5b5
pub const PsmNoticeResumed: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeResumed; // island enum // gen:5b1f4b599aa9
pub const PsmNoticeStateDisabled: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeStateDisabled; // island enum // gen:d806c9294132
pub const PsmNoticeStateEnabled: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeStateEnabled; // island enum // gen:031c5eb79af1
pub const PsmNoticeStateSuspended: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeStateSuspended; // island enum // gen:faa76d46a54c
pub const PsmNoticeSuspended: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeSuspended; // island enum // gen:372271edede7
pub const PsmNoticeTimeoutUpdated: _PSM_DEVICE_NOTICE = _PSM_DEVICE_NOTICE_PsmNoticeTimeoutUpdated; // island enum // gen:ef34e6fa9d67
pub const PsmPendingChange: _PSM_PENDING = _PSM_PENDING_PsmPendingChange; // island enum // gen:d63570b1b3cc
pub const PsmPendingError: _PSM_PENDING = _PSM_PENDING_PsmPendingError; // island enum // gen:353f584742ef
pub const PsmPendingNone: _PSM_PENDING = _PSM_PENDING_PsmPendingNone; // island enum // gen:d4b7bdc56f4f
pub const PsmTimerD3ColdReconnect: _PSM_TIMER = _PSM_TIMER_PsmTimerD3ColdReconnect; // island enum // gen:8a8d13390bb2
pub const PsmTimerDebounce: _PSM_TIMER = _PSM_TIMER_PsmTimerDebounce; // island enum // gen:fa09ece4f8ec
pub const PsmTimerOverCurrent: _PSM_TIMER = _PSM_TIMER_PsmTimerOverCurrent; // island enum // gen:76d9065ee25b
pub const PsmTimerPowerOn: _PSM_TIMER = _PSM_TIMER_PsmTimerPowerOn; // island enum // gen:b5beb7c2afaf
pub const PsmTimerReconnect: _PSM_TIMER = _PSM_TIMER_PsmTimerReconnect; // island enum // gen:75b84cf9649a
pub const PsmTimerResetCompletion: _PSM_TIMER = _PSM_TIMER_PsmTimerResetCompletion; // island enum // gen:72f035436f94
pub const PsmTimerResetPoll: _PSM_TIMER = _PSM_TIMER_PsmTimerResetPoll; // island enum // gen:7ecd6d670a8b
pub const PsmTimerResumeCompletion: _PSM_TIMER = _PSM_TIMER_PsmTimerResumeCompletion; // island enum // gen:9359d97fba8f
pub const PsmTimerResumeRecovery: _PSM_TIMER = _PSM_TIMER_PsmTimerResumeRecovery; // island enum // gen:355d9663d7f5
pub const PsmTimerSuperSpeedDisable: _PSM_TIMER = _PSM_TIMER_PsmTimerSuperSpeedDisable; // island enum // gen:caedd4150019
pub const ResetOvercurrent: _USB_NOTIFICATION_TYPE = _USB_NOTIFICATION_TYPE_ResetOvercurrent; // island enum // gen:e6bb3d1a844b
pub const ResetRequest: PortEvent = PortEvent_ResetRequest; // island enum // gen:41e1a8d065ed
pub const ResumeRequest: PortEvent = PortEvent_ResumeRequest; // island enum // gen:c3d567b3c384
pub const SerialNumberBadCharacter: HubDescCode = HubDescCode_SerialNumberBadCharacter; // island enum // gen:9367f66548b3
pub const SetU1Timeout: PortEvent = PortEvent_SetU1Timeout; // island enum // gen:7b37dbc9608b
pub const SetU2Timeout: PortEvent = PortEvent_SetU2Timeout; // island enum // gen:ff9cb07a5fa6
pub const SmEventCritical: _SM_EVENT_CLASS = _SM_EVENT_CLASS_SmEventCritical; // island enum // gen:197c2b70cc35
pub const SmEventRequest: _SM_EVENT_CLASS = _SM_EVENT_CLASS_SmEventRequest; // island enum // gen:6d7071b8945f
pub const SmEventResume: _SM_EVENT_CLASS = _SM_EVENT_CLASS_SmEventResume; // island enum // gen:535e167bbc80
pub const SmResultCall: _SM_RESULT_KIND = _SM_RESULT_KIND_SmResultCall; // island enum // gen:df378ec12dfb
pub const SmResultHandled: _SM_RESULT_KIND = _SM_RESULT_KIND_SmResultHandled; // island enum // gen:929dde619269
pub const SmResultPaused: _SM_RESULT_KIND = _SM_RESULT_KIND_SmResultPaused; // island enum // gen:606a710a9ad0
pub const SmResultReturn: _SM_RESULT_KIND = _SM_RESULT_KIND_SmResultReturn; // island enum // gen:547c06c461d3
pub const SmResultTransition: _SM_RESULT_KIND = _SM_RESULT_KIND_SmResultTransition; // island enum // gen:c8e48cdc6c13
pub const SmResultUnhandled: _SM_RESULT_KIND = _SM_RESULT_KIND_SmResultUnhandled; // island enum // gen:efa2d7c20caa
pub const SmTraceCalled: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceCalled; // island enum // gen:4c093cdce5a2
pub const SmTraceDiscarded: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceDiscarded; // island enum // gen:fdbc12a7294f
pub const SmTraceDispatched: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceDispatched; // island enum // gen:8433289216cc
pub const SmTraceEntered: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceEntered; // island enum // gen:d05ee57a4d8b
pub const SmTracePosted: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTracePosted; // island enum // gen:aaacd7bf6763
pub const SmTraceRejected: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceRejected; // island enum // gen:8fab06877e84
pub const SmTraceResumed: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceResumed; // island enum // gen:2103ac6d8359
pub const SmTraceReturned: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceReturned; // island enum // gen:0c3b6e39157a
pub const SmTraceUnhandled: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceUnhandled; // island enum // gen:44d98e86de57
pub const SmTraceWaitPassive: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceWaitPassive; // island enum // gen:f5c4e16c8e9d
pub const SmTraceWaitTimer: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceWaitTimer; // island enum // gen:63d9d4a53dbe
pub const SsCapAttributesReserved: HubDescCode = HubDescCode_SsCapAttributesReserved; // island enum // gen:30683e56b052
pub const SsCapBufferTooSmall: HubDescCode = HubDescCode_SsCapBufferTooSmall; // island enum // gen:8f3da97c4efd
pub const SsCapFunctionalityNotInSpeeds: HubDescCode = HubDescCode_SsCapFunctionalityNotInSpeeds; // island enum // gen:989c28e9f407
pub const SsCapFunctionalityReserved: HubDescCode = HubDescCode_SsCapFunctionalityReserved; // island enum // gen:4f9c2099f608
pub const SsCapLengthTooLarge: HubDescCode = HubDescCode_SsCapLengthTooLarge; // island enum // gen:13f05b372efd
pub const SsCapLengthTooSmall: HubDescCode = HubDescCode_SsCapLengthTooSmall; // island enum // gen:904197f2f564
pub const SsCapNoSpeeds: HubDescCode = HubDescCode_SsCapNoSpeeds; // island enum // gen:0ec80e93ff21
pub const SsCapSpeedsReserved: HubDescCode = HubDescCode_SsCapSpeedsReserved; // island enum // gen:bbe84c858ee2
pub const SsCapU1TooLarge: HubDescCode = HubDescCode_SsCapU1TooLarge; // island enum // gen:49a2d5cded83
pub const SsCapU2TooLarge: HubDescCode = HubDescCode_SsCapU2TooLarge; // island enum // gen:89ffcbb528bf
pub const SspAttrNotRx: HubDescCode = HubDescCode_SspAttrNotRx; // island enum // gen:c67fffd2ced2
pub const SspAttrNotTx: HubDescCode = HubDescCode_SspAttrNotTx; // island enum // gen:cae738b9740c
pub const SspAttrPairMismatch: HubDescCode = HubDescCode_SspAttrPairMismatch; // island enum // gen:61828d138b17
pub const SspAttrSymmetricMismatch: HubDescCode = HubDescCode_SspAttrSymmetricMismatch; // island enum // gen:5f290e257f03
pub const SspAttrTxMissing: HubDescCode = HubDescCode_SspAttrTxMissing; // island enum // gen:8b9746185f2b
pub const SspCapAttributesReserved: HubDescCode = HubDescCode_SspCapAttributesReserved; // island enum // gen:cd42fa27daa8
pub const SspCapBufferTooSmall: HubDescCode = HubDescCode_SspCapBufferTooSmall; // island enum // gen:d6b2fbafc986
pub const SspCapFunctionalityReserved: HubDescCode = HubDescCode_SspCapFunctionalityReserved; // island enum // gen:a42fc54fa08f
pub const SspCapLengthInvalid: HubDescCode = HubDescCode_SspCapLengthInvalid; // island enum // gen:fce3c1ecbbf2
pub const SspCapLengthTooSmall: HubDescCode = HubDescCode_SspCapLengthTooSmall; // island enum // gen:0fffe8043062
pub const SspCapReservedByte: HubDescCode = HubDescCode_SspCapReservedByte; // island enum // gen:badf4b4806cc
pub const SspCapReservedWord: HubDescCode = HubDescCode_SspCapReservedWord; // island enum // gen:5e2698f15e75
pub const SspCompanionBufferTooSmall: HubDescCode = HubDescCode_SspCompanionBufferTooSmall; // island enum // gen:4f59836e8a57
pub const SspCompanionBytesRange: HubDescCode = HubDescCode_SspCompanionBytesRange; // island enum // gen:541287de16e2
pub const SspCompanionLengthTooLarge: HubDescCode = HubDescCode_SspCompanionLengthTooLarge; // island enum // gen:16e570a31969
pub const SspCompanionLengthTooSmall: HubDescCode = HubDescCode_SspCompanionLengthTooSmall; // island enum // gen:22015ccb1e66
pub const SspCompanionNotSuperSpeed: HubDescCode = HubDescCode_SspCompanionNotSuperSpeed; // island enum // gen:56154a0f15cc
pub const SspCompanionReserved: HubDescCode = HubDescCode_SspCompanionReserved; // island enum // gen:c7ece4065edd
pub const SspCompanionUnexpected: HubDescCode = HubDescCode_SspCompanionUnexpected; // island enum // gen:b8fbdfc5a049
pub const SspMinLaneMismatch: HubDescCode = HubDescCode_SspMinLaneMismatch; // island enum // gen:ca6ffc9d19f9
pub const SspMinSpeedMissing: HubDescCode = HubDescCode_SspMinSpeedMissing; // island enum // gen:0c729e6db479
pub const SspSpeedIdDuplicate: HubDescCode = HubDescCode_SspSpeedIdDuplicate; // island enum // gen:4687300370b7
pub const StatusChanged: PortEvent = PortEvent_StatusChanged; // island enum // gen:08079a5c8d68
pub const StringBufferTooSmall: HubDescCode = HubDescCode_StringBufferTooSmall; // island enum // gen:88068d39ed63
pub const StringLengthOdd: HubDescCode = HubDescCode_StringLengthOdd; // island enum // gen:b38a1a545b9f
pub const StringLengthTooLarge: HubDescCode = HubDescCode_StringLengthTooLarge; // island enum // gen:427e283f2296
pub const StringLengthTooSmall: HubDescCode = HubDescCode_StringLengthTooSmall; // island enum // gen:929aa2cbcfcf
pub const StringLengthVsBytes: HubDescCode = HubDescCode_StringLengthVsBytes; // island enum // gen:fdee3965f149
pub const StringWrongType: HubDescCode = HubDescCode_StringWrongType; // island enum // gen:22fbe06a7829
pub const SuspendRequest: PortEvent = PortEvent_SuspendRequest; // island enum // gen:880a878186a3
pub const TriStateFalse: _TRISTATE = _TRISTATE_TriStateFalse; // island enum // gen:9561f5cf2f6d
pub const TriStateTrue: _TRISTATE = _TRISTATE_TriStateTrue; // island enum // gen:7e8e495356d3
pub const USB_NODE_INFO_SIG: u32 = 0x5553424E; // ucx01000-rust/src/prelude.rs // gen:7e5d46d00ec9
pub const UcxControllerParentBusTypeAcpi: _UCX_CONTROLLER_PARENT_BUS_TYPE = _UCX_CONTROLLER_PARENT_BUS_TYPE_UcxControllerParentBusTypeAcpi; // island enum // gen:672dafce56cc
pub const UcxControllerParentBusTypePci: _UCX_CONTROLLER_PARENT_BUS_TYPE = _UCX_CONTROLLER_PARENT_BUS_TYPE_UcxControllerParentBusTypePci; // island enum // gen:eed9571db1bc
pub const UcxHubWorkItemDefault: _UCXHUB_WORKITEM_ENQUEUE_OPTIONS = _UCXHUB_WORKITEM_ENQUEUE_OPTIONS_UcxHubWorkItemDefault; // island enum // gen:576b0f5f1494
pub const UcxHubWorkItemForwardProgressNotRequired: _UCXHUB_WORKITEM_ENQUEUE_OPTIONS = _UCXHUB_WORKITEM_ENQUEUE_OPTIONS_UcxHubWorkItemForwardProgressNotRequired; // island enum // gen:72e740820315
pub const Usb20CapBufferTooSmall: HubDescCode = HubDescCode_Usb20CapBufferTooSmall; // island enum // gen:fd09a54f9753
pub const Usb20CapLengthTooLarge: HubDescCode = HubDescCode_Usb20CapLengthTooLarge; // island enum // gen:7fd86c0f0f86
pub const Usb20CapLengthTooSmall: HubDescCode = HubDescCode_Usb20CapLengthTooSmall; // island enum // gen:121a5436c570
pub const Usb20CapReserved: HubDescCode = HubDescCode_Usb20CapReserved; // island enum // gen:dfffb29bb88b
pub const Usb20Hub: _USB_HUB_TYPE = _USB_HUB_TYPE_Usb20Hub; // island enum // gen:bf5ccdcedad7
pub const Usb30Hub: _USB_HUB_TYPE = _USB_HUB_TYPE_Usb30Hub; // island enum // gen:8d99edc5fb1c
pub const UsbFullSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbFullSpeed; // island enum // gen:00166c38ec10
pub const UsbHighSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbHighSpeed; // island enum // gen:46a6d0746351
pub const UsbHub: _USB_HUB_NODE = _USB_HUB_NODE_UsbHub; // island enum // gen:590af56270c0
pub const UsbLowSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbLowSpeed; // island enum // gen:35631f33ce68
pub const UsbRootHub: _USB_HUB_TYPE = _USB_HUB_TYPE_UsbRootHub; // island enum // gen:ec48f86bb3e1
pub const UsbSuperSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbSuperSpeed; // island enum // gen:747ca3383a6b
pub const UsbdPipeTypeControl: _USBD_PIPE_TYPE = _USBD_PIPE_TYPE_UsbdPipeTypeControl; // island enum // gen:342f3ae41f7b
pub const WDF_DISPATCH_IRP_TO_IO_QUEUE_PREPROCESSED_IRP: _WDF_DISPATCH_IRP_TO_IO_QUEUE_FLAGS = 2; // ucx01000-rust/src/prelude.rs // gen:5d81cbd48693
pub const WDF_REQUEST_REUSE_NO_FLAGS: _WDF_REQUEST_REUSE_FLAGS = 0; // ucx01000-rust/src/prelude.rs // gen:abf0ba3b09d9
pub const WDF_REQUEST_SEND_OPTION_SYNCHRONOUS: _WDF_REQUEST_SEND_OPTIONS_FLAGS = 2; // ucx01000-rust/src/prelude.rs // gen:117b9b94a015
pub const WarmResetRequest: PortEvent = PortEvent_WarmResetRequest; // island enum // gen:339456354c93
extern "C" {
    pub fn RtlStringCbPrintfExW( pszDest: PWSTR, cbDest: usize, ppszDestEnd: *mut PWSTR, pcbRemaining: *mut usize, dwFlags: u32, pszFormat: *const u16, ... ) -> i32; // usbport-rust/src/pnp.rs // gen:3e6a4f2d609f
    pub fn _wcsnicmp(s1: *const u16, s2: *const u16, n: usize) -> i32; // oleaut32-rust/src/varformat.rs // gen:7b9a1d5bed22
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::usbhub3::portacpi_cpp_h::HubAcpiReadPortAttributes;
pub use crate::usbhub3::hubutil_cpp_h::HubAllocateHubNumber;
pub use crate::usbhub3::entry_cpp_h::HubApplyDisableOnSoftRemove;
pub use crate::usbhub3::entry_cpp_h::HubApplyDisableSelectiveSuspendUI;
pub use crate::usbhub3::entry_cpp_h::HubApplyDisableUxdSupport;
pub use crate::usbhub3::entry_cpp_h::HubApplyEnableDiagnosticMode;
pub use crate::usbhub3::entry_cpp_h::HubApplyEnableExtendedValidation;
pub use crate::usbhub3::entry_cpp_h::HubApplyMsOsDescriptorMode;
pub use crate::usbhub3::entry_cpp_h::HubApplyPreventSuperSpeedDebounce;
pub use crate::usbhub3::entry_cpp_h::HubApplyWakeOnConnectUI;
pub use crate::usbhub3::hubdescval_cpp_h::HubCheckUsb2HubDescriptor;
pub use crate::usbhub3::hubdescval_cpp_h::HubCheckUsb3HubDescriptor;
pub use crate::usbhub3::devconfig_cpp_h::HubChildCollectForDisable;
pub use crate::usbhub3::devhcd_cpp_h::HubChildSetPdo;
pub use crate::usbhub3::devlpm_cpp_h::HubChildU2ForEnumerated;
pub use crate::usbhub3::hubreq_cpp_h::HubClearTtBuffer;
pub use crate::usbhub3::portconn_cpp_h::HubConnectorFindCompanion;
pub use crate::usbhub3::portconn_cpp_h::HubConnectorLock;
pub use crate::usbhub3::portconn_cpp_h::HubConnectorMapPorts;
pub use crate::usbhub3::portconn_cpp_h::HubConnectorNodeForPort;
pub use crate::usbhub3::portconn_cpp_h::HubConnectorUnlock;
pub use crate::usbhub3::portconn_cpp_h::HubConnectorUnmapPorts;
pub use crate::usbhub3::errreport_cpp_h::HubCreateReport;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckBos;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckBosHeader;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckConfiguration;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckDevice;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckMsOs20Set;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckMsOsContainerId;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckMsOsContainerIdHeader;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckMsOsExtConfig;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckMsOsExtConfigHeader;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckMsOsString;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckSerialNumber;
pub use crate::usbhub3::desccheck_cpp_h::HubDescCheckString;
pub use crate::usbhub3::desccheck_cpp_h::HubDescFindInterface;
pub use crate::usbhub3::desccheck_cpp_h::HubDescInitDeviceContext;
pub use crate::usbhub3::desccheck_cpp_h::HubDescLog;
pub use crate::usbhub3::desccheck_cpp_h::HubDescNextMsOs20;
pub use crate::usbhub3::devreq_h_h::HubDeviceBytesReturned;
pub use crate::usbhub3::hubdrom_cpp_h::HubDromReportFirmwareUpdateDevice;
pub use crate::usbhub3::childpdo_cpp_h::HubEvtBandwidthRetryTimer;
pub use crate::usbhub3::hubioctl_cpp_h::HubEvtIoDeviceControl;
pub use crate::usbhub3::hubioctl_cpp_h::HubEvtIoInternalDeviceControl;
pub use crate::usbhub3::cpp_classes::HubFdo__m_HubDescriptor;
pub use crate::usbhub3::devreq_cpp_h::HubFindPipeByHandle;
pub use crate::usbhub3::devdesc_cpp_h::HubFreeBillboardInfo;
pub use crate::usbhub3::hubid_cpp_h::HubIdAssignPdoIds;
pub use crate::usbhub3::hubid_cpp_h::HubIdBuildCompatibleIds;
pub use crate::usbhub3::hubid_cpp_h::HubIdBuildHardwareIds;
pub use crate::usbhub3::hubid_cpp_h::HubIdFreeDeviceIds;
pub use crate::usbhub3::hubid_cpp_h::HubIdGetSerialNumberText;
pub use crate::usbhub3::hubid_cpp_h::HubIdLanguageSupported;
pub use crate::usbhub3::hubid_cpp_h::HubIdListCopy;
pub use crate::usbhub3::hubid_cpp_h::HubIdListFree;
pub use crate::usbhub3::hubid_cpp_h::HubIdQueryDeviceText;
pub use crate::usbhub3::entry_cpp_h::HubIsWinPe;
pub use crate::usbhub3::hubreq_h_h::HubLinkState;
pub use crate::usbhub3::hubdescval_cpp_h::HubLogConfigTotalLengthMismatch;
pub use crate::usbhub3::childpdo_cpp_h::HubNoPingResponse;
pub use crate::usbhub3::entry_cpp_h::HubNotifyBootDeviceRemoval;
pub use crate::usbhub3::suspend_cpp_h::HubPdoCreateIdleWorkItem;
pub use crate::usbhub3::bootdev_cpp_h::HubPdoEvtUsageNotificationEx;
pub use crate::usbhub3::suspend_cpp_h::HubPdoSubmitIdleRequest;
pub use crate::usbhub3::devhcd_cpp_h::HubQueryControllerName;
pub use crate::usbhub3::devhcd_cpp_h::HubQueryDeviceBusInfo;
pub use crate::usbhub3::hubregistry_cpp_h::HubReadHubRegistryValues;
pub use crate::usbhub3::hubregistry_cpp_h::HubReadUsb4HostName;
pub use crate::usbhub3::entry_cpp_h::HubReadUxdPolicy;
pub use crate::usbhub3::hubutil_cpp_h::HubReleaseHubNumber;
pub use crate::usbhub3::devdesc_cpp_h::HubReleaseTransferState;
pub use crate::usbhub3::hubioctl_cpp_h::HubReportPnpProblem;
pub use crate::usbhub3::ucxlink_cpp_h::HubRequestReservedIo;
pub use crate::usbhub3::hubsha1_cpp_h::HubSha1Final;
pub use crate::usbhub3::hubsha1_cpp_h::HubSha1Init;
pub use crate::usbhub3::hubsha1_cpp_h::HubSha1Update;
pub use crate::usbhub3::errreport_cpp_h::HubSubmitLiveDump;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4AcquireHostPower;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4AssignPortMappings;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4CloseAllHosts;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4Initialize;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4MapDvsecHosts;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4NeedsHostPower;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4RegisterNotification;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4ReleaseHostPower;
pub use crate::usbhub3::hubtunnel_cpp_h::HubUsb4UnregisterNotification;
pub use crate::usbhub3::hubregistry_cpp_h::HubUxdShutdownCleanup;
pub use crate::usbhub3::hubdescval_cpp_h::HubValidateHubConfiguration;
pub use crate::usbhub3::hubutil_cpp_h::HubWaitForPnpEvent;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiNotifyBootSurpriseRemoval;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiNotifyEnumerationFailure;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiNotifyHubNestedTooDeeply;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiNotifyInsufficientBandwidth;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiNotifyInsufficientPower;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiNotifyOverCurrent;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiRegister;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiRegisterBootSurpriseRemoval;
pub use crate::usbhub3::hubwmi_cpp_h::HubWmiRegisterDevice;
pub use crate::usbhub3::bootdev_cpp_h::PFN_HUB_BOOT_DEVICE_READY;
// ==== end cross-TU definitions ====

// ==== port resolve: substrate helpers (generated) ====
pub use ntkrnl_sys::mm::ALIGN_UP_BY;
pub use ntkrnl_sys::ddk::ExAllocatePoolWithTag;
pub use ntkrnl_sys::ddk::ExFreePoolWithTag;
pub use ntkrnl_sys::inline::common::InitializeListHead;
pub use ntkrnl_sys::inline::common::InsertTailList;
pub use ntkrnl_sys::ddk::IoAcquireRemoveLockEx;
pub use ntkrnl_sys::driver_ddk::IoCallDriver;
pub use ntkrnl_sys::driver_ddk::IoCompleteRequest;
pub use ntkrnl_sys::ddk::IoReleaseRemoveLockAndWaitEx;
pub use ntkrnl_sys::ddk::IoReleaseRemoveLockEx;
pub use ntkrnl_sys::inline::common::IsListEmpty;
pub use ntkrnl_sys::ddk::KeBugCheckEx;
pub use ntkrnl_sys::ddk::KeClearEvent;
#[cfg(not(target_arch = "x86_64"))]
pub use ntkrnl_sys::ddk::KeGetCurrentIrql;
#[cfg(target_arch = "x86_64")]
pub use ntkrnl_sys::ke::KeGetCurrentIrql;
#[cfg(target_arch = "x86_64")]
pub use ntkrnl_sys::inline::tier1::KeGetCurrentThread;
#[cfg(not(target_arch = "x86_64"))]
pub use ntkrnl_sys::mm::KeGetCurrentThread;
pub use ntkrnl_sys::inline::ke::KeQueryInterruptTime;
pub use ntkrnl_sys::ddk::KeSetEvent;
pub use ntkrnl_sys::NT_ASSERT;
pub use ntkrnl_sys::NT_ASSERTMSG;
pub use ntkrnl_sys::mm::NonPagedPool;
pub use ntkrnl_sys::mm::PagedPool;
pub use ntkrnl_sys::inline::common::RemoveEntryList;
pub use ntkrnl_sys::inline::common::RemoveHeadList;
pub use ntkrnl_sys::inline::common::RtlEqualMemory;
pub use ntkrnl_sys::inline::common::RtlInitEmptyUnicodeString;
pub use ntkrnl_sys::ddk::RtlSetBit;
pub use ntkrnl_sys::constants::STATUS_BUFFER_OVERFLOW;
pub use ntkrnl_sys::constants::STATUS_BUFFER_TOO_SMALL;
pub use ntkrnl_sys::constants::STATUS_INVALID_PARAMETER;
pub use ntkrnl_sys::constants::STATUS_OBJECT_NAME_COLLISION;
pub use ntkrnl_sys::constants::STATUS_OBJECT_NAME_NOT_FOUND;
pub use ntkrnl_sys::constants::STATUS_PENDING;
pub use ntkrnl_sys::constants::STATUS_TIMEOUT;
pub use ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
// ==== end substrate helpers ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use ddk_macros_rust::{Int32x32To64, KeQueryTickCount, MmGetSystemAddressForMdl, MmGetSystemAddressForMdlSafe, NdisAcquireSpinLock, NdisChainBufferAtBack, NdisChainBufferAtFront, NdisCopyLookaheadData, NdisDprAcquireSpinLock, NdisDprReleaseSpinLock, NdisGetFirstBufferFromPacketSafe, NdisInterruptLatched, NdisInterruptLevelSensitive, NdisQueryBuffer, NdisReleaseSpinLock, PROTOCOL_RESERVED_SIZE_IN_PACKET, RTL_CONSTANT_OBJECT_ATTRIBUTES, TdiBuildAccept, TdiBuildAction, TdiBuildAssociateAddress, TdiBuildBaseIrp, TdiBuildConnect, TdiBuildDisassociateAddress, TdiBuildDisconnect, TdiBuildInternalDeviceControlIrp, TdiBuildListen, TdiBuildQueryInformation, TdiBuildReceive, TdiBuildReceiveDatagram, TdiBuildSend, TdiBuildSendDatagram, TdiBuildSetEventHandler, TdiBuildSetInformation, __tdi_request};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
// ==== end port externs ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static GUID_BUS_TYPE_USB: GUID = GUID { Data1: 0x9d7debbc, Data2: 0xc85d, Data3: 0x11d1, Data4: [0x9e, 0xb4, 0x00, 0x60, 0x08, 0xc3, 0xa1, 0x9a] };
#[no_mangle]
pub static GUID_D3COLD_SUPPORT_INTERFACE: GUID = GUID { Data1: 0xb38290e5, Data2: 0x3cd0, Data3: 0x4f9d, Data4: [0x99, 0x37, 0xf5, 0xfe, 0x2b, 0x44, 0xd4, 0x7a] };
#[no_mangle]
pub static GUID_DEVICE_INTERFACE_ARRIVAL: GUID = GUID { Data1: 0xcb3a4004, Data2: 0x46f0, Data3: 0x11d0, Data4: [0xb0, 0x8f, 0x00, 0x60, 0x97, 0x13, 0x05, 0x3f] };
#[no_mangle]
pub static GUID_DEVINTERFACE_USB_DEVICE: GUID = GUID { Data1: 0xA5DCBF10, Data2: 0x6530, Data3: 0x11D2, Data4: [0x90, 0x1F, 0x00, 0xC0, 0x4F, 0xB9, 0x51, 0xED] };
#[no_mangle]
pub static GUID_DEVINTERFACE_USB_HUB: GUID = GUID { Data1: 0xF18A0E88, Data2: 0xc30C, Data3: 0x11D0, Data4: [0x88, 0x15, 0x00, 0xA0, 0xC9, 0x06, 0xBE, 0xD8] };
#[no_mangle]
pub static GUID_PNP_LOCATION_INTERFACE: GUID = GUID { Data1: 0x70211b0e, Data2: 0x0afb, Data3: 0x47db, Data4: [0xaf, 0xc1, 0x41, 0x0b, 0xf8, 0x42, 0x49, 0x7a] };
#[no_mangle]
pub static GUID_UCXHUB_PARENT_INTERFACE: GUID = GUID { Data1: 0xa9264c93, Data2: 0xeccd, Data3: 0x4b40, Data4: [0x92, 0x9b, 0xb3, 0x54, 0xf1, 0xe9, 0xa2, 0xdc] };
#[no_mangle]
pub static GUID_UCXHUB_STACK_INTERFACE: GUID = GUID { Data1: 0x4fb2b0e1, Data2: 0x5fdd, Data3: 0x4dab, Data4: [0xa6, 0x00, 0x5e, 0x15, 0x16, 0xbb, 0xd8, 0xa7] };
#[no_mangle]
pub static GUID_USBD_CLIENT_INTERFACE: GUID = GUID { Data1: 0xdeee98ea, Data2: 0xc0a1, Data3: 0x42c3, Data4: [0x97, 0x38, 0xa0, 0x46, 0x06, 0xc8, 0x4e, 0x93] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_DEVICE_CONNECTION_HIGH_SPEED_COMPATIBLE: GUID = GUID { Data1: 0x81a885a6, Data2: 0xf239, Data3: 0x42a2, Data4: [0x83, 0x97, 0xa5, 0xd9, 0x5b, 0xea, 0x69, 0x53] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_DEVICE_CONNECTION_SUPER_SPEED_COMPATIBLE: GUID = GUID { Data1: 0x8a2f776c, Data2: 0x9bd0, Data3: 0x4f29, Data4: [0x97, 0x71, 0xc7, 0xa3, 0x88, 0x46, 0xd4, 0xc7] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_FUNCTION_SUSPEND: GUID = GUID { Data1: 0xf4563183, Data2: 0xd66e, Data3: 0x42bd, Data4: [0xbd, 0x53, 0x1a, 0xc7, 0xb0, 0x4c, 0xd5, 0x9d] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_HIGH_BANDWIDTH_ISOCH: GUID = GUID { Data1: 0x9c8a8a27, Data2: 0x15f9, Data3: 0x42e3, Data4: [0xa3, 0x56, 0xcd, 0xa6, 0xae, 0x97, 0xa8, 0xc8] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_SELECTIVE_SUSPEND: GUID = GUID { Data1: 0x755c630d, Data2: 0xc8a0, Data3: 0x4765, Data4: [0x94, 0x6f, 0x90, 0xcc, 0x70, 0x38, 0x56, 0xa4] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_SSP_ISOCH_PIPE_FLAGS: GUID = GUID { Data1: 0x59819125, Data2: 0x33a3, Data3: 0x421a, Data4: [0xa5, 0xdd, 0x37, 0x63, 0x9f, 0x30, 0xb9, 0x3e] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_STATIC_STREAMS: GUID = GUID { Data1: 0x09051e1f, Data2: 0x0dc9, Data3: 0x4e6b, Data4: [0x8b, 0x12, 0x96, 0x0c, 0xbd, 0x81, 0xaa, 0x8f] };
#[no_mangle]
pub static GUID_USB_WMI_NODE_INFO: GUID = GUID { Data1: 0x9c179357, Data2: 0xdc7a, Data3: 0x4f41, Data4: [0xb6, 0x6b, 0x32, 0x3b, 0x9d, 0xdc, 0xb5, 0xb1] };
#[no_mangle]
pub static GUID_USB_WMI_STD_DATA: GUID = GUID { Data1: 0x4E623B20, Data2: 0xCB14, Data3: 0x11D1, Data4: [0xB3, 0x31, 0x00, 0xA0, 0xC9, 0x59, 0xBB, 0xD2] };
#[no_mangle]
pub static USB_BUS_INTERFACE_USBDI_GUID: GUID = GUID { Data1: 0xb1a96a13, Data2: 0x3de0, Data3: 0x4574, Data4: [0x9b, 0x1, 0xc0, 0x8f, 0xea, 0xb3, 0x18, 0xd6] };
// ==== end INITGUID storage ====
// The module's WDF context getters (wdf_contexts.rs).
pub use crate::usbhub3::wdf_contexts::*;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! ACPI_ENUM_CHILD_NEXT { ($p0:expr $(,)?) => { ((((($p0) as PUCHAR)).wrapping_add((((2 * core::mem::size_of::<ULONG>()) + (((*$p0).NameLength) as usize))) as usize)) as PACPI_ENUM_CHILD) }; } // gen:9aeac39d838c
// acpiioct.h ACPI_METHOD_NEXT_ARGUMENT, hand-ported: the generated `?:` gave its arms usize and USHORT.
#[macro_export] macro_rules! ACPI_METHOD_NEXT_ARGUMENT { ($p0:expr $(,)?) => {{ let a = ($p0) as PACPI_METHOD_ARGUMENT; let n = (*a).DataLength as usize; let n = if core::mem::size_of::<ULONG>() > n { core::mem::size_of::<ULONG>() } else { n }; (a as PUCHAR).wrapping_add(core::mem::offset_of!(ACPI_METHOD_ARGUMENT, __bindgen_anon_1.Data) + n) as PACPI_METHOD_ARGUMENT }}; }
#[macro_export] macro_rules! MmLockPagableCodeSection { ($p0:expr $(,)?) => { MmLockPagableDataSection((($p0) as _)) }; } // gen:369f10e506bb
#[macro_export] macro_rules! SM_BREAK { ($p0:expr $(,)?) => { ntkrnl_sys::NT_ASSERTMSG!($p0, FALSE) }; } // gen:366f7b0f24f3
#[macro_export] macro_rules! USB_ENDPOINT_DIRECTION_IN { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0x80i32)) }; } // gen:e9cb56a3cb0b
#[macro_export] macro_rules! va_end { ($p0:expr $(,)?) => { __builtin_va_end((($p0) as _)) }; } // gen:70e72d575819
#[macro_export] macro_rules! va_start { ($p0:expr, $p1:expr $(,)?) => { __builtin_va_start((($p0) as _), (($p1) as _)) }; } // gen:ce7a1aa01504
pub const ANSI_NULL: CHAR = ((0) as CHAR); // gen:c71ec491a7a6
pub const DEVPROP_FALSE: DEVPROP_BOOLEAN = 0x0usize as DEVPROP_BOOLEAN; // gen:4220040138bd
pub const HUB_TRANSPORT_REGISTRATION_SIZE: usize = ((core::mem::size_of::<ULONG>() + core::mem::size_of::<PVOID>()) + 24usize); // gen:3f419f0e63fa
pub const HUB_USB4_REFERENCE_PREFIX: *const u16 = (&[0x0055, 0x0073, 0x0062, 0x0034, 0x002d, 0x0048, 0x006f, 0x0073, 0x0074, 0x002d, 0x0049, 0x006e, 0x0074, 0x0065, 0x0072, 0x0066, 0x0061, 0x0063, 0x0065, 0x002d, 0x0000u16]).as_ptr(); // L"Usb4-Host-Interface-" // gen:dc2aab539fcd
pub const LOCALE_NEUTRAL: ULONG = ((((((((0x0) as USHORT)) as ULONG) << 16) | ((((((((((0x00) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as ULONG))) as ULONG); // gen:1a9f960a0e8d
pub const STATUS_ACPI_FATAL: NTSTATUS = 0xc0140006usize as NTSTATUS; // gen:cbcd346357d2
pub const STATUS_ACPI_INCORRECT_ARGUMENT_COUNT: NTSTATUS = 0xc014000busize as NTSTATUS; // gen:26a284edfd5d
pub const STATUS_ACPI_INVALID_ARGTYPE: NTSTATUS = 0xc0140008usize as NTSTATUS; // gen:7254ac1bad09
pub const STATUS_ACPI_INVALID_DATA: NTSTATUS = 0xc014000fusize as NTSTATUS; // gen:00e360a24df2
pub const STATUS_ACPI_INVALID_OBJTYPE: NTSTATUS = 0xc0140009usize as NTSTATUS; // gen:532c8a21f905
pub const STATUS_ADAPTER_HARDWARE_ERROR: NTSTATUS = 0xc00000c2usize as NTSTATUS; // gen:3ddc76d6c97e
pub const STATUS_CONTINUE_COMPLETION: NTSTATUS = 0x0usize as NTSTATUS; // gen:a462ff67a0bb
pub const STATUS_DEVICE_BUSY: NTSTATUS = 0x80000011usize as NTSTATUS; // gen:e4f59e0b618b
pub const STATUS_INTEGER_OVERFLOW: NTSTATUS = 0xc0000095usize as NTSTATUS; // gen:e4fbc606dc15
pub const STATUS_INVALID_DEVICE_STATE: NTSTATUS = 0xc0000184usize as NTSTATUS; // gen:c423c009ad26
pub const STATUS_INVALID_HW_PROFILE: NTSTATUS = 0xc0000260usize as NTSTATUS; // gen:22c41593180f
pub const STATUS_MORE_PROCESSING_REQUIRED: NTSTATUS = 0xc0000016usize as NTSTATUS; // gen:7171c861abd9
pub const STATUS_NO_CALLBACK_ACTIVE: NTSTATUS = 0xc0000258usize as NTSTATUS; // gen:d0c8d4e3c9e0
pub const STATUS_POWER_STATE_INVALID: NTSTATUS = 0xc00002d3usize as NTSTATUS; // gen:e305404b2099
pub const UCX_SIZE_ABORT: usize = core::mem::size_of::<USBDEVICE_ABORTIO>(); // gen:24e7e4a05ae0
pub const UCX_SIZE_ADDRESS: usize = core::mem::size_of::<USBDEVICE_ADDRESS>(); // gen:4476bbeea48b
pub const UCX_SIZE_ADDRESS0: usize = core::mem::size_of::<ADDRESS0_OWNERSHIP_ACQUIRE>(); // gen:c819b5075c39
pub const UCX_SIZE_CONFIGURE: usize = core::mem::size_of::<ENDPOINTS_CONFIGURE>(); // gen:b76ebc3b71b4
pub const UCX_SIZE_DISABLE: usize = core::mem::size_of::<USBDEVICE_DISABLE>(); // gen:88fac44bf998
pub const UCX_SIZE_ENABLE: usize = core::mem::size_of::<USBDEVICE_ENABLE>(); // gen:73bcbc2d9c92
pub const UCX_SIZE_EP0_UPDATE: usize = core::mem::size_of::<DEFAULT_ENDPOINT_UPDATE>(); // gen:ef1f50297488
pub const UCX_SIZE_EP_RESET: usize = core::mem::size_of::<ENDPOINT_RESET>(); // gen:0f45b1a7eb49
pub const UCX_SIZE_PURGE: usize = core::mem::size_of::<USBDEVICE_PURGEIO>(); // gen:236f2e215e7f
pub const UCX_SIZE_RESET: usize = core::mem::size_of::<USBDEVICE_RESET>(); // gen:074b555fb075
pub const UCX_SIZE_START: usize = core::mem::size_of::<USBDEVICE_STARTIO>(); // gen:744a6e9a2ef9
pub const UCX_SIZE_UPDATE: usize = core::mem::size_of::<USBDEVICE_UPDATE>(); // gen:6a3b28801a12
pub const USBD_STATUS_BAD_ENDPOINT_ADDRESS: USBD_STATUS = 0xc0100009usize as USBD_STATUS; // gen:505c1cab7ae3
pub const USBD_STATUS_BUFFER_TOO_SMALL: USBD_STATUS = 0xc0003000usize as USBD_STATUS; // gen:5831c4db4fb1
pub const USBD_STATUS_INTERFACE_NOT_FOUND: USBD_STATUS = 0xc0004000usize as USBD_STATUS; // gen:2b4f43a92118
pub const USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR: USBD_STATUS = 0xc0000f00usize as USBD_STATUS; // gen:091532bfeabb
pub const USBD_STATUS_INVALID_PIPE_FLAGS: USBD_STATUS = 0xc0005000usize as USBD_STATUS; // gen:59d2384bb4e3
pub const USBD_STATUS_NO_BANDWIDTH: USBD_STATUS = 0x80000700usize as USBD_STATUS; // gen:20adc34dd800
pub const USBD_STATUS_SET_CONFIG_FAILED: USBD_STATUS = 0xc0002000usize as USBD_STATUS; // gen:9030130a2f7d
pub const USBD_STATUS_STALL_PID: USBD_STATUS = 0xc0000004usize as USBD_STATUS; // gen:0ef0bc5df940
pub use crate::{ACPI_ENUM_CHILD_NEXT, ACPI_METHOD_NEXT_ARGUMENT, MmLockPagableCodeSection, SM_BREAK, USB_ENDPOINT_DIRECTION_IN, va_end, va_start};
// ==== end SDK header macros ====

// ---- hand ports of usbhub3's own macros (above the generated block, so a replay keeps them)
// desccheck.cpp:124: `#define HUB_DESC_NAME(Code) case HubDescCode::Code: return #Code`.
// The translation writes the `case` as the match arm itself, so the macro is the arm's VALUE:
// the code's name as a C string, which is what `#Code` returns.
#[allow(unused_macros)]
macro_rules! HUB_DESC_NAME {
    ($code:ident $(,)?) => {
        concat!(stringify!($code), "\0").as_ptr() as PCSTR
    };
}
#[allow(unused_imports)]
pub(crate) use HUB_DESC_NAME;
// hubwmi.cpp:31: `#define HUB_WMI_FIELD(Info, Field) ((PUCHAR)(Info) +
// FIELD_OFFSET(USB_DEVICE_NODE_INFO, Field))`. Field is a member PATH
// (`HubDeviceInfo.PortInfo`), which the bought rule's `$field:ident` refused.
#[allow(unused_macros)]
macro_rules! HUB_WMI_FIELD {
    ($info:expr, $($field:ident).+ $(,)?) => {
        (($info) as PUCHAR).wrapping_add(core::mem::offset_of!(USB_DEVICE_NODE_INFO, $($field).+))
    };
}
#[allow(unused_imports)]
pub(crate) use HUB_WMI_FIELD;
// hubid.cpp:98: `VOID HubIdText::Format(PCWSTR Format, ...)` -- C-variadic, forwarding its
// va_list to RtlStringCbVPrintfW. Stable Rust can neither define nor call a variadic method, so
// cppapp's variadic_method_calls turns `Text.Format(fmt, a, b)` into this, which is the same
// print with the arguments in hand: RtlStringCbPrintfW over the member buffer.
#[allow(unused_macros)]
macro_rules! HubIdText_Format {
    ($text:expr, $fmt:expr $(, $arg:expr)* $(,)?) => {{
        let t: *mut HubIdText = core::ptr::addr_of_mut!($text);
        (*t).Status = RtlStringCbPrintfW!(
            (*t).Buffer.as_mut_ptr(),
            core::mem::size_of_val(&(*t).Buffer),
            $fmt
            $(, $arg)*
        );
    }};
}
#[allow(unused_imports)]
pub(crate) use HubIdText_Format;

/// hubucx.h FORCEINLINE `UcxHubUpdateTunnelAnswer`: the tunnel answer overlays the update's
/// `Reserved` member.
#[inline]
pub unsafe extern "system" fn UcxHubUpdateTunnelAnswer(
    Update: PUSBDEVICE_UPDATE,
) -> PUCXHUB_UPDATE_TUNNEL_ANSWER {
    core::ptr::addr_of_mut!((*Update).Reserved) as PUCXHUB_UPDATE_TUNNEL_ANSWER
}

// ntoskrnl exports `wcschr` (cdecl); the .cpp TUs see C++'s const-overload pair, from which no
// prototype is extracted, so resolve names it for hand declaration.
extern "C" {
    pub fn wcschr(s: *const WCHAR, c: WCHAR) -> *mut WCHAR;
}

// ntstrsafe.h inlines, from the shared port rather than re-transcribed per module.
pub use strsafe_rust::ntstrsafe::RtlStringCbLengthW;
#[allow(unused_imports)]
pub(crate) use strsafe_rust::RtlStringCbPrintfExW;

// Both `crate::types::*` (the island) and `ntkrnl_sys::ddk::*` declare the ntoskrnl export;
// two glob imports of one name are ambiguous (E0659), so name the substrate's explicitly.
pub use ntkrnl_sys::ddk::MmLockPagableDataSection;

/// xdk/rtlfuncs.h: RtlCheckBit is a FORCEINLINE on amd64 (bindgen declares it) but a MACRO
/// elsewhere -- the bit at BP of the bitmap's 32-bit words.
/// Nothing exports it on ANY arch -- the amd64 FORCEINLINE included (undefined at link there
/// when this was `cfg(not(x86_64))`) -- so every arch gets the macro's body.
#[inline]
pub unsafe fn RtlCheckBit(BitMapHeader: PRTL_BITMAP, BitPosition: ULONG) -> BOOLEAN {
    (((*(*BitMapHeader).Buffer.cast::<LONG>().add((BitPosition / 32) as usize))
        >> (BitPosition % 32))
        & 0x1) as BOOLEAN
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// drivers/usb/usbhub3/usbhub3.h:29: #define RTL_CONSTANT_LARGE_INTEGER(quad_part) { { (ULONG)(quad_part), (LONG)((quad_part) >> 32) } } // gen:b5fe982072bc
#[allow(unused_macros)]
macro_rules! RTL_CONSTANT_LARGE_INTEGER {
    ($quad_part:expr $(,)?) => {
        LARGE_INTEGER { QuadPart: ($quad_part) as i64 }
    };
}
#[allow(unused_imports)]
pub(crate) use RTL_CONSTANT_LARGE_INTEGER;
// drivers/usb/usbhub3/devreq.cpp:25: #define XFER_TYPE(RequestType) (((RequestType) >> 5) & 3) // gen:050b632ba737
#[allow(unused_macros)]
macro_rules! XFER_TYPE {
    ($request_type:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($request_type), 5i32)), 3i32))
    };
}
#[allow(unused_imports)]
pub(crate) use XFER_TYPE;
// ==== end port macros ====
