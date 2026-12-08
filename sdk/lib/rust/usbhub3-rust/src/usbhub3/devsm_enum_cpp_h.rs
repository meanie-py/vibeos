use crate::prelude::*;
use core::ffi::c_void;








































impl DeviceMachine {
    pub unsafe fn OnAwaitingAttach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_PortAttached {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (((*this_).RegisterWithHub()) == 0) {
            (*this_).MarkAttachFailed();
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingDelete) as *const SmState_DeviceMachine_DsmEvent);
        }

        (*this_).ReferencePort();
        (*this_).MarkAttachSucceeded();
        let _ = (*this_).ReferenceHubPower();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__Enumerating) as *const SmState_DeviceMachine_DsmEvent);
    }
    pub unsafe fn EnterEnumerating(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartEnumRetries();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(
            DeviceMachine__ClaimingAddressZero as unsafe fn(*mut DeviceMachine) -> SM_RESULT,
        );
    }
    pub unsafe fn OnEnumerating(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).DereferenceHubPower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReportingToPnp);
            }

            DsmEvent_Failed => {
                (*this_).DereferenceHubPower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReportingUnknown);
            }

            DsmEvent_PortDetached => {
                (*this_).DereferenceHubPower();
                return (*this_).EndAfterDetach();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EndAfterDetach(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyPortDetached();
        (*this_).UnregisterFromHub();
        (*this_).DereferencePort();
        (*this_).DiscardHubEvents();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingDelete));
    }
    pub unsafe fn DiscardHubEvents(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubResumed);
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubStarted);
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubSuspending);
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubStopping);
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubResumedWithReset);
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubStoppingAfterSuspend);
        (*this_).__base0.SmDiscardQueued(DsmEvent_HubResumedInS0);
    }
    pub unsafe fn EnterClaimingAddressZero(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ClaimAddressZero();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnClaimingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).CancelControllerIoctl();
                return (*this_).Wait(&DeviceMachine__IoctlAfterDetach, Some(DeviceMachine::EnumClaimEndedOnDetach));
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__CancelingClaimForHub);
            }

            DsmEvent_ControllerIoctlDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AtAddressZero);
            }

            DsmEvent_ControllerIoctlFailed => {
                return (*this_).EnumRetryOrFail();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumClaimEndedOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            DsmEvent_ControllerIoctlFailed => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterCancelingClaim(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).CancelControllerIoctl();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnCancelingClaimForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                (*this_).RequestPortDisable();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EnumPortOffHoldingAddressZero));
            }

            DsmEvent_PortDetached => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__IoctlAfterDetach), Some(DeviceMachine::EnumClaimEndedOnDetach));
            }

            DsmEvent_ControllerIoctlFailed => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::EnumPortOffForHub));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPortOffHoldingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                (*this_).ReleaseAddressZero();
                return (*this_).EnumParkForHub();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPortOffForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                return (*this_).EnumParkForHub();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumParkForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ParkedForHubInEnum));
    }
    pub unsafe fn EnumRetryOrFail(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).EnumRetriesUsedUp() == 0 {
            return (*this_).Delay(DsmDelayEnumRetry, Some(DeviceMachine::EnumRetryDelayEnded));
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::EnumPortOffAfterFailure));
    }
    pub unsafe fn EnumRetryDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ClaimingAddressZero);
            }
            DsmEvent_PortDetached => {
                return (*this_).EnumStopRetryOnDetach();
            }
            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                return (*this_).EnumStopRetryForHub();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumStopRetryOnDetach(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).EndWith(DsmEvent_PortDetached);
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine::EnumTimerFlushedOnDetach));
    }
    pub unsafe fn EnumTimerFlushedOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_TimerFired {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_PortDetached);
    }
    pub unsafe fn EnumStopRetryForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::EnumPortOffForHub));
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EnumTimerFlushedForHub));
    }
    pub unsafe fn EnumTimerFlushedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine__EnumPortOffForHub));
            }
            DsmEvent_PortDetached => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine__EnumTimerFlushedOnDetach));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPortOffAfterFailure(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine__EnumPortOffForHub));
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterAtAddressZero(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_PORT20 | DSM_KIND_ANY_VERSION | DSM_KIND_ANY_SPEED) != 0 {
            return (*this_).CallWait(core::ptr::addr_of!(DeviceMachine__ResettingPort), Some(DeviceMachine::Zero20FirstResetDone));
        }

        if (*this_).KindWithin(DSM_KIND_PORT30 | DSM_KIND_ANY_VERSION | DSM_KIND_ANY_SPEED) != 0 {
            return (*this_).CallAtPassive(Some(DeviceMachine::Zero30CreateDevice));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
    }
    pub unsafe fn OnAtAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AddressingInEnum));
            }
            DsmEvent_Failed => {
                return (*this_).EnumRetryOrFailHoldingAddressZero();
            }
            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).RequestPortDisable();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EnumPortOffHoldingAddressZero));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumRetryOrFailHoldingAddressZero(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).EnumRetriesUsedUp() == 0 {
            return (*this_).Delay(DsmDelayEnumRetry, Some(DeviceMachine::EnumRetryDelayEndedHoldingAddressZero));
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::EnumPortOffAfterFailureHoldingAddressZero));
    }
    pub unsafe fn EnumRetryDelayEndedHoldingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AtAddressZero);
            }
            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).EnumStopRetryOnDetach();
            }
            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                (*this_).ReleaseAddressZero();
                return (*this_).EnumStopRetryForHub();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPortOffAfterFailureHoldingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EnumPortOffHoldingAddressZero));
            }
            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterAddressing(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__SettingAddress));
    }
    pub unsafe fn OnAddressingInEnum(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumRetryOrFailHoldingAddressZero));
            }

            DsmEvent_Succeeded => {
                (*this_).ReleaseAddressZero();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReadingDescriptors);
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumPortOffAfterDelete));
            }

            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumReleaseAndEndDetached));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPortOffAfterDelete(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestPortDisable();
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EnumPortOffHoldingAddressZero));
    }
    pub unsafe fn EnumReleaseAndEndDetached(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReleaseAddressZero();
        return (*this_).EndWith(DsmEvent_PortDetached);
    }
    pub unsafe fn OnReadingDescriptors(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__LinkPowerInEnum);
            }

            DsmEvent_Failed => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumRetryOrFail));
            }

            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
            }

            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                (*this_).RequestPortDisable();
                return (*this_).Wait(&DeviceMachine__AwaitingPort, Some(DeviceMachine::EnumPortOffWithDevice));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPortOffWithDevice(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumParkForHub));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterLinkPowerInEnum(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB3X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::LinkStart));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UpdatingDevice);
    }
    pub unsafe fn OnLinkPowerInEnum(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumRetryOrFail));
            }
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UpdatingDevice);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterUpdatingDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UpdateDeviceInController();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnUpdatingDevice(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlFailed | DsmEvent_ControllerExitLatencyTooLarge => {
                return (*this_).DisableAndDelete(Some(DeviceMachine__EnumRetryOrFail));
            }
            DsmEvent_ControllerIoctlDone => {
                if (*this_).SupportsPdCharging() != 0 {
                    return (*this_).Wait(
                        core::ptr::addr_of!(DeviceMachine__SettingPdCharging) as *const SmState_DeviceMachine_DsmEvent,
                        Some(DeviceMachine__EnumPdChargingSet),
                    );
                }

                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnumPdChargingSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_TransferFailed => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EnumRetryOrFail));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterParkedForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__HubSuspended));
    }
    pub unsafe fn OnParkedForHubInEnum(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ResumedWithHub | DsmEvent_SuspendedAfterHubResume | DsmEvent_NeedsReenumeration => {
                (*this_).DeviceProgrammingLost();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ClaimingAddressZero);
            }
            DsmEvent_HubStoppedHoldingReference => {
                return (*this_).EnumParkForHub();
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubStarted => {
                (*this_).ReferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ClaimingAddressZero);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
