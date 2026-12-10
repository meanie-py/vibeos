use crate::prelude::*;
use core::ffi::c_void;









































impl DeviceMachine {
    pub unsafe fn EnterWithPortOff(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of_mut!(DeviceMachine__PortOffEvents))
    }
    pub unsafe fn EnterWithPortOn(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of_mut!(DeviceMachine__PortOnEvents));
    }
    pub unsafe fn EnterDetachedEvents(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__DetachedEvents));
    }
    pub unsafe fn DetachUnconfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_EndpointsConfigured = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__DetachedReported));
    }
    pub unsafe fn DetachConfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_EndpointsConfigured = TRUE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__DetachedReportedConfigured));
    }
    pub unsafe fn EnterDetachedReported(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ChildForgotten = FALSE;
        (*this_).ReportDeviceMissing();
        (*this_).MarkDisconnected();
        (*this_).NotifyDisconnected();
        (*this_).NotifyPortDetached();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of_mut!(DeviceMachine__DetachedEvents));
    }
    pub unsafe fn EnterDetachedReportedConfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ChildForgotten = FALSE;
        (*this_).ReportDeviceMissing();
        (*this_).MarkDisconnected();
        (*this_).NotifyPortDetached();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__DetachedEvents));
    }
    pub unsafe fn OnDetachedReported(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoReportedMissing => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__DetachedMissing);
            }

            DsmEvent_PdoCleanup => {
                (*this_).ForgetChild();
                (*this_).DereferencePort();
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDeleteAfterLeaving));
            }

            DsmEvent_PdoPowerDownFinal => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalPowerDownDone));
            }

            DsmEvent_HubStoppingAfterSuspend => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalAckHubStop));
            }

            DsmEvent_HubStopping => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDropPowerForHubStop));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterDetachedMissing(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ChildForgotten = TRUE;
        (*this_).ForgetChild();
        (*this_).DereferencePort();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__DetachedEvents));
    }
    pub unsafe fn OnDetachedMissing(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubStopping | DsmEvent_HubStoppingAfterSuspend => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalLeaveHub));
            }
            DsmEvent_PdoCleanup => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDeleteAfterLeaving));
            }
            DsmEvent_PdoPowerDownFinal => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalPowerDownDone));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn DisableForRemoval(&mut self, After: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_AfterDisable = After;
        if (*this_).m_EndpointsConfigured != 0 {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingEndpoints), Some(DeviceMachine::RemovalEndpointsDisabled));
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::RemovalDeviceDisabled));
    }
    pub unsafe fn RemovalEndpointsDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::RemovalDeviceDisabled));
    }
    pub unsafe fn RemovalDeviceDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        let f = (*this_).m_AfterDisable.unwrap_unchecked();
        let adj_this = ((this_ as *mut u8).offset((*this_).__m_AfterDisable_adj)) as *mut DeviceMachine;
        return f(&mut *adj_this);
    }
    pub unsafe fn RemovalDeleteAfterLeaving(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UnregisterFromHub();
        (*this_).DiscardHubEvents();
        return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteAndFinish));
    }
    pub unsafe fn RemovalDeleteAndFinish(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).DeleteDefaultEndpoint();
        (*this_).DeleteDeviceInController();
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingDelete));
    }
    pub unsafe fn RemovalPowerDownDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SignalPnpWaiter();
        return (*this_).RemovalLeaveHub();
    }
    pub unsafe fn RemovalLeaveHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UnregisterFromHub();
        (*this_).DiscardHubEvents();
        (*this_).m_Unregistered = TRUE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingRemove) as _);
    }
    pub unsafe fn RemovalAckHubStop(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ConfirmStopWhileSuspended();
        return (*this_).RemovalHubStopped();
    }
    pub unsafe fn RemovalDropPowerForHubStop(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        return (*this_).RemovalHubStopped();
    }
    pub unsafe fn RemovalHubStopped(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Unregistered = FALSE;
        (*this_).m_ChildForgotten = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AwaitingRemove);
    }
    pub unsafe fn OnAwaitingRemove(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoReportedMissing => {
                if (*this_).m_ChildForgotten != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
                }

                (*this_).ForgetChild();
                (*this_).DereferencePort();
                (*this_).m_ChildForgotten = TRUE;
                if (*this_).m_Unregistered == 0 {
                    (*this_).UnregisterFromHub();
                    (*this_).DiscardHubEvents();
                    (*this_).m_Unregistered = TRUE;
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AwaitingRemove);
            }

            DsmEvent_PdoCleanup => {
                if (*this_).m_ChildForgotten == 0 {
                    (*this_).ForgetChild();
                    (*this_).DereferencePort();
                }

                if (*this_).m_Unregistered == 0 {
                    (*this_).UnregisterFromHub();
                    (*this_).DiscardHubEvents();
                }

                return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteAndFinish));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReportMissingAndLeave(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReportDeviceMissing();
        (*this_).MarkDisconnected();
        (*this_).NotifyDisconnected();
        (*this_).NotifyPortDetached();
        (*this_).UnregisterFromHub();
        (*this_).DiscardHubEvents();
        (*this_).m_Unregistered = TRUE;
        (*this_).m_ChildForgotten = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AwaitingRemove));
    }
    pub unsafe fn OnAwaitingDetachOrRemove(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PdoCleanup => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDeleteForgetAndPark));
            }

            DsmEvent_PortDetached => {
                if (*this_).m_EndpointsConfigured != 0 {
                    return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
                }

                return (*this_).DetachUnconfigured();
            }

            DsmEvent_HubStopping => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalDropPowerAndPark));
            }

            DsmEvent_PdoPowerDownFinal => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AwaitingDetachOrRemove);
            }

            DsmEvent_HubStoppingAfterSuspend => {
                return (*this_).DisableForRemoval(Some(DeviceMachine::RemovalAckAndPark));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn RemovalNotifyThenReport(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyDisconnected();
        return (*this_).DetachConfigured();
    }
    pub unsafe fn RemovalDeleteForgetAndPark(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteForget));
    }
    pub unsafe fn RemovalDeleteForget(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).DeleteDefaultEndpoint();
        (*this_).DeleteDeviceInController();
        (*this_).ForgetChild();
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__RemovedPortOff));
    }
    pub unsafe fn RemovalDropPowerAndPark(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        (*this_).m_PortMayResume = TRUE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ParkedPortOff);
    }
    pub unsafe fn RemovalAckAndPark(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ConfirmStopWhileSuspended();
        (*this_).m_PortMayResume = TRUE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ParkedPortOff);
    }
    pub unsafe fn OnParkedPortOff(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            DsmEvent_PdoCleanup => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteForget));
            }

            DsmEvent_PortResumeDone | DsmEvent_PortNowEnabledOnReconnect => {
                if (((*this_).m_PortMayResume) == 0) {
                    return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ParkedPortOn);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnParkedPortOn(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortOffForHubSuspend => {
                (*this_).m_PortMayResume = TRUE;
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ParkedPortOff);
            }
            DsmEvent_PdoCleanup => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalDeleteForgetPortOn));
            }
            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn RemovalDeleteForgetPortOn(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).DeleteDefaultEndpoint();
        (*this_).DeleteDeviceInController();
        (*this_).ForgetChild();
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__RemovedPortOn));
    }
    pub unsafe fn OnRemovedPortOff(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndAfterDetach();
            }
            DsmEvent_PortNowEnabledOnReconnect | DsmEvent_PortResumeDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__RemovedPortOn);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnRemovedPortOn(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortOffForHubSuspend => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__RemovedPortOff);
            }
            DsmEvent_PortDetached => {
                return (*this_).EndAfterDetach();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn CleanupPortDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                (*this_).m_AfterDelete = Some(DeviceMachine::EndAfterDetach);
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::CleanupDeviceDisabled));
            }

            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
                (*this_).m_AfterDelete = Some(DeviceMachine::CleanupDone);
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::CleanupDeviceDisabled));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn CleanupDeviceDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::CleanupDeleteAll));
    }
    pub unsafe fn CleanupDeleteAll(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).DeleteDefaultEndpoint();
        (*this_).DeleteDeviceInController();
        (*this_).ForgetChild();
        (*this_).SignalPnpWaiter();
        let f = (*this_).m_AfterDelete.unwrap_unchecked();
        return f(&mut *this_);
    }
    pub unsafe fn CleanupDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__RemovedPortOn));
    }
    pub unsafe fn OnDetachedEvents(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientCyclePort
            | DsmEvent_NoPingResponse
            | DsmEvent_PortNowSuspended
            | DsmEvent_PortNowEnabled
            | DsmEvent_PortResetTimeout
            | DsmEvent_LpmSettingChanged
            | DsmEvent_PortFault
            | DsmEvent_PortNowDisabled => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientSelectConfig
            | DsmEvent_ClientResetDevice
            | DsmEvent_ClientClearStall
            | DsmEvent_ClientSyncResetPipe
            | DsmEvent_ClientResetPipe
            | DsmEvent_ClientSetInterface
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
            | DsmEvent_HubResumedWithReset
            | DsmEvent_HubStarted
            | DsmEvent_HubResumedInS0 => {
                (*this_).ReferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__DetachedEvents);
            }

            DsmEvent_PdoPowerDown
            | DsmEvent_PdoInstallMsOsExt
            | DsmEvent_PdoPowerUp => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__DetachedEvents);
            }

            DsmEvent_HubSuspending => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__DetachedEvents);
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(&DeviceMachine__DetachedEvents);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnPortOnEvents(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortNowDisabled | DsmEvent_PortNowEnabled | DsmEvent_PortResetTimeout | DsmEvent_LpmSettingChanged | DsmEvent_ClientCyclePort | DsmEvent_PortDisableDone | DsmEvent_PortFault | DsmEvent_NoPingResponse | DsmEvent_PortSuspendDone | DsmEvent_PortResetAbortedForSuspend | DsmEvent_PortNowEnabledOnReconnect | DsmEvent_PortNowSuspended | DsmEvent_PortResumeDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientUnconfigure | DsmEvent_ClientSyncResetPipe | DsmEvent_ClientSetInterface | DsmEvent_ClientResetDevice | DsmEvent_ClientResetPipe | DsmEvent_ClientClearStall | DsmEvent_ClientSelectConfig => {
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

            DsmEvent_HubResumed | DsmEvent_HubStarted | DsmEvent_HubResumedWithReset | DsmEvent_HubResumedInS0 => {
                (*this_).ReferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__PortOnEvents));
            }

            DsmEvent_HubStoppingAfterSuspend => {
                (*this_).ConfirmStopWhileSuspended();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__PortOnEvents));
            }

            DsmEvent_PdoPowerDownFinal | DsmEvent_PdoPowerUp | DsmEvent_PdoInstallMsOsExt | DsmEvent_PdoPowerDown => {
                (*this_).SignalPnpPowerFailure();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__PortOnEvents));
            }

            DsmEvent_HubSuspending => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingPort),
                    Some(DeviceMachine::PortOnOffForHubSuspend),
                );
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(core::ptr::addr_of!(DeviceMachine__PortOnEvents));
            }

            DsmEvent_HubStopping => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__PortOnEvents));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn PortOnOffForHubSuspend(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                (*this_).DereferenceDevicePower();
                return (*this_).EndWith(DsmEvent_PortOffForHubSuspend);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
