use crate::usbhub3::childpdo_cpp_h::HubNtStatusToUsbd;
use crate::prelude::*;
use ntkrnl_sys::ddk::{PDEVICE_OBJECT};
use core::ffi::c_void;






































unsafe extern "system" fn HubChildSetPayloadHeader(Child: *mut HubChild, Size: ULONG) {
    let Header: *mut USBDEVICE_MGMT_HEADER =
        core::ptr::addr_of_mut!((*(*Child).m_UcxPayload).Header);

    (*Header).Size = Size;
    (*Header).Hub = (*(*Child).m_Hub).UsbDevice();
    (*Header).UsbDevice = (*Child).m_UsbDevice;
}
unsafe extern "system" fn HubChildNewPayload(Child: *mut HubChild, Size: ULONG) -> *mut HubUcxPayload {
    RtlZeroMemory!((*Child).m_UcxPayload as *mut core::ffi::c_void, core::mem::size_of::<HubUcxPayload>());
    HubChildSetPayloadHeader(Child, Size);
    return (*Child).m_UcxPayload;
}

unsafe extern "system" fn HubChildStartBandwidthTimer(this_: *mut HubChild) {
    WdfTimerStart((*this_).m_BandwidthRetryTimer, WDF_REL_TIMEOUT_IN_MS((BANDWIDTH_RETRY_DELAY_MS as _)));
}

unsafe extern "system" fn HubChildStopBandwidthTimer(Child: *mut HubChild) {
    WdfTimerStop((*Child).m_BandwidthRetryTimer, FALSE);
}
unsafe extern "system" fn HubChildFailStatus(
    Child: *mut HubChild,
    NtStatus: NTSTATUS,
    UsbdStatus: USBD_STATUS,
) {
    (*Child).m_LastNtStatus = NtStatus;
    (*Child).m_LastUsbdStatus = UsbdStatus;
}

