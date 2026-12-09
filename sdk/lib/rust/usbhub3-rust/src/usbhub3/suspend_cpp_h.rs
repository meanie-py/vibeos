use crate::prelude::*;
use ntkrnl_sys::ddk::{IoReleaseCancelSpinLock, PDEVICE_OBJECT, PIO_STACK_LOCATION, PIRP};
use core::ffi::c_void;








unsafe extern "system" fn HubIdleCancel(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) {
    let Pdo: *mut HubPdo = HubGetPdoContext(WdfWdmDeviceGetWdfDeviceHandle(DeviceObject));

    IoReleaseCancelSpinLock((*Irp).CancelIrql);
    DPRINT!("Idle IRP %p on port %u canceled\n", Irp, (*Pdo).m_PortNumber);
    (*Pdo).m_Idle.Post(IdleEvent_RequestCanceled, core::ptr::null_mut());
}

unsafe extern "system" fn HubIdleWorkItem(WorkItem: WDFWORKITEM) {
    let Pdo: *mut HubPdo = HubGetPdoContext(WdfWorkItemGetParentObject(WorkItem));

    (*Pdo).m_Idle.Post(IdleEvent_WorkItemRan, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "system" fn HubPdoCreateIdleWorkItem(Pdo: *mut HubPdo) -> NTSTATUS {
    let mut Config: WDF_WORKITEM_CONFIG = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();

    PAGED_CODE!();

    WDF_WORKITEM_CONFIG_INIT(core::ptr::addr_of_mut!(Config), Some(HubIdleWorkItem));
    (*core::ptr::addr_of_mut!(Config)).AutomaticSerialization = FALSE;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    (*core::ptr::addr_of_mut!(Attributes)).ParentObject = ((*Pdo).m_Device).cast();

    return WdfWorkItemCreate(
        core::ptr::addr_of_mut!(Config),
        core::ptr::addr_of_mut!(Attributes),
        core::ptr::addr_of_mut!((*Pdo).m_IdleWorkItem),
    );
}
#[no_mangle]
pub unsafe extern "system" fn HubPdoSubmitIdleRequest(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Info: PUSB_IDLE_CALLBACK_INFO = (*Stack).Parameters.DeviceIoControl.Type3InputBuffer as PUSB_IDLE_CALLBACK_INFO;

    if Info.is_null() || ((*Info).IdleCallback).map_or(0, |f| f as usize) as usize == 0 {
        DPRINT1!("Idle IRP %p on port %u has no callback\n", Irp, (*Pdo).m_PortNumber as core::ffi::c_uint);
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NO_CALLBACK_ACTIVE;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return STATUS_NO_CALLBACK_ACTIVE;
    }

    DPRINT!("Idle IRP %p submitted on port %u\n", Irp, (*Pdo).m_PortNumber);
    return (*Pdo).m_Idle.Post(IdleEvent_RequestSubmitted, Irp);
}

impl IdleMachine {
    pub unsafe fn SelectiveSuspendSupported(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (((*(*(*this_).m_Pdo).m_Hub).HasFlag(HubFlag_ParentNoSelectiveSuspend)) != 0)
        {
            DPRINT!("Port %u: parent stack has no selective suspend\n", (*(*this_).m_Pdo).m_PortNumber);
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn MarkRequestPending(&mut self, Irp: PIRP) {
        let this_: *mut Self = self;
        let _ = this_;
        IoMarkIrpPending(Irp);
    }
    pub unsafe fn ArmCancel(&mut self, Irp: PIRP) -> BOOLEAN {
        let this_: *mut Self = self;
        IoSetCancelRoutine(Irp, Some(HubIdleCancel));

        if (*Irp).Cancel == 0 {
            return TRUE;
        }

        /* NULL here means the cancel routine already owns it and will post */
        if IoSetCancelRoutine(Irp, None) == None {
            return TRUE;
        }

        DPRINT!("Idle IRP %p was canceled before it was held\n", Irp);
        return FALSE;
    }
    pub unsafe fn DisarmCancel(&mut self, Irp: PIRP) -> BOOLEAN {
        let this_: *mut Self = self;
        return (IoSetCancelRoutine(Irp, None) != None) as BOOLEAN;
    }
    pub unsafe fn QueueIdleWorkItem(&mut self) {
        let this_: *mut Self = self;
        WdfWorkItemEnqueue((*(*this_).m_Pdo).m_IdleWorkItem);
    }
    pub unsafe fn InvokeIdleCallback(&mut self, Irp: PIRP) {
        let this_: *mut Self = self;
        let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
        let Info: PUSB_IDLE_CALLBACK_INFO = (*Stack).Parameters.DeviceIoControl.Type3InputBuffer as PUSB_IDLE_CALLBACK_INFO;

        DPRINT!("Calling idle callback of port %u\n", (*(*this_).m_Pdo).m_PortNumber);
        (((*Info).IdleCallback).unwrap_unchecked())((*Info).IdleContext);
    }
    pub unsafe fn CompleteIdleRequest(&mut self, Irp: PIRP, Status: NTSTATUS) {
        let this_: *mut Self = self;
        if NT_SUCCESS!(Status) || Status == STATUS_CANCELLED || Status == STATUS_POWER_STATE_INVALID {
            DPRINT!("Idle IRP %p on port %u completed 0x%lx\n", Irp, (*(*this_).m_Pdo).m_PortNumber, Status);
        } else {
            DPRINT1!("Idle IRP %p on port %u failed 0x%lx\n", Irp, (*(*this_).m_Pdo).m_PortNumber as core::ffi::c_uint, Status);
        }

        (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    }
}
