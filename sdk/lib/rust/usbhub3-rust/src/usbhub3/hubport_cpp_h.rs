use crate::usbhub3::hubutil_h_h::HubClearListEntry;
use crate::usbhub3::hubutil_h_h::HubDeleteDeferred;
use crate::usbhub3::hubutil_h_h::HubDereferenceDeferred;
use crate::usbhub3::hubregistry_cpp_h::HubNoteHubOverCurrent;
use crate::prelude::*;
use ntkrnl_sys::ddk::{KeFlushQueuedDpcs, PDEVICE_OBJECT};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static HubTagPort: [u8; 9] = *b"hub port\0";
























































impl PortMachine {
    pub unsafe fn ReferencePort(&mut self) {
        let this_: *mut Self = self;
        WdfObjectReference((*(*this_).m_Port).m_Object);
    }
    pub unsafe fn DereferencePort(&mut self) {
        let this_: *mut Self = self;
        HubDereferenceDeferred((*(*this_).m_Port).m_Object);
    }
    pub unsafe fn QueuePassiveWork(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Hub).EnqueueWorkItem(
            (*(*this_).m_Port).m_WorkItem,
            Some(HubPort::MachineWorkItem),
            ((*this_).m_Port).cast(),
            (*(*(*this_).m_Port).m_Hub).NeedsForwardProgress(),
        );
    }
    pub unsafe fn ForgetDetachedDevice(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*(*this_).m_Port).m_Child;

        if !Child.is_null() {
            if (*Child).HasState(ChildState_DifferentDeviceOnBootPort) != 0 {
                DPRINT!("Port %u wrong device on the boot device port detached\n", (*(*this_).m_Port).Number());
            }

            (*Child).ClearState(ChildState_DifferentDeviceOnBootPort);

            if (*(*this_).m_Port).HasFlag(PortFlag_SupportsReattach) == 0 {
                DPRINT!("Port %u deleting detached device %p\n", (*(*this_).m_Port).Number(), Child);
                (*(*this_).m_Port).m_Child = core::ptr::null_mut();
                HubDeleteDeferred((*Child).m_Object);
            }
        }

        (*(*this_).m_Port).ClearFlag(PortFlag_DeviceConnected);

        if (*(*this_).m_Port).m_ConnectionStatus != DeviceCausedOvercurrent {
            (*(*this_).m_Port).m_ConnectionStatus = NoDeviceConnected;
        }
    }
    pub unsafe fn HubPowerTake(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Hub: *mut HubFdo = (*(*this_).m_Port).m_Hub;
        let mut Status: NTSTATUS;

        if (((*Hub).HasFlag(HubFlag_PowerReferenceAllowed)) == 0) {
            return FALSE;
        }

        Status = WdfDeviceStopIdle((*Hub).m_Device, FALSE);
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Port %u could not take a hub power reference 0x%lx\n",
                (*(*this_).m_Port).Number() as core::ffi::c_uint,
                Status
            );
            return FALSE;
        }

        (*(*this_).m_Port).SetMuxFlag(PortMuxFlag_WdfPowerReference);
        return TRUE;
    }
    pub unsafe fn HubPowerDrop(&mut self) {
        let this_: *mut Self = self;
        if (((*(*this_).m_Port).HasMuxFlag(PortMuxFlag_WdfPowerReference)) == 0) {
            return;
        }

        (*(*this_).m_Port).ClearMuxFlag(PortMuxFlag_WdfPowerReference);
        WdfDeviceResumeIdle((*(*(*this_).m_Port).m_Hub).m_Device);
    }
    pub unsafe fn TellDevice(&mut self, Notice: PSM_DEVICE_NOTICE) {
        let this_: *mut Self = self;
        static NoticeEvents: [DsmEvent; 14] = [
            DsmEvent_PortFault,
            DsmEvent_PortDisableDone,
            DsmEvent_PortResetAbortedForSuspend,
            DsmEvent_PortResumeDone,
            DsmEvent_PortSuspendDone,
            DsmEvent_PortResumeAbortedForSuspend,
            DsmEvent_PortResumeTimeout,
            DsmEvent_PortNowDisabled,
            DsmEvent_PortNowEnabled,
            DsmEvent_PortNowSuspended,
            DsmEvent_PortResetTimeout,
            DsmEvent_PortResetDone,
            DsmEvent_PortTimeoutSet,
            DsmEvent_PortNowEnabledOnReconnect
        ];

        NT_ASSERT!((Notice as ULONG) < RTL_NUMBER_OF!(NoticeEvents));

        if !(*(*this_).m_Port).m_Child.is_null() {
            (*(*(*this_).m_Port).m_Child).Post(NoticeEvents[Notice as usize]);
        }
    }
    pub unsafe fn StartTimer(&mut self, Timer: PSM_TIMER) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*(*this_).m_Port).m_Child;
        let Time: ULONG;

        match Timer {
            PsmTimerDebounce => {
                Time = PORT_DEBOUNCE_TIME;
            }

            PsmTimerOverCurrent => {
                Time = PORT_OVERCURRENT_TIME;
                DPRINT1!(b"Port %u over current, waiting %lu ms\n\0".as_ptr() as *const i8, (*(*this_).m_Port).Number() as core::ffi::c_uint, Time);
            }

            PsmTimerResetCompletion => {
                Time = PORT_RESET_TIME;
            }

            PsmTimerResumeCompletion => {
                Time = HUB_PORT_RESUME_WAIT_MS;
            }

            /* The device may ask for longer in its MS OS 2.0 descriptor set */
            PsmTimerResumeRecovery => {
                Time = if !Child.is_null() && (*Child).m_HasResumeRecoveryTime != 0 {
                    (*Child).m_ResumeRecoveryTime as ULONG
                } else {
                    PORT_RESUME_RECOVERY_TIME
                };
            }

            /* Longer on external hubs */
            PsmTimerPowerOn => {
                Time = if (*(*(*this_).m_Port).m_Hub).IsRootHub() != 0 {
                    PORT_POWER_ON_TIME_ROOT
                } else {
                    PORT_POWER_ON_TIME
                };
            }

            PsmTimerReconnect => {
                Time = if (*(*this_).m_Port).HasFlag(PortFlag_SupportsReattach) != 0 {
                    PORT_RECONNECT_TIME_BOOT
                } else {
                    PORT_RECONNECT_TIME
                };
            }

            PsmTimerD3ColdReconnect => {
                Time = (*(*this_).m_Port).m_D3ColdReconnectTimeout;
                DPRINT!(b"Port %u waiting %lu ms for reconnect after D3 cold\n\0".as_ptr() as *const i8, (*(*this_).m_Port).Number(), Time);
            }

            PsmTimerSuperSpeedDisable => {
                Time = PORT_SUPERSPEED_DISABLE_TIME;
            }

            /* A separate WDF timer, which the port stop never cancels */
            PsmTimerResetPoll => {
                let Queued: BOOLEAN = WdfTimerStart(
                    (*(*this_).m_Port).m_ResetPollTimer,
                    WDF_REL_TIMEOUT_IN_MS((PORT_RESET_POLL_TIME as _)),
                );

                if Queued != 0 {
                    DPRINT1!(b"Port %u reset poll timer was already queued\n\0".as_ptr() as *const i8, (*(*this_).m_Port).Number() as core::ffi::c_uint);
                }
                NT_ASSERT!(Queued == 0);
                return;
            }

            _ => {
                DPRINT1!(b"Port %u asked for unknown timer %d\n\0".as_ptr() as *const i8, (*(*this_).m_Port).Number() as core::ffi::c_uint, Timer as i32);
                NT_ASSERT!(FALSE);
                return;
            }
        }

        (*(*this_).m_Port).m_Timer.Start(Time);
    }
    pub unsafe fn StopTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Port).m_Timer.Cancel();
    }
    pub unsafe fn ResetChangeAccumulator(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_ChangeAccumulator = 0;
    }
    pub unsafe fn DisconnectDevice(&mut self) {
        let this_: *mut Self = self;
        let Hub: *mut HubFdo = (*(*this_).m_Port).m_Hub;

        (*(*(*this_).m_Port).m_Child).Post(DsmEvent_PortDetached);

        if (*(*this_).m_Port).HasFlag(PortFlag_SupportsReattach) == 0 {
            (((*Hub).m_Stack.DeviceDisconnect).unwrap_unchecked())((*Hub).UsbDevice(), ((*(*this_).m_Port).Number()) as _);
        }
    }
    pub unsafe fn ReattachBootDevice(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Child).Post(DsmEvent_PortReattached);
        (*(*this_).m_Port).SetFlag(PortFlag_DeviceConnected);
        (*(*this_).m_Port).m_ConnectionStatus = DeviceEnumerating;
    }
    pub unsafe fn NotifyBootDeviceRemoval(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*(*this_).m_Port).m_Child;

        if (*(*this_).m_Port).HasFlag(PortFlag_SupportsReattach) == 0
            || (*(*(*this_).m_Port).m_Hub).IsHubResetInProgress() != 0
            || ((*(*this_).m_Port).m_PreviousStatus & (PS_CONNECTED as u16)) != 0
            || Child.is_null()
            || InterlockedExchange(core::ptr::addr_of_mut!((*Child).m_BootReportedMissing), 1) != 0
        {
            return;
        }

        if (*Child).HasProperty(ChildProperty_IsHub) == 0 {
            (*(*this_).m_Port).SetFlag(PortFlag_PendingRecoveryUpdate);
        }

        DPRINT!("Port %u boot device %p reported missing\n", (*(*this_).m_Port).Number(), Child);
        HubNotifyBootDeviceRemoval((*Child).m_BootHandle);
    }
    pub unsafe fn MarkUsb2Device(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Child).m_Kind |= DSM_KIND_PORT20;
    }
    pub unsafe fn MarkUsb3Device(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Child).m_Kind |= DSM_KIND_SUPER_SPEED | DSM_KIND_PORT30;
    }
    pub unsafe fn ForceResetOnEnumeration(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Child).SetState(ChildState_WarmResetOnEnumeration);
    }
    pub unsafe fn RecordPortDisabled(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16 &= (!PS_ENABLED) as u16;
    }
    pub unsafe fn RecordPortSuspended(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16 |= (PS_SUSPENDED as u16);
    }
    pub unsafe fn CancelUserOverCurrentReset(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).ClearFlag(PortFlag_OverCurrentResetArmed);
    }
    pub unsafe fn NotifyUserOfOverCurrent(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).SetFlag(PortFlag_OverCurrentResetArmed);
        DPRINT1!("Hub %p port %u over current persists, notifying user\n", (*(*this_).m_Port).m_Hub, (*(*this_).m_Port).Number() as core::ffi::c_uint);
        HubWmiNotifyOverCurrent((*(*this_).m_Port).m_Hub, ((*(*this_).m_Port).Number()) as ULONG);
    }
    pub unsafe fn LogLinkStateError(&mut self) {
        let this_: *mut Self = self;
        let Link: USHORT = HubLinkState((*(*this_).m_Port).m_PreviousStatus);

        if Link == (LINK_SS_INACTIVE as USHORT) {
            (*(*(*this_).m_Port).m_Child).m_EnumMessageId = HUB_ENUM_LINK_SS_INACTIVE;
        } else if Link == (LINK_COMPLIANCE as USHORT) {
            (*(*(*this_).m_Port).m_Child).m_EnumMessageId = HUB_ENUM_LINK_COMPLIANCE;
        }
    }
    pub unsafe fn MarkOverCurrentCause(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_ConnectionStatus = DeviceCausedOvercurrent;
    }
    pub unsafe fn DeviceConnected(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((((*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16) & (PS_CONNECTED as u16)) != 0) as BOOLEAN;
    }
    pub unsafe fn DevicePresent(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let Link: USHORT = HubLinkState(Status);

        return ((Status & (PS_CONNECTED as USHORT)) != 0 || Link == (LINK_COMPLIANCE as USHORT) || Link == (LINK_SS_INACTIVE as USHORT)) as BOOLEAN;
    }
    pub unsafe fn OverCurrentActive(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if ((*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16 & (PS_OVER_CURRENT as u16)) == 0 {
            return FALSE;
        }

        (*(*this_).m_Port).m_ConnectionStatus = DeviceCausedOvercurrent;
        HubNoteHubOverCurrent((*(*this_).m_Port).m_Hub);
        return TRUE;
    }
    pub unsafe fn CreateDevice(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (!HubChild::Create((*this_).m_Port).is_null()) as BOOLEAN;
    }
    pub unsafe fn ConnectDevice(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*(*this_).m_Port).m_Child;

        (*Child).ClearState(ChildState_AttachSucceeded);
        (*(*this_).m_Port).ClearFlag(PortFlag_SupportsReattach);

        (*Child).Post(DsmEvent_PortAttached);

        if (((*Child).HasState(ChildState_AttachSucceeded)) == 0) {
            DPRINT1!("Port %u device %p attach failed\n", (*(*this_).m_Port).Number() as core::ffi::c_uint, Child);
            (*(*this_).m_Port).m_ConnectionStatus = DeviceGeneralFailure;
            return FALSE;
        }

        (*(*this_).m_Port).SetFlag(PortFlag_DeviceConnected);
        (*(*this_).m_Port).m_ConnectionStatus = DeviceEnumerating;
        return TRUE;
    }
    pub unsafe fn BootDeviceReturning(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Port).HasFlag(PortFlag_SupportsReattach);
    }
    pub unsafe fn OldDevicePresent(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Port).HasFlag(PortFlag_DeviceConnected);
    }
    pub unsafe fn ConnectChangedOnResume(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Change: *mut USHORT = core::ptr::addr_of_mut!((*(*this_).m_Port).m_Current.StatusChange.PortChange.AsUshort16);

        if (*Change & (PC_CONNECT as u16)) != 0
        {
            *Change &= (!PC_CONNECT) as u16;
            (*(*this_).m_Port).m_SelectedFeature = (PORT_C_CONNECTION as u16);
            return TRUE;
        }

        if (*Change & (PC_SUSPEND as u16)) != 0
        {
            *Change &= (!PC_SUSPEND) as u16;
            (*(*this_).m_Port).m_SelectedFeature = (PORT_C_SUSPEND as u16);
            return TRUE;
        }

        return FALSE;
    }
    pub unsafe fn D3ColdEnabled(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*(*this_).m_Port).m_Child;
        let mut Enabled: BOOLEAN;

        Enabled = ((*Child).HasProperty(ChildProperty_AcpiAllowsD3Cold) != 0
            && (*Child).HasState(ChildState_D3ColdEnabledByDriver) != 0
            && !((*(*this_).m_Port).HasProperty(PortProperty_Removable) != 0)
            && (*Child).m_PowerState == PowerDeviceD3) as BOOLEAN;

        if Enabled != 0 {
            DPRINT!("Port %u device %p is in D3 cold\n", (*(*this_).m_Port).Number(), Child);
        }

        return Enabled;
    }
    pub unsafe fn NeedsDebounce(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((HubDriver.HasFlag(HubGlobal_PreventSuperSpeedDebounce)) == 0)
            && HubDriver.SuperSpeedDebounceVotes > 0) as BOOLEAN;
    }
    pub unsafe fn LinkInU0(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (HubLinkState((*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16) <= 2) as BOOLEAN;
    }
    pub unsafe fn PortPowered(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16 & (PS_POWER_30 as u16)) != 0) as BOOLEAN;
    }
    pub unsafe fn PollResetCompletion(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((((*(*this_).m_Port).m_ChangeAccumulator & (PC_RESET as u16)) != 0) && ((*(*(*this_).m_Port).m_Hub).HasFlag(HubFlag_DelayAfterResetComplete) != 0)) as BOOLEAN;
    }
    pub unsafe fn ReadPortBits(&mut self, Bits: PPSM_PORT_BITS) {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let Change: USHORT = (*(*this_).m_Port).m_Current.StatusChange.PortChange.AsUshort16;

        (*Bits).Connected = ((Status & (PS_CONNECTED as USHORT)) != 0) as BOOLEAN;
        (*Bits).Enabled = ((Status & (PS_ENABLED as USHORT)) != 0) as BOOLEAN;
        (*Bits).OverCurrent = ((Status & (PS_OVER_CURRENT as USHORT)) != 0) as BOOLEAN;
        (*Bits).OverCurrentChanged = ((Change & (PC_OVER_CURRENT as USHORT)) != 0) as BOOLEAN;
    }
}

