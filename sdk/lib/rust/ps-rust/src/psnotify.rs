use core::mem::transmute;
use core::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use ntkrnl_sys::base::{STATUS_INSUFFICIENT_RESOURCES, STATUS_SUCCESS};
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::opaque_ptr;

// 64 slots as Windows has, not ps.h's 8; agrees with psmgr.rs and ntkrnl-sys.
const PSP_MAX_CREATE_THREAD_NOTIFY: usize = 64; // nolint: shadowed-c-define
const PSP_MAX_CREATE_PROCESS_NOTIFY: usize = 64; // nolint: shadowed-c-define
const PSP_MAX_LOAD_IMAGE_NOTIFY: usize = 64; // nolint: shadowed-c-define

#[no_mangle]
static PsImageNotifyEnabled: AtomicU8 = AtomicU8::new(0);
#[no_mangle]
static PspThreadNotifyRoutineCount: AtomicU32 = AtomicU32::new(0);
#[no_mangle]
static PspProcessNotifyRoutineCount: AtomicU32 = AtomicU32::new(0);
#[no_mangle]
static PspLoadImageNotifyRoutineCount: AtomicU32 = AtomicU32::new(0);

// Zero both the object address and the embedded fast reference count.
const EMPTY_SLOT: EX_CALLBACK = EX_CALLBACK {
    RoutineBlock: EX_FAST_REF {
        __bindgen_anon_1: _EX_FAST_REF__bindgen_ty_1 { Value: 0 },
    },
};
#[no_mangle]
static mut PspThreadNotifyRoutine: [EX_CALLBACK; PSP_MAX_CREATE_THREAD_NOTIFY] =
    [EMPTY_SLOT; PSP_MAX_CREATE_THREAD_NOTIFY];
#[no_mangle]
static mut PspProcessNotifyRoutine: [EX_CALLBACK; PSP_MAX_CREATE_PROCESS_NOTIFY] =
    [EMPTY_SLOT; PSP_MAX_CREATE_PROCESS_NOTIFY];
#[no_mangle]
static mut PspLoadImageNotifyRoutine: [EX_CALLBACK; PSP_MAX_LOAD_IMAGE_NOTIFY] =
    [EMPTY_SLOT; PSP_MAX_LOAD_IMAGE_NOTIFY];
#[no_mangle]
static mut PspLegoNotifyRoutine: PLEGO_NOTIFY_ROUTINE = None;

/// # Safety
/// Pass the permanent slot array with its matching counter and a routine
/// of the correct native signature for this table. EX serializes each slot.
unsafe fn register<const N: usize>(
    slots: *mut [EX_CALLBACK; N],
    count: &AtomicU32,
    routine: PEX_CALLBACK_FUNCTION,
    full: NTSTATUS,
) -> NTSTATUS {
    let block = ExAllocateCallBack(routine, core::ptr::null_mut());
    if block.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    for i in 0..N {
        let slot = slots.cast::<EX_CALLBACK>().add(i);
        if ExCompareExchangeCallBack(slot, block, core::ptr::null_mut()) != 0 {
            count.fetch_add(1, Ordering::SeqCst);
            return STATUS_SUCCESS;
        }
    }
    ExFreeCallBack(block);
    full
}

/// # Safety
/// Pass the permanent table and corresponding counter as for register.
/// The caller must be able to wait for in-flight callbacks to finish.
unsafe fn unregister<const N: usize>(
    slots: *mut [EX_CALLBACK; N],
    count: &AtomicU32,
    routine: PEX_CALLBACK_FUNCTION,
) -> NTSTATUS {
    for i in 0..N {
        let slot = slots.cast::<EX_CALLBACK>().add(i);
        let block = ExReferenceCallBackBlock(slot);
        if block.is_null() {
            continue;
        }

        // Removal uses the registered address as its key, including NULL.
        let matches = match (ExGetCallBackBlockRoutine(block), routine) {
            (Some(found), Some(wanted)) => core::ptr::fn_addr_eq(found, wanted),
            (None, None) => true,
            _ => false,
        };
        let removed = matches && ExCompareExchangeCallBack(slot, core::ptr::null_mut(), block) != 0;
        if removed {
            count.fetch_sub(1, Ordering::SeqCst);
        }
        // Every lookup holds rundown, including mismatches and lost races.
        // Only the successful remover owns the detached block after this.
        ExDereferenceCallBackBlock(slot, block);
        if removed {
            ExWaitForCallBacks(block);
            ExFreeCallBack(block);
            return STATUS_SUCCESS;
        }
    }
    STATUS_PROCEDURE_NOT_FOUND
}

