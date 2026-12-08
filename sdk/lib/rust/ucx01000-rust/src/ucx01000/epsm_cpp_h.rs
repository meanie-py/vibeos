use crate::prelude::*;
use core::ffi::c_void;

































impl EndpointMachine {
    pub unsafe fn Initialize(&mut self, Endpoint: *mut UcxEndpoint) {
        let this_: *mut Self = self;
        (*this_).m_Endpoint = Endpoint;
        (*this_).m_ReturnTo = core::ptr::null();
        (*this_).m_HeldOperation = core::ptr::null();
        (*this_).m_AfterPurge = EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpNone;
        (*this_).m_Enabled = FALSE;
        (*this_).m_AbortForHub = FALSE;
        (*this_).m_PauseAfterPurge = FALSE;

        (*this_).__base0.SmInitialize(core::ptr::addr_of!(EndpointMachine__Created));
    }
    pub unsafe fn SmAccepts(&mut self, Event: EpEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        if Event == EpEvent_ClientAbortUrb {
            return ((*this_).__base0.SmCurrent() == core::ptr::addr_of!(EndpointMachine__Enabled)) as BOOLEAN;
        }

        return TRUE;
    }
    pub unsafe fn SmReference(&mut self) {
        let this_: *mut Self = self;
        (*this_).ReferenceEndpoint();
    }
    pub unsafe fn SmDereference(&mut self) {
        let this_: *mut Self = self;
        (*this_).DereferenceEndpoint();
    }
    pub unsafe fn OnInactive(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            EpEvent_HubStartRequest | EpEvent_HubPurge | EpEvent_HubAbort | EpEvent_HubDeviceReset => {
                (*this_).CompleteHubOperation();
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }
            EpEvent_HubTreePurge => {
                (*this_).CompleteTreePurge();
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }
            EpEvent_HubDisconnect => {
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }
            EpEvent_ControllerResetStarting => {
                return (*this_).PauseForControllerReset();
            }
            EpEvent_ControllerResetDone => {
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }
            _ => {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnCreated(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            EpEvent_Delete => {
                return (*this_).Retire();
            }
            EpEvent_ConfigureDone => {
                (*this_).m_Enabled = TRUE;
                if (((*this_).CanStart()) == 0) {
                    return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpHubOperation);
                }

                (*this_).CompleteHubOperation();
                return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Enabled));
            }
            EpEvent_DeviceResetDone => {
                (*this_).CompleteHubOperation();
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }
            _ => {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDisabled(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            EpEvent_Delete => {
                return (*this_).Retire();
            }

            EpEvent_HubDisable | EpEvent_HubDeviceReset => {
                (*this_).m_Enabled = FALSE;
                (*this_).CompleteHubOperation();
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }

            EpEvent_ConfigureDone | EpEvent_DeviceResetDone => {
                (*this_).m_Enabled = TRUE;
                return (*this_).TryStart();
            }

            EpEvent_HubStartRequest => {
                return (*this_).TryStart();
            }

            EpEvent_ClientStreamsEnable => {
                return (*this_).BeginOperation(
                    core::ptr::addr_of!(EndpointMachine__EnablingStreams),
                    core::ptr::addr_of!(EndpointMachine__Disabled),
                );
            }

            EpEvent_ClientStreamsDisable => {
                return (*this_).BeginOperation(
                    core::ptr::addr_of!(EndpointMachine__DisablingStreams),
                    core::ptr::addr_of!(EndpointMachine__Disabled),
                );
            }

            EpEvent_HubEndpointReset => {
                return (*this_).BeginOperation(
                    core::ptr::addr_of!(EndpointMachine__ResettingPipe),
                    core::ptr::addr_of!(EndpointMachine__Disabled),
                );
            }

            _ => {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnRetired(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == EpEvent_ControllerResetStarting {
            (*this_).AckControllerReset();
            return SmMachine_EndpointMachine_EpEvent::SmHandled();
        }

        return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
    }
    pub unsafe fn OnStale(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == EpEvent_StaleReplaced {
            (*this_).DeleteStaleEndpoint();
            return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__AwaitingDestroy));
        }

        return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
    }
    pub unsafe fn OnEnabled(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            EpEvent_ClientStreamsEnable => {
                return (*this_).BeginOperation(core::ptr::addr_of!(EndpointMachine__EnablingStreams), core::ptr::addr_of!(EndpointMachine__Enabled));
            }

            EpEvent_ClientStreamsDisable => {
                return (*this_).BeginOperation(core::ptr::addr_of!(EndpointMachine__DisablingStreams), core::ptr::addr_of!(EndpointMachine__Enabled));
            }

            EpEvent_HubEndpointReset => {
                return (*this_).BeginOperation(core::ptr::addr_of!(EndpointMachine__ResettingPipe), core::ptr::addr_of!(EndpointMachine__Enabled));
            }

            EpEvent_ClientAbortUrb => {
                (*this_).m_AbortForHub = FALSE;
                return (*this_).BeginOperation(core::ptr::addr_of!(EndpointMachine__AwaitingAbortUrb), core::ptr::addr_of!(EndpointMachine__Enabled));
            }

            EpEvent_HubAbort => {
                (*this_).m_AbortForHub = TRUE;
                return (*this_).BeginOperation(core::ptr::addr_of!(EndpointMachine__Aborting), core::ptr::addr_of!(EndpointMachine__Enabled));
            }

            EpEvent_HubDisable | EpEvent_HubDeviceReset => {
                (*this_).m_Enabled = FALSE;
                return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpHubOperation);
            }

            EpEvent_HubPurge => {
                return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpHubOperation);
            }

