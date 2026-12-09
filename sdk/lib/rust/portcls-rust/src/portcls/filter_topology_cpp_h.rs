use crate::prelude::*;
use crate::portcls::undoc_cpp_h::PcHandlePropertyWithTable;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, PDEVICE_OBJECT, PFILE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER};
use core::ffi::c_void;


















#[no_mangle]
pub unsafe extern "C" fn NewPortFilterTopology(OutFilter: *mut *mut IPortFilterTopology) -> NTSTATUS {
    let mut This: *mut CPortFilterTopology;

    This = CPortFilterTopology__new_in_0((cxx_operator_new(core::mem::size_of::<CPortFilterTopology>(), NonPagedPool, TAG_PORTCLASS)) as *mut CPortFilterTopology, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    // return result
    *OutFilter = core::ptr::addr_of_mut!((*This).__base0.__base0) as *mut IPortFilterTopology;

    return STATUS_SUCCESS;
}

impl CPortFilterTopology {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IIrpTarget)) != false
            || IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPort)) != false
        {
            *Output = (*this_).m_Port as PVOID;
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
        // DPRINT("CPortFilterTopology::NewIrpTarget entered\n");
        STATUS_NOT_SUPPORTED
    }
    pub unsafe fn DeviceIoControl(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut IoStack: PIO_STACK_LOCATION;
        let mut Status: NTSTATUS;

        IoStack = IoGetCurrentIrpStackLocation(Irp);

        if (*IoStack).Parameters.DeviceIoControl.IoControlCode != IOCTL_KS_PROPERTY {
            DPRINT!("Unhandled function %lx Length %x\n", (*IoStack).Parameters.DeviceIoControl.IoControlCode, (*IoStack).Parameters.DeviceIoControl.InputBufferLength);

            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;

            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return STATUS_SUCCESS;
        }

        Status = PcHandlePropertyWithTable(Irp, (*(*this_).m_Descriptor).FilterPropertySetCount, (*(*this_).m_Descriptor).FilterPropertySet, (*this_).m_Descriptor);
        if Status != STATUS_PENDING {
            (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
            DPRINT!("Result %x Length %u\n", Status, (*Irp).IoStatus.Information);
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
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Flush(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        return KsDispatchInvalidDeviceRequest(DeviceObject, Irp);
    }
    pub unsafe fn Close(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let Status: NTSTATUS = STATUS_SUCCESS;

        // FIXME handle DirectSound

        (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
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
    pub unsafe fn Init(&mut self, Port: PPORTTOPOLOGY) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ISubDevice: *mut ISubdevice = core::ptr::null_mut();
        let mut Descriptor: *mut SUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        // get our private interface
        Status = (*Port).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(ISubDevice) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            return STATUS_UNSUCCESSFUL;
        }

        // get the subdevice descriptor
        Status = (*ISubDevice).GetDescriptor(core::ptr::addr_of_mut!(Descriptor));

        // store subdevice interface
        (*this_).m_SubDevice = ISubDevice;

        if !NT_SUCCESS!(Status) {
            return STATUS_UNSUCCESSFUL;
        }

        // save descriptor
        (*this_).m_Descriptor = Descriptor;

        // store port object
        (*this_).m_Port = Port;

        return STATUS_SUCCESS;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
