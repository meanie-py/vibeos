use crate::usbhub3::hubioctl_cpp_h::HubCompleteFdoDescriptorRequest;
use crate::prelude::*;
use ntkrnl_sys::ddk::{IO_STACK_LOCATION, KEVENT, KeInitializeEvent, _EVENT_TYPE_NotificationEvent, PKEVENT};
use core::ffi::c_void;








































unsafe extern "system" fn HubDeviceStringFailed(Child: *mut HubChild, Index: UCHAR) {
    let Device: *const USB_DEVICE_DESCRIPTOR = core::ptr::addr_of!((*Child).m_DeviceDescriptor);
    let Billboard: *mut HubBillboardInfo = (*Child).m_Billboard;
    let mut Caps: PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR;

    if (*Device).iSerialNumber != 0 && Index == (*Device).iSerialNumber {
        (*Child).m_EnumMessageId = HUB_ENUM_SERIAL_NUMBER_FAILED;
        return;
    }

    if Index == 0 {
        (*Child).m_EnumMessageId = HUB_ENUM_LANGUAGE_IDS_FAILED;
        return;
    }

    if (*Device).iProduct != 0 && Index == (*Device).iProduct {
        (*Child).m_EnumMessageId = HUB_ENUM_PRODUCT_STRING_FAILED;
        return;
    }

    if Billboard.is_null() {
        return;
    }

    Caps = (*Billboard).Descriptor;
    if (*Caps).iAddtionalInfoURL != 0 && Index == (*Caps).iAddtionalInfoURL {
        (*Child).m_EnumMessageId = HUB_ENUM_PRODUCT_STRING_FAILED;
        return;
    }

    if (*Billboard).CurrentMode != (HUB_BILLBOARD_NO_MODE as u8)
        && (*core::ptr::addr_of!((*Caps).AlternateMode[0]).add((*Billboard).CurrentMode as usize)).iAlternateModeSetting != 0
        && Index == (*core::ptr::addr_of!((*Caps).AlternateMode[0]).add((*Billboard).CurrentMode as usize)).iAlternateModeSetting
    {
        (*Child).m_EnumMessageId = HUB_ENUM_PRODUCT_STRING_FAILED;
    }
}

unsafe extern "system" fn HubDeviceFailureExpected(
    Type: UCHAR,
    Request: UCHAR,
    Value: USHORT,
    Index: USHORT,
) -> BOOLEAN {
    if Type != (XFER_TYPE_STANDARD as UCHAR) {
        return FALSE;
    }

    if Request == (USB_REQUEST_CLEAR_FEATURE as UCHAR) && Value == (USB_FEATURE_REMOTE_WAKEUP as USHORT) {
        return TRUE;
    }

    if Request == (USB_REQUEST_SET_FEATURE as UCHAR) && Value == (USB_FEATURE_FUNCTION_SUSPEND as USHORT) && Index == 0 {
        return TRUE;
    }

    if Request != (USB_REQUEST_GET_DESCRIPTOR as UCHAR) {
        return FALSE;
    }

    return (((Value) as u32 == ((USB_STRING_DESCRIPTOR_TYPE << 8) | HUB_MSOS_STRING_INDEX))
        || ((Value >> 8) == (USB_DEVICE_QUALIFIER_DESCRIPTOR_TYPE as u16))) as BOOLEAN;
}

