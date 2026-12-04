use crate::prelude::*;
use ntkrnl_sys::ddk::{IoGetConfigurationInformation, PCM_FULL_RESOURCE_DESCRIPTOR, PCM_PARTIAL_RESOURCE_DESCRIPTOR, PCM_PARTIAL_RESOURCE_LIST, PCM_RESOURCE_LIST, PCONFIGURATION_INFORMATION};
use core::ffi::c_void;

unsafe extern "C" fn InitializeConfiguration(
    mut PortConfig: PPORT_CONFIGURATION_INFORMATION,
    mut InitData: PHW_INITIALIZATION_DATA,
    mut BusNumber: ULONG,
    mut SlotNumber: ULONG,
) -> NTSTATUS {
    let mut ConfigInfo: PCONFIGURATION_INFORMATION;
    let mut i: ULONG;

    DPRINT1!("InitializeConfiguration(%p %p %lu %lu)\n",
            PortConfig, InitData, BusNumber, SlotNumber);

    /* Get the configurration information */
    ConfigInfo = IoGetConfigurationInformation();

    /* Initialize the port configuration */
    RtlZeroMemory!(PortConfig as *mut ::core::ffi::c_void,
                  core::mem::size_of::<PORT_CONFIGURATION_INFORMATION>() as SIZE_T);

    (*PortConfig).Length = core::mem::size_of::<PORT_CONFIGURATION_INFORMATION>() as ULONG;
    (*PortConfig).SystemIoBusNumber = BusNumber;
    (*PortConfig).SlotNumber = SlotNumber;
    (*PortConfig).AdapterInterfaceType = (*InitData).AdapterInterfaceType;

    (*PortConfig).MaximumTransferLength = SP_UNINITIALIZED_VALUE;
    (*PortConfig).DmaChannel = SP_UNINITIALIZED_VALUE;
    (*PortConfig).DmaPort = SP_UNINITIALIZED_VALUE;

    (*PortConfig).InterruptMode = LevelSensitive as _;

    (*PortConfig).Master = TRUE as BOOLEAN;
    (*PortConfig).AtdiskPrimaryClaimed = (*ConfigInfo).AtDiskPrimaryAddressClaimed;
    (*PortConfig).AtdiskSecondaryClaimed = (*ConfigInfo).AtDiskSecondaryAddressClaimed;
    (*PortConfig).Dma32BitAddresses = TRUE as BOOLEAN;
    (*PortConfig).DemandMode = FALSE as BOOLEAN;
    (*PortConfig).MapBuffers = (*InitData).MapBuffers;

    (*PortConfig).NeedPhysicalAddresses = TRUE as BOOLEAN;
    (*PortConfig).TaggedQueuing = TRUE as BOOLEAN;
    (*PortConfig).AutoRequestSense = TRUE as BOOLEAN;
    (*PortConfig).MultipleRequestPerLu = TRUE as BOOLEAN;
    (*PortConfig).ReceiveEvent = (*InitData).ReceiveEvent;
    (*PortConfig).RealModeInitialized = FALSE as BOOLEAN;
    (*PortConfig).BufferAccessScsiPortControlled = TRUE as BOOLEAN;
    (*PortConfig).MaximumNumberOfTargets = SCSI_MAXIMUM_TARGETS_PER_BUS as UCHAR;

    (*PortConfig).SpecificLuExtensionSize = (*InitData).SpecificLuExtensionSize;
    (*PortConfig).SrbExtensionSize = (*InitData).SrbExtensionSize;
    (*PortConfig).MaximumNumberOfLogicalUnits = SCSI_MAXIMUM_LOGICAL_UNITS as UCHAR;
    (*PortConfig).WmiDataProvider = TRUE as BOOLEAN;

    (*PortConfig).NumberOfAccessRanges = (*InitData).NumberOfAccessRanges;
    DPRINT1!("NumberOfAccessRanges: %lu\n", (*PortConfig).NumberOfAccessRanges);
    if (*PortConfig).NumberOfAccessRanges != 0 as ULONG
    {
        (*PortConfig).AccessRanges = ExAllocatePoolWithTag(NonPagedPool,
            ((*PortConfig).NumberOfAccessRanges as SIZE_T)
                .wrapping_mul(core::mem::size_of::<ACCESS_RANGE>() as SIZE_T),
            TAG_ACCRESS_RANGE as ULONG) as _;
        if (*PortConfig).AccessRanges.is_null() {
            return STATUS_NO_MEMORY;
        }

        RtlZeroMemory!((*PortConfig).AccessRanges as *mut ::core::ffi::c_void,
                      ((*PortConfig).NumberOfAccessRanges as SIZE_T)
                          .wrapping_mul(core::mem::size_of::<ACCESS_RANGE>() as SIZE_T));
    }

    i = 0;
    while i < RTL_NUMBER_OF!((*PortConfig).InitiatorBusId) as ULONG
    {
        (*PortConfig).InitiatorBusId[i as usize] = SP_UNINITIALIZED_VALUE as CCHAR;
        i = i.wrapping_add(1);
    }

    /* Default per-adapter outstanding IO limit, as per storport documentation. */
    (*PortConfig).MaxNumberOfIO = 1000;

    /* Only a Win8 or later init data block carries the request format flags */
    (*PortConfig).SrbType = SRB_TYPE_SCSI_REQUEST_BLOCK as UCHAR;
    if (*InitData).HwInitializationDataSize as usize
        >= RTL_SIZEOF_THROUGH_FIELD!(HW_INITIALIZATION_DATA, SrbTypeFlags) as usize
        && TEST_FLAG!((*InitData).SrbTypeFlags, SRB_TYPE_FLAG_STORAGE_REQUEST_BLOCK)
    {
        (*PortConfig).SrbType = SRB_TYPE_STORAGE_REQUEST_BLOCK as UCHAR;
    }

    /* Bus, target and LUN is the only addressing we hand out */
    (*PortConfig).AddressType = STORAGE_ADDRESS_TYPE_BTL8 as UCHAR;

    DPRINT1!("SrbType: %u\n", (*PortConfig).SrbType as ::core::ffi::c_int);

    return STATUS_SUCCESS;
}

