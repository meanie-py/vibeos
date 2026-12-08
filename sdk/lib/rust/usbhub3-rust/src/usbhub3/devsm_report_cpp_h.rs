use crate::prelude::*;
use core::ffi::c_void;






















impl DeviceMachine {
    pub unsafe fn EnterReportingToPnp(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartDuplicateRetries();
        return (*this_).CallAtPassive(Some(DeviceMachine::ReportAddChild));
    }
    pub unsafe fn OnReportingToPnp(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__StoppedAddressed);
            }
            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine__EndAfterDetach));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReportAddChild(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).AddChildToHub() {
            DsmAddChildDone => {
                return (*this_).ReportCreatePdo();
            }
            DsmAddChildDuplicate => {
                return (*this_).Delay(DsmDelayDuplicate, Some(DeviceMachine::ReportDuplicateWaitEnded));
            }
            _ => {
                if (*this_).DuplicateRetriesUsedUp() == 0 {
                    return (*this_).Delay(DsmDelayDuplicate, Some(DeviceMachine::ReportDuplicateWaitEnded));
                }

                (*this_).DropSerialNumber();
                return (*this_).ReportCreatePdo();
            }
        }
    }
    pub unsafe fn ReportCreatePdo(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CreatePdo() != 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        (*this_).AskPortCycle();
        (*this_).ForgetChild();
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__IgnoringHub), Some(DeviceMachine::EndOnDetach));
    }
    pub unsafe fn ReportDuplicateWaitEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let stopped: BOOLEAN;

        match Event {
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                stopped = (*this_).StopTimer();
                (*this_).AskPortCycle();
                if stopped != 0 {
                    return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnDetach));
                }

                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::ReportCycledWithTimer));
            }

            DsmEvent_TimerFired => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportAddChild));
            }

            DsmEvent_PortDetached => {
                if (*this_).StopTimer() != 0 {
                    return (*this_).EndWith(DsmEvent_PortDetached);
                }

                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine::EndDetachedOnTimer));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReportCycledWithTimer(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine::EndDetachedOnTimer));
            }

            DsmEvent_TimerFired => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnDetach));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EndOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_PortDetached {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_PortDetached);
    }
    pub unsafe fn EnterReportingUnknown(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallAtPassive(Some(DeviceMachine::ReportUnknownPdo));
    }
    pub unsafe fn ReportUnknownPdo(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CreatePlaceholderPdo() != 0 {
            (*this_).ReportEnumFailure();
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        (*this_).AskPortCycle();
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__IgnoringHub), Some(DeviceMachine::EndOnDetach));
    }
    pub unsafe fn OnReportingUnknown(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).m_FailedPoweredUp = FALSE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__FailedDevice);
            }

            DsmEvent_PortDetached => {
                return (*this_).EndAfterDetach();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterFailedDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of_mut!(DeviceMachine__FailedDeviceEvents));
    }
    pub unsafe fn OnFailedDevice(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoCleanup => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__RemovedPortOn);
            }

            DsmEvent_PdoPowerUp => {
                if (*this_).m_FailedPoweredUp != 0 {
                    (*this_).AskPortCycle();
                }

                (*this_).SignalPnpWaiter();
                (*this_).m_FailedPoweredUp = TRUE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__FailedDevice);
            }

            DsmEvent_PortDetached => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__FailedDeviceGone);
            }

            DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).Wait(DeviceMachine__DisablingPort, Some(DeviceMachine::FailedPortDisabledAgain));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn FailedPortDisabledAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(Some(DeviceMachine__FailedDevice));
            }
            DsmEvent_PortDetached => {
                if (*this_).m_FailedPoweredUp != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(Some(DeviceMachine__FailedDeviceGone));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterFailedDeviceGone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReportDeviceMissing();
        (*this_).NotifyPortDetached();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of_mut!(DeviceMachine__PortOffEvents));
    }
    pub unsafe fn OnFailedDeviceGone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_PdoCleanup {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).SignalPnpWaiter();
        return (*this_).LeaveHub();
    }
    pub unsafe fn LeaveHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UnregisterFromHub();
        (*this_).DereferencePort();
        (*this_).DiscardHubEvents();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingDelete));
    }
    pub unsafe fn OnFailedDeviceEvents(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoPreStart => {
                (*this_).AckPreStart();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_PortNowEnabled | DsmEvent_PortNowDisabled | DsmEvent_PortNowSuspended => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_PdoPowerDownFinal | DsmEvent_PdoInstallMsOsExt | DsmEvent_PdoPowerDown => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__FailedDeviceEvents);
            }

            DsmEvent_HubResumedInS0 | DsmEvent_HubStarted => {
                (*this_).ReferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__FailedDeviceEvents);
            }

            DsmEvent_HubSuspending => {
                return (*this_).Wait(&DeviceMachine__DisablingPort, Some(DeviceMachine::FailedPortOffForHub));
            }

            DsmEvent_HubStoppingAfterSuspend => {
                (*this_).ConfirmStopWhileSuspended();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__FailedDeviceEvents);
            }

            DsmEvent_HubStopping => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__FailedDeviceEvents);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn FailedPortOffForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__FailedHubSuspended as *const SmState_DeviceMachine_DsmEvent);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterFailedHubSuspended(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__HubSuspended));
    }
    pub unsafe fn OnFailedHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubStoppedHoldingReference => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__FailedDeviceEvents));
            }

            DsmEvent_NeedsReenumeration | DsmEvent_SuspendedAfterHubResume | DsmEvent_ResumedWithHub => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__FailedDeviceEvents));
            }

            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            DsmEvent_HubStoppingAfterSuspend => {
                (*this_).ConfirmStopWhileSuspended();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__FailedDeviceEvents));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnPortOffEvents(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientCyclePort
            | DsmEvent_PortDisableDone
            | DsmEvent_PortResetTimeout
            | DsmEvent_PortResetAbortedForSuspend
            | DsmEvent_PortNowEnabled
            | DsmEvent_PortSuspendDone
            | DsmEvent_LpmSettingChanged
            | DsmEvent_PortFault
            | DsmEvent_PortNowSuspended => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientResetPipe
            | DsmEvent_ClientSetInterface
            | DsmEvent_ClientSyncResetPipe
            | DsmEvent_ClientResetDevice
            | DsmEvent_ClientSelectConfig
            | DsmEvent_ClientClearStall
            | DsmEvent_ClientUnconfigure => {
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

            DsmEvent_HubResumed
            | DsmEvent_HubStarted
            | DsmEvent_HubResumedWithReset
            | DsmEvent_HubResumedInS0 => {
                (*this_).ReferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__PortOffEvents as *const SmState_DeviceMachine_DsmEvent);
            }

            DsmEvent_PdoPowerDownFinal
            | DsmEvent_PdoPowerUp
            | DsmEvent_PdoInstallMsOsExt
            | DsmEvent_PdoPowerDown => {
                (*this_).SignalPnpPowerFailure();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__PortOffEvents as *const SmState_DeviceMachine_DsmEvent);
            }

            DsmEvent_HubStopping
            | DsmEvent_HubSuspending => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__PortOffEvents as *const SmState_DeviceMachine_DsmEvent);
            }

            DsmEvent_HubStoppingAfterSuspend => {
                (*this_).ConfirmStopWhileSuspended();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(DeviceMachine__PortOffEvents as *const SmState_DeviceMachine_DsmEvent);
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(DeviceMachine__PortOffEvents as *const SmState_DeviceMachine_DsmEvent);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
