use crate::prelude::*;
use ntkrnl_sys::ddk::{BUS_INTERFACE_STANDARD, DEVICE_RELATIONS, ExDeleteNPagedLookasideList, _KWAIT_REASON_Executive, _IO_STATUS_BLOCK, IRP, IoBuildDeviceIoControlRequest, IoConnectInterrupt, IoCsqInitialize, IoCsqInsertIrp, IoCsqRemoveNextIrp, IoForwardIrpSynchronously, IoGetConfigurationInformation, KAFFINITY, KEVENT, KLOCK_QUEUE_HANDLE, KeAcquireInStackQueuedSpinLock, KeInitializeEvent, KeReleaseInStackQueuedSpinLock, KeWaitForSingleObject, _EVENT_TYPE_NotificationEvent, PCONFIGURATION_INFORMATION, PDEVICE_OBJECT, PDEVICE_RELATIONS, PGUID, PIO_CSQ, PIO_RESOURCE_REQUIREMENTS_LIST, PIO_STACK_LOCATION, PIRP, PKINTERRUPT, PKIRQL};
use core::ffi::c_void;
unsafe extern "system" fn PortStarvedCsqInsertIrp(Csq: PIO_CSQ, Irp: PIRP) {
    let Queue: PSTARVED_REQUEST_QUEUE = CONTAINING_RECORD!(Csq, STARVED_REQUEST_QUEUE, Csq);

    InsertTailList(
        core::ptr::addr_of_mut!((*Queue).ListHead),
        core::ptr::addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry),
    );
}
unsafe extern "system" fn PortStarvedCsqRemoveIrp(Csq: PIO_CSQ, Irp: PIRP) {
    let _ = Csq;

    RemoveEntryList(core::ptr::addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry));
}
unsafe extern "system" fn PortStarvedCsqPeekNextIrp(
    Csq: PIO_CSQ,
    Irp: PIRP,
    PeekContext: PVOID,
) -> PIRP {
    let Queue: PSTARVED_REQUEST_QUEUE = CONTAINING_RECORD!(Csq, STARVED_REQUEST_QUEUE, Csq);
    let mut Entry: PLIST_ENTRY;

    UNREFERENCED_PARAMETER!(PeekContext);

    Entry = if Irp.is_null() {
        (*Queue).ListHead.Flink
    } else {
        (*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry.Flink
    };

    if Entry == core::ptr::addr_of_mut!((*Queue).ListHead) {
        return core::ptr::null_mut();
    }

    return CONTAINING_RECORD!(Entry, IRP, Tail.Overlay.__bindgen_anon_2.ListEntry);
}

unsafe extern "system" fn PortStarvedCsqAcquireLock(Csq: PIO_CSQ, Irql: PKIRQL) {
    let Queue: PSTARVED_REQUEST_QUEUE = (Csq as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(STARVED_REQUEST_QUEUE, Csq) as ULONG_PTR)
        as PSTARVED_REQUEST_QUEUE;

    KeAcquireSpinLock(core::ptr::addr_of_mut!((*Queue).Lock), Irql);
}
unsafe extern "system" fn PortStarvedCsqReleaseLock(mut Csq: PIO_CSQ, mut Irql: KIRQL) {
    let mut Queue: PSTARVED_REQUEST_QUEUE = (Csq as usize)
        .wrapping_sub(core::mem::offset_of!(STARVED_REQUEST_QUEUE, Csq))
        as PSTARVED_REQUEST_QUEUE;
    KeReleaseSpinLock(core::ptr::addr_of_mut!((*Queue).Lock), Irql);
}

unsafe extern "system" fn PortStarvedCsqCompleteCanceledIrp(Csq: PIO_CSQ, Irp: PIRP) {
    UNREFERENCED_PARAMETER!(Csq);

    StorpCompleteRequest(Irp, (SRB_STATUS_ABORTED) as UCHAR, STATUS_CANCELLED);
}
#[no_mangle]
pub unsafe extern "C" fn PortInitializeStarvedRequestQueue(Queue: PSTARVED_REQUEST_QUEUE) -> NTSTATUS {
    KeInitializeSpinLock(core::ptr::addr_of_mut!((*Queue).Lock));
    InitializeListHead(core::ptr::addr_of_mut!((*Queue).ListHead));

    return IoCsqInitialize(
        core::ptr::addr_of_mut!((*Queue).Csq),
        Some(PortStarvedCsqInsertIrp),
        Some(PortStarvedCsqRemoveIrp),
        Some(PortStarvedCsqPeekNextIrp),
        Some(PortStarvedCsqAcquireLock),
        Some(PortStarvedCsqReleaseLock),
        Some(PortStarvedCsqCompleteCanceledIrp),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PortQueueStarvedRequest(
    FdoExtension: PFDO_DEVICE_EXTENSION,
    Irp: PIRP,
) {
    IoCsqInsertIrp(
        core::ptr::addr_of_mut!((*FdoExtension).StarvedRequests.Csq),
        Irp,
        core::ptr::null_mut(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PortRetryStarvedRequest(FdoExtension: PFDO_DEVICE_EXTENSION) {
    let mut Irp: PIRP = IoCsqRemoveNextIrp(core::ptr::addr_of_mut!((*FdoExtension).StarvedRequests.Csq), core::ptr::null_mut());
    if Irp.is_null() {
        return;
    }
    PortPdoScsi((*IoGetCurrentIrpStackLocation(Irp)).DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "C" fn PortFlushStarvedRequests(mut FdoExtension: PFDO_DEVICE_EXTENSION) {
    let mut Irp: PIRP;
    loop {
        Irp = IoCsqRemoveNextIrp(core::ptr::addr_of_mut!((*FdoExtension).StarvedRequests.Csq), core::ptr::null_mut());
        if Irp.is_null() {
            break;
        }
        StorpCompleteRequest(Irp, SRB_STATUS_NO_DEVICE as UCHAR, STATUS_NO_SUCH_DEVICE);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PortAllocateRequestReserve(FdoExtension: PFDO_DEVICE_EXTENSION) {
    let SrbExtensionSize: ULONG = (*FdoExtension).Miniport.PortConfig.SrbExtensionSize;

    (*FdoExtension).ReservedRequestReference = ExAllocatePoolWithTag(
        NonPagedPool,
        core::mem::size_of::<_QUEUED_REQUEST_REFERENCE>() as SIZE_T,
        TAG_QUEUED_REQUEST,
    ) as *mut _QUEUED_REQUEST_REFERENCE;
    if (*FdoExtension).ReservedRequestReference.is_null() {
        DPRINT1!("Failed to reserve a request packet\n");
        return;
    }

    if SrbExtensionSize == 0 {
        return;
    }

    (*FdoExtension).ReservedSrbExtension = ExAllocatePoolWithTag(
        NonPagedPool,
        SrbExtensionSize as SIZE_T,
        TAG_SRB_EXTENSION,
    ) as PVOID;
    if (*FdoExtension).ReservedSrbExtension.is_null() {
        DPRINT1!("Failed to reserve an SRB extension\n");

        /* A packet alone is useless if the miniport wants an SRB extension */
        ExFreePoolWithTag(
            (*FdoExtension).ReservedRequestReference as PVOID,
            TAG_QUEUED_REQUEST,
        );
        (*FdoExtension).ReservedRequestReference = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn PortFreeRequestReserve(FdoExtension: PFDO_DEVICE_EXTENSION) {
    if !(*FdoExtension).ReservedSrbExtension.is_null() {
        ExFreePoolWithTag((*FdoExtension).ReservedSrbExtension, TAG_SRB_EXTENSION);
        (*FdoExtension).ReservedSrbExtension = core::ptr::null_mut();
    }

    if !(*FdoExtension).ReservedRequestReference.is_null() {
        ExFreePoolWithTag(((*FdoExtension).ReservedRequestReference).cast(), TAG_QUEUED_REQUEST);
        (*FdoExtension).ReservedRequestReference = core::ptr::null_mut();
    }
}

unsafe extern "system" fn PortFdoInterruptRoutine(
    Interrupt: PKINTERRUPT,
    ServiceContext: PVOID,
) -> BOOLEAN {
    let mut DeviceExtension: PFDO_DEVICE_EXTENSION;

    DeviceExtension = ServiceContext as PFDO_DEVICE_EXTENSION;

    return MiniportHwInterrupt(core::ptr::addr_of_mut!((*DeviceExtension).Miniport));
}

unsafe extern "C" fn PortFdoConnectInterrupt(
    mut DeviceExtension: PFDO_DEVICE_EXTENSION,
) -> NTSTATUS {
    let mut Vector: ULONG = 0;
    let mut Irql: KIRQL = 0;
    let mut InterruptMode: KINTERRUPT_MODE = LevelSensitive;
    let mut ShareVector: BOOLEAN = 0;
    let mut Affinity: KAFFINITY = 0;
    let mut Status: NTSTATUS = 0;

    DPRINT!("PortFdoConnectInterrupt(%p)\n", DeviceExtension);

    /* No resources, no interrupt. Done! */
    if (*DeviceExtension).AllocatedResources.is_null()
        || (*DeviceExtension).TranslatedResources.is_null()
    {
        DPRINT!("Checkpoint\n");
        return STATUS_SUCCESS;
    }

    /* A miniport that can take messages gets them in preference to a line */
    if (*DeviceExtension)
        .Miniport
        .PortConfig
        .HwMSInterruptRoutine
        .is_some()
    {
        return PortFdoConnectMessageInterrupt(DeviceExtension);
    }

    /* Get the interrupt data from the resource list */
    Status = GetResourceListInterrupt(
        DeviceExtension,
        &raw mut Vector,
        &raw mut Irql,
        &raw mut InterruptMode,
        &raw mut ShareVector,
        &raw mut Affinity,
    );
    if !NT_SUCCESS(Status) {
        DPRINT!("GetResourceListInterrupt() failed (Status 0x%08lx)\n", Status);
        return Status;
    }

    DPRINT1!("Vector: %lu\n", Vector);
    DPRINT1!("Irql: %lu\n", Irql as ULONG);

    DPRINT1!("Affinity: 0x%08lx\n", Affinity);

    /* Connect the interrupt */
    Status = IoConnectInterrupt(
        &raw mut (*DeviceExtension).Interrupt,
        Some(PortFdoInterruptRoutine as unsafe extern "system" fn(PKINTERRUPT, PVOID) -> BOOLEAN),
        DeviceExtension as PVOID,
        ::core::ptr::null_mut::<ULONG_PTR>(),
        Vector,
        Irql,
        Irql,
        InterruptMode,
        ShareVector,
        Affinity,
        FALSE,
    );
    if NT_SUCCESS(Status) {
        (*DeviceExtension).InterruptIrql = Irql as ULONG;
    } else {
        DPRINT1!("IoConnectInterrupt() failed (Status 0x%08lx)\n", Status);
    }

    return Status;
}

unsafe extern "C" fn PortFdoStartMiniport(DeviceExtension: PFDO_DEVICE_EXTENSION) -> NTSTATUS {
    let mut InitData: PHW_INITIALIZATION_DATA;
    let mut InterfaceType: INTERFACE_TYPE;
    let mut RequestSize: ULONG;
    let mut Status: NTSTATUS;

    DPRINT1!("PortFdoStartMiniport(%p)\n", DeviceExtension);

    /* Query the physical device, a filter may sit between us and it */
    InterfaceType = GetBusInterface((*DeviceExtension).PhysicalDevice);
    if InterfaceType == InterfaceTypeUndefined {
        /* Only a virtual miniport, registered under Internal, can drive such a device */
        DPRINT1!("The bus this adapter sits on is unknown, trying Internal\n");
        InterfaceType = Internal;
    }

    /* Get the driver init data for the given interface type */
    InitData = PortGetDriverInitData((*DeviceExtension).DriverExtension, InterfaceType);
    if InitData.is_null() {
        DPRINT1!("No init data registered for bus type %lu\n", InterfaceType);
        return STATUS_NO_SUCH_DEVICE;
    }

    /* The request path needs this even if no uncached extension is ever asked for */
    (*DeviceExtension).HwInitData = InitData;

    /* Initialize the miniport */
    Status = MiniportInitialize(
        core::ptr::addr_of_mut!((*DeviceExtension).Miniport),
        DeviceExtension,
        InitData,
    );
    if !NT_SUCCESS(Status) {
        DPRINT1!("MiniportInitialize() failed (Status 0x%08lx)\n", Status);
        return Status;
    }

    /* Call the miniports FindAdapter function */
    Status = MiniportFindAdapter(core::ptr::addr_of_mut!((*DeviceExtension).Miniport));
    if !NT_SUCCESS(Status) {
        DPRINT1!("MiniportFindAdapter() failed (Status 0x%08lx)\n", Status);
        return Status;
    }

    /* The SRB format is only known after HwFindAdapter */
    if (*DeviceExtension).RequestReferenceLookasideInitialized == 0 {
        if (*DeviceExtension).Miniport.PortConfig.SrbType == (SRB_TYPE_STORAGE_REQUEST_BLOCK as UCHAR) {
            RequestSize = core::mem::size_of::<QUEUED_REQUEST_REFERENCE>() as ULONG;
        } else {
            RequestSize = FIELD_OFFSET!(QUEUED_REQUEST_REFERENCE, Ex) as ULONG;
        }

        ExInitializeNPagedLookasideList(
            core::ptr::addr_of_mut!((*DeviceExtension).RequestReferenceLookaside),
            None,
            None,
            0,
            RequestSize as SIZE_T,
            TAG_QUEUED_REQUEST,
            0,
        );
        (*DeviceExtension).RequestReferenceLookasideInitialized = TRUE;
    }

    /* Find out which adapter control requests the miniport takes */
    MiniportQueryAdapterControl(core::ptr::addr_of_mut!((*DeviceExtension).Miniport));
    MiniportQueryUnitControl(core::ptr::addr_of_mut!((*DeviceExtension).Miniport));

    /* Connect the configured interrupt */
    Status = PortFdoConnectInterrupt(DeviceExtension);
    if !NT_SUCCESS(Status) {
        DPRINT1!("PortFdoConnectInterrupt() failed (Status 0x%08lx)\n", Status);
        return Status;
    }

    // FIXME: Find an appropriate place
    (*DeviceExtension).OutstandingRequestMax = (*DeviceExtension).Miniport.PortConfig.MaxNumberOfIO;

    /* Call the miniports HwInitialize function */
    Status = MiniportHwInitialize(core::ptr::addr_of_mut!((*DeviceExtension).Miniport));
    if !NT_SUCCESS(Status) {
        DPRINT1!("MiniportHwInitialize() failed (Status 0x%08lx)\n", Status);
        return Status;
    }

    /* Call the HwPassiveInitRoutine function, if available */
    if (*DeviceExtension).HwPassiveInitRoutine.is_some() {
        DPRINT1!("Calling HwPassiveInitRoutine()\n");
        if (*DeviceExtension)
            .HwPassiveInitRoutine
            .unwrap_unchecked()(
            core::ptr::addr_of_mut!(
                (*(*DeviceExtension).Miniport.MiniportExtension).HwDeviceExtension
            ) as PVOID,
        ) == 0
        {
            DPRINT1!("HwPassiveInitRoutine() failed\n");
            return STATUS_UNSUCCESSFUL;
        }
    }

    return STATUS_SUCCESS;
}

unsafe extern "C" fn PortFdoStartDevice(
    mut DeviceExtension: PFDO_DEVICE_EXTENSION,
    mut Irp: PIRP,
) -> NTSTATUS {
    let mut ConfigInfo: PCONFIGURATION_INFORMATION = core::ptr::null_mut();
    let mut Stack: PIO_STACK_LOCATION = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    DPRINT1!("PortFdoStartDevice(%p %p)\n", DeviceExtension, Irp);

    ASSERT!((*DeviceExtension).ExtensionType == EXTENSION_TYPE_FdoExtension);

    /* Get the current stack location */
    Stack = IoGetCurrentIrpStackLocation(Irp);

    /* Start the lower device if the FDO is in 'stopped' state */
    if (*DeviceExtension).PnpState == dsStopped {
        if IoForwardIrpSynchronously((*DeviceExtension).LowerDevice, Irp) != 0 {
            Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
        } else {
            Status = STATUS_UNSUCCESSFUL;
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Lower device failed the IRP (Status 0x%08lx)\n", Status);
            return Status;
        }
    }

    /* Change to the 'started' state */
    (*DeviceExtension).PnpState = dsStarted;

    /* Copy the raw and translated resource lists into the device extension */
    if !(*Stack).Parameters.StartDevice.AllocatedResources.is_null()
        && !(*Stack).Parameters.StartDevice.AllocatedResourcesTranslated.is_null()
    {
        (*DeviceExtension).AllocatedResources = CopyResourceList(
            NonPagedPool,
            (*Stack).Parameters.StartDevice.AllocatedResources,
        );
        if (*DeviceExtension).AllocatedResources.is_null() {
            return STATUS_NO_MEMORY;
        }

        (*DeviceExtension).TranslatedResources = CopyResourceList(
            NonPagedPool,
            (*Stack).Parameters.StartDevice.AllocatedResourcesTranslated,
        );
        if (*DeviceExtension).TranslatedResources.is_null() {
            return STATUS_NO_MEMORY;
        }
    }

    /* Get the bus interface of the lower (bus) device */
    Status = QueryBusInterface(
        (*DeviceExtension).LowerDevice,
        core::ptr::addr_of!(GUID_BUS_INTERFACE_STANDARD) as PGUID,
        core::mem::size_of::<BUS_INTERFACE_STANDARD>() as USHORT,
        1,
        core::ptr::addr_of_mut!((*DeviceExtension).BusInterface),
        core::ptr::null_mut(),
    );
    DPRINT1!("Status: 0x%08lx\n", Status);
    if NT_SUCCESS!(Status) {
        DPRINT1!("Context: %p\n", (*DeviceExtension).BusInterface.Context);
        (*DeviceExtension).BusInitialized = TRUE;
    }

    /* Start the miniport (FindAdapter & Initialize) */
    Status = PortFdoStartMiniport(DeviceExtension);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("FdoStartMiniport() failed (Status 0x%08lx)\n", Status);
        (*DeviceExtension).PnpState = dsStopped;
    } else {
        /* SrbExtensionSize is only known once the miniport is up */
        PortAllocateRequestReserve(DeviceExtension);
    }

    /* Claim and increase SCSI port number */
    /* TODO: Reverse this when stopping adapter */
    ConfigInfo = IoGetConfigurationInformation();
    (*DeviceExtension).ScsiPortNumber = (*ConfigInfo).ScsiPortCount as LONG;
    (*ConfigInfo).ScsiPortCount = (*ConfigInfo).ScsiPortCount.wrapping_add(1);

    return Status;
}

#[no_mangle]
unsafe extern "C" fn PortSendReportLuns(
    PdoExtension: PPDO_DEVICE_EXTENSION,
    LunCount: PULONG,
    LunList: PUCHAR,
    LunListSize: ULONG,
) -> NTSTATUS {
    // C leaves it unset; `while (KeepTrying)` always runs once, which rustc cannot see.
    let mut Status: NTSTATUS = 0;
    let mut Srb: SCSI_REQUEST_BLOCK = core::mem::zeroed();
    let mut Cdb: PCDB;
    let mut Irp: PIRP;
    let mut IoStatusBlock: IO_STATUS_BLOCK = core::mem::zeroed();
    let mut IrpStack: PIO_STACK_LOCATION;
    let mut Event: KEVENT = core::mem::zeroed();
    let mut SenseBuffer: PSENSE_DATA;
    let mut BufferSize: ULONG;
    let mut ReportLunsData: PREPORT_LUNS_DATA;
    let mut KeepTrying: BOOLEAN = TRUE as BOOLEAN;
    let mut BufferReallocated: BOOLEAN = FALSE as BOOLEAN;
    let mut RetryCount: ULONG = 0 as ULONG;

    DPRINT!("PortSendReportLuns(%p)\n", PdoExtension);

    /* Allocate sense buffer */
    /* TODO: Reuse sense buffers */
    /* FIXME: Do we need sense buffer here? Can I pass a NULL? */
    SenseBuffer = ExAllocatePoolWithTag(
        NonPagedPool,
        SENSE_BUFFER_SIZE as SIZE_T,
        TAG_SENSE_DATA as ULONG,
    ) as PSENSE_DATA;
    if SenseBuffer.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    /* Allocate REPORT LUNS return buffer. Use buffer size for the case of a single LUN */
    BufferSize = core::mem::size_of::<REPORT_LUNS_DATA>() as ULONG;
    ReportLunsData = ExAllocatePoolWithTag(
        NonPagedPool,
        BufferSize as SIZE_T,
        TAG_REPORT_LUN_DATA as ULONG,
    ) as PREPORT_LUNS_DATA;
    if ReportLunsData.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    while KeepTrying != 0 {
        /* Initialize event for waiting */
        KeInitializeEvent(
            core::ptr::addr_of_mut!(Event),
            NotificationEvent,
            FALSE as BOOLEAN,
        );

        /* Create an IRP */
        Irp = IoBuildDeviceIoControlRequest(
            IOCTL_SCSI_EXECUTE_IN as ULONG,
            (*PdoExtension).Device,
            core::ptr::null_mut(),
            0 as ULONG,
            ReportLunsData as PVOID,
            BufferSize,
            TRUE as BOOLEAN,
            core::ptr::addr_of_mut!(Event),
            core::ptr::addr_of_mut!(IoStatusBlock),
        );
        if Irp.is_null() {
            DPRINT!("IoBuildDeviceIoControlRequest() failed\n");

            /* Quit the loop */
            Status = STATUS_INSUFFICIENT_RESOURCES;
            KeepTrying = FALSE as BOOLEAN;
            continue;
        }

        /* Prepare SRB */
        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Srb) as PVOID,
            core::mem::size_of::<SCSI_REQUEST_BLOCK>(),
        );

        Srb.Length = core::mem::size_of::<SCSI_REQUEST_BLOCK>() as USHORT;
        Srb.OriginalRequest = Irp as PVOID;
        Srb.PathId = (*PdoExtension).Bus as UCHAR;
        Srb.TargetId = (*PdoExtension).Target as UCHAR;
        Srb.Lun = (*PdoExtension).Lun as UCHAR;
        Srb.Function = SRB_FUNCTION_EXECUTE_SCSI as UCHAR;
        Srb.SrbFlags = (SRB_FLAGS_DATA_IN | SRB_FLAGS_DISABLE_SYNCH_TRANSFER) as ULONG;
        Srb.TimeOutValue = 4 as ULONG;
        Srb.CdbLength = 12 as UCHAR;

        Srb.SenseInfoBuffer = SenseBuffer as PVOID;
        Srb.SenseInfoBufferLength = SENSE_BUFFER_SIZE as UCHAR;

        Srb.DataBuffer = ReportLunsData as PVOID;
        Srb.DataTransferLength = BufferSize;

        /* Attach Srb to the Irp */
        IrpStack = IoGetNextIrpStackLocation(Irp);
        (*IrpStack).Parameters.Scsi.Srb = core::ptr::addr_of_mut!(Srb).cast();

        /* Fill in CDB */
        Cdb = core::ptr::addr_of_mut!(Srb.Cdb) as PCDB;
        (*Cdb).REPORT_LUNS.OperationCode = SCSIOP_REPORT_LUNS as UCHAR;
        (*Cdb).REPORT_LUNS.AllocationLength[0 as usize] =
            ((BufferSize >> (3 * 8)) & 0xFF as ULONG) as UCHAR;
        (*Cdb).REPORT_LUNS.AllocationLength[1 as usize] =
            ((BufferSize >> (2 * 8)) & 0xFF as ULONG) as UCHAR;
        (*Cdb).REPORT_LUNS.AllocationLength[2 as usize] =
            ((BufferSize >> (1 * 8)) & 0xFF as ULONG) as UCHAR;
        (*Cdb).REPORT_LUNS.AllocationLength[3 as usize] =
            ((BufferSize >> (0 * 8)) & 0xFF as ULONG) as UCHAR;

        /* Call the driver */
        Status = IoCallDriver((*PdoExtension).Device, Irp);

        /* Wait for it to complete */
        if Status == STATUS_PENDING || (Srb.SrbStatus as ULONG == SRB_STATUS_PENDING as ULONG) {
            DPRINT1!("PortSendReportLuns(): Waiting for the driver to process request...\n");
            KeWaitForSingleObject(
                core::ptr::addr_of_mut!(Event) as PVOID,
                Executive,
                KernelMode as KPROCESSOR_MODE,
                FALSE as BOOLEAN,
                core::ptr::null_mut(),
            );
            Status = IoStatusBlock.__bindgen_anon_1.Status;
        }

        DPRINT!("PortSendReportLuns(): Request processed by driver, status = 0x%08X\n", Status);

        if SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_SUCCESS as i32) {
            let mut DataSize: ULONG = 0 as ULONG;
            let mut Reported: ULONG;
            let mut Index: ULONG;

            /* The reported length covers the descriptors alone */
            DataSize |= ((*ReportLunsData).LunListLength[0 as usize] as ULONG)
                << (8 * 3);
            DataSize |= ((*ReportLunsData).LunListLength[1 as usize] as ULONG)
                << (8 * 2);
            DataSize |= ((*ReportLunsData).LunListLength[2 as usize] as ULONG)
                << (8 * 1);
            DataSize |= ((*ReportLunsData).LunListLength[3 as usize] as ULONG)
                << (8 * 0);
            Reported = DataSize / (core::mem::size_of::<LUN_DESCRIPTOR>() as ULONG);

            /* A device with more units than the first guess held is asked again */
            if (DataSize > BufferSize - (core::mem::offset_of!(REPORT_LUNS_DATA, LunDescriptor) as ULONG))
                && BufferReallocated == 0
            {
                ExFreePoolWithTag(ReportLunsData as PVOID, TAG_REPORT_LUN_DATA as ULONG);

                BufferSize = (core::mem::offset_of!(REPORT_LUNS_DATA, LunDescriptor) as ULONG) + DataSize;
                ReportLunsData = ExAllocatePoolWithTag(
                    NonPagedPool,
                    BufferSize as SIZE_T,
                    TAG_REPORT_LUN_DATA as ULONG,
                ) as PREPORT_LUNS_DATA;
                if ReportLunsData.is_null() {
                    DPRINT1!("Cannot reallocate REPORT_LUNS buffer\n");
                    ExFreePoolWithTag(SenseBuffer as PVOID, TAG_SENSE_DATA as ULONG);
                    return STATUS_INSUFFICIENT_RESOURCES;
                }

                BufferReallocated = TRUE as BOOLEAN;
                continue;
            }

            /* Only what actually arrived can be read back out */
            Reported = min(
                Reported,
                (BufferSize - (core::mem::offset_of!(REPORT_LUNS_DATA, LunDescriptor) as ULONG))
                    / (core::mem::size_of::<LUN_DESCRIPTOR>() as ULONG),
            );

            *LunCount = 0 as ULONG;
            Index = 0 as ULONG;
            while Index < Reported {
                let mut Descriptor: PLUN_DESCRIPTOR =
                    (core::ptr::addr_of_mut!((*ReportLunsData).LunDescriptor) as *mut LUN_DESCRIPTOR)
                        .offset(Index as isize);

                /* Only units named the flat way fit in a single byte */
                if (*Descriptor).AddressMethod() as ULONG != 0 as ULONG {
                    Index = Index.wrapping_add(1);
                    continue;
                }

                if *LunCount >= LunListSize {
                    break;
                }

                let fresh = *LunCount;
                *LunCount = (*LunCount).wrapping_add(1);
                *LunList.offset(fresh as isize) = (*Descriptor).Level1Address as UCHAR;

                Index = Index.wrapping_add(1);
            }

            /* Quit the loop */
            Status = STATUS_SUCCESS;
            KeepTrying = FALSE as BOOLEAN;
            continue;
        }

        DPRINT1!(
            "REPORT_LUNS SRB failed with SrbStatus 0x%08X Status %08X\n",
            Srb.SrbStatus as ULONG,
            Status
        );

        /* Check if the queue is frozen */
        if (Srb.SrbStatus as ULONG & SRB_STATUS_QUEUE_FROZEN as ULONG) != 0 {
            /* Something weird happened, deal with it (unfreeze the queue) */
            KeepTrying = FALSE as BOOLEAN;

            DPRINT1!("PortSendReportLuns(): the queue is frozen at TargetId %d\n", Srb.TargetId as c_int);
            /* TODO: What do we do with this crap */
        }

        /* Check if data overrun happened, then resize buffer once */
        /* FIXME: Needs coverage test */
        if SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_DATA_OVERRUN as i32) {
            /* If the buffer has already been reallocated we ditch the device */
            if BufferReallocated != 0 {
                DPRINT1!("Data overrun again (!) at TargetId %d, give up\n", (*PdoExtension).Target);

                Status = STATUS_IO_DEVICE_ERROR;
                KeepTrying = FALSE as BOOLEAN;
                continue;
            }

            /* Miniport will return how many bytes should we actually allocate */
            BufferSize = 0 as ULONG;
            BufferSize |= ((*ReportLunsData).LunListLength[0 as usize] as ULONG)
                << (8 * 3);
            BufferSize |= ((*ReportLunsData).LunListLength[1 as usize] as ULONG)
                << (8 * 2);
            BufferSize |= ((*ReportLunsData).LunListLength[2 as usize] as ULONG)
                << (8 * 1);
            BufferSize |= ((*ReportLunsData).LunListLength[3 as usize] as ULONG)
                << (8 * 0);
            BufferSize += core::mem::offset_of!(REPORT_LUNS_DATA, LunDescriptor) as ULONG;

            DPRINT1!(
                "Data overrun at TargetId %d, %d bytes needed\n",
                (*PdoExtension).Target,
                BufferSize
            );

            /* Allocate a larger buffer */
            ExFreePoolWithTag(ReportLunsData as PVOID, TAG_REPORT_LUN_DATA as ULONG);
            ReportLunsData = ExAllocatePoolWithTag(
                NonPagedPool,
                BufferSize as SIZE_T,
                TAG_REPORT_LUN_DATA as ULONG,
            ) as PREPORT_LUNS_DATA;
            if ReportLunsData.is_null() {
                DPRINT1!("Cannot reallocate REPORT_LUNS buffer\n");

                Status = STATUS_INSUFFICIENT_RESOURCES;
                KeepTrying = FALSE as BOOLEAN;
                continue;
            }
            BufferReallocated = TRUE as BOOLEAN;

            /* Continue trying with a larger buffer */
            continue;
        } else {
            /* Retry a couple of times if no timeout happened */
            if (RetryCount < (2 as ULONG))
                && (SRB_STATUS!(Srb.SrbStatus) != (SRB_STATUS_NO_DEVICE as i32))
                && (SRB_STATUS!(Srb.SrbStatus) != (SRB_STATUS_SELECTION_TIMEOUT as i32))
            {
                RetryCount += 1;
                KeepTrying = TRUE as BOOLEAN;
            } else {
                /* That's all, quit the loop */
                KeepTrying = FALSE as BOOLEAN;

                /* Set status according to SRB status */
                if SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_BAD_FUNCTION as i32)
                    || SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_BAD_SRB_BLOCK_LENGTH as i32)
                {
                    Status = STATUS_INVALID_DEVICE_REQUEST;
                } else {
                    Status = STATUS_IO_DEVICE_ERROR;
                }
            }
        }
    }

    /* Free Sense data and Report LUNs buffer */
    ExFreePoolWithTag(ReportLunsData as PVOID, TAG_REPORT_LUN_DATA as ULONG);
    ExFreePoolWithTag(SenseBuffer as PVOID, TAG_SENSE_DATA as ULONG);

    DPRINT1!("PortSendReportLuns() done with Status 0x%08X\n", Status);

    return Status;
}

unsafe extern "C" fn PortSendInquiry(PdoExtension: PPDO_DEVICE_EXTENSION) -> NTSTATUS {
    let mut IoStatusBlock: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut IrpStack: PIO_STACK_LOCATION = core::ptr::null_mut();
    let mut Event: KEVENT = core::mem::zeroed();
    let mut Irp: PIRP = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;
    let mut SenseBuffer: PSENSE_DATA = core::ptr::null_mut();
    let mut KeepTrying: BOOLEAN = TRUE;
    let mut RetryCount: ULONG = 0;
    let mut Srb: SCSI_REQUEST_BLOCK = core::mem::zeroed();
    let mut Cdb: PCDB = core::ptr::null_mut();

    DPRINT!("PortSendInquiry(%p)\n", PdoExtension);

    if (*PdoExtension).InquiryBuffer.is_null() {
        (*PdoExtension).InquiryBuffer = ExAllocatePoolWithTag(
            NonPagedPool,
            (INQUIRYDATABUFFERSIZE as _),
            TAG_INQUIRY_DATA,
        ) as PINQUIRYDATA;
        if (*PdoExtension).InquiryBuffer.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }
    }

    SenseBuffer = ExAllocatePoolWithTag(
        NonPagedPool,
        (SENSE_BUFFER_SIZE as _),
        TAG_SENSE_DATA,
    ) as PSENSE_DATA;
    if SenseBuffer.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    while KeepTrying != 0 {
        /* Initialize event for waiting */
        KeInitializeEvent(
            core::ptr::addr_of_mut!(Event),
            _EVENT_TYPE_NotificationEvent,
            FALSE,
        );

        /* Create an IRP */
        Irp = IoBuildDeviceIoControlRequest(
            IOCTL_SCSI_EXECUTE_IN,
            (*PdoExtension).Device,
            core::ptr::null_mut(),
            0,
            (*PdoExtension).InquiryBuffer as PVOID,
            INQUIRYDATABUFFERSIZE,
            TRUE,
            core::ptr::addr_of_mut!(Event),
            core::ptr::addr_of_mut!(IoStatusBlock),
        );
        if Irp.is_null() {
            DPRINT1!("IoBuildDeviceIoControlRequest() failed\n");

            /* Quit the loop */
            Status = STATUS_INSUFFICIENT_RESOURCES;
            KeepTrying = FALSE;
            continue;
        }

        /* Prepare SRB */
        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Srb) as PVOID,
            core::mem::size_of::<SCSI_REQUEST_BLOCK>(),
        );

        Srb.Length = core::mem::size_of::<SCSI_REQUEST_BLOCK>() as USHORT;
        Srb.OriginalRequest = Irp as PVOID;
        Srb.PathId = (*PdoExtension).Bus as UCHAR;
        Srb.TargetId = (*PdoExtension).Target as UCHAR;
        Srb.Lun = (*PdoExtension).Lun as UCHAR;
        Srb.Function = (SRB_FUNCTION_EXECUTE_SCSI as u8);
        Srb.SrbFlags = (SRB_FLAGS_DATA_IN | SRB_FLAGS_DISABLE_SYNCH_TRANSFER) as ULONG;
        Srb.TimeOutValue = 4;
        Srb.CdbLength = 6;

        Srb.SenseInfoBuffer = SenseBuffer as PVOID;
        Srb.SenseInfoBufferLength = (SENSE_BUFFER_SIZE as u8);

        Srb.DataBuffer = (*PdoExtension).InquiryBuffer as PVOID;
        Srb.DataTransferLength = INQUIRYDATABUFFERSIZE;

        /* Attach Srb to the Irp */
        IrpStack = IoGetNextIrpStackLocation(Irp);
        (*IrpStack).Parameters.Scsi.Srb = core::ptr::addr_of_mut!(Srb).cast();

        /* Fill in CDB */
        Cdb = core::ptr::addr_of_mut!(Srb.Cdb) as *mut UCHAR as PCDB;
        (*Cdb).CDB6INQUIRY.OperationCode = (SCSIOP_INQUIRY as u8);
        (*Cdb).CDB6INQUIRY.set_LogicalUnitNumber(((*PdoExtension).Lun as UCHAR) as _);
        (*Cdb).CDB6INQUIRY.AllocationLength = (INQUIRYDATABUFFERSIZE as u8);

        /* Call the driver */
        Status = IoCallDriver((*PdoExtension).Device, Irp);

        /* Wait for it to complete */
        if Status == STATUS_PENDING {
            DPRINT1!("PortSendInquiry(): Waiting for the driver to process request...\n");
            KeWaitForSingleObject(
                core::ptr::addr_of_mut!(Event) as PVOID,
                _KWAIT_REASON_Executive,
                (0i32) as i8,
                FALSE,
                core::ptr::null_mut(),
            );
            Status = IoStatusBlock.__bindgen_anon_1.Status;
        }

        DPRINT1!("PortSendInquiry(): Request processed by driver, status = 0x%08X\n", Status);

        if SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_SUCCESS as i32) {
            DPRINT1!("Found a device!\n");

            /* Quit the loop */
            Status = STATUS_SUCCESS;
            KeepTrying = FALSE;
            continue;
        }

        DPRINT1!("Inquiry SRB failed with SrbStatus 0x%08X\n", Srb.SrbStatus as core::ffi::c_uint);

        /* Check if the queue is frozen */
        if Srb.SrbStatus & (SRB_STATUS_QUEUE_FROZEN as u8) != 0 {
            /* Something weird happened, deal with it (unfreeze the queue) */
            KeepTrying = FALSE;

            DPRINT1!("SpiSendInquiry(): the queue is frozen at TargetId %d\n", Srb.TargetId as core::ffi::c_uint);
        }

        /* Check if data overrun happened */
        if SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_DATA_OVERRUN as i32) {
            DPRINT!("Data overrun at TargetId %d\n", (*PdoExtension).Target);

            /* Quit the loop */
            Status = STATUS_SUCCESS;
            KeepTrying = FALSE;
        } else if (Srb.SrbStatus & (SRB_STATUS_AUTOSENSE_VALID as u8)) != 0
            && (*SenseBuffer).SenseKey() == (SCSI_SENSE_ILLEGAL_REQUEST as u8)
        {
            /* LUN is not valid, but some device responds there.
               Mark it as invalid anyway */

            /* Quit the loop */
            Status = STATUS_INVALID_DEVICE_REQUEST;
            KeepTrying = FALSE;
        } else {
            /* Retry a couple of times if no timeout happened */
            if (RetryCount < 2)
                && (SRB_STATUS!(Srb.SrbStatus) != (SRB_STATUS_NO_DEVICE as i32))
                && (SRB_STATUS!(Srb.SrbStatus) != (SRB_STATUS_SELECTION_TIMEOUT as i32))
            {
                RetryCount = RetryCount.wrapping_add(1);
                KeepTrying = TRUE;
            } else {
                /* That's all, quit the loop */
                KeepTrying = FALSE;

                /* Set status according to SRB status */
                if SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_BAD_FUNCTION as i32)
                    || SRB_STATUS!(Srb.SrbStatus) == (SRB_STATUS_BAD_SRB_BLOCK_LENGTH as i32)
                {
                    Status = STATUS_INVALID_DEVICE_REQUEST;
                } else {
                    Status = STATUS_IO_DEVICE_ERROR;
                }
            }
        }
    }

    /* Free the sense buffer */
    ExFreePoolWithTag(SenseBuffer as PVOID, TAG_SENSE_DATA);

    DPRINT1!("PortSendInquiry() done with Status 0x%08X\n", Status);

    return Status;
}

