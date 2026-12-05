use crate::hdaudbus::fdo_cpp_h::HDA_SendVerbs;
use crate::prelude::*;
use ntkrnl_sys::ddk::{_EVENT_TYPE_NotificationEvent, PDEVICE_OBJECT, PHANDLE, PIO_STACK_LOCATION, PIRP, PKEVENT, PMDL};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn HDA_InterfaceReference(BusContext: PVOID) {
    // DPRINT1("HDA_InterfaceReference\n");
}

#[no_mangle]
pub unsafe extern "system" fn HDA_InterfaceDereference(BusContext: PVOID) {
    // DPRINT1("HDA_InterfaceDereference\n");
}
#[no_mangle]
pub unsafe extern "system" fn HDA_TransferCodecVerbs(
    _context: PVOID,
    Count: ULONG,
    CodecTransfer: PHDAUDIO_CODEC_TRANSFER,
    Callback: PHDAUDIO_TRANSFER_COMPLETE_CALLBACK,
    Context: PVOID,
) -> NTSTATUS {
    let mut Verbs: [ULONG; (MAX_CODEC_RESPONSES as _)] = [0; (MAX_CODEC_RESPONSES as _)];
    let mut Responses: [ULONG; (MAX_CODEC_RESPONSES as _)] = [0; (MAX_CODEC_RESPONSES as _)];
    let mut Index: ULONG;
    let DeviceExtension: PHDA_PDO_DEVICE_EXTENSION;

    DPRINT1!("HDA_TransferCodecVerbs Count %lu CodecTransfer %p Callback %p Context %p\n", Count, CodecTransfer, Callback, Context);

    /* get device extension */
    DeviceExtension = _context as PHDA_PDO_DEVICE_EXTENSION;

    /* FIXME handle callback*/

    Index = 0;
    while Index < Count {
        Verbs[Index as usize] = (*CodecTransfer.add(Index as usize)).Output.__bindgen_anon_1.Command;
        Index += 1;
    }

    HDA_SendVerbs(
        (*DeviceExtension).FDO,
        (*DeviceExtension).Codec,
        Verbs.as_mut_ptr(),
        Responses.as_mut_ptr(),
        Count,
    );

    Index = 0;
    while Index < (*(*DeviceExtension).Codec).ResponseCount {
        (*CodecTransfer.add(Index as usize)).Input.__bindgen_anon_1.__bindgen_anon_1.__bindgen_anon_1.Response =
            (*(*DeviceExtension).Codec).Responses[Index as usize];
        Index += 1;
    }
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_AllocateCaptureDmaEngine(
    _context: *mut core::ffi::c_void,
    CodecAddress: u8,
    StreamFormat: PHDAUDIO_STREAM_FORMAT,
    Handle: PHANDLE,
    ConverterFormat: PHDAUDIO_CONVERTER_FORMAT,
) -> i32 {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_AllocateRenderDmaEngine(
    _context: *mut core::ffi::c_void,
    StreamFormat: PHDAUDIO_STREAM_FORMAT,
    Stripe: BOOLEAN,
    Handle: PHANDLE,
    ConverterFormat: PHDAUDIO_CONVERTER_FORMAT,
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_ChangeBandwidthAllocation(
    _context: PVOID,
    Handle: HANDLE,
    StreamFormat: PHDAUDIO_STREAM_FORMAT,
    ConverterFormat: PHDAUDIO_CONVERTER_FORMAT,
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_AllocateDmaBuffer(
    _context: *mut core::ffi::c_void,
    Handle: HANDLE,
    RequestedBufferSize: SIZE_T,
    BufferMdl: *mut PMDL,
    AllocatedBufferSize: PSIZE_T,
    StreamId: *mut u8,
    FifoSize: *mut u32,
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_FreeDmaBuffer(_context: PVOID, Handle: HANDLE) -> NTSTATUS {
    UNIMPLEMENTED!();
    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_FreeDmaEngine(_context: PVOID, Handle: HANDLE) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_SetDmaEngineState(
    _context: *mut core::ffi::c_void,
    StreamState: HDAUDIO_STREAM_STATE,
    NumberOfHandles: u32,
    Handles: PHANDLE,
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_GetWallClockRegister(_context: *mut core::ffi::c_void, Wallclock: *mut *mut u32) {
    UNIMPLEMENTED!();
}

#[no_mangle]
pub unsafe extern "system" fn HDA_GetLinkPositionRegister(
    _context: PVOID,
    Handle: HANDLE,
    Position: *mut PULONG,
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_RegisterEventCallback(
    _context: *mut core::ffi::c_void,
    Routine: PHDAUDIO_UNSOLICITED_RESPONSE_CALLBACK,
    Context: *mut core::ffi::c_void,
    Tag: *mut u8,
) -> NTSTATUS {
    UNIMPLEMENTED!();
    *Tag = 1;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_UnregisterEventCallback(_context: PVOID, Tag: UCHAR) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_GetDeviceInformation(_context: PVOID, DeviceInformation: PHDAUDIO_DEVICE_INFORMATION) -> NTSTATUS {
    let mut DeviceExtension: PHDA_PDO_DEVICE_EXTENSION;

    DeviceExtension = _context as PHDA_PDO_DEVICE_EXTENSION;

    DPRINT1!("HDA_GetDeviceInformation\n");

    (*DeviceInformation).Size = core::mem::size_of::<HDAUDIO_DEVICE_INFORMATION>() as _;
    (*DeviceInformation).CodecsDetected = 1 as _; // FIXME
    (*DeviceInformation).DeviceVersion = ((((*(*DeviceExtension).Codec).Major as u32) << (8 as u32)) | ((*(*DeviceExtension).Codec).Minor as u32)) as _;
    (*DeviceInformation).DriverVersion = ((((*(*DeviceExtension).Codec).Major as u32) << (8 as u32)) | ((*(*DeviceExtension).Codec).Minor as u32)) as _;
    (*DeviceInformation).IsStripingSupported = FALSE as _;

    return STATUS_SUCCESS as NTSTATUS;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_GetResourceInformation(
    _context: PVOID,
    CodecAddress: PUCHAR,
    FunctionGroupStartNode: PUCHAR,
) {
    let mut DeviceExtension: PHDA_PDO_DEVICE_EXTENSION;

    DeviceExtension = _context as PHDA_PDO_DEVICE_EXTENSION;

    DPRINT1!(
        "HDA_GetResourceInformation Addr %x NodeId %x\n",
        (*(*DeviceExtension).Codec).Addr as core::ffi::c_uint,
        (*(*DeviceExtension).AudioGroup).NodeId
    );

    *CodecAddress = (*(*DeviceExtension).Codec).Addr;
    *FunctionGroupStartNode = ((*(*DeviceExtension).AudioGroup).NodeId) as u8;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_AllocateDmaBufferWithNotification(
    _context: *mut core::ffi::c_void,
    Handle: HANDLE,
    NotificationCount: u32,
    RequestedBufferSize: SIZE_T, // as the C declares it: the interface typedef says so
    BufferMdl: *mut PMDL,
    AllocatedBufferSize: PSIZE_T,
    OffsetFromFirstPage: PSIZE_T,
    StreamId: *mut u8,
    FifoSize: *mut u32,
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_FreeDmaBufferWithNotification(
    _context: *mut core::ffi::c_void,
    Handle: *mut core::ffi::c_void,
    BufferMdl: PMDL,
    BufferSize: SIZE_T, // as the C declares it: the interface typedef says so
) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_RegisterNotificationEvent(_context: PVOID, Handle: HANDLE, NotificationEvent: PKEVENT) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_UnregisterNotificationEvent(_context: PVOID, Handle: HANDLE, NotificationEvent: PKEVENT) -> NTSTATUS {
    UNIMPLEMENTED!();

    return STATUS_NOT_IMPLEMENTED;
}
#[no_mangle]
pub unsafe extern "C" fn HDA_PDOHandleQueryInterface(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION = core::ptr::null_mut();
    let mut InterfaceHDA: PHDAUDIO_BUS_INTERFACE_V2 = core::ptr::null_mut();
    let mut DeviceExtension: PHDA_PDO_DEVICE_EXTENSION = core::ptr::null_mut();

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_PDO_DEVICE_EXTENSION;

    IoStack = IoGetCurrentIrpStackLocation(Irp);

    if IsEqualGUIDAligned(&(*(*IoStack).Parameters.QueryInterface.InterfaceType), &GUID_HDAUDIO_BUS_INTERFACE) != false
    {
        InterfaceHDA = (*IoStack).Parameters.QueryInterface.Interface as PHDAUDIO_BUS_INTERFACE_V2;
        (*InterfaceHDA).Version = (*IoStack).Parameters.QueryInterface.Version;
        (*InterfaceHDA).Size = core::mem::size_of::<HDAUDIO_BUS_INTERFACE>() as _;
        (*InterfaceHDA).Context = DeviceExtension as _;
        (*InterfaceHDA).InterfaceReference = Some(HDA_InterfaceReference);
        (*InterfaceHDA).InterfaceDereference = Some(HDA_InterfaceDereference);

        (*InterfaceHDA).TransferCodecVerbs = Some(HDA_TransferCodecVerbs);
        (*InterfaceHDA).AllocateCaptureDmaEngine = Some(HDA_AllocateCaptureDmaEngine);
        (*InterfaceHDA).AllocateRenderDmaEngine = Some(HDA_AllocateRenderDmaEngine);
        (*InterfaceHDA).ChangeBandwidthAllocation = Some(HDA_ChangeBandwidthAllocation);
        (*InterfaceHDA).AllocateDmaBuffer = Some(HDA_AllocateDmaBuffer);
        (*InterfaceHDA).FreeDmaBuffer = Some(HDA_FreeDmaBuffer);
        (*InterfaceHDA).FreeDmaEngine = Some(HDA_FreeDmaEngine);
        (*InterfaceHDA).SetDmaEngineState = Some(HDA_SetDmaEngineState);
        (*InterfaceHDA).GetWallClockRegister = Some(HDA_GetWallClockRegister);
        (*InterfaceHDA).GetLinkPositionRegister = Some(HDA_GetLinkPositionRegister);
        (*InterfaceHDA).RegisterEventCallback = Some(HDA_RegisterEventCallback);
        (*InterfaceHDA).UnregisterEventCallback = Some(HDA_UnregisterEventCallback);
        (*InterfaceHDA).GetDeviceInformation = Some(HDA_GetDeviceInformation);
        (*InterfaceHDA).GetResourceInformation = Some(HDA_GetResourceInformation);
        return STATUS_SUCCESS;
    }
    else if IsEqualGUIDAligned(&(*(*IoStack).Parameters.QueryInterface.InterfaceType), &GUID_HDAUDIO_BUS_INTERFACE_V2) != false
    {
        InterfaceHDA = (*IoStack).Parameters.QueryInterface.Interface as PHDAUDIO_BUS_INTERFACE_V2;
        (*InterfaceHDA).Version = (*IoStack).Parameters.QueryInterface.Version;
        (*InterfaceHDA).Size = core::mem::size_of::<HDAUDIO_BUS_INTERFACE_V2>() as _;
        (*InterfaceHDA).Context = DeviceExtension as _;
        (*InterfaceHDA).InterfaceReference = Some(HDA_InterfaceReference);
        (*InterfaceHDA).InterfaceDereference = Some(HDA_InterfaceDereference);

        (*InterfaceHDA).TransferCodecVerbs = Some(HDA_TransferCodecVerbs);
        (*InterfaceHDA).AllocateCaptureDmaEngine = Some(HDA_AllocateCaptureDmaEngine);
        (*InterfaceHDA).AllocateRenderDmaEngine = Some(HDA_AllocateRenderDmaEngine);
        (*InterfaceHDA).ChangeBandwidthAllocation = Some(HDA_ChangeBandwidthAllocation);
        (*InterfaceHDA).AllocateDmaBuffer = Some(HDA_AllocateDmaBuffer);
        (*InterfaceHDA).FreeDmaBuffer = Some(HDA_FreeDmaBuffer);
        (*InterfaceHDA).FreeDmaEngine = Some(HDA_FreeDmaEngine);
        (*InterfaceHDA).SetDmaEngineState = Some(HDA_SetDmaEngineState);
        (*InterfaceHDA).GetWallClockRegister = Some(HDA_GetWallClockRegister);
        (*InterfaceHDA).GetLinkPositionRegister = Some(HDA_GetLinkPositionRegister);
        (*InterfaceHDA).RegisterEventCallback = Some(HDA_RegisterEventCallback);
        (*InterfaceHDA).UnregisterEventCallback = Some(HDA_UnregisterEventCallback);
        (*InterfaceHDA).GetDeviceInformation = Some(HDA_GetDeviceInformation);
        (*InterfaceHDA).GetResourceInformation = Some(HDA_GetResourceInformation);

        (*InterfaceHDA).AllocateDmaBufferWithNotification = Some(HDA_AllocateDmaBufferWithNotification);
        (*InterfaceHDA).FreeDmaBufferWithNotification = Some(HDA_FreeDmaBufferWithNotification);
        (*InterfaceHDA).RegisterNotificationEvent = Some(HDA_RegisterNotificationEvent);
        (*InterfaceHDA).UnregisterNotificationEvent = Some(HDA_UnregisterNotificationEvent);
    }

    // FIXME
    // implement support for GUID_HDAUDIO_BUS_INTERFACE_BDL
    UNIMPLEMENTED!();
    return STATUS_NOT_SUPPORTED;
}
