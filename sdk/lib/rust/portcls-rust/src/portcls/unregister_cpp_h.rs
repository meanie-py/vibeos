use crate::prelude::*;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, IoSetDeviceInterfaceState, PDEVICE_OBJECT, RtlCompareUnicodeString, RtlFreeUnicodeString, RtlInitUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;



#[no_mangle]
pub unsafe extern "system" fn NewIUnregisterSubdevice(OutDevice: *mut PUNREGISTERSUBDEVICE) -> NTSTATUS {
    let Status: NTSTATUS;
    let This: *mut CUnregisterSubdevice = CUnregisterSubdevice__new_in_0(cxx_operator_new(core::mem::size_of::<CUnregisterSubdevice>(), NonPagedPool, TAG_PORTCLASS) as *mut CUnregisterSubdevice, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*This).QueryInterface(&IID_IUnregisterSubdevice, OutDevice as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        CUnregisterSubdevice__delete(This);
        return Status;
    }

    *OutDevice = core::ptr::addr_of_mut!((*This).__base0.__base0) as PUNREGISTERSUBDEVICE;
    return Status;
}

impl CUnregisterSubdevice {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnregisterSubdevice)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNREGISTERSUBDEVICE as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT1!("IPortWaveCyclic_fnQueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn UnregisterSubdevice(&mut self, DeviceObject: PDEVICE_OBJECT, Unknown: PUNKNOWN) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION = core::ptr::null_mut();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut SymLinkEntry: PSYMBOLICLINK_ENTRY = core::ptr::null_mut();
        let mut SubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
        let mut SubDevice: *mut ISubdevice = core::ptr::null_mut();
        let mut Index: ULONG = 0;
        let mut Status: NTSTATUS = 0;

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        DeviceExtension = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;
        PC_ASSERT!(DeviceExtension);

        // look up our undocumented interface
        Status = (*Unknown).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(SubDevice) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            DPRINT!("No ISubdevice interface\n");
            // the provided port driver doesnt support ISubdevice
            return STATUS_INVALID_PARAMETER;
        }

        Status = (*SubDevice).GetDescriptor(core::ptr::addr_of_mut!(SubDeviceDescriptor));
        if !NT_SUCCESS!(Status) {
            DPRINT!("Failed to retrieve subdevice descriptor %x\n", Status);
            // the provided port driver doesnt support ISubdevice
            return STATUS_INVALID_PARAMETER;
        }

        // loop our create items and disable the create handler
        Index = 0;
        while Index < (*DeviceExtension).MaxSubDevices {
            if RtlCompareUnicodeString(
                core::ptr::addr_of_mut!((*SubDeviceDescriptor).RefString),
                core::ptr::addr_of_mut!((*((*DeviceExtension).CreateItems).add(Index as usize)).ObjectClass),
                TRUE,
            ) == 0
            {
                (*((*DeviceExtension).CreateItems).add(Index as usize)).Create = None;
                RtlInitUnicodeString(
                    core::ptr::addr_of_mut!((*((*DeviceExtension).CreateItems).add(Index as usize)).ObjectClass),
                    core::ptr::null_mut(),
                );
                break;
            }
            Index += 1;
        }

        // now unregister device interfaces
        while IsListEmpty(core::ptr::addr_of_mut!((*SubDeviceDescriptor).SymbolicLinkList)) == 0 {
            // remove entry
            Entry = RemoveHeadList(core::ptr::addr_of_mut!((*SubDeviceDescriptor).SymbolicLinkList));
            // get symlink entry
            SymLinkEntry = CONTAINING_RECORD!(Entry, SYMBOLICLINK_ENTRY, Entry) as PSYMBOLICLINK_ENTRY;

            // unregister device interface
            IoSetDeviceInterfaceState(
                core::ptr::addr_of_mut!((*SymLinkEntry).SymbolicLink),
                FALSE,
            );
            // free symbolic link
            RtlFreeUnicodeString(core::ptr::addr_of_mut!((*SymLinkEntry).SymbolicLink));
            // free sym entry
            FreeItem((SymLinkEntry).cast(), TAG_PORTCLASS);
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
