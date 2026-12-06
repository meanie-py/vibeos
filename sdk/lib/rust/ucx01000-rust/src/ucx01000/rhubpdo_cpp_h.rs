use crate::ucx01000::clientxrb_cpp_h::UcxProcessSubmitUrb;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_21FB764A700C: [WCHAR; 76] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0026, 0x0056, 0x0049, 0x0044, 0x0025, 0x0053, 0x0026, 0x0050, 0x0049, 0x0044, 0x0025, 0x0053, 0x0026, 0x0052, 0x0045, 0x0056, 0x0025, 0x0053, 0x0023, 0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0026, 0x0056, 0x0049, 0x0044, 0x0025, 0x0053, 0x0026, 0x0050, 0x0049, 0x0044, 0x0025, 0x0053, 0x0023, 0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0023, 0x0000];
pub static CPP_COM_WSTR_2804B2F7210F: [WCHAR; 86] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0026, 0x0056, 0x0049, 0x0044, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0050, 0x0049, 0x0044, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0052, 0x0045, 0x0056, 0x0025, 0x0030, 0x0034, 0x0058, 0x0023, 0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0026, 0x0056, 0x0049, 0x0044, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0050, 0x0049, 0x0044, 0x0025, 0x0030, 0x0034, 0x0058, 0x0023, 0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0023, 0x0000];
pub static CPP_COM_WSTR_2B53B2675772: [WCHAR; 18] = [0x005C, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x005C, 0x0055, 0x0053, 0x0042, 0x0050, 0x0044, 0x004F, 0x002D, 0x0025, 0x0064, 0x0000];
pub static CPP_COM_WSTR_50C2535817D6: [WCHAR; 3] = [0x0030, 0x0000, 0x0000];
pub static CPP_COM_WSTR_856E63B43ED3: [WCHAR; 16] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0048, 0x0055, 0x0042, 0x0033, 0x0030, 0x0000, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVICE_CAPABILITIES, DEVPROPKEY, DEVPROPTYPE, _KWAIT_REASON_Executive, GUID, IoSetCompletionRoutineEx, KeWaitForSingleObject, PDEVICE_OBJECT, PIO_COMPLETION_ROUTINE, PIO_STACK_LOCATION, PIRP, PNP_BUS_INFORMATION, PUNICODE_STRING, PWCH, RtlInitUnicodeString};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static UCX_ROOT_HUB_PDO_SDDL_BUF: [u16; 58] = [
    b'D' as u16, b':' as u16, b'P' as u16, b'(' as u16, b'A' as u16, b';' as u16, b';' as u16,
    b'G' as u16, b'A' as u16, b';' as u16, b';' as u16, b';' as u16, b'S' as u16, b'Y' as u16,
    b')' as u16, b'(' as u16, b'A' as u16, b';' as u16, b';' as u16, b'G' as u16, b'R' as u16,
    b'G' as u16, b'W' as u16, b'G' as u16, b'X' as u16, b';' as u16, b';' as u16, b';' as u16,
    b'B' as u16, b'A' as u16, b')' as u16, b'(' as u16, b'A' as u16, b';' as u16, b';' as u16,
    b'G' as u16, b'R' as u16, b'G' as u16, b'W' as u16, b';' as u16, b';' as u16, b';' as u16,
    b'W' as u16, b'D' as u16, b')' as u16, b'(' as u16, b'A' as u16, b';' as u16, b';' as u16,
    b'G' as u16, b'R' as u16, b';' as u16, b';' as u16, b';' as u16, b'R' as u16, b'C' as u16,
    b')' as u16, 0u16,
];

// DECLARE_GLOBAL_CONST_UNICODE_STRING: Length = sizeof(str) - sizeof(WCHAR) = 57 * 2,
// MaximumLength = sizeof(str) = 58 * 2
pub static mut UcxRootHubPdoSddl: _UNICODE_STRING = _UNICODE_STRING {
    Length: 114,
    MaximumLength: 116,
    Buffer: UCX_ROOT_HUB_PDO_SDDL_BUF.as_ptr() as *mut u16,
};

// UCX_HWID_FULL_CHARS / UCX_HWID_SHORT_CHARS / UCX_HWID_PLAIN_CHARS are defined elsewhere in the crate.
pub static UcxHardwareIdSeparators: [SIZE_T; 3] = [
    (UCX_HWID_FULL_CHARS - 1) as _,
    (UCX_HWID_FULL_CHARS + UCX_HWID_SHORT_CHARS - 1) as _,
    (UCX_HWID_FULL_CHARS + UCX_HWID_SHORT_CHARS + UCX_HWID_PLAIN_CHARS - 1) as _,
];

pub static UcxPciKeySerialNumber: DEVPROPKEY = DEVPROPKEY {
    fmtid: DEVPROPGUID {
        Data1: 0x3ab22e31,
        Data2: 0x8264,
        Data3: 0x4b4e,
        Data4: [0x9a, 0xf5, 0xa8, 0xd2, 0xd8, 0xe3, 0x3e, 0x62],
    },
    pid: 40,
};

pub static UcxPciKeyUsb4PortAttributes: DEVPROPKEY = DEVPROPKEY {
    fmtid: DEVPROPGUID {
        Data1: 0x3ab22e31,
        Data2: 0x8264,
        Data3: 0x4b4e,
        Data4: [0x9a, 0xf5, 0xa8, 0xd2, 0xd8, 0xe3, 0x3e, 0x62],
    },
    pid: 42,
};

pub static UcxPciKeyParentSerialNumber: DEVPROPKEY = DEVPROPKEY {
    fmtid: DEVPROPGUID {
        Data1: 0x3ab22e31,
        Data2: 0x8264,
        Data3: 0x4b4e,
        Data4: [0x9a, 0xf5, 0xa8, 0xd2, 0xd8, 0xe3, 0x3e, 0x62],
    },
    pid: 45,
};