unsafe extern "system" fn HubDeviceTransferFailed(Child: *mut HubChild, Status: NTSTATUS) -> DsmEvent {
    let Setup: *const UCHAR = ((*Child).m_Control.Urb.SetupPacket).as_ptr() as *const UCHAR;
    let UrbStatus: USBD_STATUS = (*Child).m_Control.Urb.Hdr.Status;
    let Type: UCHAR = XFER_TYPE!(*Setup.add(0 as usize)) as UCHAR;
    let Request: UCHAR = *Setup.add(1 as usize);
    let Value: USHORT = (*Setup.add(2 as usize) as USHORT)
        | ((*Setup.add(3 as usize) as USHORT) << 8);
    let Index: USHORT = (*Setup.add(4 as usize) as USHORT)
        | ((*Setup.add(5 as usize) as USHORT) << 8);

    if HubDeviceFailureExpected(Type, Request, Value, Index) != 0 {
        DPRINT!("Device %p port %u request 0x%02x/0x%02x value 0x%04x failed 0x%lx usbd 0x%lx\n",
               Child, (*(*Child).m_Port).Number(), *Setup.add(0 as usize), Request, Value, Status, UrbStatus);
    } else {
        DPRINT1!("Device %p port %u request 0x%02x/0x%02x value 0x%04x index 0x%04x failed 0x%lx usbd 0x%lx\n",
                Child, (*(*Child).m_Port).Number() as core::ffi::c_uint, *Setup.add(0 as usize) as core::ffi::c_uint, Request as core::ffi::c_uint, Value as core::ffi::c_uint, Index as core::ffi::c_uint, Status, UrbStatus);
    }

    /* Every failed nonzero SET_CONFIGURATION reports the same codes */
    if Request == (USB_REQUEST_SET_CONFIGURATION as UCHAR) && Value != 0 {
        (*Child).m_LastNtStatus = STATUS_UNSUCCESSFUL;
        (*Child).m_LastUsbdStatus = USBD_STATUS_SET_CONFIG_FAILED;
    } else {
        (*Child).m_LastNtStatus = Status;
        (*Child).m_LastUsbdStatus = UrbStatus;
    }

    if Request == (USB_REQUEST_SET_SEL as UCHAR) && Type == (XFER_TYPE_STANDARD as UCHAR) {
        (*Child).m_EnumMessageId = HUB_ENUM_SET_SEL_FAILED;
        return if UrbStatus == USBD_STATUS_STALL_PID { DsmEvent_TransferStalled } else { DsmEvent_TransferFailed };
    }

    if Request == (USB_REQUEST_SET_FEATURE as UCHAR) && (Value == (USB_FEATURE_U1_ENABLE as USHORT) || Value == (USB_FEATURE_U2_ENABLE as USHORT)) {
        return DsmEvent_TransferFailed;
    }

    if Request == (USB_REQUEST_GET_DESCRIPTOR as UCHAR) && Type == (XFER_TYPE_STANDARD as UCHAR) {
        match (*Setup.add(3 as usize)) as u32 {
            USB_DEVICE_DESCRIPTOR_TYPE => {
                (*Child).m_EnumMessageId = HUB_ENUM_DEVICE_DESCRIPTOR_FAILED;
            }

            USB_CONFIGURATION_DESCRIPTOR_TYPE => {
                (*Child).m_EnumMessageId = HUB_ENUM_CONFIG_DESCRIPTOR_FAILED;
            }

            USB_BOS_DESCRIPTOR_TYPE => {
                (*Child).m_EnumMessageId = HUB_ENUM_BOS_FAILED;
            }

            USB_DEVICE_QUALIFIER_DESCRIPTOR_TYPE => {
                (*Child).m_EnumMessageId = HUB_ENUM_QUALIFIER_FAILED;
            }

            USB_STRING_DESCRIPTOR_TYPE => {
                HubDeviceStringFailed(Child, *Setup.add(2 as usize));
            }

            _ => {}
        }
        return DsmEvent_TransferFailed;
    }

    if Type == (XFER_TYPE_VENDOR as UCHAR) && Request == (*Child).m_MsOsVendorCode {
        match (Index) as u32 {
            HUB_MSOS_INDEX_EXT_CONFIG => {
                (*Child).m_EnumMessageId = HUB_ENUM_MSOS_EXT_CONFIG_FAILED;
            }

            HUB_MSOS_INDEX_CONTAINER_ID => {
                (*Child).m_EnumMessageId = HUB_ENUM_MSOS_CONTAINER_ID_FAILED;
            }

            HUB_MSOS20_INDEX_SET => {
                (*Child).m_EnumMessageId = HUB_ENUM_MSOS20_SET_FAILED;
            }

            HUB_MSOS20_INDEX_ALT_ENUM => {
                (*Child).m_EnumMessageId = HUB_ENUM_ALT_ENUM_FAILED;
            }

            _ => {}
        }
        return DsmEvent_TransferFailed;
    }

    return DsmEvent_TransferFailed;
}
unsafe extern "system" fn HubDeviceControlComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Child: *mut HubChild = Context as *mut HubChild;
    let Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;
    let mut Event: DsmEvent = DsmEvent_TransferDone;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    (*Child).m_Control.UsbdFlags = 0;

    if !NT_SUCCESS!(Status) {
        Event = HubDeviceTransferFailed(Child, Status);
    }

    (*Child).m_Control.Reuse();
    (*Child).Post(Event);
}
#[no_mangle]
pub unsafe extern "system" fn HubDeviceSend(Child: *mut HubChild, Buffer: PVOID, Length: ULONG, ShortTransferOk: BOOLEAN) -> BOOLEAN {
    let Status: NTSTATUS;

    Status = (*Child).m_Control.Send((*(*Child).m_Hub).m_RootHubTarget,
                                   (*Child).m_UsbDevice,
                                   Some(HubDeviceControlComplete),
                                   (Child).cast(),
                                   Buffer,
                                   Length,
                                   ShortTransferOk,
                                   (*Child).m_NeedsForwardProgress);
    if NT_SUCCESS!(Status) {
        return TRUE;
    }

    (*Child).m_Control.UsbdFlags = 0;
    DPRINT1!("Device %p transfer refused 0x%lx\n", Child, Status);
    return FALSE;
}

unsafe extern "system" fn HubDeviceTrySend(
    Child: *mut HubChild,
    RequestType: UCHAR,
    Request: UCHAR,
    Value: USHORT,
    Index: USHORT,
    Buffer: PVOID,
    Length: ULONG,
    ShortTransferOk: BOOLEAN,
) -> BOOLEAN {
    (*Child).m_Control.SetSetup(RequestType, Request, Value, Index, Length as USHORT);
    return HubDeviceSend(Child, Buffer, Length, ShortTransferOk);
}
unsafe extern "system" fn HubDeviceRequest(Child: *mut HubChild, RequestType: UCHAR, Request: UCHAR, Value: USHORT, Index: USHORT, Buffer: PVOID, Length: ULONG, ShortTransferOk: BOOLEAN) -> BOOLEAN {
    if HubDeviceTrySend(Child, RequestType, Request, Value, Index, Buffer, Length, ShortTransferOk) != 0 {
        return TRUE;
    }

    (*Child).Post(DsmEvent_TransferFailed);
    return FALSE;
}

