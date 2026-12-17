use crate::usbhub3::hubsm_cpp_h::M;
use crate::prelude::*;
use ntkrnl_sys::ddk::{GUID, PCSTR};
use core::ffi::c_void;




#[no_mangle]
pub unsafe extern "system" fn HubDescInitDeviceContext(
    Context: *mut HubDescContext,
    BcdUsb: USHORT,
    Speed: USB_DEVICE_SPEED,
    Win8Behavior: BOOLEAN,
    SspIsochBurstCount: ULONG,
    Bitmap: PULONG,
) {
    RtlZeroMemory!(
        Context as *mut core::ffi::c_void,
        core::mem::size_of::<HubDescContext>(),
    );
    (*Context).BcdUsb = BcdUsb;
    (*Context).Speed = Speed;
    (*Context).LegacyStrict = HubDriver.HasFlag(HubGlobal_EnableExtendedValidation);
    (*Context).ReservedFields = HubDriver.HasFlag(HubGlobal_CheckReservedFields);
    (*Context).Strictest = HubDriver.HasFlag(HubGlobal_StrictDescriptorChecks);
    (*Context).Win8Behavior = Win8Behavior;
    (*Context).SspIsochBurstCount = SspIsochBurstCount;
    (*Context).Bitmap = Bitmap;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescInitHubContext(Context: *mut HubDescContext, BcdUsb: USHORT, Speed: USB_DEVICE_SPEED) {
    core::ptr::write_bytes(Context, 0, 1); // count is in ELEMENTS of *p: the translation passed sizeof, overrunning by sizeof(T)^2 - sizeof(T)
    (*Context).BcdUsb = BcdUsb;
    (*Context).Speed = Speed;
    (*Context).ForHub = TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn HubDescCodeName(Code: HubDescCode) -> PCSTR {
    match Code {
        Hub20LengthTooLarge => HUB_DESC_NAME!(Hub20LengthTooLarge),
        Hub20LengthTooSmall => HUB_DESC_NAME!(Hub20LengthTooSmall),
        Hub20Null => HUB_DESC_NAME!(Hub20Null),
        Hub20BufferTooSmall => HUB_DESC_NAME!(Hub20BufferTooSmall),
        Hub20RemovableMissingPort => HUB_DESC_NAME!(Hub20RemovableMissingPort),
        Hub20RemovableReserved => HUB_DESC_NAME!(Hub20RemovableReserved),
        Hub20WrongType => HUB_DESC_NAME!(Hub20WrongType),
        Hub20NoPorts => HUB_DESC_NAME!(Hub20NoPorts),
        Hub20PowerMaskNotOnes => HUB_DESC_NAME!(Hub20PowerMaskNotOnes),
        Hub20CharacteristicsReserved => HUB_DESC_NAME!(Hub20CharacteristicsReserved),
        Hub30DecodeLatencyReserved => HUB_DESC_NAME!(Hub30DecodeLatencyReserved),
        Hub30LengthTooLarge => HUB_DESC_NAME!(Hub30LengthTooLarge),
        Hub30LengthTooSmall => HUB_DESC_NAME!(Hub30LengthTooSmall),
        Hub30BufferTooSmall => HUB_DESC_NAME!(Hub30BufferTooSmall),
        Hub30RemovableMissingPort => HUB_DESC_NAME!(Hub30RemovableMissingPort),
        Hub30RemovableReserved => HUB_DESC_NAME!(Hub30RemovableReserved),
        Hub30WrongType => HUB_DESC_NAME!(Hub30WrongType),
        Hub30TooManyPorts => HUB_DESC_NAME!(Hub30TooManyPorts),
        Hub30NoPorts => HUB_DESC_NAME!(Hub30NoPorts),
        Hub30CharacteristicsReserved => HUB_DESC_NAME!(Hub30CharacteristicsReserved),
        BosLengthTooLarge => HUB_DESC_NAME!(BosLengthTooLarge),
        BosLengthTooSmall => HUB_DESC_NAME!(BosLengthTooSmall),
        BosBufferLargerThanTotal => HUB_DESC_NAME!(BosBufferLargerThanTotal),
        BosBufferTooSmall => HUB_DESC_NAME!(BosBufferTooSmall),
        BosWrongType => HUB_DESC_NAME!(BosWrongType),
        BosCapCountMismatch => HUB_DESC_NAME!(BosCapCountMismatch),
        BosNoSuperSpeedCap => HUB_DESC_NAME!(BosNoSuperSpeedCap),
        BosNull => HUB_DESC_NAME!(BosNull),
        BosUnknownType => HUB_DESC_NAME!(BosUnknownType),
        BosTotalLengthTooSmall => HUB_DESC_NAME!(BosTotalLengthTooSmall),
        BulkAtLowSpeed => HUB_DESC_NAME!(BulkAtLowSpeed),
        BulkAttributesReserved => HUB_DESC_NAME!(BulkAttributesReserved),
        BulkMaxPacket => HUB_DESC_NAME!(BulkMaxPacket),
        CompanionBulkReserved => HUB_DESC_NAME!(CompanionBulkReserved),
        CompanionBulkBurst => HUB_DESC_NAME!(CompanionBulkBurst),
        CompanionBulkStreams => HUB_DESC_NAME!(CompanionBulkStreams),
        CompanionBulkBytesPerInterval => HUB_DESC_NAME!(CompanionBulkBytesPerInterval),
        CompanionControlAttributes => HUB_DESC_NAME!(CompanionControlAttributes),
        CompanionControlBurst => HUB_DESC_NAME!(CompanionControlBurst),
        CompanionControlBytesPerInterval => HUB_DESC_NAME!(CompanionControlBytesPerInterval),
        CompanionNotSuperSpeed => HUB_DESC_NAME!(CompanionNotSuperSpeed),
        CompanionUnexpected => HUB_DESC_NAME!(CompanionUnexpected),
        CompanionLengthTooLarge => HUB_DESC_NAME!(CompanionLengthTooLarge),
        CompanionLengthTooSmall => HUB_DESC_NAME!(CompanionLengthTooSmall),
        CompanionBufferTooSmall => HUB_DESC_NAME!(CompanionBufferTooSmall),
        CompanionInterruptBurst => HUB_DESC_NAME!(CompanionInterruptBurst),
        CompanionInterruptBurstPacket => HUB_DESC_NAME!(CompanionInterruptBurstPacket),
        CompanionInterruptAttributes => HUB_DESC_NAME!(CompanionInterruptAttributes),
        CompanionInterruptBytesPerInterval => HUB_DESC_NAME!(CompanionInterruptBytesPerInterval),
        CompanionIsochReserved => HUB_DESC_NAME!(CompanionIsochReserved),
        CompanionIsochBurst => HUB_DESC_NAME!(CompanionIsochBurst),
        CompanionIsochBurstPacket => HUB_DESC_NAME!(CompanionIsochBurstPacket),
        CompanionIsochMult => HUB_DESC_NAME!(CompanionIsochMult),
        CompanionIsochBytesPerInterval => HUB_DESC_NAME!(CompanionIsochBytesPerInterval),
        ConfigLengthTooLarge => HUB_DESC_NAME!(ConfigLengthTooLarge),
        ConfigLengthTooSmall => HUB_DESC_NAME!(ConfigLengthTooSmall),
        ConfigBufferTooSmall => HUB_DESC_NAME!(ConfigBufferTooSmall),
        ConfigBufferTooSmallForInterfaces => HUB_DESC_NAME!(ConfigBufferTooSmallForInterfaces),
        ConfigWrongType => HUB_DESC_NAME!(ConfigWrongType),
        ConfigMissingCompanion => HUB_DESC_NAME!(ConfigMissingCompanion),
        ConfigNull => HUB_DESC_NAME!(ConfigNull),
        ConfigTotalLengthTooLarge => HUB_DESC_NAME!(ConfigTotalLengthTooLarge),
        ConfigTotalLengthTooSmall => HUB_DESC_NAME!(ConfigTotalLengthTooSmall),
        ContainerIdLengthTooLarge => HUB_DESC_NAME!(ContainerIdLengthTooLarge),
        ContainerIdLengthTooSmall => HUB_DESC_NAME!(ContainerIdLengthTooSmall),
        ContainerIdBufferTooSmall => HUB_DESC_NAME!(ContainerIdBufferTooSmall),
        ContainerIdReserved => HUB_DESC_NAME!(ContainerIdReserved),
        ControlAttributesReserved => HUB_DESC_NAME!(ControlAttributesReserved),
        ControlMaxPacket => HUB_DESC_NAME!(ControlMaxPacket),
        DeviceVersionNotBcd => HUB_DESC_NAME!(DeviceVersionNotBcd),
        DeviceLengthTooSmall => HUB_DESC_NAME!(DeviceLengthTooSmall),
        DeviceBufferTooSmall => HUB_DESC_NAME!(DeviceBufferTooSmall),
        CapLengthTooSmall => HUB_DESC_NAME!(CapLengthTooSmall),
        CapBufferTooSmall => HUB_DESC_NAME!(CapBufferTooSmall),
        CapMultipleContainerId => HUB_DESC_NAME!(CapMultipleContainerId),
        CapMultipleSuperSpeed => HUB_DESC_NAME!(CapMultipleSuperSpeed),
        CapMultipleUsb20 => HUB_DESC_NAME!(CapMultipleUsb20),
        DeviceWrongType => HUB_DESC_NAME!(DeviceWrongType),
        DeviceMaxPacket0 => HUB_DESC_NAME!(DeviceMaxPacket0),
        DeviceNull => HUB_DESC_NAME!(DeviceNull),
        EndpointLengthTooLarge => HUB_DESC_NAME!(EndpointLengthTooLarge),
        EndpointLengthTooSmall => HUB_DESC_NAME!(EndpointLengthTooSmall),
        EndpointAttributesReserved => HUB_DESC_NAME!(EndpointAttributesReserved),
        EndpointBufferTooSmall => HUB_DESC_NAME!(EndpointBufferTooSmall),
        EndpointAddressReserved => HUB_DESC_NAME!(EndpointAddressReserved),
        EndpointBeforeInterface => HUB_DESC_NAME!(EndpointBeforeInterface),
        EndpointNumberZero => HUB_DESC_NAME!(EndpointNumberZero),
        HeaderPastBuffer => HUB_DESC_NAME!(HeaderPastBuffer),
        HeaderPastTotalLength => HUB_DESC_NAME!(HeaderPastTotalLength),
        HeaderLengthTooSmall => HUB_DESC_NAME!(HeaderLengthTooSmall),
        HeaderBufferTooSmall => HUB_DESC_NAME!(HeaderBufferTooSmall),
        HeaderLengthZero => HUB_DESC_NAME!(HeaderLengthZero),
        IadLengthTooLarge => HUB_DESC_NAME!(IadLengthTooLarge),
        IadLengthTooSmall => HUB_DESC_NAME!(IadLengthTooSmall),
        IadBufferTooSmall => HUB_DESC_NAME!(IadBufferTooSmall),
        IadCountTooLarge => HUB_DESC_NAME!(IadCountTooLarge),
        IadCountZero => HUB_DESC_NAME!(IadCountZero),
        IadFirstInterfaceTooLarge => HUB_DESC_NAME!(IadFirstInterfaceTooLarge),
        InterfaceLengthTooLarge => HUB_DESC_NAME!(InterfaceLengthTooLarge),
        InterfaceLengthTooSmall => HUB_DESC_NAME!(InterfaceLengthTooSmall),
        InterfaceBufferTooSmall => HUB_DESC_NAME!(InterfaceBufferTooSmall),
        DuplicateAlternate => HUB_DESC_NAME!(DuplicateAlternate),
        DuplicateEndpoint => HUB_DESC_NAME!(DuplicateEndpoint),
        DuplicateInterface => HUB_DESC_NAME!(DuplicateInterface),
        FirstAlternateNotZero => HUB_DESC_NAME!(FirstAlternateNotZero),
        AlternateOutOfOrder => HUB_DESC_NAME!(AlternateOutOfOrder),
        InterfaceOutOfOrder => HUB_DESC_NAME!(InterfaceOutOfOrder),
        EndpointCountMismatch => HUB_DESC_NAME!(EndpointCountMismatch),
        InterruptAttributesReserved => HUB_DESC_NAME!(InterruptAttributesReserved),
        InterruptInterval => HUB_DESC_NAME!(InterruptInterval),
        InterruptMaxPacket => HUB_DESC_NAME!(InterruptMaxPacket),
        IsochAtLowSpeed => HUB_DESC_NAME!(IsochAtLowSpeed),
        IsochInterval => HUB_DESC_NAME!(IsochInterval),
        IsochMaxPacket => HUB_DESC_NAME!(IsochMaxPacket),
        MsOsContainerIdZero => HUB_DESC_NAME!(MsOsContainerIdZero),
        MsOsContainerIdVersion => HUB_DESC_NAME!(MsOsContainerIdVersion),
        MsOsContainerIdIndex => HUB_DESC_NAME!(MsOsContainerIdIndex),
        MsOsContainerIdBufferSize => HUB_DESC_NAME!(MsOsContainerIdBufferSize),
        MsOsContainerIdLength => HUB_DESC_NAME!(MsOsContainerIdLength),
        MsOsExtConfigFirstInterface => HUB_DESC_NAME!(MsOsExtConfigFirstInterface),
        MsOsExtConfigVersion => HUB_DESC_NAME!(MsOsExtConfigVersion),
        MsOsExtConfigBufferSize => HUB_DESC_NAME!(MsOsExtConfigBufferSize),
        MsOsExtConfigCompatibleId => HUB_DESC_NAME!(MsOsExtConfigCompatibleId),
        MsOsExtConfigSubCompatibleId => HUB_DESC_NAME!(MsOsExtConfigSubCompatibleId),
        MsOsExtConfigIndex => HUB_DESC_NAME!(MsOsExtConfigIndex),
        MsOsExtConfigBufferVsLength => HUB_DESC_NAME!(MsOsExtConfigBufferVsLength),
        StringLengthOdd => HUB_DESC_NAME!(StringLengthOdd),
        StringLengthTooLarge => HUB_DESC_NAME!(StringLengthTooLarge),
        StringLengthTooSmall => HUB_DESC_NAME!(StringLengthTooSmall),
        StringBufferTooSmall => HUB_DESC_NAME!(StringBufferTooSmall),
        SerialNumberBadCharacter => HUB_DESC_NAME!(SerialNumberBadCharacter),
        StringWrongType => HUB_DESC_NAME!(StringWrongType),
        StringLengthVsBytes => HUB_DESC_NAME!(StringLengthVsBytes),
        SsCapLengthTooLarge => HUB_DESC_NAME!(SsCapLengthTooLarge),
        SsCapLengthTooSmall => HUB_DESC_NAME!(SsCapLengthTooSmall),
        SsCapAttributesReserved => HUB_DESC_NAME!(SsCapAttributesReserved),
        SsCapU1TooLarge => HUB_DESC_NAME!(SsCapU1TooLarge),
        SsCapU2TooLarge => HUB_DESC_NAME!(SsCapU2TooLarge),
        SsCapBufferTooSmall => HUB_DESC_NAME!(SsCapBufferTooSmall),
        SsCapFunctionalityNotInSpeeds => HUB_DESC_NAME!(SsCapFunctionalityNotInSpeeds),
        SsCapFunctionalityReserved => HUB_DESC_NAME!(SsCapFunctionalityReserved),
        SsCapSpeedsReserved => HUB_DESC_NAME!(SsCapSpeedsReserved),
        SsCapNoSpeeds => HUB_DESC_NAME!(SsCapNoSpeeds),
        Usb20CapLengthTooLarge => HUB_DESC_NAME!(Usb20CapLengthTooLarge),
        Usb20CapLengthTooSmall => HUB_DESC_NAME!(Usb20CapLengthTooSmall),
        Usb20CapReserved => HUB_DESC_NAME!(Usb20CapReserved),
        Usb20CapBufferTooSmall => HUB_DESC_NAME!(Usb20CapBufferTooSmall),
        BaselineBeslZero => HUB_DESC_NAME!(BaselineBeslZero),
        BeslWithoutLpm => HUB_DESC_NAME!(BeslWithoutLpm),
        DeepBeslNotAboveBaseline => HUB_DESC_NAME!(DeepBeslNotAboveBaseline),
        DeepBeslZero => HUB_DESC_NAME!(DeepBeslZero),
        BosContainerIdZero => HUB_DESC_NAME!(BosContainerIdZero),
        MsOs20MultipleSetHeaders => HUB_DESC_NAME!(MsOs20MultipleSetHeaders),
        MsOs20SetHeaderLength => HUB_DESC_NAME!(MsOs20SetHeaderLength),
        ConfigSubsetLength => HUB_DESC_NAME!(ConfigSubsetLength),
        ConfigSubsetTotalTooSmall => HUB_DESC_NAME!(ConfigSubsetTotalTooSmall),
        ConfigSubsetTotalTooLarge => HUB_DESC_NAME!(ConfigSubsetTotalTooLarge),
        ConfigSubsetMisplacedFeature => HUB_DESC_NAME!(ConfigSubsetMisplacedFeature),
        ConfigSubsetFeatureLength => HUB_DESC_NAME!(ConfigSubsetFeatureLength),
        FunctionSubsetLength => HUB_DESC_NAME!(FunctionSubsetLength),
        FunctionSubsetTotalTooSmall => HUB_DESC_NAME!(FunctionSubsetTotalTooSmall),
        FunctionSubsetTotalTooLarge => HUB_DESC_NAME!(FunctionSubsetTotalTooLarge),
        FunctionSubsetMisplacedFeature => HUB_DESC_NAME!(FunctionSubsetMisplacedFeature),
        FunctionSubsetFeatureLength => HUB_DESC_NAME!(FunctionSubsetFeatureLength),
        MsOs20MultipleCompatibleId => HUB_DESC_NAME!(MsOs20MultipleCompatibleId),
        MsOs20CompatibleIdLength => HUB_DESC_NAME!(MsOs20CompatibleIdLength),
        MsOs20CompatibleIdAfterNull => HUB_DESC_NAME!(MsOs20CompatibleIdAfterNull),
        MsOs20RegistryTooSmall => HUB_DESC_NAME!(MsOs20RegistryTooSmall),
        MsOs20RegistryNameTooLarge => HUB_DESC_NAME!(MsOs20RegistryNameTooLarge),
        MsOs20RegistryNameOddOrZero => HUB_DESC_NAME!(MsOs20RegistryNameOddOrZero),
        MsOs20RegistryDataTooLarge => HUB_DESC_NAME!(MsOs20RegistryDataTooLarge),
        MsOs20RegistryDataZero => HUB_DESC_NAME!(MsOs20RegistryDataZero),
        MsOs20RegistryType => HUB_DESC_NAME!(MsOs20RegistryType),
        MsOs20MultipleResumeTime => HUB_DESC_NAME!(MsOs20MultipleResumeTime),
        MsOs20ResumeTimeLength => HUB_DESC_NAME!(MsOs20ResumeTimeLength),
        MsOs20ResumeRecovery => HUB_DESC_NAME!(MsOs20ResumeRecovery),
        MsOs20ResumeSignaling => HUB_DESC_NAME!(MsOs20ResumeSignaling),
        MsOs20MultipleModelId => HUB_DESC_NAME!(MsOs20MultipleModelId),
        MsOs20ModelIdLength => HUB_DESC_NAME!(MsOs20ModelIdLength),
        MsOs20ModelIdZero => HUB_DESC_NAME!(MsOs20ModelIdZero),
        MsOs20BytesVsSetInfo => HUB_DESC_NAME!(MsOs20BytesVsSetInfo),
        MsOs20BytesTooSmall => HUB_DESC_NAME!(MsOs20BytesTooSmall),
        MsOs20HeaderLength => HUB_DESC_NAME!(MsOs20HeaderLength),
        MsOs20TotalLengthMismatch => HUB_DESC_NAME!(MsOs20TotalLengthMismatch),
        MsOs20VersionMismatch => HUB_DESC_NAME!(MsOs20VersionMismatch),
        MsOs20FeatureOutOfOrder => HUB_DESC_NAME!(MsOs20FeatureOutOfOrder),
        MsOs20PastEnd => HUB_DESC_NAME!(MsOs20PastEnd),
        PlatformReserved => HUB_DESC_NAME!(PlatformReserved),
        PlatformUuidZero => HUB_DESC_NAME!(PlatformUuidZero),
        MsOs20MultiplePlatform => HUB_DESC_NAME!(MsOs20MultiplePlatform),
        MsOs20PlatformLength => HUB_DESC_NAME!(MsOs20PlatformLength),
        MsOs20DuplicateVersion => HUB_DESC_NAME!(MsOs20DuplicateVersion),
        MsOs20NoVersionMatch => HUB_DESC_NAME!(MsOs20NoVersionMatch),
        MsOs20MultipleCcgp => HUB_DESC_NAME!(MsOs20MultipleCcgp),
        MsOs20CcgpLength => HUB_DESC_NAME!(MsOs20CcgpLength),
        CapMultipleSuperSpeedPlus => HUB_DESC_NAME!(CapMultipleSuperSpeedPlus),
        CompanionIsochBytesNotOne => HUB_DESC_NAME!(CompanionIsochBytesNotOne),
        SspCompanionNotSuperSpeed => HUB_DESC_NAME!(SspCompanionNotSuperSpeed),
        SspCompanionUnexpected => HUB_DESC_NAME!(SspCompanionUnexpected),
        SspCompanionLengthTooLarge => HUB_DESC_NAME!(SspCompanionLengthTooLarge),
        SspCompanionLengthTooSmall => HUB_DESC_NAME!(SspCompanionLengthTooSmall),
        SspCompanionBufferTooSmall => HUB_DESC_NAME!(SspCompanionBufferTooSmall),
        SspCompanionReserved => HUB_DESC_NAME!(SspCompanionReserved),
        SspCompanionBytesRange => HUB_DESC_NAME!(SspCompanionBytesRange),
        ConfigMissingSspCompanion => HUB_DESC_NAME!(ConfigMissingSspCompanion),
        SspCapLengthInvalid => HUB_DESC_NAME!(SspCapLengthInvalid),
        SspCapLengthTooSmall => HUB_DESC_NAME!(SspCapLengthTooSmall),
        SspCapAttributesReserved => HUB_DESC_NAME!(SspCapAttributesReserved),
        SspCapFunctionalityReserved => HUB_DESC_NAME!(SspCapFunctionalityReserved),
        SspCapBufferTooSmall => HUB_DESC_NAME!(SspCapBufferTooSmall),
        SspCapReservedByte => HUB_DESC_NAME!(SspCapReservedByte),
        SspCapReservedWord => HUB_DESC_NAME!(SspCapReservedWord),
        SspAttrNotRx => HUB_DESC_NAME!(SspAttrNotRx),
        SspAttrNotTx => HUB_DESC_NAME!(SspAttrNotTx),
        SspAttrTxMissing => HUB_DESC_NAME!(SspAttrTxMissing),
        SspAttrPairMismatch => HUB_DESC_NAME!(SspAttrPairMismatch),
        SspAttrSymmetricMismatch => HUB_DESC_NAME!(SspAttrSymmetricMismatch),
        SspMinLaneMismatch => HUB_DESC_NAME!(SspMinLaneMismatch),
        SspSpeedIdDuplicate => HUB_DESC_NAME!(SspSpeedIdDuplicate),
        SspMinSpeedMissing => HUB_DESC_NAME!(SspMinSpeedMissing),
        PdLengthTooLarge => HUB_DESC_NAME!(PdLengthTooLarge),
        PdLengthTooSmall => HUB_DESC_NAME!(PdLengthTooSmall),
        PdBufferTooSmall => HUB_DESC_NAME!(PdBufferTooSmall),
        PdReserved => HUB_DESC_NAME!(PdReserved),
        IsochPacketInAlternate0 => HUB_DESC_NAME!(IsochPacketInAlternate0),
        DuplicateSerialNumber => HUB_DESC_NAME!(DuplicateSerialNumber),
        BillboardLengthTooSmall => HUB_DESC_NAME!(BillboardLengthTooSmall),
        BillboardLengthInvalid => HUB_DESC_NAME!(BillboardLengthInvalid),
        BillboardBufferTooSmall => HUB_DESC_NAME!(BillboardBufferTooSmall),
        BillboardNoModes => HUB_DESC_NAME!(BillboardNoModes),
        BillboardTooManyModes => HUB_DESC_NAME!(BillboardTooManyModes),
        BillboardPreferredInvalid => HUB_DESC_NAME!(BillboardPreferredInvalid),
        CapMultipleBillboard => HUB_DESC_NAME!(CapMultipleBillboard),
        BillboardDeviceVersion => HUB_DESC_NAME!(BillboardDeviceVersion),
        PlatformFeaturesLength => HUB_DESC_NAME!(PlatformFeaturesLength),
        PlatformFeaturesMultiple => HUB_DESC_NAME!(PlatformFeaturesMultiple),
        PlatformFeaturesVersion => HUB_DESC_NAME!(PlatformFeaturesVersion),
        PlatformFeaturesTooSmall => HUB_DESC_NAME!(PlatformFeaturesTooSmall),
        PlatformLengthTooSmall => HUB_DESC_NAME!(PlatformLengthTooSmall),
        PlatformBufferTooSmall => HUB_DESC_NAME!(PlatformBufferTooSmall),

        _ => (b"Unknown\0".as_ptr()).cast(),
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubDescLog(Context: *const HubDescContext, Code: HubDescCode, Warning: BOOLEAN) {
    let mut Bit: ULONG = Code as ULONG;

    /* Warnings set the same bit as errors */
    if !(*Context).Bitmap.is_null() && Bit < HUB_DESC_BITMAP_ULONGS * 32 {
        *(*Context).Bitmap.add((Bit / 32) as usize) |= 1 << (Bit % 32);
    }

    if let Some(log) = (*Context).Log {
        log((*Context).LogContext, Code, Warning);
        return;
    }

    /* Warning also covers findings whose gate does not apply to this device */
    if Warning != 0 {
        DPRINT!("%s %p descriptor check %s (%lu) ignored\n",
               if (((*Context).ForHub) != 0) { "Hub" } else { "Device" }, (*Context).LogContext, HubDescCodeName(Code), Bit);
    } else {
        DPRINT1!("%s %p descriptor check %s (%lu) failed\n",
                if (((*Context).ForHub) != 0) { "Hub" } else { "Device" }, (*Context).LogContext, HubDescCodeName(Code), Bit);
    }
}
unsafe extern "system" fn GateApplies(Ctx: *const HubDescContext, Kind: Gate) -> BOOLEAN {
    let Bcd: USHORT = (*Ctx).BcdUsb;
    let Newer: bool = (*Ctx).Strictest != 0 || Bcd > 0x0200;

    match Kind {
        Gate_Always => {
            return TRUE;
        }

        Gate_Legacy => {
            return (Newer || (*Ctx).LegacyStrict != 0) as BOOLEAN;
        }

        Gate_NewRule => {
            return Newer as BOOLEAN;
        }

        Gate_Versioned => {
            return ((*Ctx).Strictest != 0
                || (Bcd >= 0x0201 && Bcd <= 0x0210)
                || (Bcd >= 0x0300 && Bcd <= 0x0310)) as BOOLEAN;
        }

        /* QUIRK: 0x0210 itself is excluded for the USB 2.0 extension */
        Gate_Cap20 => {
            return ((*Ctx).Strictest != 0
                || (Bcd >= 0x0201 && Bcd < 0x0210)) as BOOLEAN;
        }

        Gate_CapSs => {
            return ((*Ctx).Strictest != 0
                || (Bcd >= 0x0300 && Bcd <= 0x0310)) as BOOLEAN;
        }

        Gate_CapSsp => {
            return ((*Ctx).Strictest != 0 || Bcd == 0x0310) as BOOLEAN;
        }

        Gate_Reserved => {
            return (*Ctx).ReservedFields;
        }

        _ => {
            return FALSE;
        }
    }
}
unsafe extern "system" fn Note(
    Ctx: *const HubDescContext,
    Result: *mut Verdict,
    Code: HubDescCode,
    Kind: Gate,
) {
    let Enforced: BOOLEAN = GateApplies(Ctx, Kind);

    /* Only an enforced finding prints as an error */
    HubDescLog(Ctx, Code, (Enforced == 0) as BOOLEAN);
    if Enforced != 0 {
        *Result = Verdict_Failed;
    }
}
unsafe extern "system" fn NoteFatal(Ctx: *const HubDescContext, Result: *mut Verdict, Code: HubDescCode) {
    HubDescLog(Ctx, Code, FALSE);
    *Result = Verdict_Fatal;
}
unsafe extern "system" fn StartCheck(Ctx: *const HubDescContext, Result: *mut Verdict) {
    if (*Ctx).Win8Behavior != 0 {
        *Result = Verdict_Ok;
    }
}
unsafe extern "system" fn AssumeSize(Ctx: *const HubDescContext, Result: *mut Verdict, Code: HubDescCode, Kind: Gate, Size: ULONG, Left: ULONG, Advance: PULONG) -> BOOLEAN {
    Note(Ctx, Result, Code, Kind);
    if Size > Left {
        *Result = Verdict_Fatal;
        return FALSE;
    }

    *Advance = Size;
    return TRUE;
}

unsafe extern "system" fn BitIsSet(Bits: *const ULONG, Index: UCHAR) -> BOOLEAN {
    return ((*Bits.add((Index / 32) as usize)
        & ((1 as ULONG) << ((Index % 32) as ULONG)))
        != (0 as ULONG)) as BOOLEAN;
}

unsafe extern "system" fn BitSet(Bits: PULONG, Index: UCHAR) {
    *Bits.add(((Index as u32) / 32) as usize) |= (1 as u32) << ((Index as u32) % 32);
}

unsafe extern "system" fn IsAllZero(Buffer: *const VOID, Length: ULONG) -> BOOLEAN {
    let Bytes: *const UCHAR = Buffer as *const UCHAR;
    let mut i: ULONG;

    i = 0;
    while i < Length {
        if *Bytes.add(i as usize) != 0 {
            return FALSE;
        }
        i += 1;
    }

    return TRUE;
}

unsafe extern "system" fn IsSmallPacket(Size: ULONG) -> BOOLEAN {
    return (Size == 8 || Size == 16 || Size == 32 || Size == 64) as BOOLEAN;
}

unsafe extern "system" fn BytesLeft(Base: PUCHAR, BufferLength: ULONG, Descriptor: *const core::ffi::c_void) -> ULONG {
    return BufferLength.wrapping_sub(((Descriptor as *const UCHAR).offset_from(Base as *const UCHAR)) as ULONG);
}
unsafe extern "system" fn CheckHeader(
    Ctx: *const HubDescContext,
    Base: PUCHAR,
    BufferLength: ULONG,
    End: PUCHAR,
    Desc: PUSB_COMMON_DESCRIPTOR,
    Advance: PULONG,
    Result: *mut Verdict,
) {
    let Left: ULONG = BytesLeft(Base, BufferLength, Desc as *const VOID);

    StartCheck(Ctx, Result);
    if (Left as usize) < core::mem::size_of::<USB_COMMON_DESCRIPTOR>() {
        *Advance = 0;
        NoteFatal(Ctx, Result, HubDescCode_HeaderBufferTooSmall);
        return;
    }

    *Advance = (*Desc).bLength as ULONG;
    if ((*Desc).bLength as ULONG) > Left {
        Note(Ctx, Result, HubDescCode_HeaderPastBuffer, Gate_Always);
        *Advance = Left;
    }

    if ((*Desc).bLength as ULONG) > (End.offset_from(Desc as PUCHAR) as ULONG) {
        Note(Ctx, Result, HubDescCode_HeaderPastTotalLength, Gate_Always);
    }

    if ((*Desc).bLength as usize) < core::mem::size_of::<USB_COMMON_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_HeaderLengthTooSmall, Gate_NewRule);
    }

    if ((*Desc).bLength as ULONG) == 0 {
        HubDescLog(
            Ctx,
            HubDescCode_HeaderLengthZero,
            (GateApplies(Ctx, Gate_NewRule) == 0) as BOOLEAN,
        );
        if GateApplies(Ctx, Gate_NewRule) != 0 {
            *Result = Verdict_Fatal;
        }
    }
}
unsafe extern "system" fn CheckConfigFixedPart(this_: *mut ConfigWalk, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*this_).Ctx;
    let Config: PUSB_CONFIGURATION_DESCRIPTOR = (*this_).Config;
    let mut Needed: ULONG;

    /* A short or mistyped header is Fatal, but a later finding can still make it Failed */
    if ((*Config).bLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() {
        NoteFatal(Ctx, Result, HubDescCode_ConfigLengthTooSmall);
    }

    if ((*Config).bLength as usize) > core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_ConfigLengthTooLarge, Gate_NewRule);
    }

    if (*Config).bDescriptorType != (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8) {
        NoteFatal(Ctx, Result, HubDescCode_ConfigWrongType);
    }

    if (*this_).BufferLength < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() as ULONG {
        Note(Ctx, Result, HubDescCode_ConfigBufferTooSmall, Gate_Legacy);
        return;
    }

    Needed = (core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() as ULONG)
        + ((*Config).bNumInterfaces as ULONG) * ((core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>()) as ULONG);
    if Needed > (*this_).BufferLength {
        Note(Ctx, Result, HubDescCode_ConfigBufferTooSmallForInterfaces, Gate_Legacy);
    }

    (*this_).End = (*this_).Base.add((*Config).wTotalLength as usize);
    if (*Config).wTotalLength as ULONG > (*this_).BufferLength {
        Note(Ctx, Result, HubDescCode_ConfigTotalLengthTooLarge, Gate_Legacy);
        (*this_).End = (*this_).Base.add((*this_).BufferLength as usize);
    }

    if ((*Config).wTotalLength as ULONG) < Needed {
        Note(Ctx, Result, HubDescCode_ConfigTotalLengthTooSmall, Gate_Legacy);
        (*this_).End = (*this_).Base.add((*this_).BufferLength as usize);
    }
}
unsafe extern "system" fn CheckPreviousEndpoint(this_: *mut ConfigWalk, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*this_).Ctx;

    StartCheck(Ctx, Result);
    if (*this_).HadEndpoint == 0 {
        (*this_).HadEndpoint = TRUE;
    } else if (*Ctx).Speed == UsbSuperSpeed {
        if (*this_).GotCompanion == 0 {
            Note(Ctx, Result, HubDescCode_ConfigMissingCompanion, Gate_Always);
        }

        if (*this_).WantSspCompanion != 0 && (*this_).GotSspCompanion == 0 {
            Note(Ctx, Result, HubDescCode_ConfigMissingSspCompanion, Gate_Always);
        }
    }

    (*this_).GotCompanion = FALSE;
    (*this_).WantCompanion = FALSE;
    (*this_).GotSspCompanion = FALSE;
    (*this_).WantSspCompanion = FALSE;
}
unsafe extern "system" fn CheckPreviousInterface(Walk: *mut ConfigWalk, Result: *mut Verdict) {
    StartCheck((*Walk).Ctx, Result);
    if (*Walk).HadInterface == 0 {
        (*Walk).HadInterface = TRUE;
        return;
    }

    CheckPreviousEndpoint(Walk, Result);
    if *Result == Verdict_Fatal {
        return;
    }

    /* QUIRK: one code for too few and too many endpoints */
    if (*Walk).EndpointsCounted != (*Walk).EndpointsDeclared {
        Note((*Walk).Ctx, Result, HubDescCode_EndpointCountMismatch, Gate_Legacy);
    }
}
unsafe extern "system" fn CheckInterface(Walk: *mut ConfigWalk, Desc: PUSB_INTERFACE_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Desc as *const core::ffi::c_void);
    let mut First: BOOLEAN;
    let mut NewNumber: BOOLEAN;
    let mut Number: UCHAR;
    let mut Alternate: UCHAR;

    StartCheck(Ctx, Result);
    *Advance = (*Desc).bLength as ULONG;

    if ((*Desc).bLength as ULONG) < (core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>() as ULONG)
        && AssumeSize(
            Ctx,
            Result,
            HubDescCode_InterfaceLengthTooSmall,
            Gate_Legacy,
            core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>() as ULONG,
            Left,
            Advance,
        ) == 0
    {
        return;
    }

    if ((*Desc).bLength as ULONG) > (core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>() as ULONG) {
        Note(Ctx, Result, HubDescCode_InterfaceLengthTooLarge, Gate_Legacy);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_InterfaceBufferTooSmall, Gate_Legacy);
        return;
    }

    Number = (*Desc).bInterfaceNumber;
    Alternate = (*Desc).bAlternateSetting;
    First = ((*Walk).HadInterface == 0) as BOOLEAN;
    NewNumber = ((First != 0) || (Number != (*Walk).Interface)) as BOOLEAN;

    /* In compatibility mode this forgives the length findings above */
    CheckPreviousInterface(Walk, Result);
    if *Result == Verdict_Fatal {
        return;
    }

    if NewNumber != 0 {
        if BitIsSet(core::ptr::addr_of!((*Walk).InterfaceSeen) as *const ULONG, Number) != 0 {
            Note(Ctx, Result, HubDescCode_DuplicateInterface, Gate_Legacy);
        }

        if First == 0 && (*Walk).Interface > Number {
            Note(Ctx, Result, HubDescCode_InterfaceOutOfOrder, Gate_Legacy);
        }

        if Alternate != 0 {
            Note(Ctx, Result, HubDescCode_FirstAlternateNotZero, Gate_Legacy);
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*Walk).AlternateSeen) as *mut core::ffi::c_void,
            core::mem::size_of::<[ULONG; 8]>(),
        );
        BitSet(core::ptr::addr_of_mut!((*Walk).InterfaceSeen) as *mut ULONG, Number);
        (*Walk).InterfacesFound += 1;
        (*Walk).Interface = Number;
    } else {
        if BitIsSet(core::ptr::addr_of!((*Walk).AlternateSeen) as *const ULONG, Alternate) != 0 {
            Note(Ctx, Result, HubDescCode_DuplicateAlternate, Gate_Legacy);
        }

        if (*Walk).Alternate >= Alternate {
            Note(Ctx, Result, HubDescCode_AlternateOutOfOrder, Gate_Legacy);
        }
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*Walk).EndpointSeen) as *mut core::ffi::c_void,
        core::mem::size_of::<[ULONG; 8]>(),
    );
    (*Walk).EndpointsCounted = 0;
    (*Walk).EndpointsDeclared = (*Desc).bNumEndpoints as ULONG;
    (*Walk).HadEndpoint = FALSE;
    BitSet(core::ptr::addr_of_mut!((*Walk).AlternateSeen) as *mut ULONG, Alternate);
    (*Walk).Alternate = Alternate;
}

