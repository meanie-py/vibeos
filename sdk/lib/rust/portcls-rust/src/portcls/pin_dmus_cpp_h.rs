use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::port_dmus_cpp_h::GetDMusMiniport;
use crate::portcls::irpstream_cpp_h::NewIrpQueue;
use ntkrnl_sys::ddk::{ExInitializeNPagedLookasideList, HRESULT, IID, PDEVICE_OBJECT, PFILE_OBJECT, PHYSICAL_ADDRESS, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct DMUS_KERNEL_EVENT_WITH_TAG {
    pub Event: DMUS_KERNEL_EVENT,
    pub Tag: PVOID,
}
pub type PDMUS_KERNEL_EVENT_WITH_TAG = *mut DMUS_KERNEL_EVENT_WITH_TAG;

#[repr(C)]
pub struct SETSTREAM_CONTEXT {
    pub Pin: *mut CPortPinDMus,
    pub WorkItem: PIO_WORKITEM,
    pub State: KSSTATE,
}
pub type PSETSTREAM_CONTEXT = *mut SETSTREAM_CONTEXT;



































#[no_mangle]
pub unsafe extern "C" fn NewPortPinDMus(OutPin: *mut *mut IPortPinDMus) -> NTSTATUS {
    let mut This: *mut CPortPinDMus;

    This = CPortPinDMus__new_in_0((cxx_operator_new(core::mem::size_of::<CPortPinDMus>(), (NonPagedPool) as POOL_TYPE, (TAG_PORTCLASS) as _)) as *mut CPortPinDMus, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    // store result
    *OutPin = core::ptr::addr_of_mut!((*This).__base0.__base0) as *mut IPortPinDMus;

    return STATUS_SUCCESS;
}

impl CPortPinDMus {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;

        if IsEqualGUIDAligned(refiid as *const IID, &IID_IIrpTarget as *const IID) != false ||
            IsEqualGUIDAligned(refiid as *const IID, &IID_IUnknown as *const IID) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN as PVOID;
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
        UNIMPLEMENTED!();

        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Read(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Write(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        KsDispatchInvalidDeviceRequest(DeviceObject, Irp)
    }
    pub unsafe fn Flush(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Close(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut SubDevice: *mut ISubdevice = core::ptr::null_mut();
        let mut Descriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();

        if !(*this_).m_ServiceGroup.is_null() {
            (*(*this_).m_ServiceGroup).RemoveMember(this_ as PSERVICESINK);
        }

        if !(*this_).m_MidiStream.is_null() {
            if (*this_).m_State != KSSTATE_STOP {
                (*(*this_).m_MidiStream).SetState(KSSTATE_STOP);
                (*this_).m_State = KSSTATE_STOP;
            }
            DPRINT!("Closing stream at Irql %u\n", KeGetCurrentIrql());
            (*(*this_).m_MidiStream).Release();
        }

        Status = (*(*this_).m_Port).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(SubDevice) as *mut PVOID);
        if NT_SUCCESS!(Status) {
            Status = (*SubDevice).GetDescriptor(core::ptr::addr_of_mut!(Descriptor));
            if NT_SUCCESS!(Status) {
                // release reference count
                (*((*Descriptor).Factory.Instances).add((*(*this_).m_ConnectDetails).PinId as usize)).CurrentPinInstanceCount -= 1;
            }
            (*SubDevice).Release();
        }

        if !(*this_).m_Format.is_null() {
            FreeItem(((*this_).m_Format).cast(), TAG_PORTCLASS);
            (*this_).m_Format = core::ptr::null_mut();
        }

        // complete the irp
        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

        // destroy DMus pin
        (*(*this_).m_Filter).FreePin(core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTPINDMUS);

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
    pub unsafe fn Init(&mut self, Port: PPORTDMUS, Filter: PPORTFILTERDMUS, ConnectDetails: *mut KSPIN_CONNECT, KsPinDescriptor: *mut KSPIN_DESCRIPTOR, DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut DataFormat: PKSDATAFORMAT;
        let mut Type: DMUS_STREAM_TYPE;

        (*Port).AddRef();
        (*Filter).AddRef();

        (*this_).m_Port = Port;
        (*this_).m_Filter = Filter;
        (*this_).m_KsPinDescriptor = KsPinDescriptor;
        (*this_).m_ConnectDetails = ConnectDetails;
        (*this_).m_DeviceObject = DeviceObject;

        GetDMusMiniport(Port, core::ptr::addr_of_mut!((*this_).m_Miniport), core::ptr::addr_of_mut!((*this_).m_MidiMiniport));

        DataFormat = ConnectDetails.add(1 as usize) as PKSDATAFORMAT;

        DPRINT!("CPortPinDMus::Init entered\n");

        (*this_).m_Format = AllocateItem(NonPagedPool, ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T, TAG_PORTCLASS) as PKSDATAFORMAT;
        if (*this_).m_Format.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        core::ptr::copy(DataFormat as *const u8, (*this_).m_Format as *mut u8, (*DataFormat).__bindgen_anon_1.FormatSize as usize);

        if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_IN {
            Type = DMUS_STREAM_MIDI_RENDER;
        } else if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_OUT {
            Type = DMUS_STREAM_MIDI_CAPTURE;
        } else {
            // Was DbgBreakPoint + `while(TRUE);`. PcValidateConnectRequest now refuses such a pin
            // before Init; fail rather than spin if a caller ever gets here another way.
            DPRINT1!("Unexpected Communication %u DataFlow %u\n", (*KsPinDescriptor).Communication, (*KsPinDescriptor).DataFlow);
            return STATUS_INVALID_DEVICE_REQUEST;
        }

        Status = NewIrpQueue(core::ptr::addr_of_mut!((*this_).m_IrpQueue));
        if !NT_SUCCESS!(Status) {
            DPRINT!("Failed to allocate IrpQueue with %x\n", Status);
            return Status;
        }

        if !(*this_).m_MidiMiniport.is_null() {
            Status = (*(*this_).m_MidiMiniport).NewStream(core::ptr::addr_of_mut!((*this_).m_MidiStream), core::ptr::null_mut(), NonPagedPool, (*ConnectDetails).PinId, (Type) as u8, (*this_).m_Format, core::ptr::addr_of_mut!((*this_).m_ServiceGroup));

            DPRINT!("CPortPinDMus::Init Status %x\n", Status);

            if !NT_SUCCESS!(Status) {
                return Status;
            }
        } else {
            Status = (*(*this_).m_Miniport).NewStream(core::ptr::addr_of_mut!((*this_).m_Mxf), core::ptr::null_mut(), NonPagedPool, (*ConnectDetails).PinId, Type, (*this_).m_Format, core::ptr::addr_of_mut!((*this_).m_ServiceGroup), this_ as PAllocatorMXF, this_ as PMASTERCLOCK, core::ptr::addr_of_mut!((*this_).m_SchedulePreFetch));

            DPRINT!("CPortPinDMus::Init Status %x\n", Status);

            if !NT_SUCCESS!(Status) {
                return Status;
            }

            if Type == DMUS_STREAM_MIDI_CAPTURE {
                Status = (*(*this_).m_Mxf).ConnectOutput(this_ as PMXF);
                if !NT_SUCCESS!(Status) {
                    DPRINT!("IMXF_ConnectOutput failed with Status %x\n", Status);
                    return Status;
                }
            }

            ExInitializeNPagedLookasideList(core::ptr::addr_of_mut!((*this_).m_LookAsideEvent), None, None, 0, (core::mem::size_of::<DMUS_KERNEL_EVENT_WITH_TAG>()) as SIZE_T, TAG_PORTCLASS, 0);
            ExInitializeNPagedLookasideList(core::ptr::addr_of_mut!((*this_).m_LookAsideBuffer), None, None, 0, (PAGE_SIZE) as SIZE_T, TAG_PORTCLASS, 0);
        }

        if !(*this_).m_ServiceGroup.is_null() {
            Status = (*(*this_).m_ServiceGroup).AddMember(this_ as PSERVICESINK);
            if !NT_SUCCESS!(Status) {
                DPRINT!("Failed to add pin to service group\n");
                return Status;
            }
        }

        Status = (*(*this_).m_IrpQueue).Init(ConnectDetails, KsPinDescriptor, 0, 0, (FALSE as u32));
        if !NT_SUCCESS!(Status) {
            DPRINT!("IrpQueue_Init failed with %x\n", Status);
            return Status;
        }

        (*this_).m_State = KSSTATE_STOP;
        (*this_).m_Capture = Type;

        return STATUS_SUCCESS;
    }
    pub unsafe fn Notify(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_ServiceGroup).RequestService();
    }
    pub unsafe fn RequestService(&mut self) {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

        if !(*this_).m_MidiStream.is_null() {
            (*this_).TransferMidiData();
        } else if !(*this_).m_Mxf.is_null() {
            (*this_).TransferMidiDataToDMus();
        }
    }
    pub unsafe fn GetTime(&mut self, prtTime: *mut REFERENCE_TIME,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        STATUS_SUCCESS
    }
    pub unsafe fn SetState(&mut self, State: KSSTATE,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        STATUS_NOT_IMPLEMENTED
    }
    pub unsafe fn PutMessage(&mut self, pDMKEvt: PDMUS_KERNEL_EVENT) -> NTSTATUS {
        let this_: *mut Self = self;
        ExFreeToNPagedLookasideList(core::ptr::addr_of_mut!((*this_).m_LookAsideEvent), pDMKEvt as PVOID);
        return STATUS_SUCCESS;
    }
    pub unsafe fn ConnectOutput(&mut self, sinkMXF: PMXF,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        STATUS_NOT_IMPLEMENTED
    }
    pub unsafe fn DisconnectOutput(&mut self, sinkMXF: PMXF,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        STATUS_NOT_IMPLEMENTED
    }
    pub unsafe fn GetMessage(&mut self, ppDMKEvt: *mut PDMUS_KERNEL_EVENT) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Buffer: *mut core::ffi::c_void;

        Buffer = ExAllocateFromNPagedLookasideList(core::ptr::addr_of_mut!((*this_).m_LookAsideEvent));
        if Buffer.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        *ppDMKEvt = Buffer as PDMUS_KERNEL_EVENT;
        RtlZeroMemory!(Buffer, core::mem::size_of::<DMUS_KERNEL_EVENT>());
        return STATUS_SUCCESS;
    }
    pub unsafe fn GetBufferSize(&mut self) -> USHORT {
        let this_: *mut Self = self;
        (PAGE_SIZE as u16)
    }
    pub unsafe fn GetBuffer(&mut self, ppBuffer: *mut PBYTE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Buffer: PVOID;

        Buffer = ExAllocateFromNPagedLookasideList(core::ptr::addr_of_mut!((*this_).m_LookAsideBuffer));
        if Buffer.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        *ppBuffer = Buffer as PBYTE;
        RtlZeroMemory!(Buffer, PAGE_SIZE);
        return STATUS_SUCCESS;
    }
    pub unsafe fn PutBuffer(&mut self, pBuffer: PBYTE) -> NTSTATUS {
        let this_: *mut Self = self;
        let Event: PDMUS_KERNEL_EVENT_WITH_TAG = pBuffer as PDMUS_KERNEL_EVENT_WITH_TAG;

        (*(*this_).m_IrpQueue).ReleaseMappingWithTag((*Event).Tag);

        ExFreeToNPagedLookasideList(core::ptr::addr_of_mut!((*this_).m_LookAsideBuffer), pBuffer as PVOID);
        return STATUS_SUCCESS;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn TransferMidiDataToDMus(&mut self) {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS = 0;
        let mut PhysicalAddress: PHYSICAL_ADDRESS = core::mem::zeroed();
        let mut BufferSize: ULONG = 0;
        let mut Flags: ULONG = 0;
        let mut Buffer: PVOID = core::ptr::null_mut();
        let mut Event: *mut DMUS_KERNEL_EVENT_WITH_TAG = core::ptr::null_mut();
        let mut LastEvent: *mut DMUS_KERNEL_EVENT_WITH_TAG = core::ptr::null_mut();
        let mut Root: *mut DMUS_KERNEL_EVENT_WITH_TAG = core::ptr::null_mut();

        loop {
            (*this_).m_LastTag += 1;
            Status = (*(*this_).m_IrpQueue).GetMappingWithTag(
                UlongToPtr!((*this_).m_LastTag),
                core::ptr::addr_of_mut!(PhysicalAddress),
                core::ptr::addr_of_mut!(Buffer),
                core::ptr::addr_of_mut!(BufferSize),
                core::ptr::addr_of_mut!(Flags),
            );
            if !NT_SUCCESS!(Status) {
                break;
            }

            Status = (*this_).GetMessage(
                core::ptr::addr_of_mut!(Event) as *mut PDMUS_KERNEL_EVENT,
            );
            if !NT_SUCCESS!(Status) {
                break;
            }

            //FIXME
            //set up struct
            //Event->Event.usFlags = DMUS_KEF_EVENT_COMPLETE;
            (*Event).Event.cbStruct = core::mem::size_of::<DMUS_KERNEL_EVENT>() as _;
            (*Event).Event.cbEvent = BufferSize as USHORT;
            (*Event).Event.uData.pbData = Buffer as PBYTE;

            if (Root).is_null() {
                Root = Event;
            } else {
                (*LastEvent).Event.pNextEvt = Event as *mut _DMUS_KERNEL_EVENT;
            }

            LastEvent = Event;
            (*LastEvent).Event.pNextEvt = core::ptr::null_mut();
            (*LastEvent).Tag = UlongToPtr!((*this_).m_LastTag);

            if ((TRUE) == 0) {
                break;
            }
        }

        if (Root).is_null() {
            return;
        }

        Status = (*(*this_).m_Mxf).PutMessage(Root as PDMUS_KERNEL_EVENT);
        DPRINT!("Status %x\n", Status);
    }
    pub unsafe fn TransferMidiData(&mut self) {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS = 0;
        let mut Buffer: *mut u8 = core::ptr::null_mut();
        let mut BufferSize: ULONG = 0;
        let mut BytesWritten: ULONG = 0;

        loop {
            Status = (*(*this_).m_IrpQueue).GetMapping(
                core::ptr::addr_of_mut!(Buffer),
                core::ptr::addr_of_mut!(BufferSize),
            );
            if !NT_SUCCESS!(Status) {
                return;
            }

            if (*this_).m_Capture != 0 {
                Status = (*(*this_).m_MidiStream).Read(
                    (Buffer).cast(),
                    BufferSize,
                    core::ptr::addr_of_mut!(BytesWritten),
                );
                if !NT_SUCCESS!(Status) {
                    DPRINT!("Read failed with %x\n", Status);
                    return;
                }
            } else {
                Status = (*(*this_).m_MidiStream).Write(
                    (Buffer).cast(),
                    BufferSize,
                    core::ptr::addr_of_mut!(BytesWritten),
                );
                if !NT_SUCCESS!(Status) {
                    DPRINT!("Write failed with %x\n", Status);
                    return;
                }
            }

            if BytesWritten == 0 {
                DPRINT!("Device is busy retry later\n");
                return;
            }

            (*(*this_).m_IrpQueue).UpdateMapping(BytesWritten);

            if !(TRUE != 0) {
                break;
            }
        }
    }
}
