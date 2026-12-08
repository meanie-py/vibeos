use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::port_wavecyclic_cpp_h::GetWaveCyclicMiniport;
use crate::portcls::irpstream_cpp_h::NewIrpQueue;
use crate::portcls::undoc_cpp_h::PcHandleDisableEventWithTable;
use crate::portcls::undoc_cpp_h::PcHandleEnableEventWithTable;
use crate::portcls::undoc_cpp_h::PcHandlePropertyWithTable;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, IoFreeWorkItem, PDEVICE_OBJECT, PFILE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER, RtlCompareMemory, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct LOOPEDSTREAMING_EVENT_CONTEXT {
    pub bLoopedStreaming: ULONG,
    pub Position: ULONGLONG,
}
pub type PLOOPEDSTREAMING_EVENT_CONTEXT = *mut LOOPEDSTREAMING_EVENT_CONTEXT;

#[repr(C)]
pub struct ENDOFSTREAM_EVENT_CONTEXT {
    pub bLoopedStreaming: ULONG,
}
pub type PENDOFSTREAM_EVENT_CONTEXT = *mut ENDOFSTREAM_EVENT_CONTEXT;

#[repr(C)]
pub struct SETPIN_CONTEXT {
    pub Pin: *mut CPortPinWaveCyclic,
    pub NewState: KSSTATE,
    pub WorkItem: PIO_WORKITEM,
    pub Irp: PIRP,
}
pub type PSETPIN_CONTEXT = *mut SETPIN_CONTEXT;





