unsafe extern "system" fn CheckEndpointType(Walk: *mut ConfigWalk, Desc: PUSB_ENDPOINT_DESCRIPTOR, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Speed: USB_DEVICE_SPEED = (*Ctx).Speed;
    let Packet: ULONG = (*Desc).wMaxPacketSize as ULONG;
    let Size: ULONG = Packet & 0x7FF;
    let Mult: ULONG = (Packet >> 11) & 0x3;
    let Spare: ULONG = Packet >> 13;
    let Extra: UCHAR = (*Desc).bmAttributes & !(USB_ENDPOINT_TYPE_MASK as UCHAR);
    let BadInterval: BOOLEAN = ((*Desc).bInterval == 0 || (*Desc).bInterval > 16) as BOOLEAN;
    let Sw: UCHAR = (*Desc).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8);

    'sw: {
        if Sw == (USB_ENDPOINT_TYPE_CONTROL as UCHAR) {
            if Extra != 0 {
                Note(Ctx, Result, HubDescCode_ControlAttributesReserved, Gate_Reserved);
            }

            if Speed == UsbLowSpeed && Packet != 8 {
                Note(Ctx, Result, HubDescCode_ControlMaxPacket,
                    if Packet > 8 || Packet == 0 { Gate_Always } else { Gate_Versioned });
            } else if Speed == UsbFullSpeed && IsSmallPacket(Packet) == 0 {
                Note(Ctx, Result, HubDescCode_ControlMaxPacket,
                    if Packet == 0 { Gate_Always } else { Gate_Versioned });
            } else if (Speed == UsbHighSpeed && Packet != 64)
                || (Speed == UsbSuperSpeed && Packet != 512) {
                Note(Ctx, Result, HubDescCode_ControlMaxPacket, Gate_Versioned);
            }
            break 'sw;
        }

        if Sw == (USB_ENDPOINT_TYPE_INTERRUPT as UCHAR) {
            /* SuperSpeed interrupt attribute bits are not looked at */
            if Speed != UsbSuperSpeed && Extra != 0 {
                Note(Ctx, Result, HubDescCode_InterruptAttributesReserved, Gate_Reserved);
            }

            if Speed == UsbLowSpeed {
                if Packet > 8 {
                    Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Always);
                }

                if Packet == 0 {
                    Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Always);
                }
            } else if Speed == UsbFullSpeed {
                if Packet > 64 {
                    Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Always);
                }
            } else if Speed == UsbHighSpeed {
                if Size > 1024 {
                    Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Versioned);
                }

                if Spare != 0 {
                    Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Versioned);
                }

                if Mult == 3 {
                    Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Versioned);
                }
            } else if Speed == UsbSuperSpeed && Packet > 1024 {
                Note(Ctx, Result, HubDescCode_InterruptMaxPacket, Gate_Versioned);
            }

            /* High speed intervals are not looked at */
            if (Speed == UsbLowSpeed || Speed == UsbFullSpeed) && (*Desc).bInterval == 0 {
                Note(Ctx, Result, HubDescCode_InterruptInterval, Gate_Versioned);
            }
            break 'sw;
        }

        if Sw == (USB_ENDPOINT_TYPE_BULK as UCHAR) {
            if Extra != 0 {
                Note(Ctx, Result, HubDescCode_BulkAttributesReserved, Gate_Reserved);
            }

            if Speed == UsbLowSpeed {
                Note(Ctx, Result, HubDescCode_BulkAtLowSpeed, Gate_Always);
            } else if Speed == UsbFullSpeed && IsSmallPacket(Packet) == 0 {
                Note(Ctx, Result, HubDescCode_BulkMaxPacket,
                    if Packet == 0 { Gate_Always } else { Gate_Versioned });
            } else if (Speed == UsbHighSpeed && Packet != 512)
                || (Speed == UsbSuperSpeed && Packet != 1024) {
                Note(Ctx, Result, HubDescCode_BulkMaxPacket, Gate_Versioned);
            }
            break 'sw;
        }

        if Sw == (USB_ENDPOINT_TYPE_ISOCHRONOUS as UCHAR) {
            /* Logged, never enforced */
            if (*Walk).Alternate == 0 && Packet > 0 {
                Note(Ctx, Result, HubDescCode_IsochPacketInAlternate0, Gate_LogOnly);
            }

            if Speed == UsbLowSpeed {
                Note(Ctx, Result, HubDescCode_IsochAtLowSpeed, Gate_Always);
                break 'sw;
            }

            if Speed == UsbFullSpeed {
                if Packet > 1023 {
                    Note(Ctx, Result, HubDescCode_IsochMaxPacket, Gate_Always);
                }
            } else if Speed == UsbHighSpeed {
                if Size > 1024 {
                    Note(Ctx, Result, HubDescCode_IsochMaxPacket, Gate_Versioned);
                }

                if Spare != 0 {
                    Note(Ctx, Result, HubDescCode_IsochMaxPacket, Gate_Versioned);
                }

                if Mult == 3 {
                    Note(Ctx, Result, HubDescCode_IsochMaxPacket, Gate_Versioned);
                }
            } else if Speed == UsbSuperSpeed {
                if Packet > 1024 {
                    Note(Ctx, Result, HubDescCode_IsochMaxPacket, Gate_Versioned);
                }
            } else {
                break 'sw;
            }

            if BadInterval != 0 {
                Note(Ctx, Result, HubDescCode_IsochInterval, Gate_Versioned);
            }
            break 'sw;
        }
    }
}
unsafe extern "system" fn CheckEndpoint(Walk: *mut ConfigWalk, Desc: PUSB_ENDPOINT_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Desc as *const VOID);

    StartCheck(Ctx, Result);
    *Advance = (*Desc).bLength as ULONG;

    CheckPreviousEndpoint(Walk, Result);
    if *Result == Verdict_Fatal {
        return;
    }

    if ((*Desc).bLength as usize) < core::mem::size_of::<USB_ENDPOINT_DESCRIPTOR>()
        && AssumeSize(
            Ctx,
            Result,
            HubDescCode_EndpointLengthTooSmall,
            Gate_Legacy,
            core::mem::size_of::<USB_ENDPOINT_DESCRIPTOR>() as ULONG,
            Left,
            Advance,
        ) == 0
    {
        return;
    }

    /* Audio class endpoints are 9 bytes long */
    if ((*Desc).bLength as usize) > core::mem::size_of::<USB_ENDPOINT_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_EndpointLengthTooLarge, Gate_Warning);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_EndpointBufferTooSmall, Gate_Legacy);
        return;
    }

    if (*Walk).HadInterface == 0 {
        Note(Ctx, Result, HubDescCode_EndpointBeforeInterface, Gate_Legacy);
        return;
    }

    if ((*Desc).bEndpointAddress & 0x0F) == 0 {
        Note(Ctx, Result, HubDescCode_EndpointNumberZero, Gate_NewRule);
    }

    if (*Desc).bEndpointAddress & 0x70 != 0 {
        Note(Ctx, Result, HubDescCode_EndpointAddressReserved, Gate_Versioned);
    }

    if (*Desc).bmAttributes & 0xC0 != 0 {
        Note(Ctx, Result, HubDescCode_EndpointAttributesReserved, Gate_Reserved);
    }

    CheckEndpointType(Walk, Desc, Result);

    if BitIsSet((*Walk).EndpointSeen.as_mut_ptr(), (*Desc).bEndpointAddress) != 0 {
        Note(Ctx, Result, HubDescCode_DuplicateEndpoint, Gate_Legacy);
    }

    BitSet((*Walk).EndpointSeen.as_mut_ptr(), (*Desc).bEndpointAddress);
    (*Walk).EndpointsCounted += 1;
    (*Walk).GotCompanion = FALSE;
    (*Walk).WantCompanion = TRUE;
    (*Walk).LastEndpoint = Desc;
}
unsafe extern "system" fn CheckCompanion(Walk: *mut ConfigWalk, Desc: PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Desc as *const VOID);
    let Endpoint: PUSB_ENDPOINT_DESCRIPTOR;
    let Packet: ULONG;
    let Burst: ULONG;
    let Attributes: ULONG;
    let Mult: ULONG;
    let Ceiling: ULONG;

    StartCheck(Ctx, Result);
    *Advance = (*Desc).bLength as ULONG;

    /* QUIRK: so the output only reflects the last companion in the set */
    if !(*Walk).SupportsStreams.is_null() {
        *(*Walk).SupportsStreams = FALSE;
    }

    /* USB 2.0 PHDC class descriptors share this type */
    if ((*Ctx).Speed as ULONG) != UsbSuperSpeed {
        Note(Ctx, Result, HubDescCode_CompanionNotSuperSpeed, Gate_LogOnly);
        return;
    }

    if (((*Desc).bLength as ULONG) < (core::mem::size_of::<USB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR>() as ULONG))
        && AssumeSize(Ctx, Result, HubDescCode_CompanionLengthTooSmall, Gate_Always, core::mem::size_of::<USB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR>() as ULONG, Left, Advance) == 0
    {
        return;
    }

    if ((*Desc).bLength as ULONG) > (core::mem::size_of::<USB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR>() as ULONG) {
        Note(Ctx, Result, HubDescCode_CompanionLengthTooLarge, Gate_Versioned);
    }

    if (*Walk).WantCompanion == 0 {
        Note(Ctx, Result, HubDescCode_CompanionUnexpected, Gate_Always);
        return;
    }

    (*Walk).GotCompanion = TRUE;
    (*Walk).WantCompanion = FALSE;

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_CompanionBufferTooSmall, Gate_NewRule);
        return;
    }

    Endpoint = (*Walk).LastEndpoint;
    Packet = (*Endpoint).wMaxPacketSize as ULONG;
    Burst = (*Desc).bMaxBurst as ULONG;
    Attributes = (*Desc).bmAttributes.AsUchar as ULONG;
    Mult = Attributes & 0x3;
    Ceiling = Packet * (Burst + 1) * (Mult + 1);

    match ((*Endpoint).bmAttributes as ULONG) & USB_ENDPOINT_TYPE_MASK {
        USB_ENDPOINT_TYPE_CONTROL => {
            if Burst != 0 {
                Note(Ctx, Result, HubDescCode_CompanionControlBurst, Gate_Versioned);
            }

            if Attributes != 0 {
                Note(Ctx, Result, HubDescCode_CompanionControlAttributes, Gate_Reserved);
            }

            if ((*Desc).wBytesPerInterval as ULONG) != 0 {
                Note(Ctx, Result, HubDescCode_CompanionControlBytesPerInterval, Gate_Versioned);
            }
        }

        USB_ENDPOINT_TYPE_BULK => {
            if Burst > 15 {
                Note(Ctx, Result, HubDescCode_CompanionBulkBurst, Gate_Versioned);
            }

            if (Attributes & 0x1F) != 0 && !(*Walk).SupportsStreams.is_null() {
                *(*Walk).SupportsStreams = TRUE;
            }

            if (Attributes & 0x1F) > 16 {
                Note(Ctx, Result, HubDescCode_CompanionBulkStreams, Gate_Versioned);
            }

            if (Attributes & 0xE0) != 0 {
                Note(Ctx, Result, HubDescCode_CompanionBulkReserved, Gate_Reserved);
            }

            if ((*Desc).wBytesPerInterval as ULONG) != 0 {
                Note(Ctx, Result, HubDescCode_CompanionBulkBytesPerInterval, Gate_Versioned);
            }
        }

        USB_ENDPOINT_TYPE_INTERRUPT => {
            if Burst > 15 {
                Note(Ctx, Result, HubDescCode_CompanionInterruptBurst, Gate_Versioned);
            }

            if Burst != 0 && Packet != 1024 {
                Note(Ctx, Result, HubDescCode_CompanionInterruptBurstPacket, Gate_Versioned);
            }

            if Attributes != 0 {
                Note(Ctx, Result, HubDescCode_CompanionInterruptAttributes, Gate_Reserved);
            }

            if ((*Desc).wBytesPerInterval as ULONG) > Ceiling {
                Note(Ctx, Result, HubDescCode_CompanionInterruptBytesPerInterval, Gate_Warning);
            }
        }

        USB_ENDPOINT_TYPE_ISOCHRONOUS => {
            let SspFollows: BOOLEAN = ((Attributes & 0x80) != 0) as BOOLEAN;
            (*Walk).GotSspCompanion = FALSE;
            (*Walk).WantSspCompanion = SspFollows;

            if Burst > 15 {
                Note(Ctx, Result, HubDescCode_CompanionIsochBurst, Gate_Versioned);
            }

            if Burst != 0 && Packet != 1024 {
                Note(Ctx, Result, HubDescCode_CompanionIsochBurstPacket, Gate_Versioned);
            }

            if SspFollows == 0 && Mult > 2 {
                Note(Ctx, Result, HubDescCode_CompanionIsochMult, Gate_Versioned);
            }

            if (Attributes & 0x7C) != 0 {
                Note(Ctx, Result, HubDescCode_CompanionIsochReserved, Gate_Reserved);
            }

            if SspFollows == 0 && ((*Desc).wBytesPerInterval as ULONG) > Ceiling {
                Note(Ctx, Result, HubDescCode_CompanionIsochBytesPerInterval, Gate_Warning);
            }

            if SspFollows != 0 && ((*Desc).wBytesPerInterval as ULONG) != 1 {
                Note(Ctx, Result, HubDescCode_CompanionIsochBytesNotOne, Gate_Reserved);
            }
        }

        _ => {}
    }
}
unsafe extern "system" fn CheckSspCompanion(Walk: *mut ConfigWalk, Desc: PUSB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Desc as *const VOID);

    StartCheck(Ctx, Result);
    *Advance = (*Desc).bLength as ULONG;

    if (*Ctx).Speed != UsbSuperSpeed || (*Ctx).SspIsochBurstCount == 0
    {
        Note(Ctx, Result, HubDescCode_SspCompanionNotSuperSpeed, Gate_Always);
        return;
    }

    if (*Desc).bLength < core::mem::size_of::<USB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR>() as UCHAR &&
        AssumeSize(Ctx, Result, HubDescCode_SspCompanionLengthTooSmall, Gate_Always, core::mem::size_of::<USB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR>() as ULONG, Left, Advance) == 0
    {
        return;
    }

    if (*Desc).bLength > core::mem::size_of::<USB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR>() as UCHAR {
        Note(Ctx, Result, HubDescCode_SspCompanionLengthTooLarge, Gate_Versioned);
    }

    if (*Walk).WantSspCompanion == 0 {
        Note(Ctx, Result, HubDescCode_SspCompanionUnexpected, Gate_Always);
        return;
    }

    (*Walk).GotSspCompanion = TRUE;
    (*Walk).WantSspCompanion = FALSE;

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_SspCompanionBufferTooSmall, Gate_NewRule);
        return;
    }

    if (*Desc).wReserved != 0 {
        Note(Ctx, Result, HubDescCode_SspCompanionReserved, Gate_Reserved);
    }

    if (*Desc).dwBytesPerInterval < 0xC001 || (*Desc).dwBytesPerInterval > 0xFFFFFF {
        Note(Ctx, Result, HubDescCode_SspCompanionBytesRange, Gate_Reserved);
    }
}
unsafe extern "system" fn CheckIad(Walk: *mut ConfigWalk, Desc: PUSB_INTERFACE_ASSOCIATION_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Desc as *const VOID);
    let Declared: ULONG = (*(*Walk).Config).bNumInterfaces as ULONG;

    StartCheck(Ctx, Result);
    *Advance = (*Desc).bLength as ULONG;

    if ((*Desc).bLength as usize) < core::mem::size_of::<USB_INTERFACE_ASSOCIATION_DESCRIPTOR>()
        && AssumeSize(Ctx, Result, HubDescCode_IadLengthTooSmall, Gate_Legacy, core::mem::size_of::<USB_INTERFACE_ASSOCIATION_DESCRIPTOR>() as ULONG, Left, Advance) == 0
    {
        return;
    }

    if ((*Desc).bLength as usize) > core::mem::size_of::<USB_INTERFACE_ASSOCIATION_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_IadLengthTooLarge, Gate_Legacy);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_IadBufferTooSmall, Gate_Legacy);
        return;
    }

    if ((*Desc).bFirstInterface as ULONG + (*Desc).bInterfaceCount as ULONG) > 256 {
        Note(Ctx, Result, HubDescCode_IadFirstInterfaceTooLarge, Gate_Legacy);
    }

    if (*Desc).bInterfaceCount as ULONG > Declared {
        Note(Ctx, Result, HubDescCode_IadCountTooLarge, Gate_Legacy);
    }

    /* Same test USBCCGP makes */
    if (*Desc).bInterfaceCount as ULONG + (*Walk).InterfacesFound > Declared {
        Note(Ctx, Result, HubDescCode_IadCountTooLarge, Gate_NewRule);
    }

    if (*Desc).bInterfaceCount as ULONG == 0 {
        Note(Ctx, Result, HubDescCode_IadCountZero, Gate_Legacy);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckConfiguration(Context: *const HubDescContext, Descriptor: PUSB_CONFIGURATION_DESCRIPTOR, Length: ULONG, SupportsStreams: PBOOLEAN) -> BOOLEAN {
    let mut Walk: ConfigWalk = ConfigWalk__make_0();
    let mut Result: Verdict;
    let mut Valid: BOOLEAN = TRUE;
    let mut Cursor: PUCHAR;

    if !SupportsStreams.is_null() {
        *SupportsStreams = FALSE;
    }

    if Descriptor.is_null() {
        HubDescLog(Context, HubDescCode_ConfigNull, FALSE);
        return FALSE;
    }

    if (Length as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>() {
        HubDescLog(Context, HubDescCode_ConfigBufferTooSmall, FALSE);
        return FALSE;
    }

    RtlZeroMemory!(core::ptr::addr_of_mut!(Walk).cast(), core::mem::size_of::<ConfigWalk>());
    Walk.Ctx = Context;
    Walk.Base = Descriptor as PUCHAR;
    Walk.BufferLength = Length;
    Walk.End = Walk.Base.add(Length as usize);
    Walk.Config = Descriptor;
    Walk.SupportsStreams = SupportsStreams;

    Result = Verdict_Ok;
    CheckConfigFixedPart(core::ptr::addr_of_mut!(Walk), core::ptr::addr_of_mut!(Result));
    if Result == Verdict_Fatal {
        return FALSE;
    }

    if Result != Verdict_Ok {
        Valid = FALSE;
    }

    /* QUIRK: the walk starts after the 9 fixed bytes even when bLength is larger */
    Cursor = Walk.Base.add(core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>());
    while Cursor < Walk.End {
        let Desc: PUSB_COMMON_DESCRIPTOR = Cursor as PUSB_COMMON_DESCRIPTOR;
        let mut Advance: ULONG = 0;

        Result = Verdict_Ok;
        CheckHeader(Context, Walk.Base, Length, Walk.End, Desc, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
        if Result == Verdict_Fatal {
            return FALSE;
        }

        /* Compatibility mode lets header findings pass here (a Cypress mouse needs it) */
        if Result == Verdict_Failed && (*Context).Win8Behavior == 0 {
            Valid = FALSE;
        }

        Result = Verdict_Ok;
        match ((*Desc).bDescriptorType) as u32 {
            USB_INTERFACE_DESCRIPTOR_TYPE => {
                Walk.WantCompanion = FALSE;
                Walk.WantSspCompanion = FALSE;
                CheckInterface(core::ptr::addr_of_mut!(Walk), Desc as PUSB_INTERFACE_DESCRIPTOR, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
            }

            USB_ENDPOINT_DESCRIPTOR_TYPE => {
                Walk.WantSspCompanion = FALSE;
                CheckEndpoint(core::ptr::addr_of_mut!(Walk), Desc as PUSB_ENDPOINT_DESCRIPTOR, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
            }

            USB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR_TYPE => {
                Walk.WantSspCompanion = FALSE;
                CheckCompanion(core::ptr::addr_of_mut!(Walk), Desc as PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
            }

            USB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR_TYPE => {
                CheckSspCompanion(core::ptr::addr_of_mut!(Walk),
                    Desc as PUSB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR,
                    core::ptr::addr_of_mut!(Advance),
                    core::ptr::addr_of_mut!(Result));
            }

            USB_INTERFACE_ASSOCIATION_DESCRIPTOR_TYPE => {
                Walk.WantCompanion = FALSE;
                Walk.WantSspCompanion = FALSE;
                CheckIad(core::ptr::addr_of_mut!(Walk), Desc as PUSB_INTERFACE_ASSOCIATION_DESCRIPTOR, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
            }

            _ => {
                Walk.WantCompanion = FALSE;
                Walk.WantSspCompanion = FALSE;
            }
        }

        if Result == Verdict_Fatal {
            return FALSE;
        }

        if Result == Verdict_Failed {
            Valid = FALSE;
        }

        /* Zero padding at the end of the set is tolerated */
        if (*Desc).bLength == 0 {
            break;
        }

        Cursor = Cursor.add(Advance as usize);
    }

    Result = Verdict_Ok;
    CheckPreviousInterface(core::ptr::addr_of_mut!(Walk), core::ptr::addr_of_mut!(Result));
    if Result != Verdict_Ok {
        Valid = FALSE;
    }

    /* No validation code for this one */
    if Walk.InterfacesFound != (*Descriptor).bNumInterfaces as ULONG && GateApplies(Context, Gate_Legacy) != 0 {
        DPRINT1!("%s %p configuration has %lu interfaces, bNumInterfaces %u\n",
                if (*Context).ForHub != 0 { "Hub" } else { "Device" }, (*Context).LogContext,
                Walk.InterfacesFound, (*Descriptor).bNumInterfaces as core::ffi::c_uint);
        Valid = FALSE;
    }

    return Valid;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckDevice(Context: *const HubDescContext, Descriptor: *mut USB_DEVICE_DESCRIPTOR, Length: ULONG, IsBillboard: PBOOLEAN) -> BOOLEAN {
    let mut Result = Verdict_Ok;
    let mut Version: USHORT = 0;
    let mut Packet0: ULONG = 0;
    let mut i: ULONG = 0;

    if Descriptor.is_null() {
        HubDescLog(Context, HubDescCode_DeviceNull, FALSE);
        return FALSE;
    }

    if Length < core::mem::size_of::<USB_COMMON_DESCRIPTOR>() as ULONG {
        HubDescLog(Context, HubDescCode_DeviceBufferTooSmall, FALSE);
        return FALSE;
    }

    if ((*Descriptor).bLength as usize) < core::mem::size_of::<USB_DEVICE_DESCRIPTOR>() {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceLengthTooSmall, Gate_Always);
    }

    if (*Descriptor).bDescriptorType != (USB_DEVICE_DESCRIPTOR_TYPE as u8) {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceWrongType, Gate_Always);
    }

    if Length < 8 {
        HubDescLog(Context, HubDescCode_DeviceBufferTooSmall, FALSE);
        return FALSE;
    }

    /* Skipped on the 8 byte read, where these bytes are stale */
    if Length >= RTL_SIZEOF_THROUGH_FIELD!(USB_DEVICE_DESCRIPTOR, bcdDevice) as ULONG {
        i = 0;
        while i < 16 {
            if (((*Descriptor).bcdDevice >> i) & 0xF) > 9 {
                Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceVersionNotBcd, Gate_Warning);
                break;
            }
            i += 4;
        }
    }

    /* The gates use the context version; this one is the descriptor's own */
    Version = (*Descriptor).bcdUSB;
    if (*Descriptor).bDeviceClass == (USB_DEVICE_CLASS_BILLBOARD as u8) &&
        (*Descriptor).bDeviceSubClass == 0 &&
        (*Descriptor).bDeviceProtocol == 0
    {
        if Version > 0x0200 && Version < 0x0300 {
            if !IsBillboard.is_null() {
                *IsBillboard = TRUE;
            }
        } else {
            /* QUIRK: a USB 3.x Billboard device fails enumeration */
            Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_BillboardDeviceVersion, Gate_Always);
        }
    }

    Packet0 = (*Descriptor).bMaxPacketSize0 as ULONG;
    match (*Context).Speed {
        /* QUIRK: low and high speed can log the code twice */
        UsbLowSpeed | UsbHighSpeed => {
            if Packet0 != (if (*Context).Speed == UsbLowSpeed { 8 } else { 64 }) {
                Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceMaxPacket0, Gate_Versioned);
                if IsSmallPacket(Packet0) == 0 {
                    Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceMaxPacket0, Gate_Always);
                }
            }
        }

        UsbFullSpeed => {
            if IsSmallPacket(Packet0) == 0 {
                Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceMaxPacket0, Gate_Always);
            }
        }

        UsbSuperSpeed => {
            if Packet0 != 9 {
                Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_DeviceMaxPacket0, Gate_Versioned);
            }
        }

        _ => {}
    }

    return (Result == Verdict_Ok) as BOOLEAN;
}
unsafe extern "system" fn CheckBosFixedPart(Ctx: *const HubDescContext, Bos: PUSB_BOS_DESCRIPTOR, Length: ULONG, End: *mut PUCHAR, Advance: PULONG, Result: *mut Verdict) {
    let mut Minimum: ULONG;

    StartCheck(Ctx, Result);
    *Advance = core::mem::size_of::<USB_BOS_DESCRIPTOR>() as ULONG;
    *End = core::ptr::null_mut();

    if Bos.is_null() {
        NoteFatal(Ctx, Result, HubDescCode_BosNull);
        return;
    }

    /* Every caller supplies 5 bytes, so this never fails in practice */
    if Length < core::mem::size_of::<USB_BOS_DESCRIPTOR>() as ULONG {
        NoteFatal(Ctx, Result, HubDescCode_BosBufferTooSmall);
        return;
    }

    if (*Bos).bDescriptorType != (USB_BOS_DESCRIPTOR_TYPE as u8) {
        Note(Ctx, Result, HubDescCode_BosWrongType, Gate_Always);
    }

    if ((*Bos).bLength as ULONG) < core::mem::size_of::<USB_BOS_DESCRIPTOR>() as ULONG {
        Note(Ctx, Result, HubDescCode_BosLengthTooSmall, Gate_Always);
    }

    *End = (Bos as PUCHAR).add((*Bos).wTotalLength as usize);
    if ((*Bos).bLength as ULONG) > core::mem::size_of::<USB_BOS_DESCRIPTOR>() as ULONG {
        Note(Ctx, Result, HubDescCode_BosLengthTooLarge, Gate_Versioned);
        *Advance = (*Bos).bLength as ULONG;
    }

    Minimum = (*Bos).bLength as ULONG + (*Bos).bNumDeviceCaps as ULONG * core::mem::size_of::<USB_COMMON_DESCRIPTOR>() as ULONG;
    if ((*Bos).wTotalLength as ULONG) < core::mem::size_of::<USB_BOS_DESCRIPTOR>() as ULONG {
        Note(Ctx, Result, HubDescCode_BosTotalLengthTooSmall, Gate_Always);
        *End = (Bos as PUCHAR).add(Length as usize);
    }

    if ((*Bos).wTotalLength as ULONG) < Minimum {
        Note(Ctx, Result, HubDescCode_BosTotalLengthTooSmall, Gate_Always);
        *End = (Bos as PUCHAR).add(Length as usize);
    }

    /* QUIRK: reuses the wTotalLength code */
    if (*Bos).bNumDeviceCaps as ULONG == 0 {
        Note(Ctx, Result, HubDescCode_BosTotalLengthTooSmall, Gate_Versioned);
    }
}
unsafe extern "system" fn CheckUsb20Cap(
    Walk: *mut BosWalk,
    Cap: PUSB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR,
    Advance: PULONG,
    Result: *mut Verdict,
) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);
    let mut Lpm: *mut HubLpmInfo = (*Walk).Lpm;
    let mut Attributes: ULONG;
    let mut Baseline: UCHAR;
    let mut Deep: UCHAR;

    StartCheck(Ctx, Result);
    if (((*Cap).bLength as usize) < core::mem::size_of::<USB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR>())
        && AssumeSize(
            Ctx,
            Result,
            HubDescCode_Usb20CapLengthTooSmall,
            Gate_Always,
            core::mem::size_of::<USB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR>() as ULONG,
            Left,
            Advance,
        ) == 0
    {
        return;
    }

    if ((*Cap).bLength as usize) > core::mem::size_of::<USB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_Usb20CapLengthTooLarge, Gate_Cap20);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_Usb20CapBufferTooSmall, Gate_NewRule);
        return;
    }

    Attributes = (*Cap).bmAttributes.AsUlong;
    if (Attributes & USB_DEVICE_CAPABILITY_USB20_EXTENSION_BMATTRIBUTES_RESERVED_MASK) != 0 {
        Note(Ctx, Result, HubDescCode_Usb20CapReserved, Gate_Reserved);
    }

    if (*Cap).bmAttributes.LPMCapable() == 0 {
        if (*Cap).bmAttributes.BESLAndAlternateHIRDSupported() != 0 {
            Note(Ctx, Result, HubDescCode_BeslWithoutLpm, Gate_NewRule);
        }
        return;
    }

    /* QUIRK: written even for a duplicate capability, and never cleared */
    if !Lpm.is_null() {
        (*Lpm).Capable = TRUE;
        if (*Cap).bmAttributes.BESLAndAlternateHIRDSupported() != 0 {
            (*Lpm).BeslAndAltHird = TRUE;
        }
    }

    Baseline = (*Cap).bmAttributes.BaselineBESL() as UCHAR;
    Deep = (*Cap).bmAttributes.DeepBESL() as UCHAR;

    if (*Cap).bmAttributes.BaselineBESLValid() != 0 {
        if Baseline == 0 {
            Note(Ctx, Result, HubDescCode_BaselineBeslZero, Gate_NewRule);
        } else if !Lpm.is_null() {
            (*Lpm).BaselineValid = TRUE;
            (*Lpm).Baseline = Baseline;
        }
    }

    if (*Cap).bmAttributes.DeepBESLValid() == 0 {
        return;
    }

    if (*Cap).bmAttributes.BaselineBESLValid() != 0 && Deep <= Baseline {
        Note(Ctx, Result, HubDescCode_DeepBeslNotAboveBaseline, Gate_NewRule);
    } else if Deep == 0 {
        Note(Ctx, Result, HubDescCode_DeepBeslZero, Gate_NewRule);
    } else if !Lpm.is_null() {
        (*Lpm).DeepValid = TRUE;
        (*Lpm).Deep = Deep;
    }
}
unsafe extern "system" fn CheckSuperSpeedCap(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_SUPERSPEED_USB_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);
    let mut Speeds: ULONG;

    StartCheck(Ctx, Result);

    /* QUIRK: the LTM output is cleared and never set, so the BOS never makes a device LTM capable */
    if !(*Walk).Ltm.is_null() {
        *(*Walk).Ltm = FALSE;
    }

    if ((*Cap).bLength as usize) < core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEED_USB_DESCRIPTOR>()
        && AssumeSize(Ctx, Result, HubDescCode_SsCapLengthTooSmall, Gate_Always, core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEED_USB_DESCRIPTOR>() as ULONG, Left, Advance) == 0
    {
        return;
    }

    if ((*Cap).bLength as usize) > core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEED_USB_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_SsCapLengthTooLarge, Gate_CapSs);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_SsCapBufferTooSmall, Gate_NewRule);
        return;
    }

    if (*Cap).bmAttributes & (USB_DEVICE_CAPABILITY_SUPERSPEED_BMATTRIBUTES_RESERVED_MASK as u8) != 0 {
        Note(Ctx, Result, HubDescCode_SsCapAttributesReserved, Gate_Reserved);
    }

    Speeds = (*Cap).wSpeedsSupported as ULONG;
    if Speeds & USB_DEVICE_CAPABILITY_SUPERSPEED_SPEEDS_SUPPORTED_RESERVED_MASK != 0 {
        Note(Ctx, Result, HubDescCode_SsCapSpeedsReserved, Gate_Reserved);
    }

    if Speeds == 0 {
        Note(Ctx, Result, HubDescCode_SsCapNoSpeeds, Gate_Always);
    }

    if (*Cap).bFunctionalitySupport > 3 {
        Note(Ctx, Result, HubDescCode_SsCapFunctionalityReserved, Gate_Reserved);
    } else if (Speeds & (1 << (*Cap).bFunctionalitySupport)) == 0 {
        Note(Ctx, Result, HubDescCode_SsCapFunctionalityNotInSpeeds, Gate_Always);
    }

    if (*Cap).bU1DevExitLat > (USB_DEVICE_CAPABILITY_SUPERSPEED_U1_DEVICE_EXIT_MAX_VALUE as u8) {
        Note(Ctx, Result, HubDescCode_SsCapU1TooLarge, Gate_CapSs);
    } else if !(*Walk).U1.is_null() {
        *(*Walk).U1 = (*Cap).bU1DevExitLat as USHORT;
    }

    if (*Cap).wU2DevExitLat > (USB_DEVICE_CAPABILITY_SUPERSPEED_U2_DEVICE_EXIT_MAX_VALUE as u16) {
        Note(Ctx, Result, HubDescCode_SsCapU2TooLarge, Gate_CapSs);
    } else if !(*Walk).U2.is_null() {
        *(*Walk).U2 = (*Cap).wU2DevExitLat;
    }
}
unsafe extern "system" fn CheckSublinkSpeeds(Ctx: *const HubDescContext, Cap: PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR, Present: ULONG, Result: *mut Verdict) {
    let Last: ULONG = (*Cap).bmAttributes.SublinkSpeedAttrCount();
    let MinimumId: ULONG = ((*Cap).wFunctionalitySupport.SublinkSpeedAttrID()) as ULONG;
    let mut Symmetric: BOOLEAN;
    let mut MinimumFound: BOOLEAN = FALSE;
    let mut SeenIds: ULONG = 0;
    let mut Unique: ULONG = 0;
    let mut i: ULONG;

    i = 0;
    while i <= Last {
        /* Stop at the last entry bLength covers */
        if i >= Present {
            return;
        }

        if (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkTypeDir() != USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_DIR_RX {
            Note(Ctx, Result, HubDescCode_SspAttrNotRx, Gate_NewRule);
            return;
        }

        if i == Last {
            Note(Ctx, Result, HubDescCode_SspAttrTxMissing, Gate_NewRule);
            return;
        }

        if i + 1 >= Present {
            return;
        }

        if (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add((i + 1) as usize)).SublinkTypeDir() != USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_DIR_TX {
            Note(Ctx, Result, HubDescCode_SspAttrNotTx, Gate_NewRule);
            return;
        }

        if (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkSpeedAttrID() != (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add((i + 1) as usize)).SublinkSpeedAttrID()
            || (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkTypeMode() != (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add((i + 1) as usize)).SublinkTypeMode()
            || (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).LinkProtocol() != (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add((i + 1) as usize)).LinkProtocol()
        {
            Note(Ctx, Result, HubDescCode_SspAttrPairMismatch, Gate_NewRule);
        }

        Symmetric = ((*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkTypeMode() == USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_MODE_SYMMETRIC) as BOOLEAN;
        if Symmetric != 0
            && ((*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).LaneSpeedExponent() != (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add((i + 1) as usize)).LaneSpeedExponent()
                || (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).LaneSpeedMantissa() != (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add((i + 1) as usize)).LaneSpeedMantissa())
        {
            Note(Ctx, Result, HubDescCode_SspAttrSymmetricMismatch, Gate_NewRule);
        }

        if (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkSpeedAttrID() == MinimumId {
            MinimumFound = TRUE;
            if Symmetric != 0
                && (*Cap).wFunctionalitySupport.MinRxLaneCount() != (*Cap).wFunctionalitySupport.MinTxLaneCount()
            {
                Note(Ctx, Result, HubDescCode_SspMinLaneMismatch, Gate_NewRule);
            }
        }

        if SeenIds & (1 << (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkSpeedAttrID()) != 0 {
            Note(Ctx, Result, HubDescCode_SspSpeedIdDuplicate, Gate_NewRule);
        } else {
            SeenIds |= 1 << (*core::ptr::addr_of!((*Cap).bmSublinkSpeedAttr[0]).add(i as usize)).SublinkSpeedAttrID();
            Unique += 1;
        }

        i += 2;
    }

    if (*Cap).bmAttributes.SublinkSpeedIDCount() + 1 != Unique {
        Note(Ctx, Result, HubDescCode_SspSpeedIdCount, Gate_NewRule);
    }

    if MinimumFound == 0 {
        Note(Ctx, Result, HubDescCode_SspMinSpeedMissing, Gate_NewRule);
    }
}
unsafe extern "system" fn CheckSuperSpeedPlusCap(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);
    let Fixed: ULONG = core::mem::offset_of!(USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR, bmSublinkSpeedAttr) as ULONG;
    let Entry: ULONG = core::mem::size_of::<_USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED>() as ULONG;

    StartCheck(Ctx, Result);
    if (((*Cap).bLength as usize) < core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR>())
        && (AssumeSize(Ctx, Result, HubDescCode_SspCapLengthTooSmall, Gate_Always, core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR>() as ULONG, Left, Advance) == 0)
    {
        return;
    }

    if ((*Cap).bLength as ULONG) != (core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR>() as ULONG) + Entry * ((*Cap).bmAttributes.SublinkSpeedAttrCount() as ULONG) {
        Note(Ctx, Result, HubDescCode_SspCapLengthInvalid, Gate_CapSsp);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_SspCapBufferTooSmall, Gate_NewRule);
        return;
    }

    if (*Cap).bmAttributes.Reserved() != 0 {
        Note(Ctx, Result, HubDescCode_SspCapAttributesReserved, Gate_Reserved);
    }

    if (*Cap).wFunctionalitySupport.Reserved() != 0 {
        Note(Ctx, Result, HubDescCode_SspCapFunctionalityReserved, Gate_Reserved);
    }

    if (*Cap).bReserved != 0 {
        Note(Ctx, Result, HubDescCode_SspCapReservedByte, Gate_Reserved);
    }

    if (*Cap).wReserved != 0 {
        Note(Ctx, Result, HubDescCode_SspCapReservedWord, Gate_Reserved);
    }

    CheckSublinkSpeeds(Ctx, Cap, (*Advance - Fixed) / Entry, Result);
}
unsafe extern "system" fn CheckContainerIdCap(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);

    StartCheck(Ctx, Result);
    if ((*Cap).bLength as usize) < core::mem::size_of::<USB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR>()
        && AssumeSize(Ctx, Result, HubDescCode_ContainerIdLengthTooSmall, Gate_Always, core::mem::size_of::<USB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR>() as ULONG, Left, Advance) == 0
    {
        return;
    }

    if ((*Cap).bLength as usize) > core::mem::size_of::<USB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_ContainerIdLengthTooLarge, Gate_Versioned);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_ContainerIdBufferTooSmall, Gate_NewRule);
        return;
    }

    if (*Cap).bReserved != 0 {
        Note(Ctx, Result, HubDescCode_ContainerIdReserved, Gate_Reserved);
    }

    /* These devices still enumerate; only the ID is dropped */
    if IsAllZero((*Cap).ContainerID.as_ptr() as *const VOID, core::mem::size_of::<[u8; 16]>() as ULONG) != 0
    {
        Note(Ctx, Result, HubDescCode_BosContainerIdZero, Gate_Warning);
        (*(*Walk).Info).DiscardContainerId = TRUE;
    }
}

