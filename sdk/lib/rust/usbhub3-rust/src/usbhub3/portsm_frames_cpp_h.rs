use crate::prelude::*;
use core::ffi::c_void;

























































































impl PortMachine {
    pub unsafe fn OnChangeIdle20(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).ResetChangeAccumulator();
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ChangeReading20));
    }
    pub unsafe fn OnChangeReading20(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ParkChange20(TRUE);
        }

        if Event == PortEvent_TransferDone {
            return (*this_).CheckPending20(
                core::ptr::addr_of!(PortMachine__ChangeAcking20),
                core::ptr::addr_of!(PortMachine__ChangeReporting20),
            );
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnChangeAcking20(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ParkChange20(TRUE);
        }

        if Event == PortEvent_TransferDone {
            return (*this_).CheckPending20(
                core::ptr::addr_of!(PortMachine__ChangeAcking20),
                core::ptr::addr_of!(PortMachine__ChangeReading20),
            );
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnChangeParked20(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_StatusChanged {
            return (*this_).ParkChange20(FALSE);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn EnterChangeReporting20(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let change: PortEvent = (*this_).NextChange();

        (*this_).ResumeInterruptTransfer();
        return SmMachine_PortMachine_PortEvent::SmReturn(change);
    }
    pub unsafe fn EnterChangeParked20(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResumeInterruptTransfer();

        if (*this_).m_ParkResetsHub != 0 {
            (*this_).m_ParkResetsHub = FALSE;
            (*this_).RequestHubReset();
        }

        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn OnChangeIdle30(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ChangeChecking30) as *const SmState_PortMachine_PortEvent);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnChangeChecking30(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeResetBusy | PortEvent_ChangeResetDone => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }
            PortEvent_ChangeLinkError => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }
            PortEvent_ChangeNone | PortEvent_ChangeResumed => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ChangeIdle30) as _);
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResetChangeIdle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetChangeChecking));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnResetChangeChecking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeNone | PortEvent_ChangeLinkError => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetChangeIdle));
            }
            PortEvent_ChangeResumed | PortEvent_ChangeError => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }
            PortEvent_ChangeResetBusy => {
                if (*this_).PollResetCompletion() != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetPollWait));
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetChangeIdle));
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResetPollWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_ResetPollExpired {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetPollChecking) as *const SmState_PortMachine_PortEvent);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnResetPollChecking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeLinkError | PortEvent_ChangeResumed => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }

            PortEvent_ChangeNone => {
                if (*this_).LinkInU0() != 0 {
                    return (*this_).ReturnFromFrame(PortEvent_ChangeResetDone);
                }
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }

            PortEvent_ChangeResetBusy => {
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__ResetChangeChecking) as _,
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumeChangeIdle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeChangeChecking));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnResumeChangeChecking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeNone => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeChangeIdle) as *const SmState_PortMachine_PortEvent);
            }
            PortEvent_ChangeLinkError => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }
            PortEvent_ChangeError | PortEvent_ChangeResetBusy | PortEvent_ChangeResetDone => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterPlainStatusRead(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStatusRead(PortMachine_READ_KIND_ReadPlain);
    }
    pub unsafe fn EnterResetPollWait(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartTimer(PsmTimerResetPoll);
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterResetPollChecking(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStatusRead(PortMachine_READ_KIND_ReadNoChange);
    }
    pub unsafe fn OnStatusReading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).StatusFailed();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        match (*this_).PendingChange() {
            PsmPendingChange => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__StatusAcking) as _);
            }
            PsmPendingError => {
                return (*this_).StatusFailed();
            }
            _ => {
                return (*this_).StatusQuiet();
            }
        }
    }
    pub unsafe fn OnStatusAcking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).StatusFailed();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        let Pending: PSM_PENDING = (*this_).PendingChange();
        if Pending == PsmPendingChange {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                core::ptr::addr_of!(PortMachine__StatusAcking) as *const SmState_PortMachine_PortEvent,
            );
        } else if Pending == PsmPendingError {
            return (*this_).StatusFailed();
        } else {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                core::ptr::addr_of!(PortMachine__StatusReading) as *const SmState_PortMachine_PortEvent,
            );
        }
    }
    pub unsafe fn EnterStatusReading(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_ReadFresh != 0 {
            (*this_).m_ReadFresh = FALSE;
            (*this_).ResetChangeAccumulator();
            (*this_).KeepHubAwake();
        }

        (*this_).SendGetStatus();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterStatusReporting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResumeInterruptTransfer();
        return SmMachine_PortMachine_PortEvent::SmReturn((*this_).NextChange());
    }
    pub unsafe fn EnterStatusFailing(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResumeInterruptTransfer();
        return SmMachine_PortMachine_PortEvent::SmReturn(PortEvent_ChangeNeedsHubReset);
    }
    pub unsafe fn OnDrainIdle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_DisableRequest | PortEvent_SuspendRequest | PortEvent_ResetRequest | PortEvent_ResumeRequest => {
                return (*this_).FailDeviceRequest();
            }

            PortEvent_HibernateRequest => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).FailDeviceRequest();
            }

            PortEvent_WarmResetRequest => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).FailDeviceRequest();
            }

            PortEvent_StatusChanged => {
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    (if (*this_).m_Usb3 != 0 {
                        &PortMachine__DrainChecking
                    } else {
                        &PortMachine__DrainReading
                    }) as *const SmState_PortMachine_PortEvent,
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDrainEmptyIdle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                if (*this_).m_Usb3 != 0 {
                    core::ptr::addr_of!(PortMachine__DrainChecking) as *const SmState_PortMachine_PortEvent
                } else {
                    core::ptr::addr_of!(PortMachine__DrainReading) as *const SmState_PortMachine_PortEvent
                },
            );
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDrainReading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DrainRearming));
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).PendingChange() == PsmPendingChange {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DrainAcking));
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DrainRearming));
    }
    pub unsafe fn OnDrainAcking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == PortEvent_TransferDone) || (Event == PortEvent_TransferFailed) {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DrainRearming) as _);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDrainChecking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeNone
            | PortEvent_ChangeResetDone
            | PortEvent_ChangeNeedsHubReset
            | PortEvent_ChangeLinkError
            | PortEvent_ChangeOverCurrentCleared
            | PortEvent_ChangeResetBusy
            | PortEvent_ChangeError
            | PortEvent_ChangeOverCurrent
            | PortEvent_ChangeResumed
            | PortEvent_ChangeConnect => {
                return (*this_).DrainDone();
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterDrainRearming(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResumeInterruptTransfer();
        return (*this_).DrainDone();
    }
    pub unsafe fn OnPowerOnSending(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__PowerOnSettling);
        }

        if Event != PortEvent_TransferFailed {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TakePortPowerReference();
        if (*this_).m_Usb3 != 0 {
            return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__PowerUpResetHub);
    }
    pub unsafe fn OnPowerOnSettling(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmTransition(if (*this_).m_Usb3 != 0 {
                &PortMachine__StartReading30
            } else {
                &PortMachine__StartReading20
            });
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnStartReading20(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).TakePortPowerReference();
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__PowerUpResetHub);
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TakePortPowerReference();
        return (*this_).ReturnFromFrame((*this_).LostChange());
    }
    pub unsafe fn OnStartReadingFirst(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).TakePortPowerReference();
            return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(
            if (*this_).PortPowered() != 0 {
                core::ptr::addr_of!(PortMachine__StartReading30)
            } else {
                core::ptr::addr_of!(PortMachine__PowerOnSending)
            },
        );
    }
    pub unsafe fn OnStartReading30(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }

            PortEvent_ChangeResumed | PortEvent_ChangeResetDone | PortEvent_ChangeLinkError => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnPowerUpParked(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PowerUpRearming));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn EnterPowerOnSettling(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartTimer(PsmTimerPowerOn);
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterPowerUpResetHub(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestHubReset();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterPowerUpRearming(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResumeInterruptTransfer();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn OnResumePowering(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ResumeSettling);
        }

        if Event != PortEvent_TransferFailed {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TakePortPowerReference();
        return (*this_).ResumeStateDisabled();
    }
    pub unsafe fn OnResumeSettling(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeReading));
        }

        SmMachine_PortMachine_PortEvent::SmUnhandled()
    }
    pub unsafe fn OnResumeReading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut bits: PSM_PORT_BITS = core::mem::zeroed();

        if Event == PortEvent_TransferFailed {
            (*this_).TakePortPowerReference();
            return (*this_).ResumeStateDisabled();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TakePortPowerReference();

        (*this_).ReadPortBits(core::ptr::addr_of_mut!(bits));
        if bits.OverCurrent != 0 || bits.OverCurrentChanged != 0 {
            (*this_).MarkOverCurrentCause();
            return (*this_).ReturnFromFrame(if bits.OverCurrent != 0 {
                PortEvent_ChangeOverCurrent
            } else {
                PortEvent_ChangeOverCurrentCleared
            });
        }

        if (*this_).DeviceConnected() != 0 {
            return (*this_).ResumeConnectCheck();
        }

        (*this_).StartTimer(PsmTimerReconnect);
        return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ReconnectWait);
    }
    pub unsafe fn OnResumeAckingConnect(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResumeStateDisabled();
        }

        if Event == PortEvent_TransferDone {
            return (*this_).ResumeReadDone();
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnReconnectWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_StatusChanged => {
                (*this_).ResetChangeAccumulator();
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ReconnectReading);
            }

            PortEvent_HubStopping => {
                if (*this_).StopTimer() != 0 {
                    return (*this_).ReturnFromFrame(PortEvent_HubStopping);
                }
                (*this_).m_ReconnectFlushOnStop = TRUE;
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ReconnectFlush);
            }

            PortEvent_TimerExpired => {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ResumeRereading);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnReconnectReading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferDone {
            return (*this_).ReconnectCheck();
        }

        if Event == PortEvent_TransferFailed {
            return (*this_).ReconnectStatusFailed();
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnReconnectAcking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferDone {
            return (*this_).ReconnectCheck();
        }

        if Event == PortEvent_TransferFailed {
            return (*this_).ReconnectStatusFailed();
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnReconnectFlush(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).m_ReconnectFlushOnStop != 0 {
            return (*this_).ReturnFromFrame(PortEvent_HubStopping);
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SystemResumeRereading));
    }
    pub unsafe fn OnResumeRereading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResumeStateDisabled();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).DeviceConnected() != 0 {
            return (*this_).ResumeConnectCheck();
        }

        return (*this_).ResumeReadDone();
    }
    pub unsafe fn OnSystemResumeReading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeNone => {
                (*this_).TellDevice(PsmNoticeStateSuspended);
                return (*this_).ReturnFromFrame(PortEvent_SubDone);
            }

            PortEvent_ChangeResumed => {
                (*this_).TellDevice(PsmNoticeStateEnabled);
                return (*this_).ReturnFromFrame(PortEvent_ChangeResumed);
            }

            PortEvent_ChangeConnect => {
                if (*this_).DeviceConnected() != 0 {
                    (*this_).TellDevice(PsmNoticeEnabledOnReconnect);
                    return (*this_).ReturnFromFrame(PortEvent_ChangeResumed);
                }
                (*this_).StartTimer(PsmTimerReconnect);
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__SystemReconnectWait) as _,
                );
            }

            PortEvent_ChangeResetBusy => {
                (*this_).TellDevice(PsmNoticeStateDisabled);
                (*this_).ForceResetOnEnumeration();
                return (*this_).ReturnFromFrame(PortEvent_ChangeResetBusy);
            }

            PortEvent_ChangeLinkError | PortEvent_ChangeResetDone => {
                return (*this_).SystemResumeFailed();
            }

            PortEvent_ChangeError => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSystemReconnectWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubStopping => {
                if (*this_).StopTimer() != 0 {
                    return (*this_).ReturnFromFrame(PortEvent_HubStopping);
                }
                (*this_).m_ReconnectFlushOnStop = TRUE;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReconnectFlush) as _);
            }

            PortEvent_StatusChanged => {
                if (*this_).StopTimer() != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SystemResumeRereading) as _);
                }
                (*this_).m_ReconnectFlushOnStop = FALSE;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReconnectFlush) as _);
            }

            PortEvent_TimerExpired => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSystemResumeRereading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeLinkError => {
                return (*this_).SystemResumeFailed();
            }

            PortEvent_ChangeResumed | PortEvent_ChangeError | PortEvent_ChangeResetDone | PortEvent_ChangeResetBusy => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }

            PortEvent_ChangeNone => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }

            PortEvent_ChangeConnect => {
                (*this_).TellDevice(PsmNoticeEnabledOnReconnect);
                return (*this_).ReturnFromFrame(PortEvent_ChangeResumed);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterAckingChange(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendAckChange();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterReconnectRearming(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ResumeInterruptTransfer();

        if (*this_).DeviceConnected() != 0 && (*this_).StopTimer() != 0 {
            return (*this_).ResumeReadDone();
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReconnectWait));
    }
    pub unsafe fn EnterStartResumeStatusRead(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStatusRead(PortMachine_READ_KIND_ReadStartResume);
    }
    pub unsafe fn OnSuspendIdle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != PortEvent_StatusChanged {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).ResetChangeAccumulator();
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SuspendReading) as *const SmState_PortMachine_PortEvent);
    }
    pub unsafe fn OnSuspendReading(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut bits: PSM_PORT_BITS = core::mem::zeroed();
        let mut change: PortEvent;

        if Event == PortEvent_TransferFailed {
            return (*this_).ParkChange20(TRUE);
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        let PendingChange_ = (*this_).PendingChange();
        if PendingChange_ == PsmPendingChange {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SuspendAcking) as _);
        } else if PendingChange_ == PsmPendingError {
            return (*this_).ParkChange20(TRUE);
        } else {
            // default: break
        }

        change = (*this_).NextChange();
        if change == PortEvent_ChangeResetDone || change == PortEvent_ChangeDisabled {
            return (*this_).ReportSuspendChange(PortEvent_ChangeError);
        } else if change == PortEvent_ChangeError {
            (*this_).ReadPortBits(core::ptr::addr_of_mut!(bits));
            if bits.Connected != 0 && bits.Enabled == 0 {
                return (*this_).ReportSuspendChange(PortEvent_ChangeConnect);
            }
            return (*this_).ReportSuspendChange(PortEvent_ChangeError);
        } else if change == PortEvent_ChangeResumed {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SuspendRecovery) as _);
        } else if change == PortEvent_ChangeOverCurrentCleared || change == PortEvent_ChangeConnect || change == PortEvent_ChangeOverCurrent {
            return (*this_).ReportSuspendChange(change);
        } else {
            SM_BREAK!("Port change not valid on a suspended port");
            return SmMachine_PortMachine_PortEvent::SmHandled();
        }
    }
    pub unsafe fn OnSuspendAcking(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ParkChange20(TRUE);
        }

        if Event == PortEvent_TransferDone {
            return (*this_).CheckPending20(
                core::ptr::addr_of!(PortMachine__SuspendAcking) as *const SmState_PortMachine_PortEvent,
                core::ptr::addr_of!(PortMachine__SuspendReading) as *const SmState_PortMachine_PortEvent,
            );
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnSuspendRecovery(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return (*this_).ReportSuspendChange(PortEvent_ChangeResumed);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn EnterSuspendRecovery(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartTimer(PsmTimerResumeRecovery);
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterSuspendReporting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_SuspendReport == PortEvent_ChangeResumed {
            (*this_).TellDevice(PsmNoticeResumed);
        }

        (*this_).ResumeInterruptTransfer();

        if (*this_).m_SuspendReport != PortEvent_ChangeConnect {
            return (*this_).ReturnFromFrame((*this_).m_SuspendReport);
        }

        if (*this_).D3ColdEnabled() == 0 {
            return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
        }

        /* The device lost power while suspended, give it time to come back */
        if (*this_).DeviceConnected() == 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3Idle));
        }

        (*this_).StartTimer(PsmTimerDebounce);
        (*this_).m_D3AfterResume = FALSE;
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3Debouncing));
    }
    pub unsafe fn OnD3Idle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeDisabled | PortEvent_ChangeResetDone | PortEvent_ChangeError | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).D3ConnectCheck(FALSE);
            }

            PortEvent_ChangeConnect => {
                if (*this_).m_Usb3 == 0 {
                    return (*this_).D3ConnectCheck(FALSE);
                }
                if (*this_).DevicePresent() == 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3Idle);
                }
                (*this_).TellDevice(PsmNoticeEnabledOnReconnect);
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3ResumeAckWait);
            }

            PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared | PortEvent_HubStopping => {
                return (*this_).ReturnFromFrame(Event);
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).ReturnFromFrame(Event);
            }

            PortEvent_ResumeRequest | PortEvent_DisableRequest => {
                (*this_).StartTimer(PsmTimerD3ColdReconnect);
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3ReconnectWait);
            }

            PortEvent_HubSuspending => {
                (*this_).DropPortPowerReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3PoweredOff);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3PoweredOff(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubResumedInS0 => {
                return (*this_).PowerUp(core::ptr::addr_of!(PortMachine__D3Idle));
            }

            PortEvent_HubResumed | PortEvent_HubResumedWithReset => {
                if (*this_).m_Usb3 != 0 {
                    (*this_).TellDevice(PsmNoticeStateSuspended);
                    return (*this_).PowerUp(core::ptr::addr_of!(PortMachine__D3Idle));
                }
                (*this_).m_D3PowerUpWarm = (Event == PortEvent_HubResumed) as BOOLEAN;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3PoweringUp));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3PoweringUp(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared => {
                return (*this_).ReturnFromFrame(Event);
            }
            PortEvent_SubDone | PortEvent_ChangeConnect | PortEvent_ChangeError | PortEvent_ChangeResumed | PortEvent_ChangeResetDone => {
                if (*this_).DeviceConnected() == 0 {
                    return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
                }
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return (*this_).ReturnFromFrame(PortEvent_ChangeDisabled);
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3Debouncing(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeConnect | PortEvent_ChangeResumed | PortEvent_ChangeResetDone => {
                return (*this_).D3StopDebounceTimer();
            }
            PortEvent_ChangeOverCurrent => {
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingOverCurrent);
            }
            PortEvent_ChangeOverCurrentCleared => {
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingOverCurrentCleared);
            }
            PortEvent_TimerExpired => {
                if (*this_).m_D3AfterResume == 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3ResumeAckWait);
                }
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return (*this_).ReturnFromFrame(PortEvent_ChangeDisabled);
            }
            PortEvent_HubStopping => {
                (*this_).m_D3FlushReturn = PortEvent_HubStopping;
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3FlushThenReturn);
            }
            PortEvent_HubSuspending => {
                if (*this_).m_D3AfterResume != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).m_D3FlushReturn = PortEvent_HubSuspending;
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__D3FlushThenReturn);
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3DebounceFlush(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_TimerExpired => {
                return (*this_).D3ConnectCheck((*this_).m_D3AfterResume);
            }

            PortEvent_HubStopping => {
                (*this_).m_D3FlushReturn = PortEvent_HubStopping;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3FlushThenReturn) as _);
            }

            PortEvent_HubSuspending => {
                if (*this_).m_D3AfterResume != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).m_D3FlushReturn = PortEvent_HubSuspending;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3FlushThenReturn) as _);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3FlushThenReturn(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return (*this_).ReturnFromFrame((*this_).m_D3FlushReturn);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnD3ResumeAckWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResetDone | PortEvent_ChangeResumed | PortEvent_ChangeDisabled | PortEvent_ChangeError => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).D3ConnectCheck(FALSE);
            }

            PortEvent_ChangeConnect => {
                if (*this_).m_Usb3 == 0 {
                    return (*this_).D3ConnectCheck(FALSE);
                }
                if (*this_).DevicePresent() != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3ResumeAckWait) as _);
                }
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }

            PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared | PortEvent_HubStopping => {
                return (*this_).ReturnFromFrame(Event);
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).ReturnFromFrame(Event);
            }

            PortEvent_ResumeRequest => {
                if (*this_).m_Usb3 != 0 {
                    return (*this_).ReturnFromFrame(PortEvent_ChangeResumed);
                }
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return (*this_).ReturnFromFrame(PortEvent_ChangeDisabled);
            }

            PortEvent_DisableRequest => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return (*this_).ReturnFromFrame(PortEvent_ChangeDisabled);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3ReconnectWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResumed | PortEvent_ChangeError | PortEvent_ChangeResetDone => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                if (*this_).DeviceConnected() != 0 {
                    return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingReattach);
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__D3ReconnectWait) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_ChangeConnect => {
                let cond: BOOLEAN = if (*this_).m_Usb3 != 0 {
                    (*this_).DevicePresent()
                } else {
                    (*this_).DeviceConnected()
                };
                if cond != 0 {
                    return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingReattach);
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__D3ReconnectWait) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_ChangeDisabled => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingReattach);
            }

            PortEvent_ChangeOverCurrent => {
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingOverCurrent);
            }

            PortEvent_ChangeOverCurrentCleared => {
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingOverCurrentCleared);
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingHubReset);
            }

            PortEvent_HubStopping => {
                return (*this_).D3StopReconnectTimer(PortMachine_D3_PENDING_D3PendingStop);
            }

            PortEvent_TimerExpired => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnD3ReconnectFlush(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return (*this_).D3PendingDone((*this_).m_D3Pending);
        }

        /* Only the hub stop flush has nothing more to wait for */
        if (Event == PortEvent_HubStopping) && ((*this_).m_D3Pending != PortMachine_D3_PENDING_D3PendingStop) {
            (*this_).m_D3Pending = PortMachine_D3_PENDING_D3PendingStop;
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3ReconnectFlush) as _);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn EnterD3PoweringUp(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(if (*this_).m_D3PowerUpWarm != 0 {
            core::ptr::addr_of!(PortMachine__ResumeReading) as *const SmState_PortMachine_PortEvent
        } else {
            core::ptr::addr_of!(PortMachine__ResumePowering) as *const SmState_PortMachine_PortEvent
        });
    }
    pub unsafe fn OnWakeArming(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).RequestHubReset();
        } else if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        return (*this_).ReturnFromFrame(PortEvent_SubDone);
    }
    pub unsafe fn EnterWakeArming(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut enable: BOOLEAN = (*this_).HubArmedForWake();

        if enable == 0 {
            enable = (*this_).BootDeviceReturning();
        }

        (*this_).KeepHubAwake();
        (*this_).SendRemoteWake(enable);
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn CallStatusRead(&mut self, Kind: READ_KIND) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ReadKind = Kind;
        (*this_).m_ReadFresh = TRUE;
        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__StatusReading));
    }
    pub unsafe fn CheckPending20(&mut self, Acking: *const SmState_PortMachine_PortEvent, Quiet: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).PendingChange() {
            PsmPendingChange => {
                return SmMachine_PortMachine_PortEvent::SmTransition(Acking);
            }
            PsmPendingError => {
                return (*this_).ParkChange20(TRUE);
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmTransition(Quiet);
            }
        }
    }
    pub unsafe fn ParkChange20(&mut self, ResetHub: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ParkResetsHub = ResetHub;
        return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ChangeParked20);
    }
    pub unsafe fn ResumeReadDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let ev = (*this_).LostChange();
        return (*this_).ReturnFromFrame(ev);
    }
    pub unsafe fn ResumeConnectCheck(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ConnectChangedOnResume() != 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeAckingConnect));
        }

        return (*this_).ResumeReadDone();
    }
    pub unsafe fn ResumeStateDisabled(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).TellDevice(PsmNoticeStateDisabled);
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PowerUpResetHub) as *const SmState_PortMachine_PortEvent);
    }
    pub unsafe fn ReconnectCheck(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).PendingChange() {
            PsmPendingChange => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReconnectAcking));
            }
            PsmPendingError => {
                return (*this_).ReconnectStatusFailed();
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReconnectRearming));
            }
        }
    }
    pub unsafe fn ReconnectStatusFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).TellDevice(PsmNoticeStateDisabled);
        (*this_).RequestHubReset();
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PowerUpRearming));
    }
    pub unsafe fn D3ConnectCheck(&mut self, AfterResume: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).DeviceConnected() != 0 {
            (*this_).StartTimer(PsmTimerDebounce);
            (*this_).m_D3AfterResume = AfterResume;
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3Debouncing));
        }

        if AfterResume != 0 {
            return (*this_).ReturnFromFrame(PortEvent_ChangeConnect);
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3Idle));
    }
    pub unsafe fn D3StopReconnectTimer(&mut self, Pending: D3_PENDING) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).D3PendingDone(Pending);
        }

        (*this_).m_D3Pending = Pending;
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3ReconnectFlush));
    }
    pub unsafe fn D3PendingDone(&mut self, Pending: D3_PENDING) -> SM_RESULT {
        let this_: *mut Self = self;
        match Pending {
            PortMachine_D3_PENDING_D3PendingOverCurrent => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeOverCurrent);
            }

            PortMachine_D3_PENDING_D3PendingOverCurrentCleared => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeOverCurrentCleared);
            }

            PortMachine_D3_PENDING_D3PendingHubReset => {
                return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
            }

            PortMachine_D3_PENDING_D3PendingReattach => {
                if (*this_).m_Usb3 != 0 {
                    (*this_).TellDevice(PsmNoticeEnabledOnReconnect);
                    return (*this_).ReturnFromFrame(PortEvent_ChangeResumed);
                }
                (*this_).StartTimer(PsmTimerDebounce);
                (*this_).m_D3AfterResume = TRUE;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3Debouncing));
            }

            _ => {
                return (*this_).ReturnFromFrame(PortEvent_HubStopping);
            }
        }
    }
    pub unsafe fn D3StopDebounceTimer(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).D3ConnectCheck((*this_).m_D3AfterResume);
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__D3DebounceFlush) as _);
    }
    pub unsafe fn SystemResumeFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ForceResetOnEnumeration();
        (*this_).TellDevice(PsmNoticeStateDisabled);
        return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsReset);
    }
    pub unsafe fn ReportSuspendChange(&mut self, Report: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_SuspendReport = Report;
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of_mut!(PortMachine__SuspendReporting));
    }
    pub unsafe fn StatusFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_ReadKind == PortMachine_READ_KIND_ReadPlain {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__StatusFailing) as _);
        }

        if (*this_).m_ReadKind == PortMachine_READ_KIND_ReadStartResume {
            (*this_).TakePortPowerReference();
        }

        return (*this_).ReturnFromFrame(PortEvent_ChangeNeedsHubReset);
    }
    pub unsafe fn StatusQuiet(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_ReadKind == PortMachine_READ_KIND_ReadPlain {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__StatusReporting));
        }

        if (*this_).m_ReadKind == PortMachine_READ_KIND_ReadStartResume {
            (*this_).TakePortPowerReference();
            (*this_).FixPortStateAfterPowerUp();
        }

        return (*this_).ReturnFromFrame((*this_).NextChange());
    }
    pub unsafe fn DrainDone(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_DrainReturnsEmpty == 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DrainIdle));
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__DrainEmptyIdleUsb3)
        } else {
            core::ptr::addr_of!(PortMachine__DrainEmptyIdleUsb2)
        });
    }
    pub unsafe fn FailDeviceRequest(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).TellDevice(PsmNoticeFailed);
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of_mut!(PortMachine__DrainIdle));
    }
}