#[no_mangle]
pub unsafe extern "system" fn PinWaveCyclicDRMHandler(Irp: PIRP, Request: PKSIDENTIFIER, Data: *mut core::ffi::c_void) -> i32 {
    DPRINT1!("PinWaveCyclicDRMHandler\n");

    return STATUS_INVALID_PARAMETER;
}
#[no_mangle]
pub unsafe extern "system" fn PinWaveCyclicAddEndOfStreamEvent(Irp: PIRP, EventData: PKSEVENTDATA, EventEntry: PKSEVENT_ENTRY) -> NTSTATUS {
    let mut Entry: PENDOFSTREAM_EVENT_CONTEXT;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut Pin: *mut CPortPinWaveCyclic;

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).PortPin);
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWaveCyclic;

    // get extra size
    Entry = EventEntry.add(1) as PENDOFSTREAM_EVENT_CONTEXT;

    // not a looped event
    (*Entry).bLoopedStreaming = (FALSE as u32);

    // insert item
    let _ = ExInterlockedInsertTailList(
        core::ptr::addr_of_mut!((*Pin).m_EventList),
        core::ptr::addr_of_mut!((*EventEntry).ListEntry),
        core::ptr::addr_of_mut!((*Pin).m_EventListLock),
    );

    // done
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn PinWaveCyclicAddLoopedStreamEvent(Irp: PIRP, EventData: PKSEVENTDATA, EventEntry: PKSEVENT_ENTRY) -> NTSTATUS {
    let mut Data: PLOOPEDSTREAMING_POSITION_EVENT_DATA;
    let mut Entry: PLOOPEDSTREAMING_EVENT_CONTEXT;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut Pin: *mut CPortPinWaveCyclic;

    // get sub device descriptor
    Descriptor = KSEVENT_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(!Descriptor.is_null());
    PC_ASSERT!(!(*Descriptor).PortPin.is_null());
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWaveCyclic;

    // cast to looped event
    Data = EventData as PLOOPEDSTREAMING_POSITION_EVENT_DATA;

    // get extra size
    Entry = EventEntry.add(1 as usize) as PLOOPEDSTREAMING_EVENT_CONTEXT;

    (*Entry).bLoopedStreaming = (TRUE as u32);
    (*Entry).Position = (*Data).Position;

    DPRINT1!("Added event\n");

    // insert item
    let _ = ExInterlockedInsertTailList(
        core::ptr::addr_of_mut!((*Pin).m_EventList),
        core::ptr::addr_of_mut!((*EventEntry).ListEntry),
        core::ptr::addr_of_mut!((*Pin).m_EventListLock),
    );

    // done
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn PinWaveCyclicAllocatorFraming(Irp: PIRP, Request: PKSIDENTIFIER, Data: PVOID) -> NTSTATUS {
    let Pin: *mut CPortPinWaveCyclic;
    let Descriptor: PSUBDEVICE_DESCRIPTOR;

    // get sub device descriptor
    Descriptor = KSEVENT_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(!Descriptor.is_null());
    PC_ASSERT!(!(*Descriptor).PortPin.is_null());
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWaveCyclic;

    if (*Request).Flags & KSPROPERTY_TYPE_GET != 0 {
        // copy pin framing
        core::ptr::copy(
            core::ptr::addr_of_mut!((*Pin).m_AllocatorFraming) as *const u8,
            Data as *mut u8,
            core::mem::size_of::<KSALLOCATOR_FRAMING>(),
        );

        (*Irp).IoStatus.Information = core::mem::size_of::<KSALLOCATOR_FRAMING>() as _;
        return STATUS_SUCCESS;
    }

    // not supported
    return STATUS_NOT_SUPPORTED;
}
#[no_mangle]
pub unsafe extern "system" fn PinWaveCyclicAudioPosition(
    Irp: PIRP,
    Request: PKSIDENTIFIER,
    Data: PVOID,
) -> NTSTATUS {
    let mut Pin: *mut CPortPinWaveCyclic;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut Position: PKSAUDIO_POSITION;

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).PortPin);
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWaveCyclic;

    //sanity check
    PC_ASSERT!((*Pin).m_Stream);

    if ((*Request).Flags & KSPROPERTY_TYPE_GET) != 0 {
        // FIXME non multithreading-safe
        // copy audio position

        Position = Data as PKSAUDIO_POSITION;

        if (*(*Pin).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_STREAMING {
            core::ptr::copy(
                core::ptr::addr_of!((*Pin).m_Position) as *const u8,
                Data as *mut u8,
                core::mem::size_of::<KSAUDIO_POSITION>() as usize,
            );
            DPRINT!(
                "Play %lu Record %lu\n",
                (*Pin).m_Position.PlayOffset,
                (*Pin).m_Position.WriteOffset
            );
        } else if (*(*Pin).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING {
            (*Position).PlayOffset = (*Pin).m_Position.PlayOffset;
            (*Position).WriteOffset = (*(*Pin).m_IrpQueue).GetCurrentIrpOffset() as ULONGLONG;
            DPRINT!(
                "Play %lu Write %lu\n",
                (*Position).PlayOffset,
                (*Position).WriteOffset
            );
        }

        (*Irp).IoStatus.Information = core::mem::size_of::<KSAUDIO_POSITION>() as _;
        return STATUS_SUCCESS;
    }

    // not supported
    return STATUS_NOT_SUPPORTED;
}
#[no_mangle]
pub unsafe extern "system" fn PinSetStateWorkerRoutine(DeviceObject: PDEVICE_OBJECT, Context: PVOID) {
    let PinWorkContext: PSETPIN_CONTEXT = Context as PSETPIN_CONTEXT;
    let Status: NTSTATUS;

    // try set stream
    Status = (*(*(*PinWorkContext).Pin).m_Stream).SetState((*PinWorkContext).NewState);

    DPRINT1!("Setting state %u %x\n", (*PinWorkContext).NewState, Status);
    if NT_SUCCESS!(Status) {
        // store new state
        (*(*PinWorkContext).Pin).m_State = (*PinWorkContext).NewState;

        if (*(*(*PinWorkContext).Pin).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING
            && (*(*PinWorkContext).Pin).m_State == KSSTATE_STOP
        {
            /* FIXME complete pending irps with successful state */
            (*(*(*PinWorkContext).Pin).m_IrpQueue).CancelBuffers();
        }
        //HACK
        //PinWorkContext->Pin->m_IrpQueue->CancelBuffers();
    }

    // store result
    (*(*PinWorkContext).Irp).IoStatus.Information = (core::mem::size_of::<KSSTATE>()) as _;
    (*(*PinWorkContext).Irp).IoStatus.__bindgen_anon_1.Status = Status;

    // complete irp
    IoCompleteRequest((*PinWorkContext).Irp, (IO_NO_INCREMENT as i8));

    // free work item
    IoFreeWorkItem((*PinWorkContext).WorkItem);

    // free work context
    FreeItem(PinWorkContext as *mut core::ffi::c_void, TAG_PORTCLASS);
}
#[no_mangle]
pub unsafe extern "system" fn PinWaveCyclicState(Irp: PIRP, Request: PKSIDENTIFIER, Data: PVOID) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;
    let mut Pin: *mut CPortPinWaveCyclic;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut State: PKSSTATE = Data as PKSSTATE;

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(Descriptor as PVOID);
    PC_ASSERT!(((*Descriptor).PortPin) as PVOID);
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWaveCyclic;

    //sanity check
    PC_ASSERT!((*Pin).m_Stream as PVOID);

    if ((*Request).Flags & KSPROPERTY_TYPE_SET) != 0 {
        // try set stream
        Status = (*(*Pin).m_Stream).SetState(*State);

        DPRINT!("Setting state %u %x\n", *State, Status);
        if NT_SUCCESS!(Status) {
            // store new state
            (*Pin).m_State = *State;

            if (*(*Pin).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING && (*Pin).m_State == KSSTATE_STOP {
                // FIXME
                // complete with successful state
                (*(*Pin).m_Stream).Silence((*Pin).m_CommonBuffer, (*Pin).m_CommonBufferSize);
                (*(*Pin).m_IrpQueue).CancelBuffers();
                (*Pin).m_Position.PlayOffset = 0;
                (*Pin).m_Position.WriteOffset = 0;
            }
            else if (*Pin).m_State == KSSTATE_STOP {
                (*(*Pin).m_Stream).Silence((*Pin).m_CommonBuffer, (*Pin).m_CommonBufferSize);
                (*(*Pin).m_IrpQueue).CancelBuffers();
                (*Pin).m_Position.PlayOffset = 0;
                (*Pin).m_Position.WriteOffset = 0;
            }
            // store result
            (*Irp).IoStatus.Information = core::mem::size_of::<KSSTATE>() as _;
        }
        return Status;
    }
    else if ((*Request).Flags & KSPROPERTY_TYPE_GET) != 0 {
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
pub unsafe extern "system" fn PinWaveCyclicDataFormat(
    Irp: PIRP,
    Request: PKSIDENTIFIER,
    Data: PVOID,
) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;
    let mut Pin: *mut CPortPinWaveCyclic = core::ptr::null_mut();
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
    let mut IoStack: PIO_STACK_LOCATION = core::ptr::null_mut();

    // get current irp stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get sub device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // sanity check
    PC_ASSERT!(!Descriptor.is_null());
    PC_ASSERT!(!(*Descriptor).PortPin.is_null());

    // cast to pin impl
    Pin = (*Descriptor).PortPin as *mut CPortPinWaveCyclic;

    //sanity check
    PC_ASSERT!(!(*Pin).m_Stream.is_null());
    PC_ASSERT!(!(*Pin).m_Format.is_null());

    if (*Request).Flags & KSPROPERTY_TYPE_SET != 0 {
        // try to change data format
        let mut NewDataFormat: PKSDATAFORMAT = core::ptr::null_mut();
        let mut DataFormat: PKSDATAFORMAT = (*Irp).UserBuffer as PKSDATAFORMAT;
        let mut Size: ULONG = min((*(*Pin).m_Format).__bindgen_anon_1.FormatSize, (*DataFormat).__bindgen_anon_1.FormatSize);

        if RtlCompareMemory((DataFormat).cast_const().cast(), ((*Pin).m_Format).cast_const().cast(), (Size) as SIZE_T) == (Size) as _ {
            // format is identical
            (*Irp).IoStatus.Information = (*DataFormat).__bindgen_anon_1.FormatSize as _;
            return STATUS_SUCCESS;
        }

        // new change request
        PC_ASSERT!((*Pin).m_State != KSSTATE_RUN);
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
        core::ptr::copy(DataFormat as *const u8, NewDataFormat as *mut u8, (*DataFormat).__bindgen_anon_1.FormatSize as usize);

        // set new format
        Status = (*(*Pin).m_Stream).SetFormat(NewDataFormat);
        if NT_SUCCESS!(Status) {
            // free old format
            FreeItem(((*Pin).m_Format).cast(), TAG_PORTCLASS);

            // store new format
            (*Pin).m_Format = NewDataFormat;
            (*Irp).IoStatus.Information = (*NewDataFormat).__bindgen_anon_1.FormatSize as _;
        } else {
            // failed to set format
            FreeItem((NewDataFormat).cast(), TAG_PORTCLASS);
        }

        // done
        return Status;
    } else if (*Request).Flags & KSPROPERTY_TYPE_GET != 0 {
        // get current data format
        PC_ASSERT!(!(*Pin).m_Format.is_null());

        if (*(*Pin).m_Format).__bindgen_anon_1.FormatSize > (*IoStack).Parameters.DeviceIoControl.OutputBufferLength {
            // buffer too small
            (*Irp).IoStatus.Information = (*(*Pin).m_Format).__bindgen_anon_1.FormatSize as _;
            return STATUS_MORE_ENTRIES;
        }
        // copy data format
        core::ptr::copy((*Pin).m_Format as *const u8, Data as *mut u8, (*(*Pin).m_Format).__bindgen_anon_1.FormatSize as usize);
        // store result size
        (*Irp).IoStatus.Information = (*(*Pin).m_Format).__bindgen_anon_1.FormatSize as _;

        // done
        return STATUS_SUCCESS;
    }

    // unsupported request
    STATUS_NOT_SUPPORTED
}
#[no_mangle]
pub unsafe extern "C" fn NewPortPinWaveCyclic(OutPin: *mut *mut IPortPinWaveCyclic) -> NTSTATUS {
    let mut This: *mut CPortPinWaveCyclic;

    This = CPortPinWaveCyclic__new_in_0(
        cxx_operator_new(
            core::mem::size_of::<CPortPinWaveCyclic>(),
            NonPagedPool,
            TAG_PORTCLASS,
        ) as *mut CPortPinWaveCyclic,
        core::ptr::null_mut(),
    );
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    // store result
    *OutPin = core::ptr::addr_of_mut!((*This).__base0.__base0) as *mut IPortPinWaveCyclic;

    return STATUS_SUCCESS;
}

impl CPortPinWaveCyclic {
    pub unsafe fn op_to_new(&mut self, Size: usize, PoolType: POOL_TYPE, Tag: ULONG) -> PVOID {
        let this_: *mut Self = self;
        let _ = this_;
        return ExAllocatePoolWithTag(PoolType, (Size) as SIZE_T, Tag);
    }
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        DPRINT!("IServiceSink_fnQueryInterface entered\n");

        if IsEqualGUIDAligned(refiid, core::ptr::addr_of!(IID_IIrpTarget)) ||
            IsEqualGUIDAligned(refiid, core::ptr::addr_of!(IID_IUnknown))
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut IIrpTarget as PUNKNOWN as PVOID);
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if IsEqualGUIDAligned(refiid, core::ptr::addr_of!(IID_IServiceSink))
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base1) as PSERVICESINK as PUNKNOWN as PVOID);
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
        let mut IoStack: PIO_STACK_LOCATION = core::ptr::null_mut();
        let mut Property: PKSPROPERTY = core::ptr::null_mut();
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();
        let mut Status: NTSTATUS = STATUS_NOT_SUPPORTED;
        let mut Data: ULONG = 0;
        let mut ResetValue: KSRESET = core::mem::zeroed();

        /* get current irp stack location */
        IoStack = IoGetCurrentIrpStackLocation(Irp);

        if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_PROPERTY
        {
            /* handle property with subdevice descriptor */
            Status = PcHandlePropertyWithTable(Irp, (*(*this_).m_Descriptor).FilterPropertySetCount, (*(*this_).m_Descriptor).FilterPropertySet, (*this_).m_Descriptor);

            if Status == STATUS_NOT_FOUND
            {
                Property = (*IoStack).Parameters.DeviceIoControl.Type3InputBuffer as PKSPROPERTY;

                RtlStringFromGUID(core::ptr::addr_of_mut!((*Property).Set), core::ptr::addr_of_mut!(GuidString));
                DPRINT!("Unhandled property Set |%S| Id %u Flags %x\n", GuidString.Buffer, (*Property).Id, (*Property).Flags);
                RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
            }
        }
        else if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_ENABLE_EVENT
        {
            Status = PcHandleEnableEventWithTable(Irp, (*this_).m_Descriptor);
        }
        else if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_DISABLE_EVENT
        {
            Status = PcHandleDisableEventWithTable(Irp, (*this_).m_Descriptor);
        }
        else if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_RESET_STATE
        {
            Status = KsAcquireResetValue(Irp, core::ptr::addr_of_mut!(ResetValue));
            DPRINT!("Status %x Value %u\n", Status, ResetValue);
            /* check for success */
            if NT_SUCCESS!(Status)
            {
                //determine state of reset request
                if ResetValue == KSRESET_BEGIN
                {
                    // start reset process
                    // incoming read/write requests will be rejected
                    (*this_).m_ResetState = KSRESET_BEGIN;

                    // cancel existing buffers
                    (*(*this_).m_IrpQueue).CancelBuffers();
                }
                else if ResetValue == KSRESET_END
                {
                    // end of reset process
                    (*this_).m_ResetState = KSRESET_END;
                }
            }
        }
        else if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_WRITE_STREAM || (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_READ_STREAM
        {
            /* increment total number of packets */
            InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_TotalPackets) as PLONG);

            DPRINT!("New Packet Total %u State %x MinData %u\n", (*this_).m_TotalPackets, (*this_).m_State, (*(*this_).m_IrpQueue).NumData());

            /* is the device not currently reset */
            if (*this_).m_ResetState == KSRESET_END
            {
                /* add the mapping */
                Status = (*(*this_).m_IrpQueue).AddMapping(Irp, core::ptr::addr_of_mut!(Data));

                /* check for success */
                if NT_SUCCESS!(Status)
                {
                    (*this_).m_Position.WriteOffset += (Data) as u64;
                    Status = STATUS_PENDING;
                }
            }
            else
            {
                /* reset request is currently in progress */
                Status = STATUS_DEVICE_NOT_READY;
                DPRINT1!("NotReady\n");
            }
        }
        else
        {
            return KsDefaultDeviceIoCompletion(DeviceObject, Irp);
        }

        if Status != STATUS_PENDING
        {
            (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        }

        return Status;
    }
    pub unsafe fn Read(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Write(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let _ = this_;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Flush(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let _ = this_;
        KsDispatchInvalidDeviceRequest(DeviceObject, Irp)
    }
    pub unsafe fn Close(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("CPortPinWaveCyclic::Close entered\n");

        PC_ASSERT_IRQL!((PASSIVE_LEVEL as u8));

        if !(*this_).m_Format.is_null() {
            // free format
            FreeItem(((*this_).m_Format).cast(), TAG_PORTCLASS);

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
            (*(*this_).m_ServiceGroup).RemoveMember(core::ptr::addr_of_mut!((*this_).__base0.__base1) as PSERVICESINK);

            // do not release service group, it is released by the miniport object
            (*this_).m_ServiceGroup = core::ptr::null_mut();
        }

        if !(*this_).m_Stream.is_null() {
            if (*this_).m_State != KSSTATE_STOP {
                // stop stream
                let Status: NTSTATUS = (*(*this_).m_Stream).SetState(KSSTATE_STOP);
                if !NT_SUCCESS!(Status) {
                    DPRINT!("Warning: failed to stop stream with %x\n", Status);
                    PC_ASSERT!(0);
                }
            }
            // set state to stop
            (*this_).m_State = KSSTATE_STOP;

            DPRINT!("Closing stream at Irql %u\n", KeGetCurrentIrql());

            // release stream
            (*(*this_).m_Stream).Release();

            // stream is now freed
            (*this_).m_Stream = core::ptr::null_mut();
        }

        if !(*this_).m_Filter.is_null() {
            // disconnect pin from filter
            (*(*this_).m_Filter).FreePin(core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTPINWAVECYCLIC);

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

        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

        CPortPinWaveCyclic__delete(this_);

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
    pub unsafe fn FastDeviceIoControl(&mut self, FileObject: PFILE_OBJECT, Wait: BOOLEAN, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG, IoControlCode: ULONG, StatusBlock: PIO_STATUS_BLOCK, DeviceObject: PDEVICE_OBJECT) -> BOOLEAN {
        let this_: *mut Self = self;
        return KsDispatchFastIoDeviceControlFailure(FileObject, Wait, InputBuffer, InputBufferLength, OutputBuffer, OutputBufferLength, IoControlCode, StatusBlock, DeviceObject);
    }
    pub unsafe fn FastRead(&mut self, FileObject: PFILE_OBJECT, FileOffset: PLARGE_INTEGER, Length: ULONG, Wait: BOOLEAN, LockKey: ULONG, Buffer: PVOID, StatusBlock: PIO_STATUS_BLOCK, DeviceObject: PDEVICE_OBJECT) -> BOOLEAN {
        let this_: *mut Self = self;
        let _ = this_;
        return KsDispatchFastReadFailure(FileObject, FileOffset, Length, Wait, LockKey, Buffer, StatusBlock, DeviceObject);
    }
    pub unsafe fn FastWrite(&mut self, FileObject: PFILE_OBJECT, FileOffset: PLARGE_INTEGER, Length: ULONG, Wait: BOOLEAN, LockKey: ULONG, Buffer: PVOID, StatusBlock: PIO_STATUS_BLOCK, DeviceObject: PDEVICE_OBJECT) -> BOOLEAN {
        let this_: *mut Self = self;
        let _ = this_;
        return KsDispatchFastReadFailure(FileObject, FileOffset, Length, Wait, LockKey, Buffer, StatusBlock, DeviceObject);
    }
    pub unsafe fn Init(&mut self, Port: PPORTWAVECYCLIC, Filter: PPORTFILTERWAVECYCLIC, ConnectDetails: *mut KSPIN_CONNECT, KsPinDescriptor: *mut KSPIN_DESCRIPTOR) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut DataFormat: PKSDATAFORMAT;
        //PDEVICE_OBJECT DeviceObject;
        let mut Capture: BOOLEAN;
        let mut SubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
        //IDrmAudioStream * DrmAudio = NULL;

        (*this_).m_KsPinDescriptor = KsPinDescriptor;
        (*this_).m_ConnectDetails = ConnectDetails;
        (*this_).m_Miniport = GetWaveCyclicMiniport(Port);

        //DeviceObject = GetDeviceObject(Port);

        DataFormat = ConnectDetails.add(1) as PKSDATAFORMAT;

        DPRINT!("CPortPinWaveCyclic::Init entered Size %u\n", (*DataFormat).__bindgen_anon_1.FormatSize);

        Status = NewIrpQueue(core::ptr::addr_of_mut!((*this_).m_IrpQueue));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_IN
        {
            Capture = FALSE;
        }
        else if (*KsPinDescriptor).Communication == KSPIN_COMMUNICATION_SINK && (*KsPinDescriptor).DataFlow == KSPIN_DATAFLOW_OUT
        {
            Capture = TRUE;
        }
        else
        {
            // Was DbgBreakPoint + `while(TRUE);`. PcValidateConnectRequest now refuses such a pin
            // before Init; fail rather than spin if a caller ever gets here another way.
            DPRINT1!("Unexpected Communication %u DataFlow %u\n", (*KsPinDescriptor).Communication, (*KsPinDescriptor).DataFlow);
            return STATUS_INVALID_DEVICE_REQUEST;
        }

        Status = (*(*this_).m_Miniport).NewStream(core::ptr::addr_of_mut!((*this_).m_Stream),
                                       core::ptr::null_mut(),
                                       NonPagedPool,
                                       (*ConnectDetails).PinId,
                                       Capture,
                                       DataFormat,
                                       core::ptr::addr_of_mut!((*this_).m_DmaChannel),
                                       core::ptr::addr_of_mut!((*this_).m_ServiceGroup));

        DPRINT1!("CPortPinWaveCyclic::Init Status %x PinId %u Capture %u\n", Status, (*ConnectDetails).PinId, Capture as core::ffi::c_uint);

        if !NT_SUCCESS!(Status) {
            return Status;
        }

        let mut Subdevice: *mut ISubdevice = core::ptr::null_mut();
        // get subdevice interface
        Status = (*Port).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(Subdevice) as *mut PVOID);

        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = (*Subdevice).GetDescriptor(core::ptr::addr_of_mut!(SubDeviceDescriptor));
        if !NT_SUCCESS!(Status)
        {
            // failed to get descriptor
            (*Subdevice).Release();
            return Status;
        }

        /* initialize event management */
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_EventList));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_EventListLock));

        Status = PcCreateSubdeviceDescriptor(core::ptr::addr_of_mut!((*this_).m_Descriptor),
                                             (*SubDeviceDescriptor).InterfaceCount,
                                             (*SubDeviceDescriptor).Interfaces,
                                             0, /* FIXME KSINTERFACE_STANDARD with KSINTERFACE_STANDARD_STREAMING / KSINTERFACE_STANDARD_LOOPED_STREAMING */
                                             core::ptr::null_mut(),
                                             (core::mem::size_of_val(&PinWaveCyclicPropertySet) / core::mem::size_of::<KSPROPERTY_SET>()) as ULONG,
                                             (PinWaveCyclicPropertySet).as_mut_ptr(),
                                             0,
                                             0,
                                             0,
                                             core::ptr::null_mut(),
                                             (core::mem::size_of_val(&PinWaveCyclicEventSet) / core::mem::size_of::<KSEVENT_SET>()) as ULONG,
                                             (PinWaveCyclicEventSet).as_mut_ptr(),
                                             (*SubDeviceDescriptor).DeviceDescriptor);

        (*(*this_).m_Descriptor).UnknownStream = (*this_).m_Stream as PUNKNOWN;
        (*(*this_).m_Descriptor).UnknownMiniport = (*SubDeviceDescriptor).UnknownMiniport;
        (*(*this_).m_Descriptor).PortPin = this_ as PVOID;
        (*(*this_).m_Descriptor).EventList = core::ptr::addr_of_mut!((*this_).m_EventList);
        (*(*this_).m_Descriptor).EventListLock = core::ptr::addr_of_mut!((*this_).m_EventListLock);

        // initialize reset state
        (*this_).m_ResetState = KSRESET_END;

        // release subdevice descriptor
        (*Subdevice).Release();

        // add ourselves to service group
        Status = (*(*this_).m_ServiceGroup).AddMember((core::ptr::addr_of_mut!((*this_).__base0.__base1)) as PSERVICESINK);
        if !NT_SUCCESS!(Status)
        {
            DPRINT!("Failed to add pin to service group\n");
            return Status;
        }

        (*(*this_).m_Stream).SetState(KSSTATE_STOP);
        (*this_).m_State = KSSTATE_STOP;
        (*this_).m_CommonBufferOffset = 0;
        (*this_).m_CommonBufferSize = (*(*this_).m_DmaChannel).BufferSize();
        (*this_).m_CommonBuffer = (*(*this_).m_DmaChannel).SystemAddress();
        (*this_).m_Capture = (Capture) as _;
        // delay of 10 millisec
        (*this_).m_Delay = (Int32x32To64!(10, -10000)) as u32;

        // sanity checks
        PC_ASSERT!((*this_).m_CommonBufferSize);
        PC_ASSERT!((*this_).m_CommonBuffer);

        Status = ((*(*this_).m_Stream).SetNotificationFreq(10, core::ptr::addr_of_mut!((*this_).m_FrameSize))) as NTSTATUS;
        PC_ASSERT!(NT_SUCCESS!(Status));
        PC_ASSERT!((*this_).m_FrameSize);

        DPRINT1!("Bits %u Samples %u Channels %u Tag %u FrameSize %u CommonBufferSize %lu, CommonBuffer %p\n", (*(DataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.wBitsPerSample as core::ffi::c_uint, (*(DataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.nSamplesPerSec, (*(DataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.nChannels as core::ffi::c_uint, (*(DataFormat as PKSDATAFORMAT_WAVEFORMATEX)).WaveFormatEx.wFormatTag as core::ffi::c_uint, (*this_).m_FrameSize, (*this_).m_CommonBufferSize, (*(*this_).m_DmaChannel).SystemAddress());

        /* set up allocator framing */
        (*this_).m_AllocatorFraming.__bindgen_anon_1.RequirementsFlags = KSALLOCATOR_REQUIREMENTF_SYSTEM_MEMORY | KSALLOCATOR_REQUIREMENTF_PREFERENCES_ONLY;
        (*this_).m_AllocatorFraming.PoolType = NonPagedPool;
        (*this_).m_AllocatorFraming.Frames = 8;
        (*this_).m_AllocatorFraming.FileAlignment = FILE_64_BYTE_ALIGNMENT;
        (*this_).m_AllocatorFraming.Reserved = 0;
        (*this_).m_AllocatorFraming.FrameSize = (*this_).m_FrameSize;

        (*(*this_).m_Stream).Silence((*this_).m_CommonBuffer, (*this_).m_CommonBufferSize);

        Status = (*(*this_).m_IrpQueue).Init(ConnectDetails, KsPinDescriptor, (*this_).m_FrameSize, 0, (FALSE as u32));
        if !NT_SUCCESS!(Status)
        {
            (*(*this_).m_IrpQueue).Release();
            return Status;
        }

        (*this_).m_Format = AllocateItem(NonPagedPool, ((*DataFormat).__bindgen_anon_1.FormatSize) as SIZE_T, TAG_PORTCLASS) as PKSDATAFORMAT;
        if (*this_).m_Format.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        core::ptr::copy((*this_).m_Format as *const u8, DataFormat as *mut u8, (*DataFormat).__bindgen_anon_1.FormatSize as usize);

        (*Port).AddRef();
        (*Filter).AddRef();

        (*this_).m_Port = Port;
        (*this_).m_Filter = Filter;

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetCompletedPosition(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        0
    }
    pub unsafe fn GetCycleCount(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        0
    }
    pub unsafe fn GetDeviceBufferSize(&mut self) -> ULONG {
        let this_: *mut Self = self;
        (*this_).m_CommonBufferSize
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
        let mut Position: ULONG = 0;
        let mut OldOffset: ULONGLONG = 0;
        let mut NewOffset: ULONGLONG = 0;

        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

        if (*this_).m_State == KSSTATE_RUN && (*this_).m_ResetState == KSRESET_END {
            (*(*this_).m_Stream).GetPosition(core::ptr::addr_of_mut!(Position));

            OldOffset = (*this_).m_Position.PlayOffset;

            if Position < (*this_).m_CommonBufferOffset {
                (*this_).UpdateCommonBufferOverlap(Position, (*this_).m_FrameSize);
            } else if Position >= (*this_).m_CommonBufferOffset {
                (*this_).UpdateCommonBuffer(Position, (*this_).m_FrameSize);
            }

            NewOffset = (*this_).m_Position.PlayOffset;

            (*this_).GeneratePositionEvents(OldOffset, NewOffset);
        }
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_Port = core::ptr::null_mut();
        (*this_).m_Filter = core::ptr::null_mut();
        (*this_).m_KsPinDescriptor = core::ptr::null_mut();
        (*this_).m_Miniport = core::ptr::null_mut();
        (*this_).m_ServiceGroup = core::ptr::null_mut();
        (*this_).m_DmaChannel = core::ptr::null_mut();
        (*this_).m_Stream = core::ptr::null_mut();
        (*this_).m_State = KSSTATE_STOP;
        (*this_).m_Format = core::ptr::null_mut();
        (*this_).m_ConnectDetails = core::ptr::null_mut();
        (*this_).m_CommonBuffer = core::ptr::null_mut();
        (*this_).m_CommonBufferSize = 0;
        (*this_).m_CommonBufferOffset = 0;
        (*this_).m_IrpQueue = core::ptr::null_mut();
        (*this_).m_FrameSize = 0;
        (*this_).m_Capture = (FALSE as i32);
        (*this_).m_TotalPackets = 0;
        (*this_).m_StopCount = 0;
        (*this_).m_Position = core::mem::zeroed();
        // {{x}} aggregate initializer: nested member names are not available here,
        // so the whole struct is zeroed and the initializer value is kept as a discarded token.
        let _ = 0;
        (*this_).m_AllocatorFraming = core::mem::zeroed();
        (*this_).m_Descriptor = core::ptr::null_mut();
        (*this_).m_EventListLock = 0;
        (*this_).m_EventList = core::mem::zeroed();
        (*this_).m_ResetState = KSRESET_BEGIN;
        (*this_).m_Delay = 0;
        {
        }
    }
    pub unsafe fn UpdateCommonBuffer(&mut self, Position: ULONG, MaxTransferCount: ULONG) {
        let this_: *mut Self = self;
        let mut BufferLength: ULONG = 0;
        let mut BytesToCopy: ULONG = 0;
        let mut BufferSize: ULONG = 0;
        let mut Gap: ULONG = 0;
        let mut Buffer: PUCHAR = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        BufferLength = Position.wrapping_sub((*this_).m_CommonBufferOffset);
        BufferLength = min(BufferLength, MaxTransferCount);

        while BufferLength != 0 {
            Status = (*(*this_).m_IrpQueue).GetMapping(
                core::ptr::addr_of_mut!(Buffer),
                core::ptr::addr_of_mut!(BufferSize),
            );
            if !NT_SUCCESS!(Status) {
                Gap = Position.wrapping_sub((*this_).m_CommonBufferOffset);
                if Gap > BufferLength {
                    // insert silence samples
                    DPRINT!("Inserting Silence Buffer Offset %lu GapLength %lu\n", (*this_).m_CommonBufferOffset, BufferLength);
                    (*(*this_).m_Stream).Silence(
                        (((*this_).m_CommonBuffer as PUCHAR).add((*this_).m_CommonBufferOffset as usize)).cast(),
                        BufferLength,
                    );

                    (*this_).m_CommonBufferOffset = (*this_).m_CommonBufferOffset.wrapping_add(BufferLength);
                }
                break;
            }

            BytesToCopy = min(BufferLength, BufferSize);

            if (*this_).m_Capture != 0 {
                (*(*this_).m_DmaChannel).CopyFrom(
                    (Buffer).cast(),
                    (((*this_).m_CommonBuffer as PUCHAR).add((*this_).m_CommonBufferOffset as usize)).cast(),
                    BytesToCopy,
                );
            } else {
                (*(*this_).m_DmaChannel).CopyTo(
                    (((*this_).m_CommonBuffer as PUCHAR).add((*this_).m_CommonBufferOffset as usize)).cast(),
                    (Buffer).cast(),
                    BytesToCopy,
                );
            }

            (*(*this_).m_IrpQueue).UpdateMapping(BytesToCopy);
            (*this_).m_CommonBufferOffset = (*this_).m_CommonBufferOffset.wrapping_add(BytesToCopy);

            BufferLength = BufferLength.wrapping_sub(BytesToCopy);
            (*this_).m_Position.PlayOffset = (*this_).m_Position.PlayOffset.wrapping_add(BytesToCopy as u64);

            if (*(*this_).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING {
                if (*this_).m_Position.WriteOffset != 0 {
                    // normalize position
                    (*this_).m_Position.PlayOffset = (*this_).m_Position.PlayOffset % (*this_).m_Position.WriteOffset;
                }
            }
        }
    }
    pub unsafe fn UpdateCommonBufferOverlap(&mut self, Position: ULONG, mut MaxTransferCount: ULONG) {
        let this_: *mut Self = self;
        let mut BufferLength: ULONG = 0;
        let mut Length: ULONG = 0;
        let mut Gap: ULONG = 0;
        let mut BytesToCopy: ULONG = 0;
        let mut BufferSize: ULONG = 0;
        let mut Buffer: PUCHAR = core::ptr::null_mut();
        let mut Status: NTSTATUS = STATUS_SUCCESS;

        Gap = (*this_).m_CommonBufferSize.wrapping_sub((*this_).m_CommonBufferOffset);
        BufferLength = Gap;
        Length = min(BufferLength, MaxTransferCount);
        BufferLength = Length;
        while BufferLength != 0 {
            Status = (*(*this_).m_IrpQueue).GetMapping(
                core::ptr::addr_of_mut!(Buffer),
                core::ptr::addr_of_mut!(BufferSize),
            );
            if !NT_SUCCESS!(Status) {
                Gap = (*this_)
                    .m_CommonBufferSize
                    .wrapping_sub((*this_).m_CommonBufferOffset)
                    .wrapping_add(Position);
                if Gap > BufferLength {
                    // insert silence samples
                    DPRINT!(
                        "Overlap Inserting Silence Buffer Size %lu Offset %lu Gap %lu Position %lu\n",
                        (*this_).m_CommonBufferSize,
                        (*this_).m_CommonBufferOffset,
                        Gap,
                        Position
                    );
                    (*(*this_).m_Stream).Silence(
                        (((*this_).m_CommonBuffer as PUCHAR).add((*this_).m_CommonBufferOffset as usize)).cast(),
                        BufferLength,
                    );

                    (*this_).m_CommonBufferOffset = (*this_).m_CommonBufferOffset.wrapping_add(BufferLength);
                }
                break;
            }

            BytesToCopy = min(BufferLength, BufferSize);

            if (*this_).m_Capture != 0 {
                (*(*this_).m_DmaChannel).CopyFrom(
                    (Buffer).cast(),
                    (((*this_).m_CommonBuffer as PUCHAR).add((*this_).m_CommonBufferOffset as usize)).cast(),
                    BytesToCopy,
                );
            } else {
                (*(*this_).m_DmaChannel).CopyTo(
                    (((*this_).m_CommonBuffer as PUCHAR).add((*this_).m_CommonBufferOffset as usize)).cast(),
                    (Buffer).cast(),
                    BytesToCopy,
                );
            }

            (*(*this_).m_IrpQueue).UpdateMapping(BytesToCopy);
            (*this_).m_CommonBufferOffset = (*this_).m_CommonBufferOffset.wrapping_add(BytesToCopy);
            (*this_).m_Position.PlayOffset = (*this_).m_Position.PlayOffset.wrapping_add(BytesToCopy as u64);

            BufferLength = BufferLength.wrapping_sub(BytesToCopy);

            if (*(*this_).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING {
                if (*this_).m_Position.WriteOffset != 0 {
                    // normalize position
                    (*this_).m_Position.PlayOffset =
                        (*this_).m_Position.PlayOffset % (*this_).m_Position.WriteOffset;
                }
            }
        }

        if Gap == Length {
            (*this_).m_CommonBufferOffset = 0;

            MaxTransferCount = MaxTransferCount.wrapping_sub(Length);

            if MaxTransferCount != 0 {
                (*this_).UpdateCommonBuffer(Position, MaxTransferCount);
            }
        }
    }
    pub unsafe fn GeneratePositionEvents(&mut self, OldOffset: ULONGLONG, NewOffset: ULONGLONG) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut EventEntry: PKSEVENT_ENTRY;
        let mut Context: PLOOPEDSTREAMING_EVENT_CONTEXT;

        // acquire event lock
        KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*this_).m_EventListLock));

        // point to first entry
        Entry = (*this_).m_EventList.Flink;

        while Entry != core::ptr::addr_of_mut!((*this_).m_EventList) {
            // get event entry
            EventEntry = (Entry as *mut u8).sub(core::mem::offset_of!(KSEVENT_ENTRY, ListEntry)) as PKSEVENT_ENTRY;

            // get event entry context
            Context = (EventEntry).add(1 as usize) as PLOOPEDSTREAMING_EVENT_CONTEXT;

            if (*Context).bLoopedStreaming != (FALSE as ULONG) {
                if NewOffset > OldOffset {
                    /* buffer progress no overlap */
                    if OldOffset < (*Context).Position && (*Context).Position <= NewOffset {
                        /* when someone eventually fixes sprintf... */
                        DPRINT!("Generating event at OldOffset %I64u\n", OldOffset);
                        DPRINT!("Context->Position %I64u\n", (*Context).Position);
                        DPRINT!("NewOffset %I64u\n", NewOffset);
                        /* generate event */
                        KsGenerateEvent(EventEntry);
                    }
                } else {
                    /* buffer wrap-arround */
                    if OldOffset < (*Context).Position || NewOffset > (*Context).Position {
                        /* when someone eventually fixes sprintf... */
                        DPRINT!("Generating event at OldOffset %I64u\n", OldOffset);
                        DPRINT!("Context->Position %I64u\n", (*Context).Position);
                        DPRINT!("NewOffset %I64u\n", NewOffset);
                        /* generate event */
                        KsGenerateEvent(EventEntry);
                    }
                }
            }

            // move to next entry
            Entry = (*Entry).Flink;
        }

        // release lock
        KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*this_).m_EventListLock));
    }
}
