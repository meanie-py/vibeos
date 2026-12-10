use crate::prelude::*;
use core::ffi::c_void;






































































impl DeviceMachine {
    pub unsafe fn BackToConfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).PdoStarted() != 0 {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredNotStarted);
    }
    pub unsafe fn GoConfiguredOn(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
    }
    pub unsafe fn OnConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientUnconfigure => {
                return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::SetNullConfiguration),
                               Some(DeviceMachine::ConfiguredNullSet));
            }

            DsmEvent_ClientResetDevice => {
                (*this_).ForceResetOnNextStart();
                if (*this_).IsBootDevice() != 0 {
                    return (*this_).AtPassive(Some(DeviceMachine::ConfiguredResetBootDevice));
                }

                return (*this_).ReenumForClientConfigured();
            }

            DsmEvent_ClientStreams => {
                (*this_).m_Resume = Some(DeviceMachine::BackToConfigured);
                return (*this_).ForwardStreams(core::ptr::null());
            }

            DsmEvent_ClientSelectConfig => {
                (*this_).m_FromConfigured = TRUE;
                return (*this_).AtPassive(Some(DeviceMachine::SelectConfigValidate));
            }

            DsmEvent_ClientSetInterface => {
                if (*this_).SelectInterfaceValid() == 0 {
                    return (*this_).ClientDoneWithLastStatus();
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__SettingInterface);
            }

            DsmEvent_ClientClearStall => {
                if (*this_).FindClientPipe() == 0 {
                    return (*this_).ClientDoneWithLastStatus();
                }

                if (*this_).PipeIsZeroBandwidth() != 0 {
                    return (*this_).ClientDoneOk();
                }

                return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::ClearEndpointHalt),
                               Some(DeviceMachine::ClientPipeDone));
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).m_Resume = Some(DeviceMachine::BackToConfigured);
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReadingDeviceText);
            }

            DsmEvent_ClientSyncResetPipe => {
                if (*this_).FindClientPipe() == 0 {
                    return (*this_).ClientDoneWithLastStatus();
                }

                if (*this_).PipeIsZeroBandwidth() != 0 {
                    return (*this_).ClientDoneOk();
                }

                return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::ResetEndpoint),
                               Some(DeviceMachine::ClientPipeDone));
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).m_Resume = Some(DeviceMachine::BackToConfigured);
                return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::GetDescriptorForHub),
                               Some(DeviceMachine::HubDescriptorDone));
            }

            DsmEvent_ClientResetPipe => {
                if (*this_).FindClientPipe() == 0 {
                    return (*this_).ClientDoneWithLastStatus();
                }

                if (*this_).PipeIsZeroBandwidth() != 0 {
                    return (*this_).ClientDoneOk();
                }

                if (*this_).PipeIsIsochronous() != 0 {
                    return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::ResetEndpointAndTransfers),
                                   Some(DeviceMachine::ClientPipeDone));
                }

                return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::ClearEndpointHalt),
                               Some(DeviceMachine::ClientHaltCleared));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ClientDoneOk(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).CompleteClientRequest();
        return (*this_).BackToConfigured();
    }
    pub unsafe fn ClientDoneWithLastStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).CompleteClientRequestLastStatus();
        return (*this_).BackToConfigured();
    }
    pub unsafe fn ClientPipeDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone | DsmEvent_ControllerIoctlDone => {
                return (*this_).ClientDoneOk();
            }
            DsmEvent_TransferFailed | DsmEvent_ControllerIoctlFailed => {
                return (*this_).ClientDoneWithLastStatus();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ClientHaltCleared(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::ResetEndpointAndTransfers),
                               Some(DeviceMachine::ClientPipeDone));
            }

            DsmEvent_TransferFailed => {
                return (*this_).ClientDoneWithLastStatus();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredNullSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__DisablingEndpoints),
            Some(DeviceMachine::ConfiguredEndpointsDisabledForClient),
        );
    }
    pub unsafe fn ConfiguredEndpointsDisabledForClient(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::ConfiguredFreeForClient));
    }
    pub unsafe fn ConfiguredFreeForClient(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).CompleteClientRequest();
        return (*this_).BackToUnconfigured();
    }
    pub unsafe fn ConfiguredResetBootDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyDisconnected();
        return (*this_).ReenumForBootClient(FALSE);
    }
    pub unsafe fn OnConfiguredOn(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientCyclePort => {
                (*this_).CyclePortForClient();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_PdoPowerUp | DsmEvent_PdoInstallMsOsExt => {
                return (*this_).Then(Some(DeviceMachine::ConfiguredSignalAndStay));
            }

            DsmEvent_HubSuspending => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::PurgeIoForSuspend),
                    Some(DeviceMachine::ConfiguredPurgedForHub),
                );
            }

            DsmEvent_PdoPrepareHibernate => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::PurgeIoForHibernation),
                    Some(DeviceMachine::ConfiguredPurgedForHibernation),
                );
            }

            DsmEvent_NoPingResponse => {
                if (*this_).AdjustLatencyForNoPing() != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                        core::ptr::addr_of!(DeviceMachine__UpdatingLinkPower),
                    );
                }

                return (*this_).ConfiguredCyclePort();
            }

            DsmEvent_PortDetached => {
                return (*this_).PurgeOnDetach();
            }

            DsmEvent_PdoPowerDown => {
                (*this_).ClearResetAtResume();
                if (*this_).IsBootDevice() != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                        core::ptr::addr_of!(DeviceMachine__BootDeviceSuspending),
                    );
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                    core::ptr::addr_of!(DeviceMachine__SuspendingConfigured),
                );
            }

            DsmEvent_LpmSettingChanged => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                    core::ptr::addr_of!(DeviceMachine__UpdatingLinkPower),
                );
            }

            DsmEvent_PdoPowerDownFinal => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingEndpoints),
                    Some(DeviceMachine::ConfiguredEndpointsDisabledForStop),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredSignalAndStay(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
    }
    pub unsafe fn ConfiguredCyclePort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).AskPortCycle();
        return (*this_).ToAwaitingDetachOrRemove(TRUE);
    }
    pub unsafe fn ConfiguredEndpointsDisabledForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).StopDecision();
    }
    pub unsafe fn StopDecision(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).DisableWhenUnused() != 0 {
            return (*this_).Wait(&DeviceMachine__DisablingDevice, Some(DeviceMachine::UnconfiguredDisabledForStop));
        }

        (*this_).SignalPnpWaiter();
        (*this_).ForceResetOnNextStart();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__StoppedReady);
    }
    pub unsafe fn ConfiguredPurgedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__SuspendingPort),
            Some(DeviceMachine::ConfiguredSuspendedForHub),
        );
    }
    pub unsafe fn ConfiguredSuspendedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault => {
                (*this_).DereferenceDevicePower();
                return (*this_).ConfiguredCyclePort();
            }

            DsmEvent_PortSuspendDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredHubSuspended);
            }

            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn PurgeIoForHibernation(&mut self) {
        let this_: *mut Self = self;
        (*this_).PurgeIoForSuspend();
        (*this_).ClearResetAtResume();
    }
    pub unsafe fn ConfiguredPurgedForHibernation(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__PreparingHibernation));
    }
    pub unsafe fn EnterPreparingHibernation(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestHibernationPrep();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnPreparingHibernation(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceSuspended);
            }
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::BootDeviceNotifyDetached));
            }
            DsmEvent_PortFault => {
                (*this_).SignalPnpWaiter();
                return (*this_).BootDeviceFailed();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnConfiguredNotStarted(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoPreStart => {
                (*this_).AckPreStart();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_PdoPowerUp => {
                return (*this_).Then(Some(DeviceMachine::ConfiguredSignalAndStay));
            }
            DsmEvent_PdoCleanup => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingEndpoints), Some(DeviceMachine::ConfiguredNotStartedCleanup));
            }
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
            }
            DsmEvent_HubStopping => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingEndpoints), Some(DeviceMachine::ConfiguredNotStartedHubStop));
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingEndpoints), Some(DeviceMachine::ConfiguredNotStartedHubSuspend));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredNotStartedCleanup(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__DisablingPort),
            Some(DeviceMachine::CleanupPortDisabled),
        );
    }
    pub unsafe fn ConfiguredNotStartedHubStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::StoppedPortOffForHubStop));
    }
    pub unsafe fn ConfiguredNotStartedHubSuspend(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__SuspendingPort), Some(DeviceMachine::StoppedPortSuspendedForHub));
    }
    pub unsafe fn SelectConfigValidate(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).SelectConfigValid() == 0 {
            return (*this_).SelectConfigFailed(TRUE);
        }

        if (*this_).PrepareConfigLists() == 0 {
            return (*this_).SelectConfigFailed((*this_).m_FromConfigured);
        }

        (*this_).m_AfterConfigure = Some(DeviceMachine::SelectConfigDone);
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__Configuring));
    }
    pub unsafe fn SelectConfigFailed(&mut self, LastStatus: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        if LastStatus != 0 {
            (*this_).CompleteClientRequestLastStatus();
        } else {
            (*this_).CompleteClientRequestFailed();
        }

        if (*this_).m_FromConfigured != 0 {
            return (*this_).BackToConfigured();
        }

        return (*this_).BackToUnconfigured();
    }
    pub unsafe fn SelectConfigDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).SetConfigInfoInRequest();
                (*this_).CompleteClientRequest();
                return (*this_).BackToConfigured();
            }

            DsmEvent_Failed => {
                return (*this_).AtPassive(Some(DeviceMachine::SelectConfigCleanUp));
            }

            DsmEvent_PortDetached => {
                (*this_).CompleteClientRequestFailed();
                return (*this_).DetachConfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn SelectConfigCleanUp(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).CompleteClientRequestLastStatus();
        return (*this_).BackToUnconfigured();
    }
    pub unsafe fn EnterConfiguring(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallRequest(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::DisablePendingEndpoints), Some(DeviceMachine::ConfigureOldDisabled));
    }
    pub unsafe fn OnConfiguring(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded | DsmEvent_Failed | DsmEvent_PortDetached => {
                let f = (*this_).m_AfterConfigure;
                let adj = (*this_).__m_AfterConfigure_adj;
                let obj = (this_ as *mut u8).offset(adj) as *mut DeviceMachine;
                return (f.unwrap_unchecked())(&mut *obj, Event);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfigureOldDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::ConfigureDeleteOld));
    }
    pub unsafe fn ConfigureDeleteOld(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteOldConfigEndpoints();
        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetConfiguration),
                       Some(DeviceMachine::ConfigureInterfaceSet));
    }
    pub unsafe fn ConfigureInterfaceSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (((*this_).AlternateSettingLeft()) != 0) {
                    return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetInterface),
                                   Some(DeviceMachine::ConfigureInterfaceSet));
                }

                return (*this_).AtPassive(Some(DeviceMachine::ConfigureCreateEndpoints));
            }
            DsmEvent_TransferFailed => {
                return (*this_).ConfigureFailed();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfigureCreateEndpoints(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CreateEndpoints() == 0 {
            return (*this_).ConfigureFailed();
        }

        (*this_).m_AfterProgram = Some(DeviceMachine::ConfigureProgrammed);
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ProgrammingEndpoints);
    }
    pub unsafe fn ConfigureFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).MarkPendingEndpointsDisabled();
        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn ConfigureProgrammed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_Succeeded {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn EnterProgrammingEndpoints(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB3X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::LinkPowerStart));
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingCritical),
            Some(DeviceMachine::ProgramEndpoints),
            Some(DeviceMachine::EndpointsProgrammed),
        );
    }
    pub unsafe fn OnProgrammingEndpoints(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_Succeeded) && (Event != DsmEvent_Failed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        let f = (*this_).m_AfterProgram.unwrap_unchecked();
        let adj = (*this_).__m_AfterProgram_adj;
        return f(&mut *((this_ as *mut u8).offset(adj) as *mut DeviceMachine), Event);
    }
    pub unsafe fn EndpointsProgrammed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                let adj_this = (this_ as *mut u8).offset((*this_).__m_AfterProgram_adj) as *mut DeviceMachine;
                ((*this_).m_AfterProgram.unwrap_unchecked())(&mut *adj_this, DsmEvent_Succeeded)
            }

            DsmEvent_ControllerIoctlFailed => {
                let adj_this = (this_ as *mut u8).offset((*this_).__m_AfterProgram_adj) as *mut DeviceMachine;
                ((*this_).m_AfterProgram.unwrap_unchecked())(&mut *adj_this, DsmEvent_Failed)
            }

            _ => SmMachine_DeviceMachine_DsmEvent::SmUnhandled(),
        }
    }
    pub unsafe fn EnterSettingInterface(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStep(Some(DeviceMachine::InterfaceStart));
    }
    pub unsafe fn OnSettingInterface(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                return (*this_).ClientDoneWithLastStatus();
            }
            DsmEvent_Succeeded => {
                (*this_).SetInterfaceInfoInRequest();
                return (*this_).ClientDoneOk();
            }
            DsmEvent_PortDetached => {
                (*this_).CompleteClientRequestFailed();
                return (*this_).DetachConfigured();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn InterfaceStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).PrepareInterfaceLists() == 0 {
            return (*this_).AtPassive(Some(DeviceMachine::InterfaceDeleteOldAndFail));
        }

        return (*this_).AtPassive(Some(DeviceMachine::InterfaceCreateEndpoints));
    }
    pub unsafe fn InterfaceCreateEndpoints(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CreateEndpoints() == 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::DisablePendingEndpoints), Some(DeviceMachine::InterfaceNewDisabled));
        }

        (*this_).m_AfterProgram = Some(DeviceMachine::InterfaceProgrammed);
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ProgrammingEndpoints));
    }
    pub unsafe fn InterfaceNewDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).InterfaceRestoreOld();
    }
    pub unsafe fn InterfaceProgrammed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_Succeeded {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetInterface), Some(DeviceMachine::InterfaceSet));
        }

        return (*this_).InterfaceRestoreOld();
    }
    pub unsafe fn InterfaceRestoreOld(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetInterface), Some(DeviceMachine::InterfaceOldRestored));
    }
    pub unsafe fn InterfaceOldRestored(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::InterfaceDeleteNewAndFail));
    }
    pub unsafe fn InterfaceSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).AtPassive(Some(DeviceMachine::InterfaceDeleteOld));
            }

            DsmEvent_TransferFailed => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::DisableNewInterfaceEndpoints),
                    Some(DeviceMachine::InterfaceNewEndpointsDisabled),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn InterfaceNewEndpointsDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::InterfaceDeleteNewAndFail));
    }
    pub unsafe fn InterfaceDeleteOld(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteOldInterfaceEndpoints();
        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn InterfaceDeleteNewAndFail(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteNewInterfaceEndpoints();
        return (*this_).InterfaceDeleteOldAndFail();
    }
    pub unsafe fn InterfaceDeleteOldAndFail(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteOldInterfaceEndpoints();
        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn EnterUpdatingLinkPower(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB3X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::LinkPowerStart));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
    }
    pub unsafe fn OnUpdatingLinkPower(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ConfiguredOn));
            }

            DsmEvent_Failed => {
                return (*this_).ConfiguredCyclePort();
            }

            DsmEvent_PortDetached => {
                return (*this_).PurgeOnDetach();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterSuspendingConfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStep(Some(DeviceMachine::SuspendStart));
    }
    pub unsafe fn OnSuspendingConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded | DsmEvent_Failed => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__SuspendedConfigured));
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).DetachConfigured();
            }

            DsmEvent_HubSuspending => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::PurgeIoForSuspend),
                    Some(DeviceMachine::ConfiguredPurgedWhileSuspending),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredPurgedWhileSuspending(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ConfiguredHubSuspended));
    }
    pub unsafe fn OnBootDeviceSuspending(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BootDeviceSuspended));
            }
            DsmEvent_Failed => {
                (*this_).SignalPnpWaiter();
                return (*this_).BootDeviceFailed();
            }
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::BootDeviceNotifyDetached));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSuspendedConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientSelectConfig | DsmEvent_ClientClearStall | DsmEvent_ClientUnconfigure | DsmEvent_ClientSetInterface | DsmEvent_ClientResetPipe | DsmEvent_ClientSyncResetPipe | DsmEvent_ClientResetDevice => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NoPingResponse | DsmEvent_LpmSettingChanged => {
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
                return (*this_).ReenumForResume(TRUE);
            }

            DsmEvent_ResumeDone => {
                return (*this_).Then(Some(DeviceMachine::ConfiguredResumed));
            }

            DsmEvent_HubStopping => {
                (*this_).m_EndpointsConfigured = TRUE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDropPowerAndPark));
            }

            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
            }

            DsmEvent_PdoCleanup => {
                (*this_).m_EndpointsConfigured = TRUE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDeleteForgetAndPark));
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(core::ptr::addr_of!(DeviceMachine__SuspendedConfigured) as *const SmState_DeviceMachine_DsmEvent);
            }

            DsmEvent_PortFault => {
                return (*this_).ConfiguredCyclePort();
            }

            DsmEvent_HubStoppingAfterSuspend => {
                (*this_).m_EndpointsConfigured = TRUE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalAckAndPark));
            }

            DsmEvent_PdoPreStart => {
                (*this_).m_EndpointsConfigured = TRUE;
                return (*this_).DisableForRemoval(Some(DeviceMachine::ConfiguredRestartWhileSuspended));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredResumed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
    }
    pub unsafe fn ConfiguredRestartWhileSuspended(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).ReenumForPreStart();
    }
    pub unsafe fn OnBootDeviceSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientSyncResetPipe
            | DsmEvent_ClientClearStall
            | DsmEvent_ClientSetInterface
            | DsmEvent_ClientResetPipe
            | DsmEvent_ClientUnconfigure
            | DsmEvent_ClientResetDevice
            | DsmEvent_ClientSelectConfig => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NoPingResponse
            | DsmEvent_LpmSettingChanged => {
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

            DsmEvent_NeedsReenumeration => {
                return (*this_).ReenumForBootResume();
            }

            DsmEvent_ResumeDone => {
                return (*this_).Then(Some(DeviceMachine::ConfiguredResumed));
            }

            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::BootDeviceNotifyDetached));
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(&DeviceMachine__BootDeviceSuspended as *const _ as *const SmState_DeviceMachine_DsmEvent);
            }

            DsmEvent_PortFault => {
                return (*this_).BootDeviceFailed();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnConfiguredHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_NeedsReenumeration => {
                return (*this_).ReenumForHubResume(TRUE);
            }

            DsmEvent_SuspendedAfterHubResume => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ResumingPort), Some(DeviceMachine::ConfiguredResumedWithHub));
            }

            DsmEvent_ResumedWithHub => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::StartDeviceIo),
                               Some(DeviceMachine::ConfiguredIoStarted));
            }

            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredResumedWithHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
            }

            DsmEvent_PortFault | DsmEvent_PortNowEnabledOnReconnect | DsmEvent_PortResumeTimeout | DsmEvent_PortNowDisabled => {
                return (*this_).ConfiguredCyclePort();
            }

            DsmEvent_PortResumeDone => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::StartDeviceIo),
                    Some(DeviceMachine::ConfiguredIoStarted),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ConfiguredIoStarted(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_ControllerIoctlDone) && (Event != DsmEvent_ControllerIoctlFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ConfiguredOn));
    }
}
