use crate::prelude::*;
use ntkrnl_sys::ddk::{PIRP};
use core::ffi::c_void;























impl IdleMachine {
    pub unsafe fn Initialize(&mut self, Pdo: *mut HubPdo) {
        let this_: *mut Self = self;
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_PostLock));
        (*this_).m_Pdo = Pdo;
        (*this_).m_HeldIrp = core::ptr::null_mut();
        (*this_).m_NewIrp = core::ptr::null_mut();
        (*this_).m_FollowUpStatus = STATUS_PENDING;
        (*this_).m_FollowUp = IdleMachine_IDLE_FOLLOW_UP_FollowUpNone;
        (*this_).m_PowerChange = IdleMachine_IDLE_POWER_CHANGE_PowerUnchanged;
        (*this_).m_ReturnPending = FALSE;
        (*this_).m_SuspendSupported = FALSE;
        (*this_).m_CancelSeen = FALSE;

        (*this_).__base0.SmInitialize(&IdleMachine__Starting);
    }
    pub unsafe fn Post(&mut self, Event: IdleEvent, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut followUp: IdleMachine_IDLE_FOLLOW_UP = core::mem::zeroed();
        let mut finished: PIRP = core::ptr::null_mut();
        let mut callbackIrp: PIRP = core::ptr::null_mut();
        let mut status: NTSTATUS = 0;
        let mut MustPend: BOOLEAN = 0;
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_PostLock), core::ptr::addr_of_mut!(irql));

        (*this_).m_NewIrp = Irp;
        (*this_).m_FollowUp = IdleMachine_IDLE_FOLLOW_UP_FollowUpNone;
        (*this_).m_FollowUpStatus = STATUS_PENDING;
        (*this_).m_ReturnPending = FALSE;

        (*this_).__base0.SmPost(Event);

        followUp = (*this_).m_FollowUp;
        status = (*this_).m_FollowUpStatus;
        MustPend = (*this_).m_ReturnPending;

        if followUp == IdleMachine_IDLE_FOLLOW_UP_FollowUpCompleteHeld {
            finished = (*this_).m_HeldIrp;
            (*this_).m_HeldIrp = core::ptr::null_mut();
        } else if followUp == IdleMachine_IDLE_FOLLOW_UP_FollowUpRejectNew {
            finished = Irp;
        } else if followUp == IdleMachine_IDLE_FOLLOW_UP_FollowUpCallback {
            callbackIrp = (*this_).m_HeldIrp;
        }

        (*this_).m_NewIrp = core::ptr::null_mut();
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_PostLock), irql);

        if followUp == IdleMachine_IDLE_FOLLOW_UP_FollowUpCallback {
            (*this_).InvokeIdleCallback(callbackIrp);
            (*this_).Post(IdleEvent_ClientCallbackFinished, core::ptr::null_mut());
        } else if followUp == IdleMachine_IDLE_FOLLOW_UP_FollowUpWorkItem {
            (*this_).QueueIdleWorkItem();
        }

        if !finished.is_null() {
            (*this_).CompleteIdleRequest(finished, status);
        }

        if MustPend != 0 { STATUS_PENDING } else { status }
    }
    pub unsafe fn OnStarting(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != IdleEvent_Start {
            return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
        }

        (*this_).m_SuspendSupported = (*this_).SelectiveSuspendSupported();
        return SmMachine_IdleMachine_IdleEvent::SmTransition(if (*this_).m_SuspendSupported != 0 { core::ptr::addr_of!(IdleMachine__Ready) as _ } else { core::ptr::addr_of!(IdleMachine__SuspendUnsupported) as _ });
    }
    pub unsafe fn OnPresent(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == IdleEvent_PoweredUp || Event == IdleEvent_PoweringDown {
            return SmMachine_IdleMachine_IdleEvent::SmHandled();
        }

        return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
    }
    pub unsafe fn OnNoRequest(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == IdleEvent_Cleanup {
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Gone));
        }

        return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
    }
    pub unsafe fn OnReady(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_RequestSubmitted => {
                (*this_).HoldNew();
                if (*this_).ArmCancel((*this_).m_HeldIrp) != 0 {
                    (*this_).m_FollowUp = IdleMachine_IDLE_FOLLOW_UP_FollowUpWorkItem;
                    return SmMachine_IdleMachine_IdleEvent::SmTransition(&IdleMachine__AwaitingWorkItem);
                }

                /* Already canceled; the IRP was marked pending, so return pending */
                (*this_).FinishHeld(STATUS_CANCELLED);
                (*this_).m_ReturnPending = TRUE;
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }
            IdleEvent_RequestCanceled | IdleEvent_WorkItemRan => {
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }
            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSuspendUnsupported(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != IdleEvent_RequestSubmitted {
            return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
        }

        (*this_).HoldNew();
        if (*this_).ArmCancel((*this_).m_HeldIrp) != 0 {
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Parked));
        }

        (*this_).FinishHeld(STATUS_CANCELLED);
        return SmMachine_IdleMachine_IdleEvent::SmHandled();
    }
    pub unsafe fn OnParked(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_RequestSubmitted => {
                (*this_).RejectNew(STATUS_DEVICE_BUSY);
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }
            IdleEvent_RequestCanceled => {
                (*this_).FinishHeld(STATUS_CANCELLED);
                return SmMachine_IdleMachine_IdleEvent::SmTransition(&IdleMachine__SuspendUnsupported);
            }
            IdleEvent_Cleanup => {
                return (*this_).ReleaseForRemoval();
            }
            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnHolding(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_RequestSubmitted => {
                (*this_).RejectNew(STATUS_DEVICE_BUSY);
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }
            IdleEvent_WorkItemRan => {
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }
            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnPending(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_RequestCanceled => {
                (*this_).FinishHeld(STATUS_CANCELLED);
                return SmMachine_IdleMachine_IdleEvent::SmTransition(&IdleMachine__Ready as *const SmState_IdleMachine_IdleEvent);
            }
            IdleEvent_PoweredUp => {
                return (*this_).Release(STATUS_SUCCESS);
            }
            IdleEvent_PoweringDown => {
                return (*this_).Release(STATUS_POWER_STATE_INVALID);
            }
            IdleEvent_Cleanup => {
                return (*this_).ReleaseForRemoval();
            }
            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingWorkItem(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != IdleEvent_WorkItemRan {
            return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
        }

        (*this_).m_PowerChange = IdleMachine_IDLE_POWER_CHANGE_PowerUnchanged;
        (*this_).m_CancelSeen = FALSE;
        (*this_).m_FollowUp = IdleMachine_IDLE_FOLLOW_UP_FollowUpCallback;
        return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__CallbackRunning) as _);
    }
    pub unsafe fn OnCallbackRunning(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_ClientCallbackFinished => {
                return (*this_).EndCallback();
            }

            IdleEvent_PoweredUp | IdleEvent_PoweringDown => {
                if (*this_).m_PowerChange == IdleMachine_IDLE_POWER_CHANGE_PowerUnchanged && (*this_).m_CancelSeen == 0 {
                    (*this_).m_PowerChange = if Event == IdleEvent_PoweredUp {
                        IdleMachine_IDLE_POWER_CHANGE_PowerUp
                    } else {
                        IdleMachine_IDLE_POWER_CHANGE_PowerDown
                    };
                }
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }

            IdleEvent_RequestCanceled => {
                /* A second cancel is not expected */
                if (*this_).m_CancelSeen != 0 {
                    return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
                }

                (*this_).m_CancelSeen = TRUE;
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }

            IdleEvent_Cleanup => {
                return SmMachine_IdleMachine_IdleEvent::SmTransition(&IdleMachine__CallbackRemoved);
            }

            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAwaitingCancel(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_RequestCanceled => {
                (*this_).FinishHeld(STATUS_CANCELLED);
                return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Ready) as *const SmState_IdleMachine_IdleEvent);
            }

            IdleEvent_Cleanup => {
                return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__AwaitingCancelRemoved) as *const SmState_IdleMachine_IdleEvent);
            }

            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnRemoved(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            IdleEvent_RequestSubmitted => {
                (*this_).RejectNew(STATUS_NO_SUCH_DEVICE);
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }

            IdleEvent_RequestCanceled | IdleEvent_WorkItemRan => {
                return SmMachine_IdleMachine_IdleEvent::SmHandled();
            }

            _ => {
                return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnCallbackRemoved(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == IdleEvent_ClientCallbackFinished {
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Gone));
        }

        return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
    }
    pub unsafe fn OnAwaitingCancelRemoved(&mut self, Event: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != IdleEvent_RequestCanceled {
            return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
        }

        (*this_).FinishHeld(STATUS_NO_SUCH_DEVICE);
        return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Gone));
    }
    pub unsafe fn FinishHeld(&mut self, Status: NTSTATUS) {
        let this_: *mut Self = self;
        (*this_).m_FollowUp = IdleMachine_IDLE_FOLLOW_UP_FollowUpCompleteHeld;
        (*this_).m_FollowUpStatus = Status;
    }
    pub unsafe fn RejectNew(&mut self, Status: NTSTATUS) {
        let this_: *mut Self = self;
        (*this_).m_FollowUp = IdleMachine_IDLE_FOLLOW_UP_FollowUpRejectNew;
        (*this_).m_FollowUpStatus = Status;
    }
    pub unsafe fn HoldNew(&mut self) {
        let this_: *mut Self = self;
        NT_ASSERT!((*this_).m_HeldIrp.is_null());

        (*this_).m_HeldIrp = (*this_).m_NewIrp;
        (*this_).MarkRequestPending((*this_).m_HeldIrp);
    }
    pub unsafe fn Release(&mut self, Status: NTSTATUS) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).DisarmCancel((*this_).m_HeldIrp) == 0 {
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__AwaitingCancel));
        }

        (*this_).FinishHeld(Status);
        return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Ready));
    }
    pub unsafe fn ReleaseForRemoval(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).DisarmCancel((*this_).m_HeldIrp) == 0 {
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__AwaitingCancelRemoved));
        }

        (*this_).FinishHeld(STATUS_NO_SUCH_DEVICE);
        return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Gone));
    }
    pub unsafe fn EndCallback(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let status: NTSTATUS;

        if (*this_).m_PowerChange == IdleMachine_IDLE_POWER_CHANGE_PowerUp {
            status = STATUS_SUCCESS;
        } else if (*this_).m_PowerChange == IdleMachine_IDLE_POWER_CHANGE_PowerDown {
            status = STATUS_POWER_STATE_INVALID;
        } else {
            status = STATUS_CANCELLED;
        }

        if (*this_).m_CancelSeen != 0 {
            (*this_).FinishHeld(status);
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__Ready));
        }

        if (*this_).m_PowerChange == IdleMachine_IDLE_POWER_CHANGE_PowerUnchanged {
            return SmMachine_IdleMachine_IdleEvent::SmTransition(core::ptr::addr_of!(IdleMachine__CallbackDone));
        }

        return (*this_).Release(status);
    }
}
