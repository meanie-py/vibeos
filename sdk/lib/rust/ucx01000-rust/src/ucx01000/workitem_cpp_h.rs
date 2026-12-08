use crate::prelude::*;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, IoAllocateWorkItem, IoFreeWorkItem, KeInitializeEvent, KeWaitForSingleObject, _EVENT_TYPE_NotificationEvent, PDEVICE_OBJECT, PIO_WORKITEM};
use core::ffi::c_void;





#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxWorkItemIoRoutine(IoObject: PVOID, Context: PVOID, IoWorkItem: PIO_WORKITEM) {
    let _ = IoObject;
    let _ = IoWorkItem;

    (*(Context as *mut UcxWorkItem)).Run();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxWorkItemIoRoutine(IoObject: PVOID, Context: PVOID, IoWorkItem: PIO_WORKITEM) {
    let _ = IoObject;
    let _ = IoWorkItem;

    (*(Context as *mut UcxWorkItem)).Run();
}

impl _UCXHUB_WORKITEM {
    pub unsafe fn Allocate(Controller: *mut UcxController, DeviceObject: PDEVICE_OBJECT, Flags: ULONG) -> PUCXHUB_WORKITEM {
        let mut Item: *mut UcxWorkItem;

        Item = ExAllocatePoolZero(NonPagedPool, (core::mem::size_of::<UcxWorkItem>()) as _, UCX_POOL_TAG) as *mut UcxWorkItem;
        if Item.is_null() {
            DPRINT1!("Controller %p work item allocation failed\n", Controller);
            return core::ptr::null_mut();
        }

        (*Item).IoWorkItem = IoAllocateWorkItem(DeviceObject);
        if (*Item).IoWorkItem.is_null() {
            DPRINT1!("Controller %p IO work item allocation failed for %p\n", Controller, DeviceObject);
            ExFreePoolWithTag(Item as *mut core::ffi::c_void, UCX_POOL_TAG);
            return core::ptr::null_mut();
        }

        (*Item).Controller = Controller;
        (*Item).DeviceObject = DeviceObject;
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*Item).Lock));
        KeInitializeEvent(core::ptr::addr_of_mut!((*Item).Idle), _EVENT_TYPE_NotificationEvent, TRUE);
        (*Item).NeedsFlush = ((Flags & UCXHUB_WORKITEM_FLAG_NEEDS_FLUSH) != 0) as BOOLEAN;

        return Item;
    }
    pub unsafe fn Free(&mut self) {
        let this_: *mut Self = self;
        IoFreeWorkItem((*this_).IoWorkItem);
        ExFreePoolWithTag(this_ as PVOID, UCX_POOL_TAG);
    }
    pub unsafe fn Enqueue(&mut self, NewRoutine: PUCXHUB_WORKITEM_ROUTINE, NewContext: PVOID, Options: UCXHUB_WORKITEM_ENQUEUE_OPTIONS) {
        let this_: *mut Self = self;
        let mut Queued: BOOLEAN = FALSE;

        NT_ASSERT!((*this_).Queued == 0 && (*this_).Routine.is_none());

        (*this_).Routine = NewRoutine;
        (*this_).RoutineContext = NewContext;
        (*this_).Queued = TRUE;

        if (*this_).NeedsFlush != 0 {
            let mut Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).Lock));

            (*this_).RunningCount += 1;
            KeClearEvent(core::ptr::addr_of_mut!((*this_).Idle));
        }

        if UcxDriver.IoTryQueueWorkItem.is_some() {
            Queued = (UcxDriver.IoTryQueueWorkItem.unwrap_unchecked())((*this_).IoWorkItem, Some(UcxWorkItemIoRoutine), DelayedWorkQueue, this_ as PVOID);
        }

        if Queued != 0 {
            return;
        }

        /* The worker pool is out of threads; fall back to the controller's own thread */
        if Options == UcxHubWorkItemForwardProgressNotRequired || (*(*this_).Controller).HasWorkerThread() == 0 {
            IoQueueWorkItemEx((*this_).IoWorkItem, Some(UcxWorkItemIoRoutine), DelayedWorkQueue, this_ as PVOID);
        } else {
            DPRINT!("Work item %p sent to controller %p system thread\n", this_, (*this_).Controller);
            (*(*this_).Controller).QueueOnWorkerThread(this_);
        }
    }
    pub unsafe fn Flush(&mut self) {
        let this_: *mut Self = self;
        PAGED_CODE!();

        if (*this_).NeedsFlush == 0 {
            DPRINT1!("Flush on work item %p allocated without flush support\n", this_);
            NT_ASSERT!(FALSE);
            return;
        }

        KeWaitForSingleObject(
            core::ptr::addr_of_mut!((*this_).Idle) as PVOID,
            _KWAIT_REASON_Executive,
            (0i32) as KPROCESSOR_MODE,
            FALSE,
            core::ptr::null_mut(),
        );

        /* The runner signals Idle while holding the lock; let it leave */
        #[allow(unused_variables)]
        let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).Lock));
    }
    pub unsafe fn Run(&mut self) {
        let this_: *mut Self = self;
        let mut RunRoutine: PUCXHUB_WORKITEM_ROUTINE;
        let mut Object: PDEVICE_OBJECT;
        let mut RunContext: PVOID;
        let Flush: BOOLEAN = (*this_).NeedsFlush;

        (*this_).Queued = FALSE;
        RunRoutine = (*this_).Routine;
        RunContext = (*this_).RoutineContext;
        (*this_).Routine = None;
        (*this_).RoutineContext = core::ptr::null_mut();

        /* Keeps the owner of the device object loaded across its own callback */
        Object = (*this_).DeviceObject;
        ObReferenceObject((Object).cast());
        (RunRoutine.unwrap_unchecked())(Object, RunContext, this_);
        ObDereferenceObject((Object).cast());

        /* Without flush support the routine may already have freed the item */
        if Flush != 0 {
            let mut Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).Lock));

            (*this_).RunningCount = (*this_).RunningCount.wrapping_sub(1);
            if (*this_).RunningCount == 0 {
                KeSetEvent(core::ptr::addr_of_mut!((*this_).Idle), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
            }
        }
    }
}
