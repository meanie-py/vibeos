// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_02F61D9BA2C9: [WCHAR; 13] = [0x0054, 0x0068, 0x0072, 0x006F, 0x0074, 0x0074, 0x006C, 0x0065, 0x004D, 0x0061, 0x0073, 0x006B, 0x0000];
pub static CPP_COM_WSTR_30AD7E3A58E1: [WCHAR; 4] = [0x0057, 0x0065, 0x0072, 0x0000];

use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(HubReportWork, HubGetReportWork) is a
// function-like macro. Its expansion defines the inline accessor
// `HubGetReportWork` (a fn, emitted by the function pass) and the
// `(*WDF_GET_CONTEXT_TYPE_INFO!(HubReportWork))` object. The initializer for that object is
// produced by the macro body, which is not visible in this fragment, so the
// value below is a placeholder that must be replaced with the real expansion.


unsafe extern "system" fn HubOpenThrottleKey(Device: WDFDEVICE, WerKey: *mut WDFKEY) -> NTSTATUS {
    let mut WerName: _UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_30AD7E3A58E1.as_ptr());
    let mut HardwareKey: WDFKEY = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    *WerKey = core::ptr::null_mut();

    Status = WdfDeviceOpenRegistryKey(
        Device,
        PLUGPLAY_REGKEY_DEVICE,
        KEY_CREATE_SUB_KEY,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(HardwareKey),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p hardware key open failed 0x%lx\n", Device, Status);
        return Status;
    }

    Status = WdfRegistryCreateKey(
        HardwareKey,
        core::ptr::addr_of_mut!(WerName),
        KEY_READ | KEY_WRITE,
        REG_OPTION_VOLATILE,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        WerKey,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p WER throttle key create failed 0x%lx\n", Device, Status);
    }

    WdfRegistryClose(HardwareKey);
    return Status;
}

unsafe extern "system" fn HubReadThrottleMask(Device: WDFDEVICE) -> ULONG {
    let MaskName = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_02F61D9BA2C9.as_ptr());
    let mut Key: WDFKEY = core::mem::zeroed();
    let mut Mask: ULONG = 0;
    let mut Status: NTSTATUS;

    if !NT_SUCCESS!(HubOpenThrottleKey(Device, core::ptr::addr_of_mut!(Key))) {
        return 0;
    }

    Status = WdfRegistryQueryULong(Key, core::ptr::addr_of!(MaskName) as _, core::ptr::addr_of_mut!(Mask));
    if !NT_SUCCESS!(Status) {
        if Status != STATUS_OBJECT_NAME_NOT_FOUND {
            DPRINT1!("Reading the WER throttle failed 0x%lx\n", Status);
        }
        Mask = 0;
    }

    WdfRegistryClose(Key);
    return Mask;
}
#[no_mangle]
pub unsafe extern "system" fn HubSubmitLiveDump(
    Device: WDFDEVICE,
    Code: u32,
    SubReason: u32,
) -> i32 {
    PAGED_CODE!();

    if (HubReadThrottleMask(Device) & (1 << (Code & 0x1F))) != 0 {
        DPRINT!("Hub %p live dump 0x%lx throttled\n", Device, Code);
        return STATUS_UNSUCCESSFUL;
    }

    DPRINT1!("USBHUB3 live dump 0x%lx, reason 0x%lx, not supported\n", Code, SubReason);

    return STATUS_NOT_SUPPORTED;
}

unsafe extern "system" fn HubReportCode(Type: HubReport) -> ULONG {
    match Type {
        HubReport_HubResetSucceeded => {
            return HUB_LIVEDUMP_HUB_RESET_OK;
        }
        HubReport_HubResetFailed => {
            return HUB_LIVEDUMP_HUB_RESET_FAILED;
        }
        HubReport_DeviceEnumerationFailed => {
            return HUB_LIVEDUMP_ENUMERATION_FAILED;
        }
        _ => {
            return 0;
        }
    }
}

unsafe extern "system" fn HubEvtReportWorkItem(WorkItem: WDFWORKITEM) {
    let Work: *mut HubReportWork = HubGetReportWork(WorkItem);

    HubCreateReport(WdfWorkItemGetParentObject(WorkItem) as WDFDEVICE, (*Work).Type, (*Work).SubReason);
    WdfObjectDelete((WorkItem).cast());
}
#[no_mangle]
pub unsafe extern "system" fn HubCreateReport(HubFdo: WDFDEVICE, Type: HubReport, SubReason: ULONG) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Config: WDF_WORKITEM_CONFIG = core::mem::zeroed();
    let mut WorkItem: WDFWORKITEM = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    if KeGetCurrentIrql() < (DISPATCH_LEVEL as u8) {
        return HubSubmitLiveDump(HubFdo, HubReportCode(Type), SubReason);
    }

    WDF_WORKITEM_CONFIG_INIT(core::ptr::addr_of_mut!(Config), Some(HubEvtReportWorkItem));
    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubReportWork);
    Attributes.ParentObject = (HubFdo).cast();

    Status = WdfWorkItemCreate(core::ptr::addr_of_mut!(Config), core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!(WorkItem));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p report work item create failed 0x%lx\n", HubFdo, Status);
        return Status;
    }

    (*HubGetReportWork(WorkItem)).Type = Type;
    (*HubGetReportWork(WorkItem)).SubReason = SubReason;
    WdfWorkItemEnqueue(WorkItem);

    return STATUS_SUCCESS;
}

impl HubReportWork {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
