use crate::prelude::*;
use core::ffi::c_void;



















unsafe extern "system" fn HubChildLpmBlocked(Child: *mut HubChild) -> BOOLEAN {
    return ((((*Child).HasHack(ChildHack_DisableLpm)) != 0) || (((*(*Child).m_Hub).HasFlag(HubFlag_DisableLpm)) != 0)) as u8;
}

unsafe extern "system" fn HubChildHasPolicy(Child: *mut HubChild, Bit: ULONG) -> BOOLEAN {
    return (((*Child).m_LpmPolicy & Bit) != 0) as BOOLEAN;
}

unsafe extern "system" fn HubChildSetLink(Child: *mut HubChild, Bit: ULONG, Set: BOOLEAN) {
    if Set != 0 {
        (*Child).m_LinkFlags |= Bit;
    } else {
        (*Child).m_LinkFlags &= !Bit;
    }
}
unsafe extern "system" fn HubChildHasNonControlPipe(Config: *mut HubConfiguration) -> BOOLEAN {
    let mut Entry: PLIST_ENTRY;
    let mut Interface: *mut HubInterface;
    let mut Index: ULONG;

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) as PLIST_ENTRY {
        Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

        Index = 0;
        while Index < (*Interface).PipeCount {
            if ((*(*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).Descriptor).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8))
                != (USB_ENDPOINT_TYPE_CONTROL as u8)
            {
                return TRUE;
            }
            Index += 1;
        }
        Entry = (*Entry).Flink;
    }

    return FALSE;
}

unsafe extern "system" fn HubChildPortKeepsU2Off(Child: *mut HubChild) -> BOOLEAN {
    let Port: *mut HubPort = (*Child).m_Port;

    if (*Port).HasFlag(PortFlag_AcpiNoU2) == 0 {
        return FALSE;
    }

    return (!(((*Port).HasFlag(PortFlag_Usb4Host) != 0) && (*Child).m_TunnelState == HUB_TUNNEL_STATE_TUNNELED)) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubChildU2ForEnumerated(Child: *mut HubChild) -> BOOLEAN {
    if (HubChildHasPolicy(Child, HUB_LPM_POLICY_U2_ACCEPT) == 0) ||
        (HubChildLpmBlocked(Child) != 0) ||
        (HubChildPortKeepsU2Off(Child) != 0)
    {
        return FALSE;
    }

    (*Child).m_U2Timeout = if HubChildHasPolicy(Child, HUB_LPM_POLICY_U2_INITIATE) != 0 {
        (U2_TIMEOUT_LONGEST as u8)
    } else {
        (TIMEOUT_ACCEPT_ONLY as u8)
    };
    return TRUE;
}
unsafe extern "system" fn HubChildU1FromPipes(Child: *mut HubChild, Timeout: PUCHAR) -> BOOLEAN {
    let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
    let mut Endpoint: PUSB_ENDPOINT_DESCRIPTOR;
    let mut Interface: *mut HubInterface;
    let mut Entry: PLIST_ENTRY;
    let mut NonControl: BOOLEAN;
    let mut Latency: USHORT;
    let mut Value: USHORT;
    let mut Longest: USHORT = 0;
    let mut Index: ULONG;

    *Timeout = (TIMEOUT_DISABLED as u8);
    if Config.is_null() {
        return TRUE;
    }

    NonControl = HubChildHasNonControlPipe(Config);

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
        Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;

        Index = 0;
        while Index < (*Interface).PipeCount {
            Endpoint = (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).Descriptor;
            Latency = if USB_ENDPOINT_DIRECTION_IN!((*Endpoint).bEndpointAddress) != 0 {
                ((*Child).m_Sel.U1Sel) as _
            } else {
                (*Child).m_HostU1ExitLatency
            };

            match ((*Endpoint).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8)) as u32 {
                USB_ENDPOINT_TYPE_CONTROL => {
                    Value = if NonControl != 0 {
                        (LATENCY_TIMEOUT_FACTOR as u16)
                    } else {
                        (LATENCY_TIMEOUT_FACTOR * Latency as u32) as USHORT
                    };
                }
                USB_ENDPOINT_TYPE_ISOCHRONOUS => {
                    if (Latency as i32) > ((*Endpoint).bInterval as i32) * (MICROFRAME_US as i32) {
                        return FALSE;
                    }
                    Value = (TIMEOUT_SHORTEST) as USHORT;
                }
                _ => {
                    Value = (LATENCY_TIMEOUT_FACTOR * Latency as u32) as USHORT;
                }
            }

            Longest = max(Longest, Value);

            Index += 1;
        }

        Entry = (*Entry).Flink;
    }

    /* Only the low byte is kept before capping: 0x105 gives 5 */
    // The C's own QUIRK (devlpm.cpp:215, `min((UCHAR)Longest, ..)`): narrow FIRST, then cap.
    let LowByte: UCHAR = Longest as UCHAR;
    *Timeout = min(LowByte, U1_TIMEOUT_LONGEST as UCHAR);
    return TRUE;
}

