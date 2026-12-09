use crate::prelude::*;
use core::ffi::c_void;




































































impl DeviceMachine {
    pub unsafe fn EnterReadingDescriptors(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__ReadingDeviceDescriptor));
    }
    pub unsafe fn OnCollectingDescriptors(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_PortDetached || Event == DsmEvent_HubSuspending || Event == DsmEvent_HubStopping {
            return (*this_).CancelTransferAndEnd(Event);
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn EnterReadingDeviceDescriptor(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadDeviceDescriptor();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnReadingDeviceDescriptor(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_TransferFailed {
            return (*this_).EndWith(DsmEvent_Failed);
        } else if Event == DsmEvent_TransferDone {
            if (*this_).DeviceDescriptorValid() == 0 {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            (*this_).RecordDeviceVersion();
            return (*this_).AtPassive(Some(DeviceMachine::DescriptorsQueryRegistry));
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn DescriptorsQueryRegistry(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).QueryRegistryValues() == 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        if (*this_).AltEnumNeededInEnum() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__Requesting),
                Some(DeviceMachine::SendAltEnumCommand),
                Some(DeviceMachine::DescriptorsAltEnumSent),
            );
        }

        if (*this_).SuperSpeedMustBeDisabled() != 0 {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(
                core::ptr::addr_of!(DeviceMachine__DisablingSuperSpeed),
            );
        }

        (*this_).m_ConfigFullLength = FALSE;
        return SmMachine_DeviceMachine_DsmEvent::SmTransition(
            core::ptr::addr_of!(DeviceMachine__ReadingConfigDescriptor),
        );
    }
    pub unsafe fn DescriptorsAltEnumSent(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingDeviceDescriptor) as _);
            }
            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterDisablingSuperSpeed(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).RequestSuperSpeedDisable();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn EnterReadingConfigDescriptor(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).m_ConfigFullLength != 0 {
            (*this_).ReadFullConfigDescriptor();
        } else {
            (*this_).ReadConfigDescriptorHeader();
        }

        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnReadingConfigDescriptor(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            DsmEvent_TransferDone => {
                if (*this_).m_ConfigFullLength == 0 && (*this_).ConfigLongerThanRead() != 0 {
                    (*this_).m_ConfigFullLength = TRUE;
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingConfigDescriptor));
                }

                if (*this_).ConfigDescriptorValid() == 0 {
                    return (*this_).EndWith(DsmEvent_Failed);
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__RemainingDescriptors));
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterRemainingDescriptors(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return SmMachine_DeviceMachine_DsmEvent::SmCall(core::ptr::addr_of!(DeviceMachine__ReadingBos));
    }
    pub unsafe fn OnRemainingDescriptors(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed | DsmEvent_Succeeded | DsmEvent_HubStopping | DsmEvent_HubSuspending | DsmEvent_PortDetached => {
                return (*this_).EndWith(Event);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterReadingBos(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB2X | DSM_KIND_USB3X | DSM_KIND_ANY_SPEED | DSM_KIND_ANY_PORT) != 0 {
            return (*this_).CallStep(Some(DeviceMachine::BosStart));
        }

        return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReadingMsOs);
    }
    pub unsafe fn OnReadingBos(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingMsOs));
            }

            DsmEvent_Failed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BosStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).BosQuerySkipped() != 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingYielding),
            Some(DeviceMachine::ReadBosHeader),
            Some(DeviceMachine::BosHeaderRead),
        );
    }
    pub unsafe fn BosHeaderRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).BosHeaderValid() == 0 {
                    return (*this_).BosError();
                }

                if (*this_).BosComplete() != 0 {
                    return (*this_).AtPassive(Some(DeviceMachine::BosValidate));
                }

                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                    Some(DeviceMachine::ReadBos),
                    Some(DeviceMachine::BosRead),
                );
            }
            DsmEvent_TransferFailed => {
                return (*this_).BosError();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BosError(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IgnoreDescriptorError() != 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn BosRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).AtPassive(Some(DeviceMachine::BosValidate));
            }
            DsmEvent_TransferFailed => {
                return (*this_).BosError();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BosValidate(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).BosValid() == 0 {
            return (*this_).BosError();
        }

        if (*this_).DualRoleSupported() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                Some(DeviceMachine::SendUsbFeatures),
                Some(DeviceMachine::BosFeaturesSent),
            );
        }

        return (*this_).BosBillboard();
    }
    pub unsafe fn BosFeaturesSent(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).BosBillboard();
            }
            DsmEvent_TransferFailed => {
                return (*this_).BosError();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BosBillboard(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).HasBillboard() == 0 {
            return (*this_).BosAltEnum();
        }

        if (*this_).BillboardStringWanted() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                Some(DeviceMachine::ReadBillboardString),
                Some(DeviceMachine::BosBillboardRead),
            );
        }

        return (*this_).BosAltModes();
    }
    pub unsafe fn BosBillboardRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).BillboardStringValid() != 0 {
                    return (*this_).BosAltModes();
                }

                return (*this_).BosError();
            }

            DsmEvent_TransferFailed => {
                return (*this_).BosError();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BosAltModes(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).AltModeStringWanted() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadAltModeString), Some(DeviceMachine::BosAltModeRead));
        }

        (*this_).BosAltEnum()
    }
    pub unsafe fn BosAltModeRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_TransferDone {
            if (*this_).AltModeStringValid() != 0 {
                return (*this_).BosAltModes();
            }

            return (*this_).BosError();
        } else if Event == DsmEvent_TransferFailed {
            return (*this_).BosError();
        } else {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }
    }
    pub unsafe fn BosAltEnum(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).AltEnumNeededAfterBos() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                Some(DeviceMachine::SendAltEnumCommand),
                Some(DeviceMachine::BosAltEnumSent),
            );
        }

        return (*this_).BosMsOs20();
    }
    pub unsafe fn BosMsOs20(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).MsOs20Supported() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                Some(DeviceMachine::ReadMsOs20Set),
                Some(DeviceMachine::BosMsOs20Read),
            );
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn BosMsOs20Read(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).AtPassive(Some(DeviceMachine::BosMsOs20Validate));
            }

            DsmEvent_TransferFailed => {
                return (*this_).BosError();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn BosMsOs20Validate(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).MsOs20SetValid() != 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        (*this_).BosError()
    }
    pub unsafe fn BosAltEnumSent(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                    Some(DeviceMachine::ReadDeviceDescriptor),
                    Some(DeviceMachine::AltDeviceDescriptorRead),
                );
            }
            DsmEvent_TransferFailed => {
                return (*this_).BosError();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AltDeviceDescriptorRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (((*this_).DeviceDescriptorValid()) == 0) {
                    return (*this_).EndWith(DsmEvent_Failed);
                }

                (*this_).RecordDeviceVersion();
                return (*this_).AtPassive(Some(DeviceMachine::AltQueryRegistry));
            }

            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AltQueryRegistry(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).QueryRegistryValues() == 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingYielding),
            Some(DeviceMachine::ReadConfigDescriptorHeader),
            Some(DeviceMachine::AltConfigHeaderRead),
        );
    }
    pub unsafe fn AltConfigHeaderRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ConfigLongerThanRead() != 0 {
                    return (*this_).AltValidateConfig();
                }

                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingYielding) as *const SmState_DeviceMachine_DsmEvent,
                    Some(DeviceMachine::ReadFullConfigDescriptor),
                    Some(DeviceMachine::AltConfigRead),
                );
            }

            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AltConfigRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).AltValidateConfig();
            }
            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AltValidateConfig(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ConfigDescriptorValid() == 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        if (*this_).BosQuerySkipped() != 0 {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }

        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadBosHeader), Some(DeviceMachine::AltBosHeaderRead));
    }
    pub unsafe fn AltBosHeaderRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).BosHeaderValid() == 0 {
                    return (*this_).EndWith(DsmEvent_Failed);
                }

                if (*this_).BosComplete() != 0 {
                    return (*this_).AtPassive(Some(DeviceMachine::AltBosValidate));
                }

                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingYielding) as *const SmState_DeviceMachine_DsmEvent,
                    Some(DeviceMachine::ReadBos),
                    Some(DeviceMachine::AltBosRead),
                );
            }
            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AltBosRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                return (*this_).AtPassive(Some(DeviceMachine::AltBosValidate));
            }

            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn AltBosValidate(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).BosValid() == 0 {
            return (*this_).EndWith(DsmEvent_Failed);
        }

        return (*this_).BosMsOs20();
    }
    pub unsafe fn EnterReadingMsOs(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).CallStep(Some(DeviceMachine::MsOsStart));
    }
    pub unsafe fn OnReadingMsOs(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Succeeded => {
                if (*this_).ProductStringIndexZero() != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingQualifier));
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingLanguages));
            }
            DsmEvent_Failed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).MsOsQueryWanted() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadMsOsDescriptor), Some(DeviceMachine::MsOsRead));
        }

        return (*this_).MsOsSerial();
    }
    pub unsafe fn MsOsRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {
                return (*this_).AtPassive(Some(DeviceMachine::MsOsMarkUnsupported));
            }

            DsmEvent_TransferDone => {
                if (*this_).MsOsDescriptorValid() != 0 {
                    return (*this_).AtPassive(Some(DeviceMachine::MsOsStoreVendorCode));
                }

                return (*this_).AtPassive(Some(DeviceMachine::MsOsMarkUnsupported));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsMarkUnsupported(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).MarkMsOsUnsupported();
        return (*this_).MsOsSerial();
    }
    pub unsafe fn MsOsStoreVendorCode(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).StoreMsOsVendorCode();
        if (((*this_).MsOsContainerIdSupported()) == 0) {
            (*this_).MarkContainerIdUnsupported();
        }

        return (*this_).MsOsSerial();
    }
    pub unsafe fn MsOsSerial(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IgnoreSerialNumber() != 0 || (*this_).SerialNumberIndexZero() != 0 {
            return (*this_).MsOsExtendedConfig();
        }

        return (*this_).Request(
            core::ptr::addr_of!(DeviceMachine__RequestingYielding),
            Some(DeviceMachine::ReadSerialNumber),
            Some(DeviceMachine::MsOsSerialRead),
        );
    }
    pub unsafe fn MsOsSerialRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {
                return (*this_).MsOsError(Some(DeviceMachine::MsOsExtendedConfig));
            }

            DsmEvent_TransferDone => {
                if (*this_).SerialNumberValid() != 0 {
                    return (*this_).MsOsExtendedConfig();
                }

                return (*this_).MsOsError(Some(DeviceMachine::MsOsExtendedConfig));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsError(&mut self, GoOn: Option<unsafe fn(&mut DeviceMachine) -> SM_RESULT>) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IgnoreDescriptorError() != 0 {
            return GoOn.unwrap_unchecked()(&mut *this_);
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn MsOsExtendedConfig(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).MsOsExtendedConfigSupported() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadExtendedConfigHeader),
                           Some(DeviceMachine::MsOsExtendedHeaderRead));
        }

        return (*this_).MsOsContainerId();
    }
    pub unsafe fn MsOsExtendedHeaderRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (((*this_).ExtendedConfigHeaderValid()) == 0) {
                    return (*this_).MsOsError(Some(DeviceMachine::MsOsContainerId));
                }

                return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadExtendedConfig), Some(DeviceMachine::MsOsExtendedRead));
            }
            DsmEvent_TransferFailed => {
                return (*this_).MsOsContainerId();
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsExtendedRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ExtendedConfigValid() != 0 {
                    return (*this_).MsOsContainerId();
                }

                return (*this_).MsOsError(Some(DeviceMachine::MsOsContainerId));
            }

            DsmEvent_TransferFailed => {
                return (*this_).MsOsError(Some(DeviceMachine::MsOsContainerId));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsContainerId(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).ContainerIdWanted() != 0 {
            return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadContainerIdHeader), Some(DeviceMachine::MsOsContainerHeaderRead));
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn MsOsContainerHeaderRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ContainerIdHeaderValid() == 0 {
                    return (*this_).MsOsError(Some(DeviceMachine::MsOsNoContainerId));
                }

                return (*this_).Request(
                    core::ptr::addr_of!(DeviceMachine__RequestingYielding),
                    Some(DeviceMachine::ReadContainerId),
                    Some(DeviceMachine::MsOsContainerRead),
                );
            }

            DsmEvent_TransferFailed => {
                return (*this_).MsOsError(Some(DeviceMachine::MsOsNoContainerId));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsContainerRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ContainerIdKnown() != 0 {
                    return (*this_).EndWith(DsmEvent_Succeeded);
                }

                return (*this_).MsOsError(Some(DeviceMachine::MsOsNoContainerId));
            }

            DsmEvent_TransferFailed => {
                return (*this_).MsOsError(Some(DeviceMachine::MsOsNoContainerId));
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn MsOsNoContainerId(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        return (*this_).AtPassive(Some(DeviceMachine::MsOsMarkNoContainerId));
    }
    pub unsafe fn MsOsMarkNoContainerId(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).MarkContainerIdUnsupported();
        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn EnterReadingLanguages(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadLanguageIds();
        SmMachine_DeviceMachine_DsmEvent::SmHandled()
    }
    pub unsafe fn OnReadingLanguages(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferFailed => {
                return (*this_).StringError();
            }

            DsmEvent_TransferDone => {
                if (((*this_).LanguageIdsValid()) == 0) {
                    return (*this_).StringError();
                }

                if (((*this_).ProductNameWanted()) != 0) {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReadingProductName as *const _);
                }

                return SmMachine_DeviceMachine_DsmEvent::SmTransition(&DeviceMachine__ReadingQualifier as *const _);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn StringError(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IgnoreDescriptorError() != 0 {
            return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingQualifier));
        }

        return (*this_).EndWith(DsmEvent_Failed);
    }
    pub unsafe fn EnterReadingProductName(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        (*this_).ReadProductName();
        return SmMachine_DeviceMachine_DsmEvent::SmHandled();
    }
    pub unsafe fn OnReadingProductName(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).ProductNameValid() != 0 {
                    return SmMachine_DeviceMachine_DsmEvent::SmTransition(core::ptr::addr_of!(DeviceMachine__ReadingQualifier));
                }

                return (*this_).StringError();
            }

            DsmEvent_TransferFailed => {
                return (*this_).StringError();
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn EnterReadingQualifier(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).KindWithin(DSM_KIND_USB2X | DSM_KIND_USB20 | DSM_KIND_FULL_SPEED | DSM_KIND_ANY_PORT) != 0
        {
            return (*this_).CallRequest(core::ptr::addr_of!(DeviceMachine__RequestingYielding), Some(DeviceMachine::ReadQualifier),
                               Some(DeviceMachine::QualifierRead));
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn OnReadingQualifier(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_Failed | DsmEvent_FailEnumeration => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            DsmEvent_Succeeded => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn QualifierRead(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone => {
                if (*this_).QualifierValid() != 0 {
                    return (*this_).EndWith(DsmEvent_Succeeded);
                }

                if (*this_).IgnoreDescriptorError() != 0 {
                    return (*this_).EndWith(DsmEvent_Succeeded);
                }

                return (*this_).EndWith(DsmEvent_FailEnumeration);
            }

            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Succeeded);
            }

            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn LinkStart(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).IsochDelaySkipped() != 0 {
            return (*this_).LinkExitLatency();
        }

        return (*this_).Request(&DeviceMachine__RequestingCritical, Some(DeviceMachine::SetIsochDelay),
                       Some(DeviceMachine::LinkIsochDelaySet));
    }
    pub unsafe fn LinkIsochDelaySet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if (Event != DsmEvent_TransferDone) && (Event != DsmEvent_TransferFailed) {
            return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
        }

        return (*this_).LinkExitLatency();
    }
    pub unsafe fn LinkExitLatency(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).SelSkipped() != 0 {
            return (*this_).LinkLatencyTolerance();
        }

        return (*this_).Request(core::ptr::addr_of!(DeviceMachine__RequestingCritical), Some(DeviceMachine::SetSel), Some(DeviceMachine::LinkSelSet));
    }
    pub unsafe fn LinkSelSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        match Event {
            DsmEvent_TransferDone | DsmEvent_TransferStalled => {
                return (*this_).LinkLatencyTolerance();
            }
            DsmEvent_TransferFailed => {
                return (*this_).EndWith(DsmEvent_Failed);
            }
            _ => {
                return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
            }
        }
    }
    pub unsafe fn LinkLatencyTolerance(&mut self) -> SM_RESULT {
        let this_: *mut Self = self;
        if (*this_).LtmWanted() != 0 {
            return (*this_).Request(
                core::ptr::addr_of!(DeviceMachine__RequestingCritical),
                Some(DeviceMachine::EnableLtm),
                Some(DeviceMachine::LinkLtmSet),
            );
        }

        return (*this_).EndWith(DsmEvent_Succeeded);
    }
    pub unsafe fn LinkLtmSet(&mut self, Event: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        if Event == DsmEvent_TransferFailed {
            return (*this_).EndWith(DsmEvent_Failed);
        }
        if Event == DsmEvent_TransferDone || Event == DsmEvent_TransferStalled {
            return (*this_).EndWith(DsmEvent_Succeeded);
        }
        return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
    }
}