unsafe extern "system" fn MsOs20VersionUsable(Version: ULONG) -> BOOLEAN {
    return (Version <= HUB_MSOS20_NEWEST_VERSION) as BOOLEAN;
}
unsafe extern "system" fn CheckMsOs20Platform(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_PLATFORM_DESCRIPTOR, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Fixed: ULONG = FIELD_OFFSET!(USB_DEVICE_CAPABILITY_PLATFORM_DESCRIPTOR, CapabililityData) as ULONG;
    let Sets: *mut HubMsOs20SetInfo = ((Cap as PUCHAR).add(Fixed as usize)) as *mut HubMsOs20SetInfo;
    let mut Count: ULONG;
    let mut Best: ULONG = 0;
    let mut i: ULONG;
    let mut j: ULONG;

    if !(*(*Walk).Info).MsOs20SetInfo.is_null()
    {
        NoteFatal(Ctx, Result, HubDescCode_MsOs20MultiplePlatform);
        return;
    }

    if ((*Cap).bLength as ULONG) < Fixed + core::mem::size_of::<HubMsOs20SetInfo>() as ULONG
        || (((*Cap).bLength as ULONG) - Fixed) % (core::mem::size_of::<HubMsOs20SetInfo>() as ULONG) != 0
    {
        NoteFatal(Ctx, Result, HubDescCode_MsOs20PlatformLength);
        return;
    }

    Count = (((*Cap).bLength as ULONG) - Fixed) / (core::mem::size_of::<HubMsOs20SetInfo>() as ULONG);

    /* Logged once per equal pair */
    i = 0;
    while i < Count
    {
        j = i + 1;
        while j < Count
        {
            if (*Sets.add(i as usize)).dwWindowsVersion == (*Sets.add(j as usize)).dwWindowsVersion
            {
                NoteFatal(Ctx, Result, HubDescCode_MsOs20DuplicateVersion);
            }
            j += 1;
        }
        i += 1;
    }

    /* Newest set this OS can use */
    i = 0;
    while i < Count
    {
        if (*Sets.add(i as usize)).dwWindowsVersion > Best
            && MsOs20VersionUsable((*Sets.add(i as usize)).dwWindowsVersion) != 0
        {
            Best = (*Sets.add(i as usize)).dwWindowsVersion;
            (*(*Walk).Info).MsOs20SetInfo = Sets.add(i as usize);
        }
        i += 1;
    }

    if Best == 0
    {
        HubDescLog(Ctx, HubDescCode_MsOs20NoVersionMatch, TRUE);
    }
}
unsafe extern "system" fn CheckPlatformFeatures(Walk: *mut BosWalk, Cap: *mut HubPlatformFeatures, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;

    if ((*Cap).bLength as usize) < core::mem::size_of::<HubPlatformFeatures>() {
        NoteFatal(Ctx, Result, HubDescCode_PlatformFeaturesTooSmall);
        return;
    }

    /* Later versions may be longer */
    if (*Cap).Version == 1 && (*Cap).bLength as usize != core::mem::size_of::<HubPlatformFeatures>() {
        NoteFatal(Ctx, Result, HubDescCode_PlatformFeaturesLength);
        return;
    }

    if (*Cap).Version == 0 {
        NoteFatal(Ctx, Result, HubDescCode_PlatformFeaturesVersion);
        return;
    }

    if !(*(*Walk).Info).PlatformFeatures.is_null() {
        NoteFatal(Ctx, Result, HubDescCode_PlatformFeaturesMultiple);
        return;
    }

    (*(*Walk).Info).PlatformFeatures = Cap;
}
unsafe extern "system" fn CheckPlatformCap(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_PLATFORM_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);
    let Fixed: ULONG = core::mem::offset_of!(USB_DEVICE_CAPABILITY_PLATFORM_DESCRIPTOR, CapabililityData) as ULONG;
    let Uuid: PUCHAR = (Cap as PUCHAR).add(core::mem::offset_of!(USB_DEVICE_CAPABILITY_PLATFORM_DESCRIPTOR, PlatformCapabilityUuid));

    StartCheck(Ctx, Result);
    if ((*Cap).bLength as ULONG) < Fixed
        && AssumeSize(Ctx, Result, HubDescCode_PlatformLengthTooSmall, Gate_Always, Fixed, Left, Advance) == 0
    {
        return;
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_PlatformBufferTooSmall, Gate_NewRule);
        return;
    }

    if (*Cap).bReserved != 0 {
        Note(Ctx, Result, HubDescCode_PlatformReserved, Gate_Reserved);
    }

    if IsAllZero((Uuid).cast_const().cast(), core::mem::size_of::<GUID>() as ULONG) != 0 {
        NoteFatal(Ctx, Result, HubDescCode_PlatformUuidZero);
        return;
    }

    /* Other platform UUIDs are accepted as they are */
    if IsEqualGUID!(core::ptr::addr_of!(*(Uuid as *const GUID)), core::ptr::addr_of!(HubMsOs20PlatformUuid)) != false {
        CheckMsOs20Platform(Walk, Cap, Result);
    } else if IsEqualGUID!(core::ptr::addr_of!(*(Uuid as *const GUID)), core::ptr::addr_of!(HubPlatformFeaturesUuid)) != false {
        CheckPlatformFeatures(Walk, Cap as *mut HubPlatformFeatures, Result);
    }
}
unsafe extern "system" fn CheckPowerDeliveryCap(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_POWER_DELIVERY_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);

    StartCheck(Ctx, Result);
    if (((*Cap).bLength as usize) < core::mem::size_of::<USB_DEVICE_CAPABILITY_POWER_DELIVERY_DESCRIPTOR>())
        && AssumeSize(Ctx, Result, HubDescCode_PdLengthTooSmall, Gate_Always, core::mem::size_of::<USB_DEVICE_CAPABILITY_POWER_DELIVERY_DESCRIPTOR>() as ULONG, Left, Advance) == 0
    {
        return;
    }

    if ((*Cap).bLength as usize) > core::mem::size_of::<USB_DEVICE_CAPABILITY_POWER_DELIVERY_DESCRIPTOR>() {
        Note(Ctx, Result, HubDescCode_PdLengthTooLarge, Gate_Versioned);
    }

    if *Advance > Left {
        Note(Ctx, Result, HubDescCode_PdBufferTooSmall, Gate_NewRule);
        return;
    }

    if (*Cap).bReserved != 0
        || (*Cap).bmAttributes.Reserved1() != 0
        || (*Cap).bmAttributes.Reserved2() != 0
        || (*Cap).bmAttributes.Reserved3() != 0
    {
        Note(Ctx, Result, HubDescCode_PdReserved, Gate_Reserved);
    }

    if (*Cap).bmAttributes.ChargingPolicy() != 0 {
        (*(*Walk).Info).ChargingPolicy = TRUE;
    }
}
unsafe extern "system" fn CheckBillboardCap(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, (Cap).cast_const().cast());
    let Mode: ULONG = core::mem::size_of::<_USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR__bindgen_ty_2>() as ULONG;
    let Modes: ULONG = (*Cap).bNumberOfAlternateModes as ULONG;
    let mut Expected: ULONG;
    let mut Repaired: BOOLEAN;

    StartCheck(Ctx, Result);
    if Left < core::mem::size_of::<USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR>() as ULONG
    {
        NoteFatal(Ctx, Result, HubDescCode_BillboardBufferTooSmall);
        return;
    }

    /* The structure holds one mode; zero modes gives 44 */
    Expected = core::mem::size_of::<USB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR>() as ULONG - Mode + Modes * Mode;
    if ((*Cap).bLength as ULONG) != Expected
    {
        /* QUIRK: the walk moves by the computed length from here on */
        *Advance = Expected;
        Repaired = (((*Cap).bLength as ULONG) == 40 || ((*Cap).bLength as ULONG) == 44) as BOOLEAN;
        HubDescLog(Ctx, HubDescCode_BillboardLengthInvalid, (Repaired != 0 || !(GateApplies(Ctx, Gate_CapSsp) != 0)) as BOOLEAN);

        /* QUIRK: early spec revisions gave the base length; repair it in the caller's buffer */
        if Repaired != 0
        {
            (*Cap).bLength = Expected as UCHAR;
        }
        else if GateApplies(Ctx, Gate_CapSsp) != 0
        {
            *Result = Verdict_Failed;
        }
    }

    if *Advance > Left
    {
        Note(Ctx, Result, HubDescCode_BillboardBufferTooSmall, Gate_NewRule);
        return;
    }

    if Modes == 0
    {
        NoteFatal(Ctx, Result, HubDescCode_BillboardNoModes);
        return;
    }

    if Modes > 128
    {
        NoteFatal(Ctx, Result, HubDescCode_BillboardTooManyModes);
        return;
    }

    /* QUIRK: an index equal to the mode count passes */
    if ((*Cap).bPreferredAlternateMode as ULONG) > Modes
    {
        NoteFatal(Ctx, Result, HubDescCode_BillboardPreferredInvalid);
    }
}
unsafe extern "system" fn CheckCapability(Walk: *mut BosWalk, Cap: PUSB_DEVICE_CAPABILITY_DESCRIPTOR, Advance: PULONG, Result: *mut Verdict) {
    let Ctx: *const HubDescContext = (*Walk).Ctx;
    let Info: *mut HubBosInfo = (*Walk).Info;
    let Left: ULONG = BytesLeft((*Walk).Base, (*Walk).BufferLength, Cap as *const VOID);

    StartCheck(Ctx, Result);

    /* QUIRK: latencies survive only when the SuperSpeed capability comes last */
    if (*Walk).U1 != core::ptr::null_mut() {
        *(*Walk).U1 = 0;
    }

    if (*Walk).U2 != core::ptr::null_mut() {
        *(*Walk).U2 = 0;
    }

    *Advance = (*Cap).bLength as ULONG;
    let CapSize: ULONG = core::mem::size_of::<USB_DEVICE_CAPABILITY_DESCRIPTOR>() as ULONG;
    if ((*Cap).bLength as ULONG) < CapSize
        && AssumeSize(Ctx, Result, HubDescCode_CapLengthTooSmall, Gate_Always, CapSize, Left, Advance) == 0
    {
        return;
    }

    if CapSize > Left {
        Note(Ctx, Result, HubDescCode_CapBufferTooSmall, Gate_NewRule);
        return;
    }

    /* QUIRK: in compatibility mode the specific checks below start over */
    match ((*Cap).bDevCapabilityType) as u32 {
        USB_DEVICE_CAPABILITY_USB20_EXTENSION => {
            CheckUsb20Cap(Walk, Cap as PUSB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR, Advance, Result);
            if *Result == Verdict_Fatal {
                return;
            }

            if (*Info).Usb20 != core::ptr::null_mut() {
                Note(Ctx, Result, HubDescCode_CapMultipleUsb20, Gate_Always);
            } else {
                (*Info).Usb20 = Cap as PUSB_DEVICE_CAPABILITY_USB20_EXTENSION_DESCRIPTOR;
            }
            // break;
        }

        USB_DEVICE_CAPABILITY_SUPERSPEED_USB => {
            CheckSuperSpeedCap(Walk, Cap as PUSB_DEVICE_CAPABILITY_SUPERSPEED_USB_DESCRIPTOR, Advance, Result);
            if *Result == Verdict_Fatal {
                return;
            }

            if (*Info).SuperSpeed != core::ptr::null_mut() {
                Note(Ctx, Result, HubDescCode_CapMultipleSuperSpeed, Gate_Always);
            } else {
                (*Info).SuperSpeed = Cap as PUSB_DEVICE_CAPABILITY_SUPERSPEED_USB_DESCRIPTOR;
            }
            // break;
        }

        USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB => {
            CheckSuperSpeedPlusCap(Walk, Cap as PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR, Advance, Result);
            if *Result == Verdict_Fatal {
                return;
            }

            if (*Info).SuperSpeedPlus != core::ptr::null_mut() {
                Note(Ctx, Result, HubDescCode_CapMultipleSuperSpeedPlus, Gate_Always);
            } else {
                (*Info).SuperSpeedPlus = Cap as PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_USB_DESCRIPTOR;
            }
            // break;
        }

        USB_DEVICE_CAPABILITY_CONTAINER_ID => {
            CheckContainerIdCap(Walk, Cap as PUSB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR, Advance, Result);
            if *Result == Verdict_Fatal {
                return;
            }

            if (*Info).ContainerId != core::ptr::null_mut() {
                Note(Ctx, Result, HubDescCode_CapMultipleContainerId, Gate_Always);
            } else if (*Info).DiscardContainerId == 0 {
                (*Info).ContainerId = Cap as PUSB_DEVICE_CAPABILITY_CONTAINER_ID_DESCRIPTOR;
            }
            // break;
        }

        USB_DEVICE_CAPABILITY_PLATFORM => {
            CheckPlatformCap(Walk, Cap as PUSB_DEVICE_CAPABILITY_PLATFORM_DESCRIPTOR, Advance, Result);
            // break;
        }

        USB_DEVICE_CAPABILITY_POWER_DELIVERY => {
            CheckPowerDeliveryCap(Walk, Cap as PUSB_DEVICE_CAPABILITY_POWER_DELIVERY_DESCRIPTOR, Advance, Result);
            // break;
        }

        USB_DEVICE_CAPABILITY_BILLBOARD => {
            CheckBillboardCap(Walk, Cap as PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR, Advance, Result);
            if *Result == Verdict_Fatal {
                return;
            }

            if (*Info).Billboard != core::ptr::null_mut() {
                Note(Ctx, Result, HubDescCode_CapMultipleBillboard, Gate_Always);
            } else {
                (*Info).Billboard = Cap as PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR;
            }
            // break;
        }

        /* Wireless USB, battery, PD ports, PTM, firmware status and unknown types */
        _ => {
            // break;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckBosHeader(Context: *const HubDescContext, Descriptor: PUSB_BOS_DESCRIPTOR, Length: ULONG) -> BOOLEAN {
    let mut Result: Verdict = Verdict_Ok;
    let mut End: PUCHAR = core::ptr::null_mut();
    let mut Advance: ULONG = 0;

    CheckBosFixedPart(Context, Descriptor, Length, core::ptr::addr_of_mut!(End), core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
    return (Result == Verdict_Ok) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckBos(Context: *const HubDescContext, Descriptor: PUSB_BOS_DESCRIPTOR, Length: ULONG, mut Info: *mut HubBosInfo, U1ExitLatency: PUSHORT, U2ExitLatency: PUSHORT, LtmCapable: PBOOLEAN, Lpm: *mut HubLpmInfo, DeviceFlags: PULONG) -> BOOLEAN {
    let mut LocalInfo: HubBosInfo = HubBosInfo__make_0();
    let mut Walk: BosWalk = BosWalk__make_0();
    let mut Result: Verdict = Verdict_Ok;
    let mut Valid: BOOLEAN = TRUE;
    let mut Cursor: PUCHAR = core::ptr::null_mut();
    let mut End: PUCHAR = core::ptr::null_mut();
    let mut Limit: PUCHAR = core::ptr::null_mut();
    let mut Advance: ULONG = 0;
    let mut Found: ULONG = 0;

    if Info.is_null() {
        Info = core::ptr::addr_of_mut!(LocalInfo);
    }

    if !U1ExitLatency.is_null() {
        *U1ExitLatency = 0;
    }

    if !U2ExitLatency.is_null() {
        *U2ExitLatency = 0;
    }

    RtlZeroMemory!(Info as *mut core::ffi::c_void, core::mem::size_of::<HubBosInfo>());

    if (Length as usize) < core::mem::size_of::<USB_BOS_DESCRIPTOR>() {
        HubDescLog(Context, HubDescCode_BosBufferTooSmall, FALSE);
        return FALSE;
    }

    Result = Verdict_Ok;
    CheckBosFixedPart(Context, Descriptor, Length, core::ptr::addr_of_mut!(End), core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
    if Result == Verdict_Fatal {
        return FALSE;
    }

    if Result != Verdict_Ok {
        Valid = FALSE;
    }

    if Length < (*Descriptor).wTotalLength as ULONG {
        HubDescLog(Context, HubDescCode_BosBufferTooSmall, FALSE);
        Valid = FALSE;
    }

    /* A Genesys 2.1 hub returns more than wTotalLength */
    if Length > (*Descriptor).wTotalLength as ULONG {
        HubDescLog(Context, HubDescCode_BosBufferLargerThanTotal, TRUE);
    }

    Walk.Ctx = Context;
    Walk.Base = Descriptor as PUCHAR;
    Walk.BufferLength = Length;
    Walk.Info = Info;
    Walk.U1 = U1ExitLatency;
    Walk.U2 = U2ExitLatency;
    Walk.Ltm = LtmCapable;
    Walk.Lpm = Lpm;

    /* Stop at the buffer end even when wTotalLength runs past it */
    Limit = Walk.Base.add(Length as usize);

    Cursor = Walk.Base.add(Advance as usize);
    while Cursor < End {
        let Desc: PUSB_COMMON_DESCRIPTOR = Cursor as PUSB_COMMON_DESCRIPTOR;

        /* Code 23 was logged above when wTotalLength overran the buffer */
        if Cursor >= Limit {
            return FALSE;
        }

        Result = Verdict_Ok;
        CheckHeader(Context, Walk.Base, Length, End, Desc, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
        if Result == Verdict_Fatal {
            return FALSE;
        }

        if Result != Verdict_Ok {
            Valid = FALSE;
        }

        Result = Verdict_Ok;
        if (*Desc).bDescriptorType == (USB_DEVICE_CAPABILITY_DESCRIPTOR_TYPE as u8) {
            CheckCapability(core::ptr::addr_of_mut!(Walk), Desc as PUSB_DEVICE_CAPABILITY_DESCRIPTOR, core::ptr::addr_of_mut!(Advance), core::ptr::addr_of_mut!(Result));
        } else {
            HubDescLog(Context, HubDescCode_BosUnknownType, TRUE);
        }

        if Result == Verdict_Fatal {
            return FALSE;
        }

        if Result != Verdict_Ok {
            Valid = FALSE;
        }

        /* QUIRK: every descriptor counts toward bNumDeviceCaps, whatever its type */
        Found += 1;

        /* A zero length descriptor would otherwise loop forever */
        if Advance == 0 {
            break;
        }

        Cursor = Cursor.add(Advance as usize);
    }

    if Found != (*Descriptor).bNumDeviceCaps as ULONG {
        HubDescLog(Context, HubDescCode_BosCapCountMismatch, FALSE);
        Valid = FALSE;
    }

    if !(*Info).SuperSpeed.is_null() {
        if !DeviceFlags.is_null() {
            *DeviceFlags |= HUB_BOS_SUPERSPEED_CAPABLE;
        }
    } else if (*Context).Speed == UsbSuperSpeed {
        HubDescLog(Context, HubDescCode_BosNoSuperSpeedCap, FALSE);
        Valid = FALSE;
    }

    if !DeviceFlags.is_null() {
        if !(*Info).SuperSpeedPlus.is_null() {
            *DeviceFlags |= HUB_BOS_ENHANCED_SUPERSPEED_CAPABLE;
        }

        if (*Info).ChargingPolicy != 0 {
            *DeviceFlags |= HUB_BOS_CHARGING_POLICY;
        }
    }

    return Valid;
}
unsafe extern "system" fn CheckStringCore(
    Ctx: *const HubDescContext,
    Desc: PUSB_STRING_DESCRIPTOR,
    Length: ULONG,
    Adjusted: PULONG,
) -> Verdict {
    let mut Result: Verdict = Verdict_Ok;

    if Length < core::mem::size_of::<USB_COMMON_DESCRIPTOR>() as ULONG {
        *Adjusted = 0 as ULONG;
        NoteFatal(Ctx, core::ptr::addr_of_mut!(Result), HubDescCode_StringBufferTooSmall);
        return Result;
    }

    *Adjusted = (*Desc).bLength as ULONG;
    if ((*Desc).bLength as ULONG) > Length {
        Note(
            Ctx,
            core::ptr::addr_of_mut!(Result),
            HubDescCode_StringLengthTooLarge,
            Gate_Always,
        );
        *Adjusted = Length;
    }

    /* No characters at all */
    if ((*Desc).bLength as usize) <= core::mem::size_of::<USB_COMMON_DESCRIPTOR>() {
        Note(
            Ctx,
            core::ptr::addr_of_mut!(Result),
            HubDescCode_StringLengthTooSmall,
            Gate_Always,
        );
        *Adjusted = Length;
    }

    if (*Desc).bDescriptorType != (USB_STRING_DESCRIPTOR_TYPE as u8) {
        Note(
            Ctx,
            core::ptr::addr_of_mut!(Result),
            HubDescCode_StringWrongType,
            Gate_Always,
        );
    }

    if ((*Desc).bLength as ULONG) & 1 != 0 {
        Note(
            Ctx,
            core::ptr::addr_of_mut!(Result),
            HubDescCode_StringLengthOdd,
            Gate_Always,
        );
        *Adjusted &= !1;
    }

    if ((*Desc).bLength as ULONG) != Length {
        Note(
            Ctx,
            core::ptr::addr_of_mut!(Result),
            HubDescCode_StringLengthVsBytes,
            Gate_LogOnly,
        );
    }

    Result
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckString(Context: *const HubDescContext, Descriptor: PUSB_STRING_DESCRIPTOR, Length: ULONG, AdjustedLength: PULONG) -> BOOLEAN {
    let mut Adjusted: ULONG = 0;
    let Result: Verdict = CheckStringCore(Context, Descriptor, Length, core::ptr::addr_of_mut!(Adjusted));
    if !AdjustedLength.is_null() {
        *AdjustedLength = Adjusted;
    }

    return (Result == Verdict_Ok) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckSerialNumber(Context: *const HubDescContext, Descriptor: PUSB_STRING_DESCRIPTOR, Length: PULONG) -> BOOLEAN {
    let mut Adjusted: ULONG = core::mem::zeroed();
    let mut Chars: ULONG;
    let mut i: ULONG;
    let mut Valid: BOOLEAN = TRUE;

    if CheckStringCore(Context, Descriptor, *Length, core::ptr::addr_of_mut!(Adjusted)) != Verdict_Ok {
        return FALSE;
    }

    *Length = ((*Descriptor).bLength as ULONG) - core::mem::size_of::<USB_COMMON_DESCRIPTOR>() as ULONG;
    Chars = *Length / core::mem::size_of::<WCHAR>() as ULONG;
    i = 0;
    while i < Chars {
        let Ch: WCHAR = (*core::ptr::addr_of!((*Descriptor).bString[0]).add(i as usize));

        if Ch == 0 {
            break;
        }

        /* Printable ASCII only, and no comma since it separates instance ID parts */
        if Ch < 0x0020u16 || Ch > 0x7F || Ch == 0x002Cu16 {
            HubDescLog(Context, HubDescCode_SerialNumberBadCharacter, FALSE);
            Valid = FALSE;
        }

        i += 1;
    }

    if Valid == 0 {
        return FALSE;
    }

    /* Room for a terminating NUL */
    *Length += core::mem::size_of::<WCHAR>() as ULONG;
    return TRUE;
}

unsafe extern "system" fn IsMsOsIdChar(Ch: UCHAR) -> BOOLEAN {
    return ((Ch >= b'A' && Ch <= b'Z') || (Ch >= b'0' && Ch <= b'9') || Ch == b'_') as BOOLEAN;
}
unsafe extern "system" fn IsMsOs10IdValid(Id: *const UCHAR) -> BOOLEAN {
    let mut Ended: BOOLEAN = FALSE;
    let mut i: ULONG;

    i = 0;
    while i < 8 {
        if *Id.add(i as usize) == 0 {
            Ended = TRUE;
        } else if Ended != 0 || IsMsOsIdChar(*Id.add(i as usize)) == 0 {
            return FALSE;
        }
        i += 1;
    }

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn HubDescCheckMsOsString(Context: *const HubDescContext, Descriptor: *const HubMsOsString) -> BOOLEAN {
    static Expected: [WCHAR; 7] = ['M' as WCHAR, 'S' as WCHAR, 'F' as WCHAR, 'T' as WCHAR, '1' as WCHAR, '0' as WCHAR, '0' as WCHAR];

    if RtlEqualMemory(
        core::ptr::addr_of!((*Descriptor).Signature) as *const core::ffi::c_void,
        core::ptr::addr_of!(Expected) as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 7]>(),
    ) != false {
        return TRUE;
    }

    DPRINT1!("Device %p MS OS string has the wrong signature\n", (*Context).LogContext);
    return FALSE;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckMsOsContainerIdHeader(Context: *const HubDescContext, Descriptor: *const HubMsOsHeader, Length: ULONG) -> BOOLEAN {
    let mut Valid: BOOLEAN = TRUE;

    if Length != core::mem::size_of::<HubMsOsHeader>() as ULONG {
        HubDescLog(Context, HubDescCode_MsOsContainerIdBufferSize, FALSE);
        return FALSE;
    }

    if (*Descriptor).bcdVersion != 0x0100 {
        HubDescLog(Context, HubDescCode_MsOsContainerIdVersion, FALSE);
        Valid = FALSE;
    }

    if (*Descriptor).wIndex != 6 {
        HubDescLog(Context, HubDescCode_MsOsContainerIdIndex, FALSE);
        Valid = FALSE;
    }

    if (*Descriptor).dwLength != core::mem::size_of::<HubMsOsContainerId>() as ULONG {
        HubDescLog(Context, HubDescCode_MsOsContainerIdLength, FALSE);
        Valid = FALSE;
    }

    return Valid;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckMsOsContainerId(Context: *const HubDescContext, Descriptor: *const HubMsOsContainerId, Length: ULONG) -> BOOLEAN {
    if Length != core::mem::size_of::<HubMsOsContainerId>() as ULONG {
        HubDescLog(Context, HubDescCode_MsOsContainerIdBufferSize, FALSE);
        return FALSE;
    }

    if IsAllZero((*Descriptor).ContainerId.as_ptr() as *const core::ffi::c_void, core::mem::size_of::<[UCHAR; 16]>() as ULONG) != 0 {
        HubDescLog(Context, HubDescCode_MsOsContainerIdZero, FALSE);
        return FALSE;
    }

    return TRUE;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckMsOsExtConfigHeader(Context: *const HubDescContext, Descriptor: *const HubMsOsExtConfigHeader, Length: ULONG) -> BOOLEAN {
    let mut Valid: BOOLEAN = TRUE;

    if Length != core::mem::size_of::<HubMsOsExtConfigHeader>() as ULONG {
        HubDescLog(Context, HubDescCode_MsOsExtConfigBufferSize, FALSE);
        return FALSE;
    }

    if (*Descriptor).bcdVersion != 0x0100 {
        HubDescLog(Context, HubDescCode_MsOsExtConfigVersion, FALSE);
        Valid = FALSE;
    }

    if (*Descriptor).wIndex != 4 {
        HubDescLog(Context, HubDescCode_MsOsExtConfigIndex, FALSE);
        Valid = FALSE;
    }

    /* Only single function devices are supported */
    if (*Descriptor).bCount != 1 {
        HubDescLog(Context, HubDescCode_MsOsExtConfigCount, FALSE);
        return FALSE;
    }

    if (*Descriptor).dwLength != (core::mem::size_of::<HubMsOsExtConfigHeader>() + (*Descriptor).bCount as usize * core::mem::size_of::<HubMsOsExtConfigFunction>()) as ULONG {
        HubDescLog(Context, HubDescCode_MsOsExtConfigLengthVsCount, FALSE);
        return FALSE;
    }

    return Valid;
}

#[no_mangle]
pub unsafe extern "system" fn HubDescCheckMsOsExtConfig(
    Context: *const HubDescContext,
    Descriptor: *const HubMsOsExtConfig,
    Length: ULONG,
) -> BOOLEAN {
    let Function: *const HubMsOsExtConfigFunction =
        core::ptr::addr_of!((*(*Descriptor).Function.as_ptr().add(0 as usize)));
    let mut Result: Verdict = Verdict_Ok;

    if Length != (*Descriptor).Header.dwLength {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_MsOsExtConfigBufferVsLength, Gate_NewRule);
    }

    /* Interface numbers are not compared with the configuration */
    if IsMsOs10IdValid((*Function).CompatibleId.as_ptr()) == 0 {
        HubDescLog(Context, HubDescCode_MsOsExtConfigCompatibleId, FALSE);
        return FALSE;
    }

    if IsMsOs10IdValid((*Function).SubCompatibleId.as_ptr()) == 0 {
        HubDescLog(Context, HubDescCode_MsOsExtConfigSubCompatibleId, FALSE);
        return FALSE;
    }

    return (Result == Verdict_Ok) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescNextMsOs20(End: PUCHAR, Current: *mut *mut HubMsOs20Common) -> BOOLEAN {
    let Desc: *mut HubMsOs20Common = *Current;
    let At: PUCHAR = Desc as PUCHAR;
    let Next: PUCHAR;

    *Current = core::ptr::null_mut();

    /* The current descriptor must itself fit before End */
    if At.add((*Desc).wLength as usize) > End {
        return FALSE;
    }

    if (*Desc).wDescriptorType == (HUB_MSOS20_TYPE_CONFIG_SUBSET as u16) ||
        (*Desc).wDescriptorType == (HUB_MSOS20_TYPE_FUNCTION_SUBSET as u16)
    {
        let Subset: *mut HubMsOs20Subset = Desc as *mut HubMsOs20Subset;

        if ((*Subset).wLength as usize) < core::mem::size_of::<HubMsOs20Subset>()
            || ((*Subset).wTotalLength as usize)
                < core::mem::size_of::<HubMsOs20Subset>() + core::mem::size_of::<HubMsOs20Common>()
        {
            return FALSE;
        }

        Next = At.add((*Subset).wTotalLength as usize);
    } else {
        if ((*Desc).wLength as usize) < core::mem::size_of::<HubMsOs20Common>() {
            return FALSE;
        }

        Next = At.add((*Desc).wLength as usize);
    }

    if Next == End {
        return TRUE;
    }

    if Next > End || Next.add(core::mem::size_of::<HubMsOs20Common>()) > End {
        return FALSE;
    }

    if Next.add((*(Next as *mut HubMsOs20Common)).wLength as usize) > End {
        return FALSE;
    }

    *Current = Next as *mut HubMsOs20Common;
    return TRUE;
}
unsafe extern "system" fn CheckMsOs20SetHeader(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common) -> BOOLEAN {
    let mut Valid: BOOLEAN = TRUE;

    if (*Info).Flags & HUB_MSOS20_SET_HEADER != 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20MultipleSetHeaders, FALSE);
        Valid = FALSE;
    }

    if (*Desc).wLength as usize != core::mem::size_of::<HubMsOs20SetHeader>() {
        HubDescLog(Ctx, HubDescCode_MsOs20SetHeaderLength, FALSE);
        Valid = FALSE;
    }

    if Valid != 0 {
        (*Info).Flags |= HUB_MSOS20_SET_HEADER;
    }

    return Valid;
}

unsafe extern "system" fn MsOs20AllowedIn(Function: BOOLEAN, Type: ULONG) -> BOOLEAN {
    if Type == HUB_MSOS20_TYPE_COMPATIBLE_ID || Type == HUB_MSOS20_TYPE_REGISTRY {
        return TRUE;
    }

    (Function == 0 && Type == HUB_MSOS20_TYPE_FUNCTION_SUBSET) as BOOLEAN
}
unsafe extern "system" fn CheckMsOs20Subset(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common, End: PUCHAR, Depth: ULONG) -> BOOLEAN {
    let Subset: *mut HubMsOs20Subset = Desc as *mut HubMsOs20Subset;
    let Function: BOOLEAN = ((*Desc).wDescriptorType == (HUB_MSOS20_TYPE_FUNCTION_SUBSET as u16)) as BOOLEAN;
    let LengthCode: HubDescCode = if Function != 0 { HubDescCode_FunctionSubsetLength } else { HubDescCode_ConfigSubsetLength };
    let SmallCode: HubDescCode = if Function != 0 { HubDescCode_FunctionSubsetTotalTooSmall } else { HubDescCode_ConfigSubsetTotalTooSmall };
    let LargeCode: HubDescCode = if Function != 0 { HubDescCode_FunctionSubsetTotalTooLarge } else { HubDescCode_ConfigSubsetTotalTooLarge };
    let StepCode: HubDescCode = if Function != 0 { HubDescCode_FunctionSubsetFeatureLength } else { HubDescCode_ConfigSubsetFeatureLength };
    let mut Private: HubMsOs20Info = HubMsOs20Info__make_0();
    let mut Cursor: *mut HubMsOs20Common;
    let mut SubsetEnd: PUCHAR;
    let mut Valid: BOOLEAN = TRUE;

    if (*Subset).wLength as usize != core::mem::size_of::<HubMsOs20Subset>() {
        HubDescLog(Ctx, LengthCode, FALSE);
        return FALSE;
    }

    if ((*Subset).wTotalLength as usize) < core::mem::size_of::<HubMsOs20Subset>() + core::mem::size_of::<HubMsOs20Common>() {
        HubDescLog(Ctx, SmallCode, FALSE);
        return FALSE;
    }

    SubsetEnd = (Subset as PUCHAR).add((*Subset).wTotalLength as usize);
    if SubsetEnd > End {
        HubDescLog(Ctx, LargeCode, FALSE);
        return FALSE;
    }

    /* Nested configuration subsets would otherwise recurse without bound */
    if Depth >= HUB_MSOS20_MAX_DEPTH {
        HubDescLog(Ctx, StepCode, FALSE);
        return FALSE;
    }

    /* QUIRK: what a subset holds is checked into a private record, then dropped */
    RtlZeroMemory!(core::ptr::addr_of_mut!(Private) as *mut core::ffi::c_void, core::mem::size_of::<HubMsOs20Info>());

    Cursor = (Subset as PUCHAR).add(core::mem::size_of::<HubMsOs20Subset>()) as *mut HubMsOs20Common;
    while !Cursor.is_null() {
        let Type: ULONG = (*Cursor).wDescriptorType as ULONG;

        if Type <= HUB_MSOS20_TYPE_CCGP {
            if MsOs20AllowedIn(Function, Type) == 0 {
                if Function != 0 {
                    HubDescLog(Ctx, HubDescCode_FunctionSubsetMisplacedFeature, FALSE);
                    Valid = FALSE;
                } else {
                    HubDescLog(Ctx, HubDescCode_ConfigSubsetMisplacedFeature, TRUE);
                }
            }

            /* Skip a first entry that runs past the subset; the step below fails it */
            if (Cursor as PUCHAR).add((*Cursor).wLength as usize) <= SubsetEnd
                && CheckMsOs20Feature(Ctx, core::ptr::addr_of_mut!(Private), Cursor, SubsetEnd, Depth + 1) == 0
            {
                Valid = FALSE;
            }
        }

        if HubDescNextMsOs20(SubsetEnd, core::ptr::addr_of_mut!(Cursor)) == 0 {
            HubDescLog(Ctx, StepCode, FALSE);
            return FALSE;
        }
    }

    if Valid != 0 {
        (*Info).Flags |= if Function != 0 { HUB_MSOS20_FUNCTION_SUBSET } else { HUB_MSOS20_CONFIG_SUBSET };
    }

    return Valid;
}
unsafe extern "system" fn CheckMsOs20Id(Ctx: *const HubDescContext, Id: *const UCHAR) -> BOOLEAN {
    let mut Ended: BOOLEAN = FALSE;
    let mut i: ULONG;

    i = 0;
    while i < 8 {
        if Ended != 0 && *Id.add(i as usize) != 0 {
            HubDescLog(Ctx, HubDescCode_MsOs20CompatibleIdAfterNull, FALSE);
            return FALSE;
        }

        if *Id.add(i as usize) == 0 {
            Ended = TRUE;
        } else if IsMsOsIdChar(*Id.add(i as usize)) == 0 {
            HubDescLog(Ctx, HubDescCode_MsOs20CompatibleIdLength, FALSE);
            return FALSE;
        }

        i += 1;
    }

    return TRUE;
}

unsafe extern "system" fn CheckMsOs20CompatibleId(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common) -> BOOLEAN {
    let Id: *mut HubMsOs20CompatibleId = Desc as *mut HubMsOs20CompatibleId;
    let mut Valid: BOOLEAN = TRUE;

    if (*Info).Flags & HUB_MSOS20_COMPATIBLE_ID != 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20MultipleCompatibleId, FALSE);
        Valid = FALSE;
    }

    if (*Id).wLength as usize != core::mem::size_of::<HubMsOs20CompatibleId>() {
        HubDescLog(Ctx, HubDescCode_MsOs20CompatibleIdLength, FALSE);
        return FALSE;
    }

    if CheckMsOs20Id(Ctx, core::ptr::addr_of!((*Id).CompatibleId) as *const UCHAR) == 0
        || CheckMsOs20Id(Ctx, core::ptr::addr_of!((*Id).SubCompatibleId) as *const UCHAR) == 0
    {
        return FALSE;
    }

    if Valid != 0 {
        (*Info).CompatibleId = Id;
        (*Info).Flags |= HUB_MSOS20_COMPATIBLE_ID;
    }

    return Valid;
}

unsafe extern "system" fn CheckMsOs20Registry(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common) -> BOOLEAN {
    let Reg: *mut HubMsOs20Registry = Desc as *mut HubMsOs20Registry;
    let Total: ULONG = (*Reg).wLength as ULONG;
    let mut NameLength: ULONG;
    let mut DataLength: USHORT = 0;

    /* Header, a one character name, the data length and one data byte */
    if Total < (core::mem::size_of::<HubMsOs20Registry>() as ULONG + core::mem::size_of::<WCHAR>() as ULONG + core::mem::size_of::<USHORT>() as ULONG + 1) {
        HubDescLog(Ctx, HubDescCode_MsOs20RegistryTooSmall, FALSE);
        return FALSE;
    }

    NameLength = (*Reg).wPropertyNameLength as ULONG;
    if Total < (core::mem::size_of::<HubMsOs20Registry>() as ULONG + NameLength + core::mem::size_of::<USHORT>() as ULONG + 1) {
        HubDescLog(Ctx, HubDescCode_MsOs20RegistryNameTooLarge, FALSE);
        return FALSE;
    }

    if NameLength == 0 || (NameLength % (core::mem::size_of::<WCHAR>() as ULONG)) != 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20RegistryNameOddOrZero, FALSE);
        return FALSE;
    }

    RtlCopyMemory!(
        core::ptr::addr_of_mut!(DataLength) as *mut core::ffi::c_void,
        (Reg as *mut u8).add(core::mem::size_of::<HubMsOs20Registry>() + (NameLength as usize)) as *const core::ffi::c_void,
        core::mem::size_of::<USHORT>(),
    );
    if Total < (core::mem::size_of::<HubMsOs20Registry>() as ULONG + NameLength + core::mem::size_of::<USHORT>() as ULONG + DataLength as ULONG) {
        HubDescLog(Ctx, HubDescCode_MsOs20RegistryDataTooLarge, FALSE);
        return FALSE;
    }

    if DataLength == 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20RegistryDataZero, FALSE);
        return FALSE;
    }

    if (*Reg).wPropertyDataType < (REG_SZ as u16) || (*Reg).wPropertyDataType > (REG_MULTI_SZ as u16) {
        HubDescLog(Ctx, HubDescCode_MsOs20RegistryType, FALSE);
        return FALSE;
    }

    /* Any number of registry properties is fine */
    (*Info).Flags |= HUB_MSOS20_REGISTRY;
    return TRUE;
}

unsafe extern "system" fn CheckMsOs20ResumeTime(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common) -> BOOLEAN {
    let mut Resume: *mut HubMsOs20ResumeTime = Desc as *mut HubMsOs20ResumeTime;
    let mut Valid: BOOLEAN = TRUE;

    if ((*Info).Flags & HUB_MSOS20_RESUME_TIME) != 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20MultipleResumeTime, FALSE);
        Valid = FALSE;
    }

    if (*Resume).wLength as usize != core::mem::size_of::<HubMsOs20ResumeTime>() {
        HubDescLog(Ctx, HubDescCode_MsOs20ResumeTimeLength, FALSE);
        return FALSE;
    }

    if (*Resume).bResumeRecoveryTime > 10 {
        HubDescLog(Ctx, HubDescCode_MsOs20ResumeRecovery, FALSE);
        Valid = FALSE;
    }

    /* The hub drives resume signaling for at most 20 ms */
    if (*Resume).bResumeSignalingTime == 0 || (*Resume).bResumeSignalingTime > 20 {
        HubDescLog(Ctx, HubDescCode_MsOs20ResumeSignaling, TRUE);
    }

    if Valid != 0 {
        (*Info).ResumeTime = Resume;
        (*Info).Flags |= HUB_MSOS20_RESUME_TIME;
    }

    return Valid;
}
unsafe extern "system" fn CheckMsOs20ModelId(
    Ctx: *const HubDescContext,
    Info: *mut HubMsOs20Info,
    Desc: *mut HubMsOs20Common,
) -> BOOLEAN {
    let Model: *mut HubMsOs20ModelId = Desc as *mut HubMsOs20ModelId;

    if ((*Info).Flags & HUB_MSOS20_MODEL_ID) != 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20MultipleModelId, FALSE);
        return FALSE;
    }

    if (*Model).wLength as usize != core::mem::size_of::<HubMsOs20ModelId>() {
        HubDescLog(Ctx, HubDescCode_MsOs20ModelIdLength, FALSE);
        return FALSE;
    }

    if IsAllZero(
        (*Model).ModelId.as_mut_ptr() as *const core::ffi::c_void,
        core::mem::size_of::<[UCHAR; 16]>() as ULONG,
    ) != 0
    {
        HubDescLog(Ctx, HubDescCode_MsOs20ModelIdZero, FALSE);
        return FALSE;
    }

    (*Info).ModelId = Model;
    (*Info).Flags |= HUB_MSOS20_MODEL_ID;
    TRUE
}
unsafe extern "system" fn CheckMsOs20Ccgp(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common) -> BOOLEAN {
    if ((*Info).Flags & HUB_MSOS20_CCGP) != 0 {
        HubDescLog(Ctx, HubDescCode_MsOs20MultipleCcgp, FALSE);
        return FALSE;
    }

    if ((*Desc).wLength as usize) != core::mem::size_of::<HubMsOs20Ccgp>() {
        HubDescLog(Ctx, HubDescCode_MsOs20CcgpLength, FALSE);
        return FALSE;
    }

    (*Info).Ccgp = Desc as *mut HubMsOs20Ccgp;
    (*Info).Flags |= HUB_MSOS20_CCGP;
    return TRUE;
}
unsafe extern "system" fn CheckMsOs20Feature(Ctx: *const HubDescContext, Info: *mut HubMsOs20Info, Desc: *mut HubMsOs20Common, End: PUCHAR, Depth: ULONG) -> BOOLEAN {
    unsafe {
        match ((*Desc).wDescriptorType) as u32 {
            HUB_MSOS20_TYPE_SET_HEADER => {
                return CheckMsOs20SetHeader(Ctx, Info, Desc);
            }

            HUB_MSOS20_TYPE_CONFIG_SUBSET | HUB_MSOS20_TYPE_FUNCTION_SUBSET => {
                return CheckMsOs20Subset(Ctx, Info, Desc, End, Depth);
            }

            HUB_MSOS20_TYPE_COMPATIBLE_ID => {
                return CheckMsOs20CompatibleId(Ctx, Info, Desc);
            }

            HUB_MSOS20_TYPE_REGISTRY => {
                return CheckMsOs20Registry(Ctx, Info, Desc);
            }

            HUB_MSOS20_TYPE_RESUME_TIME => {
                return CheckMsOs20ResumeTime(Ctx, Info, Desc);
            }

            HUB_MSOS20_TYPE_MODEL_ID => {
                return CheckMsOs20ModelId(Ctx, Info, Desc);
            }

            HUB_MSOS20_TYPE_CCGP => {
                return CheckMsOs20Ccgp(Ctx, Info, Desc);
            }

            _ => {
                return TRUE;
            }
        }
    }
}
unsafe extern "system" fn WalkMsOs20Set(Ctx: *const HubDescContext, Set: PVOID, Length: ULONG, SetInfo: *const HubMsOs20SetInfo, Info: *mut HubMsOs20Info) -> BOOLEAN {
    let Header: *mut HubMsOs20SetHeader = Set as *mut HubMsOs20SetHeader;
    let mut Cursor: *mut HubMsOs20Common;
    let mut End: PUCHAR;
    let mut Valid: BOOLEAN = TRUE;

    if Length != (*SetInfo).wLength as ULONG {
        HubDescLog(Ctx, HubDescCode_MsOs20BytesVsSetInfo, FALSE);
        return FALSE;
    }

    if Length < core::mem::size_of::<HubMsOs20SetHeader>() as ULONG {
        HubDescLog(Ctx, HubDescCode_MsOs20BytesTooSmall, FALSE);
        return FALSE;
    }

    if (*Header).wLength as usize != core::mem::size_of::<HubMsOs20SetHeader>() {
        HubDescLog(Ctx, HubDescCode_MsOs20HeaderLength, FALSE);
        return FALSE;
    }

    if (*Header).wTotalLength != (*SetInfo).wLength {
        HubDescLog(Ctx, HubDescCode_MsOs20TotalLengthMismatch, FALSE);
        return FALSE;
    }

    if (*Header).dwWindowsVersion > (*SetInfo).dwWindowsVersion {
        HubDescLog(Ctx, HubDescCode_MsOs20VersionMismatch, FALSE);
        return FALSE;
    }

    /* The walk starts at the set header itself */
    End = (Header as PUCHAR).add((*Header).wTotalLength as usize);
    Cursor = Header as *mut HubMsOs20Common;
    while !Cursor.is_null() {
        let Type: ULONG = (*Cursor).wDescriptorType as ULONG;

        if Type <= HUB_MSOS20_TYPE_CCGP {
            if CheckMsOs20Feature(Ctx, Info, Cursor, End, 0) == 0 {
                Valid = FALSE;
            }

            /* Top level features must come before any subset */
            if Type != HUB_MSOS20_TYPE_CONFIG_SUBSET
                && Type != HUB_MSOS20_TYPE_FUNCTION_SUBSET
                && ((*Info).Flags & (HUB_MSOS20_CONFIG_SUBSET | HUB_MSOS20_FUNCTION_SUBSET)) != 0
            {
                HubDescLog(Ctx, HubDescCode_MsOs20FeatureOutOfOrder, FALSE);
                Valid = FALSE;
            }
        }

        if HubDescNextMsOs20(End, core::ptr::addr_of_mut!(Cursor)) == 0 {
            HubDescLog(Ctx, HubDescCode_MsOs20PastEnd, FALSE);
            return FALSE;
        }
    }

    return Valid;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheckMsOs20Set(Context: *const HubDescContext, Set: PVOID, Length: ULONG, SetInfo: *const HubMsOs20SetInfo, Info: *mut HubMsOs20Info) -> BOOLEAN {
    if WalkMsOs20Set(Context, Set, Length, SetInfo, Info) != 0 {
        return TRUE;
    }

    /* QUIRK: this also drops the set info and alternate enumeration bits from the BOS */
    (*Info).Flags = 0;
    return FALSE;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheck20Hub(Context: *const HubDescContext, Descriptor: PUSB_HUB_DESCRIPTOR, Length: ULONG) -> BOOLEAN {
    let mut Result: Verdict = Verdict_Ok;
    let Fixed: ULONG = core::mem::offset_of!(USB_HUB_DESCRIPTOR, bRemoveAndPowerMask) as ULONG;
    let mut Ports: ULONG = 0;
    let mut RemovableBytes: ULONG = 0;
    let mut PowerBytes: ULONG = 0;
    let mut Expected: ULONG = 0;
    let mut Used: ULONG = 0;
    let mut Spare: UCHAR = 0;
    let mut i: ULONG = 0;

    if Descriptor.is_null() {
        HubDescLog(Context, HubDescCode_Hub20Null, FALSE);
        return FALSE;
    }

    if Length < Fixed {
        HubDescLog(Context, HubDescCode_Hub20BufferTooSmall, FALSE);
        return FALSE;
    }

    Ports = (*Descriptor).bNumberOfPorts as ULONG;
    if Ports == 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20NoPorts, Gate_Always);
    }

    /* DeviceRemovable has a reserved bit 0 plus one bit per port; the power mask is legacy */
    RemovableBytes = (Ports + 8) / 8;
    PowerBytes = (Ports + 7) / 8;
    Expected = Fixed + RemovableBytes + PowerBytes;

    if ((*Descriptor).bDescriptorLength as ULONG) < Expected {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20LengthTooSmall, Gate_NewRule);
    }

    if ((*Descriptor).bDescriptorLength as ULONG) > Expected {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20LengthTooLarge, Gate_Versioned);
    }

    if (*Descriptor).bDescriptorType as ULONG != USB_20_HUB_DESCRIPTOR_TYPE {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20WrongType, Gate_NewRule);
    }

    if ((*Descriptor).wHubCharacteristics as ULONG & 0x0002) != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20CharacteristicsReserved, Gate_Reserved);
    }

    if ((*Descriptor).wHubCharacteristics as ULONG & 0xFF00) != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20CharacteristicsReserved, Gate_Reserved);
    }

    if ((*Descriptor).bRemoveAndPowerMask[0 as usize] as ULONG & 0x01) != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20RemovableReserved, Gate_Reserved);
    }

    /* Bits past the last port in the last DeviceRemovable byte */
    Used = (Ports + 1) % 8;
    if Used != 0 {
        Spare = ((0xFF << Used) as UCHAR);
        if ((*Descriptor).bRemoveAndPowerMask[(RemovableBytes - 1) as usize] & Spare) != 0 {
            Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20RemovableMissingPort, Gate_Versioned);
        }
    }

    i = 0;
    while i < PowerBytes {
        if (*Descriptor).bRemoveAndPowerMask[(RemovableBytes + i) as usize] as ULONG != 0xFF {
            Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub20PowerMaskNotOnes, Gate_Versioned);
        }
        i += 1;
    }

    return (Result == Verdict_Ok) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescCheck30Hub(
    Context: *const HubDescContext,
    Descriptor: PUSB_30_HUB_DESCRIPTOR,
    Length: ULONG,
) -> BOOLEAN {
    let mut Result = Verdict_Ok;
    let mut Ports: ULONG;
    let mut Spare: ULONG;

    if Descriptor.is_null() {
        DPRINT1!("Hub %p has no SuperSpeed hub descriptor\n", (*Context).LogContext);
        return FALSE;
    }

    if Length < core::mem::size_of::<USB_COMMON_DESCRIPTOR>() as ULONG {
        HubDescLog(Context, HubDescCode_Hub30BufferTooSmall, FALSE);
        return FALSE;
    }

    if ((*Descriptor).bLength as usize) < core::mem::size_of::<USB_30_HUB_DESCRIPTOR>() {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30LengthTooSmall, Gate_Always);
    }

    if ((*Descriptor).bLength as usize) > core::mem::size_of::<USB_30_HUB_DESCRIPTOR>() {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30LengthTooLarge, Gate_Versioned);
    }

    if (*Descriptor).bDescriptorType != (USB_30_HUB_DESCRIPTOR_TYPE as u8) {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30WrongType, Gate_Always);
    }

    Ports = (*Descriptor).bNumberOfPorts as ULONG;
    if Ports > 15 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30TooManyPorts, Gate_Always);
    }

    if Ports == 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30NoPorts, Gate_Always);
    }

    if (*Descriptor).wHubCharacteristics & 0x0002 != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30CharacteristicsReserved, Gate_Reserved);
    }

    if (*Descriptor).wHubCharacteristics & 0xFFE0 != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30CharacteristicsReserved, Gate_Reserved);
    }

    if (*Descriptor).bHubHdrDecLat >= 11 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30DecodeLatencyReserved, Gate_Versioned);
    }

    if (*Descriptor).DeviceRemovable & 0x0001 != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30RemovableReserved, Gate_Reserved);
    }

    /* Bits above the last port; with 15 or more ports none are left */
    Spare = if Ports + 1 < 16 {
        (0xFFFF << (Ports + 1)) & 0xFFFF
    } else {
        0
    };
    if (*Descriptor).DeviceRemovable as ULONG & Spare != 0 {
        Note(Context, core::ptr::addr_of_mut!(Result), HubDescCode_Hub30RemovableMissingPort, Gate_Versioned);
    }

    (Result == Verdict_Ok) as BOOLEAN
}