unsafe extern "C" fn PortFdoScanBus(DeviceExtension: PFDO_DEVICE_EXTENSION) -> NTSTATUS {
    let mut PdoExtension: PPDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut Bus: ULONG = 0;
    let mut Target: ULONG = 0;
    let mut Index: ULONG = 0;
    let mut Status: NTSTATUS = 0;
    let mut LunCount: ULONG = 0;

    /* The most units a single target can carry */
    let mut LunList: [UCHAR; (SCSI_MAXIMUM_LUNS_PER_TARGET as usize)] = [0; (SCSI_MAXIMUM_LUNS_PER_TARGET as usize)];

    DPRINT!("PortFdoScanBus(%p)\n", DeviceExtension);

    DPRINT!("NumberOfBuses: %lu\n", (*DeviceExtension).Miniport.PortConfig.NumberOfBuses);
    DPRINT!("MaximumNumberOfTargets: %lu\n", (*DeviceExtension).Miniport.PortConfig.MaximumNumberOfTargets);
    DPRINT!("MaximumNumberOfLogicalUnits: %lu\n", (*DeviceExtension).Miniport.PortConfig.MaximumNumberOfLogicalUnits);

    /* Scan all buses */
    Bus = 0;
    while Bus < (*DeviceExtension).Miniport.PortConfig.NumberOfBuses as ULONG {
        DPRINT!("Scanning bus %ld\n", Bus);

        /* Scan all targets */
        Target = 0;
        while Target < (*DeviceExtension).Miniport.PortConfig.MaximumNumberOfTargets as ULONG {
            'target_body: {
                DPRINT!("  Scanning target %ld:%ld\n", Bus, Target);

                DPRINT!("    Scanning logical unit %ld:%ld:%ld\n", Bus, Target, 0);
                Status = PortCreatePdo(DeviceExtension, Bus, Target, 0, core::ptr::addr_of_mut!(PdoExtension));
                if !NT_SUCCESS(Status) {
                    break 'target_body;
                }

                /* Ask the target which units it has before probing any of them */
                LunCount = 0;
                PortSendReportLuns(PdoExtension, core::ptr::addr_of_mut!(LunCount), LunList.as_mut_ptr(), RTL_NUMBER_OF!(LunList) as ULONG);

                /* Scan LUN 0 */
                Status = PortSendInquiry(PdoExtension);
                DPRINT!("PortSendInquiry returned 0x%08lx\n", Status);
                if !NT_SUCCESS(Status) {
                    PortDeletePdo(PdoExtension);
                } else {
                    DPRINT!("VendorId: %.8s\n", (*(*PdoExtension).InquiryBuffer).VendorId);
                    DPRINT!("ProductId: %.16s\n", (*(*PdoExtension).InquiryBuffer).ProductId);
                    DPRINT!("ProductRevisionLevel: %.4s\n", (*(*PdoExtension).InquiryBuffer).ProductRevisionLevel);
                    DPRINT!("VendorSpecific: %.20s\n", (*(*PdoExtension).InquiryBuffer).VendorSpecific);
                }

                /* Scan the rest of the units the target reported */
                Index = 0;
                while Index < LunCount {
                    'index_body: {
                        let Lun: ULONG = LunList[Index as usize] as ULONG;

                        /* Unit zero was done above, and the report may not name it */
                        if Lun == 0 {
                            break 'index_body;
                        }

                        /* The miniport cannot address units past the limit it gave */
                        if Lun >= (*DeviceExtension).Miniport.PortConfig.MaximumNumberOfLogicalUnits as ULONG {
                            break 'index_body;
                        }

                        DPRINT!("    Scanning logical unit %ld:%ld:%ld\n", Bus, Target, Lun);
                        Status = PortCreatePdo(DeviceExtension, Bus, Target, Lun, core::ptr::addr_of_mut!(PdoExtension));
                        if !NT_SUCCESS(Status) {
                            break 'index_body;
                        }

                        Status = PortSendInquiry(PdoExtension);
                        DPRINT!("PortSendInquiry returned 0x%08lx\n", Status);
                        if !NT_SUCCESS(Status) {
                            PortDeletePdo(PdoExtension);
                        }
                    }
                    Index = Index.wrapping_add(1);
                }
            }
            Target = Target.wrapping_add(1);
        }
        Bus = Bus.wrapping_add(1);
    }

    DPRINT!("PortFdoScanBus() done!\n");

    return STATUS_SUCCESS;
}

