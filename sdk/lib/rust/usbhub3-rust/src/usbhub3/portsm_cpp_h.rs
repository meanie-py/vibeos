use crate::prelude::*;
use core::ffi::c_void;












































unsafe extern "system" fn PsmHasFlag(mut Target: *const SmState_PortMachine_PortEvent, Flag: ULONG) -> BOOLEAN {
    while Target != core::ptr::null() {
        if ((*Target).Flags & Flag) != 0 {
            return TRUE;
        }
        Target = (*Target).Parent;
    }

    return FALSE;
}

impl PortMachine {
    pub unsafe fn Initialize(&mut self, Port: *mut HubPort, SuperSpeed: BOOLEAN) {
        let this_: *mut Self = self;
        (*this_).m_Port = Port;
        (*this_).m_Usb3 = SuperSpeed;
        (*this_).m_HubPowerHeld = FALSE;
        (*this_).m_AfterTimer = PortMachine_TIMER_FOLLOW_UP_FollowConnect;
        (*this_).m_OldDevice = PortMachine_OLD_DEVICE_KIND_OldDevicePlain;
        (*this_).m_ReadKind = PortMachine_READ_KIND_ReadPlain;
        (*this_).m_D3Pending = PortMachine_D3_PENDING_D3PendingStop;
        (*this_).m_SuspendReport = PortEvent_ChangeError;
        (*this_).m_D3FlushReturn = PortEvent_HubStopping;
        (*this_).m_ReturnEvent = PortEvent_SubDone;
        (*this_).m_ReadFresh = FALSE;
        (*this_).m_WarmResume = FALSE;
        (*this_).m_AttachForcedReset = FALSE;
        (*this_).m_LpmU2 = FALSE;
        (*this_).m_ArmForEmpty = FALSE;
        (*this_).m_ParkResetsHub = FALSE;
        (*this_).m_D3AfterResume = FALSE;
        (*this_).m_D3PowerUpWarm = FALSE;
        (*this_).m_ReconnectFlushOnStop = FALSE;
        (*this_).m_DrainReturnsEmpty = FALSE;

        (*this_).__base0.SmInitialize(core::ptr::addr_of!(PortMachine__OffInitial));
    }
    pub unsafe fn SmReference(&mut self) {
        let this_: *mut Self = self;
        (*this_).ReferencePort();
    }
    pub unsafe fn SmDereference(&mut self) {
        let this_: *mut Self = self;
        (*this_).DereferencePort();
    }
    pub unsafe fn SmQueuePassive(&mut self) {
        let this_: *mut Self = self;
        (*this_).QueuePassiveWork();
    }
    pub unsafe fn SmStateChanged(&mut self) {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).__base0.SmDepth();

        while (frame > 0) && PsmHasFlag((*this_).__base0.SmFrame(frame), SM_STATE_YIELDS_TO_CALLER) != 0 {
            frame -= 1;
        }

