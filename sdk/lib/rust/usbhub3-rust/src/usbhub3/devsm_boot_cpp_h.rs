use crate::prelude::*;
use core::ffi::c_void;




















impl DeviceMachine {
    pub unsafe fn EnterBootDeviceEvents(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__BootDeviceEvents) as _);
    }
    pub unsafe fn PurgeOnDetach(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCriticalPassive), Some(DeviceMachine::NotifyAndPurgeIo), Some(DeviceMachine::PurgedOnDetach));
    }
    pub unsafe fn NotifyAndPurgeIo(&mut self) {
        let this_: *mut Self = self;
        (*this_).NotifyDisconnected();
        (*this_).PurgeDeviceIo();
    }
    pub unsafe fn PurgedOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).IsBootDevice() != 0 {
            return (*this_).BootDeviceDisableOnDetach();
        }

        return (*this_).DetachConfigured();
    }
    pub unsafe fn BootDeviceNotifyDetached(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyDisconnected();
        return (*this_).BootDeviceDisableOnDetach();
    }
    pub unsafe fn BootDeviceDisableOnDetach(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::DisableEndpointsPowerLost), Some(DeviceMachine::BootDeviceDisabledOnDetach));
    }
    pub unsafe fn DisableEndpointsPowerLost(&mut self) {
        let this_: *mut Self = self;
        (*this_).DisableAllEndpoints();
        (*this_).MarkPowerLost();
    }
    pub unsafe fn BootDeviceDisabledOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).NotifyPortDetached();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BootDeviceDetached));
    }
    pub unsafe fn BootDeviceFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCriticalPassive), Some(DeviceMachine::DisableEndpointsAndNotify), Some(DeviceMachine::BootDeviceDisabledOnFailure));
    }
    pub unsafe fn DisableEndpointsAndNotify(&mut self) {
        let this_: *mut Self = self;
        (*this_).DisableAllEndpoints();
        (*this_).NotifyDisconnected();
    }
    pub unsafe fn BootDeviceDisabledOnFailure(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).m_ContextGone = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BootDeviceAwaitingReset));
    }
    pub unsafe fn BootDeviceDetachDuringReset(&mut self, ContextGone: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyPortDetached();
        (*this_).m_ContextGone = ContextGone;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BootDeviceResetPending));
    }
    pub unsafe fn OnBootDeviceAwaitingReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientUnconfigure | DsmEvent_ClientClearStall | DsmEvent_ClientSyncResetPipe | DsmEvent_ClientResetPipe | DsmEvent_ClientSetInterface | DsmEvent_ClientSelectConfig => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NoPingResponse | DsmEvent_LpmSettingChanged => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).SignalQueryText();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_PdoPreStart => {
                (*this_).AckPreStart();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientResetDevice => {
                return (*this_).ReenumForBootClient(TRUE);
            }

            DsmEvent_PortDetached => {
                if (*this_).m_ContextGone != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceDetachedContextGone);
                }

                (*this_).NotifyPortDetached();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceDetached);
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(&DeviceMachine__BootDeviceAwaitingReset);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterBootDeviceDetached(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ContextGone = FALSE;
        (*this_).MarkPowerLost();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__BootDeviceEvents));
    }
    pub unsafe fn EnterBootDeviceDetachedContextGone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ContextGone = TRUE;
        (*this_).NotifyPortDetached();
        (*this_).MarkPowerLost();
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__BootDeviceEvents));
    }
    pub unsafe fn OnBootDeviceDetached(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientSetInterface | DsmEvent_ClientSelectConfig | DsmEvent_ClientResetPipe | DsmEvent_ClientSyncResetPipe | DsmEvent_ClientUnconfigure | DsmEvent_ClientClearStall => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_NoPingResponse | DsmEvent_LpmSettingChanged => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_DeviceTextQuery => {
                (*this_).SignalQueryText();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }

            DsmEvent_ClientResetDevice => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BootDeviceResetPending));
            }

            DsmEvent_PortReattached => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BootDeviceAwaitingReset));
            }

            DsmEvent_ClientStreams => {
                return (*this_).ForwardStreams(if (*this_).m_ContextGone != 0 {
                    core::ptr::addr_of!(DeviceMachine__BootDeviceDetachedContextGone)
                } else {
                    core::ptr::addr_of!(DeviceMachine__BootDeviceDetached)
                });
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterBootDeviceResetPending(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).MarkPowerLost();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnBootDeviceResetPending(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_PortReattached {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).ReenumForBootClient(TRUE);
    }
    pub unsafe fn OnBootDeviceEvents(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ClientResetPipe | DsmEvent_ClientClearStall | DsmEvent_ClientSyncResetPipe => {
                (*this_).FailClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_LpmSettingChanged | DsmEvent_NoPingResponse => {
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_HubGetDescriptor => {
                (*this_).FailHubDescriptorRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmHandled();
            }
            DsmEvent_HubResumed | DsmEvent_HubResumedWithReset | DsmEvent_HubResumedInS0 => {
                (*this_).ReferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceEvents);
            }
            DsmEvent_PdoInstallMsOsExt | DsmEvent_PdoPowerDown | DsmEvent_PdoPowerUp => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceEvents);
            }
            DsmEvent_HubSuspending => {
                (*this_).DereferenceDevicePower();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceEvents);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
}