unsafe extern "C" fn AssignResourcesToConfiguration(
    mut PortConfiguration: PPORT_CONFIGURATION_INFORMATION,
    mut ResourceList: PCM_RESOURCE_LIST,
    mut NumberOfAccessRanges: ULONG,
) {
    let mut FullDescriptor: PCM_FULL_RESOURCE_DESCRIPTOR = core::ptr::null_mut();
    let mut PartialDescriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR = core::ptr::null_mut();
    let mut PartialResourceList: PCM_PARTIAL_RESOURCE_LIST = core::ptr::null_mut();
    let mut AccessRange: PACCESS_RANGE = core::ptr::null_mut();
    let mut i: INT = 0;
    let mut j: INT = 0;
    let mut RangeNumber: ULONG = 0;
    let mut Interrupt: ULONG = 0;
    let mut Dma: ULONG = 0;

    DPRINT1!(
        "AssignResourceToConfiguration(%p %p %lu)\n",
        PortConfiguration,
        ResourceList,
        NumberOfAccessRanges
    );

    /* A virtual miniport sits on a bus that hands out no resources at all */
    if ResourceList.is_null() {
        return;
    }

    FullDescriptor = (core::ptr::addr_of_mut!((*ResourceList).List) as *mut CM_FULL_RESOURCE_DESCRIPTOR)
        .offset(0 as isize) as PCM_FULL_RESOURCE_DESCRIPTOR;
    i = 0;
    while (i as ULONG) < (*ResourceList).Count {
        PartialResourceList =
            core::ptr::addr_of_mut!((*FullDescriptor).PartialResourceList) as PCM_PARTIAL_RESOURCE_LIST;

        j = 0;
        while (j as ULONG) < (*PartialResourceList).Count {
            PartialDescriptor = (core::ptr::addr_of_mut!((*PartialResourceList).PartialDescriptors)
                as *mut CM_PARTIAL_RESOURCE_DESCRIPTOR)
                .offset(j as isize) as PCM_PARTIAL_RESOURCE_DESCRIPTOR;

            match (*PartialDescriptor).Type as ::core::ffi::c_int {
                __c if __c == CmResourceTypePort as _ => {
                    DPRINT1!(
                        "Port: 0x%I64x (0x%lx)\n",
                        (*PartialDescriptor).u.Port.Start.QuadPart,
                        (*PartialDescriptor).u.Port.Length
                    );
                    if RangeNumber < NumberOfAccessRanges {
                        AccessRange = (&raw mut *(*PortConfiguration).AccessRanges as *mut ACCESS_RANGE)
                            .offset(RangeNumber as isize);
                        (*AccessRange).RangeStart = (*PartialDescriptor).u.Port.Start;
                        (*AccessRange).RangeLength = (*PartialDescriptor).u.Port.Length;
                        (*AccessRange).RangeInMemory = FALSE;
                        RangeNumber = RangeNumber.wrapping_add(1);
                    }
                }

                __c if __c == CmResourceTypeMemory as _ => {
                    DPRINT1!(
                        "Memory: 0x%I64x (0x%lx)\n",
                        (*PartialDescriptor).u.Memory.Start.QuadPart,
                        (*PartialDescriptor).u.Memory.Length
                    );
                    if RangeNumber < NumberOfAccessRanges {
                        AccessRange = (&raw mut *(*PortConfiguration).AccessRanges as *mut ACCESS_RANGE)
                            .offset(RangeNumber as isize);
                        (*AccessRange).RangeStart = (*PartialDescriptor).u.Memory.Start;
                        (*AccessRange).RangeLength = (*PartialDescriptor).u.Memory.Length;
                        (*AccessRange).RangeInMemory = TRUE;
                        RangeNumber = RangeNumber.wrapping_add(1);
                    }
                }

                __c if __c == CmResourceTypeInterrupt as _ => {
                    let mut Mode: KINTERRUPT_MODE = LevelSensitive;
                    let mut Level: ULONG = 0;
                    let mut Vector: ULONG = 0;

                    /* A message interrupt is always edge triggered and has no line */
                    if TEST_FLAG!((*PartialDescriptor).Flags as ULONG, CM_RESOURCE_INTERRUPT_MESSAGE) {
                        Mode = Latched;
                        Level = 0;
                        Vector = (*(&raw const (*PartialDescriptor).u as *const CM_MESSAGE_INTERRUPT_RAW)).Vector;

                        DPRINT1!(
                            "Message interrupt: %u messages  Vector %lu\n",
                            (*(&raw const (*PartialDescriptor).u as *const CM_MESSAGE_INTERRUPT_RAW)).MessageCount as ULONG,
                            Vector
                        );
                    } else {
                        if TEST_FLAG!((*PartialDescriptor).Flags as ULONG, CM_RESOURCE_INTERRUPT_LATCHED) {
                            Mode = Latched;
                        } else {
                            Mode = LevelSensitive;
                        }

                        Level = (*PartialDescriptor).u.Interrupt.Level;
                        Vector = (*PartialDescriptor).u.Interrupt.Vector;

                        DPRINT1!("Interrupt: Level %lu  Vector %lu\n", Level, Vector);
                    }

                    if Interrupt == 0 {
                        (*PortConfiguration).BusInterruptLevel = Level;
                        (*PortConfiguration).BusInterruptVector = Vector;
                        (*PortConfiguration).InterruptMode = Mode;
                    } else if Interrupt == 1 {
                        (*PortConfiguration).BusInterruptLevel2 = Level;
                        (*PortConfiguration).BusInterruptVector2 = Vector;
                        (*PortConfiguration).InterruptMode2 = Mode;
                    }
                    Interrupt = Interrupt.wrapping_add(1);
                }

                __c if __c == CmResourceTypeDma as _ => {
                    DPRINT1!(
                        "Dma: Channel: %lu  Port: %lu\n",
                        (*PartialDescriptor).u.Dma.Channel,
                        (*PartialDescriptor).u.Dma.Port
                    );
                    if Dma == 0 {
                        (*PortConfiguration).DmaChannel = (*PartialDescriptor).u.Dma.Channel;
                        (*PortConfiguration).DmaPort = (*PartialDescriptor).u.Dma.Port;

                        if ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_8) != 0 {
                            (*PortConfiguration).DmaWidth = Width8Bits;
                        } else if ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_16) != 0
                            || ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_8_AND_16) != 0
                        {
                            (*PortConfiguration).DmaWidth = Width16Bits;
                        } else if ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_32) != 0 {
                            (*PortConfiguration).DmaWidth = Width32Bits;
                        }
                    } else if Dma == 1 {
                        (*PortConfiguration).DmaChannel2 = (*PartialDescriptor).u.Dma.Channel;
                        (*PortConfiguration).DmaPort2 = (*PartialDescriptor).u.Dma.Port;

                        if ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_8) != 0 {
                            (*PortConfiguration).DmaWidth2 = Width8Bits;
                        } else if ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_16) != 0
                            || ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_8_AND_16) != 0
                        {
                            (*PortConfiguration).DmaWidth2 = Width16Bits;
                        } else if ((*PartialDescriptor).Flags as ULONG & CM_RESOURCE_DMA_32) != 0 {
                            (*PortConfiguration).DmaWidth2 = Width32Bits;
                        }
                    }
                    Dma = Dma.wrapping_add(1);
                }

                _ => {
                    DPRINT1!("Other: %u\n", (*PartialDescriptor).Type as ::core::ffi::c_int);
                }
            }
            j += 1;
        }

        /* Advance to next CM_FULL_RESOURCE_DESCRIPTOR block in memory. */
        FullDescriptor = (core::ptr::addr_of_mut!((*FullDescriptor).PartialResourceList.PartialDescriptors)
            as *mut CM_PARTIAL_RESOURCE_DESCRIPTOR)
            .offset((*FullDescriptor).PartialResourceList.Count as isize)
            as PCM_FULL_RESOURCE_DESCRIPTOR;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn MiniportInitialize(
    Miniport: PMINIPORT,
    DeviceExtension: PFDO_DEVICE_EXTENSION,
    InitData: PHW_INITIALIZATION_DATA,
) -> NTSTATUS {
    let mut MiniportExtension: PMINIPORT_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut Size: ULONG = 0;
    let mut Status: NTSTATUS = 0;

    DPRINT1!(
        "MiniportInitialize(%p %p %p)\n",
        Miniport,
        DeviceExtension,
        InitData
    );

    (*Miniport).DeviceExtension = DeviceExtension;
    (*Miniport).InitData = InitData;

    /* Win7 virtual miniports used a shorter structure, Win8 ones set a feature flag */
    (*Miniport).IsVirtual = (((*InitData).HwInitializationDataSize == HW_INIT_DATA_SIZE_VIRTUAL_LEGACY)
        || (((*InitData).HwInitializationDataSize as usize
            == core::mem::size_of::<HW_INITIALIZATION_DATA>())
            && (((*InitData).FeatureSupport & (STOR_FEATURE_VIRTUAL_MINIPORT as ULONG)) != 0)))
        as BOOLEAN;
    DPRINT1!(
        "Miniport is %s\n",
        if (*Miniport).IsVirtual != 0 {
            b"virtual\0".as_ptr() as *const i8
        } else {
            b"physical\0".as_ptr() as *const i8
        }
    );

    /* Calculate the miniport device extension size */
    Status = RtlULongAdd(
        core::mem::size_of::<MINIPORT_DEVICE_EXTENSION>() as ULONG,
        (*(*Miniport).InitData).DeviceExtensionSize,
        core::ptr::addr_of_mut!(Size),
    );
    if !NT_SUCCESS(Status) {
        DPRINT1!(
            "Invalid miniport extension size %lx\n",
            (*(*Miniport).InitData).DeviceExtensionSize
        );
        return Status;
    }

    /* Allocate and initialize the miniport device extension */
    MiniportExtension = ExAllocatePoolWithTag(
        NonPagedPool,
        Size as SIZE_T,
        TAG_MINIPORT_DATA as ULONG,
    ) as PMINIPORT_DEVICE_EXTENSION;
    if MiniportExtension.is_null() {
        return STATUS_NO_MEMORY;
    }

    RtlZeroMemory!(MiniportExtension as *mut core::ffi::c_void, Size as SIZE_T);

    (*MiniportExtension).Miniport = Miniport;
    (*Miniport).MiniportExtension = MiniportExtension;

    /* Initialize the port configuration */
    Status = InitializeConfiguration(
        core::ptr::addr_of_mut!((*Miniport).PortConfig),
        InitData,
        (*DeviceExtension).BusNumber,
        (*DeviceExtension).SlotNumber,
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    /* Assign the resources to the port configuration */
    AssignResourcesToConfiguration(
        core::ptr::addr_of_mut!((*Miniport).PortConfig),
        (*DeviceExtension).AllocatedResources,
        (*InitData).NumberOfAccessRanges,
    );

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn MiniportFindAdapter(Miniport: PMINIPORT) -> NTSTATUS {
    let DeviceExtension: PFDO_DEVICE_EXTENSION = (*Miniport).DeviceExtension as PFDO_DEVICE_EXTENSION;
    let mut Reserved: BOOLEAN = FALSE;
    let mut Result: ULONG;
    let mut Status: NTSTATUS;

    DPRINT1!("MiniportFindAdapter(%p)\n", Miniport);

    /* HwFindAdapter is typeless since Win8, a virtual miniport puts a PVIRTUAL_HW_FIND_ADAPTER there */
    if (*Miniport).IsVirtual != 0 {
        let FindAdapter: PVIRTUAL_HW_FIND_ADAPTER =
            core::mem::transmute::<PVOID, PVIRTUAL_HW_FIND_ADAPTER>((*(*Miniport).InitData).HwFindAdapter);

        Result = FindAdapter.unwrap_unchecked()(
            core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
            (*DeviceExtension).PhysicalDevice as PVOID,
            (*DeviceExtension).Device as PVOID,
            (*DeviceExtension).LowerDevice as PVOID,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*Miniport).PortConfig),
            core::ptr::addr_of_mut!(Reserved),
        );
    } else {
        let FindAdapter: PHW_FIND_ADAPTER =
            core::mem::transmute::<PVOID, PHW_FIND_ADAPTER>((*(*Miniport).InitData).HwFindAdapter);

        Result = FindAdapter.unwrap_unchecked()(
            core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*Miniport).PortConfig),
            core::ptr::addr_of_mut!(Reserved),
        );
    }
    DPRINT1!("HwFindAdapter() returned %lu\n", Result);

    /* Convert the result to a status code */
    match Result {
        SP_RETURN_NOT_FOUND => {
            DPRINT1!("SP_RETURN_NOT_FOUND\n");
            Status = STATUS_NOT_FOUND;
        }

        SP_RETURN_FOUND => {
            DPRINT1!("SP_RETURN_FOUND\n");
            Status = STATUS_SUCCESS;
        }

        SP_RETURN_ERROR => {
            DPRINT1!("SP_RETURN_ERROR\n");
            Status = STATUS_ADAPTER_HARDWARE_ERROR;
        }

        SP_RETURN_BAD_CONFIG => {
            DPRINT1!("SP_RETURN_BAD_CONFIG\n");
            Status = STATUS_DEVICE_CONFIGURATION_ERROR;
        }

        _ => {
            DPRINT1!("Unknown result: %lu\n", Result);
            Status = STATUS_INTERNAL_ERROR;
        }
    }

    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn MiniportHwInitialize(Miniport: PMINIPORT) -> NTSTATUS {
    let mut Result: BOOLEAN = 0;

    DPRINT!("MiniportHwInitialize(%p)\n", Miniport);

    /* Call the miniport HwInitialize routine */
    Result = (*(*Miniport).InitData)
        .HwInitialize
        .unwrap_unchecked()(
        &raw mut (*(*Miniport).MiniportExtension).HwDeviceExtension as PVOID,
    );
    DPRINT!("HwInitialize() returned %u\n", Result);

    return if Result != 0 {
        STATUS_SUCCESS
    } else {
        STATUS_UNSUCCESSFUL
    };
}
#[no_mangle]
pub unsafe extern "C" fn MiniportHwInterrupt(Miniport: PMINIPORT) -> BOOLEAN {
    let mut Result: BOOLEAN;

    DPRINT!("MiniportHwInterrupt(%p)\n", Miniport);

    Result = (*(*Miniport).InitData).HwInterrupt.unwrap_unchecked()(
        core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
    );
    DPRINT!("HwInterrupt() returned %u\n", Result);

    return Result;
}
#[no_mangle]
pub unsafe extern "C" fn MiniportStartIo(
    Miniport: PMINIPORT,
    Srb: PSCSI_REQUEST_BLOCK,
) -> BOOLEAN {
    let mut Result: BOOLEAN;

    DPRINT!("MiniportHwStartIo(%p %p)\n", Miniport, Srb);

    Result = (*(*Miniport).InitData).HwStartIo.unwrap_unchecked()(
        &raw mut (*(*Miniport).MiniportExtension).HwDeviceExtension as PVOID,
        Srb,
    );
    DPRINT!("HwStartIo() returned %u\n", Result);

    return Result;
}