unsafe extern "C" fn PortFdoQueryBusRelations(
    mut DeviceExtension: PFDO_DEVICE_EXTENSION,
    mut Information: PULONG_PTR,
) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_SUCCESS as NTSTATUS;
    let mut DeviceRelations: PDEVICE_RELATIONS = core::ptr::null_mut();
    let mut PdoExtension_local: PPDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut LockHandle: KLOCK_QUEUE_HANDLE = core::mem::zeroed();
    let mut PdoEntry: PLIST_ENTRY = core::ptr::null_mut();
    let mut PdoCount: ULONG = 0;
    let mut PdoIndex: ULONG = 0 as ULONG;

    DPRINT!("PortFdoQueryBusRelations(%p %p)\n",
            DeviceExtension, Information);

    Status = PortFdoScanBus(DeviceExtension);

    PdoCount = (*DeviceExtension).PdoCount;

    DPRINT1!("Units found: %lu\n", PdoCount);

    /* Following part referred to SCSIport */
    DeviceRelations = ExAllocatePoolWithTag(
        (PagedPool),
        (core::mem::offset_of!(DEVICE_RELATIONS, Objects)
            + (PdoCount as usize) * core::mem::size_of::<PDEVICE_OBJECT>()) as SIZE_T, // Objects[PdoCount]: pointer slots
        (TAG_DEVICE_RELATION) as ULONG,
    ) as PDEVICE_RELATIONS;
    if DeviceRelations.is_null()
    {
        *Information = 0 as ULONG_PTR;
        return STATUS_INSUFFICIENT_RESOURCES as NTSTATUS;
    }

    /* Set PDO pointers */
    KeAcquireInStackQueuedSpinLock(core::ptr::addr_of_mut!((*DeviceExtension).PdoListLock), core::ptr::addr_of_mut!(LockHandle));

    PdoEntry = (*DeviceExtension).PdoListHead.Flink as PLIST_ENTRY;
    while PdoEntry != core::ptr::addr_of_mut!((*DeviceExtension).PdoListHead) as PLIST_ENTRY
        && PdoIndex < PdoCount
    {
        PdoExtension_local = (PdoEntry as ULONG_PTR).wrapping_sub(
            core::mem::offset_of!(PDO_DEVICE_EXTENSION, PdoListEntry) as ULONG_PTR,
        ) as PPDO_DEVICE_EXTENSION;

        if !((*PdoExtension_local).PnpState as ::core::ffi::c_uint
            == dsRemoved as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*PdoExtension_local).PnpState as ::core::ffi::c_uint
                == dsSurpriseRemoved as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            ObReferenceObject(((*PdoExtension_local).Device).cast());

            *(core::ptr::addr_of_mut!((*DeviceRelations).Objects) as *mut PDEVICE_OBJECT)
                .offset(PdoIndex as isize) = (*PdoExtension_local).Device;

            /* Next one */
            PdoIndex = PdoIndex.wrapping_add(1);
        }

        PdoEntry = (*PdoEntry).Flink as PLIST_ENTRY;
    }

    KeReleaseInStackQueuedSpinLock(core::ptr::addr_of_mut!(LockHandle));

    (*DeviceRelations).Count = PdoIndex;

    *Information = DeviceRelations as ULONG_PTR;

    return Status;
}
unsafe extern "C" fn PortFdoFilterRequirements(
    DeviceExtension: PFDO_DEVICE_EXTENSION,
    Irp: PIRP,
) -> NTSTATUS {
    let mut RequirementsList: PIO_RESOURCE_REQUIREMENTS_LIST = core::ptr::null_mut();

    DPRINT!("PortFdoFilterRequirements(%p %p)\n", DeviceExtension, Irp);

    /* Get the bus number and the slot number */
    RequirementsList = (*Irp).IoStatus.Information as PIO_RESOURCE_REQUIREMENTS_LIST;
    if !RequirementsList.is_null() {
        (*DeviceExtension).BusNumber = (*RequirementsList).BusNumber;
        (*DeviceExtension).SlotNumber = (*RequirementsList).SlotNumber;
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn FdoFindLun(
    FdoExtension: PFDO_DEVICE_EXTENSION,
    Bus: ULONG,
    Target: ULONG,
    Lun: ULONG,
) -> PPDO_DEVICE_EXTENSION {
    let mut PdoExtension: PPDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut LockHandle: KLOCK_QUEUE_HANDLE = core::mem::zeroed();

    KeAcquireInStackQueuedSpinLock(core::ptr::addr_of_mut!((*FdoExtension).PdoListLock), core::ptr::addr_of_mut!(LockHandle));
    PdoExtension = FdoScanPdoList(FdoExtension, Bus, Target, Lun);
    KeReleaseInStackQueuedSpinLock(core::ptr::addr_of_mut!(LockHandle));

    return PdoExtension;
}
#[no_mangle]
pub unsafe extern "system" fn PortFdoScsi(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut DeviceExtension: PFDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut Information: ULONG_PTR = 0;
    let mut Status: NTSTATUS = STATUS_NOT_SUPPORTED;

    DPRINT!("PortFdoScsi(%p %p)\n", DeviceObject, Irp);

    DeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    ASSERT!(!DeviceExtension.is_null());
    ASSERT!((*DeviceExtension).ExtensionType == EXTENSION_TYPE_FdoExtension);

    (*Irp).IoStatus.Information = Information;
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn PortFdoPnp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut DeviceExtension: PFDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut Stack: PIO_STACK_LOCATION = core::ptr::null_mut();
    let mut Information: ULONG_PTR = 0 as ULONG_PTR;
    let mut Status: NTSTATUS = STATUS_NOT_SUPPORTED as NTSTATUS;

    DPRINT1!("PortFdoPnp(%p %p)\n", DeviceObject, Irp);

    DeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    ASSERT!(!DeviceExtension.is_null());
    ASSERT!(
        (*DeviceExtension).ExtensionType as ::core::ffi::c_uint
            == EXTENSION_TYPE_FdoExtension as ::core::ffi::c_uint
    );

    Stack = IoGetCurrentIrpStackLocation(Irp);

    match (*Stack).MinorFunction {
        IRP_MN_START_DEVICE => {
            DPRINT!("IRP_MJ_PNP / IRP_MN_START_DEVICE\n");
            Status = PortFdoStartDevice(DeviceExtension, Irp);
        }

        IRP_MN_QUERY_REMOVE_DEVICE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_QUERY_REMOVE_DEVICE\n");
        }

        IRP_MN_REMOVE_DEVICE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_REMOVE_DEVICE\n");
            PortFdoStopAdapter(DeviceExtension);
            PortFdoDisconnectInterrupt(DeviceExtension);

            /* Nothing may tell PnP about this adapter once it is gone */
            KeRemoveQueueDpc(&raw mut (*DeviceExtension).BusChangeDpc);
            KeFlushQueuedDpcs();
            MiniportFreeAdapterResources(&raw mut (*DeviceExtension).Miniport);
            PortFlushStarvedRequests(DeviceExtension);
            PortFreeRequestReserve(DeviceExtension);
            if (*DeviceExtension).RequestReferenceLookasideInitialized != 0 {
                ExDeleteNPagedLookasideList(&raw mut (*DeviceExtension).RequestReferenceLookaside);
                (*DeviceExtension).RequestReferenceLookasideInitialized =
                    FALSE as BOOLEAN;
            }
            (*DeviceExtension).PnpState = dsRemoved;
        }

        IRP_MN_CANCEL_REMOVE_DEVICE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_CANCEL_REMOVE_DEVICE\n");
        }

        IRP_MN_STOP_DEVICE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_STOP_DEVICE\n");
            PortFdoStopAdapter(DeviceExtension);
            PortFdoDisconnectInterrupt(DeviceExtension);
            MiniportFreeAdapterResources(&raw mut (*DeviceExtension).Miniport);
            (*DeviceExtension).PnpState = dsStopped;
        }

        IRP_MN_QUERY_STOP_DEVICE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_QUERY_STOP_DEVICE\n");
        }

        IRP_MN_CANCEL_STOP_DEVICE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_CANCEL_STOP_DEVICE\n");
        }

        IRP_MN_QUERY_DEVICE_RELATIONS => {
            match (*Stack).Parameters.QueryDeviceRelations.Type as ::core::ffi::c_uint {
                BusRelations => {
                    DPRINT!("    IRP_MJ_PNP / IRP_MN_QUERY_DEVICE_RELATIONS / BusRelations\n");
                    Status = PortFdoQueryBusRelations(DeviceExtension, &raw mut Information);
                }

                RemovalRelations => {
                    DPRINT1!("    IRP_MJ_PNP / IRP_MN_QUERY_DEVICE_RELATIONS / RemovalRelations\n");
                    return ForwardIrpAndForget((*DeviceExtension).LowerDevice, Irp);
                }

                _ => {
                    DPRINT1!(
                        "    IRP_MJ_PNP / IRP_MN_QUERY_DEVICE_RELATIONS / Unknown type 0x%lx\n",
                        (*Stack).Parameters.QueryDeviceRelations.Type as ::core::ffi::c_uint
                    );
                    return ForwardIrpAndForget((*DeviceExtension).LowerDevice, Irp);
                }
            }
        }

        IRP_MN_FILTER_RESOURCE_REQUIREMENTS => {
            DPRINT!("IRP_MJ_PNP / IRP_MN_FILTER_RESOURCE_REQUIREMENTS\n");
            PortFdoFilterRequirements(DeviceExtension, Irp);
            return ForwardIrpAndForget((*DeviceExtension).LowerDevice, Irp);
        }

        IRP_MN_QUERY_PNP_DEVICE_STATE => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_QUERY_PNP_DEVICE_STATE\n");
        }

        IRP_MN_DEVICE_USAGE_NOTIFICATION => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_DEVICE_USAGE_NOTIFICATION\n");
        }

        IRP_MN_SURPRISE_REMOVAL => {
            DPRINT1!("IRP_MJ_PNP / IRP_MN_SURPRISE_REMOVAL\n");
        }

        _ => {
            DPRINT1!(
                "IRP_MJ_PNP / Unknown IOCTL 0x%lx\n",
                (*Stack).MinorFunction as ::core::ffi::c_int
            );
            return ForwardIrpAndForget((*DeviceExtension).LowerDevice, Irp);
        }
    }

    (*Irp).IoStatus.Information = Information;
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as CCHAR));

    return Status;
}