unsafe extern "system" fn HubChildKeepUnchanged(Child: *mut HubChild, Endpoints: *mut UCXENDPOINT, Count: ULONG) {
    let mut Index: ULONG;
    Index = 0;
    while Index < Count {
        if (*Child).m_UnchangedCount >= (*Child).m_EndpointArrayCapacity {
            break;
        }
        let UnchangedIdx: usize = (*Child).m_UnchangedCount as usize;
        (*Child).m_UnchangedCount += 1;
        *(*Child).m_EndpointsUnchanged.add(UnchangedIdx) = *Endpoints.add(Index as usize);
        Index += 1;
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubConfigMovePipes(Config: *mut HubConfiguration, From: PipeState, To: PipeState) {
    let mut Entry: PLIST_ENTRY;
    let mut Interface: *mut HubInterface;
    let mut Index: ULONG;

    if Config.is_null() {
        return;
    }

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
        Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;

        Index = 0;
        while Index < (*Interface).PipeCount {
            let Pipe = (*Interface).Pipes.as_mut_ptr().add(Index as usize);
            if (*Pipe).State == From {
                (*Pipe).State = To;
            }
            Index += 1;
        }

        Entry = (*Entry).Flink;
    }
}
unsafe extern "system" fn HubInterfaceSetPipes(Interface: *mut HubInterface, To: PipeState) {
    let mut Index: ULONG = 0;

    while Index < (*Interface).PipeCount {
        (*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)).State = To;
        Index += 1;
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubChildSubmitUcxIoctl(Child: *mut HubChild, IoControlCode: ULONG) -> NTSTATUS {
    let Target: WDFIOTARGET = (*(*Child).m_Hub).m_RootHubTarget;
    let Request: WDFREQUEST = (*Child).m_UcxRequest;
    let mut Reuse: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
    let mut Status: NTSTATUS;

    WDF_REQUEST_REUSE_PARAMS_INIT(&mut Reuse, WDF_REQUEST_REUSE_NO_FLAGS, STATUS_SUCCESS);
    Status = WdfRequestReuse(Request, &mut Reuse);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Device %p UCX request reuse failed 0x%lx\n", Child, Status);
    }

    (*Child).m_UcxIoctl = IoControlCode;

    /* The request was made on the local target; that stack is at least as deep */
    Status = WdfIoTargetFormatRequestForInternalIoctlOthers(
        Target,
        Request,
        IoControlCode,
        (*Child).m_UcxPayloadMemory,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if NT_SUCCESS!(Status) {
        WdfRequestSetCompletionRoutine(Request, Some(HubChildUcxIoctlComplete), (Child).cast());

        if WdfRequestSend(Request, Target, core::ptr::null_mut()) != 0 {
            return STATUS_SUCCESS;
        }

        Status = WdfRequestGetStatus(Request);
    }

    DPRINT1!("Device %p UCX request 0x%lx not sent 0x%lx\n", Child, IoControlCode, Status);
    HubChildFailStatus(Child, Status, HubNtStatusToUsbd(Status));
    (*Child).Post(DsmEvent_ControllerIoctlFailed);
    return Status;
}
unsafe extern "system" fn HubChildEnableDone(Child: *mut HubChild, Status: NTSTATUS) -> NTSTATUS {
    let Enable: *mut USBDEVICE_ENABLE = core::ptr::addr_of_mut!((*(*Child).m_UcxPayload).Enable);

    if (*Enable).FailureFlags.InsufficientHardwareResourcesForDefaultEndpoint() != 0 ||
        (*Enable).FailureFlags.InsufficientHardwareResourcesForDevice() != 0
    {
        DPRINT!("Device {:p} enable ran out of controller resources\n", Child);
        (*Child).m_LastUsbdStatus = USBD_STATUS_NO_BANDWIDTH;
        HubChildStartBandwidthTimer(Child);
        return STATUS_UNSUCCESSFUL;
    }

    if NT_SUCCESS!(Status) != false
    {
        HubChildStopBandwidthTimer(Child);
        return Status;
    }

    /* A generic failure is reported as out of resources */
    if Status == STATUS_UNSUCCESSFUL
    {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    return Status;
}
unsafe extern "system" fn HubChildConfigureDone(Child: *mut HubChild, Status: *mut NTSTATUS) -> BOOLEAN {
    let Configure: PENDPOINTS_CONFIGURE = core::ptr::addr_of_mut!((*(*Child).m_UcxPayload).Configure);
    let mut Failed: BOOLEAN;

    HubConfigMovePipes((*Child).m_CurrentConfig, PipeState_PendingDisable, PipeState_Disabled);
    HubConfigMovePipes((*Child).m_OldConfig, PipeState_PendingDisable, PipeState_Disabled);
    if (*Child).m_OldInterface != core::ptr::null_mut() {
        HubInterfaceSetPipes((*Child).m_OldInterface, PipeState_Disabled);
    }

    if (*Configure).ExitLatencyDelta != 0 {
        /* The ELD exit latency is cleared either way */
        if (*Configure).FailureFlags.MaxExitLatencyTooLarge() != 0 {
            DPRINT1!("Device %p exit latency delta %lu rejected, effective latency %u\n",
                    Child, (*Configure).ExitLatencyDelta, (*Child).m_EffectiveExitLatency as core::ffi::c_uint);
            (*Child).m_MaxExitLatencyFromEld = 0;
        } else if NT_SUCCESS!(*Status) {
            (*Child).m_MaxExitLatencyFromEld = ((*Child).m_EffectiveExitLatency + ((*Configure).ExitLatencyDelta) as u16) as _;
            DPRINT!("Device %p max exit latency from delta is %lu\n", Child, (*Child).m_MaxExitLatencyFromEld);
        } else {
            (*Child).m_MaxExitLatencyFromEld = 0;
        }
    }

    Failed = (((*Configure).FailureFlags.InsufficientBandwidth() != 0)
        || ((*Configure).FailureFlags.InsufficientHardwareResourcesForEndpoints() != 0)
        || ((*Configure).FailureFlags.MaxExitLatencyTooLarge() != 0)) as BOOLEAN;

    if Failed != 0 {
        DPRINT!("Device %p endpoint configure ran out of bandwidth or resources\n", Child);
        (*Child).m_LastUsbdStatus = USBD_STATUS_NO_BANDWIDTH;
        *Status = STATUS_UNSUCCESSFUL;

        /* Older controllers report a latency problem as a resource problem; retry without U1 and U2 */
        if (*Child).m_EffectiveExitLatency != 0 {
            DPRINT1!("Device %p endpoint configure failed at exit latency %u, retrying without U1 and U2\n",
                    Child, (*Child).m_EffectiveExitLatency as core::ffi::c_uint);
            HubChildKeepUnchanged(Child, (*Child).m_EndpointsToDisable, (*Child).m_DisableCount);
            (*Child).m_DisableCount = 0;

            /* The USBD code goes into the NT status here */
            (*Child).m_LastNtStatus = HubNtStatusToUsbd(STATUS_UNSUCCESSFUL) as NTSTATUS;
            (*Child).Post(DsmEvent_ControllerExitLatencyTooLarge);
            return FALSE;
        }

        HubChildStartBandwidthTimer(Child);
    }

    if (InterlockedAnd(core::ptr::addr_of_mut!((*Child).m_StateFlags), !(ChildState_AltSettingFiltered as LONG))
        & (ChildState_AltSettingFiltered as LONG)) != 0
    {
        DPRINT1!("Device %p select failed by the alternate setting filter\n", Child);
        (*Child).m_LastUsbdStatus = USBD_STATUS_NO_BANDWIDTH;
        *Status = STATUS_UNSUCCESSFUL;
        HubChildStartBandwidthTimer(Child);
    } else if (*Child).m_EnableCount != 0 && NT_SUCCESS!(*Status) {
        HubChildStopBandwidthTimer(Child);
    } else if *Status == STATUS_UNSUCCESSFUL {
        *Status = STATUS_INSUFFICIENT_RESOURCES;
    }

    HubConfigMovePipes((*Child).m_CurrentConfig,
                       PipeState_PendingEnable,
                       if NT_SUCCESS!(*Status) { PipeState_Enabled } else { PipeState_Disabled });

    (*Child).m_DisableCount = 0;
    (*Child).m_EnableCount = 0;
    (*Child).m_UnchangedCount = 0;
    return TRUE;
}

unsafe extern "system" fn HubChildAddressDone(Child: *mut HubChild, Status: NTSTATUS) {
    let Flag: LONG = ChildState_LastSetAddressFailed as LONG;

    if NT_SUCCESS!(Status) {
        (*Child).m_Address = ((*(*Child).m_UcxPayload).Address.Address) as UCHAR;

        if (InterlockedAnd(core::ptr::addr_of_mut!((*Child).m_StateFlags), !Flag) & Flag) != 0 {
            DPRINT1!("Device %p SET_ADDRESS works again after an earlier failure\n", Child);
            InterlockedDecrement(core::ptr::addr_of_mut!(HubDriver.SuperSpeedDebounceVotes));
        }

        return;
    }

    (*Child).m_EnumMessageId = HUB_MSG_SET_ADDRESS_FAILED as ULONG;

    if ((*Child).m_Kind & (DSM_KIND_PORT30 as ULONG)) != 0
        && !((InterlockedOr(core::ptr::addr_of_mut!((*Child).m_StateFlags), Flag) & Flag) != 0)
    {
        DPRINT1!("Device %p SET_ADDRESS failed, SuperSpeed connects now get extra debounce time\n", Child);
        InterlockedIncrement(core::ptr::addr_of_mut!(HubDriver.SuperSpeedDebounceVotes));
    }
}
unsafe extern "system" fn HubChildTakeTunnelState(Child: *mut HubChild) {
    let Update: PUSBDEVICE_UPDATE = core::ptr::addr_of_mut!((*(*Child).m_UcxPayload).Update);
    let State: UCHAR;

    if (*Update).Flags.UpdateTunnelState() == 0 {
        return;
    }

    State = (*UcxHubUpdateTunnelAnswer(Update)).TunnelState;
    if State == (HUB_TUNNEL_STATE_NONE as UCHAR) {
        DPRINT1!("Device %p controller gave no USB4 tunnel state\n", Child);
        return;
    }

    DPRINT!("Device %p USB4 tunnel state %u\n", Child, State);
    (*Child).m_TunnelState = State as ULONG;
}

unsafe extern "system" fn HubChildUcxIoctlComplete(Request: WDFREQUEST, Target: WDFIOTARGET, Params: PWDF_REQUEST_COMPLETION_PARAMS, Context: WDFCONTEXT) {
    let Child: *mut HubChild = Context as *mut HubChild;
    let mut Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    match (*Child).m_UcxIoctl {
        IOCTL_UCXHUB_DEVICE_ENABLE => {
            Status = HubChildEnableDone(Child, Status);
        }

        IOCTL_UCXHUB_ENDPOINTS_CONFIGURE => {
            if HubChildConfigureDone(Child, core::ptr::addr_of_mut!(Status)) == 0 {
                return;
            }
        }

        IOCTL_UCXHUB_DEVICE_ADDRESS => {
            HubChildAddressDone(Child, Status);
        }

        IOCTL_UCXHUB_DEVICE_RESET => {
            HubConfigMovePipes((*Child).m_CurrentConfig, PipeState_PendingDisable, PipeState_Disabled);
        }

        IOCTL_UCXHUB_DEVICE_UPDATE => {
            /* Every successful update counts as taking the target latency, even ones without it */
            if NT_SUCCESS!(Status) {
                (*Child).m_EffectiveExitLatency = (*Child).m_TargetExitLatency;
                HubChildTakeTunnelState(Child);
            } else if (*(*Child).m_UcxPayload).Update.FailureFlags.MaxExitLatencyTooLarge() != 0 {
                DPRINT1!("Device %p exit latency %u too large for the controller 0x%lx\n",
                        Child, (*Child).m_TargetExitLatency as core::ffi::c_uint, Status);
                (*Child).Post(DsmEvent_ControllerExitLatencyTooLarge);
                return;
            }
        }

        _ => {}
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Device %p UCX request 0x%lx failed 0x%lx\n", Child, (*Child).m_UcxIoctl, Status);

        /* A USBD status left over from an earlier failure wins */
        (*Child).m_LastNtStatus = Status;
        if (*Child).m_LastUsbdStatus == 0 {
            (*Child).m_LastUsbdStatus = HubNtStatusToUsbd(Status);
        }
    }

    (*Child).Post(if NT_SUCCESS!(Status) { DsmEvent_ControllerIoctlDone } else { DsmEvent_ControllerIoctlFailed });
}
unsafe extern "system" fn HubChildReadUsb20Lpm(this_: *mut HubChild, Lpm: *mut HubUsb20Lpm) {
    let mut Bos: PUSB_BOS_DESCRIPTOR = (*this_).m_Bos;
    let mut Extension: PUSB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR = core::ptr::null_mut();
    let mut Common: PUSB_COMMON_DESCRIPTOR = core::ptr::null_mut();
    let mut Current: PUCHAR;
    let mut End: PUCHAR;
    let mut Baseline: UCHAR = 0;
    let mut Deep: UCHAR = 0;

    RtlZeroMemory!(
        Lpm as PVOID,
        core::mem::size_of::<HubUsb20Lpm>() as SIZE_T,
    );

    if Bos.is_null() {
        return;
    }

    Current = (Bos as PUCHAR).add((*Bos).bLength as usize);
    End = (Bos as PUCHAR).add((*Bos).wTotalLength as usize);

    'outer: loop {
        if !(Current.add(core::mem::size_of::<USB_COMMON_DESCRIPTOR>()) <= End) {
            break 'outer;
        }
        'body: {
            Common = Current as PUSB_COMMON_DESCRIPTOR;
            if (*Common).bLength == 0 {
                break 'outer;
            }

            Extension = Current as PUSB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR;

            if (*Common).bDescriptorType != (USB_DEVICE_CAPABILITY_DESCRIPTOR_TYPE as u8)
                || ((*Common).bLength as usize) < core::mem::size_of::<USB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR>()
                || Current.add(core::mem::size_of::<USB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR>()) > End
                || (*Extension).bDevCapabilityType != (USB_DEVICE_CAPABILITY_USB20_EXTENSION as u8)
                || (*Extension).bmAttributes.LPMCapable() == 0
            {
                break 'body;
            }

            Baseline = (*Extension).bmAttributes.BaselineBESL() as UCHAR;
            Deep = (*Extension).bmAttributes.DeepBESL() as UCHAR;

            (*Lpm).Capable = TRUE;
            if (*Extension).bmAttributes.BESLAndAlternateHIRDSupported() != 0 {
                (*Lpm).Besl = TRUE;
            }

            if (*Extension).bmAttributes.BaselineBESLValid() != 0 && Baseline != 0 {
                (*Lpm).BaselineValid = TRUE;
                (*Lpm).Baseline = Baseline;
            }

            /* A deep value not above a valid baseline is ignored */
            if (*Extension).bmAttributes.DeepBESLValid() != 0
                && Deep != 0
                && !((*Extension).bmAttributes.BaselineBESLValid() != 0 && Deep <= Baseline)
            {
                (*Lpm).DeepValid = TRUE;
                (*Lpm).Deep = Deep;
            }
        }
        Current = Current.add((*Common).bLength as usize);
    }
}
unsafe extern "system" fn HubChildComputeLpm20(this_: *mut HubChild, Update: PUSBDEVICE_UPDATE) -> BOOLEAN {
    let mut Result: HubLpm20Status;
    let mut Lpm: HubUsb20Lpm = HubUsb20Lpm__make_0();

    HubChildReadUsb20Lpm(this_, &mut Lpm);

    if (*this_).HasProperty(ChildProperty_IsHub) != 0 {
        Result = HubLpm20Status_DeviceIsHub;
    } else if (*this_).HasHack(ChildHack_DisableUsb20Lpm) != 0 {
        Result = HubLpm20Status_DeviceHack;
    } else if (*(*this_).m_Hub).HasFlag(HubFlag_DisableUsb20Lpm) != 0 {
        Result = HubLpm20Status_HubHack;
    } else if HubDriver.HasFlag(HubGlobal_EnableUsb20HardwareLpm) == 0 {
        Result = HubLpm20Status_GloballyDisabled;
    } else if Lpm.Capable == 0 {
        Result = HubLpm20Status_DeviceNotCapable;
    } else if Lpm.Besl == 0 {
        Result = HubLpm20Status_FirstGenerationDevice;
    } else if (*(*this_).m_Port).HasProperty(PortProperty_Usb20LpmCapable) == 0 {
        Result = HubLpm20Status_PortNotCapable;
    } else {
        Result = HubLpm20Status_Enabled;
    }

    if Result == HubLpm20Status_Enabled {
        (*Update).Flags.set_Update20HardwareLpmParameters((1) as _);
        (*Update).Usb20HardwareLpmParameters.set_HardwareLpmEnable((1) as _);
        (*Update).Usb20HardwareLpmParameters.set_L1Timeout((HubDriver.Usb20LpmTimeout) as _);
        (*Update).Usb20HardwareLpmParameters.set_RemoteWakeEnable((if (*this_).HasHack(ChildHack_DisableRemoteWakeForUsb20Lpm) != 0 { 0 } else { 1 }) as _);
        (*Update).Usb20HardwareLpmParameters.set_BestEffortServiceLatency((LPM20_DEFAULT_BESL) as _);
        (*Update).Usb20HardwareLpmParameters.set_BestEffortServiceLatencyDeep((0) as _);
        (*Update).Usb20HardwareLpmParameters.set_HostInitiatedResumeDurationMode((0) as _);

        if (*(*this_).m_Port).HasProperty(PortProperty_BeslCapable) != 0 {
            if Lpm.BaselineValid != 0 {
                (*Update).Usb20HardwareLpmParameters.set_BestEffortServiceLatency((Lpm.Baseline) as _);
            }

            if Lpm.DeepValid != 0 {
                (*Update).Usb20HardwareLpmParameters.set_BestEffortServiceLatencyDeep((Lpm.Deep) as _);
                (*Update).Usb20HardwareLpmParameters.set_HostInitiatedResumeDurationMode((1) as _);
            }
        }
    }

    /* Diagnostic only; the parameters still go out and UCX ignores them */
    (*this_).m_Lpm20Status = if ((*this_).m_Kind & DSM_KIND_SUPER_SPEED) != 0 {
        HubLpm20Status_RunningAtSuperSpeed as ULONG
    } else {
        Result as ULONG
    };
    DPRINT!("Device %p USB 2.0 LPM status %lu\n", this_, (*this_).m_Lpm20Status);

    (Result == HubLpm20Status_Enabled) as BOOLEAN
}

unsafe extern "system" fn HubChildResetTargetEndpoint(Child: *mut HubChild, Flags: ULONG) {
    let Payload: *mut HubUcxPayload = HubChildNewPayload(Child, (UCX_SIZE_EP_RESET) as ULONG);

    if (*Child).m_TargetPipe.is_null() {
        DPRINT1!("Device %p endpoint reset without a target pipe\n", Child);
        HubChildFailStatus(Child, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PIPE_HANDLE);
        (*Child).Post(DsmEvent_ControllerIoctlFailed);
        return;
    }

    (*Payload).EndpointReset.Endpoint = (*(*Child).m_TargetPipe).Endpoint;
    (*Payload).EndpointReset.Flags = Flags as ENDPOINT_RESET_FLAGS;
    HubChildSubmitUcxIoctl(Child, IOCTL_UCXHUB_ENDPOINT_RESET);
}
#[no_mangle]
pub unsafe extern "system" fn HubChildDeleteInterface(Child: *mut HubChild, Interface: *mut HubInterface) {
    let mut Hub: *mut HubFdo = (*Child).m_Hub;
    let mut Pipe: *mut HubPipe;
    let mut Index: ULONG;

    Index = 0;
    while Index < (*Interface).PipeCount {
        Pipe = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)));
        if (*Pipe).State != PipeState_Disabled {
            Index += 1;
            continue;
        }

        ((*Hub).m_Stack.EndpointDelete.unwrap_unchecked())((*Hub).UsbDevice(), (*Child).m_UsbDevice, (*Pipe).Endpoint);
        (*Pipe).State = PipeState_Deleted;
        Index += 1;
    }

    WdfObjectDelete(((*Interface).Memory).cast());
}
unsafe extern "system" fn HubChildDeleteConfiguration(Child: *mut HubChild, Slot: *mut *mut HubConfiguration) {
    let mut Config: *mut HubConfiguration = core::ptr::null_mut();
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Irql: KIRQL = 0;

    KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), core::ptr::addr_of_mut!(Irql));
    Config = *Slot;
    *Slot = core::ptr::null_mut();
    KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);

    if Config.is_null() {
        return;
    }

    while IsListEmpty(core::ptr::addr_of_mut!((*Config).Interfaces)) == 0 {
        Entry = RemoveHeadList(core::ptr::addr_of_mut!((*Config).Interfaces));
        HubChildDeleteInterface(Child, CONTAINING_RECORD!(Entry, HubInterface, Link));
    }

    WdfObjectDelete(((*Config).Memory).cast());
}

