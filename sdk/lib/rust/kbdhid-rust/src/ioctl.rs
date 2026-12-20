// ioctl.rs — KbdHid_InternalDeviceControl, KbdHid_DeviceControl.
// Translated from drivers/hid/kbdhid/kbdhid.c

use core::mem::size_of;
use ntkrnl_sys::base::{NTSTATUS, PVOID};
use ntkrnl_sys::ddk::{
    PDEVICE_OBJECT, PIRP,
    KEYBOARD_ATTRIBUTES, KEYBOARD_INDICATOR_PARAMETERS, KEYBOARD_TYPEMATIC_PARAMETERS,
};
use ntkrnl_sys::constants::{
    STATUS_BUFFER_TOO_SMALL, STATUS_INVALID_PARAMETER,
    STATUS_NOT_SUPPORTED, STATUS_SHARING_VIOLATION, IO_NO_INCREMENT,
};
use ntkrnl_sys::base::{STATUS_SUCCESS, STATUS_NOT_IMPLEMENTED};
use ntkrnl_sys::driver_ddk::{IoCompleteRequest, IoCallDriver, CONNECT_DATA};
use ntkrnl_sys::rtl::RtlCopyMemory;
use ntkrnl_sys::inline::tier1::{
    IoGetCurrentIrpStackLocation, IoGetNextIrpStackLocation,
    IoCopyCurrentIrpStackLocationToNext, IoSetCompletionRoutine, IoMarkIrpPending,
};
use ntkrnl_sys::ddk::{
    PMDL, PIO_COMPLETION_ROUTINE, IoAllocateMdl, IoFreeMdl, MmBuildMdlForNonPagedPool,
    ExAllocatePoolWithTag, ExFreePoolWithTag, _POOL_TYPE_NonPagedPool as NonPagedPool,
};
use ntkrnl_sys::base::{ULONG, STATUS_INSUFFICIENT_RESOURCES};
use ntkrnl_sys::rtl::RtlZeroMemory;
use ntkrnl_sys::constants::IRP_MJ_WRITE;
use hid_sys::USAGE;
use crate::glue::{
    KBDHID_TAG, KEYBOARD_KANA_LOCK_ON, HidP_SetUsages, HID_USAGE_PAGE_LED,
    HID_USAGE_LED_NUM_LOCK, HID_USAGE_LED_CAPS_LOCK, HID_USAGE_LED_SCROLL_LOCK, HID_USAGE_LED_KANA,
};
use crate::types::{
    PKBDHID_DEVICE_EXTENSION,
    LOCAL_KEYBOARD_INDICATOR_TRANSLATION, INDICATOR_LIST,
};
use crate::glue::{
    IOCTL_KEYBOARD_QUERY_ATTRIBUTES,
    IOCTL_INTERNAL_KEYBOARD_CONNECT,
    IOCTL_INTERNAL_KEYBOARD_DISCONNECT,
    IOCTL_INTERNAL_KEYBOARD_ENABLE,
    IOCTL_INTERNAL_KEYBOARD_DISABLE,
    IOCTL_KEYBOARD_QUERY_INDICATORS,
    IOCTL_KEYBOARD_QUERY_TYPEMATIC,
    IOCTL_KEYBOARD_SET_INDICATORS,
    IOCTL_KEYBOARD_SET_TYPEMATIC,
    IOCTL_KEYBOARD_QUERY_INDICATOR_TRANSLATION,
    KEYBOARD_CAPS_LOCK_ON, KEYBOARD_NUM_LOCK_ON, KEYBOARD_SCROLL_LOCK_ON,
};

// ============================================================================
// Static indicator translation table — file-scope global in kbdhid.c.
// "This structure starts with the same layout as KEYBOARD_INDICATOR_TRANSLATION"
// C: static LOCAL_KEYBOARD_INDICATOR_TRANSLATION IndicatorTranslation = { 3, {
//    {0x3A, KEYBOARD_CAPS_LOCK_ON}, {0x45, KEYBOARD_NUM_LOCK_ON},
//    {0x46, KEYBOARD_SCROLL_LOCK_ON}}};
// ============================================================================
static INDICATOR_TRANSLATION: LOCAL_KEYBOARD_INDICATOR_TRANSLATION =
    LOCAL_KEYBOARD_INDICATOR_TRANSLATION {
        NumberOfIndicatorKeys: 3,
        IndicatorList: [
            INDICATOR_LIST { MakeCode: 0x3A, IndicatorFlags: KEYBOARD_CAPS_LOCK_ON },
            INDICATOR_LIST { MakeCode: 0x45, IndicatorFlags: KEYBOARD_NUM_LOCK_ON },
            INDICATOR_LIST { MakeCode: 0x46, IndicatorFlags: KEYBOARD_SCROLL_LOCK_ON },
        ],
    };