#[no_mangle]
pub unsafe extern "system" fn PsSetCreateProcessNotifyRoutine(
    NotifyRoutine: PCREATE_PROCESS_NOTIFY_ROUTINE,
    Remove: BOOLEAN,
) -> NTSTATUS {
    let slots = &raw mut PspProcessNotifyRoutine;
    let routine = transmute(NotifyRoutine);
    if Remove != 0 {
        unregister(slots, &PspProcessNotifyRoutineCount, routine)
    } else {
        register(
            slots,
            &PspProcessNotifyRoutineCount,
            routine,
            STATUS_INVALID_PARAMETER,
        )
    }
}

#[no_mangle]
pub unsafe extern "system" fn PsSetLegoNotifyRoutine(LegoNotifyRoutine: PVOID) -> ULONG {
    let LegoNotifyRoutine = opaque_ptr(LegoNotifyRoutine);
    PspLegoNotifyRoutine = transmute(LegoNotifyRoutine);

    #[cfg(target_arch = "x86")]
    {
        core::mem::offset_of!(_KTHREAD, __bindgen_anon_9.__bindgen_anon_5.LegoData) as ULONG
    }
    #[cfg(not(target_arch = "x86"))]
    {
        core::mem::offset_of!(_KTHREAD, __bindgen_anon_7.__bindgen_anon_5.LegoData) as ULONG
    }
}

#[no_mangle]
pub unsafe extern "system" fn PsRemoveLoadImageNotifyRoutine(
    NotifyRoutine: PLOAD_IMAGE_NOTIFY_ROUTINE,
) -> NTSTATUS {
    unregister(
        &raw mut PspLoadImageNotifyRoutine,
        &PspLoadImageNotifyRoutineCount,
        transmute(NotifyRoutine),
    )
}

#[no_mangle]
pub unsafe extern "system" fn PsSetLoadImageNotifyRoutine(
    NotifyRoutine: PLOAD_IMAGE_NOTIFY_ROUTINE,
) -> NTSTATUS {
    let status = register(
        &raw mut PspLoadImageNotifyRoutine,
        &PspLoadImageNotifyRoutineCount,
        transmute(NotifyRoutine),
        STATUS_INSUFFICIENT_RESOURCES,
    );
    if status == STATUS_SUCCESS {
        // Native sticky hint. Removing the last slot does not clear it.
        PsImageNotifyEnabled.store(1, Ordering::SeqCst);
    }
    status
}

#[no_mangle]
pub unsafe extern "system" fn PsRemoveCreateThreadNotifyRoutine(
    NotifyRoutine: PCREATE_THREAD_NOTIFY_ROUTINE,
) -> NTSTATUS {
    unregister(
        &raw mut PspThreadNotifyRoutine,
        &PspThreadNotifyRoutineCount,
        transmute(NotifyRoutine),
    )
}

#[no_mangle]
pub unsafe extern "system" fn PsSetCreateThreadNotifyRoutine(
    NotifyRoutine: PCREATE_THREAD_NOTIFY_ROUTINE,
) -> NTSTATUS {
    register(
        &raw mut PspThreadNotifyRoutine,
        &PspThreadNotifyRoutineCount,
        transmute(NotifyRoutine),
        STATUS_INSUFFICIENT_RESOURCES,
    )
}