#[no_mangle]
pub unsafe extern "system" fn FdoFindLunAboveDispatch(
    FdoExtension: PFDO_DEVICE_EXTENSION,
    Bus: ULONG,
    Target: ULONG,
    Lun: ULONG,
) -> PPDO_DEVICE_EXTENSION {
    let mut PdoExtension: PPDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut OldIrql: KIRQL = 0;

    /* At device IRQL the caller is an ISR or synchronized routine and already holds a lock */
    if KeGetCurrentIrql() as ULONG >= (*FdoExtension).InterruptIrql {
        return FdoScanPdoList(FdoExtension, Bus, Target, Lun);
    }

    OldIrql = PortFdoAcquireInterruptLocks(FdoExtension);
    PdoExtension = FdoScanPdoList(FdoExtension, Bus, Target, Lun);
    PortFdoReleaseInterruptLocks(FdoExtension, OldIrql);

    return PdoExtension;
}

unsafe extern "C" fn FdoScanPdoList(
    FdoExtension: PFDO_DEVICE_EXTENSION,
    Bus: ULONG,
    Target: ULONG,
    Lun: ULONG,
) -> PPDO_DEVICE_EXTENSION {
    let mut PdoExtension: PPDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut PdoEntry: PLIST_ENTRY;
    PdoEntry = (*FdoExtension).PdoListHead.Flink as PLIST_ENTRY;
    while PdoEntry != core::ptr::addr_of_mut!((*FdoExtension).PdoListHead) {
        PdoExtension = ((PdoEntry as ULONG_PTR)
            .wrapping_sub(core::mem::offset_of!(PDO_DEVICE_EXTENSION, PdoListEntry) as ULONG_PTR))
            as PPDO_DEVICE_EXTENSION;
        if (*PdoExtension).Bus == Bus
            && (*PdoExtension).Target == Target
            && (*PdoExtension).Lun == Lun
        {
            return PdoExtension;
        }
        PdoEntry = (*PdoEntry).Flink as PLIST_ENTRY;
    }

    core::ptr::null_mut()
}

