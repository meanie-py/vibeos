use crate::prelude::*;
use ntkrnl_sys::ddk::LARGE_INTEGER;
use core::ffi::c_void;


























unsafe extern "system" fn PortTrackPendingOperation(Port: *mut HubPort, UrbStatus: USBD_STATUS) {
    let Hub: *mut HubFdo = (*Port).m_Hub;

    if UrbStatus == USBD_STATUS_PORT_OPERATION_PENDING {
        if (*Port).HasFlag(PortFlag_PendingHubPowerReference) == 0
            && NT_SUCCESS!(WdfDeviceStopIdle((*Hub).m_Device, FALSE))
        {
            DPRINT!("Hub %p port %u resume pending, hub kept awake\n", Hub, (*Port).Number());
            (*Port).SetFlag(PortFlag_PendingHubPowerReference);
        }
    } else if (*Port).HasFlag(PortFlag_PendingHubPowerReference) != 0 {
        WdfDeviceResumeIdle((*Hub).m_Device);
        (*Port).ClearFlag(PortFlag_PendingHubPowerReference);
    }
}
unsafe extern "system" fn PortCacheSetFeature(this_: *mut HubPort) {
    let Setup: *const UCHAR = ((*this_).m_Control.Urb.SetupPacket).as_ptr();
    let Feature: USHORT = (*Setup.add(2 as usize) as USHORT)
        | ((*Setup.add(3 as usize) as USHORT) << 8);
    let LinkState: USHORT = *Setup.add(5 as usize) as USHORT;
    let Current: *mut USHORT =
        core::ptr::addr_of_mut!((*this_).m_Current.StatusChange.PortStatus.AsUshort16);

    if Feature == (PORT_F_SUSPEND as USHORT) {
        (*this_).m_PreviousStatus |= (PS_SUSPENDED as u16);
        *Current |= (PS_SUSPENDED as u16);
    } else if Feature == (PORT_F_LINK_STATE as USHORT)
        && (LinkState == (LINK_U3 as USHORT) || LinkState == (LINK_SS_DISABLED as USHORT))
    {
        (*this_).m_PreviousStatus =
            ((*this_).m_PreviousStatus & (!(PS_LINK_MASK)) as u16) | (LinkState << PS_LINK_SHIFT);
        *Current = (*Current & (!(PS_LINK_MASK)) as u16) | (LinkState << PS_LINK_SHIFT);
    }
}
unsafe extern "system" fn PortControlComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Port: *mut HubPort = Context as *mut HubPort;
    let Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;
    let RequestCode: UCHAR = (*Port).m_Control.Urb.SetupPacket[1 as usize];

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p port %u control request 0x%x failed 0x%lx, URB status 0x%lx\n",
                (*Port).m_Hub, (*Port).Number() as core::ffi::c_uint, RequestCode as core::ffi::c_uint, Status, (*Port).m_Control.Urb.Hdr.Status);
        (*(*Port).m_Hub).m_FailureMessageId = HUB_MSG_CONTROL_TRANSFER_FAILED;
    } else if RequestCode == (HUB_REQUEST_GET_STATUS as UCHAR) {
        DPRINT!("Hub %p port %u status 0x%x change 0x%x\n",
               (*Port).m_Hub, (*Port).Number(),
               (*Port).m_Current.StatusChange.PortStatus.AsUshort16, (*Port).m_Current.StatusChange.PortChange.AsUshort16);
        PortTrackPendingOperation(Port, (*Port).m_Control.Urb.Hdr.Status);
    } else if RequestCode == (HUB_REQUEST_SET_FEATURE as UCHAR) {
        PortCacheSetFeature(Port);
    }

    (*Port).m_Control.Reuse();
    if NT_SUCCESS!(Status) {
        (*Port).Post(PortEvent_TransferDone);
    } else {
        (*Port).Post(PortEvent_TransferFailed);
    }
}
unsafe extern "system" fn PortSendControl(Port: *mut HubPort, RequestType: UCHAR, Request: UCHAR, Value: USHORT, Index: USHORT, Buffer: PVOID, Length: USHORT) {
    let Hub: *mut HubFdo = (*Port).m_Hub;
    let mut Status: NTSTATUS;

    (*Port).m_Control.SetSetup(RequestType, Request, Value, Index, Length);
    DPRINT!("Hub %p port %u request 0x%x value %u index 0x%x\n", Hub, (*Port).Number(), Request, Value, Index);

    Status = (*Port).m_Control.Send((*Hub).m_RootHubTarget,
                                    (*Hub).UsbDevice(),
                                    Some(PortControlComplete),
                                    (Port).cast(),
                                    Buffer,
                                    (Length) as ULONG,
                                    FALSE,
                                    (*Hub).NeedsForwardProgress());
    if !NT_SUCCESS!(Status) {
        (*Port).Post(PortEvent_TransferFailed);
    }
}

