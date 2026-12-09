use crate::usbhub3::hubutil_h_h::HubClearListEntry;
use crate::prelude::*;
use ntkrnl_sys::ddk::{LIST_ENTRY, RtlNumberOfSetBits};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static HubTagRegistration: [u8; 23] = *b"hub child registration\0";
pub static HubTagPnpPower: [u8; 20] = *b"hub child pnp power\0";































































unsafe extern "system" fn HubClampTierDepth(Depth: ULONG) -> ULONG {
    return if Depth == 0 || Depth > 5 { 5 } else { Depth };
}

unsafe extern "system" fn HubAddPort(Hub: *mut HubFdo, Info: *const HubPortInfo) -> BOOLEAN {
    let mut Port: *mut HubPort = HubPort::Create(Hub, Info);

    if Port.is_null() {
        DPRINT1!("Hub %p port %u create failed\n", (*Hub).m_Device, (*Info).PortNumber as core::ffi::c_uint);
        return FALSE;
    }

    DPRINT!("Hub %p created port %u (%p), protocol 0x%x\n",
           (*Hub).m_Device, (*Info).PortNumber, Port, (*Info).Protocol);

    InsertTailList(core::ptr::addr_of_mut!((*Hub).m_Mux.Ports), core::ptr::addr_of_mut!((*Port).m_HubLink));
    (*Hub).m_Mux.PortCount += 1;
    return TRUE;
}

unsafe extern "system" fn HubTrackPortRange(PortNumber: USHORT, First: PUSHORT, Last: PUSHORT) {
    if PortNumber < *First {
        *First = PortNumber;
    }
    if PortNumber > *Last {
        *Last = PortNumber;
    }
}

unsafe extern "system" fn HubDescriptorSaysFixed(Bitmap: *const UCHAR, PortNumber: ULONG) -> BOOLEAN {
    ((((*Bitmap.add((PortNumber / 8) as usize)) as ULONG) & (1 << (PortNumber % 8))) != 0) as BOOLEAN
}

impl HubMachine {
    pub unsafe fn QueueSurpriseRemovalToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueueSurpriseRemovalToPorts();
    }
    pub unsafe fn QueueStopToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueueStopToPorts();
    }
    pub unsafe fn QueueResetToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueueResetToPorts();
    }
    pub unsafe fn QueueStartToPorts(&mut self) {
        let this_: *mut Self = self;
        InterlockedExchange(core::ptr::addr_of_mut!((*(*this_).m_Hub).m_Mux.HubResetInProgress), 0);
        (*(*this_).m_Hub).QueuePowerUpToPorts(PortEvent_HubStarted);
    }
    pub unsafe fn QueueSuspendToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueueSuspendToPorts();
    }
    pub unsafe fn QueueResumeToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToPorts(PortEvent_HubResumed);
    }
    pub unsafe fn QueueResumeInS0ToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToPorts(PortEvent_HubResumedInS0);
    }
    pub unsafe fn QueueResumeWithResetToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToPorts(PortEvent_HubResumedWithReset);
    }
    pub unsafe fn QueueFakeStatusChangeToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueueFakeStatusChangeToPorts();
    }
    pub unsafe fn QueueStatusChangeToPorts(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueueStatusChangeToPorts();
    }
    pub unsafe fn AllowHubReset(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).AllowHubReset();
    }
    pub unsafe fn QueueStopToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerDownToDevices(DsmEvent_HubStopping, HubDeviceFanOut_PowerDown);
    }
    pub unsafe fn QueueStopAfterSuspendToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerDownToDevices(DsmEvent_HubStoppingAfterSuspend, HubDeviceFanOut_StopWhileSuspended);
    }
    pub unsafe fn QueueSuspendToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerDownToDevices(DsmEvent_HubSuspending, HubDeviceFanOut_PowerDown);
    }
    pub unsafe fn QueueStartToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToDevices(DsmEvent_HubStarted);
    }
    pub unsafe fn QueueResumeToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToDevices(DsmEvent_HubResumed);
    }
    pub unsafe fn QueueResumeInS0ToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToDevices(DsmEvent_HubResumedInS0);
    }
    pub unsafe fn QueueResumeWithResetToDevices(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).QueuePowerUpToDevices(DsmEvent_HubResumedWithReset);
    }
    pub unsafe fn PortInterruptRefsReleased(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Hub).PortInterruptRefsReleased();
    }
    pub unsafe fn CreateChildPorts(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Hub).CreateChildPorts();
    }
}