/// KbdHid_InternalDeviceControl — IRP_MJ_INTERNAL_DEVICE_CONTROL dispatch.
#[no_mangle]
pub unsafe extern "system" fn KbdHid_InternalDeviceControl(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> NTSTATUS {
    /* get current stack location */
    let IoStack = IoGetCurrentIrpStackLocation(Irp);

    /* get device extension */
    let DeviceExtension = (*DeviceObject).DeviceExtension as PKBDHID_DEVICE_EXTENSION;

    let ioctl = (*IoStack).Parameters.DeviceIoControl.IoControlCode;

    if ioctl == IOCTL_KEYBOARD_QUERY_ATTRIBUTES {
        /* verify output buffer length */
        if (*IoStack).Parameters.DeviceIoControl.OutputBufferLength
            < size_of::<KEYBOARD_ATTRIBUTES>() as u32
        {
            /* invalid request */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_BUFFER_TOO_SMALL;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_BUFFER_TOO_SMALL;
        }

        /* get output buffer */
        let Attributes = (*Irp).AssociatedIrp.SystemBuffer as *mut KEYBOARD_ATTRIBUTES;

        /* copy attributes */
        RtlCopyMemory(
            Attributes as PVOID,
            &(*DeviceExtension).Attributes as *const _ as *const _,
            size_of::<KEYBOARD_ATTRIBUTES>(),
        );

        /* complete request */
        (*Irp).IoStatus.Information = size_of::<KEYBOARD_ATTRIBUTES>() as _;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_SUCCESS;
    }

    if ioctl == IOCTL_INTERNAL_KEYBOARD_CONNECT {
        /* verify input buffer length */
        if (*IoStack).Parameters.DeviceIoControl.InputBufferLength
            < size_of::<CONNECT_DATA>() as u32
        {
            /* invalid request */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_INVALID_PARAMETER;
        }

        /* is it already connected */
        if !(*DeviceExtension).ClassService.is_null() {
            /* already connected */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SHARING_VIOLATION;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_SHARING_VIOLATION;
        }

        /* get connect data */
        let Data = (*IoStack).Parameters.DeviceIoControl.Type3InputBuffer as *mut CONNECT_DATA;

        /* store connect details */
        (*DeviceExtension).ClassDeviceObject = (*Data).ClassDeviceObject;
        (*DeviceExtension).ClassService = (*Data).ClassService;

        ntkrnl_sys::driver_ddk::DbgPrint(
            b"[KBDHID] keyboard connected to class driver\n\0".as_ptr() as *const i8,
        );

        /* completed successfully */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_SUCCESS;
    }

    if ioctl == IOCTL_INTERNAL_KEYBOARD_DISCONNECT {
        /* not implemented */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_IMPLEMENTED;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_NOT_IMPLEMENTED;
    }

    if ioctl == IOCTL_INTERNAL_KEYBOARD_ENABLE {
        /* not supported */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_SUPPORTED;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_NOT_SUPPORTED;
    }

    if ioctl == IOCTL_INTERNAL_KEYBOARD_DISABLE {
        /* not supported */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_SUPPORTED;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_NOT_SUPPORTED;
    }

    if ioctl == IOCTL_KEYBOARD_QUERY_INDICATORS {
        if (*IoStack).Parameters.DeviceIoControl.OutputBufferLength
            < size_of::<KEYBOARD_INDICATOR_PARAMETERS>() as u32
        {
            /* buffer too small */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_BUFFER_TOO_SMALL;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_BUFFER_TOO_SMALL;
        }

        /* copy indicators */
        RtlCopyMemory(
            (*Irp).AssociatedIrp.SystemBuffer as PVOID,
            &(*DeviceExtension).KeyboardIndicator as *const _ as *const _,
            size_of::<KEYBOARD_INDICATOR_PARAMETERS>(),
        );

        /* complete request */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = size_of::<KEYBOARD_INDICATOR_PARAMETERS>() as _;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        // Upstream edf1e836da3: the request succeeded; the C used to return NOT_IMPLEMENTED.
        return STATUS_SUCCESS;
    }

    if ioctl == IOCTL_KEYBOARD_QUERY_TYPEMATIC {
        if (*IoStack).Parameters.DeviceIoControl.OutputBufferLength
            < size_of::<KEYBOARD_TYPEMATIC_PARAMETERS>() as u32
        {
            /* buffer too small */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_BUFFER_TOO_SMALL;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_BUFFER_TOO_SMALL;
        }

        /* copy indicators */
        RtlCopyMemory(
            (*Irp).AssociatedIrp.SystemBuffer as PVOID,
            &(*DeviceExtension).KeyboardTypematic as *const _ as *const _,
            size_of::<KEYBOARD_TYPEMATIC_PARAMETERS>(),
        );

        /* done */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = size_of::<KEYBOARD_TYPEMATIC_PARAMETERS>() as _;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_SUCCESS;
    }

    if ioctl == IOCTL_KEYBOARD_SET_INDICATORS {
        if (*IoStack).Parameters.DeviceIoControl.InputBufferLength
            < size_of::<KEYBOARD_INDICATOR_PARAMETERS>() as u32
        {
            /* invalid parameter */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_INVALID_PARAMETER;
        }

        return KbdHid_SetIndicators(
            DeviceExtension,
            (*Irp).AssociatedIrp.SystemBuffer as *mut KEYBOARD_INDICATOR_PARAMETERS,
            Irp,
        );
    }

    if ioctl == IOCTL_KEYBOARD_SET_TYPEMATIC {
        if (*IoStack).Parameters.DeviceIoControl.InputBufferLength
            < size_of::<KEYBOARD_TYPEMATIC_PARAMETERS>() as u32
        {
            /* invalid parameter */
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_INVALID_PARAMETER;
        }

        /* copy indicators */
        RtlCopyMemory(
            &mut (*DeviceExtension).KeyboardTypematic as *mut _ as PVOID,
            (*Irp).AssociatedIrp.SystemBuffer as *const _,
            size_of::<KEYBOARD_TYPEMATIC_PARAMETERS>(),
        );

        /* done */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_SUCCESS;
    }

    if ioctl == IOCTL_KEYBOARD_QUERY_INDICATOR_TRANSLATION {
        if (*IoStack).Parameters.DeviceIoControl.OutputBufferLength
            < size_of::<LOCAL_KEYBOARD_INDICATOR_TRANSLATION>() as u32
        {
            /* buffer too small */
            // NOTE: C faithfully returns STATUS_INVALID_PARAMETER here despite Status = TOO_SMALL
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_BUFFER_TOO_SMALL;
            (*Irp).IoStatus.Information = 0;
            IoCompleteRequest(Irp, IO_NO_INCREMENT);
            return STATUS_INVALID_PARAMETER;
        }

        /* copy translations */
        RtlCopyMemory(
            (*Irp).AssociatedIrp.SystemBuffer as PVOID,
            &INDICATOR_TRANSLATION as *const _ as *const _,
            size_of::<LOCAL_KEYBOARD_INDICATOR_TRANSLATION>(),
        );

        /* done */
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = size_of::<LOCAL_KEYBOARD_INDICATOR_TRANSLATION>() as _;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_SUCCESS;
    }

    /* unknown control code */
    /* unknown request not supported */
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_SUPPORTED;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, IO_NO_INCREMENT);
    STATUS_NOT_SUPPORTED
}