unsafe extern "system" fn PortIndex(Port: *mut HubPort, High: UCHAR) -> USHORT {
    return ((((*Port).Number() as i32) & 0xFF) | ((High as i32) << 8)) as USHORT;
}

unsafe extern "system" fn PortDropInitialConnectReference(Port: *mut HubPort) {
    if (*Port).m_InitialConnectPowerReference == 0 {
        return;
    }

    WdfDeviceResumeIdle((*(*Port).m_Hub).m_Device);
    (*Port).m_InitialConnectPowerReference = FALSE;
}

unsafe extern "system" fn PortNextChange20(Port: *mut HubPort, Status: USHORT, Previous: USHORT, Change: USHORT) -> PortEvent {
    let Usable: BOOLEAN = (((Status & (PS_ENABLED as USHORT)) != 0) && ((Status & (PS_SUSPENDED as USHORT)) == 0)) as BOOLEAN;

    if (Status & (PS_OVER_CURRENT as USHORT)) != 0 {
        (*Port).m_ConnectionStatus = DeviceCausedOvercurrent;
        return PortEvent_ChangeOverCurrent;
    }

    if (Change & (PC_OVER_CURRENT as USHORT)) != 0 {
        if (Previous & (PS_OVER_CURRENT as USHORT)) != 0 {
            return PortEvent_ChangeError;
        }

        (*Port).m_ConnectionStatus = DeviceCausedOvercurrent;
        return PortEvent_ChangeOverCurrent;
    }

    if (Status & (PS_POWER_20 as USHORT)) == 0 {
        return PortEvent_ChangeError;
    }

    if ((Change & (PC_CONNECT as USHORT)) != 0) || (((Status ^ Previous) & (PS_CONNECTED as u16)) != 0) {
        return PortEvent_ChangeConnect;
    }

    if ((Status & (PS_RESET as USHORT)) != 0) || ((Status & (PS_CONNECTED as USHORT)) == 0) {
        return PortEvent_ChangeError;
    }

    if (Change & (PC_RESET as USHORT)) != 0 {
        return if Usable != 0 { PortEvent_ChangeResetDone } else { PortEvent_ChangeError };
    }

    if (Change & (PC_SUSPEND as USHORT)) != 0 {
        return if Usable != 0 { PortEvent_ChangeResumed } else { PortEvent_ChangeError };
    }

    return PortEvent_ChangeError;
}