#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxBuildRootHubHardwareIds(Config: *const UCX_CONTROLLER_CONFIG, Buffer: PWCHAR, BufferChars: SIZE_T, Ids: PUNICODE_STRING) {
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*Config).PciDeviceInfo);
    let Acpi: *const UCX_CONTROLLER_ACPI_INFORMATION = core::ptr::addr_of!((*Config).AcpiDeviceInfo);
    let mut Index: ULONG;

    if (*Config).ParentBusType != UcxControllerParentBusTypePci &&
        (*Config).ParentBusType != UcxControllerParentBusTypeAcpi
    {
        (*Ids).Buffer = UcxRootHubDeviceIdText.as_ptr() as PWCH;
        (*Ids).Length = (core::mem::size_of_val(&UcxRootHubDeviceIdText) - core::mem::size_of::<WCHAR>()) as USHORT;
        (*Ids).MaximumLength = core::mem::size_of_val(&UcxRootHubDeviceIdText) as USHORT;
        return;
    }

    RtlInitEmptyUnicodeString(Ids, Buffer, (BufferChars * (core::mem::size_of::<WCHAR>()) as SIZE_T) as USHORT);

    /* A truncated result is used as is */
    if (*Config).ParentBusType == UcxControllerParentBusTypePci {
        RtlUnicodeStringPrintf!(Ids,
                               CPP_COM_WSTR_2804B2F7210F.as_ptr(),
                               (*Pci).VendorId, (*Pci).DeviceId, (*Pci).RevisionId as core::ffi::c_uint,
                               (*Pci).VendorId, (*Pci).DeviceId);
    } else {
        RtlUnicodeStringPrintf!(Ids,
                               CPP_COM_WSTR_21FB764A700C.as_ptr(),
                               (*Acpi).VendorId.as_ptr(), (*Acpi).DeviceId.as_ptr(), (*Acpi).RevisionId.as_ptr(),
                               (*Acpi).VendorId.as_ptr(), (*Acpi).DeviceId.as_ptr());
    }

    Index = 0;
    while Index < RTL_NUMBER_OF!(UcxHardwareIdSeparators) {
        *Buffer.add(UcxHardwareIdSeparators[Index as usize] as usize) = UNICODE_NULL;
        Index += 1;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxBuildRootHubHardwareIds(Config: *const UCX_CONTROLLER_CONFIG, Buffer: PWCHAR, BufferChars: SIZE_T, Ids: PUNICODE_STRING) {
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*Config).PciDeviceInfo);
    let Acpi: *const UCX_CONTROLLER_ACPI_INFORMATION = core::ptr::addr_of!((*Config).AcpiDeviceInfo);
    let mut Index: ULONG;

    if (*Config).ParentBusType != UcxControllerParentBusTypePci &&
        (*Config).ParentBusType != UcxControllerParentBusTypeAcpi
    {
        (*Ids).Buffer = UcxRootHubDeviceIdText.as_ptr() as PWCH;
        (*Ids).Length = (core::mem::size_of_val(&UcxRootHubDeviceIdText) - core::mem::size_of::<WCHAR>()) as USHORT;
        (*Ids).MaximumLength = core::mem::size_of_val(&UcxRootHubDeviceIdText) as USHORT;
        return;
    }

    RtlInitEmptyUnicodeString(Ids, Buffer, (BufferChars * (core::mem::size_of::<WCHAR>()) as SIZE_T) as USHORT);

    /* A truncated result is used as is */
    if (*Config).ParentBusType == UcxControllerParentBusTypePci {
        RtlUnicodeStringPrintf!(Ids,
                               CPP_COM_WSTR_2804B2F7210F.as_ptr(),
                               (*Pci).VendorId, (*Pci).DeviceId, (*Pci).RevisionId as core::ffi::c_uint,
                               (*Pci).VendorId, (*Pci).DeviceId);
    } else {
        RtlUnicodeStringPrintf!(Ids,
                               CPP_COM_WSTR_21FB764A700C.as_ptr(),
                               (*Acpi).VendorId.as_ptr(), (*Acpi).DeviceId.as_ptr(), (*Acpi).RevisionId.as_ptr(),
                               (*Acpi).VendorId.as_ptr(), (*Acpi).DeviceId.as_ptr());
    }

    Index = 0;
    while Index < RTL_NUMBER_OF!(UcxHardwareIdSeparators) {
        *Buffer.add(UcxHardwareIdSeparators[Index as usize] as usize) = UNICODE_NULL;
        Index += 1;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxRootHubCopyPciProperties(Controller: WDFDEVICE, Pdo: WDFDEVICE) {
    let mut Property: WDF_DEVICE_PROPERTY_DATA = core::mem::zeroed();
    let mut Attributes: WDFMEMORY = core::ptr::null_mut();
    let mut AttributesData: PVOID = core::ptr::null_mut();
    let mut AttributesSize: usize = 0 as usize;
    let mut AttributesType: DEVPROPTYPE = DEVPROP_TYPE_UINT32 as DEVPROPTYPE;
    let mut SerialType: DEVPROPTYPE = DEVPROP_TYPE_EMPTY as DEVPROPTYPE;
    let mut Serial: ULONG64 = 0 as ULONG64;
    let mut Required: ULONG = 0 as ULONG;
    let mut Found: BOOLEAN;
    let mut Status: NTSTATUS;

    WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeySerialNumber)).cast());
    Status = WdfDeviceQueryPropertyEx(
        Controller,
        core::ptr::addr_of_mut!(Property),
        core::mem::size_of::<ULONG64>() as ULONG,
        (core::ptr::addr_of_mut!(Serial)).cast(),
        core::ptr::addr_of_mut!(Required),
        core::ptr::addr_of_mut!(SerialType),
    );
    if !NT_SUCCESS!(Status) {
        WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeyParentSerialNumber)).cast());
        Status = WdfDeviceQueryPropertyEx(
            Controller,
            core::ptr::addr_of_mut!(Property),
            core::mem::size_of::<ULONG64>() as ULONG,
            (core::ptr::addr_of_mut!(Serial)).cast(),
            core::ptr::addr_of_mut!(Required),
            core::ptr::addr_of_mut!(SerialType),
        );
    }

    Found = NT_SUCCESS!(Status) as BOOLEAN;
    if Found != 0 {
        WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeyUsb4PortAttributes)).cast());
        Status = WdfDeviceAllocAndQueryPropertyEx(
            Controller,
            core::ptr::addr_of_mut!(Property),
            PagedPool,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!(AttributesType),
        );
        if NT_SUCCESS!(Status) {
            AttributesData = WdfMemoryGetBuffer(Attributes, core::ptr::addr_of_mut!(AttributesSize));
        } else {
            /* QUIRK: the serial number is dropped as well */
            DPRINT1!("Controller %p USB4 port attributes query failed 0x%lx\n", Controller, Status);
            Attributes = core::ptr::null_mut();
            Found = FALSE as BOOLEAN;
        }
    }

    WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeyUsb4PortAttributes)).cast());
    Status = WdfDeviceAssignProperty(
        Pdo,
        core::ptr::addr_of_mut!(Property),
        AttributesType,
        AttributesSize as ULONG,
        AttributesData,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Root hub PDO %p USB4 port attributes assign failed 0x%lx\n", Pdo, Status);
    } else {
        /* QUIRK: a parent serial number is published under the serial number key */
        WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeySerialNumber)).cast());
        Status = WdfDeviceAssignProperty(
            Pdo,
            core::ptr::addr_of_mut!(Property),
            SerialType,
            if Found != 0 { core::mem::size_of::<ULONG64>() as ULONG } else { 0 as ULONG },
            if Found != 0 { core::ptr::addr_of_mut!(Serial) as PVOID } else { core::ptr::null_mut() },
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO %p serial number assign failed 0x%lx\n", Pdo, Status);
        }
    }

    if !Attributes.is_null() {
        WdfObjectDelete((Attributes).cast());
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxRootHubCopyPciProperties(Controller: WDFDEVICE, Pdo: WDFDEVICE) {
    let mut Property: WDF_DEVICE_PROPERTY_DATA = core::mem::zeroed();
    let mut Attributes: WDFMEMORY = core::ptr::null_mut();
    let mut AttributesData: PVOID = core::ptr::null_mut();
    let mut AttributesSize: usize = 0 as usize;
    let mut AttributesType: DEVPROPTYPE = DEVPROP_TYPE_UINT32 as DEVPROPTYPE;
    let mut SerialType: DEVPROPTYPE = DEVPROP_TYPE_EMPTY as DEVPROPTYPE;
    let mut Serial: ULONG64 = 0 as ULONG64;
    let mut Required: ULONG = 0 as ULONG;
    let mut Found: BOOLEAN;
    let mut Status: NTSTATUS;

    WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeySerialNumber)).cast());
    Status = WdfDeviceQueryPropertyEx(
        Controller,
        core::ptr::addr_of_mut!(Property),
        core::mem::size_of::<ULONG64>() as ULONG,
        (core::ptr::addr_of_mut!(Serial)).cast(),
        core::ptr::addr_of_mut!(Required),
        core::ptr::addr_of_mut!(SerialType),
    );
    if !NT_SUCCESS!(Status) {
        WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeyParentSerialNumber)).cast());
        Status = WdfDeviceQueryPropertyEx(
            Controller,
            core::ptr::addr_of_mut!(Property),
            core::mem::size_of::<ULONG64>() as ULONG,
            (core::ptr::addr_of_mut!(Serial)).cast(),
            core::ptr::addr_of_mut!(Required),
            core::ptr::addr_of_mut!(SerialType),
        );
    }

    Found = NT_SUCCESS!(Status) as BOOLEAN;
    if Found != 0 {
        WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeyUsb4PortAttributes)).cast());
        Status = WdfDeviceAllocAndQueryPropertyEx(
            Controller,
            core::ptr::addr_of_mut!(Property),
            PagedPool,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!(AttributesType),
        );
        if NT_SUCCESS!(Status) {
            AttributesData = WdfMemoryGetBuffer(Attributes, core::ptr::addr_of_mut!(AttributesSize));
        } else {
            /* QUIRK: the serial number is dropped as well */
            DPRINT1!("Controller %p USB4 port attributes query failed 0x%lx\n", Controller, Status);
            Attributes = core::ptr::null_mut();
            Found = FALSE as BOOLEAN;
        }
    }

    WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeyUsb4PortAttributes)).cast());
    Status = WdfDeviceAssignProperty(
        Pdo,
        core::ptr::addr_of_mut!(Property),
        AttributesType,
        AttributesSize as ULONG,
        AttributesData,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Root hub PDO %p USB4 port attributes assign failed 0x%lx\n", Pdo, Status);
    } else {
        /* QUIRK: a parent serial number is published under the serial number key */
        WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), (core::ptr::addr_of!(UcxPciKeySerialNumber)).cast());
        Status = WdfDeviceAssignProperty(
            Pdo,
            core::ptr::addr_of_mut!(Property),
            SerialType,
            if Found != 0 { core::mem::size_of::<ULONG64>() as ULONG } else { 0 as ULONG },
            if Found != 0 { core::ptr::addr_of_mut!(Serial) as PVOID } else { core::ptr::null_mut() },
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO %p serial number assign failed 0x%lx\n", Pdo, Status);
        }
    }

    if !Attributes.is_null() {
        WdfObjectDelete((Attributes).cast());
    }
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubPrepareHardware(Device: WDFDEVICE, ResourcesRaw: WDFCMRESLIST, ResourcesTranslated: WDFCMRESLIST) -> NTSTATUS {
    let mut Context: *mut UcxRootHubPdoContext = UcxGetRootHubPdoContext(Device);
    let mut RootHub: *mut UcxRootHub = (*Context).RootHub;
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Name: WDFSTRING = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(ResourcesRaw);
    UNREFERENCED_PARAMETER!(ResourcesTranslated);

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = (Device).cast();

    Status = WdfStringCreate(core::ptr::null_mut(), core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!(Name));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Root hub PDO %p interface string create failed 0x%lx\n", Device, Status);
        return Status;
    }

    Status = WdfDeviceRetrieveDeviceInterfaceString(Device, core::ptr::addr_of!(GUID_DEVINTERFACE_USB_HUB) as _, core::ptr::null_mut(), Name);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Root hub PDO %p hub interface name query failed 0x%lx\n", Device, Status);
        WdfObjectDelete((Name).cast());
        return Status;
    }

    /* Controller errata are known by now */
    (*(*Context).Controller).m_ClearTtBufferOnAsyncCancel = (*(*Context).Controller).QueryClearTtBufferOnCancel();

    {
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*RootHub).m_PdoInfoLock));

        (*RootHub).m_PdoStarted = TRUE;
        (*RootHub).m_SymbolicName = Name;
    }

    UcxRootHubCopyPciProperties((*(*Context).Controller).m_Fdo, Device);

    /* Unknown until the first S IRP, as USBPORT reports it */
    (*RootHub).m_LastSystemSleepState = PowerSystemUnspecified;
    DPRINT!("Root hub PDO %p prepared\n", Device);
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubReleaseHardware(Device: WDFDEVICE, ResourcesTranslated: WDFCMRESLIST) -> NTSTATUS {
    let mut RootHub: *mut UcxRootHub = (*UcxGetRootHubPdoContext(Device)).RootHub;
    let mut Name: WDFSTRING;

    UNREFERENCED_PARAMETER!(ResourcesTranslated);

    {
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*RootHub).m_PdoInfoLock));

        (*RootHub).m_PdoStarted = FALSE;
        Name = (*RootHub).m_SymbolicName;
        (*RootHub).m_SymbolicName = core::ptr::null_mut();
    }

    if Name != core::ptr::null_mut() {
        WdfObjectDelete((Name).cast());
    }

    DPRINT!("Root hub PDO %p released\n", Device);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubD0Entry(
    Device: WDFDEVICE,
    PreviousState: WDF_POWER_DEVICE_STATE,
) -> NTSTATUS {
    let Context: *mut UcxRootHubPdoContext = UcxGetRootHubPdoContext(Device);
    let State: *mut UcxInterruptQueueState = (*(*Context).RootHub).m_InterruptState;

    UNREFERENCED_PARAMETER!(PreviousState);

    DPRINT!(
        b"Root hub PDO %p D0 entry, previous WDF state %d\n\0".as_ptr() as *const i8,
        Device,
        PreviousState,
    );

    {
        let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*State).PortChangeLock));

        (*State).IndicateWakeEnabled = FALSE;
    }

    /* A port change may still be inside WdfDeviceIndicateWakeStatus */
    KeWaitForSingleObject(
        core::ptr::addr_of_mut!((*State).NoIndicateWakeInProgress) as *mut _,
        _KWAIT_REASON_Executive,
        (0i32) as KPROCESSOR_MODE,
        FALSE,
        core::ptr::null_mut(),
    );

    (*(*Context).Controller).PostResetEvent(CrEvent_RootHubPoweredUp);
    (*(*Context).Controller).m_RootHubInD0 = TRUE;

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubD0Exit(Device: WDFDEVICE, TargetState: WDF_POWER_DEVICE_STATE) -> NTSTATUS {
    let Context: *mut UcxRootHubPdoContext = UcxGetRootHubPdoContext(Device);
    let Controller: *mut UcxController = (*Context).Controller;
    let RootHub: *mut UcxRootHub = (*Context).RootHub;
    let State: *mut UcxInterruptQueueState = (*RootHub).m_InterruptState;
    let mut WakeNow: BOOLEAN = FALSE;

    UNREFERENCED_PARAMETER!(TargetState);

    DPRINT!("Root hub PDO %p D0 exit, target WDF state %d\n", Device, TargetState);

    /* Waits out any reset recovery that still needs the root hub */
    (*Controller).PostResetEvent(CrEvent_RootHubPoweringDown);
    KeWaitForSingleObject(
        core::ptr::addr_of_mut!((*Controller).m_RootHubMayExitD0) as PVOID,
        _KWAIT_REASON_Executive,
        (0i32) as KPROCESSOR_MODE,
        FALSE,
        core::ptr::null_mut(),
    );
    (*Controller).m_RootHubInD0 = FALSE;

    {
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*State).PortChangeLock));

        /* The hub may have dropped its last transfer; make the next one reach the HCD */
        if (*State).LastTransferCanceled == 0 {
            (*State).PortChangeGeneration += 1;
        }

        /* S0 idle: changes from now on must wake the root hub */
        if (*RootHub).m_SystemPowerAction == PowerActionNone {
            (*State).IndicateWakeEnabled = TRUE;
            WakeNow = ((*State).PortChangeGeneration != (*State).PortChangeGenerationProcessed) as BOOLEAN;
        }
    }

    if WakeNow != 0 {
        WdfDeviceIndicateWakeStatus(Device, STATUS_SUCCESS);
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubEnableWakeAtBus(
    Device: WDFDEVICE,
    PowerState: SYSTEM_POWER_STATE,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(PowerState);

    if (((*(*UcxGetRootHubPdoContext(Device)).Controller).IsResetInProgress()) != 0) {
        DPRINT1!("Root hub PDO %p wake arm failed, controller reset in progress\n", Device);
        return STATUS_NO_SUCH_DEVICE;
    }

    DPRINT!("Root hub PDO %p wake armed\n", Device);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubDisableWakeAtBus(Device: WDFDEVICE) {
    UNREFERENCED_PARAMETER!(Device);
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubPdoIoDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: u32,
) {
    UNREFERENCED_PARAMETER!(Queue);
    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);
    DPRINT1!("Root hub PDO user IOCTL 0x%lx not supported\n", IoControlCode);
    WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxRouteHubIoctl(Controller: *mut UcxController, IoControlCode: ULONG, Setup: *mut UcxStackSetup) -> WDFQUEUE {
    (*Setup) = Skip;

    match IoControlCode {
        IOCTL_UCXHUB_ENDPOINTS_CONFIGURE | IOCTL_UCXHUB_DEVICE_ENABLE | IOCTL_UCXHUB_DEVICE_RESET | IOCTL_UCXHUB_ENDPOINT_RESET => {
            (*Setup) = DeviceMgmtCompletion;
            return (*Controller).m_DeviceMgmtQueue;
        }

        IOCTL_UCXHUB_DEVICE_ADDRESS | IOCTL_UCXHUB_DEVICE_UPDATE | IOCTL_UCXHUB_DEVICE_HUB_INFO | IOCTL_UCXHUB_DEVICE_DISABLE | IOCTL_UCXHUB_DEVICE_PURGE_IO | IOCTL_UCXHUB_DEVICE_START_IO | IOCTL_UCXHUB_DEFAULT_ENDPOINT_UPDATE | IOCTL_UCXHUB_DEVICE_ABORT_IO => {
            return (*Controller).m_DeviceMgmtQueue;
        }

        IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO => {
            return (*Controller).m_TreePurgeQueue;
        }

        IOCTL_UCXHUB_ADDRESS0_OWNERSHIP_ACQUIRE => {
            return (*Controller).m_Address0Queue;
        }

        /* The port info IOCTLs get the completion routine only so HCD failures print */
        IOCTL_UCXHUB_ROOTHUB_GET_INFO | IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO | IOCTL_UCXHUB_ROOTHUB_GET_30PORT_INFO => {
            (*Setup) = GetInfoCompletion;
            return (*Controller).m_DefaultQueue;
        }

        IOCTL_INTERNAL_USB_REGISTER_COMPOSITE_DEVICE | IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE | IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION | IOCTL_UCXHUB_QUERY_USB_CAPABILITY | IOCTL_UCXHUB_SET_FUNCTION_HANDLE_DATA | IOCTL_UCXHUB_GET_DUMP_DATA | IOCTL_UCXHUB_FREE_DUMP_DATA | IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS => {
            return (*Controller).m_DefaultQueue;
        }

        _ => {
            return core::ptr::null_mut();
        }
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxRouteHubIoctl(Controller: *mut UcxController, IoControlCode: ULONG, Setup: *mut UcxStackSetup) -> WDFQUEUE {
    (*Setup) = Skip;

    match IoControlCode {
        IOCTL_UCXHUB_ENDPOINTS_CONFIGURE | IOCTL_UCXHUB_DEVICE_ENABLE | IOCTL_UCXHUB_DEVICE_RESET | IOCTL_UCXHUB_ENDPOINT_RESET => {
            (*Setup) = DeviceMgmtCompletion;
            return (*Controller).m_DeviceMgmtQueue;
        }

        IOCTL_UCXHUB_DEVICE_ADDRESS | IOCTL_UCXHUB_DEVICE_UPDATE | IOCTL_UCXHUB_DEVICE_HUB_INFO | IOCTL_UCXHUB_DEVICE_DISABLE | IOCTL_UCXHUB_DEVICE_PURGE_IO | IOCTL_UCXHUB_DEVICE_START_IO | IOCTL_UCXHUB_DEFAULT_ENDPOINT_UPDATE | IOCTL_UCXHUB_DEVICE_ABORT_IO => {
            return (*Controller).m_DeviceMgmtQueue;
        }

        IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO => {
            return (*Controller).m_TreePurgeQueue;
        }

        IOCTL_UCXHUB_ADDRESS0_OWNERSHIP_ACQUIRE => {
            return (*Controller).m_Address0Queue;
        }

        /* The port info IOCTLs get the completion routine only so HCD failures print */
        IOCTL_UCXHUB_ROOTHUB_GET_INFO | IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO | IOCTL_UCXHUB_ROOTHUB_GET_30PORT_INFO => {
            (*Setup) = GetInfoCompletion;
            return (*Controller).m_DefaultQueue;
        }

        IOCTL_INTERNAL_USB_REGISTER_COMPOSITE_DEVICE | IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE | IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION | IOCTL_UCXHUB_QUERY_USB_CAPABILITY | IOCTL_UCXHUB_SET_FUNCTION_HANDLE_DATA | IOCTL_UCXHUB_GET_DUMP_DATA | IOCTL_UCXHUB_FREE_DUMP_DATA | IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS => {
            return (*Controller).m_DefaultQueue;
        }

        _ => {
            return core::ptr::null_mut();
        }
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxCompleteIrpWithStatus(Irp: PIRP, Status: NTSTATUS) -> NTSTATUS {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxCompleteIrpWithStatus(Irp: PIRP, Status: NTSTATUS) -> NTSTATUS {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxSetCompletionRoutine(Device: WDFDEVICE, Irp: PIRP, Routine: PIO_COMPLETION_ROUTINE, Context: PVOID) {
    let Status: NTSTATUS;
    Status = IoSetCompletionRoutineEx(WdfDeviceWdmGetDeviceObject(Device), Irp, Routine, Context, TRUE, TRUE, TRUE);
    if !NT_SUCCESS!(Status) {
        IoSetCompletionRoutine(Irp, Routine, Context, TRUE, TRUE, TRUE);
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxSetCompletionRoutine(Device: WDFDEVICE, Irp: PIRP, Routine: PIO_COMPLETION_ROUTINE, Context: PVOID) {
    let Status: NTSTATUS;
    Status = IoSetCompletionRoutineEx(WdfDeviceWdmGetDeviceObject(Device), Irp, Routine, Context, TRUE, TRUE, TRUE);
    if !NT_SUCCESS!(Status) {
        IoSetCompletionRoutine(Irp, Routine, Context, TRUE, TRUE, TRUE);
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxQueueAsyncPortReset(Controller: *mut UcxController, Irp: PIRP) -> NTSTATUS {
    if (*Controller).m_Config.EvtControllerReset.is_none() {
        DPRINT1!("Controller %p has no reset callback, failing async port reset\n", Controller);
        return UcxCompleteIrpWithStatus(Irp, STATUS_NOT_SUPPORTED);
    }

    if (*Controller).HasFailed() != 0 {
        DPRINT1!("Controller %p has failed, refusing async port reset\n", Controller);
        return UcxCompleteIrpWithStatus(Irp, STATUS_UNSUCCESSFUL);
    }

    DPRINT!("Controller %p async port reset requested by hub\n", Controller);

    IoMarkIrpPending(Irp);

    NT_ASSERT!((*(*Controller).m_RootHub).m_PendingAsyncReset.is_null());
    (*(*Controller).m_RootHub).m_PendingAsyncReset = Irp;

    (*Controller).PostResetEvent(CrEvent_HubRequestsReset);
    return STATUS_PENDING;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxQueueAsyncPortReset(Controller: *mut UcxController, Irp: PIRP) -> NTSTATUS {
    if (*Controller).m_Config.EvtControllerReset.is_none() {
        DPRINT1!("Controller %p has no reset callback, failing async port reset\n", Controller);
        return UcxCompleteIrpWithStatus(Irp, STATUS_NOT_SUPPORTED);
    }

    if (*Controller).HasFailed() != 0 {
        DPRINT1!("Controller %p has failed, refusing async port reset\n", Controller);
        return UcxCompleteIrpWithStatus(Irp, STATUS_UNSUCCESSFUL);
    }

    DPRINT!("Controller %p async port reset requested by hub\n", Controller);

    IoMarkIrpPending(Irp);

    NT_ASSERT!((*(*Controller).m_RootHub).m_PendingAsyncReset.is_null());
    (*(*Controller).m_RootHub).m_PendingAsyncReset = Irp;

    (*Controller).PostResetEvent(CrEvent_HubRequestsReset);
    return STATUS_PENDING;
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubPreprocessInternalIoctl(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Controller: *mut UcxController = (*UcxGetRootHubPdoContext(Device)).Controller;
    let Code: ULONG = (*IoGetCurrentIrpStackLocation(Irp)).Parameters.DeviceIoControl.IoControlCode;
    let mut Setup: UcxStackSetup = core::mem::zeroed();
    let Queue: WDFQUEUE;

    if Code == IOCTL_INTERNAL_USB_SUBMIT_URB {
        return UcxProcessSubmitUrb(Device, Irp);
    }

    if Code == IOCTL_UCXHUB_RESET_PORT_ASYNC {
        return UcxQueueAsyncPortReset(Controller, Irp);
    }

    Queue = UcxRouteHubIoctl(Controller, Code, core::ptr::addr_of_mut!(Setup));
    if Queue.is_null() {
        DPRINT1!("Root hub PDO internal IOCTL 0x%lx not supported, IRP %p\n", Code, Irp);
        return UcxCompleteIrpWithStatus(Irp, STATUS_NOT_SUPPORTED);
    }

    match Setup {
        DeviceMgmtCompletion => {
            IoCopyCurrentIrpStackLocationToNext(Irp);
            UcxSetCompletionRoutine(Device, Irp, Some(UcxDeviceMgmtCompletion), Device as PVOID);
        }

        GetInfoCompletion => {
            IoCopyCurrentIrpStackLocationToNext(Irp);
            UcxSetCompletionRoutine(Device, Irp, Some(UcxRootHubGetInfoCompletion), Device as PVOID);
        }

        _ => {
            IoSkipCurrentIrpStackLocation(Irp);
        }
    }

    return WdfDeviceWdmDispatchIrpToIoQueue(Device, Irp, Queue, WDF_DISPATCH_IRP_TO_IO_QUEUE_PREPROCESSED_IRP);
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubPreprocessQueryInterface(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Type: *const GUID = (*Stack).Parameters.QueryInterface.InterfaceType;

    if IsEqualGUID!(&(*Type), &(USB_BUS_INTERFACE_USBDI_GUID)) != false
        || IsEqualGUID!(&(*Type), &(GUID_UCXHUB_PARENT_INTERFACE)) != false
        || IsEqualGUID!(&(*Type), &(GUID_UCXHUB_STACK_INTERFACE)) != false
    {
        (*(*Stack).Parameters.QueryInterface.Interface).Size = (*Stack).Parameters.QueryInterface.Size;
        (*(*Stack).Parameters.QueryInterface.Interface).Version = (*Stack).Parameters.QueryInterface.Version;
    }

    IoSkipCurrentIrpStackLocation(Irp);
    return WdfDeviceWdmDispatchPreprocessedIrp(Device, Irp);
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubPreprocessSetPower(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let RootHub: *mut UcxRootHub = (*UcxGetRootHubPdoContext(Device)).RootHub;
    let mut Target: SYSTEM_POWER_STATE;

    if (*Stack).Parameters.Power.Type == SystemPowerState {
        // ntkrnl-sys is generated at an NTDDI whose IO_STACK_LOCATION has only the union's
        // ULONG arm (SystemContext); SYSTEM_POWER_STATE_CONTEXT overlays it, and its
        // TargetSystemState is bits 8..11 (potypes.h: Reserved1:8, TargetSystemState:4).
        Target = (((*Stack).Parameters.Power.__bindgen_anon_1.SystemContext >> 8) & 0xF) as SYSTEM_POWER_STATE;

        if Target != PowerSystemWorking {
            (*RootHub).m_LastSystemSleepState = Target;
            (*RootHub).m_SystemPowerAction = (*Stack).Parameters.Power.ShutdownType;
        } else {
            (*RootHub).m_SystemPowerAction = PowerActionNone;
        }
    }

    IoSkipCurrentIrpStackLocation(Irp);
    return WdfDeviceWdmDispatchPreprocessedIrp(Device, Irp);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxDeviceMgmtCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Payload: PVOID = (*Stack).Parameters.Others.Argument1;
    let mut Device: *mut UcxUsbDevice;

    UNREFERENCED_PARAMETER!(DeviceObject);
    UNREFERENCED_PARAMETER!(Context);

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    match (*Stack).Parameters.DeviceIoControl.IoControlCode {
        IOCTL_UCXHUB_ENDPOINTS_CONFIGURE => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PENDPOINTS_CONFIGURE)).Header.UsbDevice);
            return (*Device).OnHcdEndpointsConfigureDone(Irp, Payload as PENDPOINTS_CONFIGURE);
        }

        IOCTL_UCXHUB_DEVICE_ENABLE => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PUSBDEVICE_ENABLE)).Header.UsbDevice);
            return (*Device).OnHcdEnableDone(Irp, Payload as PUSBDEVICE_ENABLE);
        }

        IOCTL_UCXHUB_DEVICE_RESET => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PUSBDEVICE_RESET)).Header.UsbDevice);
            if (*Device).m_ResetFailedByControllerReset != 0 {
                (*Device).m_ResetFailedByControllerReset = FALSE;
                return STATUS_CONTINUE_COMPLETION;
            }
            return (*Device).OnHcdResetDone(Irp, Payload as PUSBDEVICE_RESET);
        }

        IOCTL_UCXHUB_ENDPOINT_RESET => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PENDPOINT_RESET)).Header.UsbDevice);
            if (*Device).m_EndpointResetFailedByControllerReset != 0 {
                (*Device).m_EndpointResetFailedByControllerReset = FALSE;
                return STATUS_CONTINUE_COMPLETION;
            }
            return (*UcxEndpoint::FromHandle((*(Payload as PENDPOINT_RESET)).Endpoint)).OnHcdResetDone(Irp);
        }

        _ => {
            return STATUS_CONTINUE_COMPLETION;
        }
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxDeviceMgmtCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Payload: PVOID = (*Stack).Parameters.Others.Argument1;
    let mut Device: *mut UcxUsbDevice;

    UNREFERENCED_PARAMETER!(DeviceObject);
    UNREFERENCED_PARAMETER!(Context);

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    match (*Stack).Parameters.DeviceIoControl.IoControlCode {
        IOCTL_UCXHUB_ENDPOINTS_CONFIGURE => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PENDPOINTS_CONFIGURE)).Header.UsbDevice);
            return (*Device).OnHcdEndpointsConfigureDone(Irp, Payload as PENDPOINTS_CONFIGURE);
        }

        IOCTL_UCXHUB_DEVICE_ENABLE => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PUSBDEVICE_ENABLE)).Header.UsbDevice);
            return (*Device).OnHcdEnableDone(Irp, Payload as PUSBDEVICE_ENABLE);
        }

        IOCTL_UCXHUB_DEVICE_RESET => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PUSBDEVICE_RESET)).Header.UsbDevice);
            if (*Device).m_ResetFailedByControllerReset != 0 {
                (*Device).m_ResetFailedByControllerReset = FALSE;
                return STATUS_CONTINUE_COMPLETION;
            }
            return (*Device).OnHcdResetDone(Irp, Payload as PUSBDEVICE_RESET);
        }

        IOCTL_UCXHUB_ENDPOINT_RESET => {
            Device = UcxUsbDevice::FromHandle((*(Payload as PENDPOINT_RESET)).Header.UsbDevice);
            if (*Device).m_EndpointResetFailedByControllerReset != 0 {
                (*Device).m_EndpointResetFailedByControllerReset = FALSE;
                return STATUS_CONTINUE_COMPLETION;
            }
            return (*UcxEndpoint::FromHandle((*(Payload as PENDPOINT_RESET)).Endpoint)).OnHcdResetDone(Irp);
        }

        _ => {
            return STATUS_CONTINUE_COMPLETION;
        }
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxRootHubGetInfoCompletion(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
    Context: *mut core::ffi::c_void,
) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Code: ULONG = (*Stack).Parameters.DeviceIoControl.IoControlCode;
    let mut Info: PUCXHUB_ROOTHUB_INFO;
    let mut RootHub: *mut UcxRootHub;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    if !NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!(
            "Root hub PDO %p IOCTL 0x%lx failed by HCD 0x%lx\n",
            Context,
            Code,
            (*Irp).IoStatus.__bindgen_anon_1.Status
        );
        return STATUS_CONTINUE_COMPLETION;
    }

    if Code != IOCTL_UCXHUB_ROOTHUB_GET_INFO {
        return STATUS_CONTINUE_COMPLETION;
    }

    Info = (*Stack).Parameters.Others.Argument1 as PUCXHUB_ROOTHUB_INFO;
    RootHub = (*UcxGetRootHubPdoContext(Context as WDFDEVICE)).RootHub;

    (*Info).Info.Size = core::mem::size_of::<UCXHUB_ROOTHUB_INFO>() as ULONG;
    (*RootHub).m_NumberOf20Ports = (*Info).Info.NumberOf20Ports;
    (*RootHub).m_NumberOf30Ports = (*Info).Info.NumberOf30Ports;

    DPRINT!(
        "Root hub %p has %lu USB 2 and %lu USB 3 ports\n",
        RootHub,
        (*Info).Info.NumberOf20Ports as ULONG,
        (*Info).Info.NumberOf30Ports as ULONG
    );

    return STATUS_CONTINUE_COMPLETION;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxRootHubGetInfoCompletion(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
    Context: *mut core::ffi::c_void,
) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Code: ULONG = (*Stack).Parameters.DeviceIoControl.IoControlCode;
    let mut Info: PUCXHUB_ROOTHUB_INFO;
    let mut RootHub: *mut UcxRootHub;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    if !NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!(
            "Root hub PDO %p IOCTL 0x%lx failed by HCD 0x%lx\n",
            Context,
            Code,
            (*Irp).IoStatus.__bindgen_anon_1.Status
        );
        return STATUS_CONTINUE_COMPLETION;
    }

    if Code != IOCTL_UCXHUB_ROOTHUB_GET_INFO {
        return STATUS_CONTINUE_COMPLETION;
    }

    Info = (*Stack).Parameters.Others.Argument1 as PUCXHUB_ROOTHUB_INFO;
    RootHub = (*UcxGetRootHubPdoContext(Context as WDFDEVICE)).RootHub;

    (*Info).Info.Size = core::mem::size_of::<UCXHUB_ROOTHUB_INFO>() as ULONG;
    (*RootHub).m_NumberOf20Ports = (*Info).Info.NumberOf20Ports;
    (*RootHub).m_NumberOf30Ports = (*Info).Info.NumberOf30Ports;

    DPRINT!(
        "Root hub %p has %lu USB 2 and %lu USB 3 ports\n",
        RootHub,
        (*Info).Info.NumberOf20Ports as ULONG,
        (*Info).Info.NumberOf30Ports as ULONG
    );

    return STATUS_CONTINUE_COMPLETION;
}