unsafe extern "system" fn KbdHid_SetIndicatorsCompletion(
    _DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
    Context: PVOID,
) -> NTSTATUS {
    let IoStack = IoGetCurrentIrpStackLocation(Irp);
    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    IoFreeMdl((*Irp).MdlAddress);
    (*Irp).MdlAddress = (*IoStack).Parameters.Others.Argument4 as PMDL;
    ExFreePoolWithTag(Context, KBDHID_TAG);
    STATUS_SUCCESS
}

/// IOCTL_KEYBOARD_SET_INDICATORS (upstream 8e9cbbc2a0e): remember the state and send it to
/// the keyboard as its LED output report, an IRP_MJ_WRITE down the HID stack on the caller's
/// IRP (its MDL swapped for the report's until completion). A keyboard with no output report
/// has no LEDs and the request just succeeds.
unsafe fn KbdHid_SetIndicators(
    DeviceExtension: PKBDHID_DEVICE_EXTENSION,
    Indicators: *mut KEYBOARD_INDICATOR_PARAMETERS,
    Irp: PIRP,
) -> NTSTATUS {
    let mut Usage: [USAGE; 4] = [0; 4];
    let mut UsageLength: ULONG = 0;

    RtlCopyMemory(
        &mut (*DeviceExtension).KeyboardIndicator as *mut _ as PVOID,
        Indicators as *const _,
        size_of::<KEYBOARD_INDICATOR_PARAMETERS>(),
    );

    let OutputLength = (*DeviceExtension).Capabilities.OutputReportByteLength as ULONG;
    if OutputLength == 0 {
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_SUCCESS;
    }

    let Report = ExAllocatePoolWithTag(NonPagedPool, OutputLength as _, KBDHID_TAG) as *mut i8;
    if Report.is_null() {
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INSUFFICIENT_RESOURCES;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_INSUFFICIENT_RESOURCES;
    }
    let ReportMDL = IoAllocateMdl(Report as PVOID, OutputLength, 0, 0, core::ptr::null_mut());
    if ReportMDL.is_null() {
        ExFreePoolWithTag(Report as PVOID, KBDHID_TAG);
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INSUFFICIENT_RESOURCES;
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        return STATUS_INSUFFICIENT_RESOURCES;
    }
    MmBuildMdlForNonPagedPool(ReportMDL);

    /* fill report */
    RtlZeroMemory(Report as PVOID, OutputLength as _);
    let LedFlags = (*Indicators).LedFlags;
    for (flag, usage) in [
        (KEYBOARD_SCROLL_LOCK_ON, HID_USAGE_LED_SCROLL_LOCK),
        (KEYBOARD_NUM_LOCK_ON, HID_USAGE_LED_NUM_LOCK),
        (KEYBOARD_CAPS_LOCK_ON, HID_USAGE_LED_CAPS_LOCK),
        (KEYBOARD_KANA_LOCK_ON, HID_USAGE_LED_KANA),
    ] {
        if LedFlags & flag != 0 {
            Usage[UsageLength as usize] = usage;
            UsageLength += 1;
        }
    }

    // The C ignores the status; HidP_SetUsages is a stub in our hidparse as in upstream's,
    // so today the report goes out zeroed (all LEDs off) until the parser implements it.
    HidP_SetUsages(
        hid_sys::HidP_Output as _,
        HID_USAGE_PAGE_LED,
        0,
        Usage.as_mut_ptr(),
        &mut UsageLength,
        (*DeviceExtension).PreparsedData,
        Report,
        OutputLength,
    );

    let mut IoStack = IoGetCurrentIrpStackLocation(Irp);
    (*IoStack).Parameters.Others.Argument4 = (*Irp).MdlAddress as PVOID;
    (*Irp).MdlAddress = ReportMDL;
    IoCopyCurrentIrpStackLocationToNext(Irp);

    IoStack = IoGetNextIrpStackLocation(Irp);
    (*IoStack).Parameters.Write.Length = OutputLength;
    (*IoStack).Parameters.Write.Key = 0;
    (*IoStack).Parameters.Write.ByteOffset.QuadPart = 0;
    (*IoStack).MajorFunction = IRP_MJ_WRITE as u8;

    type CompletionFn = unsafe extern "system" fn(PDEVICE_OBJECT, PIRP, PVOID) -> NTSTATUS;
    IoSetCompletionRoutine(
        Irp,
        core::mem::transmute::<CompletionFn, PIO_COMPLETION_ROUTINE>(KbdHid_SetIndicatorsCompletion),
        Report as PVOID,
        1,
        1,
        1,
    );

    IoCallDriver((*DeviceExtension).NextDeviceObject, Irp)
}

/// KbdHid_DeviceControl — IRP_MJ_DEVICE_CONTROL: pass through to lower driver.
#[no_mangle]
pub unsafe extern "system" fn KbdHid_DeviceControl(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> NTSTATUS {
    /* get device extension */
    let DeviceExtension = (*DeviceObject).DeviceExtension as PKBDHID_DEVICE_EXTENSION;

    // SAFETY: ordinary controls pass through without local completion.
    ntkrnl_sys::forward::with_lower(
        (*DeviceExtension).NextDeviceObject,
        Irp,
        |request| request.pass(),
    )
}
