use crate::prelude::*;
use core::ffi::c_void;





























impl DeviceMachine {
    pub unsafe fn Zero20FirstResetDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResetDone => {
                if (*this_).SetSpeedFor20() == 0 {
                    return (*this_).EndWith(DsmEvent_Failed);
                }

                return (*this_).AtPassive(Some(DeviceMachine::Zero20CreateDevice));
            }

            DsmEvent_PortResetAbortedForSuspend => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::EndOnHubOrDetach),
                );
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::Zero20FirstResetEndedForHub),
                );
            }

            DsmEvent_PortResetTimeout => {
                (*this_).RecordResetTimeout();
                return (*this_).EndWith(DsmEvent_Failed);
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
    pub unsafe fn Zero20FirstResetEndedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortDisableDone {
            return (*this_).EndWith((*this_).m_HubEvent);
        }

        return (*this_).EndOnResetForHub(Event);
    }
    pub unsafe fn Zero20CreateDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CreateDeviceInController() == 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        if (*this_).CreateDefaultEndpoint() == 0 {
            (*this_).DeleteDeviceInController();
            return (*this_).EndWith(DsmEvent_Failed);
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__EnablingDevice),
            Some(DeviceMachine::Zero20Enabled),
        );
    }
    pub unsafe fn Zero20Enabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                return (*this_).Delay(
                    if (*this_).IsFirstEnumTry() != 0 { DsmDelayPostReset } else { DsmDelayPostResetLong },
                    Some(DeviceMachine::Zero20FirstDelayEnded));
            }

            DsmEvent_ControllerIoctlFailed => {
                return (*this_).DeleteThen(Some(DeviceMachine::EndFailed));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20FirstDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_TimerFired {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ReadingFirstDescriptor), Some(DeviceMachine::Zero20FirstDescriptorRead));
        }

        return (*this_).Zero20StopDelay(Event);
    }
    pub unsafe fn Zero20StopDelay(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                if (*this_).StopTimer() != 0 {
                    return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
                }

                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__TimerAfterDetach),
                    Some(DeviceMachine::Zero20TimerFlushedOnDetach),
                );
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                if (*this_).StopTimer() != 0 {
                    return (*this_).DisableAndDelete(Some(DeviceMachine::EndWithHubEvent));
                }

                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine::Zero20TimerFlushedForHub),
                );
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20TimerFlushedOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_TimerFired {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
    }
    pub unsafe fn Zero20TimerFlushedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine::Zero20TimerFlushedOnDetach));
            }

            DsmEvent_TimerFired => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndWithHubEvent));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20FirstDescriptorRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).FirstDescriptorValid() != 0 {
            return (*this_).Wait(
                core::ptr::addr_of!(DeviceMachine__UpdatingDefaultEndpoint),
                Some(DeviceMachine::Zero20EndpointUpdated),
            );
        }

        return (*this_).DisableAndDelete(Some(DeviceMachine::EndFailed));
    }
    pub unsafe fn EnterUpdatingDefaultEndpoint(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UpdateDefaultEndpoint();
        (*this_).RecordDeviceVersion();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn Zero20EndpointUpdated(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                if (*this_).NeedsSecondReset() != 0 {
                    return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ResettingPort), Some(DeviceMachine::Zero20SecondResetDone));
                }

                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::Zero20ResetNotified));
            }
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndFailed));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20ResetNotified(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndFailed));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20SecondResetDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResetDone => {
                return (*this_).Delay(
                    if (((*this_).IsFirstEnumTry()) != 0) { DsmDelayPostReset } else { DsmDelayPostResetLong },
                    Some(DeviceMachine__Zero20SecondDelayEnded),
                );
            }

            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine__EndDetached));
            }

            DsmEvent_PortResetTimeout => {
                (*this_).RecordResetTimeout();
                return (*this_).DisableAndDelete(Some(DeviceMachine__EndFailed));
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine__Zero20SecondResetEndedForHub),
                );
            }

            DsmEvent_PortFault => {
                return (*this_).DisableAndDelete(Some(DeviceMachine__EndFailed));
            }

            DsmEvent_PortResetAbortedForSuspend => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__AwaitingPort),
                    Some(DeviceMachine__Zero20SecondResetAwaitHub),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20SecondResetEndedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
            }

            DsmEvent_PortResetTimeout | DsmEvent_PortFault | DsmEvent_PortResetDone => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndWithHubEvent));
            }

            DsmEvent_PortResetAbortedForSuspend => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingPort),
                    Some(DeviceMachine::Zero20PortOffForHub),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20SecondResetAwaitHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::Zero20PortOffForHub));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20PortOffForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndWithHubEvent));
            }
            DsmEvent_PortDetached => {
                return (*this_).DisableAndDelete(Some(DeviceMachine::EndDetached));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero20SecondDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_TimerFired {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::Zero20ResetNotified));
        }

        return (*this_).Zero20StopDelay(Event);
    }
    pub unsafe fn Zero30CreateDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CreateDeviceInController() == 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        if (*this_).CreateDefaultEndpoint() == 0 {
            (*this_).DeleteDeviceInController();
            return (*this_).EndWith(DsmEvent_Failed);
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ResettingSuperSpeed);
    }
    pub unsafe fn EnterResettingSuperSpeed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).StartSuperSpeedReset();
    }
    pub unsafe fn OnResettingSuperSpeed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                if (((*this_).SetSpeedFor30()) == 0) {
                    return (*this_).DeleteThen(Some(DeviceMachine::EndFailed));
                }

                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__EnablingDevice), Some(DeviceMachine::Zero30Enabled));
            }

            DsmEvent_Failed => {
                return (*this_).DeleteThen(Some(DeviceMachine::EndFailed));
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).DeleteThen(Some(DeviceMachine::EndWithHubEvent));
            }

            DsmEvent_PortDetached => {
                return (*this_).DeleteThen(Some(DeviceMachine::EndDetached));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Zero30Enabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).DeleteThen(Some(DeviceMachine::EndFailed));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StartSuperSpeedReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).ResetKindNeeded() {
            DsmResetHot => {
                (*this_).RequestPortReset();
                return (*this_).CallWait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::SuperSpeedResetDone));
            }

            DsmResetWarm => {
                (*this_).RequestPortWarmReset();
                return (*this_).CallWait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::SuperSpeedResetDone));
            }

            _ => {
                return (*this_).CallWait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::SuperSpeedResetNotified));
            }
        }
    }
    pub unsafe fn SuperSpeedResetNotified(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn SuperSpeedResetDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnResetForHub));
            }

            DsmEvent_PortResetDone => {
                if (*this_).IsFirstEnumTry() != 0 {
                    return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::SuperSpeedResetNotified));
                }

                return (*this_).Delay(DsmDelayPostResetSuperSpeed, Some(DeviceMachine::SuperSpeedDelayEnded));
            }

            DsmEvent_PortResetAbortedForSuspend => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnHubOrDetach));
            }

            DsmEvent_PortResetTimeout => {
                (*this_).RecordResetTimeout();
                return (*this_).EndWith(DsmEvent_Failed);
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
    pub unsafe fn SuperSpeedDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::SuperSpeedResetNotified));
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending | DsmEvent_PortDetached => {
                return (*this_).EndAfterTimer(Event);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterSettingAddress(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SetDeviceAddress();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnSettingAddress(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            DsmEvent_ControllerIoctlDone => {
                if (*this_).WaitNeededAfterAddress() == 0 {
                    return (*this_).EndWith(DsmEvent_Succeeded);
                }

                return (*this_).Delay(DsmDelayPostAddress, Some(DeviceMachine::AddressDelayEnded));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AddressDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending | DsmEvent_PortDetached => {
                return (*this_).EndAfterTimer(Event);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