unsafe extern "C" fn PortFdoAcquireInterruptLocks(
    mut FdoExtension: PFDO_DEVICE_EXTENSION,
) -> KIRQL {
    let mut OldIrql: KIRQL = 0;
    let mut Index: ULONG = 0;

    OldIrql = KeGetCurrentIrql();

    if (*FdoExtension).MessageInterrupts == 0 {
        if !(*FdoExtension).Interrupt.is_null() {
            OldIrql = KeAcquireInterruptSpinLock((*FdoExtension).Interrupt);
        }

        return OldIrql;
    }

    /* Each message has its own lock, a routine on any of them may be reading the list */
    Index = 0;
    while Index < (*(*FdoExtension).MessageInfo).MessageCount {
        let mut Irql: KIRQL = KeAcquireInterruptSpinLock(
            (*(core::ptr::addr_of_mut!((*(*FdoExtension).MessageInfo).MessageInfo)
                as *mut IO_INTERRUPT_MESSAGE_INFO_ENTRY)
                .offset(Index as isize))
            .InterruptObject,
        );

        if Index == 0 {
            OldIrql = Irql;
        }

        Index = Index.wrapping_add(1);
    }

    return OldIrql;
}

#[no_mangle]
pub unsafe extern "system" fn PortFdoBusChangeDpc(Dpc: PKDPC, DeferredContext: PVOID, SystemArgument1: PVOID, SystemArgument2: PVOID) {
    let FdoExtension: PFDO_DEVICE_EXTENSION = DeferredContext as PFDO_DEVICE_EXTENSION;

    UNREFERENCED_PARAMETER!(Dpc);
    UNREFERENCED_PARAMETER!(SystemArgument1);
    UNREFERENCED_PARAMETER!(SystemArgument2);

    DPRINT1!("Bus change, invalidating bus relations\n");

    IoInvalidateDeviceRelations((*FdoExtension).PhysicalDevice, BusRelations);
}

