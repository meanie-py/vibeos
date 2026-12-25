use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::port_wavert_cpp_h::GetWaveRTMiniport;
use crate::portcls::irpstream_cpp_h::NewIrpQueue;
use crate::portcls::port_wavertstream_cpp_h::NewPortWaveRTStream;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, IoAllocateWorkItem, IoFreeMdl, IoFreeWorkItem, IoQueueWorkItem, KeStallExecutionProcessor, PDEVICE_OBJECT, PFILE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER, RtlCompareMemory, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[allow(non_camel_case_types, non_snake_case)]
#[repr(C)]
pub struct SETSTREAM_CONTEXT {
    pub Pin: *mut CPortPinWaveRT,
    pub WorkItem: PIO_WORKITEM,
    pub State: KSSTATE,
}

#[allow(non_camel_case_types)]
pub type PSETSTREAM_CONTEXT = *mut SETSTREAM_CONTEXT;





















#[no_mangle]
pub unsafe extern "system" fn CloseStreamRoutine(DeviceObject: PDEVICE_OBJECT, Context: PVOID) {
    let mut Stream: PMINIPORTWAVERTSTREAM = core::ptr::null_mut();
    let mut Status: NTSTATUS;
    let mut ISubDevice: *mut ISubdevice = core::ptr::null_mut();
    let mut Descriptor: *mut SUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
    let mut This: *mut CPortPinWaveRT;
    let Ctx: PCLOSESTREAM_CONTEXT = Context as PCLOSESTREAM_CONTEXT;

    This = (*Ctx).Pin as *mut CPortPinWaveRT;

    if !(*This).m_Stream.is_null() {
        if (*This).m_State != KSSTATE_STOP {
            (*(*This).m_Stream).SetState(KSSTATE_STOP);
            KeStallExecutionProcessor(10);
        }
    }

    Status = (*(*This).m_Port).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(ISubDevice) as *mut PVOID);
    if NT_SUCCESS!(Status) {
        Status = (*ISubDevice).GetDescriptor(core::ptr::addr_of_mut!(Descriptor));
        if NT_SUCCESS!(Status) {
            (*((*Descriptor).Factory.Instances).add((*(*This).m_ConnectDetails).PinId as usize)).CurrentPinInstanceCount -= 1;
        }
        (*ISubDevice).Release();
    }

    if !(*This).m_Format.is_null() {
        FreeItem(((*This).m_Format).cast(), TAG_PORTCLASS);
        (*This).m_Format = core::ptr::null_mut();
    }

    if !(*This).m_IrpQueue.is_null() {
        (*(*This).m_IrpQueue).Release();
    }

    // complete the irp
    (*(*Ctx).Irp).IoStatus.Information = 0;
    (*(*Ctx).Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
    IoCompleteRequest((*Ctx).Irp, (IO_NO_INCREMENT as i8));

    // free the work item
    IoFreeWorkItem((*Ctx).WorkItem);

    // free work item ctx
    FreeItem(Ctx as PVOID, TAG_PORTCLASS);

    if !(*This).m_Stream.is_null() {
        Stream = (*This).m_Stream;
        (*This).m_Stream = core::ptr::null_mut();
        DPRINT!("Closing stream at Irql %u\n", KeGetCurrentIrql());
        (*Stream).Release();
    }
}
#[no_mangle]
pub unsafe extern "C" fn NewPortPinWaveRT(OutPin: *mut *mut IPortPinWaveRT) -> NTSTATUS {
    let mut This: *mut CPortPinWaveRT;
    This = CPortPinWaveRT__new_in_0(cxx_operator_new(core::mem::size_of::<CPortPinWaveRT>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortPinWaveRT, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    // store result
    *OutPin = core::ptr::addr_of_mut!((*This).__base0.__base0) as PPORTPINWAVERT;

    return STATUS_SUCCESS;
}

impl CPortPinWaveRT {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        DPRINT!("IServiceSink_fnQueryInterface entered\n");

        if IsEqualGUIDAligned(refiid, &IID_IIrpTarget) != false ||
            IsEqualGUIDAligned(refiid, &IID_IUnknown) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut IIrpTarget as PUNKNOWN as PVOID);
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget,
        Name: PCWSTR,
        Unknown: PUNKNOWN,
        PoolType: POOL_TYPE,
        DeviceObject: PDEVICE_OBJECT,
        Irp: PIRP,
        CreateObject: *mut KSOBJECT_CREATE,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        STATUS_UNSUCCESSFUL
    }
    pub unsafe fn DeviceIoControl(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut IoStack: PIO_STACK_LOCATION;

        IoStack = IoGetCurrentIrpStackLocation(Irp);

        match (*IoStack).Parameters.DeviceIoControl.IoControlCode {
            IOCTL_KS_PROPERTY => {
                return (*this_).HandleKsProperty(Irp);
            }
            IOCTL_KS_ENABLE_EVENT => {
                /* FIXME UNIMPLEMENTED */
                loop {
                    static mut bWarnedOnce: i32 = 0 as i32;
                    if bWarnedOnce == 0 {
                        bWarnedOnce += 1;
                        UNIMPLEMENTED!();
                    }
                    if (0) as i32 == 0 {
                        break;
                    }
                }
            }
            IOCTL_KS_DISABLE_EVENT => {
                /* FIXME UNIMPLEMENTED */
                loop {
                    static mut bWarnedOnce: i32 = 0 as i32;
                    if bWarnedOnce == 0 {
                        bWarnedOnce += 1;
                        UNIMPLEMENTED!();
                    }
                    if (0) as i32 == 0 {
                        break;
                    }
                }
            }
            IOCTL_KS_HANDSHAKE => {
                /* FIXME UNIMPLEMENTED */
                loop {
                    static mut bWarnedOnce: i32 = 0 as i32;
                    if bWarnedOnce == 0 {
                        bWarnedOnce += 1;
                        UNIMPLEMENTED!();
                    }
                    if (0) as i32 == 0 {
                        break;
                    }
                }
            }
            IOCTL_KS_METHOD => {
                /* FIXME UNIMPLEMENTED */
                loop {
                    static mut bWarnedOnce: i32 = 0 as i32;
                    if bWarnedOnce == 0 {
                        bWarnedOnce += 1;
                        UNIMPLEMENTED!();
                    }
                    if (0) as i32 == 0 {
                        break;
                    }
                }
                return KsDefaultDeviceIoCompletion(DeviceObject, Irp);
            }
            IOCTL_KS_RESET_STATE => {
                /* FIXME UNIMPLEMENTED */
                loop {
                    static mut bWarnedOnce: i32 = 0 as i32;
                    if bWarnedOnce == 0 {
                        bWarnedOnce += 1;
                        UNIMPLEMENTED!();
                    }
                    if (0) as i32 == 0 {
                        break;
                    }
                }
            }
            IOCTL_KS_WRITE_STREAM | IOCTL_KS_READ_STREAM => {
                return (*this_).HandleKsStream(Irp);
            }
            _ => {
                return KsDefaultDeviceIoCompletion(DeviceObject, Irp);
            }
        }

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
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Flush(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Close(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Ctx: PCLOSESTREAM_CONTEXT = core::ptr::null_mut();

        'cleanup: {
            if !(*this_).m_Stream.is_null() {
                Ctx = AllocateItem(NonPagedPool, (core::mem::size_of::<CLOSESTREAM_CONTEXT>()) as SIZE_T, TAG_PORTCLASS) as PCLOSESTREAM_CONTEXT;
                if Ctx.is_null() {
                    DPRINT!("Failed to allocate stream context\n");
                    break 'cleanup;
                }

                (*Ctx).WorkItem = IoAllocateWorkItem(DeviceObject);
                if (*Ctx).WorkItem.is_null() {
                    DPRINT!("Failed to allocate work item\n");
                    break 'cleanup;
                }

                (*Ctx).Irp = Irp;
                (*Ctx).Pin = (this_).cast();

                IoMarkIrpPending(Irp);
                (*Irp).IoStatus.Information = 0;
                (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_PENDING;

                // defer work item
                IoQueueWorkItem((*Ctx).WorkItem, Some(CloseStreamRoutine), DelayedWorkQueue, Ctx as PVOID);
                // Return result
                return STATUS_PENDING;
            }

            (*Irp).IoStatus.Information = 0;
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

            return STATUS_SUCCESS;
        }

        // cleanup:
        if !Ctx.is_null() {
            FreeItem((Ctx).cast(), TAG_PORTCLASS);
        }

        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return STATUS_UNSUCCESSFUL;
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
    pub unsafe fn Init(&mut self, Port: PPORTWAVERT, Filter: PPORTFILTERWAVERT, ConnectDetails: *mut KSPIN_CONNECT, KsPinDescriptor: *mut KSPIN_DESCRIPTOR, DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS = 0;
        let mut DataFormat: PKSDATAFORMAT;
        let mut Capture: BOOLEAN;
        let mut Latency: KSRTAUDIO_HWLATENCY = core::mem::zeroed();

        (*Port).AddRef();
        (*Filter).AddRef();

        (*this_).m_Port = Port;
        (*this_).m_Filter = Filter;
        (*this_).m_KsPinDescriptor = KsPinDescriptor;
        (*this_).m_ConnectDetails = ConnectDetails;
        (*this_).m_Miniport = GetWaveRTMiniport(Port);

        DataFormat = ConnectDetails.add(1) as PKSDATAFORMAT;

        DPRINT!("CPortPinWaveRT::Init entered\n");

        'cleanup: {
            (*this_).m_Format = AllocateItem(NonPagedPool, ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T, TAG_PORTCLASS) as PKSDATAFORMAT;
            if (*this_).m_Format.is_null() {
                return STATUS_INSUFFICIENT_RESOURCES;
            }

            core::ptr::copy(DataFormat as *const u8, (*this_).m_Format as *mut u8, (*DataFormat).__bindgen_anon_1.FormatSize as usize);

            Status = NewIrpQueue(core::ptr::addr_of_mut!((*this_).m_IrpQueue));
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            Status = (*(*this_).m_IrpQueue).Init(ConnectDetails, KsPinDescriptor, 0, 0, (FALSE as u32));
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            Status = NewPortWaveRTStream(core::ptr::addr_of_mut!((*this_).m_PortStream));
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_IN {
                Capture = FALSE;
            } else if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_OUT {
                Capture = TRUE;
            } else {
                // Was KeBugCheck(0) + `while(TRUE);`. PcValidateConnectRequest now refuses such a pin
                // before Init; fail rather than bugcheck if a caller ever gets here another way.
                DPRINT1!("Unexpected Communication %u DataFlow %u\n", (*KsPinDescriptor).Communication, (*KsPinDescriptor).DataFlow);
                Status = STATUS_INVALID_DEVICE_REQUEST;
                break 'cleanup;
            }

            Status = (*(*this_).m_Miniport).NewStream(core::ptr::addr_of_mut!((*this_).m_Stream), (*this_).m_PortStream, (*ConnectDetails).PinId, Capture, (*this_).m_Format);
            DPRINT!("CPortPinWaveRT::Init Status %x\n", Status);

            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            (*(*this_).m_Stream).GetHWLatency(core::ptr::addr_of_mut!(Latency));
            // delay of 10 millisec
            (*this_).m_Delay = (Int32x32To64!(10, -10000)) as u64;

            Status = (*(*this_).m_Stream).AllocateAudioBuffer(16384 * 11, core::ptr::addr_of_mut!((*this_).m_Mdl), core::ptr::addr_of_mut!((*this_).m_CommonBufferSize), core::ptr::addr_of_mut!((*this_).m_CommonBufferOffset), core::ptr::addr_of_mut!((*this_).m_CacheType));
            if !NT_SUCCESS!(Status) {
                DPRINT!("AllocateAudioBuffer failed with %x\n", Status);
                break 'cleanup;
            }

            (*this_).m_CommonBuffer = MmGetSystemAddressForMdlSafe!((*this_).m_Mdl, NormalPagePriority);
            if (*this_).m_CommonBuffer.is_null() {
                DPRINT!("Failed to get system address %x\n", Status);
                IoFreeMdl((*this_).m_Mdl);
                (*this_).m_Mdl = core::ptr::null_mut();
                break 'cleanup;
            }

            DPRINT!("Setting state to acquire %x\n", (*(*this_).m_Stream).SetState(KSSTATE_ACQUIRE));
            DPRINT!("Setting state to pause %x\n", (*(*this_).m_Stream).SetState(KSSTATE_PAUSE));
            (*this_).m_State = KSSTATE_PAUSE;
            return STATUS_SUCCESS;
        }

        if !(*this_).m_IrpQueue.is_null() {
            (*(*this_).m_IrpQueue).Release();
            (*this_).m_IrpQueue = core::ptr::null_mut();
        }

        if !(*this_).m_Format.is_null() {
            FreeItem(((*this_).m_Format).cast(), TAG_PORTCLASS);
            (*this_).m_Format = core::ptr::null_mut();
        }

        if !(*this_).m_Stream.is_null() {
            (*(*this_).m_Stream).Release();
            (*this_).m_Stream = core::ptr::null_mut();
        } else {
            if !(*this_).m_PortStream.is_null() {
                (*(*this_).m_PortStream).Release();
                (*this_).m_PortStream = core::ptr::null_mut();
            }
        }
        return Status;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn HandleKsProperty(&mut self, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Property: PKSPROPERTY = core::ptr::null_mut();
        let mut Status: NTSTATUS;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();
        let mut IoStack: PIO_STACK_LOCATION = core::ptr::null_mut();

        IoStack = IoGetCurrentIrpStackLocation(Irp);

        DPRINT!(b"IPortPinWave_HandleKsProperty entered\n\0".as_ptr() as *const i8);

        if (*IoStack).Parameters.DeviceIoControl.InputBufferLength < (core::mem::size_of::<KSPROPERTY>()) as u32 {
            (*Irp).IoStatus.Information = 0;
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return STATUS_INVALID_PARAMETER;
        }

        Property = (*IoStack).Parameters.DeviceIoControl.Type3InputBuffer as PKSPROPERTY;

        if IsEqualGUIDAligned(&mut (*Property).Set, &KSPROPSETID_Connection) != false {
            if (*Property).Id == KSPROPERTY_CONNECTION_STATE {
                let State: PKSSTATE = (*Irp).UserBuffer as PKSSTATE;

                if (*IoStack).Parameters.DeviceIoControl.OutputBufferLength < (core::mem::size_of::<KSSTATE>()) as u32 {
                    (*Irp).IoStatus.Information = (core::mem::size_of::<KSSTATE>()) as _;
                    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_BUFFER_TOO_SMALL;
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return STATUS_BUFFER_TOO_SMALL;
                }

                if (*Property).Flags & KSPROPERTY_TYPE_SET != 0 {
                    Status = STATUS_UNSUCCESSFUL;
                    (*Irp).IoStatus.Information = 0;

                    if !(*this_).m_Stream.is_null() {
                        Status = (*(*this_).m_Stream).SetState(*State);

                        DPRINT!(b"Setting state %u %x\n\0".as_ptr() as *const i8, *State, Status);
                        if NT_SUCCESS!(Status) {
                            (*this_).m_State = *State;
                        }
                    }
                    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return Status;
                } else if (*Property).Flags & KSPROPERTY_TYPE_GET != 0 {
                    *State = (*this_).m_State;
                    (*Irp).IoStatus.Information = (core::mem::size_of::<KSSTATE>()) as _;
                    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return STATUS_SUCCESS;
                }
            } else if (*Property).Id == KSPROPERTY_CONNECTION_DATAFORMAT {
                let DataFormat: PKSDATAFORMAT = (*Irp).UserBuffer as PKSDATAFORMAT;
                if (*Property).Flags & KSPROPERTY_TYPE_SET != 0 {
                    let mut NewDataFormat: PKSDATAFORMAT;
                    if RtlCompareMemory(DataFormat as *mut _, (*this_).m_Format as *const _, ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T) == 0 {
                        (*Irp).IoStatus.Information = ((*DataFormat).__bindgen_anon_1.FormatSize) as _;
                        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
                        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                        return STATUS_SUCCESS;
                    }

                    NewDataFormat = AllocateItem(NonPagedPool, ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T, TAG_PORTCLASS) as PKSDATAFORMAT;
                    if NewDataFormat.is_null() {
                        (*Irp).IoStatus.Information = 0;
                        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NO_MEMORY;
                        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                        return STATUS_NO_MEMORY;
                    }
                    core::ptr::copy(DataFormat as *const u8, NewDataFormat as *mut u8, (*DataFormat).__bindgen_anon_1.FormatSize as usize);

                    if !(*this_).m_Stream.is_null() {
                        DPRINT!(
                            b"NewDataFormat: Channels %u Bits %u Samples %u\n\0".as_ptr() as *const i8,
                            (*(NewDataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.nChannels,
                            (*(NewDataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.wBitsPerSample,
                            (*(NewDataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.nSamplesPerSec
                        );

                        Status = (*(*this_).m_Stream).SetFormat(NewDataFormat);
                        if NT_SUCCESS!(Status) {
                            if !(*this_).m_Format.is_null() {
                                FreeItem(((*this_).m_Format).cast(), TAG_PORTCLASS);
                            }

                            (*this_).m_Format = NewDataFormat;
                            (*Irp).IoStatus.Information = ((*DataFormat).__bindgen_anon_1.FormatSize) as _;
                            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
                            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                            return STATUS_SUCCESS;
                        }
                    }
                    DPRINT!(b"Failed to set format\n\0".as_ptr() as *const i8);
                    (*Irp).IoStatus.Information = 0;
                    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return STATUS_UNSUCCESSFUL;
                } else if (*Property).Flags & KSPROPERTY_TYPE_GET != 0 {
                    if (*this_).m_Format.is_null() {
                        DPRINT!(b"No format\n\0".as_ptr() as *const i8);
                        (*Irp).IoStatus.Information = 0;
                        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
                        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                        return STATUS_UNSUCCESSFUL;
                    }
                    if (*(*this_).m_Format).__bindgen_anon_1.FormatSize > (*IoStack).Parameters.DeviceIoControl.OutputBufferLength {
                        (*Irp).IoStatus.Information = ((*(*this_).m_Format).__bindgen_anon_1.FormatSize) as _;
                        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_BUFFER_TOO_SMALL;
                        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                        return STATUS_BUFFER_TOO_SMALL;
                    }

                    core::ptr::copy((*this_).m_Format as *const u8, DataFormat as *mut u8, (*(*this_).m_Format).__bindgen_anon_1.FormatSize as usize);
                    (*Irp).IoStatus.Information = ((*DataFormat).__bindgen_anon_1.FormatSize) as _;
                    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return STATUS_SUCCESS;
                }
            }
        }
        RtlStringFromGUID(&mut (*Property).Set, &mut GuidString);
        DPRINT!(
            b"Unhandled property Set |%S| Id %u Flags %x\n\0".as_ptr() as *const i8,
            GuidString.Buffer,
            (*Property).Id,
            (*Property).Flags
        );
        RtlFreeUnicodeString(&mut GuidString);

        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_IMPLEMENTED;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return STATUS_NOT_IMPLEMENTED;
    }
    pub unsafe fn HandleKsStream(&mut self, Irp: PIRP,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        // DPRINT("IPortPinWaveRT_HandleKsStream entered State %u Stream %p is UNIMPLEMENTED\n", this_->m_State, this_->m_Stream);
        STATUS_PENDING
    }
}
