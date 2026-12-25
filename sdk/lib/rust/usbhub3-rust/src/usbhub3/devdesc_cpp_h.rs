use crate::usbhub3::hubregistry_cpp_h::HubQueryLocalDualRoleFeatures;
use crate::prelude::*;
use core::ffi::c_void;
























#[no_mangle]
pub unsafe extern "system" fn HubDeviceDescContext(Child: *mut HubChild, Context: *mut HubDescContext) {
    HubDescInitDeviceContext(Context,
                             (*Child).m_DeviceDescriptor.bcdUSB,
                             (*Child).Speed(),
                             (*Child).HasHack(ChildHack_UseWin8DescriptorValidation),
                             (*(*Child).m_Port).m_Info.SspIsochBurstCount,
                             ((*Child).m_ValidationBits).as_mut_ptr());

    /* Only names the device in the validator's debug prints */
    (*Context).LogContext = Child as PVOID;
}

unsafe extern "system" fn HubSetSqmFlag(Child: *mut HubChild, Flag: ChildSqm) {
    InterlockedOr(core::ptr::addr_of_mut!((*Child).m_SqmFlags), Flag as LONG);
}

unsafe extern "system" fn HubIsCompositeLayout(
    Device: *const USB_DEVICE_DESCRIPTOR,
    Config: *const USB_CONFIGURATION_DESCRIPTOR,
) -> BOOLEAN {
    if (*Device).bNumConfigurations != 1 || (*Config).bNumInterfaces <= 1 {
        return FALSE;
    }

    if (*Device).bDeviceClass == 0 {
        return TRUE;
    }

    return (((*Device).bDeviceClass == (DESC_CLASS_MISCELLANEOUS as u8))
        && ((*Device).bDeviceSubClass == (DESC_SUBCLASS_COMMON as u8))
        && ((*Device).bDeviceProtocol == (DESC_PROTOCOL_IAD as u8))) as BOOLEAN;
}
unsafe extern "system" fn HubPickCompatIdInterface(Child: *mut HubChild, Config: PUSB_CONFIGURATION_DESCRIPTOR) {
    let mut Interface: PUSB_INTERFACE_DESCRIPTOR;
    let mut Uas: PUSB_INTERFACE_DESCRIPTOR;
    let Speed: USB_DEVICE_SPEED = (*Child).Speed();
    let mut FastEnough: BOOLEAN;

    Interface = HubDescFindInterface(Config, (Config).cast(), -1, -1, -1, -1, -1, core::ptr::null_mut());
    (*Child).m_CompatIdInterface = Interface;
    if Interface.is_null() {
        return;
    }

    if (*Interface).bInterfaceClass == (USB_DEVICE_CLASS_HUB as u8) {
        (*Child).SetProperty(ChildProperty_IsHub);
        (*Child).SetState(ChildState_PrefixedSerial);
        return;
    }

    /* QUIRK: only UsbSuperSpeed qualifies, not a SuperSpeedPlus speed value */
    FastEnough = ((Speed == UsbSuperSpeed && (*(*Child).m_Hub).m_StreamsSupported != 0) || Speed == UsbHighSpeed) as BOOLEAN;

    if (*Child).HasProperty(ChildProperty_IsComposite) != 0 ||
        (*Child).m_DeviceDescriptor.bcdUSB <= 0x0200 ||
        (*Child).HasHack(ChildHack_DisableUasp) != 0 ||
        FastEnough == 0
    {
        return;
    }

    Uas = HubDescFindInterface(Config,
                               (Config).cast(),
                               ((*Interface).bInterfaceNumber) as LONG,
                               -1,
                               (USB_DEVICE_CLASS_STORAGE) as LONG,
                               (DESC_SUBCLASS_SCSI) as LONG,
                               (DESC_PROTOCOL_UAS) as LONG,
                               core::ptr::null_mut());
    if !Uas.is_null() {
        (*Child).SetState(ChildState_PrefixedSerial);
        (*Child).m_CompatIdInterface = Uas;
    }
}

