use crate::ucx01000::ucxutil_h_h::UcxClearListEntry;
use crate::ucx01000::ucxutil_cpp_h::UcxCreateObjectWithTwoContexts;
use crate::ucx01000::hostqueues_cpp_h::UcxCsqAcquireAbortLock;
use crate::ucx01000::hostqueues_cpp_h::UcxCsqCompleteCanceledAbortIrp;
use crate::ucx01000::hostqueues_cpp_h::UcxCsqInsertAbortIrp;
use crate::ucx01000::hostqueues_cpp_h::UcxCsqPeekAbortIrp;
use crate::ucx01000::hostqueues_cpp_h::UcxCsqReleaseAbortLock;
use crate::ucx01000::hostqueues_cpp_h::UcxCsqRemoveAbortIrp;
use crate::ucx01000::userreq_cpp_h::UcxEvtWmiNodeInfoQueryInstance;
use crate::ucx01000::ucxutil_h_h::UcxIsListEntryLinked;
use crate::prelude::*;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, IO_STACK_LOCATION, IoCsqInitialize, KeInitializeEvent, KeInitializeMutex, KeReadStateEvent, KeReleaseMutex, KeWaitForSingleObject, MmIsDriverVerifying, _EVENT_TYPE_NotificationEvent, _OBJECT_ATTRIBUTES, ObReferenceObjectByHandle, PCUNICODE_STRING, PDEVICE_OBJECT, PGUID, PUNICODE_STRING, PWCH, PsCreateSystemThread, PsTerminateSystemThread, _EVENT_TYPE_SynchronizationEvent, ZwClose};
use core::ffi::c_void;

const WdfExecutionLevelPassive: WDF_EXECUTION_LEVEL = 2; // wdfobject.h; the model recalled 1





























