//! portcls-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedDecrement64, InterlockedExchange, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// A kernel island's `use ntkrnl_sys::ddk::*;` is private: glob it here.
pub use ntkrnl_sys::ddk::*;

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

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::portcls::cpp_classes::*;
pub use crate::portcls::cpp_classes::{AutomationSynth, AutomationSynth2, CDmaChannelInit, CDmaChannelInit__VTBL_b0, CDmaChannelInit____base0___base0_IDmaChannelInit_VTBL, CDmaChannelInit__delete, CDmaChannelInit__make_0, CDmaChannelInit__new_0, CDmaChannelInit__new_in_0, CDmaChannelInit__zeroed, CDrmPort2, CDrmPort2__VTBL_b0, CDrmPort2____base0___base0_IDrmPort2_VTBL, CDrmPort2__delete, CDrmPort2__make_0, CDrmPort2__new_0, CDrmPort2__new_in_0, CDrmPort2__zeroed, CInterruptSync, CInterruptSync__VTBL_b0, CInterruptSync____base0___base0_IInterruptSync_VTBL, CInterruptSync__delete, CInterruptSync__make_0, CInterruptSync__new_0, CInterruptSync__new_in_0, CInterruptSync__zeroed, CIrpQueue, CIrpQueue__VTBL_b0, CIrpQueue____base0___base0_IIrpQueue_VTBL, CIrpQueue__delete, CIrpQueue__make_0, CIrpQueue__new_0, CIrpQueue__new_in_0, CIrpQueue__zeroed, CMiniportDMusUART, CMiniportDMusUARTStream, CMiniportDMusUARTStream__VTBL_b0, CMiniportDMusUARTStream____base0___base0_IMXF_VTBL, CMiniportDMusUARTStream__delete, CMiniportDMusUARTStream__make_0, CMiniportDMusUARTStream__new_0, CMiniportDMusUARTStream__new_in_0, CMiniportDMusUARTStream__zeroed, CMiniportDMusUART__VTBL_b0, CMiniportDMusUART____base0___base0_IMiniportDMus_VTBL, CMiniportDMusUART____base0___base1_IMusicTechnology_VTBL, CMiniportDMusUART____base0___base2_IPowerNotify_VTBL, CMiniportDMusUART__delete, CMiniportDMusUART__make_0, CMiniportDMusUART__new_0, CMiniportDMusUART__new_in_0, CMiniportDMusUART__zeroed, CPortClsVersion, CPortClsVersion__VTBL_b0, CPortClsVersion____base0___base0_IPortClsVersion_VTBL, CPortClsVersion__delete, CPortClsVersion__make_0, CPortClsVersion__new_0, CPortClsVersion__new_in_0, CPortClsVersion__zeroed, CPortDMus, CPortDMus__VTBL_b0, CPortDMus____base0___base0_IPortDMus_VTBL, CPortDMus____base0___base1_ISubdevice_VTBL, CPortDMus__delete, CPortDMus__make_0, CPortDMus__new_0, CPortDMus__new_in_0, CPortDMus__zeroed, CPortFilterDMus, CPortFilterDMus__VTBL_b0, CPortFilterDMus____base0___base0_IPortFilterDMus_VTBL, CPortFilterDMus__delete, CPortFilterDMus__make_0, CPortFilterDMus__new_0, CPortFilterDMus__new_in_0, CPortFilterDMus__zeroed, CPortFilterTopology, CPortFilterTopology__VTBL_b0, CPortFilterTopology____base0___base0_IPortFilterTopology_VTBL, CPortFilterTopology__delete, CPortFilterTopology__make_0, CPortFilterTopology__new_0, CPortFilterTopology__new_in_0, CPortFilterTopology__zeroed, CPortFilterWaveCyclic, CPortFilterWaveCyclic__VTBL_b0, CPortFilterWaveCyclic____base0___base0_IPortFilterWaveCyclic_VTBL, CPortFilterWaveCyclic__delete, CPortFilterWaveCyclic__make_0, CPortFilterWaveCyclic__new_0, CPortFilterWaveCyclic__new_in_0, CPortFilterWaveCyclic__zeroed, CPortFilterWavePci, CPortFilterWavePci__VTBL_b0, CPortFilterWavePci____base0___base0_IPortFilterWavePci_VTBL, CPortFilterWavePci__delete, CPortFilterWavePci__make_0, CPortFilterWavePci__new_0, CPortFilterWavePci__new_in_0, CPortFilterWavePci__zeroed, CPortFilterWaveRT, CPortFilterWaveRT__VTBL_b0, CPortFilterWaveRT____base0___base0_IPortFilterWaveRT_VTBL, CPortFilterWaveRT__delete, CPortFilterWaveRT__make_0, CPortFilterWaveRT__new_0, CPortFilterWaveRT__new_in_0, CPortFilterWaveRT__zeroed, CPortPinDMus, CPortPinDMus__VTBL_b0, CPortPinDMus____base0___base0_IPortPinDMus_VTBL, CPortPinDMus__delete, CPortPinDMus__make_0, CPortPinDMus__new_0, CPortPinDMus__new_in_0, CPortPinDMus__zeroed, CPortPinWaveCyclic, CPortPinWaveCyclic__VTBL_b0, CPortPinWaveCyclic____base0___base0_IPortPinWaveCyclic_VTBL, CPortPinWaveCyclic____base0___base1_IServiceSink_VTBL, CPortPinWaveCyclic__delete, CPortPinWaveCyclic__make_0, CPortPinWaveCyclic__new_0, CPortPinWaveCyclic__new_in_0, CPortPinWaveCyclic__zeroed, CPortPinWavePci, CPortPinWavePci__VTBL_b0, CPortPinWavePci____base0___base0_IPortPinWavePci_VTBL, CPortPinWavePci____base0___base1_IServiceSink_VTBL, CPortPinWavePci____base0___base2_IPortWavePciStream_VTBL, CPortPinWavePci__delete, CPortPinWavePci__make_0, CPortPinWavePci__new_0, CPortPinWavePci__new_in_0, CPortPinWavePci__zeroed, CPortPinWaveRT, CPortPinWaveRT__VTBL_b0, CPortPinWaveRT____base0___base0_IPortPinWaveRT_VTBL, CPortPinWaveRT__delete, CPortPinWaveRT__make_0, CPortPinWaveRT__new_0, CPortPinWaveRT__new_in_0, CPortPinWaveRT__zeroed, CPortTopology, CPortTopology__VTBL_b0, CPortTopology____base0___base0_IPortTopology_VTBL, CPortTopology____base0___base1_ISubdevice_VTBL, CPortTopology____base0___base2_IPortEvents_VTBL, CPortTopology__delete, CPortTopology__make_0, CPortTopology__new_0, CPortTopology__new_in_0, CPortTopology__zeroed, CPortWaveCyclic, CPortWaveCyclic__VTBL_b0, CPortWaveCyclic____base0___base0_IPortWaveCyclic_VTBL, CPortWaveCyclic____base0___base1_IPortEvents_VTBL, CPortWaveCyclic____base0___base2_ISubdevice_VTBL, CPortWaveCyclic__delete, CPortWaveCyclic__make_0, CPortWaveCyclic__new_0, CPortWaveCyclic__new_in_0, CPortWaveCyclic__zeroed, CPortWavePci, CPortWavePci__VTBL_b0, CPortWavePci____base0___base0_IPortWavePci_VTBL, CPortWavePci____base0___base1_IPortEvents_VTBL, CPortWavePci____base0___base2_ISubdevice_VTBL, CPortWavePci____base0___base3_IServiceSink_VTBL, CPortWavePci__delete, CPortWavePci__make_0, CPortWavePci__new_0, CPortWavePci__new_in_0, CPortWavePci__zeroed, CPortWaveRT, CPortWaveRTStreamInit, CPortWaveRTStreamInit__VTBL_b0, CPortWaveRTStreamInit____base0___base0_IPortWaveRTStreamInit_VTBL, CPortWaveRTStreamInit__delete, CPortWaveRTStreamInit__make_0, CPortWaveRTStreamInit__new_0, CPortWaveRTStreamInit__new_in_0, CPortWaveRTStreamInit__zeroed, CPortWaveRT__VTBL_b0, CPortWaveRT____base0___base0_IPortWaveRT_VTBL, CPortWaveRT____base0___base1_IPortEvents_VTBL, CPortWaveRT____base0___base2_ISubdevice_VTBL, CPortWaveRT__delete, CPortWaveRT__make_0, CPortWaveRT__new_0, CPortWaveRT__new_in_0, CPortWaveRT__zeroed, CRegistryKey, CRegistryKey__VTBL_b0, CRegistryKey____base0___base0_IRegistryKey_VTBL, CRegistryKey__delete, CRegistryKey__make_0, CRegistryKey__new_0, CRegistryKey__new_in_0, CRegistryKey__zeroed, CServiceGroup, CServiceGroup__VTBL_b0, CServiceGroup____base0___base0_IServiceGroup_VTBL, CServiceGroup__delete, CServiceGroup__make_0, CServiceGroup__new_0, CServiceGroup__new_in_0, CServiceGroup__zeroed, CUnknownImpl_IDmaChannelInit, CUnknownImpl_IDmaChannelInit__IDmaChannelInit_VTBL, CUnknownImpl_IDmaChannelInit__VTBL_own, CUnknownImpl_IDmaChannelInit__delete, CUnknownImpl_IDmaChannelInit__make_0, CUnknownImpl_IDmaChannelInit__new_0, CUnknownImpl_IDmaChannelInit__new_in_0, CUnknownImpl_IDmaChannelInit__vtbl, CUnknownImpl_IDmaChannelInit__zeroed, CUnknownImpl_IDrmPort2, CUnknownImpl_IDrmPort2__IDrmPort2_VTBL, CUnknownImpl_IDrmPort2__VTBL_own, CUnknownImpl_IDrmPort2__delete, CUnknownImpl_IDrmPort2__make_0, CUnknownImpl_IDrmPort2__new_0, CUnknownImpl_IDrmPort2__new_in_0, CUnknownImpl_IDrmPort2__vtbl, CUnknownImpl_IDrmPort2__zeroed, CUnknownImpl_IInterruptSync, CUnknownImpl_IInterruptSync__IInterruptSync_VTBL, CUnknownImpl_IInterruptSync__VTBL_own, CUnknownImpl_IInterruptSync__delete, CUnknownImpl_IInterruptSync__make_0, CUnknownImpl_IInterruptSync__new_0, CUnknownImpl_IInterruptSync__new_in_0, CUnknownImpl_IInterruptSync__vtbl, CUnknownImpl_IInterruptSync__zeroed, CUnknownImpl_IIrpQueue, CUnknownImpl_IIrpQueue__IIrpQueue_VTBL, CUnknownImpl_IIrpQueue__VTBL_own, CUnknownImpl_IIrpQueue__delete, CUnknownImpl_IIrpQueue__make_0, CUnknownImpl_IIrpQueue__new_0, CUnknownImpl_IIrpQueue__new_in_0, CUnknownImpl_IIrpQueue__vtbl, CUnknownImpl_IIrpQueue__zeroed, CUnknownImpl_IMXF, CUnknownImpl_IMXF__IMXF_VTBL, CUnknownImpl_IMXF__VTBL_own, CUnknownImpl_IMXF__delete, CUnknownImpl_IMXF__make_0, CUnknownImpl_IMXF__new_0, CUnknownImpl_IMXF__new_in_0, CUnknownImpl_IMXF__vtbl, CUnknownImpl_IMXF__zeroed, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__IMiniportDMus_VTBL, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__IMusicTechnology_VTBL, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__IPowerNotify_VTBL, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__VTBL_own, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__delete, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__make_0, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__new_0, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__new_in_0, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__vtbl, CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__zeroed, CUnknownImpl_IPortClsVersion, CUnknownImpl_IPortClsVersion__IPortClsVersion_VTBL, CUnknownImpl_IPortClsVersion__VTBL_own, CUnknownImpl_IPortClsVersion__delete, CUnknownImpl_IPortClsVersion__make_0, CUnknownImpl_IPortClsVersion__new_0, CUnknownImpl_IPortClsVersion__new_in_0, CUnknownImpl_IPortClsVersion__vtbl, CUnknownImpl_IPortClsVersion__zeroed, CUnknownImpl_IPortDMus_ISubdevice, CUnknownImpl_IPortDMus_ISubdevice__IPortDMus_VTBL, CUnknownImpl_IPortDMus_ISubdevice__ISubdevice_VTBL, CUnknownImpl_IPortDMus_ISubdevice__VTBL_own, CUnknownImpl_IPortDMus_ISubdevice__delete, CUnknownImpl_IPortDMus_ISubdevice__make_0, CUnknownImpl_IPortDMus_ISubdevice__new_0, CUnknownImpl_IPortDMus_ISubdevice__new_in_0, CUnknownImpl_IPortDMus_ISubdevice__vtbl, CUnknownImpl_IPortDMus_ISubdevice__zeroed, CUnknownImpl_IPortFilterDMus, CUnknownImpl_IPortFilterDMus__IPortFilterDMus_VTBL, CUnknownImpl_IPortFilterDMus__VTBL_own, CUnknownImpl_IPortFilterDMus__delete, CUnknownImpl_IPortFilterDMus__make_0, CUnknownImpl_IPortFilterDMus__new_0, CUnknownImpl_IPortFilterDMus__new_in_0, CUnknownImpl_IPortFilterDMus__vtbl, CUnknownImpl_IPortFilterDMus__zeroed, CUnknownImpl_IPortFilterTopology, CUnknownImpl_IPortFilterTopology__IPortFilterTopology_VTBL, CUnknownImpl_IPortFilterTopology__VTBL_own, CUnknownImpl_IPortFilterTopology__delete, CUnknownImpl_IPortFilterTopology__make_0, CUnknownImpl_IPortFilterTopology__new_0, CUnknownImpl_IPortFilterTopology__new_in_0, CUnknownImpl_IPortFilterTopology__vtbl, CUnknownImpl_IPortFilterTopology__zeroed, CUnknownImpl_IPortFilterWaveCyclic, CUnknownImpl_IPortFilterWaveCyclic__IPortFilterWaveCyclic_VTBL, CUnknownImpl_IPortFilterWaveCyclic__VTBL_own, CUnknownImpl_IPortFilterWaveCyclic__delete, CUnknownImpl_IPortFilterWaveCyclic__make_0, CUnknownImpl_IPortFilterWaveCyclic__new_0, CUnknownImpl_IPortFilterWaveCyclic__new_in_0, CUnknownImpl_IPortFilterWaveCyclic__vtbl, CUnknownImpl_IPortFilterWaveCyclic__zeroed, CUnknownImpl_IPortFilterWavePci, CUnknownImpl_IPortFilterWavePci__IPortFilterWavePci_VTBL, CUnknownImpl_IPortFilterWavePci__VTBL_own, CUnknownImpl_IPortFilterWavePci__delete, CUnknownImpl_IPortFilterWavePci__make_0, CUnknownImpl_IPortFilterWavePci__new_0, CUnknownImpl_IPortFilterWavePci__new_in_0, CUnknownImpl_IPortFilterWavePci__vtbl, CUnknownImpl_IPortFilterWavePci__zeroed, CUnknownImpl_IPortFilterWaveRT, CUnknownImpl_IPortFilterWaveRT__IPortFilterWaveRT_VTBL, CUnknownImpl_IPortFilterWaveRT__VTBL_own, CUnknownImpl_IPortFilterWaveRT__delete, CUnknownImpl_IPortFilterWaveRT__make_0, CUnknownImpl_IPortFilterWaveRT__new_0, CUnknownImpl_IPortFilterWaveRT__new_in_0, CUnknownImpl_IPortFilterWaveRT__vtbl, CUnknownImpl_IPortFilterWaveRT__zeroed, CUnknownImpl_IPortPinDMus, CUnknownImpl_IPortPinDMus__IPortPinDMus_VTBL, CUnknownImpl_IPortPinDMus__VTBL_own, CUnknownImpl_IPortPinDMus__delete, CUnknownImpl_IPortPinDMus__make_0, CUnknownImpl_IPortPinDMus__new_0, CUnknownImpl_IPortPinDMus__new_in_0, CUnknownImpl_IPortPinDMus__vtbl, CUnknownImpl_IPortPinDMus__zeroed, CUnknownImpl_IPortPinWaveCyclic_IServiceSink, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__IPortPinWaveCyclic_VTBL, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__IServiceSink_VTBL, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__VTBL_own, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__delete, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__make_0, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__new_0, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__new_in_0, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__vtbl, CUnknownImpl_IPortPinWaveCyclic_IServiceSink__zeroed, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__IPortPinWavePci_VTBL, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__IPortWavePciStream_VTBL, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__IServiceSink_VTBL, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__VTBL_own, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__delete, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__make_0, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__new_0, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__new_in_0, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__vtbl, CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__zeroed, CUnknownImpl_IPortPinWaveRT, CUnknownImpl_IPortPinWaveRT__IPortPinWaveRT_VTBL, CUnknownImpl_IPortPinWaveRT__VTBL_own, CUnknownImpl_IPortPinWaveRT__delete, CUnknownImpl_IPortPinWaveRT__make_0, CUnknownImpl_IPortPinWaveRT__new_0, CUnknownImpl_IPortPinWaveRT__new_in_0, CUnknownImpl_IPortPinWaveRT__vtbl, CUnknownImpl_IPortPinWaveRT__zeroed, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__IPortEvents_VTBL, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__IPortTopology_VTBL, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__ISubdevice_VTBL, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__VTBL_own, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__delete, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__make_0, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__new_0, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__new_in_0, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__vtbl, CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__zeroed, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__IPortEvents_VTBL, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__IPortWaveCyclic_VTBL, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__ISubdevice_VTBL, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__VTBL_own, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__delete, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__make_0, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__new_0, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__new_in_0, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__vtbl, CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__zeroed, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__IPortEvents_VTBL, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__IPortWavePci_VTBL, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__IServiceSink_VTBL, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__ISubdevice_VTBL, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__VTBL_own, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__delete, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__make_0, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__new_0, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__new_in_0, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__vtbl, CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__zeroed, CUnknownImpl_IPortWaveRTStreamInit, CUnknownImpl_IPortWaveRTStreamInit__IPortWaveRTStreamInit_VTBL, CUnknownImpl_IPortWaveRTStreamInit__VTBL_own, CUnknownImpl_IPortWaveRTStreamInit__delete, CUnknownImpl_IPortWaveRTStreamInit__make_0, CUnknownImpl_IPortWaveRTStreamInit__new_0, CUnknownImpl_IPortWaveRTStreamInit__new_in_0, CUnknownImpl_IPortWaveRTStreamInit__vtbl, CUnknownImpl_IPortWaveRTStreamInit__zeroed, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__IPortEvents_VTBL, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__IPortWaveRT_VTBL, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__ISubdevice_VTBL, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__VTBL_own, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__delete, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__make_0, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__new_0, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__new_in_0, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__vtbl, CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__zeroed, CUnknownImpl_IRegistryKey, CUnknownImpl_IRegistryKey__IRegistryKey_VTBL, CUnknownImpl_IRegistryKey__VTBL_own, CUnknownImpl_IRegistryKey__delete, CUnknownImpl_IRegistryKey__make_0, CUnknownImpl_IRegistryKey__new_0, CUnknownImpl_IRegistryKey__new_in_0, CUnknownImpl_IRegistryKey__vtbl, CUnknownImpl_IRegistryKey__zeroed, CUnknownImpl_IServiceGroup, CUnknownImpl_IServiceGroup__IServiceGroup_VTBL, CUnknownImpl_IServiceGroup__VTBL_own, CUnknownImpl_IServiceGroup__delete, CUnknownImpl_IServiceGroup__make_0, CUnknownImpl_IServiceGroup__new_0, CUnknownImpl_IServiceGroup__new_in_0, CUnknownImpl_IServiceGroup__vtbl, CUnknownImpl_IServiceGroup__zeroed, CUnknownImpl_IUnregisterPhysicalConnection, CUnknownImpl_IUnregisterPhysicalConnection__IUnregisterPhysicalConnection_VTBL, CUnknownImpl_IUnregisterPhysicalConnection__VTBL_own, CUnknownImpl_IUnregisterPhysicalConnection__delete, CUnknownImpl_IUnregisterPhysicalConnection__make_0, CUnknownImpl_IUnregisterPhysicalConnection__new_0, CUnknownImpl_IUnregisterPhysicalConnection__new_in_0, CUnknownImpl_IUnregisterPhysicalConnection__vtbl, CUnknownImpl_IUnregisterPhysicalConnection__zeroed, CUnknownImpl_IUnregisterSubdevice, CUnknownImpl_IUnregisterSubdevice__IUnregisterSubdevice_VTBL, CUnknownImpl_IUnregisterSubdevice__VTBL_own, CUnknownImpl_IUnregisterSubdevice__delete, CUnknownImpl_IUnregisterSubdevice__make_0, CUnknownImpl_IUnregisterSubdevice__new_0, CUnknownImpl_IUnregisterSubdevice__new_in_0, CUnknownImpl_IUnregisterSubdevice__vtbl, CUnknownImpl_IUnregisterSubdevice__zeroed, CUnregisterPhysicalConnection, CUnregisterPhysicalConnection__VTBL_b0, CUnregisterPhysicalConnection____base0___base0_IUnregisterPhysicalConnection_VTBL, CUnregisterPhysicalConnection__delete, CUnregisterPhysicalConnection__make_0, CUnregisterPhysicalConnection__new_0, CUnregisterPhysicalConnection__new_in_0, CUnregisterPhysicalConnection__zeroed, CUnregisterSubdevice, CUnregisterSubdevice__VTBL_b0, CUnregisterSubdevice____base0___base0_IUnregisterSubdevice_VTBL, CUnregisterSubdevice__delete, CUnregisterSubdevice__make_0, CUnregisterSubdevice__new_0, CUnregisterSubdevice__new_in_0, CUnregisterSubdevice__zeroed, DispatchTable, IAdapterPowerManagement, IAdapterPowerManagementVtbl, IAllocatorMXF, IAllocatorMXFVtbl, IDmaChannel, IDmaChannelInit, IDmaChannelInitVtbl, IDmaChannelVtbl, IDrmPort, IDrmPort2, IDrmPort2Vtbl, IDrmPortVtbl, IID_IIrpTarget, IID_IIrpTargetFactory, IID_ISubdevice, IInterruptSync, IInterruptSyncVtbl, IIrpQueue, IIrpQueueVtbl, IIrpStream, IIrpStreamNotify, IIrpStreamNotifyVtbl, IIrpStreamPhysical, IIrpStreamPhysicalVtbl, IIrpStreamVirtual, IIrpStreamVirtualVtbl, IIrpStreamVtbl, IIrpTarget, IIrpTargetVtbl, IKsShellTransport, IKsShellTransportVtbl, IKsWorkSink, IKsWorkSinkVtbl, IMXF, IMXFVtbl, IMasterClock, IMasterClockVtbl, IMiniport, IMiniportDMus, IMiniportDMusVtbl, IMiniportMidi, IMiniportMidiStream, IMiniportMidiStreamVtbl, IMiniportMidiVtbl, IMiniportTopology, IMiniportTopologyVtbl, IMiniportVtbl, IMiniportWaveCyclic, IMiniportWaveCyclicStream, IMiniportWaveCyclicStreamVtbl, IMiniportWaveCyclicVtbl, IMiniportWavePci, IMiniportWavePciStream, IMiniportWavePciStreamVtbl, IMiniportWavePciVtbl, IMiniportWaveRT, IMiniportWaveRTStream, IMiniportWaveRTStreamVtbl, IMiniportWaveRTVtbl, IMusicTechnology, IMusicTechnologyVtbl, IPinCount, IPinCountVtbl, IPort, IPortClsVersion, IPortClsVersionVtbl, IPortDMus, IPortDMusVtbl, IPortEvents, IPortEventsVtbl, IPortFilterDMus, IPortFilterDMusVtbl, IPortFilterTopology, IPortFilterTopologyVtbl, IPortFilterWaveCyclic, IPortFilterWaveCyclicVtbl, IPortFilterWavePci, IPortFilterWavePciVtbl, IPortFilterWaveRT, IPortFilterWaveRTVtbl, IPortPinDMus, IPortPinDMusVtbl, IPortPinWaveCyclic, IPortPinWaveCyclicVtbl, IPortPinWavePci, IPortPinWavePciVtbl, IPortPinWaveRT, IPortPinWaveRTVtbl, IPortTopology, IPortTopologyVtbl, IPortVtbl, IPortWaveCyclic, IPortWaveCyclicVtbl, IPortWavePci, IPortWavePciStream, IPortWavePciStreamVtbl, IPortWavePciVtbl, IPortWaveRT, IPortWaveRTStream, IPortWaveRTStreamInit, IPortWaveRTStreamInitVtbl, IPortWaveRTStreamVtbl, IPortWaveRTVtbl, IPowerNotify, IPowerNotifyVtbl, IRegistryKey, IRegistryKeyVtbl, IResourceList, IResourceListVtbl, IServiceGroup, IServiceGroupVtbl, IServiceSink, IServiceSinkVtbl, ISubdevice, ISubdeviceVtbl, IUnregisterPhysicalConnection, IUnregisterPhysicalConnectionVtbl, IUnregisterSubdevice, IUnregisterSubdeviceVtbl, KSPROPERTY_SETID_Topology, MiniportCategories, MiniportConnections, MiniportFilterDescriptor, MiniportNodes, MiniportPins, PinDataRangePointersBridge, PinDataRangePointersStreamCombined, PinDataRangePointersStreamDMusic, PinDataRangePointersStreamLegacy, PinDataRangesBridge, PinDataRangesStreamDMusic, PinDataRangesStreamLegacy, PinWaveCyclicAudioSet, PinWaveCyclicConnectionEventSet, PinWaveCyclicConnectionSet, PinWaveCyclicDRMSet, PinWaveCyclicEventSet, PinWaveCyclicPropertySet, PinWaveCyclicStreamingEventSet, PinWavePciAudioSet, PinWavePciConnectionSet, PinWavePciPropertySet, PortDMusPropertySet, PortFilterDMusPinSet, PortFilterDMusTopologySet, PortFilterTopologyPinSet, PortFilterTopologyTopologySet, PortFilterWaveCyclicPinSet, PortFilterWaveCyclicTopologySet, PortFilterWavePciPinSet, PortFilterWavePciTopologySet, PortFilterWaveRTPinSet, PortFilterWaveRTTopologySet, SynthProperties, TopologyPropertySet, WaveCyclicPropertySet, WavePciPropertySet, WaveRTPropertySet, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, eBridgeInputPin, eBridgeOutputPin, eFilterInputPinDM, eFilterInputPinLeg, eFilterOutputPin, eInputNode, eSynthNode, wszDescIn, wszDescOut};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CmResourceShareDeviceExclusive: _CM_SHARE_DISPOSITION = _CM_SHARE_DISPOSITION_CmResourceShareDeviceExclusive; // island enum // gen:800f30a17f94
pub const DMUS_STREAM_MIDI_CAPTURE: DMUS_STREAM_TYPE = DMUS_STREAM_TYPE_DMUS_STREAM_MIDI_CAPTURE; // island enum // gen:25a750ff3366
pub const DMUS_STREAM_MIDI_RENDER: DMUS_STREAM_TYPE = DMUS_STREAM_TYPE_DMUS_STREAM_MIDI_RENDER; // island enum // gen:2ca895f75bf9
pub const DelayedWorkQueue: _WORK_QUEUE_TYPE = _WORK_QUEUE_TYPE_DelayedWorkQueue; // island enum // gen:4502d24e8d8c
pub const DevicePowerState: _POWER_STATE_TYPE = _POWER_STATE_TYPE_DevicePowerState; // island enum // gen:ab2f327946d9
pub const DevicePropertyLegacyBusType: DEVICE_REGISTRY_PROPERTY = DEVICE_REGISTRY_PROPERTY_DevicePropertyLegacyBusType; // island enum // gen:966e13b08f49
pub const HighImportance: _KDPC_IMPORTANCE = _KDPC_IMPORTANCE_HighImportance; // island enum // gen:66c53b336648
pub const IOCTL_KS_PROPERTY: u32 = 0x2F0003; // mmixer-rust/src/prelude.rs // gen:e84c0b0352a3
pub const IOCTL_KS_READ_STREAM: u32 = 0x2F4017; // wdmaud-rust/src/prelude.rs // gen:47d8ecdd5a6f
pub const IOCTL_KS_RESET_STATE: u32 = 0x2F001B; // mmixer-rust/src/prelude.rs // gen:01db18d4c231
pub const IOCTL_KS_WRITE_STREAM: u32 = 0x2F8013; // wdmaud-rust/src/prelude.rs // gen:39197d4c3ae3
pub const InterruptSyncModeAll: INTERRUPTSYNCMODE = INTERRUPTSYNCMODE_InterruptSyncModeAll; // island enum // gen:02876d761394
pub const InterruptSyncModeNormal: INTERRUPTSYNCMODE = INTERRUPTSYNCMODE_InterruptSyncModeNormal; // island enum // gen:a982ef47585c
pub const InterruptSyncModeRepeat: INTERRUPTSYNCMODE = INTERRUPTSYNCMODE_InterruptSyncModeRepeat; // island enum // gen:4c0506616fd2
pub const KSEVENTS_NONE: KSEVENTS_LOCKTYPE = KSEVENTS_LOCKTYPE_KSEVENTS_NONE; // island enum // gen:4b6b22dea0a6
pub const KSEVENTS_SPINLOCK: KSEVENTS_LOCKTYPE = KSEVENTS_LOCKTYPE_KSEVENTS_SPINLOCK; // island enum // gen:4e417bce8201
pub const KSEVENT_CONNECTION_ENDOFSTREAM: KSEVENT_CONNECTION = KSEVENT_CONNECTION_KSEVENT_CONNECTION_ENDOFSTREAM; // island enum // gen:602549a13ca7
pub const KSEVENT_LOOPEDSTREAMING_POSITION: KSEVENT_LOOPEDSTREAMING = KSEVENT_LOOPEDSTREAMING_KSEVENT_LOOPEDSTREAMING_POSITION; // island enum // gen:e6e99d10c3db
pub const KSINTERFACE_STANDARD_LOOPED_STREAMING: KSINTERFACE_STANDARD = KSINTERFACE_STANDARD_KSINTERFACE_STANDARD_LOOPED_STREAMING; // island enum // gen:aa71d673872e
pub const KSINTERFACE_STANDARD_STREAMING: KSINTERFACE_STANDARD = KSINTERFACE_STANDARD_KSINTERFACE_STANDARD_STREAMING; // island enum // gen:576c4f6275b5
pub const KSPIN_COMMUNICATION_NONE: KSPIN_COMMUNICATION = KSPIN_COMMUNICATION_KSPIN_COMMUNICATION_NONE; // island enum // gen:0c2fff181a3e
pub const KSPIN_COMMUNICATION_SINK: KSPIN_COMMUNICATION = KSPIN_COMMUNICATION_KSPIN_COMMUNICATION_SINK; // island enum // gen:21ea6aa5d0a6
pub const KSPIN_DATAFLOW_IN: KSPIN_DATAFLOW = KSPIN_DATAFLOW_KSPIN_DATAFLOW_IN; // island enum // gen:8de214c29dfb
pub const KSPIN_DATAFLOW_OUT: KSPIN_DATAFLOW = KSPIN_DATAFLOW_KSPIN_DATAFLOW_OUT; // island enum // gen:11d3447ba2c5
pub const KSPROPERTY_AUDIO_POSITION: KSPROPERTY_AUDIO = KSPROPERTY_AUDIO_KSPROPERTY_AUDIO_POSITION; // island enum // gen:de19da4eb7fd
pub const KSPROPERTY_CONNECTION_ALLOCATORFRAMING: KSPROPERTY_CONNECTION = KSPROPERTY_CONNECTION_KSPROPERTY_CONNECTION_ALLOCATORFRAMING; // island enum // gen:b34b15f9546b
pub const KSPROPERTY_CONNECTION_DATAFORMAT: KSPROPERTY_CONNECTION = KSPROPERTY_CONNECTION_KSPROPERTY_CONNECTION_DATAFORMAT; // island enum // gen:9af1af99eb59
pub const KSPROPERTY_CONNECTION_STATE: KSPROPERTY_CONNECTION = KSPROPERTY_CONNECTION_KSPROPERTY_CONNECTION_STATE; // island enum // gen:2aeca08cc89e
pub const KSPROPERTY_DRMAUDIOSTREAM_CONTENTID: KSPROPERTY_DRMAUDIOSTREAM = KSPROPERTY_DRMAUDIOSTREAM_KSPROPERTY_DRMAUDIOSTREAM_CONTENTID; // island enum // gen:daa5505a4cac
pub const KSPROPERTY_PIN_CATEGORY: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_CATEGORY; // island enum // gen:a94f0d14a995
pub const KSPROPERTY_PIN_CINSTANCES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_CINSTANCES; // island enum // gen:3edda5e92873
pub const KSPROPERTY_PIN_COMMUNICATION: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_COMMUNICATION; // island enum // gen:cdcaae2b8a7c
pub const KSPROPERTY_PIN_CONSTRAINEDDATARANGES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_CONSTRAINEDDATARANGES; // island enum // gen:ab2c13416dbe
pub const KSPROPERTY_PIN_CTYPES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_CTYPES; // island enum // gen:e9f87c2bc9f8
pub const KSPROPERTY_PIN_DATAFLOW: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_DATAFLOW; // island enum // gen:4f665c61853f
pub const KSPROPERTY_PIN_DATAINTERSECTION: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_DATAINTERSECTION; // island enum // gen:96833d940ef2
pub const KSPROPERTY_PIN_DATARANGES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_DATARANGES; // island enum // gen:a4fd3b01d83f
pub const KSPROPERTY_PIN_GLOBALCINSTANCES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_GLOBALCINSTANCES; // island enum // gen:4ad62990b4b7
pub const KSPROPERTY_PIN_INTERFACES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_INTERFACES; // island enum // gen:8e59940fb1c2
pub const KSPROPERTY_PIN_MEDIUMS: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_MEDIUMS; // island enum // gen:dde1c6f0153a
pub const KSPROPERTY_PIN_NAME: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_NAME; // island enum // gen:d3b4a845f746
pub const KSPROPERTY_PIN_NECESSARYINSTANCES: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_NECESSARYINSTANCES; // island enum // gen:439606d1a811
pub const KSPROPERTY_PIN_PHYSICALCONNECTION: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_PHYSICALCONNECTION; // island enum // gen:4c527dc48eb6
pub const KSPROPERTY_PIN_PROPOSEDATAFORMAT: KSPROPERTY_PIN = KSPROPERTY_PIN_KSPROPERTY_PIN_PROPOSEDATAFORMAT; // island enum // gen:47118a2fc596
pub const KSPROPERTY_SYNTH_CAPS: KSPROPERTY_SYNTH = KSPROPERTY_SYNTH_KSPROPERTY_SYNTH_CAPS; // island enum // gen:a70b2e4ca032
pub const KSPROPERTY_SYNTH_CHANNELGROUPS: KSPROPERTY_SYNTH = KSPROPERTY_SYNTH_KSPROPERTY_SYNTH_CHANNELGROUPS; // island enum // gen:a49280d38e8f
pub const KSPROPERTY_SYNTH_LATENCYCLOCK: KSPROPERTY_SYNTH = KSPROPERTY_SYNTH_KSPROPERTY_SYNTH_LATENCYCLOCK; // island enum // gen:73b058455bc8
pub const KSPROPERTY_SYNTH_PORTPARAMETERS: KSPROPERTY_SYNTH = KSPROPERTY_SYNTH_KSPROPERTY_SYNTH_PORTPARAMETERS; // island enum // gen:25007da8764d
pub const KSPROPERTY_TOPOLOGY_CATEGORIES: KSPROPERTY_TOPOLOGY = KSPROPERTY_TOPOLOGY_KSPROPERTY_TOPOLOGY_CATEGORIES; // island enum // gen:614e17645a60
pub const KSPROPERTY_TOPOLOGY_CONNECTIONS: KSPROPERTY_TOPOLOGY = KSPROPERTY_TOPOLOGY_KSPROPERTY_TOPOLOGY_CONNECTIONS; // island enum // gen:a8c142ed6a2b
pub const KSPROPERTY_TOPOLOGY_NAME: KSPROPERTY_TOPOLOGY = KSPROPERTY_TOPOLOGY_KSPROPERTY_TOPOLOGY_NAME; // island enum // gen:3d094d6e1cb4
pub const KSPROPERTY_TOPOLOGY_NODES: KSPROPERTY_TOPOLOGY = KSPROPERTY_TOPOLOGY_KSPROPERTY_TOPOLOGY_NODES; // island enum // gen:45c7352142bb
pub const KSRESET_BEGIN: KSRESET = KSRESET_KSRESET_BEGIN; // island enum // gen:bf93cf1b7e1b
pub const KSRESET_END: KSRESET = KSRESET_KSRESET_END; // island enum // gen:d72e8105ea89
pub const KSSTATE_ACQUIRE: KSSTATE = KSSTATE_KSSTATE_ACQUIRE; // island enum // gen:7dde91eba2da
pub const KSSTATE_PAUSE: KSSTATE = KSSTATE_KSSTATE_PAUSE; // island enum // gen:5fef7348c414
pub const KSSTATE_RUN: KSSTATE = KSSTATE_KSSTATE_RUN; // island enum // gen:1c35b3bfde34
pub const KSSTATE_STOP: KSSTATE = KSSTATE_KSSTATE_STOP; // island enum // gen:39952aebc96a
pub const KeepObject: _IO_ALLOCATION_ACTION = _IO_ALLOCATION_ACTION_KeepObject; // island enum // gen:c6b5aa02e7c5
pub const KsAcquireAndRemoveOnlySingleItem: KSIRP_REMOVAL_OPERATION = KSIRP_REMOVAL_OPERATION_KsAcquireAndRemoveOnlySingleItem; // island enum // gen:d33528d9e107
pub const KsListEntryHead: KSLIST_ENTRY_LOCATION = KSLIST_ENTRY_LOCATION_KsListEntryHead; // island enum // gen:5a5ce02d3f6f
pub const KsListEntryTail: KSLIST_ENTRY_LOCATION = KSLIST_ENTRY_LOCATION_KsListEntryTail; // island enum // gen:9144da38cd78
pub const LowPagePriority: _MM_PAGE_PRIORITY = _MM_PAGE_PRIORITY_LowPagePriority; // island enum // gen:2aa180691485
pub const NormalPagePriority: _MM_PAGE_PRIORITY = _MM_PAGE_PRIORITY_NormalPagePriority; // island enum // gen:1d260ee721fc
pub const PowerDeviceD0: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD0; // island enum // gen:62f823c36cb8
pub const PowerDeviceD1: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD1; // island enum // gen:1d6d128b9a65
pub const PowerDeviceD2: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD2; // island enum // gen:44da9d22c979
pub const PowerDeviceD3: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD3; // island enum // gen:d960128db132
pub const PowerDeviceUnspecified: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceUnspecified; // island enum // gen:a5c4d6945cce
pub const PowerSystemUnspecified: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemUnspecified; // island enum // gen:73fbdaabdc7a
pub const PowerSystemWorking: _SYSTEM_POWER_STATE = _SYSTEM_POWER_STATE_PowerSystemWorking; // island enum // gen:b717fcb39eb9
pub const SystemPowerState: _POWER_STATE_TYPE = _POWER_STATE_TYPE_SystemPowerState; // island enum // gen:5ceef45511fc
extern "C" {
    pub fn _swprintf(buf: *mut WCHAR, fmt: *const WCHAR, ...) -> c_int; // hdaudbus-rust/src/prelude.rs // gen:7e87ab7c5555
    pub static GUID_NULL: GUID; // kmixer-rust/src/types_amd64.rs // gen:297751807069
    pub static KSEVENTSETID_Connection: GUID; // mmixer-rust/src/types_amd64.rs // gen:cd241c0ab2c7
    pub static KSEVENTSETID_LoopedStreaming: GUID; // mmixer-rust/src/types_amd64.rs // gen:be053d28e998
    pub static KSMUSIC_TECHNOLOGY_PORT: GUID; // mmixer-rust/src/types_amd64.rs // gen:4606e3e94cb3
    pub static KSPROPSETID_Audio: GUID; // mmixer-rust/src/types_amd64.rs // gen:12c70a43e678
    pub static KSPROPSETID_Connection: GUID; // kmixer-rust/src/types_amd64.rs // gen:b4f7e0d4c99f
    pub static KSPROPSETID_DrmAudioStream: GUID; // mmixer-rust/src/types_amd64.rs // gen:3efc28470457
    pub static KSPROPSETID_Pin: GUID; // kmixer-rust/src/types_amd64.rs // gen:5f4fd7f31a58
    pub static KSPROPSETID_Topology: GUID; // kmixer-rust/src/types_amd64.rs // gen:b5118802c1af
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnClose;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnDeviceIoControl;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnFastDeviceIoControl;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnFastRead;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnFastWrite;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnFlush;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnQuerySecurity;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnRead;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnSetSecurity;
pub use crate::portcls::dispatcher_cpp_h::Dispatch_fnWrite;
pub use crate::portcls::pin_wavecyclic_cpp_h::ENDOFSTREAM_EVENT_CONTEXT;
pub use crate::portcls::service_group_cpp_h::GROUP_ENTRY;
pub use crate::portcls::pin_wavecyclic_cpp_h::LOOPEDSTREAMING_EVENT_CONTEXT;
pub use crate::portcls::pin_dmus_cpp_h::NewPortPinDMus;
pub use crate::portcls::pin_wavert_cpp_h::NewPortPinWaveRT;
pub use crate::portcls::propertyhandler_cpp_h::PinPropertyHandler;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicAddEndOfStreamEvent;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicAddLoopedStreamEvent;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicAllocatorFraming;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicAudioPosition;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicDRMHandler;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicDataFormat;
pub use crate::portcls::pin_wavecyclic_cpp_h::PinWaveCyclicState;
pub use crate::portcls::pin_wavepci_cpp_h::PinWavePciAllocatorFraming;
pub use crate::portcls::pin_wavepci_cpp_h::PinWavePciAudioPosition;
pub use crate::portcls::pin_wavepci_cpp_h::PinWavePciDataFormat;
pub use crate::portcls::pin_wavepci_cpp_h::PinWavePciState;
pub use crate::portcls::miniport_dmus_cpp_h::PropertyHandler_Synth;
pub use crate::portcls::propertyhandler_cpp_h::TopologyPropertyHandler;
pub use crate::portcls::miniport_cpp_h::cxx_operator_new;
// ==== end cross-TU definitions ====

// ==== port resolve: substrate helpers (generated) ====
pub use ntkrnl_sys::mm::ADDRESS_AND_SIZE_TO_SPAN_PAGES;
pub use ntkrnl_sys::inline::ex::ExAllocateFromNPagedLookasideList;
pub use ntkrnl_sys::ddk::ExAllocatePoolWithTag;
pub use ntkrnl_sys::ddk::ExFreePoolWithTag;
pub use ntkrnl_sys::inline::ex::ExFreeToNPagedLookasideList;
#[cfg(not(target_arch = "x86"))]
pub use ntkrnl_sys::ddk::ExInterlockedInsertTailList;
#[cfg(target_arch = "x86")]
pub use ntkrnl_sys::driver_ddk::ExInterlockedInsertTailList;
pub use ntkrnl_sys::inline::common::InitializeListHead;
pub use ntkrnl_sys::inline::common::InsertHeadList;
pub use ntkrnl_sys::inline::common::InsertTailList;
pub use ntkrnl_sys::ddk::IoAcquireRemoveLockEx;
pub use ntkrnl_sys::driver_ddk::IoCallDriver;
pub use ntkrnl_sys::driver_ddk::IoCompleteRequest;
pub use ntkrnl_sys::ddk::IoReleaseRemoveLockAndWaitEx;
pub use ntkrnl_sys::ddk::IoReleaseRemoveLockEx;
pub use ntkrnl_sys::inline::common::IsEqualGUIDAligned;
pub use ntkrnl_sys::inline::common::IsListEmpty;
#[cfg(not(target_arch = "x86_64"))]
pub use ntkrnl_sys::ddk::KeGetCurrentIrql;
#[cfg(target_arch = "x86_64")]
pub use ntkrnl_sys::ke::KeGetCurrentIrql;
pub use ntkrnl_sys::ddk::KeSetEvent;
pub use ntkrnl_sys::constants::MAXULONG;
pub use ntkrnl_sys::inline::mm::MmGetMdlByteCount;
pub use ntkrnl_sys::inline::mm::MmGetMdlByteOffset;
pub use ntkrnl_sys::mm::MmNonCached;
pub use ntkrnl_sys::mm::NonPagedPool;
pub use ntkrnl_sys::constants::OBJ_CASE_INSENSITIVE;
pub use ntkrnl_sys::constants::OBJ_INHERIT;
pub use ntkrnl_sys::constants::OBJ_KERNEL_HANDLE;
pub use ntkrnl_sys::constants::OBJ_OPENIF;
pub use ntkrnl_sys::mm::PagedPool;
pub use ntkrnl_sys::inline::common::RemoveEntryList;
pub use ntkrnl_sys::inline::common::RemoveHeadList;
pub use ntkrnl_sys::ddk::RtlAssert;
pub use ntkrnl_sys::constants::STATUS_ACCESS_DENIED;
pub use ntkrnl_sys::constants::STATUS_BUFFER_OVERFLOW;
pub use ntkrnl_sys::constants::STATUS_BUFFER_TOO_SMALL;
pub use ntkrnl_sys::constants::STATUS_CANCELLED;
pub use ntkrnl_sys::base::STATUS_INSUFFICIENT_RESOURCES;
pub use ntkrnl_sys::constants::STATUS_INVALID_DEVICE_REQUEST;
pub use ntkrnl_sys::constants::STATUS_INVALID_HANDLE;
pub use ntkrnl_sys::constants::STATUS_INVALID_PARAMETER;
pub use ntkrnl_sys::constants::STATUS_INVALID_PARAMETER_2;
pub use ntkrnl_sys::constants::STATUS_MORE_ENTRIES;
pub use ntkrnl_sys::constants::STATUS_NOT_FOUND;
pub use ntkrnl_sys::base::STATUS_NOT_IMPLEMENTED;
pub use ntkrnl_sys::constants::STATUS_NOT_SUPPORTED;
pub use ntkrnl_sys::base::STATUS_NO_MEMORY;
pub use ntkrnl_sys::constants::STATUS_PENDING;
pub use ntkrnl_sys::base::STATUS_SUCCESS;
pub use ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
// ==== end substrate helpers ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use ddk_macros_rust::{Int32x32To64, KeQueryTickCount, MmGetSystemAddressForMdl, MmGetSystemAddressForMdlSafe, NdisAcquireSpinLock, NdisChainBufferAtBack, NdisChainBufferAtFront, NdisCopyLookaheadData, NdisDprAcquireSpinLock, NdisDprReleaseSpinLock, NdisGetFirstBufferFromPacketSafe, NdisInterruptLatched, NdisInterruptLevelSensitive, NdisQueryBuffer, NdisReleaseSpinLock, PROTOCOL_RESERVED_SIZE_IN_PACKET, RTL_CONSTANT_OBJECT_ATTRIBUTES, TdiBuildAccept, TdiBuildAction, TdiBuildAssociateAddress, TdiBuildBaseIrp, TdiBuildConnect, TdiBuildDisassociateAddress, TdiBuildDisconnect, TdiBuildInternalDeviceControlIrp, TdiBuildListen, TdiBuildQueryInformation, TdiBuildReceive, TdiBuildReceiveDatagram, TdiBuildSend, TdiBuildSendDatagram, TdiBuildSetEventHandler, TdiBuildSetInformation, __tdi_request};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const IOCTL_KS_DISABLE_EVENT: u32 = 0x2F000B; // clang, pin_wavecyclic.cpp
pub const IOCTL_KS_ENABLE_EVENT: u32 = 0x2F0007; // clang, pin_wavecyclic.cpp
pub const IOCTL_KS_HANDSHAKE: u32 = 0x2F001F; // clang, pin_wavert.cpp
pub const IOCTL_KS_METHOD: u32 = 0x2F000F; // clang, pin_wavert.cpp
pub const KSPROPERTY_PIN_COMMUNICATIONS: KSPROPERTY_PIN = 7; // clang, adapter.cpp
pub const KSPROPERTY_PIN_PROPOSEDATAFORMAT2: KSPROPERTY_PIN = 0xE; // clang, adapter.cpp
pub const KSPROPERTY_PIN_PROPOSEDATAFORMAT_EX: KSPROPERTY_PIN = 0xE; // clang, adapter.cpp
pub const MPU401_CMD_RESET: u32 = 0xFF; // clang, miniport_dmus.cpp
pub const MPU401_CMD_UART: u32 = 0x3F; // clang, miniport_dmus.cpp
pub const MPU401_DRR: u32 = 0x40; // clang, miniport_dmus.cpp
pub const MPU401_DSR: u32 = 0x80; // clang, miniport_dmus.cpp
pub const MPU401_REG_COMMAND: u32 = 1; // clang, miniport_dmus.cpp
pub const MPU401_REG_DATA: u32 = 0; // clang, miniport_dmus.cpp
pub const MPU401_REG_STATUS: u32 = 1; // clang, miniport_dmus.cpp
pub const STREAM_DATA_OFFSET: u32 = 0; // clang, irpstream.cpp
pub const TAG_PORTCLASS: u32 = 0x534C4350; // clang, adapter.cpp
pub const kMPUPollTimeout: u32 = 2; // clang, miniport_dmus.cpp
pub const kMaxNumCaptureStreams: u32 = 1; // clang, miniport_dmus.cpp
pub const kMaxNumDMusicRenderStreams: u32 = 1; // clang, miniport_dmus.cpp
pub const kMaxNumLegacyRenderStreams: u32 = 1; // clang, miniport_dmus.cpp
pub const kOneMillisec: u32 = 0x2710; // clang, miniport_dmus.cpp
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
pub use crate::types::__uuid__IID_IMXF as IID_IMXF; // sdk alias
pub use crate::types::__uuid__KSAUDFNAME_DMUSIC_MPU_IN as KSAUDFNAME_DMUSIC_MPU_IN; // sdk alias
pub use crate::types::__uuid__KSAUDFNAME_DMUSIC_MPU_OUT as KSAUDFNAME_DMUSIC_MPU_OUT; // sdk alias
pub use crate::types::__uuid__KSDATAFORMAT_SUBTYPE_DIRECTMUSIC as KSDATAFORMAT_SUBTYPE_DIRECTMUSIC; // sdk alias
pub use crate::types::__uuid__KSPROPSETID_Synth as KSPROPSETID_Synth; // sdk alias
// ==== end port externs ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_MiniportDriverDMusUART: GUID = GUID { Data1: 0xd3f0ce1c, Data2: 0xFFFC, Data3: 0x11D1, Data4: [0x81, 0xB0, 0x00, 0x60, 0x08, 0x33, 0x16, 0xC1] };
#[no_mangle]
pub static CLSID_MiniportDriverDMusUARTCapture: GUID = GUID { Data1: 0xD3F0CE1D, Data2: 0xFFFC, Data3: 0x11D1, Data4: [0x81, 0xB0, 0x00, 0x60, 0x08, 0x33, 0x16, 0xC1] };
#[no_mangle]
pub static CLSID_MiniportDriverFmSynth: GUID = GUID { Data1: 0xb4c90ae0, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static CLSID_MiniportDriverFmSynthWithVol: GUID = GUID { Data1: 0xe5a3c139, Data2: 0xf0f2, Data3: 0x11d1, Data4: [0x81, 0xaf, 0x00, 0x60, 0x08, 0x33, 0x16, 0xc1] };
#[no_mangle]
pub static CLSID_MiniportDriverUart: GUID = GUID { Data1: 0xb4c90ae1, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static CLSID_PortDMus: GUID = GUID { Data1: 0xb7902fe9, Data2: 0xfb0a, Data3: 0x11d1, Data4: [0x81, 0xb0, 0x00, 0x60, 0x08, 0x33, 0x16, 0xc1] };
#[no_mangle]
pub static CLSID_PortMidi: GUID = GUID { Data1: 0xb4c90a43, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static CLSID_PortTopology: GUID = GUID { Data1: 0xb4c90a32, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static CLSID_PortWaveCyclic: GUID = GUID { Data1: 0xb4c90a2a, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static CLSID_PortWavePci: GUID = GUID { Data1: 0xb4c90a54, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static CLSID_PortWaveRT: GUID = GUID { Data1: 0xcc9be57a, Data2: 0xeb9e, Data3: 0x42b4, Data4: [0x94, 0xfc, 0xc, 0xad, 0x3d, 0xbc, 0xe7, 0xfa] };
#[no_mangle]
pub static IID_IAdapterPowerManagement: GUID = GUID { Data1: 0x793417D0, Data2: 0x35FE, Data3: 0x11D1, Data4: [0xAD, 0x08, 0x00, 0xA0, 0xC9, 0x0A, 0xB1, 0xB0] };
#[no_mangle]
pub static IID_IDmaChannel: GUID = GUID { Data1: 0x22C6AC61, Data2: 0x851B, Data3: 0x11D0, Data4: [0x9A, 0x7F, 0x00, 0xAA, 0x00, 0x38, 0xAC, 0xFE] };
#[no_mangle]
pub static IID_IDrmPort: GUID = GUID { Data1: 0x286D3DF8, Data2: 0xCA22, Data3: 0x4E2E, Data4: [0xB9, 0xBC, 0x20, 0xB4, 0xF0, 0xE2, 0x01, 0xCE] };
#[no_mangle]
pub static IID_IDrmPort2: GUID = GUID { Data1: 0x1ACCE59C, Data2: 0x7311, Data3: 0x4B6B, Data4: [0x9F, 0xBA, 0xCC, 0x3B, 0xA5, 0x9A, 0xCD, 0xCE] };
#[no_mangle]
pub static IID_IInterruptSync: GUID = GUID { Data1: 0x22C6AC63, Data2: 0x851B, Data3: 0x11D0, Data4: [0x9A, 0x7F, 0x00, 0xAA, 0x00, 0x38, 0xAC, 0xFE] };
#[no_mangle]
pub static IID_IMiniport: GUID = GUID { Data1: 0xb4c90a24, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IMiniportDMus: GUID = GUID { Data1: 0xc096df9d, Data2: 0xfb09, Data3: 0x11d1, Data4: [0x81, 0xb0, 0x00, 0x60, 0x08, 0x33, 0x16, 0xc1] };
#[no_mangle]
pub static IID_IMiniportMidi: GUID = GUID { Data1: 0xb4c90a41, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IMiniportTopology: GUID = GUID { Data1: 0xb4c90a31, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IMiniportWaveCyclic: GUID = GUID { Data1: 0xb4c90a27, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IMiniportWavePci: GUID = GUID { Data1: 0xb4c90a52, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IMiniportWaveRT: GUID = GUID { Data1: 0xf9fc4d6, Data2: 0x6061, Data3: 0x4f3c, Data4: [0xb1, 0xfc, 0x7, 0x5e, 0x35, 0xf7, 0x96, 0xa] };
#[no_mangle]
pub static IID_IMusicTechnology: GUID = GUID { Data1: 0x80396C3C, Data2: 0xCBCB, Data3: 0x409B, Data4: [0x9F, 0x65, 0x4F, 0x1E, 0x74, 0x67, 0xCD, 0xAF] };
#[no_mangle]
pub static IID_IPinCount: GUID = GUID { Data1: 0x5dadb7dc, Data2: 0xa2cb, Data3: 0x4540, Data4: [0xa4, 0xa8, 0x42, 0x5e, 0xe4, 0xae, 0x90, 0x51] };
#[no_mangle]
pub static IID_IPort: GUID = GUID { Data1: 0xb4c90a25, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IPortClsVersion: GUID = GUID { Data1: 0x7D89A7BB, Data2: 0x869B, Data3: 0x4567, Data4: [0x8D, 0xBE, 0x1E, 0x16, 0x8C, 0xC8, 0x53, 0xDE] };
#[no_mangle]
pub static IID_IPortDMus: GUID = GUID { Data1: 0xc096df9c, Data2: 0xfb09, Data3: 0x11d1, Data4: [0x81, 0xb0, 0x00, 0x60, 0x08, 0x33, 0x16, 0xc1] };
#[no_mangle]
pub static IID_IPortEvents: GUID = GUID { Data1: 0xA80F29C4, Data2: 0x5498, Data3: 0x11D2, Data4: [0x95, 0xD9, 0x00, 0xC0, 0x4F, 0xB9, 0x25, 0xD3] };
#[no_mangle]
pub static IID_IPortMidi: GUID = GUID { Data1: 0xb4c90a40, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IPortTopology: GUID = GUID { Data1: 0xb4c90a30, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IPortWaveCyclic: GUID = GUID { Data1: 0xb4c90a26, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IPortWavePci: GUID = GUID { Data1: 0xb4c90a50, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IPortWavePciStream: GUID = GUID { Data1: 0xb4c90a51, Data2: 0x5791, Data3: 0x11d0, Data4: [0x86, 0xf9, 0x00, 0xa0, 0xc9, 0x11, 0xb5, 0x44] };
#[no_mangle]
pub static IID_IPortWaveRT: GUID = GUID { Data1: 0x339ff909, Data2: 0x68a9, Data3: 0x4310, Data4: [0xb0, 0x9b, 0x27, 0x4e, 0x96, 0xee, 0x4c, 0xbd] };
#[no_mangle]
pub static IID_IPortWaveRTStream: GUID = GUID { Data1: 0x1809ce5a, Data2: 0x64bc, Data3: 0x4e62, Data4: [0xbd, 0x7d, 0x95, 0xbc, 0xe4, 0x3d, 0xe3, 0x93] };
#[no_mangle]
pub static IID_IPowerNotify: GUID = GUID { Data1: 0x3DD648B8, Data2: 0x969F, Data3: 0x11D1, Data4: [0x95, 0xA9, 0x00, 0xC0, 0x4F, 0xB9, 0x25, 0xD3] };
#[no_mangle]
pub static IID_IRegistryKey: GUID = GUID { Data1: 0xE8DA4302, Data2: 0xF304, Data3: 0x11D0, Data4: [0x95, 0x8B, 0x00, 0xC0, 0x4F, 0xB9, 0x25, 0xD3] };
#[no_mangle]
pub static IID_IServiceGroup: GUID = GUID { Data1: 0x22C6AC65, Data2: 0x851B, Data3: 0x11D0, Data4: [0x9A, 0x7F, 0x00, 0xAA, 0x00, 0x38, 0xAC, 0xFE] };
#[no_mangle]
pub static IID_IServiceSink: GUID = GUID { Data1: 0x22C6AC64, Data2: 0x851B, Data3: 0x11D0, Data4: [0x9A, 0x7F, 0x00, 0xAA, 0x00, 0x38, 0xAC, 0xFE] };
#[no_mangle]
pub static IID_IUnregisterPhysicalConnection: GUID = GUID { Data1: 0x6c38e231, Data2: 0x2a0d, Data3: 0x428d, Data4: [0x81, 0xf8, 0x07, 0xcc, 0x42, 0x8b, 0xb9, 0xa4] };
#[no_mangle]
pub static IID_IUnregisterSubdevice: GUID = GUID { Data1: 0x16738177, Data2: 0xe199, Data3: 0x41f9, Data4: [0x9a, 0x87, 0xab, 0xb2, 0xa5, 0x43, 0x2f, 0x21] };
// ==== end INITGUID storage ====


// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
pub trait CTruth { fn c_truth(self) -> bool; }
macro_rules! c_truth_int { ($($t:ty)*) => { $(impl CTruth for $t { #[inline(always)] fn c_truth(self) -> bool { self != 0 } })* }; }
c_truth_int!(i8 u8 i16 u16 i32 u32 i64 u64 isize usize);
impl CTruth for bool { #[inline(always)] fn c_truth(self) -> bool { self } }
impl<T: ?Sized> CTruth for *const T { #[inline(always)] fn c_truth(self) -> bool { !self.is_null() } }
impl<T: ?Sized> CTruth for *mut T { #[inline(always)] fn c_truth(self) -> bool { !self.is_null() } }
// drivers/wdm/audio/backpln/portcls/private.hpp:26: #define PC_ASSERT(exp) (VOID)((!(exp)) ? RtlAssert((PVOID) #exp, (PVOID)__FILE__, __LINE__, NULL ), FALSE : TRUE) // gen:ce5c0ed360b7
#[allow(unused_macros)]
macro_rules! PC_ASSERT {
    ($exp:expr $(,)?) => {{
        if !$crate::prelude::CTruth::c_truth($exp) {
            RtlAssert(
                concat!(stringify!($exp), "\0").as_ptr() as PVOID,
                (concat!(file!(), "\0").as_ptr() as *const core::ffi::c_char) as PVOID,
                (line!() as _),
                core::ptr::null_mut(),
            );
        }
    }};
}
#[allow(unused_imports)]
pub(crate) use PC_ASSERT;
// drivers/wdm/audio/backpln/portcls/private.hpp:30: #define PC_ASSERT_IRQL(x) PC_ASSERT(KeGetCurrentIrql() <= (x)) // gen:972dd7ec070c
#[allow(unused_macros)]
macro_rules! PC_ASSERT_IRQL {
    ($x:expr $(,)?) => {
        PC_ASSERT!(KeGetCurrentIrql() <= ($x))
    };
}
#[allow(unused_imports)]
pub(crate) use PC_ASSERT_IRQL;
// drivers/wdm/audio/backpln/portcls/miniport_dmus.cpp:257: #define UartFifoOkForRead(status) ((status & MPU401_DSR) == 0) // gen:85f27e7ff8c8
#[allow(unused_macros)]
macro_rules! UartFifoOkForRead {
    ($status:expr $(,)?) => {
        (((($status) as i64) & (MPU401_DSR as i64)) == 0)
    };
}
#[allow(unused_imports)]
pub(crate) use UartFifoOkForRead;
// drivers/wdm/audio/backpln/portcls/miniport_dmus.cpp:256: #define UartFifoOkForWrite(status) ((status & MPU401_DRR) == 0) // gen:b45dd6f2a794
#[allow(unused_macros)]
macro_rules! UartFifoOkForWrite {
    ($status:expr $(,)?) => {
        (((($status) as i64) & (MPU401_DRR as i64)) == 0)
    };
}
#[allow(unused_imports)]
pub(crate) use UartFifoOkForWrite;
// ==== end port macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! KSCREATE_ITEM_IRP_STORAGE { ($p0:expr $(,)?) => { (*((core::ptr::addr_of_mut!((*$p0).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[(0) as usize])) as *mut PKSOBJECT_CREATE_ITEM)) }; }
pub use crate::KSCREATE_ITEM_IRP_STORAGE;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! KSEVENT_ITEM_IRP_STORAGE { ($p0:expr $(,)?) => { (*((core::ptr::addr_of_mut!((*$p0).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[(3) as usize])) as *mut *const KSEVENT_ITEM)) }; }
pub use crate::KSEVENT_ITEM_IRP_STORAGE;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! KSPROPERTY_ITEM_IRP_STORAGE { ($p0:expr $(,)?) => { (*((core::ptr::addr_of_mut!((*$p0).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[(3) as usize])) as *mut *const KSPROPERTY_ITEM)) }; }
pub use crate::KSPROPERTY_ITEM_IRP_STORAGE;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! KSPROPERTY_SET_IRP_STORAGE { ($p0:expr $(,)?) => { (*((core::ptr::addr_of_mut!((*$p0).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[(0) as usize])) as *mut *const KSPROPERTY_SET)) }; }
pub use crate::KSPROPERTY_SET_IRP_STORAGE;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GTI_MILLISECONDS { ($p0:expr $(,)?) => { ((($p0) as ULONGLONG) * 10000) }; } // gen:108b0521d1de
#[macro_export] macro_rules! PACKAGE_EVT { ($p0:expr $(,)?) => { ((*$p0).usFlags & 0x0002) }; } // gen:fd03860292fb
#[macro_export] macro_rules! ROUND_TO_PAGES { ($p0:expr $(,)?) => { ((((($p0) as ULONG_PTR) + 0x1000) - 1) & (!(0x1000 - 1))) }; } // gen:37637bdd2af5
pub const PCFILTER_NODE: ULONG = (((-(1 as c_int))) as ULONG); // gen:1df7939b021f
pub const PORT_CLASS_DEVICE_EXTENSION_SIZE: usize = (64usize * core::mem::size_of::<ULONG_PTR>()); // gen:9976da8f29fa
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub const STATUS_DEVICE_CONFIGURATION_ERROR: NTSTATUS = 0xc0000182usize as NTSTATUS; // gen:771b762b0541
pub const STATUS_DEVICE_NOT_READY: NTSTATUS = 0xc00000a3usize as NTSTATUS; // gen:d1c70c7e7e06
pub const STATUS_INVALID_BUFFER_SIZE: NTSTATUS = 0xc0000206usize as NTSTATUS; // gen:0fa296625f6b
pub const STATUS_INVALID_DEVICE_STATE: NTSTATUS = 0xc0000184usize as NTSTATUS; // gen:c423c009ad26
pub const STATUS_IO_DEVICE_ERROR: NTSTATUS = 0xc0000185usize as NTSTATUS; // gen:498bede7b65e
pub const STATUS_MORE_PROCESSING_REQUIRED: NTSTATUS = 0xc0000016usize as NTSTATUS; // gen:7171c861abd9
pub const STATUS_NO_MATCH: NTSTATUS = 0xc0000272usize as NTSTATUS; // gen:6ebf4eeb05f7
pub use crate::{GTI_MILLISECONDS, PACKAGE_EVT, ROUND_TO_PAGES};
// ==== end SDK header macros ====