unsafe extern "system" fn HubBillboardModeCount(Caps: PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR) -> UCHAR {
    let First: ULONG = FIELD_OFFSET!(USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR, AlternateMode) as ULONG;
    let mut Room: ULONG;

    if ((*Caps).bLength as ULONG) <= First {
        return 0;
    }

    Room = ((*Caps).bLength as ULONG - First)
        / (core::mem::size_of::<_USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR__bindgen_ty_2>() as ULONG);
    return min(Room, (*Caps).bNumberOfAlternateModes as ULONG) as UCHAR;
}
#[no_mangle]
pub unsafe extern "system" fn HubFreeBillboardInfo(Child: *mut HubChild) {
    let Billboard: *mut HubBillboardInfo = (*Child).m_Billboard;

    if Billboard.is_null() {
        return;
    }

    if !(*Billboard).Descriptor.is_null() {
        ExFreePoolWithTag((*Billboard).Descriptor as _, HUB_TAG_HUB);
    }

    ExFreePoolWithTag(Billboard as _, HUB_TAG_HUB);
    (*Child).m_Billboard = core::ptr::null_mut();
}
unsafe extern "system" fn HubKeepBillboardData(Child: *mut HubChild, Caps: PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR) {
    let mut Billboard: *mut HubBillboardInfo;
    let mut Size: ULONG;

    HubFreeBillboardInfo(Child);

    Billboard = ExAllocatePoolZero(NonPagedPool, (core::mem::size_of::<HubBillboardInfo>()) as _, HUB_TAG_HUB) as *mut HubBillboardInfo;
    if Billboard.is_null() {
        DPRINT1!("Device %p no memory for the billboard record\n", Child);
        return;
    }

    (*Billboard).CurrentMode = (HUB_BILLBOARD_NO_MODE as u8);

    /* Readers walk every mode the descriptor claims, which may run past bLength */
    Size = core::mem::offset_of!(USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR, AlternateMode) as ULONG
        + (*Caps).bNumberOfAlternateModes as ULONG
            * core::mem::size_of::<_USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR__bindgen_ty_2>() as ULONG;
    Size = max(Size, (*Caps).bLength as ULONG);

    (*Billboard).Descriptor = ExAllocatePoolZero(NonPagedPool,
                                                    (Size) as _,
                                                    HUB_TAG_HUB) as PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR;
    if (*Billboard).Descriptor.is_null() {
        DPRINT1!("Device %p no memory for a %lu byte billboard copy\n", Child, Size);
        ExFreePoolWithTag(Billboard as PVOID, HUB_TAG_HUB);
        return;
    }

    RtlCopyMemory!((*Billboard).Descriptor as PVOID, Caps as PVOID, (*Caps).bLength as SIZE_T);
    (*Child).m_Billboard = Billboard;
}

unsafe extern "system" fn HubCacheSublinkSpeeds(
    Child: *mut HubChild,
    Caps: PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR,
) -> BOOLEAN {
    let First: ULONG = core::mem::offset_of!(USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR, bmSublinkSpeedAttr) as ULONG;
    let mut Count: ULONG = (*Caps).bmAttributes.SublinkSpeedAttrCount() as ULONG + 1;
    let Room: ULONG = if (*Caps).bLength as ULONG > First {
        ((*Caps).bLength as ULONG - First)
            / core::mem::size_of::<_USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED>() as ULONG
    } else {
        0
    };
    let mut Size: ULONG;

    Count = min(Count, Room);
    if Count == 0 {
        return TRUE;
    }

    Size = Count * core::mem::size_of::<_USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED>() as ULONG;
    (*Child).m_SublinkSpeedAttr = ExAllocatePoolWithTag(
        NonPagedPool,
        Size as SIZE_T,
        HUB_TAG_DEVICE,
    ) as PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED;
    if (*Child).m_SublinkSpeedAttr.is_null() {
        DPRINT1!("Device %p no memory for %lu sublink speeds\n", Child, Count);
        return FALSE;
    }

    RtlCopyMemory!(
        (*Child).m_SublinkSpeedAttr as *mut core::ffi::c_void,
        (*Caps).bmSublinkSpeedAttr.as_ptr() as *const core::ffi::c_void,
        Size as SIZE_T,
    );
    (*Child).m_SublinkSpeedAttrCount = Count;
    return TRUE;
}
unsafe extern "system" fn HubPublishDualRolePartner(
    Port: *mut HubPort,
    Attached: BOOLEAN,
    Features: ULONG,
) {
    // DPRINT("Port %p dual role partner %u features 0x%lx\n", Port, Attached, Features);
}

unsafe extern "system" fn HubCacheDualRole(Child: *mut HubChild, Features: *const HubPlatformFeatures) {
    (*Child).SetProperty(ChildProperty_DualRole);
    (*Child).m_DualRoleRequestCode = (*Features).VendorCommand;
    HubQueryLocalDualRoleFeatures(core::ptr::addr_of_mut!((*Child).m_DualRoleLocalFeatures));
    (*Child).m_DualRolePartnerFeatures = (*Features).Features;
    HubPublishDualRolePartner((*Child).m_Port, TRUE, (*Child).m_DualRolePartnerFeatures);
}
unsafe extern "system" fn HubCacheMsOs20SetInfoFromBos(Child: *mut HubChild, SetInfo: *const HubMsOs20SetInfo) {
    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Child).m_MsOs20SetInfo) as *mut _,
        SetInfo as *const _,
        core::mem::size_of::<HubMsOs20SetInfo>(),
    );
    (*Child).m_MsOs20.Flags |= HUB_MSOS20_SET_INFO;

    if (*Child).m_MsOs20SetInfo.bAltEnumCode != 0 && (*Child).m_AltEnumCached == 0 {
        (*Child).m_MsOsVendorCode = (*Child).m_MsOs20SetInfo.bVendorCode;
        (*Child).m_MsOs20.Flags |= HUB_MSOS20_ALT_ENUM;
    }
}