unsafe extern "C" fn PortFdoConnectMessageInterrupt(
    DeviceExtension: PFDO_DEVICE_EXTENSION,
) -> NTSTATUS {
    let mut Parameters: IO_CONNECT_INTERRUPT_PARAMETERS = core::mem::zeroed();
    let mut Status: NTSTATUS;

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Parameters) as PVOID,
        core::mem::size_of::<IO_CONNECT_INTERRUPT_PARAMETERS>(),
    );

    Parameters.Version = CONNECT_MESSAGE_BASED;
    Parameters.__bindgen_anon_1.MessageBased.PhysicalDeviceObject = (*DeviceExtension).PhysicalDevice;
    Parameters.__bindgen_anon_1.MessageBased.ConnectionContext.InterruptMessageTable =
        core::ptr::addr_of_mut!((*DeviceExtension).MessageInfo);
    Parameters.__bindgen_anon_1.MessageBased.MessageServiceRoutine = Some(PortFdoMessageInterruptRoutine);
    Parameters.__bindgen_anon_1.MessageBased.ServiceContext = DeviceExtension as PVOID;
    Parameters.__bindgen_anon_1.MessageBased.SpinLock = core::ptr::null_mut();
    Parameters.__bindgen_anon_1.MessageBased.SynchronizeIrql = 0;
    Parameters.__bindgen_anon_1.MessageBased.FloatingSave = FALSE;
    Parameters.__bindgen_anon_1.MessageBased.FallBackServiceRoutine = Some(PortFdoInterruptRoutine);

    Status = IoConnectInterruptEx(core::ptr::addr_of_mut!(Parameters));
    if !NT_SUCCESS(Status) {
        DPRINT1!("IoConnectInterruptEx() failed (Status 0x%08lx)\n", Status);
        return Status;
    }

    if Parameters.Version == CONNECT_LINE_BASED {
        /* No MSI, the line interrupt object came back in the same union */
        (*DeviceExtension).Interrupt = (*DeviceExtension).MessageInfo as PKINTERRUPT;
        (*DeviceExtension).MessageInfo = core::ptr::null_mut();

        DPRINT1!("Adapter fell back to a line interrupt\n");
        return STATUS_SUCCESS;
    }

    (*DeviceExtension).MessageInterrupts = TRUE;
    (*DeviceExtension).InterruptIrql = (*(*DeviceExtension).MessageInfo).UnifiedIrql as _;

    /* The synchronization helpers work on a single interrupt object */
    if (*(*DeviceExtension).MessageInfo).MessageCount > 0 {
        (*DeviceExtension).Interrupt = (*(*DeviceExtension).MessageInfo)
            .MessageInfo[0 as usize]
            .InterruptObject;
    }

    DPRINT1!(
        "Connected %lu message interrupts at IRQL %lu\n",
        (*(*DeviceExtension).MessageInfo).MessageCount,
        (*DeviceExtension).InterruptIrql
    );

    return STATUS_SUCCESS;
}

