use crate::ucx01000::ucxutil_h_h::UcxClearListEntry;
use crate::ucx01000::ucxutil_h_h::UcxIsListEntryLinked;
use crate::prelude::*;
use ntkrnl_sys::ddk::PDEVICE_OBJECT;
use core::ffi::c_void;

#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxCollectEndpointsForReset(Device: *mut UcxUsbDevice, Context: PVOID) {
    let FanOut: *mut UcxResetFanOut = Context as *mut UcxResetFanOut;
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Endpoint: *mut UcxEndpoint = core::ptr::null_mut();

    /* Root hub endpoints have no machine and the root hub keeps its programming */
    if (*Device).IsRootHub() != 0 {
        return;
    }

    if (*FanOut).MarkDeprogrammed != 0 {
        (*Device).m_DeprogrammedByControllerReset = TRUE;
    }

    Entry = (*Device).m_EndpointList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_EndpointList) {
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

        NT_ASSERT!(
            UcxIsListEntryLinked(core::ptr::addr_of_mut!((*Endpoint).m_ControllerResetLink)) == 0
        );
        WdfObjectReference(((*Endpoint).m_Handle).cast());
        InsertTailList(
            core::ptr::addr_of_mut!((*FanOut).Endpoints),
            core::ptr::addr_of_mut!((*Endpoint).m_ControllerResetLink),
        );
        (*FanOut).Count += 1;

        Entry = (*Entry).Flink;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxCollectEndpointsForReset(Device: *mut UcxUsbDevice, Context: PVOID) {
    let FanOut: *mut UcxResetFanOut = Context as *mut UcxResetFanOut;
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Endpoint: *mut UcxEndpoint = core::ptr::null_mut();

    /* Root hub endpoints have no machine and the root hub keeps its programming */
    if (*Device).IsRootHub() != 0 {
        return;
    }

    if (*FanOut).MarkDeprogrammed != 0 {
        (*Device).m_DeprogrammedByControllerReset = TRUE;
    }

    Entry = (*Device).m_EndpointList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_EndpointList) {
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

        NT_ASSERT!(
            UcxIsListEntryLinked(core::ptr::addr_of_mut!((*Endpoint).m_ControllerResetLink)) == 0
        );
        WdfObjectReference(((*Endpoint).m_Handle).cast());
        InsertTailList(
            core::ptr::addr_of_mut!((*FanOut).Endpoints),
            core::ptr::addr_of_mut!((*Endpoint).m_ControllerResetLink),
        );
        (*FanOut).Count += 1;

        Entry = (*Entry).Flink;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxPostToCollectedEndpoints(FanOut: *mut UcxResetFanOut, Event: EpEvent) {
    let mut Entry: PLIST_ENTRY;
    let mut Endpoint: *mut UcxEndpoint;
    while IsListEmpty(core::ptr::addr_of_mut!((*FanOut).Endpoints)) == 0 {
        Entry = RemoveHeadList(core::ptr::addr_of_mut!((*FanOut).Endpoints));
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_ControllerResetLink);
        UcxClearListEntry(Entry);

        (*Endpoint).m_Machine.__base0.SmPost(Event);
        WdfObjectDereference(((*Endpoint).m_Handle).cast());
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxPostToCollectedEndpoints(FanOut: *mut UcxResetFanOut, Event: EpEvent) {
    let mut Entry: PLIST_ENTRY;
    let mut Endpoint: *mut UcxEndpoint;
    while IsListEmpty(core::ptr::addr_of_mut!((*FanOut).Endpoints)) == 0 {
        Entry = RemoveHeadList(core::ptr::addr_of_mut!((*FanOut).Endpoints));
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_ControllerResetLink);
        UcxClearListEntry(Entry);

        (*Endpoint).m_Machine.__base0.SmPost(Event);
        WdfObjectDereference(((*Endpoint).m_Handle).cast());
    }
}

impl ControllerResetMachine {
    pub unsafe fn ReferenceController(&mut self) {
        let this_: *mut Self = self;
        WdfObjectReference(((*(*this_).m_Controller).m_Handle).cast());
    }
    pub unsafe fn DereferenceController(&mut self) {
        let this_: *mut Self = self;
        WdfObjectDereference(((*(*this_).m_Controller).m_Handle).cast());
    }
    pub unsafe fn QueuePassiveWork(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Controller).m_ResetMachineWorkItem).Enqueue(
            Some(UcxController::ResetMachinePassiveRoutine),
            ((*this_).m_Controller).cast(),
            UcxHubWorkItemDefault,
        );
    }
    pub unsafe fn HoldDeviceRequests(&mut self) {
        let this_: *mut Self = self;
        WdfIoQueueStop((*(*this_).m_Controller).m_PendDuringResetQueue, None, core::ptr::null_mut());
    }
    pub unsafe fn ReleaseDeviceRequests(&mut self) {
        let this_: *mut Self = self;
        WdfIoQueueStart((*(*this_).m_Controller).m_PendDuringResetQueue);
    }
    pub unsafe fn MarkResetInProgress(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Controller).MarkResetInProgress();
    }
    pub unsafe fn MarkResetFinished(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Controller).MarkResetFinished();
    }
    pub unsafe fn FailRootHubIo(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Controller).m_RootHub).FailIo();
    }
    pub unsafe fn UnblockRootHubTraffic(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Controller).m_RootHub).ResumeIo();
    }
    pub unsafe fn DropResetBlock(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Controller).UnblockReset();
    }
    pub unsafe fn PrepareDevicesForReset(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Controller).PrepareDevicesForReset();
    }
    pub unsafe fn NotifyDevicesResetDone(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Controller).NotifyDevicesResetDone();
    }
    pub unsafe fn ResetController(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Controller %p being reset\n", (*this_).m_Controller);
        ((*(*this_).m_Controller).m_Config.EvtControllerReset.unwrap_unchecked())((*(*this_).m_Controller).m_Handle);
    }
    pub unsafe fn CompleteHubReset(&mut self, Succeeded: BOOLEAN) {
        let this_: *mut Self = self;
        DPRINT!("Controller %p completing hub reset request, success %u\n", (*this_).m_Controller, Succeeded);
        (*(*(*this_).m_Controller).m_RootHub).FinishPortResetRequest(Succeeded);
    }
    pub unsafe fn SignalPortChange(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Controller).m_RootHub).PortChanged();
    }
    pub unsafe fn AllowRootHubPowerDown(&mut self) {
        let this_: *mut Self = self;
        ((*(*this_).m_Controller)).m_WaitOnResetComplete = TRUE;
        KeSetEvent(core::ptr::addr_of_mut!(((*(*this_).m_Controller)).m_RootHubMayExitD0), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn LetResetCompletionProceed(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Controller).m_WaitOnResetComplete = FALSE;
    }
    pub unsafe fn ReleaseResetCompleteWaiter(&mut self) {
        let this_: *mut Self = self;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_ResetCompleteProcessed), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
}