unsafe extern "system" fn HubChildU2FromPipes(
    Child: *mut HubChild,
    Longest: PUSHORT,
    PeriodicInterrupt: PBOOLEAN,
) -> HubU2Verdict {
    let mut Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
    let mut Endpoint: PUSB_ENDPOINT_DESCRIPTOR;
    let mut Interface: *mut HubInterface;
    let mut Entry: PLIST_ENTRY;
    let mut NonControl: BOOLEAN;
    let mut NoHostInitiate: BOOLEAN = FALSE;
    let mut Latency: USHORT;
    let mut Value: USHORT;
    let mut Index: ULONG;

    *Longest = 0;
    *PeriodicInterrupt = FALSE;
    if Config.is_null() {
        return HubU2Verdict_Computed;
    }

    NonControl = HubChildHasNonControlPipe(Config);

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) as PLIST_ENTRY {
        Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

        Index = 0;
        while Index < (*Interface).PipeCount {
            Endpoint = (*(*Interface).Pipes.as_mut_ptr().add(Index as usize)).Descriptor;
            Latency = if USB_ENDPOINT_DIRECTION_IN!((*Endpoint).bEndpointAddress) != 0 {
                (*Child).m_Sel.U2Sel
            } else {
                (*Child).m_HostU2ExitLatency
            };
            Value = (LATENCY_TIMEOUT_FACTOR as u32 * Latency as u32) as USHORT;

            'sw: {
                match ((*Endpoint).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8)) as u32 {
                    USB_ENDPOINT_TYPE_CONTROL => {
                        if NonControl != 0 {
                            Value = (TIMEOUT_SHORTEST) as USHORT;
                        }
                        break 'sw;
                    }

                    USB_ENDPOINT_TYPE_ISOCHRONOUS => {
                        if Latency as i32
                            > (*Endpoint).bInterval as i32 * MICROFRAME_US as i32
                        {
                            return HubU2Verdict_Off;
                        }
                        Value = (TIMEOUT_SHORTEST) as USHORT;
                        break 'sw;
                    }

                    USB_ENDPOINT_TYPE_INTERRUPT => {
                        if ((*Endpoint).bmAttributes & (USB_30_ENDPOINT_TYPE_INTERRUPT_USAGE_MASK as u8))
                            != (INTERRUPT_USAGE_PERIODIC as u8)
                        {
                            break 'sw;
                        }

                        *PeriodicInterrupt = TRUE;
                        if Latency as i32
                            > (*Endpoint).bInterval as i32 * MICROFRAME_US as i32
                        {
                            NoHostInitiate = TRUE;
                            Value = (TIMEOUT_ACCEPT_ONLY) as USHORT;
                        }
                        break 'sw;
                    }

                    _ => {
                        break 'sw;
                    }
                }
            }

            *Longest = max(*Longest, Value);

            Index += 1;
        }

        Entry = (*Entry).Flink;
    }

    if NoHostInitiate != 0 {
        HubU2Verdict_AcceptOnly
    } else {
        HubU2Verdict_Computed
    }
}

