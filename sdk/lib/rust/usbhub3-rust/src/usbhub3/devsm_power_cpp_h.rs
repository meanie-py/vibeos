use crate::prelude::*;
use core::ffi::c_void;









































impl DeviceMachine {
    pub unsafe fn GoUnconfiguredOn(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UnconfiguredOn);
    }
    pub unsafe fn OnUnconfiguredOn(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientResetPipe | DsmEvent_ClientClearStall | DsmEvent_ClientSetInterface | DsmEvent_ClientSyncResetPipe => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).SignalQueryText();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientCyclePort => {
                (*this_).CyclePortForClient();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NoPingResponse => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of_mut!(DeviceMachine__SuspendingPort), Some(DeviceMachine::UnconfiguredSuspendedForHub));
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).m_Resume = Some(DeviceMachine::GoUnconfiguredOn);
                return (*this_).Request(core::ptr::addr_of_mut!(DeviceMachine__RequestingCritical), Some(DeviceMachine::GetDescriptorForHub),
                               Some(DeviceMachine::HubDescriptorDone));
            }

            DsmEvent_ClientUnconfigure => {
                return (*this_).Request(core::ptr::addr_of_mut!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetNullConfiguration),
                               Some(DeviceMachine::UnconfiguredByClient));
            }

            DsmEvent_ClientResetDevice => {
                return (*this_).ReenumForClientUnconfigured();
            }

            DsmEvent_ClientSelectConfig => {
                (*this_).m_FromConfigured = FALSE;
                return (*this_).AtPassive(Some(DeviceMachine::SelectConfigValidate));
            }

            DsmEvent_PdoPowerDown => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of_mut!(DeviceMachine__SuspendingUnconfigured));
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_LpmSettingChanged => {
                (*this_).m_Resume = Some(DeviceMachine::GoUnconfiguredOn);
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of_mut!(DeviceMachine__SettingU2Timeout));
            }

            DsmEvent_PdoPowerDownFinal => {
                if (*this_).DisableWhenUnused() != 0 {
                    return (*this_).Wait(core::ptr::addr_of_mut!(DeviceMachine__DisablingDevice), Some(DeviceMachine::UnconfiguredDisabledForStop));
                }

                (*this_).SignalPnpWaiter();
                (*this_).ForceResetOnNextStart();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of_mut!(DeviceMachine__StoppedReady));
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(core::ptr::addr_of_mut!(DeviceMachine__UnconfiguredOn));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn UnconfiguredSuspendedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault => {
                (*this_).DereferenceDevicePower();
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_PortSuspendDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UnconfiguredHubSuspended);
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn UnconfiguredDisabledForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::UnconfiguredPortOffForStop));
    }
    pub unsafe fn UnconfiguredPortOffForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Stopped);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterSuspendingUnconfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ClearResetAtResume();
        return (*this_).CallStep(Some(DeviceMachine::SuspendStart));
    }
    pub unsafe fn OnSuspendingUnconfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded | DsmEvent_Failed => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__SuspendedUnconfigured));
            }

            DsmEvent_HubSuspending => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__UnconfiguredHubSuspended));
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).DetachUnconfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterSuspended(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__DeviceSuspended));
    }
    pub unsafe fn OnSuspendedUnconfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientSetInterface | DsmEvent_ClientResetPipe | DsmEvent_ClientSyncResetPipe | DsmEvent_ClientUnconfigure | DsmEvent_ClientSelectConfig | DsmEvent_ClientResetDevice | DsmEvent_ClientClearStall => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NoPingResponse => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).SignalQueryText();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientCyclePort => {
                (*this_).CyclePortForClient();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NeedsReenumeration => {
                return (*this_).ReenumForResume(FALSE);
            }

            DsmEvent_ResumeDone => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UnconfiguredOn);
            }

            DsmEvent_PdoCleanup => {
                (*this_).m_EndpointsConfigured = FALSE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDeleteForgetAndPark));
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_HubStopping => {
                (*this_).m_EndpointsConfigured = FALSE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDropPowerAndPark));
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(&DeviceMachine__SuspendedUnconfigured);
            }

            DsmEvent_HubStoppingAfterSuspend => {
                (*this_).m_EndpointsConfigured = FALSE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalAckAndPark));
            }

            DsmEvent_PortFault => {
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_PdoPreStart => {
                return (*this_).Wait(&DeviceMachine__DisablingDevice, Some(DeviceMachine::UnconfiguredDisabledForRestart));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn UnconfiguredDisabledForRestart(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).ReenumForPreStart();
    }
    pub unsafe fn OnUnconfiguredHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_NeedsReenumeration => {
                return (*this_).ReenumForHubResume(FALSE);
            }

            DsmEvent_ResumedWithHub => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__UnconfiguredOn));
            }

            DsmEvent_SuspendedAfterHubResume => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ResumingPort), Some(DeviceMachine::UnconfiguredResumedWithHub));
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn UnconfiguredResumedWithHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResumeDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UnconfiguredOn);
            }

            DsmEvent_PortFault | DsmEvent_PortResumeTimeout | DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ArmForWakeWanted() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::AbortDeviceIo),
                           Some(DeviceMachine::SuspendIoAborted));
        }

        (*this_).m_AfterPurge = Some(DeviceMachine::SuspendPortPlain);
        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::PurgeIoForSuspend),
                       Some(DeviceMachine::SuspendIoPurged));
    }
    pub unsafe fn SuspendIoAborted(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_ControllerIoctlDone) && (Event != DsmEvent_ControllerIoctlFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingCritical),
            Some(DeviceMachine::ArmForWake),
            Some(DeviceMachine::SuspendArmed),
        );
    }
    pub unsafe fn SuspendArmed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                (*this_).m_AfterPurge = Some(DeviceMachine::SuspendPortArmed);
            }

            DsmEvent_TransferFailed => {
                (*this_).m_AfterPurge = Some(DeviceMachine::SuspendPortArmFailed);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingCritical),
            Some(DeviceMachine::PurgeIoForSuspend),
            Some(DeviceMachine::SuspendIoPurged),
        );
    }
    pub unsafe fn SuspendIoPurged(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__SuspendingPort) as *const SmState_DeviceMachine_DsmEvent,
            (*this_).m_AfterPurge,
        );
    }
    pub unsafe fn SuspendPortPlain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::SuspendEndedForHub));
            }
            DsmEvent_PortFault => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendPortArmed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault => {
                (*this_).FinishWaitWake();
                return (*this_).EndWith(DsmEvent_Failed);
            }

            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::SuspendEndedForHub));
            }

            DsmEvent_PortSuspendDone => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }

            DsmEvent_PortDetached => {
                (*this_).FinishWaitWake();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendPortArmFailed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault | DsmEvent_PortSuspendDone => {
                (*this_).FinishWaitWake();
                return (*this_).EndWith(DsmEvent_Failed);
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::SuspendEndedForHub));
            }
            DsmEvent_PortDetached => {
                (*this_).FinishWaitWake();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendEndedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone | DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).EndWith(DsmEvent_HubSuspending);
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDeviceSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortNowEnabledOnReconnect => {
                (*this_).MarkResetAtResume();
                (*this_).RequestPortResume();
                return (*this_).SuspendedResumedByPort();
            }

            DsmEvent_HubSuspending => {
                (*this_).m_D3Cold = FALSE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__SuspendedHubSuspended));
            }

            DsmEvent_PdoPowerUp => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ResumingPort), Some(DeviceMachine::SuspendedPortResumed));
            }

            DsmEvent_PortResumeDone => {
                (*this_).RequestPortResume();
                return (*this_).SuspendedResumedByPort();
            }

            DsmEvent_PortNowDisabled => {
                (*this_).MarkResetAtResume();
                (*this_).RequestPortResume();
                (*this_).FinishWaitWake();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__OffAfterD3Cold));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendedResumedByPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).DeviceArmedForWake() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::StartDeviceIo), Some(DeviceMachine::SuspendedIoStartedOnWake));
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__SuspendingPort), Some(DeviceMachine::SuspendedBackDown));
    }
    pub unsafe fn SuspendedIoStartedOnWake(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_ControllerIoctlDone) && (Event != DsmEvent_ControllerIoctlFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AwaitingPowerUpAfterWake as *const _);
    }
    pub unsafe fn SuspendedBackDown(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__DeviceSuspended));
            }

            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::SuspendedPortDownForHub));
            }

            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            DsmEvent_PortFault => {
                return (*this_).EndWith(DsmEvent_PortFault);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendedPortDownForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone => {
                (*this_).m_D3Cold = FALSE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__SuspendedHubSuspended);
            }
            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault => {
                (*this_).DereferenceDevicePower();
                return (*this_).EndWith(DsmEvent_PortFault);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendedPortResumed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault | DsmEvent_PortResumeTimeout | DsmEvent_PortResumeAbortedForSuspend => {
                (*this_).SignalPnpWaiter();
                return (*this_).EndWith(DsmEvent_PortFault);
            }

            DsmEvent_PortResumeDone => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::StartDeviceIo),
                    Some(DeviceMachine::SuspendedIoStarted),
                );
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                (*this_).MarkResetAtResume();
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendedIoStarted(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_ControllerIoctlDone) && (Event != DsmEvent_ControllerIoctlFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).DisarmOnResume() != 0 {
            (*this_).FinishWaitWake();
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::DisarmWake),
                Some(DeviceMachine::SuspendedDisarmed),
            );
        }

        return (*this_).SuspendedResumeDone();
    }
    pub unsafe fn SuspendedDisarmed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).SuspendedResumeDone();
    }
    pub unsafe fn SuspendedResumeDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ResetOnResumeFromS0() != 0 {
            return (*this_).SuspendedNeedsReset();
        }

        if (*this_).ResetAtResumeMarked() != 0 {
            return (*this_).EndWith(DsmEvent_NeedsReenumeration);
        }

        return (*this_).EndWith(DsmEvent_ResumeDone);
    }
    pub unsafe fn SuspendedNeedsReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ForceResetOnNextStart();
        (*this_).MarkResetAtResume();
        return (*this_).EndWith(DsmEvent_NeedsReenumeration);
    }
    pub unsafe fn EnterAwaitingPowerUpAfterWake(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).FinishWaitWake();
        (*this_).MarkSystemWakeSource();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnAwaitingPowerUpAfterWake(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PdoPowerUp {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::DisarmWake),
                           Some(DeviceMachine::SuspendedDisarmed));
        } else if Event == DsmEvent_HubSuspending {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::PurgeIoForSuspend),
                           Some(DeviceMachine::SuspendedPurgedAfterWake));
        } else if Event == DsmEvent_HubStopping {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::SuspendedPortOffForStop));
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn SuspendedPurgedAfterWake(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).RequestPortSuspend();
        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__AwaitingPort),
            Some(DeviceMachine::SuspendedPortDownForHub),
        );
    }
    pub unsafe fn SuspendedPortOffForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).EndWith(DsmEvent_HubStopping);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSuspendedHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_NeedsReenumeration => {
                if (*this_).m_D3Cold != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__OffAfterD3Cold));
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingPowerUpForReset));
            }

            DsmEvent_ResumedWithHub => {
                if (*this_).m_D3Cold != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__OffAfterD3Cold));
                }

                return (*this_).SuspendedResumedByPort();
            }

            DsmEvent_SuspendedAfterHubResume => {
                if (*this_).m_D3Cold != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__OffAfterD3Cold));
                }

                if (*this_).ResetAtResumeMarked() != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingPowerUpForReset));
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__DeviceSuspended));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingPowerUpForReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoPowerUp => {
                return (*this_).SuspendedNeedsReset();
            }

            DsmEvent_HubSuspending => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::PurgeIoForSuspend),
                    Some(DeviceMachine::SuspendedPurgedForReset));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SuspendedPurgedForReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__Requesting), Some(DeviceMachine::DisablePortMarkingReset), Some(DeviceMachine::SuspendedPortOffForReset));
    }
    pub unsafe fn DisablePortMarkingReset(&mut self) {
        let this_: *mut Self = self;
        (*this_).RequestPortDisable();
        (*this_).MarkResetAtResume();
    }
    pub unsafe fn SuspendedPortOffForReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault => {
                return (*this_).EndWith(DsmEvent_PortFault);
            }
            DsmEvent_PortDisableDone => {
                (*this_).m_D3Cold = FALSE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__SuspendedHubSuspended);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOffAfterD3Cold(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoPowerUp => {
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }
            DsmEvent_HubSuspending => {
                (*this_).m_D3Cold = TRUE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__SuspendedHubSuspended);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
