use crate::prelude::*;
use core::ffi::c_void;
















impl DeviceMachine {
    pub unsafe fn OnHubSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubResumed => {
                (*this_).ReferenceDevicePower();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubPortSynced));
            }

            DsmEvent_HubResumedWithReset => {
                (*this_).ReferenceDevicePower();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubPortSyncedForReset));
            }

            DsmEvent_HubResumedInS0 => {
                (*this_).ReferenceDevicePower();
                return (*this_).EndWith(DsmEvent_SuspendedAfterHubResume);
            }

            DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeForReenumeration));
            }

            DsmEvent_PortNowSuspended => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeWithPortSuspended));
            }

            DsmEvent_PortNowEnabled => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeWithPortEnabled));
            }

            DsmEvent_PdoPowerDown => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__HubSuspended));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnHubSuspendedPortOff(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubResumed | DsmEvent_HubResumedWithReset => {
                (*this_).ReferenceDevicePower();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubPortSyncedForReset));
            }

            DsmEvent_HubResumedInS0 => {
                (*this_).ReferenceDevicePower();
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }

            DsmEvent_PortNowEnabled | DsmEvent_PortNowDisabled | DsmEvent_PortNowSuspended | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeForReenumeration));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubResumeForReenumeration(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubResumed | DsmEvent_HubResumedWithReset => {
                (*this_).ReferenceDevicePower();
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubResumeWithPortSuspended(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubResumed => {
                (*this_).ReferenceDevicePower();
                if (*this_).ResetOnResumeFromSx() != 0 {
                    return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ResumingPort), Some(DeviceMachine::HubPortResumedForReset));
                }

                return (*this_).EndWith(DsmEvent_SuspendedAfterHubResume);
            }

            DsmEvent_PortResumeDone => {
                (*this_).RequestPortResume();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeWithPortEnabled));
            }

            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            DsmEvent_HubResumedWithReset => {
                (*this_).ReferenceDevicePower();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ResumingPort), Some(DeviceMachine::HubPortResumedForReset));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubResumeWithPortEnabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubResumed => {
                (*this_).ReferenceDevicePower();
                return (*this_).HubEndResumedOrReenumerate();
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubResumedWithReset => {
                (*this_).ReferenceDevicePower();
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubEndResumedOrReenumerate(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ResetOnResumeFromSx() != 0 {
            return (*this_).EndWith(DsmEvent_NeedsReenumeration);
        }

        return (*this_).EndWith(DsmEvent_ResumedWithHub);
    }
    pub unsafe fn HubPortSynced(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }
            DsmEvent_PortNowEnabled => {
                return (*this_).HubEndResumedOrReenumerate();
            }
            DsmEvent_PortNowSuspended => {
                return (*this_).EndWith(DsmEvent_SuspendedAfterHubResume);
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::HubPortSyncedForSuspend),
                );
            }
            DsmEvent_HubStopping => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::HubPortSyncedForStop),
                );
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubPortSyncedForReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortNowEnabled | DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }
            DsmEvent_PortNowSuspended => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__ResumingPort),
                    Some(DeviceMachine::HubPortResumedForReset),
                );
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::HubPortSyncedForSuspend),
                );
            }
            DsmEvent_HubStopping => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::HubPortSyncedForStop),
                );
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubPortSyncedForSuspend(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortNowSuspended => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__HubSuspended);
            }

            DsmEvent_PortNowDisabled => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__HubSuspendedPortOff);
            }

            DsmEvent_PortNowEnabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).Wait(&DeviceMachine__SuspendingPort, Some(DeviceMachine::HubPortSuspendedAgain));
            }

            DsmEvent_PortDetached => {
                (*this_).DereferenceDevicePower();
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubPortSuspendedAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortSuspendDone => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__HubSuspended));
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__HubSuspendedPortOff));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubPortSyncedForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortNowEnabled | DsmEvent_PortNowEnabledOnReconnect => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::HubPortOffForStop));
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortNowSuspended | DsmEvent_PortNowDisabled => {
                return (*this_).EndWith(DsmEvent_HubStoppedHoldingReference);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubPortOffForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).EndWith(DsmEvent_HubStoppedHoldingReference);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubPortResumedForReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResumeDone | DsmEvent_PortNowEnabledOnReconnect | DsmEvent_PortResumeTimeout | DsmEvent_PortFault | DsmEvent_PortNowDisabled => {
                return (*this_).EndWith(DsmEvent_NeedsReenumeration);
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubStopping => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeEndedForStop));
            }
            DsmEvent_HubSuspending => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::HubResumeEndedForSuspend));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubResumeEndedForStop(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            _ if Event == DsmEvent_PortResumeDone => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::HubPortOffForStop));
            }
            _ if Event == DsmEvent_PortNowEnabledOnReconnect || Event == DsmEvent_PortResumeTimeout || Event == DsmEvent_PortNowDisabled || Event == DsmEvent_PortFault => {
                return (*this_).EndWith(DsmEvent_HubStoppedHoldingReference);
            }
            _ if Event == DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn HubResumeEndedForSuspend(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortResumeDone || Event == DsmEvent_PortNowEnabledOnReconnect {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__SuspendingPort), Some(DeviceMachine::HubPortSuspendedAgain));
        } else if Event == DsmEvent_PortFault || Event == DsmEvent_PortNowDisabled || Event == DsmEvent_PortResumeTimeout {
            (*this_).DereferenceDevicePower();
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__HubSuspendedPortOff));
        } else if Event == DsmEvent_PortDetached {
            return (*this_).EndWith(DsmEvent_PortDetached);
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
}