unsafe extern "system" fn HubLinkStateOff(Timeout: UCHAR, Target: BOOLEAN) -> BOOLEAN {
    if Timeout == (TIMEOUT_DISABLED as UCHAR) || (Target == 0 && Timeout == (TIMEOUT_ACCEPT_ONLY as UCHAR)) {
        1
    } else {
        0
    }
}

unsafe extern "system" fn HubLinkChange(Wanted: BOOLEAN, Enabled: BOOLEAN) -> DSM_FEATURE_CHANGE {
    if Wanted == Enabled {
        return DsmFeatureKeep;
    }

    if Wanted != 0 { DsmFeatureEnable } else { DsmFeatureDisable }
}

unsafe extern "system" fn HubTpDelayFromAttribute(
    Attribute: *const USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED,
    LaneCount: ULONG,
    Delay: PUSHORT,
) -> BOOLEAN {
    static Scale: [u64; 4] = [1, 1000, 1000000, 1000000000];
    let mut Speed: u64;

    Speed = Scale[(*Attribute).LaneSpeedExponent() as usize] * ((*Attribute).LaneSpeedMantissa() as u64) * ((LaneCount + 1) as u64);
    if Speed < MIN_LINK_SPEED_BPS {
        return FALSE;
    }

    *Delay = (TP_SYMBOL_NS_SCALE / Speed) as USHORT;
    return TRUE;
}
unsafe extern "system" fn HubPortFindSpeed(Port: *mut HubPort, SpeedId: ULONG, Direction: ULONG) -> *const USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED {
    let mut Attribute: *const USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED = core::ptr::null();
    let mut Index: ULONG;

    Index = 0;
    while Index < (*Port).m_Info.SublinkSpeedAttrCount {
        Attribute = core::ptr::addr_of!((*((*Port).m_Info.SublinkSpeedAttr).add(Index as usize)));

        if (*Attribute).SublinkSpeedAttrID() == SpeedId && (*Attribute).SublinkTypeDir() == Direction {
            return Attribute;
        }
        Index += 1;
    }

    return core::ptr::null();
}