unsafe extern "system" fn HubDeviceGetDescriptor(
    Child: *mut HubChild,
    Type: u8,
    Index: u8,
    LanguageId: u16,
    Buffer: *mut core::ffi::c_void,
    Length: u32,
) {
    HubDeviceRequest(
        Child,
        (XFER_STD_FROM_DEVICE) as UCHAR,
        (USB_REQUEST_GET_DESCRIPTOR) as UCHAR,
        (((Type as i32) << 8) | (Index as i32)) as u16,
        LanguageId,
        Buffer,
        Length,
        TRUE,
    );
}

unsafe extern "system" fn HubDeviceGetString(Child: *mut HubChild, Index: UCHAR, LanguageId: USHORT) {
    HubDeviceGetDescriptor(Child, (USB_STRING_DESCRIPTOR_TYPE as u8), Index, LanguageId, (*Child).m_ScratchBuffer.as_mut_ptr() as PVOID, MAXIMUM_USB_STRING_LENGTH);
}
unsafe extern "system" fn HubDeviceMsOsRead(Child: *mut HubChild, RequestType: UCHAR, Index: USHORT, Buffer: PVOID, Length: ULONG) {
    HubDeviceRequest(Child, RequestType, (*Child).m_MsOsVendorCode, 0, Index, Buffer, Length, TRUE);
}
unsafe extern "system" fn HubDeviceFeature(Child: *mut HubChild, Set: BOOLEAN, Feature: USHORT) {
    HubDeviceRequest(
        Child,
        (XFER_STD_TO_DEVICE) as UCHAR,
        if Set != 0 { (USB_REQUEST_SET_FEATURE as u8) } else { (USB_REQUEST_CLEAR_FEATURE as u8) },
        Feature,
        0,
        core::ptr::null_mut(),
        0,
        TRUE,
    );
}

unsafe extern "system" fn HubFreeDevicePool(Buffer: *mut PVOID) {
    if (*Buffer) == core::ptr::null_mut() {
        return;
    }

    ExFreePoolWithTag(*Buffer, HUB_TAG_DEVICE);
    *Buffer = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn HubFindPipeByHandle(Config: *mut HubConfiguration, Handle: USBD_PIPE_HANDLE) -> *mut HubPipe {
    let mut Interface: *mut HubInterface = core::ptr::null_mut();
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Index: ULONG = 0;

    if Config.is_null() {
        return core::ptr::null_mut();
    }

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
        Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;

        Index = 0;
        while Index < (*Interface).PipeCount {
            if (*core::ptr::addr_of_mut!((*Interface).Pipes).cast::<HubPipe>().add(Index as usize)).PipeHandle == Handle {
                return core::ptr::addr_of_mut!((*Interface).Pipes).cast::<HubPipe>().add(Index as usize);
            }
            Index += 1;
        }

        Entry = (*Entry).Flink;
    }

    return core::ptr::null_mut();
}

unsafe extern "system" fn HubSelPathLatency(DeviceLatency: USHORT, UpstreamLatency: USHORT, SlowestLatency: USHORT, SlowestDepth: UCHAR, Depth: LONG, Link: PUSHORT, Slowest: PBOOLEAN) -> USHORT {
    let mut Path: USHORT;

    *Link = max(DeviceLatency, UpstreamLatency);
    Path = (SlowestLatency as i32 + ((Depth - SlowestDepth as i32) * 1000 + 500) / 1000) as USHORT;

    if *Link <= Path {
        return Path;
    }

    *Slowest = TRUE;
    return *Link;
}

unsafe extern "system" fn HubFdoDescriptorComplete(Request: WDFREQUEST, Target: WDFIOTARGET, Params: PWDF_REQUEST_COMPLETION_PARAMS, Context: WDFCONTEXT) {
    let Child: *mut HubChild = Context as *mut HubChild;
    let Queue: *mut HubQueueContext = HubGetQueueContext(WdfRequestGetIoQueue(Request));
    let Size: ULONG = (*Queue).Urb.TransferBufferLength;

    UNREFERENCED_PARAMETER!(Target);

    if !NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!("Device %p descriptor read for the hub failed 0x%lx\n", Child, (*Params).IoStatus.__bindgen_anon_1.Status);
    }

    (*Child).Post(if NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) { DsmEvent_TransferDone } else { DsmEvent_TransferFailed });
    HubCompleteFdoDescriptorRequest(Child, Request, WdfRequestGetStatus(Request), Size);
}

