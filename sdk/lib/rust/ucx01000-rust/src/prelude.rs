//! ucx01000-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedDecrement64, InterlockedExchange, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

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
#[macro_export] macro_rules! RTL_BITS_OF { ($t:ty $(,)?) => { (core::mem::size_of::<$t>() * 8) }; }
pub use crate::RTL_BITS_OF;
pub use ntkrnl_sys::inline::common::InterlockedCompareExchange;
pub use ntkrnl_sys::inline::common::InterlockedCompareExchange as _InterlockedCompareExchange;
pub use ntkrnl_sys::inline::ke::{BitScanForward, BitScanReverse};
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

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::ucx01000::cpp_classes::*;
pub use crate::ucx01000::cpp_classes::{AbortPipe, BulkOrInterrupt, ControlTransfer, ControllerResetMachine, ControllerResetMachine__AwaitingHubReset, ControllerResetMachine__AwaitingResetDone, ControllerResetMachine__DrainingReferences, ControllerResetMachine__EventInfo, ControllerResetMachine__Failed, ControllerResetMachine__FailedOff, ControllerResetMachine__FailedOn, ControllerResetMachine__PreparingDevices, ControllerResetMachine__PreparingDevicesOff, ControllerResetMachine__Resetting, ControllerResetMachine__ResettingController, ControllerResetMachine__RootHubOff, ControllerResetMachine__RootHubOn, ControllerResetMachine__delete, ControllerResetMachine__make_0, ControllerResetMachine__new_0, ControllerResetMachine__new_in_0, ControllerResetMachine__zeroed, DeviceMgmtCompletion, DispatchLevelGuard, DispatchLevelGuard__delete, DispatchLevelGuard__make_0, DispatchLevelGuard__new_0, DispatchLevelGuard__new_in_0, DispatchLevelGuard__zeroed, ENQUEUE_OPTIONS, EndpointMachine, EndpointMachine__Aborting, EndpointMachine__AwaitingAbortUrb, EndpointMachine__AwaitingDestroy, EndpointMachine__Busy, EndpointMachine__Created, EndpointMachine__Disabled, EndpointMachine__DisablingStreams, EndpointMachine__Enabled, EndpointMachine__EnablingStreams, EndpointMachine__EventInfo, EndpointMachine__Inactive, EndpointMachine__Operation, EndpointMachine__OperationHeld, EndpointMachine__OperationUnwinding, EndpointMachine__Purging, EndpointMachine__ResettingPipe, EndpointMachine__Retired, EndpointMachine__Stale, EndpointMachine__delete, EndpointMachine__make_0, EndpointMachine__new_0, EndpointMachine__new_in_0, EndpointMachine__zeroed, GetConfiguration, GetCurrentFrame, GetInfoCompletion, GetInterface, GetSetDescriptor, GetStatus, InvalidFunction, Isoch, KIND_SmResultCall, KIND_SmResultHandled, KIND_SmResultPaused, KIND_SmResultReturn, KIND_SmResultTransition, KIND_SmResultUnhandled, KIND_SmTraceCalled, KIND_SmTraceDiscarded, KIND_SmTraceDispatched, KIND_SmTraceEntered, KIND_SmTracePaused, KIND_SmTracePosted, KIND_SmTraceRejected, KIND_SmTraceResumed, KIND_SmTraceReturned, KIND_SmTraceUnhandled, KIND_SmTraceWaitPassive, KIND_SmTraceWaitTimer, MsFeatureDescriptor, NotSupported, PFN_UCX_OPERATION_DONE, PURGE_FOLLOW_UP, PURGE_FOLLOW_UP_PurgeFollowUpNone, SetClearFeature, Skip, SmMachine_ControllerResetMachine_CrEvent, SmMachine_ControllerResetMachine_CrEvent__SmCompletionsFirst, SmMachine_ControllerResetMachine_CrEvent__SmTimerEventId, SmMachine_ControllerResetMachine_CrEvent__delete, SmMachine_ControllerResetMachine_CrEvent__make_0, SmMachine_ControllerResetMachine_CrEvent__new_0, SmMachine_ControllerResetMachine_CrEvent__new_in_0, SmMachine_ControllerResetMachine_CrEvent__zeroed, SmMachine_EndpointMachine_EpEvent, SmMachine_EndpointMachine_EpEvent__SmCompletionsFirst, SmMachine_EndpointMachine_EpEvent__SmTimerEventId, SmMachine_EndpointMachine_EpEvent__delete, SmMachine_EndpointMachine_EpEvent__make_0, SmMachine_EndpointMachine_EpEvent__new_0, SmMachine_EndpointMachine_EpEvent__new_in_0, SmMachine_EndpointMachine_EpEvent__zeroed, SmState_ControllerResetMachine_CrEvent, SmState_ControllerResetMachine_CrEvent__delete, SmState_ControllerResetMachine_CrEvent__make_0, SmState_ControllerResetMachine_CrEvent__new_0, SmState_ControllerResetMachine_CrEvent__new_in_0, SmState_ControllerResetMachine_CrEvent__zeroed, SmState_EndpointMachine_EpEvent, SmState_EndpointMachine_EpEvent__delete, SmState_EndpointMachine_EpEvent__make_0, SmState_EndpointMachine_EpEvent__new_0, SmState_EndpointMachine_EpEvent__new_in_0, SmState_EndpointMachine_EpEvent__zeroed, SpinLockGuard, SpinLockGuard__delete, SpinLockGuard__make_0, SpinLockGuard__new_0, SpinLockGuard__new_in_0, SpinLockGuard__zeroed, UcxAddress0QueueContext__delete, UcxAddress0QueueContext__make_0, UcxAddress0QueueContext__new_0, UcxAddress0QueueContext__new_in_0, UcxAddress0QueueContext__zeroed, UcxControlQueueContext__delete, UcxControlQueueContext__make_0, UcxControlQueueContext__new_0, UcxControlQueueContext__new_in_0, UcxControlQueueContext__zeroed, UcxController, UcxController__delete, UcxController__make_0, UcxController__new_0, UcxController__new_in_0, UcxController__zeroed, UcxDriver, UcxDriverState__delete, UcxDriverState__make_0, UcxDriverState__new_0, UcxDriverState__new_in_0, UcxDriverState__zeroed, UcxEndpoint, UcxEndpointCallbacks__delete, UcxEndpointCallbacks__make_0, UcxEndpointCallbacks__new_0, UcxEndpointCallbacks__new_in_0, UcxEndpointCallbacks__zeroed, UcxEndpoint__delete, UcxEndpoint__make_0, UcxEndpoint__new_0, UcxEndpoint__new_in_0, UcxEndpoint__zeroed, UcxFdoContext__delete, UcxFdoContext__make_0, UcxFdoContext__new_0, UcxFdoContext__new_in_0, UcxFdoContext__zeroed, UcxFunctionRecord__delete, UcxFunctionRecord__make_0, UcxFunctionRecord__new_0, UcxFunctionRecord__new_in_0, UcxFunctionRecord__zeroed, UcxInterruptQueueState__delete, UcxInterruptQueueState__make_0, UcxInterruptQueueState__new_0, UcxInterruptQueueState__new_in_0, UcxInterruptQueueState__zeroed, UcxPipe, UcxPipe__delete, UcxPipe__make_0, UcxPipe__new_0, UcxPipe__new_in_0, UcxPipe__zeroed, UcxRemoteWakeSlot__delete, UcxRemoteWakeSlot__make_0, UcxRemoteWakeSlot__new_0, UcxRemoteWakeSlot__new_in_0, UcxRemoteWakeSlot__zeroed, UcxRequestArgs, UcxRequestArgs__delete, UcxRequestArgs__make_0, UcxRequestArgs__new_0, UcxRequestArgs__new_in_0, UcxRequestArgs__zeroed, UcxResetFanOut, UcxResetFanOut__delete, UcxResetFanOut__make_0, UcxResetFanOut__new_0, UcxResetFanOut__new_in_0, UcxResetFanOut__zeroed, UcxRootHub, UcxRootHubDeviceIdText, UcxRootHubPdoContext__delete, UcxRootHubPdoContext__make_0, UcxRootHubPdoContext__new_0, UcxRootHubPdoContext__new_in_0, UcxRootHubPdoContext__zeroed, UcxRootHub__delete, UcxRootHub__make_0, UcxRootHub__new_0, UcxRootHub__new_in_0, UcxRootHub__zeroed, UcxStackSetup, UcxStaticStreams, UcxStaticStreams__delete, UcxStaticStreams__make_0, UcxStaticStreams__new_0, UcxStaticStreams__new_in_0, UcxStaticStreams__zeroed, UcxStream__delete, UcxStream__make_0, UcxStream__new_0, UcxStream__new_in_0, UcxStream__zeroed, UcxUrbFunction, UcxUrbFunction__delete, UcxUrbFunction__make_0, UcxUrbFunction__new_0, UcxUrbFunction__new_in_0, UcxUrbFunction__zeroed, UcxUrbHandler, UcxUsbDevice, UcxUsbDeviceCallbacks__delete, UcxUsbDeviceCallbacks__make_0, UcxUsbDeviceCallbacks__new_0, UcxUsbDeviceCallbacks__new_in_0, UcxUsbDeviceCallbacks__zeroed, UcxUsbDevice__delete, UcxUsbDevice__make_0, UcxUsbDevice__new_0, UcxUsbDevice__new_in_0, UcxUsbDevice__zeroed, UcxUsbdHandle, UcxUsbdHandle__delete, UcxUsbdHandle__make_0, UcxUsbdHandle__new_0, UcxUsbdHandle__new_in_0, UcxUsbdHandle__zeroed, UcxUserRequest, UcxUserRequestSize, UcxUserRequestSize__delete, UcxUserRequestSize__make_0, UcxUserRequestSize__new_0, UcxUserRequestSize__new_in_0, UcxUserRequestSize__zeroed, UcxUserRequestSizes, UcxUserRequest__delete, UcxUserRequest__make_0, UcxUserRequest__new_0, UcxUserRequest__new_in_0, UcxUserRequest__zeroed, UcxXrbPreamble__delete, UcxXrbPreamble__make_0, UcxXrbPreamble__new_0, UcxXrbPreamble__new_in_0, UcxXrbPreamble__zeroed, VendorClass, _SM_EVENT_INFO__delete, _SM_EVENT_INFO__make_0, _SM_EVENT_INFO__new_0, _SM_EVENT_INFO__new_in_0, _SM_EVENT_INFO__zeroed, _SM_RESULT__delete, _SM_RESULT__make_0, _SM_RESULT__new_0, _SM_RESULT__new_in_0, _SM_RESULT__zeroed, _SM_TRACE__delete, _SM_TRACE__make_0, _SM_TRACE__new_0, _SM_TRACE__new_in_0, _SM_TRACE__zeroed, _UCXENDPOINT_INIT__delete, _UCXENDPOINT_INIT__make_0, _UCXENDPOINT_INIT__new_0, _UCXENDPOINT_INIT__new_in_0, _UCXENDPOINT_INIT__zeroed, _UCXHUB_WORKITEM, _UCXHUB_WORKITEM__delete, _UCXHUB_WORKITEM__make_0, _UCXHUB_WORKITEM__new_0, _UCXHUB_WORKITEM__new_in_0, _UCXHUB_WORKITEM__zeroed, _UCXSSTREAMS_INIT__delete, _UCXSSTREAMS_INIT__make_0, _UCXSSTREAMS_INIT__new_0, _UCXSSTREAMS_INIT__new_in_0, _UCXSSTREAMS_INIT__zeroed, _UCXUSBDEVICE_INIT__delete, _UCXUSBDEVICE_INIT__make_0, _UCXUSBDEVICE_INIT__new_0, _UCXUSBDEVICE_INIT__new_in_0, _UCXUSBDEVICE_INIT__zeroed, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const DelayedWorkQueue: _WORK_QUEUE_TYPE = _WORK_QUEUE_TYPE_DelayedWorkQueue; // island enum // gen:4502d24e8d8c
pub const DevicePropertyDriverKeyName: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyDriverKeyName; // island enum // gen:507e825e9042
pub const IOCTL_GET_HCD_DRIVERKEY_NAME: ULONG = 0x00220424; // usbport-rust/src/glue.rs // gen:627019ba83d0
pub const IOCTL_INTERNAL_USB_SUBMIT_URB: ULONG = 0x220003; // usbaudio-rust/src/glue.rs // gen:05c391fb22d5
pub const IoReadAccess: _LOCK_OPERATION = _LOCK_OPERATION_IoReadAccess; // island enum // gen:35c1bad02bdb
pub const IoWriteAccess: _LOCK_OPERATION = _LOCK_OPERATION_IoWriteAccess; // island enum // gen:f1185f1da148
pub const PNPBus: _INTERFACE_TYPE = _INTERFACE_TYPE_PNPBus; // island enum // gen:b47ab72ce0ce
pub const PNP_LOCATION_INTERFACE_VERSION: u32 = 1; // legide-rust/src/types_amd64.rs // gen:a616829d32ba
pub const PowerActionNone: POWER_ACTION = POWER_ACTION_PowerActionNone; // island enum // gen:4f999572feac
pub const PowerDeviceD2: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD2; // island enum // gen:44da9d22c979
pub const PowerDeviceD3: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD3; // island enum // gen:d960128db132
pub const PowerDeviceUnspecified: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceUnspecified; // island enum // gen:a5c4d6945cce
pub const PowerSystemHibernate: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemHibernate; // island enum // gen:769c4b2ca89e
pub const PowerSystemShutdown: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemShutdown; // island enum // gen:2a445e1d4702
pub const PowerSystemSleeping1: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemSleeping1; // island enum // gen:6ed4eae14166
pub const PowerSystemSleeping3: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemSleeping3; // island enum // gen:97f1f3369938
pub const PowerSystemUnspecified: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemUnspecified; // island enum // gen:73fbdaabdc7a
pub const PowerSystemWorking: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemWorking; // island enum // gen:b717fcb39eb9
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
pub const SmTracePaused: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTracePaused; // island enum // gen:fa76ee4b5828
pub const SmTracePosted: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTracePosted; // island enum // gen:aaacd7bf6763
pub const SmTraceRejected: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceRejected; // island enum // gen:8fab06877e84
pub const SmTraceResumed: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceResumed; // island enum // gen:2103ac6d8359
pub const SmTraceReturned: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceReturned; // island enum // gen:0c3b6e39157a
pub const SmTraceUnhandled: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceUnhandled; // island enum // gen:44d98e86de57
pub const SmTraceWaitPassive: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceWaitPassive; // island enum // gen:f5c4e16c8e9d
pub const SmTraceWaitTimer: _SM_TRACE_KIND = _SM_TRACE_KIND_SmTraceWaitTimer; // island enum // gen:63d9d4a53dbe
pub const SystemPowerState: _POWER_STATE_TYPE = _POWER_STATE_TYPE_SystemPowerState; // island enum // gen:5ceef45511fc
pub const UCX_ENDPOINT_CHARACTERISTIC_TYPE_PRIORITY: _UCX_ENDPOINT_CHARACTERISTIC_TYPE = _UCX_ENDPOINT_CHARACTERISTIC_TYPE_UCX_ENDPOINT_CHARACTERISTIC_TYPE_PRIORITY; // island enum // gen:cb45154303a7
pub const USB_HcGeneric: _USB_CONTROLLER_FLAVOR = _USB_CONTROLLER_FLAVOR_USB_HcGeneric; // island enum // gen:28afcc3ec669
pub const UcxControllerCreateTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxControllerCreateTableIndex; // island enum // gen:44c124522a54
pub const UcxControllerNeedsResetTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxControllerNeedsResetTableIndex; // island enum // gen:a3e5f73248d0
pub const UcxControllerNotifyTransportCharacteristicsChangeTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxControllerNotifyTransportCharacteristicsChangeTableIndex; // island enum // gen:e8ff40a8c395
pub const UcxControllerParentBusTypeAcpi: _UCX_CONTROLLER_PARENT_BUS_TYPE = _UCX_CONTROLLER_PARENT_BUS_TYPE_UcxControllerParentBusTypeAcpi; // island enum // gen:672dafce56cc
pub const UcxControllerParentBusTypePci: _UCX_CONTROLLER_PARENT_BUS_TYPE = _UCX_CONTROLLER_PARENT_BUS_TYPE_UcxControllerParentBusTypePci; // island enum // gen:eed9571db1bc
pub const UcxControllerResetCompleteTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxControllerResetCompleteTableIndex; // island enum // gen:a5461761b10c
pub const UcxControllerSetFailedTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxControllerSetFailedTableIndex; // island enum // gen:1400c37cbd50
pub const UcxControllerSetIdStringsTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxControllerSetIdStringsTableIndex; // island enum // gen:8024015dae4f
pub const UcxControllerStateLost: _UCX_CONTROLLER_STATE = _UCX_CONTROLLER_STATE_UcxControllerStateLost; // island enum // gen:360d1a429321
pub const UcxDefaultEndpointInitSetEventCallbacksTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxDefaultEndpointInitSetEventCallbacksTableIndex; // island enum // gen:421bdce145ad
pub const UcxEndpointAbortCompleteTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointAbortCompleteTableIndex; // island enum // gen:f47038e55b72
pub const UcxEndpointCreateTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointCreateTableIndex; // island enum // gen:b7be40227f6b
pub const UcxEndpointGetStaticStreamsReferencedTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointGetStaticStreamsReferencedTableIndex; // island enum // gen:22d47ce39b63
pub const UcxEndpointInitSetEventCallbacksTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointInitSetEventCallbacksTableIndex; // island enum // gen:8e2b4e99fc54
pub const UcxEndpointNeedToCancelTransfersTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointNeedToCancelTransfersTableIndex; // island enum // gen:2ed7044011fc
pub const UcxEndpointNoPingResponseErrorTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointNoPingResponseErrorTableIndex; // island enum // gen:834eb9915f55
pub const UcxEndpointPurgeCompleteTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointPurgeCompleteTableIndex; // island enum // gen:6c20a30b1ac7
pub const UcxEndpointSetWdfIoQueueTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxEndpointSetWdfIoQueueTableIndex; // island enum // gen:a05cb36aecb4
pub const UcxFunctionTableNumEntries: _UCXFUNCENUM = _UCXFUNCENUM_UcxFunctionTableNumEntries; // island enum // gen:80ec5bd4dcac
pub const UcxHubWorkItemDefault: _UCXHUB_WORKITEM_ENQUEUE_OPTIONS = _UCXHUB_WORKITEM_ENQUEUE_OPTIONS_UcxHubWorkItemDefault; // island enum // gen:576b0f5f1494
pub const UcxHubWorkItemForwardProgressNotRequired: _UCXHUB_WORKITEM_ENQUEUE_OPTIONS = _UCXHUB_WORKITEM_ENQUEUE_OPTIONS_UcxHubWorkItemForwardProgressNotRequired; // island enum // gen:72e740820315
pub const UcxInitializeDeviceInitTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxInitializeDeviceInitTableIndex; // island enum // gen:58fb159c9f47
pub const UcxIoDeviceControlTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxIoDeviceControlTableIndex; // island enum // gen:339dc202cffd
pub const UcxRootHubCreateTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxRootHubCreateTableIndex; // island enum // gen:fd4029e76658
pub const UcxRootHubPortChangedTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxRootHubPortChangedTableIndex; // island enum // gen:69a6566be18e
pub const UcxStaticStreamsCreateTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxStaticStreamsCreateTableIndex; // island enum // gen:9a0f7b83667a
pub const UcxStaticStreamsSetStreamInfoTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxStaticStreamsSetStreamInfoTableIndex; // island enum // gen:e702083e8d55
pub const UcxUsbDeviceCreateTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxUsbDeviceCreateTableIndex; // island enum // gen:a12a6b21a942
pub const UcxUsbDeviceInitSetEventCallbacksTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxUsbDeviceInitSetEventCallbacksTableIndex; // island enum // gen:e7a724002378
pub const UcxUsbDeviceRemoteWakeNotificationTableIndex: _UCXFUNCENUM = _UCXFUNCENUM_UcxUsbDeviceRemoteWakeNotificationTableIndex; // island enum // gen:717650bcb63f
pub const UsbController: _USB_WMI_DEVICE_NODE_TYPE = _USB_WMI_DEVICE_NODE_TYPE_UsbController; // island enum // gen:feac63db1a09
pub const UsbFullSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbFullSpeed; // island enum // gen:00166c38ec10
pub const UsbHighSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbHighSpeed; // island enum // gen:46a6d0746351
pub const UsbLowSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbLowSpeed; // island enum // gen:35631f33ce68
pub const UsbSuperSpeed: _USB_DEVICE_SPEED = _USB_DEVICE_SPEED_UsbSuperSpeed; // island enum // gen:747ca3383a6b
pub const UsbUserBufferTooSmall: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserBufferTooSmall; // island enum // gen:507150328d33
pub const UsbUserDeviceNotStarted: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserDeviceNotStarted; // island enum // gen:ef696d2ba74a
pub const UsbUserFeatureDisabled: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserFeatureDisabled; // island enum // gen:58fda1f0522e
pub const UsbUserInvalidHeaderParameter: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserInvalidHeaderParameter; // island enum // gen:f16b126a6b1a
pub const UsbUserInvalidParameter: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserInvalidParameter; // island enum // gen:a022980c3966
pub const UsbUserInvalidRequestCode: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserInvalidRequestCode; // island enum // gen:a51ecb02f3b9
pub const UsbUserMiniportError: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserMiniportError; // island enum // gen:288398199475
pub const UsbUserSuccess: _USB_USER_ERROR_CODE = _USB_USER_ERROR_CODE_UsbUserSuccess; // island enum // gen:8005ef8c2e3f
pub const WdmUsbPowerDeviceUnspecified: _WDMUSB_POWER_STATE = _WDMUSB_POWER_STATE_WdmUsbPowerDeviceUnspecified; // island enum // gen:bb9589aa7f21
pub const WdmUsbPowerNotMapped: _WDMUSB_POWER_STATE = _WDMUSB_POWER_STATE_WdmUsbPowerNotMapped; // island enum // gen:e39a0e3c6b0b
pub const WdmUsbPowerSystemHibernate: _WDMUSB_POWER_STATE = _WDMUSB_POWER_STATE_WdmUsbPowerSystemHibernate; // island enum // gen:a1e445c72a4e
pub const WdmUsbPowerSystemUnspecified: _WDMUSB_POWER_STATE = _WDMUSB_POWER_STATE_WdmUsbPowerSystemUnspecified; // island enum // gen:22abe611ff9c
pub const WdmUsbPowerSystemWorking: _WDMUSB_POWER_STATE = _WDMUSB_POWER_STATE_WdmUsbPowerSystemWorking; // island enum // gen:c56ee15b72c3
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::ucx01000::exports_cpp_h::UcxExportTable;
pub use crate::ucx01000::ucxutil_cpp_h::UcxRandomErrorStatus;
pub use crate::ucx01000::ucxutil_cpp_h::UcxVerifierWantsFailure;
pub use crate::ucx01000::clientxrb_h_h::UcxXrbFromUrb;
// ==== end cross-TU definitions ====

// ==== port resolve: substrate helpers (generated) ====
pub use ntkrnl_sys::ke::DbgBreakPoint;
pub use ntkrnl_sys::driver_ddk::DbgPrint;
pub use ntkrnl_sys::seh::EXCEPTION_EXECUTE_HANDLER;
pub use ntkrnl_sys::ddk::ExAllocatePoolWithTag;
pub use ntkrnl_sys::ddk::ExFreePoolWithTag;
pub use ntkrnl_sys::inline::common::InitializeListHead;
pub use ntkrnl_sys::inline::common::InsertHeadList;
pub use ntkrnl_sys::inline::common::InsertTailList;
pub use ntkrnl_sys::ddk::IoAcquireRemoveLockEx;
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
pub use ntkrnl_sys::inline::ke::KeGetCurrentProcessorNumber;
#[cfg(target_arch = "x86")]
pub use ntkrnl_sys::ddk::KeQuerySystemTime;
#[cfg(not(target_arch = "x86"))]
pub use ntkrnl_sys::inline::ke::KeQuerySystemTime;
pub use ntkrnl_sys::ddk::KeSetEvent;
pub use ntkrnl_sys::NT_ASSERT;
pub use ntkrnl_sys::NT_ASSERTMSG;
pub use ntkrnl_sys::mm::NonPagedPool;
pub use ntkrnl_sys::ob::ObDereferenceObject;
pub use ntkrnl_sys::inline::tier1::ObReferenceObject;
pub use ntkrnl_sys::mm::PagedPool;
pub use ntkrnl_sys::inline::common::RemoveEntryList;
pub use ntkrnl_sys::inline::common::RemoveHeadList;
pub use ntkrnl_sys::inline::common::RtlInitEmptyUnicodeString;
pub use ntkrnl_sys::inline::common::RtlStringCbCopyA;
pub use ntkrnl_sys::constants::STATUS_BUFFER_OVERFLOW;
pub use ntkrnl_sys::constants::STATUS_BUFFER_TOO_SMALL;
pub use ntkrnl_sys::constants::STATUS_CANCELLED;
pub use ntkrnl_sys::constants::STATUS_DEVICE_NOT_CONNECTED;
pub use ntkrnl_sys::base::STATUS_INSUFFICIENT_RESOURCES;
pub use ntkrnl_sys::constants::STATUS_INVALID_DEVICE_REQUEST;
pub use ntkrnl_sys::constants::STATUS_INVALID_PARAMETER;
pub use ntkrnl_sys::constants::STATUS_NOT_SUPPORTED;
pub use ntkrnl_sys::constants::STATUS_OBJECT_NAME_COLLISION;
pub use ntkrnl_sys::constants::STATUS_OBJECT_NAME_NOT_FOUND;
pub use ntkrnl_sys::constants::STATUS_PENDING;
pub use ntkrnl_sys::base::STATUS_SUCCESS;
pub use ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
// ==== end substrate helpers ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use ddk_macros_rust::{Int32x32To64, KeQueryTickCount, MmGetSystemAddressForMdl, MmGetSystemAddressForMdlSafe, NdisAcquireSpinLock, NdisChainBufferAtBack, NdisChainBufferAtFront, NdisCopyLookaheadData, NdisDprAcquireSpinLock, NdisDprReleaseSpinLock, NdisGetFirstBufferFromPacketSafe, NdisInterruptLatched, NdisInterruptLevelSensitive, NdisQueryBuffer, NdisReleaseSpinLock, PROTOCOL_RESERVED_SIZE_IN_PACKET, RTL_CONSTANT_OBJECT_ATTRIBUTES, TdiBuildAccept, TdiBuildAction, TdiBuildAssociateAddress, TdiBuildBaseIrp, TdiBuildConnect, TdiBuildDisassociateAddress, TdiBuildDisconnect, TdiBuildInternalDeviceControlIrp, TdiBuildListen, TdiBuildQueryInformation, TdiBuildReceive, TdiBuildReceiveDatagram, TdiBuildSend, TdiBuildSendDatagram, TdiBuildSetEventHandler, TdiBuildSetInformation, __tdi_request};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const IOCTL_INTERNAL_USB_REGISTER_COMPOSITE_DEVICE: u32 = 0x490003; // clang, hostqueues.cpp
pub const IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION: u32 = 0x49000B; // clang, hostqueues.cpp
pub const IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE: u32 = 0x490007; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_ADDRESS0_OWNERSHIP_ACQUIRE: u32 = 0x491007; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_DEFAULT_ENDPOINT_UPDATE: u32 = 0x49103B; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_ABORT_IO: u32 = 0x491057; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_ADDRESS: u32 = 0x49101F; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_DISABLE: u32 = 0x49102B; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_ENABLE: u32 = 0x491017; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_HUB_INFO: u32 = 0x491027; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_PURGE_IO: u32 = 0x49102F; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_RESET: u32 = 0x49101B; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_START_IO: u32 = 0x491033; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO: u32 = 0x491053; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_DEVICE_UPDATE: u32 = 0x491023; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_ENDPOINTS_CONFIGURE: u32 = 0x491037; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_ENDPOINT_RESET: u32 = 0x49103F; // clang, devicemgmt.cpp
pub const IOCTL_UCXHUB_FREE_DUMP_DATA: u32 = 0x491408; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_GET_DUMP_DATA: u32 = 0x491404; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS: u32 = 0x49140F; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_QUERY_USB_CAPABILITY: u32 = 0x49104B; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_RESET_PORT_ASYNC: u32 = 0x220FB3; // clang, rhubpdo.cpp
pub const IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO: u32 = 0x49100F; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_ROOTHUB_GET_30PORT_INFO: u32 = 0x491013; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_ROOTHUB_GET_INFO: u32 = 0x49100B; // clang, hostqueues.cpp
pub const IOCTL_UCXHUB_SET_FUNCTION_HANDLE_DATA: u32 = 0x49104F; // clang, hostqueues.cpp
pub const IOCTL_USB_DIAGNOSTIC_MODE_OFF: u32 = 0x220404; // clang, userreq.cpp
pub const IOCTL_USB_DIAGNOSTIC_MODE_ON: u32 = 0x220400; // clang, userreq.cpp
pub const IOCTL_USB_GET_ROOT_HUB_NAME: u32 = 0x220408; // clang, userreq.cpp
pub const IOCTL_USB_USER_REQUEST: u32 = 0x220438; // clang, userreq.cpp
pub const STATUS_NO_SUCH_DEVICE: i32 = 0xC000000E_u32 as i32; // clang, clientxrb.cpp
pub const UCX_BUS_BANDWIDTH: u32 = 0x6D600; // clang, userreq.cpp
pub const UCX_COMPOSITE_VERSION: u32 = 0x100; // clang, devobj.cpp
pub const UCX_CONTROL_DEVICE_ATTEMPTS: u32 = 0x64; // clang, driver.cpp
pub const UCX_DIR_IN: u32 = 1; // clang, urbroute.cpp
pub const UCX_DIR_OUT: u32 = 0; // clang, urbroute.cpp
pub const UCX_DRIVER_TRACKING_CODE: u32 = 4; // clang, userreq.cpp
pub const UCX_EHCI_OPTION_FLAGS: u32 = 0x80A95; // clang, clientif.cpp
pub const UCX_FAKE_TOTAL_BANDWIDTH: u32 = 0x3D0900; // clang, clientif.cpp
pub const UCX_HWID_BUFFER_CHARS: u32 = 0xAC; // clang, rhubpdo.cpp
pub const UCX_HWID_FULL_CHARS: u32 = 0x27; // clang, rhubpdo.cpp
pub const UCX_HWID_PLAIN_CHARS: u32 = 0xF; // clang, rhubpdo.cpp
pub const UCX_HWID_SHORT_CHARS: u32 = 0x1F; // clang, rhubpdo.cpp
pub const UCX_LEGACY_NAME_ATTEMPTS: u32 = 5; // clang, userreq.cpp
pub const UCX_MAX_COMPOSITE_FUNCTIONS: u32 = 0xFF; // clang, devobj.cpp
pub const UCX_MAX_FORWARD_PROGRESS_SIZE: u32 = 0x80000; // clang, devobj.cpp
pub const UCX_MAX_SELECT_INTERFACES: u32 = 0xFF; // clang, clientif.cpp
pub const UCX_MAX_SELECT_PIPES: u32 = 0x20; // clang, clientif.cpp
pub const UCX_PASS_THRU_MAX_LENGTH: u32 = 0x10000; // clang, userreq.cpp
pub const UCX_POOL_TAG: u32 = 0x44434855; // clang, classlib.cpp
pub const UCX_RECIPIENT_DEVICE: u32 = 0; // clang, rhub.cpp
pub const UCX_RECIPIENT_OTHER: u32 = 3; // clang, rhub.cpp
pub const UCX_REPORTED_USBDI_VERSION: u32 = 0x600; // clang, userreq.cpp
pub const UCX_REQUEST_REUSE_MUST_COMPLETE: u32 = 2; // clang, clientxrb.cpp
pub const UCX_RT_CLASS: u32 = 1; // clang, urbroute.cpp
pub const UCX_RT_STANDARD: u32 = 0; // clang, urbroute.cpp
pub const UCX_RT_VENDOR: u32 = 2; // clang, urbroute.cpp
pub const UCX_STD_TRANSFER: u32 = 3; // clang, urbroute.cpp
pub const UCX_SYNTHETIC_FRAME_MASK: u32 = 0x7FF; // clang, userreq.cpp
pub const UCX_TO_DEVICE: u32 = 0; // clang, urbroute.cpp
pub const UCX_TO_ENDPOINT: u32 = 2; // clang, urbroute.cpp
pub const UCX_TO_INTERFACE: u32 = 1; // clang, urbroute.cpp
pub const UCX_TO_OTHER: u32 = 3; // clang, urbroute.cpp
pub const UCX_TYPE_CLASS: u32 = 1; // clang, rhub.cpp
pub const UCX_TYPE_STANDARD: u32 = 0; // clang, rhub.cpp
pub const UCX_UHCI_OPTION_FLAGS: u32 = 0x2C3; // clang, clientif.cpp
pub const UCX_URB_DEFAULT_PIPE: u32 = 2; // clang, urbroute.cpp
pub const UCX_URB_NO_DATA: u32 = 4; // clang, urbroute.cpp
pub const UCX_URB_PIPE_REQUEST: u32 = 8; // clang, urbroute.cpp
pub const UCX_URB_TRANSFER: u32 = 1; // clang, urbroute.cpp
pub const UCX_USER_HEADER_SIZE: u32 = 0x10; // clang, userreq.cpp
pub const UCX_USER_NAME_MIN: u32 = 6; // clang, userreq.cpp
pub const USBD_STATUS_BAD_START_FRAME: i32 = 0xC0000A00_u32 as i32; // clang, urbroute.cpp
pub const USBD_STATUS_CANCELED: i32 = 0xC0010000_u32 as i32; // clang, clientxrb.cpp
pub const USBD_STATUS_DEVICE_GONE: i32 = 0xC0007000_u32 as i32; // clang, clientxrb.cpp
pub const USBD_STATUS_INSUFFICIENT_RESOURCES: i32 = 0xC0001000_u32 as i32; // clang, urbroute.cpp
pub const USBD_STATUS_INVALID_PARAMETER: i32 = 0x80000300_u32 as i32; // clang, clientxrb.cpp
pub const USBD_STATUS_INVALID_PIPE_HANDLE: i32 = 0x80000600_u32 as i32; // clang, urbroute.cpp
pub const USBD_STATUS_INVALID_URB_FUNCTION: i32 = 0x80000200_u32 as i32; // clang, urbroute.cpp
pub const USBD_STATUS_NOT_SUPPORTED: i32 = 0xC0000E00_u32 as i32; // clang, pipeio.cpp
pub const USBD_STATUS_PORT_OPERATION_PENDING: i32 = 1; // clang, urbroute.cpp
pub const USBD_STATUS_SUCCESS: i32 = 0; // clang, pipe.cpp
pub const USB_NODE_INFO_SIG: u32 = 0x5553424E; // clang, userreq.cpp
pub const WDF_DISPATCH_IRP_TO_IO_QUEUE_PREPROCESSED_IRP: _WDF_DISPATCH_IRP_TO_IO_QUEUE_FLAGS = 2; // clang, rhubpdo.cpp
pub const WDF_REQUEST_REUSE_NO_FLAGS: _WDF_REQUEST_REUSE_FLAGS = 0; // clang, hostctl.cpp
pub const WDF_REQUEST_REUSE_SET_NEW_IRP: _WDF_REQUEST_REUSE_FLAGS = 1; // clang, clientxrb.cpp
pub const WDF_REQUEST_SEND_OPTION_SYNCHRONOUS: _WDF_REQUEST_SEND_OPTIONS_FLAGS = 2; // clang, hostctl.cpp
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
// ==== end port externs ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static GUID_BUS_TYPE_USB: GUID = GUID { Data1: 0x9d7debbc, Data2: 0xc85d, Data3: 0x11d1, Data4: [0x9e, 0xb4, 0x00, 0x60, 0x08, 0xc3, 0xa1, 0x9a] };
#[no_mangle]
pub static GUID_DEVINTERFACE_USB_HOST_CONTROLLER: GUID = GUID { Data1: 0x3ABF6F2D, Data2: 0x71C4, Data3: 0x462A, Data4: [0x8A, 0x92, 0x1E, 0x68, 0x61, 0xE6, 0xAF, 0x27] };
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
pub static GUID_USB_CAPABILITY_CHAINED_MDLS: GUID = GUID { Data1: 0xf5ceeb23, Data2: 0xad90, Data3: 0x458c, Data4: [0x97, 0x9a, 0xd5, 0x9b, 0x3a, 0xd6, 0x88, 0x4f] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_CLEAR_TT_BUFFER_ON_ASYNC_TRANSFER_CANCEL: GUID = GUID { Data1: 0x09b76d52, Data2: 0x0a6d, Data3: 0x4e4f, Data4: [0xa9, 0x11, 0xd0, 0x36, 0xd1, 0x92, 0x94, 0x97] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_HIGH_BANDWIDTH_ISOCH: GUID = GUID { Data1: 0x9c8a8a27, Data2: 0x15f9, Data3: 0x42e3, Data4: [0xa3, 0x56, 0xcd, 0xa6, 0xae, 0x97, 0xa8, 0xc8] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_SELECTIVE_SUSPEND: GUID = GUID { Data1: 0x755c630d, Data2: 0xc8a0, Data3: 0x4765, Data4: [0x94, 0x6f, 0x90, 0xcc, 0x70, 0x38, 0x56, 0xa4] };
#[no_mangle]
pub static GUID_USB_CAPABILITY_STATIC_STREAMS: GUID = GUID { Data1: 0x09051e1f, Data2: 0x0dc9, Data3: 0x4e6b, Data4: [0x8b, 0x12, 0x96, 0x0c, 0xbd, 0x81, 0xaa, 0x8f] };
#[no_mangle]
pub static GUID_USB_WMI_NODE_INFO: GUID = GUID { Data1: 0x9c179357, Data2: 0xdc7a, Data3: 0x4f41, Data4: [0xb6, 0x6b, 0x32, 0x3b, 0x9d, 0xdc, 0xb5, 0xb1] };
#[no_mangle]
pub static USB_BUS_INTERFACE_USBDI_GUID: GUID = GUID { Data1: 0xb1a96a13, Data2: 0x3de0, Data3: 0x4574, Data4: [0x9b, 0x1, 0xc0, 0x8f, 0xea, 0xb3, 0x18, 0xd6] };
// ==== end INITGUID storage ====

// Hand port of hubinterface.cpp's UCX_FILL_SLOT (above the generated block so a replay keeps it):
// C adds a LONG FIELD_OFFSET to a size_t sizeof and compares with Limit, all in size_t.
#[allow(unused_macros)]
macro_rules! UCX_FILL_SLOT {
    ($interface:expr, $limit:expr, $field:ident, $value:expr $(,)?) => {{
        if (FIELD_OFFSET!(UCXHUB_STACK_INTERFACE, $field) as usize)
            + core::mem::size_of_val(&(*$interface).$field)
            <= (($limit) as usize)
        {
            (*$interface).$field = $value;
        }
    }};
}
#[allow(unused_imports)]
pub(crate) use UCX_FILL_SLOT;
// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GET_ISO_URB_SIZE { ($p0:expr $(,)?) => { (core::mem::size_of::<_URB_ISOCH_TRANSFER>() + (core::mem::size_of::<USBD_ISO_PACKET_DESCRIPTOR>() * (($p0) as usize))) }; } // gen:a9b834afe254
#[macro_export] macro_rules! GET_SELECT_INTERFACE_REQUEST_SIZE { ($p0:expr $(,)?) => { (core::mem::size_of::<_URB_SELECT_INTERFACE>() + ((((::win32macros_rust::c_arith::c_sub($p0, 1i32))) as usize) * core::mem::size_of::<USBD_PIPE_INFORMATION>())) }; } // gen:f99065a016c5
#[macro_export] macro_rules! GET_USBD_INTERFACE_SIZE { ($p0:expr $(,)?) => { ((core::mem::size_of::<USBD_INTERFACE_INFORMATION>() + (core::mem::size_of::<USBD_PIPE_INFORMATION>() * (($p0) as usize))) - core::mem::size_of::<USBD_PIPE_INFORMATION>()) }; } // gen:61a472bfd242
#[macro_export] macro_rules! MmGetMdlByteCount { ($p0:expr $(,)?) => { (*$p0).ByteCount }; } // gen:9656fbbe638e
#[macro_export] macro_rules! MmGetMdlByteOffset { ($p0:expr $(,)?) => { (*$p0).ByteOffset }; } // gen:9238348a546f
#[macro_export] macro_rules! SM_BREAK { ($p0:expr $(,)?) => { ntkrnl_sys::NT_ASSERTMSG!($p0, FALSE) }; } // gen:366f7b0f24f3
#[macro_export] macro_rules! USBD_SUCCESS { ($p0:expr $(,)?) => { (((($p0) as USBD_STATUS) >= 0) as c_int) }; } // gen:b598decb5d30
#[macro_export] macro_rules! USB_ENDPOINT_DIRECTION_IN { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0x80i32)) }; } // gen:e9cb56a3cb0b
#[macro_export] macro_rules! _SEH2_GetExceptionCode { () => { _SEH2_VolatileExceptionCode }; } // gen:ad4bfae2beee
pub const STATUS_CONTINUE_COMPLETION: NTSTATUS = 0x0usize as NTSTATUS; // gen:a462ff67a0bb
pub const STATUS_INTERNAL_ERROR: NTSTATUS = 0xc00000e5usize as NTSTATUS; // gen:93bcd036fd15
pub const STATUS_INVALID_DEVICE_STATE: NTSTATUS = 0xc0000184usize as NTSTATUS; // gen:c423c009ad26
pub const STATUS_MORE_PROCESSING_REQUIRED: NTSTATUS = 0xc0000016usize as NTSTATUS; // gen:7171c861abd9
pub const STATUS_WDF_BUSY: NTSTATUS = 0xc0200204usize as NTSTATUS; // gen:711e51f9e4b9
pub const UCXHUB_STACK_INTERFACE_SIZE_ORIGINAL: LONG = (((core::mem::offset_of!(UCXHUB_STACK_INTERFACE, DeviceGetTimestamp))) as LONG); // gen:ee07e95bd88b
pub const UCX_CONFIG_SIZE_V1: LONG = (((core::mem::offset_of!(UCX_CONTROLLER_CONFIG, ManufacturerNameString))) as LONG); // gen:300c5130ee06
pub const UCX_CONFIG_SIZE_V3: LONG = (((core::mem::offset_of!(UCX_CONTROLLER_CONFIG, EvtControllerGetTransportCharacteristics))) as LONG); // gen:d0438d85c0a5
pub const UCX_CONFIG_SIZE_V4: usize = core::mem::size_of::<UCX_CONTROLLER_CONFIG>(); // gen:75a7d8273dd4
pub const USBD_CLIENT_INTERFACE_603_SIZE_SECURE: LONG = (((core::mem::offset_of!(USBD_CLIENT_INTERFACE_603, OffloadSelectInterfaceXrbAllocate))) as LONG); // gen:1a883b11e380
pub const USBD_STATUS_PENDING: USBD_STATUS = 0x40000000usize as USBD_STATUS; // gen:942f885b6220
pub use crate::{GET_ISO_URB_SIZE, GET_SELECT_INTERFACE_REQUEST_SIZE, GET_USBD_INTERFACE_SIZE, MmGetMdlByteCount, MmGetMdlByteOffset, SM_BREAK, USBD_SUCCESS, USB_ENDPOINT_DIRECTION_IN, _SEH2_GetExceptionCode};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// drivers/usb/ucx01000/rhub.cpp:365: #define UCX_DIRECTION_IN(Type) (((Type) & 0x80) != 0) // gen:5df942ddab8e
#[allow(unused_macros)]
macro_rules! UCX_DIRECTION_IN {
    ($type:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_ne((::win32macros_rust::c_arith::c_and(($type), 0x80i32)), 0i32))
    };
}
#[allow(unused_imports)]
pub(crate) use UCX_DIRECTION_IN;
// drivers/usb/ucx01000/pipe.cpp:15: #define UCX_KB(x) ((x) * 1024UL) // gen:90b8382b7bc4
#[allow(unused_macros)]
macro_rules! UCX_KB {
    ($x:expr $(,)?) => {
        ((($x) as u32) * 1024u32)
    };
}
#[allow(unused_imports)]
pub(crate) use UCX_KB;
// drivers/usb/ucx01000/rhub.cpp:363: #define UCX_RECIPIENT(Type) ((Type) & 0x03) // gen:4c3a7149625b
#[allow(unused_macros)]
macro_rules! UCX_RECIPIENT {
    ($type:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and(($type), 0x03i32))
    };
}
#[allow(unused_imports)]
pub(crate) use UCX_RECIPIENT;
// drivers/usb/ucx01000/rhub.cpp:364: #define UCX_REQUEST_TYPE(Type) (((Type) >> 5) & 0x03) // gen:160340802c69
#[allow(unused_macros)]
macro_rules! UCX_REQUEST_TYPE {
    ($type:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($type), 5i32)), 0x03i32))
    };
}
#[allow(unused_imports)]
pub(crate) use UCX_REQUEST_TYPE;
// ==== end port macros ====
// The module's WDF context getters (wdf_contexts.rs).
pub use crate::ucx01000::wdf_contexts::*;
