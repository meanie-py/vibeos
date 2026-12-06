// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_29D9694ACFE8: [WCHAR; 19] = [0x0049, 0x006F, 0x0054, 0x0072, 0x0079, 0x0051, 0x0075, 0x0065, 0x0075, 0x0065, 0x0057, 0x006F, 0x0072, 0x006B, 0x0049, 0x0074, 0x0065, 0x006D, 0x0000];
pub static CPP_COM_WSTR_3FA841C25339: [WCHAR; 60] = [0x005C, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072, 0x0079, 0x005C, 0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065, 0x005C, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0053, 0x0065, 0x0074, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x005C, 0x0075, 0x0073, 0x0062, 0x0066, 0x006C, 0x0061, 0x0067, 0x0073, 0x0000];
pub static CPP_COM_WSTR_81AAA66914E1: [WCHAR; 15] = [0x005C, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x005C, 0x0055, 0x0043, 0x0058, 0x0025, 0x006C, 0x0075, 0x0000];
pub static CPP_COM_WSTR_E85476F16BDD: [WCHAR; 39] = [0x0041, 0x006C, 0x006C, 0x006F, 0x0077, 0x0036, 0x0034, 0x004B, 0x004C, 0x006F, 0x0077, 0x004F, 0x0072, 0x0046, 0x0075, 0x006C, 0x006C, 0x0053, 0x0070, 0x0065, 0x0065, 0x0064, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066, 0x0065, 0x0072, 0x0073, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{LARGE_INTEGER, MmGetSystemRoutineAddress, PDRIVER_OBJECT, PUNICODE_STRING};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static UcxKernelOnlySddl_buffer: [WCHAR; 4] = [0x0044, 0x003A, 0x0050, 0x0000];

pub static mut UcxKernelOnlySddl: _UNICODE_STRING = _UNICODE_STRING {
    Length: 6,
    MaximumLength: 8,
    Buffer: &UcxKernelOnlySddl_buffer as *const [WCHAR; 4] as *const WCHAR as *mut WCHAR,
};
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxCreateControlDevice(Driver: WDFDRIVER) -> NTSTATUS {
    let mut DeviceInit: PWDFDEVICE_INIT;
    let mut Device: WDFDEVICE = core::ptr::null_mut();
    let mut Index: ULONG;
    let mut Status: NTSTATUS = STATUS_OBJECT_NAME_COLLISION;

    PAGED_CODE!();

    DeviceInit = WdfControlDeviceInitAllocate(Driver, core::ptr::addr_of!(UcxKernelOnlySddl) as *mut _UNICODE_STRING);
    if DeviceInit.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlInitEmptyUnicodeString(
        core::ptr::addr_of_mut!(UcxDriver.ControlDeviceName),
        core::ptr::addr_of_mut!(UcxDriver.ControlDeviceNameBuffer) as *mut u16,
        core::mem::size_of_val(&UcxDriver.ControlDeviceNameBuffer) as u16,
    );

    Index = 0;
    while Index < UCX_CONTROL_DEVICE_ATTEMPTS && Status == STATUS_OBJECT_NAME_COLLISION {
        Status = RtlUnicodeStringPrintf!(
            core::ptr::addr_of_mut!(UcxDriver.ControlDeviceName),
            CPP_COM_WSTR_81AAA66914E1.as_ptr(),
            Index,
        );
        if !NT_SUCCESS!(Status) {
            break;
        }

        Status = WdfDeviceInitAssignName(DeviceInit, core::ptr::addr_of_mut!(UcxDriver.ControlDeviceName));
        if !NT_SUCCESS!(Status) {
            break;
        }

        Status = WdfDeviceCreate(
            core::ptr::addr_of_mut!(DeviceInit),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Device),
        );

        Index += 1;
    }

    /* A successful create took the init block over */
    if !NT_SUCCESS!(Status) {
        if !DeviceInit.is_null() {
            WdfDeviceInitFree(DeviceInit);
        }
        return Status;
    }

    WdfControlFinishInitializing(Device);
    UcxDriver.ControlDevice = Device;

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxCreateControlDevice(Driver: WDFDRIVER) -> NTSTATUS {
    let mut DeviceInit: PWDFDEVICE_INIT;
    let mut Device: WDFDEVICE = core::ptr::null_mut();
    let mut Index: ULONG;
    let mut Status: NTSTATUS = STATUS_OBJECT_NAME_COLLISION;

    PAGED_CODE!();

    DeviceInit = WdfControlDeviceInitAllocate(Driver, core::ptr::addr_of!(UcxKernelOnlySddl) as *mut _UNICODE_STRING);
    if DeviceInit.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlInitEmptyUnicodeString(
        core::ptr::addr_of_mut!(UcxDriver.ControlDeviceName),
        core::ptr::addr_of_mut!(UcxDriver.ControlDeviceNameBuffer) as *mut u16,
        core::mem::size_of_val(&UcxDriver.ControlDeviceNameBuffer) as u16,
    );

    Index = 0;
    while Index < UCX_CONTROL_DEVICE_ATTEMPTS && Status == STATUS_OBJECT_NAME_COLLISION {
        Status = RtlUnicodeStringPrintf!(
            core::ptr::addr_of_mut!(UcxDriver.ControlDeviceName),
            CPP_COM_WSTR_81AAA66914E1.as_ptr(),
            Index,
        );
        if !NT_SUCCESS!(Status) {
            break;
        }

        Status = WdfDeviceInitAssignName(DeviceInit, core::ptr::addr_of_mut!(UcxDriver.ControlDeviceName));
        if !NT_SUCCESS!(Status) {
            break;
        }

        Status = WdfDeviceCreate(
            core::ptr::addr_of_mut!(DeviceInit),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Device),
        );

        Index += 1;
    }

    /* A successful create took the init block over */
    if !NT_SUCCESS!(Status) {
        if !DeviceInit.is_null() {
            WdfDeviceInitFree(DeviceInit);
        }
        return Status;
    }

    WdfControlFinishInitializing(Device);
    UcxDriver.ControlDevice = Device;

    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxReadUsbFlags() {
    let KeyName = DECLARE_CONST_UNICODE_STRING!(KeyName, CPP_COM_WSTR_3FA841C25339.as_ptr());
    let ValueName = DECLARE_CONST_UNICODE_STRING!(ValueName, CPP_COM_WSTR_E85476F16BDD.as_ptr());
    let mut Key: WDFKEY = core::mem::zeroed();
    let mut Value: ULONG = core::mem::zeroed();
    let mut Status: NTSTATUS = core::mem::zeroed();

    PAGED_CODE!();

    Status = WdfRegistryOpenKey(core::ptr::null_mut(), core::ptr::addr_of!(KeyName), KEY_READ, core::ptr::null_mut(), core::ptr::addr_of_mut!(Key));
    if !NT_SUCCESS!(Status) {
        if Status != STATUS_OBJECT_NAME_NOT_FOUND {
            DPRINT1!("Cannot open usbflags 0x%lx\n", Status);
        }
        return;
    }

    Status = WdfRegistryQueryULong(Key, core::ptr::addr_of!(ValueName), core::ptr::addr_of_mut!(Value));
    if NT_SUCCESS!(Status) {
        (*core::ptr::addr_of_mut!(UcxDriver)).Allow64KLowOrFullSpeedControl = (Value == 1) as _;
    } else if Status != STATUS_OBJECT_NAME_NOT_FOUND {
        DPRINT1!("Cannot read Allow64KLowOrFullSpeedControlTransfers 0x%lx\n", Status);
    }

    WdfRegistryClose(Key);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxReadUsbFlags() {
    let KeyName = DECLARE_CONST_UNICODE_STRING!(KeyName, CPP_COM_WSTR_3FA841C25339.as_ptr());
    let ValueName = DECLARE_CONST_UNICODE_STRING!(ValueName, CPP_COM_WSTR_E85476F16BDD.as_ptr());
    let mut Key: WDFKEY = core::mem::zeroed();
    let mut Value: ULONG = core::mem::zeroed();
    let mut Status: NTSTATUS = core::mem::zeroed();

    PAGED_CODE!();

    Status = WdfRegistryOpenKey(core::ptr::null_mut(), core::ptr::addr_of!(KeyName), KEY_READ, core::ptr::null_mut(), core::ptr::addr_of_mut!(Key));
    if !NT_SUCCESS!(Status) {
        if Status != STATUS_OBJECT_NAME_NOT_FOUND {
            DPRINT1!("Cannot open usbflags 0x%lx\n", Status);
        }
        return;
    }

    Status = WdfRegistryQueryULong(Key, core::ptr::addr_of!(ValueName), core::ptr::addr_of_mut!(Value));
    if NT_SUCCESS!(Status) {
        (*core::ptr::addr_of_mut!(UcxDriver)).Allow64KLowOrFullSpeedControl = (Value == 1) as _;
    } else if Status != STATUS_OBJECT_NAME_NOT_FOUND {
        DPRINT1!("Cannot read Allow64KLowOrFullSpeedControlTransfers 0x%lx\n", Status);
    }

    WdfRegistryClose(Key);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxEvtDriverUnload(Driver: WDFDRIVER) {
    UNREFERENCED_PARAMETER!(Driver);

    PAGED_CODE!();

    if !UcxDriver.ControlDevice.is_null() {
        WdfObjectDelete((UcxDriver.ControlDevice).cast());
        UcxDriver.ControlDevice = core::ptr::null_mut();
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxEvtDriverUnload(Driver: WDFDRIVER) {
    UNREFERENCED_PARAMETER!(Driver);

    PAGED_CODE!();

    if !UcxDriver.ControlDevice.is_null() {
        WdfObjectDelete((UcxDriver.ControlDevice).cast());
        UcxDriver.ControlDevice = core::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "system" fn DriverEntry(DriverObject: PDRIVER_OBJECT, RegistryPath: PUNICODE_STRING) -> NTSTATUS {
    let TryQueueName: _UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(TryQueueName, CPP_COM_WSTR_29D9694ACFE8.as_ptr());
    let mut Config: WDF_DRIVER_CONFIG = core::mem::zeroed();
    let mut Ticks: LARGE_INTEGER = core::mem::zeroed();
    let mut Status: NTSTATUS;

    KeQueryTickCount!(addr_of_mut!(Ticks) as *mut i64);
    UcxDriver.RandomSeed = Ticks.__bindgen_anon_1.LowPart;

    InitializeListHead(addr_of_mut!(UcxDriver.ControllerList));
    KeInitializeSpinLock(addr_of_mut!(UcxDriver.ControllerListLock));
    UcxDriver.ControllerCount = 0;

    WDF_DRIVER_CONFIG_INIT(addr_of_mut!(Config), None); // WDF_NO_EVENT_CALLBACK
    Config.DriverInitFlags |= 0x00000001; // WdfDriverInitNonPnpDriver
    Config.EvtDriverUnload = Some(UcxEvtDriverUnload);
    Config.DriverPoolTag = UCX_POOL_TAG;

    Status = WdfDriverCreate(DriverObject, RegistryPath, core::ptr::null_mut(), addr_of_mut!(Config), addr_of_mut!(UcxDriver.Driver));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("WdfDriverCreate failed 0x%lx\n", Status);
        return Status;
    }

    Status = UcxCreateControlDevice(UcxDriver.Driver);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Cannot create the control device 0x%lx\n", Status);
        return Status;
    }

    Status = WdfRegisterClassLibrary(addr_of_mut!(UcxClassLibraryInfo), RegistryPath, addr_of_mut!(UcxDriver.ControlDeviceName));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("WdfRegisterClassLibrary failed 0x%lx\n", Status);
        WdfObjectDelete((UcxDriver.ControlDevice).cast());
        UcxDriver.ControlDevice = core::ptr::null_mut();
        return Status;
    }

    UcxDriver.IoTryQueueWorkItem =
        core::mem::transmute::<*mut core::ffi::c_void, PFN_UCX_IO_TRY_QUEUE_WORKITEM>(
            MmGetSystemRoutineAddress(addr_of!(TryQueueName) as PUNICODE_STRING)
        );

    UcxReadUsbFlags();

    DPRINT!("UCX loaded, control device %wZ\n", addr_of_mut!(UcxDriver.ControlDeviceName));
    return STATUS_SUCCESS;
}
