use crate::msi::action::msi_build_icon_path;
use crate::msi::action::msi_create_component_advertise_string;
use crate::msi::action::msi_get_feature_action;
use crate::msi::action::msi_get_loaded_component;
use crate::msi::action::msi_get_loaded_feature;
use crate::msi::action::msi_get_loaded_file;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_063C5BEF1DCE: [u16; 51] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0045, 0x0078, 0x0074, 0x0065, 0x006E,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052,
    0x0045, 0x0020, 0x0060, 0x0045, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069,
    0x006F, 0x006E, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027,
    0x0000,
];
pub static RUSTCONV_WSTR_0A96F64E017E: [u16; 17] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x0061, 0x0063, 0x0074, 0x0069, 0x0076,
    0x0065, 0x0020, 0x0055, 0x0073, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_0C71B3CB5580: [u16; 8] = [0x0063u16, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_11E69CDE1CB3: [u16; 22] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0045, 0x0078,
    0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0049, 0x006E, 0x0066,
    0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_13C5186139DB: [u16; 9] = [0x006Fu16, 0x006C, 0x0065, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_1684E10E6D5C: [u16; 18] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0043, 0x006C,
    0x0061, 0x0073, 0x0073, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_177B8D445B07: [u16; 45] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0067, 0x0049,
    0x0064, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x0050, 0x0072, 0x006F, 0x0067, 0x0049, 0x0064, 0x0060, 0x0020, 0x003D, 0x0020,
    0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_185A343F6DAC: [u16; 24] = [
    0x0055u16, 0x006E, 0x0072, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072,
    0x0045, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0049,
    0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_1B1C4BE4DBC1: [u16; 43] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043,
    0x004C, 0x0053, 0x0049, 0x0044, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025,
    0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_307083B6446A: [u16; 48] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0049, 0x004D, 0x0045, 0x0060,
    0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043, 0x006F,
    0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x0054, 0x0079, 0x0070, 0x0065, 0x0060,
    0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_32F035306885: [u16; 10] = [0x0045u16, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_348BAC0DB4BA: [u16; 26] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0045, 0x0078, 0x0074, 0x0065, 0x006E,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_354C74A284AD: [u16; 6] = [0x0041u16, 0x0070, 0x0070, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_380C917CBB60: [u16; 20] = [
    0x0055u16, 0x006E, 0x0072, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072,
    0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_3BE8B25B7ED1: [u16; 12] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0049, 0x0063, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_43E93F50DD58: [u16; 19] = [
    0x0055u16, 0x006E, 0x0072, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072,
    0x004D, 0x0049, 0x004D, 0x0045, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_444D5BC3B66D: [u16; 21] = [
    0x0055u16, 0x006E, 0x0072, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072,
    0x0050, 0x0072, 0x006F, 0x0067, 0x0049, 0x0064, 0x0049, 0x006E, 0x0066, 0x006F,
    0x0000,
];
pub static RUSTCONV_WSTR_51F7120F8A98: [u16; 13] = [
    0x0044u16, 0x006C, 0x006C, 0x0053, 0x0075, 0x0072, 0x0072, 0x006F, 0x0067, 0x0061,
    0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_5391E3E4A532: [u16; 17] = [
    0x0052u16, 0x0065, 0x006D, 0x006F, 0x0074, 0x0065, 0x0053, 0x0065, 0x0072, 0x0076,
    0x0065, 0x0072, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_54E2098886DA: [u16; 13] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x0020, 0x0054, 0x0079,
    0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_579B60F638A7: [u16; 21] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0056, 0x0065, 0x0072, 0x0062, 0x0060,
    0x0000,
];
pub static RUSTCONV_WSTR_5A678EDEDA13: [u16; 18] = [
    0x0041u16, 0x0063, 0x0074, 0x0069, 0x0076, 0x0061, 0x0074, 0x0065, 0x0041, 0x0074,
    0x0053, 0x0074, 0x006F, 0x0072, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_754138617652: [u16; 10] = [0x0046u16, 0x0069, 0x006C, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_77E570566DD6: [u16; 28] = [
    0x004Du16, 0x0049, 0x004D, 0x0045, 0x005C, 0x0044, 0x0061, 0x0074, 0x0061, 0x0062,
    0x0061, 0x0073, 0x0065, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E,
    0x0074, 0x0020, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_78F82EADBB07: [u16; 13] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069,
    0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_81FA7975B18D: [u16; 18] = [
    0x0053u16, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x0050, 0x0061, 0x0072,
    0x0061, 0x006D, 0x0065, 0x0074, 0x0065, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_8746DF4A1BAC: [u16; 22] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073,
    0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_89E3C2C9E5FD: [u16; 7] = [0x0050u16, 0x0072, 0x006F, 0x0067, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_8D4CD219A817: [u16; 2] = [0x0059u16, 0x0000];
pub static RUSTCONV_WSTR_8D71B3FAAB82: [u16; 2] = [0x0020u16, 0x0000];
pub static RUSTCONV_WSTR_8EFF46569AE7: [u16; 6] = [0x0025u16, 0x0073, 0x002C, 0x0025, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_9175CCA1F156: [u16; 43] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0041, 0x0070, 0x0070, 0x0049, 0x0064,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0041,
    0x0070, 0x0070, 0x0049, 0x0064, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025,
    0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_9896841D0A6A: [u16; 5] = [0x0022u16, 0x0025, 0x0073, 0x0022, 0x0000];
pub static RUSTCONV_WSTR_9C0CDFFB216F: [u16; 10] = [0x006Fu16, 0x006C, 0x0065, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_A01ABEBDC604: [u16; 33] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0043, 0x006F,
    0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x0054, 0x0079, 0x0070, 0x0065, 0x0060,
    0x0020, 0x0046, 0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0049, 0x004D,
    0x0045, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_A147A634A05B: [u16; 8] = [0x0022u16, 0x0025, 0x0073, 0x0022, 0x0020, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_A54A168A0039: [u16; 6] = [0x0052u16, 0x0075, 0x006E, 0x0041, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_ACF3C6D9D0B3: [u16; 7] = [0x005Cu16, 0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_ADCAD93DC8E2: [u16; 25] = [
    0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0049, 0x006E, 0x0064,
    0x0065, 0x0070, 0x0065, 0x006E, 0x0064, 0x0065, 0x006E, 0x0074, 0x0050, 0x0072,
    0x006F, 0x0067, 0x0049, 0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_B979E258A02F: [u16; 10] = [0x005Cu16, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x004E, 0x0065, 0x0077, 0x0000];
pub static RUSTCONV_WSTR_BA319AFA0CE8: [u16; 19] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0050, 0x0072,
    0x006F, 0x0067, 0x0049, 0x0064, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_CE3709F1C7C0: [u16; 7] = [0x0043u16, 0x0075, 0x0072, 0x0056, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_CE60A4EB6FB9: [u16; 16] = [
    0x0049u16, 0x006E, 0x0070, 0x0072, 0x006F, 0x0063, 0x0048, 0x0061, 0x006E, 0x0064,
    0x006C, 0x0065, 0x0072, 0x0033, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_D36FCED07038: [u16; 17] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x004D, 0x0049,
    0x004D, 0x0045, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_E883B32557D4: [u16; 14] = [
    0x0049u16, 0x006E, 0x0070, 0x0072, 0x006F, 0x0063, 0x0048, 0x0061, 0x006E, 0x0064,
    0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_ED824B9BB7D1: [u16; 30] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0050, 0x0072,
    0x006F, 0x0067, 0x0049, 0x0064, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F, 0x004D,
    0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0067, 0x0049, 0x0064, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_EE89605B31B0: [u16; 6] = [0x0073u16, 0x0068, 0x0065, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_FA6F638E7F5A: [u16; 15] = [
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0025,
    0x0073, 0x005C, 0x0025, 0x0064, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// File-scope preamble of classes.c contributes no Rust declarations.
// WINE_DEFAULT_DEBUG_CHANNEL(msi) is a tracing-channel macro, handled by the crate's DPRINT macros.
// The three static prototypes (load_given_progid, load_given_class, load_given_extension) are
// forward declarations only; their definitions are translated as functions elsewhere.

unsafe extern "C" fn load_appid(
    mut package: *mut MSIPACKAGE,
    mut row: *mut MSIRECORD,
) -> *mut MSIAPPID {
    let mut buffer: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut appid: *mut MSIAPPID = core::ptr::null_mut::<MSIAPPID>();
    appid = calloc((1 as size_t) as _, (core::mem::size_of::<MSIAPPID>() as size_t) as _) as *mut MSIAPPID;
    if appid.is_null() {
        return core::ptr::null_mut::<MSIAPPID>();
    }
    (*appid).AppID = msi_dup_record_field(row, 1 as INT) as LPWSTR;
    WINE_TRACE!("loading appid %s\n", debugstr_w((*appid).AppID as *const WCHAR));
    buffer = MSI_RecordGetString(row, 2 as UINT) as LPCWSTR;
    deformat_string(package, buffer, core::ptr::addr_of_mut!((*appid).RemoteServerName));
    (*appid).LocalServer = msi_dup_record_field(row, 3 as INT) as LPWSTR;
    (*appid).ServiceParameters = msi_dup_record_field(row, 4 as INT) as LPWSTR;
    (*appid).DllSurrogate = msi_dup_record_field(row, 5 as INT) as LPWSTR;
    (*appid).ActivateAtStorage =
        (MSI_RecordIsNull(row, 6 as UINT) == 0) as ::core::ffi::c_int as BOOL;
    (*appid).RunAsInteractiveUser =
        (MSI_RecordIsNull(row, 7 as UINT) == 0) as ::core::ffi::c_int as BOOL;
    list_add_tail(core::ptr::addr_of_mut!((*package).appids), core::ptr::addr_of_mut!((*appid).entry));
    return appid;
}

unsafe extern "C" fn load_given_appid(package: *mut MSIPACKAGE, name: LPCWSTR) -> *mut MSIAPPID {
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut appid: *mut MSIAPPID = core::ptr::null_mut();

    if name.is_null() {
        return core::ptr::null_mut();
    }

    /* check for appids already loaded */
    appid = ((*package).appids.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSIAPPID, entry) as isize))
        as *mut MSIAPPID;
    while core::ptr::addr_of_mut!((*appid).entry) != core::ptr::addr_of_mut!((*package).appids) {
        if wcsicmp((*appid).AppID as *const u16, name) == 0 {
            return appid;
        }
        appid = ((*appid).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSIAPPID, entry) as isize))
            as *mut MSIAPPID;
    }

    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_9175CCA1F156.as_ptr(), name);
    if row.is_null() {
        return core::ptr::null_mut();
    }

    appid = load_appid(package, row);
    msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    return appid;
}

unsafe extern "C" fn load_progid(package: *mut MSIPACKAGE, row: *mut MSIRECORD) -> *mut MSIPROGID {
    let mut progid: *mut MSIPROGID = core::ptr::null_mut();
    let mut buffer: LPCWSTR = core::ptr::null();

    /* fill in the data */

    progid = calloc(1, (core::mem::size_of::<MSIPROGID>()) as _) as *mut MSIPROGID;
    if progid.is_null() {
        return core::ptr::null_mut();
    }

    list_add_tail(&raw mut (*package).progids, &raw mut (*progid).entry);

    (*progid).ProgID = msi_dup_record_field(row, 1) as LPWSTR;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("loading progid %s\n", debugstr_w((*progid).ProgID as *const WCHAR));
    }

    buffer = MSI_RecordGetString(row, 2) as LPCWSTR;
    (*progid).Parent = load_given_progid(package, buffer);
    if (*progid).Parent.is_null() && !buffer.is_null() {
        FIXME!("Unknown parent ProgID %s\n", debugstr_w(buffer as *const WCHAR));
    }

    buffer = MSI_RecordGetString(row, 3) as LPCWSTR;
    (*progid).Class = load_given_class(package, buffer);
    if (*progid).Class.is_null() && !buffer.is_null() {
        FIXME!("Unknown class %s\n", debugstr_w(buffer as *const WCHAR));
    }

    (*progid).Description = msi_dup_record_field(row, 4) as LPWSTR;

    if MSI_RecordIsNull(row, 6) == 0
    {
        let mut icon_index: INT = MSI_RecordGetInteger(row, 6) as INT;
        let mut FileName: LPCWSTR = MSI_RecordGetString(row, 5) as LPCWSTR;
        let mut FilePath: LPWSTR = core::ptr::null_mut();

        FilePath = msi_build_icon_path(package, FileName as *const WCHAR) as LPWSTR;

        (*progid).IconPath = malloc(
            (wcslen(FilePath as *const WCHAR) as size_t + 10)
                * core::mem::size_of::<WCHAR>(),
        ) as LPWSTR;
        swprintf(
            (*progid).IconPath as *mut wchar_t,
            (lstrlenW(FilePath as LPCWSTR) as size_t + 10),
            RUSTCONV_WSTR_8EFF46569AE7.as_ptr(),
            FilePath,
            icon_index,
        );
        free(FilePath as *mut ::core::ffi::c_void);
    } else {
        buffer = MSI_RecordGetString(row, 5) as LPCWSTR;
        if !buffer.is_null() {
            (*progid).IconPath = msi_build_icon_path(package, buffer as *const WCHAR) as LPWSTR;
        }
    }

    (*progid).CurVer = core::ptr::null_mut();
    (*progid).VersionInd = core::ptr::null_mut();

    /* if we have a parent then we may be that parents CurVer */
    if !(*progid).Parent.is_null() && (*progid).Parent != progid {
        let mut parent: *mut MSIPROGID = (*progid).Parent;

        while !(*parent).Parent.is_null() && (*parent).Parent != parent {
            parent = (*parent).Parent;
        }

        /* FIXME: need to determine if we are really the CurVer */

        (*progid).CurVer = parent;
        (*parent).VersionInd = progid;
    }

    return progid;
}

unsafe extern "C" fn load_given_progid(package: *mut MSIPACKAGE, name: LPCWSTR) -> *mut MSIPROGID {
    let mut progid: *mut MSIPROGID = core::ptr::null_mut();
    let mut row: *mut MSIRECORD = core::ptr::null_mut();

    if name.is_null() {
        return core::ptr::null_mut();
    }

    /* check for progids already loaded */
    progid = ((*package).progids.next as *mut u8)
        .sub(core::mem::offset_of!(MSIPROGID, entry)) as *mut MSIPROGID;
    while &raw mut (*progid).entry != &raw mut (*package).progids {
        if wcsicmp((*progid).ProgID as *const u16, name) == 0 {
            return progid;
        }
        progid = ((*progid).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIPROGID, entry)) as *mut MSIPROGID;
    }

    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_177B8D445B07.as_ptr(), name);
    if row.is_null() {
        return core::ptr::null_mut();
    }

    progid = load_progid(package, row);
    msiobj_release(&raw mut (*row).hdr);
    return progid;
}

unsafe extern "C" fn load_class(package: *mut MSIPACKAGE, row: *mut MSIRECORD) -> *mut MSICLASS {
    let mut cls: *mut MSICLASS;
    let mut i: DWORD;
    let mut buffer: LPCWSTR;

    /* fill in the data */

    cls = calloc(1, (core::mem::size_of::<MSICLASS>()) as _) as *mut MSICLASS;
    if cls.is_null() {
        return core::ptr::null_mut();
    }

    list_add_tail(&raw mut (*package).classes, &raw mut (*cls).entry);

    (*cls).clsid = msi_dup_record_field(row, 1) as LPWSTR;

    (*cls).Context = msi_dup_record_field(row, 2) as LPWSTR;
    buffer = MSI_RecordGetString(row, 3) as LPCWSTR;
    (*cls).Component = msi_get_loaded_component(package, buffer as *const WCHAR);

    (*cls).ProgIDText = msi_dup_record_field(row, 4) as LPWSTR;
    (*cls).ProgID = load_given_progid(package, (*cls).ProgIDText as LPCWSTR);

    (*cls).Description = msi_dup_record_field(row, 5) as LPWSTR;

    buffer = MSI_RecordGetString(row, 6) as LPCWSTR;
    if !buffer.is_null() {
        (*cls).AppID = load_given_appid(package, buffer);
    }

    (*cls).FileTypeMask = msi_dup_record_field(row, 7) as LPWSTR;

    if MSI_RecordIsNull(row, 9) == 0 {
        let mut icon_index: INT = MSI_RecordGetInteger(row, 9) as INT;
        let mut FileName: LPCWSTR = MSI_RecordGetString(row, 8) as LPCWSTR;
        let mut FilePath: LPWSTR = core::ptr::null_mut();

        FilePath = msi_build_icon_path(package, FileName as *const WCHAR) as LPWSTR;

        (*cls).IconPath = malloc(
            (wcslen(FilePath as *const WCHAR) + 5)
                * core::mem::size_of::<WCHAR>(),
        ) as LPWSTR;
        swprintf(
            (*cls).IconPath as *mut WCHAR,
            (lstrlenW(FilePath as LPCWSTR) + 5) as usize,
            RUSTCONV_WSTR_8EFF46569AE7.as_ptr(),
            FilePath,
            icon_index,
        );
        free(FilePath as *mut core::ffi::c_void);
    } else {
        buffer = MSI_RecordGetString(row, 8) as LPCWSTR;
        if !buffer.is_null() {
            (*cls).IconPath = msi_build_icon_path(package, buffer as *const WCHAR) as LPWSTR;
        }
    }

    if MSI_RecordIsNull(row, 10) == 0 {
        i = MSI_RecordGetInteger(row, 10) as DWORD;
        if i != MSI_NULL_INTEGER && i > 0 && i < 4 {
            match i {
                1 => {
                    (*cls).DefInprocHandler = wcsdup(RUSTCONV_WSTR_13C5186139DB.as_ptr()) as LPWSTR;
                }
                2 => {
                    (*cls).DefInprocHandler32 = wcsdup(RUSTCONV_WSTR_9C0CDFFB216F.as_ptr()) as LPWSTR;
                }
                3 => {
                    (*cls).DefInprocHandler = wcsdup(RUSTCONV_WSTR_13C5186139DB.as_ptr()) as LPWSTR;
                    (*cls).DefInprocHandler32 = wcsdup(RUSTCONV_WSTR_9C0CDFFB216F.as_ptr()) as LPWSTR;
                }
                _ => {}
            }
        } else {
            (*cls).DefInprocHandler32 = msi_dup_record_field(row, 10) as LPWSTR;
            msi_reduce_to_long_filename((*cls).DefInprocHandler32 as *mut WCHAR);
        }
    }

    buffer = MSI_RecordGetString(row, 11) as LPCWSTR;
    deformat_string(package, buffer, &raw mut (*cls).Argument);

    buffer = MSI_RecordGetString(row, 12) as LPCWSTR;
    (*cls).Feature = msi_get_loaded_feature(package, buffer as *const WCHAR);

    (*cls).Attributes = MSI_RecordGetInteger(row, 13) as INT;
    (*cls).action = INSTALLSTATE_UNKNOWN;
    return cls;
}

unsafe extern "C" fn load_given_class(package: *mut MSIPACKAGE, classid: LPCWSTR) -> *mut MSICLASS {
    let mut cls: *mut MSICLASS;
    let mut row: *mut MSIRECORD;

    if classid.is_null() {
        return core::ptr::null_mut();
    }

    /* check for classes already loaded */
    cls = ((*package).classes.next as *mut u8).offset(
        -(core::mem::offset_of!(MSICLASS, entry) as isize),
    ) as *mut MSICLASS;
    while &raw mut (*cls).entry != &raw mut (*package).classes {
        if wcsicmp((*cls).clsid as *const u16, classid) == 0 {
            return cls;
        }
        cls = ((*cls).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSICLASS, entry) as isize),
        ) as *mut MSICLASS;
    }

    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_1B1C4BE4DBC1.as_ptr(), classid);
    if row.is_null() {
        return core::ptr::null_mut();
    }

    cls = load_class(package, row);
    msiobj_release(&raw mut (*row).hdr);
    return cls;
}

unsafe extern "C" fn load_mime(package: *mut MSIPACKAGE, row: *mut MSIRECORD) -> *mut MSIMIME {
    let mut extension: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut mt: *mut MSIMIME = core::ptr::null_mut::<MSIMIME>();

    /* fill in the data */

    mt = calloc((1 as size_t) as _, (core::mem::size_of::<MSIMIME>() as size_t) as _) as *mut MSIMIME;
    if mt.is_null() {
        return mt;
    }

    (*mt).ContentType = msi_dup_record_field(row, 1 as INT) as LPWSTR;
    TRACE!("loading mime %s\n", debugstr_w((*mt).ContentType as *const WCHAR));

    extension = MSI_RecordGetString(row, 2 as UINT) as LPCWSTR;
    (*mt).Extension = load_given_extension(package, extension);
    (*mt).suffix = wcsdup(extension as *const wchar_t) as LPWSTR;

    (*mt).clsid = msi_dup_record_field(row, 3 as INT) as LPWSTR;
    (*mt).Class = load_given_class(package, (*mt).clsid as LPCWSTR);

    list_add_tail(core::ptr::addr_of_mut!((*package).mimes), core::ptr::addr_of_mut!((*mt).entry));

    return mt;
}

unsafe extern "C" fn load_given_mime(
    package: *mut MSIPACKAGE,
    mime: LPCWSTR,
) -> *mut MSIMIME {
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut mt: *mut MSIMIME = core::ptr::null_mut();

    if mime.is_null() {
        return core::ptr::null_mut();
    }

    /* check for mime already loaded */
    mt = ((*package).mimes.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIMIME, entry) as isize),
    ) as *mut MSIMIME;
    while &raw mut (*mt).entry != &raw mut (*package).mimes {
        if wcsicmp((*mt).ContentType, mime) == 0 {
            return mt;
        }
        mt = ((*mt).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIMIME, entry) as isize),
        ) as *mut MSIMIME;
    }

    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_307083B6446A.as_ptr(), mime);
    if row.is_null() {
        return core::ptr::null_mut();
    }

    mt = load_mime(package, row);
    msiobj_release(&raw mut (*row).hdr);
    return mt;
}

unsafe extern "C" fn load_extension(
    package: *mut MSIPACKAGE,
    row: *mut MSIRECORD,
) -> *mut MSIEXTENSION {
    let mut ext: *mut MSIEXTENSION = core::ptr::null_mut();
    let mut buffer: LPCWSTR = core::ptr::null();

    /* fill in the data */

    ext = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<MSIEXTENSION>() as size_t) as _,
    ) as *mut MSIEXTENSION;
    if ext.is_null() {
        return core::ptr::null_mut();
    }

    list_init(core::ptr::addr_of_mut!((*ext).verbs));

    list_add_tail(
        core::ptr::addr_of_mut!((*package).extensions),
        core::ptr::addr_of_mut!((*ext).entry),
    );

    (*ext).Extension = msi_dup_record_field(row, 1 as INT) as LPWSTR;

    WINE_TRACE!("loading extension %s\n", debugstr_w((*ext).Extension as *const WCHAR));

    buffer = MSI_RecordGetString(row, 2 as UINT) as LPCWSTR;
    (*ext).Component = msi_get_loaded_component(package, buffer as *const WCHAR);

    (*ext).ProgIDText = msi_dup_record_field(row, 3 as INT) as LPWSTR;
    (*ext).ProgID = load_given_progid(package, (*ext).ProgIDText as LPCWSTR);

    buffer = MSI_RecordGetString(row, 4 as UINT) as LPCWSTR;
    (*ext).Mime = load_given_mime(package, buffer);

    buffer = MSI_RecordGetString(row, 5 as UINT) as LPCWSTR;
    (*ext).Feature = msi_get_loaded_feature(package, buffer as *const WCHAR);
    (*ext).action = INSTALLSTATE_UNKNOWN;
    return ext;
}

unsafe extern "C" fn load_given_extension(package: *mut MSIPACKAGE, mut name: LPCWSTR) -> *mut MSIEXTENSION {
    let mut ext: *mut MSIEXTENSION = core::ptr::null_mut();
    let mut row: *mut MSIRECORD = core::ptr::null_mut();

    if name.is_null() {
        return core::ptr::null_mut();
    }

    if *name.offset(0 as isize) as i32 == '.' as i32 {
        name = name.offset(1);
    }

    /* check for extensions already loaded */
    ext = ((*package).extensions.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSIEXTENSION, entry) as isize))
        as *mut MSIEXTENSION;
    while &raw mut (*ext).entry != &raw mut (*package).extensions {
        if wcsicmp((*ext).Extension, name) == 0 {
            return ext;
        }
        ext = ((*ext).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSIEXTENSION, entry) as isize))
            as *mut MSIEXTENSION;
    }

    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_063C5BEF1DCE.as_ptr(), name);
    if row.is_null() {
        return core::ptr::null_mut();
    }

    ext = load_extension(package, row);
    msiobj_release(&raw mut (*row).hdr);
    return ext;
}

unsafe extern "C" fn iterate_load_verb(row: *mut MSIRECORD, param: LPVOID) -> UINT {
    let mut package = param as *mut MSIPACKAGE;
    let mut verb: *mut MSIVERB;
    let mut buffer: LPCWSTR;
    let mut extension: *mut MSIEXTENSION;

    buffer = MSI_RecordGetString(row, 1) as LPCWSTR;
    extension = load_given_extension(package, buffer);
    if extension.is_null() {
        ERR!("Verb unable to find loaded extension %s\n", debugstr_w(buffer));
        return ERROR_SUCCESS;
    }

    /* fill in the data */

    verb = calloc(1, (core::mem::size_of::<MSIVERB>()) as _) as *mut MSIVERB;
    if verb.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    (*verb).Verb = msi_dup_record_field(row, 2) as LPWSTR;

    (*verb).Sequence = MSI_RecordGetInteger(row, 3) as INT;

    buffer = MSI_RecordGetString(row, 4) as LPCWSTR;
    deformat_string(package, buffer, core::ptr::addr_of_mut!((*verb).Command));

    buffer = MSI_RecordGetString(row, 5) as LPCWSTR;
    deformat_string(package, buffer, core::ptr::addr_of_mut!((*verb).Argument));

    /* associate the verb with the correct extension */
    list_add_tail(core::ptr::addr_of_mut!((*extension).verbs), core::ptr::addr_of_mut!((*verb).entry));

    return ERROR_SUCCESS;
}

unsafe extern "C" fn iterate_all_classes(mut rec: *mut MSIRECORD, mut param: LPVOID) -> UINT {
    let mut comp: *mut MSICOMPONENT = ::core::ptr::null_mut::<MSICOMPONENT>();
    let mut clsid: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut context: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut buffer: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut cls: *mut MSICLASS = ::core::ptr::null_mut::<MSICLASS>();
    let mut match_0: BOOL = (FALSE) as BOOL;
    clsid = MSI_RecordGetString(rec, 1 as UINT) as LPCWSTR;
    context = MSI_RecordGetString(rec, 2 as UINT) as LPCWSTR;
    buffer = MSI_RecordGetString(rec, 3 as UINT) as LPCWSTR;
    comp = msi_get_loaded_component(package, buffer as *const WCHAR);
    cls = ((*package).classes.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSICLASS, entry) as isize),
    ) as *mut MSICLASS;
    while &raw mut (*cls).entry != &raw mut (*package).classes {
        if !(wcsicmp(clsid as *const wchar_t, (*cls).clsid as *const wchar_t) != 0) {
            if !(wcscmp(context as *const wchar_t, (*cls).Context as *const wchar_t) != 0) {
                if comp == (*cls).Component {
                    match_0 = (TRUE) as BOOL;
                    break;
                }
            }
        }
        cls = ((*cls).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSICLASS, entry) as isize),
        ) as *mut MSICLASS;
    }
    if match_0 == 0 {
        load_class(package, rec);
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn load_all_classes(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut rc: UINT = 0;
    rc = MSI_DatabaseOpenViewW(
        (*package).db,
        RUSTCONV_WSTR_8746DF4A1BAC.as_ptr(),
        &raw mut view,
    );
    if rc != ERROR_SUCCESS as UINT {
        return ERROR_SUCCESS as UINT;
    }
    rc = MSI_IterateRecords(
        view,
        core::ptr::null_mut::<DWORD>(),
        Some(iterate_all_classes as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(&raw mut (*view).hdr);
    return rc;
}

unsafe extern "C" fn iterate_all_extensions(rec: *mut MSIRECORD, param: LPVOID) -> UINT {
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    let mut buffer: LPCWSTR = core::ptr::null();
    let mut extension: LPCWSTR = core::ptr::null();
    let package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut match_0: BOOL = (FALSE) as BOOL;
    let mut ext: *mut MSIEXTENSION = core::ptr::null_mut();

    extension = MSI_RecordGetString(rec, 1) as LPCWSTR;
    buffer = MSI_RecordGetString(rec, 2) as LPCWSTR;
    comp = msi_get_loaded_component(package, buffer as *const WCHAR);

    ext = ((*package).extensions.next as *mut u8).sub(
        core::mem::offset_of!(MSIEXTENSION, entry),
    ) as *mut MSIEXTENSION;
    while core::ptr::addr_of_mut!((*ext).entry) != core::ptr::addr_of_mut!((*package).extensions) {
        if wcsicmp(extension, (*ext).Extension) == 0 {
            if comp == (*ext).Component {
                match_0 = (TRUE) as BOOL;
                break;
            }
        }
        ext = ((*ext).entry.next as *mut u8).sub(
            core::mem::offset_of!(MSIEXTENSION, entry),
        ) as *mut MSIEXTENSION;
    }

    if match_0 == 0 {
        load_extension(package, rec);
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn load_all_extensions(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT = 0;
    rc = MSI_DatabaseOpenViewW(
        (*package).db,
        RUSTCONV_WSTR_348BAC0DB4BA.as_ptr(),
        core::ptr::addr_of_mut!(view),
    );
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(iterate_all_extensions as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rc;
}

unsafe extern "C" fn iterate_all_progids(rec: *mut MSIRECORD, param: LPVOID) -> UINT {
    let buffer: LPCWSTR;
    let package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    buffer = MSI_RecordGetString(rec, 1) as LPCWSTR;
    load_given_progid(package, buffer);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn load_all_progids(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT;

    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_ED824B9BB7D1.as_ptr() as *const u16 as LPCWSTR, &mut view as *mut *mut MSIQUERY);
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(view, core::ptr::null_mut(), Some(iterate_all_progids), package as LPVOID);
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    rc
}

unsafe extern "C" fn load_all_verbs(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT;

    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_579B60F638A7.as_ptr(), &mut view);
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(view, core::ptr::null_mut(), Some(iterate_load_verb), package as LPVOID);
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rc;
}

unsafe extern "C" fn iterate_all_mimes(rec: *mut MSIRECORD, param: LPVOID) -> UINT {
    let mut buffer: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    buffer = MSI_RecordGetString(rec, 1 as UINT) as LPCWSTR;
    load_given_mime(package, buffer);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn load_all_mimes(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT;
    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_A01ABEBDC604.as_ptr() as LPCWSTR, &raw mut view);
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(view, core::ptr::null_mut(), Some(iterate_all_mimes), package as LPVOID);
    msiobj_release(&raw mut (*view).hdr);
    return rc;
}

unsafe extern "C" fn load_classes_and_such(mut package: *mut MSIPACKAGE) -> UINT {
    let mut r: UINT = 0;

    TRACE!("Loading all the class info and related tables\n");

    /* check if already loaded */
    if list_empty(core::ptr::addr_of_mut!((*package).classes)) == 0
        || list_empty(core::ptr::addr_of_mut!((*package).mimes)) == 0
        || list_empty(core::ptr::addr_of_mut!((*package).extensions)) == 0
        || list_empty(core::ptr::addr_of_mut!((*package).progids)) == 0
    {
        return ERROR_SUCCESS;
    }

    r = load_all_classes(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    r = load_all_extensions(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    r = load_all_progids(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    /* these loads must come after the other loads */
    r = load_all_verbs(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    return load_all_mimes(package);
}

unsafe extern "C" fn register_appid(appid: *const MSIAPPID, app: LPCWSTR) -> UINT {
    let mut hkey2: HKEY = core::ptr::null_mut();
    let mut hkey3: HKEY = core::ptr::null_mut();

    RegCreateKeyW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_354C74A284AD.as_ptr(), core::ptr::addr_of_mut!(hkey2));
    RegCreateKeyW(hkey2, (*appid).AppID, core::ptr::addr_of_mut!(hkey3));
    RegCloseKey(hkey2);
    msi_reg_set_val_str(hkey3, core::ptr::null_mut(), app);

    if !(*appid).RemoteServerName.is_null() {
        msi_reg_set_val_str(hkey3, RUSTCONV_WSTR_5391E3E4A532.as_ptr(), (*appid).RemoteServerName);
    }

    if !(*appid).LocalServer.is_null() {
        msi_reg_set_val_str(hkey3, RUSTCONV_WSTR_78F82EADBB07.as_ptr(), (*appid).LocalServer);
    }

    if !(*appid).ServiceParameters.is_null() {
        msi_reg_set_val_str(hkey3, RUSTCONV_WSTR_81FA7975B18D.as_ptr(), (*appid).ServiceParameters);
    }

    if !(*appid).DllSurrogate.is_null() {
        msi_reg_set_val_str(hkey3, RUSTCONV_WSTR_51F7120F8A98.as_ptr(), (*appid).DllSurrogate);
    }

    if (*appid).ActivateAtStorage != 0 {
        msi_reg_set_val_str(hkey3, RUSTCONV_WSTR_5A678EDEDA13.as_ptr(), RUSTCONV_WSTR_8D4CD219A817.as_ptr());
    }

    if (*appid).RunAsInteractiveUser != 0 {
        msi_reg_set_val_str(hkey3, RUSTCONV_WSTR_A54A168A0039.as_ptr(), RUSTCONV_WSTR_0A96F64E017E.as_ptr());
    }

    RegCloseKey(hkey3);
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RegisterClassInfo(mut package: *mut MSIPACKAGE) -> UINT {
    let mut access: REGSAM = KEY_ALL_ACCESS as REGSAM;
    let mut uirow: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut hkey: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut hkey2: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut hkey3: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut cls: *mut MSICLASS = ::core::ptr::null_mut::<MSICLASS>();
    let mut r: UINT = 0;
    if (*package).script as ::core::ffi::c_int == SCRIPT_NONE as ::core::ffi::c_int {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as ::core::ffi::c_int as UINT,
            RUSTCONV_WSTR_1684E10E6D5C.as_ptr(),
        );
    }
    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    if (*package).platform as ::core::ffi::c_uint
        == PLATFORM_INTEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        access |= KEY_WOW64_32KEY as REGSAM;
    } else {
        access |= KEY_WOW64_64KEY as REGSAM;
    }
    if RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        0 as DWORD,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
        access,
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        &raw mut hkey,
        ::core::ptr::null_mut::<DWORD>(),
    ) != 0
    {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    cls = ((*package).classes.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSICLASS, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut MSICLASS;
    while &raw mut (*cls).entry != &raw mut (*package).classes {
        let mut comp: *mut MSICOMPONENT = ::core::ptr::null_mut::<MSICOMPONENT>();
        let mut file: *mut MSIFILE = ::core::ptr::null_mut::<MSIFILE>();
        let mut size: DWORD = 0;
        let mut argument: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
        let mut feature: *mut MSIFEATURE = ::core::ptr::null_mut::<MSIFEATURE>();
        comp = (*cls).Component;
        if !comp.is_null() {
            if (*comp).Enabled == 0 {
                WINE_TRACE!("component is disabled\n");
            } else {
                feature = (*cls).Feature;
                if !feature.is_null() {
                    (*feature).Action = msi_get_feature_action(package, feature);
                    if (*feature).Action as ::core::ffi::c_int
                        != INSTALLSTATE_LOCAL as ::core::ffi::c_int
                        && (*feature).Action as ::core::ffi::c_int
                            != INSTALLSTATE_ADVERTISED as ::core::ffi::c_int
                    {
                        WINE_TRACE!("feature %s not scheduled for installation, skipping registration of class %s\n", debugstr_w((*feature).Feature as *const WCHAR), debugstr_w((*cls).clsid as *const WCHAR));
                    } else if (*comp).KeyPath.is_null() || {
                        file = msi_get_loaded_file(package, (*comp).KeyPath);
                        file.is_null()
                    } {
                        WINE_TRACE!("COM server not provided, skipping class %s\n", debugstr_w((*cls).clsid as *const WCHAR));
                    } else {
                        WINE_TRACE!("Registering class %s (%p)\n", debugstr_w((*cls).clsid as *const WCHAR), cls);
                        (*cls).action = INSTALLSTATE_LOCAL as _;
                        RegCreateKeyW(hkey, (*cls).clsid as LPCWSTR, &raw mut hkey2);
                        if !(*cls).Description.is_null() {
                            msi_reg_set_val_str(
                                hkey2,
                                ::core::ptr::null::<WCHAR>(),
                                (*cls).Description as LPCWSTR,
                            );
                        }
                        RegCreateKeyW(hkey2, (*cls).Context as LPCWSTR, &raw mut hkey3);
                        size = (lstrlenW((*file).TargetPath as LPCWSTR)
                            + 1 as ::core::ffi::c_int)
                            as DWORD;
                        if !(*cls).Argument.is_null() {
                            size = size.wrapping_add(
                                (lstrlenW((*cls).Argument as LPCWSTR)
                                    + 1 as ::core::ffi::c_int)
                                    as DWORD,
                            );
                        }
                        argument = malloc(
                            (size as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                        ) as LPWSTR;
                        lstrcpyW(argument, (*file).TargetPath as LPCWSTR);
                        if !(*cls).Argument.is_null() {
                            lstrcatW(argument, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr());
                            lstrcatW(argument, (*cls).Argument as LPCWSTR);
                        }
                        msi_reg_set_val_str(
                            hkey3,
                            ::core::ptr::null::<WCHAR>(),
                            argument as LPCWSTR,
                        );
                        free(argument as *mut ::core::ffi::c_void);
                        RegCloseKey(hkey3);
                        if !(*cls).ProgID.is_null() || !(*cls).ProgIDText.is_null() {
                            let mut progid: LPCWSTR = ::core::ptr::null::<WCHAR>();
                            if !(*cls).ProgID.is_null() {
                                progid = (*(*cls).ProgID).ProgID as LPCWSTR;
                            } else {
                                progid = (*cls).ProgIDText as LPCWSTR;
                            }
                            msi_reg_set_subkey_val(
                                hkey2,
                                RUSTCONV_WSTR_89E3C2C9E5FD.as_ptr(),
                                ::core::ptr::null::<WCHAR>(),
                                progid,
                            );
                            if !(*cls).ProgID.is_null() && !(*(*cls).ProgID).VersionInd.is_null() {
                                msi_reg_set_subkey_val(
                                    hkey2,
                                    RUSTCONV_WSTR_ADCAD93DC8E2.as_ptr(),
                                    ::core::ptr::null::<WCHAR>(),
                                    (*(*(*cls).ProgID).VersionInd).ProgID as LPCWSTR,
                                );
                            }
                        }
                        if !(*cls).AppID.is_null() {
                            let mut appid: *mut MSIAPPID = (*cls).AppID;
                            msi_reg_set_val_str(
                                hkey2,
                                RUSTCONV_WSTR_354C74A284AD.as_ptr(),
                                (*appid).AppID as LPCWSTR,
                            );
                            register_appid(appid, (*cls).Description as LPCWSTR);
                        }
                        if !(*cls).IconPath.is_null() {
                            msi_reg_set_subkey_val(
                                hkey2,
                                RUSTCONV_WSTR_3BE8B25B7ED1.as_ptr(),
                                ::core::ptr::null::<WCHAR>(),
                                (*cls).IconPath as LPCWSTR,
                            );
                        }
                        if !(*cls).DefInprocHandler.is_null() {
                            msi_reg_set_subkey_val(
                                hkey2,
                                RUSTCONV_WSTR_E883B32557D4.as_ptr(),
                                ::core::ptr::null::<WCHAR>(),
                                (*cls).DefInprocHandler as LPCWSTR,
                            );
                        }
                        if !(*cls).DefInprocHandler32.is_null() {
                            msi_reg_set_subkey_val(
                                hkey2,
                                RUSTCONV_WSTR_CE60A4EB6FB9.as_ptr(),
                                ::core::ptr::null::<WCHAR>(),
                                (*cls).DefInprocHandler32 as LPCWSTR,
                            );
                        }
                        RegCloseKey(hkey2);
                        if !(*cls).FileTypeMask.is_null() {
                            let mut ptr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                            let mut ptr2: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                            let mut keyname: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                            let mut index: INT = 0 as INT;
                            ptr = (*cls).FileTypeMask;
                            while !ptr.is_null() && *ptr as ::core::ffi::c_int != 0 {
                                ptr2 = wcschr(ptr, ';' as u16) as LPWSTR;
                                if !ptr2.is_null() {
                                    *ptr2 = 0 as WCHAR;
                                }
                                keyname = malloc(
                                    (core::mem::size_of_val(&[
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0025,
    0x0073, 0x005C, 0x0025, 0x0064, 0x0000,
]) as size_t)
                                        .wrapping_add(
                                            (wcslen((*cls).clsid as *const u16)
                                                as size_t)
                                                .wrapping_add(
                                                    3 as size_t,
                                                )
                                                .wrapping_mul(
                                                    ::core::mem::size_of::<WCHAR>() as size_t,
                                                ),
                                        ),
                                ) as LPWSTR;
                                swprintf(
                                    keyname,
                                    (lstrlenW(RUSTCONV_WSTR_FA6F638E7F5A.as_ptr())
                                        + lstrlenW((*cls).clsid as LPCWSTR)
                                        + 4 as ::core::ffi::c_int)
                                        as size_t,
                                    RUSTCONV_WSTR_FA6F638E7F5A.as_ptr(),
                                    (*cls).clsid,
                                    index,
                                );
                                msi_reg_set_subkey_val(
                                    HKEY_CLASSES_ROOT,
                                    keyname as LPCWSTR,
                                    ::core::ptr::null::<WCHAR>(),
                                    ptr as LPCWSTR,
                                );
                                free(keyname as *mut ::core::ffi::c_void);
                                if !ptr2.is_null() {
                                    ptr = ptr2.offset(1 as isize);
                                } else {
                                    ptr = ::core::ptr::null_mut::<WCHAR>();
                                }
                                index += 1;
                            }
                        }
                        uirow = MSI_CreateRecord(1 as UINT);
                        MSI_RecordSetStringW(
                            uirow,
                            1 as UINT,
                            (*cls).clsid as LPCWSTR,
                        );
                        MSI_ProcessMessage(
                            package,
                            INSTALLMESSAGE_ACTIONDATA as _,
                            uirow,
                        );
                        msiobj_release(&raw mut (*uirow).hdr);
                    }
                }
            }
        }
        cls = ((*cls).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSICLASS, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut MSICLASS;
    }
    RegCloseKey(hkey);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_UnregisterClassInfo(package: *mut MSIPACKAGE) -> UINT {
    let mut access: REGSAM = KEY_ALL_ACCESS as REGSAM;
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut cls: *mut MSICLASS = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut hkey2: HKEY = core::ptr::null_mut();
    let mut r: UINT = 0;

    if (*package).script as i32 == SCRIPT_NONE as i32 {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as UINT,
            RUSTCONV_WSTR_380C917CBB60.as_ptr(),
        );
    }

    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    if (*package).platform as i32 == PLATFORM_INTEL as i32 {
        access |= KEY_WOW64_32KEY as REGSAM;
    } else {
        access |= KEY_WOW64_64KEY as REGSAM;
    }

    if RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        access,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hkey),
        core::ptr::null_mut(),
    ) != 0
    {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    cls = ((*package).classes.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSICLASS, entry) as isize)) as *mut MSICLASS;
    while core::ptr::addr_of_mut!((*cls).entry) != core::ptr::addr_of_mut!((*package).classes) {
        let mut feature: *mut MSIFEATURE = core::ptr::null_mut();
        let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
        let mut filetype: LPWSTR = core::ptr::null_mut();
        let mut res: LONG = 0;

        'next: {
            comp = (*cls).Component;
            if comp.is_null() {
                break 'next;
            }

            if (*comp).Enabled == 0 {
                break 'next;
            }

            feature = (*cls).Feature;
            if feature.is_null() {
                break 'next;
            }

            (*feature).Action = msi_get_feature_action(package, feature);
            if (*feature).Action != INSTALLSTATE_ABSENT {
                break 'next;
            }

            (*cls).action = INSTALLSTATE_ABSENT;

            res = RegDeleteTreeW(hkey, (*cls).clsid as LPCWSTR) as LONG;
            if res != ERROR_SUCCESS as LONG {
                WARN!("failed to delete class key %ld\n", res);
            }

            if !(*cls).AppID.is_null() {
                res = RegOpenKeyW(
                    HKEY_CLASSES_ROOT,
                    RUSTCONV_WSTR_354C74A284AD.as_ptr(),
                    core::ptr::addr_of_mut!(hkey2),
                ) as LONG;
                if res == ERROR_SUCCESS as LONG {
                    res = RegDeleteKeyW(
                        hkey2,
                        (*(*cls).AppID).AppID as LPCWSTR,
                    ) as LONG;
                    if res != ERROR_SUCCESS as LONG {
                        WARN!("failed to delete appid key %ld\n", res);
                    }
                    RegCloseKey(hkey2);
                }
            }

            if !(*cls).FileTypeMask.is_null() {
                filetype = malloc(
                    core::mem::size_of_val(&[0x0046u16, 0x0069, 0x006C, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0000]).wrapping_add(
                        (wcslen((*cls).clsid as *const WCHAR) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()),
                    ),
                ) as LPWSTR;
                if !filetype.is_null() {
                    lstrcpyW(filetype, RUSTCONV_WSTR_754138617652.as_ptr());
                    lstrcatW(filetype, (*cls).clsid as LPCWSTR);
                    res = RegDeleteTreeW(
                        HKEY_CLASSES_ROOT,
                        filetype as LPCWSTR,
                    ) as LONG;
                    free(filetype as *mut core::ffi::c_void);

                    if res != ERROR_SUCCESS as LONG {
                        WARN!("failed to delete file type %ld\n", res);
                    }
                }
            }

            uirow = MSI_CreateRecord(1 as UINT);
            MSI_RecordSetStringW(
                uirow,
                1 as UINT,
                (*cls).clsid as LPCWSTR,
            );
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }

        cls = ((*cls).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSICLASS, entry) as isize)) as *mut MSICLASS;
    }

    RegCloseKey(hkey);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_clsid_of_progid(mut progid: *const MSIPROGID) -> LPCWSTR {
    while !progid.is_null() {
        if !(*progid).Class.is_null() {
            return (*(*progid).Class).clsid as LPCWSTR;
        }
        if (*progid).Parent == progid as *mut MSIPROGID {
            break;
        }
        progid = (*progid).Parent;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn register_progid(progid: *const MSIPROGID) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut rc: UINT;

    rc = RegCreateKeyW(HKEY_CLASSES_ROOT, (*progid).ProgID as LPCWSTR, &raw mut hkey) as UINT;
    if rc == ERROR_SUCCESS as UINT {
        let clsid: LPCWSTR = get_clsid_of_progid(progid);

        if !clsid.is_null() {
            msi_reg_set_subkey_val(hkey, RUSTCONV_WSTR_AFF3436D7481.as_ptr(), core::ptr::null_mut(), clsid);
        } else {
            TRACE!("%s has no class\n", debugstr_w((*progid).ProgID as LPCWSTR));
        }

        if !(*progid).Description.is_null() {
            msi_reg_set_val_str(hkey, core::ptr::null_mut(), (*progid).Description as LPCWSTR);
        }

        if !(*progid).IconPath.is_null() {
            msi_reg_set_subkey_val(hkey, RUSTCONV_WSTR_3BE8B25B7ED1.as_ptr(), core::ptr::null_mut(), (*progid).IconPath as LPCWSTR);
        }

        /* write out the current version */
        if !(*progid).CurVer.is_null() {
            msi_reg_set_subkey_val(hkey, RUSTCONV_WSTR_CE3709F1C7C0.as_ptr(), core::ptr::null_mut(), (*(*progid).CurVer).ProgID as LPCWSTR);
        }

        RegCloseKey(hkey);
    } else {
        ERR!("failed to create key %s\n", debugstr_w((*progid).ProgID as LPCWSTR));
    }

    return rc;
}

unsafe extern "C" fn get_progid_class(mut progid: *const MSIPROGID) -> *const MSICLASS {
    while !progid.is_null() {
        if !(*progid).Parent.is_null() {
            progid = (*progid).Parent;
        }
        if !(*progid).Class.is_null() {
            return (*progid).Class;
        }
        if (*progid).Parent.is_null() || (*progid).Parent == progid as *mut MSIPROGID {
            break;
        }
    }
    return core::ptr::null::<MSICLASS>();
}

unsafe extern "C" fn has_class_installed(progid: *const MSIPROGID) -> BOOL {
    let class: *const MSICLASS = get_progid_class(progid);
    if class.is_null() || (*class).ProgID.is_null() {
        return (FALSE) as BOOL;
    }
    return ((*class).action == INSTALLSTATE_LOCAL) as BOOL;
}

unsafe extern "C" fn has_one_extension_installed(
    package: *const MSIPACKAGE,
    progid: *const MSIPROGID,
) -> BOOL {
    let mut extension: *const MSIEXTENSION = core::ptr::null();
    extension = ((*package).extensions.next as *mut u8)
        .sub(core::mem::offset_of!(MSIEXTENSION, entry)) as *const MSIEXTENSION;
    while core::ptr::addr_of!((*extension).entry) != core::ptr::addr_of!((*package).extensions) {
        if (*extension).ProgID == progid as *mut MSIPROGID
            && list_empty(core::ptr::addr_of!((*extension).verbs)) == 0
            && (*extension).action as i32 == INSTALLSTATE_LOCAL as i32
        {
            return (TRUE) as BOOL;
        }
        extension = ((*extension).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIEXTENSION, entry)) as *const MSIEXTENSION;
    }
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RegisterProgIdInfo(mut package: *mut MSIPACKAGE) -> UINT {
    let mut progid: *mut MSIPROGID = ::core::ptr::null_mut::<MSIPROGID>();
    let mut uirow: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut r: UINT = 0;
    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(
            package,
            (SCRIPT_INSTALL) as UINT,
            RUSTCONV_WSTR_BA319AFA0CE8.as_ptr(),
        );
    }
    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS {
        return r;
    }
    progid = ((*package).progids.next as *mut u8).sub(
        core::mem::offset_of!(MSIPROGID, entry),
    ) as *mut MSIPROGID;
    while &raw mut (*progid).entry != &raw mut (*package).progids {
        if has_class_installed(progid) == 0 && has_one_extension_installed(package, progid) == 0 {
            WINE_TRACE!("progid %s not scheduled to be installed\n", debugstr_w((*progid).ProgID as *const WCHAR));
        } else {
            WINE_TRACE!("Registering progid %s\n", debugstr_w((*progid).ProgID as *const WCHAR));
            register_progid(progid);
            uirow = MSI_CreateRecord(1);
            MSI_RecordSetStringW(uirow, 1, (*progid).ProgID as LPCWSTR);
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
            msiobj_release(&raw mut (*uirow).hdr);
        }
        progid = ((*progid).entry.next as *mut u8).sub(
            core::mem::offset_of!(MSIPROGID, entry),
        ) as *mut MSIPROGID;
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn has_class_removed(progid: *const MSIPROGID) -> BOOL {
    let class: *const MSICLASS = get_progid_class(progid);
    if class.is_null() || (*class).ProgID.is_null() {
        return (FALSE) as BOOL;
    }
    return ((*class).action as ::core::ffi::c_int == INSTALLSTATE_ABSENT as ::core::ffi::c_int) as BOOL;
}

unsafe extern "C" fn has_extensions(package: *const MSIPACKAGE, progid: *const MSIPROGID) -> BOOL {
    let _ty: *const MSIEXTENSION = core::ptr::null();
    let mut extension: *const MSIEXTENSION = ((*package).extensions.next as *const u8)
        .sub(core::mem::offset_of!(MSIEXTENSION, entry)) as *const MSIEXTENSION;
    while &raw const (*extension).entry != &raw const (*package).extensions {
        if (*extension).ProgID == progid as *mut MSIPROGID
            && list_empty(&raw const (*extension).verbs) == 0
        {
            return (TRUE) as BOOL;
        }
        extension = ((*extension).entry.next as *const u8)
            .sub(core::mem::offset_of!(MSIEXTENSION, entry)) as *const MSIEXTENSION;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn has_all_extensions_removed(package: *const MSIPACKAGE, progid: *const MSIPROGID) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut extension: *const MSIEXTENSION = ((*package).extensions.next as *const u8)
        .sub(core::mem::offset_of!(MSIEXTENSION, entry))
        as *const MSIEXTENSION;
    while core::ptr::addr_of!((*extension).entry) != core::ptr::addr_of!((*package).extensions) {
        if (*extension).ProgID == progid as *mut MSIPROGID
            && list_empty(core::ptr::addr_of!((*extension).verbs)) == 0
            && (*extension).action as i32 == INSTALLSTATE_ABSENT as i32
        {
            ret = (TRUE) as BOOL;
        } else {
            ret = (FALSE) as BOOL;
        }
        extension = ((*extension).entry.next as *const u8)
            .sub(core::mem::offset_of!(MSIEXTENSION, entry))
            as *const MSIEXTENSION;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_UnregisterProgIdInfo(mut package: *mut MSIPACKAGE) -> UINT {
    let mut progid: *mut MSIPROGID = ::core::ptr::null_mut::<MSIPROGID>();
    let mut uirow: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut res: LONG = 0;
    let mut r: UINT = 0;
    if (*package).script as ::core::ffi::c_int == SCRIPT_NONE as ::core::ffi::c_int {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as UINT,
            RUSTCONV_WSTR_444D5BC3B66D.as_ptr(),
        );
    }
    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    progid = ((*package).progids.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSIPROGID, entry) as isize),
    ) as *mut MSIPROGID;
    while core::ptr::addr_of_mut!((*progid).entry) != core::ptr::addr_of_mut!((*package).progids) {
        if has_class_removed(progid) == 0
            || (has_extensions(package, progid) != 0
                && has_all_extensions_removed(package, progid) == 0)
        {
            // continue: fall through to the iterator advance below
        } else {
            res = RegDeleteTreeW(
                HKEY_CLASSES_ROOT as HKEY,
                (*progid).ProgID as LPCWSTR,
            ) as LONG;
            if res != ERROR_SUCCESS as LONG {
                TRACE!("failed to delete progid key %ld\n", res);
            }
            uirow = MSI_CreateRecord(1 as UINT);
            MSI_RecordSetStringW(
                uirow,
                1 as UINT,
                (*progid).ProgID as LPCWSTR,
            );
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA as UINT, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }
        progid = ((*progid).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSIPROGID, entry) as isize),
        ) as *mut MSIPROGID;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn register_verb(
    package: *mut MSIPACKAGE,
    progid: LPCWSTR,
    component: *mut MSICOMPONENT,
    extension: *const MSIEXTENSION,
    verb: *mut MSIVERB,
    Sequence: *mut INT,
) -> UINT {
    let mut keyname: LPWSTR = core::ptr::null_mut();
    let mut key: HKEY = core::ptr::null_mut();
    let mut command: LPWSTR = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut advertise: LPWSTR = core::ptr::null_mut();

    keyname = msi_build_directory_name(
        4,
        progid,
        RUSTCONV_WSTR_EE89605B31B0.as_ptr(),
        (*verb).Verb,
        RUSTCONV_WSTR_0C71B3CB5580.as_ptr(),
    ) as LPWSTR;

    RegCreateKeyW(HKEY_CLASSES_ROOT, keyname as LPCWSTR, core::ptr::addr_of_mut!(key));
    size = lstrlenW((*component).FullKeypath as LPCWSTR) as DWORD;
    if !(*verb).Argument.is_null() {
        size = size.wrapping_add(lstrlenW((*verb).Argument as LPCWSTR) as DWORD);
    }
    size = size.wrapping_add(4);

    command = malloc(
        (size as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if !(*verb).Argument.is_null() {
        swprintf(
            command as *mut wchar_t,
            size as size_t,
            RUSTCONV_WSTR_A147A634A05B.as_ptr(),
            (*component).FullKeypath,
            (*verb).Argument,
        );
    } else {
        swprintf(
            command as *mut wchar_t,
            size as size_t,
            RUSTCONV_WSTR_9896841D0A6A.as_ptr(),
            (*component).FullKeypath,
        );
    }

    msi_reg_set_val_str(key, core::ptr::null(), command as LPCWSTR);
    free(command as *mut core::ffi::c_void);

    advertise = msi_create_component_advertise_string(
        package,
        component,
        (*(*extension).Feature).Feature as *const WCHAR,
    ) as LPWSTR;
    size = lstrlenW(advertise as LPCWSTR) as DWORD;

    if !(*verb).Argument.is_null() {
        size = size.wrapping_add(lstrlenW((*verb).Argument as LPCWSTR) as DWORD);
    }
    size = size.wrapping_add(4);

    command = calloc((size as size_t) as _, (core::mem::size_of::<WCHAR>() as size_t) as _) as LPWSTR;

    lstrcpyW(command, advertise as LPCWSTR);
    if !(*verb).Argument.is_null() {
        lstrcatW(command, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr());
        lstrcatW(command, (*verb).Argument as LPCWSTR);
    }

    msi_reg_set_val_multi_str(key, RUSTCONV_WSTR_0C71B3CB5580.as_ptr(), command as LPCWSTR);

    RegCloseKey(key);
    free(keyname as *mut core::ffi::c_void);
    free(advertise as *mut core::ffi::c_void);
    free(command as *mut core::ffi::c_void);

    if !(*verb).Command.is_null() {
        keyname = msi_build_directory_name(
            3,
            progid,
            RUSTCONV_WSTR_EE89605B31B0.as_ptr(),
            (*verb).Verb,
        ) as LPWSTR;
        msi_reg_set_subkey_val(
            HKEY_CLASSES_ROOT,
            keyname as LPCWSTR,
            core::ptr::null(),
            (*verb).Command as LPCWSTR,
        );
        free(keyname as *mut core::ffi::c_void);
    }

    if (*verb).Sequence as ::core::ffi::c_uint != MSI_NULL_INTEGER {
        if *Sequence as ::core::ffi::c_uint == MSI_NULL_INTEGER
            || (*verb).Sequence < *Sequence
        {
            *Sequence = (*verb).Sequence;
            keyname = msi_build_directory_name(
                2,
                progid,
                RUSTCONV_WSTR_EE89605B31B0.as_ptr(),
            ) as LPWSTR;
            msi_reg_set_subkey_val(
                HKEY_CLASSES_ROOT,
                keyname as LPCWSTR,
                core::ptr::null(),
                (*verb).Verb as LPCWSTR,
            );
            free(keyname as *mut core::ffi::c_void);
        }
    }

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RegisterExtensionInfo(package: *mut MSIPACKAGE) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut ext: *mut MSIEXTENSION = core::ptr::null_mut();
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut install_on_demand: BOOL = (TRUE) as BOOL;
    let mut res: LONG = 0;
    let mut r: UINT = 0;

    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_11E69CDE1CB3.as_ptr());
    }

    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    ext = ((*package).extensions.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIEXTENSION, entry) as isize),
    ) as *mut MSIEXTENSION;
    while core::ptr::addr_of_mut!((*ext).entry) != core::ptr::addr_of_mut!((*package).extensions) {
        let mut extension: LPWSTR = core::ptr::null_mut();
        let mut feature: *mut MSIFEATURE = core::ptr::null_mut();

        if !(*ext).Component.is_null() {
            if (*(*ext).Component).Enabled != 0 {
                feature = (*ext).Feature;
                if !feature.is_null() {
                    (*feature).Action = msi_get_feature_action(package, feature);
                    if (*feature).Action != INSTALLSTATE_LOCAL
                        && !(install_on_demand != 0 && (*feature).Action == INSTALLSTATE_ADVERTISED)
                    {
                        // not scheduled for installation, skip registration of extension
                    } else {
                        (*ext).action = INSTALLSTATE_LOCAL;
                        extension = malloc(
                            (wcslen((*ext).Extension as *const WCHAR) as usize
                                + 2)
                                * core::mem::size_of::<WCHAR>(),
                        ) as LPWSTR;
                        if !extension.is_null() {
                            *extension.offset(0 as isize) = '.' as WCHAR;
                            lstrcpyW(
                                extension.offset(1 as isize),
                                (*ext).Extension as LPCWSTR,
                            );
                            res = RegCreateKeyW(
                                HKEY_CLASSES_ROOT,
                                extension as LPCWSTR,
                                core::ptr::addr_of_mut!(hkey),
                            );
                            free(extension as *mut core::ffi::c_void);
                            if res != (ERROR_SUCCESS as LONG) {
                                WARN!("failed to create extension key %ld\n", res);
                            }
                        }

                        if !(*ext).Mime.is_null() {
                            msi_reg_set_val_str(
                                hkey,
                                RUSTCONV_WSTR_54E2098886DA.as_ptr(),
                                (*(*ext).Mime).ContentType as LPCWSTR,
                            );
                        }

                        if !(*ext).ProgID.is_null() || !(*ext).ProgIDText.is_null() {
                            let mut hkey2: HKEY = core::ptr::null_mut();
                            let mut newkey: LPWSTR = core::ptr::null_mut();
                            let mut progid: LPCWSTR = core::ptr::null::<WCHAR>();
                            let mut verb: *mut MSIVERB = core::ptr::null_mut();
                            let mut Sequence: INT = (MSI_NULL_INTEGER) as INT;

                            if !(*ext).ProgID.is_null() {
                                progid = (*(*ext).ProgID).ProgID as LPCWSTR;
                            } else {
                                progid = (*ext).ProgIDText as LPCWSTR;
                            }

                            msi_reg_set_val_str(hkey, core::ptr::null::<WCHAR>(), progid);

                            newkey = malloc(
                                wcslen(progid as *const WCHAR) as usize
                                    * core::mem::size_of::<WCHAR>()
                                    + core::mem::size_of_val(&[0x005Cu16, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x004E, 0x0065, 0x0077, 0x0000]),
                            ) as LPWSTR;

                            lstrcpyW(newkey, progid);
                            lstrcatW(newkey, RUSTCONV_WSTR_B979E258A02F.as_ptr());
                            RegCreateKeyW(
                                hkey,
                                newkey as LPCWSTR,
                                core::ptr::addr_of_mut!(hkey2),
                            );
                            RegCloseKey(hkey2);

                            free(newkey as *mut core::ffi::c_void);

                            verb = ((*ext).verbs.next as *mut u8).offset(
                                -(core::mem::offset_of!(MSIVERB, entry) as isize),
                            ) as *mut MSIVERB;
                            while core::ptr::addr_of_mut!((*verb).entry)
                                != core::ptr::addr_of_mut!((*ext).verbs)
                            {
                                register_verb(
                                    package,
                                    progid,
                                    (*ext).Component,
                                    ext,
                                    verb,
                                    core::ptr::addr_of_mut!(Sequence),
                                );
                                verb = ((*verb).entry.next as *mut u8).offset(
                                    -(core::mem::offset_of!(MSIVERB, entry)
                                        as isize),
                                ) as *mut MSIVERB;
                            }
                        }

                        RegCloseKey(hkey);

                        uirow = MSI_CreateRecord(1);
                        MSI_RecordSetStringW(
                            uirow,
                            1,
                            (*ext).Extension as LPCWSTR,
                        );
                        MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
                        msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
                    }
                }
            }
        }

        ext = ((*ext).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIEXTENSION, entry) as isize),
        ) as *mut MSIEXTENSION;
    }
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_UnregisterExtensionInfo(package: *mut MSIPACKAGE) -> UINT {
    let mut ext: *mut MSIEXTENSION = core::ptr::null_mut::<MSIEXTENSION>();
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut res: LONG = 0;
    let mut r: UINT = 0;

    if (*package).script as i32 == SCRIPT_NONE as i32 {
        return msi_schedule_action(package, SCRIPT_INSTALL as UINT, RUSTCONV_WSTR_185A343F6DAC.as_ptr());
    }

    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    ext = ((*package).extensions.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSIEXTENSION, entry) as isize))
        as *mut MSIEXTENSION;
    while core::ptr::addr_of_mut!((*ext).entry) != core::ptr::addr_of_mut!((*package).extensions) {
        let mut extension: LPWSTR = core::ptr::null_mut::<WCHAR>();
        let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();

        'body: {
            if (*ext).Component.is_null() {
                break 'body;
            }
            if (*(*ext).Component).Enabled == 0 {
                break 'body;
            }

            feature = (*ext).Feature;
            if feature.is_null() {
                break 'body;
            }

            (*feature).Action = msi_get_feature_action(package, feature);
            if (*feature).Action as i32 != INSTALLSTATE_ABSENT as i32 {
                break 'body;
            }

            (*ext).action = INSTALLSTATE_ABSENT;

            extension = malloc(
                ((wcslen((*ext).Extension as *const WCHAR) as usize
                    + 2 as usize)
                    * core::mem::size_of::<WCHAR>()) as usize,
            ) as LPWSTR;
            if !extension.is_null() {
                *extension.offset(0 as isize) = '.' as WCHAR;
                lstrcpyW(
                    extension.offset(1 as isize),
                    (*ext).Extension as LPCWSTR,
                );
                res = RegDeleteTreeW(HKEY_CLASSES_ROOT, extension as LPCWSTR) as LONG;
                free(extension as *mut core::ffi::c_void);
                if res != ERROR_SUCCESS as LONG {
                    WARN!("failed to delete extension key %ld\n", res);
                }
            }

            if !(*ext).ProgID.is_null() || !(*ext).ProgIDText.is_null() {
                let mut progid: LPCWSTR = core::ptr::null::<WCHAR>();
                let mut progid_shell: LPWSTR = core::ptr::null_mut::<WCHAR>();

                if !(*ext).ProgID.is_null() {
                    progid = (*(*ext).ProgID).ProgID as LPCWSTR;
                } else {
                    progid = (*ext).ProgIDText as LPCWSTR;
                }

                progid_shell = malloc(
                    (wcslen(progid as *const WCHAR) as usize
                        * core::mem::size_of::<WCHAR>())
                        + core::mem::size_of_val(&[0x005Cu16, 0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x0000]),
                ) as LPWSTR;
                if !progid_shell.is_null() {
                    lstrcpyW(progid_shell, progid);
                    lstrcatW(progid_shell, RUSTCONV_WSTR_ACF3C6D9D0B3.as_ptr());
                    res = RegDeleteTreeW(HKEY_CLASSES_ROOT, progid_shell as LPCWSTR) as LONG;
                    free(progid_shell as *mut core::ffi::c_void);
                    if res != ERROR_SUCCESS as LONG {
                        WARN!("failed to delete shell key %ld\n", res);
                    }
                    RegDeleteKeyW(HKEY_CLASSES_ROOT, progid);
                }
            }

            uirow = MSI_CreateRecord(1 as UINT);
            MSI_RecordSetStringW(
                uirow,
                1 as UINT,
                (*ext).Extension as LPCWSTR,
            );
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA as UINT, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }

        ext = ((*ext).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSIEXTENSION, entry) as isize))
            as *mut MSIEXTENSION;
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RegisterMIMEInfo(mut package: *mut MSIPACKAGE) -> UINT {
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut mt: *mut MSIMIME = core::ptr::null_mut();
    let mut r: UINT = 0;

    if (*package).script as core::ffi::c_int == SCRIPT_NONE as core::ffi::c_int {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as UINT,
            RUSTCONV_WSTR_D36FCED07038.as_ptr(),
        );
    }

    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    mt = ((*package).mimes.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSIMIME, entry) as isize))
        as *mut MSIMIME;
    while core::ptr::addr_of_mut!((*mt).entry) != core::ptr::addr_of_mut!((*package).mimes) {
        let mut extension: LPWSTR = core::ptr::null_mut();
        let mut key: LPWSTR;

        if ((*mt).Class.is_null()
            || (*(*mt).Class).action as core::ffi::c_int
                != INSTALLSTATE_LOCAL as core::ffi::c_int)
            && ((*mt).Extension.is_null()
                || (*(*mt).Extension).action as core::ffi::c_int
                    != INSTALLSTATE_LOCAL as core::ffi::c_int)
        {
            // MIME not scheduled to be installed (trace output omitted)
        } else {
            // Registering MIME type (trace output omitted)
            if !(*mt).Extension.is_null() {
                extension = malloc(
                    (wcslen((*(*mt).Extension).Extension as *const wchar_t) as usize)
                        .wrapping_add(2 as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()),
                ) as LPWSTR;
            }
            key = malloc(
                core::mem::size_of_val(&[
    0x004Du16, 0x0049, 0x004D, 0x0045, 0x005C, 0x0044, 0x0061, 0x0074, 0x0061, 0x0062,
    0x0061, 0x0073, 0x0065, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E,
    0x0074, 0x0020, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0000,
]).wrapping_add(
                    (wcslen((*mt).ContentType as *const wchar_t) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()),
                ),
            ) as LPWSTR;

            if !extension.is_null() && !key.is_null() {
                *extension.offset(0 as isize) = '.' as u16;
                lstrcpyW(
                    extension.offset(1 as isize),
                    (*(*mt).Extension).Extension as LPCWSTR,
                );

                lstrcpyW(key, RUSTCONV_WSTR_77E570566DD6.as_ptr());
                lstrcatW(key, (*mt).ContentType as LPCWSTR);
                msi_reg_set_subkey_val(
                    HKEY_CLASSES_ROOT,
                    key as LPCWSTR,
                    RUSTCONV_WSTR_32F035306885.as_ptr(),
                    extension as LPCWSTR,
                );

                if !(*mt).clsid.is_null() {
                    msi_reg_set_subkey_val(
                        HKEY_CLASSES_ROOT,
                        key as LPCWSTR,
                        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
                        (*mt).clsid as LPCWSTR,
                    );
                }
            }
            free(extension as *mut core::ffi::c_void);
            free(key as *mut core::ffi::c_void);

            uirow = MSI_CreateRecord(2 as UINT);
            MSI_RecordSetStringW(uirow, 1 as UINT, (*mt).ContentType as LPCWSTR);
            MSI_RecordSetStringW(uirow, 2 as UINT, (*mt).suffix as LPCWSTR);
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA as UINT, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }

        mt = ((*mt).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSIMIME, entry) as isize))
            as *mut MSIMIME;
    }

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_UnregisterMIMEInfo(mut package: *mut MSIPACKAGE) -> UINT {
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut mime: *mut MSIMIME = core::ptr::null_mut();
    let mut r: UINT = 0;

    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_43E93F50DD58.as_ptr());
    }

    r = load_classes_and_such(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    mime = ((*package).mimes.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIMIME, entry) as isize),
    ) as *mut MSIMIME;
    while core::ptr::addr_of_mut!((*mime).entry) != core::ptr::addr_of_mut!((*package).mimes) {
        'body: {
            let mut res: LONG = 0;
            let mut mime_key: LPWSTR = core::ptr::null_mut();

            if ((*mime).Class.is_null()
                || (*(*mime).Class).action != INSTALLSTATE_ABSENT)
                && ((*mime).Extension.is_null()
                    || (*(*mime).Extension).action != INSTALLSTATE_ABSENT)
            {
                break 'body;
            }

            mime_key = malloc(
                core::mem::size_of_val(&[
    0x004Du16, 0x0049, 0x004D, 0x0045, 0x005C, 0x0044, 0x0061, 0x0074, 0x0061, 0x0062,
    0x0061, 0x0073, 0x0065, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E,
    0x0074, 0x0020, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C, 0x0000,
])
                    .wrapping_add(
                        (wcslen((*mime).ContentType) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()),
                    ),
            ) as LPWSTR;
            if !mime_key.is_null() {
                lstrcpyW(mime_key, RUSTCONV_WSTR_77E570566DD6.as_ptr());
                lstrcatW(mime_key, (*mime).ContentType);
                res = RegDeleteKeyW(HKEY_CLASSES_ROOT, mime_key) as LONG;
                if res != (ERROR_SUCCESS as LONG) {
                    WARN!("failed to delete MIME key %ld\n", res);
                }
                free(mime_key as *mut core::ffi::c_void);
            }

            uirow = MSI_CreateRecord(2);
            MSI_RecordSetStringW(uirow, 1, (*mime).ContentType);
            MSI_RecordSetStringW(uirow, 2, (*mime).suffix);
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }
        mime = ((*mime).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIMIME, entry) as isize),
        ) as *mut MSIMIME;
    }
    return ERROR_SUCCESS;
}