#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxIsAcceptedConfigSize(Size: ULONG) -> BOOLEAN {
    return (Size == (UCX_CONFIG_SIZE_V1) as u32
        || Size == (UCX_CONFIG_SIZE_V3) as u32
        || Size == (UCX_CONFIG_SIZE_V4) as _) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxIsAcceptedConfigSize(Size: ULONG) -> BOOLEAN {
    return (Size == (UCX_CONFIG_SIZE_V1) as u32
        || Size == (UCX_CONFIG_SIZE_V3) as u32
        || Size == (UCX_CONFIG_SIZE_V4) as u32) as BOOLEAN;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxIsValidIdString(String: PCUNICODE_STRING) -> BOOLEAN {
    if String.is_null() || (((*String).Length as usize) % core::mem::size_of::<u16>()) != 0 as usize {
        return FALSE as BOOLEAN;
    }

    if ((*String).Length as usize) > (MAXUSHORT as usize - core::mem::size_of_val(&UNICODE_NULL)) {
        return FALSE as BOOLEAN;
    }

    (((*String).Length as usize) == 0 as usize || !(*String).Buffer.is_null()) as BOOLEAN
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxIsValidIdString(String: PCUNICODE_STRING) -> BOOLEAN {
    if String.is_null() || (((*String).Length as usize) % core::mem::size_of::<u16>()) != 0 as usize {
        return FALSE as BOOLEAN;
    }

    if ((*String).Length as usize) > (MAXUSHORT as usize - core::mem::size_of_val(&UNICODE_NULL)) {
        return FALSE as BOOLEAN;
    }

    (((*String).Length as usize) == 0 as usize || !(*String).Buffer.is_null()) as BOOLEAN
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxCopyIdString(Source: PCUNICODE_STRING, Copy: PUNICODE_STRING) -> NTSTATUS {
    let Size: USHORT = (*Source).Length + (core::mem::size_of_val(&UNICODE_NULL) as USHORT);

    (*Copy).Buffer = ExAllocatePoolWithTag(NonPagedPool, (Size) as SIZE_T, UCX_POOL_TAG) as PWCH;
    if (*Copy).Buffer.is_null() {
        (*Copy).Length = 0 as USHORT;
        (*Copy).MaximumLength = 0 as USHORT;
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(
        (*Copy).Buffer as *mut core::ffi::c_void,
        (*Source).Buffer as *const core::ffi::c_void,
        (*Source).Length as usize,
    );
    *(*Copy).Buffer.add(((*Source).Length / (core::mem::size_of::<WCHAR>() as USHORT)) as usize) = UNICODE_NULL as u16;
    (*Copy).Length = (*Source).Length;
    (*Copy).MaximumLength = Size;

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxCopyIdString(Source: PCUNICODE_STRING, Copy: PUNICODE_STRING) -> NTSTATUS {
    let Size: USHORT = (*Source).Length + (core::mem::size_of_val(&UNICODE_NULL) as USHORT);

    (*Copy).Buffer = ExAllocatePoolWithTag(NonPagedPool, (Size) as SIZE_T, UCX_POOL_TAG) as PWCH;
    if (*Copy).Buffer.is_null() {
        (*Copy).Length = 0 as USHORT;
        (*Copy).MaximumLength = 0 as USHORT;
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(
        (*Copy).Buffer as *mut core::ffi::c_void,
        (*Source).Buffer as *const core::ffi::c_void,
        (*Source).Length as usize,
    );
    *(*Copy).Buffer.add(((*Source).Length / (core::mem::size_of::<WCHAR>() as USHORT)) as usize) = UNICODE_NULL as u16;
    (*Copy).Length = (*Source).Length;
    (*Copy).MaximumLength = Size;

    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxFreeIdString(String: PUNICODE_STRING) {
    if !(*String).Buffer.is_null() {
        ExFreePoolWithTag((*String).Buffer as *mut core::ffi::c_void, UCX_POOL_TAG);
    }

    RtlZeroMemory!(String as *mut core::ffi::c_void, core::mem::size_of::<_UNICODE_STRING>());
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxFreeIdString(String: PUNICODE_STRING) {
    if !(*String).Buffer.is_null() {
        ExFreePoolWithTag((*String).Buffer as *mut core::ffi::c_void, UCX_POOL_TAG);
    }

    RtlZeroMemory!(String as *mut core::ffi::c_void, core::mem::size_of::<_UNICODE_STRING>());
}

impl UcxController {
    pub unsafe fn Create(Globals: PUCX_DRIVER_GLOBALS, Device: WDFDEVICE, Config: PUCX_CONTROLLER_CONFIG, Attributes: PWDF_OBJECT_ATTRIBUTES, Controller: *mut UCXCONTROLLER) -> NTSTATUS {
        let mut FullConfig: UCX_CONTROLLER_CONFIG = core::mem::zeroed();
        let mut FdoAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut UcxAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Primary: PWDF_OBJECT_ATTRIBUTES;
        let mut FdoContext: *mut UcxFdoContext = core::mem::zeroed();
        let mut Context: *mut UcxController;
        let mut Object: WDFOBJECT = core::mem::zeroed();
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        if Controller.is_null() || Config.is_null() || UcxIsAcceptedConfigSize((*Config).Size) == 0
        {
            DPRINT1!("Controller create rejected, config %p size %lu\n", Config, if !Config.is_null() { (*Config).Size } else { 0 });
            return STATUS_INVALID_PARAMETER;
        }

        /* The two dump callbacks come as a pair */
        if ((*Config).Reserved3.is_null()) != ((*Config).Reserved4.is_null())
        {
            DPRINT1!("Controller create rejected, only one dump callback given\n");
            return STATUS_INVALID_PARAMETER;
        }

        if !Attributes.is_null() && !(*Attributes).ParentObject.is_null()
        {
            DPRINT1!("Controller create rejected, HCD attributes name a parent\n");
            return STATUS_INVALID_PARAMETER;
        }

        /* Older configs are upgraded: fields the HCD did not know about stay zero */
        UCX_CONTROLLER_CONFIG_INIT(core::ptr::addr_of_mut!(FullConfig), c"".as_ptr() as LPCSTR);
        RtlCopyMemory!(core::ptr::addr_of_mut!(FullConfig) as *mut core::ffi::c_void, Config as *const core::ffi::c_void, (*Config).Size as usize);
        FullConfig.Size = core::mem::size_of::<UCX_CONTROLLER_CONFIG>() as ULONG;

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(FdoAttributes), core::mem::size_of::<UcxFdoContext>());
        Status = WdfObjectAllocateContext((Device).cast(), core::ptr::addr_of_mut!(FdoAttributes), core::ptr::addr_of_mut!(FdoContext) as *mut PVOID);
        if !NT_SUCCESS!(Status)
        {
            DPRINT1!("Controller FDO %p context allocation failed 0x%lx\n", Device, Status);
            return Status;
        }

        *Controller = core::ptr::null_mut();

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(UcxAttributes), core::mem::size_of::<UcxController>());
        UcxAttributes.EvtDestroyCallback = Some(UcxController::EvtDestroy);

        /* The HCD's attributes come first when given; parent and level are UCX's choice */
        Primary = if !Attributes.is_null() { Attributes } else { core::ptr::addr_of_mut!(UcxAttributes) };
        (*Primary).ParentObject = Device as _;
        (*Primary).ExecutionLevel = WdfExecutionLevelPassive;

        Status = UcxCreateObjectWithTwoContexts(Primary,
                                                if !Attributes.is_null() { core::ptr::addr_of_mut!(UcxAttributes) } else { core::ptr::null_mut() },
                                                core::ptr::addr_of_mut!(Object));
        if !NT_SUCCESS!(Status)
            { return Status; }

        Context = UcxController__new_in_0(UcxGetControllerContext(Object) as *mut UcxController);
        (*Context).m_Handle = Object as UCXCONTROLLER;
        (*FdoContext).Controller = Context;

        Status = (*Context).Initialize(Globals, Device, core::ptr::addr_of!(FullConfig));
        if !NT_SUCCESS!(Status)
        {
            WdfObjectDelete(Object);
            return Status;
        }

        *Controller = (*Context).m_Handle;
        DPRINT!("Controller %p created on FDO %p, bus type %d\n", Context, Device, FullConfig.ParentBusType);
        return STATUS_SUCCESS;
    }
    pub unsafe fn NeedsReset(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Controller %p reports it needs a reset\n", this_);
        (*this_).PostResetEvent(CrEvent_ControllerNeedsReset);
    }
    pub unsafe fn ResetComplete(&mut self, Info: PUCX_CONTROLLER_RESET_COMPLETE_INFO) {
        let this_: *mut Self = self;
        if (*Info).UcxControllerState == UcxControllerStateLost {
            (*this_).m_DeviceContextsLost = 1;
        }

        (*this_).m_RootHubResetSeen = 1;

        DPRINT!("Controller %p reset complete, state %d\n", this_, (*Info).UcxControllerState);
        (*this_).PostResetEvent(CrEvent_ControllerResetDone);

        /* While the root hub is out of D0 the machine releases this thread when done */
        if (*this_).m_WaitOnResetComplete != 0 {
            KeWaitForSingleObject(
                core::ptr::addr_of_mut!((*this_).m_ResetCompleteProcessed) as *mut _,
                _KWAIT_REASON_Executive,
                (0i32) as KPROCESSOR_MODE,
                FALSE,
                core::ptr::null_mut(),
            );
        }
    }
    pub unsafe fn SetFailed(&mut self) {
        let this_: *mut Self = self;
        if InterlockedCompareExchange(core::ptr::addr_of_mut!((*this_).m_Failed), 1, 0) != 0 {
            return;
        }

        DPRINT1!("Controller %p marked failed by the HCD\n", this_);

        /* Tear the tree down first so the purges recurse on one stack */
        (*(*(*this_).m_RootHub).Device()).DisconnectPort(0);

        (*this_).PostResetEvent(CrEvent_ControllerLost);
    }
    pub unsafe fn SetIdStrings(&mut self, Manufacturer: PUNICODE_STRING, ModelName: PUNICODE_STRING, ModelNumber: PUNICODE_STRING) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS = 0;

        /* Only a non empty manufacturer counts as already set */
        if (*this_).m_ManufacturerName.Length != 0
        {
            DPRINT1!("Controller %p ID strings already set\n", this_);
            return STATUS_INVALID_PARAMETER;
        }

        if ((UcxIsValidIdString(Manufacturer)) == 0) || ((UcxIsValidIdString(ModelName)) == 0) || ((UcxIsValidIdString(ModelNumber)) == 0)
        {
            DPRINT1!("Controller %p ID strings malformed\n", this_);
            return STATUS_INVALID_PARAMETER;
        }

        /* An earlier call with an empty manufacturer may have left copies behind */
        UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ManufacturerName));
        UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ModelName));
        UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ModelNumber));

        Status = UcxCopyIdString(Manufacturer, core::ptr::addr_of_mut!((*this_).m_ManufacturerName));
        if NT_SUCCESS!(Status) {
            Status = UcxCopyIdString(ModelName, core::ptr::addr_of_mut!((*this_).m_ModelName));
        }
        if NT_SUCCESS!(Status) {
            Status = UcxCopyIdString(ModelNumber, core::ptr::addr_of_mut!((*this_).m_ModelNumber));
        }

        if !NT_SUCCESS!(Status)
        {
            DPRINT1!("Controller %p ID string copy failed 0x%lx\n", this_, Status);
            UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ManufacturerName));
            UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ModelName));
            UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ModelNumber));
            return Status;
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn NotifyTransportCharacteristicsChange(&mut self, Characteristics: PUCX_CONTROLLER_TRANSPORT_CHARACTERISTICS) {
        let this_: *mut Self = self;
        let _ = this_;
        UNREFERENCED_PARAMETER!(Characteristics);
    }
    pub unsafe fn FromHandle(Handle: UCXCONTROLLER,
    ) -> *mut UcxController {
        UcxGetControllerContext(Handle)
    }
    pub unsafe fn FromFdo(Fdo: WDFDEVICE) -> *mut UcxController {
        return (*UcxGetFdoContext(Fdo)).Controller;
    }
    pub unsafe fn BlockReset(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_ResetBlockCount));

        if (*this_).m_ResetInProgress != 0 {
            (*this_).UnblockReset();
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn UnblockReset(&mut self) {
        let this_: *mut Self = self;
        let mut Generation: ULONG = (*this_).m_ResetGeneration;

        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_ResetBlockCount)) != 0 {
            return;
        }

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_ResetLock));

            if (*this_).m_ResetInitiated != 0 || Generation != (*this_).m_ResetGeneration {
                return;
            }

            (*this_).m_ResetInitiated = TRUE;
        }

        (*this_).PostResetEvent(CrEvent_ResetBlocksCleared);
    }
    pub unsafe fn MarkResetInProgress(&mut self) {
        let this_: *mut Self = self;
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_ResetLock));

        NT_ASSERT!((*this_).m_ResetInProgress == 0 && (*this_).m_ResetInitiated == 0);
        (*this_).m_ResetInProgress = TRUE;
    }
    pub unsafe fn MarkResetFinished(&mut self) {
        let this_: *mut Self = self;
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_ResetLock));

        (*this_).m_ResetGeneration = (*this_).m_ResetGeneration.wrapping_add(1);
        (*this_).m_ResetInProgress = FALSE;
        (*this_).m_ResetInitiated = FALSE;

        /* The controller's own reference comes back */
        InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_ResetBlockCount));
    }
    pub unsafe fn GetCurrentFrameNumber(&mut self, FrameNumber: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Frame: ULONG;

        if (*this_).m_Config.EvtControllerGetCurrentFrameNumber.is_none() {
            DPRINT1!("Controller %p has no frame number callback\n", this_);
            NT_ASSERT!(FALSE);
            return STATUS_NOT_SUPPORTED;
        }

        if (*this_).BlockReset() == 0 {
            *FrameNumber = (*this_).m_CachedFrameNumber;
            return STATUS_SUCCESS;
        }

        Frame = (*this_).m_CachedFrameNumber;
        Status = (*this_).m_Config.EvtControllerGetCurrentFrameNumber.unwrap_unchecked()((*this_).m_Handle, core::ptr::addr_of_mut!(Frame));
        (*this_).UnblockReset();

        if !NT_SUCCESS!(Status) {
            /* The caller still gets whatever the HCD left in the buffer */
            DPRINT1!("Controller %p frame number query failed 0x%lx\n", this_, Status);
        } else if Frame == MAXULONG {
            /* All ones means the HCD is not in D0; report the cached frame */
            DPRINT!("Controller %p has no frame number, reporting cached frame %lu\n", this_, (*this_).m_CachedFrameNumber);
            Frame = (*this_).m_CachedFrameNumber;
        } else {
            (*this_).m_CachedFrameNumber = Frame;
        }

        *FrameNumber = Frame;
        return Status;
    }
    pub unsafe fn QueryClearTtBufferOnCancel(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut ResultLength: ULONG = 0;

        if (*this_).m_Config.EvtControllerQueryUsbCapability.is_none() {
            return FALSE;
        }

        return NT_SUCCESS!((*this_).m_Config.EvtControllerQueryUsbCapability.unwrap_unchecked()(
            (*this_).m_Handle,
            core::ptr::addr_of!(GUID_USB_CAPABILITY_CLEAR_TT_BUFFER_ON_ASYNC_TRANSFER_CANCEL) as PGUID,
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(ResultLength),
        )) as BOOLEAN;
    }
    pub unsafe fn QueryStreamsSupported(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut StreamCount: USHORT = 0;
        let mut ResultLength: ULONG = 0;
        let mut Status: NTSTATUS;

        if (*this_).m_Config.EvtControllerQueryUsbCapability.is_none() {
            return FALSE;
        }

        Status = (*this_).m_Config.EvtControllerQueryUsbCapability.unwrap_unchecked()(
            (*this_).m_Handle,
            core::ptr::addr_of!(GUID_USB_CAPABILITY_STATIC_STREAMS) as PGUID,
            core::mem::size_of::<USHORT>() as ULONG,
            core::ptr::addr_of_mut!(StreamCount) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(ResultLength),
        );

        let ok = NT_SUCCESS!(Status) as BOOLEAN != 0;
        return (ok && StreamCount > 0) as BOOLEAN;
    }
    pub unsafe fn Address0Release(&mut self, Hub: UCXUSBDEVICE) {
        let this_: *mut Self = self;
        let Context: *mut UcxAddress0QueueContext = UcxGetAddress0QueueContext((*this_).m_Address0Queue);

        /* A mismatched hub is only a checked build complaint; the release still happens */
        NT_ASSERT!((*Context).OwnerHub == Hub);
        UNREFERENCED_PARAMETER!(Hub);

        (*Context).OwnerHub = core::ptr::null_mut();
        (*Context).OwnerDevice = core::ptr::null_mut();

        WdfIoQueueStart((*this_).m_Address0Queue);
    }
    pub unsafe fn StopIdle(&mut self, Context: PUCXHUB_STOP_IDLE_CONTEXT) -> NTSTATUS {
        let this_: *mut Self = self;
        let Status: NTSTATUS;

        // PAGED_CODE();

        Status = WdfDeviceStopIdle((*this_).m_Fdo, TRUE);
        if NT_SUCCESS!(Status) {
            (*Context).PowerReferenceAcquired = TRUE;
        } else {
            DPRINT1!("Controller %p stop idle failed 0x%lx\n", this_, Status);
        }

        return Status;
    }
    pub unsafe fn ResumeIdle(&mut self, Context: PUCXHUB_STOP_IDLE_CONTEXT) {
        let this_: *mut Self = self;
        if (*Context).PowerReferenceAcquired == 0 {
            return;
        }

        WdfDeviceResumeIdle((*this_).m_Fdo);
        (*Context).PowerReferenceAcquired = FALSE;
    }
    pub unsafe fn GetInfo(&mut self, Info: PVOID, Grown: BOOLEAN) {
        let this_: *mut Self = self;
        let mut Pci: PUCX_CONTROLLER_PCI_INFORMATION;
        let mut Acpi: PUCX_CONTROLLER_ACPI_INFORMATION;

        if Grown != 0 {
            let Out: PUCXHUB_CONTROLLER_INFO_V2 = Info as PUCXHUB_CONTROLLER_INFO_V2;

            RtlZeroMemory!(Out as PVOID, core::mem::size_of::<UCXHUB_CONTROLLER_INFO_V2>());
            (*Out).Type = (*this_).m_Config.ParentBusType;
            Pci = core::ptr::addr_of_mut!((*Out).__bindgen_anon_1.Pci);
            Acpi = core::ptr::addr_of_mut!((*Out).__bindgen_anon_1.Acpi);
        } else {
            let Out: PUCXHUB_CONTROLLER_INFO = Info as PUCXHUB_CONTROLLER_INFO;

            RtlZeroMemory!(Out as PVOID, core::mem::size_of::<UCXHUB_CONTROLLER_INFO>());
            (*Out).Type = (*this_).m_Config.ParentBusType;
            Pci = core::ptr::addr_of_mut!((*Out).__bindgen_anon_1.Pci);
            Acpi = core::ptr::addr_of_mut!((*Out).__bindgen_anon_1.Acpi);
        }

        if (*this_).m_Config.ParentBusType == UcxControllerParentBusTypePci {
            *Pci = (*this_).m_Config.PciDeviceInfo;
        } else if (*this_).m_Config.ParentBusType == UcxControllerParentBusTypeAcpi {
            *Acpi = (*this_).m_Config.AcpiDeviceInfo;
        }
    }
    pub unsafe fn EnableForwardProgress(&mut self, Info: PUCXHUB_FORWARD_PROGRESS_INFO) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut HcdEnable: PFN_UCX_HCD_ENABLE_FORWARD_PROGRESS;
        let mut Device: *mut UcxUsbDevice;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        KeWaitForSingleObject((core::ptr::addr_of_mut!((*this_).m_ForwardProgressMutex)).cast(), _KWAIT_REASON_Executive, (0i32) as KPROCESSOR_MODE, FALSE, core::ptr::null_mut());

        /* The thread stays even when a later step fails */
        Status = if (*this_).m_WorkerThread.is_null() { (*this_).StartWorkerThread() } else { STATUS_SUCCESS };

        if NT_SUCCESS!(Status) && (((*this_).m_HcdReservedIoReady) == 0) {
            HcdEnable = (*this_).HcdEnableForwardProgress();
            if HcdEnable.is_some() {
                Status = (HcdEnable.unwrap_unchecked())((*this_).m_Handle);
                if NT_SUCCESS!(Status) {
                    (*this_).m_HcdReservedIoReady = TRUE;
                } else {
                    DPRINT1!("Controller %p HCD forward progress enable failed 0x%lx\n", this_, Status);
                }
            }
        }

        if NT_SUCCESS!(Status) {
            Device = UcxUsbDevice::FromHandle((*Info).Device);
            if (*Device).IsRootHub() != 0 {
                Status = (*(*this_).m_RootHub).EnableForwardProgress();
            } else {
                Status = (*Device).EnableForwardProgress(Info);
            }

            if !NT_SUCCESS!(Status) {
                DPRINT1!("Controller %p forward progress for device %p failed 0x%lx\n", this_, Device, Status);
            }
        }

        KeReleaseMutex(core::ptr::addr_of_mut!((*this_).m_ForwardProgressMutex), FALSE);
        return Status;
    }
    pub unsafe fn QueueOnWorkerThread(&mut self, WorkItem: *mut UcxWorkItem) {
        let this_: *mut Self = self;
        let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_WorkerLock));

        InsertTailList(core::ptr::addr_of_mut!((*this_).m_WorkerItems), core::ptr::addr_of_mut!((*WorkItem).ThreadQueueEntry));
        KeSetEvent(core::ptr::addr_of_mut!((*this_).m_WorkerWake), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn Initialize(&mut self, Globals: PUCX_DRIVER_GLOBALS, Fdo: WDFDEVICE, Config: *const UCX_CONTROLLER_CONFIG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut FdoObject: PDEVICE_OBJECT = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        (*this_).m_Fdo = Fdo;
        (*this_).m_Config = *Config;
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_DriverListEntry));

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_TopologyLock));
        (*this_).m_ChildDeviceCount = 0;
        (*this_).m_ChildEndpointCount = 0;

        FdoObject = WdfDeviceWdmGetDeviceObject(Fdo);

        (*this_).m_ResetMachineWorkItem = UcxWorkItem::Allocate(this_, FdoObject, UCXHUB_WORKITEM_NO_FLAGS);
        if (*this_).m_ResetMachineWorkItem.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        (*this_).m_ResetMachine.Initialize(this_);
        (*this_).m_ResetMachineReady = TRUE;

        KeInitializeEvent(core::ptr::addr_of_mut!((*this_).m_RootHubMayExitD0), _EVENT_TYPE_SynchronizationEvent, FALSE);
        KeInitializeEvent(core::ptr::addr_of_mut!((*this_).m_ResetCompleteProcessed), _EVENT_TYPE_SynchronizationEvent, FALSE);

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_ResetLock));
        (*this_).m_Failed = 0;
        (*this_).m_ResetBlockCount = 1;
        (*this_).m_PendingTreePurge = core::ptr::null_mut();
        (*this_).m_PendingTreePurgeEndpoints = 0;

        (*this_).m_DriverVerifierEnabled = ((MmIsDriverVerifying((*FdoObject).DriverObject) != 0)
            || (((*(*Globals).WdfDriverGlobals).DriverFlags & WdfVerifyOn) != 0)) as BOOLEAN;

        Status = (*this_).CreateQueues();
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        IoCsqInitialize(core::ptr::addr_of_mut!((*this_).m_AbortPipeCsq),
                        Some(UcxCsqInsertAbortIrp),
                        Some(UcxCsqRemoveAbortIrp),
                        Some(UcxCsqPeekAbortIrp),
                        Some(UcxCsqAcquireAbortLock),
                        Some(UcxCsqReleaseAbortLock),
                        Some(UcxCsqCompleteCanceledAbortIrp));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_AbortPipeCsqLock));

        Status = WdfDeviceCreateDeviceInterface(Fdo, core::ptr::addr_of!(GUID_DEVINTERFACE_USB_HOST_CONTROLLER) as *mut _, core::ptr::null_mut());
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Controller %p host controller interface create failed 0x%lx\n", this_, Status);
            return Status;
        }

        {
            let mut StringAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();

            WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(StringAttributes));
            StringAttributes.ParentObject = ((*this_).m_Handle).cast();

            Status = WdfStringCreate(core::ptr::null_mut(), core::ptr::addr_of_mut!(StringAttributes), core::ptr::addr_of_mut!((*this_).m_HostControllerInterfaceName));
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Controller %p interface string create failed 0x%lx\n", this_, Status);
                return Status;
            }

            Status = WdfDeviceRetrieveDeviceInterfaceString(Fdo,
                                                            core::ptr::addr_of!(GUID_DEVINTERFACE_USB_HOST_CONTROLLER) as *mut _,
                                                            core::ptr::null_mut(),
                                                            (*this_).m_HostControllerInterfaceName);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Controller %p interface name query failed 0x%lx\n", this_, Status);
                return Status;
            }

            /* Kept past the parent's cleanup; dropped in Destroy */
            WdfObjectReferenceWithTag(((*this_).m_HostControllerInterfaceName).cast(), UCX_POOL_TAG as PVOID);
        }

        Status = (*this_).QueryHcCapabilities();
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = (*this_).RegisterWmi();
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Controller %p WMI registration failed 0x%lx\n", this_, Status);
            return Status;
        }

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_WorkerLock));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_WorkerItems));
        KeInitializeEvent(core::ptr::addr_of_mut!((*this_).m_WorkerWake), _EVENT_TYPE_NotificationEvent, FALSE);
        (*this_).m_WorkerParked = TRUE;
        (*this_).m_WaitOnResetComplete = TRUE;
        (*this_).m_HcdReservedIoReady = FALSE;
        KeInitializeMutex(core::ptr::addr_of_mut!((*this_).m_ForwardProgressMutex), 0);

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(UcxDriver.ControllerListLock));

            InsertTailList(core::ptr::addr_of_mut!(UcxDriver.ControllerList), core::ptr::addr_of_mut!((*this_).m_DriverListEntry));
            UcxDriver.ControllerCount += 1;
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn QueryHcCapabilities(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut SendOptions: WDF_REQUEST_SEND_OPTIONS = core::mem::zeroed();
        let mut ReuseParams: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
        let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
        let mut Target: WDFIOTARGET = core::ptr::null_mut();
        let mut Request: WDFREQUEST = core::ptr::null_mut();
        let mut Status: NTSTATUS;

        Target = WdfDeviceGetIoTarget((*this_).m_Fdo);

        Status = WdfRequestCreate(core::ptr::null_mut(), Target, &mut Request);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Controller %p capabilities request create failed 0x%lx\n", this_, Status);
            return Status;
        }

        /* PnP IRPs must start out as not supported */
        WDF_REQUEST_REUSE_PARAMS_INIT(&mut ReuseParams, WDF_REQUEST_REUSE_NO_FLAGS, STATUS_NOT_SUPPORTED);
        Status = WdfRequestReuse(Request, &mut ReuseParams);
        if NT_SUCCESS!(Status) {
            RtlZeroMemory!(
                core::ptr::addr_of_mut!((*this_).m_HcCaps) as *mut core::ffi::c_void,
                core::mem::size_of::<DEVICE_CAPABILITIES>(),
            );
            (*this_).m_HcCaps.Size = (core::mem::size_of::<DEVICE_CAPABILITIES>() as ULONG) as u16;
            (*this_).m_HcCaps.Version = 1;
            (*this_).m_HcCaps.Address = MAXULONG;
            (*this_).m_HcCaps.UINumber = MAXULONG;

            RtlZeroMemory!(
                core::ptr::addr_of_mut!(Stack) as *mut core::ffi::c_void,
                core::mem::size_of::<IO_STACK_LOCATION>(),
            );
            Stack.MajorFunction = (IRP_MJ_PNP as u8);
            Stack.MinorFunction = IRP_MN_QUERY_CAPABILITIES;
            Stack.Parameters.DeviceCapabilities.Capabilities =
                core::ptr::addr_of_mut!((*this_).m_HcCaps);
            WdfRequestWdmFormatUsingStackLocation(Request, &mut Stack);

            /* A send that fails to go out still records its status in the request */
            WDF_REQUEST_SEND_OPTIONS_INIT(&mut SendOptions, WDF_REQUEST_SEND_OPTION_SYNCHRONOUS);
            WdfRequestSend(Request, Target, &mut SendOptions);
            Status = WdfRequestGetStatus(Request);
        }

        WdfObjectDelete((Request).cast());

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Controller %p query capabilities failed 0x%lx\n", this_, Status);
        }

        return Status;
    }
    pub unsafe fn RegisterWmi(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ProviderConfig: WDF_WMI_PROVIDER_CONFIG = core::mem::zeroed();
        let mut InstanceConfig: WDF_WMI_INSTANCE_CONFIG = core::mem::zeroed();

        WDF_WMI_PROVIDER_CONFIG_INIT(core::ptr::addr_of_mut!(ProviderConfig), &GUID_USB_WMI_NODE_INFO);
        WDF_WMI_INSTANCE_CONFIG_INIT_PROVIDER_CONFIG(core::ptr::addr_of_mut!(InstanceConfig), core::ptr::addr_of_mut!(ProviderConfig));
        InstanceConfig.Register = TRUE;
        InstanceConfig.EvtWmiInstanceQueryInstance = Some(UcxEvtWmiNodeInfoQueryInstance);

        return WdfWmiInstanceCreate((*this_).m_Fdo, core::ptr::addr_of_mut!(InstanceConfig), core::ptr::null_mut(), core::ptr::null_mut());
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        (*UcxGetControllerContext(Object)).Destroy();
    }
    pub unsafe fn Destroy(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_WorkerThread.is_null() {
            {
                let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_WorkerLock));

                (*this_).m_WorkerExit = TRUE;
                KeSetEvent(core::ptr::addr_of_mut!((*this_).m_WorkerWake), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
            }

            KeWaitForSingleObject((*this_).m_WorkerThread as *mut core::ffi::c_void, _KWAIT_REASON_Executive, (0i32) as KPROCESSOR_MODE, FALSE, core::ptr::null_mut());
            ObDereferenceObject((*this_).m_WorkerThread as *mut core::ffi::c_void);
            (*this_).m_WorkerThread = core::ptr::null_mut();
        }

        if !(*this_).m_ResetMachineWorkItem.is_null() {
            (*(*this_).m_ResetMachineWorkItem).Free();
            (*this_).m_ResetMachineWorkItem = core::ptr::null_mut();
        }
        (*this_).m_ResetMachineReady = FALSE;

        NT_ASSERT!((*this_).m_UsbdInterfaceCount == 0);

        /* A create that failed early never linked the entry */
        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(UcxDriver.ControllerListLock));

            if UcxIsListEntryLinked(core::ptr::addr_of_mut!((*this_).m_DriverListEntry)) != 0 {
                RemoveEntryList(core::ptr::addr_of_mut!((*this_).m_DriverListEntry));
                UcxDriver.ControllerCount -= 1;
            }
            UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_DriverListEntry));
        }

        if !(*this_).m_HostControllerInterfaceName.is_null() {
            WdfObjectDereferenceWithTag((*this_).m_HostControllerInterfaceName as *mut core::ffi::c_void, UCX_POOL_TAG as *mut core::ffi::c_void);
            (*this_).m_HostControllerInterfaceName = core::ptr::null_mut();
        }

        UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ManufacturerName));
        UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ModelName));
        UcxFreeIdString(core::ptr::addr_of_mut!((*this_).m_ModelNumber));
    }
    pub unsafe fn StartWorkerThread(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut ThreadHandle: HANDLE = core::ptr::null_mut();
        let mut Status: NTSTATUS;

        // InitializeObjectAttributes(&ObjectAttributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL) expanded inline
        ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
        ObjectAttributes.RootDirectory = core::ptr::null_mut();
        ObjectAttributes.Attributes = OBJ_KERNEL_HANDLE as ULONG;
        ObjectAttributes.ObjectName = core::ptr::null_mut();
        ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
        ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

        Status = PsCreateSystemThread(
            &mut ThreadHandle as *mut HANDLE,
            THREAD_ALL_ACCESS,
            core::ptr::addr_of_mut!(ObjectAttributes),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            Some(UcxController::WorkerThreadRoutine),
            this_ as PVOID,
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Controller %p system thread create failed 0x%lx\n", this_, Status);
            return Status;
        }

        Status = ObReferenceObjectByHandle(
            ThreadHandle,
            0,
            core::ptr::null_mut(),
            (0i32) as KPROCESSOR_MODE,
            core::ptr::addr_of_mut!((*this_).m_WorkerThread) as *mut PVOID,
            core::ptr::null_mut(),
        );
        ZwClose(ThreadHandle);

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Controller %p system thread reference failed 0x%lx\n", this_, Status);
            (*this_).m_WorkerThread = core::ptr::null_mut();
        }

        return Status;
    }
    pub unsafe extern "system" fn WorkerThreadRoutine(StartContext: PVOID) {
        let Controller: *mut UcxController = StartContext as *mut UcxController;
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();

        loop {
            if KeReadStateEvent(core::ptr::addr_of_mut!((*Controller).m_WorkerWake)) == 0 {
                (*Controller).m_WorkerParked = TRUE;
            }

            KeWaitForSingleObject(
                (core::ptr::addr_of_mut!((*Controller).m_WorkerWake)).cast(),
                _KWAIT_REASON_Executive,
                (0i32) as KPROCESSOR_MODE,
                FALSE,
                core::ptr::null_mut(),
            );
            NT_ASSERT!(((*Controller).m_RootHubInD0 != 0) || ((*Controller).m_WorkerExit != 0));
            (*Controller).m_WorkerParked = FALSE;

            {
                let mut Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Controller).m_WorkerLock));

                if (*Controller).m_WorkerExit != 0 {
                    NT_ASSERT!(IsListEmpty(core::ptr::addr_of_mut!((*Controller).m_WorkerItems)) != 0);
                    break;
                }

                NT_ASSERT!(IsListEmpty(core::ptr::addr_of_mut!((*Controller).m_WorkerItems)) == 0);
                Entry = RemoveHeadList(core::ptr::addr_of_mut!((*Controller).m_WorkerItems));
                if IsListEmpty(core::ptr::addr_of_mut!((*Controller).m_WorkerItems)) != 0 {
                    KeClearEvent(core::ptr::addr_of_mut!((*Controller).m_WorkerWake));
                }
            }

            (*CONTAINING_RECORD!(Entry, UcxWorkItem, ThreadQueueEntry)).Run();
        }

        PsTerminateSystemThread(STATUS_SUCCESS);
    }
}

