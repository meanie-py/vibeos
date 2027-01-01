// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_D031175FFA7B: [WCHAR; 15] = [0x0048, 0x0061, 0x0072, 0x0064, 0x0052, 0x0065, 0x0073, 0x0065, 0x0074, 0x0043, 0x006F, 0x0075, 0x006E, 0x0074, 0x0000];
pub static CPP_COM_WSTR_D5703DADA3B7: [WCHAR; 23] = [0x004C, 0x0061, 0x0073, 0x0074, 0x0048, 0x0075, 0x0062, 0x0052, 0x0065, 0x0073, 0x0065, 0x0074, 0x0050, 0x006F, 0x0072, 0x0074, 0x0053, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{IO_STACK_LOCATION, IoRegisterShutdownNotification, IoSetDevicePropertyData, KeFlushQueuedDpcs, KeInitializeEvent, LARGE_INTEGER, LPCGUID, _EVENT_TYPE_NotificationEvent, PCSTR, PDEVICE_OBJECT, PINTERFACE, PIRP, PNP_BUS_INFORMATION, POWER_ACTION, PWCH, RtlCopyUnicodeString, RtlEqualUnicodeString};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static HubSystemContainerIdBuf: [u16; 39] = [
    0x7B, // '{'
    0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, // "00000000"
    0x2D, // '-'
    0x30, 0x30, 0x30, 0x30, // "0000"
    0x2D, // '-'
    0x30, 0x30, 0x30, 0x30, // "0000"
    0x2D, // '-'
    0x46, 0x46, 0x46, 0x46, // "FFFF"
    0x2D, // '-'
    0x46, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46, // "FFFFFFFFFFFF"
    0x7D, // '}'
    0x00, // NUL terminator
];

pub static mut HubSystemContainerId: _UNICODE_STRING = _UNICODE_STRING {
    Length: 76,
    MaximumLength: 78,
    Buffer: HubSystemContainerIdBuf.as_ptr() as *mut u16,
};

const WdfPowerDeviceD0: WDF_POWER_DEVICE_STATE = 1;

static mut __HUB_FDO_IN_SYSTEM_CONTAINER_UNUSED: u8 = 0;


























































unsafe extern "system" fn HubFdoInSystemContainer(Hub: *mut HubFdo) -> BOOLEAN {
    let mut Memory: WDFMEMORY = core::mem::zeroed();
    let mut ContainerId: _UNICODE_STRING = core::mem::zeroed();
    let mut Buffer: PWCHAR = core::ptr::null_mut();
    let mut Bytes: usize = 0;
    let mut Result: BOOLEAN = 0;
    let mut Status: NTSTATUS = 0;

    Status = WdfDeviceAllocAndQueryProperty((*Hub).m_Device,
                                            DevicePropertyContainerID,
                                            PagedPool,
                                            core::ptr::null_mut(),
                                            core::ptr::addr_of_mut!(Memory));
    if !NT_SUCCESS!(Status)
    {
        DPRINT!("Hub %p container ID query failed 0x%lx\n", Hub, Status);
        return TRUE;
    }

    Buffer = WdfMemoryGetBuffer(Memory, core::ptr::addr_of_mut!(Bytes)) as PWCHAR;
    ContainerId.Buffer = Buffer;
    ContainerId.Length = 0;
    while (ContainerId.Length as usize) + core::mem::size_of::<WCHAR>() <= Bytes
        && (ContainerId.Length as usize) < (MAXUSHORT as usize) - (1 as usize)
        && *Buffer.add((ContainerId.Length as usize) / core::mem::size_of::<WCHAR>()) != UNICODE_NULL
    {
        ContainerId.Length += core::mem::size_of::<WCHAR>() as USHORT;
    }
    ContainerId.MaximumLength = ContainerId.Length;

    Result = RtlEqualUnicodeString(core::ptr::addr_of!(ContainerId),
                                    core::ptr::addr_of!(HubSystemContainerId),
                                    TRUE);
    WdfObjectDelete((Memory).cast());
    return Result;
}
unsafe extern "system" fn HubFdoApplyTunnelLpmRule(Hub: *mut HubFdo) {
    let mut ParentPdo: *mut HubPdo;
    let Disable: BOOLEAN;

    if (*Hub).IsRootHub() != 0 {
        Disable = ((HubFdoInSystemContainer(Hub)) == 0) as BOOLEAN;
    } else {
        /* The parent interface context of an external hub is its PDO in the parent hub */
        ParentPdo = (*Hub).m_Parent.Header.Context as *mut HubPdo;
        Disable = ((HubUsb4NeedsHostPower((*ParentPdo).m_Child)) == 0) as BOOLEAN;
    }

    if Disable == 0 {
        return;
    }

    DPRINT!("Hub %p turns link power management off below it\n", Hub);
    InterlockedOr(
        core::ptr::addr_of_mut!((*Hub).m_ParentInfo.Flags) as PLONG,
        (HUB_PARENT_DISABLE_LPM as i32),
    );
}

impl HubMachine {
    pub unsafe fn ReferenceHub(&mut self) {
        let this_: *mut Self = self;
        WdfObjectReference(((*(*this_).m_Hub).m_Device).cast());
    }
    pub unsafe fn DereferenceHub(&mut self) {
        let this_: *mut Self = self;
        WdfObjectDereference(((*(*this_).m_Hub).m_Device).cast());
    }
    pub unsafe fn QueuePassiveWork(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).EnqueueWorkItem(
            (*(*this_).m_Hub).m_WorkItem,
            Some(HubFdo::MachineWorkItem),
            (*this_).m_Hub as PVOID,
            (*(*this_).m_Hub).m_NeedsForwardProgress,
        );
    }
    pub unsafe fn AcquirePowerReference(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).AcquirePowerReference();
    }
    pub unsafe fn ReleasePowerReference(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).ReleasePowerReference();
    }
    pub unsafe fn SignalPnpEvent(&mut self) {
        let this_: *mut Self = self;
        DPRINT!("Hub %p PnP event done in %s\n", (*(*this_).m_Hub).m_Device, (*(*this_).__base0.SmCurrent()).Name);

        (*(*this_).m_Hub).m_PnpStatus = STATUS_SUCCESS;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Hub).m_PnpEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn SignalPnpFailure(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Hub %p start failed in state %s, depth %lu\n",
                (*(*this_).m_Hub).m_Device, (*(*this_).__base0.SmCurrent()).Name, (*this_).__base0.SmDepth());

        (*(*this_).m_Hub).m_PnpStatus = STATUS_UNSUCCESSFUL;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Hub).m_PnpEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn ReportFailureToPnp(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Hub %p failed in state %s, message 0x%lx\n",
                (*(*this_).m_Hub).m_Device, (*(*this_).__base0.SmCurrent()).Name, (*(*this_).m_Hub).m_FailureMessageId);

        if (*(*this_).m_Hub).m_FailureMessageId != 0 {
            HubReportPnpProblem((*(*this_).m_Hub).m_Device, (*(*this_).m_Hub).m_FailureMessageId);
        }

        WdfDeviceSetFailed((*(*this_).m_Hub).m_Device, 2 /* WdfDeviceFailedNoRestart */);
    }
    pub unsafe fn BugcheckBootHub(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Boot path hub %p failed, bugchecking\n", (*(*this_).m_Hub).m_Device);

        KeBugCheckEx(HUB_BUGCHECK_USB3,
                     (HUB_USB3_BOOT_DEVICE_FAILED) as ULONG_PTR,
                     (WdfDeviceWdmGetDeviceObject((*(*this_).m_Hub).m_Device)) as ULONG_PTR,
                     (HUB_BOOT_DEVICE_IS_HUB) as ULONG_PTR,
                     0);
    }
    pub unsafe fn LogResetRecovery(&mut self) {
        let this_: *mut Self = self;
        let mut CountName = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_D031175FFA7B.as_ptr());
        let mut StatusName = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_D5703DADA3B7.as_ptr());
        let mut Key: WDFKEY = core::mem::zeroed();

        (*(*this_).m_Hub).m_LifetimeRecoveryCount += 1;

        DPRINT1!("Hub %p reset recovery %lu, last port status 0x%lx\n",
                (*(*this_).m_Hub).m_Device, (*(*this_).m_Hub).m_LifetimeRecoveryCount, (*(*this_).m_Hub).m_LastResetPortStatus as ULONG);

        if !NT_SUCCESS!(WdfDeviceOpenRegistryKey((*(*this_).m_Hub).m_Device,
                                                 PLUGPLAY_REGKEY_DEVICE,
                                                 KEY_SET_VALUE,
                                                 core::ptr::null_mut(),
                                                 core::ptr::addr_of_mut!(Key)))
        {
            return;
        }

        WdfRegistryAssignULong(Key, core::ptr::addr_of_mut!(CountName), (*(*this_).m_Hub).m_LifetimeRecoveryCount);

        if (*(*this_).m_Hub).m_LastResetPortStatus != 0
        {
            WdfRegistryAssignULong(Key, core::ptr::addr_of_mut!(StatusName), (*(*this_).m_Hub).m_LastResetPortStatus);
            (*(*this_).m_Hub).m_LastResetPortStatus = 0;
        }

        WdfRegistryClose(Key);
    }
    pub unsafe fn LogResetOnResume(&mut self) {
        let this_: *mut Self = self;
        // DPRINT1("Hub %p was reset on resume\n", this_->m_Hub->m_Device);
    }
    pub unsafe fn InitializeResetCount(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_ResetCount = 0;
    }
    pub unsafe fn ClearPipeResetCount(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_ResetCount = 0;
    }
    pub unsafe fn InitializeDescriptorRetries(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_DescriptorRetryCount = 0;
    }
    pub unsafe fn ArmResetRetryTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_Timer.Start(HUB_RESET_RETRY_TIME);
    }
    pub unsafe fn ArmOverCurrentTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_Timer.Start(HUB_OVERCURRENT_TIME);
    }
    pub unsafe fn StartDescriptorRetryTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_Timer.Start(HUB_DESCRIPTOR_RETRY_TIME);
    }
    pub unsafe fn IsDepthZero(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Hub).IsRootHub();
    }
    pub unsafe fn IsInBootPath(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Hub).HasFlag(HubFlag_InBootOrPagingPath);
    }
    pub unsafe fn RecoveryLimitReached(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Now: LARGE_INTEGER = core::mem::zeroed();

        // KeQuerySystemTime(&Now), expanded inline: read KUSER_SHARED_DATA.SystemTime
        Now.QuadPart = core::ptr::read_volatile(0x7FFE0014 as *const i64);

        if Now.QuadPart - (*(*this_).m_Hub).m_FirstRecoveryTime.QuadPart > HUB_RECOVERY_WINDOW {
            (*(*this_).m_Hub).m_RecoveryCount = 1;
            (*(*this_).m_Hub).m_FirstRecoveryTime = Now;
            return FALSE;
        }

        (*(*this_).m_Hub).m_RecoveryCount += 1;
        if (*(*this_).m_Hub).m_RecoveryCount < HUB_RECOVERY_LIMIT {
            return FALSE;
        }

        DPRINT1!("Hub %p too many resets in a minute\n", (*(*this_).m_Hub).m_Device);
        (*(*this_).m_Hub).m_FailureMessageId = HUB_MSG_HUB_RESET_FAILED;
        return TRUE;
    }
    pub unsafe fn ResetLimitReached(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Previous: USHORT = (*(*this_).m_Hub).m_ResetCount;
        (*(*this_).m_Hub).m_ResetCount = (*(*this_).m_Hub).m_ResetCount.wrapping_add(1);

        if Previous <= (HUB_RESET_LIMIT as USHORT) {
            return FALSE;
        }

        DPRINT1!("Hub %p reset failed %lu times\n", (*(*this_).m_Hub).m_Device, (Previous as ULONG) + 1);
        (*(*this_).m_Hub).m_FailureMessageId = HUB_MSG_HUB_RESET_FAILED;
        return TRUE;
    }
    pub unsafe fn PipeResetLimitReached(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_ResetCount = (*(*this_).m_Hub).m_ResetCount.wrapping_add(1);
        if (*(*this_).m_Hub).m_ResetCount <= (HUB_RESET_LIMIT as u16) {
            return FALSE;
        }

        DPRINT1!("Hub %p interrupt pipe reset limit reached\n", (*(*this_).m_Hub).m_Device);
        return TRUE;
    }
    pub unsafe fn DescriptorRetriesExhausted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Old: ULONG = ((*(*this_).m_Hub).m_DescriptorRetryCount) as ULONG;
        (*(*this_).m_Hub).m_DescriptorRetryCount = (Old.wrapping_add(1)) as u16;
        if Old <= HUB_RESET_LIMIT {
            return FALSE;
        }

        DPRINT1!("Hub %p hub descriptor retries exhausted\n", (*(*this_).m_Hub).m_Device);
        return TRUE;
    }
}