impl DeviceMachine {
    pub unsafe fn SetSpeedFor30(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Port: *mut HubPort = (*Child).m_Port;
        let mut Attribute: *const USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED;
        let mut Extended: USB_PORT_EXT_STATUS = core::mem::zeroed();

        (*Child).m_RxTpDelay = (TP_DELAY_5GBPS_NS as u16);
        (*Child).m_TxTpDelay = (TP_DELAY_5GBPS_NS as u16);

        if (((*Port).HasProperty(PortProperty_EnhancedSuperSpeed)) == 0) {
            return TRUE;
        }

        Extended.AsUlong32 = (*Port).m_Current.ExtendedStatus;

        /* No matching attribute keeps the Gen 1 value; a bad Rx one leaves Tx untouched */
        Attribute = HubPortFindSpeed(Port, Extended.RxSublinkSpeedID(), USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_DIR_RX);
        if !Attribute.is_null()
            && HubTpDelayFromAttribute(Attribute, Extended.RxLaneCount(), core::ptr::addr_of_mut!((*Child).m_RxTpDelay)) == 0
        {
            DPRINT1!("Port %u receive sublink speed %u is unusable\n", (*Port).Number() as core::ffi::c_uint, Extended.RxSublinkSpeedID());
            return FALSE;
        }

        Attribute = HubPortFindSpeed(Port, Extended.TxSublinkSpeedID(), USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_DIR_TX);
        if !Attribute.is_null()
            && HubTpDelayFromAttribute(Attribute, Extended.TxLaneCount(), core::ptr::addr_of_mut!((*Child).m_TxTpDelay)) == 0
        {
            DPRINT1!("Port %u transmit sublink speed %u is unusable\n", (*Port).Number() as core::ffi::c_uint, Extended.TxSublinkSpeedID());
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn U2NeededForEnumerated(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return HubChildU2ForEnumerated((*this_).m_Device);
    }
    pub unsafe fn AdjustLatencyForNoPing(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Doubled: ULONG;

        if (*Child).m_LatencyAdjustPercent == 0 {
            (*Child).m_LatencyAdjustPercent = (NO_PING_FIRST_PERCENT as u8);
            return TRUE;
        }

        Doubled = ((*Child).m_LatencyAdjustPercent as ULONG) * 2;
        if Doubled <= NO_PING_LAST_PERCENT {
            (*Child).m_LatencyAdjustPercent = Doubled as UCHAR;
            return TRUE;
        }

        if (*Child).m_U1Timeout == (TIMEOUT_DISABLED as u8) && (*Child).m_U2Timeout == (TIMEOUT_DISABLED as u8) {
            DPRINT1!("Device %p misses pings with link power already off\n", Child);
            return FALSE;
        }

        DPRINT1!("Device %p misses pings, turning U1 and U2 off\n", Child);
        (*Child).m_LinkFlags |= HUB_LINK_OFF_FOR_NO_PING;
        return TRUE;
    }
    pub unsafe fn InitLinkStates(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_LinkFlags &= !(HUB_LINK_U1_OFF_FOR_LATENCY | HUB_LINK_U2_OFF_FOR_LATENCY | HUB_LINK_OFF_FOR_NO_PING);
        (*(*this_).m_Device).m_LatencyAdjustPercent = 0;
    }
    pub unsafe fn CalcU1Timeout(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Timeout: UCHAR = 0;

        if (HubChildLpmBlocked(Child) != 0)
            || (((*Child).m_LinkFlags & (HUB_LINK_U1_OFF_FOR_LATENCY | HUB_LINK_OFF_FOR_NO_PING)) != 0)
        {
            Timeout = (TIMEOUT_DISABLED) as UCHAR;
            HubChildSetLink(Child, HUB_LINK_TARGET_U1, FALSE);
        } else {
            HubChildSetLink(
                Child,
                HUB_LINK_TARGET_U1,
                HubChildHasPolicy(Child, HUB_LPM_POLICY_U1_ENABLED),
            );

            if HubChildHasPolicy(Child, HUB_LPM_POLICY_U1_ACCEPT) == 0 {
                Timeout = (TIMEOUT_DISABLED) as UCHAR;
            } else if HubChildHasPolicy(Child, HUB_LPM_POLICY_U1_INITIATE) == 0 {
                Timeout = (TIMEOUT_ACCEPT_ONLY) as UCHAR;
            } else if HubChildHasPolicy(Child, HUB_LPM_POLICY_AGGRESSIVE) != 0 {
                Timeout = (TIMEOUT_SHORTEST) as UCHAR;
            } else if HubChildHasPolicy(Child, HUB_LPM_POLICY_CONSERVATIVE) != 0 {
                Timeout = (U1_TIMEOUT_LONGEST) as UCHAR;
            } else if HubChildU1FromPipes(Child, core::ptr::addr_of_mut!(Timeout)) == 0 {
                HubChildSetLink(Child, HUB_LINK_TARGET_U1, FALSE);
            }
        }

        /* Some hubs cannot take U2 accept only unless U1 is fully on; hubs as devices get accept only */
        if (*(*Child).m_Hub).HasFlag(HubFlag_DisallowU2AcceptOnly) != 0
            && (*Child).HasProperty(ChildProperty_IsHub) != 0
            && Timeout != (TIMEOUT_DISABLED as UCHAR)
        {
            Timeout = (TIMEOUT_ACCEPT_ONLY) as UCHAR;
        }

        (*Child).m_TargetU1Timeout = Timeout;
        DPRINT!("Device %p target U1 timeout 0x%x\n", Child, Timeout);
    }
    pub unsafe fn CalcU2Timeout(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Verdict: HubU2Verdict;
        let mut Periodic: BOOLEAN = 0;
        let mut Longest: USHORT = 0;
        let mut Timeout: UCHAR;

        if (HubChildLpmBlocked(Child) != 0)
            || (((*Child).m_LinkFlags & (HUB_LINK_U2_OFF_FOR_LATENCY | HUB_LINK_OFF_FOR_NO_PING)) != 0)
        {
            Timeout = (TIMEOUT_DISABLED) as UCHAR;
            HubChildSetLink(Child, HUB_LINK_TARGET_U2, FALSE);
        } else {
            HubChildSetLink(
                Child,
                HUB_LINK_TARGET_U2,
                HubChildHasPolicy(Child, HUB_LPM_POLICY_U2_ENABLED),
            );

            if HubChildHasPolicy(Child, HUB_LPM_POLICY_U2_ACCEPT) == 0 {
                Timeout = (TIMEOUT_DISABLED) as UCHAR;
            } else if ((*Child).HasProperty(ChildProperty_IsHub) != 0)
                || (HubChildHasPolicy(Child, HUB_LPM_POLICY_U2_INITIATE) == 0)
            {
                Timeout = (TIMEOUT_ACCEPT_ONLY) as UCHAR;
            } else if HubChildHasPolicy(Child, HUB_LPM_POLICY_AGGRESSIVE) != 0 {
                Timeout = (TIMEOUT_SHORTEST) as UCHAR;
            } else if HubChildHasPolicy(Child, HUB_LPM_POLICY_CONSERVATIVE) != 0 {
                Timeout = (U2_TIMEOUT_LONGEST) as UCHAR;
            } else {
                Verdict = HubChildU2FromPipes(
                    Child,
                    core::ptr::addr_of_mut!(Longest),
                    core::ptr::addr_of_mut!(Periodic),
                );

                if Verdict == HubU2Verdict_Off {
                    Timeout = (TIMEOUT_DISABLED) as UCHAR;
                    HubChildSetLink(Child, HUB_LINK_TARGET_U2, FALSE);
                } else if Verdict == HubU2Verdict_AcceptOnly {
                    Timeout = (TIMEOUT_ACCEPT_ONLY) as UCHAR;
                } else {
                    if (Periodic != 0) && ((*Child).m_TargetU1Timeout != (TIMEOUT_DISABLED as u8)) {
                        (*Child).m_TargetU1Timeout = (TIMEOUT_ACCEPT_ONLY as u8);
                    }

                    if ((Longest) as u32) < (U2_TIMEOUT_LONGEST * U2_TIMEOUT_UNIT) {
                        Timeout = (Longest / (U2_TIMEOUT_UNIT as USHORT) + 1) as UCHAR;
                    } else {
                        Timeout = (U2_TIMEOUT_LONGEST) as UCHAR;
                    }
                }
            }
        }

        /* Accept only U2 next to a host initiated U1 upsets some hubs; turn U2 off instead */
        if ((*(*Child).m_Hub).HasFlag(HubFlag_DisallowU2AcceptOnly) != 0)
            && ((*Child).HasProperty(ChildProperty_IsHub) == 0)
            && ((*Child).m_TargetU1Timeout != (TIMEOUT_DISABLED as u8))
            && ((*Child).m_TargetU1Timeout != (TIMEOUT_ACCEPT_ONLY as u8))
            && (Timeout == (TIMEOUT_ACCEPT_ONLY as UCHAR))
        {
            Timeout = (TIMEOUT_DISABLED) as UCHAR;
            HubChildSetLink(Child, HUB_LINK_TARGET_U2, FALSE);
        }

        (*Child).m_TargetU2Timeout = Timeout;
        DPRINT!(
            "Device %p target U2 timeout 0x%x, U1 0x%x\n",
            Child,
            Timeout,
            (*Child).m_TargetU1Timeout
        );
    }
    pub unsafe fn ComputeExitLatency(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Hub: *mut HubFdo = (*Child).m_Hub;
        let mut U1Off: BOOLEAN;
        let mut U2Off: BOOLEAN;
        let mut HostLatency: ULONG;
        let mut PathDelay: ULONG;
        let mut Latency: ULONG;

        U1Off = HubLinkStateOff((*Child).m_TargetU1Timeout, (((*Child).m_LinkFlags & HUB_LINK_TARGET_U1) != 0) as BOOLEAN);
        U2Off = HubLinkStateOff((*Child).m_TargetU2Timeout, (((*Child).m_LinkFlags & HUB_LINK_TARGET_U2) != 0) as BOOLEAN);

        if U1Off != 0 && U2Off != 0 {
            (*Child).m_TargetExitLatency = 0;
            return;
        }

        HostLatency = ((if U2Off != 0 {
            (*Child).m_HostU1ExitLatency
        } else {
            (*Child).m_HostU2ExitLatency
        }) as ULONG) * 1000;
        PathDelay = ((*Hub).m_ParentInfo.TotalTpPropagationDelay as ULONG)
            + ((*Hub).m_HubDescriptor.Usb30.wHubDelay as ULONG)
            + ((*Child).m_TxTpDelay as ULONG);

        /* Out to the device and back, plus the device's ping response */
        Latency = max(HostLatency, MAX_PACKET_FORWARD_NS as ULONG) + PathDelay + PING_RESPONSE_NS + PathDelay;
        Latency += Latency * ((*Child).m_LatencyAdjustPercent as ULONG) / 100;

        (*Child).m_TargetExitLatency = ((Latency + 500) / 1000) as USHORT;
        DPRINT!("Device %p target exit latency %u us\n", Child, (*Child).m_TargetExitLatency);
    }
    pub unsafe fn ExitLatencyMustRise(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).m_TargetExitLatency > (*(*this_).m_Device).m_EffectiveExitLatency) as BOOLEAN;
    }
    pub unsafe fn DisableLinkStatesForLatency(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).m_TargetU2Timeout != (TIMEOUT_DISABLED as u8) {
            (*(*this_).m_Device).m_LinkFlags |= HUB_LINK_U2_OFF_FOR_LATENCY;
            return TRUE;
        }