unsafe extern "system" fn HubBosSpanFits(Start: *const core::ffi::c_void, Length: ULONG, End: *const UCHAR) -> BOOLEAN {
    (((Start as *const UCHAR).add(Length as usize) as *const UCHAR) <= End) as BOOLEAN
}
unsafe extern "system" fn HubDropCapsPastEnd(Info: *mut HubBosInfo, End: *const UCHAR) {
    if !(*Info).SuperSpeedPlus.is_null()
        && HubBosSpanFits(
            (*Info).SuperSpeedPlus as _,
            max(
                ((*(*Info).SuperSpeedPlus).bLength as ULONG),
                (core::mem::offset_of!(USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR, bmSublinkSpeedAttr) as ULONG),
            ),
            End,
        ) == 0
    {
        DPRINT1!("SuperSpeedPlus capability runs past the BOS, ignored\n");
        (*Info).SuperSpeedPlus = core::ptr::null_mut();
    }

    if !(*Info).Billboard.is_null()
        && HubBosSpanFits(
            (*Info).Billboard as _,
            max(
                ((*(*Info).Billboard).bLength as ULONG),
                (core::mem::offset_of!(USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR, AlternateMode) as ULONG),
            ),
            End,
        ) == 0
    {
        DPRINT1!("Billboard capability runs past the BOS, ignored\n");
        (*Info).Billboard = core::ptr::null_mut();
    }

    if !(*Info).ContainerId.is_null()
        && HubBosSpanFits(
            (*Info).ContainerId as _,
            (core::mem::size_of::<USB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR>() as ULONG),
            End,
        ) == 0
    {
        DPRINT1!("Container id capability runs past the BOS, ignored\n");
        (*Info).ContainerId = core::ptr::null_mut();
    }

    if !(*Info).PlatformFeatures.is_null()
        && HubBosSpanFits(
            (*Info).PlatformFeatures as _,
            (core::mem::size_of::<HubPlatformFeatures>() as ULONG),
            End,
        ) == 0
    {
        DPRINT1!("Platform features capability runs past the BOS, ignored\n");
        (*Info).PlatformFeatures = core::ptr::null_mut();
    }

    if !(*Info).MsOs20SetInfo.is_null()
        && HubBosSpanFits(
            (*Info).MsOs20SetInfo as _,
            (core::mem::size_of::<HubMsOs20SetInfo>() as ULONG),
            End,
        ) == 0
    {
        DPRINT1!("MS OS 2.0 set info runs past the BOS, ignored\n");
        (*Info).MsOs20SetInfo = core::ptr::null_mut();
    }
}

unsafe extern "system" fn HubNoteAltMode(Billboard: *mut HubBillboardInfo) {
    let Mode: UCHAR = (*Billboard).CurrentMode;
    let Configured: UCHAR = (((*(*Billboard).Descriptor).bmConfigured[(Mode / 4) as usize] >> ((Mode % 4) * 2)) & 3);

    DPRINT!("Billboard %p alternate mode %u configuration state %u\n", Billboard, Mode, Configured);

    if Configured == (DESC_MODE_CONFIGURED as UCHAR) {
        (*Billboard).ModeSuccess = TRUE;
    } else {
        (*Billboard).ModeError = TRUE;
    }
}
unsafe extern "system" fn HubCacheString(Child: *mut HubChild, BadReason: ULONG, Cache: *mut PUSB_STRING_DESCRIPTOR) -> BOOLEAN {
    let String: PUSB_STRING_DESCRIPTOR = (*Child).m_ScratchBuffer.as_mut_ptr() as PUSB_STRING_DESCRIPTOR;
    let Bytes: ULONG = HubDeviceBytesReturned(Child);
    let mut Context: HubDescContext = HubDescContext__make_0();
    let mut Copy: PUSB_STRING_DESCRIPTOR;

    *Cache = core::ptr::null_mut();

    HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
    if (HubDescCheckString(core::ptr::addr_of_mut!(Context), String, Bytes, core::ptr::null_mut())) == 0 {
        (*Child).m_EnumMessageId = BadReason;
        return FALSE;
    }

    Copy = ExAllocatePoolZero(NonPagedPool, ((*String).bLength as usize) as _, HUB_TAG_DEVICE) as PUSB_STRING_DESCRIPTOR;
    if Copy.is_null() {
        DPRINT1!("Device %p no memory for a %u byte string\n", Child, (*String).bLength as core::ffi::c_uint);
        return FALSE;
    }

    RtlCopyMemory!(Copy as PVOID, String as PVOID, min((*String).bLength as ULONG, Bytes) as usize);
    *Cache = Copy;
    return TRUE;
}
#[no_mangle]
pub unsafe extern "system" fn HubReleaseTransferState(Child: *mut HubChild) {
    HubFreeBillboardInfo(Child);

    if !(*Child).m_SublinkSpeedAttr.is_null() {
        ExFreePoolWithTag((*Child).m_SublinkSpeedAttr as PVOID, HUB_TAG_DEVICE);
        (*Child).m_SublinkSpeedAttr = core::ptr::null_mut();
        (*Child).m_SublinkSpeedAttrCount = 0;
    }

    if !(*Child).m_MsOsExtConfig.is_null() {
        ExFreePoolWithTag((*Child).m_MsOsExtConfig as PVOID, HUB_TAG_DEVICE);
        (*Child).m_MsOsExtConfig = core::ptr::null_mut();
    }
}