unsafe extern "system" fn HubBootStatusComplete(Request: WDFREQUEST, Target: WDFIOTARGET, Params: PWDF_REQUEST_COMPLETION_PARAMS, Context: WDFCONTEXT) {
    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);
    UNREFERENCED_PARAMETER!(Params);

    KeSetEvent((Context as PKEVENT), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
}
#[no_mangle]
pub unsafe extern "system" fn HubReadPortStatusForBootDevice(Child: *mut HubChild, PortStatus: PULONG) -> NTSTATUS {
    let Hub: *mut HubFdo = (*Child).m_Hub;
    let Control: *mut HubControlRequest = core::ptr::addr_of_mut!((*Child).m_BootControl);
    let mut Done: KEVENT = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    PAGED_CODE!();

    *PortStatus = 0;

    if (*Control).Request == core::ptr::null_mut() {
        Status = (*Control).Create((*Child).m_Object, WdfDeviceGetIoTarget((*Hub).m_Device));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Device %p boot status request not created 0x%lx\n", Child, Status);
            return Status;
        }
    } else {
        (*Control).Reuse();
    }

    KeInitializeEvent(core::ptr::addr_of_mut!(Done), _EVENT_TYPE_NotificationEvent, FALSE);

    (*Control).SetSetup((XFER_CLASS_FROM_PORT) as UCHAR,
                        (HUB_REQUEST_GET_STATUS) as UCHAR,
                        0,
                        (*(*Child).m_Port).Number(),
                        core::mem::size_of::<ULONG>() as USHORT);

    Status = (*Control).Send((*Hub).m_RootHubTarget,
                             (*Hub).UsbDevice(),
                             Some(HubBootStatusComplete),
                             core::ptr::addr_of_mut!(Done) as PVOID,
                             PortStatus as PVOID,
                             core::mem::size_of::<ULONG>() as ULONG,
                             FALSE,
                             TRUE);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u boot status read not sent 0x%lx\n", (*(*Child).m_Port).Number() as core::ffi::c_uint, Status);
        return Status;
    }

    HubWaitForPnpEvent(core::ptr::addr_of_mut!(Done), b"boot device port status\0".as_ptr() as *const i8, (*Child).m_Object);

    Status = WdfRequestGetStatus((*Control).Request);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u boot status read failed 0x%lx\n", (*(*Child).m_Port).Number() as core::ffi::c_uint, Status);
    }

    return Status;
}

