use crate::usbhub3::hubregistry_cpp_h::HubQueryUxdDeviceValue;
use crate::usbhub3::hubregistry_cpp_h::HubSaveUxdState;
use crate::usbhub3::hubsm_cpp_h::M;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_092E0689FD28: [WCHAR; 16] = [0x005F, 0x004E, 0x004F, 0x004E, 0x005F, 0x0046, 0x0055, 0x004E, 0x0043, 0x0054, 0x0049, 0x004F, 0x004E, 0x0041, 0x004C, 0x0000];
pub static CPP_COM_WSTR_0C24D9180CFF: [WCHAR; 52] = [0x007B, 0x0025, 0x0030, 0x0038, 0x006C, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x007D, 0x0000];
pub static CPP_COM_WSTR_274434D79A1A: [WCHAR; 44] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x0041, 0x0054, 0x005F, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0044, 0x0065, 0x0076, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0000];
pub static CPP_COM_WSTR_416EAB53FBD5: [WCHAR; 14] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x004F, 0x0053, 0x0049, 0x0054, 0x0045, 0x0000];
pub static CPP_COM_WSTR_42541630D489: [WCHAR; 15] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_47AFB433A054: [WCHAR; 13] = [0x0026, 0x004D, 0x0053, 0x005F, 0x0053, 0x0055, 0x0042, 0x0043, 0x004F, 0x004D, 0x0050, 0x005F, 0x0000];
pub static CPP_COM_WSTR_49DAE60F1FA7: [WCHAR; 51] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x0041, 0x0054, 0x005F, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0044, 0x0065, 0x0076, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0026, 0x0050, 0x0072, 0x006F, 0x0074, 0x0030, 0x0030, 0x0000];
pub static CPP_COM_WSTR_56E47F2A709C: [WCHAR; 13] = [0x0055, 0x0053, 0x0042, 0x005C, 0x004D, 0x0053, 0x005F, 0x0043, 0x004F, 0x004D, 0x0050, 0x005F, 0x0000];
pub static CPP_COM_WSTR_60BEFE89D85C: [WCHAR; 29] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_65E4D29CAB9E: [WCHAR; 39] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0050, 0x0072, 0x006F, 0x0074, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_75E6610E8265: [WCHAR; 7] = [0x004D, 0x0053, 0x0046, 0x0054, 0x0033, 0x0030, 0x0000];
pub static CPP_COM_WSTR_79743C08DEBE: [WCHAR; 28] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0044, 0x0065, 0x0076, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0000];
pub static CPP_COM_WSTR_843446F09024: [WCHAR; 27] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0050, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0052, 0x0045, 0x0056, 0x005F, 0x0000];
pub static CPP_COM_WSTR_87F2ADE1DCED: [WCHAR; 7] = [0x004D, 0x0053, 0x0046, 0x0054, 0x0032, 0x0030, 0x0000];
pub static CPP_COM_WSTR_8C3779F66ECD: [WCHAR; 9] = [0x0025, 0x0030, 0x0034, 0x0058, 0x0025, 0x0030, 0x0034, 0x0058, 0x0000];
pub static CPP_COM_WSTR_9E63C8DD4121: [WCHAR; 22] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0050, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0000];
pub static CPP_COM_WSTR_A55B0A32F2BA: [WCHAR; 36] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0044, 0x0065, 0x0076, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0026, 0x0050, 0x0072, 0x006F, 0x0074, 0x005F, 0x0030, 0x0030, 0x0000];
pub static CPP_COM_WSTR_B30794A4133F: [WCHAR; 21] = [0x0050, 0x006F, 0x0072, 0x0074, 0x005F, 0x0023, 0x0025, 0x0030, 0x0034, 0x0064, 0x002E, 0x0048, 0x0075, 0x0062, 0x005F, 0x0023, 0x0025, 0x0030, 0x0034, 0x0064, 0x0000];
pub static CPP_COM_WSTR_B47EF2A28C63: [WCHAR; 31] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x0041, 0x0054, 0x005F, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_C3A03B12FE5B: [WCHAR; 55] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x0041, 0x0054, 0x005F, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0050, 0x0072, 0x006F, 0x0074, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_D613CE798218: [WCHAR; 45] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x0041, 0x0054, 0x005F, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_D771A576DEBD: [WCHAR; 14] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0055, 0x0053, 0x0042, 0x0032, 0x0030, 0x005F, 0x0048, 0x0055, 0x0042, 0x0000];
pub static CPP_COM_WSTR_DC09F9D454CE: [WCHAR; 17] = [0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036, 0x0037, 0x0038, 0x0039, 0x0041, 0x0042, 0x0043, 0x0044, 0x0045, 0x0046, 0x0000];
pub static CPP_COM_WSTR_EAA2DB21A85F: [WCHAR; 16] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0044, 0x0065, 0x0076, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0000];
pub static CPP_COM_WSTR_F0BB0ED086F3: [WCHAR; 13] = [0x0025, 0x0030, 0x0034, 0x0058, 0x0025, 0x0030, 0x0034, 0x0058, 0x002E, 0x0025, 0x0034, 0x0058, 0x0000];
pub static CPP_COM_WSTR_F0BF54677741: [WCHAR; 32] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0043, 0x004F, 0x004D, 0x0050, 0x0041, 0x0054, 0x005F, 0x0056, 0x0049, 0x0044, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0044, 0x0065, 0x0076, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x005F, 0x0030, 0x0030, 0x0000];
pub static CPP_COM_WSTR_FBD3011354EE: [WCHAR; 14] = [0x0055, 0x0053, 0x0042, 0x005C, 0x0055, 0x0053, 0x0042, 0x0033, 0x0030, 0x005F, 0x0048, 0x0055, 0x0042, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{GUID, LCID, PCUNICODE_STRING, PIO_STACK_LOCATION, PIRP, PWCH, RtlInitUnicodeString, RtlIntegerToUnicodeString, va_list};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// Assumed layout: HUB_FAILURE_ID(id, code, name) -> HubFailureId { Id, Code, Name }.
// The HubFailureId definition and HUB_ENUM_* constants are expected to be in scope.
// Wide-string literals are spelled as [u16; N] arrays with a trailing NUL.

static HUB_FAILURE_NAME_0: [u16; 30] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'D' as u16, b'E' as u16, b'V' as u16, b'I' as u16, b'C' as u16, b'E' as u16, b'_' as u16,
    b'D' as u16, b'E' as u16, b'S' as u16, b'C' as u16, b'R' as u16, b'I' as u16, b'P' as u16, b'T' as u16, b'O' as u16, b'R' as u16, b'_' as u16,
    b'F' as u16, b'A' as u16, b'I' as u16, b'L' as u16, b'U' as u16, b'R' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_1: [u16; 24] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'S' as u16, b'E' as u16, b'T' as u16, b'_' as u16,
    b'A' as u16, b'D' as u16, b'D' as u16, b'R' as u16, b'E' as u16, b'S' as u16, b'S' as u16, b'_' as u16,
    b'F' as u16, b'A' as u16, b'I' as u16, b'L' as u16, b'U' as u16, b'R' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_2: [u16; 18] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'R' as u16, b'E' as u16, b'S' as u16, b'E' as u16, b'T' as u16, b'_' as u16,
    b'F' as u16, b'A' as u16, b'I' as u16, b'L' as u16, b'U' as u16, b'R' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_3: [u16; 48] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'C' as u16, b'O' as u16, b'N' as u16, b'F' as u16, b'I' as u16, b'G' as u16, b'U' as u16, b'R' as u16, b'A' as u16, b'T' as u16, b'I' as u16, b'O' as u16, b'N' as u16, b'_' as u16,
    b'D' as u16, b'E' as u16, b'S' as u16, b'C' as u16, b'R' as u16, b'I' as u16, b'P' as u16, b'T' as u16, b'O' as u16, b'R' as u16, b'_' as u16,
    b'V' as u16, b'A' as u16, b'L' as u16, b'I' as u16, b'D' as u16, b'A' as u16, b'T' as u16, b'I' as u16, b'O' as u16, b'N' as u16, b'_' as u16,
    b'F' as u16, b'A' as u16, b'I' as u16, b'L' as u16, b'U' as u16, b'R' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_4: [u16; 41] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'D' as u16, b'E' as u16, b'V' as u16, b'I' as u16, b'C' as u16, b'E' as u16, b'_' as u16,
    b'D' as u16, b'E' as u16, b'S' as u16, b'C' as u16, b'R' as u16, b'I' as u16, b'P' as u16, b'T' as u16, b'O' as u16, b'R' as u16, b'_' as u16,
    b'V' as u16, b'A' as u16, b'L' as u16, b'I' as u16, b'D' as u16, b'A' as u16, b'T' as u16, b'I' as u16, b'O' as u16, b'N' as u16, b'_' as u16,
    b'F' as u16, b'A' as u16, b'I' as u16, b'L' as u16, b'U' as u16, b'R' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_5: [u16; 30] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'C' as u16, b'O' as u16, b'N' as u16, b'F' as u16, b'I' as u16, b'G' as u16, b'_' as u16,
    b'D' as u16, b'E' as u16, b'S' as u16, b'C' as u16, b'R' as u16, b'I' as u16, b'P' as u16, b'T' as u16, b'O' as u16, b'R' as u16, b'_' as u16,
    b'F' as u16, b'A' as u16, b'I' as u16, b'L' as u16, b'U' as u16, b'R' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_6: [u16; 25] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'P' as u16, b'O' as u16, b'R' as u16, b'T' as u16, b'_' as u16,
    b'L' as u16, b'I' as u16, b'N' as u16, b'K' as u16, b'_' as u16,
    b'S' as u16, b'S' as u16, b'I' as u16, b'N' as u16, b'A' as u16, b'C' as u16, b'T' as u16, b'I' as u16, b'V' as u16, b'E' as u16,
    0,
];
static HUB_FAILURE_NAME_7: [u16; 30] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'P' as u16, b'O' as u16, b'R' as u16, b'T' as u16, b'_' as u16,
    b'L' as u16, b'I' as u16, b'N' as u16, b'K' as u16, b'_' as u16,
    b'C' as u16, b'O' as u16, b'M' as u16, b'P' as u16, b'L' as u16, b'I' as u16, b'A' as u16, b'N' as u16, b'C' as u16, b'E' as u16, b'_' as u16,
    b'M' as u16, b'O' as u16, b'D' as u16, b'E' as u16,
    0,
];
static HUB_UNKNOWN_DEVICE_NAME: [u16; 19] = [
    b'U' as u16, b'S' as u16, b'B' as u16, b'\\' as u16,
    b'U' as u16, b'N' as u16, b'K' as u16, b'N' as u16, b'O' as u16, b'W' as u16, b'N' as u16, b'_' as u16,
    b'D' as u16, b'E' as u16, b'V' as u16, b'I' as u16, b'C' as u16, b'E' as u16,
    0,
];

