use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::port_wavepci_cpp_h::GetWavePciMiniport;
use crate::portcls::irpstream_cpp_h::NewIrpQueue;
use crate::portcls::undoc_cpp_h::PcHandlePropertyWithTable;
use ntkrnl_sys::ddk::{HRESULT, IID, KeStallExecutionProcessor, PDEVICE_OBJECT, PFILE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER, PPHYSICAL_ADDRESS, RtlCompareMemory};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct SETSTREAM_CONTEXT {
    pub Pin: *mut CPortPinWavePci,
    pub WorkItem: PIO_WORKITEM,
    pub State: KSSTATE,
}

pub type PSETSTREAM_CONTEXT = *mut SETSTREAM_CONTEXT;

























#[no_mangle]
pub unsafe extern "system" fn PinWavePciAllocatorFraming(Irp: PIRP, Request: PKSIDENTIFIER, Data: PVOID) -> NTSTATUS {
    let mut Pin: *mut CPortPinWavePci = core::ptr::null_mut();
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).PortPin);
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWavePci;

    if (*Request).Flags & KSPROPERTY_TYPE_GET != 0 {
        // copy pin framing
        core::ptr::copy(
            core::ptr::addr_of!((*Pin).m_AllocatorFraming) as *const u8,
            Data as *mut u8,
            core::mem::size_of::<KSALLOCATOR_FRAMING>() as usize,
        );

        (*Irp).IoStatus.Information = core::mem::size_of::<KSALLOCATOR_FRAMING>() as _;
        return STATUS_SUCCESS;
    }

    // not supported
    return STATUS_NOT_SUPPORTED;
}
#[no_mangle]
pub unsafe extern "system" fn PinWavePciAudioPosition(Irp: PIRP, Request: PKSIDENTIFIER, Data: PVOID) -> NTSTATUS {
    let mut Pin: *mut CPortPinWavePci;
    let mut Descriptor: *mut SUBDEVICE_DESCRIPTOR;

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as *mut SUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).PortPin);
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWavePci;

    //sanity check
    PC_ASSERT!((*Pin).m_Stream);

    if (*Request).Flags & KSPROPERTY_TYPE_GET != 0 {
        // FIXME non multithreading-safe
        // copy audio position
        core::ptr::copy(
            core::ptr::addr_of!((*Pin).m_Position) as *const u8,
            Data as *mut u8,
            core::mem::size_of::<KSAUDIO_POSITION>(),
        );

        DPRINT!("Play %lu Record %lu\n", (*Pin).m_Position.PlayOffset, (*Pin).m_Position.WriteOffset);
        (*Irp).IoStatus.Information = (core::mem::size_of::<KSAUDIO_POSITION>() as usize) as _;
        return STATUS_SUCCESS;
    }

    // not supported
    return STATUS_NOT_SUPPORTED;
}
#[no_mangle]
pub unsafe extern "system" fn PinWavePciState(
    Irp: PIRP,
    Request: PKSIDENTIFIER,
    Data: PVOID,
) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;
    let mut Pin: *mut CPortPinWavePci;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut FirstTag: PVOID = core::mem::zeroed();
    let mut LastTag: PVOID = core::mem::zeroed();
    let mut MappingsRevoked: ULONG = 0;
    let State: PKSSTATE = Data as PKSSTATE;

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).PortPin);
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWavePci;

    //sanity check
    PC_ASSERT!((*Pin).m_Stream);

    if ((*Request).Flags & KSPROPERTY_TYPE_SET) != 0 {
        // try set stream
        Status = (*(*Pin).m_Stream).SetState(*State);

        DPRINT!("Setting state %u %x\n", *State, Status);
        if NT_SUCCESS!(Status) != false {
            // store new state
            (*Pin).m_State = *State;
            if (*(*Pin).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING
                && (*Pin).m_State == KSSTATE_STOP
            {
                // FIXME
                // complete with successful state
                (*(*Pin).m_IrpQueue).CancelBuffers();
                while (*(*Pin).m_IrpQueue).GetAcquiredTagRange(
                    core::ptr::addr_of_mut!(FirstTag),
                    core::ptr::addr_of_mut!(LastTag),
                ) != 0
                {
                    Status = (*(*Pin).m_Stream).RevokeMappings(
                        FirstTag,
                        LastTag,
                        core::ptr::addr_of_mut!(MappingsRevoked),
                    );
                    DPRINT!("RevokeMappings Status %lx MappingsRevoked: %lu\n", Status, MappingsRevoked);
                    KeStallExecutionProcessor(10);
                }
                (*Pin).m_Position.PlayOffset = 0;
                (*Pin).m_Position.WriteOffset = 0;
            } else if (*Pin).m_State == KSSTATE_STOP {
                (*(*Pin).m_IrpQueue).CancelBuffers();
                while (*(*Pin).m_IrpQueue).GetAcquiredTagRange(
                    core::ptr::addr_of_mut!(FirstTag),
                    core::ptr::addr_of_mut!(LastTag),
                ) != 0
                {
                    Status = (*(*Pin).m_Stream).RevokeMappings(
                        FirstTag,
                        LastTag,
                        core::ptr::addr_of_mut!(MappingsRevoked),
                    );
                    DPRINT!("RevokeMappings Status %lx MappingsRevoked: %lu\n", Status, MappingsRevoked);
                    KeStallExecutionProcessor(10);
                }
                (*Pin).m_Position.PlayOffset = 0;
                (*Pin).m_Position.WriteOffset = 0;
            }
            // store result
            (*Irp).IoStatus.Information = core::mem::size_of::<KSSTATE>() as _;

        }
        // store result
        (*Irp).IoStatus.Information = core::mem::size_of::<KSSTATE>() as _;
        return Status;
    } else if ((*Request).Flags & KSPROPERTY_TYPE_GET) != 0 {
        // get current stream state
        *State = (*Pin).m_State;
        // store result
        (*Irp).IoStatus.Information = core::mem::size_of::<KSSTATE>() as _;

        return STATUS_SUCCESS;
    }

    // unsupported request
    return STATUS_NOT_SUPPORTED;
}
#[no_mangle]
pub unsafe extern "system" fn PinWavePciDataFormat(
    Irp: PIRP,
    Request: PKSIDENTIFIER,
    Data: PVOID,
) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;
    let mut Pin: *mut CPortPinWavePci;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut IoStack: PIO_STACK_LOCATION;

    // get current irp stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).PortPin);

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWavePci;

    //sanity check
    PC_ASSERT!((*Pin).m_Stream);
    PC_ASSERT!((*Pin).m_Format);

    if ((*Request).Flags & KSPROPERTY_TYPE_SET) != 0 {
        // try to change data format
        let mut NewDataFormat: PKSDATAFORMAT = core::ptr::null_mut();
        let DataFormat: PKSDATAFORMAT = (*Irp).UserBuffer as PKSDATAFORMAT;
        let Size: ULONG = min((*(*Pin).m_Format).__bindgen_anon_1.FormatSize, (*DataFormat).__bindgen_anon_1.FormatSize);

        if (RtlCompareMemory(
            DataFormat as *const core::ffi::c_void,
            (*Pin).m_Format as *const core::ffi::c_void,
            (Size) as SIZE_T,
        ) as ULONG) == Size
        {
            // format is identical
            (*Irp).IoStatus.Information = (*DataFormat).__bindgen_anon_1.FormatSize as _;
            return STATUS_SUCCESS;
        }

        // new change request
        PC_ASSERT!((*Pin).m_State == KSSTATE_STOP);
        // FIXME queue a work item when Irql != PASSIVE_LEVEL
        PC_ASSERT!(KeGetCurrentIrql() == (PASSIVE_LEVEL as u8));

        // allocate new data format
        NewDataFormat = AllocateItem(
            NonPagedPool,
            ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T,
            TAG_PORTCLASS,
        ) as PKSDATAFORMAT;
        if NewDataFormat.is_null() {
            // not enough memory
            return STATUS_NO_MEMORY;
        }

        // copy new data format
        core::ptr::copy(
            DataFormat as *const u8,
            NewDataFormat as *mut u8,
            (*DataFormat).__bindgen_anon_1.FormatSize as usize,
        );

        // set new format
        Status = (*(*Pin).m_Stream).SetFormat(NewDataFormat);
        if NT_SUCCESS!(Status) {
            // free old format
            FreeItem((*Pin).m_Format as *mut core::ffi::c_void, TAG_PORTCLASS);

            // store new format
            (*Pin).m_Format = NewDataFormat;
            (*Irp).IoStatus.Information = (*NewDataFormat).__bindgen_anon_1.FormatSize as _;
        } else {
            // failed to set format
            FreeItem(NewDataFormat as *mut core::ffi::c_void, TAG_PORTCLASS);
        }

        // done
        return Status;
    } else if ((*Request).Flags & KSPROPERTY_TYPE_GET) != 0 {
        // get current data format
        PC_ASSERT!((*Pin).m_Format);

        if (*(*Pin).m_Format).__bindgen_anon_1.FormatSize > (*IoStack).Parameters.DeviceIoControl.OutputBufferLength {
            // buffer too small
            (*Irp).IoStatus.Information = (*(*Pin).m_Format).__bindgen_anon_1.FormatSize as _;
            return STATUS_MORE_ENTRIES;
        }
        // copy data format
        core::ptr::copy(
            (*Pin).m_Format as *const u8,
            Data as *mut u8,
            (*(*Pin).m_Format).__bindgen_anon_1.FormatSize as usize,
        );
        // store result size
        (*Irp).IoStatus.Information = (*(*Pin).m_Format).__bindgen_anon_1.FormatSize as _;

        // done
        return STATUS_SUCCESS;
    }

    // unsupported request
    return STATUS_NOT_SUPPORTED;
}
#[no_mangle]
pub unsafe extern "C" fn NewPortPinWavePci(OutPin: *mut *mut IPortPinWavePci) -> NTSTATUS {
    let This: *mut CPortPinWavePci = CPortPinWavePci__new_in_0(
        cxx_operator_new(
            core::mem::size_of::<CPortPinWavePci>(),
            NonPagedPool,
            TAG_PORTCLASS,
        ) as *mut CPortPinWavePci,
        core::ptr::null_mut(),
    );
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    // store result
    *OutPin = core::ptr::addr_of_mut!((*This).__base0.__base0) as *mut IPortPinWavePci;

    return STATUS_SUCCESS;
}

