use crate::prelude::*;
use core::ffi::c_void;
























impl ControllerResetMachine {
    pub unsafe fn Initialize(&mut self, Controller: *mut UcxController) {
        let this_: *mut Self = self;
        (*this_).m_Controller = Controller;
        (*this_).m_ForHub = FALSE;
        (*this_).m_ResetPending = FALSE;
        (*this_).m_ResetSeen = FALSE;

        (*this_).__base0.SmInitialize(core::ptr::addr_of!(ControllerResetMachine__RootHubOff) as _);
    }
    pub unsafe fn SmReference(&mut self) {
        let this_: *mut Self = self;
        (*this_).ReferenceController();
    }
    pub unsafe fn SmDereference(&mut self) {
        let this_: *mut Self = self;
        (*this_).DereferenceController();
    }
    pub unsafe fn SmQueuePassive(&mut self) {
        let this_: *mut Self = self;
        (*this_).QueuePassiveWork();
    }
    pub unsafe fn OnRootHubOn(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            CrEvent_ControllerLost => {
                (*this_).FailRootHubIo();
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__FailedOn) as _);
            }
            CrEvent_ControllerNeedsReset => {
                return (*this_).StartReset(FALSE);
            }
            CrEvent_HubRequestsReset => {
                return (*this_).StartReset(TRUE);
            }
            CrEvent_RootHubPoweringDown => {
                return (*this_).PowerDown(FALSE);
            }
            _ => {
                return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnRootHubOff(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            CrEvent_ControllerResetDone => {
                (*this_).m_ResetPending = FALSE;
                if (*this_).m_ResetSeen == 0 {
                    return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__PreparingDevicesOff);
                }

                (*this_).ReleaseResetCompleteWaiter();
                return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
            }

            CrEvent_ControllerNeedsReset => {
                (*this_).SignalPortChange();
                (*this_).m_ResetPending = TRUE;
                return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
            }

            CrEvent_RootHubPoweredUp => {
                (*this_).LetResetCompletionProceed();
                if (*this_).m_ResetPending != 0 {
                    return (*this_).StartReset(FALSE);
                }

                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__RootHubOn);
            }

            CrEvent_ControllerLost => {
                (*this_).FailRootHubIo();
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__FailedOff);
            }

            _ => {
                return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnPreparingDevicesOff(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != CrEvent_DevicesReady {
            return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
        }

        (*this_).NotifyDevicesResetDone();
        (*this_).ReleaseResetCompleteWaiter();
        (*this_).m_ResetSeen = TRUE;
        return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__RootHubOff));
    }
    pub unsafe fn OnResetting(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        /* A reset is already under way */
        if Event == CrEvent_ControllerNeedsReset {
            return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
        }

        return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
    }
    pub unsafe fn OnDrainingReferences(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == CrEvent_ResetBlocksCleared {
            return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__PreparingDevices);
        }

        return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
    }
    pub unsafe fn OnPreparingDevices(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == CrEvent_DevicesReady {
            return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__ResettingController));
        }

        return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
    }
    pub unsafe fn OnResettingController(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            CrEvent_ControllerResetDone => {
                (*this_).NotifyDevicesResetDone();
                (*this_).ReleaseDeviceRequests();
                if (*this_).m_ForHub != 0 {
                    return (*this_).EndResetForHub();
                }

                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__AwaitingHubReset));
            }

            CrEvent_ControllerNeedsReset => {
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__AwaitingResetDone));
            }

            _ => {
                return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingResetDone(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == CrEvent_ControllerResetDone {
            return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__ResettingController) as _);
        }

        return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
    }
    pub unsafe fn OnAwaitingHubReset(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            CrEvent_HubRequestsReset => {
                return (*this_).EndResetForHub();
            }

            CrEvent_ControllerNeedsReset => {
                (*this_).HoldDeviceRequests();
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__PreparingDevices);
            }

            CrEvent_RootHubPoweringDown => {
                (*this_).UnblockRootHubTraffic();
                (*this_).MarkResetFinished();
                return (*this_).PowerDown(TRUE);
            }

            CrEvent_ControllerLost => {
                (*this_).MarkResetFinished();
                (*this_).FailRootHubIo();
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__FailedOn);
            }

            _ => {
                return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnFailed(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == CrEvent_ControllerNeedsReset {
            return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
        }

        return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
    }
    pub unsafe fn OnFailedOn(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            CrEvent_HubRequestsReset => {
                (*this_).CompleteHubReset(FALSE);
                return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
            }
            CrEvent_RootHubPoweringDown => {
                (*this_).AllowRootHubPowerDown();
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__FailedOff));
            }
            _ => {
                return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnFailedOff(&mut self, Event: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            CrEvent_ControllerResetDone => {
                (*this_).ReleaseResetCompleteWaiter();
                return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
            }

            CrEvent_RootHubPoweredUp => {
                (*this_).LetResetCompletionProceed();
                return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__FailedOn);
            }

            _ => {
                return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterDrainingReferences(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).HoldDeviceRequests();
        (*this_).MarkResetInProgress();
        (*this_).FailRootHubIo();
        (*this_).DropResetBlock();
        return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
    }
    pub unsafe fn EnterPreparingDevices(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).PrepareDevicesForReset();
        return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
    }
    pub unsafe fn EnterResettingController(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResetController();
        return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
    }
    pub unsafe fn StartReset(&mut self, ForHub: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ForHub = ForHub;
        return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of_mut!(ControllerResetMachine__DrainingReferences));
    }
    pub unsafe fn EndResetForHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).UnblockRootHubTraffic();
        (*this_).MarkResetFinished();
        (*this_).CompleteHubReset(TRUE);
        return SmMachine_ControllerResetMachine_CrEvent::SmTransition(core::ptr::addr_of!(ControllerResetMachine__RootHubOn) as _);
    }
    pub unsafe fn PowerDown(&mut self, ResetSeen: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).AllowRootHubPowerDown();
        (*this_).m_ResetPending = FALSE;
        (*this_).m_ResetSeen = ResetSeen;
        return SmMachine_ControllerResetMachine_CrEvent::SmTransition(&ControllerResetMachine__RootHubOff);
    }
}
