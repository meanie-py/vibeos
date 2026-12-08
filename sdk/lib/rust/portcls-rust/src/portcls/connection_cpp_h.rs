use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, PDEVICE_OBJECT, PUNICODE_STRING, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;






unsafe extern "C" fn UnRegisterConnection(
    DeviceObject: PDEVICE_OBJECT,
    FromUnknown: PUNKNOWN,
    FromString: PUNICODE_STRING,
    FromPin: ULONG,
    ToUnknown: PUNKNOWN,
    ToString: PUNICODE_STRING,
    ToPin: ULONG,
) -> NTSTATUS {
    // UNIMPLEMENTED;
    STATUS_NOT_IMPLEMENTED
}
#[no_mangle]
pub unsafe extern "system" fn NewIUnregisterPhysicalConnection(OutConnection: *mut PUNREGISTERPHYSICALCONNECTION) -> NTSTATUS {
    let mut new_ptr: *mut CUnregisterPhysicalConnection = CUnregisterPhysicalConnection__new_in_0((cxx_operator_new(core::mem::size_of::<CUnregisterPhysicalConnection>(), NonPagedPool, TAG_PORTCLASS)) as *mut CUnregisterPhysicalConnection, core::ptr::null_mut());

    if new_ptr.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*new_ptr).__base0.AddRef();
    *OutConnection = core::ptr::addr_of_mut!((*new_ptr).__base0.__base0) as PUNREGISTERPHYSICALCONNECTION;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn RegisterConnection(DeviceObject: PDEVICE_OBJECT, mut FromUnknown: PUNKNOWN, mut FromString: PUNICODE_STRING, FromPin: ULONG, mut ToUnknown: PUNKNOWN, mut ToString: PUNICODE_STRING, ToPin: ULONG) -> NTSTATUS {
    let mut FromSubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
    let mut ToSubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
    let mut SymEntry: PSYMBOLICLINK_ENTRY = core::ptr::null_mut();
    let mut FromSubDevice: *mut ISubdevice = core::ptr::null_mut();
    let mut ToSubDevice: *mut ISubdevice = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;
    let mut FromEntry: PPHYSICAL_CONNECTION_ENTRY = core::ptr::null_mut();
    let mut ToEntry: PPHYSICAL_CONNECTION_ENTRY = core::ptr::null_mut();

    'cleanup: {
        if !FromUnknown.is_null() {
            Status = (*FromUnknown).QueryInterface(&IID_ISubdevice, addr_of_mut!(FromSubDevice) as *mut PVOID);
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            Status = (*FromSubDevice).GetDescriptor(addr_of_mut!(FromSubDeviceDescriptor));
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            if IsListEmpty(addr_of_mut!((*FromSubDeviceDescriptor).SymbolicLinkList)) != 0 {
                Status = STATUS_UNSUCCESSFUL;
                break 'cleanup;
            }

            SymEntry = CONTAINING_RECORD!((*FromSubDeviceDescriptor).SymbolicLinkList.Flink, SYMBOLICLINK_ENTRY, Entry) as PSYMBOLICLINK_ENTRY;
            FromString = addr_of_mut!((*SymEntry).SymbolicLink);
        }

        if !ToUnknown.is_null() {
            Status = (*ToUnknown).QueryInterface(&IID_ISubdevice, addr_of_mut!(ToSubDevice) as *mut PVOID);
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            Status = (*ToSubDevice).GetDescriptor(addr_of_mut!(ToSubDeviceDescriptor));
            if !NT_SUCCESS!(Status) {
                break 'cleanup;
            }

            if IsListEmpty(addr_of_mut!((*ToSubDeviceDescriptor).SymbolicLinkList)) != 0 {
                Status = STATUS_UNSUCCESSFUL;
                break 'cleanup;
            }

            SymEntry = CONTAINING_RECORD!((*ToSubDeviceDescriptor).SymbolicLinkList.Flink, SYMBOLICLINK_ENTRY, Entry) as PSYMBOLICLINK_ENTRY;
            ToString = addr_of_mut!((*SymEntry).SymbolicLink);
        }

        if !FromSubDeviceDescriptor.is_null() {
            FromEntry = AllocateItem(NonPagedPool, (core::mem::size_of::<PHYSICAL_CONNECTION_ENTRY>() + (*ToString).MaximumLength as usize + core::mem::size_of::<WCHAR>()) as SIZE_T, TAG_PORTCLASS) as PPHYSICAL_CONNECTION_ENTRY;
            if FromEntry.is_null() {
                Status = STATUS_INSUFFICIENT_RESOURCES;
                break 'cleanup;
            }
        }

        if !ToSubDeviceDescriptor.is_null() {
            ToEntry = AllocateItem(NonPagedPool, (core::mem::size_of::<PHYSICAL_CONNECTION_ENTRY>() + (*FromString).MaximumLength as usize + core::mem::size_of::<WCHAR>()) as SIZE_T, TAG_PORTCLASS) as PPHYSICAL_CONNECTION_ENTRY;
            if ToEntry.is_null() {
                Status = STATUS_INSUFFICIENT_RESOURCES;
                break 'cleanup;
            }
        }

        if !FromSubDeviceDescriptor.is_null() {
            (*FromEntry).FromPin = FromPin;
            (*FromEntry).Connection.Pin = ToPin;
            (*FromEntry).Connection.Size = (core::mem::size_of::<KSPIN_PHYSICALCONNECTION>() + (*ToString).MaximumLength as usize + core::mem::size_of::<WCHAR>()) as _;
            core::ptr::copy((*ToString).Buffer as *const u8, addr_of_mut!((*FromEntry).Connection.SymbolicLinkName) as *mut u8, (*ToString).MaximumLength as usize);
            (*core::ptr::addr_of_mut!((*FromEntry).Connection.SymbolicLinkName[0]).add((((*ToString).Length as usize / core::mem::size_of::<WCHAR>())) as usize)) = UNICODE_NULL;

            InsertTailList(addr_of_mut!((*FromSubDeviceDescriptor).PhysicalConnectionList), addr_of_mut!((*FromEntry).Entry));
        }

        if !ToSubDeviceDescriptor.is_null() {
            (*ToEntry).FromPin = ToPin;
            (*ToEntry).Connection.Pin = FromPin;
            (*ToEntry).Connection.Size = (core::mem::size_of::<KSPIN_PHYSICALCONNECTION>() + (*FromString).MaximumLength as usize + core::mem::size_of::<WCHAR>()) as _;
            core::ptr::copy((*FromString).Buffer as *const u8, addr_of_mut!((*ToEntry).Connection.SymbolicLinkName) as *mut u8, (*FromString).MaximumLength as usize);
            (*core::ptr::addr_of_mut!((*ToEntry).Connection.SymbolicLinkName[0]).add((((*FromString).Length as usize / core::mem::size_of::<WCHAR>())) as usize)) = UNICODE_NULL;

            InsertTailList(addr_of_mut!((*ToSubDeviceDescriptor).PhysicalConnectionList), addr_of_mut!((*ToEntry).Entry));
        }

        return STATUS_SUCCESS;
    }

    // cleanup:
    if !FromSubDevice.is_null() {
        (*FromSubDevice).Release();
    }

    if !ToSubDevice.is_null() {
        (*ToSubDevice).Release();
    }

    if !FromEntry.is_null() {
        FreeItem((FromEntry).cast(), TAG_PORTCLASS);
    }

    if !ToEntry.is_null() {
        FreeItem((ToEntry).cast(), TAG_PORTCLASS);
    }

    Status
}