impl CPortPinWavePci {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        //DPRINT("CPortPinWavePci::QueryInterface entered\n");

        if IsEqualGUIDAligned(refiid, &IID_IIrpTarget) != false
            || IsEqualGUIDAligned(refiid, &IID_IUnknown) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut IIrpTarget as PUNKNOWN) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if IsEqualGUIDAligned(refiid, &IID_IServiceSink) != false {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PSERVICESINK) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if IsEqualGUIDAligned(refiid, &IID_IPortWavePciStream) != false {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTWAVEPCISTREAM) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        UNIMPLEMENTED!();

        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn DeviceIoControl(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut IoStack: PIO_STACK_LOCATION;

        IoStack = IoGetCurrentIrpStackLocation(Irp);

        if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_PROPERTY {
            return (*this_).HandleKsProperty(Irp);
        } else if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_WRITE_STREAM || (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_READ_STREAM {
            return (*this_).HandleKsStream(Irp);
        }

        UNIMPLEMENTED!();

        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Read(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        KsDispatchInvalidDeviceRequest(DeviceObject, Irp)
    }
    pub unsafe fn Write(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let _ = this_;
        KsDispatchInvalidDeviceRequest(DeviceObject, Irp)
    }
    pub unsafe fn Flush(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Close(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;

        if !(*this_).m_Format.is_null() {
            // free format
            FreeItem((*this_).m_Format as *mut core::ffi::c_void, TAG_PORTCLASS);

            // format is freed
            (*this_).m_Format = core::ptr::null_mut();
        }

        if !(*this_).m_IrpQueue.is_null() {
            // cancel remaining irps
            (*(*this_).m_IrpQueue).CancelBuffers();

            // release irp queue
            (*(*this_).m_IrpQueue).Release();

            // queue is freed
            (*this_).m_IrpQueue = core::ptr::null_mut();
        }

        if !(*this_).m_ServiceGroup.is_null() {
            // remove member from service group
            (*(*this_).m_ServiceGroup).RemoveMember(core::ptr::addr_of_mut!((*this_).__base0.__base0) as PSERVICESINK);

            // do not release service group, it is released by the miniport object
            (*this_).m_ServiceGroup = core::ptr::null_mut();
        }

        if !(*this_).m_Stream.is_null() {
            if (*this_).m_State != KSSTATE_STOP {
                // stop stream
                Status = (*(*this_).m_Stream).SetState(KSSTATE_STOP);
                if !NT_SUCCESS!(Status) {
                    DPRINT!(b"Warning: failed to stop stream with %x\n\0".as_ptr() as *const i8, Status);
                    PC_ASSERT!(0);
                }
            }
            // set state to stop
            (*this_).m_State = KSSTATE_STOP;

            DPRINT!(b"Closing stream at Irql %u\n\0".as_ptr() as *const i8, KeGetCurrentIrql());

            // release stream
            (*(*this_).m_Stream).Release();

            // stream is now freed
            (*this_).m_Stream = core::ptr::null_mut();
        }

        if !(*this_).m_Filter.is_null() {
            // disconnect pin from filter
            (*(*this_).m_Filter).FreePin(core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTPINWAVEPCI);

            // release filter reference
            (*(*this_).m_Filter).Release();

            // pin is done with filter
            (*this_).m_Filter = core::ptr::null_mut();
        }

        if !(*this_).m_Port.is_null() {
            // release reference to port driver
            (*(*this_).m_Port).Release();

            // work is done for port
            (*this_).m_Port = core::ptr::null_mut();
        }

        // successfully complete irp
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

        return STATUS_SUCCESS;
    }
    pub unsafe fn QuerySecurity(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn SetSecurity(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn FastDeviceIoControl(&mut self, FileObject: PFILE_OBJECT,
        Wait: BOOLEAN,
        InputBuffer: PVOID,
        InputBufferLength: ULONG,
        OutputBuffer: PVOID,
        OutputBufferLength: ULONG,
        IoControlCode: ULONG,
        StatusBlock: PIO_STATUS_BLOCK,
        DeviceObject: PDEVICE_OBJECT,
    ) -> BOOLEAN {
        let this_: *mut Self = self;
        FALSE
    }
    pub unsafe fn FastRead(&mut self, FileObject: PFILE_OBJECT,
        FileOffset: PLARGE_INTEGER,
        Length: ULONG,
        Wait: BOOLEAN,
        LockKey: ULONG,
        Buffer: PVOID,
        StatusBlock: PIO_STATUS_BLOCK,
        DeviceObject: PDEVICE_OBJECT,
    ) -> BOOLEAN {
        let this_: *mut Self = self;
        FALSE
    }
    pub unsafe fn FastWrite(&mut self, FileObject: PFILE_OBJECT,
        FileOffset: PLARGE_INTEGER,
        Length: ULONG,
        Wait: BOOLEAN,
        LockKey: ULONG,
        Buffer: PVOID,
        StatusBlock: PIO_STATUS_BLOCK,
        DeviceObject: PDEVICE_OBJECT,
    ) -> BOOLEAN {
        let this_: *mut Self = self;
        FALSE
    }
    pub unsafe fn Init(&mut self, mut Port: PPORTWAVEPCI, mut Filter: PPORTFILTERWAVEPCI, ConnectDetails: *mut KSPIN_CONNECT, KsPinDescriptor: *mut KSPIN_DESCRIPTOR, DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut DataFormat: PKSDATAFORMAT;
        let mut Capture: BOOLEAN;
        let mut Subdevice: *mut ISubdevice = core::ptr::null_mut();
        let mut SubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();

        // check if it is a source / sink pin
        if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_IN
        {
            // sink pin
            Capture = FALSE;
        }
        else if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_OUT
        {
            // source pin
            Capture = TRUE;
        }
        else
        {
            // Was DbgBreakPoint + `while(TRUE);`. PcValidateConnectRequest now refuses such a pin
            // before Init; fail rather than spin if a caller ever gets here another way.
            DPRINT1!("Unexpected Communication %u DataFlow %u\n", (*KsPinDescriptor).Communication, (*KsPinDescriptor).DataFlow);
            return STATUS_INVALID_DEVICE_REQUEST;
        }

        // add port / filter reference
        (*Port).AddRef();
        (*Filter).AddRef();

        // initialize pin
        (*this_).m_Port = Port as *mut IPortWavePci;
        (*this_).m_Filter = Filter as *mut IPortFilterWavePci;
        (*this_).m_KsPinDescriptor = KsPinDescriptor;
        (*this_).m_ConnectDetails = ConnectDetails;
        (*this_).m_Miniport = GetWavePciMiniport((Port).cast());
        (*this_).m_DeviceObject = DeviceObject;
        (*this_).m_State = KSSTATE_STOP;
        (*this_).m_Capture = Capture as BOOL;

        DPRINT!("IPortPinWavePci_fnInit entered\n");

        // get dataformat
        DataFormat = ConnectDetails.add(1) as PKSDATAFORMAT;

        // allocate data format
        (*this_).m_Format = AllocateItem(NonPagedPool, ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T, TAG_PORTCLASS) as PKSDATAFORMAT;
        if (*this_).m_Format.is_null()
        {
            // release references
            (*(*this_).m_Port).Release();
            (*(*this_).m_Filter).Release();

            // no dangling pointers
            Port = core::ptr::null_mut();
            Filter = core::ptr::null_mut();

            // failed to allocate data format
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // copy data format
        core::ptr::copy(DataFormat as *const u8, (*this_).m_Format as *mut u8, (*DataFormat).__bindgen_anon_1.FormatSize as usize);

        // allocate new stream
        Status = (*(*this_).m_Miniport).NewStream(core::ptr::addr_of_mut!((*this_).m_Stream),
                                       core::ptr::null_mut(),
                                       NonPagedPool,
                                       (core::ptr::addr_of_mut!((*this_).__base0.__base0)) as PPORTWAVEPCISTREAM,
                                       (*ConnectDetails).PinId,
                                       Capture,
                                       (*this_).m_Format,
                                       core::ptr::addr_of_mut!((*this_).m_DmaChannel),
                                       core::ptr::addr_of_mut!((*this_).m_ServiceGroup));

        DPRINT!("IPortPinWavePci_fnInit Status %x\n", Status);

        if !NT_SUCCESS!(Status)
        {
            // free references
            (*Port).Release();
            (*Filter).Release();

            // free data format
            FreeItem((*this_).m_Format as PVOID, TAG_PORTCLASS);

            // no dangling pointers
            (*this_).m_Port = core::ptr::null_mut();
            (*this_).m_Filter = core::ptr::null_mut();
            (*this_).m_Format = core::ptr::null_mut();

            // failed to allocate stream
            return Status;
        }

        // get allocator requirements for pin
        Status = (*(*this_).m_Stream).GetAllocatorFraming(core::ptr::addr_of_mut!((*this_).m_AllocatorFraming));
        if NT_SUCCESS!(Status)
        {
            DPRINT!("OptionFlags %x RequirementsFlag %x PoolType %x Frames %lu FrameSize %lu FileAlignment %lu\n",
                   (*this_).m_AllocatorFraming.__bindgen_anon_1.OptionsFlags, (*this_).m_AllocatorFraming.__bindgen_anon_1.RequirementsFlags, (*this_).m_AllocatorFraming.PoolType, (*this_).m_AllocatorFraming.Frames, (*this_).m_AllocatorFraming.FrameSize, (*this_).m_AllocatorFraming.FileAlignment);
        }

        // allocate new irp queue
        Status = NewIrpQueue(core::ptr::addr_of_mut!((*this_).m_IrpQueue));
        if !NT_SUCCESS!(Status)
        {
            // free references
            (*Port).Release();
            (*Filter).Release();
            (*(*this_).m_Stream).Release();

            // free data format
            FreeItem((*this_).m_Format as PVOID, TAG_PORTCLASS);

            // no dangling pointers
            (*this_).m_Port = core::ptr::null_mut();
            (*this_).m_Filter = core::ptr::null_mut();
            (*this_).m_Format = core::ptr::null_mut();
            (*this_).m_Stream = core::ptr::null_mut();

            // failed to allocate irp queue
            return Status;
        }

        // initialize irp queue
        Status = (*(*this_).m_IrpQueue).Init(ConnectDetails, KsPinDescriptor, (*this_).m_AllocatorFraming.FrameSize, (*this_).m_AllocatorFraming.FileAlignment, (TRUE as u32));
        if !NT_SUCCESS!(Status)
        {
            // this should never happen

        }

        // get subdevice interface
        Status = (*Port).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(Subdevice) as *mut PVOID);

        if !NT_SUCCESS!(Status)
        {
            // this function should never fail

        }

        // get subdevice descriptor
        Status = (*Subdevice).GetDescriptor(core::ptr::addr_of_mut!(SubDeviceDescriptor));
        if !NT_SUCCESS!(Status)
        {
            // this function should never fail

        }

        // release subdevice
        (*Subdevice).Release();

        /* set up subdevice descriptor */
        core::ptr::write_bytes(core::ptr::addr_of_mut!((*this_).m_Descriptor) as *mut u8, 0, core::mem::size_of::<SUBDEVICE_DESCRIPTOR>());
        (*this_).m_Descriptor.FilterPropertySet = (PinWavePciPropertySet).as_mut_ptr();
        (*this_).m_Descriptor.FilterPropertySetCount = (core::mem::size_of_val(&*core::ptr::addr_of!(PinWavePciPropertySet)) / core::mem::size_of::<KSPROPERTY_SET>()) as ULONG;
        (*this_).m_Descriptor.UnknownStream = (*this_).m_Stream as PUNKNOWN;
        (*this_).m_Descriptor.DeviceDescriptor = (*SubDeviceDescriptor).DeviceDescriptor;
        (*this_).m_Descriptor.UnknownMiniport = (*SubDeviceDescriptor).UnknownMiniport;
        (*this_).m_Descriptor.PortPin = this_ as PVOID;

        if !(*this_).m_ServiceGroup.is_null()
        {
            Status = (*(*this_).m_ServiceGroup).AddMember((core::ptr::addr_of_mut!((*this_).__base0.__base0)) as PSERVICESINK);
            if !NT_SUCCESS!(Status)
            {
                // free references
                (*(*this_).m_Stream).Release();
                (*Port).Release();
                (*Filter).Release();

                // free data format
                FreeItem((*this_).m_Format as PVOID, TAG_PORTCLASS);

                // no dangling pointers
                (*this_).m_Stream = core::ptr::null_mut();
                (*this_).m_Port = core::ptr::null_mut();
                (*this_).m_Filter = core::ptr::null_mut();
                (*this_).m_Format = core::ptr::null_mut();

                // failed to add to service group
                return Status;
            }
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetIrpStream(&mut self) -> PVOID {
        let this_: *mut Self = self;
        return (*this_).m_IrpQueue as PVOID;
    }
    pub unsafe fn GetMiniport(&mut self) -> PMINIPORT {
        let this_: *mut Self = self;
        return (*this_).m_Miniport as PMINIPORT;
    }
    pub unsafe fn RequestService(&mut self) {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

        if (*this_).m_State == KSSTATE_RUN {
            (*(*this_).m_Stream).Service();
            //TODO
            //generate events
        }
    }
    pub unsafe fn GetMapping(&mut self, Tag: PVOID, PhysicalAddress: PPHYSICAL_ADDRESS, VirtualAddress: *mut PVOID, ByteCount: PULONG, Flags: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));
        return (*(*this_).m_IrpQueue).GetMappingWithTag(Tag, PhysicalAddress, VirtualAddress, ByteCount, Flags);
    }
    pub unsafe fn ReleaseMapping(&mut self, Tag: PVOID) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));
        return (*(*this_).m_IrpQueue).ReleaseMappingWithTag(Tag);
    }
    pub unsafe fn TerminatePacket(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        UNIMPLEMENTED!();
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));
        return STATUS_SUCCESS;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn HandleKsProperty(&mut self, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut IoStack: PIO_STACK_LOCATION;

        IoStack = IoGetCurrentIrpStackLocation(Irp);

        if (*IoStack).Parameters.DeviceIoControl.IoControlCode != IOCTL_KS_PROPERTY {
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;

            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return STATUS_SUCCESS;
        }

        Status = PcHandlePropertyWithTable(
            Irp,
            (*this_).m_Descriptor.FilterPropertySetCount,
            (*this_).m_Descriptor.FilterPropertySet,
            &mut (*this_).m_Descriptor,
        );

        if Status == STATUS_NOT_FOUND {
            // Property = (PKSPROPERTY)IoStack->Parameters.DeviceIoControl.Type3InputBuffer;
        }

        if Status != STATUS_PENDING {
            (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        }

        return Status;
    }
    pub unsafe fn HandleKsStream(&mut self, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Data: ULONG = 0;
        InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_TotalPackets) as PLONG);

        DPRINT!("IPortPinWaveCyclic_HandleKsStream entered Total %u State %x MinData %u\n", (*this_).m_TotalPackets, (*this_).m_State, (*(*this_).m_IrpQueue).NumData());

        Status = (*(*this_).m_IrpQueue).AddMapping(Irp, core::ptr::addr_of_mut!(Data));

        if NT_SUCCESS!(Status) {
            if (*this_).m_Capture != 0 {
                (*this_).m_Position.WriteOffset = ((*this_).m_Position.WriteOffset).wrapping_add(Data as _);
            } else {
                (*this_).m_Position.PlayOffset = ((*this_).m_Position.PlayOffset).wrapping_add(Data as _);
            }

            if (*this_).m_State == KSSTATE_RUN {
                // notify stream of new mapping
                (*(*this_).m_Stream).MappingAvailable();
            }

            return STATUS_PENDING;
        }

        return Status;
    }
}
