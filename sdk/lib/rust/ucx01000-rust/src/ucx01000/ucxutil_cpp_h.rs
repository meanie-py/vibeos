use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn UcxCreateObjectWithTwoContexts(
    Primary: PWDF_OBJECT_ATTRIBUTES,
    Secondary: PWDF_OBJECT_ATTRIBUTES,
    Object: *mut WDFOBJECT,
) -> NTSTATUS {
    const WdfExecutionLevelInheritFromParent: i32 = 0;
    const WdfSynchronizationScopeInheritFromParent: i32 = 0;

    let mut Extra: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Created: WDFOBJECT = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    *Object = core::ptr::null_mut();

    Status = WdfObjectCreate(Primary, core::ptr::addr_of_mut!(Created));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Object create failed 0x%lx\n", Status);
        return Status;
    }

    if !Secondary.is_null() && !(*Secondary).ContextTypeInfo.is_null() {
        Extra = *Secondary;
        Extra.ParentObject = core::ptr::null_mut();
        Extra.ExecutionLevel = (WdfExecutionLevelInheritFromParent) as u32;
        Extra.SynchronizationScope = (WdfSynchronizationScopeInheritFromParent) as u32;

        Status = WdfObjectAllocateContext(Created, core::ptr::addr_of_mut!(Extra), core::ptr::null_mut());
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Client context on object %p failed 0x%lx\n", Created, Status);
            WdfObjectDelete(Created);
            return Status;
        }
    }

    *Object = Created;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn UcxRandom() -> ULONG {
    UcxDriver.RandomSeed = UcxDriver.RandomSeed.wrapping_mul(1103515245).wrapping_add(12345);

    return (UcxDriver.RandomSeed / 65536) % 32768;
}
#[no_mangle]
pub unsafe extern "system" fn UcxVerifierWantsFailure(Setting: ULONG) -> BOOLEAN {
    if Setting == 0 {
        return FALSE;
    }

    if Setting == 1 {
        return TRUE;
    }

    return ((32768 / Setting) > UcxRandom()) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn UcxRandomInRange(Max: ULONG) -> ULONG {
    return (UcxRandom() % Max) + 1;
}
#[no_mangle]
pub unsafe extern "system" fn UcxRandomErrorStatus() -> i32 {
    (0xC0000000 | UcxRandom()) as i32
}
