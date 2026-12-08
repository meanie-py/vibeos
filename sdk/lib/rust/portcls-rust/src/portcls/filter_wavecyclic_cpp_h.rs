use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pin_wavecyclic_cpp_h::NewPortPinWaveCyclic;
use crate::portcls::undoc_cpp_h::PcHandlePropertyWithTable;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, PDEVICE_OBJECT, PFILE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PLARGE_INTEGER};
use core::ffi::c_void;

















#[no_mangle]
pub unsafe extern "C" fn NewPortFilterWaveCyclic(OutFilter: *mut *mut IPortFilterWaveCyclic) -> NTSTATUS {
    let mut This: *mut CPortFilterWaveCyclic;

    This = CPortFilterWaveCyclic__new_in_0(cxx_operator_new(core::mem::size_of::<CPortFilterWaveCyclic>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortFilterWaveCyclic, core::ptr::null_mut());

    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    // return result
    *OutFilter = core::ptr::addr_of_mut!((*This).__base0.__base0) as *mut IPortFilterWaveCyclic;

    return STATUS_SUCCESS;
}

impl CPortFilterWaveCyclic {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IIrpTarget)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPort)) != false
        {
            *Output = (*this_).m_Port as PUNKNOWN as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Pin: *mut IPortPinWaveCyclic = core::mem::zeroed();
        let mut ConnectDetails: PKSPIN_CONNECT = core::mem::zeroed();

        DPRINT!("CPortFilterWaveCyclic::NewIrpTarget entered\n");

        // let's verify the connection request
        Status = PcValidateConnectRequest(Irp, core::ptr::addr_of_mut!((*(*this_).m_Descriptor).Factory), core::ptr::addr_of_mut!(ConnectDetails));
        if !NT_SUCCESS!(Status) {
            return STATUS_UNSUCCESSFUL;
        }

        if !(*(*this_).m_Pins.add((*ConnectDetails).PinId as usize)).is_null()
            && ((*((*(*this_).m_Descriptor).Factory.Instances).add((*ConnectDetails).PinId as usize)).CurrentPinInstanceCount
                == (*((*(*this_).m_Descriptor).Factory.Instances).add((*ConnectDetails).PinId as usize)).MaxFilterInstanceCount)
        {
            // release existing instance
            return STATUS_UNSUCCESSFUL;
        }

        // now create the pin
        Status = NewPortPinWaveCyclic(core::ptr::addr_of_mut!(Pin));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        // initialize the pin
        Status = (*Pin).Init(
            (*this_).m_Port,
            core::ptr::addr_of_mut!((*this_).__base0.__base0) as _,
            ConnectDetails,
            core::ptr::addr_of_mut!((*((*(*this_).m_Descriptor).Factory.KsPinDescriptor).add((*ConnectDetails).PinId as usize))),
        );
        if !NT_SUCCESS!(Status) {
            (*Pin).Release();
            return Status;
        }

        // store pin
        *(*this_).m_Pins.add((*ConnectDetails).PinId as usize) = Pin;

        // store result
        *OutTarget = Pin as *mut IIrpTarget;

        // increment current instance count
        (*((*(*this_).m_Descriptor).Factory.Instances).add((*ConnectDetails).PinId as usize)).CurrentPinInstanceCount =
            (*((*(*this_).m_Descriptor).Factory.Instances).add((*ConnectDetails).PinId as usize))
                .CurrentPinInstanceCount
                .wrapping_add(1);

        return Status;
    }
    pub unsafe fn DeviceIoControl(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        let IoStack: PIO_STACK_LOCATION;
        let Status: NTSTATUS;

        IoStack = IoGetCurrentIrpStackLocation(Irp);

        if (*IoStack).Parameters.DeviceIoControl.IoControlCode != IOCTL_KS_PROPERTY {
            DPRINT!("Unhandled function %lx Length %x\n", (*IoStack).Parameters.DeviceIoControl.IoControlCode, (*IoStack).Parameters.DeviceIoControl.InputBufferLength);

            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_FOUND;

            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return STATUS_NOT_FOUND;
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
        KsDispatchInvalidDeviceRequest(DeviceObject, Irp)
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
        //ULONG Index;
        let Status: NTSTATUS = STATUS_SUCCESS;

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
    pub unsafe fn FastDeviceIoControl(&mut self, FileObject: PFILE_OBJECT, Wait: BOOLEAN, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG, IoControlCode: ULONG, StatusBlock: PIO_STATUS_BLOCK, DeviceObject: PDEVICE_OBJECT) -> BOOLEAN {
        let this_: *mut Self = self;
        return KsDispatchFastIoDeviceControlFailure(FileObject, Wait, InputBuffer, InputBufferLength, OutputBuffer, OutputBufferLength, IoControlCode, StatusBlock, DeviceObject);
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
        // UNIMPLEMENTED;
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
        // UNIMPLEMENTED;
        FALSE
    }
    pub unsafe fn Init(&mut self, Port: PPORTWAVECYCLIC) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ISubDevice: *mut ISubdevice = core::ptr::null_mut();
        let mut Descriptor: *mut SUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
        let mut Status: NTSTATUS;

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

        // allocate pin array
        (*this_).m_Pins = AllocateItem(
            NonPagedPool,
            (((*Descriptor).Factory.PinDescriptorCount as usize) * core::mem::size_of::<*mut IPortPinWaveCyclic>()) as SIZE_T,
            TAG_PORTCLASS,
        ) as *mut *mut IPortPinWaveCyclic;

        if (*this_).m_Pins.is_null() {
            return STATUS_UNSUCCESSFUL;
        }

        // store port driver
        (*this_).m_Port = Port;

        return STATUS_SUCCESS;
    }
    pub unsafe fn FreePin(&mut self, Pin: *mut IPortPinWaveCyclic) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Index: ULONG;

        Index = 0;
        while Index < (*(*this_).m_Descriptor).Factory.PinDescriptorCount {
            if *(*this_).m_Pins.add(Index as usize) == Pin {
                (*((*(*this_).m_Descriptor).Factory.Instances).add(Index as usize)).CurrentPinInstanceCount -= 1;
                *(*this_).m_Pins.add(Index as usize) = core::ptr::null_mut();
                return STATUS_SUCCESS;
            }
            Index += 1;
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