/// ucxcontroller.h's FORCEINLINE `UcxpCopyAnsiString`: copy at most `DestinationSize - 1`
/// bytes of a NUL-terminated `Source` and always terminate.
#[inline]
pub unsafe fn UcxpCopyAnsiString(Destination: PCHAR, DestinationSize: SIZE_T, Source: PCSTR) {
    if DestinationSize == 0 {
        return;
    }
    let mut Index: SIZE_T = 0;
    while Index + 1 < DestinationSize && *Source.add(Index as usize) != 0 {
        *Destination.add(Index as usize) = *Source.add(Index as usize);
        Index += 1;
    }
    *Destination.add(Index as usize) = 0;
}

/// ucxcontroller.h's FORCEINLINE `UCX_CONTROLLER_CONFIG_INIT`: a config with no parent bus
/// information; MAXLONG marks the PCI IDs unset.
#[inline]
pub unsafe fn UCX_CONTROLLER_CONFIG_INIT(Config: PUCX_CONTROLLER_CONFIG, DeviceDescription: LPCSTR) {
    core::ptr::write_bytes(Config, 0, 1);
    (*Config).Size = core::mem::size_of::<UCX_CONTROLLER_CONFIG>() as ULONG;
    (*Config).NumberOfPresentedDeviceMgmtEvtCallbacks = MAXULONG as ULONG;
    (*Config).ParentBusType = _UCX_CONTROLLER_PARENT_BUS_TYPE_UcxControllerParentBusTypeCustom;
    (*Config).PciDeviceInfo.VendorId = MAXLONG as _;
    (*Config).PciDeviceInfo.DeviceId = MAXLONG as _;
    UcxpCopyAnsiString(
        (*Config).DeviceDescription.as_mut_ptr() as PCHAR,
        core::mem::size_of_val(&(*Config).DeviceDescription) as SIZE_T,
        DeviceDescription,
    );
}