unsafe extern "system" fn HubChildClientRequestComplete(Request: WDFREQUEST, Target: WDFIOTARGET, Params: PWDF_REQUEST_COMPLETION_PARAMS, Context: WDFCONTEXT) {
    let Child: *mut HubChild = Context as *mut HubChild;

    UNREFERENCED_PARAMETER!(Target);

    WdfRequestCompleteWithInformation(Request, (*Params).IoStatus.__bindgen_anon_1.Status, (*Params).IoStatus.Information);
    (*Child).Post(DsmEvent_ControllerRequestDone);
}
#[no_mangle]
pub unsafe extern "system" fn HubChildForwardToController(Child: *mut HubChild) {
    let Request: WDFREQUEST = (*Child).m_ClientRequest;

    WdfRequestFormatRequestUsingCurrentType(Request);
    WdfRequestSetCompletionRoutine(Request, Some(HubChildClientRequestComplete), (Child).cast());

    if WdfRequestSend(Request, (*(*Child).m_Hub).m_RootHubTarget, core::ptr::null_mut()) == 0 {
        DPRINT1!("Device %p client request not sent 0x%lx\n", Child, WdfRequestGetStatus(Request));
        WdfRequestComplete(Request, WdfRequestGetStatus(Request));
        (*Child).Post(DsmEvent_ControllerRequestDone);
    }
}