unsafe extern "system" fn PortNextChange30(
    Port: *mut HubPort,
    Status: USHORT,
    Previous: USHORT,
    Change: USHORT,
) -> PortEvent {
    let Hub: *mut HubFdo = (*Port).m_Hub;
    let Link: USHORT = HubLinkState(Status);
    let PreviousLink: USHORT = HubLinkState(Previous);
    let Connected: bool = (Status & (PS_CONNECTED as USHORT)) != 0;
    let ConnectChanged: bool = ((Change & (PC_CONNECT as USHORT)) != 0)
        || (((Status ^ Previous) & (PS_CONNECTED as u16)) != 0);

    if (Status & (PS_OVER_CURRENT as USHORT)) != 0 {
        (*Port).m_ConnectionStatus = DeviceCausedOvercurrent;
        return PortEvent_ChangeOverCurrent;
    }

    if (Change & (PC_OVER_CURRENT as USHORT)) != 0 {
        if (Previous & (PS_OVER_CURRENT as USHORT)) != 0 {
            return PortEvent_ChangeNone;
        }

        (*Port).m_ConnectionStatus = DeviceCausedOvercurrent;
        return PortEvent_ChangeOverCurrent;
    }

    if (Status & (PS_POWER_30 as USHORT)) == 0 {
        return PortEvent_ChangeNeedsHubReset;
    }

    /* Caught in the middle of a reset */
    if (Status & (PS_RESET as USHORT)) != 0 {
        if ((Status & (PS_ENABLED as USHORT)) != 0) && (*Hub).HasFlag(HubFlag_DiscardEnableDuringReset) == 0 {
            return PortEvent_ChangeNeedsHubReset;
        }
        if Connected {
            return PortEvent_ChangeResetBusy;
        }
        if ConnectChanged {
            return PortEvent_ChangeConnect;
        }
        return PortEvent_ChangeNone;
    }

    /* A disconnect can pass through Rx.Detect, or park in Polling on re-driver systems */
    if !Connected && (Previous & (PS_POWER_30 as USHORT)) != 0 {
        if Link == (LINK_RX_DETECT as USHORT) && PreviousLink != (LINK_RX_DETECT as USHORT) {
            return PortEvent_ChangeConnect;
        }
        if Link == (LINK_POLLING as USHORT) && PreviousLink != (LINK_POLLING as USHORT) {
            return PortEvent_ChangeConnect;
        }
    }

    if Link == (LINK_LOOPBACK as USHORT) {
        return PortEvent_ChangeNeedsHubReset;
    }

    if Link == (LINK_SS_DISABLED as USHORT) && PreviousLink != (LINK_SS_DISABLED as USHORT) {
        return PortEvent_ChangeNeedsHubReset;
    }

    if Link == (LINK_COMPLIANCE as USHORT) {
        return PortEvent_ChangeLinkError;
    }

    /* The same SS.Inactive error is reported once until a reset */
    if Link == (LINK_SS_INACTIVE as USHORT) {
        if (Change & (PC_CONFIG_ERROR as USHORT)) != 0 {
            return PortEvent_ChangeConnect;
        }
        if (*Port).m_LastChange == PortEvent_ChangeLinkError {
            DPRINT1!(
                "Hub %p port %u still in SS.Inactive, already reported\n",
                Hub,
                (*Port).Number() as core::ffi::c_uint
            );
            return PortEvent_ChangeNone;
        }
        if ((Status & (PS_ENABLED as USHORT)) != 0) && (*Hub).HasFlag(HubFlag_IgnoreEnabledInSsInactive) == 0 {
            return PortEvent_ChangeNeedsHubReset;
        }
        return PortEvent_ChangeLinkError;
    }

    if ConnectChanged {
        return PortEvent_ChangeConnect;
    }

    if !Connected {
        if (Status & (PS_ENABLED as USHORT)) != 0 {
            return PortEvent_ChangeNeedsHubReset;
        }
        if Link <= (LINK_U3 as USHORT) {
            if (*Hub).HasFlag(HubFlag_ToleratesU0WhileDetached) != 0 {
                return PortEvent_ChangeNone;
            } else {
                return PortEvent_ChangeNeedsHubReset;
            }
        }
        return PortEvent_ChangeNone;
    }

    if Link == (LINK_RX_DETECT as USHORT) {
        return PortEvent_ChangeLinkError;
    }

    if (Status & (PS_ENABLED as USHORT)) == 0 {
        return PortEvent_ChangeNeedsHubReset;
    }

    if Link > (LINK_U3 as USHORT) && Link != (LINK_RECOVERY as USHORT) {
        return PortEvent_ChangeNeedsHubReset;
    }

    if (Change & (PC_RESET as USHORT)) != 0 {
        if Link == (LINK_U3 as USHORT) {
            return PortEvent_ChangeNeedsHubReset;
        } else {
            return PortEvent_ChangeResetDone;
        }
    }

    if PreviousLink == (LINK_U3 as USHORT) && Link != (LINK_U3 as USHORT) {
        return PortEvent_ChangeResumed;
    }

    return PortEvent_ChangeNone;
}

