use crate::prelude::*;
use ntkrnl_sys::ddk::LARGE_INTEGER;
use core::ffi::c_void;





































unsafe extern "system" fn HubForgetMsOs20(this_: *mut HubChild) {
    if !(*this_).m_MsOs20Set.is_null() {
        ExFreePoolWithTag((*this_).m_MsOs20Set, HUB_TAG_DEVICE);
    }

    (*this_).m_MsOs20Set = core::ptr::null_mut();
    (*this_).m_MsOs20SetLength = 0;
    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*this_).m_MsOs20) as PVOID,
        core::mem::size_of::<HubMsOs20Info>(),
    );
    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*this_).m_MsOs20SetInfo) as PVOID,
        core::mem::size_of::<HubMsOs20SetInfo>(),
    );
    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*this_).m_OriginalDeviceDescriptor) as PVOID,
        core::mem::size_of::<USB_DEVICE_DESCRIPTOR>(),
    );
    (*this_).m_AltEnumCached = FALSE;
    (*this_).m_HasResumeRecoveryTime = FALSE;
    (*this_).m_ResumeRecoveryTime = 0;
    (*this_).m_ResumeSignalingTime = 0;
    (*this_).ClearState(ChildState_AltEnumCompleted);
    (*this_).ClearState(ChildState_AltEnumCommandSent);
}
#[no_mangle]
pub unsafe extern "system" fn HubLogDeviceValidationError(Child: *mut HubChild, Code: ULONG) {
    RtlSetBit(core::ptr::addr_of_mut!((*Child).m_ValidationBitmap), Code);
}

impl DeviceMachine {
    pub unsafe fn ResetOnResumeFromSx(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasHack(ChildHack_ResetAfterSystemResume);
    }
    pub unsafe fn StartDuplicateRetries(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_DuplicateRetryCount = 0;
    }
    pub unsafe fn AddChildToHub(&mut self) -> DSM_ADD_CHILD {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Serial: USB_ID_STRING = core::mem::zeroed();
        let mut Result: ULONG;

        if (*Child).m_SerialNumber.is_null() {
            return DsmAddChildDone;
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Serial) as *mut core::ffi::c_void,
            core::mem::size_of::<USB_ID_STRING>(),
        );
        Serial.LanguageId = (*Child).m_LanguageId;
        Serial.LengthInBytes = (*Child).m_SerialNumberLength;
        Serial.Buffer = (*Child).m_SerialNumber;

        Result = USBD_AddDeviceToGlobalList(
            (Child).cast(),
            ((*Child).m_Hub).cast(),
            ((*(*Child).m_Port).Number()) as ULONG,
            HubConnectorNodeForPort((*Child).m_Port),
            (*Child).m_DeviceDescriptor.idVendor,
            (*Child).m_DeviceDescriptor.idProduct,
            core::ptr::addr_of_mut!(Serial),
        );