unsafe extern "C" fn PortFdoDisconnectInterrupt(mut DeviceExtension: PFDO_DEVICE_EXTENSION) {
    let mut Parameters: IO_DISCONNECT_INTERRUPT_PARAMETERS = core::mem::zeroed();

    DPRINT!("PortFdoDisconnectInterrupt(%p)\n", DeviceExtension);

    if (*DeviceExtension).MessageInterrupts != 0 {
        Parameters.Version = CONNECT_MESSAGE_BASED;
        Parameters.ConnectionContext.InterruptMessageTable = (*DeviceExtension).MessageInfo;
        IoDisconnectInterruptEx(core::ptr::addr_of_mut!(Parameters));

        (*DeviceExtension).MessageInterrupts = FALSE;
        (*DeviceExtension).MessageInfo = core::ptr::null_mut();
    } else if !(*DeviceExtension).Interrupt.is_null() {
        IoDisconnectInterrupt((*DeviceExtension).Interrupt);
    }

    (*DeviceExtension).Interrupt = core::ptr::null_mut();
    (*DeviceExtension).InterruptIrql = 0;
}

#[no_mangle]
pub unsafe extern "system" fn PortFdoLinkPdo(
    FdoExtension: PFDO_DEVICE_EXTENSION,
    PdoExtension: PPDO_DEVICE_EXTENSION,
) {
    let mut LockHandle: KLOCK_QUEUE_HANDLE = core::mem::zeroed();
    let mut OldIrql: KIRQL = 0;

    KeAcquireInStackQueuedSpinLock(core::ptr::addr_of_mut!((*FdoExtension).PdoListLock), core::ptr::addr_of_mut!(LockHandle));
    OldIrql = PortFdoAcquireInterruptLocks(FdoExtension);

    InsertHeadList(core::ptr::addr_of_mut!((*FdoExtension).PdoListHead), core::ptr::addr_of_mut!((*PdoExtension).PdoListEntry));
    (*FdoExtension).PdoCount = (*FdoExtension).PdoCount.wrapping_add(1);

    PortFdoReleaseInterruptLocks(FdoExtension, OldIrql);
    KeReleaseInStackQueuedSpinLock(core::ptr::addr_of_mut!(LockHandle));
}

