use crate::prelude::*;
use core::ffi::c_void;















































impl DeviceMachine {
    pub unsafe fn Then(&mut self, Next: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Then = Next;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__Starting));
    }
    pub unsafe fn EnterWithMsOsInstall(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(&DeviceMachine__AwaitingMsOsInstall);
    }
    pub unsafe fn ToAwaitingDetachOrRemove(&mut self, Configured: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_EndpointsConfigured = Configured;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AwaitingDetachOrRemove);
    }
    pub unsafe fn GoStoppedEnumerated(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__StoppedAddressed);
    }
    pub unsafe fn EnterStoppedAddressed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartDriverWaitTimer();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__AwaitingMsOsInstall));
    }
    pub unsafe fn OnStoppedAddressed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                if (*this_).DisableWhenUnused() != 0 {
                    return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::StoppedDisabledForNoDriver));
                }

                (*this_).ForceResetOnNextStart();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedReady));
            }

            DsmEvent_HubStopping => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::StoppedPortOffForHubStop));
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_ClientUnconfigure => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetNullConfiguration),
                    Some(DeviceMachine::UnconfiguredByClient));
            }

            DsmEvent_ClientResetDevice => {
                return (*this_).ReenumForClientUnconfigured();
            }

            DsmEvent_ClientSelectConfig => {
                (*this_).m_FromConfigured = FALSE;
                return (*this_).AtPassive(Some(DeviceMachine::SelectConfigValidate));
            }

            DsmEvent_PdoPreStart => {
                return (*this_).Then(Some(DeviceMachine::StoppedAckPreStart));
            }

            DsmEvent_PdoCleanup => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::CleanupPortDisabled));
            }

            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__SuspendingPort), Some(DeviceMachine::StoppedPortSuspendedForHub));
            }

            DsmEvent_PdoPowerUp => {
                return (*this_).Then(Some(DeviceMachine::StoppedPoweredUp));
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).m_Resume = Some(DeviceMachine::GoStoppedEnumerated);
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingDeviceText));
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).m_Resume = Some(DeviceMachine::GoStoppedEnumerated);
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::GetDescriptorForHub),
                    Some(DeviceMachine::HubDescriptorDone));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedAckPreStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).CompletePreStart();
        (*this_).AllowIo();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedAddressed));
    }
    pub unsafe fn StoppedPoweredUp(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__UnconfiguredOn));
    }
    pub unsafe fn StoppedDisabledForNoDriver(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::StoppedPortOffForNoDriver));
    }
    pub unsafe fn StoppedPortOffForNoDriver(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Stopped);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedPortOffForHubStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).DetachUnconfigured();
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::StoppedDisabledForHub));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedDisabledForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).DereferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedHubSuspended));
    }
    pub unsafe fn StoppedPortSuspendedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__StoppedEnumeratedHubSuspended);
            }

            DsmEvent_PortFault => {
                (*this_).DereferenceDevicePower();
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).DetachUnconfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn UnconfiguredByClient(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).CompleteClientRequest();
        return (*this_).BackToUnconfigured();
    }
    pub unsafe fn BackToUnconfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).PdoStarted() != 0 {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__UnconfiguredOn));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedAddressed));
    }
    pub unsafe fn HubDescriptorDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        let m_Resume_adj: isize = (*this_).__m_Resume_adj;
        let m_Resume_this: *mut DeviceMachine = (this_ as *mut u8).offset(m_Resume_adj) as *mut DeviceMachine;
        let m_Resume_fn = (*this_).m_Resume.unwrap_unchecked();
        return m_Resume_fn(&mut *m_Resume_this);
    }
    pub unsafe fn EnterReadingDeviceText(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallRequest(&DeviceMachine__RequestingCritical, Some(DeviceMachine::ReadProductName), Some(DeviceMachine::DeviceTextRead));
    }
    pub unsafe fn DeviceTextRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {}
            DsmEvent_TransferDone => {
                let _ = (*this_).ProductNameValid();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }

        (*this_).CompleteQueryText();
        (*this_).EndWith(DsmEvent_Succeeded)
    }
    pub unsafe fn OnReadingDeviceText(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_Succeeded {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        let adj: isize = (*this_).__m_Resume_adj;
        let adjusted: *mut DeviceMachine = (this_ as *mut u8).offset(adj) as *mut DeviceMachine;
        return ((*this_).m_Resume.unwrap_unchecked())(&mut *adjusted);
    }
    pub unsafe fn OnAwaitingMsOsInstall(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_PdoInstallMsOsExt {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::MsOsInstallStart));
    }
    pub unsafe fn MsOsInstallStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let wanted: BOOLEAN = (*this_).ExtPropertiesWanted();

        (*this_).MarkMsOsInstallHandled();
        if wanted != 0 {
            if (*this_).SetExtPropertiesSemaphore() == 0 {
                return (*this_).MsOsInstallDone();
            }

            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::ReadExtPropertiesHeader),
                Some(DeviceMachine::MsOsExtHeaderRead),
            );
        }

        if (*this_).MsOs20ValuesWanted() != 0 && (*this_).InstallMsOs20Values() != 0 {
            let _ = (*this_).SetExtPropertiesSemaphore();
        }

        (*this_).MsOsInstallDone()
    }
    pub unsafe fn MsOsInstallDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingMsOsInstall));
    }
    pub unsafe fn MsOsExtHeaderRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ExtPropertiesHeaderValid() != 0 && (*this_).AllocateExtPropertiesBuffer() != 0 {
                    return (*this_).Request(
                        core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                        Some(DeviceMachine::ReadExtProperties),
                        Some(DeviceMachine::MsOsExtRead),
                    );
                }

                return (*this_).MsOsInstallDone();
            }
            DsmEvent_TransferFailed => {
                return (*this_).MsOsInstallDone();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsExtRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ExtPropertiesValid() != 0 {
                    return (*this_).AtPassive(Some(DeviceMachine::MsOsWriteProperties));
                }

                return (*this_).MsOsFreeAndDone();
            }

            DsmEvent_TransferFailed => {
                return (*this_).MsOsFreeAndDone();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsWriteProperties(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let _ = (*this_).WriteCustomProperties();
        return (*this_).MsOsFreeAndDone();
    }
    pub unsafe fn MsOsFreeAndDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).FreeExtPropertiesBuffer();
        return (*this_).MsOsInstallDone();
    }
    pub unsafe fn OnStoppedReady(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientSelectConfig
            | DsmEvent_ClientResetPipe
            | DsmEvent_ClientClearStall
            | DsmEvent_ClientResetDevice
            | DsmEvent_ClientUnconfigure
            | DsmEvent_ClientSyncResetPipe
            | DsmEvent_ClientSetInterface => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientCyclePort => {
                (*this_).CyclePortForClient();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).SignalQueryText();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(core::ptr::addr_of!(DeviceMachine__StoppedReady));
            }

            DsmEvent_PdoPowerUp => {
                return (*this_).ReenumForStart(DsmReenumUnconfigured);
            }

            DsmEvent_PdoPreStart => {
                (*this_).AllowIo();
                (*this_).CompletePreStart();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedReady));
            }

            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_PdoCleanup => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingPort),
                    Some(DeviceMachine::CleanupPortDisabled),
                );
            }

            DsmEvent_LpmSettingChanged => {
                (*this_).m_Resume = Some(DeviceMachine::GoStoppedEnabled);
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__SettingU2Timeout));
            }

            DsmEvent_HubStopping
            | DsmEvent_HubSuspending => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingDevice),
                    Some(DeviceMachine::StoppedEnabledDisabledForHub),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn GoStoppedEnabled(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedReady));
    }
    pub unsafe fn StoppedEnabledDisabledForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).RequestPortDisable();
        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__AwaitingPort),
            Some(DeviceMachine::StoppedPortOffAfterDisable),
        );
    }
    pub unsafe fn StoppedPortOffAfterDisable(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__StoppedHubSuspended);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnStopped(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientResetDevice
            | DsmEvent_ClientSyncResetPipe
            | DsmEvent_ClientSetInterface
            | DsmEvent_ClientClearStall
            | DsmEvent_ClientUnconfigure
            | DsmEvent_ClientResetPipe
            | DsmEvent_ClientSelectConfig => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).SignalQueryText();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientCyclePort => {
                (*this_).CyclePortForClient();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_PdoPowerUp => {
                return (*this_).ReenumForStart(DsmReenumRestart);
            }

            DsmEvent_HubStopping
            | DsmEvent_HubSuspending => {
                return (*this_).Then(Some(DeviceMachine::StoppedDropPower));
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(core::ptr::addr_of!(DeviceMachine__Stopped));
            }

            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            DsmEvent_PdoPreStart => {
                return (*this_).ReenumForPreStart();
            }

            DsmEvent_PdoCleanup => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteForgetPortOn));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedDropPower(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedHubSuspended));
    }
    pub unsafe fn OnStoppedHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientUnconfigure | DsmEvent_ClientResetPipe | DsmEvent_ClientSetInterface | DsmEvent_ClientResetDevice | DsmEvent_ClientSelectConfig | DsmEvent_ClientClearStall | DsmEvent_ClientSyncResetPipe => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_PdoPreStart => {
                (*this_).AckPreStart();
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
            DsmEvent_LpmSettingChanged => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_PdoInstallMsOsExt => {
                (*this_).ReleasePnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_ResumedWithHub | DsmEvent_NeedsReenumeration | DsmEvent_SuspendedAfterHubResume => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::StoppedPortOffAfterHubResume));
            }
            DsmEvent_HubStoppedHoldingReference => {
                return (*this_).Then(Some(DeviceMachine::StoppedDropPower));
            }
            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(core::ptr::addr_of!(DeviceMachine__StoppedHubSuspended));
            }
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }
            DsmEvent_PdoCleanup => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteForgetPortOn));
            }
            DsmEvent_HubStoppingAfterSuspend => {
                return (*this_).Then(Some(DeviceMachine::StoppedAckHubStop));
            }
            DsmEvent_HubStarted => {
                return (*this_).Then(Some(DeviceMachine::StoppedHubStarted));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedAckHubStop(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ConfirmStopWhileSuspended();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__StoppedHubSuspended as *const _);
    }
    pub unsafe fn StoppedHubStarted(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Stopped);
    }
    pub unsafe fn StoppedPortOffAfterHubResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__Stopped));
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::StoppedPortOffAfterDisable));
            }
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterHubSuspendedReleasingPower(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__HubSuspended));
    }
    pub unsafe fn OnStoppedEnumeratedHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_PdoPreStart => {
                (*this_).AckPreStart();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_PdoInstallMsOsExt => {
                (*this_).ReleasePnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_HubStoppedHoldingReference | DsmEvent_HubStopping => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingDevice),
                    Some(DeviceMachine::StoppedDisabledForHub),
                );
            }
            DsmEvent_ResumedWithHub => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                    core::ptr::addr_of!(DeviceMachine__StoppedAddressed),
                );
            }
            DsmEvent_SuspendedAfterHubResume => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__ResumingPort),
                    Some(DeviceMachine::StoppedPortResumed),
                );
            }
            DsmEvent_NeedsReenumeration => {
                return (*this_).ReenumForHubStart();
            }
            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }
            DsmEvent_PdoCleanup => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingDevice),
                    Some(DeviceMachine::StoppedDisabledForCleanup),
                );
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedDisabledForCleanup(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteForgetPortOn));
    }
    pub unsafe fn StoppedPortResumed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResumeDone | DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedAddressed));
            }
            DsmEvent_PortResumeTimeout => {
                return (*this_).ReenumForHubStart();
            }
            DsmEvent_HubStopping => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::StoppedResumeEndedForStop));
            }
            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }
            DsmEvent_PortFault => {
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::StoppedResumeEndedForSuspend));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StoppedResumeEndedForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResumeDone | DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::StoppedPortOffForHubStop));
            }
            DsmEvent_PortFault | DsmEvent_PortResumeTimeout => {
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
    pub unsafe fn StoppedResumeEndedForSuspend(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault | DsmEvent_PortResumeTimeout => {
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }
            DsmEvent_PortResumeDone => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__SuspendingPort), Some(DeviceMachine::StoppedPortSuspendedForHub));
            }
            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterSettingU2Timeout(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB3X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::U2TimeoutStart));
        }

        return ((*this_).m_Resume.unwrap_unchecked())(&mut *this_);
    }
    pub unsafe fn OnSettingU2Timeout(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded | DsmEvent_Failed => {
                let f = (*this_).m_Resume.unwrap_unchecked();
                let adj = (*this_).__m_Resume_adj;
                let obj = ((this_ as *mut u8).offset(adj)) as *mut DeviceMachine;
                return f(&mut *obj);
            }
            DsmEvent_PortDetached => {
                return (*this_).DetachUnconfigured();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn U2TimeoutStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).U2NeededForEnumerated() == 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        (*this_).RequestU2Timeout();
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPortYielding), Some(DeviceMachine::U2TimeoutSet));
    }
    pub unsafe fn U2TimeoutSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortTimeoutSet => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_PortFault => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