impl HubFdo {
    pub unsafe extern "system" fn EvtDeviceAdd(Driver: WDFDRIVER, mut DeviceInit: PWDFDEVICE_INIT) -> NTSTATUS {
        let mut PnpPower: WDF_PNPPOWER_EVENT_CALLBACKS = core::mem::zeroed();
        let mut PowerPolicy: WDF_POWER_POLICY_EVENT_CALLBACKS = core::mem::zeroed();
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Device: WDFDEVICE = core::mem::zeroed();
        let mut Hub: *mut HubFdo;
        let mut Status: NTSTATUS = 0;

        UNREFERENCED_PARAMETER!(Driver);

        PAGED_CODE!();

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(
            core::ptr::addr_of_mut!(Attributes),
            core::marker::PhantomData::<HubFdo>,
        );
        Attributes.EvtCleanupCallback = Some(HubFdo::EvtCleanup);
        Attributes.EvtDestroyCallback = Some(HubFdo::EvtDestroy);

        WDF_PNPPOWER_EVENT_CALLBACKS_INIT(core::ptr::addr_of_mut!(PnpPower));
        PnpPower.EvtDeviceD0Entry = Some(HubFdo::EvtD0Entry);
        PnpPower.EvtDeviceD0Exit = Some(HubFdo::EvtD0Exit);
        PnpPower.EvtDevicePrepareHardware = Some(HubFdo::EvtPrepareHardware);
        PnpPower.EvtDeviceReleaseHardware = Some(HubFdo::EvtReleaseHardware);
        PnpPower.EvtDeviceSurpriseRemoval = Some(HubFdo::EvtSurpriseRemoval);
        PnpPower.EvtDeviceUsageNotification = Some(HubFdo::EvtUsageNotification);
        WdfDeviceInitSetPnpPowerEventCallbacks(DeviceInit, core::ptr::addr_of_mut!(PnpPower));

        Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
            DeviceInit,
            Some(HubFdo::EvtShutdown),
            (IRP_MJ_SHUTDOWN as u8),
            core::ptr::null_mut(),
            0,
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Shutdown preprocess callback failed 0x%lx\n", Status);
            return Status;
        }