#[no_mangle]
pub unsafe extern "system" fn HubDescFind(Buffer: PVOID, TotalLength: ULONG, Position: PVOID, Type: UCHAR) -> PUSB_COMMON_DESCRIPTOR {
    let End: PUCHAR = (Buffer as PUCHAR).add(TotalLength as usize);
    let mut At: PUCHAR = Position as PUCHAR;

    /* bLength is trusted; only the two header bytes are kept inside the buffer */
    while At.add(core::mem::size_of::<USB_COMMON_DESCRIPTOR>()) <= End {
        let Desc: PUSB_COMMON_DESCRIPTOR = At as PUSB_COMMON_DESCRIPTOR;

        if (*Desc).bLength == 0 {
            return core::ptr::null_mut();
        }

        if (*Desc).bDescriptorType == Type {
            return Desc;
        }

        At = At.add((*Desc).bLength as usize);
    }

    core::ptr::null_mut()
}
unsafe extern "system" fn FieldMatches(Wanted: i32, Actual: u8) -> BOOLEAN {
    return (Wanted == -1 || Wanted == (Actual as i32)) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubDescFindInterface(
    Config: PUSB_CONFIGURATION_DESCRIPTOR,
    Position: PVOID,
    Number: LONG,
    Alternate: LONG,
    Class: LONG,
    SubClass: LONG,
    Protocol: LONG,
    HasAlternates: PBOOLEAN,
) -> PUSB_INTERFACE_DESCRIPTOR {
    let mut Match: PUSB_INTERFACE_DESCRIPTOR = core::ptr::null_mut();
    let mut Next: PUSB_INTERFACE_DESCRIPTOR = core::ptr::null_mut();
    let mut SameNumber: ULONG = 0;
    let mut At: PUCHAR = Position as PUCHAR;

    if !HasAlternates.is_null() {
        *HasAlternates = FALSE;
    }

    if ((*Config).bLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
        || (*Config).bDescriptorType != (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8)
        || ((*Config).wTotalLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
    {
        return core::ptr::null_mut();
    }

    loop {
        Match = HubDescFind(
            Config as PVOID,
            (*Config).wTotalLength as ULONG,
            At as PVOID,
            (USB_INTERFACE_DESCRIPTOR_TYPE) as UCHAR,
        ) as PUSB_INTERFACE_DESCRIPTOR;
        if Match.is_null() {
            return core::ptr::null_mut();
        }

        /* Only the 2 byte header is known to be inside wTotalLength */
        if (Match as PUCHAR).add(core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>())
            > (Config as PUCHAR).add((*Config).wTotalLength as usize)
        {
            return core::ptr::null_mut();
        }

        At = (Match as PUCHAR).add((*Match).bLength as usize);

        /* Every interface with the requested number counts, matching or not */
        if Number != -1 && ((*Match).bInterfaceNumber as LONG) == Number {
            SameNumber += 1;
        }

        if FieldMatches(Number, (*Match).bInterfaceNumber) != 0
            && FieldMatches(Alternate, (*Match).bAlternateSetting) != 0
            && FieldMatches(Class, (*Match).bInterfaceClass) != 0
            && FieldMatches(SubClass, (*Match).bInterfaceSubClass) != 0
            && FieldMatches(Protocol, (*Match).bInterfaceProtocol) != 0
        {
            break;
        }
    }

    if HasAlternates.is_null() {
        return Match;
    }

    /* QUIRK: only the very next interface is looked at, and never for a wildcard number */
    if SameNumber <= 1 {
        Next = HubDescFind(
            Config as PVOID,
            (*Config).wTotalLength as ULONG,
            At as PVOID,
            (USB_INTERFACE_DESCRIPTOR_TYPE) as UCHAR,
        ) as PUSB_INTERFACE_DESCRIPTOR;
        if !Next.is_null()
            && Number != -1
            && (Next as PUCHAR).add(core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>())
                <= (Config as PUCHAR).add((*Config).wTotalLength as usize)
            && ((*Next).bInterfaceNumber as LONG) == Number
        {
            SameNumber += 1;
        }
    }

    if SameNumber > 1 {
        *HasAlternates = TRUE;
    }

    return Match;
}

impl ConfigWalk {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl BosWalk {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
