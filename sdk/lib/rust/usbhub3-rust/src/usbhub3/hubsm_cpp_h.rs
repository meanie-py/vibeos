use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type M = HubMachine;
pub const HubMailboxMetadata: u16 = 16;
pub const HubMailboxOpcode: u16 = 17;
pub const HubMailboxDataWords: u32 = 16;
pub const HubMailboxBusy: u32 = 0x8000_0000;
pub const HubDromReadCommand: u32 = 0x8000_0024;
pub const HubDromHeaderWords: u32 = 4;
pub const HubDromLengthBias: u32 = 13;
pub const HubDromMinimumLength: u32 = 3;
pub const HubDromBusyLimit: u64 = 5u64 * 10 * 1000 * 1000;


















































































































impl HubMachine {
    pub unsafe fn Initialize(&mut self, Hub: *mut HubFdo, Kind: HubKind) {
        let this_: *mut Self = self;
        (*this_).m_Hub = Hub;
        (*this_).m_Kind = Kind;
        (*this_).m_Teardown = HubMachine_Teardown_Recover;
        (*this_).m_PowerUp = HubMachine_PowerUp_Start;
        (*this_).m_StatusRead = HubMachine_StatusRead_Change;
        (*this_).m_PortStatusReturn = core::ptr::addr_of!(HubMachine__NotListening);
        (*this_).m_ReleaseToUnconfigured = FALSE;
        (*this_).m_FullConfigRead = FALSE;
        (*this_).m_DromPollStart = 0;
        (*this_).m_DromIndex = 0;
        (*this_).m_DromWords = 0;
        (*this_).m_DromPhase = HubMachine_DromPhase_Header;
        (*this_).m_DromNext = core::ptr::addr_of!(HubMachine__QueryingErrata);

        (*this_).__base0.SmInitialize(core::ptr::addr_of!(HubMachine__AwaitingAddDevice));
    }
    pub unsafe fn SmReference(&mut self) {
        let this_: *mut Self = self;
        (*this_).ReferenceHub();
    }
    pub unsafe fn SmDereference(&mut self) {
        let this_: *mut Self = self;
        (*this_).DereferenceHub();
    }
    pub unsafe fn SmQueuePassive(&mut self) {
        let this_: *mut Self = self;
        (*this_).QueuePassiveWork();
    }
    pub unsafe fn OnAwaitingAddDevice(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_DeviceAdded {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        (*this_).SignalPnpEvent();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Unconfigured));
    }
    pub unsafe fn OnUnconfigured(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_PrepareHardware => {
                /* The root hub has no parent to ask */
                if (*this_).m_Kind == HubKind_Root {
                    return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Configuring) as *const SmState_HubMachine_HubEvent);
                }

                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__QueryingParentInfo) as *const SmState_HubMachine_HubEvent);
            }
            HubEvent_DeviceCleanup => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Deleted) as *const SmState_HubMachine_HubEvent);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnQueryingParentInfo(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_IoctlDone {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of_mut!(HubMachine__Configuring));
        } else if Event == HubEvent_IoctlFailed {
            return (*this_).FailStart(TRUE);
        } else {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }
    }
    pub unsafe fn OnConfiguring(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_CallSucceeded => {
                return (*this_).StartDromOrSkip(core::ptr::addr_of!(HubMachine__QueryingErrata));
            }

            HubEvent_CallFailed => {
                return (*this_).FailStart(TRUE);
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReconfiguring(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_CallSucceeded {
            /* A restart reads the DROM again, as the first start does */
            return (*this_).StartDromOrSkip(core::ptr::addr_of!(HubMachine__AwaitingD0) as *const SmState_HubMachine_HubEvent);
        } else if Event == HubEvent_CallFailed {
            return (*this_).FailStart(FALSE);
        } else {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }
    }
    pub unsafe fn OnDromRead(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_TransferFailed {
            return (*this_).FinishDrom();
        }

        SmMachine_HubMachine_HubEvent::SmUnhandled()
    }
    pub unsafe fn OnDromReadingFirstStatus(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                DPRINT!("Hub %p router mailbox status 0x%02lx\n", (*this_).m_Hub, ((*this_).MailboxValue() >> 24) & 0x3F);
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DromWritingMetadata) as _);
            }
            HubEvent_TransferFailed => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DromWritingMetadata) as _);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDromWritingMetadata(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_TransferDone {
            return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__DromSendingCommand);
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnDromSendingCommand(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_TransferDone {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        (*this_).m_DromPollStart = KeQueryInterruptTime();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DromReadingStatus));
    }
    pub unsafe fn OnDromReadingStatus(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_TransferDone {
            return (*this_).CheckDromStatus();
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnDromReadingWord(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_TransferDone {
            return (*this_).StoreDromWordAndContinue();
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnAwaitingD0(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_PortStatusRequest => {
                (*this_).FailPortStatus(FALSE);
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }

            HubEvent_D0Entry => {
                (*this_).AcquirePowerReference();
                return (*this_).StartPowerUp(HubMachine_PowerUp_Start);
            }

            HubEvent_ReleaseHardware => {
                (*this_).SignalPnpEvent();
                return SmMachine_HubMachine_HubEvent::SmTransition(
                    &HubMachine__Stopped as *const _ as *const SmState_HubMachine_HubEvent,
                );
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDown(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_PortStatusRequest => {
                (*this_).FailPortStatus(FALSE);
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }
            HubEvent_ResetRequested => {
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnStopped(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_PrepareHardware => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Reconfiguring));
            }

            HubEvent_DeviceCleanup => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Deleted));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingReleaseHardware(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_ReleaseHardware {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        (*this_).SignalPnpEvent();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Stopped));
    }
    pub unsafe fn OnAwaitingReleaseAfterFailure(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_ReleaseHardware {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        (*this_).SignalPnpEvent();
        return SmMachine_HubMachine_HubEvent::SmTransition(if (*this_).m_ReleaseToUnconfigured != 0 {
            core::ptr::addr_of!(HubMachine__Unconfigured) as *const SmState_HubMachine_HubEvent
        } else {
            core::ptr::addr_of!(HubMachine__Stopped) as *const SmState_HubMachine_HubEvent
        });
    }
    pub unsafe fn OnAwaitingStop(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_D0Exit => {
                (*this_).ReleasePowerReference();
                (*this_).SignalPnpEvent();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__RecycleSuspended));
            }

            HubEvent_D0ExitFinal => {
                (*this_).ReleasePowerReference();
                (*this_).QueueStopToDevices();
                (*this_).m_Teardown = HubMachine_Teardown_StopAfterReset;
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DevicesReleasing));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSurpriseRemoved(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_DeviceCleanup {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Deleted) as _);
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnPortsAcquiring(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_PortsAcquired {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        match (*this_).m_PowerUp {
            HubMachine_PowerUp_PostReset => {
                return (*this_).ReadStatus(HubMachine_StatusRead_LostChanges);
            }

            HubMachine_PowerUp_Resume => {
                (*this_).QueueResumeToDevices();
                (*this_).SignalPnpEvent();
            }

            HubMachine_PowerUp_ResumeInS0 => {
                (*this_).QueueResumeInS0ToDevices();
            }

            HubMachine_PowerUp_ResumeWithReset => {
                (*this_).QueueResumeWithResetToDevices();
                (*this_).SignalPnpEvent();
            }

            _ => {
                (*this_).QueueStartToDevices();
            }
        }

        return SmMachine_HubMachine_HubEvent::SmTransition((core::ptr::addr_of!(HubMachine__DevicesAcquiring) as usize as *const core::ffi::c_void).cast());
    }
    pub unsafe fn OnDevicesAcquiring(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_DevicesAcquired {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        match (*this_).m_PowerUp {
            HubMachine_PowerUp_Start => {
                (*this_).SignalPnpEvent();
                return (*this_).ReadStatus(HubMachine_StatusRead_LostChanges);
            }
            HubMachine_PowerUp_ResumeInS0 => {
                (*this_).QueueFakeStatusChangeToPorts();
                (*this_).SignalPnpEvent();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__NotListening) as _);
            }
            HubMachine_PowerUp_ResumeResetFailed => {
                (*this_).QueueStopToPorts();
                (*this_).m_Teardown = HubMachine_Teardown_ResumeFailed;
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__PortsReleasing) as _);
            }
            _ => {
                return (*this_).ReadStatus(HubMachine_StatusRead_LostChanges);
            }
        }
    }
    pub unsafe fn OnListening(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_ResetRequested => {
                (*this_).AcquirePowerReference();
                return (*this_).QuiesceWithInterrupt(HubMachine_Teardown_Recover);
            }

            HubEvent_D0Exit => {
                return (*this_).QuiesceWithInterrupt(HubMachine_Teardown_Suspend);
            }

            HubEvent_D0ExitFinal => {
                return (*this_).QuiesceWithInterrupt(HubMachine_Teardown_Stop);
            }

            HubEvent_InterruptDone => {
                (*this_).AcquirePowerReference();
                match (*this_).CheckHubChangeBit() {
                    HubCheck_Yes => {
                        return (*this_).ReadStatus(HubMachine_StatusRead_Change);
                    }

                    HubCheck_Error => {
                        return (*this_).HandleHubStatusFault();
                    }

                    _ => {
                        (*this_).QueueStatusChangeToPorts();
                        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__NotListening));
                    }
                }
            }

            HubEvent_InterruptFailed => {
                (*this_).AcquirePowerReference();
                if (((*this_).IsDepthZero()) != 0) || (((*this_).PipeResetLimitReached()) != 0) {
                    return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
                }

                (*this_).ResetStatusChangePipe();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ResettingPipe));
            }

            HubEvent_PortStatusRequest => {
                return (*this_).ReadPortStatus(core::ptr::addr_of!(HubMachine__Listening));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnNotListening(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_ResetRequested => {
                (*this_).m_Teardown = HubMachine_Teardown_Recover;
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingInterruptEnable) as _);
            }

            HubEvent_D0Exit => {
                (*this_).ReleasePowerReference();
                (*this_).m_Teardown = HubMachine_Teardown_Suspend;
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingInterruptEnable) as _);
            }

            HubEvent_D0ExitFinal => {
                (*this_).ReleasePowerReference();
                (*this_).m_Teardown = HubMachine_Teardown_Stop;
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingInterruptEnable) as _);
            }

            HubEvent_PortsEnableInterrupt => {
                return (*this_).SendInterrupt(TRUE);
            }

            HubEvent_PortStatusRequest => {
                return (*this_).ReadPortStatus(core::ptr::addr_of!(HubMachine__NotListening) as _);
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReadingPortStatus(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                (*this_).ReplyPortStatus();
                return SmMachine_HubMachine_HubEvent::SmTransition((*this_).m_PortStatusReturn);
            }
            HubEvent_TransferFailed => {
                (*this_).FailPortStatus(FALSE);
                return SmMachine_HubMachine_HubEvent::SmTransition((*this_).m_PortStatusReturn);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReadingHubStatus(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                if (*this_).m_StatusRead == HubMachine_StatusRead_LostChanges {
                    return (*this_).HandleHubChange((*this_).LostHubChange());
                }

                if (*this_).m_StatusRead == HubMachine_StatusRead_OverCurrent {
                    if (*this_).OverCurrentCleared() != 0 {
                        return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
                    }

                    return (*this_).OverCurrentError();
                }

                match (*this_).SelectHubChange() {
                    HubCheck_Yes => {
                        (*this_).AckHubChange();
                        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AckingHubChange) as _);
                    }

                    HubCheck_Error => {
                        return (*this_).HandleHubStatusFault();
                    }

                    _ => {
                        return (*this_).SendInterrupt(TRUE);
                    }
                }
            }

            HubEvent_TransferFailed => {
                if (*this_).m_StatusRead == HubMachine_StatusRead_OverCurrent {
                    return (*this_).OverCurrentError();
                }

                return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAckingHubChange(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                return (*this_).HandleHubChange((*this_).PendingHubChange());
            }
            HubEvent_TransferFailed => {
                return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingOverCurrentTimer(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_TimerFired {
            return (*this_).ReadStatus(HubMachine_StatusRead_OverCurrent);
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnResettingPipe(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_PipeResetDone => {
                return (*this_).SendInterrupt(FALSE);
            }
            HubEvent_PipeResetFailed => {
                return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDrainingInterruptRefs(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_InterruptDone | HubEvent_InterruptFailed => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingInterruptRefs));
            }
            HubEvent_PortsInterruptReleased => {
                (*this_).CancelStatusChangeRead();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__CancelingInterrupt));
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnCancelingInterrupt(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == HubEvent_InterruptDone) || (Event == HubEvent_InterruptFailed) {
            return (*this_).AfterInterruptQuiet();
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnAwaitingInterruptRefs(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_PortsInterruptReleased {
            return (*this_).AfterInterruptQuiet();
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnAwaitingInterruptEnable(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_PortsEnableInterrupt {
            return (*this_).QuiesceWithoutInterrupt((*this_).m_Teardown);
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnDevicesReleasing(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_DevicesReleased {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        match (*this_).m_Teardown {
            HubMachine_Teardown_Stop => {
                (*this_).QueueStopToPorts();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__PortsReleasing));
            }

            HubMachine_Teardown_Suspend => {
                (*this_).QueueSuspendToPorts();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__PortsReleasing));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingReleaseHardware));
            }
        }
    }
    pub unsafe fn OnPortsReleasing(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_PortsReleased {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        if (*this_).m_Teardown == HubMachine_Teardown_Stop {
            return SmMachine_HubMachine_HubEvent::SmTransition(
                &HubMachine__AwaitingReleaseHardware as *const _ as *const SmState_HubMachine_HubEvent,
            );
        } else if (*this_).m_Teardown == HubMachine_Teardown_Suspend {
            (*this_).SignalPnpEvent();
            return SmMachine_HubMachine_HubEvent::SmTransition(
                &HubMachine__Suspended as *const _ as *const SmState_HubMachine_HubEvent,
            );
        } else {
            (*this_).QueueResetToPorts();
            return SmMachine_HubMachine_HubEvent::SmTransition(
                &HubMachine__PortsResetting as *const _ as *const SmState_HubMachine_HubEvent,
            );
        }
    }
    pub unsafe fn OnPortsResetting(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != HubEvent_PortsResetReleased {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        match (*this_).m_Teardown {
            HubMachine_Teardown_Fatal => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReportingFailure));
            }

            HubMachine_Teardown_ResumeFailed => {
                (*this_).SignalPnpEvent();
                (*this_).InitializeResetCount();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__HubResetting));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__CheckingRecoveryLimit));
            }
        }
    }
    pub unsafe fn OnHubResetting(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_ResetDone => {
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__ReconfiguringAfterReset);
            }

            HubEvent_ResetFailed => {
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__LoggingReset);
            }

            HubEvent_ResetFailedOnRemoval => {
                (*this_).ArmResetRetryTimer();
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__AwaitingResetRetry);
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingResetRetry(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TimerFired => {
                if (*this_).ResetLimitReached() != 0 {
                    return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReportingFailure) as _);
                }

                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__HubResetting) as _);
            }
            HubEvent_PortStatusRequest => {
                (*this_).FailPortStatus(TRUE);
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }
            HubEvent_ResetRequested => {
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReconfiguringAfterReset(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_CallSucceeded => {
                return (*this_).StartPowerUp(HubMachine_PowerUp_PostReset);
            }
            HubEvent_CallFailed => {
                return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResettingOnResume(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_ResetDone => {
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__ReconfiguringAfterResume);
            }
            HubEvent_ResetFailed | HubEvent_ResetFailedOnRemoval => {
                return (*this_).ResumeResetFailed();
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReconfiguringAfterResume(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_CallSucceeded {
            return (*this_).StartPowerUp(HubMachine_PowerUp_ResumeWithReset);
        } else if Event == HubEvent_CallFailed {
            return (*this_).ResumeResetFailed();
        } else {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }
    }
    pub unsafe fn OnCheckingPowerLoss(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                return (*this_).StartPowerUp(HubMachine_PowerUp_Resume);
            }
            HubEvent_TransferFailed => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ResettingOnResume));
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAsleep(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_PortStatusRequest => {
                (*this_).FailPortStatus(TRUE);
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }

            HubEvent_ResetRequested => {
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }

            HubEvent_ReleaseHardware => {
                (*this_).QueueStopAfterSuspendToDevices();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingStopAfterSuspend));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSuspended(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_ResetRequested => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__SuspendedResetPending));
            }

            HubEvent_PortStatusRequest => {
                (*this_).ReplyPortStatus();
                return SmMachine_HubMachine_HubEvent::SmHandled();
            }

            HubEvent_D0Entry => {
                (*this_).AcquirePowerReference();
                return (*this_).StartPowerUp(HubMachine_PowerUp_ResumeInS0);
            }

            HubEvent_D0EntryFromSx => {
                (*this_).AcquirePowerReference();
                if (*this_).WasResetByParent() != 0 {
                    return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReconfiguringAfterResume));
                }

                return (*this_).CheckPowerLoss();
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnRecycleSuspended(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != HubEvent_D0Entry) && (Event != HubEvent_D0EntryFromSx) {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        (*this_).AcquirePowerReference();
        (*this_).SignalPnpEvent();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingStop));
    }
    pub unsafe fn OnSuspendedResetPending(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != HubEvent_D0Entry) && (Event != HubEvent_D0EntryFromSx) {
            return SmMachine_HubMachine_HubEvent::SmUnhandled();
        }

        let _ = (*this_).WasResetByParent();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ResettingOnResume));
    }
    pub unsafe fn OnAwaitingStopAfterSuspend(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_DevicesStoppedAfterSuspend {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__SurpriseRemoved) as _);
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnReadingHubDescriptor(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                if (*this_).ParseHubDescriptor() == 0 {
                    return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
                }

                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingStandardStatus));
            }

            HubEvent_TransferFailed => {
                if (*this_).DescriptorRetriesExhausted() != 0 {
                    return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
                }

                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingDescriptorRetry));
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingDescriptorRetry(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == HubEvent_TimerFired {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingHubDescriptor));
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnReadingStandardStatus(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                if (*this_).ParsePowerStatus() == 0 {
                    return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
                }

                (*this_).m_FullConfigRead = FALSE;
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingConfigDescriptor) as _);
            }

            HubEvent_TransferFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }

            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReadingConfigDescriptor(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                if (*this_).m_FullConfigRead == 0 && (*this_).ConfigDescriptorTruncated() != 0 {
                    (*this_).m_FullConfigRead = TRUE;
                    return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingConfigDescriptor));
                }

                if (*this_).CacheConfigDescriptor() == 0 {
                    return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
                }

                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__UpdatingController));
            }
            HubEvent_TransferFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnUpdatingController(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_IoctlDone => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__SettingConfiguration));
            }
            HubEvent_IoctlFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSettingConfiguration(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_ConfigurationSet => {
                if (*this_).m_Kind == HubKind_Usb30 {
                    return SmMachine_HubMachine_HubEvent::SmTransition(
                        core::ptr::addr_of!(HubMachine__FinishingConfiguration) as _,
                    );
                }

                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallSucceeded);
            }
            HubEvent_ConfigurationFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnFinishingConfiguration(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == HubEvent_CallSucceeded) || (Event == HubEvent_CallFailed) {
            return SmMachine_HubMachine_HubEvent::SmReturn(Event);
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn OnReadingRootHubInfo(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_IoctlDone => {
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingRootHub20Ports));
            }
            HubEvent_IoctlFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReadingRootHub20Ports(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_IoctlDone => {
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__ReadingRootHub30Ports);
            }
            HubEvent_IoctlFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReadingRootHub30Ports(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_IoctlDone => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallSucceeded);
            }
            HubEvent_IoctlFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnProgrammingHubDepth(&mut self, Event: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            HubEvent_TransferDone => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallSucceeded);
            }
            HubEvent_TransferFailed => {
                return SmMachine_HubMachine_HubEvent::SmReturn(HubEvent_CallFailed);
            }
            _ => {
                return SmMachine_HubMachine_HubEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterQueryingParentInfo(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetParentInfo();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterConfiguring(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).QueryControllerInfo();

        if (*this_).m_Kind == HubKind_Root {
            return SmMachine_HubMachine_HubEvent::SmCall(
                &HubMachine__ReadingRootHubInfo as *const _ as *const SmState_HubMachine_HubEvent,
            );
        }

        return (*this_).StartHubConfiguration();
    }
    pub unsafe fn EnterReconfiguring(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Kind == HubKind_Root {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingD0) as _);
        }

        return (*this_).StartHubConfiguration();
    }
    pub unsafe fn EnterDromReadingFirstStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadDromRegister(HubMailboxOpcode);
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterDromWritingMetadata(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let Count: ULONG = min(HubMailboxDataWords, (*this_).m_DromWords - (*this_).m_DromIndex);
        let Metadata: ULONG = (((*this_).m_DromIndex & 0x1FFF) << 2) | ((Count & 0x1F) << 15);

        (*this_).WriteDromRegister(HubMailboxMetadata, Metadata);
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterDromSendingCommand(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).WriteDromRegister(HubMailboxOpcode, HubDromReadCommand);
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterDromReadingStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadDromRegister(HubMailboxOpcode);
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterDromReadingWord(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadDromRegister(((*this_).m_DromIndex % HubMailboxDataWords) as USHORT);
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterQueryingErrata(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).QueryErrataFlags();

        if (((*this_).CreateChildPorts()) == 0) {
            return (*this_).FailStart(TRUE);
        }

        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingD0));
    }
    pub unsafe fn EnterSignalPnp(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpEvent();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterCheckingRecoveryLimit(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).RecoveryLimitReached() == 0 {
            (*this_).InitializeResetCount();
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__HubResetting) as _);
        }

        if (*this_).IsInBootPath() != 0 {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Halted) as _);
        }

        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReportingFailure) as _);
    }
    pub unsafe fn EnterReportingFailure(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReportFailureToPnp();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingStop));
    }
    pub unsafe fn EnterHalted(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).BugcheckBootHub();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterHubResetting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResetHub();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterLoggingReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).LogResetRecovery();
        (*this_).ArmResetRetryTimer();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingResetRetry) as *const SmState_HubMachine_HubEvent);
    }
    pub unsafe fn EnterReconfiguringAfterReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).LogResetRecovery();
        return (*this_).CallHubDepthOr(HubMachine_PowerUp_PostReset);
    }
    pub unsafe fn EnterReconfiguringAfterResume(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallHubDepthOr(HubMachine_PowerUp_ResumeWithReset);
    }
    pub unsafe fn EnterSuspendedResetPending(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).AcquirePowerReference();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterReadingHubDescriptor(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetHubDescriptor();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterAwaitingDescriptorRetry(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartDescriptorRetryTimer();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterReadingStandardStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetStandardStatus();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterReadingConfigDescriptor(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetConfigDescriptor((*this_).m_FullConfigRead);
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterUpdatingController(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UpdateControllerHubInfo();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterSettingConfiguration(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SelectHubConfiguration();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterFinishingConfiguration(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_HubMachine_HubEvent::SmCall(core::ptr::addr_of!(HubMachine__ProgrammingHubDepth) as _);
    }
    pub unsafe fn EnterReadingRootHubInfo(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).QueryControllerInfo();
        (*this_).GetRootHubInfo();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterReadingRootHub20Ports(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetRootHub20Ports();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterReadingRootHub30Ports(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetRootHub30Ports();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn EnterProgrammingHubDepth(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SetHubDepth();
        return SmMachine_HubMachine_HubEvent::SmHandled();
    }
    pub unsafe fn StartHubConfiguration(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).InitializeDescriptorRetries();
        return SmMachine_HubMachine_HubEvent::SmCall(core::ptr::addr_of!(HubMachine__ReadingHubDescriptor) as _);
    }
    pub unsafe fn FailStart(&mut self, FirstStart: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpFailure();
        (*this_).m_ReleaseToUnconfigured = FirstStart;
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of_mut!(HubMachine__AwaitingReleaseAfterFailure));
    }
    pub unsafe fn StartDromOrSkip(&mut self, Next: *const SmState_HubMachine_HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_DromNext = Next;

        if (*this_).IsDromReadWanted() == 0 {
            return SmMachine_HubMachine_HubEvent::SmTransition(Next);
        }

        (*this_).m_DromPhase = HubMachine_DromPhase_Header;
        (*this_).m_DromIndex = 0;
        (*this_).m_DromWords = HubDromHeaderWords;
        (*this_).UseDromHeaderBuffer();

        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DromReadingFirstStatus));
    }
    pub unsafe fn CheckDromStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if ((*this_).MailboxValue() & HubMailboxBusy) == 0 {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of_mut!(HubMachine__DromReadingWord));
        }

        if KeQueryInterruptTime() - (*this_).m_DromPollStart <= HubDromBusyLimit {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of_mut!(HubMachine__DromReadingStatus));
        }

        DPRINT1!("Hub %p router still busy after 5 s, DROM read stopped at DWORD %lu\n", (*this_).m_Hub, (*this_).m_DromIndex);
        return (*this_).FinishDrom();
    }
    pub unsafe fn StartDromWords(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let DataLength: ULONG = (*this_).DromDataLength();
        let mut TotalBytes: ULONG;

        if DataLength < HubDromMinimumLength {
            DPRINT1!("Hub %p router DROM length %lu is too short\n", (*this_).m_Hub, DataLength);
            return (*this_).FinishDrom();
        }

        TotalBytes = DataLength + HubDromLengthBias;
        if (*this_).AllocateDromBuffer(TotalBytes) == 0 {
            return (*this_).FinishDrom();
        }

        (*this_).m_DromPhase = HubMachine_DromPhase_Full;
        (*this_).m_DromIndex = 0;
        (*this_).m_DromWords = (TotalBytes + core::mem::size_of::<ULONG>() as ULONG - 1)
            / core::mem::size_of::<ULONG>() as ULONG;
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DromWritingMetadata) as _);
    }
    pub unsafe fn StoreDromWordAndContinue(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StoreDromWord((*this_).m_DromIndex);
        (*this_).m_DromIndex += 1;

        if ((*this_).m_DromIndex < (*this_).m_DromWords) && ((*this_).m_DromIndex % HubMailboxDataWords) != 0 {
            return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__DromReadingWord);
        }

        if (*this_).m_DromPhase == HubMachine_DromPhase_Header {
            return (*this_).StartDromWords();
        }

        if (*this_).m_DromIndex < (*this_).m_DromWords {
            return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__DromWritingMetadata);
        }

        return (*this_).FinishDrom();
    }
    pub unsafe fn FinishDrom(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_DromPhase == HubMachine_DromPhase_Full && (*this_).m_DromIndex >= (*this_).m_DromWords {
            (*this_).ParseDromIdentity();
        }

        (*this_).ReleaseDromBuffer();
        (*this_).m_DromPhase = HubMachine_DromPhase_Header;
        (*this_).m_DromIndex = 0;
        (*this_).m_DromWords = 0;
        return SmMachine_HubMachine_HubEvent::SmTransition((*this_).m_DromNext);
    }
    pub unsafe fn StartPowerUp(&mut self, Kind: PowerUp) -> SM_RESULT {
        let this_: *mut Self = self;
        match Kind {
            HubMachine_PowerUp_Resume => {
                (*this_).QueueResumeToPorts();
            }

            HubMachine_PowerUp_ResumeInS0 => {
                (*this_).QueueResumeInS0ToPorts();
            }

            HubMachine_PowerUp_ResumeWithReset => {
                (*this_).LogResetOnResume();
                (*this_).QueueResumeWithResetToPorts();
            }

            _ => {
                (*this_).AllowHubReset();
                (*this_).QueueStartToPorts();
            }
        }

        (*this_).m_PowerUp = Kind;
        SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__PortsAcquiring)
    }
    pub unsafe fn ReadStatus(&mut self, Purpose: HubMachine_StatusRead) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetHubStatus();
        (*this_).m_StatusRead = Purpose;
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingHubStatus));
    }
    pub unsafe fn HandleHubChange(&mut self, Change: HubChange) -> SM_RESULT {
        let this_: *mut Self = self;
        match Change {
            HubChange_OverCurrent => {
                (*this_).ArmOverCurrentTimer();
                return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__AwaitingOverCurrentTimer) as _);
            }

            HubChange_OverCurrentCleared => {
                return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
            }

            HubChange_Error => {
                return (*this_).HandleHubStatusFault();
            }

            _ => {
                return (*this_).SendInterrupt(TRUE);
            }
        }
    }
    pub unsafe fn HandleHubStatusFault(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IsErrorFatal() != 0 {
            return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
        }

        return (*this_).SendInterrupt(TRUE);
    }
    pub unsafe fn OverCurrentError(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IsErrorFatal() != 0 {
            return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Fatal);
        }

        return (*this_).QuiesceWithoutInterrupt(HubMachine_Teardown_Recover);
    }
    pub unsafe fn SendInterrupt(&mut self, ClearPipeResets: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReleasePowerReference();
        (*this_).StartStatusChangeRead();
        if ClearPipeResets != 0 {
            (*this_).ClearPipeResetCount();
        }

        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__Listening));
    }
    pub unsafe fn QuiesceWithInterrupt(&mut self, Reason: Teardown) -> SM_RESULT {
        let this_: *mut Self = self;
        let released: BOOLEAN = (*this_).PortInterruptRefsReleased();

        if Reason == HubMachine_Teardown_Recover {
            (*this_).QueueSurpriseRemovalToPorts();
        }

        (*this_).m_Teardown = Reason;

        if released == 0 {
            return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DrainingInterruptRefs) as *const SmState_HubMachine_HubEvent);
        }

        (*this_).CancelStatusChangeRead();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__CancelingInterrupt) as *const SmState_HubMachine_HubEvent);
    }
    pub unsafe fn QuiesceWithoutInterrupt(&mut self, Reason: Teardown) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Reason == HubMachine_Teardown_Recover) || (Reason == HubMachine_Teardown_Fatal) {
            (*this_).QueueSurpriseRemovalToPorts();
        }

        (*this_).m_Teardown = Reason;

        if (*this_).PortInterruptRefsReleased() == 0 {
            return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__AwaitingInterruptRefs);
        }

        return (*this_).AfterInterruptQuiet();
    }
    pub unsafe fn AfterInterruptQuiet(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).m_Teardown {
            HubMachine_Teardown_Stop => {
                (*this_).QueueStopToDevices();
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__DevicesReleasing as *const _ as *const SmState_HubMachine_HubEvent);
            }

            HubMachine_Teardown_Suspend => {
                (*this_).QueueSuspendToDevices();
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__DevicesReleasing as *const _ as *const SmState_HubMachine_HubEvent);
            }

            _ => {
                (*this_).QueueStopToPorts();
                return SmMachine_HubMachine_HubEvent::SmTransition(&HubMachine__PortsReleasing as *const _ as *const SmState_HubMachine_HubEvent);
            }
        }
    }
    pub unsafe fn ReadPortStatus(&mut self, ReturnTo: *const SmState_HubMachine_HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).GetPortStatus();
        (*this_).m_PortStatusReturn = ReturnTo;
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__ReadingPortStatus));
    }
    pub unsafe fn ResumeResetFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).LogResetOnResume();
        (*this_).QueueResumeWithResetToDevices();
        (*this_).m_PowerUp = HubMachine_PowerUp_ResumeResetFailed;
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__DevicesAcquiring) as _);
    }
    pub unsafe fn CheckPowerLoss(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Kind == HubKind_Root {
            return (*this_).StartPowerUp(HubMachine_PowerUp_Resume);
        }

        (*this_).GetHubDescriptor();
        return SmMachine_HubMachine_HubEvent::SmTransition(core::ptr::addr_of!(HubMachine__CheckingPowerLoss));
    }
    pub unsafe fn CallHubDepthOr(&mut self, Kind: PowerUp) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Kind == HubKind_Usb30 {
            return SmMachine_HubMachine_HubEvent::SmCall(core::ptr::addr_of!(HubMachine__ProgrammingHubDepth) as _);
        }

        return (*this_).StartPowerUp(Kind);
    }
}