            EpEvent_HubTreePurge => {
                return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpTreePurge);
            }

            EpEvent_HubDisconnect => {
                return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpNone);
            }

            EpEvent_ControllerResetStarting => {
                (*this_).m_PauseAfterPurge = TRUE;
                return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpNone);
            }

            _ => {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnBusy(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            EpEvent_ControllerResetStarting => {
                return (*this_).PauseForControllerReset();
            }
            EpEvent_ControllerResetDone => {
                return SmMachine_EndpointMachine_EpEvent::SmHandled();
            }
            _ => {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnPurging(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != EpEvent_PurgeDone {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        if (*this_).m_AfterPurge == EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpHubOperation {
            (*this_).CompleteHubOperation();
        } else if (*this_).m_AfterPurge == EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpTreePurge {
            (*this_).CompleteTreePurge();
        }

        return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Disabled) as *const SmState_EndpointMachine_EpEvent);
    }
    pub unsafe fn OnOperation(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != EpEvent_ControllerResetStarting {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        /* Endpoint is already purged, Busy pauses in place */
        if (*this_).m_ReturnTo == core::ptr::addr_of!(EndpointMachine__Disabled) {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        (*this_).m_HeldOperation = (*this_).__base0.SmCurrent();
        return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__OperationHeld) as *const SmState_EndpointMachine_EpEvent);
    }
    pub unsafe fn OnAwaitingAbortUrb(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == EpEvent_AbortUrbParked {
            return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Aborting));
        }

        return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
    }
    pub unsafe fn OnAborting(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != EpEvent_AbortDone {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        if (*this_).m_AbortForHub != 0 {
            (*this_).StartEndpoint();
            (*this_).CompleteHubOperation();
        } else {
            (*this_).CompleteAbortUrb();
            (*this_).StartEndpoint();
        }

        return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Enabled));
    }
    pub unsafe fn OnEnablingStreams(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != EpEvent_StreamsOpened {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        (*this_).FinishStreamsOpenRequest(FALSE);
        return SmMachine_EndpointMachine_EpEvent::SmTransition((*this_).m_ReturnTo);
    }
    pub unsafe fn OnDisablingStreams(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != EpEvent_StreamsClosed {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        (*this_).FinishStreamsCloseRequest();
        return SmMachine_EndpointMachine_EpEvent::SmTransition((*this_).m_ReturnTo);
    }
    pub unsafe fn OnResettingPipe(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != EpEvent_EndpointResetDone {
            return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
        }

        (*this_).FinishEndpointResetRequest();
        return SmMachine_EndpointMachine_EpEvent::SmTransition((*this_).m_ReturnTo);
    }
    pub unsafe fn OnOperationHeld(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == EpEvent_ControllerResetDone {
            return SmMachine_EndpointMachine_EpEvent::SmTransition(&EndpointMachine__OperationUnwinding as *const _ as *const SmState_EndpointMachine_EpEvent);
        }

        return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
    }
    pub unsafe fn OnOperationUnwinding(&mut self, Event: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == EpEvent_ControllerResetStarting {
            return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__OperationHeld));
        }

        /* A hub abort only ever has the abort itself outstanding */
        if ((*this_).m_HeldOperation == core::ptr::addr_of!(EndpointMachine__Aborting)) && (*this_).m_AbortForHub != 0 {
            if Event != EpEvent_AbortDone {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }

            (*this_).CompleteHubOperation();
            return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpNone);
        }

        match Event {
            EpEvent_AbortUrbParked | EpEvent_AbortDone => {
                (*this_).CompleteAbortUrb();
            }

            EpEvent_StreamsOpened => {
                (*this_).FinishStreamsOpenRequest(TRUE);
            }

            EpEvent_StreamsClosed => {
                (*this_).FinishStreamsCloseRequest();
            }

            EpEvent_EndpointResetDone => {
                (*this_).FinishEndpointResetRequest();
            }

            _ => {
                return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
            }
        }

        return (*this_).StartPurge(EndpointMachine_PURGE_FOLLOW_UP_PurgeFollowUpNone);
    }
    pub unsafe fn EnterPurging(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).PurgeEndpoint();

        if (*this_).m_PauseAfterPurge != 0 {
            (*this_).m_PauseAfterPurge = FALSE;
            return (*this_).PauseForControllerReset();
        }

        return SmMachine_EndpointMachine_EpEvent::SmHandled();
    }
    pub unsafe fn EnterAborting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).AbortEndpoint();
        return SmMachine_EndpointMachine_EpEvent::SmHandled();
    }
    pub unsafe fn EnterEnablingStreams(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_ReturnTo == core::ptr::addr_of!(EndpointMachine__Enabled) {
            (*this_).ForwardStreamsEnableRequest();
        } else {
            (*this_).RejectStreamsEnableRequest();
        }

        return SmMachine_EndpointMachine_EpEvent::SmHandled();
    }
    pub unsafe fn EnterDisablingStreams(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        /* A deprogrammed device has no streams on the controller to tear down */
        if ((*this_).m_ReturnTo == core::ptr::addr_of!(EndpointMachine__Disabled)) && (*this_).DeviceDeprogrammed() != 0 {
            (*this_).ParkStreamsDisableRequest();
        } else {
            (*this_).ForwardStreamsDisableRequest();
        }

        return SmMachine_EndpointMachine_EpEvent::SmHandled();
    }
    pub unsafe fn EnterResettingPipe(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if ((*this_).m_ReturnTo == core::ptr::addr_of!(EndpointMachine__Disabled)) && ((*this_).DeviceDeprogrammed() != 0 || (*this_).DeviceDisconnected() != 0) {
            (*this_).FailResetRequest();
        } else {
            (*this_).ForwardResetRequest();
        }

        return SmMachine_EndpointMachine_EpEvent::SmHandled();
    }
    pub unsafe fn EnterOperationHeld(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).PauseForControllerReset();
    }
    pub unsafe fn PauseForControllerReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).__base0.SmBeginPause();
        (*this_).AckControllerReset();
        return SmMachine_EndpointMachine_EpEvent::SmPaused();
    }
    pub unsafe fn StartPurge(&mut self, FollowUp: PURGE_FOLLOW_UP) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_AfterPurge = FollowUp;
        return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Purging) as *const SmState_EndpointMachine_EpEvent);
    }
    pub unsafe fn BeginOperation(&mut self, Target: *const SmState_EndpointMachine_EpEvent, ReturnTo: *const SmState_EndpointMachine_EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ReturnTo = ReturnTo;
        return SmMachine_EndpointMachine_EpEvent::SmTransition(Target);
    }
    pub unsafe fn TryStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).CanStart() == 0 {
            (*this_).CompleteHubOperation();
            return SmMachine_EndpointMachine_EpEvent::SmHandled();
        }

        (*this_).StartEndpoint();
        (*this_).CompleteHubOperation();
        return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Enabled));
    }
    pub unsafe fn Retire(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ClientHoldsHandle() == 0 {
            (*this_).DeleteEndpoint();
            return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__AwaitingDestroy));
        }

        if (*this_).ParkAsStale() != 0 {
            return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__Stale));
        }

        (*this_).DeleteStaleEndpoint();
        return SmMachine_EndpointMachine_EpEvent::SmTransition(core::ptr::addr_of!(EndpointMachine__AwaitingDestroy));
    }
    pub unsafe fn CanStart(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).m_Enabled != 0 && (*this_).DeviceAllowsStart() != 0) as BOOLEAN;
    }
}
