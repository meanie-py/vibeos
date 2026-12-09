use crate::prelude::*;
use core::ffi::c_void;


















































impl DeviceMachine {
    pub unsafe fn Initialize(&mut self, Device: *mut HubChild) {
        let this_: *mut Self = self;
        (*this_).m_Device = Device;
        (*this_).m_Next = None;
        (*this_).m_Then = None;
        (*this_).m_Start = None;
        (*this_).m_AfterDelete = None;
        (*this_).m_AfterDisable = None;
        (*this_).m_Resume = None;
        (*this_).m_AfterReenum = None;
        (*this_).m_AfterConfigure = None;
        (*this_).m_AfterProgram = None;
        (*this_).m_AfterPurge = None;
        (*this_).m_ReturnTo = core::ptr::null();
        (*this_).m_Result = DsmEvent_Succeeded;
        (*this_).m_HubEvent = DsmEvent_PortDetached;
        (*this_).m_DelayKind = DsmDelayEnumRetry;
        (*this_).m_ReenumKind = DsmReenumUnconfigured;
        (*this_).m_ReenumForceReset = FALSE;
        (*this_).m_DetachEndsReset = FALSE;
        (*this_).m_ConfigFullLength = FALSE;
        (*this_).m_FromConfigured = FALSE;
        (*this_).m_FailedPoweredUp = FALSE;
        (*this_).m_EndpointsConfigured = FALSE;
        (*this_).m_ChildForgotten = FALSE;
        (*this_).m_Unregistered = FALSE;
        (*this_).m_PortMayResume = FALSE;
        (*this_).m_D3Cold = FALSE;
        (*this_).m_ContextGone = FALSE;

        (*this_).__base0.SmInitialize(core::ptr::addr_of!(DeviceMachine__AwaitingAttach));
    }
    pub unsafe fn SmReference(&mut self) {
        let this_: *mut Self = self;
        (*this_).ReferenceDevice();
    }
    pub unsafe fn SmDereference(&mut self) {
        let this_: *mut Self = self;
        (*this_).DereferenceDevice();
    }
    pub unsafe fn SmQueuePassive(&mut self) {
        let this_: *mut Self = self;
        (*this_).QueuePassiveWork();
    }
    pub unsafe fn SmCancelTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*this_).CancelStateTimer();
    }
    pub unsafe fn KindWithin(&mut self, Allowed: ULONG) -> BOOLEAN {
        let this_: *mut Self = self;
        if ((*this_).DeviceKind() & !Allowed) == 0 { 1 } else { 0 }
    }
    pub unsafe fn Wait(&mut self, Target: *const SmState_DeviceMachine_DsmEvent, Next: Option<unsafe fn(&mut DeviceMachine, DsmEvent) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Next = Next;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(Target);
    }
    pub unsafe fn AtPassive(&mut self, Then: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Then = Then;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__PassiveStep);
    }
    pub unsafe fn EndWith(&mut self, Result: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Result = Result;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__Ending));
    }
    pub unsafe fn OnShared(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        return ((*this_).m_Next.unwrap_unchecked())(&mut *this_, Event);
    }
    pub unsafe fn EnterPassiveStep(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let Then = (*this_).m_Then.unwrap_unchecked();
        let adj = (*this_).__m_Then_adj;
        let obj = ((this_ as *mut u8).offset(adj)) as *mut DeviceMachine;
        return Then(&mut *obj);
    }
    pub unsafe fn EnterEnding(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmReturn((*this_).m_Result);
    }
    pub unsafe fn EnterDisablingPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestPortDisable();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterDelaying(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).m_DelayKind {
            DsmDelayEnumRetry => {
                (*this_).StartRetryTimer();
            }

            DsmDelayPostReset => {
                (*this_).StartPostResetTimer();
            }

            DsmDelayPostResetLong => {
                (*this_).StartLongPostResetTimer();
            }

            DsmDelayPostResetSuperSpeed => {
                (*this_).StartSuperSpeedPostResetTimer();
            }

            DsmDelayPostAddress => {
                (*this_).ArmPostAddressTimer();
            }

            DsmDelayDuplicate => {
                (*this_).ArmDuplicateDeviceTimer();
            }

            _ => {}
        }

        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn Delay(&mut self, Kind: DSM_DELAY, Next: Option<unsafe fn(&mut DeviceMachine, DsmEvent) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_DelayKind = Kind;
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__Delaying), Next);
    }
    pub unsafe fn EnterEnablingDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).EnableDeviceInController();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterResettingPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestPortReset();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterNotifyingReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyDeviceReset();
        SmMachine_DeviceMachine_DsmEvent::SmHandled()
    }
    pub unsafe fn EnterReadingFirstDescriptor(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadFirstDescriptor();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn CallWait(&mut self, Target: *const SmState_DeviceMachine_DsmEvent, Next: Option<unsafe fn(&mut DeviceMachine, DsmEvent) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Next = Next;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(Target);
    }
    pub unsafe fn CallAtPassive(&mut self, Then: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Then = Then;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(&DeviceMachine__PassiveStep);
    }
    pub unsafe fn DeleteThen(&mut self, After: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_AfterDelete = After;
        return (*this_).AtPassive(Some(DeviceMachine::DeleteDeviceThen));
    }
    pub unsafe fn EndFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn EndDetached(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).EndWith(DsmEvent_PortDetached)
    }
    pub unsafe fn EndWithHubEvent(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).EndWith((*this_).m_HubEvent);
    }
    pub unsafe fn EndOnHubOrDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortDetached || Event == DsmEvent_HubStopping || Event == DsmEvent_HubSuspending {
            return (*this_).EndWith(Event);
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn EndOnResetForHub(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }
            DsmEvent_PortResetDone | DsmEvent_PortResetTimeout | DsmEvent_PortResetAbortedForSuspend | DsmEvent_PortFault => {
                return (*this_).EndWith((*this_).m_HubEvent);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EndAfterTimer(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortDetached {
            if (*this_).StopTimer() != 0 {
                return (*this_).EndWith(DsmEvent_PortDetached);
            }

            return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach) as *const SmState_DeviceMachine_DsmEvent, Some(DeviceMachine::EndDetachedOnTimer));
        }

        (*this_).m_HubEvent = Event;
        if (*this_).StopTimer() != 0 {
            return (*this_).EndWith(Event);
        }

        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPort) as *const SmState_DeviceMachine_DsmEvent, Some(DeviceMachine::EndForHubOnTimer));
    }
    pub unsafe fn EndDetachedOnTimer(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_TimerFired {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_PortDetached);
    }
    pub unsafe fn EndForHubOnTimer(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortDetached => {
                return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__TimerAfterDetach), Some(DeviceMachine::EndDetachedOnTimer));
            }

            DsmEvent_TimerFired => {
                return (*this_).EndWith((*this_).m_HubEvent);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterStarting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let f = (*this_).m_Then.unwrap_unchecked();
        let adj_this = ((this_ as *mut u8).offset((*this_).__m_Then_adj)) as *mut DeviceMachine;
        return f(&mut *adj_this);
    }
    pub unsafe fn CallStep(&mut self, Then: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Then = Then;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(&DeviceMachine__Starting);
    }
    pub unsafe fn EnterRequesting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let adjusted_this = (this_ as *mut u8).offset((*this_).__m_Start_adj) as *mut DeviceMachine;
        ((*this_).m_Start.unwrap_unchecked())(&mut *adjusted_this);
        SmMachine_DeviceMachine_DsmEvent::SmHandled()
    }
    pub unsafe fn Request(&mut self, Target: *const SmState_DeviceMachine_DsmEvent, Start: Option<unsafe fn(&mut DeviceMachine)>, Next: Option<unsafe fn(&mut DeviceMachine, DsmEvent) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Start = Start;
        return (*this_).Wait(Target, Next);
    }
    pub unsafe fn CallRequest(&mut self, Target: *const SmState_DeviceMachine_DsmEvent, Start: Option<unsafe fn(&mut DeviceMachine)>, Next: Option<unsafe fn(&mut DeviceMachine, DsmEvent) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_Start = Start;
        return (*this_).CallWait(Target, Next);
    }
    pub unsafe fn EnterCancelingTransfer(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).CancelTransfer();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterSuspendingPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestPortSuspend();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterResumingPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestPortResume();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn ForwardStreams(&mut self, ReturnTo: *const SmState_DeviceMachine_DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ReturnTo = ReturnTo;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ForwardingStreams));
    }
    pub unsafe fn EnterForwardingStreams(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ForwardToController();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterDisablingEndpoints(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DisableAllEndpoints();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnForwardingStreams(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerRequestDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        if (*this_).m_ReturnTo.is_null() {
            return ((*this_).m_Resume.unwrap_unchecked())(&mut *this_);
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition((*this_).m_ReturnTo);
    }
    pub unsafe fn CancelTransferAndEnd(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_HubEvent = Event;
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__CancelingTransfer), Some(DeviceMachine::EndOnTransferCanceled));
    }
    pub unsafe fn EndOnTransferCanceled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith((*this_).m_HubEvent);
    }
    pub unsafe fn EnterDisablingDevice(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DisableDeviceInController();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterSettingPdCharging(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SetPdChargingPolicy();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn DisableAndDelete(&mut self, After: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_AfterDelete = After;
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__DisablingDevice), Some(DeviceMachine::DeleteOnceDisabled));
    }
    pub unsafe fn DeleteOnceDisabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).AtPassive(Some(DeviceMachine::DeleteDeviceThen));
    }
    pub unsafe fn DeleteDeviceThen(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DeleteDefaultEndpoint();
        (*this_).DeleteDeviceInController();
        let f = (*this_).m_AfterDelete.unwrap_unchecked();
        let adj = (*this_).__m_AfterDelete_adj;
        let obj: &mut DeviceMachine = &mut *((this_ as *mut u8).offset(adj) as *mut DeviceMachine);
        return f(obj);
    }
}