pub static mut HubFailureIds: [HubFailureId; 8] = [
    HubFailureId { Id: HUB_ENUM_DEVICE_DESCRIPTOR_FAILED, Code: 0x0002, Name: HUB_FAILURE_NAME_0.as_ptr() },
    HubFailureId { Id: HUB_ENUM_SET_ADDRESS_FAILED, Code: 0x0004, Name: HUB_FAILURE_NAME_1.as_ptr() },
    HubFailureId { Id: HUB_ENUM_PORT_RESET_FAILED, Code: 0x0001, Name: HUB_FAILURE_NAME_2.as_ptr() },
    HubFailureId { Id: HUB_ENUM_BAD_CONFIG_DESCRIPTOR, Code: 0x0006, Name: HUB_FAILURE_NAME_3.as_ptr() },
    HubFailureId { Id: HUB_ENUM_BAD_DEVICE_DESCRIPTOR, Code: 0x0005, Name: HUB_FAILURE_NAME_4.as_ptr() },
    HubFailureId { Id: HUB_ENUM_CONFIG_DESCRIPTOR_FAILED, Code: 0x0003, Name: HUB_FAILURE_NAME_5.as_ptr() },
    HubFailureId { Id: HUB_ENUM_LINK_SS_INACTIVE, Code: 0x0007, Name: HUB_FAILURE_NAME_6.as_ptr() },
    HubFailureId { Id: HUB_ENUM_LINK_COMPLIANCE, Code: 0x0008, Name: HUB_FAILURE_NAME_7.as_ptr() },
];

pub static mut HubUnknownDeviceId: HubFailureId = HubFailureId {
    Id: core::ptr::null(),
    Code: 0x0000,
    Name: HUB_UNKNOWN_DEVICE_NAME.as_ptr(),
};















unsafe extern "system" fn HubFailureIdFor(Child: *mut HubChild) -> *const HubFailureId {
    let mut Index: ULONG;

    Index = 0;
    while Index < RTL_NUMBER_OF!(HubFailureIds) {
        if HubFailureIds[Index as usize].Reason == (*Child).m_EnumMessageId {
            return core::ptr::addr_of!(HubFailureIds[Index as usize]);
        }
        Index += 1;
    }

    return core::ptr::addr_of!(HubUnknownDeviceId);
}