        match Result {
            USBD_GLOBAL_LIST_ADDED => {
                return DsmAddChildDone;
            }

            USBD_GLOBAL_LIST_DUPLICATE_PENDING => {
                DPRINT!("Device %p waits for a departing duplicate\n", Child);
                return DsmAddChildDuplicate;
            }

            USBD_GLOBAL_LIST_DUPLICATE => {
                DPRINT1!("Device %p serial number already in use\n", Child);
                HubLogDeviceValidationError(Child, HUB_VALIDATION_DUPLICATE_SERIAL);
                return DsmAddChildFailed;
            }

            USBD_GLOBAL_LIST_NO_MEMORY => {
                DPRINT1!("Device %p could not be added to the device list\n", Child);
                return DsmAddChildFailed;
            }

            _ => {
                DPRINT1!("Device %p unexpected device list answer\n", Child);
                NT_ASSERT!(FALSE);
                return DsmAddChildFailed;
            }
        }
    }
    pub unsafe fn DuplicateRetriesUsedUp(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_DuplicateRetryCount += 1;
        let Count: ULONG = (*(*this_).m_Device).m_DuplicateRetryCount;

        DPRINT1!("Device %p duplicate serial number retry %lu\n", (*this_).m_Device, Count);

        if Count > DEVICE_DUPLICATE_RETRY_LIMIT {
            DPRINT1!("Device %p duplicate is not going away, serial number dropped\n", (*this_).m_Device);
            return TRUE;
        }

        return FALSE;
    }
    pub unsafe fn ForgetChild(&mut self) {
        let this_: *mut Self = self;
        if !(*(*this_).m_Device).m_SerialNumber.is_null() {
            USBD_RemoveDeviceFromGlobalList(((*this_).m_Device).cast());
        }
    }
    pub unsafe fn MarkDisconnected(&mut self) {
        let this_: *mut Self = self;
        if !(*(*this_).m_Device).m_SerialNumber.is_null() {
            USBD_MarkDeviceAsDisconnected(((*this_).m_Device).cast());
        }
    }
    pub unsafe fn StartEnumRetries(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).ClearState(ChildState_ConfigurationValid);
        (*(*this_).m_Device).ClearState(ChildState_AltEnumCompleted);
        (*(*this_).m_Device).ClearState(ChildState_AltEnumCommandSent);
        (*(*this_).m_Device).ClearState(ChildState_U1EnabledUpstream);
        (*(*this_).m_Device).ClearState(ChildState_U2EnabledUpstream);
        (*(*this_).m_Device).m_EnumMessageId = 0;
        (*(*this_).m_Device).m_EnumRetryCount = 0;
        (*(*this_).m_Device).m_U1Timeout = 0;
        (*(*this_).m_Device).m_U2Timeout = 0;
        (*(*this_).m_Device).m_EffectiveExitLatency = 0;
    }
    pub unsafe fn EnumRetriesUsedUp(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*(*this_).m_Device).SetState(ChildState_FailedAnEnumeration);

        (*(*this_).m_Device).m_EnumRetryCount += 1;
        if (*(*this_).m_Device).m_EnumRetryCount > DEVICE_ENUM_RETRY_LIMIT {
            DPRINT1!("Device %p failed %lu enumeration attempts\n", (*this_).m_Device, (*(*this_).m_Device).m_EnumRetryCount);
            return TRUE;
        }

        DPRINT1!("Device %p enumeration retry %lu\n", (*this_).m_Device, (*(*this_).m_Device).m_EnumRetryCount);
        (*(*this_).m_Device).ClearState(ChildState_ConfigurationValid);
        (*(*this_).m_Device).m_EnumMessageId = 0;
        HubForgetMsOs20((*this_).m_Device);
        return FALSE;
    }
    pub unsafe fn DeviceProgrammingLost(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Config: *mut HubConfiguration = (*(*this_).m_Device).m_CurrentConfig;
        let mut Entry: PLIST_ENTRY;
        let mut Interface: *mut HubInterface;
        let mut Index: ULONG;

        if (((*(*this_).m_Device).HasState(ChildState_ReprogrammingPending)) == 0) {
            return FALSE;
        }

        (*(*this_).m_Device).ClearState(ChildState_ReprogrammingPending);

        if !(*(*this_).m_Device).m_Pdo.is_null() {
            InterlockedOr(
                core::ptr::addr_of_mut!((*(*(*this_).m_Device).m_Pdo).m_Flags),
                PdoFlag_ProgrammingLostOnReset as LONG,
            );
        }

        if !Config.is_null() {
            Entry = (*Config).Interfaces.Flink;
            while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) as PLIST_ENTRY {
                Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

                Index = 0;
                while Index < (*Interface).PipeCount {
                    if (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).State == PipeState_Enabled {
                        (*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)).State = PipeState_Disabled;
                    }
                    Index += 1;
                }

                Entry = (*Entry).Flink;
            }
        }

        return TRUE;
    }
    pub unsafe fn SupportsPdCharging(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasProperty(ChildProperty_ChargingPolicySupported);
    }
    pub unsafe fn SetSpeedFor20(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*(*this_).m_Device).m_Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let OldSpeed: ULONG = (*(*this_).m_Device).m_Kind & DSM_KIND_ANY_SPEED;
        let NewSpeed: ULONG;

        if (Status & (PS_HIGH_SPEED as USHORT)) != 0 {
            NewSpeed = DSM_KIND_HIGH_SPEED;
            (*(*this_).m_Device).SetProperty(ChildProperty_HighSpeedCapable);
        } else if (Status & (PS_LOW_SPEED as USHORT)) != 0 {
            NewSpeed = DSM_KIND_LOW_SPEED;
        } else {
            NewSpeed = DSM_KIND_FULL_SPEED;
        }

        (*(*this_).m_Device).m_Kind = ((*(*this_).m_Device).m_Kind & !DSM_KIND_ANY_SPEED) | NewSpeed;

        if OldSpeed != 0 && OldSpeed != NewSpeed {
            DPRINT1!("Device %p changed speed 0x%lx to 0x%lx\n", (*this_).m_Device, OldSpeed, NewSpeed);
            if OldSpeed == DSM_KIND_HIGH_SPEED {
                return FALSE;
            }
        }

        return TRUE;
    }
    pub unsafe fn RecordDeviceVersion(&mut self) {
        let this_: *mut Self = self;
        let BcdUsb: USHORT = (*(*this_).m_Device).m_DeviceDescriptor.bcdUSB;
        let Version: ULONG;

        if BcdUsb == 0x0100 {
            Version = DSM_KIND_USB10;
        } else if BcdUsb < 0x0200 {
            if BcdUsb < 0x0100 {
                DPRINT1!("Device %p reports bad bcdUSB 0x%x\n", (*this_).m_Device, BcdUsb as core::ffi::c_uint);
            }
            Version = DSM_KIND_USB1X;
        } else if BcdUsb == 0x0200 {
            Version = DSM_KIND_USB20;
        } else if BcdUsb < 0x0300 {
            Version = DSM_KIND_USB2X;
        } else if (*(*this_).m_Device).m_Kind & DSM_KIND_PORT30 != 0 {
            Version = DSM_KIND_USB3X;
        } else {
            DPRINT1!("Device %p on a USB 2 port reports bcdUSB 0x%x\n", (*this_).m_Device, BcdUsb as core::ffi::c_uint);
            Version = DSM_KIND_USB2X;
        }

        (*(*this_).m_Device).m_Kind =
            ((*(*this_).m_Device).m_Kind & !DSM_KIND_ANY_VERSION) | Version;
    }
    pub unsafe fn IsFirstEnumTry(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).m_EnumRetryCount == 0 { 1 } else { 0 }
    }
    pub unsafe fn NeedsSecondReset(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).HasHack(ChildHack_AlwaysSecondReset) != 0 {
            return TRUE;
        }

        if ((*(*this_).m_Device).m_Kind & DSM_KIND_USB2X) != 0 {
            return FALSE;
        }

        if ((*(*this_).m_Device).m_Kind & DSM_KIND_HIGH_SPEED) != 0
            && HubDriver.HasFlag(HubGlobal_AlwaysSecondReset) == 0
            && (*(*this_).m_Device).m_EnumRetryCount == 0
        {
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn RecordResetTimeout(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Device %p port %u reset timed out\n", (*this_).m_Device, (*(*(*this_).m_Device).m_Port).Number() as core::ffi::c_uint);
        (*(*this_).m_Device).m_EnumMessageId = HUB_ENUM_PORT_RESET_FAILED;
    }
    pub unsafe fn ResetKindNeeded(&mut self) -> DSM_RESET_KIND {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Kind: DSM_RESET_KIND = DsmResetNone;
        let mut Now: LARGE_INTEGER = core::mem::zeroed();

        if (*Child).m_EnumRetryCount > 0 {
            Kind = DsmResetWarm;
        } else {
            // KeQuerySystemTime, expanded inline: read KUSER_SHARED_DATA.SystemTime
            // (LowPart @ 0x14, High1Time @ 0x18, High2Time @ 0x1C) until consistent.
            loop {
                let high1: u32 = core::ptr::read_volatile(0xFFFFF78000000018usize as *const u32);
                let low: u32 = core::ptr::read_volatile(0xFFFFF78000000014usize as *const u32);
                let high2: u32 = core::ptr::read_volatile(0xFFFFF7800000001Cusize as *const u32);
                if high1 == high2 {
                    Now.QuadPart = (((high1 as u64) << 32) | (low as u64)) as i64;
                    break;
                }
            }

            if Now.QuadPart - (*Child).m_LastResetTime.QuadPart < DEVICE_FAST_RESET_WINDOW {
                Kind = DsmResetWarm;
            } else if (((*Child).HasState(ChildState_WarmResetOnEnumeration)) != 0) {
                Kind = DsmResetWarm;
            } else if (((*Child).HasState(ChildState_HotResetOnEnumeration)) != 0) {
                Kind = if (((*Child).HasHack(ChildHack_DisableHotReset)) != 0) {
                    DsmResetWarm
                } else {
                    DsmResetHot
                };
            }

            (*Child).m_LastResetTime = Now;
        }

        (*Child).ClearState(ChildState_WarmResetOnEnumeration);
        (*Child).ClearState(ChildState_HotResetOnEnumeration);
        return Kind;
    }
    pub unsafe fn WaitNeededAfterAddress(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((((*(*this_).m_Device).m_Kind & DSM_KIND_SUPER_SPEED) == 0)
            || ((*(*this_).m_Device).HasState(ChildState_FailedAnEnumeration) != 0)) as BOOLEAN;
    }
    pub unsafe fn SuperSpeedMustBeDisabled(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*this_).m_Device).HasHack(ChildHack_DisableSuperSpeed) != 0) && (((*(*this_).m_Device).m_Kind & DSM_KIND_SUPER_SPEED) != 0)) as BOOLEAN;
    }
    pub unsafe fn DualRoleSupported(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasProperty(ChildProperty_DualRole);
    }
    pub unsafe fn ProductStringIndexZero(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).m_DeviceDescriptor.iProduct == 0) as BOOLEAN;
    }
    pub unsafe fn ProductNameWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (((*(*this_).m_Device).HasHack(ChildHack_DisableSerialNumber)) != 0) {
            return FALSE;
        }

        return HubIdLanguageSupported((*this_).m_Device, MAKELANGID!(LANG_ENGLISH, SUBLANG_ENGLISH_US));
    }
    pub unsafe fn IsochDelaySkipped(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasHack(ChildHack_NoIsochDelayRequest);
    }
    pub unsafe fn SelSkipped(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasHack(ChildHack_NoExitLatencyRequest);
    }
    pub unsafe fn LtmWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).HasProperty(ChildProperty_LtmCapable) != 0
            && (*(*this_).m_Device).HasProperty(ChildProperty_NotRemovable) != 0
            && HubDriver.HasFlag(HubGlobal_EnableUsbLtm) != 0) as BOOLEAN;
    }
    pub unsafe fn DisableWhenUnused(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).HasHack(ChildHack_DisableOnSoftRemove) != 0
            && (*(*(*this_).m_Device).m_Hub).HasFlag(HubFlag_DisableOnSoftRemove) != 0
            && HubDriver.HasFlag(HubGlobal_DisableOnSoftRemove) != 0) as BOOLEAN;
    }
    pub unsafe fn ArmForWakeWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Pdo: *mut HubPdo = (*(*this_).m_Device).m_Pdo;

        return (!Pdo.is_null() && (((*Pdo).HasFlag(PdoFlag_WakeArmRequested)) != 0)) as BOOLEAN;
    }
    pub unsafe fn DeviceArmedForWake(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Pdo: *mut HubPdo = (*(*this_).m_Device).m_Pdo;

        return (!Pdo.is_null() && (((*Pdo).HasFlag(PdoFlag_ArmedForWake)) != 0)) as BOOLEAN;
    }
    pub unsafe fn DisarmOnResume(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Pdo = (*(*this_).m_Device).m_Pdo;

        if (*(*this_).m_Device).HasProperty(ChildProperty_RemoteWakeCapable) == 0 {
            return FALSE;
        }

        return (Pdo.is_null() || (*Pdo).HasFlag(PdoFlag_ClientDoesFunctionSuspend) == 0) as BOOLEAN;
    }
    pub unsafe fn ResetOnResumeFromS0(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasHack(ChildHack_ResetAfterIdleResume);
    }
    pub unsafe fn LogReenumeration(&mut self) {
        let this_: *mut Self = self;
        // DPRINT1("Device %p enumerated again behind PnP\n", this_->m_Device);
    }
    pub unsafe fn ClearReprogramNeeded(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).ClearState(ChildState_ReprogrammingPending);
    }
    pub unsafe fn DeviceSpeedChanged(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*(*this_).m_Device).m_Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let Speed: USB_DEVICE_SPEED = (*(*this_).m_Device).Speed();

        if Speed == UsbSuperSpeed {
            NT_ASSERT!(FALSE);
            return FALSE;
        }

        if (Status & (PS_HIGH_SPEED as USHORT)) != 0 {
            return (Speed != UsbHighSpeed) as BOOLEAN;
        }
        if (Status & (PS_LOW_SPEED as USHORT)) != 0 {
            return (Speed != UsbLowSpeed) as BOOLEAN;
        }
        return (Speed != UsbFullSpeed) as BOOLEAN;
    }
    pub unsafe fn SameDeviceConnected(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Known: *const USB_DEVICE_DESCRIPTOR =
            core::ptr::addr_of!((*(*this_).m_Device).m_DeviceDescriptor);

        if ((*(*this_).m_Device).m_MsOs20.Flags & HUB_MSOS20_ALT_ENUM) != 0 {
            Known = core::ptr::addr_of!((*(*this_).m_Device).m_OriginalDeviceDescriptor);
        }

        if RtlEqualMemory(
            ((*(*this_).m_Device).m_ScratchBuffer).as_ptr() as *const core::ffi::c_void,
            Known as *const core::ffi::c_void,
            core::mem::size_of::<USB_DEVICE_DESCRIPTOR>(),
        ) == false
        {
            DPRINT!("Device %p descriptor differs from the cached one\n", (*this_).m_Device);
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn ConfigReadOnReset(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasHack(ChildHack_RequestConfigDescOnReset);
    }
    pub unsafe fn BugCheckForBootDevice(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Boot device %p failed to enumerate again\n", (*this_).m_Device);
        KeBugCheckEx(HUB_BUGCHECK_USB3,
                     (HUB_USB3_BOOT_DEVICE_FAILED) as ULONG_PTR,
                     (WdfDeviceWdmGetDeviceObject((*(*(*this_).m_Device).m_Pdo).m_Device)) as ULONG_PTR,
                     if (((*(*this_).m_Device).HasProperty(ChildProperty_IsHub)) != 0) { (HUB_BOOT_DEVICE_IS_HUB as _) } else { (HUB_BOOT_DEVICE_IS_STORAGE as _) },
                     0);
    }
}