unsafe extern "system" fn PortReportChange(Port: *mut HubPort, Result: PortEvent, Status: USHORT, Previous: USHORT, Change: USHORT) {
    let What: *const i8;

    match Result {
        PortEvent_ChangeOverCurrent => {
            What = b"over current\0".as_ptr() as *const i8;
        }

        PortEvent_ChangeError => {
            /* An empty 2.0 port with no change also answers ChangeError */
            if (Status & (PS_CONNECTED as USHORT)) == 0 && Change == 0 {
                DPRINT!("Hub %p port %u empty, no change\n", (*Port).m_Hub, (*Port).Number());
                return;
            }

            What = b"invalid status\0".as_ptr() as *const i8;
        }

        PortEvent_ChangeNeedsHubReset => {
            What = b"invalid status, hub reset\0".as_ptr() as *const i8;
        }

        PortEvent_ChangeLinkError => {
            What = b"link error, port reset\0".as_ptr() as *const i8;
        }

        PortEvent_ChangeConnect => {
            if (Status & (PS_CONNECTED as USHORT)) != 0 {
                DPRINT!("Hub %p port %u connect change\n", (*Port).m_Hub, (*Port).Number());
                return;
            }

            What = b"disconnect\0".as_ptr() as *const i8;
        }

        _ => {
            return;
        }
    }

    DPRINT1!("Hub %p port %u %s: status 0x%x previous 0x%x change 0x%x\n",
            (*Port).m_Hub, (*Port).Number() as core::ffi::c_uint, What, Status as core::ffi::c_uint, Previous as core::ffi::c_uint, Change as core::ffi::c_uint);
}

