use crate::hdaudbus::hdaudbus_cpp_h::AllocateItem;
use crate::hdaudbus::hdaudbus_cpp_h::FreeItem;
use crate::hdaudbus::pdo_cpp_h::HDA_PDORemoveDevice;
use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVICE_RELATIONS, _KWAIT_REASON_Executive, IoConnectInterrupt, IoCreateDevice, IoDeleteDevice, IoDetachDevice, IoDisconnectInterrupt, IoForwardIrpSynchronously, IoRequestDpc, KeInitializeSemaphore, KeReleaseSemaphore, KeStallExecutionProcessor, KeWaitForSingleObject, LARGE_INTEGER, MmAllocateContiguousMemory, MmFreeContiguousMemory, MmGetPhysicalAddress, MmMapIoSpace, MmUnmapIoSpace, PCM_PARTIAL_RESOURCE_DESCRIPTOR, PCM_RESOURCE_LIST, PDEVICE_OBJECT, PDEVICE_RELATIONS, PHYSICAL_ADDRESS, PIO_STACK_LOCATION, PIRP, PKINTERRUPT};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn HDA_InterruptService(Interrupt: PKINTERRUPT, ServiceContext: PVOID) -> BOOLEAN {
    let mut DeviceObject: PDEVICE_OBJECT;
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut InterruptStatus: ULONG;
    let mut RirbStatus: UCHAR;
    let mut CorbStatus: UCHAR;

    /* get device extension */
    DeviceObject = ServiceContext as PDEVICE_OBJECT;
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    // Check if this interrupt is ours
    InterruptStatus = READ_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_INTR_STATUS as usize) as *mut ULONG
    );

    DPRINT!("HDA_InterruptService %lx\n", InterruptStatus);
    if (InterruptStatus & INTR_STATUS_GLOBAL) == 0 {
        return FALSE;
    }

    // Controller or stream related?
    if InterruptStatus & INTR_STATUS_CONTROLLER != 0 {
        RirbStatus = READ_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(HDAC_RIRB_STATUS as usize)
        );
        CorbStatus = READ_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(HDAC_CORB_STATUS as usize)
        );

        // Check for incoming responses
        if RirbStatus != 0 {
            WRITE_REGISTER_UCHAR(
                (*DeviceExtension).RegBase.add(HDAC_RIRB_STATUS as usize),
                RirbStatus
            );

            if (*DeviceExtension).RirbLength == 0
            {
                /* HACK: spurious interrupt */
                return FALSE;
            }

            if (RirbStatus & (RIRB_STATUS_RESPONSE as UCHAR)) != 0 {
                IoRequestDpc(DeviceObject, core::ptr::null_mut(), core::ptr::null_mut());
            }

            if (RirbStatus & (RIRB_STATUS_OVERRUN as UCHAR)) != 0 {
                DPRINT1!("hda: RIRB Overflow\n");
            }
        }

        // Check for sending errors
        if CorbStatus != 0 {
            WRITE_REGISTER_UCHAR(
                (*DeviceExtension).RegBase.add(HDAC_CORB_STATUS as usize),
                CorbStatus
            );

            if (CorbStatus & (CORB_STATUS_MEMORY_ERROR as UCHAR)) != 0 {
                DPRINT1!("hda: CORB Memory Error!\n");
            }
        }
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_DpcForIsr(Dpc: PKDPC, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) {
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut Response: ULONG;
    let mut ResponseFlags: ULONG;
    let mut Cad: ULONG;
    let mut WritePos: USHORT;
    let mut Codec: PHDA_CODEC_ENTRY;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    WritePos = ((READ_REGISTER_USHORT(((*DeviceExtension).RegBase as usize + HDAC_RIRB_WRITE_POS as usize) as PUSHORT) as ULONG + 1 as ULONG) % (*DeviceExtension).RirbLength as ULONG) as USHORT;

    while (*DeviceExtension).RirbReadPos != (WritePos) as _ {
        'body: {
            Response = (*(*DeviceExtension).RirbBase.add((*DeviceExtension).RirbReadPos as usize)).response;
            ResponseFlags = (*(*DeviceExtension).RirbBase.add((*DeviceExtension).RirbReadPos as usize)).flags;
            Cad = ResponseFlags & RESPONSE_FLAGS_CODEC_MASK;
            DPRINT1!("Response %lx ResponseFlags %lx Cad %lx\n", Response, ResponseFlags, Cad);

            /* get codec */
            Codec = (*DeviceExtension).Codecs[Cad as usize];
            if Codec.is_null() {
                DPRINT1!("hda: response for unknown codec %x Response %x ResponseFlags %x\n", Cad, Response, ResponseFlags);
                break 'body;
            }

            /* check response count */
            if (*Codec).ResponseCount >= MAX_CODEC_RESPONSES {
                DPRINT1!("too many responses for codec %x Response %x ResponseFlags %x\n", Cad, Response, ResponseFlags);
                break 'body;
            }

            // FIXME handle unsolicited responses

            /* store response */
            (*Codec).Responses[(*Codec).ResponseCount as usize] = Response;
            (*Codec).ResponseCount += 1;
            KeReleaseSemaphore(core::ptr::addr_of_mut!((*Codec).ResponseSemaphore), (IO_NO_INCREMENT) as KPRIORITY, 1, FALSE);
        }
        (*DeviceExtension).RirbReadPos = ((((*DeviceExtension).RirbReadPos as ULONG + 1 as ULONG) % (*DeviceExtension).RirbLength as ULONG) as USHORT) as _;
    }
}
#[no_mangle]
pub unsafe extern "C" fn HDA_SendVerbs(
    DeviceObject: PDEVICE_OBJECT,
    Codec: PHDA_CODEC_ENTRY,
    Verbs: PULONG,
    Responses: PULONG,
    Count: ULONG,
) -> NTSTATUS {
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut Sent: ULONG = 0;
    let mut ReadPosition: ULONG = 0;
    let mut WritePosition: ULONG = 0;
    let mut Queued: ULONG = 0;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    /* reset response count */
    (*Codec).ResponseCount = 0;

    while Sent < Count {
        ReadPosition = READ_REGISTER_USHORT(
            (*DeviceExtension).RegBase.add(HDAC_CORB_READ_POS as usize) as PUSHORT,
        ) as ULONG;

        Queued = 0;

        while Sent < Count {
            WritePosition = ((*DeviceExtension).CorbWritePos + 1)
                % (*DeviceExtension).CorbLength;

            if WritePosition == ReadPosition {
                // There is no space left in the ring buffer; execute the
                // queued commands and wait until
                break;
            }

            let Value = *Verbs.add(Sent as usize);
            Sent += 1;
            *(*DeviceExtension).CorbBase.add(WritePosition as usize) = Value;
            (*DeviceExtension).CorbWritePos = WritePosition;
            Queued += 1;
        }

        WRITE_REGISTER_USHORT(
            (*DeviceExtension).RegBase.add(HDAC_CORB_WRITE_POS as usize) as PUSHORT,
            (*DeviceExtension).CorbWritePos as u16,
        );
    }

    loop {
        let QueuedNow = Queued;
        Queued = Queued.wrapping_sub(1);
        if QueuedNow == 0 {
            break;
        }

        let mut Timeout: LARGE_INTEGER = core::mem::zeroed();
        Timeout.QuadPart = -1000 * 10000; // 1 sec

        let waitStatus: NTSTATUS = KeWaitForSingleObject(
            core::ptr::addr_of_mut!((*Codec).ResponseSemaphore) as _,
            _KWAIT_REASON_Executive,
            (0i32) as KPROCESSOR_MODE,
            FALSE,
            core::ptr::addr_of_mut!(Timeout),
        );

        if waitStatus == STATUS_TIMEOUT {
            DPRINT1!("HDA_SendVerbs: timeout! Queued: %u\n", Queued);
            return STATUS_INVALID_DEVICE_REQUEST;
        }
    }

    if !Responses.is_null() {
        memcpy(
            Responses as *mut core::ffi::c_void,
            ((*Codec).Responses).as_ptr() as *const core::ffi::c_void,
            ((*Codec).ResponseCount as usize) * core::mem::size_of::<ULONG>(),
        );
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn HDA_InitCodec(DeviceObject: PDEVICE_OBJECT, codecAddress: ULONG) -> NTSTATUS {
    let mut Entry: PHDA_CODEC_ENTRY = core::ptr::null_mut();
    let mut verbs: [ULONG; 3] = [0; 3];
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut Response: CODEC_RESPONSE = core::mem::zeroed();
    let mut NodeId: ULONG = 0;
    let mut GroupType: ULONG = 0;
    let mut Status: NTSTATUS = 0;
    let mut AudioGroup: PHDA_CODEC_AUDIO_GROUP = core::ptr::null_mut();
    let mut ChildDeviceExtension: PHDA_PDO_DEVICE_EXTENSION = core::ptr::null_mut();

    /* lets allocate the entry */
    Entry = AllocateItem(NonPagedPool, (core::mem::size_of::<HDA_CODEC_ENTRY>()) as SIZE_T) as PHDA_CODEC_ENTRY;
    if Entry.is_null() {
        DPRINT1!("hda: failed to allocate memory\n");
        return STATUS_UNSUCCESSFUL;
    }

    /* init codec */
    (*Entry).Addr = (codecAddress) as u8;
    KeInitializeSemaphore(core::ptr::addr_of_mut!((*Entry).ResponseSemaphore), 0, (MAX_CODEC_RESPONSES) as LONG);

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    /* store codec */
    (*DeviceExtension).Codecs[codecAddress as usize] = Entry;

    verbs[0 as usize] = MAKE_VERB!(codecAddress, 0, VID_GET_PARAMETER, PID_VENDOR_ID);
    verbs[1 as usize] = MAKE_VERB!(codecAddress, 0, VID_GET_PARAMETER, PID_REVISION_ID);
    verbs[2 as usize] = MAKE_VERB!(codecAddress, 0, VID_GET_PARAMETER, PID_SUB_NODE_COUNT);

    /* get basic info */
    Status = HDA_SendVerbs(DeviceObject, Entry, verbs.as_mut_ptr(), core::ptr::addr_of_mut!(Response) as PULONG, 3);
    if !NT_SUCCESS!(Status) {
        FreeItem((Entry).cast());
        (*DeviceExtension).Codecs[codecAddress as usize] = core::ptr::null_mut();
        return Status;
    }

    /* store codec details */
    (*Entry).Major = (Response.major()) as u8;
    (*Entry).Minor = (Response.minor()) as u8;
    (*Entry).ProductId = (Response.device()) as u16;
    (*Entry).Revision = (Response.revision()) as u8;
    (*Entry).Stepping = (Response.stepping()) as u8;
    (*Entry).VendorId = (Response.vendor()) as u16;

    DPRINT1!("hda Codec %ld Vendor: %04lx Product: %04lx, Revision: %lu.%lu.%lu.%lu NodeStart %u NodeCount %u \n", codecAddress, Response.vendor(),
        Response.device(), Response.major(), Response.minor(), Response.revision(), Response.stepping(), Response.start(), Response.count());

    NodeId = Response.start();
    while NodeId < Response.start() + Response.count() {

        /* get function type */
        verbs[0 as usize] = MAKE_VERB!(codecAddress, NodeId, VID_GET_PARAMETER, PID_FUNCTION_GROUP_TYPE);

        Status = HDA_SendVerbs(DeviceObject, Entry, verbs.as_mut_ptr(), core::ptr::addr_of_mut!(GroupType), 1);
        DPRINT1!("Status %x NodeId %u GroupType %x\n", Status, NodeId, GroupType);

        if NT_SUCCESS!(Status) &&
            (GroupType & FUNCTION_GROUP_NODETYPE_MASK) == FUNCTION_GROUP_NODETYPE_AUDIO
        {
            if (*Entry).AudioGroupCount >= HDA_MAX_AUDIO_GROUPS {
                DPRINT1!("Too many audio groups in node %u. Skipping.\n", NodeId);
                break;
            }

            AudioGroup = AllocateItem(NonPagedPool, (core::mem::size_of::<HDA_CODEC_AUDIO_GROUP>()) as SIZE_T) as PHDA_CODEC_AUDIO_GROUP;
            if AudioGroup.is_null() {
                DPRINT1!("hda: insufficient memory\n");
                return STATUS_INSUFFICIENT_RESOURCES;
            }

            /* init audio group */
            (*AudioGroup).NodeId = NodeId;
            (*AudioGroup).FunctionGroup = FUNCTION_GROUP_NODETYPE_AUDIO;

            // Found an Audio Function Group!
            DPRINT1!("NodeId %x found an audio function group!\n", NodeId);

            Status = IoCreateDevice((*DeviceObject).DriverObject, core::mem::size_of::<HDA_PDO_DEVICE_EXTENSION>() as ULONG, core::ptr::null_mut(), FILE_DEVICE_SOUND, FILE_AUTOGENERATED_DEVICE_NAME, FALSE, core::ptr::addr_of_mut!((*AudioGroup).ChildPDO));
            if !NT_SUCCESS!(Status) {
                FreeItem((AudioGroup).cast());
                DPRINT1!("hda failed to create device object %x\n", Status);
                return Status;
            }

            /* init child pdo*/
            ChildDeviceExtension = (*(*AudioGroup).ChildPDO).DeviceExtension as PHDA_PDO_DEVICE_EXTENSION;
            (*ChildDeviceExtension).IsFDO = FALSE;
            (*ChildDeviceExtension).ReportedMissing = FALSE;
            (*ChildDeviceExtension).Codec = Entry;
            (*ChildDeviceExtension).AudioGroup = AudioGroup;
            (*ChildDeviceExtension).FDO = DeviceObject;

            /* setup flags */
            (*(*AudioGroup).ChildPDO).Flags |= DO_POWER_PAGABLE;
            (*(*AudioGroup).ChildPDO).Flags &= !DO_DEVICE_INITIALIZING;

            /* add audio group*/
            (*Entry).AudioGroups[(*Entry).AudioGroupCount as usize] = AudioGroup;
            (*Entry).AudioGroupCount += 1;
        }
        NodeId += 1;
    }
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_InitCorbRirbPos(DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut corbSize: UCHAR;
    let mut value: UCHAR;
    let mut rirbSize: UCHAR;
    let mut HighestPhysicalAddress: PHYSICAL_ADDRESS = core::mem::zeroed();
    let mut CorbPhysicalAddress: PHYSICAL_ADDRESS = core::mem::zeroed();
    let mut Index: ULONG;
    let mut corbReadPointer: USHORT;
    let mut rirbWritePointer: USHORT;
    let mut interruptValue: USHORT;
    let mut corbControl: USHORT;
    let mut rirbControl: USHORT;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    // Determine and set size of CORB
    corbSize = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _)));
    if (corbSize & (CORB_SIZE_CAP_256_ENTRIES as UCHAR)) != 0 {
        (*DeviceExtension).CorbLength = 256;

        value = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _))) & (!HDAC_CORB_SIZE_MASK) as u8;
        WRITE_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _)), value | (CORB_SIZE_256_ENTRIES as UCHAR));
    }
    else if corbSize & (CORB_SIZE_CAP_16_ENTRIES as UCHAR) != 0 {
        (*DeviceExtension).CorbLength = 16;

        value = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _))) & (!HDAC_CORB_SIZE_MASK) as u8;
        WRITE_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _)), value | (CORB_SIZE_16_ENTRIES as UCHAR));
    }
    else if corbSize & (CORB_SIZE_CAP_2_ENTRIES as UCHAR) != 0 {
        (*DeviceExtension).CorbLength = 2;

        value = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _))) & (!HDAC_CORB_SIZE_MASK) as u8;
        WRITE_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_CORB_SIZE as _)), value | (CORB_SIZE_2_ENTRIES as UCHAR));
    }

    // Determine and set size of RIRB
    rirbSize = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _)));
    if rirbSize & (RIRB_SIZE_CAP_256_ENTRIES as UCHAR) != 0 {
        (*DeviceExtension).RirbLength = 256;

        value = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _))) & (!HDAC_RIRB_SIZE_MASK) as u8;
        WRITE_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _)), value | (RIRB_SIZE_256_ENTRIES as UCHAR));
    }
    else if rirbSize & (RIRB_SIZE_CAP_16_ENTRIES as UCHAR) != 0 {
        (*DeviceExtension).RirbLength = 16;

        value = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _))) & (!HDAC_RIRB_SIZE_MASK) as u8;
        WRITE_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _)), value | (RIRB_SIZE_16_ENTRIES as UCHAR));
    }
    else if rirbSize & (RIRB_SIZE_CAP_2_ENTRIES as UCHAR) != 0 {
        (*DeviceExtension).RirbLength = 2;

        value = READ_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _))) & (!HDAC_RIRB_SIZE_MASK) as u8;
        WRITE_REGISTER_UCHAR((*DeviceExtension).RegBase.add((HDAC_RIRB_SIZE as _)), value | (RIRB_SIZE_2_ENTRIES as UCHAR));
    }

    /* init corb */
    HighestPhysicalAddress.QuadPart = 0x00000000FFFFFFFF;
    (*DeviceExtension).CorbBase = MmAllocateContiguousMemory((PAGE_SIZE * 3) as SIZE_T, HighestPhysicalAddress) as PULONG;

    // FIXME align rirb 128bytes

    CorbPhysicalAddress = MmGetPhysicalAddress((*DeviceExtension).CorbBase as PVOID);

    // Program CORB/RIRB for these locations
    WRITE_REGISTER_ULONG((*DeviceExtension).RegBase.add((HDAC_CORB_BASE_LOWER as _)) as PULONG, CorbPhysicalAddress.__bindgen_anon_1.LowPart);
    WRITE_REGISTER_ULONG((*DeviceExtension).RegBase.add((HDAC_CORB_BASE_UPPER as _)) as PULONG, (CorbPhysicalAddress.__bindgen_anon_1.HighPart) as ULONG);

    (*DeviceExtension).RirbBase = ((*DeviceExtension).CorbBase as ULONG_PTR + (PAGE_SIZE as ULONG_PTR)) as PRIRB_RESPONSE;
    CorbPhysicalAddress.QuadPart += (PAGE_SIZE as LONGLONG);
    WRITE_REGISTER_ULONG((*DeviceExtension).RegBase.add((HDAC_RIRB_BASE_LOWER as _)) as PULONG, CorbPhysicalAddress.__bindgen_anon_1.LowPart);
    WRITE_REGISTER_ULONG((*DeviceExtension).RegBase.add((HDAC_RIRB_BASE_UPPER as _)) as PULONG, (CorbPhysicalAddress.__bindgen_anon_1.HighPart) as ULONG);

    // Program DMA position update
    (*DeviceExtension).StreamPositions = ((*DeviceExtension).RirbBase as ULONG_PTR + (PAGE_SIZE as ULONG_PTR)) as PVOID;
    CorbPhysicalAddress.QuadPart += (PAGE_SIZE as LONGLONG);
    WRITE_REGISTER_ULONG((*DeviceExtension).RegBase.add((HDAC_DMA_POSITION_BASE_LOWER as _)) as PULONG, CorbPhysicalAddress.__bindgen_anon_1.LowPart);
    WRITE_REGISTER_ULONG((*DeviceExtension).RegBase.add((HDAC_DMA_POSITION_BASE_UPPER as _)) as PULONG, (CorbPhysicalAddress.__bindgen_anon_1.HighPart) as ULONG);

    value = (READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_WRITE_POS as _)) as PUSHORT) & (!HDAC_CORB_WRITE_POS_MASK) as u16) as UCHAR;
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_WRITE_POS as _)) as PUSHORT, (value) as USHORT);

    // Reset CORB read pointer. Preserve bits marked as RsvdP.
    // After setting the reset bit, we must wait for the hardware
    // to acknowledge it, then manually unset it and wait for that
    // to be acknowledged as well.
    corbReadPointer = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_READ_POS as _)) as PUSHORT);

    corbReadPointer |= (CORB_READ_POS_RESET as u16);
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_READ_POS as _)) as PUSHORT, corbReadPointer);

    Index = 0;
    while Index < 10 {
        KeStallExecutionProcessor(100);
        corbReadPointer = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_READ_POS as _)) as PUSHORT);
        if (corbReadPointer & (CORB_READ_POS_RESET as USHORT)) != 0 {
            break;
        }
        Index += 1;
    }
    if (corbReadPointer & (CORB_READ_POS_RESET as USHORT)) == 0 {
        DPRINT1!("hda: CORB read pointer reset not acknowledged\n");

        // According to HDA spec v1.0a ch3.3.21, software must read the
        // bit as 1 to verify that the reset completed. However, at least
        // some nVidia HDA controllers do not update the bit after reset.
        // Thus don't fail here on nVidia controllers.
        //if (controller->pci_info.vendor_id != PCI_VENDOR_NVIDIA)
        //	return B_BUSY;
    }

    corbReadPointer &= (!CORB_READ_POS_RESET) as u16;
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_READ_POS as _)) as PUSHORT, corbReadPointer);
    Index = 0;
    while Index < 10 {
        KeStallExecutionProcessor(100);
        corbReadPointer = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_READ_POS as _)) as PUSHORT);
        if (corbReadPointer & (CORB_READ_POS_RESET as USHORT)) == 0 {
            break;
        }
        Index += 1;
    }
    if (corbReadPointer & (CORB_READ_POS_RESET as USHORT)) != 0 {
        DPRINT1!("hda: CORB read pointer reset failed\n");
        return STATUS_UNSUCCESSFUL;
    }

    // Reset RIRB write pointer
    rirbWritePointer = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_RIRB_WRITE_POS as _)) as PUSHORT) & (!RIRB_WRITE_POS_RESET) as u16;
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_RIRB_WRITE_POS as _)) as PUSHORT, rirbWritePointer | (RIRB_WRITE_POS_RESET as USHORT));

    // Generate interrupt for every response
    interruptValue = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_RESPONSE_INTR_COUNT as _)) as PUSHORT) & (!HDAC_RESPONSE_INTR_COUNT_MASK) as u16;
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_RESPONSE_INTR_COUNT as _)) as PUSHORT, interruptValue | 1);

    // Setup cached read/write indices
    (*DeviceExtension).RirbReadPos = 1;
    (*DeviceExtension).CorbWritePos = 0;

    // Gentlemen, start your engines...
    corbControl = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_CONTROL as _)) as PUSHORT) & (!HDAC_CORB_CONTROL_MASK) as u16;
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_CORB_CONTROL as _)) as PUSHORT, corbControl | (CORB_CONTROL_RUN as USHORT) | (CORB_CONTROL_MEMORY_ERROR_INTR as u16));

    rirbControl = READ_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_RIRB_CONTROL as _)) as PUSHORT) & (!HDAC_RIRB_CONTROL_MASK) as u16;
    WRITE_REGISTER_USHORT((*DeviceExtension).RegBase.add((HDAC_RIRB_CONTROL as _)) as PUSHORT, rirbControl | (RIRB_CONTROL_DMA_ENABLE as USHORT) | (RIRB_CONTROL_OVERRUN_INTR as u16) | (RIRB_CONTROL_RESPONSE_INTR as u16));

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_ResetController(DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
    let mut ValCapabilities: USHORT = 0;
    let mut Index: ULONG = 0;
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut InputStreams: ULONG = 0;
    let mut OutputStreams: ULONG = 0;
    let mut BiDirStreams: ULONG = 0;
    let mut Control: ULONG = 0;
    let mut corbControl: UCHAR = 0;
    let mut rirbControl: UCHAR = 0;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    /* read caps */
    ValCapabilities = READ_REGISTER_USHORT(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CAP as usize) as PUSHORT
    );

    InputStreams = (GLOBAL_CAP_INPUT_STREAMS!(ValCapabilities)) as u32;
    OutputStreams = (GLOBAL_CAP_OUTPUT_STREAMS!(ValCapabilities)) as u32;
    BiDirStreams = (GLOBAL_CAP_BIDIR_STREAMS!(ValCapabilities)) as u32;

    DPRINT1!("NumInputStreams %u\n", InputStreams);
    DPRINT1!("NumOutputStreams %u\n", OutputStreams);
    DPRINT1!("NumBiDirStreams %u\n", BiDirStreams);

    /* stop all streams */
    Index = 0;
    while Index < InputStreams {
        WRITE_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(
                (HDAC_STREAM_CONTROL0 + HDAC_STREAM_BASE + HDAC_INPUT_STREAM_OFFSET!(Index)) as usize
            ),
            0
        );
        WRITE_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(
                (HDAC_STREAM_STATUS + HDAC_STREAM_BASE + HDAC_INPUT_STREAM_OFFSET!(Index)) as usize
            ),
            0
        );
        Index += 1;
    }

    Index = 0;
    while Index < OutputStreams {
        WRITE_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(
                (HDAC_STREAM_CONTROL0 + HDAC_STREAM_BASE + HDAC_OUTPUT_STREAM_OFFSET!(InputStreams, Index)) as usize
            ),
            0
        );
        WRITE_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(
                (HDAC_STREAM_STATUS + HDAC_STREAM_BASE + HDAC_OUTPUT_STREAM_OFFSET!(InputStreams, Index)) as usize
            ),
            0
        );
        Index += 1;
    }

    Index = 0;
    while Index < BiDirStreams {
        WRITE_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(
                (HDAC_STREAM_CONTROL0 + HDAC_STREAM_BASE + HDAC_BIDIR_STREAM_OFFSET!(InputStreams, OutputStreams, Index)) as usize
            ),
            0
        );
        WRITE_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(
                (HDAC_STREAM_STATUS + HDAC_STREAM_BASE + HDAC_BIDIR_STREAM_OFFSET!(InputStreams, OutputStreams, Index)) as usize
            ),
            0
        );
        Index += 1;
    }

    // stop DMA
    Control = (READ_REGISTER_UCHAR(
        (*DeviceExtension).RegBase.add(HDAC_CORB_CONTROL as usize)
    ) & (!HDAC_CORB_CONTROL_MASK) as u8) as ULONG;
    WRITE_REGISTER_UCHAR(
        (*DeviceExtension).RegBase.add(HDAC_CORB_CONTROL as usize),
        (Control) as UCHAR
    );

    Control = (READ_REGISTER_UCHAR(
        (*DeviceExtension).RegBase.add(HDAC_RIRB_CONTROL as usize)
    ) & (!HDAC_RIRB_CONTROL_MASK) as u8) as ULONG;
    WRITE_REGISTER_UCHAR(
        (*DeviceExtension).RegBase.add(HDAC_RIRB_CONTROL as usize),
        (Control) as UCHAR
    );

    let mut timeout: i32 = 0;
    while timeout < 10 {
        KeStallExecutionProcessor(100);

        corbControl = READ_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(HDAC_CORB_CONTROL as usize)
        );
        rirbControl = READ_REGISTER_UCHAR(
            (*DeviceExtension).RegBase.add(HDAC_RIRB_CONTROL as usize)
        );
        if corbControl == 0 && rirbControl == 0 {
            break;
        }
        timeout += 1;
    }
    if corbControl != 0 || rirbControl != 0 {
        DPRINT1!("hda: unable to stop dma\n");
        return STATUS_UNSUCCESSFUL;
    }

    // reset DMA position buffer
    WRITE_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_DMA_POSITION_BASE_LOWER as usize) as PULONG,
        0
    );
    WRITE_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_DMA_POSITION_BASE_UPPER as usize) as PULONG,
        0
    );

    // Set reset bit - it must be asserted for at least 100us
    Control = READ_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG
    );
    WRITE_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG,
        Control & !GLOBAL_CONTROL_RESET
    );

    // Both reset transitions get 100 ms, as Linux's azx_reset allows: 1 ms (10 x
    // 100us, the old bound) is too short for the Lynx Point PCH's controller on the
    // OptiPlex 9020, which then failed START with "unable to exit reset".
    timeout = 0;
    while timeout < 1000 {
        KeStallExecutionProcessor(100);

        Control = READ_REGISTER_ULONG(
            (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG
        );
        if (Control & GLOBAL_CONTROL_RESET) == 0 {
            break;
        }
        timeout += 1;
    }
    if (Control & GLOBAL_CONTROL_RESET) != 0 {
        DPRINT1!("hda: unable to reset controller\n");
        return STATUS_UNSUCCESSFUL;
    }

    // Unset reset bit
    Control = READ_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG
    );
    WRITE_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG,
        Control | GLOBAL_CONTROL_RESET
    );

    timeout = 0;
    while timeout < 1000 {
        KeStallExecutionProcessor(100);

        Control = READ_REGISTER_ULONG(
            (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG
        );
        if (Control & GLOBAL_CONTROL_RESET) != 0 {
            break;
        }
        timeout += 1;
    }
    if (Control & GLOBAL_CONTROL_RESET) == 0 {
        DPRINT1!("hda: unable to exit reset\n");
        return STATUS_UNSUCCESSFUL;
    }

    // Wait for codecs to finish their own reset (apparently needs more
    // time than documented in the specs)
    KeStallExecutionProcessor(1000);

    // Enable unsolicited responses
    Control = READ_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG
    );
    WRITE_REGISTER_ULONG(
        (*DeviceExtension).RegBase.add(HDAC_GLOBAL_CONTROL as usize) as PULONG,
        Control | GLOBAL_CONTROL_UNSOLICITED
    );

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_FDOStartDevice(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut Resources: PCM_RESOURCE_LIST;
    let mut Index: ULONG;
    let mut Value: USHORT;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    /* forward irp to lower device */
    if IoForwardIrpSynchronously((*DeviceExtension).LowerDevice, Irp) == 0
    {
        return STATUS_INVALID_DEVICE_REQUEST;
    }
    Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
    if !NT_SUCCESS!(Status)
    {
        // failed to start
        DPRINT1!("HDA_StartDevice Lower device failed to start %x\n", Status);
        return Status;
    }

    /* get current irp stack location */
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    Resources = (*IoStack).Parameters.StartDevice.AllocatedResourcesTranslated;
    Index = 0;
    while Index < (*Resources).List[0 as usize].PartialResourceList.Count
    {
        let Descriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR = core::ptr::addr_of_mut!(
            (*{ let flex: *mut [_; 1] = core::ptr::addr_of_mut!((*Resources).List[0 as usize].PartialResourceList.PartialDescriptors); core::ptr::addr_of_mut!((*flex)[0]) }.add(Index as usize))
        );

        if (*Descriptor).r#Type == CmResourceTypeMemory
        {
            (*DeviceExtension).RegLength = ((*Descriptor).u.Memory.Length) as _;
            (*DeviceExtension).RegBase = MmMapIoSpace(
                (*Descriptor).u.Memory.Start,
                ((*Descriptor).u.Memory.Length) as SIZE_T,
                MmNonCached,
            ) as PUCHAR;
            if (*DeviceExtension).RegBase.is_null()
            {
                DPRINT1!("[HDAB] Failed to map registers\n");
                Status = STATUS_UNSUCCESSFUL;
                break;
            }
        }
        else if (*Descriptor).r#Type == CmResourceTypeInterrupt
        {
            Status = IoConnectInterrupt(
                core::ptr::addr_of_mut!((*DeviceExtension).Interrupt),
                Some(HDA_InterruptService),
                (DeviceObject).cast(),
                core::ptr::null_mut(),
                (*Descriptor).u.Interrupt.Vector,
                ((*Descriptor).u.Interrupt.Level) as KIRQL,
                ((*Descriptor).u.Interrupt.Level) as KIRQL,
                ((*Descriptor).Flags & (CM_RESOURCE_INTERRUPT_LATCHED as u16)) as KINTERRUPT_MODE,
                ((((*Descriptor).ShareDisposition) as u32 != CmResourceShareDeviceExclusive)) as u8,
                (*Descriptor).u.Interrupt.Affinity,
                FALSE,
            );
            if !NT_SUCCESS!(Status)
            {
                DPRINT1!("[HDAB] Failed to connect interrupt. Status=%lx\n", Status);
                break;
            }

        }
        Index += 1;
    }

    if NT_SUCCESS!(Status)
    {
        // Get controller into valid state
        Status = HDA_ResetController(DeviceObject);
        if !NT_SUCCESS!(Status) { return Status; }

        // Setup CORB/RIRB/DMA POS
        Status = HDA_InitCorbRirbPos(DeviceObject);
        if !NT_SUCCESS!(Status) { return Status; }

        // Don't enable codec state change interrupts. We don't handle
        // them, as we want to use the STATE_STATUS register to identify
        // available codecs. We'd have to clear that register in the interrupt
        // handler to 'ack' the codec change.
        Value = READ_REGISTER_USHORT(((*DeviceExtension).RegBase.add(HDAC_WAKE_ENABLE as usize)) as PUSHORT) & (!HDAC_WAKE_ENABLE_MASK) as u16;
        WRITE_REGISTER_USHORT(((*DeviceExtension).RegBase.add(HDAC_WAKE_ENABLE as usize)) as PUSHORT, Value);

        // Enable controller interrupts
        WRITE_REGISTER_ULONG(((*DeviceExtension).RegBase.add(HDAC_INTR_CONTROL as usize)) as PULONG, INTR_CONTROL_GLOBAL_ENABLE | INTR_CONTROL_CONTROLLER_ENABLE);

        KeStallExecutionProcessor(1000);

        Value = READ_REGISTER_USHORT(((*DeviceExtension).RegBase.add(HDAC_STATE_STATUS as usize)) as PUSHORT);
        if Value == 0 {
            DPRINT1!("hda: bad codec status\n");
            return STATUS_UNSUCCESSFUL;
        }
        WRITE_REGISTER_USHORT(((*DeviceExtension).RegBase.add(HDAC_STATE_STATUS as usize)) as PUSHORT, Value);

        // Create codecs
        DPRINT1!("Codecs %lx\n", Value as core::ffi::c_uint);
        Index = 0;
        while Index < HDA_MAX_CODECS {
            if ((Value as ULONG) & (1 << Index)) != 0 {
                HDA_InitCodec(DeviceObject, Index);
            }
            Index += 1;
        }
    }

    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_FDORemoveDevice(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut CodecIndex: ULONG;
    let mut AFGIndex: ULONG;
    let mut CodecEntry: PHDA_CODEC_ENTRY;
    let mut ChildPDO: PDEVICE_OBJECT;
    let mut ChildDeviceExtension: PHDA_PDO_DEVICE_EXTENSION;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
    IoSkipCurrentIrpStackLocation(Irp);
    Status = IoCallDriver((*DeviceExtension).LowerDevice, Irp);

    IoDetachDevice((*DeviceExtension).LowerDevice);

    /* Disconnect before unmapping: the line is shared, and the ISR reads the
     * registers. */
    if !(*DeviceExtension).Interrupt.is_null() {
        IoDisconnectInterrupt((*DeviceExtension).Interrupt);
        (*DeviceExtension).Interrupt = core::ptr::null_mut();
    }
    if !(*DeviceExtension).RegBase.is_null() {
        MmUnmapIoSpace(((*DeviceExtension).RegBase).cast(),
                       (*DeviceExtension).RegLength);
        (*DeviceExtension).RegBase = core::ptr::null_mut();
    }
    if !(*DeviceExtension).CorbBase.is_null() {
        MmFreeContiguousMemory(((*DeviceExtension).CorbBase).cast());
    }

    CodecIndex = 0;
    while CodecIndex < HDA_MAX_CODECS {
        'codec: {
            CodecEntry = (*DeviceExtension).Codecs[CodecIndex as usize];
            if CodecEntry.is_null() {
                break 'codec;
            }

            AFGIndex = 0;
            while AFGIndex < (*CodecEntry).AudioGroupCount {
                ChildPDO = (*(*CodecEntry).AudioGroups[AFGIndex as usize]).ChildPDO;
                if !ChildPDO.is_null() {
                    ChildDeviceExtension = (*ChildPDO).DeviceExtension as PHDA_PDO_DEVICE_EXTENSION;
                    (*ChildDeviceExtension).Codec = core::ptr::null_mut();
                    (*ChildDeviceExtension).AudioGroup = core::ptr::null_mut();
                    (*ChildDeviceExtension).FDO = core::ptr::null_mut();
                    (*ChildDeviceExtension).ReportedMissing = TRUE;
                    HDA_PDORemoveDevice(ChildPDO);
                }
                FreeItem(((*CodecEntry).AudioGroups[AFGIndex as usize]).cast());
                AFGIndex += 1;
            }
            FreeItem((CodecEntry).cast());
        }
        CodecIndex += 1;
    }

    IoDeleteDevice(DeviceObject);

    Status
}