        if (*(*this_).m_Device).m_TargetU1Timeout != (TIMEOUT_DISABLED as u8) {
            (*(*this_).m_Device).m_LinkFlags |= HUB_LINK_U1_OFF_FOR_LATENCY;
            return TRUE;
        }

        DPRINT1!("Device %p exit latency still too large with U1 and U2 off\n", (*this_).m_Device);
        return FALSE;
    }
    pub unsafe fn U1TimeoutChanged(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).m_TargetU1Timeout == (*(*this_).m_Device).m_U1Timeout {
            return FALSE;
        }

        (*(*this_).m_Device).m_U1Timeout = (*(*this_).m_Device).m_TargetU1Timeout;
        return TRUE;
    }
    pub unsafe fn MarkU1Disabled(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).ClearState(ChildState_U1EnabledUpstream);
    }
    pub unsafe fn MarkU1Enabled(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).SetState(ChildState_U1EnabledUpstream);
    }
    pub unsafe fn U2TimeoutChanged(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).m_TargetU2Timeout == (*(*this_).m_Device).m_U2Timeout {
            return FALSE;
        }

        (*(*this_).m_Device).m_U2Timeout = (*(*this_).m_Device).m_TargetU2Timeout;
        return TRUE;
    }
    pub unsafe fn MarkU2Disabled(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).ClearState(ChildState_U2EnabledUpstream);
    }
    pub unsafe fn MarkU2Enabled(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).SetState(ChildState_U2EnabledUpstream);
    }
    pub unsafe fn ExitLatencyMayDrop(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).m_TargetExitLatency < (*(*this_).m_Device).m_EffectiveExitLatency) as BOOLEAN;
    }
    pub unsafe fn U1Change(&mut self) -> DSM_FEATURE_CHANGE {
        let this_: *mut Self = self;
        return HubLinkChange((((*(*this_).m_Device).m_LinkFlags & HUB_LINK_TARGET_U1) != 0) as u8,
                             (*(*this_).m_Device).HasState(ChildState_U1EnabledUpstream));
    }
    pub unsafe fn U2Change(&mut self) -> DSM_FEATURE_CHANGE {
        let this_: *mut Self = self;
        return HubLinkChange(
            (((*(*this_).m_Device).m_LinkFlags & HUB_LINK_TARGET_U2) != 0) as BOOLEAN,
            (*(*this_).m_Device).HasState(ChildState_U2EnabledUpstream),
        );
    }
}