#[no_mangle]
pub unsafe extern "system" fn MiniportAdapterControl(
    Miniport: PMINIPORT,
    ControlType: SCSI_ADAPTER_CONTROL_TYPE,
    Parameters: PVOID,
) -> SCSI_ADAPTER_CONTROL_STATUS {
    DPRINT!(
        "MiniportAdapterControl(%p %u %p)\n",
        Miniport,
        ControlType,
        Parameters
    );

    ASSERT!((ControlType as ULONG) < ScsiAdapterControlMax);
    if ((*Miniport).AdapterControlSupportedBitmap
        & ((1 as ULONG) << (ControlType as ULONG)))
        == 0
    {
        return ScsiAdapterControlUnsuccessful;
    }

    return (*(*Miniport).InitData).HwAdapterControl.unwrap_unchecked()(
        core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
        ControlType,
        Parameters,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MiniportFreeAdapterResources(Miniport: PMINIPORT) {
    if (*Miniport).MiniportExtension.is_null()
        || (*(*Miniport).InitData).HwInitializationDataSize as usize
            != core::mem::size_of::<_HW_INITIALIZATION_DATA>() as usize
        || (*(*Miniport).InitData).HwFreeAdapterResources.is_none()
    {
        return;
    }

    DPRINT1!("MiniportFreeAdapterResources(%p)\n", Miniport);

    (*(*Miniport).InitData)
        .HwFreeAdapterResources
        .unwrap_unchecked()(
        core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MiniportHwMSInterrupt(
    Miniport: PMINIPORT,
    MessageId: ULONG,
) -> BOOLEAN {
    let mut Result: BOOLEAN;

    DPRINT!("MiniportHwMSInterrupt(%p %lu)\n",
            Miniport, MessageId);

    Result = ((*Miniport).PortConfig.HwMSInterruptRoutine.unwrap_unchecked())(
        core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
        MessageId,
    );
    DPRINT!("HwMSInterruptRoutine() returned %u\n", Result);

    return Result;
}

#[no_mangle]
pub unsafe extern "system" fn MiniportQueryAdapterControl(Miniport: PMINIPORT) {
    let mut List: PSCSI_SUPPORTED_CONTROL_TYPE_LIST = core::ptr::null_mut();
    let mut Result: SCSI_ADAPTER_CONTROL_STATUS = ScsiAdapterControlSuccess;
    let mut Length: ULONG = 0;
    let mut Type: ULONG = 0;

    (*Miniport).AdapterControlSupportedBitmap = 0;

    if (*(*Miniport).InitData).HwAdapterControl.is_none() {
        return;
    }

    let _ = 0;
    Length = (core::mem::size_of::<_SCSI_SUPPORTED_CONTROL_TYPE_LIST>() as usize).wrapping_add(
        (ScsiAdapterControlMax as usize).wrapping_mul(core::mem::size_of::<BOOLEAN>()),
    ) as ULONG;

    List = ExAllocatePoolZero(
        NonPagedPool,
        Length as SIZE_T,
        TAG_MINIPORT_DATA,
    ) as PSCSI_SUPPORTED_CONTROL_TYPE_LIST;
    if List.is_null() {
        return;
    }

    (*List).MaxControlType = ScsiAdapterControlMax;

    Result = (*(*Miniport).InitData)
        .HwAdapterControl
        .unwrap_unchecked()(
        &raw mut (*(*Miniport).MiniportExtension).HwDeviceExtension as PVOID,
        ScsiQuerySupportedControlTypes,
        List as PVOID,
    );
    if Result == ScsiAdapterControlSuccess {
        Type = 0;
        while Type < ScsiAdapterControlMax {
            const _: () = assert!(ScsiAdapterControlMax as usize <= core::mem::size_of::<ULONG>() * 8); // RTL_BITS_OF(AdapterControlSupportedBitmap: ULONG)

            if *(&raw mut (*List).SupportedTypeList as *mut BOOLEAN).offset(Type as isize) != 0 {
                DPRINT1!("Adapter control %lu supported\n", Type);
                (*Miniport).AdapterControlSupportedBitmap |= 1 << Type;
            }
            Type = Type.wrapping_add(1);
        }
    }

    ExFreePoolWithTag(List as PVOID, TAG_MINIPORT_DATA);
}

#[no_mangle]
pub unsafe extern "system" fn MiniportQueryUnitControl(Miniport: PMINIPORT) {
    let mut List: PSCSI_SUPPORTED_CONTROL_TYPE_LIST = core::ptr::null_mut();
    let mut Result: SCSI_UNIT_CONTROL_STATUS;
    let mut Length: ULONG;
    let mut Type: ULONG;

    (*Miniport).UnitControlSupportedBitmap = 0;

    if (*(*Miniport).InitData).HwInitializationDataSize
        < RTL_SIZEOF_THROUGH_FIELD!(HW_INITIALIZATION_DATA, HwUnitControl) as ULONG
        || (*(*Miniport).InitData).HwUnitControl.is_none()
    {
        return;
    }

    let _elem_index: usize = 0 as usize;
    Length = (core::mem::size_of::<_SCSI_SUPPORTED_CONTROL_TYPE_LIST>() as usize)
        .wrapping_add(
            (ScsiUnitControlMax as usize)
                .wrapping_mul(core::mem::size_of::<BOOLEAN>() as usize),
        ) as ULONG;

    List = ExAllocatePoolZero(
        NonPagedPool,
        Length as SIZE_T,
        TAG_MINIPORT_DATA,
    ) as PSCSI_SUPPORTED_CONTROL_TYPE_LIST;
    if List.is_null() {
        return;
    }

    (*List).MaxControlType = ScsiUnitControlMax;

    Result = (*(*Miniport).InitData)
        .HwUnitControl
        .unwrap_unchecked()(
        &raw mut (*(*Miniport).MiniportExtension).HwDeviceExtension as PVOID,
        ScsiQuerySupportedUnitControlTypes,
        List as PVOID,
    );
    if Result == ScsiUnitControlSuccess {
        Type = 0;
        while Type < ScsiUnitControlMax {
            const _: () = assert!(ScsiUnitControlMax as usize <= core::mem::size_of::<ULONG>() * 8); // RTL_BITS_OF(UnitControlSupportedBitmap: ULONG)

            if *(&raw mut (*List).SupportedTypeList as *mut BOOLEAN).offset(Type as isize) != 0 {
                DPRINT1!("Unit control %lu supported\n", Type);
                (*Miniport).UnitControlSupportedBitmap |= (1 << Type) as ULONG;
            }
            Type = Type.wrapping_add(1);
        }
    }

    ExFreePoolWithTag(List as PVOID, TAG_MINIPORT_DATA);
}

#[no_mangle]
pub unsafe extern "system" fn MiniportUnitControl(
    Miniport: PMINIPORT,
    ControlType: SCSI_UNIT_CONTROL_TYPE,
    Parameters: PVOID,
) -> SCSI_UNIT_CONTROL_STATUS {
    DPRINT!("MiniportUnitControl(%p %u %p)\n", Miniport, ControlType, Parameters);

    ASSERT!((ControlType as u32) < ScsiUnitControlMax);
    if !(((*Miniport).UnitControlSupportedBitmap
        & (1 << (ControlType as u32))) != 0)
    {
        return ScsiUnitControlNotSupported;
    }

    return (*(*Miniport).InitData)
        .HwUnitControl
        .unwrap_unchecked()(
        core::ptr::addr_of_mut!((*(*Miniport).MiniportExtension).HwDeviceExtension) as PVOID,
        ControlType,
        Parameters,
    );
}
