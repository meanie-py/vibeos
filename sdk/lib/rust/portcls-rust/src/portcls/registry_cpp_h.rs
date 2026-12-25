use crate::prelude::*;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{ACCESS_MASK, HRESULT, IID, IoOpenDeviceInterfaceRegistryKey, IoOpenDeviceRegistryKey, _OBJECT_ATTRIBUTES, PDEVICE_OBJECT, POBJECT_ATTRIBUTES, PRTL_QUERY_REGISTRY_TABLE, PUNICODE_STRING, RtlFreeUnicodeString, RtlQueryRegistryValues, RtlStringFromGUID, ZwClose, ZwCreateKey, ZwDeleteKey, ZwEnumerateKey, ZwEnumerateValueKey, ZwQueryKey, ZwQueryValueKey, ZwSetValueKey};
use core::ffi::c_void;












#[no_mangle]
pub unsafe extern "system" fn PcNewRegistryKey(
    OutRegistryKey: *mut PREGISTRYKEY,
    OuterUnknown: PUNKNOWN,
    mut RegistryKeyType: ULONG,
    DesiredAccess: ACCESS_MASK,
    DeviceObject: PVOID,
    SubDevice: PVOID,
    ObjectAttributes: POBJECT_ATTRIBUTES,
    CreateOptions: ULONG,
    Disposition: PULONG,
) -> NTSTATUS {
    let mut hHandle: HANDLE = core::mem::zeroed();
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;
    let mut RegistryKey: *mut CRegistryKey = core::mem::zeroed();
    let mut DeviceExt: PPCLASS_DEVICE_EXTENSION = core::mem::zeroed();
    let mut SubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR = core::mem::zeroed();
    let mut Device: *mut ISubdevice = core::mem::zeroed();
    let mut SymEntry: PSYMBOLICLINK_ENTRY = core::mem::zeroed();
    let mut CanDelete: BOOL = (FALSE) as BOOL;

    DPRINT!("PcNewRegistryKey entered\n");

    if OutRegistryKey.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    if RegistryKeyType != GeneralRegistryKey
        && RegistryKeyType != DeviceRegistryKey
        && RegistryKeyType != DriverRegistryKey
        && RegistryKeyType != HwProfileRegistryKey
        && RegistryKeyType != DeviceInterfaceRegistryKey
    {
        return STATUS_INVALID_PARAMETER;
    }

    // check for the key type
    if RegistryKeyType == GeneralRegistryKey {
        // do we have the required object attributes
        if ObjectAttributes.is_null() {
            // object attributes is mandatory
            return STATUS_INVALID_PARAMETER;
        }
        // try to create the key
        Status = ZwCreateKey(
            core::ptr::addr_of_mut!(hHandle),
            DesiredAccess,
            ObjectAttributes,
            0,
            core::ptr::null_mut(),
            CreateOptions,
            Disposition,
        );

        // key can be deleted
        CanDelete = (TRUE) as BOOL;
    } else if RegistryKeyType == DeviceRegistryKey
        || RegistryKeyType == DriverRegistryKey
        || RegistryKeyType == HwProfileRegistryKey
    {
        // check for HwProfileRegistryKey case
        if RegistryKeyType == HwProfileRegistryKey {
            // IoOpenDeviceRegistryKey used different constant
            RegistryKeyType = PLUGPLAY_REGKEY_CURRENT_HWPROFILE | PLUGPLAY_REGKEY_DEVICE;
        }

        // obtain the new device extension
        DeviceExt = (*(DeviceObject as PDEVICE_OBJECT)).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

        Status = IoOpenDeviceRegistryKey(
            (*DeviceExt).PhysicalDeviceObject,
            RegistryKeyType,
            DesiredAccess,
            core::ptr::addr_of_mut!(hHandle),
        );
    } else if RegistryKeyType == DeviceInterfaceRegistryKey {
        if SubDevice.is_null() {
            // invalid parameter
            return STATUS_INVALID_PARAMETER;
        }

        // look up our undocumented interface
        Status = (*(SubDevice as PUNKNOWN)).QueryInterface(
            &IID_ISubdevice,
            core::ptr::addr_of_mut!(Device) as *mut PVOID,
        );

        if !NT_SUCCESS!(Status) {
            DPRINT!("No ISubdevice interface\n");
            // invalid parameter
            return STATUS_INVALID_PARAMETER;
        }

        // get the subdevice descriptor
        Status = (*Device).GetDescriptor(core::ptr::addr_of_mut!(SubDeviceDescriptor));
        if !NT_SUCCESS!(Status) {
            DPRINT!("Failed to get subdevice descriptor %x\n", Status);
            (*(SubDevice as PUNKNOWN)).Release();
            return STATUS_UNSUCCESSFUL;
        }

        // is there an registered device interface
        if IsListEmpty(core::ptr::addr_of_mut!((*SubDeviceDescriptor).SymbolicLinkList)) != 0 {
            DPRINT!("No device interface registered\n");
            (*(SubDevice as PUNKNOWN)).Release();
            return STATUS_UNSUCCESSFUL;
        }

        // get the first symbolic link
        SymEntry = CONTAINING_RECORD!(
            (*SubDeviceDescriptor).SymbolicLinkList.Flink,
            SYMBOLICLINK_ENTRY,
            Entry,
        ) as PSYMBOLICLINK_ENTRY;

        // open device interface
        Status = IoOpenDeviceInterfaceRegistryKey(
            core::ptr::addr_of_mut!((*SymEntry).SymbolicLink),
            DesiredAccess,
            core::ptr::addr_of_mut!(hHandle),
        );

        // release subdevice interface
        (*(SubDevice as PUNKNOWN)).Release();
    }

    // check for success
    if !NT_SUCCESS!(Status) {
        DPRINT1!("PcNewRegistryKey failed with %lx\n", Status);
        return Status;
    }

    // allocate new registry key object
    RegistryKey = CRegistryKey__new_in_0(
        cxx_operator_new(
            core::mem::size_of::<CRegistryKey>(),
            NonPagedPool,
            TAG_PORTCLASS,
        ) as *mut CRegistryKey,
        OuterUnknown,
        hHandle,
        CanDelete,
    );
    if RegistryKey.is_null() {
        // not enough memory
        ZwClose(hHandle);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    // query for interface
    Status = (*RegistryKey).QueryInterface(
        &IID_IRegistryKey,
        OutRegistryKey as *mut PVOID,
    );

    if !NT_SUCCESS!(Status) {
        // out of memory
        CRegistryKey__delete(RegistryKey);
    }

    DPRINT!("PcNewRegistryKey result %p\n", *OutRegistryKey);
    return STATUS_SUCCESS;
}

impl CRegistryKey {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        DPRINT!("CRegistryKey::QueryInterface entered\n");
        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IRegistryKey)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PREGISTRYKEY) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT1!("CRegistryKey::QueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn QueryKey(&mut self, KeyInformationClass: KEY_INFORMATION_CLASS, KeyInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        return ZwQueryKey((*this_).m_hKey, KeyInformationClass, KeyInformation, Length, ResultLength);
    }
    pub unsafe fn EnumerateKey(&mut self, Index: ULONG, KeyInformationClass: KEY_INFORMATION_CLASS, KeyInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        return ZwEnumerateKey((*this_).m_hKey, Index, KeyInformationClass, KeyInformation, Length, ResultLength);
    }
    pub unsafe fn QueryValueKey(&mut self, ValueName: PUNICODE_STRING, KeyValueInformationClass: KEY_VALUE_INFORMATION_CLASS, KeyValueInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let Status: NTSTATUS;

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        Status = ZwQueryValueKey((*this_).m_hKey, ValueName, KeyValueInformationClass, KeyValueInformation, Length, ResultLength);
        DPRINT!("CRegistryKey::QueryValueKey entered %p value %wZ Status %x\n", this_, ValueName, Status);
        return Status;
    }
    pub unsafe fn EnumerateValueKey(&mut self, Index: ULONG, KeyValueInformationClass: KEY_VALUE_INFORMATION_CLASS, KeyValueInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        return ZwEnumerateValueKey((*this_).m_hKey, Index, KeyValueInformationClass, KeyValueInformation, Length, ResultLength);
    }
    pub unsafe fn SetValueKey(&mut self, ValueName: PUNICODE_STRING, Type: ULONG, Data: PVOID, DataSize: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("CRegistryKey::SetValueKey entered %S\n", (*ValueName).Buffer);
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        return ZwSetValueKey((*this_).m_hKey, ValueName, 0, Type, Data, DataSize);
    }
    pub unsafe fn QueryRegistryValues(&mut self, QueryTable: PRTL_QUERY_REGISTRY_TABLE, Context: PVOID) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        return RtlQueryRegistryValues(RTL_REGISTRY_HANDLE, (*this_).m_hKey as PCWSTR, QueryTable, Context, core::ptr::null_mut());
    }
    pub unsafe fn NewSubKey(&mut self, RegistrySubKey: *mut *mut IRegistryKey, OuterUnknown: PUNKNOWN, DesiredAccess: ACCESS_MASK, SubKeyName: PUNICODE_STRING, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Attributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Status: NTSTATUS;
        let mut hKey: HANDLE = core::ptr::null_mut();
        let mut RegistryKey: *mut CRegistryKey;

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        DPRINT!("CRegistryKey::NewSubKey entered %S\n", (*SubKeyName).Buffer);

        if (*this_).m_Deleted != 0 {
            return STATUS_INVALID_HANDLE;
        }

        // InitializeObjectAttributes(&Attributes, SubKeyName, a, this_->m_hKey, NULL) expanded inline
        Attributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
        Attributes.RootDirectory = (*this_).m_hKey;
        Attributes.Attributes = OBJ_INHERIT | OBJ_CASE_INSENSITIVE | OBJ_OPENIF | OBJ_KERNEL_HANDLE;
        Attributes.ObjectName = SubKeyName;
        Attributes.SecurityDescriptor = core::ptr::null_mut();
        Attributes.SecurityQualityOfService = core::ptr::null_mut();

        Status = ZwCreateKey(core::ptr::addr_of_mut!(hKey), DesiredAccess, core::ptr::addr_of_mut!(Attributes), 0, core::ptr::null_mut(), CreateOptions, Disposition);
        if !NT_SUCCESS!(Status) {
            DPRINT!("CRegistryKey::NewSubKey failed with %x\n", Status);
            return Status;
        }

        RegistryKey = CRegistryKey__new_in_0(cxx_operator_new(core::mem::size_of::<CRegistryKey>(), NonPagedPool, TAG_PORTCLASS) as *mut CRegistryKey, OuterUnknown, hKey, (TRUE) as BOOL);
        if RegistryKey.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        Status = (*RegistryKey).QueryInterface(&IID_IRegistryKey, RegistrySubKey as *mut PVOID);

        if !NT_SUCCESS!(Status) {
            CRegistryKey__delete(RegistryKey);
            return Status;
        }

        DPRINT!("CRegistryKey::NewSubKey RESULT %p\n", *RegistrySubKey);
        return STATUS_SUCCESS;
    }
    pub unsafe fn DeleteKey(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Deleted != 0 {
            // key already deleted
            return STATUS_INVALID_HANDLE;
        }

        if !((*this_).m_CanDelete != 0) {
            // only general keys can be deleted
            return STATUS_ACCESS_DENIED;
        }

        // delete key
        Status = ZwDeleteKey((*this_).m_hKey);
        if NT_SUCCESS!(Status) {
            (*this_).m_Deleted = (TRUE as i32);
            (*this_).m_hKey = core::ptr::null_mut();
        }
        return Status;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown, hKey: HANDLE, CanDelete: BOOL) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_hKey = hKey;
        (*this_).m_Deleted = (FALSE as i32);
        (*this_).m_CanDelete = CanDelete;
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if (*this_).m_Deleted == 0 {
            // close key only when has not been deleted yet
            ZwClose((*this_).m_hKey);
        }
    }
}