impl PortMachine {
    pub unsafe fn ClearPortStatus(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_PreviousStatus = 0;
    }
    pub unsafe fn FixPortStateAfterPowerUp(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SendGetStatus(&mut self) {
        let this_: *mut Self = self;
        let Extended: BOOLEAN = (*(*this_).m_Port).HasProperty(PortProperty_EnhancedSuperSpeed);

        PortSendControl((*this_).m_Port,
                        0xA3,
                        (HUB_REQUEST_GET_STATUS) as UCHAR,
                        if Extended != 0 { 2 } else { 0 },
                        (*(*this_).m_Port).Number(),
                        core::ptr::addr_of_mut!((*(*this_).m_Port).m_Current) as PVOID,
                        if Extended != 0 {
                            core::mem::size_of_val(&(*(*this_).m_Port).m_Current) as USHORT
                        } else {
                            core::mem::size_of_val(&(*(*this_).m_Port).m_Current.StatusChange) as USHORT
                        });
    }
    pub unsafe fn SendAckChange(&mut self) {
        let this_: *mut Self = self;
        let Feature = (*(*this_).m_Port).m_SelectedFeature;

        (*(*this_).m_Port).m_SelectedFeature = (HUB_FEATURE_NONE as u16);
        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_CLEAR_FEATURE) as UCHAR, Feature, (*(*this_).m_Port).Number(), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendReset(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_LastChange = PortEvent_ChangeNone;
        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_RESET) as USHORT, (*(*this_).m_Port).Number(), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendWarmReset(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Port).m_LastChange = PortEvent_ChangeNone;
        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_BH_RESET) as USHORT, (*(*this_).m_Port).Number(), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendDisable(&mut self) {
        let this_: *mut Self = self;
        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_CLEAR_FEATURE) as UCHAR, (PORT_F_ENABLE) as USHORT, (*(*this_).m_Port).Number(), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendResume(&mut self) {
        let this_: *mut Self = self;
        if (*(*this_).m_Port).IsUsb30() != 0 {
            PortSendControl(
                (*this_).m_Port,
                0x23,
                (HUB_REQUEST_SET_FEATURE) as UCHAR,
                (PORT_F_LINK_STATE) as USHORT,
                PortIndex((*this_).m_Port, (LINK_U0) as UCHAR),
                core::ptr::null_mut(),
                0,
            );
        } else {
            PortSendControl(
                (*this_).m_Port,
                0x23,
                (HUB_REQUEST_CLEAR_FEATURE) as UCHAR,
                (PORT_F_SUSPEND) as USHORT,
                (*(*this_).m_Port).Number(),
                core::ptr::null_mut(),
                0,
            );
        }
    }
    pub unsafe fn SendSuspend(&mut self) {
        let this_: *mut Self = self;
        if (*(*this_).m_Port).IsUsb30() != 0 {
            PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_LINK_STATE) as USHORT, PortIndex((*this_).m_Port, (LINK_U3) as UCHAR), core::ptr::null_mut(), 0);
        } else {
            PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_SUSPEND) as USHORT, (*(*this_).m_Port).Number(), core::ptr::null_mut(), 0);
        }
    }
    pub unsafe fn SendPortPower(&mut self) {
        let this_: *mut Self = self;
        if (*(*this_).m_Port).m_ConnectionStatus == DeviceCausedOvercurrent {
            (*(*this_).m_Port).m_ConnectionStatus = NoDeviceConnected;
        }

        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_POWER) as USHORT, (*(*this_).m_Port).Number(), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendU1Timeout(&mut self) {
        let this_: *mut Self = self;
        PortSendControl(
            (*this_).m_Port,
            0x23,
            (HUB_REQUEST_SET_FEATURE) as UCHAR,
            (PORT_F_U1_TIMEOUT) as USHORT,
            PortIndex((*this_).m_Port, (*(*(*this_).m_Port).m_Child).m_U1Timeout),
            core::ptr::null_mut(),
            0,
        );
    }
    pub unsafe fn SendU2Timeout(&mut self) {
        let this_: *mut Self = self;
        PortSendControl(
            (*this_).m_Port,
            0x23,
            (HUB_REQUEST_SET_FEATURE) as UCHAR,
            (PORT_F_U2_TIMEOUT) as USHORT,
            PortIndex((*this_).m_Port, (*(*(*this_).m_Port).m_Child).m_U2Timeout),
            core::ptr::null_mut(),
            0,
        );
    }
    pub unsafe fn SendLinkDisable(&mut self) {
        let this_: *mut Self = self;
        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_LINK_STATE) as USHORT, PortIndex((*this_).m_Port, (LINK_SS_DISABLED) as UCHAR), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendLinkRxDetect(&mut self) {
        let this_: *mut Self = self;
        PortSendControl((*this_).m_Port, 0x23, (HUB_REQUEST_SET_FEATURE) as UCHAR, (PORT_F_LINK_STATE) as USHORT, PortIndex((*this_).m_Port, (LINK_RX_DETECT) as UCHAR), core::ptr::null_mut(), 0);
    }
    pub unsafe fn SendRemoteWake(&mut self, Enable: BOOLEAN) {
        let this_: *mut Self = self;
        PortSendControl((*this_).m_Port,
                        0x23,
                        (HUB_REQUEST_SET_FEATURE) as UCHAR,
                        (PORT_F_REMOTE_WAKE_MASK) as USHORT,
                        PortIndex((*this_).m_Port, if Enable != 0 { 0x07 } else { 0x00 }),
                        core::ptr::null_mut(),
                        0);
    }
    pub unsafe fn OverCurrentPersists(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Now: LARGE_INTEGER = core::mem::zeroed();

        // KeQuerySystemTime(&Now) expanded inline: read the system time from KUSER_SHARED_DATA.
        Now.QuadPart = core::ptr::read_volatile(0x7FFE0014 as *const i64);

        if Now.QuadPart - (*(*this_).m_Port).m_LastOverCurrentTime.QuadPart > PORT_OVER_CURRENT_WINDOW {
            (*(*this_).m_Port).m_OverCurrentCount = 0;
        }

        (*(*this_).m_Port).m_LastOverCurrentTime = Now;
        (*(*this_).m_Port).m_OverCurrentCount += 1;
        return ((*(*this_).m_Port).m_OverCurrentCount > (PORT_OVER_CURRENT_LIMIT as u8)) as BOOLEAN;
    }
    pub unsafe fn SuperSpeedBlocked(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Port).m_Hub).HasFlag(HubFlag_DisableSuperSpeed);
    }
    pub unsafe fn PendingChange(&mut self) -> PSM_PENDING {
        let this_: *mut Self = self;
        let Change: *mut USHORT = core::ptr::addr_of_mut!((*(*this_).m_Port).m_Current.StatusChange.PortChange.AsUshort16);
        let mut Bit: USHORT = 0;
        let mut Index: ULONG;

        *Change &= !(*(*this_).m_Port).m_ChangeAccumulator;

        Index = 0;
        while (Index as usize) < RTL_NUMBER_OF!(PortChanges) as usize {
            'body: {
                Bit = if (*this_).m_Usb3 != 0 {
                    PortChanges[Index as usize].Bit30
                } else {
                    PortChanges[Index as usize].Bit20
                };
                if Bit == 0 || (*Change & Bit) == 0 {
                    break 'body;
                }

                *Change &= !Bit;
                (*(*this_).m_Port).m_ChangeAccumulator |= (Bit as u32) as u16;
                (*(*this_).m_Port).m_SelectedFeature = if (*this_).m_Usb3 != 0 {
                    PortChanges[Index as usize].Feature30
                } else {
                    PortChanges[Index as usize].Feature20
                };

                if Bit == (PC_OVER_CURRENT as USHORT) {
                    (*(*this_).m_Port).m_ConnectionStatus = DeviceCausedOvercurrent;
                }

                return PsmPendingChange;
            }
            Index += 1;
        }

        if *Change != 0 {
            DPRINT1!("Hub %p port %u reports unknown change 0x%x\n", (*(*this_).m_Port).m_Hub, (*(*this_).m_Port).Number() as core::ffi::c_uint, *Change as core::ffi::c_uint);
        }

        if *Change != 0 {
            PsmPendingError
        } else {
            PsmPendingNone
        }
    }
    pub unsafe fn NextChange(&mut self) -> PortEvent {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16) as USHORT;
        let Previous: USHORT = (*(*this_).m_Port).m_PreviousStatus;
        let Change: USHORT = (*(*this_).m_Port).m_ChangeAccumulator;
        let mut Result: PortEvent;

        PortDropInitialConnectReference((*this_).m_Port);
        (*(*this_).m_Port).m_PreviousStatus = Status;

        if (*this_).m_Usb3 == 0 {
            Result = PortNextChange20((*this_).m_Port, Status, Previous, Change);
            PortReportChange((*this_).m_Port, Result, Status, Previous, Change);
            (*(*this_).m_Port).m_LastChange = Result;
            return Result;
        }

        Result = PortNextChange30((*this_).m_Port, Status, Previous, Change);
        PortReportChange((*this_).m_Port, Result, Status, Previous, Change);

        if Result == PortEvent_ChangeLinkError {
            (*(*this_).m_Port).m_LinkErrorCount += 1;
        }

        if Result == PortEvent_ChangeNeedsHubReset {
            (*(*(*this_).m_Port).m_Hub).m_FailureMessageId = HUB_MSG_INVALID_PORT_STATUS;
            (*(*(*this_).m_Port).m_Hub).m_LastResetPortStatus =
                (Status as ULONG) | ((Change as ULONG) << 16);
        }

        if Result != PortEvent_ChangeNone {
            (*(*this_).m_Port).m_LastChange = Result;
        }

        return Result;
    }
    pub unsafe fn LostChange(&mut self) -> PortEvent {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let Change: USHORT = (*(*this_).m_Port).m_Current.StatusChange.PortChange.AsUshort16;
        let Previous: USHORT = (*(*this_).m_Port).m_PreviousStatus;
        let mut Result: PortEvent = PortEvent_SubDone;

        (*(*this_).m_Port).m_PreviousStatus = Status;

        if ((Status ^ Previous) & (PS_CONNECTED as u16)) != 0 {
            if (Change & (PC_CONNECT as USHORT)) == 0 {
                Result = PortEvent_ChangeConnect;
            } else if (*(*this_).m_Port).m_InitialConnectPowerReference == 0
                && NT_SUCCESS!(WdfDeviceStopIdle((*(*(*this_).m_Port).m_Hub).m_Device, FALSE))
            {
                (*(*this_).m_Port).m_InitialConnectPowerReference = TRUE;
            }
        } else if (Status & (PS_OVER_CURRENT as USHORT)) != 0
            && (Previous & (PS_OVER_CURRENT as USHORT)) == 0
            && (Change & (PC_OVER_CURRENT as USHORT)) == 0
        {
            (*(*this_).m_Port).m_ConnectionStatus = DeviceCausedOvercurrent;
            Result = PortEvent_ChangeOverCurrent;
        } else if (Status & (PS_OVER_CURRENT as USHORT)) == 0
            && (Previous & (PS_OVER_CURRENT as USHORT)) != 0
            && (Change & (PC_OVER_CURRENT as USHORT)) == 0
        {
            (*(*this_).m_Port).m_ConnectionStatus = NoDeviceConnected;
            Result = PortEvent_ChangeOverCurrentCleared;
            DPRINT1!(
                "Hub %p port %u over current cleared without a change\n",
                (*(*this_).m_Port).m_Hub,
                (*(*this_).m_Port).Number() as core::ffi::c_uint
            );
        } else if (Status & (PS_ENABLED as USHORT)) == 0
            && (Previous & (PS_ENABLED as USHORT)) != 0
            && (Change & (PC_ENABLE as USHORT)) == 0
        {
            Result = PortEvent_ChangeDisabled;
        } else if (Status & (PS_SUSPENDED as USHORT)) == 0
            && (Previous & (PS_SUSPENDED as USHORT)) != 0
            && (Change & (PC_SUSPEND as USHORT)) == 0
        {
            Result = PortEvent_ChangeResumed;
        }

        PortReportChange((*this_).m_Port, Result, Status, Previous, Change);
        (*(*this_).m_Port).m_LastChange = Result;
        return Result;
    }
    pub unsafe fn ErrorResponse(&mut self) -> PortEvent {
        let this_: *mut Self = self;
        if ((*(*this_).m_Port).m_ChangeAccumulator & (PC_RESET as u16)) != 0
            && ((*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16 & (PS_ENABLED as u16)) != 0
        {
            return PortEvent_ErrorCycle;
        }

        return PortEvent_ErrorIgnore;
    }
    pub unsafe fn ErrorResponseDuringReset(&mut self) -> PortEvent {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*this_).m_Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let Change: USHORT = (*(*this_).m_Port).m_ChangeAccumulator;

        DPRINT1!("Hub %p port %u bad status during reset: status 0x%x change 0x%x\n",
                (*(*this_).m_Port).m_Hub, (*(*this_).m_Port).Number() as core::ffi::c_uint, Status as core::ffi::c_uint, Change as core::ffi::c_uint);

        if (Change & (PC_CONNECT as USHORT)) != 0 {
            return if (Status & (PS_CONNECTED as USHORT)) != 0 { PortEvent_ErrorIgnore } else { PortEvent_ErrorCycle };
        }

        if (Change & (PC_RESET as USHORT)) != 0 {
            if !((Status & (PS_CONNECTED as USHORT)) != 0) {
                return if (Status & (PS_ENABLED as USHORT)) != 0 { PortEvent_ErrorCycle } else { PortEvent_ChangeNeedsHubReset };
            }

            if (Status & (PS_SUSPENDED as USHORT)) != 0 {
                return PortEvent_ErrorCycle;
            }

            if (Status & (PS_OVER_CURRENT as USHORT)) != 0 {
                (*(*this_).m_Port).m_ConnectionStatus = DeviceCausedOvercurrent;
                return PortEvent_ChangeOverCurrent;
            }
        }

        if (Change & (PC_ENABLE as USHORT)) != 0 {
            return if (Status & (PS_ENABLED as USHORT)) != 0 { PortEvent_ErrorEnabledWhileReset } else { PortEvent_ErrorIgnore };
        }

        return PortEvent_ErrorIgnore;
    }
}

impl PortChangeOrder {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