impl DeviceMachine {
    pub unsafe fn NotifyPortDetached(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_DeviceGone);
    }
    pub unsafe fn RequestPortDisable(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_DisableRequest);
    }
    pub unsafe fn RequestPortSuspend(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_SuspendRequest);
    }
    pub unsafe fn RequestPortResume(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_ResumeRequest);
    }
    pub unsafe fn AskPortCycle(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_CycleRequest);
    }
    pub unsafe fn RequestPortReset(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_ResetRequest);
    }
    pub unsafe fn RequestPortWarmReset(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_WarmResetRequest);
    }
    pub unsafe fn RequestSuperSpeedDisable(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_DisableSuperSpeedRequest);
    }
    pub unsafe fn RequestU2Timeout(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_SetU2Timeout);
    }
    pub unsafe fn RequestHibernationPrep(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_HibernateRequest);
    }
    pub unsafe fn RequestU1Timeout(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_SetU1Timeout);
    }
}

impl HubPort {
    pub unsafe fn Create(Hub: *mut HubFdo, Info: *const HubPortInfo) -> *mut HubPort {
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut TimerConfig: WDF_TIMER_CONFIG = core::mem::zeroed();
        let mut Port: *mut HubPort;
        let mut Object: WDFOBJECT = core::ptr::null_mut();
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubPort);
        Attributes.ParentObject = ((*Hub).m_Device).cast();
        Attributes.ExecutionLevel = WdfExecutionLevelPassive as _; // C name; was 1
        Attributes.EvtCleanupCallback = Some(HubPort::EvtCleanup);
        Attributes.EvtDestroyCallback = Some(HubPort::EvtDestroy);