        WDF_POWER_POLICY_EVENT_CALLBACKS_INIT(core::ptr::addr_of_mut!(PowerPolicy));
        PowerPolicy.EvtDeviceArmWakeFromS0 = Some(HubFdo::EvtArmWakeFromS0);
        PowerPolicy.EvtDeviceDisarmWakeFromS0 = Some(HubFdo::EvtDisarmWakeFromS0);
        PowerPolicy.EvtDeviceArmWakeFromSx = Some(HubFdo::EvtArmWakeFromSx);
        PowerPolicy.EvtDeviceDisarmWakeFromSx = Some(HubFdo::EvtDisarmWakeFromSx);
        WdfDeviceInitSetPowerPolicyEventCallbacks(DeviceInit, core::ptr::addr_of_mut!(PowerPolicy));

        /* Children get release hardware first when D0 entry fails */
        WdfDeviceInitSetReleaseHardwareOrderOnFailure(DeviceInit, WdfReleaseHardwareOrderOnFailureAfterDescendants);

        Status = WdfDeviceCreate(
            core::ptr::addr_of_mut!(DeviceInit),
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!(Device),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub WdfDeviceCreate failed 0x%lx\n", Status);
            return Status;
        }

        Hub = HubFdo__new_in_0((HubGetFdoContext(Device)) as *mut HubFdo);
        Status = (*Hub).Initialize(Device);

        /* A zero number keeps the cleanup callback from releasing it twice */
        if !NT_SUCCESS!(Status) && (*Hub).m_HubNumber != 0 {
            HubReleaseHubNumber((*Hub).m_HubNumber);
            (*Hub).m_HubNumber = 0;
        }

        if NT_SUCCESS!(Status) {
            DPRINT!("Hub %p added, root %u\n", Device, (*Hub).IsRootHub());
        }

