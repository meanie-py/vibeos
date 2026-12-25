use crate::prelude::*;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, KeInitializeEvent, KeWaitForSingleObject, LARGE_INTEGER, _EVENT_TYPE_NotificationEvent, PsGetCurrentThread};
use core::ffi::c_void;
use core::sync::atomic::AtomicU32;
use super::rwlock_core;

// ---- file-scope preamble (translated) ----
// #undef NdisAcquireSpinLock, NdisAllocateSpinLock, NdisDprAcquireSpinLock, NdisDprReleaseSpinLock, NdisFreeSpinLock, NdisReleaseSpinLock: preprocessor directives with no Rust declaration to emit.
/// The kernel side of rwlock_core. The C's counts are plain; a waiting writer on another processor
/// reads them, so they are atomic here.
struct RwLock(PNDIS_RW_LOCK);

impl RwLock {
    fn spin(&self) -> *mut KSPIN_LOCK {
        unsafe { &raw mut (*self.0).__bindgen_anon_1.__bindgen_anon_1.SpinLock }
    }
}

impl rwlock_core::Platform for RwLock {
    fn processor(&self) -> usize {
        unsafe { KeGetCurrentProcessorNumber() as usize }
    }
    fn processors(&self) -> usize {
        unsafe { KeNumberProcessorsValue() as usize }
    }
    fn shared(&self, processor: usize) -> &AtomicU32 {
        unsafe { AtomicU32::from_ptr(&raw mut (*self.0).__bindgen_anon_2.RefCount[processor].RefCount) }
    }
    fn spin_lock(&self) {
        unsafe { KeAcquireSpinLockAtDpcLevel(self.spin()) }
    }
    fn spin_unlock(&self) {
        unsafe { KeReleaseSpinLockFromDpcLevel(self.spin()) }
    }
    fn spin_held(&self) -> bool {
        unsafe { self.spin().read_volatile() != 0 }
    }
    fn is_owner(&self) -> bool {
        unsafe { (*self.0).__bindgen_anon_1.__bindgen_anon_1.Context == PsGetCurrentThread().cast() }
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdisInitializeReadWriteLock(Lock: PNDIS_RW_LOCK) {
    RtlZeroMemory!(Lock as *mut core::ffi::c_void, core::mem::size_of::<NDIS_RW_LOCK>());

    KeInitializeSpinLock(core::ptr::addr_of_mut!((*Lock).__bindgen_anon_1.__bindgen_anon_1.SpinLock));
}
#[no_mangle]
pub unsafe extern "system" fn NdisAcquireReadWriteLock(
    Lock: PNDIS_RW_LOCK,
    fWrite: BOOLEAN,
    LockState: PLOCK_STATE,
) {
    ASSERT_IRQL!(DISPATCH_LEVEL);

    if fWrite != 0 {
        if (*Lock).__bindgen_anon_1.__bindgen_anon_1.Context == (PsGetCurrentThread()).cast() {
            (*LockState).LockState = 2;
        } else {
            KeAcquireSpinLock(
                core::ptr::addr_of_mut!((*Lock).__bindgen_anon_1.__bindgen_anon_1.SpinLock),
                core::ptr::addr_of_mut!((*LockState).OldIrql),
            );
            rwlock_core::wait_for_shared(&RwLock(Lock));
            (*Lock).__bindgen_anon_1.__bindgen_anon_1.Context = (PsGetCurrentThread()).cast();
            (*LockState).LockState = 4;
        }
    } else {
        KeRaiseIrql(
            (DISPATCH_LEVEL) as KIRQL,
            core::ptr::addr_of_mut!((*LockState).OldIrql),
        );
        rwlock_core::acquire_shared(&RwLock(Lock));
        // Context names the exclusive owner only. The C stores a reader here too and never clears it,
        // so that thread's next exclusive acquire passes for a recursive one and takes no lock.
        (*LockState).LockState = 3;
    }
}
#[no_mangle]
pub unsafe extern "system" fn NdisReleaseReadWriteLock(
    Lock: PNDIS_RW_LOCK,
    LockState: PLOCK_STATE,
) {
    match (*LockState).LockState as i32 {
        2 => {
            return;
        }
        3 => {
            rwlock_core::release_shared(&RwLock(Lock));
            (*LockState).LockState = (-(1 as i32)) as USHORT;
            if ((*LockState).OldIrql as i32) < (DISPATCH_LEVEL as i32) {
                KeLowerIrql((*LockState).OldIrql);
            }
            return;
        }
        4 => {
            (*Lock).__bindgen_anon_1.__bindgen_anon_1.Context = core::ptr::null_mut();
            (*LockState).LockState = (-(1 as i32)) as USHORT;
            KeReleaseSpinLock(
                core::ptr::addr_of_mut!((*Lock).__bindgen_anon_1.__bindgen_anon_1.SpinLock),
                (*LockState).OldIrql,
            );
            return;
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "system" fn NdisAcquireSpinLock(SpinLock: PNDIS_SPIN_LOCK) {
    KeAcquireSpinLock(
        core::ptr::addr_of_mut!((*SpinLock).SpinLock),
        core::ptr::addr_of_mut!((*SpinLock).OldIrql),
    );
}
#[no_mangle]
pub unsafe extern "system" fn NdisAllocateSpinLock(SpinLock: PNDIS_SPIN_LOCK) {
    KeInitializeSpinLock(core::ptr::addr_of_mut!((*SpinLock).SpinLock));
}
#[no_mangle]
pub unsafe extern "system" fn NdisDprAcquireSpinLock(SpinLock: PNDIS_SPIN_LOCK) {
    KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*SpinLock).SpinLock));
    (*SpinLock).OldIrql = DISPATCH_LEVEL as KIRQL;
}
#[no_mangle]
pub unsafe extern "system" fn NdisDprReleaseSpinLock(SpinLock: PNDIS_SPIN_LOCK) {
    KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*SpinLock).SpinLock));
}