        Status = WdfObjectCreate(core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!(Object));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p port %u object creation failed 0x%lx\n", Hub, (*Info).PortNumber as core::ffi::c_uint, Status);
            return core::ptr::null_mut();
        }

        WdfObjectReferenceWithTag(((*Hub).m_Device).cast(), core::ptr::addr_of!(HubTagPort) as PVOID);

        Port = HubPort__new_in_0((HubGetPortContext(Object)) as *mut HubPort);
        (*Port).m_Object = Object;
        (*Port).m_Hub = Hub;
        (*Port).m_Info = *Info;
        (*Port).m_SelectedFeature = (HUB_FEATURE_NONE as u16);
        (*Port).m_D3ColdReconnectTimeout = PORT_RECONNECT_TIME;
        HubClearListEntry(core::ptr::addr_of_mut!((*Port).m_HubLink));

        Status = (*Port).m_Control.Create(Object, WdfDeviceGetIoTarget((*Hub).m_Device));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Port %u control request creation failed 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }

        (*Port).m_Machine.Initialize(Port, (*Port).IsUsb30());
        (*Port).m_Timer.Initialize(Some(HubPort::TimerFired), (Port).cast());

        if (((*Hub).HasFlag(HubFlag_DelayAfterResetComplete)) != 0) {
            WDF_TIMER_CONFIG_INIT(core::ptr::addr_of_mut!(TimerConfig), Some(HubPort::ResetPollFired));
            WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
            Attributes.ParentObject = Object;

            Status = WdfTimerCreate(
                core::ptr::addr_of_mut!(TimerConfig),
                core::ptr::addr_of_mut!(Attributes),
                core::ptr::addr_of_mut!((*Port).m_ResetPollTimer),
            );
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Port %u reset poll timer creation failed 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
                // goto Failed
                WdfObjectDelete(Object);
                return core::ptr::null_mut();
            }
        }

        (*Port).m_WorkItem = (*Hub).AllocateWorkItem();
        if (*Port).m_WorkItem.is_null() {
            DPRINT1!("Port %u work item allocation failed\n", (*Port).Number() as core::ffi::c_uint);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }

        DPRINT!("Hub %p created port %p number %u\n", Hub, Port, (*Port).Number());
        return Port;
    }
    pub unsafe fn FromObject(Object: WDFOBJECT) -> *mut HubPort {
        HubGetPortContext(Object)
    }
    pub unsafe extern "system" fn TimerFired(Context: PVOID) {
        (*(Context as *mut HubPort)).Post(PortEvent_TimerExpired);
    }
    pub unsafe extern "system" fn ResetPollFired(Timer: WDFTIMER) {
        (*HubGetPortContext(WdfTimerGetParentObject(Timer))).Post(PortEvent_ResetPollExpired);
    }
    pub unsafe extern "system" fn EvtCleanup(Object: WDFOBJECT) {
        let Port: *mut HubPort = HubGetPortContext(Object);

        if (*Port).m_WorkItem == core::ptr::null_mut() {
            return;
        }

        (*Port).Post(PortEvent_PortCleanup);
        (*(*Port).m_Hub).FlushAndDeleteWorkItem(core::ptr::addr_of_mut!((*Port).m_WorkItem));
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        let Port: *mut HubPort = HubGetPortContext(Object);

        if (*Port).m_Hub.is_null() {
            return;
        }

        (*Port).m_Timer.Cancel();
        KeFlushQueuedDpcs();

        WdfObjectDereferenceWithTag(((*(*Port).m_Hub).m_Device).cast(), HubTagPort.as_ptr() as PVOID);
    }
    pub unsafe extern "system" fn MachineWorkItem(DeviceObject: PDEVICE_OBJECT, Context: *mut core::ffi::c_void, WorkItem: PUCXHUB_WORKITEM) {
        let _ = DeviceObject;
        let _ = WorkItem;

        (*(Context as *mut HubPort)).m_Machine.__base0.SmContinueOnPassive();
    }
}
