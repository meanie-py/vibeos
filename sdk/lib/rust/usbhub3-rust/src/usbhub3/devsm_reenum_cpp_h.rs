use crate::prelude::*;
use core::ffi::c_void;

































































































impl DeviceMachine {
    pub unsafe fn Reenumerate(&mut self, Target: *const SmState_DeviceMachine_DsmEvent, Kind: DSM_REENUM, ForceReset: BOOLEAN, After: Option<unsafe fn(&mut DeviceMachine, DsmEvent) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ReenumKind = Kind;
        (*this_).m_ReenumForceReset = ForceReset;
        (*this_).m_AfterReenum = After;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(Target);
    }
    pub unsafe fn EnterReenumerating(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_ReenumForceReset != 0 {
            (*this_).ForceResetOnNextStart();
        }

        (*this_).StartEnumRetries();
        (*this_).LogReenumeration();

        match (*this_).m_ReenumKind {
            DsmReenumConfigured => {
                return (*this_).CallRequest(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::PurgeDeviceTreeIo),
                    Some(DeviceMachine::ReenumTreePurgedConfigured),
                );
            }

            DsmReenumUnconfigured => {
                return (*this_).CallRequest(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::PurgeDeviceTreeIo),
                    Some(DeviceMachine::ReenumTreePurgedUnconfigured),
                );
            }

