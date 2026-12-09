use crate::prelude::*;
use core::ffi::c_void;

























































































impl PortMachine {
    pub unsafe fn OnEmpty(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeConnect => {
                return (*this_).CheckConnection();
            }

            PortEvent_ChangeOverCurrent => {
                return (*this_).StartOverCurrentWait();
            }

            PortEvent_ChangeOverCurrentCleared => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PoweringPort));
            }

            PortEvent_ChangeResetDone | PortEvent_ChangeDisabled | PortEvent_ChangeResumed | PortEvent_ChangeError => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Disconnected));
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
            }

            PortEvent_HubStopping => {
                return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
            }

            PortEvent_HubSuspending => {
                if (*this_).m_Usb3 == 0 {
                    return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
                }
                (*this_).m_ArmForEmpty = TRUE;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ArmingWake));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnStartingEmpty(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 == 0 {
            if Event == PortEvent_SubDone {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Disconnected));
            }

            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if Event == PortEvent_ChangeNone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Disconnected));
        }

        if Event == PortEvent_ChangeResetBusy {
            return (*this_).CheckOldDevice(PortMachine_OLD_DEVICE_KIND_OldDeviceResetInProgress);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDebouncing(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let response: PortEvent;

        match Event {
            PortEvent_ChangeOverCurrentCleared => {
                return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrentCleared);
            }

            PortEvent_ChangeOverCurrent => {
                return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrent);
            }

            PortEvent_ChangeConnect => {
                return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowConnect);
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).RequestHubReset();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    if (*this_).StopTimer() != 0 {
                        core::ptr::addr_of!(PortMachine__EmptyHubResetWait)
                    } else {
                        core::ptr::addr_of!(PortMachine__EmptyHubResetTimerWait)
                    },
                );
            }

            PortEvent_ChangeDisabled | PortEvent_ChangeResumed | PortEvent_ChangeResetDone | PortEvent_ChangeError => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }

                response = (*this_).ErrorResponse();
                match response {
                    PortEvent_ChangeNeedsHubReset => {
                        (*this_).RequestHubReset();
                        return SmMachine_PortMachine_PortEvent::SmTransition(
                            if (*this_).StopTimer() != 0 {
                                core::ptr::addr_of!(PortMachine__EmptyHubResetWait)
                            } else {
                                core::ptr::addr_of!(PortMachine__EmptyHubResetTimerWait)
                            },
                        );
                    }

                    PortEvent_ErrorIgnore | PortEvent_ChangeConnect => {
                        return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowConnect);
                    }

                    PortEvent_ErrorCycle => {
                        return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowCycle);
                    }

                    PortEvent_ErrorDisableAndCycle => {
                        return SmMachine_PortMachine_PortEvent::SmTransition(
                            core::ptr::addr_of!(PortMachine__DisablingForCycleTimed),
                        );
                    }

                    PortEvent_ChangeOverCurrentCleared => {
                        return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrentCleared);
                    }

                    PortEvent_ChangeOverCurrent => {
                        return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrent);
                    }

                    _ => {
                        SM_BREAK!("Port error response not valid here");
                        return SmMachine_PortMachine_PortEvent::SmHandled();
                    }
                }
            }

            PortEvent_TimerExpired => {
                if (*this_).m_Usb3 == 0 {
                    return (*this_).CheckOldDevice(PortMachine_OLD_DEVICE_KIND_OldDevicePlain);
                }
                return (*this_).ReattachOrCreate(PortMachine_OLD_DEVICE_KIND_OldDevicePlain);
            }

            PortEvent_HubSuspending => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(
                        core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty),
                    );
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__DisablingOnSuspendTimed),
                );
            }

            PortEvent_HubStopping => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(
                        core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty),
                    );
                }
                if (*this_).StopTimer() != 0 {
                    return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty),
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOldDeviceWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeOverCurrentCleared => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PoweringPort));
            }

            PortEvent_ChangeConnect => {
                return (*this_).CheckConnection();
            }

            PortEvent_ChangeOverCurrent => {
                return (*this_).StartOverCurrentWait();
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
            }

            PortEvent_ChangeDisabled | PortEvent_ChangeResumed | PortEvent_ChangeResetDone | PortEvent_ChangeError => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }

                let response: PortEvent = (*this_).ErrorResponse();
                match response {
                    PortEvent_ChangeNeedsHubReset => {
                        return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
                    }

                    PortEvent_ErrorIgnore => {
                        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OldDeviceWait));
                    }

                    PortEvent_ErrorCycle => {
                        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DebouncingUsb2));
                    }

                    PortEvent_ChangeOverCurrent => {
                        return (*this_).StartOverCurrentWait();
                    }

                    PortEvent_ErrorDisableAndCycle => {
                        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingBeforeConnect));
                    }

                    _ => {
                        SM_BREAK!("Port error response not valid here");
                        return SmMachine_PortMachine_PortEvent::SmHandled();
                    }
                }
            }

            PortEvent_HubStopping => {
                return (*this_).PowerDown(if (*this_).m_Usb3 != 0 {
                    core::ptr::addr_of!(PortMachine__OffResetNeeded)
                } else {
                    core::ptr::addr_of!(PortMachine__OffEmpty)
                });
            }

            PortEvent_HubSuspending => {
                if (*this_).m_Usb3 != 0 && (*this_).m_OldDevice == PortMachine_OLD_DEVICE_KIND_OldDeviceResetNeeded {
                    return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffResetNeeded));
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__QuiescingForHubSuspend));
            }

            PortEvent_DeviceGone => {
                return (*this_).DeviceArrived(if (*this_).m_Usb3 != 0 {
                    (*this_).m_OldDevice
                } else {
                    PortMachine_OLD_DEVICE_KIND_OldDevicePlain
                });
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOverCurrentWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeResetDone | PortEvent_ChangeDisabled | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OverCurrentWait) as usize as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_ChangeConnect => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OverCurrentWait) as usize as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_ChangeNeedsHubReset => {
                if !((*this_).m_Usb3 != 0) {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).RequestHubReset();
                let Target: *const SmState_PortMachine_PortEvent = if (*this_).StopTimer() != 0 {
                    core::ptr::addr_of!(PortMachine__EmptyHubResetWait) as usize as *const SmState_PortMachine_PortEvent
                } else {
                    core::ptr::addr_of!(PortMachine__EmptyHubResetTimerWait) as usize as *const SmState_PortMachine_PortEvent
                };
                return SmMachine_PortMachine_PortEvent::SmTransition(Target);
            }

            PortEvent_ChangeOverCurrentCleared => {
                return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrentCleared);
            }

            PortEvent_ChangeOverCurrent => {
                return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrent);
            }

            PortEvent_TimerExpired => {
                if (*this_).OverCurrentPersists() != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__NotifyingOverCurrent) as usize as *const SmState_PortMachine_PortEvent);
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PoweringPort) as usize as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_HubStopping | PortEvent_HubSuspending => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty) as usize as *const SmState_PortMachine_PortEvent);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnUserResetWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeResetDone | PortEvent_ChangeDisabled | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__UserResetWait);
            }

            PortEvent_ChangeConnect => {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__UserResetWait);
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).CancelUserOverCurrentReset();
                (*this_).RequestHubReset();
                (*this_).__base0.SmDiscardQueued(PortEvent_UserOverCurrentReset);
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__EmptyHubResetWait);
            }

            PortEvent_ChangeOverCurrent => {
                return (*this_).StartOverCurrentWait();
            }

            PortEvent_ChangeOverCurrentCleared => {
                (*this_).CancelUserOverCurrentReset();
                (*this_).__base0.SmDiscardQueued(PortEvent_UserOverCurrentReset);
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__PoweringPort);
            }

            PortEvent_UserOverCurrentReset => {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__PoweringPort);
            }

            PortEvent_HubStopping | PortEvent_HubSuspending => {
                (*this_).CancelUserOverCurrentReset();
                (*this_).__base0.SmDiscardQueued(PortEvent_UserOverCurrentReset);
                return (*this_).PowerDown(&PortMachine__OffEmpty);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnTimerFlush(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_TimerExpired => {
                return (*this_).FollowTimer((*this_).m_AfterTimer);
            }

            PortEvent_ChangeOverCurrent => {
                (*this_).m_AfterTimer = PortMachine_TIMER_FOLLOW_UP_FollowOverCurrent;
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__TimerFlush);
            }

            PortEvent_ChangeOverCurrentCleared => {
                (*this_).m_AfterTimer = PortMachine_TIMER_FOLLOW_UP_FollowOverCurrentCleared;
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__TimerFlush);
            }

            PortEvent_ChangeConnect => {
                /* After an over current the connect change waits for the timer too */
                if ((*this_).m_AfterTimer == PortMachine_TIMER_FOLLOW_UP_FollowConnect) || ((*this_).m_AfterTimer == PortMachine_TIMER_FOLLOW_UP_FollowCycle) {
                    (*this_).m_AfterTimer = PortMachine_TIMER_FOLLOW_UP_FollowConnect;
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__TimerFlush);
            }

            PortEvent_ChangeError | PortEvent_ChangeResetDone | PortEvent_ChangeDisabled | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__TimerFlush);
            }

            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).ResetHubThen(&PortMachine__EmptyHubResetTimerWait);
            }

            PortEvent_HubStopping => {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__FlushBeforeOffEmpty);
            }

            PortEvent_HubSuspending => {
                if ((*this_).m_Usb3 == 0) && ((*this_).m_AfterTimer == PortMachine_TIMER_FOLLOW_UP_FollowCycle) {
                    return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__DisablingOnSuspendTimed);
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__FlushBeforeOffEmpty);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnFlushBeforeOff(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).__base0.SmCurrent() == core::ptr::addr_of!(PortMachine__FlushBeforeOffAttached) as *const SmState_PortMachine_PortEvent {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffAttached) as *const SmState_PortMachine_PortEvent);
        }

        return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty) as *const SmState_PortMachine_PortEvent);
    }
    pub unsafe fn OnAttached(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeConnect | PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared => {
                return (*this_).DetachThen(Event);
            }
            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__HubResetIssued) as *const SmState_PortMachine_PortEvent,
                );
            }
            PortEvent_HubStopping => {
                return (*this_).PowerDown(
                    core::ptr::addr_of!(PortMachine__OffAttached) as *const SmState_PortMachine_PortEvent,
                );
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnEnabled(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeResetDone | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).HandleConnectedFault(core::ptr::addr_of!(PortMachine__Enabled) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_DisableRequest => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingOnRequest) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_SuspendRequest => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SendingSuspend) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_HibernateRequest => {
                (*this_).TellDevice(PsmNoticeSuspended);
                if (*this_).m_Usb3 == 0 {
                    (*this_).RecordPortSuspended();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Suspended) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_ResetRequest => {
                return (*this_).TakeInterruptForReset(
                    core::ptr::addr_of!(PortMachine__SendingReset) as *const SmState_PortMachine_PortEvent,
                    core::ptr::addr_of!(PortMachine__Enabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_CycleRequest => {
                if (*this_).m_Usb3 != 0 {
                    return (*this_).CycleDetach();
                }
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingForCycle) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_WarmResetRequest => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TakeInterruptForReset(
                    core::ptr::addr_of!(PortMachine__SendingWarmReset) as *const SmState_PortMachine_PortEvent,
                    core::ptr::addr_of!(PortMachine__Enabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_SetU1Timeout | PortEvent_SetU2Timeout => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                (*this_).m_LpmU2 = (Event == PortEvent_SetU2Timeout) as BOOLEAN;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SettingLpmTimeout) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_DisableSuperSpeedRequest => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingSuperSpeedOnRequest) as *const SmState_PortMachine_PortEvent);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnAttachedDisabled(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeResetDone | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).HandleConnectedFault(
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_DisableRequest => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(
                        core::ptr::addr_of!(PortMachine__DisablingOnRequest) as *const SmState_PortMachine_PortEvent,
                    );
                }
                (*this_).TellDevice(PsmNoticeDisabled);
                (*this_).RecordPortDisabled();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_CycleRequest => {
                return (*this_).CycleDetach();
            }

            PortEvent_HubSuspending => {
                return (*this_).PowerDown(
                    core::ptr::addr_of!(PortMachine__OffAttached) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_ResetRequest => {
                if (*this_).m_Usb3 == 0 {
                    return (*this_).TakeInterruptForReset(
                        core::ptr::addr_of!(PortMachine__SendingReset) as *const SmState_PortMachine_PortEvent,
                        core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                    );
                }
                return (*this_).TakeInterruptForReset(
                    core::ptr::addr_of!(PortMachine__SendingWarmReset) as *const SmState_PortMachine_PortEvent,
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_WarmResetRequest => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TakeInterruptForReset(
                    core::ptr::addr_of!(PortMachine__SendingWarmReset) as *const SmState_PortMachine_PortEvent,
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_DisableSuperSpeedRequest => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__DisablingSuperSpeedOnRequest) as *const SmState_PortMachine_PortEvent,
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSuspended(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 != 0 {
            match Event {
                PortEvent_ChangeConnect => {
                    if (*this_).D3ColdEnabled() != 0 {
                        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SuspendedD3Cold));
                    }
                    return (*this_).DetachThen(Event);
                }

                PortEvent_DisableRequest => {
                    (*this_).TellDevice(PsmNoticeDisabled);
                    (*this_).ForceResetOnEnumeration();
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisabledInSuspend));
                }

                PortEvent_ResumeRequest => {
                    if (*this_).TakeInterruptReference() != 0 {
                        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReadingForResume));
                    }
                    (*this_).TellDevice(PsmNoticeResumeRefused);
                    (*this_).DropInterruptReference();
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Suspended));
                }

                _ => {
                    return (*this_).OnDisabledInSuspend(Event);
                }
            }
        }

        match Event {
            PortEvent_ChangeResumed => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeAckWait));
            }

            PortEvent_ChangeResetDone | PortEvent_ChangeError => {
                return (*this_).HandleConnectedFault(core::ptr::addr_of!(PortMachine__Suspended));
            }

            PortEvent_ChangeDisabled => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            PortEvent_HubSuspending => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OffSuspendedUsb2));
            }

            PortEvent_ResumeRequest => {
                if (*this_).TakeInterruptReference() != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SendingResume));
                }
                (*this_).TellDevice(PsmNoticeResumeRefused);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Suspended));
            }

            PortEvent_ResetRequest => {
                return (*this_).TakeInterruptForReset(core::ptr::addr_of!(PortMachine__SendingReset), core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            PortEvent_CycleRequest => {
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingForCycle));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnDisabledInSuspend(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResumed => {
                if (*this_).__base0.SmFrame(0) != (core::ptr::addr_of!(PortMachine__SuspendedD3Cold) as *const SmState_PortMachine_PortEvent) {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_DisableRequest => {
                (*this_).TellDevice(PsmNoticeDisabled);
                (*this_).ForceResetOnEnumeration();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisabledInSuspend) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_HubSuspending => {
                (*this_).m_ArmForEmpty = FALSE;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ArmingWake) as *const SmState_PortMachine_PortEvent);
            }

            PortEvent_ResetRequest | PortEvent_WarmResetRequest => {
                return (*this_).TakeInterruptForReset(
                    core::ptr::addr_of!(PortMachine__SendingWarmReset) as *const SmState_PortMachine_PortEvent,
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_CycleRequest => {
                return (*this_).CycleDetach();
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumeAckWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeResetDone | PortEvent_ChangeResumed => {
                return (*this_).HandleConnectedFault(core::ptr::addr_of!(PortMachine__ResumeAckWait));
            }
            PortEvent_ResumeRequest => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
            }
            PortEvent_HubStopping => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeAckWaitStopped));
            }
            PortEvent_CycleRequest => {
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingForCycle));
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResetRequestWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResetDone => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
            }

            PortEvent_CycleRequest => {
                return (*this_).CycleDetach();
            }

            PortEvent_ResetRequest | PortEvent_WarmResetRequest => {
                return (*this_).TakeInterruptForReset(
                    core::ptr::addr_of!(PortMachine__ResetWait),
                    core::ptr::addr_of!(PortMachine__ResetRequestWait),
                );
            }

            PortEvent_DisableRequest => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingOnRequest));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnStartingAttached(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_SubDone => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            PortEvent_ChangeResetDone | PortEvent_ChangeResumed | PortEvent_ChangeError | PortEvent_ChangeDisabled => {
                return (*this_).HandleConnectedFault(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            PortEvent_HubSuspending => {
                return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffAttached));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumingAttached(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeResetDone | PortEvent_SubDone => {
                (*this_).TellDevice(PsmNoticeStateSuspended);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Suspended));
            }
            PortEvent_ChangeResumed => {
                (*this_).TellDevice(PsmNoticeStateEnabled);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
            }
            PortEvent_ChangeDisabled => {
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumingDisabled(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeResetDone | PortEvent_ChangeResumed | PortEvent_SubDone => {
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }
            PortEvent_HubSuspending => {
                return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffAttached));
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnSystemResuming(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResumed => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
            }

            PortEvent_SubDone => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Suspended));
            }

            PortEvent_ChangeResetBusy => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetRequestWait));
            }

            PortEvent_ChangeNeedsReset => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnErrorRestarting(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResetBusy => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetRequestWait));
            }

            PortEvent_ChangeResumed
            | PortEvent_ChangeLinkError
            | PortEvent_ChangeError
            | PortEvent_ChangeNone
            | PortEvent_ChangeResetDone => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            PortEvent_HubStopping => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }

            _ => {
                return (*this_).OnAttached(Event);
            }
        }
    }
    pub unsafe fn OnResumeAckWaitStopped(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_ResumeRequest {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffAttached));
        }

        if Event == PortEvent_CycleRequest {
            (*this_).DisconnectDevice();
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnTimed(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeConnect | PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared => {
                return (*this_).DetachTimed(Event);
            }
            PortEvent_ChangeNeedsHubReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TimedHubReset();
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResetWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResetDone => {
                if (*this_).StopTimer() != 0 {
                    return (*this_).ResetSucceeded();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__ResetFlush) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_HubRemoved => {
                return (*this_).ReleaseAndStopTimer();
            }

            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeResumed | PortEvent_ChangeConnect => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TimedError(
                    core::ptr::addr_of!(PortMachine__ResetWait) as *const SmState_PortMachine_PortEvent,
                    TRUE,
                );
            }

            PortEvent_TimerExpired => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(
                        core::ptr::addr_of!(PortMachine__ResetTimeoutStatus) as *const SmState_PortMachine_PortEvent,
                    );
                }
                (*this_).TellDevice(PsmNoticeResetTimedOut);
                (*this_).DropInterruptReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResetEnabledWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResetDone => {
                if (*this_).StopTimer() != 0 {
                    return (*this_).ResetSucceeded();
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetFlush));
            }
            PortEvent_HubRemoved => {
                return (*this_).ReleaseAndStopTimer();
            }
            PortEvent_ChangeResumed | PortEvent_ChangeError | PortEvent_ChangeDisabled => {
                return (*this_).TimedError(core::ptr::addr_of!(PortMachine__ResetEnabledWait), TRUE);
            }
            PortEvent_TimerExpired => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingOnResetTimeout));
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResetFlush(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeError | PortEvent_ChangeDisabled | PortEvent_ChangeResumed | PortEvent_ChangeResetDone => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TimedError(core::ptr::addr_of!(PortMachine__ResetFlush), FALSE);
            }
            PortEvent_TimerExpired => {
                return (*this_).ResetSucceeded();
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumeWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResumed => {
                if (*this_).StopTimer() == 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeFlush));
                }
                if (*this_).m_Usb3 != 0 {
                    return (*this_).ResumeSucceeded();
                }
                (*this_).StartTimer(PsmTimerResumeRecovery);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeRecovery));
            }

            PortEvent_ChangeDisabled | PortEvent_ChangeError | PortEvent_ChangeResetDone => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TimedError(core::ptr::addr_of!(PortMachine__ResumeWait), FALSE);
            }

            PortEvent_HubRemoved => {
                return (*this_).ReleaseAndStopTimer();
            }

            PortEvent_TimerExpired => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ReadingAfterResumeTimeout));
                }
                (*this_).TellDevice(PsmNoticeResumeTimedOut);
                (*this_).DropInterruptReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumeRecovery(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeResumed | PortEvent_ChangeResetDone | PortEvent_ChangeError | PortEvent_ChangeDisabled => {
                return (*this_).TimedError(core::ptr::addr_of!(PortMachine__ResumeRecovery), FALSE);
            }
            PortEvent_TimerExpired => {
                return (*this_).ResumeSucceeded();
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnResumeFlush(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeDisabled | PortEvent_ChangeError | PortEvent_ChangeResetDone | PortEvent_ChangeResumed => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmUnhandled();
                }
                return (*this_).TimedError(core::ptr::addr_of!(PortMachine__ResumeFlush), FALSE);
            }
            PortEvent_TimerExpired => {
                if (*this_).m_Usb3 != 0 {
                    return (*this_).ResumeSucceeded();
                }
                (*this_).StartTimer(PsmTimerResumeRecovery);
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeRecovery));
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnHubResetIssued(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_HubStopping {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffAttached));
        }

        if Event == PortEvent_HubSuspending {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                if (*this_).m_Usb3 != 0 {
                    core::ptr::addr_of!(PortMachine__OffSuspendedUsb3)
                } else {
                    core::ptr::addr_of!(PortMachine__OffSuspendedUsb2)
                },
            );
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnHubResetWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == PortEvent_HubStopping) || (Event == PortEvent_HubSuspending) {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffAttached));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnHubResetTimerWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__HubResetWait));
        }

        if (Event == PortEvent_HubStopping) || (Event == PortEvent_HubSuspending) {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__FlushBeforeOffAttached));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnEmptyHubResetWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == PortEvent_HubStopping) || (Event == PortEvent_HubSuspending) {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnEmptyHubResetTimerWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
        }

        if (Event == PortEvent_HubStopping) || (Event == PortEvent_HubSuspending) {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnAttachFailedWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != PortEvent_HubStopping) && (Event != PortEvent_HubSuspending) {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).m_Usb3 == 0 {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
        }

        if (Event == PortEvent_HubSuspending) && ((*this_).m_AttachForcedReset == 0) {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__QuiescingForHubSuspend));
        }

        (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffResetNeeded))
    }
    pub unsafe fn OnSuperSpeedOffWait(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TimerExpired {
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__EnablingSuperSpeedOnTimer);
        }

        if (Event == PortEvent_HubStopping) || (Event == PortEvent_HubSuspending) {
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__EnablingSuperSpeedOnStop);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnSsLinkDisabled(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == PortEvent_HubStopping) || (Event == PortEvent_HubSuspending) {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffSuperSpeedDisabled));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnPoweringPort(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__QueryingOverCurrent));
        }

        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
        }

        SmMachine_PortMachine_PortEvent::SmUnhandled()
    }
    pub unsafe fn OnQueryingOverCurrent(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).OverCurrentActive() != 0 {
            return (*this_).StartOverCurrentWait();
        }

        if (*this_).m_Usb3 != 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Disconnected));
        }

        return (*this_).CheckConnection();
    }
    pub unsafe fn OnSendingReset(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != PortEvent_TransferDone) && (Event != PortEvent_TransferFailed) {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).m_Usb3 == 0 {
            (*this_).StartTimer(PsmTimerResetCompletion);
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetWait));
        }

        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetWait));
        }

        return (*this_).ResetTransferFailed();
    }
    pub unsafe fn OnSendingResume(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != PortEvent_TransferDone) && (Event != PortEvent_TransferFailed) {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).m_Usb3 != 0 && (Event == PortEvent_TransferFailed) {
            (*this_).DropInterruptReference();
            return (*this_).FailToHubReset();
        }

        (*this_).StartTimer(PsmTimerResumeCompletion);
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumeWait));
    }
    pub unsafe fn OnSendingSuspend(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).FailToHubReset();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TellDevice(PsmNoticeSuspended);
        if (*this_).m_Usb3 == 0 {
            (*this_).RecordPortSuspended();
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Suspended));
    }
    pub unsafe fn OnDisablingOnRequest(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).TellDevice(PsmNoticeFailed);
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TellDevice(PsmNoticeDisabled);
        if (*this_).m_Usb3 != 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisabledInSuspend));
        }

        (*this_).RecordPortDisabled();
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled));
    }
    pub unsafe fn OnDisablingForCycle(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait) as *const SmState_PortMachine_PortEvent);
        }

        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OldDeviceWait) as *const SmState_PortMachine_PortEvent);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDisablingBeforeConnect(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
        }

        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DebouncingUsb2));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnQuiescingForHubSuspend(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let target: *const SmState_PortMachine_PortEvent = if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__OffResetNeeded)
        } else {
            core::ptr::addr_of!(PortMachine__OffEmpty)
        };

        if Event == PortEvent_TransferFailed {
            (*this_).RequestHubReset();
            return (*this_).PowerDown(target);
        }

        if Event == PortEvent_TransferDone {
            return (*this_).PowerDown(target);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDisablingForCycleTimed(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).RequestHubReset();
            return SmMachine_PortMachine_PortEvent::SmTransition(if (*this_).StopTimer() != 0 { core::ptr::addr_of!(PortMachine__EmptyHubResetWait) } else { core::ptr::addr_of!(PortMachine__EmptyHubResetTimerWait) });
        }

        if Event == PortEvent_TransferDone {
            return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowCycle);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDisablingOnSuspendTimed(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty));
        }

        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__FlushBeforeOffEmpty));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDisablingOnResetTimeout(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetTransferFailed();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        (*this_).TellDevice(PsmNoticeResetTimedOut);
        (*this_).DropInterruptReference();
        return SmMachine_PortMachine_PortEvent::SmTransition(
            core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
        );
    }
    pub unsafe fn OnReadingForResume(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).DropInterruptReference();
            return (*this_).FailToHubReset();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        /* The link may already be back in U0, then no resume is sent */
        if (*this_).LinkInU0() != 0 {
            return (*this_).ResumeSucceeded();
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SendingResume));
    }
    pub unsafe fn OnReadingAfterResumeTimeout(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).FailToHubReset();
        }

        if Event != PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).LinkInU0() != 0 {
            return (*this_).ResumeSucceeded();
        }

        (*this_).DropInterruptReference();
        (*this_).TellDevice(PsmNoticeResumeTimedOut);
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent);
    }
    pub unsafe fn OnSettingLpmTimeout(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            (*this_).TellDevice(PsmNoticeFailed);
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
        }

        if Event == PortEvent_TransferDone {
            (*this_).TellDevice(PsmNoticeTimeoutUpdated);
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDisablingSuperSpeed(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event == PortEvent_TransferDone) || (Event == PortEvent_TransferFailed) {
            return (*this_).PowerUp(core::ptr::addr_of!(PortMachine__SsLinkDisabled));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnDisablingSuperSpeedOnRequest(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
        }

        if Event == PortEvent_TransferDone {
            (*this_).StartTimer(PsmTimerSuperSpeedDisable);
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SuperSpeedOffWait));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnEnablingSuperSpeedOnStop(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != PortEvent_TransferDone) && (Event != PortEvent_TransferFailed) {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).StopTimer() != 0 {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__FlushBeforeSuperSpeedOff));
    }
    pub unsafe fn OnEnablingSuperSpeedOnTimer(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_TransferFailed {
            return (*this_).ResetHubThen(core::ptr::addr_of!(PortMachine__EmptyHubResetWait));
        }

        if Event == PortEvent_TransferDone {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Disconnected));
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnResetTimeoutStatus(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_ChangeNone => {
                (*this_).TellDevice(PsmNoticeResetTimedOut);
                (*this_).DropInterruptReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_ChangeResetDone => {
                return (*this_).ResetSucceeded();
            }

            PortEvent_ChangeResetBusy | PortEvent_ChangeNeedsHubReset | PortEvent_ChangeResumed | PortEvent_ChangeError => {
                (*this_).TellDevice(PsmNoticeFailed);
                (*this_).RequestHubReset();
                (*this_).DropInterruptReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__HubResetWait) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_ChangeOverCurrent => {
                (*this_).DisconnectDevice();
                (*this_).DropInterruptReference();
                return (*this_).StartOverCurrentWait();
            }

            PortEvent_ChangeOverCurrentCleared => {
                (*this_).DisconnectDevice();
                (*this_).DropInterruptReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__PoweringPort) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_ChangeConnect => {
                (*this_).DisconnectDevice();
                (*this_).DropInterruptReference();
                return (*this_).CheckConnection();
            }

            PortEvent_ChangeLinkError => {
                (*this_).TellDevice(PsmNoticeFailed);
                (*this_).LogLinkStateError();
                (*this_).DropInterruptReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__AttachedDisabled) as *const SmState_PortMachine_PortEvent,
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnArmingWake(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != PortEvent_SubDone {
            return SmMachine_PortMachine_PortEvent::SmUnhandled();
        }

        if (*this_).m_ArmForEmpty != 0 {
            return (*this_).PowerDown(core::ptr::addr_of!(PortMachine__OffEmpty));
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OffSuspendedUsb3));
    }
    pub unsafe fn EnterDisconnected(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyBootDeviceRemoval();
        return (*this_).EnterWithPortChange();
    }
    pub unsafe fn EnterWithPortChange(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__ChangeIdle30) as *const SmState_PortMachine_PortEvent
        } else {
            core::ptr::addr_of!(PortMachine__ChangeIdle20) as *const SmState_PortMachine_PortEvent
        });
    }
    pub unsafe fn EnterStartingEmpty(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__StartReadingFirst)
        } else {
            core::ptr::addr_of!(PortMachine__PowerOnSending)
        });
    }
    pub unsafe fn EnterDebouncing(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartTimer(PsmTimerDebounce);
        return (*this_).EnterWithPortChange();
    }
    pub unsafe fn EnterNotifyingOverCurrent(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).NotifyUserOfOverCurrent();
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__UserResetWait));
    }
    pub unsafe fn EnterSuspended(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__ChangeIdle30)
        } else {
            core::ptr::addr_of!(PortMachine__SuspendIdle)
        });
    }
    pub unsafe fn EnterSuspendedD3Cold(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__D3Idle));
    }
    pub unsafe fn EnterStartingAttached(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__PowerOnSending));
    }
    pub unsafe fn EnterResumingAttached(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).__base0.SmCurrent() == core::ptr::addr_of!(PortMachine__ResumingAttached)
            && (*this_).m_WarmResume != 0
        {
            return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__ResumeReading));
        }

        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__ResumePowering));
    }
    pub unsafe fn EnterSystemResuming(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__SystemResumeReading) as *const SmState_PortMachine_PortEvent);
    }
    pub unsafe fn EnterErrorRestarting(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStatusRead(PortMachine_READ_KIND_ReadStartResume);
    }
    pub unsafe fn EnterResetWait(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 == 0 {
            return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__ChangeIdle20));
        }

        if (*this_).__base0.SmCurrent() == core::ptr::addr_of!(PortMachine__ResetWait) {
            (*this_).StartTimer(PsmTimerResetCompletion);
        }

        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__ResetChangeIdle));
    }
    pub unsafe fn EnterResumeWait(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__ResumeChangeIdle) as *const SmState_PortMachine_PortEvent
        } else {
            core::ptr::addr_of!(PortMachine__ChangeIdle20) as *const SmState_PortMachine_PortEvent
        });
    }
    pub unsafe fn EnterHubResetIssued(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestHubReset();
        return (*this_).EnterDraining();
    }
    pub unsafe fn EnterDraining(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_DrainReturnsEmpty = FALSE;
        return SmMachine_PortMachine_PortEvent::SmCall(&PortMachine__DrainIdle);
    }
    pub unsafe fn EnterDrainingEmpty(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_DrainReturnsEmpty = TRUE;
        return SmMachine_PortMachine_PortEvent::SmCall(if (*this_).m_Usb3 != 0 {
            core::ptr::addr_of!(PortMachine__DrainEmptyIdleUsb3)
        } else {
            core::ptr::addr_of!(PortMachine__DrainEmptyIdleUsb2)
        });
    }
    pub unsafe fn EnterPoweringPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendPortPower();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterSendingReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendReset();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterSendingWarmReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendWarmReset();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterSendingResume(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendResume();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterSendingSuspend(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendSuspend();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterDisablingOnRequest(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 == 0 {
            (*this_).SendDisable();
            return SmMachine_PortMachine_PortEvent::SmHandled();
        }

        /* A 3.0 port has no disabled state, the link is suspended instead */
        (*this_).SendSuspend();
        (*this_).ForceResetOnEnumeration();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterDisablingPort(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendDisable();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterQuiescingForHubSuspend(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 != 0 {
            (*this_).SendSuspend();
        } else {
            (*this_).SendDisable();
        }

        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterReadingStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendGetStatus();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterSettingLpmTimeout(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_LpmU2 != 0 {
            (*this_).SendU2Timeout();
        } else {
            (*this_).SendU1Timeout();
        }

        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterDisablingSuperSpeed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendLinkDisable();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterDisablingSuperSpeedOnRequest(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DisconnectDevice();
        (*this_).SendLinkDisable();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterEnablingSuperSpeed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).SendLinkRxDetect();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterResetTimeoutStatus(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStatusRead(PortMachine_READ_KIND_ReadNoChange);
    }
    pub unsafe fn EnterArmingWake(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmCall(core::ptr::addr_of!(PortMachine__WakeArming));
    }
}