#[no_mangle]
pub unsafe extern "system" fn NdisFreeSpinLock(SpinLock: PNDIS_SPIN_LOCK) {}
#[no_mangle]
pub unsafe extern "system" fn NdisInitializeEvent(Event: PNDIS_EVENT) {
    KeInitializeEvent(core::ptr::addr_of_mut!((*Event).Event), _EVENT_TYPE_NotificationEvent, FALSE as BOOLEAN);
}
#[no_mangle]
pub unsafe extern "system" fn NdisReleaseSpinLock(SpinLock: PNDIS_SPIN_LOCK) {
    KeReleaseSpinLock(core::ptr::addr_of_mut!((*SpinLock).SpinLock), (*SpinLock).OldIrql);
}
#[no_mangle]
pub unsafe extern "system" fn NdisResetEvent(Event: PNDIS_EVENT) {
    KeClearEvent(core::ptr::addr_of_mut!((*Event).Event));
}
#[no_mangle]
pub unsafe extern "system" fn NdisSetEvent(Event: PNDIS_EVENT) {
    KeSetEvent(core::ptr::addr_of_mut!((*Event).Event), IO_NO_INCREMENT as KPRIORITY, FALSE as BOOLEAN);
}
#[no_mangle]
pub unsafe extern "system" fn NdisWaitEvent(
    mut Event: PNDIS_EVENT,
    mut MsToWait: UINT,
) -> BOOLEAN {
    let mut Timeout: LARGE_INTEGER = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    Timeout.QuadPart = Int32x32To64!(MsToWait as i32, -10000);

    // MsToWait 0 means wait until the event is set (the NDIS contract). The C turned it into
    // a zero timeout, a poll that fails at once. Realtek's WDI driver (rtwlanu) waits with
    // MsToWait 0 at four places.
    Status = KeWaitForSingleObject(
        core::ptr::addr_of_mut!((*Event).Event) as PVOID,
        _KWAIT_REASON_Executive,
        (0i32) as KPROCESSOR_MODE,
        TRUE as BOOLEAN,
        if MsToWait == 0 { core::ptr::null_mut() } else { core::ptr::addr_of_mut!(Timeout) },
    );

    return (Status == STATUS_SUCCESS) as BOOLEAN;
}