#[no_mangle]
pub unsafe extern "system" fn HDA_FDOQueryBusRelations(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut DeviceCount: ULONG;
    let mut CodecIndex: ULONG;
    let mut AFGIndex: ULONG;
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut Codec: PHDA_CODEC_ENTRY;
    let mut DeviceRelations: PDEVICE_RELATIONS;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    DeviceCount = 0;
    CodecIndex = 0;
    while CodecIndex < HDA_MAX_CODECS {
        'body: {
            if (*DeviceExtension).Codecs[CodecIndex as usize].is_null() {
                break 'body;
            }

            Codec = (*DeviceExtension).Codecs[CodecIndex as usize];
            DeviceCount += (*Codec).AudioGroupCount;
        }
        CodecIndex += 1;
    }

    if DeviceCount == 0 {
        return STATUS_UNSUCCESSFUL;
    }

    DeviceRelations = AllocateItem(
        NonPagedPool,
        (core::mem::size_of::<DEVICE_RELATIONS>()
            + (if DeviceCount > 1 {
                core::mem::size_of::<PDEVICE_OBJECT>() * ((DeviceCount - 1) as usize)
            } else {
                0 as usize
            })) as SIZE_T,
    ) as PDEVICE_RELATIONS;
    if DeviceRelations.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*DeviceRelations).Count = 0;
    CodecIndex = 0;
    while CodecIndex < HDA_MAX_CODECS {
        'body: {
            if (*DeviceExtension).Codecs[CodecIndex as usize].is_null() {
                break 'body;
            }

            Codec = (*DeviceExtension).Codecs[CodecIndex as usize];

            AFGIndex = 0;
            while AFGIndex < (*Codec).AudioGroupCount {
                (*core::ptr::addr_of_mut!((*DeviceRelations).Objects[0]).add((*DeviceRelations).Count as usize)) =
                    (*(*Codec).AudioGroups[AFGIndex as usize]).ChildPDO;
                ObReferenceObject(((*(*Codec).AudioGroups[AFGIndex as usize]).ChildPDO).cast());
                (*DeviceRelations).Count += 1;
                AFGIndex += 1;
            }
        }
        CodecIndex += 1;
    }

    /* FIXME handle existing device relations */

    /* store device relations */
    (*Irp).IoStatus.Information = DeviceRelations as ULONG_PTR;

    /* done */
    return STATUS_SUCCESS;
}