unsafe extern "system" fn PortFdoMessageInterruptRoutine(Interrupt: PKINTERRUPT, ServiceContext: PVOID, MessageId: ULONG) -> BOOLEAN {
    let mut DeviceExtension: PFDO_DEVICE_EXTENSION = core::ptr::null_mut();

    UNREFERENCED_PARAMETER!(Interrupt);

    DeviceExtension = ServiceContext as PFDO_DEVICE_EXTENSION;

    return MiniportHwMSInterrupt(core::ptr::addr_of_mut!((*DeviceExtension).Miniport), MessageId);
}

unsafe extern "C" fn PortFdoReleaseInterruptLocks(
    mut FdoExtension: PFDO_DEVICE_EXTENSION,
    mut OldIrql: KIRQL,
) {
    let mut Index: ULONG = 0;

    if (*FdoExtension).MessageInterrupts == 0 {
        if !(*FdoExtension).Interrupt.is_null() {
            KeReleaseInterruptSpinLock((*FdoExtension).Interrupt, OldIrql);
        }

        return;
    }

    /* Only the first lock taken drops back to the caller's IRQL */
    Index = (*(*FdoExtension).MessageInfo).MessageCount;
    while Index > 0 {
        KeReleaseInterruptSpinLock(
            (*(core::ptr::addr_of_mut!((*(*FdoExtension).MessageInfo).MessageInfo)
                as *mut IO_INTERRUPT_MESSAGE_INFO_ENTRY)
                .offset(Index.wrapping_sub(1 as ULONG) as isize))
            .InterruptObject,
            if Index == 1 {
                OldIrql
            } else {
                KeGetCurrentIrql()
            },
        );
        Index = Index.wrapping_sub(1);
    }
}

unsafe extern "C" fn PortFdoStopAdapter(FdoExtension: PFDO_DEVICE_EXTENSION) {
    let mut OldIrql: KIRQL = 0;
    OldIrql = PortFdoAcquireInterruptLocks(FdoExtension);
    MiniportAdapterControl(core::ptr::addr_of_mut!((*FdoExtension).Miniport), ScsiStopAdapter, core::ptr::null_mut());
    PortFdoReleaseInterruptLocks(FdoExtension, OldIrql);
}

#[no_mangle]
pub unsafe extern "system" fn PortFdoUnlinkPdo(
    FdoExtension: PFDO_DEVICE_EXTENSION,
    PdoExtension: PPDO_DEVICE_EXTENSION,
) {
    let mut LockHandle: KLOCK_QUEUE_HANDLE = core::mem::zeroed();
    let mut OldIrql: KIRQL = 0;

    KeAcquireInStackQueuedSpinLock(core::ptr::addr_of_mut!((*FdoExtension).PdoListLock), core::ptr::addr_of_mut!(LockHandle));
    OldIrql = PortFdoAcquireInterruptLocks(FdoExtension);

    RemoveEntryList(core::ptr::addr_of_mut!((*PdoExtension).PdoListEntry));
    (*FdoExtension).PdoCount = (*FdoExtension).PdoCount.wrapping_sub(1);

    PortFdoReleaseInterruptLocks(FdoExtension, OldIrql);
    KeReleaseInStackQueuedSpinLock(core::ptr::addr_of_mut!(LockHandle));
}