#[no_mangle]
pub unsafe extern "system" fn PcRegisterPhysicalConnection(DeviceObject: PDEVICE_OBJECT, FromUnknown: PUNKNOWN, FromPin: ULONG, ToUnknown: PUNKNOWN, ToPin: ULONG) -> NTSTATUS {
    DPRINT!("PcRegisterPhysicalConnection\n");
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if DeviceObject.is_null() || FromUnknown.is_null() || ToUnknown.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    return RegisterConnection(DeviceObject, FromUnknown, core::ptr::null_mut(), FromPin, ToUnknown, core::ptr::null_mut(), ToPin);
}

#[no_mangle]
pub unsafe extern "system" fn PcRegisterPhysicalConnectionFromExternal(
    DeviceObject: PDEVICE_OBJECT,
    FromString: PUNICODE_STRING,
    FromPin: ULONG,
    ToUnknown: PUNKNOWN,
    ToPin: ULONG,
) -> NTSTATUS {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if DeviceObject.is_null() || FromString.is_null() || ToUnknown.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    return RegisterConnection(
        DeviceObject,
        core::ptr::null_mut(),
        FromString,
        FromPin,
        ToUnknown,
        core::ptr::null_mut(),
        ToPin,
    );
}

#[no_mangle]
pub unsafe extern "system" fn PcRegisterPhysicalConnectionToExternal(
    DeviceObject: PDEVICE_OBJECT,
    FromUnknown: PUNKNOWN,
    FromPin: ULONG,
    ToString: PUNICODE_STRING,
    ToPin: ULONG,
) -> NTSTATUS {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if DeviceObject.is_null() || FromUnknown.is_null() || ToString.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    return RegisterConnection(
        DeviceObject,
        FromUnknown,
        core::ptr::null_mut(),
        FromPin,
        core::ptr::null_mut(),
        ToString,
        ToPin,
    );
}

impl CUnregisterPhysicalConnection {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnregisterPhysicalConnection)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN) as PVOID;

            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT1!("CUnregisterPhysicalConnection::QueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn UnregisterPhysicalConnection(&mut self, DeviceObject: PDEVICE_OBJECT, FromUnknown: PUNKNOWN, FromPin: ULONG, ToUnknown: PUNKNOWN, ToPin: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        if DeviceObject.is_null() || FromUnknown.is_null() || ToUnknown.is_null() {
            return STATUS_INVALID_PARAMETER;
        }

        return UnRegisterConnection(DeviceObject, FromUnknown, core::ptr::null_mut(), FromPin, ToUnknown, core::ptr::null_mut(), ToPin);
    }
    pub unsafe fn UnregisterPhysicalConnectionToExternal(&mut self, DeviceObject: PDEVICE_OBJECT, FromUnknown: PUNKNOWN, FromPin: ULONG, ToString: PUNICODE_STRING, ToPin: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        if DeviceObject.is_null() || FromUnknown.is_null() || ToString.is_null() {
            return STATUS_INVALID_PARAMETER;
        }

        return UnRegisterConnection(DeviceObject, FromUnknown, core::ptr::null_mut(), FromPin, core::ptr::null_mut(), ToString, ToPin);
    }
    pub unsafe fn UnregisterPhysicalConnectionFromExternal(&mut self, DeviceObject: PDEVICE_OBJECT, FromString: PUNICODE_STRING, FromPin: ULONG, ToUnknown: PUNKNOWN, ToPin: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        if DeviceObject.is_null() || FromString.is_null() || ToUnknown.is_null() {
            return STATUS_INVALID_PARAMETER;
        }

        return UnRegisterConnection(DeviceObject, core::ptr::null_mut(), FromString, FromPin, ToUnknown, core::ptr::null_mut(), ToPin);
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