impl PortMachine {
    pub unsafe fn TakePortPowerReference(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Hub).TakePortPowerReference((*this_).m_Port);
    }
    pub unsafe fn DropPortPowerReference(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Hub).DropPortPowerReference((*this_).m_Port);
    }
    pub unsafe fn DropHubResetReference(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Hub).DropHubResetReference((*this_).m_Port);
    }
    pub unsafe fn TakeInterruptReference(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Port).m_Hub).TakeInterruptReference((*this_).m_Port);
    }
    pub unsafe fn DropInterruptReference(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Hub).DropInterruptReference((*this_).m_Port)
    }
    pub unsafe fn RequestHubReset(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Port).m_Hub).RequestHubReset();
    }
    pub unsafe fn ResumeInterruptTransfer(&mut self) {
        let this_: *mut Self = self;
        let port = (*this_).m_Port;
        let hub = (*port).m_Hub;
        (*hub).ResumeInterruptTransfer(port);
    }
    pub unsafe fn HubArmedForWake(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Port).m_Hub).HasFlag(HubFlag_ArmedForWake);
    }
}

impl DeviceMachine {
    pub unsafe fn RegisterWithHub(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Device).m_Hub).RegisterDevice((*this_).m_Device);
    }
    pub unsafe fn UnregisterFromHub(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Hub).UnregisterDevice((*this_).m_Device)
    }
    pub unsafe fn ReferenceDevicePower(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Hub).ReferenceDevicePower((*this_).m_Device)
    }
    pub unsafe fn DereferenceDevicePower(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Hub).DereferenceDevicePower((*this_).m_Device)
    }
    pub unsafe fn ConfirmStopWhileSuspended(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Hub).ConfirmStopWhileSuspended((*this_).m_Device)
    }
}

impl HubFdo {
    pub unsafe fn FindPort(&mut self, PortNumber: ULONG) -> *mut HubPort {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;

        /* The list only changes in CreateChildPorts */
        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = (Entry as *mut u8).sub(core::mem::offset_of!(HubPort, m_HubLink)) as *mut HubPort;
            if ((*Port).Number()) as u32 == PortNumber {
                return Port;
            }
            Entry = (*Entry).Flink;
        }