impl UcxRootHub {
    pub unsafe fn CreatePdo(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        // RTL_CONSTANT_STRING in a static: the macro measures at run time, so spelled out.
        // Both literals end in an explicit `\0` (MULTI_SZ), which Length keeps, as C does.
        static mut InstanceId: _UNICODE_STRING = _UNICODE_STRING {
            Length: ((CPP_COM_WSTR_50C2535817D6.len() - 1) * 2) as u16,
            MaximumLength: (CPP_COM_WSTR_50C2535817D6.len() * 2) as u16,
            Buffer: core::ptr::addr_of!(CPP_COM_WSTR_50C2535817D6) as *mut u16,
        };
        static mut DeviceId: _UNICODE_STRING = _UNICODE_STRING {
            Length: ((CPP_COM_WSTR_856E63B43ED3.len() - 1) * 2) as u16,
            MaximumLength: (CPP_COM_WSTR_856E63B43ED3.len() * 2) as u16,
            Buffer: core::ptr::addr_of!(CPP_COM_WSTR_856E63B43ED3) as *mut u16,
        };
        static mut PnpMinor: UCHAR = IRP_MN_QUERY_INTERFACE;
        static mut PowerMinor: UCHAR = IRP_MN_SET_POWER;
        let mut PnpPower: WDF_PNPPOWER_EVENT_CALLBACKS = core::mem::zeroed();
        let mut PdoCallbacks: WDF_PDO_EVENT_CALLBACKS = core::mem::zeroed();
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut QueueConfig: WDF_IO_QUEUE_CONFIG = core::mem::zeroed();
        let mut BusInfo: PNP_BUS_INFORMATION = core::mem::zeroed();
        let mut IdBuffer: [WCHAR; (UCX_HWID_BUFFER_CHARS as _)] = core::mem::zeroed();
        let mut NameBuffer: [WCHAR; 64] = core::mem::zeroed();
        let mut HardwareIds: _UNICODE_STRING = core::mem::zeroed();
        let mut Name: _UNICODE_STRING = core::mem::zeroed();
        let mut Init: PWDFDEVICE_INIT = core::ptr::null_mut();
        let mut PdoContext: *mut UcxRootHubPdoContext = core::ptr::null_mut();
        let mut Pdo: WDFDEVICE = core::ptr::null_mut();
        let mut Fdo: WDFDEVICE = (*(*this_).m_Controller).m_Fdo;
        let mut Index: ULONG = 0;
        let mut Status: NTSTATUS = 0;

        BusInfo.BusTypeGuid = GUID_BUS_TYPE_USB;
        BusInfo.LegacyBusType = PNPBus;
        BusInfo.BusNumber = 0;
        WdfDeviceSetBusInformationForChildren(Fdo, core::ptr::addr_of_mut!(BusInfo));

        Init = WdfPdoInitAllocate(Fdo);
        if Init.is_null() {
            DPRINT1!("Root hub PDO init allocation failed\n");
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        Status = WdfPdoInitAssignInstanceID(Init, addr_of!(InstanceId) as *mut _UNICODE_STRING);
        if NT_SUCCESS!(Status) {
            Status = WdfPdoInitAssignDeviceID(Init, addr_of!(DeviceId) as *mut _UNICODE_STRING);
        }
        if NT_SUCCESS!(Status) {
            UcxBuildRootHubHardwareIds(
                core::ptr::addr_of_mut!((*(*this_).m_Controller).m_Config),
                IdBuffer.as_mut_ptr(),
                (ARRAYSIZE!(IdBuffer)) as SIZE_T,
                core::ptr::addr_of_mut!(HardwareIds),
            );
            Status = WdfPdoInitAddHardwareID(Init, core::ptr::addr_of_mut!(HardwareIds));
        }

        if NT_SUCCESS!(Status) {
            /* The root hub's queues live on the controller FDO */
            WdfPdoInitAllowForwardingRequestToParent(Init);

            Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
                Init,
                Some(UcxEvtRootHubPreprocessInternalIoctl),
                (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8),
                core::ptr::null_mut(),
                0,
            );
        }
        if NT_SUCCESS!(Status) {
            Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
                Init,
                Some(UcxEvtRootHubPreprocessQueryInterface),
                (IRP_MJ_PNP as u8),
                core::ptr::addr_of_mut!(PnpMinor),
                1,
            );
        }
        if NT_SUCCESS!(Status) {
            Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
                Init,
                Some(UcxEvtRootHubPreprocessSetPower),
                (IRP_MJ_POWER as u8),
                core::ptr::addr_of_mut!(PowerMinor),
                1,
            );
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO ID or preprocess setup failed 0x%lx\n", Status);
            WdfDeviceInitFree(Init);
            return Status;
        }

        /* Every request reaching the HCD then carries the HCD's request context */
        WdfDeviceInitSetRequestAttributes(Init, core::ptr::addr_of_mut!((*this_).m_Config.WdfRequestAttributes));

        WDF_PNPPOWER_EVENT_CALLBACKS_INIT(core::ptr::addr_of_mut!(PnpPower));
        PnpPower.EvtDevicePrepareHardware = Some(UcxEvtRootHubPrepareHardware);
        PnpPower.EvtDeviceReleaseHardware = Some(UcxEvtRootHubReleaseHardware);
        PnpPower.EvtDeviceD0Entry = Some(UcxEvtRootHubD0Entry);
        PnpPower.EvtDeviceD0Exit = Some(UcxEvtRootHubD0Exit);
        WdfDeviceInitSetPnpPowerEventCallbacks(Init, core::ptr::addr_of_mut!(PnpPower));

        WDF_PDO_EVENT_CALLBACKS_INIT(core::ptr::addr_of_mut!(PdoCallbacks));
        PdoCallbacks.EvtDeviceEnableWakeAtBus = Some(UcxEvtRootHubEnableWakeAtBus);
        PdoCallbacks.EvtDeviceDisableWakeAtBus = Some(UcxEvtRootHubDisableWakeAtBus);
        WdfPdoInitSetEventCallbacks(Init, core::ptr::addr_of_mut!(PdoCallbacks));

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), UcxRootHubPdoContext);

        /* USBPDO-n is shared with the PDOs the hub creates; take the first free one */
        Index = 0;
        loop {
            Status = RtlStringCchPrintfW!(
                NameBuffer.as_mut_ptr(),
                ARRAYSIZE!(NameBuffer),
                CPP_COM_WSTR_2B53B2675772.as_ptr(),
                Index,
            );
            if !NT_SUCCESS!(Status) {
                break;
            }

            RtlInitUnicodeString(core::ptr::addr_of_mut!(Name), NameBuffer.as_mut_ptr());
            Status = WdfDeviceInitAssignName(Init, core::ptr::addr_of_mut!(Name));
            if !NT_SUCCESS!(Status) {
                break;
            }

            Status = WdfDeviceInitAssignSDDLString(Init, addr_of!(UcxRootHubPdoSddl) as *mut _UNICODE_STRING);
            if !NT_SUCCESS!(Status) {
                break;
            }

            Status = WdfDeviceCreate(
                core::ptr::addr_of_mut!(Init),
                core::ptr::addr_of_mut!(Attributes),
                core::ptr::addr_of_mut!(Pdo),
            );
            if Status != STATUS_OBJECT_NAME_COLLISION {
                break;
            }
            Index += 1;
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO create failed at USBPDO-%lu 0x%lx\n", Index, Status);
            if !Init.is_null() {
                WdfDeviceInitFree(Init);
            }
            return Status;
        }

        DPRINT!("Root hub PDO %p is %wZ\n", Pdo, core::ptr::addr_of_mut!(Name));

        /* User mode IOCTLs on the root hub PDO are not served */
        WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE(core::ptr::addr_of_mut!(QueueConfig), ((WdfIoQueueDispatchParallel) as i32) as u32);
        QueueConfig.EvtIoDeviceControl = Some(UcxEvtRootHubPdoIoDeviceControl);
        Status = WdfIoQueueCreate(
            Pdo,
            core::ptr::addr_of_mut!(QueueConfig),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO %p queue create failed 0x%lx\n", Pdo, Status);
            WdfObjectDelete((Pdo).cast());
            return Status;
        }

        WdfDeviceSetSpecialFileSupport(Pdo, WdfSpecialFilePaging, TRUE);
        WdfDeviceSetSpecialFileSupport(Pdo, WdfSpecialFileHibernation, TRUE);
        WdfDeviceSetSpecialFileSupport(Pdo, WdfSpecialFileDump, TRUE);
        WdfDeviceSetSpecialFileSupport(Pdo, WdfSpecialFileBoot, TRUE);

        WDF_DEVICE_PNP_CAPABILITIES_INIT(core::ptr::addr_of_mut!((*this_).m_PnpCaps));
        (*this_).m_PnpCaps.Removable = WdfFalse;
        (*this_).m_PnpCaps.Address = 0;
        (*this_).m_PnpCaps.UniqueID = WdfFalse;
        WdfDeviceSetPnpCapabilities(Pdo, core::ptr::addr_of_mut!((*this_).m_PnpCaps));

        (*this_).BuildPowerCapabilities();
        WdfDeviceSetPowerCapabilities(Pdo, core::ptr::addr_of_mut!((*this_).m_PowerCaps));

        PdoContext = UcxGetRootHubPdoContext(Pdo);
        (*PdoContext).RootHub = this_;
        (*PdoContext).Controller = (*this_).m_Controller;
        (*this_).m_SystemPowerAction = PowerActionNone;

        Status = WdfDeviceCreateDeviceInterface(
            Pdo,
            core::ptr::addr_of!(GUID_DEVINTERFACE_USB_HUB),
            core::ptr::null_mut(),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO %p hub interface create failed 0x%lx\n", Pdo, Status);
            WdfObjectDelete((Pdo).cast());
            return Status;
        }

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_PdoInfoLock));

            (*this_).m_Pdo = Pdo;
        }

        Status = WdfFdoAddStaticChild(Fdo, Pdo);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub PDO %p static child add failed 0x%lx\n", Pdo, Status);
            (*this_).m_Pdo = core::ptr::null_mut();
            WdfObjectDelete((Pdo).cast());
            return Status;
        }

        /* From here the PDO belongs to the FDO and is not deleted on failure */
        return (*this_).AddQueryInterfaces();
    }
    pub unsafe fn BuildPowerCapabilities(&mut self) {
        let this_: *mut Self = self;
        let Hc: *const DEVICE_CAPABILITIES = core::ptr::addr_of!((*(*this_).m_Controller).m_HcCaps);
        let mut FirstWake: SYSTEM_POWER_STATE;
        let mut State: ULONG;

        WDF_DEVICE_POWER_CAPABILITIES_INIT(core::ptr::addr_of_mut!((*this_).m_PowerCaps));
        (*this_).m_PowerCaps.DeviceD1 = WdfFalse;
        (*this_).m_PowerCaps.DeviceD2 = WdfTrue;
        (*this_).m_PowerCaps.WakeFromD0 = WdfTrue;
        (*this_).m_PowerCaps.WakeFromD1 = WdfFalse;
        (*this_).m_PowerCaps.WakeFromD2 = WdfTrue;
        (*this_).m_PowerCaps.WakeFromD3 = WdfFalse;
        (*this_).m_PowerCaps.DeviceWake = PowerDeviceD2;

        FirstWake = if (*Hc).SystemWake == PowerSystemUnspecified {
            PowerSystemWorking
        } else {
            (*Hc).SystemWake
        };
        (*this_).m_PowerCaps.SystemWake = FirstWake;

        State = PowerSystemSleeping1;
        while State <= PowerSystemHibernate {
            if State <= (*Hc).SystemWake as ULONG && (*Hc).DeviceState[State as usize] != PowerDeviceUnspecified {
                (*this_).m_PowerCaps.DeviceState[State as usize] = PowerDeviceD2;
                if FirstWake == PowerSystemShutdown {
                    (*this_).m_PowerCaps.SystemWake = State as SYSTEM_POWER_STATE;
                }
            } else {
                (*this_).m_PowerCaps.DeviceState[State as usize] = PowerDeviceD3;
            }
            State += 1;
        }

        /* Hybrid sleep: waking from S3 means waking from S4 too */
        if (*this_).m_PowerCaps.DeviceState[PowerSystemSleeping3 as usize] == PowerDeviceD2 &&
            (*this_).m_PowerCaps.DeviceState[PowerSystemHibernate as usize] != PowerDeviceD2
        {
            (*this_).m_PowerCaps.DeviceState[PowerSystemHibernate as usize] = PowerDeviceD2;
            (*this_).m_PowerCaps.SystemWake = PowerSystemHibernate;
        }
    }
}