unsafe extern "system" fn HubIdListAppend(List: PUSB_ID_STRING, Id: PCUNICODE_STRING) -> NTSTATUS {
    let mut Kept: ULONG = if !(*List).Buffer.is_null() {
        (*List).LengthInBytes - (core::mem::size_of::<WCHAR>() as ULONG)
    } else {
        0
    };
    let mut Total: ULONG = Kept + ((*Id).Length) as ULONG + 2 * (core::mem::size_of::<WCHAR>() as ULONG);
    let mut Buffer: PWCHAR;

    Buffer = ExAllocatePoolZero(NonPagedPool, (Total) as _, HUB_TAG_DEVICE) as PWCHAR;
    if Buffer.is_null() {
        DPRINT1!("Id list of %lu bytes could not be allocated\n", Total);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    if Kept != 0 {
        RtlCopyMemory!(Buffer as PVOID, (*List).Buffer as *const core::ffi::c_void, Kept as usize);
    }
    RtlCopyMemory!(
        (Buffer as PUCHAR).add(Kept as usize) as PVOID,
        (*Id).Buffer as *const core::ffi::c_void,
        (*Id).Length as usize,
    );

    if !(*List).Buffer.is_null() {
        ExFreePoolWithTag((*List).Buffer as PVOID, HUB_TAG_DEVICE);
    }

    (*List).Buffer = Buffer;
    (*List).LengthInBytes = Total;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubIdListFree(Ids: PUSB_ID_STRING) {
    if (*Ids).Buffer.is_null() {
        return;
    }

    ExFreePoolWithTag((*Ids).Buffer as *mut core::ffi::c_void, HUB_TAG_DEVICE);
    (*Ids).Buffer = core::ptr::null_mut();
    (*Ids).LengthInBytes = 0;
}
#[no_mangle]
pub unsafe extern "system" fn HubIdListCopy(Destination: PUSB_ID_STRING, Source: *const USB_ID_STRING) -> NTSTATUS {
    RtlZeroMemory!(Destination as *mut _, core::mem::size_of::<USB_ID_STRING>());

    if (*Source).Buffer.is_null() || (*Source).LengthInBytes == 0 {
        return STATUS_SUCCESS;
    }

    *Destination = *Source;
    (*Destination).Buffer = ExAllocatePoolWithTag(NonPagedPool, ((*Source).LengthInBytes) as SIZE_T, HUB_TAG_DEVICE) as PWCHAR;
    if (*Destination).Buffer.is_null() {
        DPRINT1!("Id list copy of %lu bytes could not be allocated\n", (*Source).LengthInBytes);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!((*Destination).Buffer as *mut _, (*Source).Buffer as *const _, (*Source).LengthInBytes as usize);
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubIdEmit(Sink: *const HubIdSink, Id: PCUNICODE_STRING) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_SUCCESS;

    if !(*Sink).Init.is_null() {
        match (*Sink).Kind {
            Device => {
                Status = WdfPdoInitAssignDeviceID((*Sink).Init, Id);
            }

            Hardware => {
                Status = WdfPdoInitAddHardwareID((*Sink).Init, Id);
            }

            Compatible => {
                Status = WdfPdoInitAddCompatibleID((*Sink).Init, Id);
            }

            Container => {
                Status = WdfPdoInitAssignContainerID((*Sink).Init, Id);
            }
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Assigning id %wZ (kind %d) failed 0x%lx\n", Id, (*Sink).Kind as i32, Status);
            return Status;
        }
    }

    if !(*Sink).List.is_null() {
        Status = HubIdListAppend((*Sink).List, Id);
    }

    return Status;
}
unsafe extern "system" fn HubIdEmitText(Sink: *const HubIdSink, Text: *const HubIdText) -> NTSTATUS {
    let mut Id: _UNICODE_STRING = core::mem::zeroed();

    if !NT_SUCCESS!((*Text).Status) {
        DPRINT1!("Formatting an id failed 0x%lx\n", (*Text).Status);
        return (*Text).Status;
    }

    RtlInitUnicodeString(core::ptr::addr_of_mut!(Id), (*Text).Buffer.as_ptr());
    return HubIdEmit(Sink, core::ptr::addr_of!(Id));
}
unsafe extern "system" fn HubIdEmitCounted(Sink: *const HubIdSink, Id: PCWSTR, IdBytes: USHORT) -> NTSTATUS {
    let mut String: _UNICODE_STRING = core::mem::zeroed();

    String.Buffer = Id as PWCH;
    String.Length = IdBytes;
    String.MaximumLength = IdBytes;
    return HubIdEmit(Sink, core::ptr::addr_of!(String));
}

unsafe extern "system" fn HubIdIsKnown(Child: *mut HubChild) -> BOOLEAN {
    return (*Child).HasState(ChildState_WorkingDevice);
}
unsafe extern "system" fn HubIdUsesFailureId(Child: *mut HubChild) -> BOOLEAN {
    let r = (HubIdIsKnown(Child) == 0) && ((*Child).HasState(ChildState_ConfigurationValid) == 0);
    return r as BOOLEAN;
}

unsafe extern "system" fn HubIdIsVmReserved(Child: *mut HubChild) -> BOOLEAN {
    return (((*Child).HasProperty(ChildProperty_UxdReserved) != 0)
        && !((*Child).HasProperty(ChildProperty_IsHub) != 0)) as BOOLEAN;
}

unsafe extern "system" fn HubIdRevisionText(BcdUsb: USHORT, BcdDevice: USHORT, Text: PWCHAR) {
    let HexDigits: *const WCHAR = (CPP_COM_WSTR_DC09F9D454CE).as_ptr();
    let mut Index: ULONG;
    let mut Nibble: ULONG;

    Index = 0;
    while Index < 4 {
        Nibble = (((BcdDevice as ULONG) >> ((12) - Index * (4))) & (0xF));
        *Text.add(Index as usize) = if BcdUsb > (0x0200) {
            *HexDigits.add(Nibble as usize)
        } else {
            (0x0030u32 + Nibble) as WCHAR
        };
        Index += 1;
    }

    *Text.add((4) as usize) = UNICODE_NULL;
}

unsafe extern "system" fn HubIdWidenMsOsField(Field: *const UCHAR, Text: PWCHAR) {
    let mut Index: ULONG = 0;
    while Index < 8 && *Field.add(Index as usize) != 0 {
        *Text.add(Index as usize) = *Field.add(Index as usize) as WCHAR;
        Index += 1;
    }
    *Text.add(Index as usize) = UNICODE_NULL;
}
unsafe extern "system" fn HubIdBuildDeviceId(Child: *mut HubChild, DeviceInit: PWDFDEVICE_INIT) -> NTSTATUS {
    let Sink = HubIdSink { Kind: HubIdKind_Device, Init: DeviceInit, List: core::ptr::null_mut() };
    let mut Text: HubIdText = HubIdText__make_0();
    let mut VendorId: USHORT = (*Child).m_DeviceDescriptor.idVendor;
    let mut ProductId: USHORT = (*Child).m_DeviceDescriptor.idProduct;

    if HubIdIsKnown(Child) != 0 && HubIdIsVmReserved(Child) != 0 {
        return HubIdEmit(core::ptr::addr_of!(Sink), core::ptr::addr_of!((*Child).m_VmReservedId));
    }

    if HubIdUsesFailureId(Child) != 0 {
        VendorId = 0;
        ProductId = (*HubFailureIdFor(Child)).ProductId;
    }

    Text.Format(CPP_COM_WSTR_9E63C8DD4121.as_ptr(), VendorId, ProductId);
    if (*Child).HasHack(ChildHack_NonFunctional) != 0 {
        Text.Append(CPP_COM_WSTR_092E0689FD28.as_ptr());
    }

    return HubIdEmitText(core::ptr::addr_of!(Sink), core::ptr::addr_of!(Text));
}
#[no_mangle]
pub unsafe extern "system" fn HubIdBuildHardwareIds(Child: *mut HubChild, DeviceInit: PWDFDEVICE_INIT, Ids: PUSB_ID_STRING) -> NTSTATUS {
    let mut Sink: HubIdSink = HubIdSink { Kind: HubIdKind_Hardware, Init: DeviceInit, List: Ids };
    let Descriptor: *const USB_DEVICE_DESCRIPTOR = core::ptr::addr_of!((*Child).m_DeviceDescriptor);
    let mut Text: HubIdText = HubIdText__make_0();
    let mut Revision: [WCHAR; 5] = [0; 5];
    let mut Status: NTSTATUS = 0;

    if !Ids.is_null() {
        RtlZeroMemory!(Ids as *mut core::ffi::c_void, core::mem::size_of::<USB_ID_STRING>());
    }

    if HubIdUsesFailureId(Child) != 0 {
        let Failure: *const HubFailureId = HubFailureIdFor(Child);
        return HubIdEmitCounted(&mut Sink, (*Failure).Id, (*Failure).IdBytes);
    }

    if !DeviceInit.is_null() && HubIdIsVmReserved(Child) != 0 {
        return HubIdEmit(&mut Sink, core::ptr::addr_of!((*Child).m_VmReservedId));
    }

    HubIdRevisionText((*Descriptor).bcdUSB, (*Descriptor).bcdDevice, Revision.as_mut_ptr());

    Text.Format(CPP_COM_WSTR_843446F09024.as_ptr(), (*Descriptor).idVendor, (*Descriptor).idProduct);
    Text.Append(Revision.as_ptr());
    Status = HubIdEmitText(&mut Sink, &mut Text);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_9E63C8DD4121.as_ptr(), (*Descriptor).idVendor, (*Descriptor).idProduct);
    return HubIdEmitText(&mut Sink, &mut Text);
}

unsafe extern "system" fn HubIdBuildCompositeIds(Child: *mut HubChild, Sink: *const HubIdSink) -> NTSTATUS {
    static mut Plain: [PCWSTR; 4] = [
        CPP_COM_WSTR_A55B0A32F2BA.as_ptr(),
        CPP_COM_WSTR_79743C08DEBE.as_ptr(),
        CPP_COM_WSTR_EAA2DB21A85F.as_ptr(),
        CPP_COM_WSTR_416EAB53FBD5.as_ptr()
    ];
    let mut VendorId: USHORT = (*Child).m_DeviceDescriptor.idVendor;
    let mut Text: HubIdText = HubIdText__make_0();
    let mut Status: NTSTATUS;
    let mut Index: ULONG;

    /* "Prot00" without the underscore is intentional */
    Text.Format(CPP_COM_WSTR_49DAE60F1FA7.as_ptr(), VendorId);
    Status = HubIdEmitText(Sink, core::ptr::addr_of_mut!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_274434D79A1A.as_ptr(), VendorId);
    Status = HubIdEmitText(Sink, core::ptr::addr_of_mut!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_F0BF54677741.as_ptr(), VendorId);
    Status = HubIdEmitText(Sink, core::ptr::addr_of_mut!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Index = 0;
    while Index < RTL_NUMBER_OF!(Plain) {
        Text.Set(Plain[Index as usize]);
        Status = HubIdEmitText(Sink, core::ptr::addr_of_mut!(Text));
        if !NT_SUCCESS!(Status) {
            return Status;
        }
        Index += 1;
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubIdEmitMsComp(Sink: *const HubIdSink, CompatibleId: *const UCHAR, SubCompatibleId: *const UCHAR) -> NTSTATUS {
    let mut Text: HubIdText = HubIdText__make_0();
    let mut Field: [WCHAR; 9] = core::mem::zeroed();

    HubIdWidenMsOsField(CompatibleId, Field.as_mut_ptr());
    Text.Set(CPP_COM_WSTR_56E47F2A709C.as_ptr());
    Text.Append(Field.as_ptr());

    if !SubCompatibleId.is_null() {
        HubIdWidenMsOsField(SubCompatibleId, Field.as_mut_ptr());
        Text.Append(CPP_COM_WSTR_47AFB433A054.as_ptr());
        Text.Append(Field.as_ptr());
    }

    return HubIdEmitText(Sink, core::ptr::addr_of!(Text));
}

unsafe extern "system" fn HubIdBuildMsOsIds(Child: *mut HubChild, Sink: *const HubIdSink) -> NTSTATUS {
    let mut CompatibleId: *const UCHAR;
    let mut SubCompatibleId: *const UCHAR;
    let mut Status: NTSTATUS;

    if ((*Child).m_MsOs20.Flags & HUB_MSOS20_COMPATIBLE_ID) != 0 && !(*Child).m_MsOs20.CompatibleId.is_null() {
        CompatibleId = ((*(*Child).m_MsOs20.CompatibleId).CompatibleId).as_ptr();
        SubCompatibleId = ((*(*Child).m_MsOs20.CompatibleId).SubCompatibleId).as_ptr();

        if *SubCompatibleId.add(0 as usize) != 0 && *CompatibleId.add(0 as usize) != 0 {
            Status = HubIdEmitMsComp(Sink, CompatibleId, SubCompatibleId);
            if !NT_SUCCESS!(Status) {
                return Status;
            }
        }
    } else if !(*Child).m_MsOsExtConfig.is_null() {
        CompatibleId = ((*(*Child).m_MsOsExtConfig).Function[0 as usize].CompatibleId).as_ptr();
        SubCompatibleId = ((*(*Child).m_MsOsExtConfig).Function[0 as usize].SubCompatibleId).as_ptr();

        /* Only the sub compatible id is checked, so the compatible id can come out empty */
        if *SubCompatibleId.add(0 as usize) != 0 {
            Status = HubIdEmitMsComp(Sink, CompatibleId, SubCompatibleId);
            if !NT_SUCCESS!(Status) {
                return Status;
            }
        }
    } else {
        return STATUS_SUCCESS;
    }

    if *CompatibleId.add(0 as usize) != 0 {
        return HubIdEmitMsComp(Sink, CompatibleId, core::ptr::null());
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubIdBuildClassIds(Child: *mut HubChild, Sink: *const HubIdSink) -> NTSTATUS {
    let Interface: *const USB_INTERFACE_DESCRIPTOR = (*Child).m_CompatIdInterface as *const USB_INTERFACE_DESCRIPTOR;
    let VendorId: USHORT = (*Child).m_DeviceDescriptor.idVendor;
    let mut Class: UCHAR = 0;
    let mut SubClass: UCHAR = 0;
    let mut Protocol: UCHAR = 0;
    let mut Text: HubIdText = HubIdText__make_0();
    let mut Status: NTSTATUS;

    if !Interface.is_null() {
        Class = (*Interface).bInterfaceClass;
        SubClass = (*Interface).bInterfaceSubClass;
        Protocol = (*Interface).bInterfaceProtocol;
    }

    Status = HubIdBuildMsOsIds(Child, Sink);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    /* COMPAT_VID class ids, between the MS OS ids and the plain class ids */
    Text.Format(CPP_COM_WSTR_C3A03B12FE5B.as_ptr(), VendorId, Class, SubClass, Protocol);
    Status = HubIdEmitText(Sink, core::ptr::addr_of!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_D613CE798218.as_ptr(), VendorId, Class, SubClass);
    Status = HubIdEmitText(Sink, core::ptr::addr_of!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_B47EF2A28C63.as_ptr(), VendorId, Class);
    Status = HubIdEmitText(Sink, core::ptr::addr_of!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_65E4D29CAB9E.as_ptr(), Class, SubClass, Protocol);
    Status = HubIdEmitText(Sink, core::ptr::addr_of!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_60BEFE89D85C.as_ptr(), Class, SubClass);
    Status = HubIdEmitText(Sink, core::ptr::addr_of!(Text));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Text.Format(CPP_COM_WSTR_42541630D489.as_ptr(), Class);
    return HubIdEmitText(Sink, core::ptr::addr_of!(Text));
}
#[no_mangle]
pub unsafe extern "system" fn HubIdBuildCompatibleIds(Child: *mut HubChild, DeviceInit: PWDFDEVICE_INIT, Ids: PUSB_ID_STRING) -> NTSTATUS {
    let mut Sink: HubIdSink = HubIdSink { Kind: HubIdKind_Compatible, Init: DeviceInit, List: Ids };
    let mut Text: HubIdText = HubIdText__make_0();

    if !Ids.is_null() {
        RtlZeroMemory!(Ids as *mut core::ffi::c_void, core::mem::size_of::<USB_ID_STRING>());
    }

    if HubIdUsesFailureId(Child) != 0 {
        let Failure: *mut HubFailureId = HubFailureIdFor(Child);
        return HubIdEmitCounted(core::ptr::addr_of_mut!(Sink), (*Failure).Id, (*Failure).IdBytes);
    }

    if (*Child).HasProperty(ChildProperty_IsComposite) != 0 {
        return HubIdBuildCompositeIds(Child, core::ptr::addr_of_mut!(Sink));
    }

    if (*Child).HasProperty(ChildProperty_IsHub) != 0 {
        match (*Child).Speed() {
            UsbHighSpeed | UsbFullSpeed => {
                Text.Set(CPP_COM_WSTR_D771A576DEBD.as_ptr());
                return HubIdEmitText(core::ptr::addr_of_mut!(Sink), core::ptr::addr_of_mut!(Text));
            }

            UsbSuperSpeed => {
                Text.Set(CPP_COM_WSTR_FBD3011354EE.as_ptr());
                return HubIdEmitText(core::ptr::addr_of_mut!(Sink), core::ptr::addr_of_mut!(Text));
            }

            _ => {
                return STATUS_SUCCESS;
            }
        }
    }

    if (*Child).HasProperty(ChildProperty_HasBillboard) != 0 {
        return HubIdEmitCounted(
            core::ptr::addr_of_mut!(Sink),
            core::ptr::addr_of!(HubBillboardId) as PCWSTR,
            core::mem::size_of_val(&HubBillboardId) as USHORT,
        );
    }

    return HubIdBuildClassIds(Child, core::ptr::addr_of_mut!(Sink));
}

unsafe extern "system" fn HubIdGenerateContainerId(Child: *mut HubChild) {
    let Descriptor: *const USB_DEVICE_DESCRIPTOR = core::ptr::addr_of!((*Child).m_DeviceDescriptor);
    let NameBytes: ULONG = (*Child).m_SerialNumberLength + 28;
    let mut Digest: [UCHAR; HUB_SHA1_DIGEST_BYTES as usize] = [0; HUB_SHA1_DIGEST_BYTES as usize];
    let mut Revision: [WCHAR; 5 as usize] = [0; 5 as usize];
    let mut Sha: HubSha1 = HubSha1__make_0();
    let mut Name: PWCHAR;
    let mut NameLength: size_t = 0;
    let mut Status: NTSTATUS;

    Name = ExAllocatePoolWithTag(NonPagedPool, (NameBytes) as SIZE_T, HUB_TAG_DEVICE) as PWCHAR;
    if Name.is_null() {
        DPRINT1!("Container id name for device %p could not be allocated\n", Child);
        return;
    }

    if (*Descriptor).bcdUSB > 0x0200 {
        /* bcdUSB, not bcdDevice, and space padded */
        Status = RtlStringCbPrintfW!(Name, NameBytes, CPP_COM_WSTR_F0BB0ED086F3.as_ptr(),
                                    (*Descriptor).idVendor as core::ffi::c_uint, (*Descriptor).idProduct as core::ffi::c_uint, (*Descriptor).bcdUSB as core::ffi::c_uint);
    } else {
        HubIdRevisionText((*Descriptor).bcdUSB, (*Descriptor).bcdDevice, Revision.as_mut_ptr());
        Status = RtlStringCbPrintfW!(Name, NameBytes, CPP_COM_WSTR_8C3779F66ECD.as_ptr(), (*Descriptor).idVendor as core::ffi::c_uint, (*Descriptor).idProduct as core::ffi::c_uint);
        if NT_SUCCESS!(Status) {
            Status = RtlStringCbCatW(Name, (NameBytes) as _, Revision.as_mut_ptr());
        }
    }

    if NT_SUCCESS!(Status) {
        Status = RtlStringCbCatW(Name, (NameBytes) as _, (*Child).m_SerialNumber.add(((*Child).m_SerialPrefixLength / core::mem::size_of::<WCHAR>() as ULONG) as usize));
    }

    if NT_SUCCESS!(Status) {
        Status = RtlStringCbLengthW(Name, NameBytes, core::ptr::addr_of_mut!(NameLength));
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Container id name for device %p failed: 0x%lx\n", Child, Status);
        ExFreePoolWithTag((Name).cast(), HUB_TAG_DEVICE);
        return;
    }

    HubSha1Init(core::ptr::addr_of_mut!(Sha));
    HubSha1Update(core::ptr::addr_of_mut!(Sha), core::ptr::addr_of!(HubContainerIdNamespace) as PVOID, (core::mem::size_of_val(&HubContainerIdNamespace)) as SIZE_T);
    HubSha1Update(core::ptr::addr_of_mut!(Sha), Name, (NameLength) as SIZE_T);
    HubSha1Final(core::ptr::addr_of_mut!(Sha), Digest.as_mut_ptr());
    ExFreePoolWithTag((Name).cast(), HUB_TAG_DEVICE);

    RtlCopyMemory!(core::ptr::addr_of_mut!((*Child).m_ContainerId) as PVOID, Digest.as_ptr() as *const core::ffi::c_void, core::mem::size_of::<GUID>());
    (*Child).m_ContainerId.Data3 = ((*Child).m_ContainerId.Data3 & 0x0FFF) | 0x5000;
    (*Child).m_ContainerId.Data4[0 as usize] = ((*Child).m_ContainerId.Data4[0 as usize] & 0x3F) | 0x80;
    (*Child).SetProperty(ChildProperty_ContainerIdKnown);
}

unsafe extern "system" fn HubIdHasContainerId(Child: *mut HubChild) -> BOOLEAN {
    return ((*Child).HasProperty(ChildProperty_ContainerIdKnown) != 0
        || (*Child).HasProperty(ChildProperty_ContainerIdFromBos) != 0) as BOOLEAN;
}

unsafe extern "system" fn HubIdBuildContainerId(Child: *mut HubChild, DeviceInit: PWDFDEVICE_INIT) {
    let Sink: HubIdSink = HubIdSink { Kind: HubIdKind_Container, Init: DeviceInit, List: core::ptr::null_mut() };
    let Id: *const GUID = core::ptr::addr_of!((*Child).m_ContainerId);
    let mut Text: HubIdText = HubIdText__make_0();
    let Status: NTSTATUS;

    if (*Child).HasProperty(ChildProperty_NotRemovable) != 0 {
        return;
    }

    if HubIdHasContainerId(Child) == 0 && !(*Child).m_SerialNumber.is_null() {
        HubIdGenerateContainerId(Child);
    }

    if HubIdHasContainerId(Child) == 0 {
        return;
    }

    Text.Format(CPP_COM_WSTR_0C24D9180CFF.as_ptr(),
                (*Id).Data1, (*Id).Data2, (*Id).Data3,
                (*Id).Data4[0], (*Id).Data4[1], (*Id).Data4[2], (*Id).Data4[3],
                (*Id).Data4[4], (*Id).Data4[5], (*Id).Data4[6], (*Id).Data4[7]);

    Status = HubIdEmitText(core::ptr::addr_of!(Sink), core::ptr::addr_of!(Text));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Container id for device %p not assigned: 0x%lx\n", Child, Status);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubIdGetContainerId(Child: *mut HubChild, ContainerId: *mut GUID) -> BOOLEAN {
    RtlZeroMemory!(ContainerId as *mut core::ffi::c_void, core::mem::size_of::<GUID>());

    if (*Child).HasProperty(ChildProperty_NotRemovable) != 0 || HubIdHasContainerId(Child) == 0 {
        return FALSE;
    }

    *ContainerId = (*Child).m_ContainerId;
    return TRUE;
}

unsafe extern "system" fn HubIdLoadVmReservedId(Child: *mut HubChild) -> NTSTATUS {
    let mut Value: _UNICODE_STRING = core::mem::zeroed();
    let mut String: WDFSTRING = core::mem::zeroed();
    let mut Buffer: PWCHAR = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    if (*Child).m_VmReservedId.Buffer != core::ptr::null_mut() {
        ExFreePoolWithTag((*Child).m_VmReservedId.Buffer as PVOID, HUB_TAG_DEVICE);
    }
    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*Child).m_VmReservedId) as *mut u8,
        core::mem::size_of::<_UNICODE_STRING>(),
    );

    Status = WdfStringCreate(core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(String));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("VM reserved id string for device %p failed 0x%lx\n", Child, Status);
        return Status;
    }

    HubQueryUxdDeviceValue(Child, String);
    WdfStringGetUnicodeString(String, core::ptr::addr_of_mut!(Value));

    Buffer = ExAllocatePoolZero(
        NonPagedPool,
        (Value.Length as usize + core::mem::size_of::<WCHAR>()) as _,
        HUB_TAG_DEVICE,
    ) as PWCHAR;
    if Buffer == core::ptr::null_mut() {
        DPRINT1!("VM reserved id for device %p could not be allocated\n", Child);
        WdfObjectDelete((String).cast());
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(Buffer as *mut u8, Value.Buffer as *const u8, Value.Length as usize);

    (*Child).m_VmReservedId.Buffer = Buffer;
    (*Child).m_VmReservedId.Length = (Value.Length as usize + core::mem::size_of::<WCHAR>()) as USHORT;
    (*Child).m_VmReservedId.MaximumLength = (*Child).m_VmReservedId.Length;

    WdfObjectDelete((String).cast());
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HubIdFreeDeviceIds(Child: *mut HubChild) {
    if !(*Child).m_VmReservedId.Buffer.is_null() {
        ExFreePoolWithTag((*Child).m_VmReservedId.Buffer as PVOID, HUB_TAG_DEVICE);
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*Child).m_VmReservedId) as PVOID,
        core::mem::size_of::<_UNICODE_STRING>(),
    );
}
unsafe extern "system" fn HubIdAssignInstanceId(Child: *mut HubChild, DeviceInit: PWDFDEVICE_INIT) -> NTSTATUS {
    let mut Port: *mut HubPort = (*Child).m_Port;
    let mut Digits: [WCHAR; (HUB_INSTANCE_ID_CHARS as _)] = [0; (HUB_INSTANCE_ID_CHARS as _)];
    let mut Id: _UNICODE_STRING = core::mem::zeroed();
    let mut Number: ULONG;
    let mut Status: NTSTATUS;

    if !(*Child).m_SerialNumber.is_null() {
        RtlInitUnicodeString(core::ptr::addr_of_mut!(Id), (*Child).m_SerialNumber as PCWSTR);
        Status = WdfPdoInitAssignInstanceID(DeviceInit, core::ptr::addr_of!(Id));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Instance id %wZ for device %p failed 0x%lx\n", core::ptr::addr_of!(Id), Child, Status);
        }

        return Status;
    }

    Number = (*Port).Number() as ULONG;
    if (*Port).HasProperty(PortProperty_TypeCWithoutSwitch) != 0
        && (*Port).m_InstancePortNumber as ULONG != 0
        && HubIdIsKnown(Child) != 0
    {
        Number = (*Port).m_InstancePortNumber as ULONG;
    }

    RtlInitEmptyUnicodeString(
        core::ptr::addr_of_mut!(Id),
        core::ptr::addr_of_mut!(Digits) as PWCH,
        core::mem::size_of::<[WCHAR; (HUB_INSTANCE_ID_CHARS as _)]>() as USHORT,
    );

    Status = RtlIntegerToUnicodeString(Number, 10, core::ptr::addr_of_mut!(Id));
    if NT_SUCCESS!(Status) {
        Status = WdfPdoInitAssignInstanceID(DeviceInit, core::ptr::addr_of!(Id));
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Instance id from port %lu for device %p failed 0x%lx\n", Number, Child, Status);
    }

    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn HubIdAssignPdoIds(Child: *mut HubChild, DeviceInit: PWDFDEVICE_INIT) -> NTSTATUS {
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    HubSaveUxdState((*Child).m_Hub, Child, core::ptr::null_mut());

    if (((*Child).HasProperty(ChildProperty_UxdReserved)) != 0) {
        Status = HubIdLoadVmReservedId(Child);
        if !NT_SUCCESS!(Status) {
            return Status;
        }
    }

    Status = HubIdBuildDeviceId(Child, DeviceInit);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Status = HubIdBuildHardwareIds(Child, DeviceInit, core::ptr::null_mut());
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Status = HubIdBuildCompatibleIds(Child, DeviceInit, core::ptr::null_mut());
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    HubIdBuildContainerId(Child, DeviceInit);

    return HubIdAssignInstanceId(Child, DeviceInit);
}
#[no_mangle]
pub unsafe extern "system" fn HubIdLanguageSupported(Child: *mut HubChild, Language: USHORT) -> BOOLEAN {
    let List: *const USB_STRING_DESCRIPTOR = (*Child).m_LanguageIds as *const USB_STRING_DESCRIPTOR;
    let mut Count: ULONG;
    let mut Index: ULONG;

    if List.is_null() || (*List).bLength <= 2 {
        return FALSE;
    }

    Count = ((*List).bLength as ULONG - 2) / core::mem::size_of::<WCHAR>() as ULONG;
    Index = 0;
    while Index < Count && (*core::ptr::addr_of!((*List).bString[0]).add(Index as usize)) != 0 {
        if (*core::ptr::addr_of!((*List).bString[0]).add(Index as usize)) == Language {
            return TRUE;
        }
        Index += 1;
    }

    return FALSE;
}

unsafe extern "system" fn HubIdReadProductString(this_: *mut HubChild) {
    KeClearEvent(core::ptr::addr_of_mut!((*this_).m_QueryTextEvent));
    (*this_).Post(DsmEvent_DeviceTextQuery);
    HubWaitForPnpEvent(
        core::ptr::addr_of_mut!((*this_).m_QueryTextEvent),
        b"device text query\0".as_ptr() as *const i8,
        (*this_).m_Object,
    );
}

unsafe extern "system" fn HubIdLocationText(Child: *mut HubChild, Irp: PIRP) -> NTSTATUS {
    let mut Text: PWCHAR;
    let mut Status: NTSTATUS;

    Text = ExAllocatePoolWithTag(NonPagedPool, (HUB_LOCATION_TEXT_BYTES) as SIZE_T, HUB_TAG_DEVICE) as PWCHAR;
    if Text.is_null() {
        DPRINT1!("Location text for device %p could not be allocated\n", Child);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = RtlStringCbPrintfW!(Text, HUB_LOCATION_TEXT_BYTES, CPP_COM_WSTR_B30794A4133F.as_ptr(),
                                (*(*Child).m_Port).Number() as core::ffi::c_uint, (*(*Child).m_Hub).m_HubNumber);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Location text for device %p failed 0x%lx\n", Child, Status);
        ExFreePoolWithTag((Text).cast(), HUB_TAG_DEVICE);
        return Status;
    }

    (*Irp).IoStatus.Information = Text as ULONG_PTR;
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubIdDescriptionText(Child: *mut HubChild, Irp: PIRP, Locale: LCID) -> NTSTATUS {
    let mut Language: USHORT = LANGIDFROMLCID!(Locale);
    let mut Product: PUSB_STRING_DESCRIPTOR = core::ptr::null_mut();
    let mut Characters: ULONG = 0;
    let mut Text: PWCHAR = core::ptr::null_mut();

    if (*Child).m_DeviceDescriptor.iProduct == 0 || (*Child).HasHack(ChildHack_DisableSerialNumber) != 0 {
        return STATUS_NOT_SUPPORTED;
    }

    (*Irp).IoStatus.Information = 0;

    if Language == 0 || HubIdLanguageSupported(Child, Language) == 0 {
        Language = (HUB_DEFAULT_LANGUAGE) as USHORT;
    }

    if Language != (*Child).m_LanguageId {
        (*Child).m_LanguageId = Language;
        if !(*Child).m_ProductString.is_null() {
            ExFreePoolWithTag((*Child).m_ProductString as *mut core::ffi::c_void, HUB_TAG_DEVICE);
            (*Child).m_ProductString = core::ptr::null_mut();
        }

        HubIdReadProductString(Child);
    }

    if (*Child).m_ProductString.is_null() {
        if Language == (HUB_DEFAULT_LANGUAGE as USHORT) {
            DPRINT!("Device %p has no product string\n", Child);
            return STATUS_NOT_SUPPORTED;
        }

        (*Child).m_LanguageId = (HUB_DEFAULT_LANGUAGE as u16);
        HubIdReadProductString(Child);

        if (*Child).m_ProductString.is_null() {
            DPRINT!("Device %p has no product string\n", Child);
            return STATUS_NOT_SUPPORTED;
        }
    }

    Product = (*Child).m_ProductString;
    Characters = (((*Product).bLength as ULONG) - 2) / (core::mem::size_of::<u16>() as ULONG) + 1;

    Text = ExAllocatePoolWithTag(NonPagedPool, ((Characters as usize) * core::mem::size_of::<u16>()) as SIZE_T, HUB_TAG_DEVICE) as PWCHAR;
    if Text.is_null() {
        DPRINT1!("Description text for device %p could not be allocated\n", Child);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(Text as *mut _, core::ptr::addr_of!((*Product).bString).cast() as *const _, ((Characters - 1) as usize) * core::mem::size_of::<u16>());
    *Text.add((Characters - 1) as usize) = UNICODE_NULL as u16;

    (*Irp).IoStatus.Information = (Text as usize) as _;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HubIdQueryDeviceText(Child: *mut HubChild, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Status: NTSTATUS;

    PAGED_CODE!();

    match (*Stack).Parameters.QueryDeviceText.DeviceTextType {
        DeviceTextLocationInformation => {
            Status = HubIdLocationText(Child, Irp);
        }

        DeviceTextDescription => {
            Status = HubIdDescriptionText(Child, Irp, (*Stack).Parameters.QueryDeviceText.LocaleId);
        }

        _ => {
            Status = STATUS_NOT_SUPPORTED;
        }
    }

    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}

unsafe extern "system" fn HubIdBytesReturned(Child: *mut HubChild) -> ULONG {
    return min((*Child).m_Control.Urb.TransferBufferLength, core::mem::size_of::<[UCHAR; 256]>() as ULONG);
}
unsafe extern "system" fn HubIdSerialPrefix(this_: *mut HubChild) -> PCWSTR {
    if (*this_).HasProperty(ChildProperty_IsHub) != 0 {
        return if (*this_).m_DeviceDescriptor.bcdUSB >= 0x0300 {
            CPP_COM_WSTR_75E6610E8265.as_ptr()
        } else {
            CPP_COM_WSTR_87F2ADE1DCED.as_ptr()
        };
    }

    if (*this_).HasState(ChildState_PrefixedSerial) != 0 {
        return CPP_COM_WSTR_75E6610E8265.as_ptr();
    }

    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn HubIdGetSerialNumberText(Child: *mut HubChild, Text: *mut PCWSTR, Length: PULONG) -> BOOLEAN {
    *Text = core::ptr::null_mut();
    *Length = 0;

    if (*Child).m_SerialNumber.is_null()
        || (*Child).m_SerialNumberLength < (*Child).m_SerialPrefixLength + core::mem::size_of::<WCHAR>() as ULONG
    {
        return FALSE;
    }

    *Text = ((*Child).m_SerialNumber as PCWSTR)
        .add(((*Child).m_SerialPrefixLength / core::mem::size_of::<WCHAR>() as ULONG) as usize);
    *Length = (*Child).m_SerialNumberLength
        - (*Child).m_SerialPrefixLength
        - core::mem::size_of::<WCHAR>() as ULONG;
    return TRUE;
}

impl DeviceMachine {
    pub unsafe fn DropSerialNumber(&mut self) {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).m_SerialNumber.is_null() {
            return;
        }

        ExFreePoolWithTag(((*(*this_).m_Device).m_SerialNumber).cast(), HUB_TAG_DEVICE);
        (*(*this_).m_Device).m_SerialNumber = core::ptr::null_mut();
    }
    pub unsafe fn IgnoreSerialNumber(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).HasHack(ChildHack_DisableSerialNumber);
    }
    pub unsafe fn SerialNumberIndexZero(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Device).m_DeviceDescriptor.iSerialNumber == 0) as BOOLEAN;
    }
    pub unsafe fn SerialNumberValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Descriptor: PUSB_STRING_DESCRIPTOR = core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as PUSB_STRING_DESCRIPTOR;
        let Returned: ULONG = HubIdBytesReturned(Child);
        let mut Length: ULONG = Returned;
        let mut Context: HubDescContext = HubDescContext__make_0();
        let Prefix: PCWSTR;
        let PrefixBytes: ULONG;
        let Buffer: PWCHAR;

        HubDescInitDeviceContext(
            core::ptr::addr_of_mut!(Context),
            (*Child).m_DeviceDescriptor.bcdUSB,
            (*Child).Speed(),
            (*Child).HasHack(ChildHack_UseWin8DescriptorValidation),
            (*(*Child).m_Port).m_Info.SspIsochBurstCount,
            core::ptr::addr_of_mut!((*Child).m_ValidationBits) as *mut ULONG,
        );

        if HubDescCheckSerialNumber(
            core::ptr::addr_of_mut!(Context),
            Descriptor,
            core::ptr::addr_of_mut!(Length),
        ) == 0
            || Length < core::mem::size_of::<WCHAR>() as ULONG
        {
            DPRINT1!("Device %p serial number string is invalid (%lu bytes)\n", Child, Returned);
            (*Child).m_EnumMessageId = HUB_ENUM_BAD_SERIAL_NUMBER;
            return FALSE;
        }

        if !(*Child).m_SerialNumber.is_null() {
            ExFreePoolWithTag((*Child).m_SerialNumber as *mut core::ffi::c_void, HUB_TAG_DEVICE);
            (*Child).m_SerialNumber = core::ptr::null_mut();
        }

        Prefix = HubIdSerialPrefix(Child);
        PrefixBytes = if !Prefix.is_null() { HUB_SERIAL_PREFIX_BYTES } else { 0 };

        Buffer = ExAllocatePoolZero(
            NonPagedPool,
            (Returned + PrefixBytes) as _,
            HUB_TAG_DEVICE,
        ) as PWCHAR;
        if Buffer.is_null() {
            DPRINT1!("Device %p serial number could not be allocated\n", Child);
            return FALSE;
        }

        if !Prefix.is_null() {
            RtlCopyMemory!(
                Buffer as *mut core::ffi::c_void,
                Prefix as *const core::ffi::c_void,
                PrefixBytes as usize,
            );
        }

        /* Length is bLength now: the string bytes plus room for the NUL */
        RtlCopyMemory!(
            (Buffer as *mut u8).add(PrefixBytes as usize) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*Descriptor).bString) as *const core::ffi::c_void,
            (Length - core::mem::size_of::<WCHAR>() as ULONG) as usize,
        );

        (*Child).m_SerialNumber = Buffer;
        (*Child).m_SerialNumberLength = Returned + PrefixBytes;
        (*Child).m_SerialPrefixLength = PrefixBytes;
        return TRUE;
    }
    pub unsafe fn SerialNumberCompared(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (*(*this_).m_Device).m_SerialNumber.is_null() {
            return FALSE;
        }

        ((*(*this_).m_Device).m_DeviceDescriptor.bcdUSB > 0x0200 || (*this_).IsBootDevice() != 0) as BOOLEAN
    }
    pub unsafe fn SameSerialNumber(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Descriptor: PUSB_STRING_DESCRIPTOR =
            core::ptr::addr_of_mut!((*Child).m_ScratchBuffer) as PUSB_STRING_DESCRIPTOR;
        let Returned: ULONG = HubIdBytesReturned(Child);
        let mut Stored: PCWSTR = core::mem::zeroed();
        let mut StoredLength: ULONG = 0;

        if HubIdGetSerialNumberText(
            Child,
            core::ptr::addr_of_mut!(Stored),
            core::ptr::addr_of_mut!(StoredLength),
        ) == 0
            || Returned < 2
        {
            return FALSE;
        }

        if StoredLength == Returned - 2
            && RtlEqualMemory(
                core::ptr::addr_of!((*Descriptor).bString) as *const core::ffi::c_void,
                Stored as *const core::ffi::c_void,
                StoredLength as usize,
            ) != false
        {
            return TRUE;
        }

        DPRINT1!("Device %p came back with a different serial number\n", Child);
        return FALSE;
    }
}

impl HubFailureId {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubIdSink {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubIdText {
    pub unsafe fn Format(&mut self, Format: PCWSTR) {
        let this_: *mut Self = self;
        let mut Args: va_list = core::mem::zeroed();

        va_start!(core::ptr::addr_of_mut!(Args), Format);
        (*this_).Status = RtlStringCbVPrintfW(
            core::ptr::addr_of_mut!((*this_).Buffer) as *mut WCHAR,
            core::mem::size_of::<[WCHAR; 128]>() as usize,
            Format,
            Args,
        );
        va_end!(core::ptr::addr_of_mut!(Args));
    }
    pub unsafe fn Set(&mut self, Text: PCWSTR) {
        let this_: *mut Self = self;
        (*this_).Status = RtlStringCbCopyW((*this_).Buffer.as_mut_ptr(), core::mem::size_of::<[WCHAR; 128]>(), Text);
    }
    pub unsafe fn Append(&mut self, Text: PCWSTR) {
        let this_: *mut Self = self;
        if NT_SUCCESS!((*this_).Status) {
            (*this_).Status = RtlStringCbCatW(
                (*this_).Buffer.as_mut_ptr(),
                core::mem::size_of::<[WCHAR; 128]>(),
                Text,
            );
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
