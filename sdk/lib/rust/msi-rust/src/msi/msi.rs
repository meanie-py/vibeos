use crate::msi::action::ACTION_PerformAction;
use crate::msi::action::MSI_InstallPackage;
use crate::msi::database::MSI_OpenDatabaseW;
use crate::msi::install::MSI_SetFeatureStateW;
use crate::msi::handle::MsiCloseHandle;
use crate::msi::database::MsiOpenDatabaseW;
use crate::msi::handle::alloc_msihandle;
use crate::msi::files::msi_create_file;
use crate::msi::action::msi_get_command_line_option;
use crate::msi::font::msi_get_font_file_version;
use crate::msi::action::msi_get_loaded_component;
use crate::msi::action::msi_get_loaded_file;
use crate::msi::handle::msi_get_remote;
use crate::msi::action::msi_is_global_assembly;
use crate::msi::action::msi_split_string;
use crate::msi::install::msi_strcpy_to_awstring;
use crate::msi::handle::msihandle2msiinfo;
use crate::msi::handle::msiobj_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0C07B6F0AB21: [u16; 16] = [
    0x0043u16, 0x006F, 0x0073, 0x0074, 0x0069, 0x006E, 0x0067, 0x0043, 0x006F, 0x006D,
    0x0070, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_0CCFD734403A: [u16; 11] = [
    0x0041u16, 0x0073, 0x0073, 0x0069, 0x0067, 0x006E, 0x006D, 0x0065, 0x006E, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_1826BB4E58EB: [u16; 49] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065,
    0x0072, 0x0074, 0x0079, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079,
    0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_232DBADEBF85: [u16; 8] = [0x0050u16, 0x0061, 0x0074, 0x0063, 0x0068, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_2BD014EA13EA: [u16; 11] = [
    0x005Cu16, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_32E57A026F28: [u16; 8] = [0x0053u16, 0x002D, 0x0031, 0x002D, 0x0031, 0x002D, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_3870DB200AA4: [u16; 17] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0049, 0x006E, 0x0073,
    0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_60864AAE2645: [u16; 2] = [0x0031u16, 0x0000];
pub static RUSTCONV_WSTR_685C00D6190E: [u16; 10] = [0x0052u16, 0x0045, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_6AC3419A3E2E: [u16; 25] = [
    0x005Cu16, 0x0056, 0x0061, 0x0072, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E,
    0x0066, 0x006F, 0x005C, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x006C, 0x0061,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_6CDC609E632D: [u16; 41] = [
    0x004Du16, 0x0073, 0x0069, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068, 0x002F, 0x0054,
    0x0061, 0x0072, 0x0067, 0x0065, 0x0074, 0x0050, 0x0072, 0x006F, 0x0064, 0x0075,
    0x0063, 0x0074, 0x002F, 0x0054, 0x0061, 0x0072, 0x0067, 0x0065, 0x0074, 0x0050,
    0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0043, 0x006F, 0x0064, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_735FCF7BF2FC: [u16; 12] = [
    0x0025u16, 0x0064, 0x002E, 0x0025, 0x0064, 0x002E, 0x0025, 0x0064, 0x002E, 0x0025,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_771DC8370BA3: [u16; 14] = [
    0x0025u16, 0x0073, 0x0020, 0x0050, 0x0041, 0x0054, 0x0043, 0x0048, 0x003D, 0x0022,
    0x0025, 0x0073, 0x0022, 0x0000,
];
pub static RUSTCONV_WSTR_78268FEC4963: [u16; 9] = [0x0046u16, 0x0069, 0x0072, 0x0073, 0x0074, 0x0052, 0x0075, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_7C445E840EBC: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_7EF8D2448D12: [u16; 4] = [0x0041u16, 0x004C, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_8432386E2C3B: [u16; 2] = [0x0035u16, 0x0000];
pub static RUSTCONV_WSTR_854DA957A2E4: [u16; 12] = [
    0x0020u16, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0045, 0x003D, 0x0041, 0x004C,
    0x004C, 0x0000,
];
pub static RUSTCONV_WSTR_88E5A7A6ADEA: [u16; 20] = [
    0x0020u16, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x004C, 0x0045,
    0x0056, 0x0045, 0x004C, 0x003D, 0x0033, 0x0032, 0x0037, 0x0036, 0x0037, 0x0000,
];
pub static RUSTCONV_WSTR_8F170A2594E0: [u16; 13] = [
    0x0020u16, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0064,
    0x003D, 0x0031, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_A2200A5F3696: [u16; 11] = [
    0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x004C, 0x0069, 0x0073, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_A53534ACF67B: [u16; 15] = [
    0x0044u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_AB2E5497B5D9: [u16; 9] = [0x0053u16, 0x002D, 0x0031, 0x002D, 0x0035, 0x002D, 0x0031, 0x0038, 0x0000];
pub static RUSTCONV_WSTR_AEEDD7B5F307: [u16; 12] = [
    0x0025u16, 0x0073, 0x003D, 0x0025, 0x0073, 0x0020, 0x0025, 0x0073, 0x003D, 0x0025,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B242AF06724D: [u16; 12] = [
    0x0044u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x004E, 0x0061, 0x006D,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_B8C30F37FEE7: [u16; 12] = [
    0x0020u16, 0x0041, 0x004C, 0x004C, 0x0055, 0x0053, 0x0045, 0x0052, 0x0053, 0x003D,
    0x0031, 0x0000,
];
pub static RUSTCONV_WSTR_D1FCC83071E3: [u16; 13] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0050, 0x0061, 0x0063, 0x006B, 0x0061,
    0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_F627142D3D8F: [u16; 15] = [
    0x0043u16, 0x006F, 0x0073, 0x0074, 0x0049, 0x006E, 0x0069, 0x0074, 0x0069, 0x0061,
    0x006C, 0x0069, 0x007A, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_F6FB2E66D843: [u16; 10] = [0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_FB6875091978: [u16; 20] = [
    0x004Du16, 0x0061, 0x006E, 0x0061, 0x0067, 0x0065, 0x0064, 0x004C, 0x006F, 0x0063,
    0x0061, 0x006C, 0x0050, 0x0061, 0x0063, 0x006B, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_FBFFABFC450B: [u16; 14] = [
    0x0052u16, 0x0045, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x004D,
    0x004F, 0x0044, 0x0045, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static mut INSTALLPROPERTY_PACKAGENAMEW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_TRANSFORMSW: [WCHAR; 11] = [
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LANGUAGEW: [WCHAR; 9] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PRODUCTNAMEW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_ASSIGNMENTTYPEW: [WCHAR; 15] = [
    'A' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PACKAGECODEW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_VERSIONW: [WCHAR; 8] = [
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PRODUCTICONW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_INSTANCETYPEW: [WCHAR; 13] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_AUTHORIZED_LUA_APPW: [WCHAR; 17] = [
    'A' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_INSTALLEDPRODUCTNAMEW: [WCHAR; 21] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_VERSIONSTRINGW: [WCHAR; 14] = [
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_HELPLINKW: [WCHAR; 9] = [
    'H' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_HELPTELEPHONEW: [WCHAR; 14] = [
    'H' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_INSTALLLOCATIONW: [WCHAR; 16] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_INSTALLSOURCEW: [WCHAR; 14] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_INSTALLDATEW: [WCHAR; 12] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PUBLISHERW: [WCHAR; 10] = [
    'P' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LOCALPACKAGEW: [WCHAR; 13] = [
    'L' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_URLINFOABOUTW: [WCHAR; 13] = [
    'U' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_URLUPDATEINFOW: [WCHAR; 14] = [
    'U' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_VERSIONMINORW: [WCHAR; 13] = [
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_VERSIONMAJORW: [WCHAR; 13] = [
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'j' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PRODUCTIDW: [WCHAR; 10] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_REGCOMPANYW: [WCHAR; 11] = [
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_REGOWNERW: [WCHAR; 9] = [
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_UNINSTALLABLEW: [WCHAR; 14] = [
    'U' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PRODUCTSTATEW: [WCHAR; 6] = [
    'S' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_PATCHSTATEW: [WCHAR; 6] = [
    'S' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_DISPLAYNAMEW: [WCHAR; 12] = [
    'D' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_MOREINFOURLW: [WCHAR; 12] = [
    'M' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LASTUSEDSOURCEW: [WCHAR; 15] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[no_mangle]
pub static mut CLSID_DOMDocument30: GUID = _GUID {
    Data1: 0xf5078f32 as ::core::ffi::c_uint,
    Data2: 0xc551 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut is_wow64: BOOL = 0;

pub const COBJMACROS: () = ();


pub const BASE85_SIZE: i32 = 20;

#[repr(C)]
pub struct md5_ctx {
    pub i: [u32; 2],
    pub buf: [u32; 4],
    pub r#in: [u8; 64],
    pub digest: [u8; 16],
}
#[no_mangle]
pub unsafe extern "C" fn msi_locate_product(szProduct: LPCWSTR, context: *mut MSIINSTALLCONTEXT) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();

    *context = MSIINSTALLCONTEXT_NONE;
    if szProduct.is_null() {
        return ERROR_UNKNOWN_PRODUCT;
    }

    if MSIREG_OpenProductKey(szProduct, core::ptr::null(), MSIINSTALLCONTEXT_USERMANAGED,
                              core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == ERROR_SUCCESS {
        *context = MSIINSTALLCONTEXT_USERMANAGED;
    } else if MSIREG_OpenProductKey(szProduct, core::ptr::null(), MSIINSTALLCONTEXT_MACHINE,
                                     core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == ERROR_SUCCESS {
        *context = MSIINSTALLCONTEXT_MACHINE;
    } else if MSIREG_OpenProductKey(szProduct, core::ptr::null(),
                                     MSIINSTALLCONTEXT_USERUNMANAGED,
                                     core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == ERROR_SUCCESS {
        *context = MSIINSTALLCONTEXT_USERUNMANAGED;
    }

    RegCloseKey(hkey);

    if *context == MSIINSTALLCONTEXT_NONE {
        return ERROR_UNKNOWN_PRODUCT;
    }

    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiOpenProductA(szProduct: LPCSTR, phProduct: *mut MSIHANDLE) -> UINT {
    let mut r: UINT = 0;
    let mut szwProd: LPWSTR = core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("%s %p\n", debugstr_a(szProduct as *const core::ffi::c_char), phProduct);
    if !szProduct.is_null() {
        szwProd = strdupAtoW(szProduct);
        if szwProd.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }
    r = MsiOpenProductW(szwProd as LPCWSTR, phProduct);
    free(szwProd as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn MSI_OpenProductW(szProduct: LPCWSTR, package: *mut *mut MSIPACKAGE) -> UINT {
    let mut r: UINT;
    let mut props: HKEY = core::ptr::null_mut();
    let mut path: LPWSTR = core::ptr::null_mut();
    let mut context: MSIINSTALLCONTEXT = core::mem::zeroed();

    r = msi_locate_product(szProduct, core::ptr::addr_of_mut!(context));
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSIREG_OpenInstallProps(
        szProduct,
        context,
        core::ptr::null(),
        core::ptr::addr_of_mut!(props),
        (FALSE) as BOOL,
    );
    if r != ERROR_SUCCESS {
        return ERROR_UNKNOWN_PRODUCT;
    }

    if context == MSIINSTALLCONTEXT_USERMANAGED {
        path = msi_reg_get_val_str(props, RUSTCONV_WSTR_FB6875091978.as_ptr());
    } else {
        path = msi_reg_get_val_str(props, RUSTCONV_WSTR_D1FCC83071E3.as_ptr());
    }

    r = ERROR_UNKNOWN_PRODUCT;

    'done: {
        if path.is_null() || GetFileAttributesW(path as LPCWSTR) == INVALID_FILE_ATTRIBUTES {
            break 'done;
        }

        if PathIsRelativeW(path as LPCWSTR) != 0 {
            r = ERROR_INSTALL_PACKAGE_OPEN_FAILED;
            break 'done;
        }

        r = MSI_OpenPackageW(path as LPCWSTR, 0, package);
    }

    RegCloseKey(props);
    free(path as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiOpenProductW(szProduct: LPCWSTR, phProduct: *mut MSIHANDLE) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut r: UINT;

    if szProduct.is_null() || squash_guid(szProduct, squashed_pc.as_mut_ptr()) == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if phProduct.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    r = MSI_OpenProductW(szProduct, core::ptr::addr_of_mut!(package));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    *phProduct = alloc_msihandle(core::ptr::addr_of_mut!((*package).hdr));
    if *phProduct == 0 {
        r = ERROR_NOT_ENOUGH_MEMORY as UINT;
    }

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiAdvertiseProductA(
    szPackagePath: LPCSTR,
    szScriptfilePath: LPCSTR,
    szTransforms: LPCSTR,
    lgidLanguage: LANGID,
) -> UINT {
    // FIXME("%s %s %s %08x\n",debugstr_a(szPackagePath), debugstr_a(szScriptfilePath), debugstr_a(szTransforms), lgidLanguage);
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiAdvertiseProductW(
    szPackagePath: LPCWSTR,
    szScriptfilePath: LPCWSTR,
    szTransforms: LPCWSTR,
    lgidLanguage: LANGID,
) -> UINT {
    // FIXME("%s %s %s %08x\n",debugstr_w(szPackagePath), debugstr_w(szScriptfilePath), debugstr_w(szTransforms), lgidLanguage);
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiAdvertiseProductExA(
    szPackagePath: *const i8,
    szScriptfilePath: *const i8,
    szTransforms: *const i8,
    lgidLanguage: LANGID,
    dwPlatform: DWORD,
    dwOptions: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %s, %#x, %#lx, %#lx\n", debugstr_a(szPackagePath), debugstr_a(szScriptfilePath), debugstr_a(szTransforms), lgidLanguage, dwPlatform, dwOptions );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiAdvertiseProductExW(
    szPackagePath: *const WCHAR,
    szScriptfilePath: *const WCHAR,
    szTransforms: *const WCHAR,
    lgidLanguage: LANGID,
    dwPlatform: DWORD,
    dwOptions: DWORD,
) -> UINT {
    // FIXME( "%s, %s, %s, %#x %#lx %#lx\n", debugstr_w(szPackagePath), debugstr_w(szScriptfilePath), debugstr_w(szTransforms), lgidLanguage, dwPlatform, dwOptions );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiInstallProductA(szPackagePath: LPCSTR, szCommandLine: LPCSTR) -> UINT {
    let mut szwPath: LPWSTR = core::ptr::null_mut();
    let mut szwCommand: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;

    TRACE!("%s %s\n", debugstr_a(szPackagePath), debugstr_a(szCommandLine));

    'end: {
        if !szPackagePath.is_null() {
            szwPath = strdupAtoW(szPackagePath);
            if szwPath.is_null() {
                break 'end;
            }
        }

        if !szCommandLine.is_null() {
            szwCommand = strdupAtoW(szCommandLine);
            if szwCommand.is_null() {
                break 'end;
            }
        }

        r = MsiInstallProductW(szwPath, szwCommand);
    }

    free(szwPath as *mut core::ffi::c_void);
    free(szwCommand as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiInstallProductW(szPackagePath: LPCWSTR, szCommandLine: LPCWSTR) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut reinstallmode: *const WCHAR = core::ptr::null();
    let mut options: DWORD = 0;
    let mut r: UINT;
    let mut len: UINT = core::mem::zeroed();

    if szPackagePath.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if *szPackagePath == 0 {
        return ERROR_PATH_NOT_FOUND;
    }

    reinstallmode = msi_get_command_line_option(szCommandLine, RUSTCONV_WSTR_FBFFABFC450B.as_ptr(), core::ptr::addr_of_mut!(len));
    if !reinstallmode.is_null() {
        while len > 0 {
            len = len.wrapping_sub(1);
            if *reinstallmode.add(len as usize) == 'v' as u16 || *reinstallmode.add(len as usize) == 'V' as u16 {
                options |= WINE_OPENPACKAGEFLAGS_RECACHE;
                break;
            }
        }
    }

    r = MSI_OpenPackageW(szPackagePath, options, core::ptr::addr_of_mut!(package));
    if r == ERROR_SUCCESS {
        r = MSI_InstallPackage(package, szPackagePath, szCommandLine);
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiReinstallProductA(
    szProduct: *const core::ffi::c_char,
    dwReinstallMode: DWORD,
) -> UINT {
    let mut wszProduct: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut rc: UINT = 0;
    WINE_TRACE!("%s, %#lx\n", debugstr_a(szProduct), dwReinstallMode);
    wszProduct = strdupAtoW(szProduct as LPCSTR) as *mut WCHAR;
    rc = MsiReinstallProductW(wszProduct as *const WCHAR, dwReinstallMode);
    free(wszProduct as *mut core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiReinstallProductW(szProduct: *const u16, dwReinstallMode: u32) -> u32 {
    return MsiReinstallFeatureW(szProduct, RUSTCONV_WSTR_7EF8D2448D12.as_ptr(), dwReinstallMode);
}

#[no_mangle]
pub unsafe extern "system" fn MsiApplyPatchA(
    szPatchPackage: LPCSTR,
    szInstallPackage: LPCSTR,
    eInstallType: INSTALLTYPE,
    szCommandLine: LPCSTR,
) -> UINT {
    let mut patch_package: LPWSTR = core::ptr::null_mut();
    let mut install_package: LPWSTR = core::ptr::null_mut();
    let mut command_line: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;

    'done: {
        if !szPatchPackage.is_null() {
            patch_package = strdupAtoW(szPatchPackage);
            if patch_package.is_null() {
                break 'done;
            }
        }

        if !szInstallPackage.is_null() {
            install_package = strdupAtoW(szInstallPackage);
            if install_package.is_null() {
                break 'done;
            }
        }

        if !szCommandLine.is_null() {
            command_line = strdupAtoW(szCommandLine);
            if command_line.is_null() {
                break 'done;
            }
        }

        r = MsiApplyPatchW(
            patch_package as LPCWSTR,
            install_package as LPCWSTR,
            eInstallType,
            command_line as LPCWSTR,
        );
    }

    free(patch_package as *mut core::ffi::c_void);
    free(install_package as *mut core::ffi::c_void);
    free(command_line as *mut core::ffi::c_void);

    return r;
}

unsafe extern "C" fn get_patch_product_codes(
    szPatchPackage: LPCWSTR,
    product_codes: *mut *mut *mut WCHAR,
) -> UINT {
    let mut patch: MSIHANDLE = 0;
    let mut info: MSIHANDLE = 0;
    let mut r: UINT = 0;
    let mut type_: UINT = 0;
    let mut size: DWORD = 0;
    static mut empty: [WCHAR; 1] = [0x0000u16];
    let mut codes: *mut WCHAR = core::ptr::null_mut();

    r = MsiOpenDatabaseW(szPatchPackage, MSIDBOPEN_READONLY, core::ptr::addr_of_mut!(patch));
    if r != ERROR_SUCCESS {
        return r;
    }

    'done: {
        r = MsiGetSummaryInformationW(patch, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(info));
        if r != ERROR_SUCCESS {
            break 'done;
        }

        size = 0;
        r = MsiSummaryInfoGetPropertyW(
            info,
            PID_TEMPLATE,
            core::ptr::addr_of_mut!(type_),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(empty) as LPWSTR,
            core::ptr::addr_of_mut!(size),
        );
        if r != ERROR_MORE_DATA || size == 0 || type_ != VT_LPSTR {
            ERR!("Failed to read product codes from patch\n");
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }

        size = size.wrapping_add(1);
        codes = malloc((size as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if codes.is_null() {
            r = ERROR_OUTOFMEMORY;
            break 'done;
        }

        r = MsiSummaryInfoGetPropertyW(
            info,
            PID_TEMPLATE,
            core::ptr::addr_of_mut!(type_),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            codes,
            core::ptr::addr_of_mut!(size),
        );
        if r == ERROR_SUCCESS {
            *product_codes = msi_split_string(codes, ';' as WCHAR);
        }
    }

    MsiCloseHandle(info);
    MsiCloseHandle(patch);
    free(codes as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn MSI_ApplyPatchW(
    szPatchPackage: LPCWSTR,
    szProductCode: LPCWSTR,
    szCommandLine: LPCWSTR,
) -> UINT {
    let mut i: UINT = 0 as UINT;
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut size: DWORD = 0;
    let mut cmd_ptr: LPCWSTR = szCommandLine;
    let mut cmd: LPWSTR = core::ptr::null_mut();
    let mut codes: *mut LPWSTR = core::ptr::null_mut();
    let mut succeeded: BOOL = FALSE as BOOL;

    if szPatchPackage.is_null() || *szPatchPackage.offset(0 as isize) == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if szProductCode.is_null() {
        r = get_patch_product_codes(szPatchPackage, core::ptr::addr_of_mut!(codes));
        if r != 0 {
            return r;
        }
    }

    if szCommandLine.is_null() {
        cmd_ptr = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }

    size = (lstrlenW(cmd_ptr)
        + lstrlenW(RUSTCONV_WSTR_771DC8370BA3.as_ptr())
        + lstrlenW(szPatchPackage)
        + (1) as i32) as DWORD;
    cmd = malloc((size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    if cmd.is_null() {
        free(codes as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    swprintf(cmd, size as usize, RUSTCONV_WSTR_771DC8370BA3.as_ptr(), cmd_ptr, szPatchPackage);

    if !szProductCode.is_null() {
        r = MsiConfigureProductExW(
            szProductCode,
            INSTALLLEVEL_DEFAULT as i32,
            INSTALLSTATE_DEFAULT,
            cmd as LPCWSTR,
        );
    } else {
        i = 0 as UINT;
        while !(*codes.offset(i as isize)).is_null() {
            r = MsiConfigureProductExW(
                *codes.offset(i as isize) as LPCWSTR,
                INSTALLLEVEL_DEFAULT as i32,
                INSTALLSTATE_DEFAULT,
                cmd as LPCWSTR,
            );
            if r == ERROR_SUCCESS as UINT {
                succeeded = TRUE as BOOL;
            }
            i = i.wrapping_add(1);
        }

        if succeeded != 0 {
            r = ERROR_SUCCESS as UINT;
        }
    }

    free(cmd as *mut core::ffi::c_void);
    free(codes as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiApplyPatchW(
    szPatchPackage: LPCWSTR,
    szInstallPackage: LPCWSTR,
    eInstallType: INSTALLTYPE,
    szCommandLine: LPCWSTR,
) -> UINT {
    if !szInstallPackage.is_null()
        || eInstallType == INSTALLTYPE_NETWORK_IMAGE
        || eInstallType == INSTALLTYPE_SINGLE_INSTANCE
    {
        return ERROR_CALL_NOT_IMPLEMENTED;
    }

    return MSI_ApplyPatchW(szPatchPackage, core::ptr::null(), szCommandLine);
}

#[no_mangle]
pub unsafe extern "system" fn MsiApplyMultiplePatchesA(
    szPatchPackages: LPCSTR,
    szProductCode: LPCSTR,
    szPropertiesList: LPCSTR,
) -> UINT {
    let mut patch_packages: LPWSTR = core::ptr::null_mut();
    let mut product_code: LPWSTR = core::ptr::null_mut();
    let mut properties_list: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY as UINT;

    if szPatchPackages.is_null() || *szPatchPackages.offset(0 as isize) == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    patch_packages = strdupAtoW(szPatchPackages);
    if patch_packages.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    'done: {
        if !szProductCode.is_null() {
            product_code = strdupAtoW(szProductCode);
            if product_code.is_null() {
                break 'done;
            }
        }

        if !szPropertiesList.is_null() {
            properties_list = strdupAtoW(szPropertiesList);
            if properties_list.is_null() {
                break 'done;
            }
        }

        r = MsiApplyMultiplePatchesW(
            patch_packages as LPCWSTR,
            product_code as LPCWSTR,
            properties_list as LPCWSTR,
        );
    }

    free(patch_packages as *mut core::ffi::c_void);
    free(product_code as *mut core::ffi::c_void);
    free(properties_list as *mut core::ffi::c_void);

    r
}

#[no_mangle]
pub unsafe extern "system" fn MsiApplyMultiplePatchesW(
    szPatchPackages: LPCWSTR,
    szProductCode: LPCWSTR,
    szPropertiesList: LPCWSTR,
) -> UINT {
    let mut r: UINT = ERROR_SUCCESS;
    let mut beg: LPCWSTR = szPatchPackages;
    let mut end: LPCWSTR = szPatchPackages;

    TRACE!(
        "%s %s %s\n",
        debugstr_w(szPatchPackages),
        debugstr_w(szProductCode),
        debugstr_w(szPropertiesList)
    );

    if szPatchPackages.is_null() || *szPatchPackages.offset(0 as isize) == 0 {
        return ERROR_INVALID_PARAMETER;
    }

    end = szPatchPackages;
    beg = end;
    while *beg != 0 {
        let mut len: DWORD;
        let mut patch: LPWSTR;

        while *beg == ' ' as WCHAR {
            beg = beg.offset(1);
        }
        while *end != 0 && *end != ';' as WCHAR {
            end = end.offset(1);
        }

        len = end.offset_from(beg) as DWORD;
        while len != 0
            && *beg.offset((len - 1 as DWORD) as isize) == ' ' as WCHAR
        {
            len -= 1;
        }

        if len == 0 {
            return ERROR_INVALID_NAME;
        }

        patch = malloc(
            ((len + 1 as DWORD) as size_t)
                * (core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        if patch.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        memcpy(
            patch as *mut core::ffi::c_void,
            beg as *const core::ffi::c_void,
            (len as size_t) * (core::mem::size_of::<WCHAR>() as size_t),
        );
        *patch.offset(len as isize) = '\0' as WCHAR;

        r = MSI_ApplyPatchW(patch as LPCWSTR, szProductCode, szPropertiesList);
        free(patch as *mut core::ffi::c_void);

        if r != ERROR_SUCCESS || *end == 0 {
            break;
        }

        end = end.offset(1);
        beg = end;
    }
    return r;
}

unsafe extern "C" fn free_patchinfo(mut count: DWORD, mut info: *mut MSIPATCHSEQUENCEINFOW) {
    let mut i: DWORD;
    i = 0;
    while i < count {
        free((*info.offset(i as isize)).szPatchData as *mut WCHAR as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free(info as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn patchinfoAtoW(mut count: DWORD, mut info: *const MSIPATCHSEQUENCEINFOA) -> *mut MSIPATCHSEQUENCEINFOW {
    let mut i: DWORD;
    let mut ret: *mut MSIPATCHSEQUENCEINFOW;
    ret = malloc((count as usize).wrapping_mul(core::mem::size_of::<MSIPATCHSEQUENCEINFOW>()))
        as *mut MSIPATCHSEQUENCEINFOW;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    i = 0 as DWORD;
    while i < count {
        if !(*info.offset(i as isize)).szPatchData.is_null() && {
            (*ret.offset(i as isize)).szPatchData =
                strdupAtoW((*info.offset(i as isize)).szPatchData) as LPCWSTR;
            (*ret.offset(i as isize)).szPatchData.is_null()
        } {
            free_patchinfo(i, ret);
            return core::ptr::null_mut();
        }
        (*ret.offset(i as isize)).ePatchDataType = (*info.offset(i as isize)).ePatchDataType;
        (*ret.offset(i as isize)).dwOrder = (*info.offset(i as isize)).dwOrder;
        (*ret.offset(i as isize)).uStatus = (*info.offset(i as isize)).uStatus;
        i = i.wrapping_add(1);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDetermineApplicablePatchesA(
    szProductPackagePath: *const core::ffi::c_char,
    cPatchInfo: DWORD,
    pPatchInfo: *mut MSIPATCHSEQUENCEINFOA,
) -> UINT {
    let mut i: UINT = 0;
    let mut r: UINT;
    let mut package_path: *mut WCHAR = core::ptr::null_mut();
    let mut psi: *mut MSIPATCHSEQUENCEINFOW;

    if !szProductPackagePath.is_null() {
        package_path = strdupAtoW(szProductPackagePath as LPCSTR) as *mut WCHAR;
        if package_path.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }

    psi = patchinfoAtoW(cPatchInfo, pPatchInfo);
    if psi.is_null() {
        free(package_path as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    r = MsiDetermineApplicablePatchesW(package_path as *const WCHAR, cPatchInfo, psi);
    if r == ERROR_SUCCESS as UINT {
        i = 0 as UINT;
        while (i as DWORD) < cPatchInfo {
            (*pPatchInfo.offset(i as isize)).dwOrder = (*psi.offset(i as isize)).dwOrder;
            (*pPatchInfo.offset(i as isize)).uStatus = (*psi.offset(i as isize)).uStatus;
            i = i.wrapping_add(1);
        }
    }
    free(package_path as *mut core::ffi::c_void);
    free_patchinfo(cPatchInfo, psi);
    return r;
}

unsafe extern "C" fn MSI_ApplicablePatchW(package: *mut MSIPACKAGE, patch: LPCWSTR) -> UINT {
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut patch_db: *mut MSIDATABASE = core::ptr::null_mut();
    let mut r: UINT;

    r = MSI_OpenDatabaseW(patch, MSIDBOPEN_READONLY, core::ptr::addr_of_mut!(patch_db));
    if r != ERROR_SUCCESS {
        WARN!("failed to open patch file %s\n", debugstr_w(patch));
        return r;
    }

    r = msi_get_suminfo((*patch_db).storage, 0, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*patch_db).hdr));
        return ERROR_FUNCTION_FAILED;
    }

    r = msi_check_patch_applicable(package, si);
    if r != ERROR_SUCCESS {
        TRACE!("patch not applicable\n");
    }

    msiobj_release(core::ptr::addr_of_mut!((*patch_db).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return r;
}

unsafe extern "C" fn MSI_ApplicablePatchXML(package: *mut MSIPACKAGE, desc: *mut IXMLDOMDocument) -> UINT {
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut list: *mut IXMLDOMNodeList = core::ptr::null_mut();
    let mut product_code: LPWSTR = core::ptr::null_mut();
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut s: BSTR = core::ptr::null_mut();

    product_code = msi_dup_property((*package).db, RUSTCONV_WSTR_7C445E840EBC.as_ptr()) as LPWSTR;
    if product_code.is_null() {
        /* FIXME: the property ProductCode should be written into the DB somewhere */
        ERR!("no product code to check\n");
        return ERROR_SUCCESS as UINT;
    }

    s = SysAllocString(RUSTCONV_WSTR_6CDC609E632D.as_ptr());
    hr = IXMLDOMDocument_selectNodes(desc, s, core::ptr::addr_of_mut!(list));
    SysFreeString(s);
    if hr != S_OK as HRESULT {
        return ERROR_INVALID_PATCH_XML as UINT;
    }

    while IXMLDOMNodeList_nextNode(list, core::ptr::addr_of_mut!(node)) == S_OK as HRESULT
        && r != ERROR_SUCCESS as UINT
    {
        hr = IXMLDOMNode_get_text(node, core::ptr::addr_of_mut!(s));
        IXMLDOMNode_Release(node);
        if hr == S_OK as HRESULT {
            if wcscmp(s as *const u16, product_code as *const u16) == 0 {
                r = ERROR_SUCCESS as UINT;
            }
            SysFreeString(s);
        }
    }
    IXMLDOMNodeList_Release(list);

    if r != ERROR_SUCCESS as UINT {
        TRACE!("patch not applicable\n");
    }

    free(product_code as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn determine_patch_sequence(
    package: *mut MSIPACKAGE,
    count: DWORD,
    info: *mut MSIPATCHSEQUENCEINFOW,
) -> UINT {
    let mut desc: *mut IXMLDOMDocument = core::ptr::null_mut();
    let mut i: DWORD = 0;

    if count > 1 as DWORD {
        FIXME!("patch ordering not supported\n");
    }

    i = 0 as DWORD;
    while i < count {
        'sw: {
            let dt: u32 = (*info.offset(i as isize)).ePatchDataType as u32;
            if dt == MSIPATCH_DATATYPE_PATCHFILE as u32 {
                if MSI_ApplicablePatchW(package, (*info.offset(i as isize)).szPatchData)
                    != ERROR_SUCCESS as UINT
                {
                    (*info.offset(i as isize)).dwOrder = !(0 as DWORD);
                    (*info.offset(i as isize)).uStatus = ERROR_PATCH_TARGET_NOT_FOUND as UINT;
                } else {
                    (*info.offset(i as isize)).dwOrder = i;
                    (*info.offset(i as isize)).uStatus = ERROR_SUCCESS as UINT;
                }
                break 'sw;
            } else if dt == MSIPATCH_DATATYPE_XMLPATH as u32 || dt == MSIPATCH_DATATYPE_XMLBLOB as u32 {
                let mut b: VARIANT_BOOL = 0;
                let mut hr: HRESULT = 0;
                let mut s: BSTR = core::ptr::null_mut();

                if desc.is_null() {
                    hr = CoCreateInstance(
                        core::ptr::addr_of!(CLSID_DOMDocument30),
                        core::ptr::null_mut::<IUnknown>(),
                        CLSCTX_INPROC_SERVER as DWORD,
                        core::ptr::addr_of!(IID_IXMLDOMDocument),
                        core::ptr::addr_of_mut!(desc) as *mut LPVOID,
                    );
                    if hr != S_OK as HRESULT {
                        ERR!("failed to create DOMDocument30 instance, %#lx\n", hr);
                        return ERROR_FUNCTION_FAILED as UINT;
                    }
                }

                s = SysAllocString((*info.offset(i as isize)).szPatchData);
                if (*info.offset(i as isize)).ePatchDataType as u32 == MSIPATCH_DATATYPE_XMLPATH as u32 {
                    let mut src: VARIANT = core::mem::zeroed();

                    (*core::ptr::addr_of_mut!(src)).n1.n2.vt = VT_BSTR as VARTYPE;
                    (*core::ptr::addr_of_mut!(src)).n1.n2.n3.bstrVal = s;
                    hr = IXMLDOMDocument_load(desc, src, core::ptr::addr_of_mut!(b));
                } else {
                    hr = IXMLDOMDocument_loadXML(desc, s, core::ptr::addr_of_mut!(b));
                }
                SysFreeString(s);
                if hr != S_OK as HRESULT {
                    ERR!("failed to parse patch description\n");
                    IXMLDOMDocument_Release(desc);
                    break 'sw;
                }

                if MSI_ApplicablePatchXML(package, desc) != ERROR_SUCCESS as UINT {
                    (*info.offset(i as isize)).dwOrder = !(0 as DWORD);
                    (*info.offset(i as isize)).uStatus = ERROR_PATCH_TARGET_NOT_FOUND as UINT;
                } else {
                    (*info.offset(i as isize)).dwOrder = i;
                    (*info.offset(i as isize)).uStatus = ERROR_SUCCESS as UINT;
                }
                break 'sw;
            } else {
                WARN!("unknown patch data type %u\n", (*info.offset(i as isize)).ePatchDataType as u32);
                (*info.offset(i as isize)).dwOrder = i;
                (*info.offset(i as isize)).uStatus = ERROR_SUCCESS as UINT;
                break 'sw;
            }
        }

        TRACE!(
            "szPatchData: %s\n",
            debugstr_w((*info.offset(i as isize)).szPatchData as *const WCHAR)
        );
        TRACE!("ePatchDataType: %u\n", (*info.offset(i as isize)).ePatchDataType as u32);
        TRACE!("dwOrder: %lu\n", (*info.offset(i as isize)).dwOrder);
        TRACE!("uStatus: %u\n", (*info.offset(i as isize)).uStatus);
        i = i.wrapping_add(1);
    }

    if !desc.is_null() {
        IXMLDOMDocument_Release(desc);
    }

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDetermineApplicablePatchesW(
    szProductPackagePath: *const WCHAR,
    cPatchInfo: DWORD,
    pPatchInfo: *mut MSIPATCHSEQUENCEINFOW,
) -> UINT {
    let mut r: UINT;
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();

    r = MSI_OpenPackageW(
        szProductPackagePath,
        0,
        core::ptr::addr_of_mut!(package),
    );
    if r != ERROR_SUCCESS {
        ERR!("failed to open package %u\n", r);
        return r;
    }
    r = determine_patch_sequence(package, cPatchInfo, pPatchInfo);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDeterminePatchSequenceA(
    product: *const core::ffi::c_char,
    usersid: *const core::ffi::c_char,
    context: MSIINSTALLCONTEXT,
    count: DWORD,
    patchinfo: *mut MSIPATCHSEQUENCEINFOA,
) -> UINT {
    let mut i: UINT;
    let mut r: UINT;
    let mut productW: *mut WCHAR;
    let mut usersidW: *mut WCHAR = core::ptr::null_mut();
    let mut patchinfoW: *mut MSIPATCHSEQUENCEINFOW;

    if product.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    productW = strdupAtoW(product);
    if productW.is_null() {
        return ERROR_OUTOFMEMORY;
    }
    if !usersid.is_null() {
        usersidW = strdupAtoW(usersid);
        if usersidW.is_null() {
            free(productW as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY;
        }
    }
    patchinfoW = patchinfoAtoW(count, patchinfo);
    if patchinfoW.is_null() {
        free(productW as *mut core::ffi::c_void);
        free(usersidW as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY;
    }
    r = MsiDeterminePatchSequenceW(
        productW as *const WCHAR,
        usersidW as *const WCHAR,
        context,
        count,
        patchinfoW,
    );
    if r == ERROR_SUCCESS {
        i = 0;
        while i < count {
            (*patchinfo.offset(i as isize)).dwOrder = (*patchinfoW.offset(i as isize)).dwOrder;
            (*patchinfo.offset(i as isize)).uStatus = (*patchinfoW.offset(i as isize)).uStatus;
            i = i.wrapping_add(1);
        }
    }
    free(productW as *mut core::ffi::c_void);
    free(usersidW as *mut core::ffi::c_void);
    free_patchinfo(count, patchinfoW);
    return r;
}

unsafe extern "C" fn open_package(
    product: *const WCHAR,
    usersid: *const WCHAR,
    context: MSIINSTALLCONTEXT,
    package: *mut *mut MSIPACKAGE,
) -> UINT {
    let mut r: UINT;
    let mut props: HKEY = core::ptr::null_mut();
    let mut localpath: *mut WCHAR;
    let mut sourcepath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    r = MSIREG_OpenInstallProps(
        product,
        context,
        usersid,
        core::ptr::addr_of_mut!(props),
        (FALSE) as BOOL,
    );
    if r != ERROR_SUCCESS {
        return ERROR_BAD_CONFIGURATION;
    }

    localpath = msi_reg_get_val_str(props, RUSTCONV_WSTR_D1FCC83071E3.as_ptr());
    if !localpath.is_null() {
        // a registry LocalPackage longer than MAX_PATH overflowed sourcepath (Wine 59c2487e)
        if lstrlenW(localpath as LPCWSTR) as usize >= ARRAY_SIZE!(sourcepath) as usize {
            free(localpath as *mut core::ffi::c_void);
            RegCloseKey(props);
            return ERROR_INSTALL_SOURCE_ABSENT as UINT;
        }
        lstrcpyW(
            core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as LPWSTR,
            localpath as LPCWSTR,
        );
        free(localpath as *mut core::ffi::c_void);
    }
    RegCloseKey(props);
    if localpath.is_null()
        || GetFileAttributesW(
            core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as LPCWSTR,
        ) == INVALID_FILE_ATTRIBUTES
    {
        let mut sz: DWORD = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        MsiSourceListGetInfoW(
            product as LPCWSTR,
            usersid as LPCWSTR,
            context,
            MSICODE_PRODUCT,
            (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
            core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as LPWSTR,
            core::ptr::addr_of_mut!(sz),
        );
        sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        MsiSourceListGetInfoW(
            product as LPCWSTR,
            usersid as LPCWSTR,
            context,
            MSICODE_PRODUCT,
            (INSTALLPROPERTY_PACKAGENAMEW).as_ptr(),
            core::ptr::addr_of_mut!(filename) as *mut WCHAR as LPWSTR,
            core::ptr::addr_of_mut!(sz),
        );
        lstrcatW(
            core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as LPWSTR,
            core::ptr::addr_of_mut!(filename) as *mut WCHAR as LPCWSTR,
        );
    }
    if GetFileAttributesW(
        core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as LPCWSTR,
    ) == INVALID_FILE_ATTRIBUTES
    {
        return ERROR_INSTALL_SOURCE_ABSENT;
    }

    return MSI_OpenPackageW(
        core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as LPCWSTR,
        0,
        package,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiDeterminePatchSequenceW(
    product: *const WCHAR,
    usersid: *const WCHAR,
    context: MSIINSTALLCONTEXT,
    count: DWORD,
    patchinfo: *mut MSIPATCHSEQUENCEINFOW,
) -> UINT {
    let mut r: UINT = 0;
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();

    if product.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    r = open_package(product, usersid, context, core::ptr::addr_of_mut!(package));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    r = determine_patch_sequence(package, count, patchinfo);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiConfigureProductExW(
    szProduct: LPCWSTR,
    iInstallLevel: ::core::ffi::c_int,
    eInstallState: INSTALLSTATE,
    szCommandLine: LPCWSTR,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut context: MSIINSTALLCONTEXT = Default::default();
    let mut r: UINT = 0;
    let mut sz: DWORD = 0;
    let mut sourcepath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut commandline: LPWSTR;

    if szProduct.is_null()
        || lstrlenW(szProduct)
            != (GUID_SIZE - 1) as ::core::ffi::c_int
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if eInstallState as ::core::ffi::c_int == INSTALLSTATE_ADVERTISED
        || eInstallState as ::core::ffi::c_int == INSTALLSTATE_SOURCE
    {
        return ERROR_CALL_NOT_IMPLEMENTED as UINT;
    }

    r = msi_locate_product(szProduct, core::ptr::addr_of_mut!(context));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    r = open_package(
        szProduct,
        core::ptr::null(),
        context,
        core::ptr::addr_of_mut!(package),
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    // " Installed=1" is never appended: room for it was dead (Wine d18e3b55)
    sz = 1 as DWORD;

    if !szCommandLine.is_null() {
        sz = sz.wrapping_add(lstrlenW(szCommandLine) as DWORD);
    }

    if eInstallState as ::core::ffi::c_int != INSTALLSTATE_DEFAULT {
        sz = sz.wrapping_add(lstrlenW(RUSTCONV_WSTR_88E5A7A6ADEA.as_ptr()) as DWORD);
    }

    if eInstallState as ::core::ffi::c_int == INSTALLSTATE_ABSENT {
        sz = sz.wrapping_add(lstrlenW(RUSTCONV_WSTR_854DA957A2E4.as_ptr()) as DWORD);
    }

    if (context as ::core::ffi::c_int) as u32 == MSIINSTALLCONTEXT_MACHINE {
        sz = sz.wrapping_add(lstrlenW(RUSTCONV_WSTR_B8C30F37FEE7.as_ptr()) as DWORD);
    }

    commandline = malloc(
        (sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    'end: {
        if commandline.is_null() {
            r = ERROR_OUTOFMEMORY as UINT;
            break 'end;
        }

        *commandline.offset(0 as isize) = 0 as WCHAR;
        if !szCommandLine.is_null() {
            lstrcpyW(commandline, szCommandLine);
        }

        if eInstallState as ::core::ffi::c_int != INSTALLSTATE_DEFAULT {
            lstrcatW(commandline, RUSTCONV_WSTR_88E5A7A6ADEA.as_ptr());
        }

        if eInstallState as ::core::ffi::c_int == INSTALLSTATE_ABSENT {
            lstrcatW(commandline, RUSTCONV_WSTR_854DA957A2E4.as_ptr());
        }

        if (context as ::core::ffi::c_int) as u32 == MSIINSTALLCONTEXT_MACHINE {
            lstrcatW(commandline, RUSTCONV_WSTR_B8C30F37FEE7.as_ptr());
        }

        sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        MsiSourceListGetInfoW(
            szProduct,
            core::ptr::null(),
            context,
            MSICODE_PRODUCT,
            (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
            addr_of_mut!(sourcepath) as LPWSTR,
            core::ptr::addr_of_mut!(sz),
        );

        sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        MsiSourceListGetInfoW(
            szProduct,
            core::ptr::null(),
            context,
            MSICODE_PRODUCT,
            (INSTALLPROPERTY_PACKAGENAMEW).as_ptr(),
            addr_of_mut!(filename) as LPWSTR,
            core::ptr::addr_of_mut!(sz),
        );

        lstrcatW(
            addr_of_mut!(sourcepath) as LPWSTR,
            addr_of_mut!(filename) as LPWSTR,
        );

        r = MSI_InstallPackage(
            package,
            addr_of_mut!(sourcepath) as LPCWSTR,
            commandline as LPCWSTR,
        );

        free(commandline as *mut ::core::ffi::c_void);
    }

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiConfigureProductExA(szProduct: LPCSTR, iInstallLevel: i32, eInstallState: INSTALLSTATE, szCommandLine: LPCSTR) -> UINT {
    let mut szwProduct: LPWSTR = core::ptr::null_mut();
    let mut szwCommandLine: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY as UINT;

    'end: {
        if !szProduct.is_null() {
            szwProduct = strdupAtoW(szProduct);
            if szwProduct.is_null() {
                break 'end;
            }
        }

        if !szCommandLine.is_null() {
            szwCommandLine = strdupAtoW(szCommandLine);
            if szwCommandLine.is_null() {
                break 'end;
            }
        }

        r = MsiConfigureProductExW(
            szwProduct as LPCWSTR,
            iInstallLevel,
            eInstallState,
            szwCommandLine as LPCWSTR,
        );
    }
    free(szwProduct as *mut core::ffi::c_void);
    free(szwCommandLine as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiConfigureProductA(szProduct: LPCSTR, iInstallLevel: i32, eInstallState: INSTALLSTATE) -> UINT {
    let mut szwProduct: LPWSTR = core::ptr::null_mut();
    let mut r: UINT;
    if !szProduct.is_null() {
        szwProduct = strdupAtoW(szProduct);
        if szwProduct.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }
    r = MsiConfigureProductW(szwProduct as LPCWSTR, iInstallLevel, eInstallState);
    free(szwProduct as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiConfigureProductW(
    szProduct: LPCWSTR,
    iInstallLevel: core::ffi::c_int,
    eInstallState: INSTALLSTATE,
) -> UINT {
    return MsiConfigureProductExW(szProduct, iInstallLevel, eInstallState, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductCodeA(szComponent: LPCSTR, szBuffer: LPSTR) -> UINT {
    let mut szwComponent: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut szwBuffer: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];

    if !szComponent.is_null() {
        szwComponent = strdupAtoW(szComponent);
        if szwComponent.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }

    *(core::ptr::addr_of_mut!(szwBuffer) as *mut WCHAR) = 0;
    r = MsiGetProductCodeW(szwComponent as LPCWSTR, core::ptr::addr_of_mut!(szwBuffer) as LPWSTR);

    if *(core::ptr::addr_of_mut!(szwBuffer) as *mut WCHAR) != 0 {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(szwBuffer) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            szBuffer,
            GUID_SIZE as ::core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
    }

    free(szwComponent as *mut ::core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductCodeW(szComponent: LPCWSTR, szBuffer: LPWSTR) -> UINT {
    let mut rc: UINT = 0;
    let mut index: UINT = 0;
    let mut compkey: HKEY = core::ptr::null_mut();
    let mut prodkey: HKEY = core::ptr::null_mut();
    let mut squashed_comp: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut squashed_prod: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut sz: DWORD = ARRAY_SIZE!(squashed_prod);

    'done: {
        if szComponent.is_null() || *szComponent == 0 {
            return ERROR_INVALID_PARAMETER;
        }

        if squash_guid(szComponent, squashed_comp.as_mut_ptr()) == 0 {
            return ERROR_INVALID_PARAMETER;
        }

        if MSIREG_OpenUserDataComponentKey(
            szComponent,
            core::ptr::null::<WCHAR>(),
            core::ptr::addr_of_mut!(compkey),
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
            && MSIREG_OpenUserDataComponentKey(
                szComponent,
                RUSTCONV_WSTR_AB2E5497B5D9.as_ptr(),
                core::ptr::addr_of_mut!(compkey),
                (FALSE) as BOOL,
            ) != ERROR_SUCCESS
        {
            return ERROR_UNKNOWN_COMPONENT;
        }

        rc = (RegEnumValueW(
            compkey,
            0,
            squashed_prod.as_mut_ptr(),
            core::ptr::addr_of_mut!(sz),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )) as UINT;
        if rc != ERROR_SUCCESS {
            RegCloseKey(compkey);
            return ERROR_UNKNOWN_COMPONENT;
        }

        /* check simple case, only one product */
        rc = (RegEnumValueW(
            compkey,
            1,
            squashed_prod.as_mut_ptr(),
            core::ptr::addr_of_mut!(sz),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )) as UINT;
        if rc == ERROR_NO_MORE_ITEMS {
            rc = ERROR_SUCCESS;
            break 'done;
        }

        index = 0;
        loop {
            rc = (RegEnumValueW(
                compkey,
                index,
                squashed_prod.as_mut_ptr(),
                core::ptr::addr_of_mut!(sz),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )) as UINT;
            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            index = index.wrapping_add(1);
            sz = GUID_SIZE;
            unsquash_guid(squashed_prod.as_mut_ptr(), szBuffer);

            if MSIREG_OpenProductKey(
                szBuffer,
                core::ptr::null::<WCHAR>(),
                MSIINSTALLCONTEXT_USERMANAGED,
                core::ptr::addr_of_mut!(prodkey),
                (FALSE) as BOOL,
            ) == ERROR_SUCCESS
                || MSIREG_OpenProductKey(
                    szBuffer,
                    core::ptr::null::<WCHAR>(),
                    MSIINSTALLCONTEXT_USERUNMANAGED,
                    core::ptr::addr_of_mut!(prodkey),
                    (FALSE) as BOOL,
                ) == ERROR_SUCCESS
                || MSIREG_OpenProductKey(
                    szBuffer,
                    core::ptr::null::<WCHAR>(),
                    MSIINSTALLCONTEXT_MACHINE,
                    core::ptr::addr_of_mut!(prodkey),
                    (FALSE) as BOOL,
                ) == ERROR_SUCCESS
            {
                RegCloseKey(prodkey);
                rc = ERROR_SUCCESS;
                break 'done;
            }
        }

        rc = ERROR_INSTALL_FAILURE;
    }

    RegCloseKey(compkey);
    unsquash_guid(squashed_prod.as_mut_ptr(), szBuffer);
    return rc;
}

unsafe extern "C" fn reg_get_value(
    mut hkey: HKEY,
    mut name: *const WCHAR,
    mut type_0: *mut DWORD,
) -> *mut WCHAR {
    let mut res: LONG = 0;
    if {
        res = RegQueryValueExW(
            hkey,
            name,
            core::ptr::null_mut::<DWORD>(),
            type_0,
            core::ptr::null_mut::<BYTE>(),
            core::ptr::null_mut::<DWORD>(),
        );
        res
    } != (ERROR_SUCCESS as i32)
    {
        return core::ptr::null_mut::<WCHAR>();
    }

    if *type_0 == REG_SZ {
        return msi_reg_get_val_str(hkey, name);
    }
    if *type_0 == REG_DWORD {
        let mut temp: [WCHAR; 11] = [0; 11];
        let mut val: DWORD = 0;

        if msi_reg_get_val_dword(hkey, name, &raw mut val) == 0 {
            return core::ptr::null_mut::<WCHAR>();
        }
        swprintf(
            &raw mut temp as *mut WCHAR,
            (ARRAY_SIZE!(temp)) as _,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            val,
        );
        return wcsdup(&raw mut temp as *mut WCHAR);
    }

    ERR!("unhandled value type %lu\n", *type_0);
    core::ptr::null_mut::<WCHAR>()
}

unsafe extern "C" fn MSI_GetProductInfo(
    szProduct: LPCWSTR,
    mut szAttribute: LPCWSTR,
    szValue: *mut awstring,
    pcchValueBuf: LPDWORD,
) -> UINT {
    static mut empty: [WCHAR; 1] = [0x0000u16];
    let mut context: MSIINSTALLCONTEXT = MSIINSTALLCONTEXT_USERUNMANAGED;
    let mut r: UINT = ERROR_UNKNOWN_PROPERTY;
    let mut prodkey: HKEY = core::ptr::null_mut();
    let mut userdata: HKEY = core::ptr::null_mut();
    let mut source: HKEY = core::ptr::null_mut();
    let mut val: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut packagecode: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
    let mut badconfig: BOOL = (FALSE) as BOOL;
    let mut res: LONG = 0;
    let mut type_0: DWORD = REG_NONE;

    if (!(*szValue).str_.w.is_null() && pcchValueBuf.is_null())
        || szProduct.is_null()
        || szAttribute.is_null()
    {
        return ERROR_INVALID_PARAMETER;
    }

    if squash_guid(szProduct, core::ptr::addr_of_mut!(squashed_pc) as LPWSTR) == 0 {
        return ERROR_INVALID_PARAMETER;
    }

    'done: {
        if {
            r = MSIREG_OpenProductKey(
                szProduct,
                core::ptr::null::<WCHAR>(),
                MSIINSTALLCONTEXT_USERMANAGED,
                core::ptr::addr_of_mut!(prodkey),
                (FALSE) as BOOL,
            );
            r != ERROR_SUCCESS
        } && {
            r = MSIREG_OpenProductKey(
                szProduct,
                core::ptr::null::<WCHAR>(),
                MSIINSTALLCONTEXT_USERUNMANAGED,
                core::ptr::addr_of_mut!(prodkey),
                (FALSE) as BOOL,
            );
            r != ERROR_SUCCESS
        } && {
            r = MSIREG_OpenProductKey(
                szProduct,
                core::ptr::null::<WCHAR>(),
                MSIINSTALLCONTEXT_MACHINE,
                core::ptr::addr_of_mut!(prodkey),
                (FALSE) as BOOL,
            );
            r == ERROR_SUCCESS
        } {
            context = MSIINSTALLCONTEXT_MACHINE;
        }

        if wcscmp(szAttribute, (INSTALLPROPERTY_HELPLINKW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_HELPTELEPHONEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_INSTALLDATEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_INSTALLEDPRODUCTNAMEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_INSTALLLOCATIONW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_INSTALLSOURCEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_PUBLISHERW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_URLINFOABOUTW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_URLUPDATEINFOW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_VERSIONMINORW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_VERSIONMAJORW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_VERSIONSTRINGW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_PRODUCTIDW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_REGCOMPANYW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_REGOWNERW).as_ptr()) == 0
        {
            if prodkey.is_null() {
                r = ERROR_UNKNOWN_PRODUCT;
                break 'done;
            }
            if MSIREG_OpenInstallProps(
                szProduct,
                context,
                core::ptr::null::<WCHAR>(),
                core::ptr::addr_of_mut!(userdata),
                (FALSE) as BOOL,
            ) != 0
            {
                r = ERROR_UNKNOWN_PROPERTY;
                break 'done;
            }

            if wcscmp(szAttribute, (INSTALLPROPERTY_INSTALLEDPRODUCTNAMEW).as_ptr()) == 0 {
                szAttribute = RUSTCONV_WSTR_B242AF06724D.as_ptr();
            } else if wcscmp(szAttribute, (INSTALLPROPERTY_VERSIONSTRINGW).as_ptr()) == 0 {
                szAttribute = RUSTCONV_WSTR_A53534ACF67B.as_ptr();
            }

            val = reg_get_value(
                userdata,
                szAttribute,
                core::ptr::addr_of_mut!(type_0),
            );
            if val.is_null() {
                val = core::ptr::addr_of_mut!(empty) as *mut WCHAR;
            }
            RegCloseKey(userdata);
        } else if wcscmp(szAttribute, (INSTALLPROPERTY_INSTANCETYPEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_TRANSFORMSW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_LANGUAGEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_PRODUCTNAMEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_ASSIGNMENTTYPEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_PACKAGECODEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_VERSIONW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_PRODUCTICONW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_PACKAGENAMEW).as_ptr()) == 0
            || wcscmp(szAttribute, (INSTALLPROPERTY_AUTHORIZED_LUA_APPW).as_ptr()) == 0
        {
            if prodkey.is_null() {
                r = ERROR_UNKNOWN_PRODUCT;
                break 'done;
            }

            if wcscmp(szAttribute, (INSTALLPROPERTY_ASSIGNMENTTYPEW).as_ptr()) == 0 {
                szAttribute = RUSTCONV_WSTR_0CCFD734403A.as_ptr();
            }

            if wcscmp(szAttribute, (INSTALLPROPERTY_PACKAGENAMEW).as_ptr()) == 0 {
                res = RegOpenKeyW(
                    prodkey,
                    RUSTCONV_WSTR_A2200A5F3696.as_ptr(),
                    core::ptr::addr_of_mut!(source),
                );
                if res != (ERROR_SUCCESS as LONG) {
                    r = ERROR_UNKNOWN_PRODUCT;
                    break 'done;
                }

                val = reg_get_value(
                    source,
                    szAttribute,
                    core::ptr::addr_of_mut!(type_0),
                );
                if val.is_null() {
                    val = core::ptr::addr_of_mut!(empty) as *mut WCHAR;
                }

                RegCloseKey(source);
            } else {
                val = reg_get_value(
                    prodkey,
                    szAttribute,
                    core::ptr::addr_of_mut!(type_0),
                );
                if val.is_null() {
                    val = core::ptr::addr_of_mut!(empty) as *mut WCHAR;
                }
            }

            if val != core::ptr::addr_of_mut!(empty) as *mut WCHAR
                && type_0 != REG_DWORD
                && wcscmp(szAttribute, (INSTALLPROPERTY_PACKAGECODEW).as_ptr()) == 0
            {
                if (lstrlenW(val as LPCWSTR)) as u32 != SQUASHED_GUID_SIZE - 1 {
                    badconfig = (TRUE) as BOOL;
                } else {
                    unsquash_guid(
                        val as LPCWSTR,
                        core::ptr::addr_of_mut!(packagecode) as LPWSTR,
                    );
                    free(val as *mut core::ffi::c_void);
                    val = wcsdup(core::ptr::addr_of_mut!(packagecode) as *mut WCHAR)
                        as *mut WCHAR;
                }
            }
        }

        if val.is_null() {
            r = ERROR_UNKNOWN_PROPERTY;
            break 'done;
        }

        if !pcchValueBuf.is_null() {
            let mut len: i32 = lstrlenW(val as LPCWSTR);

            /* If szBuffer (szValue->str) is NULL, there's no need to copy the value
             * out.  Also, *pcchValueBuf may be uninitialized in this case, so we
             * can't rely on its value.
             */
            if !(*szValue).str_.a.is_null() || !(*szValue).str_.w.is_null() {
                let mut size: DWORD = *pcchValueBuf;
                if (len as DWORD) < size {
                    r = msi_strcpy_to_awstring(
                        val,
                        len,
                        szValue,
                        core::ptr::addr_of_mut!(size),
                    );
                } else {
                    r = ERROR_MORE_DATA;
                }
            }

            if badconfig == 0 {
                *pcchValueBuf = len as DWORD;
            }
        }

        if badconfig != 0 {
            r = ERROR_BAD_CONFIGURATION;
        }

        if val != core::ptr::addr_of_mut!(empty) as *mut WCHAR {
            free(val as *mut core::ffi::c_void);
        }
    }

    RegCloseKey(prodkey);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductInfoA(
    szProduct: LPCSTR,
    szAttribute: LPCSTR,
    szBuffer: LPSTR,
    pcchValueBuf: LPDWORD,
) -> UINT {
    let mut szwProduct: LPWSTR = core::ptr::null_mut();
    let mut szwAttribute: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;
    let mut buffer: awstring = core::mem::zeroed();
    WINE_TRACE!("%s %s %p %p\n", debugstr_a(szProduct as *const core::ffi::c_char), debugstr_a(szAttribute as *const core::ffi::c_char), szBuffer, pcchValueBuf);
    'end: {
        szwProduct = strdupAtoW(szProduct);
        if szProduct != core::ptr::null() && szwProduct.is_null() {
            break 'end;
        }

        szwAttribute = strdupAtoW(szAttribute);
        if szAttribute != core::ptr::null() && szwAttribute.is_null() {
            break 'end;
        }

        buffer.unicode = (FALSE as i32);
        buffer.str_.a = szBuffer;

        r = MSI_GetProductInfo(
            szwProduct as LPCWSTR,
            szwAttribute as LPCWSTR,
            core::ptr::addr_of_mut!(buffer),
            pcchValueBuf,
        );
    }
    free(szwProduct as *mut core::ffi::c_void);
    free(szwAttribute as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductInfoW(
    szProduct: LPCWSTR,
    szAttribute: LPCWSTR,
    szBuffer: LPWSTR,
    pcchValueBuf: LPDWORD,
) -> UINT {
    let mut buffer: awstring = core::mem::zeroed();

    buffer.unicode = (TRUE as i32);
    buffer.str_.w = szBuffer;

    return MSI_GetProductInfo(
        szProduct,
        szAttribute,
        core::ptr::addr_of_mut!(buffer),
        pcchValueBuf,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductInfoExA(
    szProductCode: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    szProperty: LPCSTR,
    szValue: LPSTR,
    pcchValue: LPDWORD,
) -> UINT {
    let mut product: LPWSTR = core::ptr::null_mut();
    let mut usersid: LPWSTR = core::ptr::null_mut();
    let mut property: LPWSTR = core::ptr::null_mut();
    let mut value: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut r: UINT = 0;

    if !szValue.is_null() && pcchValue.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if !szProductCode.is_null() {
        product = strdupAtoW(szProductCode);
    }
    if !szUserSid.is_null() {
        usersid = strdupAtoW(szUserSid);
    }
    if !szProperty.is_null() {
        property = strdupAtoW(szProperty);
    }

    r = MsiGetProductInfoExW(
        product as LPCWSTR,
        usersid as LPCWSTR,
        dwContext,
        property as LPCWSTR,
        core::ptr::null_mut(),
        &raw mut len,
    );
    'done: {
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        len = len.wrapping_add(1);
        value = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as LPWSTR;
        if value.is_null() {
            r = ERROR_OUTOFMEMORY as UINT;
            break 'done;
        }

        r = MsiGetProductInfoExW(
            product as LPCWSTR,
            usersid as LPCWSTR,
            dwContext,
            property as LPCWSTR,
            value,
            &raw mut len,
        );
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        if pcchValue.is_null() {
            break 'done;
        }

        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            value as LPCWSTR,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as DWORD;
        if *pcchValue >= len {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                value as LPCWSTR,
                -1,
                szValue,
                len as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
        } else if !szValue.is_null() {
            r = ERROR_MORE_DATA as UINT;
            if *pcchValue > 0 as DWORD {
                *szValue = 0 as CHAR;
            }
        }

        if *pcchValue <= len || szValue.is_null() {
            len = (len as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>())
                .wrapping_sub(1 as usize) as DWORD;
        }

        *pcchValue = len.wrapping_sub(1 as DWORD);
    }

    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(property as *mut core::ffi::c_void);
    free(value as *mut core::ffi::c_void);

    return r;
}

unsafe extern "C" fn copy_outval(
    mut val: *const WCHAR,
    mut out: *mut WCHAR,
    mut size: *mut DWORD,
) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;

    if val.is_null() {
        return ERROR_UNKNOWN_PROPERTY as UINT;
    }

    if !out.is_null() {
        if lstrlenW(val as LPCWSTR) as DWORD >= *size {
            r = ERROR_MORE_DATA as UINT;
            if *size > 0 as DWORD {
                *out = '\0' as WCHAR;
            }
        } else {
            lstrcpyW(out as LPWSTR, val as LPCWSTR);
        }
    }

    if !size.is_null() {
        *size = lstrlenW(val as LPCWSTR) as DWORD;
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductInfoExW(
    szProductCode: LPCWSTR,
    szUserSid: LPCWSTR,
    dwContext: MSIINSTALLCONTEXT,
    mut szProperty: LPCWSTR,
    szValue: LPWSTR,
    pcchValue: LPDWORD,
) -> UINT {
    let mut val: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut package: LPCWSTR = core::ptr::null();
    let mut props: HKEY = core::ptr::null_mut();
    let mut prod: HKEY = core::ptr::null_mut();
    let mut classes: HKEY = core::ptr::null_mut();
    let mut managed: HKEY = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut type_: DWORD = 0;
    let mut r: UINT = ERROR_UNKNOWN_PRODUCT;

    'done: {
        if szProductCode.is_null()
            || squash_guid(szProductCode, squashed_pc.as_mut_ptr()) == 0
        {
            return ERROR_INVALID_PARAMETER;
        }

        if !szValue.is_null() && pcchValue.is_null() {
            return ERROR_INVALID_PARAMETER;
        }

        if dwContext != MSIINSTALLCONTEXT_USERUNMANAGED
            && dwContext != MSIINSTALLCONTEXT_USERMANAGED
            && dwContext != MSIINSTALLCONTEXT_MACHINE
        {
            return ERROR_INVALID_PARAMETER;
        }

        if szProperty.is_null() || *szProperty == 0 {
            return ERROR_INVALID_PARAMETER;
        }

        if dwContext == MSIINSTALLCONTEXT_MACHINE && !szUserSid.is_null() {
            return ERROR_INVALID_PARAMETER;
        }

        /* FIXME: dwContext is provided, no need to search for it */
        MSIREG_OpenProductKey(
            szProductCode,
            core::ptr::null(),
            MSIINSTALLCONTEXT_USERMANAGED,
            core::ptr::addr_of_mut!(managed),
            (FALSE) as BOOL,
        );
        MSIREG_OpenProductKey(
            szProductCode,
            core::ptr::null(),
            MSIINSTALLCONTEXT_USERUNMANAGED,
            core::ptr::addr_of_mut!(prod),
            (FALSE) as BOOL,
        );

        MSIREG_OpenInstallProps(
            szProductCode,
            dwContext,
            core::ptr::null(),
            core::ptr::addr_of_mut!(props),
            (FALSE) as BOOL,
        );

        if dwContext == MSIINSTALLCONTEXT_USERUNMANAGED {
            package = (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr();

            if props.is_null() && prod.is_null() {
                break 'done;
            }
        } else if dwContext == MSIINSTALLCONTEXT_USERMANAGED {
            package = RUSTCONV_WSTR_FB6875091978.as_ptr();

            if props.is_null() && managed.is_null() {
                break 'done;
            }
        } else if dwContext == MSIINSTALLCONTEXT_MACHINE {
            package = (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr();
            MSIREG_OpenProductKey(
                szProductCode,
                core::ptr::null(),
                dwContext,
                core::ptr::addr_of_mut!(classes),
                (FALSE) as BOOL,
            );

            if props.is_null() && classes.is_null() {
                break 'done;
            }
        }

        if wcscmp(szProperty, (INSTALLPROPERTY_HELPLINKW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_HELPTELEPHONEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_INSTALLDATEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_INSTALLEDPRODUCTNAMEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_INSTALLLOCATIONW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_INSTALLSOURCEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_PUBLISHERW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_URLINFOABOUTW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_URLUPDATEINFOW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_VERSIONMINORW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_VERSIONMAJORW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_VERSIONSTRINGW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_PRODUCTIDW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_REGCOMPANYW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_REGOWNERW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_INSTANCETYPEW).as_ptr()) == 0
        {
            val = reg_get_value(props, package, core::ptr::addr_of_mut!(type_));
            if val.is_null() {
                if !prod.is_null() || !classes.is_null() {
                    r = ERROR_UNKNOWN_PROPERTY;
                }

                break 'done;
            }

            free(val as *mut core::ffi::c_void);

            if wcscmp(szProperty, (INSTALLPROPERTY_INSTALLEDPRODUCTNAMEW).as_ptr()) == 0 {
                szProperty = RUSTCONV_WSTR_B242AF06724D.as_ptr();
            } else if wcscmp(szProperty, (INSTALLPROPERTY_VERSIONSTRINGW).as_ptr()) == 0 {
                szProperty = RUSTCONV_WSTR_A53534ACF67B.as_ptr();
            }

            val = reg_get_value(props, szProperty, core::ptr::addr_of_mut!(type_));
            if val.is_null() {
                val = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr());
            }

            r = copy_outval(val, szValue, pcchValue);
        } else if wcscmp(szProperty, (INSTALLPROPERTY_TRANSFORMSW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_LANGUAGEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_PRODUCTNAMEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_PACKAGECODEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_VERSIONW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_PRODUCTICONW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_PACKAGENAMEW).as_ptr()) == 0
            || wcscmp(szProperty, (INSTALLPROPERTY_AUTHORIZED_LUA_APPW).as_ptr()) == 0
        {
            if prod.is_null() && classes.is_null() {
                break 'done;
            }

            if dwContext == MSIINSTALLCONTEXT_USERUNMANAGED {
                hkey = prod;
            } else if dwContext == MSIINSTALLCONTEXT_USERMANAGED {
                hkey = managed;
            } else if dwContext == MSIINSTALLCONTEXT_MACHINE {
                hkey = classes;
            }

            val = reg_get_value(hkey, szProperty, core::ptr::addr_of_mut!(type_));
            if val.is_null() {
                val = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr());
            }

            r = copy_outval(val, szValue, pcchValue);
        } else if wcscmp(szProperty, (INSTALLPROPERTY_PRODUCTSTATEW).as_ptr()) == 0 {
            if dwContext == MSIINSTALLCONTEXT_MACHINE {
                if !props.is_null() {
                    val = reg_get_value(props, package, core::ptr::addr_of_mut!(type_));
                    if val.is_null() {
                        break 'done;
                    }

                    free(val as *mut core::ffi::c_void);
                    val = wcsdup(RUSTCONV_WSTR_8432386E2C3B.as_ptr());
                } else {
                    val = wcsdup(RUSTCONV_WSTR_60864AAE2645.as_ptr());
                }

                r = copy_outval(val, szValue, pcchValue);
                break 'done;
            } else if !props.is_null()
                && {
                    val = reg_get_value(props, package, core::ptr::addr_of_mut!(type_));
                    !val.is_null()
                }
            {
                free(val as *mut core::ffi::c_void);
                val = wcsdup(RUSTCONV_WSTR_8432386E2C3B.as_ptr());
                r = copy_outval(val, szValue, pcchValue);
                break 'done;
            }

            if !prod.is_null() || !managed.is_null() {
                val = wcsdup(RUSTCONV_WSTR_60864AAE2645.as_ptr());
            } else {
                break 'done;
            }

            r = copy_outval(val, szValue, pcchValue);
        } else if wcscmp(szProperty, (INSTALLPROPERTY_ASSIGNMENTTYPEW).as_ptr()) == 0 {
            if prod.is_null() && classes.is_null() {
                break 'done;
            }

            /* FIXME */
            val = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr());
            r = copy_outval(val, szValue, pcchValue);
        } else {
            r = ERROR_UNKNOWN_PROPERTY;
        }
    }

    RegCloseKey(props);
    RegCloseKey(prod);
    RegCloseKey(managed);
    RegCloseKey(classes);
    free(val as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPatchFileListA(
    szProductCode: LPCSTR,
    szPatchList: LPCSTR,
    pcFiles: LPDWORD,
    pphFileRecords: *mut *mut MSIHANDLE,
) -> UINT {
    // FIXME("(%s, %s, %p, %p) stub!\n", debugstr_a(szProductCode), debugstr_a(szPatchList), pcFiles, pphFileRecords);
    ERROR_FUNCTION_FAILED
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPatchFileListW(
    szProductCode: LPCWSTR,
    szPatchList: LPCWSTR,
    pcFiles: LPDWORD,
    pphFileRecords: *mut *mut MSIHANDLE,
) -> UINT {
    // FIXME("(%s, %s, %p, %p) stub!\n", debugstr_w(szProductCode), debugstr_w(szPatchList), pcFiles, pphFileRecords);
    ERROR_FUNCTION_FAILED
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPatchInfoExA(
    szPatchCode: LPCSTR,
    szProductCode: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    szProperty: LPCSTR,
    lpValue: LPSTR,
    pcchValue: *mut DWORD,
) -> UINT {
    let mut patch: LPWSTR = core::ptr::null_mut();
    let mut product: LPWSTR = core::ptr::null_mut();
    let mut usersid: LPWSTR = core::ptr::null_mut();
    let mut property: LPWSTR = core::ptr::null_mut();
    let mut val: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut r: UINT = 0;

    if !lpValue.is_null() && pcchValue.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    'done: {
        if !szPatchCode.is_null() {
            patch = strdupAtoW(szPatchCode);
        }
        if !szProductCode.is_null() {
            product = strdupAtoW(szProductCode);
        }
        if !szUserSid.is_null() {
            usersid = strdupAtoW(szUserSid);
        }
        if !szProperty.is_null() {
            property = strdupAtoW(szProperty);
        }

        len = 0 as DWORD;
        r = MsiGetPatchInfoExW(
            patch as LPCWSTR,
            product as LPCWSTR,
            usersid as LPCWSTR,
            dwContext,
            property as LPCWSTR,
            core::ptr::null_mut(),
            &raw mut len,
        );
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        len = len.wrapping_add(1);
        val = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as size_t) as LPWSTR;
        if val.is_null() {
            r = ERROR_OUTOFMEMORY as UINT;
            break 'done;
        }

        r = MsiGetPatchInfoExW(
            patch as LPCWSTR,
            product as LPCWSTR,
            usersid as LPCWSTR,
            dwContext,
            property as LPCWSTR,
            val,
            &raw mut len,
        );
        if r != ERROR_SUCCESS as UINT || pcchValue.is_null() {
            break 'done;
        }

        if !lpValue.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                val as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                lpValue,
                (*pcchValue).wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
        }

        len = lstrlenW(val as LPCWSTR) as DWORD;
        if (*val as ::core::ffi::c_int != 0 && *pcchValue < len.wrapping_add(1 as DWORD))
            || lpValue.is_null()
        {
            if !lpValue.is_null() {
                r = ERROR_MORE_DATA as UINT;
                *lpValue.offset((*pcchValue).wrapping_sub(1 as DWORD) as isize) = 0 as CHAR;
            }

            *pcchValue = (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        } else {
            *pcchValue = len;
        }
    }

    free(val as *mut core::ffi::c_void);
    free(patch as *mut core::ffi::c_void);
    free(product as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(property as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPatchInfoExW(
    szPatchCode: LPCWSTR,
    mut szProductCode: LPCWSTR,
    mut szUserSid: LPCWSTR,
    mut dwContext: MSIINSTALLCONTEXT,
    mut szProperty: LPCWSTR,
    lpValue: LPWSTR,
    pcchValue: *mut DWORD,
) -> UINT {
    let mut val: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut squashed_patch: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut udprod: HKEY = core::ptr::null_mut();
    let mut prod: HKEY = core::ptr::null_mut();
    let mut props: HKEY = core::ptr::null_mut();
    let mut patch: HKEY = core::ptr::null_mut();
    let mut patches: HKEY = core::ptr::null_mut();
    let mut udpatch: HKEY = core::ptr::null_mut();
    let mut datakey: HKEY = core::ptr::null_mut();
    let mut prodpatches: HKEY = core::ptr::null_mut();
    let mut r: UINT = ERROR_UNKNOWN_PRODUCT;
    let mut len: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut res: LONG = 0;

    WINE_TRACE!("(%s, %s, %s, %d, %s, %p, %p)\n", debugstr_w(szPatchCode as *const WCHAR), debugstr_w(szProductCode as *const WCHAR), debugstr_w(szUserSid as *const WCHAR), dwContext as ::core::ffi::c_uint, debugstr_w(szProperty as *const WCHAR), lpValue, pcchValue);

    'done: {
        if szProductCode.is_null()
            || squash_guid(szProductCode, &raw mut squashed_pc as LPWSTR) == 0
        {
            return ERROR_INVALID_PARAMETER;
        }

        if szPatchCode.is_null()
            || squash_guid(szPatchCode, &raw mut squashed_patch as LPWSTR) == 0
        {
            return ERROR_INVALID_PARAMETER;
        }

        if szProperty.is_null() {
            return ERROR_INVALID_PARAMETER;
        }

        if !lpValue.is_null() && pcchValue.is_null() {
            return ERROR_INVALID_PARAMETER;
        }

        if dwContext != MSIINSTALLCONTEXT_USERMANAGED
            && dwContext != MSIINSTALLCONTEXT_USERUNMANAGED
            && dwContext != MSIINSTALLCONTEXT_MACHINE
        {
            return ERROR_INVALID_PARAMETER;
        }

        if dwContext == MSIINSTALLCONTEXT_MACHINE && !szUserSid.is_null() {
            return ERROR_INVALID_PARAMETER;
        }

        if !szUserSid.is_null() && wcscmp(szUserSid, RUSTCONV_WSTR_AB2E5497B5D9.as_ptr()) == 0 {
            return ERROR_INVALID_PARAMETER;
        }

        if MSIREG_OpenUserDataProductKey(
            szProductCode,
            dwContext,
            core::ptr::null::<WCHAR>(),
            &raw mut udprod,
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
        {
            break 'done;
        }

        if MSIREG_OpenInstallProps(
            szProductCode,
            dwContext,
            core::ptr::null::<WCHAR>(),
            &raw mut props,
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
        {
            break 'done;
        }

        r = ERROR_UNKNOWN_PATCH;

        res = RegOpenKeyExW(
            udprod,
            RUSTCONV_WSTR_232DBADEBF85.as_ptr(),
            0,
            KEY_READ,
            &raw mut patches,
        );
        if res != (ERROR_SUCCESS as LONG) {
            break 'done;
        }

        res = RegOpenKeyExW(
            patches,
            &raw mut squashed_patch as LPWSTR,
            0,
            KEY_READ,
            &raw mut patch,
        );
        if res != (ERROR_SUCCESS as LONG) {
            break 'done;
        }

        if wcscmp(szProperty, (INSTALLPROPERTY_TRANSFORMSW).as_ptr()) == 0 {
            if MSIREG_OpenProductKey(
                szProductCode,
                core::ptr::null::<WCHAR>(),
                dwContext,
                &raw mut prod,
                (FALSE) as BOOL,
            ) != ERROR_SUCCESS
            {
                break 'done;
            }

            res = RegOpenKeyExW(
                prod,
                RUSTCONV_WSTR_232DBADEBF85.as_ptr(),
                0,
                KEY_ALL_ACCESS,
                &raw mut prodpatches,
            );
            if res != (ERROR_SUCCESS as LONG) {
                break 'done;
            }

            datakey = prodpatches;
            szProperty = &raw mut squashed_patch as *mut WCHAR as LPCWSTR;
        } else {
            if MSIREG_OpenUserDataPatchKey(
                szPatchCode,
                dwContext,
                &raw mut udpatch,
                (FALSE) as BOOL,
            ) != ERROR_SUCCESS
            {
                break 'done;
            }

            if wcscmp(szProperty, (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr()) == 0 {
                if dwContext == MSIINSTALLCONTEXT_USERMANAGED {
                    szProperty = RUSTCONV_WSTR_FB6875091978.as_ptr();
                }
                datakey = udpatch;
            } else if wcscmp(szProperty, (INSTALLPROPERTY_INSTALLDATEW).as_ptr()) == 0 {
                datakey = patch;
                szProperty = RUSTCONV_WSTR_F6FB2E66D843.as_ptr();
            } else if wcscmp(szProperty, (INSTALLPROPERTY_UNINSTALLABLEW).as_ptr()) == 0
                || wcscmp(szProperty, (INSTALLPROPERTY_PATCHSTATEW).as_ptr()) == 0
                || wcscmp(szProperty, (INSTALLPROPERTY_DISPLAYNAMEW).as_ptr()) == 0
                || wcscmp(szProperty, (INSTALLPROPERTY_MOREINFOURLW).as_ptr()) == 0
            {
                datakey = patch;
            } else {
                r = ERROR_UNKNOWN_PROPERTY;
                break 'done;
            }
        }

        val = reg_get_value(datakey, szProperty, &raw mut type_0);
        if val.is_null() {
            val = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr());
        }

        r = ERROR_SUCCESS;

        if pcchValue.is_null() {
            break 'done;
        }

        if !lpValue.is_null() {
            lstrcpynW(lpValue, val, (*pcchValue) as i32);
        }

        len = (lstrlenW(val)) as DWORD;
        if (*val != 0 && *pcchValue < len + 1) || lpValue.is_null() {
            if !lpValue.is_null() {
                r = ERROR_MORE_DATA;
            }

            *pcchValue = len * core::mem::size_of::<WCHAR>() as DWORD;
        }

        *pcchValue = len;
    }

    free((val).cast());
    RegCloseKey(prodpatches);
    RegCloseKey(prod);
    RegCloseKey(patch);
    RegCloseKey(patches);
    RegCloseKey(udpatch);
    RegCloseKey(props);
    RegCloseKey(udprod);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPatchInfoA(
    patch: LPCSTR,
    attr: LPCSTR,
    buffer: LPSTR,
    buflen: LPDWORD,
) -> UINT {
    let mut r: UINT = ERROR_OUTOFMEMORY as UINT;
    let mut size: DWORD = 0;
    let mut patchW: LPWSTR = core::ptr::null_mut();
    let mut attrW: LPWSTR = core::ptr::null_mut();
    let mut bufferW: LPWSTR = core::ptr::null_mut();

    if patch.is_null() || attr.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    // a buffer without a length to bound it (Wine 2bb2c9aa)
    if !buffer.is_null() && buflen.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    'done: {
        patchW = strdupAtoW(patch) as LPWSTR;
        if patchW.is_null() {
            break 'done;
        }

        attrW = strdupAtoW(attr) as LPWSTR;
        if attrW.is_null() {
            break 'done;
        }

        size = 0 as DWORD;
        r = MsiGetPatchInfoW(
            patchW as LPCWSTR,
            attrW as LPCWSTR,
            core::ptr::null_mut(),
            &mut size,
        );
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        size = size.wrapping_add(1);
        bufferW = malloc((size as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
        if bufferW.is_null() {
            r = ERROR_OUTOFMEMORY as UINT;
            break 'done;
        }

        r = MsiGetPatchInfoW(
            patchW as LPCWSTR,
            attrW as LPCWSTR,
            bufferW,
            &mut size,
        );
        if r == ERROR_SUCCESS as UINT {
            let len: core::ffi::c_int = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                bufferW as LPCWSTR,
                -(1 as core::ffi::c_int),
                core::ptr::null_mut(),
                0 as core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            if len as DWORD > *buflen {
                r = ERROR_MORE_DATA as UINT;
            } else if !buffer.is_null() {
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    bufferW as LPCWSTR,
                    -(1 as core::ffi::c_int),
                    buffer,
                    *buflen as core::ffi::c_int,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
            }

            *buflen = (len - 1 as core::ffi::c_int) as DWORD;
        }
    }

    free((patchW).cast());
    free((attrW).cast());
    free((bufferW).cast());
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPatchInfoW(
    patch: LPCWSTR,
    attr: LPCWSTR,
    buffer: LPWSTR,
    buflen: LPDWORD,
) -> UINT {
    let mut r: UINT;
    let mut product: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
    let mut index: DWORD;

    if patch.is_null() || attr.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    // a buffer without a length to bound it (Wine 2bb2c9aa)
    if !buffer.is_null() && buflen.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if wcscmp((INSTALLPROPERTY_LOCALPACKAGEW).as_ptr(), attr) != 0 {
        return ERROR_UNKNOWN_PROPERTY as UINT;
    }

    index = 0 as DWORD;
    while 1 != 0 {
        r = MsiEnumProductsW(index, &raw mut product as LPWSTR);
        if r != ERROR_SUCCESS as UINT {
            break;
        }

        r = MsiGetPatchInfoExW(
            patch,
            &raw mut product as *mut WCHAR as LPCWSTR,
            core::ptr::null(),
            MSIINSTALLCONTEXT_USERMANAGED as UINT,
            attr,
            buffer,
            buflen,
        );
        if r == ERROR_SUCCESS as UINT || r == ERROR_MORE_DATA as UINT {
            return r;
        }

        r = MsiGetPatchInfoExW(
            patch,
            &raw mut product as *mut WCHAR as LPCWSTR,
            core::ptr::null(),
            MSIINSTALLCONTEXT_USERUNMANAGED as UINT,
            attr,
            buffer,
            buflen,
        );
        if r == ERROR_SUCCESS as UINT || r == ERROR_MORE_DATA as UINT {
            return r;
        }

        r = MsiGetPatchInfoExW(
            patch,
            &raw mut product as *mut WCHAR as LPCWSTR,
            core::ptr::null(),
            MSIINSTALLCONTEXT_MACHINE as UINT,
            attr,
            buffer,
            buflen,
        );
        if r == ERROR_SUCCESS as UINT || r == ERROR_MORE_DATA as UINT {
            return r;
        }

        index = index.wrapping_add(1);
    }

    return ERROR_UNKNOWN_PRODUCT as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiEnableLogA(
    dwLogMode: DWORD,
    szLogFile: *const i8,
    attributes: DWORD,
) -> UINT {
    let mut szwLogFile: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = 0;

    WINE_TRACE!("%#lx, %s, %#lx\n", dwLogMode, debugstr_a(szLogFile), attributes);

    if !szLogFile.is_null() {
        szwLogFile = strdupAtoW(szLogFile as LPCSTR);
        if szwLogFile.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }

    r = MsiEnableLogW(dwLogMode, szwLogFile as *const WCHAR, attributes);
    free(szwLogFile as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiEnableLogW(dwLogMode: DWORD, szLogFile: *const WCHAR, attributes: DWORD) -> UINT {
    free(gszLogFile as *mut core::ffi::c_void);
    gszLogFile = core::ptr::null_mut();
    if !szLogFile.is_null() {
        let file: HANDLE;

        if (attributes & INSTALLLOGATTRIBUTES_APPEND) == 0 {
            DeleteFileW(szLogFile as LPCWSTR);
        }
        file = CreateFileW(
            szLogFile as LPCWSTR,
            GENERIC_WRITE,
            FILE_SHARE_WRITE,
            core::ptr::null_mut(),
            OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            core::ptr::null_mut(),
        );
        if file != INVALID_HANDLE_VALUE {
            gszLogFile = wcsdup(szLogFile);
            CloseHandle(file);
        } else {
            ERR!(
                "unable to enable log %s (%lu)\n",
                debugstr_w(szLogFile),
                GetLastError()
            );
        }
    }

    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiEnumComponentCostsA(
    handle: MSIHANDLE,
    component: *const core::ffi::c_char,
    index: DWORD,
    state: INSTALLSTATE,
    drive: *mut core::ffi::c_char,
    buflen: *mut DWORD,
    cost: *mut core::ffi::c_int,
    temp: *mut core::ffi::c_int,
) -> UINT {
    let mut r: UINT;
    let mut len: DWORD;
    let mut driveW: *mut WCHAR;
    let mut componentW: *mut WCHAR = core::ptr::null_mut();

    TRACE!(
        "%lu, %s, %lu, %d, %p, %p, %p, %p\n",
        handle,
        debugstr_a(component),
        index,
        state as core::ffi::c_int,
        drive,
        buflen,
        cost,
        temp
    );

    if drive.is_null() || buflen.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    if !component.is_null() {
        componentW = strdupAtoW(component as LPCSTR) as *mut WCHAR;
        if componentW.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }

    len = *buflen;
    driveW = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if driveW.is_null() {
        free(componentW as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY;
    }
    r = MsiEnumComponentCostsW(
        handle,
        componentW as *const WCHAR,
        index,
        state,
        driveW,
        buflen,
        cost,
        temp,
    );
    if r == 0 {
        WideCharToMultiByte(
            CP_ACP,
            0,
            driveW as LPCWSTR,
            -1,
            drive as LPSTR,
            len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    free(componentW as *mut core::ffi::c_void);
    free(driveW as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn set_drive(buffer: *mut WCHAR, letter: WCHAR) -> UINT {
    *buffer.offset(0 as isize) = letter;
    *buffer.offset(1 as isize) = ':' as WCHAR;
    *buffer.offset(2 as isize) = 0 as WCHAR;
    return 2 as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiEnumComponentCostsW(
    handle: MSIHANDLE,
    component: *const WCHAR,
    index: DWORD,
    state: INSTALLSTATE,
    drive: *mut WCHAR,
    buflen: *mut DWORD,
    cost: *mut ::core::ffi::c_int,
    temp: *mut ::core::ffi::c_int,
) -> UINT {
    let mut r: UINT = ERROR_NO_MORE_ITEMS;
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut::<MSICOMPONENT>();
    let mut package: *mut MSIPACKAGE;
    let mut file: *mut MSIFILE;
    let mut stat: STATSTG = core::mem::zeroed();
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    WINE_TRACE!("%lu, %s, %lu, %d, %p, %p, %p, %p\n", handle, debugstr_w(component), index, state as ::core::ffi::c_int, drive, buflen, cost, temp);

    if drive.is_null() || buflen.is_null() || cost.is_null() || temp.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    package = msihandle2msiinfo(handle, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut buffer: [WCHAR; 3] = [0; 3];
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(handle);
        if remote == 0 {
            return ERROR_INVALID_HANDLE;
        }

        let mut code: DWORD = 0;
        if remote_EnumComponentCosts_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut r,
            remote,
            component as LPCWSTR,
            index,
            state,
            &raw mut buffer as LPWSTR,
            cost as *mut INT,
            temp as *mut INT,
        ) == 0
        {
            r = code as UINT;
        }

        if r == ERROR_SUCCESS {
            lstrcpynW(
                drive as LPWSTR,
                &raw mut buffer as *mut WCHAR as LPCWSTR,
                *buflen as ::core::ffi::c_int,
            );
            if *buflen < 3 {
                r = ERROR_MORE_DATA;
            }
            *buflen = 2;
        }
        return r;
    }

    if msi_get_property_int(
        (*package).db,
        RUSTCONV_WSTR_0C07B6F0AB21.as_ptr(),
        0,
    ) == 0
    {
        msiobj_release(&raw mut (*package).hdr);
        return ERROR_FUNCTION_NOT_CALLED;
    }

    if !component.is_null()
        && *component.add(0) != 0
        && {
            comp = msi_get_loaded_component(package, component);
            comp.is_null()
        }
    {
        msiobj_release(&raw mut (*package).hdr);
        return ERROR_UNKNOWN_COMPONENT;
    }

    if *buflen < 3 {
        *buflen = 2;
        msiobj_release(&raw mut (*package).hdr);
        return ERROR_MORE_DATA;
    }

    if index != 0 {
        msiobj_release(&raw mut (*package).hdr);
        return ERROR_NO_MORE_ITEMS;
    }

    *drive.add(0) = 0;
    *temp = 0;
    *cost = *temp;
    GetWindowsDirectoryW(&raw mut path as LPWSTR, MAX_PATH);

    if !component.is_null() && *component.add(0) != 0 {
        if msi_is_global_assembly(comp) != 0 {
            *temp = (*comp).cost;
        }
        if (*comp).Enabled == 0 || (*comp).KeyPath.is_null() {
            *cost = 0;
            *buflen = set_drive(drive, path[0]) as DWORD;
            r = ERROR_SUCCESS;
        } else {
            file = msi_get_loaded_file(package, (*comp).KeyPath as *const WCHAR);
            if !file.is_null() {
                *cost = (*comp).cost;
                *buflen = set_drive(
                    drive,
                    *(*file).TargetPath.add(0),
                ) as DWORD;
                r = ERROR_SUCCESS;
            }
        }
    } else if IStorage_Stat(
        (*(*package).db).storage,
        &raw mut stat,
        STATFLAG_NONAME,
    ) == S_OK
    {
        *temp = cost_from_size(stat.cbSize.QuadPart as ::core::ffi::c_int);
        *buflen = set_drive(drive, path[0]) as DWORD;
        r = ERROR_SUCCESS;
    }

    msiobj_release(&raw mut (*package).hdr);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryComponentStateA(
    szProductCode: LPCSTR,
    szUserSid: LPCSTR,
    dwContext: MSIINSTALLCONTEXT,
    szComponent: LPCSTR,
    pdwState: *mut INSTALLSTATE,
) -> UINT {
    let mut prodcode: LPWSTR = core::ptr::null_mut();
    let mut usersid: LPWSTR = core::ptr::null_mut();
    let mut comp: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = 0;

    TRACE!(
        "(%s, %s, %d, %s, %p)\n",
        debugstr_a(szProductCode as *const i8),
        debugstr_a(szUserSid as *const i8),
        dwContext as u32,
        debugstr_a(szComponent as *const i8),
        pdwState
    );

    if !szProductCode.is_null() && {
        prodcode = strdupAtoW(szProductCode);
        prodcode.is_null()
    } {
        return ERROR_OUTOFMEMORY;
    }

    if !szUserSid.is_null() && {
        usersid = strdupAtoW(szUserSid);
        usersid.is_null()
    } {
        return ERROR_OUTOFMEMORY;
    }

    if !szComponent.is_null() && {
        comp = strdupAtoW(szComponent);
        comp.is_null()
    } {
        return ERROR_OUTOFMEMORY;
    }

    r = MsiQueryComponentStateW(
        prodcode as LPCWSTR,
        usersid as LPCWSTR,
        dwContext,
        comp as LPCWSTR,
        pdwState,
    );

    free(prodcode as *mut core::ffi::c_void);
    free(usersid as *mut core::ffi::c_void);
    free(comp as *mut core::ffi::c_void);

    return r;
}

unsafe extern "C" fn comp_find_prod_key(
    mut prodcode: *const WCHAR,
    mut context: MSIINSTALLCONTEXT,
) -> BOOL {
    let mut r: UINT = 0;
    let mut hkey: HKEY = core::ptr::null_mut::<HKEY__>();
    r = MSIREG_OpenProductKey(
        prodcode as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        context,
        core::ptr::addr_of_mut!(hkey),
        (FALSE) as BOOL,
    );
    RegCloseKey(hkey);
    return (r == ERROR_SUCCESS as UINT) as ::core::ffi::c_int;
}

unsafe extern "C" fn comp_find_package(prodcode: *const WCHAR, context: MSIINSTALLCONTEXT) -> BOOL {
    let mut package: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut hkey: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut sz: DWORD = 0;
    let mut res: LONG = 0;
    let mut r: UINT = 0;

    r = MSIREG_OpenInstallProps(
        prodcode,
        context,
        core::ptr::null::<WCHAR>(),
        core::ptr::addr_of_mut!(hkey),
        (FALSE) as BOOL,
    );
    if r != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }

    if context == MSIINSTALLCONTEXT_USERMANAGED {
        package = RUSTCONV_WSTR_FB6875091978.as_ptr();
    } else {
        package = RUSTCONV_WSTR_D1FCC83071E3.as_ptr();
    }

    sz = 0;
    res = RegQueryValueExW(
        hkey,
        package,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<BYTE>(),
        core::ptr::addr_of_mut!(sz),
    );
    RegCloseKey(hkey);

    return (res == (ERROR_SUCCESS as LONG)) as BOOL;
}

unsafe extern "C" fn comp_find_prodcode(squashed_pc: *const WCHAR, context: MSIINSTALLCONTEXT, comp: *const WCHAR, val: *mut WCHAR, sz: *mut DWORD) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut r: UINT = 0;
    if context == MSIINSTALLCONTEXT_MACHINE {
        r = MSIREG_OpenUserDataComponentKey(comp as LPCWSTR, RUSTCONV_WSTR_AB2E5497B5D9.as_ptr() as LPCWSTR, core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL);
    } else {
        r = MSIREG_OpenUserDataComponentKey(comp as LPCWSTR, core::ptr::null::<WCHAR>(), core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL);
    }

    if r != ERROR_SUCCESS {
        return r;
    }

    res = RegQueryValueExW(hkey, squashed_pc as LPCWSTR, core::ptr::null_mut::<DWORD>(), core::ptr::null_mut::<DWORD>(), val as LPBYTE, sz as LPDWORD) as LONG;
    if res != (ERROR_SUCCESS as LONG) {
        return res as UINT;
    }

    RegCloseKey(hkey);
    return res as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryComponentStateW(
    szProductCode: LPCWSTR,
    szUserSid: LPCWSTR,
    dwContext: MSIINSTALLCONTEXT,
    szComponent: LPCWSTR,
    pdwState: *mut INSTALLSTATE,
) -> UINT {
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut found: BOOL = 0;
    let mut sz: DWORD = 0;
    let _ = szUserSid;

    if pdwState.is_null() || szComponent.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if szProductCode.is_null()
        || *szProductCode == 0
        || lstrlenW(szProductCode) != (GUID_SIZE - 1) as i32
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if squash_guid(szProductCode, squashed_pc.as_mut_ptr()) == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    found = comp_find_prod_key(szProductCode, dwContext);

    if comp_find_package(szProductCode, dwContext) == 0 {
        if found != 0 {
            *pdwState = INSTALLSTATE_UNKNOWN as INSTALLSTATE;
            return ERROR_UNKNOWN_COMPONENT as UINT;
        }

        return ERROR_UNKNOWN_PRODUCT as UINT;
    }

    *pdwState = INSTALLSTATE_UNKNOWN as INSTALLSTATE;

    sz = 0 as DWORD;
    if comp_find_prodcode(
        squashed_pc.as_mut_ptr(),
        dwContext,
        szComponent,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(sz),
    ) != 0
    {
        return ERROR_UNKNOWN_COMPONENT as UINT;
    }

    if sz == 0 as DWORD {
        *pdwState = INSTALLSTATE_NOTUSED as INSTALLSTATE;
    } else {
        let mut val: *mut WCHAR;
        let mut r: UINT = 0;

        val = malloc(sz as usize) as *mut WCHAR;
        if val.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        r = comp_find_prodcode(
            squashed_pc.as_mut_ptr(),
            dwContext,
            szComponent,
            val,
            core::ptr::addr_of_mut!(sz),
        );
        if r != 0 {
            free(val as *mut core::ffi::c_void);
            return r;
        }

        if lstrlenW(val as LPCWSTR) > 2 as i32
            && *val.offset(0 as isize) >= '0' as u16
            && *val.offset(0 as isize) <= '9' as u16
            && *val.offset(1 as isize) >= '0' as u16
            && *val.offset(1 as isize) <= '9' as u16
            && *val.offset(2 as isize) != ':' as u16
        {
            *pdwState = INSTALLSTATE_SOURCE as INSTALLSTATE;
        } else {
            *pdwState = INSTALLSTATE_LOCAL as INSTALLSTATE;
        }
        free(val as *mut core::ffi::c_void);
    }

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryProductStateA(szProduct: LPCSTR) -> INSTALLSTATE {
    let mut szwProduct: LPWSTR = core::ptr::null_mut();
    let mut r: INSTALLSTATE = INSTALLSTATE_BROKEN;

    if !szProduct.is_null() {
        szwProduct = strdupAtoW(szProduct);
        if szwProduct.is_null() {
            return ERROR_OUTOFMEMORY as INSTALLSTATE;
        }
    }
    r = MsiQueryProductStateW(szwProduct as LPCWSTR);
    free(szwProduct as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryProductStateW(szProduct: LPCWSTR) -> INSTALLSTATE {
    let mut context: MSIINSTALLCONTEXT = MSIINSTALLCONTEXT_USERUNMANAGED;
    let mut state: INSTALLSTATE = INSTALLSTATE_ADVERTISED;
    let mut prodkey: HKEY = core::ptr::null_mut();
    let mut userdata: HKEY = core::ptr::null_mut();
    let mut val: DWORD = 0;
    let mut r: UINT = 0;

    if szProduct.is_null() || *szProduct == 0 {
        return INSTALLSTATE_INVALIDARG;
    }

    if (lstrlenW(szProduct)) as u32 != GUID_SIZE - 1 {
        return INSTALLSTATE_INVALIDARG;
    }

    if *szProduct.offset(0 as isize) as i32 != '{' as i32
        || *szProduct.offset(37 as isize) as i32 != '}' as i32
    {
        return INSTALLSTATE_UNKNOWN;
    }

    SetLastError(ERROR_SUCCESS);

    if MSIREG_OpenProductKey(
        szProduct,
        core::ptr::null_mut(),
        MSIINSTALLCONTEXT_USERMANAGED,
        core::ptr::addr_of_mut!(prodkey),
        (FALSE) as BOOL,
    ) != ERROR_SUCCESS
        && MSIREG_OpenProductKey(
            szProduct,
            core::ptr::null_mut(),
            MSIINSTALLCONTEXT_USERUNMANAGED,
            core::ptr::addr_of_mut!(prodkey),
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
        && MSIREG_OpenProductKey(
            szProduct,
            core::ptr::null_mut(),
            MSIINSTALLCONTEXT_MACHINE,
            core::ptr::addr_of_mut!(prodkey),
            (FALSE) as BOOL,
        ) == ERROR_SUCCESS
    {
        context = MSIINSTALLCONTEXT_MACHINE;
    }

    r = MSIREG_OpenInstallProps(
        szProduct,
        context,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(userdata),
        (FALSE) as BOOL,
    );

    'done: {
        if r != ERROR_SUCCESS {
            break 'done;
        }

        if msi_reg_get_val_dword(userdata, RUSTCONV_WSTR_3870DB200AA4.as_ptr(), core::ptr::addr_of_mut!(val)) == 0 {
            break 'done;
        }

        if val != 0 {
            state = INSTALLSTATE_DEFAULT;
        } else {
            state = INSTALLSTATE_UNKNOWN;
        }
    }

    // done:
    if prodkey.is_null() {
        state = INSTALLSTATE_UNKNOWN;

        if !userdata.is_null() {
            state = INSTALLSTATE_ABSENT;
        }
    }

    RegCloseKey(prodkey);
    RegCloseKey(userdata);
    return state;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetInternalUI(
    mut dwUILevel: INSTALLUILEVEL,
    mut phWnd: *mut HWND,
) -> INSTALLUILEVEL {
    let mut old: INSTALLUILEVEL = gUILevel;
    let mut oldwnd: HWND = gUIhwnd;
    WINE_TRACE!("%08x %p\n", dwUILevel as ::core::ffi::c_uint, phWnd);
    if dwUILevel as ::core::ffi::c_uint
        & !((INSTALLUILEVEL_MASK | INSTALLUILEVEL_HIDECANCEL | INSTALLUILEVEL_PROGRESSONLY
            | INSTALLUILEVEL_ENDDIALOG | INSTALLUILEVEL_SOURCERESONLY) as ::core::ffi::c_uint)
        != 0
    {
        WINE_FIXME!("Unrecognized flags %08x\n", dwUILevel as ::core::ffi::c_uint);
        return INSTALLUILEVEL_NOCHANGE;
    }
    if dwUILevel as ::core::ffi::c_uint
        != INSTALLUILEVEL_NOCHANGE as ::core::ffi::c_uint
    {
        gUILevel = dwUILevel;
    }
    if !phWnd.is_null() {
        gUIhwnd = *phWnd;
        *phWnd = oldwnd;
    }
    return old;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetExternalUIA(
    puiHandler: INSTALLUI_HANDLERA,
    dwMessageFilter: DWORD,
    pvContext: *mut core::ffi::c_void,
) -> INSTALLUI_HANDLERA {
    let prev: INSTALLUI_HANDLERA = gUIHandlerA;

    TRACE!("%p, %#lx, %p\n", puiHandler, dwMessageFilter, pvContext);

    gUIHandlerA = puiHandler;
    gUIHandlerW = None;
    gUIFilter = dwMessageFilter;
    gUIContext = pvContext as LPVOID;

    return prev;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetExternalUIW(
    mut puiHandler: INSTALLUI_HANDLERW,
    mut dwMessageFilter: DWORD,
    mut pvContext: *mut core::ffi::c_void,
) -> INSTALLUI_HANDLERW {
    let mut prev: INSTALLUI_HANDLERW = gUIHandlerW;
    TRACE!(
        "%p, %#lx, %p\n",
        puiHandler,
        dwMessageFilter,
        pvContext
    );
    gUIHandlerA = None;
    gUIHandlerW = puiHandler;
    gUIFilter = dwMessageFilter;
    gUIContext = pvContext as LPVOID;
    return prev;
}

#[no_mangle]
pub unsafe extern "system" fn MsiLoadStringW(handle: MSIHANDLE, id: UINT, lpBuffer: *mut WCHAR, nBufferMax: i32, mut lang: LANGID) -> LANGID {
    let mut hres: HRSRC = core::ptr::null_mut();
    let mut hResData: HGLOBAL = core::ptr::null_mut();
    let mut p: LPWSTR = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut len: DWORD = 0;

    TRACE!("%lu, %u, %p, %d, %#x\n", handle, id, lpBuffer, nBufferMax, lang as i32);

    if handle != (-(1 as i32)) as MSIHANDLE {
        FIXME!("don't know how to deal with handle = %lu\n", handle);
    }

    if lang == 0 {
        lang = GetUserDefaultLangID();
    }

    hres = FindResourceExW(
        msi_hInstance,
        RT_STRING as usize as LPCWSTR,
        1 as usize as *mut WCHAR as LPCWSTR,
        lang as WORD,
    );
    if hres.is_null() {
        return 0 as LANGID;
    }
    hResData = LoadResource(msi_hInstance, hres);
    if hResData.is_null() {
        return 0 as LANGID;
    }
    p = LockResource(hResData) as LPWSTR;
    if p.is_null() {
        return 0 as LANGID;
    }

    i = 0 as DWORD;
    while i < (id & 0xf as UINT) as DWORD {
        p = p.offset((*p as isize) + (1 as isize));
        i = i.wrapping_add(1);
    }
    len = *p as DWORD;

    if (nBufferMax as DWORD) <= len {
        return 0 as LANGID;
    }

    memcpy(
        lpBuffer as *mut core::ffi::c_void,
        p.offset(1 as isize) as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *lpBuffer.offset(len as isize) = 0 as WCHAR;

    TRACE!("found -> %s\n", debugstr_w(lpBuffer));
    return lang;
}

#[no_mangle]
pub unsafe extern "system" fn MsiLoadStringA(
    handle: MSIHANDLE,
    id: UINT,
    lpBuffer: LPSTR,
    nBufferMax: ::core::ffi::c_int,
    lang: LANGID,
) -> LANGID {
    let mut bufW: LPWSTR;
    let mut r: LANGID;
    let mut len: INT;

    bufW = malloc((nBufferMax as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
    if bufW.is_null() {
        return 0; // Wine 95092a62
    }
    r = MsiLoadStringW(handle, id, bufW as *mut WCHAR, nBufferMax, lang);
    if r != 0 {
        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            bufW as LPCWSTR,
            -1 as ::core::ffi::c_int,
            core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as INT;
        if len <= nBufferMax {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                bufW as LPCWSTR,
                -1 as ::core::ffi::c_int,
                lpBuffer,
                nBufferMax,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
        } else {
            r = 0 as LANGID;
        }
    }
    free(bufW as *mut ::core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiLocateComponentA(szComponent: LPCSTR, lpPathBuf: LPSTR, pcchBuf: LPDWORD) -> INSTALLSTATE {
    let mut szProduct: [core::ffi::c_char; (GUID_SIZE as _)] = [0 as core::ffi::c_char; (GUID_SIZE as _)];

    if szComponent.is_null() || pcchBuf.is_null() {
        return INSTALLSTATE_INVALIDARG;
    }

    if MsiGetProductCodeA(szComponent, core::ptr::addr_of_mut!(szProduct) as LPSTR) != ERROR_SUCCESS {
        return INSTALLSTATE_UNKNOWN;
    }

    return MsiGetComponentPathA(
        core::ptr::addr_of_mut!(szProduct) as LPCSTR,
        szComponent,
        lpPathBuf,
        pcchBuf,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiLocateComponentW(
    szComponent: LPCWSTR,
    lpPathBuf: LPWSTR,
    pcchBuf: LPDWORD,
) -> INSTALLSTATE {
    let mut szProduct: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
    TRACE!(
        "%s %p %p\n",
        debugstr_w(szComponent as *const WCHAR),
        lpPathBuf,
        pcchBuf
    );

    if szComponent.is_null() || pcchBuf.is_null() {
        return INSTALLSTATE_INVALIDARG;
    }

    if MsiGetProductCodeW(szComponent, core::ptr::addr_of_mut!(szProduct) as LPWSTR)
        != (ERROR_SUCCESS) as UINT
    {
        return INSTALLSTATE_UNKNOWN;
    }

    return MsiGetComponentPathW(
        core::ptr::addr_of_mut!(szProduct) as *mut WCHAR as LPCWSTR,
        szComponent,
        lpPathBuf,
        pcchBuf,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiMessageBoxA(
    hWnd: HWND,
    lpText: *const core::ffi::c_char,
    lpCaption: *const core::ffi::c_char,
    uType: UINT,
    wLanguageId: WORD,
    f: DWORD,
) -> UINT {
    let _ = f;
    return MessageBoxExA(hWnd, lpText as LPCSTR, lpCaption as LPCSTR, uType, wLanguageId) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiMessageBoxW(
    hWnd: HWND,
    lpText: LPCWSTR,
    lpCaption: LPCWSTR,
    uType: UINT,
    wLanguageId: WORD,
    f: DWORD,
) -> UINT {
    return MessageBoxExW(hWnd, lpText, lpCaption, uType, wLanguageId) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiMessageBoxExA(
    hWnd: HWND,
    lpText: *const i8,
    lpCaption: *const i8,
    uType: UINT,
    unknown: DWORD,
    wLanguageId: WORD,
    f: DWORD,
) -> UINT {
    return MessageBoxExA(
        hWnd,
        lpText as LPCSTR,
        lpCaption as LPCSTR,
        uType,
        wLanguageId,
    ) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiMessageBoxExW(
    hWnd: HWND,
    lpText: *const WCHAR,
    lpCaption: *const WCHAR,
    uType: UINT,
    unknown: DWORD,
    wLanguageId: WORD,
    f: DWORD,
) -> UINT {
    WINE_FIXME!("%p, %s, %s, %u, %#lx, %#x, %#lx): semi-stub\n", hWnd, debugstr_w(lpText), debugstr_w(lpCaption), uType, unknown, wLanguageId as i32, f);
    return MessageBoxExW(
        hWnd,
        lpText as LPCWSTR,
        lpCaption as LPCWSTR,
        uType,
        wLanguageId,
    ) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideAssemblyA(
    szAssemblyName: *const i8,
    szAppContext: *const i8,
    dwInstallMode: DWORD,
    dwAssemblyInfo: DWORD,
    lpPathBuf: *mut i8,
    pcchPathBuf: *mut DWORD,
) -> UINT {
    // FIXME( "%s, %s, %#lx, %#lx, %p, %p\n", debugstr_a(szAssemblyName), debugstr_a(szAppContext), dwInstallMode, dwAssemblyInfo, lpPathBuf, pcchPathBuf );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideAssemblyW(
    szAssemblyName: *const WCHAR,
    szAppContext: *const WCHAR,
    dwInstallMode: DWORD,
    dwAssemblyInfo: DWORD,
    lpPathBuf: *mut WCHAR,
    pcchPathBuf: *mut DWORD,
) -> UINT {
    // FIXME( "%s, %s, %#lx, %#lx, %p, %p\n", debugstr_w(szAssemblyName), debugstr_w(szAppContext), dwInstallMode, dwAssemblyInfo, lpPathBuf, pcchPathBuf );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideComponentFromDescriptorA(
    szDescriptor: LPCSTR,
    szPath: LPSTR,
    pcchPath: LPDWORD,
    pcchArgs: LPDWORD,
) -> UINT {
    // FIXME("%s %p %p %p\n", debugstr_a(szDescriptor), szPath, pcchPath, pcchArgs );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideComponentFromDescriptorW(
    szDescriptor: LPCWSTR,
    szPath: LPWSTR,
    pcchPath: LPDWORD,
    pcchArgs: LPDWORD,
) -> UINT {
    // FIXME("%s %p %p %p\n", debugstr_w(szDescriptor), szPath, pcchPath, pcchArgs );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFileSignatureInformationA(
    path: *const i8,
    flags: DWORD,
    cert: *mut PCCERT_CONTEXT,
    hash: *mut BYTE,
    hashlen: *mut DWORD,
) -> HRESULT {
    let mut r: UINT = 0;
    let mut pathW: *mut WCHAR = core::ptr::null_mut();
    if !path.is_null() && {
        pathW = strdupAtoW(path as LPCSTR) as *mut WCHAR;
        pathW.is_null()
    } {
        return E_OUTOFMEMORY;
    }
    r = MsiGetFileSignatureInformationW(pathW as *const WCHAR, flags, cert, hash, hashlen) as UINT;
    free(pathW as *mut core::ffi::c_void);
    return r as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFileSignatureInformationW(
    path: *const WCHAR,
    flags: DWORD,
    cert: *mut PCCERT_CONTEXT,
    hash: *mut BYTE,
    hashlen: *mut DWORD,
) -> HRESULT {
    static mut generic_verify_v2: GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut hr: HRESULT;
    let mut data: WINTRUST_DATA = core::mem::zeroed();
    let mut info: WINTRUST_FILE_INFO = core::mem::zeroed();
    let mut signer: *mut CRYPT_PROVIDER_SGNR;
    let mut provider: *mut CRYPT_PROVIDER_CERT;

    TRACE!(
        "%s, %#lx, %p, %p, %p\n",
        debugstr_w(path),
        flags,
        cert,
        hash,
        hashlen
    );

    if path.is_null() || cert.is_null() {
        return E_INVALIDARG;
    }

    info.cbStruct = core::mem::size_of::<WINTRUST_FILE_INFO>() as DWORD;
    info.pcwszFilePath = path as LPCWSTR;
    info.hFile = core::ptr::null_mut();
    info.pgKnownSubject = core::ptr::null_mut();

    memset(
        core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<WINTRUST_DATA>() as usize,
    );
    data.cbStruct = core::mem::size_of::<WINTRUST_DATA>() as DWORD;
    data.dwUIChoice = WTD_UI_NONE;
    data.fdwRevocationChecks = WTD_REVOKE_WHOLECHAIN;
    data.dwUnionChoice = WTD_CHOICE_FILE;
    data.__bindgen_anon_1.pFile = core::ptr::addr_of_mut!(info);
    data.dwStateAction = WTD_STATEACTION_VERIFY;
    data.dwUIContext = WTD_UICONTEXT_INSTALL;

    hr = WinVerifyTrustEx(
        INVALID_HANDLE_VALUE as HWND,
        core::ptr::addr_of_mut!(generic_verify_v2),
        core::ptr::addr_of_mut!(data),
    );
    *cert = core::ptr::null_mut();
    'done: {
        if hr < 0 {
            break 'done;
        }

        signer = WTHelperGetProvSignerFromChain(
            data.hWVTStateData as *mut CRYPT_PROVIDER_DATA,
            0,
            (FALSE) as BOOL,
            0,
        );
        if signer.is_null() {
            hr = TRUST_E_NOSIGNATURE;
            break 'done;
        }
        if !hash.is_null() {
            let len: DWORD = (*(*signer).psSigner).EncryptedHash.cbData;
            if *hashlen < len {
                *hashlen = len;
                hr = HRESULT_FROM_WIN32!(ERROR_MORE_DATA);
                break 'done;
            }
            memcpy(
                hash as *mut core::ffi::c_void,
                (*(*signer).psSigner).EncryptedHash.pbData as *const core::ffi::c_void,
                len as usize,
            );
            *hashlen = len;
        }
        provider = WTHelperGetProvCertFromChain(signer, 0);
        if provider.is_null() {
            hr = TRUST_E_PROVIDER_UNKNOWN;
            break 'done;
        }
        *cert = CertDuplicateCertificateContext((*provider).pCert);
    }
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    WinVerifyTrustEx(
        INVALID_HANDLE_VALUE as HWND,
        core::ptr::addr_of_mut!(generic_verify_v2),
        core::ptr::addr_of_mut!(data),
    );
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetProductPropertyA(
    mut hProduct: MSIHANDLE,
    mut szProperty: *const ::core::ffi::c_char,
    mut szValue: *mut ::core::ffi::c_char,
    mut pccbValue: *mut DWORD,
) -> UINT {
    let mut prop: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut val: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut r: UINT = 0;
    WINE_TRACE!("%lu, %s, %p, %p\n", hProduct, debugstr_a(szProperty), szValue, pccbValue);
    if !szValue.is_null() && pccbValue.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    'done: {
        if !szProperty.is_null() {
            prop = strdupAtoW(szProperty as LPCSTR);
        }
        len = 0;
        r = MsiGetProductPropertyW(hProduct, prop as *const WCHAR, ::core::ptr::null_mut::<WCHAR>(), &raw mut len);
        if r != ERROR_SUCCESS && r != ERROR_MORE_DATA {
            break 'done;
        }
        if r == ERROR_SUCCESS {
            if !szValue.is_null() {
                *szValue = '\0' as ::core::ffi::c_char;
            }
            if !pccbValue.is_null() {
                *pccbValue = 0;
            }
            break 'done;
        }
        len = len.wrapping_add(1);
        val = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        if val.is_null() {
            r = ERROR_OUTOFMEMORY;
            break 'done;
        }
        r = MsiGetProductPropertyW(hProduct, prop as *const WCHAR, val as *mut WCHAR, &raw mut len);
        if r != ERROR_SUCCESS {
            break 'done;
        }
        len = WideCharToMultiByte(
            CP_ACP,
            0,
            val as LPCWSTR,
            -1,
            ::core::ptr::null_mut::<CHAR>(),
            0,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        if !szValue.is_null() {
            WideCharToMultiByte(
                CP_ACP,
                0,
                val as LPCWSTR,
                -1,
                szValue as LPSTR,
                *pccbValue as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        if !pccbValue.is_null() {
            if len > *pccbValue {
                r = ERROR_MORE_DATA;
            }
            *pccbValue = len.wrapping_sub(1);
        }
    }
    free(prop as *mut ::core::ffi::c_void);
    free(val as *mut ::core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "system" fn MsiGetProductPropertyW(
    mut hProduct: MSIHANDLE,
    mut szProperty: *const WCHAR,
    mut szValue: *mut WCHAR,
    mut pccbValue: *mut DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = ::core::ptr::null_mut::<MSIPACKAGE>();
    let mut view: *mut MSIQUERY = ::core::ptr::null_mut::<MSIQUERY>();
    let mut rec: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut val: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut r: UINT = 0;
    WINE_TRACE!("%lu, %s, %p, %p)\n", hProduct, debugstr_w(szProperty), szValue, pccbValue);

    if szProperty.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if !szValue.is_null() && pccbValue.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    package = msihandle2msiinfo(hProduct, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    'done: {
        r = MSI_OpenQuery(
            (*package).db,
            &raw mut view,
            RUSTCONV_WSTR_1826BB4E58EB.as_ptr() as LPCWSTR,
            szProperty,
        );
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        r = MSI_ViewExecute(view, core::ptr::null_mut());
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        r = MSI_ViewFetch(view, &raw mut rec);
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }

        val = MSI_RecordGetString(rec, 2 as UINT) as LPCWSTR;
        if val.is_null() {
            break 'done;
        }

        if lstrlenW(val) as DWORD >= *pccbValue {
            if !szValue.is_null() {
                lstrcpynW(szValue as LPWSTR, val, *pccbValue as ::core::ffi::c_int);
            }
            r = ERROR_MORE_DATA as UINT;
        } else {
            if !szValue.is_null() {
                lstrcpyW(szValue as LPWSTR, val);
            }
            r = ERROR_SUCCESS as UINT;
        }

        *pccbValue = lstrlenW(val) as DWORD;
    }

    // done:
    if !view.is_null() {
        MSI_ViewClose(view);
        msiobj_release(&raw mut (*view).hdr);
        if !rec.is_null() {
            msiobj_release(&raw mut (*rec).hdr);
        }
    }

    if rec.is_null() {
        if !szValue.is_null() {
            *szValue = '\0' as i32 as WCHAR;
        }
        if !pccbValue.is_null() {
            *pccbValue = 0 as DWORD;
        }
        r = ERROR_SUCCESS as UINT;
    }

    msiobj_release(&raw mut (*package).hdr);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiVerifyPackageA(szPackage: LPCSTR) -> UINT {
    let mut r: UINT = 0;
    let mut szPack: LPWSTR = core::ptr::null_mut();
    TRACE!("%s\n", debugstr_a(szPackage));
    if !szPackage.is_null() {
        szPack = strdupAtoW(szPackage);
        if szPack.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }
    r = MsiVerifyPackageW(szPack as LPCWSTR);
    free(szPack as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiVerifyPackageW(szPackage: LPCWSTR) -> UINT {
    let mut handle: MSIHANDLE = 0;
    let mut r: UINT = 0;

    TRACE!("%s\n", debugstr_w(szPackage as *const WCHAR));

    r = MsiOpenDatabaseW(szPackage, MSIDBOPEN_READONLY, core::ptr::addr_of_mut!(handle));
    MsiCloseHandle(handle);

    return r;
}

unsafe extern "C" fn open_userdata_comp_key(
    mut comp: *const WCHAR,
    mut usersid: *const WCHAR,
    mut ctx: MSIINSTALLCONTEXT,
    mut hkey: *mut HKEY,
) -> BOOL {
    if (ctx as ::core::ffi::c_uint & MSIINSTALLCONTEXT_MACHINE as ::core::ffi::c_uint) != 0 {
        if MSIREG_OpenUserDataComponentKey(
            comp as LPCWSTR,
            RUSTCONV_WSTR_AB2E5497B5D9.as_ptr(),
            hkey,
            (FALSE) as BOOL,
        ) == 0
        {
            return (TRUE) as BOOL;
        }
    }
    if (ctx as ::core::ffi::c_uint
        & (MSIINSTALLCONTEXT_USERMANAGED as ::core::ffi::c_uint
            | MSIINSTALLCONTEXT_USERUNMANAGED as ::core::ffi::c_uint))
        != 0
    {
        if !usersid.is_null()
            && wcsicmp(
                usersid as *const wchar_t,
                RUSTCONV_WSTR_32E57A026F28.as_ptr() as *const wchar_t,
            ) == 0
        {
            WINE_FIXME!("only looking at the current user\n");
            usersid = ::core::ptr::null::<WCHAR>();
        }
        if MSIREG_OpenUserDataComponentKey(
            comp as LPCWSTR,
            usersid as LPCWSTR,
            hkey,
            (FALSE) as BOOL,
        ) == 0
        {
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn MSI_GetComponentPath(szProduct: *const WCHAR, szComponent: *const WCHAR, szUserSid: *const WCHAR, ctx: MSIINSTALLCONTEXT, lpPathBuf: *mut awstring, pcchBuf: *mut DWORD) -> INSTALLSTATE {
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut squashed_comp: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut state: INSTALLSTATE;
    let mut version: DWORD = 0;

    if szProduct.is_null() || szComponent.is_null() {
        return INSTALLSTATE_INVALIDARG;
    }

    if !(*lpPathBuf).str_.w.is_null() && pcchBuf.is_null() {
        return INSTALLSTATE_INVALIDARG;
    }

    if squash_guid(szProduct as LPCWSTR, core::ptr::addr_of_mut!(squashed_pc) as LPWSTR) == 0
        || squash_guid(szComponent as LPCWSTR, core::ptr::addr_of_mut!(squashed_comp) as LPWSTR) == 0
    {
        return INSTALLSTATE_INVALIDARG;
    }

    if !szUserSid.is_null() && ctx == MSIINSTALLCONTEXT_MACHINE {
        return INSTALLSTATE_INVALIDARG;
    }

    state = INSTALLSTATE_UNKNOWN;

    if open_userdata_comp_key(szComponent, szUserSid, ctx, core::ptr::addr_of_mut!(hkey)) != 0 {
        path = msi_reg_get_val_str(hkey, core::ptr::addr_of_mut!(squashed_pc) as *mut WCHAR);
        RegCloseKey(hkey);

        state = INSTALLSTATE_ABSENT;

        if (MSIREG_OpenInstallProps(szProduct as LPCWSTR, MSIINSTALLCONTEXT_MACHINE, core::ptr::null::<WCHAR>(), core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == 0
            || MSIREG_OpenUserDataProductKey(szProduct as LPCWSTR, MSIINSTALLCONTEXT_USERUNMANAGED, core::ptr::null::<WCHAR>(), core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == 0)
            && msi_reg_get_val_dword(hkey, RUSTCONV_WSTR_3870DB200AA4.as_ptr() as LPCWSTR, core::ptr::addr_of_mut!(version)) != 0
            && GetFileAttributesW(path as LPCWSTR) != INVALID_FILE_ATTRIBUTES
        {
            RegCloseKey(hkey);
            state = INSTALLSTATE_LOCAL;
        }
    }

    if state != INSTALLSTATE_LOCAL
        && (MSIREG_OpenProductKey(szProduct as LPCWSTR, core::ptr::null::<WCHAR>(), MSIINSTALLCONTEXT_USERUNMANAGED, core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == 0
            || MSIREG_OpenProductKey(szProduct as LPCWSTR, core::ptr::null::<WCHAR>(), MSIINSTALLCONTEXT_MACHINE, core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) == 0)
    {
        RegCloseKey(hkey);

        if open_userdata_comp_key(szComponent, szUserSid, ctx, core::ptr::addr_of_mut!(hkey)) != 0 {
            free(path as *mut core::ffi::c_void);
            path = msi_reg_get_val_str(hkey, core::ptr::addr_of_mut!(squashed_pc) as *mut WCHAR);
            RegCloseKey(hkey);

            state = INSTALLSTATE_ABSENT;

            if GetFileAttributesW(path as LPCWSTR) != INVALID_FILE_ATTRIBUTES {
                state = INSTALLSTATE_LOCAL;
            }
        }
    }

    if path.is_null() {
        return INSTALLSTATE_UNKNOWN;
    }

    if state == INSTALLSTATE_LOCAL && *path == 0 {
        state = INSTALLSTATE_NOTUSED;
    }

    // A component path of `<\<display name>` names a .NET assembly in the GAC:
    // report where the cache keeps it (Wine 60677668).
    if wcslen(path) > 2 && *path == '<' as WCHAR && *path.add(1) == '\\' as WCHAR {
        let assembly_path = crate::msi::assembly::msi_get_assembly_path(path.add(2));
        if !assembly_path.is_null() {
            free(path as *mut core::ffi::c_void);
            path = assembly_path;
            if GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES {
                state = INSTALLSTATE_LOCAL;
            }
        }
    }

    if msi_strcpy_to_awstring(path, -1, lpPathBuf, pcchBuf) == ERROR_MORE_DATA {
        state = INSTALLSTATE_MOREDATA;
    }

    free(path as *mut core::ffi::c_void);
    return state;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetComponentPathExW(
    product: LPCWSTR,
    comp: LPCWSTR,
    usersid: LPCWSTR,
    ctx: MSIINSTALLCONTEXT,
    buf: LPWSTR,
    buflen: LPDWORD,
) -> INSTALLSTATE {
    let mut path: awstring = core::mem::zeroed();

    path.unicode = (TRUE as i32);
    path.str_.w = buf;

    return MSI_GetComponentPath(
        product,
        comp,
        usersid,
        ctx,
        core::ptr::addr_of_mut!(path),
        buflen,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetComponentPathExA(
    product: LPCSTR,
    comp: LPCSTR,
    usersid: LPCSTR,
    ctx: MSIINSTALLCONTEXT,
    buf: LPSTR,
    buflen: LPDWORD,
) -> INSTALLSTATE {
    let mut productW: *mut WCHAR = core::ptr::null_mut();
    let mut compW: *mut WCHAR = core::ptr::null_mut();
    let mut usersidW: *mut WCHAR = core::ptr::null_mut();
    let mut r: INSTALLSTATE = INSTALLSTATE_UNKNOWN;
    let mut path: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut(),
        },
    };

    WINE_TRACE!("%s %s %s 0x%x %p %p\n", debugstr_a(product as *const ::core::ffi::c_char), debugstr_a(comp as *const ::core::ffi::c_char), debugstr_a(usersid as *const ::core::ffi::c_char), ctx as ::core::ffi::c_uint, buf, buflen);

    if !product.is_null() && {
        productW = strdupAtoW(product) as *mut WCHAR;
        productW.is_null()
    } {
        return INSTALLSTATE_UNKNOWN;
    }
    if !(!comp.is_null() && {
        compW = strdupAtoW(comp) as *mut WCHAR;
        compW.is_null()
    }) {
        if !(!usersid.is_null() && {
            usersidW = strdupAtoW(usersid) as *mut WCHAR;
            usersidW.is_null()
        }) {
            path.unicode = FALSE as BOOL;
            path.str_.a = buf;
            r = MSI_GetComponentPath(
                productW,
                compW,
                usersidW,
                ctx,
                &raw mut path,
                buflen,
            );
        }
    }

    free(productW as *mut ::core::ffi::c_void);
    free(compW as *mut ::core::ffi::c_void);
    free(usersidW as *mut ::core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetComponentPathW(
    product: LPCWSTR,
    comp: LPCWSTR,
    buf: LPWSTR,
    buflen: LPDWORD,
) -> INSTALLSTATE {
    return MsiGetComponentPathExW(product, comp, RUSTCONV_WSTR_32E57A026F28.as_ptr(), MSIINSTALLCONTEXT_ALL, buf, buflen);
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetComponentPathA(product: LPCSTR, comp: LPCSTR, buf: LPSTR, buflen: LPDWORD) -> INSTALLSTATE {
    return MsiGetComponentPathExA(product, comp, b"s-1-1-0\0".as_ptr() as LPCSTR, MSIINSTALLCONTEXT_ALL, buf, buflen);
}

unsafe extern "C" fn query_feature_state(
    product: *const WCHAR,
    squashed: *const WCHAR,
    usersid: *const WCHAR,
    ctx: MSIINSTALLCONTEXT,
    feature: *const WCHAR,
    state: *mut INSTALLSTATE,
) -> UINT {
    let mut r: UINT = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut parent: *mut WCHAR = core::ptr::null_mut();
    let mut components: *mut WCHAR = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut p: *const WCHAR = core::ptr::null();
    let mut missing: BOOL = FALSE as BOOL;
    let mut source: BOOL = FALSE as BOOL;
    let mut comp: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
    let mut guid: GUID = core::mem::zeroed();

    if ctx as ::core::ffi::c_uint != MSIINSTALLCONTEXT_MACHINE as ::core::ffi::c_uint {
        SetLastError(ERROR_SUCCESS as DWORD);
    }

    if MSIREG_OpenFeaturesKey(
        product as LPCWSTR,
        usersid as LPCWSTR,
        ctx,
        core::ptr::addr_of_mut!(hkey),
        FALSE as BOOL,
    ) != 0
    {
        return ERROR_UNKNOWN_PRODUCT as UINT;
    }

    parent = msi_reg_get_val_str(hkey, feature);
    RegCloseKey(hkey);
    if parent.is_null() {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    *state = (if *parent.add(0 as usize) == 6 as WCHAR {
        INSTALLSTATE_ABSENT as ::core::ffi::c_int
    } else {
        INSTALLSTATE_LOCAL as ::core::ffi::c_int
    }) as INSTALLSTATE;
    free(parent as *mut ::core::ffi::c_void);
    if *state as ::core::ffi::c_int == INSTALLSTATE_ABSENT as ::core::ffi::c_int {
        return ERROR_SUCCESS as UINT;
    }

    r = MSIREG_OpenUserDataFeaturesKey(
        product as LPCWSTR,
        usersid as LPCWSTR,
        ctx,
        core::ptr::addr_of_mut!(hkey),
        FALSE as BOOL,
    );
    if r != ERROR_SUCCESS as UINT {
        *state = INSTALLSTATE_ADVERTISED as INSTALLSTATE;
        return ERROR_SUCCESS as UINT;
    }
    components = msi_reg_get_val_str(hkey, feature);
    RegCloseKey(hkey);

    if components.is_null() {
        *state = INSTALLSTATE_ADVERTISED as INSTALLSTATE;
        return ERROR_SUCCESS as UINT;
    }
    p = components;
    while *p as ::core::ffi::c_int != 0
        && *p as ::core::ffi::c_int != 2 as ::core::ffi::c_int
    {
        if decode_base85_guid(p as LPCWSTR, core::ptr::addr_of_mut!(guid)) == 0 {
            if p != components as *const WCHAR {
                break;
            }
            free(components as *mut ::core::ffi::c_void);
            *state = INSTALLSTATE_BADCONFIG as INSTALLSTATE;
            return ERROR_BAD_CONFIGURATION as UINT;
        }
        StringFromGUID2(
            core::ptr::addr_of_mut!(guid),
            comp.as_mut_ptr() as LPOLESTR,
            GUID_SIZE as ::core::ffi::c_int,
        );
        if ctx as ::core::ffi::c_uint == MSIINSTALLCONTEXT_MACHINE as ::core::ffi::c_uint {
            r = MSIREG_OpenUserDataComponentKey(
                comp.as_mut_ptr() as LPCWSTR,
                RUSTCONV_WSTR_AB2E5497B5D9.as_ptr(),
                core::ptr::addr_of_mut!(hkey),
                FALSE as BOOL,
            );
        } else {
            r = MSIREG_OpenUserDataComponentKey(
                comp.as_mut_ptr() as LPCWSTR,
                usersid as LPCWSTR,
                core::ptr::addr_of_mut!(hkey),
                FALSE as BOOL,
            );
        }

        if r != ERROR_SUCCESS as UINT {
            free(components as *mut ::core::ffi::c_void);
            *state = INSTALLSTATE_ADVERTISED as INSTALLSTATE;
            return ERROR_SUCCESS as UINT;
        }
        path = msi_reg_get_val_str(hkey, squashed);
        if path.is_null() {
            missing = TRUE as BOOL;
        } else if lstrlenW(path as LPCWSTR)
            > 2 as ::core::ffi::c_int
            && *path.add(0 as usize) >= '0' as WCHAR
            && *path.add(0 as usize) <= '9' as WCHAR
            && *path.add(1 as usize) >= '0' as WCHAR
            && *path.add(1 as usize) <= '9' as WCHAR
        {
            source = TRUE as BOOL;
        }
        free(path as *mut ::core::ffi::c_void);
        p = p.add(20 as usize);
    }
    free(components as *mut ::core::ffi::c_void);

    if missing != 0 {
        *state = INSTALLSTATE_ADVERTISED as INSTALLSTATE;
    } else if source != 0 {
        *state = INSTALLSTATE_SOURCE as INSTALLSTATE;
    } else {
        *state = INSTALLSTATE_LOCAL as INSTALLSTATE;
    }

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryFeatureStateExA(
    product: LPCSTR,
    usersid: LPCSTR,
    ctx: MSIINSTALLCONTEXT,
    feature: LPCSTR,
    state: *mut INSTALLSTATE,
) -> UINT {
    let mut r: UINT = 0;
    let mut productW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut usersidW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut featureW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    if !product.is_null() && {
        productW = strdupAtoW(product) as *mut WCHAR;
        productW.is_null()
    } {
        return ERROR_OUTOFMEMORY as UINT;
    }
    if !usersid.is_null() && {
        usersidW = strdupAtoW(usersid) as *mut WCHAR;
        usersidW.is_null()
    } {
        free(productW as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    if !feature.is_null() && {
        featureW = strdupAtoW(feature) as *mut WCHAR;
        featureW.is_null()
    } {
        free(productW as *mut core::ffi::c_void);
        free(usersidW as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    r = MsiQueryFeatureStateExW(
        productW as LPCWSTR,
        usersidW as LPCWSTR,
        ctx,
        featureW as LPCWSTR,
        state,
    );
    free(productW as *mut core::ffi::c_void);
    free(usersidW as *mut core::ffi::c_void);
    free(featureW as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryFeatureStateExW(
    product: LPCWSTR,
    usersid: LPCWSTR,
    ctx: MSIINSTALLCONTEXT,
    feature: LPCWSTR,
    state: *mut INSTALLSTATE,
) -> UINT {
    let mut squashed: [WCHAR; 33] = [0; 33];
    if squash_guid(product, squashed.as_mut_ptr()) == 0 {
        return ERROR_INVALID_PARAMETER;
    }
    return query_feature_state(
        product,
        squashed.as_mut_ptr(),
        usersid,
        ctx,
        feature,
        state,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryFeatureStateA(szProduct: LPCSTR, szFeature: LPCSTR) -> INSTALLSTATE {
    let mut szwProduct: LPWSTR = core::ptr::null_mut();
    let mut szwFeature: LPWSTR = core::ptr::null_mut();
    let mut rc: INSTALLSTATE = INSTALLSTATE_UNKNOWN;
    'end: {
        szwProduct = strdupAtoW(szProduct);
        if !szProduct.is_null() && szwProduct.is_null() {
            break 'end;
        }
        szwFeature = strdupAtoW(szFeature);
        if !szFeature.is_null() && szwFeature.is_null() {
            break 'end;
        }
        rc = MsiQueryFeatureStateW(szwProduct as LPCWSTR, szwFeature as LPCWSTR);
    }
    free(szwProduct as *mut core::ffi::c_void);
    free(szwFeature as *mut core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiQueryFeatureStateW(szProduct: LPCWSTR, szFeature: LPCWSTR) -> INSTALLSTATE {
    let mut r: UINT;
    let mut state: INSTALLSTATE = core::mem::zeroed();
    let mut squashed: [WCHAR; 33] = [0; 33];

    if szProduct.is_null() || szFeature.is_null() || squash_guid(szProduct, squashed.as_mut_ptr()) == 0 {
        return INSTALLSTATE_INVALIDARG;
    }

    r = query_feature_state(szProduct, squashed.as_mut_ptr(), core::ptr::null(), MSIINSTALLCONTEXT_USERMANAGED, szFeature, core::ptr::addr_of_mut!(state));
    if r == ERROR_SUCCESS || r == ERROR_BAD_CONFIGURATION {
        return state;
    }

    r = query_feature_state(szProduct, squashed.as_mut_ptr(), core::ptr::null(), MSIINSTALLCONTEXT_USERUNMANAGED, szFeature, core::ptr::addr_of_mut!(state));
    if r == ERROR_SUCCESS || r == ERROR_BAD_CONFIGURATION {
        return state;
    }

    r = query_feature_state(szProduct, squashed.as_mut_ptr(), core::ptr::null(), MSIINSTALLCONTEXT_MACHINE, szFeature, core::ptr::addr_of_mut!(state));
    if r == ERROR_SUCCESS || r == ERROR_BAD_CONFIGURATION {
        return state;
    }

    return INSTALLSTATE_UNKNOWN;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFileVersionA(
    szFilePath: LPCSTR,
    lpVersionBuf: LPSTR,
    pcchVersionBuf: LPDWORD,
    lpLangBuf: LPSTR,
    pcchLangBuf: LPDWORD,
) -> UINT {
    let mut szwFilePath: LPWSTR = core::ptr::null_mut();
    let mut lpwVersionBuff: LPWSTR = core::ptr::null_mut();
    let mut lpwLangBuff: LPWSTR = core::ptr::null_mut();
    let mut ret: UINT = ERROR_OUTOFMEMORY as UINT;

    if (!lpVersionBuf.is_null() && pcchVersionBuf.is_null())
        || (!lpLangBuf.is_null() && pcchLangBuf.is_null())
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    'end: {
        if !szFilePath.is_null() {
            szwFilePath = strdupAtoW(szFilePath);
            if szwFilePath.is_null() {
                break 'end;
            }
        }

        if !lpVersionBuf.is_null() && !pcchVersionBuf.is_null() && *pcchVersionBuf != 0 {
            lpwVersionBuff = malloc(
                (*pcchVersionBuf as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            if lpwVersionBuff.is_null() {
                break 'end;
            }
        }

        if !lpLangBuf.is_null() && !pcchLangBuf.is_null() && *pcchLangBuf != 0 {
            lpwLangBuff = malloc(
                (*pcchLangBuf as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            if lpwLangBuff.is_null() {
                break 'end;
            }
        }

        ret = MsiGetFileVersionW(
            szwFilePath,
            lpwVersionBuff,
            pcchVersionBuf,
            lpwLangBuff,
            pcchLangBuf,
        );

        if (ret == ERROR_SUCCESS as UINT || ret == ERROR_MORE_DATA as UINT)
            && !lpwVersionBuff.is_null()
        {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                lpwVersionBuff as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                lpVersionBuf,
                (*pcchVersionBuf).wrapping_add(1 as DWORD) as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
        }
        if (ret == ERROR_SUCCESS as UINT || ret == ERROR_MORE_DATA as UINT)
            && !lpwLangBuff.is_null()
        {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                lpwLangBuff as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                lpLangBuf,
                (*pcchLangBuf).wrapping_add(1 as DWORD) as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
        }
    }

    free(szwFilePath as *mut ::core::ffi::c_void);
    free(lpwVersionBuff as *mut ::core::ffi::c_void);
    free(lpwLangBuff as *mut ::core::ffi::c_void);

    ret
}

unsafe extern "C" fn get_file_version(
    mut path: *const WCHAR,
    mut verbuf: *mut WCHAR,
    mut verlen: *mut DWORD,
    mut langbuf: *mut WCHAR,
    mut langlen: *mut DWORD,
) -> UINT {
    let mut ret: UINT = ERROR_MORE_DATA as UINT;
    let mut len: UINT = 0;
    let mut error: DWORD = 0;
    let mut version: LPVOID = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut ffi: *mut VS_FIXEDFILEINFO = ::core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    let mut lang: *mut USHORT = ::core::ptr::null_mut::<USHORT>();
    let mut tmp: [WCHAR; 32] = [0; 32];

    len = GetFileVersionInfoSizeW(path as LPCWSTR, ::core::ptr::null_mut::<DWORD>()) as UINT;
    if len == 0 {
        error = GetLastError() as DWORD;
        if error == ERROR_BAD_PATHNAME as DWORD {
            return ERROR_FILE_NOT_FOUND as UINT;
        }
        if error == ERROR_RESOURCE_DATA_NOT_FOUND as DWORD {
            return ERROR_FILE_INVALID as UINT;
        }
        return error as UINT;
    }
    version = malloc(len as size_t) as LPVOID;
    if version.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    if GetFileVersionInfoW(
        path as LPCWSTR,
        0 as DWORD,
        len as DWORD,
        version as PVOID,
    ) == 0
    {
        free(version as *mut ::core::ffi::c_void);
        return GetLastError() as UINT;
    }
    if verbuf.is_null() && verlen.is_null() && langbuf.is_null() && langlen.is_null() {
        free(version as *mut ::core::ffi::c_void);
        return ERROR_SUCCESS as UINT;
    }
    if !verlen.is_null() {
        if VerQueryValueW(
            version as LPCVOID,
            RUSTCONV_WSTR_B7FC02907B1F.as_ptr() as LPCWSTR,
            &raw mut ffi as *mut LPVOID,
            &raw mut len,
        ) != 0
            && len > 0 as UINT
        {
            swprintf(
                &raw mut tmp as *mut WCHAR,
                (ARRAY_SIZE!(tmp)) as _,
                RUSTCONV_WSTR_735FCF7BF2FC.as_ptr() as LPCWSTR,
                HIWORD!((*ffi).dwFileVersionMS) as ::core::ffi::c_int,
                LOWORD!((*ffi).dwFileVersionMS) as ::core::ffi::c_int,
                HIWORD!((*ffi).dwFileVersionLS) as ::core::ffi::c_int,
                LOWORD!((*ffi).dwFileVersionLS) as ::core::ffi::c_int,
            );
            if !verbuf.is_null() {
                lstrcpynW(
                    verbuf as LPWSTR,
                    &raw mut tmp as *mut WCHAR as LPCWSTR,
                    *verlen as ::core::ffi::c_int,
                );
            }
            len = lstrlenW(&raw mut tmp as *mut WCHAR as LPCWSTR) as UINT;
            if *verlen > len as DWORD {
                ret = ERROR_SUCCESS as UINT;
            }
            *verlen = len as DWORD;
        } else {
            if !verbuf.is_null() {
                *verbuf = 0 as WCHAR;
            }
            *verlen = 0 as DWORD;
        }
    }
    if !langlen.is_null() {
        if VerQueryValueW(
            version as LPCVOID,
            RUSTCONV_WSTR_6AC3419A3E2E.as_ptr() as LPCWSTR,
            &raw mut lang as *mut LPVOID,
            &raw mut len,
        ) != 0
            && len > 0 as UINT
        {
            swprintf(
                &raw mut tmp as *mut WCHAR,
                (ARRAY_SIZE!(tmp)) as _,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr() as LPCWSTR,
                *lang as ::core::ffi::c_int,
            );
            if !langbuf.is_null() {
                lstrcpynW(
                    langbuf as LPWSTR,
                    &raw mut tmp as *mut WCHAR as LPCWSTR,
                    *langlen as ::core::ffi::c_int,
                );
            }
            len = lstrlenW(&raw mut tmp as *mut WCHAR as LPCWSTR) as UINT;
            if *langlen > len as DWORD {
                ret = ERROR_SUCCESS as UINT;
            }
            *langlen = len as DWORD;
        } else {
            if !langbuf.is_null() {
                *langbuf = 0 as WCHAR;
            }
            *langlen = 0 as DWORD;
        }
    }
    free(version as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFileVersionW(
    path: *const WCHAR,
    verbuf: *mut WCHAR,
    verlen: *mut DWORD,
    langbuf: *mut WCHAR,
    langlen: *mut DWORD,
) -> UINT {
    let mut ret: UINT = 0;
    WINE_TRACE!("%s, %p(%lu), %p(%lu)\n", debugstr_w(path), verbuf, if !verlen.is_null() { *verlen } else { 0 as DWORD }, langbuf, if !langlen.is_null() { *langlen } else { 0 as DWORD });
    if (!verbuf.is_null() && verlen.is_null()) || (!langbuf.is_null() && langlen.is_null()) {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    ret = get_file_version(path, verbuf, verlen, langbuf, langlen);
    if ret == ERROR_RESOURCE_DATA_NOT_FOUND as UINT && !verlen.is_null() {
        let mut len: ::core::ffi::c_int = 0;
        let version: *mut WCHAR =
            msi_get_font_file_version(::core::ptr::null_mut::<MSIPACKAGE>(), path);
        if version.is_null() {
            return ERROR_FILE_INVALID as UINT;
        }
        len = lstrlenW(version as LPCWSTR) as ::core::ffi::c_int;
        if len as DWORD >= *verlen {
            ret = ERROR_MORE_DATA as UINT;
        } else if !verbuf.is_null() {
            lstrcpyW(verbuf as LPWSTR, version as LPCWSTR);
            ret = ERROR_SUCCESS as UINT;
        }
        *verlen = len as DWORD;
        free(version as *mut ::core::ffi::c_void);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureUsageW(
    szProduct: LPCWSTR,
    szFeature: LPCWSTR,
    pdwUseCount: LPDWORD,
    pwDateUsed: LPWORD,
) -> UINT {
    // FIXME("%s %s %p %p\n",debugstr_w(szProduct), debugstr_w(szFeature), pdwUseCount, pwDateUsed);
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureUsageA(
    szProduct: LPCSTR,
    szFeature: LPCSTR,
    pdwUseCount: LPDWORD,
    pwDateUsed: LPWORD,
) -> UINT {
    let mut prod: LPWSTR = core::ptr::null_mut();
    let mut feat: LPWSTR = core::ptr::null_mut();
    let mut ret: UINT = ERROR_OUTOFMEMORY;
    WINE_TRACE!("%s %s %p %p\n", debugstr_a(szProduct as *const i8), debugstr_a(szFeature as *const i8), pdwUseCount, pwDateUsed);
    'end: {
        prod = strdupAtoW(szProduct);
        if !szProduct.is_null() && prod.is_null() {
            break 'end;
        }

        feat = strdupAtoW(szFeature);
        if !szFeature.is_null() && feat.is_null() {
            break 'end;
        }

        ret = MsiGetFeatureUsageW(prod, feat, pdwUseCount, pwDateUsed);
    }
    free(prod as *mut core::ffi::c_void);
    free(feat as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiUseFeatureExW(
    szProduct: *const WCHAR,
    szFeature: *const WCHAR,
    dwInstallMode: DWORD,
    dwReserved: DWORD,
) -> INSTALLSTATE {
    let mut state: INSTALLSTATE = INSTALLSTATE_BROKEN;
    WINE_TRACE!("%s, %s, %lu %#lx\n", debugstr_w(szProduct), debugstr_w(szFeature), dwInstallMode, dwReserved);
    state = MsiQueryFeatureStateW(szProduct as LPCWSTR, szFeature as LPCWSTR);
    if dwReserved != 0 {
        return INSTALLSTATE_INVALIDARG;
    }
    if state as ::core::ffi::c_int == INSTALLSTATE_LOCAL as ::core::ffi::c_int
        && dwInstallMode != INSTALLMODE_NODETECTION as ::core::ffi::c_int as DWORD
    {
        WINE_FIXME!("mark product %s feature %s as used\n", debugstr_w(szProduct), debugstr_w(szFeature));
    }
    return state;
}

#[no_mangle]
pub unsafe extern "system" fn MsiUseFeatureExA(
    szProduct: *const core::ffi::c_char,
    szFeature: *const core::ffi::c_char,
    dwInstallMode: DWORD,
    dwReserved: DWORD,
) -> INSTALLSTATE {
    let mut ret: INSTALLSTATE = INSTALLSTATE_UNKNOWN;
    let mut prod: *mut WCHAR = core::ptr::null_mut();
    let mut feat: *mut WCHAR = core::ptr::null_mut();

    TRACE!(
        "%s, %s, %lu, %#lx\n",
        debugstr_a(szProduct),
        debugstr_a(szFeature),
        dwInstallMode,
        dwReserved
    );

    'end: {
        prod = strdupAtoW(szProduct as LPCSTR) as *mut WCHAR;
        if !szProduct.is_null() && prod.is_null() {
            break 'end;
        }

        feat = strdupAtoW(szFeature as LPCSTR) as *mut WCHAR;
        if !szFeature.is_null() && feat.is_null() {
            break 'end;
        }

        ret = MsiUseFeatureExW(
            prod as *const WCHAR,
            feat as *const WCHAR,
            dwInstallMode,
            dwReserved,
        );
    }

    free(prod as *mut core::ffi::c_void);
    free(feat as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiUseFeatureW(szProduct: LPCWSTR, szFeature: LPCWSTR) -> INSTALLSTATE {
    return MsiUseFeatureExW(szProduct, szFeature, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn MsiUseFeatureA(szProduct: LPCSTR, szFeature: LPCSTR) -> INSTALLSTATE {
    return MsiUseFeatureExA(szProduct as *const ::core::ffi::c_char, szFeature as *const ::core::ffi::c_char, 0, 0);
}

unsafe extern "C" fn reg_get_multisz(hkey: HKEY, name: *const WCHAR) -> *mut WCHAR {
    let mut ret: *mut WCHAR;
    let mut len: DWORD = 0;
    let mut type_: DWORD = 0;
    if RegQueryValueExW(
        hkey,
        name,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(type_),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(len),
    ) != 0
        || type_ != REG_MULTI_SZ
    {
        return core::ptr::null_mut();
    }
    ret = malloc(len as usize) as *mut WCHAR;
    if !ret.is_null() {
        RegQueryValueExW(
            hkey,
            name,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            ret as *mut BYTE,
            core::ptr::addr_of_mut!(len),
        );
    }
    return ret;
}

unsafe extern "C" fn reg_get_sz(mut hkey: HKEY, mut name: *const WCHAR) -> *mut WCHAR {
    let mut ret: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut type_0: DWORD = 0;
    if RegQueryValueExW(
        hkey,
        name as LPCWSTR,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        core::ptr::null_mut::<BYTE>(),
        core::ptr::addr_of_mut!(len),
    ) != 0
        || type_0 != REG_SZ
    {
        return core::ptr::null_mut::<WCHAR>();
    }
    ret = malloc(len as size_t) as *mut WCHAR;
    if !ret.is_null() {
        RegQueryValueExW(
            hkey,
            name as LPCWSTR,
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            ret as LPBYTE,
            core::ptr::addr_of_mut!(len),
        );
    }
    return ret;
}

unsafe extern "C" fn MSI_ProvideQualifiedComponentEx(szComponent: LPCWSTR, szQualifier: LPCWSTR, dwInstallMode: DWORD, mut szProduct: LPCWSTR, Unused1: DWORD, Unused2: DWORD, lpPathBuf: *mut awstring, pcchPathBuf: LPDWORD) -> UINT {
    let mut product: [WCHAR; (MAX_FEATURE_CHARS + 1) as _] = [0; (MAX_FEATURE_CHARS + 1) as _];
    let mut comp: [WCHAR; (MAX_FEATURE_CHARS + 1) as _] = [0; (MAX_FEATURE_CHARS + 1) as _];
    let mut feature: [WCHAR; (MAX_FEATURE_CHARS + 1) as _] = [0; (MAX_FEATURE_CHARS + 1) as _];
    let mut desc: *mut WCHAR = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut ret: UINT = 0;
    let mut state: INSTALLSTATE = 0;

    if MSIREG_OpenUserComponentsKey(szComponent, core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL) != 0 {
        return ERROR_UNKNOWN_COMPONENT;
    }

    desc = reg_get_multisz(hkey, szQualifier);
    RegCloseKey(hkey);
    if desc.is_null() {
        return ERROR_INDEX_ABSENT;
    }

    /* FIXME: handle multiple descriptors */
    ret = MsiDecomposeDescriptorW(
        desc as LPCWSTR,
        core::ptr::addr_of_mut!(product) as LPWSTR,
        core::ptr::addr_of_mut!(feature) as LPWSTR,
        core::ptr::addr_of_mut!(comp) as LPWSTR,
        core::ptr::addr_of_mut!(size),
    );
    free(desc as *mut core::ffi::c_void);
    if ret != ERROR_SUCCESS {
        return ret;
    }

    if szProduct.is_null() {
        szProduct = core::ptr::addr_of_mut!(product) as *mut WCHAR as LPCWSTR;
    }
    if comp[0] == 0 {
        let mut ctx: MSIINSTALLCONTEXT = 0;
        let mut components: *mut WCHAR = core::ptr::null_mut();
        let mut guid: GUID = core::mem::zeroed();

        /* use the first component of the feature if the descriptor component is empty */
        ret = msi_locate_product(szProduct, core::ptr::addr_of_mut!(ctx));
        if ret != 0 {
            return ret;
        }
        ret = MSIREG_OpenUserDataFeaturesKey(szProduct, core::ptr::null(), ctx, core::ptr::addr_of_mut!(hkey), (FALSE) as BOOL);
        if ret != 0 {
            return ERROR_FILE_NOT_FOUND;
        }
        components = reg_get_sz(hkey, core::ptr::addr_of_mut!(feature) as *mut WCHAR);
        RegCloseKey(hkey);
        if components.is_null() {
            return ERROR_FILE_NOT_FOUND;
        }

        if lstrlenW(components as LPCWSTR) < BASE85_SIZE
            || decode_base85_guid(components as LPCWSTR, core::ptr::addr_of_mut!(guid)) == 0
        {
            free(components as *mut core::ffi::c_void);
            return ERROR_FILE_NOT_FOUND;
        }
        free(components as *mut core::ffi::c_void);
        StringFromGUID2(
            core::ptr::addr_of_mut!(guid),
            core::ptr::addr_of_mut!(comp) as LPOLESTR,
            ARRAY_SIZE!(comp) as INT,
        );
    }

    state = MSI_GetComponentPath(
        szProduct as *const WCHAR,
        core::ptr::addr_of_mut!(comp) as *mut WCHAR,
        RUSTCONV_WSTR_32E57A026F28.as_ptr(),
        MSIINSTALLCONTEXT_ALL,
        lpPathBuf,
        pcchPathBuf as *mut DWORD,
    );

    if state == INSTALLSTATE_MOREDATA {
        return ERROR_MORE_DATA;
    }
    if state != INSTALLSTATE_LOCAL {
        return ERROR_FILE_NOT_FOUND;
    }
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideQualifiedComponentExW(
    szComponent: *const WCHAR,
    szQualifier: *const WCHAR,
    dwInstallMode: DWORD,
    szProduct: *const WCHAR,
    Unused1: DWORD,
    Unused2: DWORD,
    lpPathBuf: *mut WCHAR,
    pcchPathBuf: *mut DWORD,
) -> UINT {
    let mut path: awstring = core::mem::zeroed();

    path.unicode = (TRUE as i32);
    path.str_.w = lpPathBuf;

    return MSI_ProvideQualifiedComponentEx(
        szComponent as LPCWSTR,
        szQualifier as LPCWSTR,
        dwInstallMode,
        szProduct as LPCWSTR,
        Unused1,
        Unused2,
        &raw mut path,
        pcchPathBuf as LPDWORD,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideQualifiedComponentExA(
    szComponent: *const i8,
    szQualifier: *const i8,
    dwInstallMode: DWORD,
    szProduct: *const i8,
    Unused1: DWORD,
    Unused2: DWORD,
    lpPathBuf: *mut i8,
    pcchPathBuf: *mut DWORD,
) -> UINT {
    let mut szwComponent: *mut WCHAR = core::ptr::null_mut();
    let mut szwQualifier: *mut WCHAR = core::ptr::null_mut();
    let mut szwProduct: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;
    let mut path: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut(),
        },
    };

    WINE_TRACE!("%s, %s, %lu, %s, %#lx, %#lx, %p, %p\n", debugstr_a(szComponent), debugstr_a(szQualifier), dwInstallMode, debugstr_a(szProduct), Unused1, Unused2, lpPathBuf, pcchPathBuf);

    'end: {
        szwComponent = strdupAtoW(szComponent as LPCSTR) as *mut WCHAR;
        if !szComponent.is_null() && szwComponent.is_null() {
            break 'end;
        }

        szwQualifier = strdupAtoW(szQualifier as LPCSTR) as *mut WCHAR;
        if !szQualifier.is_null() && szwQualifier.is_null() {
            break 'end;
        }

        szwProduct = strdupAtoW(szProduct as LPCSTR) as *mut WCHAR;
        if !szProduct.is_null() && szwProduct.is_null() {
            break 'end;
        }

        path.unicode = (FALSE as i32);
        path.str_.a = lpPathBuf as LPSTR;

        r = MSI_ProvideQualifiedComponentEx(
            szwComponent as LPCWSTR,
            szwQualifier as LPCWSTR,
            dwInstallMode,
            szwProduct as LPCWSTR,
            Unused1,
            Unused2,
            &raw mut path,
            pcchPathBuf as LPDWORD,
        );
    }

    free(szwProduct as *mut core::ffi::c_void);
    free(szwComponent as *mut core::ffi::c_void);
    free(szwQualifier as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideQualifiedComponentW(
    szComponent: LPCWSTR,
    szQualifier: LPCWSTR,
    dwInstallMode: DWORD,
    lpPathBuf: LPWSTR,
    pcchPathBuf: LPDWORD,
) -> UINT {
    return MsiProvideQualifiedComponentExW(szComponent, szQualifier, dwInstallMode, core::ptr::null_mut(), 0, 0, lpPathBuf, pcchPathBuf);
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideQualifiedComponentA(
    szComponent: LPCSTR,
    szQualifier: LPCSTR,
    dwInstallMode: DWORD,
    lpPathBuf: LPSTR,
    pcchPathBuf: LPDWORD,
) -> UINT {
    return MsiProvideQualifiedComponentExA(szComponent, szQualifier,
                              dwInstallMode, core::ptr::null(), 0, 0, lpPathBuf, pcchPathBuf);
}

unsafe extern "C" fn MSI_GetUserInfo(
    szProduct: LPCWSTR,
    lpUserNameBuf: *mut awstring,
    pcchUserNameBuf: LPDWORD,
    lpOrgNameBuf: *mut awstring,
    pcchOrgNameBuf: LPDWORD,
    lpSerialBuf: *mut awstring,
    pcchSerialBuf: LPDWORD,
) -> USERINFOSTATE {
    let mut user: *mut WCHAR = core::ptr::null_mut();
    let mut org: *mut WCHAR = core::ptr::null_mut();
    let mut serial: *mut WCHAR = core::ptr::null_mut();
    let mut squashed_pc: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut state: USERINFOSTATE;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut props: HKEY = core::ptr::null_mut();
    let mut orgptr: LPCWSTR;
    let mut r: UINT;

    if szProduct.is_null()
        || squash_guid(szProduct, core::ptr::addr_of_mut!(squashed_pc) as LPWSTR) == 0
    {
        return USERINFOSTATE_INVALIDARG;
    }

    if MSIREG_OpenProductKey(
        szProduct,
        core::ptr::null(),
        MSIINSTALLCONTEXT_USERMANAGED,
        core::ptr::addr_of_mut!(hkey),
        (FALSE) as BOOL,
    ) != ERROR_SUCCESS
        && MSIREG_OpenProductKey(
            szProduct,
            core::ptr::null(),
            MSIINSTALLCONTEXT_USERUNMANAGED,
            core::ptr::addr_of_mut!(hkey),
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
        && MSIREG_OpenProductKey(
            szProduct,
            core::ptr::null(),
            MSIINSTALLCONTEXT_MACHINE,
            core::ptr::addr_of_mut!(hkey),
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
    {
        return USERINFOSTATE_UNKNOWN;
    }

    if MSIREG_OpenInstallProps(
        szProduct,
        MSIINSTALLCONTEXT_USERUNMANAGED,
        core::ptr::null(),
        core::ptr::addr_of_mut!(props),
        (FALSE) as BOOL,
    ) != ERROR_SUCCESS
        && MSIREG_OpenInstallProps(
            szProduct,
            MSIINSTALLCONTEXT_MACHINE,
            core::ptr::null(),
            core::ptr::addr_of_mut!(props),
            (FALSE) as BOOL,
        ) != ERROR_SUCCESS
    {
        RegCloseKey(hkey);
        return USERINFOSTATE_ABSENT;
    }

    user = msi_reg_get_val_str(props, (INSTALLPROPERTY_REGOWNERW).as_ptr());
    org = msi_reg_get_val_str(props, (INSTALLPROPERTY_REGCOMPANYW).as_ptr());
    serial = msi_reg_get_val_str(props, (INSTALLPROPERTY_PRODUCTIDW).as_ptr());
    state = USERINFOSTATE_ABSENT;

    RegCloseKey(hkey);
    RegCloseKey(props);

    if !user.is_null() && !serial.is_null() {
        state = USERINFOSTATE_PRESENT;
    }

    'done: {
        if !pcchUserNameBuf.is_null() {
            if !lpUserNameBuf.is_null() && user.is_null() {
                // a zero count wrapped to 0xFFFFFFFF (Wine 5a34ae54)
                if *pcchUserNameBuf != 0 {
                    *pcchUserNameBuf = (*pcchUserNameBuf).wrapping_sub(1);
                }
                break 'done;
            }

            r = msi_strcpy_to_awstring(
                user,
                -1,
                lpUserNameBuf,
                pcchUserNameBuf,
            );
            if r == ERROR_MORE_DATA {
                state = USERINFOSTATE_MOREDATA;
                break 'done;
            }
        }

        if !pcchOrgNameBuf.is_null() {
            orgptr = org as LPCWSTR;
            if orgptr.is_null() {
                orgptr = RUSTCONV_WSTR_96A296D224F2.as_ptr();
            }

            r = msi_strcpy_to_awstring(
                orgptr,
                -1,
                lpOrgNameBuf,
                pcchOrgNameBuf,
            );
            if r == ERROR_MORE_DATA {
                state = USERINFOSTATE_MOREDATA;
                break 'done;
            }
        }

        if !pcchSerialBuf.is_null() {
            if serial.is_null() {
                if *pcchSerialBuf != 0 {
                    *pcchSerialBuf = (*pcchSerialBuf).wrapping_sub(1);
                }
                break 'done;
            }

            r = msi_strcpy_to_awstring(
                serial,
                -1,
                lpSerialBuf,
                pcchSerialBuf,
            );
            if r == ERROR_MORE_DATA {
                state = USERINFOSTATE_MOREDATA;
            }
        }
    }

    free((user).cast());
    free((org).cast());
    free((serial).cast());

    return state;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetUserInfoW(
    szProduct: LPCWSTR,
    lpUserNameBuf: LPWSTR,
    pcchUserNameBuf: LPDWORD,
    lpOrgNameBuf: LPWSTR,
    pcchOrgNameBuf: LPDWORD,
    lpSerialBuf: LPWSTR,
    pcchSerialBuf: LPDWORD,
) -> USERINFOSTATE {
    let mut user: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut org: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut serial: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };

    if (!lpUserNameBuf.is_null() && pcchUserNameBuf.is_null())
        || (!lpOrgNameBuf.is_null() && pcchOrgNameBuf.is_null())
        || (!lpSerialBuf.is_null() && pcchSerialBuf.is_null())
    {
        return USERINFOSTATE_INVALIDARG;
    }

    user.unicode = (TRUE as i32);
    user.str_.w = lpUserNameBuf;
    org.unicode = (TRUE as i32);
    org.str_.w = lpOrgNameBuf;
    serial.unicode = (TRUE as i32);
    serial.str_.w = lpSerialBuf;

    return MSI_GetUserInfo(
        szProduct,
        core::ptr::addr_of_mut!(user),
        pcchUserNameBuf,
        core::ptr::addr_of_mut!(org),
        pcchOrgNameBuf,
        core::ptr::addr_of_mut!(serial),
        pcchSerialBuf,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetUserInfoA(
    szProduct: LPCSTR,
    lpUserNameBuf: LPSTR,
    pcchUserNameBuf: LPDWORD,
    lpOrgNameBuf: LPSTR,
    pcchOrgNameBuf: LPDWORD,
    lpSerialBuf: LPSTR,
    pcchSerialBuf: LPDWORD,
) -> USERINFOSTATE {
    let mut user: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut org: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut serial: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut prod: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut r: UINT = 0;

    if (!lpUserNameBuf.is_null() && pcchUserNameBuf.is_null())
        || (!lpOrgNameBuf.is_null() && pcchOrgNameBuf.is_null())
        || (!lpSerialBuf.is_null() && pcchSerialBuf.is_null())
    {
        return USERINFOSTATE_INVALIDARG as USERINFOSTATE;
    }

    prod = strdupAtoW(szProduct);
    if !szProduct.is_null() && prod.is_null() {
        return ERROR_OUTOFMEMORY as USERINFOSTATE;
    }

    user.unicode = FALSE as BOOL;
    user.str_.a = lpUserNameBuf;
    org.unicode = FALSE as BOOL;
    org.str_.a = lpOrgNameBuf;
    serial.unicode = FALSE as BOOL;
    serial.str_.a = lpSerialBuf;

    r = MSI_GetUserInfo(
        prod as LPCWSTR,
        core::ptr::addr_of_mut!(user),
        pcchUserNameBuf,
        core::ptr::addr_of_mut!(org),
        pcchOrgNameBuf,
        core::ptr::addr_of_mut!(serial),
        pcchSerialBuf,
    ) as UINT;

    free(prod as *mut core::ffi::c_void);

    return r as USERINFOSTATE;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCollectUserInfoW(szProduct: LPCWSTR) -> UINT {
    let mut handle: MSIHANDLE = 0;
    let mut rc: UINT = 0;
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();

    rc = MsiOpenProductW(szProduct, &mut handle);
    if rc != ERROR_SUCCESS {
        return ERROR_INVALID_PARAMETER;
    }

    /* MsiCollectUserInfo cannot be called from a custom action. */
    package = msihandle2msiinfo(handle, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        return ERROR_CALL_NOT_IMPLEMENTED;
    }

    rc = ACTION_PerformAction(package, RUSTCONV_WSTR_78268FEC4963.as_ptr());
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));

    MsiCloseHandle(handle);

    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCollectUserInfoA(szProduct: LPCSTR) -> UINT {
    let mut handle: MSIHANDLE = 0;
    let mut rc: UINT = 0;
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();

    rc = MsiOpenProductA(szProduct, core::ptr::addr_of_mut!(handle));
    if rc != ERROR_SUCCESS {
        return ERROR_INVALID_PARAMETER;
    }

    /* MsiCollectUserInfo cannot be called from a custom action. */
    package = msihandle2msiinfo(handle, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        return ERROR_CALL_NOT_IMPLEMENTED;
    }

    rc = ACTION_PerformAction(package, RUSTCONV_WSTR_78268FEC4963.as_ptr());
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));

    MsiCloseHandle(handle);

    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiConfigureFeatureA(
    szProduct: LPCSTR,
    szFeature: LPCSTR,
    eInstallState: INSTALLSTATE,
) -> UINT {
    let mut prod: LPWSTR = core::ptr::null_mut();
    let mut feat: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;

    TRACE!(
        "%s %s %i\n",
        debugstr_a(szProduct as *const core::ffi::c_char),
        debugstr_a(szFeature as *const core::ffi::c_char),
        eInstallState as core::ffi::c_int
    );

    'end: {
        prod = strdupAtoW(szProduct);
        if szProduct as usize != 0 && prod.is_null() {
            break 'end;
        }

        feat = strdupAtoW(szFeature);
        if szFeature as usize != 0 && feat.is_null() {
            break 'end;
        }

        r = MsiConfigureFeatureW(prod as LPCWSTR, feat as LPCWSTR, eInstallState);
    }

    free(feat as *mut core::ffi::c_void);
    free(prod as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiConfigureFeatureW(
    szProduct: LPCWSTR,
    szFeature: LPCWSTR,
    mut eInstallState: INSTALLSTATE,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut sourcepath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut sz: DWORD = 0;

    if szProduct.is_null() || szFeature.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    let __state = eInstallState as i32;
    if __state == INSTALLSTATE_DEFAULT {
        /* FIXME: how do we figure out the default location? */
        eInstallState = INSTALLSTATE_LOCAL;
    } else if __state == INSTALLSTATE_LOCAL
        || __state == INSTALLSTATE_SOURCE
        || __state == INSTALLSTATE_ABSENT
        || __state == INSTALLSTATE_ADVERTISED
    {
        // no-op
    } else {
        return ERROR_INVALID_PARAMETER;
    }

    r = MSI_OpenProductW(szProduct, core::ptr::addr_of_mut!(package));
    if r != ERROR_SUCCESS {
        return r;
    }

    sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    MsiSourceListGetInfoW(
        szProduct,
        core::ptr::null_mut(),
        MSIINSTALLCONTEXT_USERUNMANAGED,
        MSICODE_PRODUCT,
        (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
        core::ptr::addr_of_mut!(sourcepath) as LPWSTR,
        core::ptr::addr_of_mut!(sz),
    );

    sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    MsiSourceListGetInfoW(
        szProduct,
        core::ptr::null_mut(),
        MSIINSTALLCONTEXT_USERUNMANAGED,
        MSICODE_PRODUCT,
        (INSTALLPROPERTY_PACKAGENAMEW).as_ptr(),
        core::ptr::addr_of_mut!(filename) as LPWSTR,
        core::ptr::addr_of_mut!(sz),
    );

    lstrcatW(
        core::ptr::addr_of_mut!(sourcepath) as LPWSTR,
        core::ptr::addr_of_mut!(filename) as LPWSTR,
    );

    MsiSetInternalUI(INSTALLUILEVEL_BASIC, core::ptr::null_mut());

    'end: {
        r = ACTION_PerformAction(package, RUSTCONV_WSTR_F627142D3D8F.as_ptr());
        if r != ERROR_SUCCESS {
            break 'end;
        }

        r = MSI_SetFeatureStateW(package, szFeature, eInstallState);
        if r != ERROR_SUCCESS {
            break 'end;
        }

        r = MSI_InstallPackage(
            package,
            core::ptr::addr_of_mut!(sourcepath) as LPWSTR,
            core::ptr::null_mut(),
        );
    }

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCreateAndVerifyInstallerDirectory(dwReserved: DWORD) -> UINT {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if dwReserved != 0 {
        return ERROR_INVALID_PARAMETER;
    }

    if GetWindowsDirectoryW(path.as_mut_ptr(), MAX_PATH) == 0 {
        return ERROR_FUNCTION_FAILED;
    }

    lstrcatW(path.as_mut_ptr(), RUSTCONV_WSTR_2BD014EA13EA.as_ptr());

    if CreateDirectoryW(path.as_mut_ptr(), core::ptr::null_mut()) == 0
        && GetLastError() != ERROR_ALREADY_EXISTS
    {
        return ERROR_FUNCTION_FAILED;
    }

    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetShortcutTargetA(
    szShortcutTarget: LPCSTR,
    szProductCode: LPSTR,
    szFeatureId: LPSTR,
    szComponentCode: LPSTR,
) -> UINT {
    let mut target: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let len: core::ffi::c_int = (MAX_FEATURE_CHARS + 1) as i32;
    let mut product: [WCHAR; (MAX_FEATURE_CHARS + 1) as _] = [0; (MAX_FEATURE_CHARS + 1) as _];
    let mut feature: [WCHAR; (MAX_FEATURE_CHARS + 1) as _] = [0; (MAX_FEATURE_CHARS + 1) as _];
    let mut component: [WCHAR; (MAX_FEATURE_CHARS + 1) as _] = [0; (MAX_FEATURE_CHARS + 1) as _];
    let mut r: UINT = 0;

    target = strdupAtoW(szShortcutTarget);
    if !szShortcutTarget.is_null() && target.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    product[0 as usize] = 0 as WCHAR;
    feature[0 as usize] = 0 as WCHAR;
    component[0 as usize] = 0 as WCHAR;
    r = MsiGetShortcutTargetW(
        target as LPCWSTR,
        core::ptr::addr_of_mut!(product) as LPWSTR,
        core::ptr::addr_of_mut!(feature) as LPWSTR,
        core::ptr::addr_of_mut!(component) as LPWSTR,
    );
    free(target as *mut core::ffi::c_void);
    if r == ERROR_SUCCESS as UINT {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(product) as *mut WCHAR as LPCWSTR,
            -1,
            szProductCode,
            len,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(feature) as *mut WCHAR as LPCWSTR,
            -1,
            szFeatureId,
            len,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(component) as *mut WCHAR as LPCWSTR,
            -1,
            szComponentCode,
            len,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetShortcutTargetW(
    szShortcutTarget: LPCWSTR,
    szProductCode: LPWSTR,
    szFeatureId: LPWSTR,
    szComponentCode: LPWSTR,
) -> UINT {
    let mut dl: *mut IShellLinkDataList = core::ptr::null_mut();
    let mut pf: *mut IPersistFile = core::ptr::null_mut();
    let mut darwin: LPEXP_DARWIN_LINK = core::ptr::null_mut();
    let mut r: HRESULT;
    let mut init: HRESULT;

    WINE_TRACE!("%s %p %p %p\n", debugstr_w(szShortcutTarget as *const WCHAR), szProductCode, szFeatureId, szComponentCode);

    init = CoInitialize(core::ptr::null_mut());

    r = CoCreateInstance(
        core::ptr::addr_of!(CLSID_ShellLink),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IPersistFile),
        core::ptr::addr_of_mut!(pf) as *mut LPVOID,
    );
    if r >= 0 {
        r = IPersistFile_Load(
            pf,
            szShortcutTarget as LPCOLESTR,
            (STGM_READ | STGM_SHARE_DENY_WRITE) as DWORD,
        );
        if r >= 0 {
            r = IPersistFile_QueryInterface(
                pf,
                core::ptr::addr_of!(IID_IShellLinkDataList),
                core::ptr::addr_of_mut!(dl) as *mut *mut core::ffi::c_void,
            );
            if r >= 0 {
                IShellLinkDataList_CopyDataBlock(
                    dl,
                    EXP_DARWIN_ID_SIG as DWORD,
                    core::ptr::addr_of_mut!(darwin) as LPVOID as *mut *mut core::ffi::c_void,
                );
                IShellLinkDataList_Release(dl);
            }
        }
        IPersistFile_Release(pf);
    }

    if init >= 0 {
        CoUninitialize();
    }

    if !darwin.is_null() {
        let mut sz: DWORD = 0;
        let mut ret: UINT;

        ret = MsiDecomposeDescriptorW(
            core::ptr::addr_of_mut!((*darwin).szwDarwinID) as *mut WCHAR as LPCWSTR,
            szProductCode,
            szFeatureId,
            szComponentCode,
            core::ptr::addr_of_mut!(sz),
        );
        LocalFree(darwin as HLOCAL);
        return ret;
    }

    return ERROR_FUNCTION_FAILED as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiReinstallFeatureW(szProduct: *const WCHAR, szFeature: *const WCHAR, dwReinstallMode: DWORD) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut context: MSIINSTALLCONTEXT = core::mem::zeroed();
    let mut r: UINT = 0;
    let mut sourcepath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut reinstallmode: [WCHAR; 11] = [0; 11];
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut cmdline: *mut WCHAR = core::ptr::null_mut();
    let mut sz: DWORD = 0;

    r = msi_locate_product(szProduct, core::ptr::addr_of_mut!(context));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    ptr = core::ptr::addr_of_mut!(reinstallmode) as *mut WCHAR;

    if (dwReinstallMode & REINSTALLMODE_FILEMISSING) != 0 {
        let fresh15 = ptr;
        ptr = ptr.offset(1);
        *fresh15 = 'p' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_FILEOLDERVERSION) != 0 {
        let fresh16 = ptr;
        ptr = ptr.offset(1);
        *fresh16 = 'o' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_FILEEQUALVERSION) != 0 {
        let fresh17 = ptr;
        ptr = ptr.offset(1);
        *fresh17 = 'w' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_FILEEXACT) != 0 {
        let fresh18 = ptr;
        ptr = ptr.offset(1);
        *fresh18 = 'd' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_FILEVERIFY) != 0 {
        let fresh19 = ptr;
        ptr = ptr.offset(1);
        *fresh19 = 'c' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_FILEREPLACE) != 0 {
        let fresh20 = ptr;
        ptr = ptr.offset(1);
        *fresh20 = 'a' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_USERDATA) != 0 {
        let fresh21 = ptr;
        ptr = ptr.offset(1);
        *fresh21 = 'u' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_MACHINEDATA) != 0 {
        let fresh22 = ptr;
        ptr = ptr.offset(1);
        *fresh22 = 'm' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_SHORTCUT) != 0 {
        let fresh23 = ptr;
        ptr = ptr.offset(1);
        *fresh23 = 's' as WCHAR;
    }
    if (dwReinstallMode & REINSTALLMODE_PACKAGE) != 0 {
        let fresh24 = ptr;
        ptr = ptr.offset(1);
        *fresh24 = 'v' as WCHAR;
    }
    *ptr = 0 as WCHAR;

    sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    MsiSourceListGetInfoW(
        szProduct,
        core::ptr::null_mut(),
        context,
        MSICODE_PRODUCT as DWORD,
        (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr(),
        core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR,
        core::ptr::addr_of_mut!(sz),
    );
    sz = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    MsiSourceListGetInfoW(
        szProduct,
        core::ptr::null_mut(),
        context,
        MSICODE_PRODUCT as DWORD,
        (INSTALLPROPERTY_PACKAGENAMEW).as_ptr(),
        core::ptr::addr_of_mut!(filename) as *mut WCHAR,
        core::ptr::addr_of_mut!(sz),
    );
    lstrcatW(
        core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR,
        core::ptr::addr_of_mut!(filename) as *const WCHAR,
    );

    if (dwReinstallMode & REINSTALLMODE_PACKAGE) != 0 {
        r = MSI_OpenPackageW(
            core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as *const WCHAR,
            0 as DWORD,
            core::ptr::addr_of_mut!(package),
        );
    } else {
        r = MSI_OpenProductW(szProduct, core::ptr::addr_of_mut!(package));
    }

    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    sz = ((lstrlenW(RUSTCONV_WSTR_AEEDD7B5F307.as_ptr())
        + lstrlenW(RUSTCONV_WSTR_FBFFABFC450B.as_ptr())
        + lstrlenW(core::ptr::addr_of_mut!(reinstallmode) as *mut WCHAR as *const WCHAR)) as usize)
        .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
    sz = sz.wrapping_add(
        ((lstrlenW(RUSTCONV_WSTR_685C00D6190E.as_ptr())
            + lstrlenW(szFeature)) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
    );
    cmdline = malloc(sz as usize) as *mut WCHAR;
    if cmdline.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return ERROR_OUTOFMEMORY as UINT;
    }
    swprintf(
        cmdline,
        (sz as usize).wrapping_div(core::mem::size_of::<WCHAR>()),
        RUSTCONV_WSTR_AEEDD7B5F307.as_ptr(),
        RUSTCONV_WSTR_FBFFABFC450B.as_ptr(),
        core::ptr::addr_of_mut!(reinstallmode) as *mut WCHAR,
        RUSTCONV_WSTR_685C00D6190E.as_ptr(),
        szFeature,
    );

    r = MSI_InstallPackage(
        package,
        core::ptr::addr_of_mut!(sourcepath) as *mut WCHAR as *const WCHAR,
        cmdline as *const WCHAR,
    );
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    free(cmdline as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiReinstallFeatureA(
    szProduct: *const core::ffi::c_char,
    szFeature: *const core::ffi::c_char,
    dwReinstallMode: DWORD,
) -> UINT {
    let mut wszProduct: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut wszFeature: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut rc: UINT = 0;
    WINE_TRACE!("%s, %s, %lu\n", debugstr_a(szProduct), debugstr_a(szFeature), dwReinstallMode);
    wszProduct = strdupAtoW(szProduct as LPCSTR) as *mut WCHAR;
    wszFeature = strdupAtoW(szFeature as LPCSTR) as *mut WCHAR;
    rc = MsiReinstallFeatureW(
        wszProduct as *const WCHAR,
        wszFeature as *const WCHAR,
        dwReinstallMode,
    );
    free(wszProduct as *mut core::ffi::c_void);
    free(wszFeature as *mut core::ffi::c_void);
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_filehash( package: *mut MSIPACKAGE, path: *const WCHAR, hash: *mut MSIFILEHASHINFO ) -> UINT {
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut mapping: HANDLE = core::ptr::null_mut();
    let mut p: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut length: DWORD = 0;
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;

    if !package.is_null() {
        handle = msi_create_file(
            package,
            path,
            GENERIC_READ as DWORD,
            (FILE_SHARE_READ | FILE_SHARE_DELETE) as DWORD,
            OPEN_EXISTING as DWORD,
            0 as DWORD,
        );
    } else {
        handle = CreateFileW(
            path as LPCWSTR,
            GENERIC_READ as DWORD,
            (FILE_SHARE_READ | FILE_SHARE_DELETE) as DWORD,
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            OPEN_EXISTING as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
        );
    }
    if handle == INVALID_HANDLE_VALUE {
        WARN!("can't open file %lu\n", GetLastError());
        return ERROR_FILE_NOT_FOUND as UINT;
    }
    length = GetFileSize(handle, core::ptr::null_mut::<DWORD>());
    if length != 0 {
        mapping = CreateFileMappingW(
            handle,
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            PAGE_READONLY as DWORD,
            0 as DWORD,
            0 as DWORD,
            core::ptr::null(),
        );
        if !mapping.is_null() {
            p = MapViewOfFile(
                mapping,
                FILE_MAP_READ as DWORD,
                0 as DWORD,
                0 as DWORD,
                length as SIZE_T,
            ) as *mut core::ffi::c_void;
            if !p.is_null() {
                let mut ctx: md5_ctx = core::mem::zeroed();

                MD5Init(core::ptr::addr_of_mut!(ctx));
                MD5Update(
                    core::ptr::addr_of_mut!(ctx),
                    p as *const u8,
                    length as core::ffi::c_uint,
                );
                MD5Final(core::ptr::addr_of_mut!(ctx));
                UnmapViewOfFile(p as LPCVOID);

                memcpy(
                    core::ptr::addr_of_mut!((*hash).dwData) as *mut core::ffi::c_void,
                    core::ptr::addr_of!(ctx.digest) as *const core::ffi::c_void,
                    core::mem::size_of::<[ULONG; 4]>() as size_t,
                );
                r = ERROR_SUCCESS as UINT;
            }
            CloseHandle(mapping);
        }
    } else {
        /* Empty file -> set hash to 0 */
        memset(
            core::ptr::addr_of_mut!((*hash).dwData) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<[ULONG; 4]>() as size_t,
        );
        r = ERROR_SUCCESS as UINT;
    }

    CloseHandle(handle);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFileHashW(
    szFilePath: *const WCHAR,
    dwOptions: DWORD,
    pHash: *mut MSIFILEHASHINFO,
) -> UINT {
    WINE_TRACE!("%s, %#lx, %p\n", debugstr_w(szFilePath), dwOptions, pHash);

    if szFilePath.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if *szFilePath == 0 {
        return ERROR_PATH_NOT_FOUND as UINT;
    }

    if dwOptions != 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if pHash.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if ((*pHash).dwFileHashInfoSize as usize) < ::core::mem::size_of::<MSIFILEHASHINFO>() as usize {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    return msi_get_filehash(
        ::core::ptr::null_mut::<MSIPACKAGE>(),
        szFilePath,
        pHash,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFileHashA(
    szFilePath: *const i8,
    dwOptions: DWORD,
    pHash: *mut MSIFILEHASHINFO,
) -> UINT {
    let mut file: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut r: UINT = 0;
    WINE_TRACE!("%s, %#lx, %p\n", debugstr_a(szFilePath), dwOptions, pHash);
    file = strdupAtoW(szFilePath as LPCSTR);
    if !szFilePath.is_null() && file.is_null() {
        return ERROR_OUTOFMEMORY;
    }
    r = MsiGetFileHashW(file as *const WCHAR, dwOptions, pHash);
    free(file as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiAdvertiseScriptW(
    szScriptFile: *const WCHAR,
    dwFlags: DWORD,
    phRegData: *mut HKEY,
    fRemoveItems: BOOL,
) -> UINT {
    // FIXME( "%s, %#lx, %p, %d\n", debugstr_w(szScriptFile), dwFlags, phRegData, fRemoveItems );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiAdvertiseScriptA(
    szScriptFile: *const i8,
    dwFlags: DWORD,
    phRegData: *mut HKEY,
    fRemoveItems: BOOL,
) -> UINT {
    // FIXME( "%s, %#lx, %p, %d\n", debugstr_a(szScriptFile), dwFlags, phRegData, fRemoveItems );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiIsProductElevatedW(szProduct: LPCWSTR, pfElevated: *mut BOOL) -> UINT {
    WINE_FIXME!("%s %p - stub\n", debugstr_w(szProduct as *const WCHAR), pfElevated);
    *pfElevated = (TRUE as i32);
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiIsProductElevatedA(szProduct: LPCSTR, pfElevated: *mut BOOL) -> UINT {
    *pfElevated = (TRUE as i32);
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetExternalUIRecord(
    mut handler: INSTALLUI_HANDLER_RECORD,
    mut filter: DWORD,
    mut context: *mut core::ffi::c_void,
    mut prev: *mut INSTALLUI_HANDLER_RECORD,
) -> UINT {
    WINE_TRACE!("%p, %#lx, %p, %p\n", handler, filter, context, prev);
    if !prev.is_null() {
        *prev = gUIHandlerRecord;
    }
    gUIHandlerRecord = handler;
    gUIFilterRecord = filter;
    gUIContextRecord = context as LPVOID;
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiInstallMissingComponentA(
    product: LPCSTR,
    component: LPCSTR,
    state: INSTALLSTATE,
) -> UINT {
    let mut r: UINT = 0;
    let mut productW: *mut WCHAR = core::ptr::null_mut();
    let mut componentW: *mut WCHAR = core::ptr::null_mut();
    TRACE!(
        "%s, %s, %d\n",
        debugstr_a(product as *const i8),
        debugstr_a(component as *const i8),
        state as i32
    );
    if !product.is_null() {
        productW = strdupAtoW(product) as *mut WCHAR;
        if productW.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }
    if !component.is_null() {
        componentW = strdupAtoW(component) as *mut WCHAR;
        if componentW.is_null() {
            free(productW as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY as UINT;
        }
    }
    r = MsiInstallMissingComponentW(productW as LPCWSTR, componentW as LPCWSTR, state);
    free(productW as *mut core::ffi::c_void);
    free(componentW as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiInstallMissingComponentW(
    szProduct: LPCWSTR,
    szComponent: LPCWSTR,
    eInstallState: INSTALLSTATE,
) -> UINT {
    // FIXME("(%s %s %d\n", debugstr_w(szProduct), debugstr_w(szComponent), eInstallState);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideComponentA(
    product: *const ::core::ffi::c_char,
    feature: *const ::core::ffi::c_char,
    component: *const ::core::ffi::c_char,
    mode: DWORD,
    buf: *mut ::core::ffi::c_char,
    buflen: *mut DWORD,
) -> UINT {
    let mut productW: *mut WCHAR = core::ptr::null_mut();
    let mut componentW: *mut WCHAR = core::ptr::null_mut();
    let mut featureW: *mut WCHAR = core::ptr::null_mut();
    let mut bufW: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;
    let mut lenW: DWORD = 0;
    let mut len: ::core::ffi::c_int;

    'done: {
        if !product.is_null() {
            productW = strdupAtoW(product as LPCSTR) as *mut WCHAR;
            if productW.is_null() {
                break 'done;
            }
        }
        if !feature.is_null() {
            featureW = strdupAtoW(feature as LPCSTR) as *mut WCHAR;
            if featureW.is_null() {
                break 'done;
            }
        }
        if !component.is_null() {
            componentW = strdupAtoW(component as LPCSTR) as *mut WCHAR;
            if componentW.is_null() {
                break 'done;
            }
        }

        r = MsiProvideComponentW(
            productW as *const WCHAR,
            featureW as *const WCHAR,
            componentW as *const WCHAR,
            mode,
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::addr_of_mut!(lenW),
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        lenW = lenW.wrapping_add(1);
        bufW = malloc((lenW as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if bufW.is_null() {
            r = ERROR_OUTOFMEMORY;
            break 'done;
        }

        r = MsiProvideComponentW(
            productW as *const WCHAR,
            featureW as *const WCHAR,
            componentW as *const WCHAR,
            mode,
            bufW,
            core::ptr::addr_of_mut!(lenW),
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        len = WideCharToMultiByte(
            CP_ACP,
            0,
            bufW as LPCWSTR,
            -1,
            core::ptr::null_mut::<CHAR>(),
            0,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        if !buf.is_null() {
            if (len as DWORD) > *buflen {
                r = ERROR_MORE_DATA;
            } else {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    bufW as LPCWSTR,
                    -1,
                    buf as LPSTR,
                    *buflen as ::core::ffi::c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                );
            }
        }

        *buflen = (len - 1) as DWORD;
    }

    free(productW as *mut ::core::ffi::c_void);
    free(featureW as *mut ::core::ffi::c_void);
    free(componentW as *mut ::core::ffi::c_void);
    free(bufW as *mut ::core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiProvideComponentW(
    product: *const WCHAR,
    feature: *const WCHAR,
    component: *const WCHAR,
    mode: DWORD,
    buf: *mut WCHAR,
    buflen: *mut DWORD,
) -> UINT {
    let mut state: INSTALLSTATE;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!(
            "%s, %s, %s, %#lx, %p, %p\n",
            debugstr_w(product),
            debugstr_w(component),
            debugstr_w(feature),
            mode,
            buf,
            buflen
        );
    }
    state = MsiQueryFeatureStateW(product, feature);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("feature state: %d\n", state as ::core::ffi::c_int);
    }
    match (mode) as i32 {
        INSTALLMODE_NODETECTION => {}
        _ => {
            FIXME!("mode %#lx not implemented\n", mode);
            return ERROR_INSTALL_FAILURE as UINT;
        }
    }
    state = MsiGetComponentPathW(product, component, buf, buflen);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("component state: %d\n", state as ::core::ffi::c_int);
    }
    match state {
        INSTALLSTATE_INVALIDARG => {
            return ERROR_INVALID_PARAMETER as UINT;
        }
        INSTALLSTATE_MOREDATA => {
            return ERROR_MORE_DATA as UINT;
        }
        INSTALLSTATE_ADVERTISED | INSTALLSTATE_LOCAL | INSTALLSTATE_SOURCE => {
            MsiUseFeatureW(product, feature);
            return ERROR_SUCCESS as UINT;
        }
        _ => {
            TRACE!(
                "MsiGetComponentPathW returned %d\n",
                state as ::core::ffi::c_int
            );
            return ERROR_INSTALL_FAILURE as UINT;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn MsiBeginTransactionA(
    name: *const core::ffi::c_char,
    attrs: DWORD,
    id: *mut MSIHANDLE,
    event: *mut HANDLE,
) -> UINT {
    let mut nameW: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT = 0;

    nameW = strdupAtoW(name as LPCSTR) as *mut WCHAR;
    if !name.is_null() && nameW.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    r = MsiBeginTransactionW(nameW as *const WCHAR, attrs, id, event);
    free(nameW as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiBeginTransactionW(
    name: *const WCHAR,
    attrs: DWORD,
    id: *mut MSIHANDLE,
    event: *mut HANDLE,
) -> UINT {
    FIXME!("%s, %#lx, %p, %p\n", debugstr_w(name), attrs, id, event);
    *id = 0xdeadbeef as MSIHANDLE;
    *event = 0xdeadbeef as HANDLE;

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiJoinTransaction(handle: MSIHANDLE, attrs: DWORD, event: *mut HANDLE) -> UINT {
    *event = 0xdeadbeef as HANDLE;
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiEndTransaction(state: DWORD) -> UINT {
    // FIXME( "%#lx\n", state );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn Migrate10CachedPackagesW(
    a: *mut core::ffi::c_void,
    b: *mut core::ffi::c_void,
    c: *mut core::ffi::c_void,
    d: DWORD,
) -> UINT {
    // FIXME( "%p, %p, %p, %#lx\n", a, b, c, d );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiRemovePatchesA(
    patchlist: LPCSTR,
    product: LPCSTR,
    r#type: INSTALLTYPE,
    propertylist: LPCSTR,
) -> UINT {
    // FIXME("(%s %s %d %s\n", debugstr_a(patchlist), debugstr_a(product), type, debugstr_a(propertylist));
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MsiRemovePatchesW(
    patchlist: LPCWSTR,
    product: LPCWSTR,
    r#type: INSTALLTYPE,
    propertylist: LPCWSTR,
) -> UINT {
    // FIXME("(%s %s %d %s\n", debugstr_w(patchlist), debugstr_w(product), type, debugstr_w(propertylist));
    ERROR_SUCCESS
}
