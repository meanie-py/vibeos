use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use ntkrnl_sys::ddk::{PDEVICE_OBJECT, PFILE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnDeviceIoControl(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*(*IoStack).FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).DeviceIoControl(DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnRead(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*IoStack).FileObject.read().FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).Read(DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnWrite(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*(*IoStack).FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).Write(DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnFlush(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*(*IoStack).FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).Flush(DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnClose(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;
    let mut Status: NTSTATUS;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);
    // get dispatch context
    DispatchContext = (*IoStack).FileObject.read().FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    Status = (*(*DispatchContext).Target).Close(DeviceObject, Irp);

    if NT_SUCCESS!(Status) {
        KsFreeObjectHeader((*DispatchContext).ObjectHeader);
        FreeItem((DispatchContext).cast(), TAG_PORTCLASS);
    }
    // done
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnQuerySecurity(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*(*IoStack).FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).QuerySecurity(DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnSetSecurity(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*(*IoStack).FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).SetSecurity(DeviceObject, Irp);
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnFastDeviceIoControl(FileObject: PFILE_OBJECT, Wait: BOOLEAN, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG, IoControlCode: ULONG, IoStatus: PIO_STATUS_BLOCK, DeviceObject: PDEVICE_OBJECT) -> BOOLEAN {
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get dispatch context
    DispatchContext = (*FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).FastDeviceIoControl(FileObject, Wait, InputBuffer, InputBufferLength, OutputBuffer, OutputBufferLength, IoControlCode, IoStatus, DeviceObject);
}

#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnFastRead(
    FileObject: PFILE_OBJECT,
    FileOffset: PLARGE_INTEGER,
    Length: u32,
    Wait: u8,
    LockKey: u32,
    Buffer: *mut core::ffi::c_void,
    IoStatus: PIO_STATUS_BLOCK,
    DeviceObject: PDEVICE_OBJECT,
) -> u8 {
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get dispatch context
    DispatchContext = (*FileObject).FsContext as PDISPATCH_CONTEXT;

    // let IrpTarget handle request
    return (*(*DispatchContext).Target).FastRead(
        FileObject,
        FileOffset,
        Length,
        Wait,
        LockKey,
        Buffer,
        IoStatus,
        DeviceObject,
    );
}
#[no_mangle]
pub unsafe extern "system" fn Dispatch_fnFastWrite(FileObject: PFILE_OBJECT, FileOffset: PLARGE_INTEGER, Length: ULONG, Wait: BOOLEAN, LockKey: ULONG, Buffer: PVOID, IoStatus: PIO_STATUS_BLOCK, DeviceObject: PDEVICE_OBJECT) -> BOOLEAN {
    let DispatchContext: PDISPATCH_CONTEXT;

    // get dispatch context
    DispatchContext = (*FileObject).FsContext as PDISPATCH_CONTEXT;
    // let IrpTarget handle request
    return (*(*DispatchContext).Target).FastWrite(FileObject, FileOffset, Length, Wait, LockKey, Buffer, IoStatus, DeviceObject);
}
#[no_mangle]
pub unsafe extern "system" fn NewDispatchObject(
    Irp: PIRP,
    Target: *mut IIrpTarget,
    CreateItemCount: ULONG,
    CreateItem: PKSOBJECT_CREATE_ITEM,
) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut ObjectHeader: KSOBJECT_HEADER = core::mem::zeroed();
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DispatchContext: PDISPATCH_CONTEXT;

    // get current irp stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    DispatchContext = AllocateItem(
        NonPagedPool,
        (core::mem::size_of::<DISPATCH_CONTEXT>()) as SIZE_T,
        TAG_PORTCLASS,
    ) as PDISPATCH_CONTEXT;
    if DispatchContext.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    // allocate object header
    Status = KsAllocateObjectHeader(
        core::ptr::addr_of_mut!(ObjectHeader),
        CreateItemCount,
        CreateItem,
        Irp,
        core::ptr::addr_of_mut!(DispatchTable),
    );

    if !NT_SUCCESS!(Status) {
        // free dispatch context
        FreeItem((DispatchContext).cast(), TAG_PORTCLASS);
        // done
        return Status;
    }

    // initialize dispatch context
    (*DispatchContext).ObjectHeader = ObjectHeader;
    (*DispatchContext).Target = Target;
    (*DispatchContext).CreateItem = CreateItem;

    // store dispatch context
    (*(*IoStack).FileObject).FsContext = DispatchContext as PVOID;

    DPRINT!(
        "KsAllocateObjectHeader result %x Target %p Context %p\n",
        Status,
        Target,
        DispatchContext,
    );
    return Status;
}