impl DeviceMachine {
    pub unsafe fn FirstDescriptorValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Descriptor: PUSB_DEVICE_DESCRIPTOR = (*Child).m_ScratchBuffer.as_mut_ptr() as PUSB_DEVICE_DESCRIPTOR;
        let Bytes: ULONG = HubDeviceBytesReturned(Child);
        let mut Context: HubDescContext = HubDescContext__make_0();

        if Bytes < DESC_FIRST_READ_KEEP {
            DPRINT1!("Device %p first device descriptor read returned %lu bytes\n", Child, Bytes);
            (*Child).m_EnumMessageId = if Bytes == 0 { HUB_ENUM_DEVICE_DESCRIPTOR_FAILED } else { HUB_ENUM_BAD_DEVICE_DESCRIPTOR };
            return FALSE;
        }

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if HubDescCheckDevice(core::ptr::addr_of_mut!(Context), Descriptor, Bytes, core::ptr::null_mut()) == 0 {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_DEVICE_DESCRIPTOR;
            return FALSE;
        }

        (*Child).m_MaxPacketSize0 = ((*Descriptor).bMaxPacketSize0) as _;
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Child).m_DeviceDescriptor) as *mut core::ffi::c_void,
            Descriptor as *const core::ffi::c_void,
            DESC_FIRST_READ_KEEP,
        );

        if (*Descriptor).idVendor == (DESC_SLOW_ENUM_VENDOR as u16) && (*Descriptor).idProduct == (DESC_SLOW_ENUM_PRODUCT as u16) {
            (*Child).m_Hacks |= (ChildHack_AlwaysSecondReset) as ULONG;
        }

        return TRUE;
    }
    pub unsafe fn DeviceDescriptorValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Descriptor: PUSB_DEVICE_DESCRIPTOR = core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as PUSB_DEVICE_DESCRIPTOR;
        let Bytes: ULONG = HubDeviceBytesReturned(Child);
        let mut IsBillboard: BOOLEAN = FALSE;
        let mut Context: HubDescContext = HubDescContext__make_0();

        if Bytes != core::mem::size_of::<USB_DEVICE_DESCRIPTOR>() as ULONG {
            DPRINT1!("Device %p device descriptor read returned %lu bytes\n", Child, Bytes);
            (*Child).m_EnumMessageId = if Bytes == 0 { HUB_ENUM_DEVICE_DESCRIPTOR_FAILED } else { HUB_ENUM_BAD_DEVICE_DESCRIPTOR };
            return FALSE;
        }

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if HubDescCheckDevice(core::ptr::addr_of_mut!(Context), Descriptor, Bytes, core::ptr::addr_of_mut!(IsBillboard)) == 0 {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_DEVICE_DESCRIPTOR;
            return FALSE;
        }

        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Child).m_DeviceDescriptor) as PVOID,
            Descriptor as PVOID,
            core::mem::size_of::<USB_DEVICE_DESCRIPTOR>(),
        );

        if IsBillboard != 0 {
            (*Child).SetProperty(ChildProperty_HasBillboard);
        }

        return TRUE;
    }
    pub unsafe fn ConfigLongerThanRead(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Header: PUSB_CONFIGURATION_DESCRIPTOR = ((*(*this_).m_Device).m_ScratchBuffer).as_mut_ptr() as PUSB_CONFIGURATION_DESCRIPTOR;

        return ((*Header).bDescriptorType == (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8)
            && (HubDeviceBytesReturned((*this_).m_Device) as u32) < ((*Header).wTotalLength as u32)) as BOOLEAN;
    }
    pub unsafe fn ConfigDescriptorValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Header: PUSB_CONFIGURATION_DESCRIPTOR = core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as *mut USB_CONFIGURATION_DESCRIPTOR;
        let mut Config: PUSB_CONFIGURATION_DESCRIPTOR = if !(*Child).m_ConfigDescriptor.is_null() { (*Child).m_ConfigDescriptor } else { Header };
        let mut Bytes: ULONG = HubDeviceBytesReturned(Child);
        let mut Streams: BOOLEAN = FALSE;
        let mut Context: HubDescContext = HubDescContext__make_0();

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));

        if HubDescCheckConfiguration(core::ptr::addr_of_mut!(Context), Config, Bytes, core::ptr::addr_of_mut!(Streams)) == 0
        {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_CONFIG_DESCRIPTOR;
            return FALSE;
        }

        if (*Config).wTotalLength != (*Header).wTotalLength
        {
            HubDescLog(core::ptr::addr_of_mut!(Context), HubDescCode_ConfigTotalLengthTooLarge, FALSE);
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_CONFIG_DESCRIPTOR;
            return FALSE;
        }

        (*Child).SetState(ChildState_ConfigurationValid);

        if Streams != 0 {
            HubSetSqmFlag(Child, ChildSqm_SupportsStreams);
        }
        if (*Child).m_DeviceDescriptor.bNumConfigurations > 1 {
            HubSetSqmFlag(Child, ChildSqm_MultipleConfigurations);
        }

        if HubIsCompositeLayout(core::ptr::addr_of_mut!((*Child).m_DeviceDescriptor), Config) != 0 {
            (*Child).SetProperty(ChildProperty_IsComposite);
        }

        if (*Child).m_ConfigDescriptor.is_null()
        {
            /* A lax USB 2.0 device may report a wTotalLength shorter than the header; allocate at least a header */
            let mut Size: ULONG = max((*Header).wTotalLength as ULONG, core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() as ULONG);

            Config = ExAllocatePoolWithTag(NonPagedPool, (Size) as SIZE_T, HUB_TAG_DEVICE) as PUSB_CONFIGURATION_DESCRIPTOR;
            if Config.is_null()
            {
                DPRINT1!(b"Device %p no memory for a %u byte configuration\n\0".as_ptr() as *const i8, Child, (*Header).wTotalLength as core::ffi::c_uint);
                return FALSE;
            }

            RtlCopyMemory!(Config as *mut core::ffi::c_void, Header as *const core::ffi::c_void, min(Size, core::mem::size_of::<[UCHAR; 256]>() as ULONG) as usize);
            (*Child).m_ConfigDescriptor = Config;
        }

        HubPickCompatIdInterface(Child, Config);

        /* Composite hubs are not supported; enumeration goes on anyway */
        if (*Child).HasProperty(ChildProperty_IsHub) != 0 && (*Child).HasProperty(ChildProperty_IsComposite) != 0 {
            DPRINT1!(b"Device %p is a composite hub\n\0".as_ptr() as *const i8, Child);
        }

        if ((*Config).bmAttributes & (USB_CONFIG_REMOTE_WAKEUP as u8)) != 0 {
            (*Child).SetProperty(ChildProperty_RemoteWakeCapable);
        }

        if (*Child).HasHack(ChildHack_BlockedDevice) != 0
        {
            DPRINT1!(b"Device %p is marked incompatible, enumeration fails\n\0".as_ptr() as *const i8, Child);
            (*Child).m_EnumMessageId = HUB_ENUM_INCOMPATIBLE;
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn BosQuerySkipped(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let hack: bool = (*(*this_).m_Device).HasHack(ChildHack_SkipBosQuery) != 0;
        let bcd_low: bool = (*(*this_).m_Device).m_DeviceDescriptor.bcdUSB <= 0x0200;
        (hack || bcd_low) as BOOLEAN
    }
    pub unsafe fn BosHeaderValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Bytes: ULONG = HubDeviceBytesReturned(Child);
        let mut Context: HubDescContext = HubDescContext__make_0();

        if Bytes < core::mem::size_of::<USB_BOS_DESCRIPTOR>() as ULONG {
            DPRINT1!("Device %p BOS header read returned %lu bytes\n", Child, Bytes);
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_BOS;
            return FALSE;
        }

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if HubDescCheckBosHeader(
            core::ptr::addr_of_mut!(Context),
            core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as PUSB_BOS_DESCRIPTOR,
            Bytes,
        ) == 0
        {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_BOS;
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn BosComplete(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Header: *mut USB_BOS_DESCRIPTOR = ((*(*this_).m_Device).m_ScratchBuffer).as_mut_ptr() as *mut USB_BOS_DESCRIPTOR;

        return (HubDeviceBytesReturned((*this_).m_Device) >= (*Header).wTotalLength as u32) as BOOLEAN;
    }
    pub unsafe fn BosValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Header: PUSB_BOS_DESCRIPTOR = core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as PUSB_BOS_DESCRIPTOR;
        let mut Bos: PUSB_BOS_DESCRIPTOR = if !(*Child).m_Bos.is_null() { (*Child).m_Bos } else { Header };
        let mut SetInfoKnown: BOOLEAN = (((*Child).m_MsOs20.Flags & HUB_MSOS20_SET_INFO) != 0) as BOOLEAN;
        let mut Context = HubDescContext__make_0();
        let mut Info = HubBosInfo__make_0();
        let mut Lpm = HubLpmInfo__make_0();
        let mut Ltm: BOOLEAN = FALSE;
        let mut Flags: ULONG = 0;
        let mut Valid: BOOLEAN;

        PAGED_CODE!();

        RtlZeroMemory!(core::ptr::addr_of_mut!(Lpm) as PVOID, core::mem::size_of::<HubLpmInfo>());
        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));

        Valid = HubDescCheckBos(
            core::ptr::addr_of_mut!(Context),
            Bos,
            HubDeviceBytesReturned(Child),
            core::ptr::addr_of_mut!(Info),
            core::ptr::addr_of_mut!((*Child).m_U1ExitLatency),
            core::ptr::addr_of_mut!((*Child).m_U2ExitLatency),
            core::ptr::addr_of_mut!(Ltm),
            core::ptr::addr_of_mut!(Lpm),
            core::ptr::addr_of_mut!(Flags),
        );
        if Valid == 0 && (*Child).HasHack(ChildHack_IgnoreBosValidationFailure) == 0
        {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_BOS;
            return FALSE;
        }

        if Valid == 0
        {
            DPRINT1!("Device %p BOS is invalid, kept because of its errata\n", Child);
        }

        HubDropCapsPastEnd(
            core::ptr::addr_of_mut!(Info),
            (Bos as *const UCHAR).add(HubDeviceBytesReturned(Child) as usize),
        );

        if Ltm != 0 {
            (*Child).SetProperty(ChildProperty_LtmCapable);
        }
        if Lpm.Capable != 0 {
            (*Child).SetProperty(ChildProperty_Usb20LpmCapable);
        }
        if Lpm.BeslAndAltHird != 0 {
            (*Child).SetProperty(ChildProperty_BeslCapable);
        }
        if (Flags & HUB_BOS_CHARGING_POLICY) != 0 {
            (*Child).SetProperty(ChildProperty_ChargingPolicySupported);
        }

        if !Info.SuperSpeedPlus.is_null() && (*Child).m_SublinkSpeedAttr.is_null()
        {
            if HubCacheSublinkSpeeds(Child, Info.SuperSpeedPlus) == 0 {
                return FALSE;
            }
        }

        /* An MS OS container id wins over the BOS one */
        if !Info.ContainerId.is_null()
        {
            (*Child).SetProperty(ChildProperty_ContainerIdFromBos);
            if (*Child).HasProperty(ChildProperty_ContainerIdKnown) == 0 {
                RtlCopyMemory!(
                    core::ptr::addr_of_mut!((*Child).m_ContainerId) as PVOID,
                    core::ptr::addr_of!((*Info.ContainerId).ContainerID) as *const core::ffi::c_void,
                    core::mem::size_of::<GUID>(),
                );
            }
        }

        if !Info.Billboard.is_null() {
            HubKeepBillboardData(Child, Info.Billboard);
        }

        if !Info.PlatformFeatures.is_null() {
            HubCacheDualRole(Child, Info.PlatformFeatures);
        }

        if SetInfoKnown == 0 && !Info.MsOs20SetInfo.is_null() {
            HubCacheMsOs20SetInfoFromBos(Child, Info.MsOs20SetInfo);
        }

        if (*Child).m_Bos.is_null()
        {
            Bos = ExAllocatePoolWithTag(NonPagedPool, ((*Header).wTotalLength) as SIZE_T, HUB_TAG_DEVICE) as PUSB_BOS_DESCRIPTOR;
            if Bos.is_null()
            {
                DPRINT1!("Device %p no memory for a %u byte BOS\n", Child, (*Header).wTotalLength as core::ffi::c_uint);
                return FALSE;
            }

            RtlCopyMemory!(
                Bos as PVOID,
                Header as PVOID,
                min((*Header).wTotalLength as ULONG, core::mem::size_of::<[UCHAR; 256]>() as ULONG),
            );
            (*Child).m_Bos = Bos;
        }

        if (Flags & HUB_BOS_SUPERSPEED_CAPABLE) != 0 {
            HubSetSqmFlag(Child, ChildSqm_SuperSpeedCapable);
        }
        if Valid != 0 {
            HubSetSqmFlag(Child, ChildSqm_ValidBos);
        }

        return TRUE;
    }
    pub unsafe fn IgnoreDescriptorError(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        ((*(*this_).m_Device).m_DeviceDescriptor.bcdUSB <= 0x0200) as BOOLEAN
    }
    pub unsafe fn HasBillboard(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).m_Billboard != core::ptr::null_mut()) as BOOLEAN;
    }
    pub unsafe fn BillboardStringWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Billboard: *mut HubBillboardInfo = (*(*this_).m_Device).m_Billboard;

        if Billboard.is_null() {
            return FALSE;
        }

        if (*(*Billboard).Descriptor).iAddtionalInfoURL != 0 {
            return TRUE;
        }

        DPRINT!("Device %p billboard has no URL string\n", (*this_).m_Device);
        return FALSE;
    }
    pub unsafe fn BillboardStringValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Context: HubDescContext = HubDescContext__make_0();

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if (((HubDescCheckString(
            core::ptr::addr_of_mut!(Context),
            (*Child).m_ScratchBuffer.as_mut_ptr() as PUSB_STRING_DESCRIPTOR,
            HubDeviceBytesReturned(Child),
            core::ptr::null_mut(),
        ))) == 0) {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_BILLBOARD_URL;
            return FALSE;
        }

        DPRINT!("Device %p billboard URL string read\n", Child);
        return TRUE;
    }
    pub unsafe fn AltModeStringWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Billboard: *mut HubBillboardInfo = (*(*this_).m_Device).m_Billboard;
        let mut Count: UCHAR = 0;

        if Billboard.is_null() {
            return FALSE;
        }

        Count = HubBillboardModeCount((*Billboard).Descriptor);

        if (*Billboard).CurrentMode == (HUB_BILLBOARD_NO_MODE as u8) {
            (*Billboard).CurrentMode = 0;
        }

        while (*Billboard).CurrentMode < Count
            && (*core::ptr::addr_of!((*(*Billboard).Descriptor).AlternateMode[0]).add((*Billboard).CurrentMode as usize)).iAlternateModeSetting == 0
        {
            HubNoteAltMode(Billboard);
            (*Billboard).CurrentMode = (*Billboard).CurrentMode.wrapping_add(1);
        }

        if (*Billboard).CurrentMode >= Count {
            (*Billboard).CurrentMode = (HUB_BILLBOARD_NO_MODE as u8);
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn AltModeStringValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Billboard: *mut HubBillboardInfo = (*Child).m_Billboard;
        let mut Context: HubDescContext = HubDescContext__make_0();
        let Valid: BOOLEAN;

        if Billboard.is_null() || (*Billboard).CurrentMode == (HUB_BILLBOARD_NO_MODE as u8) {
            DPRINT1!("Device %p alternate mode string check without a current mode\n", Child);
            return FALSE;
        }

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        Valid = HubDescCheckString(
            core::ptr::addr_of_mut!(Context),
            (*Child).m_ScratchBuffer.as_mut_ptr() as PUSB_STRING_DESCRIPTOR,
            HubDeviceBytesReturned(Child),
            core::ptr::null_mut(),
        );
        if Valid != 0 {
            HubNoteAltMode(Billboard);
        } else {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_ALT_MODE_STRING;
        }

        (*Billboard).CurrentMode = (*Billboard).CurrentMode.wrapping_add(1);
        return Valid;
    }
    pub unsafe fn MsOs20SetValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Context: HubDescContext = HubDescContext__make_0();
        let mut Resume: *mut HubMsOs20ResumeTime;

        PAGED_CODE!();

        if (*Child).m_MsOs20Set.is_null() {
            DPRINT1!("Device %p has no MS OS 2.0 set buffer\n", Child);
            return FALSE;
        }

        (*Child).m_MsOs20SetLength = HubDeviceBytesReturned(Child);

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if !(HubDescCheckMsOs20Set(
            core::ptr::addr_of_mut!(Context),
            (*Child).m_MsOs20Set,
            (*Child).m_MsOs20SetLength,
            core::ptr::addr_of_mut!((*Child).m_MsOs20SetInfo),
            core::ptr::addr_of_mut!((*Child).m_MsOs20),
        ) != 0)
        {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_MSOS20_SET;
            return FALSE;
        }

        if ((*Child).m_MsOs20.Flags & HUB_MSOS20_CCGP) != 0 {
            (*Child).SetProperty(ChildProperty_IsComposite);
        }

        Resume = (*Child).m_MsOs20.ResumeTime;
        if !Resume.is_null() {
            (*Child).m_HasResumeRecoveryTime = TRUE;
            (*Child).m_ResumeRecoveryTime = (*Resume).bResumeRecoveryTime;
            (*Child).m_ResumeSignalingTime = (*Resume).bResumeSignalingTime;
        }

        return TRUE;
    }
    pub unsafe fn MsOsDescriptorValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Context: HubDescContext = HubDescContext__make_0();

        if HubDeviceBytesReturned(Child) as usize != core::mem::size_of::<HubMsOsString>() {
            DPRINT1!("Device %p MS OS string read returned %lu bytes\n", Child, HubDeviceBytesReturned(Child));
            return FALSE;
        }

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if ((HubDescCheckMsOsString(core::ptr::addr_of_mut!(Context), core::ptr::addr_of_mut!((*Child).m_MsOsString))) == 0) {
            return FALSE;
        }

        (*Child).m_MsOsVendorCode = (*Child).m_MsOsString.bVendorCode;
        return TRUE;
    }
    pub unsafe fn ExtendedConfigHeaderValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Context: HubDescContext = HubDescContext__make_0();

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if HubDescCheckMsOsExtConfigHeader(
            core::ptr::addr_of_mut!(Context),
            core::ptr::addr_of!((*Child).m_ScratchBuffer) as *const HubMsOsExtConfigHeader,
            HubDeviceBytesReturned(Child),
        ) == 0
        {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_MSOS_EXT_CONFIG;
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn ExtendedConfigValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Header: *const HubMsOsExtConfigHeader =
            (*Child).m_ScratchBuffer.as_ptr() as *const HubMsOsExtConfigHeader;
        let Bytes: ULONG = HubDeviceBytesReturned(Child);
        let mut Context: HubDescContext = HubDescContext__make_0();

        if (*Child).m_MsOsExtConfig.is_null() {
            DPRINT1!("Device %p has no extended configuration buffer\n", Child);
            return FALSE;
        }

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if Bytes == (*Header).dwLength
            && HubDescCheckMsOsExtConfig(
                core::ptr::addr_of_mut!(Context),
                (*Child).m_MsOsExtConfig,
                Bytes,
            ) != 0
        {
            return TRUE;
        }

        if Bytes != (*Header).dwLength {
            DPRINT1!(
                "Device %p extended configuration read %lu of %lu bytes\n",
                Child,
                Bytes,
                (*Header).dwLength
            );
        }

        ExFreePoolWithTag((*Child).m_MsOsExtConfig as *mut core::ffi::c_void, HUB_TAG_DEVICE);
        (*Child).m_MsOsExtConfig = core::ptr::null_mut();
        return FALSE;
    }
    pub unsafe fn ContainerIdHeaderValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Context: HubDescContext = HubDescContext__make_0();

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if HubDescCheckMsOsContainerIdHeader(
            core::ptr::addr_of_mut!(Context),
            core::ptr::addr_of!((*Child).m_ScratchBuffer) as *const HubMsOsHeader,
            HubDeviceBytesReturned(Child),
        ) == 0
        {
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_MSOS_CONTAINER_ID;
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn ContainerIdKnown(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Descriptor: *const HubMsOsContainerId =
            core::ptr::addr_of!((*Child).m_ScratchBuffer) as *const HubMsOsContainerId;
        let mut Context: HubDescContext = HubDescContext__make_0();

        HubDeviceDescContext(Child, core::ptr::addr_of_mut!(Context));
        if HubDescCheckMsOsContainerId(
            core::ptr::addr_of_mut!(Context),
            Descriptor,
            HubDeviceBytesReturned(Child),
        ) == 0
        {
            return FALSE;
        }

        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Child).m_ContainerId) as PVOID,
            core::ptr::addr_of!((*Descriptor).ContainerId) as *const core::ffi::c_void,
            core::mem::size_of::<GUID>(),
        );
        (*Child).SetProperty(ChildProperty_ContainerIdKnown);
        return TRUE;
    }
    pub unsafe fn LanguageIdsValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return HubCacheString((*this_).m_Device, HUB_ENUM_BAD_LANGUAGE_IDS, core::ptr::addr_of_mut!((*(*this_).m_Device).m_LanguageIds));
    }
    pub unsafe fn ProductNameValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return HubCacheString((*this_).m_Device, HUB_ENUM_BAD_PRODUCT_STRING, core::ptr::addr_of_mut!((*(*this_).m_Device).m_ProductString));
    }
    pub unsafe fn QualifierValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (HubDeviceBytesReturned((*this_).m_Device) as usize) < core::mem::size_of::<_USB_DEVICE_QUALIFIER_DESCRIPTOR>() {
            DPRINT1!("Device %p qualifier read returned %lu bytes\n", (*this_).m_Device, HubDeviceBytesReturned((*this_).m_Device));
            (*(*this_).m_Device).m_EnumMessageId = HUB_ENUM_BAD_QUALIFIER;
            return FALSE;
        }

        (*(*this_).m_Device).SetProperty(ChildProperty_HighSpeedCapable);
        return TRUE;
    }
}