impl UcxController {
    pub unsafe fn PrepareDevicesForReset(&mut self) {
        let this_: *mut Self = self;
        let mut FanOut: UcxResetFanOut = UcxResetFanOut__make_0();

        InitializeListHead(core::ptr::addr_of_mut!(FanOut.Endpoints));
        FanOut.Count = 0;
        FanOut.MarkDeprogrammed = TRUE;

        (*this_).WalkDevices(
            Some(UcxCollectEndpointsForReset),
            core::ptr::addr_of_mut!(FanOut) as PVOID,
            TRUE,
        );

        /* Set before the first post so a synchronous ack cannot underflow it */
        NT_ASSERT!((*this_).m_PendingPrepareForReset == 0);
        (*this_).m_PendingPrepareForReset = (FanOut.Count) as i32;

        DPRINT!(
            b"Controller %p preparing %lu endpoints for reset\n\0".as_ptr() as *const i8,
            this_,
            FanOut.Count,
        );

        UcxPostToCollectedEndpoints(core::ptr::addr_of_mut!(FanOut), EpEvent_ControllerResetStarting);

        if FanOut.Count == 0 {
            (*this_).PostResetEvent(CrEvent_DevicesReady);
        }
    }
    pub unsafe fn NotifyDevicesResetDone(&mut self) {
        let this_: *mut Self = self;
        let mut FanOut: UcxResetFanOut = UcxResetFanOut__make_0();

        InitializeListHead(core::ptr::addr_of_mut!(FanOut.Endpoints));
        FanOut.Count = 0;
        FanOut.MarkDeprogrammed = FALSE;

        (*this_).WalkDevices(
            Some(UcxCollectEndpointsForReset),
            core::ptr::addr_of_mut!(FanOut) as PVOID,
            TRUE,
        );
        DPRINT!("Controller %p reset done, notifying %lu endpoints\n", this_, FanOut.Count);
        UcxPostToCollectedEndpoints(core::ptr::addr_of_mut!(FanOut), EpEvent_ControllerResetDone);
    }
    pub unsafe fn PrepareForResetOperationDone(&mut self) {
        let this_: *mut Self = self;
        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_PendingPrepareForReset)) == 0 {
            (*this_).PostResetEvent(CrEvent_DevicesReady);
        }
    }
    pub unsafe fn WalkDevices(&mut self, Visitor: PFN_UCX_DEVICE_VISITOR, Context: PVOID, IncludeDisconnected: BOOLEAN) {
        let this_: *mut Self = self;
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_TopologyLock));

        (*(*(*this_).m_RootHub).Device()).WalkSubtree(Visitor, Context, IncludeDisconnected);
    }
    pub unsafe extern "system" fn ResetMachinePassiveRoutine(DeviceObject: PDEVICE_OBJECT, Context: PVOID, WorkItem: PUCXHUB_WORKITEM) {
        UNREFERENCED_PARAMETER!(DeviceObject);
        UNREFERENCED_PARAMETER!(WorkItem);

        (*(Context as *mut UcxController)).m_ResetMachine.__base0.SmContinueOnPassive();
    }
}

impl UcxResetFanOut {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