impl DeviceMachine {
    pub unsafe fn SetPdChargingPolicy(&mut self) {
        let this_: *mut Self = self;
        let Policy: USHORT = if (*(*(*this_).m_Device).m_Hub).m_MaxPortPower == XFER_LOW_POWER_PORT {
            (USB_CHARGING_POLICY_ICCLPF as u16)
        } else {
            (USB_CHARGING_POLICY_ICCHPF as u16)
        };

        HubDeviceRequest(
            (*this_).m_Device,
            (XFER_STD_TO_DEVICE) as UCHAR,
            (USB_REQUEST_SET_FEATURE) as UCHAR,
            (USB_FEATURE_CHARGING_POLICY) as USHORT,
            Policy,
            core::ptr::null_mut(),
            0,
            TRUE,
        );
    }
    pub unsafe fn ReadFirstDescriptor(&mut self) {
        let this_: *mut Self = self;
        HubDeviceGetDescriptor((*this_).m_Device, (USB_DEVICE_DESCRIPTOR_TYPE as u8), 0, 0, (*(*this_).m_Device).m_ScratchBuffer.as_mut_ptr().cast(), 0x40);
    }
    pub unsafe fn CancelTransfer(&mut self) {
        let this_: *mut Self = self;
        if WdfRequestCancelSentRequest((*(*this_).m_Device).m_Control.Request) == 0 {
            DPRINT1!("Device %p transfer not canceled, already completed\n", (*this_).m_Device);
        }
    }
    pub unsafe fn ReadDeviceDescriptor(&mut self) {
        let this_: *mut Self = self;
        HubDeviceGetDescriptor(
            (*this_).m_Device,
            (USB_DEVICE_DESCRIPTOR_TYPE as u8),
            0,
            0,
            (*(*this_).m_Device).m_ScratchBuffer.as_mut_ptr().cast(),
            core::mem::size_of::<USB_DEVICE_DESCRIPTOR>() as ULONG,
        );
    }
    pub unsafe fn SendAltEnumCommand(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if HubDeviceRequest(
            Child,
            (XFER_VENDOR_TO_DEVICE) as UCHAR,
            (*Child).m_MsOsVendorCode,
            (((*Child).m_MsOs20SetInfo.bAltEnumCode as i32) << 8) as USHORT,
            (HUB_MSOS20_INDEX_ALT_ENUM) as USHORT,
            core::ptr::null_mut(),
            0,
            TRUE,
        ) != 0
        {
            (*Child).SetState(ChildState_AltEnumCommandSent);
        }
    }
    pub unsafe fn ReadConfigDescriptorHeader(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        HubFreeDevicePool(core::ptr::addr_of_mut!((*Child).m_ConfigDescriptor) as *mut *mut core::ffi::c_void);
        (*Child).m_CompatIdInterface = core::ptr::null_mut();

        HubDeviceGetDescriptor(
            Child,
            (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8),
            0,
            0,
            (*Child).m_ScratchBuffer.as_mut_ptr() as *mut core::ffi::c_void,
            XFER_HEADER_READ,
        );
    }
    pub unsafe fn ReadFullConfigDescriptor(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Total: USHORT = (*((*Child).m_ScratchBuffer.as_mut_ptr() as PUSB_CONFIGURATION_DESCRIPTOR)).wTotalLength;

        (*Child).m_ConfigDescriptor = ExAllocatePoolWithTag(NonPagedPool,
                                                             Total as SIZE_T,
                                                             HUB_TAG_DEVICE) as PUSB_CONFIGURATION_DESCRIPTOR;
        if (*Child).m_ConfigDescriptor.is_null() {
            DPRINT1!("Device %p no memory for a %u byte configuration\n", Child, Total as core::ffi::c_uint);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceGetDescriptor(Child, (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8), 0, 0, (*Child).m_ConfigDescriptor as PVOID, Total as ULONG);
    }
    pub unsafe fn ReadBosHeader(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        HubFreeDevicePool(core::ptr::addr_of_mut!((*Child).m_Bos) as *mut PVOID);
        HubFreeBillboardInfo(Child);

        HubDeviceGetDescriptor(
            Child,
            (USB_BOS_DESCRIPTOR_TYPE as u8),
            0,
            0,
            core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as *mut core::ffi::c_void as PVOID,
            XFER_HEADER_READ,
        );
    }
    pub unsafe fn ReadBos(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Total: USHORT = (*(core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as PUSB_BOS_DESCRIPTOR)).wTotalLength;

        (*Child).m_Bos = ExAllocatePoolWithTag(NonPagedPool, Total as SIZE_T, HUB_TAG_DEVICE) as PUSB_BOS_DESCRIPTOR;
        if (*Child).m_Bos.is_null() {
            DPRINT1!("Device %p no memory for a %u byte BOS\n", Child, Total as core::ffi::c_uint);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceGetDescriptor(Child, (USB_BOS_DESCRIPTOR_TYPE as u8), 0, 0, (*Child).m_Bos as PVOID, Total as ULONG);
    }
    pub unsafe fn SendUsbFeatures(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Features: ULONG = (*Child).m_DualRoleLocalFeatures;

        if HubDeviceRequest(
            Child,
            (XFER_VENDOR_TO_DEVICE) as UCHAR,
            (*Child).m_DualRoleRequestCode,
            (Features & 0xFFFF) as USHORT,
            (Features >> 16) as USHORT,
            core::ptr::null_mut(),
            0,
            TRUE,
        ) != 0
        {
            (*Child).SetState(ChildState_DualRoleCommandSent);
        }
    }
    pub unsafe fn ReadBillboardString(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if (*Child).m_Billboard.is_null() {
            DPRINT1!("Device %p has no billboard to read the URL string of\n", Child);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceGetString(
            Child,
            (*(*(*Child).m_Billboard).Descriptor).iAddtionalInfoURL,
            0,
        );
    }
    pub unsafe fn ReadAltModeString(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Billboard: *mut HubBillboardInfo = (*Child).m_Billboard;
        let mut Index: UCHAR;

        if Billboard.is_null() || (*Billboard).CurrentMode == (HUB_BILLBOARD_NO_MODE as u8) {
            DPRINT1!("Device %p has no alternate mode string to read\n", Child);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        Index = (*core::ptr::addr_of!((*(*Billboard).Descriptor).AlternateMode[0]).add((*Billboard).CurrentMode as usize)).iAlternateModeSetting;

        (*Child).m_Control.SetSetup(
            (XFER_STD_FROM_DEVICE) as UCHAR,
            (USB_REQUEST_GET_DESCRIPTOR) as UCHAR,
            ((USB_STRING_DESCRIPTOR_TYPE << 8) | (Index as ULONG)) as USHORT,
            0,
            (MAXIMUM_USB_STRING_LENGTH) as USHORT,
        );

        if HubDeviceSend(
            Child,
            (core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as *mut UCHAR).cast(),
            MAXIMUM_USB_STRING_LENGTH,
            TRUE,
        ) == 0
        {
            (*Billboard).CurrentMode = (HUB_BILLBOARD_NO_MODE as u8);
            (*Child).Post(DsmEvent_TransferFailed);
        }
    }
    pub unsafe fn ReadMsOs20Set(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Length: USHORT = (*Child).m_MsOs20SetInfo.wLength;

        HubFreeDevicePool(core::ptr::addr_of_mut!((*Child).m_MsOs20Set));
        (*Child).m_MsOs20SetLength = 0;

        (*Child).m_MsOs20Set = ExAllocatePoolWithTag(NonPagedPool, (Length) as SIZE_T, HUB_TAG_DEVICE);
        if (*Child).m_MsOs20Set.is_null() {
            DPRINT1!("Device %p no memory for a %u byte MS OS 2.0 set\n", Child, Length as core::ffi::c_uint);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        (*Child).m_MsOsVendorCode = (*Child).m_MsOs20SetInfo.bVendorCode;
        (*Child).m_Control.UsbdFlags = UCXHUB_URB_FLAG_ALLOW_LARGE_TRANSFER;

        HubDeviceMsOsRead(Child, (XFER_VENDOR_FROM_DEVICE) as UCHAR, (HUB_MSOS20_INDEX_SET) as USHORT, (*Child).m_MsOs20Set, Length as ULONG);
    }
    pub unsafe fn ReadMsOsDescriptor(&mut self) {
        let this_: *mut Self = self;
        HubDeviceGetDescriptor(
            (*this_).m_Device,
            (USB_STRING_DESCRIPTOR_TYPE as u8),
            (HUB_MSOS_STRING_INDEX as u8),
            0,
            core::ptr::addr_of_mut!((*(*this_).m_Device).m_MsOsString) as *mut core::ffi::c_void,
            core::mem::size_of_val(&(*(*this_).m_Device).m_MsOsString) as u32,
        );
    }
    pub unsafe fn ReadSerialNumber(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;

        if (*Child).m_DeviceDescriptor.iSerialNumber == 0 {
            DPRINT!("Device %p has no serial number string\n", Child);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceGetString(Child, (*Child).m_DeviceDescriptor.iSerialNumber, (XFER_SERIAL_LANGUAGE) as USHORT);
    }
    pub unsafe fn ReadExtendedConfigHeader(&mut self) {
        let this_: *mut Self = self;
        HubFreeDevicePool(core::ptr::addr_of_mut!((*(*this_).m_Device).m_MsOsExtConfig) as *mut PVOID);

        HubDeviceMsOsRead(
            (*this_).m_Device,
            (XFER_VENDOR_FROM_DEVICE) as UCHAR,
            (HUB_MSOS_INDEX_EXT_CONFIG) as USHORT,
            ((*(*this_).m_Device).m_ScratchBuffer).as_mut_ptr() as PVOID,
            core::mem::size_of::<HubMsOsExtConfigHeader>() as ULONG,
        );
    }
    pub unsafe fn ReadExtendedConfig(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Length: ULONG = (*(core::ptr::addr_of!((*Child).m_ScratchBuffer) as *const HubMsOsExtConfigHeader)).dwLength;

        (*Child).m_MsOsExtConfig = ExAllocatePoolWithTag(NonPagedPool, (Length) as SIZE_T, HUB_TAG_DEVICE) as *mut HubMsOsExtConfig;
        if (*Child).m_MsOsExtConfig.is_null() {
            DPRINT1!("Device %p no memory for a %lu byte extended configuration\n", Child, Length);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceMsOsRead(Child, (XFER_VENDOR_FROM_DEVICE) as UCHAR, (HUB_MSOS_INDEX_EXT_CONFIG) as USHORT, (*Child).m_MsOsExtConfig as *mut core::ffi::c_void, Length);
    }
    pub unsafe fn ReadContainerIdHeader(&mut self) {
        let this_: *mut Self = self;
        HubDeviceMsOsRead(
            (*this_).m_Device,
            (XFER_VENDOR_FROM_DEVICE) as UCHAR,
            (HUB_MSOS_INDEX_CONTAINER_ID) as USHORT,
            (*(*this_).m_Device).m_ScratchBuffer.as_mut_ptr().cast(),
            core::mem::size_of::<HubMsOsHeader>() as ULONG,
        );
    }
    pub unsafe fn ReadContainerId(&mut self) {
        let this_: *mut Self = self;
        HubDeviceMsOsRead(
            (*this_).m_Device,
            (XFER_VENDOR_FROM_DEVICE) as UCHAR,
            (HUB_MSOS_INDEX_CONTAINER_ID) as USHORT,
            ((*(*this_).m_Device).m_ScratchBuffer).as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of::<HubMsOsContainerId>() as ULONG,
        );
    }
    pub unsafe fn ReadLanguageIds(&mut self) {
        let this_: *mut Self = self;
        HubFreeDevicePool(core::ptr::addr_of_mut!((*(*this_).m_Device).m_LanguageIds) as *mut PVOID);
        HubDeviceGetString((*this_).m_Device, 0, 0);
    }
    pub unsafe fn ReadProductName(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if (*Child).m_DeviceDescriptor.iProduct == 0 && (((*Child).HasHack(ChildHack_DisableSerialNumber)) != 0) {
            DPRINT!("Device %p has no product string\n", Child);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubFreeDevicePool(core::ptr::addr_of_mut!((*Child).m_ProductString) as *mut PVOID);
        HubDeviceGetString(Child, (*Child).m_DeviceDescriptor.iProduct, (*Child).m_LanguageId);
    }
    pub unsafe fn ReadQualifier(&mut self) {
        let this_: *mut Self = self;
        HubDeviceGetDescriptor(
            (*this_).m_Device,
            (USB_DEVICE_QUALIFIER_DESCRIPTOR_TYPE as u8),
            0,
            0,
            core::ptr::addr_of_mut!((*(*this_).m_Device).m_Qualifier) as *mut core::ffi::c_void,
            core::mem::size_of_val(&(*(*this_).m_Device).m_Qualifier) as u32,
        );
    }
    pub unsafe fn SetIsochDelay(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Hub: *mut HubFdo = (*Child).m_Hub;
        let Delay: USHORT = ((*Hub).m_ParentInfo.TotalTpPropagationDelay as i32)
            .wrapping_add((*Hub).m_HubDescriptor.Usb30.wHubDelay as i32)
            .wrapping_add((*Child).m_TxTpDelay as i32) as USHORT;

        HubDeviceRequest(Child, (XFER_STD_TO_DEVICE) as UCHAR, (USB_REQUEST_ISOCH_DELAY) as UCHAR, Delay, 0, core::ptr::null_mut(), 0, TRUE);
    }
    pub unsafe fn SetSel(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Hub: *mut HubFdo = (*Child).m_Hub;
        let Parent: *const HubParentInfo = core::ptr::addr_of!((*Hub).m_ParentInfo);
        let mut Depth: LONG = ((*Hub).m_Parent.HubDepth) as LONG;
        let mut DecodeLatency: ULONG = ((*Hub).m_HubDescriptor.Usb30.bHubHdrDecLat as ULONG + 5) / 10;
        let mut LinkDelay: ULONG = ((*Child).m_RxTpDelay as ULONG).wrapping_add((*Child).m_TxTpDelay as ULONG);
        let mut LinkU1: USHORT = 0;
        let mut LinkU2: USHORT = 0;
        let mut PelU1: UCHAR = 0;
        let mut PelU2: USHORT = 0;
        let mut Erdy: ULONG = 0;

        PelU1 = HubSelPathLatency((*Child).m_U1ExitLatency,
                                       (*Parent).U1ExitLatency,
                                       (*Parent).SlowestLinkU1ExitLatency,
                                       (*Parent).SlowestLinkU1Depth,
                                       Depth,
                                       core::ptr::addr_of_mut!(LinkU1),
                                       core::ptr::addr_of_mut!((*Child).m_SlowestLinkU1)) as UCHAR;

        PelU2 = HubSelPathLatency((*Child).m_U2ExitLatency,
                                       (*Parent).U2ExitLatency,
                                       (*Parent).SlowestLinkU2ExitLatency,
                                       (*Parent).SlowestLinkU2Depth,
                                       Depth,
                                       core::ptr::addr_of_mut!(LinkU2),
                                       core::ptr::addr_of_mut!((*Child).m_SlowestLinkU2));

        (*Child).m_HostU1ExitLatency = ((*Parent).HostInitiatedU1ExitLatency as ULONG)
            .wrapping_add(LinkU1 as ULONG)
            .wrapping_add(DecodeLatency) as USHORT;
        (*Child).m_HostU2ExitLatency = ((*Parent).HostInitiatedU2ExitLatency as ULONG)
            .wrapping_add(LinkU2 as ULONG)
            .wrapping_add(DecodeLatency) as USHORT;

        /* 2100 ns forwarding, 400 ns per hub each way, plus the link delays, rounded to us */
        if Depth == 0 {
            Erdy = LinkDelay;
        } else {
            Erdy = ((((Depth + 1) as ULONG).wrapping_mul(LinkDelay))
                .wrapping_add((800 * Depth) as ULONG)
                .wrapping_add(2200)) / 1000;
        }

        /* 5 us host response time */
        (*Child).m_Sel.U1Pel = PelU1;
        (*Child).m_Sel.U1Sel = (PelU1 as ULONG).wrapping_add(Erdy).wrapping_add(5) as UCHAR;
        (*Child).m_Sel.U2Pel = PelU2;
        (*Child).m_Sel.U2Sel = (PelU2 as ULONG).wrapping_add(Erdy).wrapping_add(5) as USHORT;

        HubDeviceRequest(Child,
                               (XFER_STD_TO_DEVICE) as UCHAR,
                               (USB_REQUEST_SET_SEL) as UCHAR,
                               0,
                               0,
                               core::ptr::addr_of_mut!((*Child).m_Sel) as PVOID,
                               core::mem::size_of::<HubChild__m_Sel>() as ULONG,
                               TRUE);
    }
    pub unsafe fn EnableLtm(&mut self) {
        let this_: *mut Self = self;
        HubDeviceFeature((*this_).m_Device, TRUE, (USB_FEATURE_LTM_ENABLE) as USHORT);
    }
    pub unsafe fn SetNullConfiguration(&mut self) {
        let this_: *mut Self = self;
        HubDeviceRequest((*this_).m_Device, (XFER_STD_TO_DEVICE) as UCHAR, (USB_REQUEST_SET_CONFIGURATION) as UCHAR, 0, 0, core::ptr::null_mut(), 0, FALSE);
    }
    pub unsafe fn GetDescriptorForHub(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Request: WDFREQUEST = (*Child).m_FdoRequest;
        let Queue: *mut HubQueueContext = HubGetQueueContext(WdfRequestGetIoQueue(Request));
        let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Stack) as PVOID,
            core::mem::size_of::<IO_STACK_LOCATION>(),
        );
        Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
        Stack.Parameters.DeviceIoControl.IoControlCode = IOCTL_INTERNAL_USB_SUBMIT_URB;
        Stack.Parameters.Others.Argument1 = core::ptr::addr_of_mut!((*Queue).Urb) as PVOID;
        WdfRequestWdmFormatUsingStackLocation(Request, core::ptr::addr_of_mut!(Stack));

        WdfRequestSetCompletionRoutine(Request, Some(HubFdoDescriptorComplete), Child as PVOID);

        if WdfRequestSend(Request, (*(*Child).m_Hub).m_RootHubTarget, core::ptr::null_mut()) != 0 {
            return;
        }

        DPRINT1!("Device %p descriptor read for the hub not sent 0x%lx\n", Child, WdfRequestGetStatus(Request));
        (*Child).Post(DsmEvent_TransferFailed);
        HubCompleteFdoDescriptorRequest(Child, Request, STATUS_UNSUCCESSFUL, 0);
    }
    pub unsafe fn ReadExtPropertiesHeader(&mut self) {
        let this_: *mut Self = self;
        HubDeviceMsOsRead(
            (*this_).m_Device,
            (XFER_VENDOR_FROM_INTERFACE) as UCHAR,
            (HUB_MSOS_INDEX_EXT_PROPERTIES) as USHORT,
            (*(*this_).m_Device).m_ScratchBuffer.as_mut_ptr().cast(),
            XFER_EXT_PROPERTIES_HEADER,
        );
    }
    pub unsafe fn ReadExtProperties(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Length: ULONG = *((*Child).m_ScratchBuffer.as_ptr() as *const ULONG);

        if (*Child).m_ExtProperties.is_null() {
            DPRINT1!("Device %p has no extended properties buffer\n", Child);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceMsOsRead(Child, (XFER_VENDOR_FROM_INTERFACE) as UCHAR, (HUB_MSOS_INDEX_EXT_PROPERTIES) as USHORT, (*Child).m_ExtProperties, Length);
    }
    pub unsafe fn ArmForWake(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if !(*Child).m_Pdo.is_null() {
            InterlockedOr(
                core::ptr::addr_of_mut!((*(*Child).m_Pdo).m_Flags),
                (PdoFlag_ArmedForWake) as LONG,
            );
        }

        if ((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0 {
            HubDeviceRequest(
                Child,
                (XFER_STD_TO_INTERFACE) as UCHAR,
                (USB_REQUEST_SET_FEATURE) as UCHAR,
                (USB_FEATURE_FUNCTION_SUSPEND) as USHORT,
                (XFER_FUNCTION_SUSPEND_WAKE) as USHORT,
                core::ptr::null_mut(),
                0,
                TRUE,
            );
        } else {
            HubDeviceFeature(Child, TRUE, (USB_FEATURE_REMOTE_WAKEUP) as USHORT);
        }
    }
    pub unsafe fn DisarmWake(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if !(*Child).m_Pdo.is_null() {
            InterlockedAnd(
                core::ptr::addr_of_mut!((*(*Child).m_Pdo).m_Flags) as *mut LONG,
                !(PdoFlag_ArmedForWake as LONG),
            );
        }

        if ((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0 {
            HubDeviceRequest(
                Child,
                (XFER_STD_TO_INTERFACE) as UCHAR,
                (USB_REQUEST_SET_FEATURE) as UCHAR,
                (USB_FEATURE_FUNCTION_SUSPEND) as USHORT,
                0,
                core::ptr::null_mut(),
                0,
                TRUE,
            );
        } else {
            HubDeviceFeature(Child, FALSE, (USB_FEATURE_REMOTE_WAKEUP) as USHORT);
        }
    }
    pub unsafe fn ClearEndpointHalt(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Pipe: *mut HubPipe = (*Child).m_TargetPipe;

        if Pipe.is_null() {
            DPRINT1!("Device %p clear halt on an unknown pipe\n", Child);
            (*Child).m_LastUsbdStatus = USBD_STATUS_INVALID_PIPE_HANDLE;
            (*Child).m_LastNtStatus = STATUS_INVALID_PARAMETER;
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceRequest(
            Child,
            (XFER_STD_TO_ENDPOINT) as UCHAR,
            (USB_REQUEST_CLEAR_FEATURE) as UCHAR,
            (USB_FEATURE_ENDPOINT_STALL) as USHORT,
            (*(*Pipe).Descriptor).bEndpointAddress as USHORT,
            core::ptr::null_mut(),
            0,
            FALSE,
        );
    }
    pub unsafe fn SetConfiguration(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if (*Child).m_CurrentConfig.is_null() {
            DPRINT1!("Device %p has no configuration to select\n", Child);
            (*Child).Post(DsmEvent_TransferFailed);
            return;
        }

        HubDeviceRequest(
            Child,
            (XFER_STD_TO_DEVICE) as UCHAR,
            (USB_REQUEST_SET_CONFIGURATION) as UCHAR,
            (*(*Child).m_CurrentConfig).Descriptor.bConfigurationValue as USHORT,
            0,
            core::ptr::null_mut(),
            0,
            FALSE,
        );
    }
    pub unsafe fn AlternateSettingLeft(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Config: *mut HubConfiguration = (*(*this_).m_Device).m_CurrentConfig;
        let mut Interface: *mut HubInterface = core::ptr::null_mut();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();

        if Config.is_null() {
            return FALSE;
        }

        Entry = (*Config).Interfaces.Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
            Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;
            if (*Interface).NeedsSetInterface != 0 {
                (*(*this_).m_Device).m_NextInterface = Interface;
                return TRUE;
            }
            Entry = (*Entry).Flink;
        }

        return FALSE;
    }
    pub unsafe fn SetInterface(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Interface: *mut HubInterface = (*Child).m_NextInterface;

        if Interface.is_null() {
            DPRINT!("Device %p has no alternate setting left to select\n", Child);
            (*Child).Post(DsmEvent_TransferDone);
            return;
        }

        (*Child).m_Control.SetSetup(
            XFER_STD_TO_INTERFACE as UCHAR,
            USB_REQUEST_SET_INTERFACE as UCHAR,
            (*(*Interface).Descriptor).bAlternateSetting as USHORT,
            (*(*Interface).Descriptor).bInterfaceNumber as USHORT,
            0,
        );

        (*Interface).NeedsSetInterface = FALSE;
        (*Child).m_NextInterface = core::ptr::null_mut();

        if HubDeviceSend(Child, core::ptr::null_mut(), 0, FALSE) == 0 {
            (*Child).Post(DsmEvent_TransferFailed);
        }
    }
    pub unsafe fn DisableU1(&mut self) {
        let this_: *mut Self = self;
        HubDeviceFeature((*this_).m_Device, FALSE, (USB_FEATURE_U1_ENABLE) as USHORT);
    }
    pub unsafe fn EnableU1(&mut self) {
        let this_: *mut Self = self;
        HubDeviceFeature((*this_).m_Device, TRUE, (USB_FEATURE_U1_ENABLE) as USHORT);
    }
    pub unsafe fn DisableU2(&mut self) {
        let this_: *mut Self = self;
        HubDeviceFeature((*this_).m_Device, FALSE, (USB_FEATURE_U2_ENABLE) as USHORT);
    }
    pub unsafe fn EnableU2(&mut self) {
        let this_: *mut Self = self;
        HubDeviceFeature((*this_).m_Device, TRUE, (USB_FEATURE_U2_ENABLE) as USHORT);
    }
}