#[no_mangle]
pub unsafe extern "system" fn HubChildSetPdo(this_: *mut HubChild, Pdo: PDEVICE_OBJECT) {
    let mut Hub: *mut HubFdo = (*this_).m_Hub;

    ((*Hub).m_Stack.DeviceSetPdo.unwrap_unchecked())((*Hub).UsbDevice(), (*this_).m_UsbDevice, Pdo);
}

unsafe extern "system" fn HubQueryBusInformation(
    Hub: *mut HubFdo,
    BusContext: PVOID,
    Result: *mut PUSB_BUS_INFORMATION_LEVEL_1,
) -> NTSTATUS {
    let mut Buffer: PUSB_BUS_INFORMATION_LEVEL_1;
    let mut Length: ULONG = core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_1>() as ULONG;
    let mut Actual: ULONG = 0;
    let mut Status: NTSTATUS;

    *Result = core::ptr::null_mut();

    Buffer = ExAllocatePoolWithTag(PagedPool, (Length) as SIZE_T, HUB_TAG_HUB) as PUSB_BUS_INFORMATION_LEVEL_1;
    if Buffer.is_null() {
        DPRINT1!("Hub %p no memory for bus information\n", Hub);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = ((*Hub).m_Usbdi.QueryBusInformation.unwrap_unchecked())(BusContext, 1, (Buffer).cast(), &mut Length, &mut Actual);
    if Status == STATUS_BUFFER_TOO_SMALL {
        ExFreePoolWithTag(Buffer as PVOID, HUB_TAG_HUB);

        Length = Actual;
        Buffer = ExAllocatePoolWithTag(PagedPool, (Length) as SIZE_T, HUB_TAG_HUB) as PUSB_BUS_INFORMATION_LEVEL_1;
        if Buffer.is_null() {
            DPRINT1!("Hub %p no memory for %lu bytes of bus information\n", Hub, Length);
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        Status = ((*Hub).m_Usbdi.QueryBusInformation.unwrap_unchecked())(BusContext, 1, (Buffer).cast(), &mut Length, &mut Actual);
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p bus information query failed 0x%lx\n", Hub, Status);
        ExFreePoolWithTag(Buffer as PVOID, HUB_TAG_HUB);
        return Status;
    }

    *Result = Buffer;
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn HubQueryControllerName(Hub: *mut HubFdo, Name: PUSB_HUB_NAME, Length: ULONG) -> NTSTATUS {
    let mut Info: PUSB_BUS_INFORMATION_LEVEL_1 = core::ptr::null_mut();
    let mut Copy: ULONG = 0;
    let mut Status: NTSTATUS;

    Status = HubQueryBusInformation(Hub, (*Hub).m_Usbdi.BusContext, core::ptr::addr_of_mut!(Info));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    if Length < (core::mem::offset_of!(USB_HUB_NAME, HubName) as ULONG) {
        DPRINT1!("Hub %p controller name buffer of %lu bytes is too small\n", Hub, Length);
        Status = STATUS_BUFFER_TOO_SMALL;
    } else {
        (*Name).ActualLength = (*Info).ControllerNameLength;
        Copy = min(
            (*Info).ControllerNameLength,
            Length - (core::mem::offset_of!(USB_HUB_NAME, HubName) as ULONG),
        );
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Name).HubName).cast() as *mut core::ffi::c_void,
            (*Info).ControllerNameUnicodeString.as_ptr() as *const core::ffi::c_void,
            Copy as usize,
        );
    }

    ExFreePoolWithTag(Info as PVOID, HUB_TAG_HUB);
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn HubQueryDeviceBusInfo(Child: *mut HubChild, Notification: *mut USB_BUS_NOTIFICATION) -> NTSTATUS {
    let mut Info: PUSB_BUS_INFORMATION_LEVEL_1 = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    Status = HubQueryBusInformation((*Child).m_Hub, ((*Child).m_UsbDevice).cast(), core::ptr::addr_of_mut!(Info));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    (*Notification).TotalBandwidth = (*Info).TotalBandwidth;
    (*Notification).ConsumedBandwidth = (*Info).ConsumedBandwidth;
    (*Notification).ControllerNameLength = (*Info).ControllerNameLength;

    ExFreePoolWithTag(Info as *mut core::ffi::c_void, HUB_TAG_HUB);
    return Status;
}

impl DeviceMachine {
    pub unsafe fn ForwardToController(&mut self) {
        let this_: *mut Self = self;
        HubChildForwardToController((*this_).m_Device);
    }
    pub unsafe fn DeleteConfigEndpoints(&mut self) {
        let this_: *mut Self = self;
        HubChildDeleteConfiguration((*this_).m_Device, core::ptr::addr_of_mut!((*(*this_).m_Device).m_CurrentConfig));
    }
    pub unsafe fn DisableAllEndpoints(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Entry: PLIST_ENTRY;

        if Config.is_null() || (*Child).m_EndpointArrayCapacity == 0 {
            DPRINT!("Device %p has no endpoints to disable\n", Child);
            (*Child).Post(DsmEvent_ControllerIoctlDone);
            return;
        }

        (*Child).m_EnableCount = 0;
        (*Child).m_DisableCount = 0;
        (*Child).m_UnchangedCount = 0;

        Entry = (*Config).Interfaces.Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
            HubChildCollectForDisable(
                Child,
                CONTAINING_RECORD!(Entry, HubInterface, Link),
            );
            Entry = (*Entry).Flink;
        }

        if (*Child).m_DisableCount == 0 {
            (*Child).Post(DsmEvent_ControllerIoctlDone);
            return;
        }

        (*this_).ProgramEndpoints();
    }
    pub unsafe fn ClaimAddressZero(&mut self) {
        let this_: *mut Self = self;
        HubChildNewPayload((*this_).m_Device, (UCX_SIZE_ADDRESS0) as ULONG);
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_ADDRESS0_OWNERSHIP_ACQUIRE);
    }
    pub unsafe fn ReleaseAddressZero(&mut self) {
        let this_: *mut Self = self;
        let Hub: *mut HubFdo = (*(*this_).m_Device).m_Hub;

        ((*Hub).m_Stack.Address0Release.unwrap_unchecked())((*Hub).UsbDevice(), (*(*this_).m_Device).m_UsbDevice);
    }
    pub unsafe fn CancelControllerIoctl(&mut self) {
        let this_: *mut Self = self;
        if WdfRequestCancelSentRequest((*(*this_).m_Device).m_UcxRequest) == 0 {
            DPRINT1!(
                "Device %p UCX request 0x%lx was not canceled\n",
                (*this_).m_Device,
                (*(*this_).m_Device).m_UcxIoctl
            );
        }
    }
    pub unsafe fn UpdateDeviceInController(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Payload: *mut HubUcxPayload = HubChildNewPayload(Child, (UCX_SIZE_UPDATE) as ULONG);
        let Update: *mut USBDEVICE_UPDATE = core::ptr::addr_of_mut!((*Payload).Update);
        let IsHub: BOOLEAN = (*Child).HasProperty(ChildProperty_IsHub);

        /* Only ports bound to a USB4 host ask; the U2 decision below sees the preset, not the answer */
        (*Child).m_TunnelState = HUB_TUNNEL_STATE_NOT_USB4;
        if (*(*Child).m_Port).HasFlag(PortFlag_Usb4Host) != 0
        {
            (*Child).m_TunnelState = HUB_TUNNEL_STATE_UNKNOWN;
            (*Update).Flags.set_UpdateTunnelState((1) as _);
        }

        (*Update).Flags.set_UpdateDeviceDescriptor((1) as _);
        (*Update).Flags.set_UpdateBosDescriptor((1) as _);
        (*Update).Flags.set_UpdateMaxExitLatency((1) as _);
        (*Update).Flags.set_UpdateIsHub((1) as _);
        if (*Child).HasHack(ChildHack_TolerateStalePipes) != 0 {
            (*Update).Flags.set_UpdateAllowIoOnInvalidPipeHandles((1) as _);
        }

        (*Update).DeviceDescriptor = core::ptr::addr_of_mut!((*Child).m_DeviceDescriptor);
        (*Update).BosDescriptor = (*Child).m_Bos;
        (*Update).MaxExitLatency = if HubChildU2ForEnumerated(Child) != 0 {
            ((*Child).m_HostU2ExitLatency) as _
        } else {
            0
        };
        (*Update).IsHub = IsHub;

        HubChildComputeLpm20(Child, Update);

        /* Only a root port uses the device's own resume signaling time */
        if (*Child).m_HasResumeRecoveryTime != 0
            && (*Child).HasProperty(ChildProperty_NotRemovable) != 0
            && IsHub == 0
            && (*(*Child).m_Port).m_Info.Protocol == 0x200
        {
            (*Update).Flags.set_UpdateRootPortResumeTime((1) as _);
            (*Update).RootPortResumeTime = if (*(*Child).m_Hub).IsRootHub() != 0 {
                ((*Child).m_ResumeSignalingTime) as _
            } else {
                (HUB_ROOT_RESUME_SIGNAL_MS as u16)
            };
        }

        HubChildSubmitUcxIoctl(Child, IOCTL_UCXHUB_DEVICE_UPDATE);
    }
    pub unsafe fn DisableDeviceInController(&mut self) {
        let this_: *mut Self = self;
        let Payload: *mut HubUcxPayload = HubChildNewPayload((*this_).m_Device, (UCX_SIZE_DISABLE) as ULONG);

        (*Payload).Disable.DefaultEndpoint = (*(*this_).m_Device).m_DefaultEndpoint;
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_DISABLE);
    }
    pub unsafe fn DeleteDefaultEndpoint(&mut self) {
        let this_: *mut Self = self;
        let Hub: *mut HubFdo = (*(*this_).m_Device).m_Hub;

        (((*Hub).m_Stack.EndpointDelete).unwrap_unchecked())(
            (*Hub).UsbDevice(),
            (*(*this_).m_Device).m_UsbDevice,
            (*(*this_).m_Device).m_DefaultEndpoint,
        );
        (*(*this_).m_Device).m_DefaultEndpoint = core::ptr::null_mut();
    }
    pub unsafe fn DeleteDeviceInController(&mut self) {
        let this_: *mut Self = self;
        let Hub: *mut HubFdo = (*(*this_).m_Device).m_Hub;

        ((*Hub).m_Stack.DeviceDelete.unwrap_unchecked())((*Hub).UsbDevice(), (*(*this_).m_Device).m_UsbDevice);
    }
    pub unsafe fn CreateDeviceInController(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Hub: *mut HubFdo = (*Child).m_Hub;
        let mut Info: *mut UCXHUB_DEVICE_CREATE_INFO = core::ptr::addr_of_mut!((*Child).m_CreateInfo);
        let mut UsbDevice: UCXUSBDEVICE = core::mem::zeroed();
        let mut Status: NTSTATUS;

        (*Info).Size = core::mem::size_of::<UCXHUB_DEVICE_CREATE_INFO>() as _;

        if ((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0 {
            (*Info).DeviceSpeed = UsbSuperSpeed;
            (*Child).m_MaxPacketSize0 = (EP0_PACKET_SUPER as u16);
        } else if ((*Child).m_Kind & DSM_KIND_HIGH_SPEED) != 0 {
            (*Info).DeviceSpeed = UsbHighSpeed;
            (*Child).m_MaxPacketSize0 = (EP0_PACKET_HIGH_FULL as u16);
        } else if ((*Child).m_Kind & DSM_KIND_LOW_SPEED) != 0 {
            (*Info).DeviceSpeed = UsbLowSpeed;
            (*Child).m_MaxPacketSize0 = (EP0_PACKET_LOW as u16);
        } else {
            (*Info).DeviceSpeed = UsbFullSpeed;
            (*Child).m_MaxPacketSize0 = (EP0_PACKET_HIGH_FULL as u16);
        }

        (*Info).PortNumber = ((*(*Child).m_Port).Number()) as _;
        (*Info).HubDeviceContext = Child as UCXHUB_DEVICE_CONTEXT;

        Status = ((*Hub).m_Stack.DeviceCreate.unwrap_unchecked())(
            (*Hub).UsbDevice(),
            Info,
            core::ptr::addr_of_mut!(UsbDevice),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Port %u controller device create failed 0x%lx\n",
                (*(*Child).m_Port).Number() as core::ffi::c_uint,
                Status
            );
            HubChildFailStatus(Child, STATUS_INSUFFICIENT_RESOURCES, USBD_STATUS_INSUFFICIENT_RESOURCES);
            return FALSE;
        }

        (*Child).m_UsbDevice = UsbDevice;
        return TRUE;
    }
    pub unsafe fn CreateDefaultEndpoint(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Hub: *mut HubFdo = (*Child).m_Hub;
        let mut Endpoint: UCXENDPOINT = core::mem::zeroed();
        let mut Status: NTSTATUS;

        Status = (((*Hub).m_Stack.CreateControlEndpoint).unwrap_unchecked())(
            (*Hub).UsbDevice(),
            (*Child).m_UsbDevice,
            ((*Child).m_MaxPacketSize0) as _,
            core::ptr::addr_of_mut!(Endpoint),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Device %p default endpoint create failed 0x%lx\n", Child, Status);
            HubChildFailStatus(Child, STATUS_INSUFFICIENT_RESOURCES, USBD_STATUS_INSUFFICIENT_RESOURCES);
            return FALSE;
        }

        (*Child).m_DefaultEndpoint = Endpoint;
        return TRUE;
    }
    pub unsafe fn EnableDeviceInController(&mut self) {
        let this_: *mut Self = self;
        let Payload: *mut HubUcxPayload = HubChildNewPayload((*this_).m_Device, (UCX_SIZE_ENABLE) as ULONG);

        (*Payload).Enable.DefaultEndpoint = (*(*this_).m_Device).m_DefaultEndpoint;
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_ENABLE);
    }
    pub unsafe fn UpdateDefaultEndpoint(&mut self) {
        let this_: *mut Self = self;
        let Payload: *mut HubUcxPayload = HubChildNewPayload((*this_).m_Device, (UCX_SIZE_EP0_UPDATE) as ULONG);

        (*Payload).DefaultEndpoint.DefaultEndpoint = (*(*this_).m_Device).m_DefaultEndpoint;
        (*Payload).DefaultEndpoint.MaxPacketSize = ((*(*this_).m_Device).m_MaxPacketSize0) as _;
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEFAULT_ENDPOINT_UPDATE);
    }
    pub unsafe fn NotifyDeviceReset(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Endpoints: *mut UCXENDPOINT = core::ptr::null_mut();
        let mut Payload: *mut HubUcxPayload = core::ptr::null_mut();
        let mut Interface: *mut HubInterface = core::ptr::null_mut();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Count: ULONG = 0;
        let mut Index: ULONG = 0;
        let mut Status: NTSTATUS = STATUS_SUCCESS;

        if Config != core::ptr::null_mut() && (*Child).m_EndpointArrayCapacity != 0
        {
            Endpoints = (*Child).m_EndpointsToDisable;

            Entry = (*Config).Interfaces.Flink;
            while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) && NT_SUCCESS!(Status)
            {
                Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

                Index = 0;
                while Index < (*Interface).PipeCount
                {
                    if (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).State != PipeState_Enabled
                    {
                        Index += 1;
                        continue;
                    }

                    if Endpoints.is_null()
                    {
                        Status = STATUS_INVALID_PARAMETER;
                        break;
                    }

                    (*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)).State = PipeState_PendingDisable;
                    let __EndpointIdx: ULONG = Count;
                    Count += 1;
                    *Endpoints.add(__EndpointIdx as usize) = (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).Endpoint;

                    Index += 1;
                }

                Entry = (*Entry).Flink;
            }

            /* Fails the request so the device machine does not wait forever */
            if !NT_SUCCESS!(Status)
            {
                DPRINT1!("Device %p reset has enabled endpoints but no disable list 0x%lx\n", Child, Status);
                HubChildFailStatus(Child, Status, HubNtStatusToUsbd(Status));
                (*Child).Post(DsmEvent_ControllerIoctlFailed);
            }
        }

        if NT_SUCCESS!(Status)
        {
            Payload = HubChildNewPayload(Child, (UCX_SIZE_RESET) as ULONG);
            (*Payload).Reset.DefaultEndpoint = (*Child).m_DefaultEndpoint;
            (*Payload).Reset.EndpointsToDisableCount = Count;
            (*Payload).Reset.EndpointsToDisable = Endpoints;

            Status = HubChildSubmitUcxIoctl(Child, IOCTL_UCXHUB_DEVICE_RESET);
        }

        if !NT_SUCCESS!(Status)
        {
            HubConfigMovePipes(Config, PipeState_PendingDisable, PipeState_Enabled);
        }
    }
    pub unsafe fn SetDeviceAddress(&mut self) {
        let this_: *mut Self = self;
        let Payload: *mut HubUcxPayload = HubChildNewPayload((*this_).m_Device, (UCX_SIZE_ADDRESS) as ULONG);

        (*Payload).Address.Address = 0;
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_ADDRESS);
    }
    pub unsafe fn AbortDeviceIo(&mut self) {
        let this_: *mut Self = self;
        HubChildNewPayload((*this_).m_Device, (UCX_SIZE_ABORT) as ULONG);
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_ABORT_IO);
    }
    pub unsafe fn PurgeIoForSuspend(&mut self) {
        let this_: *mut Self = self;
        let Payload: *mut HubUcxPayload = HubChildNewPayload((*this_).m_Device, (UCX_SIZE_PURGE) as ULONG);

        (*Payload).Purge.OnSuspend = TRUE;
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_PURGE_IO);
    }
    pub unsafe fn StartDeviceIo(&mut self) {
        let this_: *mut Self = self;
        HubChildNewPayload((*this_).m_Device, (UCX_SIZE_START) as ULONG);
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_START_IO);
    }
    pub unsafe fn ResetEndpoint(&mut self) {
        let this_: *mut Self = self;
        HubChildResetTargetEndpoint((*this_).m_Device, FlagEndpointResetPreserveTransferState);
    }
    pub unsafe fn ResetEndpointAndTransfers(&mut self) {
        let this_: *mut Self = self;
        HubChildResetTargetEndpoint((*this_).m_Device, 0);
    }
    pub unsafe fn DisablePendingEndpoints(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        (*Child).m_UnchangedCount = 0;

        if (*Child).m_DisableCount == 0
        {
            (*Child).Post(DsmEvent_ControllerIoctlDone);
            return;
        }

        (*Child).m_EnableCount = 0;
        (*this_).ProgramEndpoints();
    }
    pub unsafe fn DeleteOldConfigEndpoints(&mut self) {
        let this_: *mut Self = self;
        HubChildDeleteConfiguration((*this_).m_Device, core::ptr::addr_of_mut!((*(*this_).m_Device).m_OldConfig));
    }
    pub unsafe fn CreateEndpoints(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Hub: *mut HubFdo = (*Child).m_Hub;
        let mut Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Interface: *mut HubInterface = core::ptr::null_mut();
        let mut Pipe: *mut HubPipe = core::ptr::null_mut();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Index: ULONG = 0;
        let mut Status: NTSTATUS = STATUS_SUCCESS;

        if (*Child).m_EndpointArrayCapacity == 0 || Config.is_null() {
            DPRINT!("Device %p has no endpoints to create\n", Child);
            return TRUE;
        }

        Entry = (*Config).Interfaces.Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) && NT_SUCCESS!(Status) {
            Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

            Index = 0;
            'pipes1: loop {
                if !(Index < (*Interface).PipeCount) {
                    break;
                }
                'body1: {
                    Pipe = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)));
                    if (*Pipe).State != PipeState_NotCreated {
                        break 'body1;
                    }

                    (*Pipe).State = PipeState_PendingCreate;
                    Status = (((*Hub).m_Stack.EndpointCreate).unwrap_unchecked())(
                        (*Hub).UsbDevice(),
                        (*Child).m_UsbDevice,
                        (*Pipe).Descriptor,
                        (*Pipe).BytesToEnd,
                        (*Pipe).Companion,
                        core::ptr::addr_of_mut!((*Pipe).Endpoint),
                    );
                    if !NT_SUCCESS!(Status) {
                        DPRINT1!(
                            "Device %p endpoint 0x%x create failed 0x%lx\n",
                            Child,
                            (*(*Pipe).Descriptor).bEndpointAddress as core::ffi::c_uint,
                            Status
                        );
                        (*Pipe).State = PipeState_NotCreated;
                        break 'pipes1;
                    }

                    if (*Pipe).ZeroBandwidth != 0 {
                        (*Pipe).State = PipeState_Disabled;
                        let idx = (*Child).m_UnchangedCount as usize;
                        (*Child).m_UnchangedCount += 1;
                        *(*Child).m_EndpointsUnchanged.add(idx) = (*Pipe).Endpoint;
                    } else {
                        let idx = (*Child).m_EnableCount as usize;
                        (*Child).m_EnableCount += 1;
                        *(*Child).m_EndpointsToEnable.add(idx) = (*Pipe).Endpoint;
                    }
                }
                Index += 1;
            }

            Entry = (*Entry).Flink;
        }

        Entry = (*Config).Interfaces.Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
            Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

            Index = 0;
            'pipes2: loop {
                if !(Index < (*Interface).PipeCount) {
                    break;
                }
                'body2: {
                    Pipe = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)));
                    if (*Pipe).State != PipeState_PendingCreate {
                        break 'body2;
                    }

                    if NT_SUCCESS!(Status) {
                        (*Pipe).State = PipeState_PendingEnable;
                    } else {
                        (*Pipe).State = PipeState_NotCreated;
                        (((*Hub).m_Stack.EndpointDelete).unwrap_unchecked())(
                            (*Hub).UsbDevice(),
                            (*Child).m_UsbDevice,
                            (*Pipe).Endpoint,
                        );
                        (*Pipe).Endpoint = core::ptr::null_mut();
                    }
                }
                Index += 1;
            }

            Entry = (*Entry).Flink;
        }

        if !NT_SUCCESS!(Status) {
            (*Child).m_EnableCount = 0;
            (*Child).m_UnchangedCount = 0;
            HubChildFailStatus(Child, STATUS_INSUFFICIENT_RESOURCES, USBD_STATUS_INSUFFICIENT_RESOURCES);
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn MarkPendingEndpointsDisabled(&mut self) {
        let this_: *mut Self = self;
        HubConfigMovePipes((*(*this_).m_Device).m_CurrentConfig, PipeState_PendingEnable, PipeState_Disabled);
    }
    pub unsafe fn ProgramEndpoints(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let FailAlternate: BOOLEAN = (*Child).HasState(ChildState_AltSettingFiltered);
        let mut Configure: PENDPOINTS_CONFIGURE;

        /* Selecting a zero bandwidth setting takes the bandwidth popup away */
        if (*Child).m_DisableCount == 0 && (*Child).m_EnableCount == 0
        {
            DPRINT!("Device %p has no endpoints to program\n", Child);
            HubChildStopBandwidthTimer(Child);
            (*Child).Post(DsmEvent_ControllerIoctlDone);
            return;
        }

        /* The flag stays set on this path */
        if (*Child).m_DisableCount == 0 && FailAlternate != 0
        {
            DPRINT1!("Device %p select failed by the alternate setting filter\n", Child);
            HubConfigMovePipes((*Child).m_CurrentConfig, PipeState_PendingEnable, PipeState_Disabled);
            HubChildFailStatus(Child, STATUS_UNSUCCESSFUL, USBD_STATUS_NO_BANDWIDTH);
            (*Child).Post(DsmEvent_ControllerIoctlFailed);
            return;
        }

        Configure = core::ptr::addr_of_mut!((*HubChildNewPayload(Child, (UCX_SIZE_CONFIGURE) as ULONG)).Configure);

        if FailAlternate == 0
        {
            (*Configure).EndpointsToEnableCount = (*Child).m_EnableCount;
            (*Configure).EndpointsToEnable = (*Child).m_EndpointsToEnable;
        }

        (*Configure).EndpointsToDisableCount = (*Child).m_DisableCount;
        (*Configure).EndpointsToDisable = (*Child).m_EndpointsToDisable;
        (*Configure).EndpointsEnabledAndUnchangedCount = (*Child).m_UnchangedCount;
        (*Configure).EndpointsEnabledAndUnchanged = (*Child).m_EndpointsUnchanged;

        if !(*Child).m_CurrentConfig.is_null()
        {
            (*Configure).ConfigurationValue = (*(*Child).m_CurrentConfig).Descriptor.bConfigurationValue;
        }

        /* The next and new interfaces are always set together */
        if !(*Child).m_NextInterface.is_null() && !(*Child).m_NewInterface.is_null()
        {
            (*Configure).InterfaceNumber = (*(*(*Child).m_NewInterface).Descriptor).bInterfaceNumber;
            (*Configure).AlternateSetting = (*(*(*Child).m_NewInterface).Descriptor).bAlternateSetting;
        }

        HubChildSubmitUcxIoctl(Child, IOCTL_UCXHUB_ENDPOINTS_CONFIGURE);
    }
    pub unsafe fn DisableNewInterfaceEndpoints(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if (*Child).m_NewInterface.is_null() {
            (*Child).Post(DsmEvent_ControllerIoctlDone);
            return;
        }

        (*Child).m_EnableCount = 0;
        (*Child).m_DisableCount = 0;
        (*Child).m_UnchangedCount = 0;

        HubChildCollectForDisable(Child, (*Child).m_NewInterface);

        if (*Child).m_DisableCount == 0 {
            (*Child).Post(DsmEvent_ControllerIoctlDone);
            return;
        }

        (*this_).ProgramEndpoints();
    }
    pub unsafe fn DeleteOldInterfaceEndpoints(&mut self) {
        let this_: *mut Self = self;
        let mut Interface: *mut HubInterface = (*(*this_).m_Device).m_OldInterface;

        if Interface.is_null() {
            return;
        }

        (*(*this_).m_Device).m_OldInterface = core::ptr::null_mut();
        HubChildDeleteInterface((*this_).m_Device, Interface);
    }
    pub unsafe fn DeleteNewInterfaceEndpoints(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Interface: *mut HubInterface = (*Child).m_NewInterface;
        let mut Irql: KIRQL = 0;

        if Interface.is_null() {
            return;
        }

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), core::ptr::addr_of_mut!(Irql));
        RemoveEntryList(core::ptr::addr_of_mut!((*Interface).Link));
        if !(*Child).m_CurrentConfig.is_null() {
            (*(*Child).m_CurrentConfig).EndpointCount -= (*Interface).PipeCount;
        }
        (*Child).m_NewInterface = core::ptr::null_mut();
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);

        if (*Child).m_NextInterface == Interface {
            (*Child).m_NextInterface = core::ptr::null_mut();
        }

        HubChildDeleteInterface(Child, Interface);
    }
    pub unsafe fn EndpointsNeedProgramming(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).m_DisableCount != 0
            || (*(*this_).m_Device).m_EnableCount != 0) as BOOLEAN;
    }
    pub unsafe fn UpdateExitLatency(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Payload: *mut HubUcxPayload;

        if (*Child).m_MaxExitLatencyFromEld != 0
            && ((*Child).m_TargetExitLatency) as u32 > (*Child).m_MaxExitLatencyFromEld
        {
            DPRINT1!(
                "Device %p exit latency %u is above the controller limit %lu\n",
                Child,
                (*Child).m_TargetExitLatency as core::ffi::c_uint,
                (*Child).m_MaxExitLatencyFromEld
            );
            (*Child).Post(DsmEvent_ControllerExitLatencyTooLarge);
            return;
        }

        Payload = HubChildNewPayload(Child, (UCX_SIZE_UPDATE) as ULONG);
        (*Payload).Update.Flags.set_UpdateMaxExitLatency((1) as _);
        (*Payload).Update.MaxExitLatency = ((*Child).m_TargetExitLatency) as _;
        HubChildSubmitUcxIoctl(Child, IOCTL_UCXHUB_DEVICE_UPDATE);
    }
    pub unsafe fn EndpointsNeedDisableOnFailure(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if (*Child).m_EnableCount != 0 && !(*Child).m_CurrentConfig.is_null() {
            HubConfigMovePipes((*Child).m_CurrentConfig, PipeState_PendingEnable, PipeState_Disabled);
            HubChildKeepUnchanged(Child, (*Child).m_EndpointsToEnable, (*Child).m_EnableCount);
            (*Child).m_EnableCount = 0;
        }

        return ((*Child).m_DisableCount != 0) as BOOLEAN;
    }
    pub unsafe fn PurgeDeviceIo(&mut self) {
        let this_: *mut Self = self;
        let Payload: *mut HubUcxPayload = HubChildNewPayload((*this_).m_Device, (UCX_SIZE_PURGE) as ULONG);

        (*Payload).Purge.OnSuspend = FALSE;
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_PURGE_IO);
    }
    pub unsafe fn PurgeDeviceTreeIo(&mut self) {
        let this_: *mut Self = self;
        HubChildNewPayload((*this_).m_Device, (UCX_SIZE_PURGE) as ULONG);
        HubChildSubmitUcxIoctl((*this_).m_Device, IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO);
    }
    pub unsafe fn UpdateLpm20(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        RtlZeroMemory!(
            (*Child).m_UcxPayload as *mut core::ffi::c_void,
            core::mem::size_of::<HubUcxPayload>(),
        );
        if HubChildComputeLpm20(
            Child,
            core::ptr::addr_of_mut!((*(*Child).m_UcxPayload).Update),
        ) == 0
        {
            return FALSE;
        }

        HubChildSetPayloadHeader(Child, (UCX_SIZE_UPDATE) as ULONG);
        HubChildSubmitUcxIoctl(Child, IOCTL_UCXHUB_DEVICE_UPDATE);
        return TRUE;
    }
}

impl HubUsb20Lpm {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