            _ => {
                (*this_).ClearReprogramNeeded();
                return (*this_).CallWait(
                    core::ptr::addr_of!(DeviceMachine__EnablingDevice),
                    Some(DeviceMachine::ReenumEnabled),
                );
            }
        }
    }
    pub unsafe fn OnReenumerating(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded
            | DsmEvent_Failed
            | DsmEvent_FailedDeviceEnabled
            | DsmEvent_DetachedDeviceEnabled
            | DsmEvent_PortDetached
            | DsmEvent_PdoCleanup => {
                let f = (*this_).m_AfterReenum.unwrap_unchecked();
                let adj = (this_ as *mut u8).offset((*this_).__m_AfterReenum_adj) as *mut DeviceMachine;
                return f(&mut *adj, Event);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumTreePurgedConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).DeviceProgrammingLost() != 0 {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__EnablingDevice), Some(DeviceMachine::ReenumEnabled));
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingEndpoints), Some(DeviceMachine::ReenumEndpointsDisabled));
    }
    pub unsafe fn ReenumEndpointsDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ClaimingAddressZeroAgain);
    }
    pub unsafe fn ReenumTreePurgedUnconfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).DeviceProgrammingLost() != 0 {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__EnablingDevice), Some(DeviceMachine::ReenumEnabled));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ClaimingAddressZeroAgain));
    }
    pub unsafe fn ReenumEnabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlFailed => {
                if (*this_).EnumRetriesUsedUp() == 0 {
                    return (*this_).Wait(
                        core::ptr::addr_of!(DeviceMachine__EnablingDevice),
                        Some(DeviceMachine::ReenumEnabled),
                    );
                }

                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__Requesting),
                    Some(DeviceMachine::FailIoAndDisablePort),
                    Some(DeviceMachine::ReenumPortOffDeviceDisabled),
                );
            }

            DsmEvent_ControllerIoctlDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                    core::ptr::addr_of!(DeviceMachine__ClaimingAddressZeroAgain),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn FailIoAndDisablePort(&mut self) {
        let this_: *mut Self = self;
        (*this_).SetFailIo();
        (*this_).RequestPortDisable();
    }
    pub unsafe fn ReenumPortOffDeviceDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::ReenumPortOffForHubDeviceDisabled));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumPortOffForHubDeviceDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_PortDisableDone) && (Event != DsmEvent_PortFault) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).ReenumParkForHub();
    }
    pub unsafe fn ReenumParkForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DereferenceDevicePower();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ParkedForHubAgain));
    }
    pub unsafe fn OnParkedForHubAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_SuspendedAfterHubResume | DsmEvent_ResumedWithHub | DsmEvent_NeedsReenumeration => {
                let _ = (*this_).DeviceProgrammingLost();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__EnablingDevice), Some(DeviceMachine::ReenumEnabled));
            }
            DsmEvent_HubStoppedHoldingReference => {
                return (*this_).ReenumParkForHub();
            }
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_HubStarted => {
                (*this_).ReferenceDevicePower();
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__EnablingDevice), Some(DeviceMachine::ReenumEnabled));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnClaimingAddressZeroAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortDetached {
            (*this_).CancelControllerIoctl();
            return (*this_).Wait(&DeviceMachine__IoctlAfterDetach, Some(DeviceMachine::ReenumClaimEndedOnDetach));
        } else if Event == DsmEvent_HubStopping || Event == DsmEvent_HubSuspending {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__CancelingClaimAgain);
        } else if Event == DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AtAddressZeroAgain);
        } else if Event == DsmEvent_ControllerIoctlFailed {
            return (*this_).ReenumRetryOrFail();
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn ReenumClaimEndedOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
            }
            DsmEvent_ControllerIoctlDone => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnCancelingClaimAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).ReenumDisableForHub();
            }

            DsmEvent_ControllerIoctlDone => {
                (*this_).ReleaseAddressZero();
                return (*this_).ReenumDisableForHub();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDisableForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::ReenumDisabledForHub));
    }
    pub unsafe fn ReenumDisabledForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::ReenumPortOffForHub));
    }
    pub unsafe fn ReenumPortOffForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).ReenumParkForHub();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumRetryOrFail(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).EnumRetriesUsedUp() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::FailIoAndPurge), Some(DeviceMachine::ReenumPurgedAfterFailure));
        }

        return (*this_).Delay(DsmDelayEnumRetry, Some(DeviceMachine::ReenumRetryDelayEnded));
    }
    pub unsafe fn FailIoAndPurge(&mut self) {
        let this_: *mut Self = self;
        (*this_).SetFailIo();
        (*this_).PurgeDeviceIo();
    }
    pub unsafe fn ReenumPurgedAfterFailure(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::ReenumPortOffAfterFailure));
    }
    pub unsafe fn ReenumPortOffAfterFailure(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).EndWith(DsmEvent_FailedDeviceEnabled);
            }
            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::ReenumPortOffForHubDeviceEnabled));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumPortOffForHubDeviceEnabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
            }
            DsmEvent_PortFault | DsmEvent_PortDisableDone => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingDevice),
                    Some(DeviceMachine::ReenumDisabledThenPark),
                );
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDisabledThenPark(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).ReenumParkForHub();
    }
    pub unsafe fn ReenumRetryDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ClaimingAddressZeroAgain);
            }
            DsmEvent_PortDetached => {
                return (*this_).ReenumStopRetryOnDetach();
            }
            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                return (*this_).ReenumStopRetryForHub();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumStopRetryOnDetach(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__TimerAfterDetach),
            Some(DeviceMachine::ReenumTimerFlushedOnDetach),
        );
    }
    pub unsafe fn ReenumTimerFlushedOnDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_TimerFired {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
    }
    pub unsafe fn ReenumStopRetryForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).ReenumDisableForHub();
        }

        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__AwaitingPort),
            Some(DeviceMachine::ReenumTimerFlushedForHub),
        );
    }
    pub unsafe fn ReenumTimerFlushedForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return (*this_).ReenumDisableForHub();
            }
            DsmEvent_PortDetached => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine::ReenumTimerFlushedOnDetach));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterAtAddressZeroAgain(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_PORT30 | DSM_KIND_ANY_VERSION | DSM_KIND_ANY_SPEED) != 0 {
            return (*this_).StartSuperSpeedReset();
        }

        if (*this_).KindWithin(DSM_KIND_PORT20 | DSM_KIND_ANY_VERSION | DSM_KIND_ANY_SPEED) != 0 {
            return (*this_).CallWait(core::ptr::addr_of!(DeviceMachine__ResettingPort), Some(DeviceMachine::Again20FirstResetDone));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
    }
    pub unsafe fn OnAtAddressZeroAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__AddressingAgain));
            }

            DsmEvent_Failed => {
                return (*this_).ReenumRetryOrFailHoldingAddressZero();
            }

            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
            }

            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                (*this_).ReleaseAddressZero();
                return (*this_).ReenumDisableForHub();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumRetryOrFailHoldingAddressZero(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (((*this_).EnumRetriesUsedUp()) != 0) {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::FailIoAndPurge), Some(DeviceMachine::ReenumPurgedHoldingAddressZero));
        }

        return (*this_).Delay(DsmDelayEnumRetry, Some(DeviceMachine::ReenumRetryDelayEndedHoldingAddressZero));
    }
    pub unsafe fn ReenumPurgedHoldingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::ReenumPortOffHoldingAddressZero));
    }
    pub unsafe fn ReenumPortOffHoldingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortDetached {
            (*this_).ReleaseAddressZero();
            return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
        } else if Event == DsmEvent_HubSuspending || Event == DsmEvent_HubStopping {
            (*this_).ReleaseAddressZero();
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::ReenumPortOffForHubDeviceEnabled));
        } else if Event == DsmEvent_PortDisableDone || Event == DsmEvent_PortFault {
            (*this_).ReleaseAddressZero();
            return (*this_).EndWith(DsmEvent_FailedDeviceEnabled);
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn ReenumRetryDelayEndedHoldingAddressZero(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_HubSuspending | DsmEvent_HubStopping => {
                (*this_).ReleaseAddressZero();
                return (*this_).ReenumStopRetryForHub();
            }
            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).ReenumStopRetryOnDetach();
            }
            DsmEvent_TimerFired => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__AtAddressZeroAgain);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Again20FirstResetDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResetDone => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::Again20FirstResetNotified));
            }
            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnResetForHub));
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
    pub unsafe fn Again20FirstResetNotified(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).DeviceSpeedChanged() != 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        return (*this_).Delay(DsmDelayPostReset, Some(DeviceMachine::Again20FirstDelayEnded));
    }
    pub unsafe fn Again20FirstDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TimerFired => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__ReadingFirstDescriptor), Some(DeviceMachine::Again20FirstDescriptorRead));
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending | DsmEvent_PortDetached => {
                return (*this_).EndAfterTimer(Event);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Again20FirstDescriptorRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (((*this_).FirstDescriptorValid()) != 0) {
            return (*this_).Wait(
                core::ptr::addr_of!(DeviceMachine__ResettingPort),
                Some(DeviceMachine::Again20SecondResetDone),
            );
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn Again20SecondResetDone(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortResetDone => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__NotifyingReset), Some(DeviceMachine::Again20SecondResetNotified));
            }

            DsmEvent_PortResetTimeout => {
                (*this_).RecordResetTimeout();
                return (*this_).EndWith(DsmEvent_Failed);
            }

            DsmEvent_PortFault => {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            DsmEvent_PortResetAbortedForSuspend => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnHubOrDetach));
            }

            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).m_HubEvent = Event;
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort), Some(DeviceMachine::EndOnResetForHub));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Again20SecondResetNotified(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                return (*this_).Delay(
                    if (*this_).IsFirstEnumTry() != 0 { DsmDelayPostReset } else { DsmDelayPostResetLong },
                    Some(DeviceMachine::Again20SecondDelayEnded),
                );
            }
            DsmEvent_ControllerIoctlFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Again20SecondDelayEnded(&mut self, Event: DsmEvent) -> SM_RESULT {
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
    pub unsafe fn OnAddressingAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                return (*this_).ReenumRetryOrFailHoldingAddressZero();
            }

            DsmEvent_Succeeded => {
                (*this_).ReleaseAddressZero();
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::ReadDeviceDescriptor),
                    Some(DeviceMachine::ReenumDescriptorRead),
                );
            }

            DsmEvent_PortDetached => {
                (*this_).ReleaseAddressZero();
                return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
            }

            DsmEvent_HubStopping | DsmEvent_HubSuspending => {
                (*this_).ReleaseAddressZero();
                return (*this_).ReenumDisableForHub();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDescriptorRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (((*this_).SameDeviceConnected()) == 0) {
                    return (*this_).ReenumWrongDevice();
                }

                if (((*this_).AltEnumNeededOnReenum()) != 0) {
                    return (*this_).Request(
                        &DeviceMachine__RequestingCritical,
                        Some(DeviceMachine::SendAltEnumCommand),
                        Some(DeviceMachine::ReenumAltEnumSent),
                    );
                }

                return (*this_).ReenumSerialNumber();
            }
            DsmEvent_TransferFailed => {
                return (*this_).ReenumRetryOrFail();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumWrongDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (((*this_).IsBootDevice()) == 0) {
            return (*this_).ReenumRetryOrFail();
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__Requesting),
            Some(DeviceMachine::NotifyWrongDevice),
            Some(DeviceMachine::ReenumWrongDeviceLeft),
        );
    }
    pub unsafe fn ReenumWrongDeviceLeft(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_PortDetached {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_DetachedDeviceEnabled);
    }
    pub unsafe fn ReenumAltEnumSent(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {
                return (*this_).ReenumRetryOrFail();
            }
            DsmEvent_TransferDone => {
                return (*this_).ReenumSerialNumber();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumSerialNumber(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).SerialNumberCompared() == 0 {
            return (*this_).ReenumConfigDescriptor();
        }

        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::ReadSerialNumber), Some(DeviceMachine::ReenumSerialRead));
    }
    pub unsafe fn ReenumSerialRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {
                return (*this_).ReenumRetryOrFail();
            }
            DsmEvent_TransferDone => {
                if (*this_).SameSerialNumber() != 0 {
                    return (*this_).ReenumConfigDescriptor();
                }

                return (*this_).ReenumWrongDevice();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumConfigDescriptor(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ConfigReadOnReset() == 0 {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__LinkPowerAgain));
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingCritical),
            Some(DeviceMachine::ReadConfigDescriptorHeader),
            Some(DeviceMachine::ReenumConfigRead),
        );
    }
    pub unsafe fn ReenumConfigRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__LinkPowerAgain);
            }

            DsmEvent_TransferFailed => {
                return (*this_).ReenumRetryOrFail();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterLinkPowerAgain(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB3X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::LinkStart));
        }

        if (*this_).KindWithin(DSM_KIND_USB2X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::Link20Start));
        }

        return (*this_).ReenumPdCharging();
    }
    pub unsafe fn OnLinkPowerAgain(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                return (*this_).ReenumRetryOrFail();
            }

            DsmEvent_Succeeded => {
                return (*this_).ReenumPdCharging();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn Link20Start(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).UpdateLpm20() == 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__WaitingForController), Some(DeviceMachine::Link20Updated));
    }
    pub unsafe fn Link20Updated(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_ControllerIoctlDone) && (Event != DsmEvent_ControllerIoctlFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn ReenumPdCharging(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).SupportsPdCharging() != 0 {
            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__SettingPdCharging), Some(DeviceMachine::ReenumPdChargingSet));
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn ReenumPdChargingSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            DsmEvent_TransferFailed => {
                return (*this_).ReenumRetryOrFail();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterBugChecking(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).BugCheckForBootDevice();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn CycleAndPark(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).AskPortCycle();
        (*this_).m_PortMayResume = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ParkedPortOff);
    }
    pub unsafe fn ReenumDoneForClientUnconfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).CompleteClientRequest();
                return (*this_).BackToUnconfigured();
            }
            _ => {
                return (*this_).ReenumFailedForClient(Event);
            }
        }
    }
    pub unsafe fn ReenumFailedForClient(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                (*this_).CompleteClientRequestFailed();
                return (*this_).CycleAndPark();
            }

            DsmEvent_FailedDeviceEnabled => {
                (*this_).CompleteClientRequestFailed();
                (*this_).AskPortCycle();
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_DetachedDeviceEnabled => {
                (*this_).CompleteClientRequestFailed();
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_PortDetached => {
                (*this_).CompleteClientRequestFailed();
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDoneForClientConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_Succeeded {
            return (*this_).ReenumFailedForClient(Event);
        }

        if (*this_).PrepareListsForReset() == 0 {
            (*this_).CompleteClientRequestFailed();
            return (*this_).BackToUnconfigured();
        }

        (*this_).m_AfterConfigure = Some(DeviceMachine::ReconfiguredForClient);
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Configuring);
    }
    pub unsafe fn ReconfiguredForClient(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                (*this_).CompleteClientRequestFailed();
                return (*this_).BackToUnconfigured();
            }

            DsmEvent_Succeeded => {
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
    pub unsafe fn ReenumDoneForBootDevice(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                if (*this_).PrepareListsForReset() == 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BugChecking);
                }

                (*this_).m_AfterConfigure = Some(DeviceMachine::ReconfiguredBootDevice);
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Configuring);
            }

            DsmEvent_DetachedDeviceEnabled => {
                return (*this_).BootDeviceDetachDuringReset(FALSE);
            }

            DsmEvent_Failed | DsmEvent_FailedDeviceEnabled => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BugChecking);
            }

            DsmEvent_PortDetached => {
                if (*this_).m_DetachEndsReset == 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
                }

                return (*this_).BootDeviceDetachDuringReset(TRUE);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReconfiguredBootDevice(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).NotifyReconnected();
                (*this_).CompleteClientRequest();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ConfiguredOn));
            }

            DsmEvent_Failed => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__BugChecking));
            }

            DsmEvent_PortDetached => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCriticalPassive),
                    Some(DeviceMachine::DisableEndpointsAndNotify),
                    Some(DeviceMachine::BootDeviceDisabledForReset),
                );
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BootDeviceDisabledForReset(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).m_ContextGone = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceResetPending);
    }
    pub unsafe fn ReenumDoneForHubStart(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__StoppedAddressed));
            }

            DsmEvent_Failed => {
                return (*this_).CycleAndPark();
            }

            DsmEvent_DetachedDeviceEnabled => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::ReenumDisabledThenReport));
            }

            DsmEvent_FailedDeviceEnabled => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::ReenumDisabledThenCycle));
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
    pub unsafe fn ReenumDisabledThenReport(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
    }
    pub unsafe fn ReenumDisabledThenCycle(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).CycleAndPark();
    }
    pub unsafe fn ReenumDoneForStart(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return (*this_).AtPassive(Some(DeviceMachine::ReenumCleanUpOldConfig));
            }

            DsmEvent_Failed => {
                (*this_).SignalPnpWaiter();
                return (*this_).CycleAndPark();
            }

            DsmEvent_DetachedDeviceEnabled => {
                (*this_).SignalPnpWaiter();
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_FailedDeviceEnabled => {
                return (*this_).Wait(
                    core::ptr::addr_of!(DeviceMachine__DisablingDevice),
                    Some(DeviceMachine::ReenumDisabledThenSignalAndCycle),
                );
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumCleanUpOldConfig(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteConfigEndpoints();
        (*this_).SignalPnpWaiter();
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__UnconfiguredOn));
    }
    pub unsafe fn ReenumDisabledThenSignalAndCycle(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).SignalPnpWaiter();
        return (*this_).CycleAndPark();
    }
    pub unsafe fn ReenumDoneForPreStart(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return (*this_).StoppedAckPreStart();
            }

            DsmEvent_FailedDeviceEnabled => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::ReenumDisabledThenAckAndCycle));
            }

            DsmEvent_DetachedDeviceEnabled => {
                (*this_).CompletePreStart();
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_Failed => {
                (*this_).CompletePreStart();
                return (*this_).CycleAndPark();
            }

            DsmEvent_PortDetached => {
                (*this_).CompletePreStart();
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDisabledThenAckAndCycle(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).CompletePreStart();
        return (*this_).CycleAndPark();
    }
    pub unsafe fn ReenumDoneForHubResumeUnconfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UnconfiguredOn);
            }
            _ => {
                return (*this_).ReenumFailedForHubResume(Event);
            }
        }
    }
    pub unsafe fn ReenumFailedForHubResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_DetachedDeviceEnabled => {
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_Failed => {
                return (*this_).CycleAndPark();
            }

            DsmEvent_FailedDeviceEnabled => {
                (*this_).AskPortCycle();
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDoneForHubResumeConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_Succeeded {
            return (*this_).ReenumFailedForHubResume(Event);
        }

        if (*this_).PrepareListsForReset() == 0 {
            return (*this_).Wait(&DeviceMachine__DisablingPort as *const SmState_DeviceMachine_DsmEvent, Some(DeviceMachine::ReenumPortOffAfterConfigFailure));
        }

        (*this_).m_AfterConfigure = Some(DeviceMachine::ReconfiguredAfterHubResume);
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Configuring as *const SmState_DeviceMachine_DsmEvent);
    }
    pub unsafe fn ReconfiguredAfterHubResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
            }

            DsmEvent_Failed => {
                return (*this_).Wait(&DeviceMachine__DisablingPort, Some(DeviceMachine::ReenumPortOffAfterConfigFailure));
            }

            DsmEvent_PortDetached => {
                return (*this_).AtPassive(Some(DeviceMachine::RemovalNotifyThenReport));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumPortOffAfterConfigFailure(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDisableDone | DsmEvent_PortFault => {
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
    pub unsafe fn ReenumDoneForResumeUnconfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__UnconfiguredOn);
            }
            _ => {
                return (*this_).ReenumFailedForResume(Event);
            }
        }
    }
    pub unsafe fn ReenumFailedForResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_FailedDeviceEnabled => {
                (*this_).AskPortCycle();
                (*this_).SignalPnpWaiter();
                return (*this_).ToAwaitingDetachOrRemove(FALSE);
            }

            DsmEvent_Failed => {
                (*this_).SignalPnpWaiter();
                return (*this_).CycleAndPark();
            }

            DsmEvent_DetachedDeviceEnabled => {
                (*this_).SignalPnpWaiter();
                return (*this_).DetachUnconfigured();
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).AtPassive(Some(DeviceMachine::ReportMissingAndLeave));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDoneForResumeConfigured(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_Succeeded {
            return (*this_).ReenumFailedForResume(Event);
        }

        if (((*this_).PrepareListsForReset()) == 0) {
            return (*this_).ReenumCycleAfterResumeFailure();
        }

        (*this_).m_AfterConfigure = Some(DeviceMachine::ReconfiguredAfterResume);
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__Configuring));
    }
    pub unsafe fn ReenumCycleAfterResumeFailure(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).AskPortCycle();
        (*this_).SignalPnpWaiter();
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingPort), Some(DeviceMachine::ReenumPortOffAfterConfigFailure));
    }
    pub unsafe fn ReconfiguredAfterResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
            }

            DsmEvent_Failed => {
                return (*this_).ReenumCycleAfterResumeFailure();
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).DetachConfigured();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumDoneForBootResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed | DsmEvent_FailedDeviceEnabled => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BugChecking);
            }

            DsmEvent_Succeeded => {
                if (*this_).PrepareListsForReset() == 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BugChecking);
                }

                (*this_).m_AfterConfigure = Some(DeviceMachine::ReconfiguredBootAfterResume);
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__Configuring);
            }

            DsmEvent_DetachedDeviceEnabled => {
                (*this_).SignalPnpWaiter();
                (*this_).NotifyPortDetached();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceDetached);
            }

            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BootDeviceDetachedContextGone);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReconfiguredBootAfterResume(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__BugChecking);
            }
            DsmEvent_Succeeded => {
                (*this_).SignalPnpWaiter();
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ConfiguredOn);
            }
            DsmEvent_PortDetached => {
                (*this_).SignalPnpWaiter();
                return (*this_).AtPassive(Some(DeviceMachine::BootDeviceNotifyDetached));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn ReenumForClientUnconfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Reenumerate(
            core::ptr::addr_of!(DeviceMachine__Reenumerating),
            DsmReenumUnconfigured,
            TRUE,
            Some(DeviceMachine::ReenumDoneForClientUnconfigured),
        );
    }
    pub unsafe fn ReenumForClientConfigured(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__Reenumerating), DsmReenumConfigured, FALSE, Some(DeviceMachine::ReenumDoneForClientConfigured));
    }
    pub unsafe fn ReenumForBootClient(&mut self, AfterReattach: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut kind: DSM_REENUM = DsmReenumConfigured;

        if AfterReattach != 0 {
            kind = if (*this_).m_ContextGone != 0 { DsmReenumRestart } else { DsmReenumUnconfigured };
        }

        (*this_).m_DetachEndsReset = AfterReattach;
        return (*this_).Reenumerate(&DeviceMachine__Reenumerating, kind, FALSE, Some(DeviceMachine::ReenumDoneForBootDevice));
    }
    pub unsafe fn ReenumForHubStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Reenumerate(
            core::ptr::addr_of!(DeviceMachine__ReenumeratingForHubStart) as *const SmState_DeviceMachine_DsmEvent,
            DsmReenumUnconfigured,
            FALSE,
            Some(DeviceMachine::ReenumDoneForHubStart),
        );
    }
    pub unsafe fn ReenumForStart(&mut self, Kind: DSM_REENUM) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), Kind, FALSE, Some(DeviceMachine::ReenumDoneForStart));
    }
    pub unsafe fn ReenumForPreStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), DsmReenumRestart, TRUE,
                           Some(DeviceMachine::ReenumDoneForPreStart));
    }
    pub unsafe fn ReenumForHubResume(&mut self, Configured: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        if Configured != 0 {
            return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), DsmReenumConfigured, FALSE,
                Some(DeviceMachine::ReenumDoneForHubResumeConfigured));
        }

        return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), DsmReenumUnconfigured, FALSE,
            Some(DeviceMachine::ReenumDoneForHubResumeUnconfigured));
    }
    pub unsafe fn ReenumForResume(&mut self, Configured: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        if Configured != 0 {
            return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), DsmReenumConfigured, FALSE,
                               Some(DeviceMachine::ReenumDoneForResumeConfigured));
        }

        return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), DsmReenumUnconfigured, FALSE,
                           Some(DeviceMachine::ReenumDoneForResumeUnconfigured));
    }
    pub unsafe fn ReenumForBootResume(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).Reenumerate(core::ptr::addr_of!(DeviceMachine__ReenumeratingForPower), DsmReenumConfigured, FALSE,
                           Some(DeviceMachine::ReenumDoneForBootResume));
    }
}