        return core::ptr::null_mut();
    }
    pub unsafe fn InitializeMux(&mut self) {
        let this_: *mut Self = self;
        RtlZeroMemory!(core::ptr::addr_of_mut!((*this_).m_Mux) as *mut core::ffi::c_void, core::mem::size_of::<HubMux>());
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_Mux.Ports));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_Mux.Devices));
    }
    pub unsafe fn CreateChildPorts(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Info: HubPortInfo = HubPortInfo__make_0();
        let mut Count20: ULONG = if (*this_).IsRootHub() != 0 { ((*this_).m_RootHubInfo.Info.NumberOf20Ports) as _ } else { 0 };
        let mut Count30: ULONG = if (*this_).IsRootHub() != 0 { ((*this_).m_RootHubInfo.Info.NumberOf30Ports) as _ } else { 0 };
        let mut BitmapBytes: ULONG = 0;
        let mut Index: ULONG = 0;
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Buffer: PVOID = core::ptr::null_mut();
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Status: NTSTATUS = 0;

        PAGED_CODE!();

        if (*this_).IsRootHub() == 0 {
            if (*this_).m_Parent.HubSpeed == UsbSuperSpeed {
                Count30 = (*this_).m_HubDescriptor.Usb30.bNumberOfPorts as ULONG;
            } else {
                Count20 = (*this_).m_HubDescriptor.Usb20.bNumberOfPorts as ULONG;
            }
        }

        (*this_).m_First20Port = 0xFFFF;
        (*this_).m_Last20Port = 0;

        'Failed: {
            Index = 0;
            while Index < Count20 {
                RtlZeroMemory!(addr_of_mut!(Info) as PVOID, core::mem::size_of::<HubPortInfo>());
                Info.Properties = PortProperty_Removable as ULONG;
                Info.Protocol = 0x200;

                if (*this_).IsRootHub() != 0 {
                    let Root: *const ROOTHUB_20PORT_INFO = *(*this_).m_Root20Ports.add(Index as usize);

                    Info.PortNumber = (*Root).PortNumber;
                    if (*Root).Removable == TriStateFalse {
                        Info.Properties &= !(PortProperty_Removable as ULONG);
                    }
                    if (*Root).IntegratedHubImplemented == TriStateTrue {
                        Info.Properties |= PortProperty_IntegratedHub as ULONG;
                    }
                    if (*Root).ControllerUsb20HardwareLpmFlags.Flags.L1CapabilitySupported() != 0 {
                        Info.Properties |= PortProperty_Usb20LpmCapable as ULONG;
                    }
                    if (*Root).ControllerUsb20HardwareLpmFlags.Flags.BeslLpmCapabilitySupported() != 0 {
                        Info.Properties |= PortProperty_BeslCapable as ULONG;
                    }
                    Info.TotalHubDepth = HubClampTierDepth(((*Root).HubDepth) as ULONG);
                } else {
                    Info.PortNumber = (Index + 1) as USHORT;
                    if HubDescriptorSaysFixed(
                        addr_of!((*this_).m_HubDescriptor.Usb20.bRemoveAndPowerMask[0 as usize]),
                        (Info.PortNumber) as ULONG,
                    ) != 0 {
                        Info.Properties &= !(PortProperty_Removable as ULONG);
                    }
                    Info.TotalHubDepth = ((*this_).m_ParentInfo.TotalHubDepth) as _;
                }

                HubTrackPortRange(Info.PortNumber, addr_of_mut!((*this_).m_First20Port), addr_of_mut!((*this_).m_Last20Port));
                if HubAddPort(this_, addr_of_mut!(Info)) == 0 {
                    break 'Failed;
                }
                Index += 1;
            }

            (*this_).m_First30Port = 0xFFFF;
            (*this_).m_Last30Port = 0;

            Index = 0;
            while Index < Count30 {
                RtlZeroMemory!(addr_of_mut!(Info) as PVOID, core::mem::size_of::<HubPortInfo>());
                Info.Properties = PortProperty_Removable as ULONG;
                Info.Protocol = 0x300;

                if (*this_).IsRootHub() != 0 {
                    let Root: *const ROOTHUB_30PORT_INFO_EX = *(*this_).m_Root30Ports.add(Index as usize);

                    Info.PortNumber = (*Root).Info.PortNumber;
                    if (*Root).Info.Removable == TriStateFalse {
                        Info.Properties &= !(PortProperty_Removable as ULONG);
                    }
                    if (*Root).Info.DebugCapable == TriStateTrue {
                        Info.Properties |= PortProperty_DebugCapable as ULONG;
                    }
                    Info.Properties |= PortProperty_EnhancedSuperSpeed as ULONG;
                    if (*Root).Info.MinorRevision != 0 {
                        Info.SspIsochBurstCount = (*this_).m_SspIsochBurstCount;
                    }
                    Info.SublinkSpeedAttr = (*Root).Speeds;
                    Info.SublinkSpeedAttrCount = ((*Root).SpeedsCount) as _;
                    Info.TotalHubDepth = HubClampTierDepth(((*Root).Info.HubDepth) as ULONG);
                } else {
                    Info.PortNumber = (Index + 1) as USHORT;
                    if HubDescriptorSaysFixed(
                        addr_of!((*this_).m_HubDescriptor.Usb30.DeviceRemovable) as *const UCHAR,
                        (Info.PortNumber) as ULONG,
                    ) != 0 {
                        Info.Properties &= !(PortProperty_Removable as ULONG);
                    }
                    if (*this_).m_Parent.IsEnhancedSuperSpeed != 0 {
                        Info.Properties |= PortProperty_EnhancedSuperSpeed as ULONG;
                        Info.SspIsochBurstCount = (*this_).m_SspIsochBurstCount;
                    }
                    Info.SublinkSpeedAttr = (*this_).m_ParentInfo.SublinkSpeedAttr;
                    Info.SublinkSpeedAttrCount = (*this_).m_ParentInfo.SublinkSpeedAttrCount;
                    Info.TotalHubDepth = ((*this_).m_ParentInfo.TotalHubDepth) as _;
                }

                HubTrackPortRange(Info.PortNumber, addr_of_mut!((*this_).m_First30Port), addr_of_mut!((*this_).m_Last30Port));
                if HubAddPort(this_, addr_of_mut!(Info)) == 0 {
                    break 'Failed;
                }
                Index += 1;
            }

            (*this_).m_PortCount = max(((*this_).m_Last20Port) as _, ((*this_).m_Last30Port) as _);
            if (*this_).m_PortCount == 0 {
                DPRINT1!("Hub %p reports no ports\n", (*this_).m_Device);
            }
            NT_ASSERT!((*this_).m_PortCount != 0);

            /* External hubs read the whole interrupt packet into the bitmap; only the allocation is ULONG aligned */
            BitmapBytes = max(2, (*this_).m_PortCount / 8 + 1);
            BitmapBytes = max(BitmapBytes, (*this_).m_InterruptMaxPacket as ULONG);

            WDF_OBJECT_ATTRIBUTES_INIT(addr_of_mut!(Attributes));
            Attributes.ParentObject = ((*this_).m_Device).cast();

            Status = WdfMemoryCreate(
                addr_of_mut!(Attributes),
                NonPagedPool,
                HUB_TAG_HUB,
                ALIGN_UP_BY((BitmapBytes) as _, (core::mem::size_of::<ULONG>() as ULONG) as _),
                addr_of_mut!((*this_).m_Interrupt.BitmapMemory),
                addr_of_mut!(Buffer),
            );
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Hub %p change bitmap allocation failed 0x%lx\n", (*this_).m_Device, Status);
                break 'Failed;
            }

            (*this_).m_Interrupt.BitmapBuffer = Buffer as PUCHAR;
            (*this_).m_Interrupt.BitmapMaxBytes = BitmapBytes;

            DPRINT!("Hub %p has %lu ports, bitmap %lu bytes\n", (*this_).m_Device, (*this_).m_PortCount, BitmapBytes);

            (*this_).SetFlag(HubFlag_Configured);
            return TRUE;
        }

        while IsListEmpty(addr_of_mut!((*this_).m_Mux.Ports)) == 0 {
            Entry = RemoveHeadList(addr_of_mut!((*this_).m_Mux.Ports));
            (*this_).m_Mux.PortCount -= 1;
            WdfObjectDelete((*CONTAINING_RECORD!(Entry, HubPort, m_HubLink)).m_Object);
        }

        return FALSE;
    }
    pub unsafe fn QueuePowerUpToPorts(&mut self, Event: PortEvent) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;

        {
            let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            (*this_).m_Mux.FailDeviceRegistration = FALSE;
            (*this_).m_Mux.FailInterruptAcquire = FALSE;
        }

        if (*this_).m_Mux.PortCount == 0 {
            (*this_).Post(HubEvent_PortsAcquired);
            return;
        }

        (*this_).m_Mux.OutstandingPnpOperations = ((*this_).m_Mux.PortCount) as i32;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            (*Port).SetMuxFlag(PortMuxFlag_PnpOperationPending);
            (*Port).Post(Event);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn QueueStopToPorts(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;
        let mut NothingToWaitFor: BOOLEAN;

        if (*this_).m_Mux.PortCount == 0 {
            (*this_).Post(HubEvent_PortsReleased);
            return;
        }

        (*this_).m_Mux.OutstandingPnpOperations = (*this_).m_Mux.PortPowerReferences;
        NothingToWaitFor = ((*this_).m_Mux.OutstandingPnpOperations == 0) as BOOLEAN;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            if (*Port).HasMuxFlag(PortMuxFlag_PowerReference) != 0 {
                (*Port).SetMuxFlag(PortMuxFlag_PnpOperationPending);
            }
            (*Port).Post(PortEvent_HubStopping);
            Entry = (*Entry).Flink;
        }

        if NothingToWaitFor != 0 {
            (*this_).Post(HubEvent_PortsReleased);
        }
    }
    pub unsafe fn QueueSuspendToPorts(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;

        if (*this_).m_Mux.PortCount == 0 {
            (*this_).Post(HubEvent_PortsReleased);
            return;
        }

        (*this_).m_Mux.OutstandingPnpOperations = ((*this_).m_Mux.PortCount) as i32;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = (Entry as *mut u8).sub(core::mem::offset_of!(HubPort, m_HubLink)) as *mut HubPort;
            (*Port).SetMuxFlag(PortMuxFlag_PnpOperationPending);
            (*Port).Post(PortEvent_HubSuspending);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn QueueSurpriseRemovalToPorts(&mut self) {
        let this_: *mut Self = self;
        (*this_).PostToAllPorts(PortEvent_HubRemoved);

        let Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));
        (*this_).m_Mux.FailDeviceRegistration = TRUE;
    }
    pub unsafe fn QueueResetToPorts(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;

        if (*this_).m_Mux.PortCount == 0 {
            DPRINT1!("Hub %p reset fan out with no ports will not finish\n", (*this_).m_Device);
        }

        InterlockedExchange(core::ptr::addr_of_mut!((*this_).m_Mux.HubResetInProgress), 1);
        (*this_).m_Mux.OutstandingResetOperations = ((*this_).m_Mux.PortCount) as i32;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            (*Port).SetMuxFlag(PortMuxFlag_ResetPending);
            (*Port).Post(PortEvent_HubResetting);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn QueueStatusChangeToPorts(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;
        let mut Expected: LONG;
        let mut Sent: LONG = 0;

        Expected = RtlNumberOfSetBits(core::ptr::addr_of_mut!((*this_).m_Interrupt.Bitmap)) as LONG;
        if Expected == 0 {
            (*this_).m_Interrupt.LastInterruptWasEmpty = TRUE;
            (*this_).Post(HubEvent_PortsEnableInterrupt);
            return;
        }

        (*this_).m_Mux.OutstandingPortChanges = Expected;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            if ((*Port).Number() as ULONG) >= (*this_).m_Interrupt.Bitmap.SizeOfBitMap
                // C's logical `!`: bitwise `!` on the BOOLEAN was nonzero for 0 AND 1, so
                // every port was skipped and no status change was ever delivered.
                || RtlCheckBit(
                    core::ptr::addr_of_mut!((*this_).m_Interrupt.Bitmap),
                    (*Port).Number() as ULONG,
                ) == 0
            {
                Entry = (*Entry).Flink;
                continue;
            }

            (*Port).SetMuxFlag(PortMuxFlag_PortChangePending);
            (*Port).Post(PortEvent_StatusChanged);
            Sent += 1;
            Entry = (*Entry).Flink;
        }

        if Sent < Expected
            && InterlockedExchangeAdd(
                core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPortChanges),
                -(Expected - Sent),
            ) == Expected - Sent
        {
            (*this_).Post(HubEvent_PortsEnableInterrupt);
        }
    }
    pub unsafe fn QueueFakeStatusChangeToPorts(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Port: *mut HubPort;

        if (*this_).m_Mux.PortCount == 0 {
            DPRINT1!("Hub %p status recheck with no ports will not finish\n", (*this_).m_Device);
        }

        (*this_).m_Mux.OutstandingPortChanges = ((*this_).m_Mux.PortCount) as i32;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            (*Port).SetMuxFlag(PortMuxFlag_PortChangePending);
            (*Port).Post(PortEvent_StatusChanged);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn QueuePowerDownToDevices(&mut self, Event: DsmEvent, FanOut: HubDeviceFanOut) {
        let this_: *mut Self = self;
        let mut FanOutList: LIST_ENTRY = core::mem::zeroed();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Child: *mut HubChild = core::ptr::null_mut();
        let mut Counted: LONG = 0;
        let mut Any: BOOLEAN;

        InitializeListHead(core::ptr::addr_of_mut!(FanOutList));

        {
            let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            (*this_).m_Mux.FailDeviceRegistration = TRUE;

            Entry = (*this_).m_Mux.Devices.Flink;
            while Entry != (core::ptr::addr_of_mut!((*this_).m_Mux.Devices) as PLIST_ENTRY) {
                Child = CONTAINING_RECORD!(Entry, HubChild, m_HubLink);

                if FanOut == HubDeviceFanOut_StopWhileSuspended
                    || ((*Child).m_MuxFlags & (ChildMuxFlag_PowerReference as ULONG)) != 0
                {
                    (*Child).m_MuxFlags |= (ChildMuxFlag_PnpOperationPending as ULONG);
                    Counted += 1;
                }

                WdfObjectReferenceWithTag((*Child).m_Object, HubTagPnpPower.as_ptr() as PVOID);
                InsertTailList(
                    core::ptr::addr_of_mut!(FanOutList),
                    core::ptr::addr_of_mut!((*Child).m_FanOutLink),
                );

                Entry = (*Entry).Flink;
            }

            (*this_).m_Mux.OutstandingPnpOperations = Counted;
            (*this_).m_Mux.DeviceFanOut = if Counted != 0 {
                FanOut
            } else {
                HubDeviceFanOut_None
            };
        }

        Any = (IsListEmpty(core::ptr::addr_of_mut!(FanOutList)) == 0) as BOOLEAN;

        while IsListEmpty(core::ptr::addr_of_mut!(FanOutList)) == 0 {
            Entry = RemoveHeadList(core::ptr::addr_of_mut!(FanOutList));
            HubClearListEntry(Entry);
            Child = CONTAINING_RECORD!(Entry, HubChild, m_FanOutLink);

            (*Child).Post(Event);
            WdfObjectDereferenceWithTag((*Child).m_Object, HubTagPnpPower.as_ptr() as PVOID);
        }

        if Any == 0 || Counted == 0 {
            (*this_).Post(if FanOut == HubDeviceFanOut_StopWhileSuspended {
                HubEvent_DevicesStoppedAfterSuspend
            } else {
                HubEvent_DevicesReleased
            });
        }
    }
    pub unsafe fn QueuePowerUpToDevices(&mut self, Event: DsmEvent) {
        let this_: *mut Self = self;
        let mut FanOutList: LIST_ENTRY = core::mem::zeroed();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Child: *mut HubChild = core::ptr::null_mut();
        let mut Counted: LONG = 0;

        InitializeListHead(core::ptr::addr_of_mut!(FanOutList));

        {
            let Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            Entry = (*this_).m_Mux.Devices.Flink;
            while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Devices) {
                'body: {
                    Child = CONTAINING_RECORD!(Entry, HubChild, m_HubLink);
                    if ((*Child).m_MuxFlags & (ChildMuxFlag_Stopped as ULONG)) == 0 { // C logical `!`
                        break 'body;
                    }

                    (*Child).m_MuxFlags &= !(ChildMuxFlag_Stopped as ULONG);
                    (*Child).m_MuxFlags |= ChildMuxFlag_PnpOperationPending as ULONG;
                    WdfObjectReferenceWithTag((*Child).m_Object, HubTagPnpPower.as_ptr() as PVOID);
                    InsertTailList(
                        core::ptr::addr_of_mut!(FanOutList),
                        core::ptr::addr_of_mut!((*Child).m_FanOutLink),
                    );
                    Counted += 1;
                }
                Entry = (*Entry).Flink;
            }

            (*this_).m_Mux.OutstandingPnpOperations = Counted;
            (*this_).m_Mux.DeviceFanOut = if Counted != 0 {
                HubDeviceFanOut_PowerUp
            } else {
                HubDeviceFanOut_None
            };
        }

        if Counted == 0 {
            (*this_).Post(HubEvent_DevicesAcquired);
            return;
        }

        while IsListEmpty(core::ptr::addr_of_mut!(FanOutList)) == 0 {
            Entry = RemoveHeadList(core::ptr::addr_of_mut!(FanOutList));
            HubClearListEntry(Entry);
            Child = CONTAINING_RECORD!(Entry, HubChild, m_FanOutLink);

            (*Child).Post(Event);
            WdfObjectDereferenceWithTag((*Child).m_Object, HubTagPnpPower.as_ptr() as PVOID);
        }
    }
    pub unsafe fn AllowHubReset(&mut self) {
        let this_: *mut Self = self;
        let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));
        (*this_).m_Mux.HubResetEnabled = TRUE;
    }
    pub unsafe fn RequestHubReset(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Queue: BOOLEAN;

        {
            let Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            Queue = (*this_).m_Mux.HubResetEnabled;
            (*this_).m_Mux.HubResetEnabled = FALSE;
        }

        if Queue != 0 {
            (*this_).Post(HubEvent_ResetRequested);
        }

        return Queue;
    }
    pub unsafe fn PortInterruptRefsReleased(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));
        let mut Released: BOOLEAN = ((*this_).m_Mux.InterruptReferences == 0) as BOOLEAN;

        if !(Released != 0) {
            (*this_).m_Mux.InterruptReleasePending = TRUE;
        }

        (*this_).m_Mux.FailInterruptAcquire = TRUE;
        return Released;
    }
    pub unsafe fn TakeInterruptReference(&mut self, Port: *mut HubPort) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

        if (*this_).m_Mux.FailInterruptAcquire != 0 {
            return FALSE;
        }

        (*Port).SetMuxFlag(PortMuxFlag_InterruptReference);
        (*this_).m_Mux.InterruptReferences += 1;
        return TRUE;
    }
    pub unsafe fn DropInterruptReference(&mut self, Port: *mut HubPort) {
        let this_: *mut Self = self;
        let mut Released: BOOLEAN = FALSE;

        {
            let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            if (((*Port).HasMuxFlag(PortMuxFlag_InterruptReference)) == 0) {
                DPRINT1!("Port %u dropped an interrupt reference it did not hold\n", (*Port).Number() as core::ffi::c_uint);
            }
            NT_ASSERT!((*Port).HasMuxFlag(PortMuxFlag_InterruptReference));
            (*Port).ClearMuxFlag(PortMuxFlag_InterruptReference);

            if (*this_).m_Mux.InterruptReferences == 0 {
                DPRINT1!("Hub %p interrupt references released too many times\n", (*this_).m_Device);
            }
            NT_ASSERT!((*this_).m_Mux.InterruptReferences != 0);
            if (*this_).m_Mux.InterruptReferences != 0 {
                (*this_).m_Mux.InterruptReferences -= 1;
            }

            if (*this_).m_Mux.InterruptReferences == 0 && (*this_).m_Mux.InterruptReleasePending != 0 {
                (*this_).m_Mux.InterruptReleasePending = FALSE;
                Released = TRUE;
            }
            let _ = &mut Guard;
        }

        if Released != 0 {
            (*this_).Post(HubEvent_PortsInterruptReleased);
        }
    }
    pub unsafe fn TakePortPowerReference(&mut self, Port: *mut HubPort) {
        let this_: *mut Self = self;
        (*Port).ClearMuxFlag(PortMuxFlag_PnpOperationPending);
        (*Port).SetMuxFlag(PortMuxFlag_PowerReference);
        InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Mux.PortPowerReferences));

        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPnpOperations)) == 0 {
            (*this_).Post(HubEvent_PortsAcquired);
        }
    }
    pub unsafe fn DropPortPowerReference(&mut self, Port: *mut HubPort) {
        let this_: *mut Self = self;
        (*Port).ClearMuxFlag(PortMuxFlag_PnpOperationPending);
        (*Port).ClearMuxFlag(PortMuxFlag_PowerReference);
        InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.PortPowerReferences));

        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPnpOperations)) == 0 {
            (*this_).Post(HubEvent_PortsReleased);
        }

        /* Taken when a root port answered with an operation still pending */
        if (*Port).HasFlag(PortFlag_PendingHubPowerReference) != 0 {
            WdfDeviceResumeIdle((*this_).m_Device);
            (*Port).ClearFlag(PortFlag_PendingHubPowerReference);
        }
    }
    pub unsafe fn DropHubResetReference(&mut self, Port: *mut HubPort) {
        let this_: *mut Self = self;
        (*Port).ClearMuxFlag(PortMuxFlag_ResetPending);

        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingResetOperations)) == 0 {
            (*this_).Post(HubEvent_PortsResetReleased);
        }
    }
    pub unsafe fn ResumeInterruptTransfer(&mut self, Port: *mut HubPort) {
        let this_: *mut Self = self;
        (*Port).ClearMuxFlag(PortMuxFlag_PortChangePending);

        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPortChanges)) == 0 {
            (*this_).Post(HubEvent_PortsEnableInterrupt);
        }
    }
    pub unsafe fn RegisterDevice(&mut self, Child: *mut HubChild) -> BOOLEAN {
        let this_: *mut Self = self;
        {
            let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            if (((*this_).m_Mux.FailDeviceRegistration) != 0) {
                DPRINT!("Hub %p refused device %p, hub is going down\n", (*this_).m_Device, Child);
                return FALSE;
            }

            (*Child).m_MuxFlags |= (ChildMuxFlag_PowerReference) as ULONG;
            (*this_).m_Mux.DevicePowerReferences += 1;
            InsertTailList(core::ptr::addr_of_mut!((*this_).m_Mux.Devices), core::ptr::addr_of_mut!((*Child).m_HubLink));
        }

        WdfObjectReferenceWithTag((*Child).m_Object, HubTagRegistration.as_ptr() as PVOID);
        return TRUE;
    }
    pub unsafe fn UnregisterDevice(&mut self, Child: *mut HubChild) {
        let this_: *mut Self = self;
        let mut Completed: BOOLEAN = FALSE;

        (*Child).ClearState(ChildState_ActivityIdSet);

        {
            let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            if (*Child).m_MuxFlags & (ChildMuxFlag_PowerReference as ULONG) != 0 {
                (*this_).m_Mux.DevicePowerReferences -= 1;
                (*Child).m_MuxFlags &= !(ChildMuxFlag_PowerReference as ULONG);
            }

            if (*Child).m_MuxFlags & (ChildMuxFlag_PnpOperationPending as ULONG) != 0 {
                (*Child).m_MuxFlags &= !(ChildMuxFlag_PnpOperationPending as ULONG);
                if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPnpOperations)) == 0 {
                    Completed = TRUE;
                }
            }

            RemoveEntryList(core::ptr::addr_of_mut!((*Child).m_HubLink));
            HubClearListEntry(core::ptr::addr_of_mut!((*Child).m_HubLink));
        }

        WdfObjectDereferenceWithTag((*Child).m_Object, core::ptr::addr_of!(HubTagRegistration) as PVOID);

        if Completed != 0 {
            (*this_).FinishDeviceFanOut();
        }
    }
    pub unsafe fn ReferenceDevicePower(&mut self, Child: *mut HubChild) {
        let this_: *mut Self = self;
        let mut Completed: BOOLEAN;

        {
            let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            (*Child).m_MuxFlags &= !((ChildMuxFlag_PnpOperationPending as ULONG) | (ChildMuxFlag_Stopped as ULONG));
            (*Child).m_MuxFlags |= ChildMuxFlag_PowerReference as ULONG;
            (*this_).m_Mux.DevicePowerReferences += 1;
            Completed = (InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPnpOperations)) == 0) as BOOLEAN;
        }

        if Completed != 0 {
            (*this_).FinishDeviceFanOut();
        }
    }
    pub unsafe fn DereferenceDevicePower(&mut self, Child: *mut HubChild) {
        let this_: *mut Self = self;
        let mut Completed: BOOLEAN;

        {
            let Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            (*Child).m_MuxFlags &= !((ChildMuxFlag_PnpOperationPending as ULONG) | (ChildMuxFlag_PowerReference as ULONG));
            (*Child).m_MuxFlags |= ChildMuxFlag_Stopped as ULONG;
            (*this_).m_Mux.DevicePowerReferences -= 1;
            Completed = ((InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPnpOperations)) == 0) as BOOLEAN);
        }

        if Completed != 0 {
            (*this_).FinishDeviceFanOut();
        }
    }
    pub unsafe fn ConfirmStopWhileSuspended(&mut self, Child: *mut HubChild) {
        let this_: *mut Self = self;
        let Completed: BOOLEAN;

        {
            let Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

            (*Child).m_MuxFlags &= !(ChildMuxFlag_PnpOperationPending as ULONG);
            (*Child).m_MuxFlags |= ChildMuxFlag_Stopped as ULONG;
            Completed = (InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Mux.OutstandingPnpOperations)) == 0) as BOOLEAN;
        }

        if Completed != 0 {
            (*this_).FinishDeviceFanOut();
        }
    }
    pub unsafe fn MarkDevicesProgrammingLost(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;

        let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_Mux.Lock));

        Entry = (*this_).m_Mux.Devices.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Devices) {
            (*CONTAINING_RECORD!(Entry, HubChild, m_HubLink)).SetState(ChildState_ReprogrammingPending);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn PostToAllPorts(&mut self, Event: PortEvent) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;

        Entry = (*this_).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_Mux.Ports) {
            // CONTAINING_RECORD(Entry, HubPort, m_HubLink)->Post(Event);
            (*((Entry as *mut u8).sub(core::mem::offset_of!(HubPort, m_HubLink)) as *mut HubPort))
                .Post(Event);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn FinishDeviceFanOut(&mut self) {
        let this_: *mut Self = self;
        let FanOut: HubDeviceFanOut = (*this_).m_Mux.DeviceFanOut;

        (*this_).m_Mux.DeviceFanOut = HubDeviceFanOut_None;

        match FanOut {
            HubDeviceFanOut_PowerUp => {
                (*this_).Post(HubEvent_DevicesAcquired);
            }
            HubDeviceFanOut_PowerDown => {
                (*this_).Post(HubEvent_DevicesReleased);
            }
            HubDeviceFanOut_StopWhileSuspended => {
                (*this_).Post(HubEvent_DevicesStoppedAfterSuspend);
            }
            _ => {
                DPRINT1!("Hub %p device fan out ended with none running\n", (*this_).m_Device);
                NT_ASSERT!(FALSE);
            }
        }
    }
}
