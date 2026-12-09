use crate::prelude::*;
use core::ffi::c_void;
























impl DeviceMachine {
    pub unsafe fn LinkPowerStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).InitLinkStates();
        return (*this_).LpmCompute();
    }
    pub unsafe fn LpmCompute(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).CalcU1Timeout();
        (*this_).CalcU2Timeout();
        (*this_).ComputeExitLatency();
        if (((*this_).ExitLatencyMustRise()) == 0) {
            return (*this_).LpmU1();
        }

        if (((*this_).EndpointsNeedProgramming()) != 0) {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::ProgramEndpoints),
                Some(DeviceMachine::LpmProgrammedBeforeRaise),
            );
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingCritical),
            Some(DeviceMachine::UpdateExitLatency),
            Some(DeviceMachine::LpmLatencyRaised),
        );
    }
    pub unsafe fn LpmProgrammedBeforeRaise(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::UpdateExitLatency),
                               Some(DeviceMachine::LpmLatencyRaised));
            }

            DsmEvent_ControllerExitLatencyTooLarge => {
                return (*this_).LpmLatencyTooLarge();
            }

            DsmEvent_ControllerIoctlFailed => {
                return (*this_).LpmFailCleanup();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn LpmLatencyRaised(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone | DsmEvent_ControllerIoctlFailed => {
                return (*this_).LpmU1();
            }
            DsmEvent_ControllerExitLatencyTooLarge => {
                return (*this_).LpmLatencyTooLarge();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn LpmLatencyTooLarge(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).DisableLinkStatesForLatency() != 0 {
            return (*this_).LpmCompute();
        }

        return (*this_).LpmFailCleanup();
    }
    pub unsafe fn LpmFailCleanup(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).EndpointsNeedDisableOnFailure() != 0 {
            return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::ProgramEndpoints), Some(DeviceMachine::LpmCleanedUpAfterFailure));
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn LpmCleanedUpAfterFailure(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn LpmDetachCleanup(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).EndpointsNeedDisableOnFailure() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::ProgramEndpoints),
                Some(DeviceMachine::LpmCleanedUpAfterDetach),
            );
        }

        return (*this_).EndWith(DsmEvent_PortDetached);
    }
    pub unsafe fn LpmCleanedUpAfterDetach(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event != DsmEvent_ControllerIoctlDone {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).EndWith(DsmEvent_PortDetached);
    }
    pub unsafe fn LpmU1(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).U1TimeoutChanged() == 0 {
            return (*this_).LpmEnableU1();
        }

        (*this_).RequestU1Timeout();
        return (*this_).Wait(
            core::ptr::addr_of!(DeviceMachine__AwaitingPortYielding) as *const SmState_DeviceMachine_DsmEvent,
            Some(DeviceMachine::LpmU1TimeoutSet),
        );
    }
    pub unsafe fn LpmU1TimeoutSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortTimeoutSet || Event == DsmEvent_PortFault {
            return (*this_).LpmEnableU1();
        } else if Event == DsmEvent_PortDetached {
            return (*this_).LpmDetachCleanup();
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn LpmEnableU1(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).U1Change() {
            DsmFeatureDisable => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::DisableU1),
                    Some(DeviceMachine::LpmU1Disabled),
                );
            }

            DsmFeatureEnable => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                    Some(DeviceMachine::EnableU1),
                    Some(DeviceMachine::LpmU1Enabled),
                );
            }

            _ => {
                return (*this_).LpmU2();
            }
        }
    }
    pub unsafe fn LpmU1Disabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).MarkU1Disabled();
        return (*this_).LpmU2();
    }
    pub unsafe fn LpmU1Enabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).MarkU1Enabled();
        return (*this_).LpmU2();
    }
    pub unsafe fn LpmU2(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).U2TimeoutChanged() == 0 {
            return (*this_).LpmEnableU2();
        }

        (*this_).RequestU2Timeout();
        return (*this_).Wait(core::ptr::addr_of!(DeviceMachine__AwaitingPortYielding), Some(DeviceMachine::LpmU2TimeoutSet));
    }
    pub unsafe fn LpmU2TimeoutSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_PortTimeoutSet | DsmEvent_PortFault => {
                return (*this_).LpmEnableU2();
            }
            DsmEvent_PortDetached => {
                return (*this_).LpmDetachCleanup();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn LpmEnableU2(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        match (*this_).U2Change() {
            DsmFeatureDisable => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::DisableU2),
                               Some(DeviceMachine::LpmU2Disabled));
            }

            DsmFeatureEnable => {
                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::EnableU2),
                               Some(DeviceMachine::LpmU2Enabled));
            }

            _ => {
                return (*this_).LpmLower();
            }
        }
    }
    pub unsafe fn LpmU2Disabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).MarkU2Disabled();
        return (*this_).LpmLower();
    }
    pub unsafe fn LpmU2Enabled(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        (*this_).MarkU2Enabled();
        return (*this_).LpmLower();
    }
    pub unsafe fn LpmLower(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ExitLatencyMayDrop() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::UpdateExitLatency),
                Some(DeviceMachine::LpmLatencyLowered),
            );
        }

        return (*this_).LpmFinalProgram();
    }
    pub unsafe fn LpmLatencyLowered(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_ControllerIoctlDone | DsmEvent_ControllerIoctlFailed => {
                return (*this_).LpmFinalProgram();
            }
            DsmEvent_ControllerExitLatencyTooLarge => {
                return (*this_).LpmLatencyTooLarge();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn LpmFinalProgram(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).EndpointsNeedProgramming() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::ProgramEndpoints),
                Some(DeviceMachine::LpmFinalProgrammed),
            );
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn LpmFinalProgrammed(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_ControllerIoctlDone {
            return (*this_).EndWith(DsmEvent_Succeeded);
        } else if Event == DsmEvent_ControllerExitLatencyTooLarge {
            return (*this_).LpmLatencyTooLarge();
        } else if Event == DsmEvent_ControllerIoctlFailed {
            return (*this_).LpmFailCleanup();
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
}