        return Status;
    }
    pub unsafe fn FromDevice(Device: WDFDEVICE) -> *mut HubFdo {
        HubGetFdoContext(Device)
    }
    pub unsafe fn PostAndWait(&mut self, Event: HubEvent, What: PCSTR) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("Hub %p posting %s\n", (*this_).m_Device, What);

        KeClearEvent(core::ptr::addr_of_mut!((*this_).m_PnpEvent));
        (*this_).Post(Event);
        HubWaitForPnpEvent(core::ptr::addr_of_mut!((*this_).m_PnpEvent), What, ((*this_).m_Device).cast());

        if !NT_SUCCESS!((*this_).m_PnpStatus) {
            DPRINT1!("Hub %p %s failed 0x%lx\n", (*this_).m_Device, What, (*this_).m_PnpStatus);
        }

        return (*this_).m_PnpStatus;
    }
    pub unsafe fn AllocateWorkItem(&mut self) -> PUCXHUB_WORKITEM {
        let this_: *mut Self = self;
        return ((*this_).m_Stack.WorkItemAllocate.unwrap_unchecked())(
            (*this_).UsbDevice(),
            WdfDeviceWdmGetDeviceObject((*this_).m_Device),
            UCXHUB_WORKITEM_FLAG_NEEDS_FLUSH,
        );
    }
    pub unsafe fn EnqueueWorkItem(&mut self, WorkItem: PUCXHUB_WORKITEM, Routine: PUCXHUB_WORKITEM_ROUTINE, Context: PVOID, ForwardProgress: BOOLEAN) {
        let this_: *mut Self = self;
        ((*this_).m_Stack.WorkItemEnqueue.unwrap_unchecked())(WorkItem,
                                Routine,
                                Context,
                                if ForwardProgress != 0 { UcxHubWorkItemDefault } else { UcxHubWorkItemForwardProgressNotRequired });
    }
    pub unsafe fn FlushAndDeleteWorkItem(&mut self, WorkItem: *mut PUCXHUB_WORKITEM) {
        let this_: *mut Self = self;
        if *WorkItem == core::ptr::null_mut() {
            return;
        }

        ((*this_).m_Stack.WorkItemFlush.unwrap_unchecked())(*WorkItem);
        ((*this_).m_Stack.WorkItemDelete.unwrap_unchecked())(*WorkItem);
        *WorkItem = core::ptr::null_mut();
    }
    pub unsafe fn AcquirePowerReference(&mut self) {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = 0;
        let mut Status: NTSTATUS;

        NT_ASSERT!((*this_).HasFlag(HubFlag_PowerReferencePending) == 0);

        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
        Status = WdfDeviceStopIdle((*this_).m_Device, FALSE);
        KeLowerIrql(OldIrql);

        if NT_SUCCESS!(Status) {
            (*this_).SetFlag(HubFlag_PowerReferencePending);
        } else {
            DPRINT1!("Hub %p power reference failed 0x%lx\n", (*this_).m_Device, Status);
        }
    }
    pub unsafe fn ReleasePowerReference(&mut self) {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = core::mem::zeroed();

        if (*this_).HasFlag(HubFlag_PowerReferencePending) == 0 {
            return;
        }

        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
        WdfDeviceResumeIdle((*this_).m_Device);
        KeLowerIrql(OldIrql);

        (*this_).ClearFlag(HubFlag_PowerReferencePending);
    }
    pub unsafe fn Initialize(&mut self, Device: WDFDEVICE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut PnpCaps: WDF_DEVICE_PNP_CAPABILITIES = core::mem::zeroed();
        let mut BusInfo: PNP_BUS_INFORMATION = core::mem::zeroed();
        let mut Status: NTSTATUS = 0;

        PAGED_CODE!();

        Status = IoRegisterShutdownNotification(WdfDeviceWdmGetDeviceObject(Device));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p shutdown registration failed 0x%lx\n", Device, Status);
        }

        (*this_).m_Device = Device;
        (*this_).m_WdmPdo = WdfDeviceWdmGetPhysicalDevice(Device);
        (*this_).m_SelectedFeature = (HUB_FEATURE_NONE as u16);
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_HubListEntry));

        Status = HubAllocateHubNumber(core::ptr::addr_of_mut!((*this_).m_HubNumber));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p hub number allocation failed 0x%lx\n", Device, Status);
            return Status;
        }

        Status = HubUsb4Initialize(this_);
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        WdfDeviceSetSpecialFileSupport(Device, WdfSpecialFilePaging, TRUE);
        WdfDeviceSetSpecialFileSupport(Device, WdfSpecialFileHibernation, TRUE);
        WdfDeviceSetSpecialFileSupport(Device, WdfSpecialFileDump, TRUE);
        WdfDeviceSetSpecialFileSupport(Device, WdfSpecialFileBoot, TRUE);

        Status = (*this_).QueryCapabilities();
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        WDF_DEVICE_PNP_CAPABILITIES_INIT(core::ptr::addr_of_mut!(PnpCaps));
        PnpCaps.SurpriseRemovalOK = WdfTrue;
        WdfDeviceSetPnpCapabilities(Device, core::ptr::addr_of_mut!(PnpCaps));

        Status = (*this_).QueryInterfaces();
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        (*this_).ProbeParentCapabilities();
        (*this_).ConfigureIdle();

        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Stack) as PVOID,
            core::mem::size_of::<UCXHUB_STACK_INTERFACE>(),
        );
        (*this_).m_Stack.Hub = (*this_).UsbDevice();
        (*this_).m_Stack.HubContext = this_ as UCXHUB_HUB_CONTEXT;
        (*this_).m_Stack.ClearTtBuffer = Some(HubClearTtBuffer);
        (*this_).m_Stack.NoPingResponse = Some(HubNoPingResponse);

        Status = WdfFdoQueryForInterface(
            Device,
            &GUID_UCXHUB_STACK_INTERFACE,
            core::ptr::addr_of_mut!((*this_).m_Stack) as PINTERFACE,
            core::mem::size_of::<UCXHUB_STACK_INTERFACE>() as USHORT,
            (UCXHUB_STACK_INTERFACE_VERSION_2 as u16),
            core::ptr::null_mut(),
        );
        if !NT_SUCCESS!(Status) {
            /* A controller extension without endpoint priorities still answers version 1 */
            Status = WdfFdoQueryForInterface(
                Device,
                &GUID_UCXHUB_STACK_INTERFACE,
                core::ptr::addr_of_mut!((*this_).m_Stack) as PINTERFACE,
                core::mem::size_of::<UCXHUB_STACK_INTERFACE>() as USHORT,
                (UCXHUB_STACK_INTERFACE_VERSION_1 as u16),
                core::ptr::null_mut(),
            );
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p stack interface query failed 0x%lx\n", Device, Status);
            return Status;
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Usbdi) as PVOID,
            core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V3>(),
        );
        Status = WdfFdoQueryForInterface(
            Device,
            &USB_BUS_INTERFACE_USBDI_GUID,
            core::ptr::addr_of_mut!((*this_).m_Usbdi) as PINTERFACE,
            core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V3>() as USHORT,
            (USB_BUSIF_USBDI_VERSION_3 as u16),
            if (*this_).IsRootHub() != 0 {
                (*this_).UsbDevice() as PVOID
            } else {
                core::ptr::null_mut()
            },
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USBDI interface query failed 0x%lx\n", Device, Status);
            return Status;
        }

        Status = (*this_).CreateQueue();
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p queue create failed 0x%lx\n", Device, Status);
            return Status;
        }

        BusInfo.BusTypeGuid = GUID_BUS_TYPE_USB;
        BusInfo.LegacyBusType = PNPBus;
        BusInfo.BusNumber = 0;
        WdfDeviceSetBusInformationForChildren(Device, core::ptr::addr_of_mut!(BusInfo));

        (*this_).InitializeMux();

        Status = (*this_).InitializeMachine();
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        (*this_).SetFlag(HubFlag_Initialized);
        return (*this_).PostAndWait(
            HubEvent_DeviceAdded,
            b"DeviceAdded\0".as_ptr() as PCSTR,
        );
    }
    pub unsafe fn QueryCapabilities(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Reuse: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
        let mut Options: WDF_REQUEST_SEND_OPTIONS = core::mem::zeroed();
        let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
        let mut Request: WDFREQUEST = core::mem::zeroed();
        let mut Target: WDFIOTARGET = WdfDeviceGetIoTarget((*this_).m_Device);
        let mut Status: NTSTATUS = 0;

        PAGED_CODE!();

        Status = WdfRequestCreate(core::ptr::null_mut(), Target, core::ptr::addr_of_mut!(Request));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p capabilities request create failed 0x%lx\n", (*this_).m_Device, Status);
            return Status;
        }

        /* PnP IRPs must start out as not supported */
        WDF_REQUEST_REUSE_PARAMS_INIT(core::ptr::addr_of_mut!(Reuse), WDF_REQUEST_REUSE_NO_FLAGS, STATUS_NOT_SUPPORTED);
        WdfRequestReuse(Request, core::ptr::addr_of_mut!(Reuse));

        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Capabilities) as PVOID,
            core::mem::size_of::<DEVICE_CAPABILITIES>(),
        );
        (*this_).m_Capabilities.Size = (core::mem::size_of::<DEVICE_CAPABILITIES>() as ULONG) as u16;
        (*this_).m_Capabilities.Version = 1;
        (*this_).m_Capabilities.Address = MAXULONG;
        (*this_).m_Capabilities.UINumber = MAXULONG;

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Stack) as PVOID,
            core::mem::size_of::<IO_STACK_LOCATION>(),
        );
        Stack.MajorFunction = (IRP_MJ_PNP as u8);
        Stack.MinorFunction = IRP_MN_QUERY_CAPABILITIES;
        Stack.Parameters.DeviceCapabilities.Capabilities = core::ptr::addr_of_mut!((*this_).m_Capabilities);
        WdfRequestWdmFormatUsingStackLocation(Request, core::ptr::addr_of_mut!(Stack));

        WDF_REQUEST_SEND_OPTIONS_INIT(core::ptr::addr_of_mut!(Options), WDF_REQUEST_SEND_OPTION_SYNCHRONOUS);
        WdfRequestSend(Request, Target, core::ptr::addr_of_mut!(Options));
        Status = WdfRequestGetStatus(Request);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p capabilities query failed 0x%lx\n", (*this_).m_Device, Status);
        }

        WdfObjectDelete((Request).cast());
        return Status;
    }
    pub unsafe fn QueryInterfaces(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Parent) as *mut core::ffi::c_void,
            core::mem::size_of::<UCXHUB_PARENT_INTERFACE>(),
        );
        (*this_).m_Parent.ChildHubObject = this_ as _;

        Status = WdfFdoQueryForInterface(
            (*this_).m_Device,
            &GUID_UCXHUB_PARENT_INTERFACE as LPCGUID,
            core::ptr::addr_of_mut!((*this_).m_Parent) as PINTERFACE,
            core::mem::size_of::<UCXHUB_PARENT_INTERFACE>() as USHORT,
            (UCXHUB_PARENT_INTERFACE_VERSION as u16),
            core::ptr::null_mut(),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p parent interface query failed 0x%lx\n", (*this_).m_Device, Status);
            return Status;
        }

        if (*this_).IsRootHub() != 0 {
            (*this_).m_ParentInfo.RootHubPdo =
                WdfIoTargetWdmGetTargetDeviceObject(WdfDeviceGetIoTarget((*this_).m_Device));
            (*this_).m_RootHubTarget = WdfDeviceGetIoTarget((*this_).m_Device);
            (*this_).m_MaxPortPower = HUB_ROOT_MAX_PORT_POWER;
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn ProbeParentCapabilities(&mut self) {
        let this_: *mut Self = self;
        let mut Handle: USBD_HANDLE = core::ptr::null_mut();
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        Status = USBD_CreateHandle(
            WdfDeviceWdmGetDeviceObject((*this_).m_Device),
            WdfIoTargetWdmGetTargetDeviceObject(WdfDeviceGetIoTarget((*this_).m_Device)),
            USBD_CLIENT_CONTRACT_VERSION_602,
            HUB_TAG_HUB,
            core::ptr::addr_of_mut!(Handle),
        );
        if NT_SUCCESS!(Status) {
            if !NT_SUCCESS!(USBD_QueryUsbCapability(
                Handle,
                core::ptr::addr_of!(GUID_USB_CAPABILITY_HIGH_BANDWIDTH_ISOCH),
                core::mem::size_of::<ULONG>() as ULONG,
                core::ptr::addr_of_mut!((*this_).m_SspIsochBurstCount) as PUCHAR,
                core::ptr::null_mut(),
            )) {
                (*this_).m_SspIsochBurstCount = 0;
            }

            Status = USBD_QueryUsbCapability(
                Handle,
                core::ptr::addr_of!(GUID_USB_CAPABILITY_SELECTIVE_SUSPEND),
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            USBD_CloseHandle(Handle);
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Hub %p parent stack has no selective suspend 0x%lx\n",
                (*this_).m_Device,
                Status
            );
            (*this_).SetFlag(HubFlag_ParentNoSelectiveSuspend);
        }
    }
    pub unsafe fn ConfigureIdle(&mut self) {
        let this_: *mut Self = self;
        let mut Wake: WDF_DEVICE_POWER_POLICY_WAKE_SETTINGS = core::mem::zeroed();
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        (*this_).m_IdleTimeout = HUB_DEFAULT_IDLE_TIMEOUT;

        if (*this_).HasFlag(HubFlag_ParentNoSelectiveSuspend) == 0 && (*this_).m_Parent.ParentCanWake != 0
        {
            Status = (*this_).AssignIdleSettings(
                if (*this_).IsRootHub() != 0 {
                    2 // SystemManagedIdleTimeoutWithHint
                } else {
                    0 // DriverManagedIdleTimeout
                },
            );
            if NT_SUCCESS!(Status) {
                (*this_).SetFlag(HubFlag_S0IdleConfigured);

                if HubDriver.RegisterPowerSetting.is_some()
                    && !NT_SUCCESS!((HubDriver.RegisterPowerSetting.unwrap_unchecked())(
                        WdfDeviceWdmGetDeviceObject((*this_).m_Device),
                        core::ptr::addr_of!(GUID_HUB_IDLE_TIMEOUT_SETTING),
                        Some(HubFdo::PowerSettingChanged),
                        this_ as PVOID,
                        core::ptr::addr_of_mut!((*this_).m_IdleTimeoutSetting),
                    ))
                {
                    DPRINT1!(
                        "Hub %p idle timeout setting registration failed\n",
                        (*this_).m_Device
                    );
                    (*this_).m_IdleTimeoutSetting = core::ptr::null_mut();
                }
            } else {
                DPRINT1!(
                    "Hub %p cannot idle, 0x%lx\n",
                    (*this_).m_Device,
                    Status
                );
            }
        }

        (*this_).m_PowerState = WdfPowerDeviceD3Final as _; // C name; was 5

        WDF_DEVICE_POWER_POLICY_WAKE_SETTINGS_INIT(core::ptr::addr_of_mut!(Wake));
        Wake.ArmForWakeIfChildrenAreArmedForWake = TRUE;
        Wake.IndicateChildWakeOnParentWake = TRUE;
        Wake.Enabled = WdfFalse as _; // C name; was 0
        Wake.UserControlOfWakeSettings = WakeDoNotAllowUserControl as _; // C name; was 0

        Status = WdfDeviceAssignSxWakeSettings((*this_).m_Device, core::ptr::addr_of_mut!(Wake));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Hub %p Sx wake settings failed 0x%lx\n",
                (*this_).m_Device,
                Status
            );
        }
    }
    pub unsafe fn CreateQueue(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Config: WDF_IO_QUEUE_CONFIG = core::mem::zeroed();
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();

        PAGED_CODE!();

        /* Most requests return cached data; the ones that need D0 go through a machine */
        WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE(core::ptr::addr_of_mut!(Config), WdfIoQueueDispatchSequential);
        (*core::ptr::addr_of_mut!(Config)).PowerManaged = WdfFalse;
        (*core::ptr::addr_of_mut!(Config)).EvtIoDeviceControl = Some(HubEvtIoDeviceControl);
        (*core::ptr::addr_of_mut!(Config)).EvtIoInternalDeviceControl = Some(HubEvtIoInternalDeviceControl);

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubQueueContext);
        (*core::ptr::addr_of_mut!(Attributes)).ExecutionLevel = WdfExecutionLevelPassive;

        return WdfIoQueueCreate(
            (*this_).m_Device,
            core::ptr::addr_of_mut!(Config),
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::null_mut(),
        );
    }
    pub unsafe fn InitializeMachine(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let Target: WDFIOTARGET = WdfDeviceGetIoTarget((*this_).m_Device);
        let Kind: HubKind;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        Status = (*this_).m_Control.Create(((*this_).m_Device).cast(), Target);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p control transfer setup failed 0x%lx\n", (*this_).m_Device, Status);
            return Status;
        }

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = ((*this_).m_Device).cast();

        Status = WdfRequestCreate(core::ptr::addr_of_mut!(Attributes), Target, core::ptr::addr_of_mut!((*this_).m_Interrupt.Request));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p interrupt request create failed 0x%lx\n", (*this_).m_Device, Status);
            return Status;
        }

        KeInitializeEvent(core::ptr::addr_of_mut!((*this_).m_PnpEvent), _EVENT_TYPE_NotificationEvent, FALSE);

        if (*this_).IsRootHub() != 0 {
            Kind = HubKind_Root;
        } else if (*this_).m_Parent.HubSpeed == UsbHighSpeed || (*this_).m_Parent.HubSpeed == UsbFullSpeed {
            Kind = HubKind_Usb20;
        } else if (*this_).m_Parent.HubSpeed == UsbSuperSpeed {
            Kind = HubKind_Usb30;
        } else {
            // A low speed hub cannot exist
            DPRINT1!("Hub %p has unsupported speed %lu\n", (*this_).m_Device, (*this_).m_Parent.HubSpeed as ULONG);
            return STATUS_NOT_SUPPORTED;
        }

        (*this_).m_Timer.Initialize(Some(HubFdo::TimerFired), (this_).cast());

        (*this_).m_WorkItem = (*this_).AllocateWorkItem();
        if (*this_).m_WorkItem.is_null() {
            DPRINT1!("Hub %p work item allocation failed\n", (*this_).m_Device);
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        (*this_).m_Machine.Initialize(this_, Kind);
        return STATUS_SUCCESS;
    }
    pub unsafe fn AssignIdleSettings(&mut self, TimeoutType: WDF_POWER_POLICY_IDLE_TIMEOUT_TYPE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Settings: WDF_DEVICE_POWER_POLICY_IDLE_SETTINGS = core::mem::zeroed();

        PAGED_CODE!();

        WDF_DEVICE_POWER_POLICY_IDLE_SETTINGS_INIT(core::ptr::addr_of_mut!(Settings), IdleCanWakeFromS0);
        Settings.IdleTimeout = (*this_).m_IdleTimeout;
        Settings.UserControlOfIdleSettings = IdleAllowUserControl;
        Settings.Enabled = WdfUseDefault;
        Settings.DxState = PowerDeviceD2;
        Settings.IdleTimeoutType = TimeoutType;

        return WdfDeviceAssignS0IdleSettings((*this_).m_Device, core::ptr::addr_of_mut!(Settings));
    }
    pub unsafe extern "system" fn TimerFired(Context: PVOID) {
        (*(Context as *mut HubFdo)).Post(HubEvent_TimerFired);
    }
    pub unsafe extern "system" fn EvtPrepareHardware(Device: WDFDEVICE, ResourcesRaw: WDFCMRESLIST, ResourcesTranslated: WDFCMRESLIST) -> NTSTATUS {
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);
        let mut Name: _UNICODE_STRING = core::mem::zeroed();
        let mut Status: NTSTATUS = 0;

        UNREFERENCED_PARAMETER!(ResourcesRaw);
        UNREFERENCED_PARAMETER!(ResourcesTranslated);

        PAGED_CODE!();

        DPRINT!("Hub %p prepare hardware, root %u\n", Device, (*Hub).IsRootHub());

        HubReadHubRegistryValues(Hub);
        HubReadUsb4HostName(Hub);
        HubFdoApplyTunnelLpmRule(Hub);

        'Exit: {
            Status = (*Hub).PostAndWait(HubEvent_PrepareHardware, b"PrepareHardware\0".as_ptr() as *const i8);
            if !NT_SUCCESS!(Status) {
                break 'Exit;
            }

            if (*Hub).HasFlag(HubFlag_DisableSuperSpeed) != 0 {
                Status = IoSetDevicePropertyData(
                    (*Hub).m_WdmPdo,
                    core::ptr::addr_of!(DEVPKEY_Device_DeviceDesc),
                    LOCALE_NEUTRAL,
                    PLUGPLAY_PROPERTY_PERSISTENT,
                    DEVPROP_TYPE_STRING,
                    core::mem::size_of_val(&HubNonFunctionalDescription) as ULONG,
                    (HubNonFunctionalDescription).as_ptr() as PVOID,
                );
                if !NT_SUCCESS!(Status) {
                    DPRINT1!("Hub %p description update failed 0x%lx\n", Device, Status);
                }
            }

            RtlZeroMemory!(core::ptr::addr_of_mut!(Name) as PVOID, core::mem::size_of::<_UNICODE_STRING>());
            (((*Hub).m_Parent.QueryHubLinkName).unwrap_unchecked())((*Hub).m_Parent.Header.Context, core::ptr::addr_of_mut!(Name));
            if Name.Length == 0 {
                DPRINT1!("Hub %p has no symbolic link name\n", Device);
                Status = STATUS_UNSUCCESSFUL;
                break 'Exit;
            }

            /* Twice the length is allocated */
            (*Hub).m_SymbolicLinkName.Buffer = ExAllocatePoolWithTag(NonPagedPool, (Name.Length as SIZE_T) * 2, HUB_TAG_HUB) as PWCH;
            if (*Hub).m_SymbolicLinkName.Buffer.is_null() {
                DPRINT1!("Hub %p symbolic link name allocation failed\n", Device);
                Status = STATUS_INSUFFICIENT_RESOURCES;
                break 'Exit;
            }

            (*Hub).m_SymbolicLinkName.MaximumLength = Name.Length;
            RtlCopyUnicodeString(core::ptr::addr_of_mut!((*Hub).m_SymbolicLinkName), core::ptr::addr_of_mut!(Name));

            Status = HubAcpiReadPortAttributes(Hub);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Hub %p ACPI port walk failed 0x%lx\n", Device, Status);
                break 'Exit;
            }

            HubConnectorMapPorts(Hub);
            HubUsb4MapDvsecHosts(Hub);

            Status = HubUsb4AssignPortMappings(Hub);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Hub %p USB4 port mapping property failed 0x%lx\n", Device, Status);
            }

            HubWmiRegister(Hub);

            if (((*Hub).m_Stack.StreamsSupported).unwrap_unchecked())((*Hub).UsbDevice()) != 0 {
                (*Hub).m_StreamsSupported = TRUE;
            }

            HubDromReportFirmwareUpdateDevice(Hub);

            Status = STATUS_SUCCESS;
        }

        {
            let Guard: HubWaitLockGuard = HubWaitLockGuard__make_0(HubDriver.HubListLock);

            InsertTailList(core::ptr::addr_of_mut!(HubDriver.HubList), core::ptr::addr_of_mut!((*Hub).m_HubListEntry));
            (*Hub).m_OnHubList = TRUE;
        }

        DPRINT!("Hub %p prepare hardware done 0x%lx, flags 0x%lx\n", Device, Status, (*Hub).m_Flags as ULONG);

        return Status;
    }
    pub unsafe extern "system" fn EvtReleaseHardware(Device: WDFDEVICE, ResourcesTranslated: WDFCMRESLIST) -> NTSTATUS {
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);
        let mut StopIdle: UCXHUB_STOP_IDLE_CONTEXT = core::mem::zeroed();
        let mut Status: NTSTATUS = 0;

        UNREFERENCED_PARAMETER!(ResourcesTranslated);

        PAGED_CODE!();

        DPRINT!(b"Hub %p release hardware\n\0".as_ptr() as PCSTR, Device);

        (*Hub).ClearFlag(HubFlag_PowerReferenceAllowed);
        HubConnectorUnmapPorts(Hub);
        HubUsb4UnregisterNotification(Hub);

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(StopIdle) as *mut core::ffi::c_void,
            core::mem::size_of::<UCXHUB_STOP_IDLE_CONTEXT>(),
        );
        ((*Hub).m_Stack.BlockControllerIdle.unwrap_unchecked())((*Hub).UsbDevice(), core::ptr::addr_of_mut!(StopIdle));

        Status = (*Hub).PostAndWait(HubEvent_ReleaseHardware, b"ReleaseHardware\0".as_ptr() as PCSTR);

        ((*Hub).m_Stack.AllowControllerIdle.unwrap_unchecked())((*Hub).UsbDevice(), core::ptr::addr_of_mut!(StopIdle));

        {
            let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0(HubDriver.HubListLock);

            if (*Hub).m_OnHubList != 0 {
                RemoveEntryList(core::ptr::addr_of_mut!((*Hub).m_HubListEntry));
                InitializeListHead(core::ptr::addr_of_mut!((*Hub).m_HubListEntry));
                (*Hub).m_OnHubList = FALSE;
            }
        }

        if !(*Hub).m_SymbolicLinkName.Buffer.is_null() {
            ExFreePoolWithTag(
                (*Hub).m_SymbolicLinkName.Buffer as *mut core::ffi::c_void,
                HUB_TAG_HUB,
            );
            RtlZeroMemory!(
                core::ptr::addr_of_mut!((*Hub).m_SymbolicLinkName) as *mut core::ffi::c_void,
                core::mem::size_of::<_UNICODE_STRING>(),
            );
        }

        return Status;
    }
    pub unsafe extern "system" fn EvtD0Entry(Device: WDFDEVICE, PreviousState: WDF_POWER_DEVICE_STATE) -> NTSTATUS {
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);
        let Action: POWER_ACTION = WdfDeviceGetSystemPowerAction(Device);

        UNREFERENCED_PARAMETER!(PreviousState);

        (*Hub).m_PowerState = WdfPowerDeviceD0;
        (*Hub).SetFlag(HubFlag_PowerReferenceAllowed);
        HubUsb4RegisterNotification(Hub);

        if (*Hub).m_SelectiveSuspendSetting.is_null()
            && (((*Hub).HasFlag(HubFlag_S0IdleConfigured)) != 0)
            && HubDriver.RegisterPowerSetting.is_some()
            && !NT_SUCCESS!(HubDriver.RegisterPowerSetting.unwrap_unchecked()(
                WdfDeviceWdmGetDeviceObject(Device),
                &GUID_HUB_SELECTIVE_SUSPEND_POLICY as *const _,
                Some(HubFdo::PowerSettingChanged),
                Hub as PVOID,
                core::ptr::addr_of_mut!((*Hub).m_SelectiveSuspendSetting),
            ))
        {
            DPRINT1!("Hub %p selective suspend setting registration failed\n", Device);
            (*Hub).m_SelectiveSuspendSetting = core::ptr::null_mut();
        }

        DPRINT!("Hub %p D0 entry from state %d, action %d\n",
               Device, PreviousState as i32, Action as i32);

        match Action {
            PowerActionSleep | PowerActionHibernate | PowerActionShutdown | PowerActionShutdownReset | PowerActionShutdownOff => {
                return (*Hub).PostAndWait(HubEvent_D0EntryFromSx, b"D0EntryFromSx\0".as_ptr() as PCSTR);
            }

            PowerActionNone => {
                return (*Hub).PostAndWait(HubEvent_D0Entry, b"D0Entry\0".as_ptr() as PCSTR);
            }

            _ => {
                DPRINT1!("Hub %p D0 entry with unexpected power action %d\n", Device, Action as i32);
                NT_ASSERT!(FALSE);
                return STATUS_SUCCESS;
            }
        }
    }
    pub unsafe extern "system" fn EvtD0Exit(Device: WDFDEVICE, TargetState: WDF_POWER_DEVICE_STATE) -> NTSTATUS {
        const WdfPowerDeviceD3Final: WDF_POWER_DEVICE_STATE = 5; // WdfPowerDeviceD3Final
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);
        let Action: POWER_ACTION = WdfDeviceGetSystemPowerAction(Device);

        (*Hub).m_PowerState = TargetState;
        (*Hub).ClearFlag(HubFlag_PowerReferenceAllowed);

        DPRINT!("Hub %p D0 exit to state %d, action %d\n",
               Device, TargetState as i32, Action as i32);

        match Action {
            PowerActionSleep |
            PowerActionHibernate |
            PowerActionShutdown |
            PowerActionShutdownReset |
            PowerActionShutdownOff => {
                return (*Hub).PostAndWait(HubEvent_D0Exit, b"D0Exit\0".as_ptr() as PCSTR);
            }
            PowerActionNone => {
                if TargetState == WdfPowerDeviceD3Final {
                    return (*Hub).PostAndWait(HubEvent_D0ExitFinal, b"D0ExitFinal\0".as_ptr() as PCSTR);
                }
                return (*Hub).PostAndWait(HubEvent_D0Exit, b"D0Exit\0".as_ptr() as PCSTR);
            }
            _ => {
                DPRINT1!("Hub %p D0 exit with unexpected power action %d\n", Device, Action as i32);
                return STATUS_SUCCESS;
            }
        }
    }
    pub unsafe extern "system" fn EvtSurpriseRemoval(Device: WDFDEVICE) {
        DPRINT!("Hub %p surprise removed\n", Device);
        let fdo = HubFdo::FromDevice(Device);
        (*fdo).QueueSurpriseRemovalToPorts();
    }
    pub unsafe extern "system" fn EvtUsageNotification(Device: WDFDEVICE, NotificationType: WDF_SPECIAL_FILE_TYPE, IsInNotificationPath: BOOLEAN) {
        static mut CodeLocked: BOOLEAN = FALSE;
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);
        let mut Wake: WDF_DEVICE_POWER_POLICY_WAKE_SETTINGS = core::mem::zeroed();
        let Status: NTSTATUS;

        PAGED_CODE!();

        if IsInNotificationPath == 0 {
            return;
        }

        DPRINT!("Hub %p in special file path %d\n", Device, NotificationType as i32);

        match NotificationType {
            1 /* WdfSpecialFilePaging */ | 4 /* WdfSpecialFileBoot */ => {
                (*Hub).SetFlag(HubFlag_InBootOrPagingPath);

                WDF_DEVICE_POWER_POLICY_WAKE_SETTINGS_INIT(core::ptr::addr_of_mut!(Wake));
                Wake.ArmForWakeIfChildrenAreArmedForWake = TRUE;
                Wake.IndicateChildWakeOnParentWake = TRUE;
                Wake.Enabled = 1; /* WdfTrue */
                Wake.UserControlOfWakeSettings = 0; /* WakeDoNotAllowUserControl */
                Status = WdfDeviceAssignSxWakeSettings(Device, core::ptr::addr_of_mut!(Wake));
                if !NT_SUCCESS!(Status) {
                    DPRINT1!("Hub %p boot path Sx wake settings failed 0x%lx\n", Device, Status);
                }

                /* Fall through */
                if (*Hub).m_NeedsForwardProgress != 0 {
                    return;
                }

                (*Hub).m_NeedsForwardProgress = TRUE;
                HubRequestReservedIo(Hub);

                /* Never unlocked */
                if (*Hub).IsRootHub() != 0 && CodeLocked == 0 {
                    CodeLocked = TRUE;
                    MmLockPagableCodeSection!(HubFdo::EvtUsageNotification as usize as PVOID);
                }
            }
            2 /* WdfSpecialFileHibernation */ => {
                if (*Hub).m_NeedsForwardProgress != 0 {
                    return;
                }

                (*Hub).m_NeedsForwardProgress = TRUE;
                HubRequestReservedIo(Hub);

                /* Never unlocked */
                if (*Hub).IsRootHub() != 0 && CodeLocked == 0 {
                    CodeLocked = TRUE;
                    MmLockPagableCodeSection!(HubFdo::EvtUsageNotification as usize as PVOID);
                }
            }
            _ => {}
        }
    }
    pub unsafe extern "system" fn EvtArmWakeFromS0(Device: WDFDEVICE) -> NTSTATUS {
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);

        (*Hub).SetFlag(HubFlag_ArmedForWake);
        (*Hub).SetFlag(HubFlag_WaitWakeQueued);
        return STATUS_SUCCESS;
    }
    pub unsafe extern "system" fn EvtDisarmWakeFromS0(Device: WDFDEVICE) {
        let Hub: *mut HubFdo = HubFdo::FromDevice(Device);

        (*Hub).ClearFlag(HubFlag_ArmedForWake);
        (*Hub).ClearFlag(HubFlag_WaitWakeQueued);
    }
    pub unsafe extern "system" fn EvtArmWakeFromSx(Device: WDFDEVICE) -> NTSTATUS {
        (*HubFdo::FromDevice(Device)).SetFlag(HubFlag_WaitWakeQueued);
        return STATUS_SUCCESS;
    }
    pub unsafe extern "system" fn EvtDisarmWakeFromSx(Device: WDFDEVICE) {
        (*HubFdo::FromDevice(Device)).ClearFlag(HubFlag_WaitWakeQueued);
    }
    pub unsafe extern "system" fn EvtCleanup(Object: WDFOBJECT) {
        let Hub: *mut HubFdo = HubGetFdoContext(Object);
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        DPRINT!(b"Hub %p cleanup\n\0".as_ptr() as *const i8, Object);

        HubUsb4UnregisterNotification(Hub);
        HubUsb4CloseAllHosts(Hub);

        if !(*Hub).m_IdleTimeoutSetting.is_null() {
            Status = ((HubDriver.UnregisterPowerSetting).unwrap_unchecked())((*Hub).m_IdleTimeoutSetting);
            if !NT_SUCCESS!(Status) {
                DPRINT1!(
                    b"Hub %p idle timeout setting unregister failed 0x%lx\n\0".as_ptr() as *const i8,
                    Object,
                    Status,
                );
            }
            (*Hub).m_IdleTimeoutSetting = core::ptr::null_mut();
        }

        if !(*Hub).m_SelectiveSuspendSetting.is_null() {
            Status = ((HubDriver.UnregisterPowerSetting).unwrap_unchecked())((*Hub).m_SelectiveSuspendSetting);
            if !NT_SUCCESS!(Status) {
                DPRINT1!(
                    b"Hub %p selective suspend setting unregister failed 0x%lx\n\0".as_ptr() as *const i8,
                    Object,
                    Status,
                );
            }
            (*Hub).m_SelectiveSuspendSetting = core::ptr::null_mut();
        }

        if (*Hub).HasFlag(HubFlag_Initialized) != 0 {
            (*Hub).PostAndWait(HubEvent_DeviceCleanup, b"DeviceCleanup\0".as_ptr() as PCSTR);
        }

        (*Hub).FlushAndDeleteWorkItem(core::ptr::addr_of_mut!((*Hub).m_WorkItem));

        if !(*Hub).m_ConfigDescriptor.is_null() {
            ExFreePoolWithTag(((*Hub).m_ConfigDescriptor).cast(), HUB_TAG_HUB);
            (*Hub).m_ConfigDescriptor = core::ptr::null_mut();
        }

        if (*Hub).m_HubNumber != 0 {
            HubReleaseHubNumber((*Hub).m_HubNumber);
            (*Hub).m_HubNumber = 0;
        }
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        let Hub: *mut HubFdo = HubGetFdoContext(Object);

        if (((*Hub).HasFlag(HubFlag_Initialized)) == 0) {
            return;
        }

        (*Hub).m_Timer.Cancel();
        KeFlushQueuedDpcs();
    }
    pub unsafe extern "system" fn EvtShutdown(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
        HubUxdShutdownCleanup(HubFdo::FromDevice(Device));

        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return STATUS_SUCCESS;
    }
    pub unsafe extern "system" fn PowerSettingChanged(SettingGuid: LPCGUID, Value: PVOID, ValueLength: ULONG, Context: PVOID) -> NTSTATUS {
        let Hub: *mut HubFdo = Context as *mut HubFdo;
        let mut Setting: ULONG;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        if (*Hub).HasFlag(HubFlag_S0IdleConfigured) == 0 {
            DPRINT1!("Hub %p power setting change without idle support\n", (*Hub).m_Device);
            return STATUS_INVALID_PARAMETER;
        }

        if IsEqualGUID!(&(*SettingGuid), &(GUID_HUB_SELECTIVE_SUSPEND_POLICY)) != false {
            if ValueLength < core::mem::size_of::<ULONG>() as ULONG || *(Value as PULONG) > 1 {
                DPRINT1!("Hub %p bad selective suspend setting, length %lu\n", (*Hub).m_Device, ValueLength);
                return STATUS_INVALID_PARAMETER;
            }

            if *(Value as PULONG) == 1 {
                if (*Hub).HasFlag(HubFlag_GlobalPowerReference) != 0 {
                    DPRINT!("Hub %p selective suspend on, dropping power reference\n", (*Hub).m_Device);
                    WdfDeviceResumeIdle((*Hub).m_Device);
                    (*Hub).ClearFlag(HubFlag_GlobalPowerReference);
                }
            } else if (*Hub).HasFlag(HubFlag_GlobalPowerReference) == 0 {
                DPRINT!("Hub %p selective suspend off, taking power reference\n", (*Hub).m_Device);

                Status = WdfDeviceStopIdle((*Hub).m_Device, FALSE);
                if NT_SUCCESS!(Status) {
                    (*Hub).SetFlag(HubFlag_GlobalPowerReference);
                } else {
                    DPRINT1!("Hub %p stop idle failed 0x%lx\n", (*Hub).m_Device, Status);
                }
            }

            return STATUS_SUCCESS;
        }

        if IsEqualGUID!(&(*SettingGuid), &(GUID_HUB_IDLE_TIMEOUT_SETTING)) != false {
            if ValueLength < core::mem::size_of::<ULONG>() as ULONG {
                DPRINT1!("Hub %p bad idle timeout setting, length %lu\n", (*Hub).m_Device, ValueLength);
                return STATUS_INVALID_PARAMETER;
            }

            Setting = *(Value as PULONG);
            if Setting == (*Hub).m_IdleTimeout {
                return STATUS_SUCCESS;
            }

            DPRINT!("Hub %p idle timeout now %lu ms\n", (*Hub).m_Device, Setting);

            (*Hub).m_IdleTimeout = Setting;
            Status = (*Hub).AssignIdleSettings(DriverManagedIdleTimeout);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Hub %p idle timeout update failed 0x%lx\n", (*Hub).m_Device, Status);
            }

            return STATUS_SUCCESS;
        }

        DPRINT1!("Hub %p unknown power setting\n", (*Hub).m_Device);
        return STATUS_INVALID_PARAMETER;
    }
    pub unsafe extern "system" fn MachineWorkItem(DeviceObject: PDEVICE_OBJECT, Context: PVOID, WorkItem: PUCXHUB_WORKITEM) {
        UNREFERENCED_PARAMETER!(DeviceObject);
        UNREFERENCED_PARAMETER!(WorkItem);

        (*(Context as *mut HubFdo)).m_Machine.__base0.SmContinueOnPassive();
    }
}