        (*this_).UpdateHubPower((*this_).AllowsHubSuspend((*this_).__base0.SmFrame(frame)));
    }
    pub unsafe fn SmOnDequeue(&mut self, Event: PortEvent) {
        let this_: *mut Self = self;
        if Event == PortEvent_DeviceGone {
            (*this_).ForgetDetachedDevice();
        }
    }
    pub unsafe fn OnOff(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(Event);
        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn OnOffEmpty(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubResumed | PortEvent_HubResumedWithReset => {
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__StartingEmpty) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_HubStarted => {
                if (*this_).m_Usb3 != 0 && (*this_).SuperSpeedBlocked() != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(
                        core::ptr::addr_of!(PortMachine__DisablingSuperSpeed) as *const SmState_PortMachine_PortEvent,
                    );
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__StartingEmpty) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_HubResumedInS0 => {
                return (*this_).PowerUp(
                    core::ptr::addr_of!(PortMachine__Disconnected) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_HubResetting => {
                (*this_).DropHubResetReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__OffEmpty) as *const SmState_PortMachine_PortEvent,
                );
            }

            PortEvent_PortCleanup => {
                return SmMachine_PortMachine_PortEvent::SmTransition(
                    core::ptr::addr_of!(PortMachine__Deleted) as *const SmState_PortMachine_PortEvent,
                );
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOffAttached(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubResumed | PortEvent_HubResumedWithReset => {
                if (*this_).m_Usb3 == 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ResumingDisabled);
                }
                (*this_).TellDevice(PsmNoticeStateDisabled);
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__ErrorRestarting);
            }

            PortEvent_HubStarted => {
                return SmMachine_PortMachine_PortEvent::SmTransition(if (*this_).m_Usb3 != 0 {
                    &PortMachine__ErrorRestarting
                } else {
                    &PortMachine__StartingAttached
                });
            }

            PortEvent_HubResumedInS0 => {
                return (*this_).PowerUp(&PortMachine__AttachedDisabled);
            }

            PortEvent_HubResetting => {
                (*this_).DisconnectDevice();
                (*this_).DropHubResetReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__OffEmpty);
            }

            PortEvent_CycleRequest => {
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(if (*this_).m_Usb3 != 0 {
                    &PortMachine__OffResetNeeded
                } else {
                    &PortMachine__OffEmpty
                });
            }

            PortEvent_PortCleanup => {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__CleaningUp);
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOffResetNeeded(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubResumed | PortEvent_HubResumedWithReset | PortEvent_HubStarted | PortEvent_HubResumedInS0 => {
                (*this_).TakePortPowerReference();
                return (*this_).CheckOldDevice(PortMachine_OLD_DEVICE_KIND_OldDeviceResetNeeded);
            }
            PortEvent_HubResetting => {
                (*this_).DropHubResetReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__OffEmpty);
            }
            PortEvent_PortCleanup => {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__Deleted);
            }
            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOffSuperSpeedDisabled(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubResumed | PortEvent_HubResumedInS0 => {
                return (*this_).PowerUp(core::ptr::addr_of!(PortMachine__SsLinkDisabled));
            }

            PortEvent_HubStarted | PortEvent_HubResumedWithReset => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingSuperSpeed));
            }

            PortEvent_HubResetting => {
                (*this_).DropHubResetReference();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OffSuperSpeedDisabled));
            }

            PortEvent_PortCleanup => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Deleted));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnOffSuspended(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            PortEvent_HubResumedInS0 => {
                return (*this_).PowerUp(core::ptr::addr_of!(PortMachine__Suspended));
            }

            PortEvent_HubStopping => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OffAttached));
            }

            PortEvent_HubResumed | PortEvent_HubResumedWithReset => {
                if (*this_).m_Usb3 != 0 {
                    return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__SystemResuming));
                }
                (*this_).m_WarmResume = (Event == PortEvent_HubResumed) as BOOLEAN;
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResumingAttached));
            }

            PortEvent_CycleRequest => {
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(if (*this_).m_Usb3 != 0 {
                    core::ptr::addr_of!(PortMachine__OffResetNeeded)
                } else {
                    core::ptr::addr_of!(PortMachine__OffEmpty)
                });
            }

            PortEvent_PortCleanup => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__CleaningUp));
            }

            _ => {
                return SmMachine_PortMachine_PortEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn OnCleaningUp(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == PortEvent_DeviceGone {
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__Deleted);
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn EnterOffEmpty(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ClearPortStatus();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterOffSuspended(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DropPortPowerReference();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterCleaningUp(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DisconnectDevice();
        return SmMachine_PortMachine_PortEvent::SmHandled();
    }
    pub unsafe fn EnterReturning(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_PortMachine_PortEvent::SmReturn((*this_).m_ReturnEvent);
    }
    pub unsafe fn PowerDown(&mut self, Target: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DropPortPowerReference();
        return SmMachine_PortMachine_PortEvent::SmTransition(Target);
    }
    pub unsafe fn PowerUp(&mut self, Target: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).TakePortPowerReference();
        return SmMachine_PortMachine_PortEvent::SmTransition(Target);
    }
    pub unsafe fn ResetHubThen(&mut self, Target: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestHubReset();
        return SmMachine_PortMachine_PortEvent::SmTransition(Target);
    }
    pub unsafe fn CheckConnection(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 == 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                if (*this_).DeviceConnected() != 0 {
                    core::ptr::addr_of!(PortMachine__DebouncingUsb2) as *const SmState_PortMachine_PortEvent
                } else {
                    core::ptr::addr_of!(PortMachine__Disconnected) as *const SmState_PortMachine_PortEvent
                },
            );
        }

        if (*this_).DevicePresent() == 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                core::ptr::addr_of!(PortMachine__Disconnected) as *const SmState_PortMachine_PortEvent,
            );
        }

        return (*this_).CheckOldDevice(if (*this_).LinkInU0() != 0 {
            PortMachine_OLD_DEVICE_KIND_OldDevicePlain
        } else {
            PortMachine_OLD_DEVICE_KIND_OldDeviceResetNeeded
        });
    }
    pub unsafe fn StartOverCurrentWait(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StartTimer(PsmTimerOverCurrent);
        return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__OverCurrentWait);
    }
    pub unsafe fn DetachThen(&mut self, Change: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DisconnectDevice();

        if Change == PortEvent_ChangeOverCurrent {
            return (*this_).StartOverCurrentWait();
        }

        if Change == PortEvent_ChangeOverCurrentCleared {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__PoweringPort));
        }

        return (*this_).CheckConnection();
    }
    pub unsafe fn DetachTimed(&mut self, Change: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Change != PortEvent_ChangeOverCurrentCleared) && (*this_).m_Usb3 == 0 {
            (*this_).DropInterruptReference();
            (*this_).DisconnectDevice();
        } else {
            (*this_).DisconnectDevice();
            (*this_).DropInterruptReference();
        }

        if Change == PortEvent_ChangeOverCurrent {
            return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrent);
        }

        if Change == PortEvent_ChangeOverCurrentCleared {
            return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowOverCurrentCleared);
        }

        (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowConnect)
    }
    pub unsafe fn StopTimerThen(&mut self, FollowUp: TIMER_FOLLOW_UP) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).StopTimer() != 0 {
            return (*this_).FollowTimer(FollowUp);
        }

        (*this_).m_AfterTimer = FollowUp;
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__TimerFlush) as _);
    }
    pub unsafe fn FollowTimer(&mut self, FollowUp: TIMER_FOLLOW_UP) -> SM_RESULT {
        let this_: *mut Self = self;
        if FollowUp == PortMachine_TIMER_FOLLOW_UP_FollowOverCurrent {
            return (*this_).StartOverCurrentWait();
        }

        if FollowUp == PortMachine_TIMER_FOLLOW_UP_FollowOverCurrentCleared {
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of_mut!(PortMachine__PoweringPort));
        }

        return (*this_).CheckConnection();
    }
    pub unsafe fn HandleConnectedFault(&mut self, Stay: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let response: PortEvent = (*this_).ErrorResponse();

        match response {
            PortEvent_ErrorIgnore => {
                return SmMachine_PortMachine_PortEvent::SmTransition(Stay);
            }

            PortEvent_ChangeNeedsHubReset => {
                if Stay == core::ptr::addr_of!(PortMachine__ResumeAckWait) {
                    return (*this_).ResetHubThen(Stay);
                }
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__HubResetIssued));
            }

            PortEvent_ErrorCycle => {
                return (*this_).CycleDetach();
            }

            PortEvent_ErrorDisableAndCycle => {
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingForCycle));
            }

            PortEvent_ChangeConnect | PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared => {
                return (*this_).DetachThen(response);
            }

            _ => {
                SM_BREAK!(b"Port error response not valid here\0".as_ptr() as *const i8);
                return SmMachine_PortMachine_PortEvent::SmHandled();
            }
        }
    }
    pub unsafe fn TimedError(&mut self, Stay: *const SmState_PortMachine_PortEvent, DuringReset: BOOLEAN) -> SM_RESULT {
        let this_: *mut Self = self;
        let response: PortEvent = if DuringReset != 0 { (*this_).ErrorResponseDuringReset() } else { (*this_).ErrorResponse() };

        match response {
            PortEvent_ErrorIgnore => {
                return SmMachine_PortMachine_PortEvent::SmTransition(Stay);
            }

            PortEvent_ErrorEnabledWhileReset => {
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__ResetEnabledWait));
            }

            PortEvent_ChangeNeedsHubReset => {
                return (*this_).TimedHubReset();
            }

            PortEvent_ErrorCycle => {
                (*this_).DropInterruptReference();
                (*this_).DisconnectDevice();
                return (*this_).StopTimerThen(PortMachine_TIMER_FOLLOW_UP_FollowConnect);
            }

            PortEvent_ErrorDisableAndCycle => {
                (*this_).DropInterruptReference();
                (*this_).DisconnectDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__DisablingForCycleTimed));
            }

            PortEvent_ChangeConnect | PortEvent_ChangeOverCurrent | PortEvent_ChangeOverCurrentCleared => {
                return (*this_).DetachTimed(response);
            }

            _ => {
                SM_BREAK!("Port error response not valid here");
                return SmMachine_PortMachine_PortEvent::SmHandled();
            }
        }
    }
    pub unsafe fn TimedHubReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestHubReset();
        return (*this_).ReleaseAndStopTimer();
    }
    pub unsafe fn ReleaseAndStopTimer(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        let stopped: BOOLEAN = (*this_).StopTimer();

        (*this_).TellDevice(PsmNoticeFailed);
        (*this_).DropInterruptReference();
        return SmMachine_PortMachine_PortEvent::SmTransition(if stopped != 0 {
            core::ptr::addr_of!(PortMachine__HubResetWait)
        } else {
            core::ptr::addr_of!(PortMachine__HubResetTimerWait)
        });
    }
    pub unsafe fn ReattachOrCreate(&mut self, Kind: OLD_DEVICE_KIND) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).BootDeviceReturning() != 0 {
            (*this_).ReattachBootDevice();
            return SmMachine_PortMachine_PortEvent::SmTransition(
                (if Kind == PortMachine_OLD_DEVICE_KIND_OldDeviceResetInProgress {
                    core::ptr::addr_of!(PortMachine__ResetRequestWait)
                } else {
                    core::ptr::addr_of!(PortMachine__Enabled)
                }) as *const SmState_PortMachine_PortEvent,
            );
        }

        if Kind == PortMachine_OLD_DEVICE_KIND_OldDeviceResetInProgress {
            /* The previous table retried here until creation worked */
            while (*this_).CreateDevice() == 0 {
                /* NOTHING */
            }
        } else if (*this_).CreateDevice() == 0 {
            return (*this_).CheckOldDevice(Kind);
        }

        if Kind != PortMachine_OLD_DEVICE_KIND_OldDevicePlain {
            (*this_).ForceResetOnEnumeration();
        }

        (*this_).MarkUsb3Device();
        if (*this_).ConnectDevice() == 0 {
            (*this_).m_AttachForcedReset = (Kind != PortMachine_OLD_DEVICE_KIND_OldDevicePlain) as BOOLEAN;
            return SmMachine_PortMachine_PortEvent::SmTransition(
                core::ptr::addr_of!(PortMachine__AttachFailedWait) as *const SmState_PortMachine_PortEvent,
            );
        }

        if Kind == PortMachine_OLD_DEVICE_KIND_OldDevicePlain {
            return SmMachine_PortMachine_PortEvent::SmTransition(
                core::ptr::addr_of!(PortMachine__Enabled) as *const SmState_PortMachine_PortEvent,
            );
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(
            (if Kind == PortMachine_OLD_DEVICE_KIND_OldDeviceResetNeeded {
                core::ptr::addr_of!(PortMachine__AttachedDisabled)
            } else {
                core::ptr::addr_of!(PortMachine__ResetRequestWait)
            }) as *const SmState_PortMachine_PortEvent,
        );
    }
    pub unsafe fn CheckOldDevice(&mut self, Kind: OLD_DEVICE_KIND) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).OldDevicePresent() != 0 {
            (*this_).m_OldDevice = Kind;
            return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OldDeviceWait));
        }

        return (*this_).DeviceArrived(Kind);
    }
    pub unsafe fn DeviceArrived(&mut self, Kind: OLD_DEVICE_KIND) -> SM_RESULT {
        let this_: *mut Self = self;
        static Stale20: [PortEvent; 6] = [
            PortEvent_ResumeRequest, PortEvent_DisableRequest, PortEvent_CycleRequest,
            PortEvent_SuspendRequest, PortEvent_ResetRequest, PortEvent_HibernateRequest
        ];
        static Stale30: [PortEvent; 11] = [
            PortEvent_WarmResetRequest, PortEvent_HibernateRequest, PortEvent_ResetRequest,
            PortEvent_CycleRequest, PortEvent_ResumeRequest, PortEvent_DeviceGone,
            PortEvent_SetU1Timeout, PortEvent_SuspendRequest, PortEvent_DisableRequest,
            PortEvent_SetU2Timeout, PortEvent_DisableSuperSpeedRequest
        ];
        let mut index: ULONG;

        if (*this_).m_Usb3 == 0 {
            index = 0;
            while index < RTL_NUMBER_OF!(Stale20) as ULONG {
                (*this_).__base0.SmDiscardQueued(Stale20[index as usize]);
                index += 1;
            }

            if (*this_).BootDeviceReturning() != 0 {
                (*this_).ReattachBootDevice();
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__AttachedDisabled);
            }

            if (*this_).CreateDevice() == 0 {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__DebouncingUsb2);
            }

            (*this_).MarkUsb2Device();
            if (*this_).ConnectDevice() == 0 {
                return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__AttachFailedWait);
            }

            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__AttachedDisabled);
        }

        index = 0;
        while index < RTL_NUMBER_OF!(Stale30) as ULONG {
            (*this_).__base0.SmDiscardQueued(Stale30[index as usize]);
            index += 1;
        }

        if (Kind == PortMachine_OLD_DEVICE_KIND_OldDevicePlain) && (*this_).NeedsDebounce() != 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(&PortMachine__DebouncingUsb3);
        }

        return (*this_).ReattachOrCreate(Kind);
    }
    pub unsafe fn TakeInterruptForReset(&mut self, Start: *const SmState_PortMachine_PortEvent, Refused: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).TakeInterruptReference() != 0 {
            return SmMachine_PortMachine_PortEvent::SmTransition(Start);
        }

        (*this_).TellDevice(PsmNoticeResetRefused);
        return SmMachine_PortMachine_PortEvent::SmTransition(Refused);
    }
    pub unsafe fn ResumeSucceeded(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 != 0 {
            (*this_).DropInterruptReference();
            (*this_).TellDevice(PsmNoticeResumed);
        } else {
            (*this_).TellDevice(PsmNoticeResumed);
            (*this_).DropInterruptReference();
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
    }
    pub unsafe fn FailToHubReset(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).TellDevice(PsmNoticeFailed);
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of_mut!(PortMachine__HubResetIssued));
    }
    pub unsafe fn ResetSucceeded(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).TellDevice(PsmNoticeResetComplete);
        (*this_).DropInterruptReference();
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Enabled));
    }
    pub unsafe fn ReturnFromFrame(&mut self, Event: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).m_ReturnEvent = Event;
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__Returning));
    }
    pub unsafe fn CycleDetach(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).DisconnectDevice();
        (*this_).m_OldDevice = if (*this_).m_Usb3 != 0 { PortMachine_OLD_DEVICE_KIND_OldDeviceResetNeeded } else { PortMachine_OLD_DEVICE_KIND_OldDevicePlain };
        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__OldDeviceWait) as _);
    }
    pub unsafe fn ResetTransferFailed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_Usb3 != 0 {
            (*this_).DropInterruptReference();
            (*this_).TellDevice(PsmNoticeFailed);
        } else {
            (*this_).TellDevice(PsmNoticeFailed);
            (*this_).DropInterruptReference();
        }

        return SmMachine_PortMachine_PortEvent::SmTransition(core::ptr::addr_of!(PortMachine__HubResetIssued));
    }
    pub unsafe fn AllowsHubSuspend(&mut self, Target: *const SmState_PortMachine_PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        return PsmHasFlag(Target, if (*this_).m_Usb3 != 0 { PSM_STATE_IDLE_USB3 } else { PSM_STATE_IDLE_USB2 });
    }
    pub unsafe fn UpdateHubPower(&mut self, Idle: BOOLEAN) {
        let this_: *mut Self = self;
        if Idle != 0 {
            if (*this_).m_HubPowerHeld != 0 {
                (*this_).HubPowerDrop();
                (*this_).m_HubPowerHeld = FALSE;
            }
        } else if (*this_).m_HubPowerHeld == 0 && (*this_).HubPowerTake() != 0 {
            (*this_).m_HubPowerHeld = TRUE;
        }
    }
    pub unsafe fn KeepHubAwake(&mut self) {
        let this_: *mut Self = self;
        (*this_).UpdateHubPower(FALSE);
    }
}
