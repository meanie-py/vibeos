use crate::wininet::cookie::get_cookie_header;
use crate::wininet::cookie::set_cookie;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_000DF753AB29: [u16; 9] = [0x006Eu16, 0x006F, 0x002D, 0x0063, 0x0061, 0x0063, 0x0068, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_02D6E0183021: [u16; 6] = [0x0043u16, 0x006C, 0x006F, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_03C6DC099285: [u16; 8] = [0x0052u16, 0x0065, 0x0066, 0x0065, 0x0072, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_075DE2B906DB: [u16; 2] = [0x000Au16, 0x0000];
pub static RUSTCONV_WSTR_0777623C8D41: [u16; 4] = [0x0074u16, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_09C0D8FDD014: [u16; 3] = [0x004Fu16, 0x004B, 0x0000];
pub static RUSTCONV_WSTR_0D61863FC4A1: [u16; 4] = [0x0077u16, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_0F1CE9F221F0: [u16; 4] = [0x0055u16, 0x0054, 0x0043, 0x0000];
pub static RUSTCONV_WSTR_0F57306A5DA6: [u16; 5] = [0x0067u16, 0x007A, 0x0069, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_1AEB21D19073: [u16; 4] = [0x0064u16, 0x0065, 0x0063, 0x0000];
pub static RUSTCONV_WSTR_1B6958EF5009: [u16; 4] = [0x0066u16, 0x0072, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_20103108DD5F: [u16; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_243FB8942E24: [u16; 5] = [0x0048u16, 0x0045, 0x0041, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_2A26A0663E22: [u16; 26] = [
    0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x002D, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0072, 0x006F, 0x006C, 0x003A, 0x0020, 0x006E, 0x006F, 0x002D, 0x0063, 0x0061,
    0x0063, 0x0068, 0x0065, 0x000D, 0x000A, 0x0000,
];
pub static RUSTCONV_WSTR_2F260E25B902: [u16; 8] = [0x0064u16, 0x0065, 0x0066, 0x006C, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_2F930CE27772: [u16; 6] = [0x0042u16, 0x0061, 0x0073, 0x0069, 0x0063, 0x0000];
pub static RUSTCONV_WSTR_2FE99F0F43BD: [u16; 8] = [0x0074u16, 0x0075, 0x0065, 0x0073, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_31DA8B28DF2D: [u16; 8] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_322785C37DFA: [u16; 20] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x002D, 0x0041, 0x0075, 0x0074, 0x0068,
    0x006F, 0x0072, 0x0069, 0x007A, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_36C38BB88E93: [u16; 4] = [0x0047u16, 0x004D, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_3BEBC2141461: [u16; 4] = [0x0073u16, 0x0075, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_4032A6502CD5: [u16; 4] = [0x0073u16, 0x0065, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_42EB27565792: [u16; 11] = [
    0x004Bu16, 0x0065, 0x0065, 0x0070, 0x002D, 0x0041, 0x006C, 0x0069, 0x0076, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_4385FD4C72FE: [u16; 4] = [0x006Au16, 0x0075, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_43C66C260828: [u16; 2] = [0x000Du16, 0x0000];
pub static RUSTCONV_WSTR_489D1155BA78: [u16; 13] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0054, 0x0079,
    0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_4F60B70F4EE7: [u16; 11] = [
    0x0053u16, 0x0065, 0x0074, 0x002D, 0x0043, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_4F8320D91E97: [u16; 2] = [0x0030u16, 0x0000];
pub static RUSTCONV_WSTR_54AD06F1837F: [u16; 8] = [0x003Cu16, 0x006C, 0x006F, 0x0063, 0x0061, 0x006C, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_5514C59513B2: [u16; 9] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x003A, 0x002F, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_57B2B0AA2277: [u16; 7] = [0x0066u16, 0x0072, 0x0069, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_586CEFC513BD: [u16; 5] = [0x0048u16, 0x006F, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_589167B76E01: [u16; 4] = [0x006Au16, 0x0061, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_6334819878A8: [u16; 8] = [0x0045u16, 0x0078, 0x0070, 0x0069, 0x0072, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_63DAEF4CCCD5: [u16; 33] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0077, 0x0069, 0x006E, 0x0069, 0x006E,
    0x0065, 0x0074, 0x005F, 0x0063, 0x006F, 0x006C, 0x006C, 0x0065, 0x0063, 0x0074,
    0x005F, 0x0063, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_6A731798D94E: [u16; 7] = [0x006Du16, 0x006F, 0x006E, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_6A878054E630: [u16; 4] = [0x006Du16, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_6B7CD1B6E666: [u16; 8] = [0x006Du16, 0x0061, 0x0078, 0x002D, 0x0061, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_6DE973DF96C9: [u16; 7] = [0x0053u16, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_78A2F1779B2E: [u16; 4] = [0x0066u16, 0x0065, 0x0062, 0x0000];
pub static RUSTCONV_WSTR_7AB381E1618D: [u16; 9] = [0x0073u16, 0x0061, 0x0074, 0x0075, 0x0072, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_81712FEFC933: [u16; 4] = [0x0061u16, 0x0075, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_8608CDBEF6F5: [u16; 14] = [
    0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x002D, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0072, 0x006F, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_88A4A8D1971F: [u16; 17] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x002D, 0x0043, 0x006F, 0x006E, 0x006E,
    0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_8B94B01949FD: [u16; 9] = [0x0074u16, 0x0068, 0x0075, 0x0072, 0x0073, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_8D71B3FAAB82: [u16; 2] = [0x0020u16, 0x0000];
pub static RUSTCONV_WSTR_9147B3829381: [u16; 4] = [0x0073u16, 0x0061, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_997B10FEC0D2: [u16; 3] = [0x003Au16, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_A1188EDF50E7: [u16; 4] = [0x006Du16, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_A3152422BF09: [u16; 11] = [
    0x0043u16, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0000,
];
pub static RUSTCONV_WSTR_A612E5605E46: [u16; 10] = [0x0077u16, 0x0065, 0x0064, 0x006E, 0x0065, 0x0073, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_A99042CBCD53: [u16; 4] = [0x006Eu16, 0x006F, 0x0076, 0x0000];
pub static RUSTCONV_WSTR_AB686C5069C2: [u16; 21] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x0065,
    0x006E, 0x0067, 0x0074, 0x0068, 0x003A, 0x0020, 0x0025, 0x0075, 0x000D, 0x000A,
    0x0000,
];
pub static RUSTCONV_WSTR_AF0048A9DDAB: [u16; 4] = [0x006Au16, 0x0075, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_B4B1F2A9F910: [u16; 19] = [
    0x0050u16, 0x0072, 0x0061, 0x0067, 0x006D, 0x0061, 0x003A, 0x0020, 0x006E, 0x006F,
    0x002D, 0x0063, 0x0061, 0x0063, 0x0068, 0x0065, 0x000D, 0x000A, 0x0000,
];
pub static RUSTCONV_WSTR_B4CDF03AEEEF: [u16; 3] = [0x0020u16, 0x002C, 0x0000];
pub static RUSTCONV_WSTR_BCE941D196C2: [u16; 2] = [0x002Fu16, 0x0000];
pub static RUSTCONV_WSTR_BE348124BAAF: [u16; 4] = [0x0074u16, 0x0068, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_C10D0437E766: [u16; 14] = [
    0x0041u16, 0x0075, 0x0074, 0x0068, 0x006F, 0x0072, 0x0069, 0x007A, 0x0061, 0x0074,
    0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_C28D1B9A5150: [u16; 5] = [0x0020u16, 0x0025, 0x0075, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_C2F70A8873CB: [u16; 11] = [
    0x0025u16, 0x0073, 0x003A, 0x002F, 0x002F, 0x0025, 0x0073, 0x003A, 0x0025, 0x0075,
    0x0000,
];
pub static RUSTCONV_WSTR_C361B6DFC441: [u16; 9] = [0x0048u16, 0x0054, 0x0054, 0x0050, 0x002F, 0x0031, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_C525ED6343E8: [u16; 7] = [0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_C91DF765AA08: [u16; 17] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x002D, 0x0041, 0x0067, 0x0065, 0x006E, 0x0074,
    0x003A, 0x0020, 0x0025, 0x0073, 0x000D, 0x000A, 0x0000,
];
pub static RUSTCONV_WSTR_C929203C8982: [u16; 9] = [0x0048u16, 0x0054, 0x0054, 0x0050, 0x002F, 0x0031, 0x002E, 0x0031, 0x0000];
pub static RUSTCONV_WSTR_CA79456DE6A2: [u16; 4] = [0x006Fu16, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_D0CD3835A5E1: [u16; 14] = [
    0x004Cu16, 0x0061, 0x0073, 0x0074, 0x002D, 0x004D, 0x006F, 0x0064, 0x0069, 0x0066,
    0x0069, 0x0065, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_D21BFAFB9C5C: [u16; 9] = [0x006Eu16, 0x006F, 0x002D, 0x0073, 0x0074, 0x006F, 0x0072, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D30AEB28D4A2: [u16; 17] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0045, 0x006E,
    0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_D64F8938FF94: [u16; 7] = [0x0073u16, 0x0075, 0x006E, 0x0064, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_D95F12DF0342: [u16; 8] = [0x0063u16, 0x0068, 0x0075, 0x006E, 0x006B, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_DB80AA3EDF6F: [u16; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_E020D49EA275: [u16; 4] = [0x0061u16, 0x0070, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_E74DEDC2DB88: [u16; 4] = [0x0047u16, 0x0045, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_ECA1BC40305F: [u16; 4] = [0x006Du16, 0x0061, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_ED17B3000797: [u16; 15] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x0065,
    0x006E, 0x0067, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_F870C78342B8: [u16; 8] = [0x0043u16, 0x004F, 0x004E, 0x004E, 0x0045, 0x0043, 0x0054, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_03C6DC099285: [u16; 8] = [0x0052u16, 0x0065, 0x0066, 0x0065, 0x0072, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_11114554B775: [u16; 20] = [
    0x0049u16, 0x0066, 0x002D, 0x0055, 0x006E, 0x006D, 0x006F, 0x0064, 0x0069, 0x0066,
    0x0069, 0x0065, 0x0064, 0x002D, 0x0053, 0x0069, 0x006E, 0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_259F33EFB136: [u16; 15] = [
    0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x002D, 0x0043, 0x0068, 0x0061,
    0x0072, 0x0073, 0x0065, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2747CBD2ED1F: [u16; 17] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x0061,
    0x006E, 0x0067, 0x0075, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2DC47240FD51: [u16; 4] = [0x0055u16, 0x0052, 0x0049, 0x0000];
pub static RUSTCONV_C2R_WSTR_2E731105F3B1: [u16; 9] = [0x0049u16, 0x0066, 0x002D, 0x0052, 0x0061, 0x006E, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_322785C37DFA: [u16; 20] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x002D, 0x0041, 0x0075, 0x0074, 0x0068,
    0x006F, 0x0072, 0x0069, 0x007A, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_371AC81B5418: [u16; 12] = [
    0x0052u16, 0x0065, 0x0074, 0x0072, 0x0079, 0x002D, 0x0041, 0x0066, 0x0074, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_40FAB15D1594: [u16; 20] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0044, 0x0069,
    0x0073, 0x0070, 0x006F, 0x0073, 0x0069, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4203EF9D8752: [u16; 13] = [
    0x004Du16, 0x0061, 0x0078, 0x002D, 0x0046, 0x006F, 0x0072, 0x0077, 0x0061, 0x0072,
    0x0064, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_489D1155BA78: [u16; 13] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0054, 0x0079,
    0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_49A34BB080EB: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_4F60B70F4EE7: [u16; 11] = [
    0x0053u16, 0x0065, 0x0074, 0x002D, 0x0043, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_574E30923457: [u16; 14] = [
    0x0049u16, 0x0066, 0x002D, 0x004E, 0x006F, 0x006E, 0x0065, 0x002D, 0x004D, 0x0061,
    0x0074, 0x0063, 0x0068, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_586CEFC513BD: [u16; 5] = [0x0048u16, 0x006F, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_59CBB19656B9: [u16; 17] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x006F,
    0x0063, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5D118D2AB5E9: [u16; 9] = [0x0049u16, 0x0066, 0x002D, 0x004D, 0x0061, 0x0074, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_62152CAB4928: [u16; 17] = [
    0x0057u16, 0x0057, 0x0057, 0x002D, 0x0041, 0x0075, 0x0074, 0x0068, 0x0065, 0x006E,
    0x0074, 0x0069, 0x0063, 0x0061, 0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_6334819878A8: [u16; 8] = [0x0045u16, 0x0078, 0x0070, 0x0069, 0x0072, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_63454B76590C: [u16; 18] = [
    0x0054u16, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066, 0x0065, 0x0072, 0x002D, 0x0045,
    0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_6DE973DF96C9: [u16; 7] = [0x0053u16, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_780D0D645587: [u16; 5] = [0x0056u16, 0x0061, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_7E2338D55880: [u16; 19] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x002D, 0x0041, 0x0075, 0x0074, 0x0068,
    0x0065, 0x006E, 0x0074, 0x0069, 0x0063, 0x0061, 0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_81972FBC698A: [u16; 5] = [0x0045u16, 0x0054, 0x0061, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_8608CDBEF6F5: [u16; 14] = [
    0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x002D, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0072, 0x006F, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_867E17B8D0B9: [u16; 18] = [
    0x0049u16, 0x0066, 0x002D, 0x004D, 0x006F, 0x0064, 0x0069, 0x0066, 0x0069, 0x0065,
    0x0064, 0x002D, 0x0053, 0x0069, 0x006E, 0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_88A4A8D1971F: [u16; 17] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x002D, 0x0043, 0x006F, 0x006E, 0x006E,
    0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8BCA5D9551CA: [u16; 14] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0052, 0x0061,
    0x006E, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9043A8690EC7: [u16; 9] = [0x004Cu16, 0x006F, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_918E695B55FB: [u16; 16] = [
    0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x002D, 0x004C, 0x0061, 0x006E,
    0x0067, 0x0075, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_98EA7B6E3429: [u16; 13] = [
    0x004Du16, 0x0069, 0x006D, 0x0065, 0x002D, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069,
    0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9EA6E0B1F74C: [u16; 14] = [
    0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x002D, 0x0052, 0x0061, 0x006E,
    0x0067, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A3152422BF09: [u16; 11] = [
    0x0043u16, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_AA1B1EE2B33E: [u16; 16] = [
    0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x002D, 0x0045, 0x006E, 0x0063,
    0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_AA50E547CFBA: [u16; 5] = [0x0046u16, 0x0072, 0x006F, 0x006D, 0x0000];
pub static RUSTCONV_C2R_WSTR_B02354C654AE: [u16; 7] = [0x0050u16, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x0000];
pub static RUSTCONV_C2R_WSTR_B426F9D7A813: [u16; 7] = [0x0053u16, 0x0065, 0x0072, 0x0076, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_BC0B15CEBFAD: [u16; 6] = [0x0041u16, 0x006C, 0x006C, 0x006F, 0x0077, 0x0000];
pub static RUSTCONV_C2R_WSTR_C0F64B9D5D8F: [u16; 26] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0054, 0x0072,
    0x0061, 0x006E, 0x0073, 0x0066, 0x0065, 0x0072, 0x002D, 0x0045, 0x006E, 0x0063,
    0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C10D0437E766: [u16; 14] = [
    0x0041u16, 0x0075, 0x0074, 0x0068, 0x006F, 0x0072, 0x0069, 0x007A, 0x0061, 0x0074,
    0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C1A2C90E96C8: [u16; 7] = [0x0050u16, 0x0072, 0x0061, 0x0067, 0x006D, 0x0061, 0x0000];
pub static RUSTCONV_C2R_WSTR_C525ED6343E8: [u16; 7] = [0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_CC4C4EE7FF1D: [u16; 7] = [0x0043u16, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_CD8F2BED8977: [u16; 6] = [0x0052u16, 0x0061, 0x006E, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_CFD57A0388F8: [u16; 7] = [0x0045u16, 0x0078, 0x0070, 0x0065, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_D0AB4CA95EC4: [u16; 8] = [0x0057u16, 0x0061, 0x0072, 0x006E, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_D0CD3835A5E1: [u16; 14] = [
    0x004Cu16, 0x0061, 0x0073, 0x0074, 0x002D, 0x004D, 0x006F, 0x0064, 0x0069, 0x0066,
    0x0069, 0x0065, 0x0064, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D1E08384DEDF: [u16; 4] = [0x0041u16, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_D30AEB28D4A2: [u16; 17] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0045, 0x006E,
    0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_DA6AEA36B35E: [u16; 8] = [0x0055u16, 0x0070, 0x0067, 0x0072, 0x0061, 0x0064, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_E20F1094CD3D: [u16; 13] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0042, 0x0061,
    0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EC217D4B5501: [u16; 11] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0049, 0x0044,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_ED17B3000797: [u16; 15] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x0065,
    0x006E, 0x0067, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F319CF416FA4: [u16; 11] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x002D, 0x0041, 0x0067, 0x0065, 0x006E, 0x0074,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_F9EE10DE2756: [u16; 12] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004D, 0x0044,
    0x0035, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_FB1075AE841D: [u16; 4] = [0x0056u16, 0x0069, 0x0061, 0x0000];
pub static RUSTCONV_C2R_WSTR_FD21E61185D8: [u16; 22] = [
    0x0055u16, 0x006E, 0x006C, 0x0065, 0x0073, 0x0073, 0x002D, 0x004D, 0x006F, 0x0064,
    0x0069, 0x0066, 0x0069, 0x0065, 0x0064, 0x002D, 0x0053, 0x0069, 0x006E, 0x0063,
    0x0065, 0x0000,
];

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_7,
}

static mut basicAuthorizationCache: list = unsafe {
    list {
        next: &raw const basicAuthorizationCache as *mut list,
        prev: &raw const basicAuthorizationCache as *mut list,
    }
};

static mut authorizationCache: list = unsafe {
    list {
        next: &raw const authorizationCache as *mut list,
        prev: &raw const authorizationCache as *mut list,
    }
};

static mut critsect_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut authcache_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut critsect_debug.ProcessLocksList,
            Blink: &raw mut critsect_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut authcache_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const critsect_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut connection_pool_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut connection_pool_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut connection_pool_debug.ProcessLocksList,
            Blink: &raw mut connection_pool_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut connection_pool_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const connection_pool_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut connection_pool: list = unsafe {
    list {
        next: &raw const connection_pool as *mut list,
        prev: &raw const connection_pool as *mut list,
    }
};

static mut collector_running: BOOL = 0;

static mut gzip_stream_vtbl: data_stream_vtbl_t = unsafe {
    data_stream_vtbl_t {
        end_of_data: Some(
            gzip_end_of_data
                as unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t) -> BOOL,
        ),
        read: Some(
            gzip_read
                as unsafe extern "C" fn(
                    *mut data_stream_t,
                    *mut http_request_t,
                    *mut BYTE,
                    DWORD,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        drain_content: Some(
            gzip_drain_content
                as unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t, BOOL) -> DWORD,
        ),
        destroy: Some(gzip_destroy as unsafe extern "C" fn(*mut data_stream_t) -> ()),
    }
};

static mut HTTP_Base64Dec: [::core::ffi::c_schar; 128] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    62 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    63 as ::core::ffi::c_int as ::core::ffi::c_schar,
    52 as ::core::ffi::c_int as ::core::ffi::c_schar,
    53 as ::core::ffi::c_int as ::core::ffi::c_schar,
    54 as ::core::ffi::c_int as ::core::ffi::c_schar,
    55 as ::core::ffi::c_int as ::core::ffi::c_schar,
    56 as ::core::ffi::c_int as ::core::ffi::c_schar,
    57 as ::core::ffi::c_int as ::core::ffi::c_schar,
    58 as ::core::ffi::c_int as ::core::ffi::c_schar,
    59 as ::core::ffi::c_int as ::core::ffi::c_schar,
    60 as ::core::ffi::c_int as ::core::ffi::c_schar,
    61 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    0 as ::core::ffi::c_int as ::core::ffi::c_schar,
    1 as ::core::ffi::c_int as ::core::ffi::c_schar,
    2 as ::core::ffi::c_int as ::core::ffi::c_schar,
    3 as ::core::ffi::c_int as ::core::ffi::c_schar,
    4 as ::core::ffi::c_int as ::core::ffi::c_schar,
    5 as ::core::ffi::c_int as ::core::ffi::c_schar,
    6 as ::core::ffi::c_int as ::core::ffi::c_schar,
    7 as ::core::ffi::c_int as ::core::ffi::c_schar,
    8 as ::core::ffi::c_int as ::core::ffi::c_schar,
    9 as ::core::ffi::c_int as ::core::ffi::c_schar,
    10 as ::core::ffi::c_int as ::core::ffi::c_schar,
    11 as ::core::ffi::c_int as ::core::ffi::c_schar,
    12 as ::core::ffi::c_int as ::core::ffi::c_schar,
    13 as ::core::ffi::c_int as ::core::ffi::c_schar,
    14 as ::core::ffi::c_int as ::core::ffi::c_schar,
    15 as ::core::ffi::c_int as ::core::ffi::c_schar,
    16 as ::core::ffi::c_int as ::core::ffi::c_schar,
    17 as ::core::ffi::c_int as ::core::ffi::c_schar,
    18 as ::core::ffi::c_int as ::core::ffi::c_schar,
    19 as ::core::ffi::c_int as ::core::ffi::c_schar,
    20 as ::core::ffi::c_int as ::core::ffi::c_schar,
    21 as ::core::ffi::c_int as ::core::ffi::c_schar,
    22 as ::core::ffi::c_int as ::core::ffi::c_schar,
    23 as ::core::ffi::c_int as ::core::ffi::c_schar,
    24 as ::core::ffi::c_int as ::core::ffi::c_schar,
    25 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    26 as ::core::ffi::c_int as ::core::ffi::c_schar,
    27 as ::core::ffi::c_int as ::core::ffi::c_schar,
    28 as ::core::ffi::c_int as ::core::ffi::c_schar,
    29 as ::core::ffi::c_int as ::core::ffi::c_schar,
    30 as ::core::ffi::c_int as ::core::ffi::c_schar,
    31 as ::core::ffi::c_int as ::core::ffi::c_schar,
    32 as ::core::ffi::c_int as ::core::ffi::c_schar,
    33 as ::core::ffi::c_int as ::core::ffi::c_schar,
    34 as ::core::ffi::c_int as ::core::ffi::c_schar,
    35 as ::core::ffi::c_int as ::core::ffi::c_schar,
    36 as ::core::ffi::c_int as ::core::ffi::c_schar,
    37 as ::core::ffi::c_int as ::core::ffi::c_schar,
    38 as ::core::ffi::c_int as ::core::ffi::c_schar,
    39 as ::core::ffi::c_int as ::core::ffi::c_schar,
    40 as ::core::ffi::c_int as ::core::ffi::c_schar,
    41 as ::core::ffi::c_int as ::core::ffi::c_schar,
    42 as ::core::ffi::c_int as ::core::ffi::c_schar,
    43 as ::core::ffi::c_int as ::core::ffi::c_schar,
    44 as ::core::ffi::c_int as ::core::ffi::c_schar,
    45 as ::core::ffi::c_int as ::core::ffi::c_schar,
    46 as ::core::ffi::c_int as ::core::ffi::c_schar,
    47 as ::core::ffi::c_int as ::core::ffi::c_schar,
    48 as ::core::ffi::c_int as ::core::ffi::c_schar,
    49 as ::core::ffi::c_int as ::core::ffi::c_schar,
    50 as ::core::ffi::c_int as ::core::ffi::c_schar,
    51 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut netconn_stream_vtbl: data_stream_vtbl_t = unsafe {
    data_stream_vtbl_t {
        end_of_data: Some(
            netconn_end_of_data
                as unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t) -> BOOL,
        ),
        read: Some(
            netconn_read
                as unsafe extern "C" fn(
                    *mut data_stream_t,
                    *mut http_request_t,
                    *mut BYTE,
                    DWORD,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        drain_content: Some(
            netconn_drain_content
                as unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t, BOOL) -> DWORD,
        ),
        destroy: Some(netconn_destroy as unsafe extern "C" fn(*mut data_stream_t) -> ()),
    }
};

static mut chunked_stream_vtbl: data_stream_vtbl_t = unsafe {
    data_stream_vtbl_t {
        end_of_data: Some(
            chunked_end_of_data
                as unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t) -> BOOL,
        ),
        read: Some(
            chunked_read
                as unsafe extern "C" fn(
                    *mut data_stream_t,
                    *mut http_request_t,
                    *mut BYTE,
                    DWORD,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        drain_content: Some(
            chunked_drain_content
                as unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t, BOOL) -> DWORD,
        ),
        destroy: Some(chunked_destroy as unsafe extern "C" fn(*mut data_stream_t) -> ()),
    }
};

static mut HTTPREQVtbl: object_vtbl_t = unsafe {
    object_vtbl_t {
        Destroy: Some(HTTPREQ_Destroy as unsafe extern "C" fn(*mut object_header_t) -> ()),
        CloseConnection: Some(
            HTTPREQ_CloseConnection as unsafe extern "C" fn(*mut object_header_t) -> (),
        ),
        QueryOption: Some(
            HTTPREQ_QueryOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        SetOption: Some(
            HTTPREQ_SetOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> DWORD,
        ),
        SetFilePointer: Some(
            HTTPREQ_SetFilePointer
                as unsafe extern "C" fn(*mut object_header_t, LONG, DWORD) -> DWORD,
        ),
        ReadFile: Some(
            HTTPREQ_ReadFile
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    *mut ::core::ffi::c_void,
                    DWORD,
                    *mut DWORD,
                    DWORD,
                    DWORD_PTR,
                ) -> DWORD,
        ),
        WriteFile: Some(
            HTTPREQ_WriteFile
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    *const ::core::ffi::c_void,
                    DWORD,
                    *mut DWORD,
                ) -> DWORD,
        ),
        QueryDataAvailable: Some(
            HTTPREQ_QueryDataAvailable
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    *mut DWORD,
                    DWORD,
                    DWORD_PTR,
                ) -> DWORD,
        ),
        FindNextFileW: None,
        LockRequestFile: Some(
            HTTPREQ_LockRequestFile
                as unsafe extern "C" fn(*mut object_header_t, *mut *mut req_file_t) -> DWORD,
        ),
    }
};

static mut header_lookup: [LPCWSTR; 71] = unsafe {
    [
        RUSTCONV_C2R_WSTR_98EA7B6E3429.as_ptr(),
        RUSTCONV_C2R_WSTR_489D1155BA78.as_ptr(),
        RUSTCONV_C2R_WSTR_C0F64B9D5D8F.as_ptr(),
        RUSTCONV_C2R_WSTR_EC217D4B5501.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_ED17B3000797.as_ptr(),
        RUSTCONV_C2R_WSTR_2747CBD2ED1F.as_ptr(),
        RUSTCONV_C2R_WSTR_BC0B15CEBFAD.as_ptr(),
        RUSTCONV_C2R_WSTR_B02354C654AE.as_ptr(),
        RUSTCONV_C2R_WSTR_49A34BB080EB.as_ptr(),
        RUSTCONV_C2R_WSTR_6334819878A8.as_ptr(),
        RUSTCONV_C2R_WSTR_D0CD3835A5E1.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_2DC47240FD51.as_ptr(),
        RUSTCONV_C2R_WSTR_AA50E547CFBA.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_C1A2C90E96C8.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_6DE973DF96C9.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_A3152422BF09.as_ptr(),
        RUSTCONV_C2R_WSTR_C525ED6343E8.as_ptr(),
        RUSTCONV_C2R_WSTR_259F33EFB136.as_ptr(),
        RUSTCONV_C2R_WSTR_AA1B1EE2B33E.as_ptr(),
        RUSTCONV_C2R_WSTR_918E695B55FB.as_ptr(),
        RUSTCONV_C2R_WSTR_C10D0437E766.as_ptr(),
        RUSTCONV_C2R_WSTR_D30AEB28D4A2.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_867E17B8D0B9.as_ptr(),
        RUSTCONV_C2R_WSTR_9043A8690EC7.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_03C6DC099285.as_ptr(),
        RUSTCONV_C2R_WSTR_371AC81B5418.as_ptr(),
        RUSTCONV_C2R_WSTR_B426F9D7A813.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_F319CF416FA4.as_ptr(),
        RUSTCONV_C2R_WSTR_62152CAB4928.as_ptr(),
        RUSTCONV_C2R_WSTR_7E2338D55880.as_ptr(),
        RUSTCONV_C2R_WSTR_9EA6E0B1F74C.as_ptr(),
        RUSTCONV_C2R_WSTR_4F60B70F4EE7.as_ptr(),
        RUSTCONV_C2R_WSTR_CC4C4EE7FF1D.as_ptr(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        RUSTCONV_C2R_WSTR_40FAB15D1594.as_ptr(),
        RUSTCONV_C2R_WSTR_D1E08384DEDF.as_ptr(),
        RUSTCONV_C2R_WSTR_8608CDBEF6F5.as_ptr(),
        RUSTCONV_C2R_WSTR_E20F1094CD3D.as_ptr(),
        RUSTCONV_C2R_WSTR_59CBB19656B9.as_ptr(),
        RUSTCONV_C2R_WSTR_F9EE10DE2756.as_ptr(),
        RUSTCONV_C2R_WSTR_8BCA5D9551CA.as_ptr(),
        RUSTCONV_C2R_WSTR_81972FBC698A.as_ptr(),
        RUSTCONV_C2R_WSTR_586CEFC513BD.as_ptr(),
        RUSTCONV_C2R_WSTR_5D118D2AB5E9.as_ptr(),
        RUSTCONV_C2R_WSTR_574E30923457.as_ptr(),
        RUSTCONV_C2R_WSTR_2E731105F3B1.as_ptr(),
        RUSTCONV_C2R_WSTR_11114554B775.as_ptr(),
        RUSTCONV_C2R_WSTR_4203EF9D8752.as_ptr(),
        RUSTCONV_C2R_WSTR_322785C37DFA.as_ptr(),
        RUSTCONV_C2R_WSTR_CD8F2BED8977.as_ptr(),
        RUSTCONV_C2R_WSTR_63454B76590C.as_ptr(),
        RUSTCONV_C2R_WSTR_DA6AEA36B35E.as_ptr(),
        RUSTCONV_C2R_WSTR_780D0D645587.as_ptr(),
        RUSTCONV_C2R_WSTR_FB1075AE841D.as_ptr(),
        RUSTCONV_C2R_WSTR_D0AB4CA95EC4.as_ptr(),
        RUSTCONV_C2R_WSTR_CFD57A0388F8.as_ptr(),
        RUSTCONV_C2R_WSTR_88A4A8D1971F.as_ptr(),
        RUSTCONV_C2R_WSTR_FD21E61185D8.as_ptr(),
    ]
};

static mut HTTPSESSIONVtbl: object_vtbl_t = unsafe {
    object_vtbl_t {
        Destroy: Some(HTTPSESSION_Destroy as unsafe extern "C" fn(*mut object_header_t) -> ()),
        CloseConnection: None,
        QueryOption: Some(
            HTTPSESSION_QueryOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        SetOption: Some(
            HTTPSESSION_SetOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> DWORD,
        ),
        SetFilePointer: None,
        ReadFile: None,
        WriteFile: None,
        QueryDataAvailable: None,
        FindNextFileW: None,
        LockRequestFile: None,
    }
};

pub const HTTP_ADDHDR_FLAG_REQ: u32 = 0x02000000;

pub const COLLECT_TIME: u32 = 60000;


// HTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA (0x40000000) | HTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON (0x01000000)
pub const COALESCEFLAGS: u32 = 0x40000000 | 0x01000000;

#[repr(C)]
pub struct _basicAuthorizationData {
    pub entry: list,
    pub host: LPWSTR,
    pub realm: LPWSTR,
    pub authorization: LPSTR,
    pub authorizationLen: UINT,
}
pub type basicAuthorizationData = _basicAuthorizationData;

#[repr(C)]
pub struct _authorizationData {
    pub entry: list,
    pub host: LPWSTR,
    pub scheme: LPWSTR,
    pub domain: LPWSTR,
    pub domain_len: UINT,
    pub user: LPWSTR,
    pub user_len: UINT,
    pub password: LPWSTR,
    pub password_len: UINT,
}
pub type authorizationData = _authorizationData;

// static function prototypes (HTTP_GetResponseHeaders, HTTP_ProcessHeader, HTTP_InterpretHttpHeader,
// HTTP_InsertCustomHeader, HTTP_GetCustomHeaderIndex, HTTP_DeleteCustomHeader, HTTP_build_req,
// HTTP_HttpQueryInfoW, HTTP_DecodeBase64, drain_content) are not declarations emitted here.

pub const CHUNKED_STREAM_STATE_READING_CHUNK_SIZE: i32 = 0;
pub const CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_SIZE: i32 = 1;
pub const CHUNKED_STREAM_STATE_READING_CHUNK: i32 = 2;
pub const CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_DATA: i32 = 3;
pub const CHUNKED_STREAM_STATE_DISCARD_EOL_AT_END: i32 = 4;
pub const CHUNKED_STREAM_STATE_END_OF_STREAM: i32 = 5;
pub const CHUNKED_STREAM_STATE_ERROR: i32 = 6;

#[repr(C)]
pub struct chunked_stream_t {
    pub data_stream: data_stream_t,
    pub buf: [BYTE; (READ_BUFFER_SIZE) as _],
    pub buf_size: DWORD,
    pub buf_pos: DWORD,
    pub chunk_size: DWORD,
    pub state: i32,
}

#[repr(C)]
pub struct gzip_stream_t {
    pub stream: data_stream_t,
    pub parent_stream: *mut data_stream_t,
    pub zstream: z_stream,
    pub buf: [BYTE; (READ_BUFFER_SIZE) as _],
    pub buf_size: DWORD,
    pub buf_pos: DWORD,
    pub end_of_data: BOOL,
}

#[repr(C)]
pub struct read_file_task_t {
    pub hdr: task_header_t,
    pub buf: *mut core::ffi::c_void,
    pub size: DWORD,
    pub read_pos: DWORD,
    pub ret_read: *mut DWORD,
}

#[repr(C)]
pub struct send_request_task_t {
    pub hdr: task_header_t,
    pub headers: *mut WCHAR,
    pub headers_len: DWORD,
    pub optional: *mut core::ffi::c_void,
    pub optional_len: DWORD,
    pub content_len: DWORD,
    pub end_request: BOOL,
}

#[repr(C)]
pub struct end_request_task_t {
    pub hdr: task_header_t,
    pub flags: DWORD,
    pub context: DWORD,
}

static mut __RUSTCONV_NOP_UNUSED: u8 = 0;
#[no_mangle]
pub unsafe extern "C" fn server_addref(server: *mut server_t) {
    InterlockedIncrement(core::ptr::addr_of_mut!((*server).ref_) as *mut LONG);
}
#[no_mangle]
pub unsafe extern "C" fn server_release(mut server: *mut server_t) {
    if InterlockedDecrement(core::ptr::addr_of_mut!((*server).ref_) as *mut core::ffi::c_long)
        != 0
    {
        return;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));
    list_remove(core::ptr::addr_of_mut!((*server).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));
    if !(*server).cert_chain.is_null() {
        CertFreeCertificateChain((*server).cert_chain as PCCERT_CHAIN_CONTEXT);
    }
    free((*server).name as *mut core::ffi::c_void);
    free((*server).scheme_host_port as *mut core::ffi::c_void);
    free(server as *mut core::ffi::c_void);
}

unsafe extern "C" fn process_host_port(server: *mut server_t) -> BOOL {
    let mut default_port: BOOL;
    let mut name_len: size_t;
    let mut len: size_t;
    let mut buf: *mut WCHAR;
    name_len = lstrlenW((*server).name as LPCWSTR) as size_t;
    len = (name_len as usize).wrapping_add(10 as usize).wrapping_add(
        ARRAY_SIZE!(RUSTCONV_WSTR_DB80AA3EDF6F) as usize,
    ) as size_t;
    buf = malloc(len.wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
    if buf.is_null() {
        return (FALSE) as BOOL;
    }
    _snwprintf(
        buf,
        len,
        RUSTCONV_WSTR_C2F70A8873CB.as_ptr(),
        if (*server).is_https != 0 {
            RUSTCONV_WSTR_DB80AA3EDF6F.as_ptr()
        } else {
            RUSTCONV_WSTR_20103108DD5F.as_ptr()
        },
        (*server).name,
        (*server).port as ::core::ffi::c_int,
    );
    (*server).scheme_host_port = buf;
    (*server).host_port = (*server)
        .scheme_host_port
        .offset(7 as isize);
    if (*server).is_https != 0 {
        (*server).host_port = (*server).host_port.offset(1);
    }
    default_port = ((*server).port as ::core::ffi::c_int
        == (if (*server).is_https != 0 {
            (INTERNET_DEFAULT_HTTPS_PORT as i32)
        } else {
            (INTERNET_DEFAULT_HTTP_PORT as i32)
        })) as ::core::ffi::c_int as BOOL;
    (*server).canon_host_port = if default_port != 0 {
        (*server).name as *const WCHAR
    } else {
        (*server).host_port
    };
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn get_server(mut name: substr_t, mut port: INTERNET_PORT, mut is_https: BOOL, mut do_create: BOOL) -> *mut server_t {
    let mut iter: *mut server_t = core::ptr::null_mut::<server_t>();
    let mut server: *mut server_t = core::ptr::null_mut::<server_t>();

    EnterCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

    iter = (connection_pool.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(server_t, entry) as core::ffi::c_ulonglong
            as isize),
    ) as *mut server_t;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(connection_pool) {
        if (*iter).port as core::ffi::c_int == port as core::ffi::c_int
            && name.len == lstrlenW((*iter).name as LPCWSTR) as size_t
            && wcsnicmp((*iter).name, name.str_ as *const wchar_t, name.len) == 0
            && (*iter).is_https == is_https
        {
            server = iter;
            server_addref(server);
            break;
        } else {
            iter = ((*iter).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(server_t, entry) as core::ffi::c_ulonglong
                    as isize),
            ) as *mut server_t;
        }
    }

    if server.is_null() && do_create != 0 {
        server = calloc(
            (1 as size_t) as _,
            (core::mem::size_of::<server_t>() as size_t) as _,
        ) as *mut server_t;
        if !server.is_null() {
            (*server).ref_ = 2 as LONG; /* list reference and return */
            (*server).port = port;
            (*server).is_https = is_https;
            list_init(core::ptr::addr_of_mut!((*server).conn_pool));
            (*server).name = strndupW(name.str_, name.len as UINT);
            if !(*server).name.is_null() && process_host_port(server) != 0 {
                list_add_head(
                    core::ptr::addr_of_mut!(connection_pool),
                    core::ptr::addr_of_mut!((*server).entry),
                );
            } else {
                free(server as *mut core::ffi::c_void);
                server = core::ptr::null_mut::<server_t>();
            }
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

    return server;
}
#[no_mangle]
pub unsafe extern "C" fn collect_connections(mut collect_type: collect_type_t) -> BOOL {
    let mut netconn: *mut netconn_t = ::core::ptr::null_mut::<netconn_t>();
    let mut netconn_safe: *mut netconn_t = ::core::ptr::null_mut::<netconn_t>();
    let mut server: *mut server_t = ::core::ptr::null_mut::<server_t>();
    let mut server_safe: *mut server_t = ::core::ptr::null_mut::<server_t>();
    let mut remaining: BOOL = (FALSE as i32);
    let mut now: DWORD64 = 0;
    now = GetTickCount64() as DWORD64;
    server = (connection_pool.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(server_t, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut server_t;
    server_safe = ((*server).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(server_t, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut server_t;
    while &raw mut (*server).entry != &raw mut connection_pool {
        netconn = ((*server).conn_pool.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(netconn_t, pool_entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut netconn_t;
        netconn_safe = ((*netconn).pool_entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(netconn_t, pool_entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut netconn_t;
        while &raw mut (*netconn).pool_entry != &raw mut (*server).conn_pool {
            if collect_type as ::core::ffi::c_uint
                > COLLECT_TIMEOUT as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*netconn).keep_until < now
            {
                WINE_TRACE!("freeing %p\n", netconn);
                list_remove(&raw mut (*netconn).pool_entry);
                free_netconn(netconn);
            } else {
                remaining = TRUE as BOOL;
            }
            netconn = netconn_safe;
            netconn_safe = ((*netconn).pool_entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(netconn_t, pool_entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut netconn_t;
        }
        if collect_type as ::core::ffi::c_uint
            == COLLECT_CLEANUP as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            list_remove(&raw mut (*server).entry);
            list_init(&raw mut (*server).entry);
            server_release(server);
        }
        server = server_safe;
        server_safe = ((*server).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(server_t, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut server_t;
    }
    return remaining;
}
unsafe extern "system" fn collect_connections_proc(arg: *mut ::core::ffi::c_void) -> DWORD {
    let mut remaining_conns: BOOL;

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_63DAEF4CCCD5.as_ptr());
    loop {
        /* FIXME: Use more sophisticated method */
        Sleep(5000 as DWORD);

        EnterCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

        remaining_conns = collect_connections(COLLECT_TIMEOUT);
        if !(remaining_conns != 0) {
            collector_running = (FALSE as i32);
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

        if !(remaining_conns != 0) {
            break;
        }
    }

    FreeLibraryAndExitThread(WININET_hModule, 0 as DWORD);
}

unsafe extern "C" fn HTTP_GetHeader(req: *mut http_request_t, head: LPCWSTR) -> LPHTTPHEADERW {
    let mut HeaderIndex: core::ffi::c_int = 0;
    HeaderIndex = HTTP_GetCustomHeaderIndex(req, head, 0, (TRUE) as BOOL);
    if HeaderIndex == -1 {
        return core::ptr::null_mut();
    } else {
        return (*req).custHeaders.offset(HeaderIndex as isize);
    }
}

unsafe extern "C" fn get_host_header(req: *mut http_request_t) -> *mut WCHAR {
    let mut header: *mut HTTPHEADERW;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    EnterCriticalSection(core::ptr::addr_of_mut!((*req).headers_section));
    header = HTTP_GetHeader(req, RUSTCONV_WSTR_586CEFC513BD.as_ptr() as LPCWSTR) as *mut HTTPHEADERW;
    if !header.is_null() {
        ret = wcsdup((*header).lpszValue as *const u16) as *mut WCHAR;
    } else {
        ret = wcsdup((*(*req).server).canon_host_port as *const u16) as *mut WCHAR;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*req).headers_section));
    return ret;
}

unsafe extern "C" fn destroy_data_stream(stream: *mut data_stream_t) {
    (((*(*stream).vtbl).destroy).unwrap_unchecked())(stream);
}

unsafe extern "C" fn reset_data_stream(req: *mut http_request_t) {
    destroy_data_stream((*req).data_stream);
    (*req).data_stream = &raw mut (*req).netconn_stream.data_stream;
    (*req).netconn_stream.content_read = 0;
    (*req).read_size = (*req).netconn_stream.content_read as DWORD;
    (*req).read_pos = (*req).read_size;
    (*req).content_pos = 0;
    (*req).read_gzip = (FALSE as i32);
}

unsafe extern "C" fn remove_header(request: *mut http_request_t, str: *const WCHAR, from_request: BOOL) {
    let mut index: i32 = 0;
    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    index = HTTP_GetCustomHeaderIndex(request, str, 0, from_request);
    if index != -1 {
        HTTP_DeleteCustomHeader(request, index as DWORD);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
}

unsafe extern "C" fn gzip_end_of_data(stream: *mut data_stream_t, req: *mut http_request_t) -> BOOL {
    let gzip_stream: *mut gzip_stream_t = stream as *mut gzip_stream_t;
    return ((*gzip_stream).end_of_data != 0
        || ((*gzip_stream).buf_size == 0
            && (*(*(*gzip_stream).parent_stream).vtbl)
                .end_of_data
                .unwrap_unchecked()(
                (*gzip_stream).parent_stream, req
            ) != 0)) as BOOL;
}

unsafe extern "C" fn gzip_read(stream: *mut data_stream_t, req: *mut http_request_t, buf: *mut BYTE, mut size: DWORD, read: *mut DWORD, mut allow_blocking: BOOL) -> DWORD {
    let gzip_stream: *mut gzip_stream_t = stream as *mut gzip_stream_t;
    let zstream: *mut z_stream = core::ptr::addr_of_mut!((*gzip_stream).zstream);
    let mut current_read: DWORD = 0;
    let mut ret_read: DWORD = 0;
    let mut zres: i32 = 0;
    let mut res: DWORD = ERROR_SUCCESS;
    TRACE!("(%ld %x)\n", size, allow_blocking);
    while size != 0 && (*gzip_stream).end_of_data == 0 {
        if (*gzip_stream).buf_size == 0 {
            if (*gzip_stream).buf_pos != 0 {
                if (*gzip_stream).buf_size != 0 {
                    memmove(
                        core::ptr::addr_of_mut!((*gzip_stream).buf) as *mut BYTE as *mut core::ffi::c_void,
                        (core::ptr::addr_of_mut!((*gzip_stream).buf) as *mut BYTE).add((*gzip_stream).buf_pos as usize) as *const core::ffi::c_void,
                        (*gzip_stream).buf_size as usize,
                    );
                }
                (*gzip_stream).buf_pos = 0;
            }
            res = (*(*(*gzip_stream).parent_stream).vtbl)
                .read
                .unwrap_unchecked()(
                (*gzip_stream).parent_stream,
                req,
                (core::ptr::addr_of_mut!((*gzip_stream).buf) as *mut BYTE).add((*gzip_stream).buf_size as usize),
                (core::mem::size_of::<[BYTE; 8192]>()).wrapping_sub((*gzip_stream).buf_size as usize) as DWORD,
                core::ptr::addr_of_mut!(current_read),
                allow_blocking,
            );
            if res != ERROR_SUCCESS {
                break;
            }
            (*gzip_stream).buf_size = (*gzip_stream).buf_size.wrapping_add(current_read);
            if current_read == 0 {
                WARN!("unexpected end of data\n");
                (*gzip_stream).end_of_data = (TRUE as i32);
                break;
            }
        }
        (*zstream).next_in = (core::ptr::addr_of_mut!((*gzip_stream).buf) as *mut BYTE).add((*gzip_stream).buf_pos as usize);
        (*zstream).avail_in = (*gzip_stream).buf_size as uInt;
        (*zstream).next_out = buf.add(ret_read as usize) as *mut Bytef;
        (*zstream).avail_out = size as uInt;
        zres = inflate(core::ptr::addr_of_mut!((*gzip_stream).zstream), 0);
        current_read = size.wrapping_sub((*zstream).avail_out as DWORD);
        size = size.wrapping_sub(current_read);
        ret_read = ret_read.wrapping_add(current_read);
        (*gzip_stream).buf_size = ((*gzip_stream).buf_size as i64
            - (*zstream).next_in.offset_from(
                (core::ptr::addr_of_mut!((*gzip_stream).buf) as *mut BYTE).add((*gzip_stream).buf_pos as usize),
            ) as i64) as DWORD;
        (*gzip_stream).buf_pos = (*zstream)
            .next_in
            .offset_from(core::ptr::addr_of_mut!((*gzip_stream).buf) as *mut BYTE) as i64 as DWORD;
        if zres == (Z_STREAM_END as i32) {
            TRACE!("end of data\n");
            (*gzip_stream).end_of_data = (TRUE as i32);
            inflateEnd(zstream as z_streamp);
        } else if zres != (Z_OK as i32) {
            WARN!("inflate failed %d: %s\n", zres, debugstr_a((*zstream).msg));
            if ret_read == 0 {
                res = ERROR_INTERNET_DECODING_FAILED;
            }
            break;
        }
        if ret_read != 0 {
            allow_blocking = (FALSE as i32);
        }
    }
    TRACE!("read %lu bytes\n", ret_read);
    if ret_read != 0 {
        res = ERROR_SUCCESS;
    }
    *read = ret_read;
    return res;
}

unsafe extern "C" fn gzip_drain_content(
    stream: *mut data_stream_t,
    req: *mut http_request_t,
    allow_blocking: BOOL,
) -> DWORD {
    let gzip_stream: *mut gzip_stream_t = stream as *mut gzip_stream_t;
    return ((*(*(*gzip_stream).parent_stream).vtbl).drain_content)
        .unwrap_unchecked()(
        (*gzip_stream).parent_stream, req, allow_blocking
    );
}

unsafe extern "C" fn gzip_destroy(stream: *mut data_stream_t) {
    let gzip_stream: *mut gzip_stream_t = stream as *mut gzip_stream_t;

    destroy_data_stream((*gzip_stream).parent_stream);

    if (*gzip_stream).end_of_data == 0 {
        inflateEnd(&raw mut (*gzip_stream).zstream);
    }
    free(gzip_stream as *mut core::ffi::c_void);
}

unsafe extern "C" fn wininet_zalloc(opaque: voidpf, items: uInt, size: uInt) -> voidpf {
    return malloc(items.wrapping_mul(size) as usize) as voidpf;
}

unsafe extern "C" fn wininet_zfree(opaque: voidpf, address: voidpf) {
    let _ = opaque;
    free(address as *mut core::ffi::c_void);
}

unsafe extern "C" fn init_gzip_stream(mut req: *mut http_request_t, mut is_gzip: BOOL) -> DWORD {
    let mut gzip_stream: *mut gzip_stream_t = core::ptr::null_mut::<gzip_stream_t>();
    let mut zres: core::ffi::c_int = 0;

    gzip_stream = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<gzip_stream_t>() as size_t) as _,
    ) as *mut gzip_stream_t;
    if gzip_stream.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    (*gzip_stream).stream.vtbl = (&raw const gzip_stream_vtbl).cast();
    (*gzip_stream).zstream.zalloc =
        Some(wininet_zalloc as unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf) as alloc_func;
    (*gzip_stream).zstream.zfree =
        Some(wininet_zfree as unsafe extern "C" fn(voidpf, voidpf) -> ()) as free_func;

    zres = inflateInit2(
        &raw mut (*gzip_stream).zstream,
        if is_gzip != 0 {
            0x1f
        } else {
            -(15)
        },
    );
    if zres != (Z_OK as _) {
        ERR!("inflateInit failed: %d\n", zres);
        free(gzip_stream as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY;
    }

    remove_header(req, RUSTCONV_WSTR_ED17B3000797.as_ptr(), (FALSE) as BOOL);

    if (*req).read_size != 0 {
        memcpy(
            &raw mut (*gzip_stream).buf as *mut BYTE as *mut core::ffi::c_void,
            (&raw mut (*req).read_buf as *mut BYTE).offset((*req).read_pos as isize)
                as *const core::ffi::c_void,
            (*req).read_size as size_t,
        );
        (*gzip_stream).buf_size = (*req).read_size;
        (*req).read_size = 0;
        (*req).read_pos = (*req).read_size;
    }

    (*req).read_gzip = (TRUE as i32);
    (*gzip_stream).parent_stream = (*req).data_stream;
    (*req).data_stream = &raw mut (*gzip_stream).stream;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn HTTP_FreeTokens(token_array: *mut LPWSTR) {
    let mut i: ::core::ffi::c_int = 0;
    while !(*token_array.offset(i as isize)).is_null() {
        free(*token_array.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(token_array as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn HTTP_FixURL(request: *mut http_request_t) {
    /* If we don't have a path we set it to root */
    if (*request).path.is_null() {
        (*request).path = wcsdup(RUSTCONV_WSTR_BCE941D196C2.as_ptr()) as LPWSTR;
    } else {
        /* remove \r and \n*/
        let mut nLen: c_int = lstrlenW((*request).path as LPCWSTR);
        while nLen > 0
            && (*(*request).path.offset((nLen - 1) as isize) == '\r' as WCHAR
                || *(*request).path.offset((nLen - 1) as isize) == '\n' as WCHAR)
        {
            nLen -= 1;
            *(*request).path.offset(nLen as isize) = '\0' as WCHAR;
        }
        /* Replace '\' with '/' */
        while nLen > 0 {
            nLen -= 1;
            if *(*request).path.offset(nLen as isize) == '\\' as WCHAR {
                *(*request).path.offset(nLen as isize) = '/' as WCHAR;
            }
        }
    }

    if CSTR_EQUAL
        != (CompareStringW(
            LOCALE_INVARIANT,
            NORM_IGNORECASE,
            (*request).path as LPCWSTR,
            lstrlenW((*request).path as LPCWSTR),
            RUSTCONV_WSTR_31DA8B28DF2D.as_ptr(),
            lstrlenW(RUSTCONV_WSTR_31DA8B28DF2D.as_ptr()),
        )) as u32
        && *(*request).path.offset(0 as isize) != '/' as WCHAR
    {
        /* not an absolute path ?? --> fix it !! */
        let fixurl: *mut WCHAR = malloc(
            (wcslen((*request).path as *const wchar_t) as usize
                + 2)
                * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        *fixurl = '/' as WCHAR;
        lstrcpyW(
            fixurl.offset(1 as isize),
            (*request).path as LPCWSTR,
        );
        free((*request).path as *mut core::ffi::c_void);
        (*request).path = fixurl as LPWSTR;
    }
}

unsafe extern "C" fn build_request_header(
    request: *mut http_request_t,
    verb: *const WCHAR,
    path: *const WCHAR,
    version: *const WCHAR,
    use_cr: BOOL,
) -> *mut WCHAR {
    let mut requestString: LPWSTR;
    let mut len: DWORD;
    let mut n: DWORD;
    let mut req: *mut LPCWSTR;
    let mut i: UINT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));

    /* allocate space for an array of all the string pointers to be added */
    len = (*request).nCustHeaders.wrapping_mul(5).wrapping_add(10);
    req = malloc((len as usize).wrapping_mul(core::mem::size_of::<*const WCHAR>())) as *mut LPCWSTR;
    if req.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
        return core::ptr::null_mut();
    }

    /* add the verb, path and HTTP version string */
    n = 0;
    let fresh44 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh44 as isize) = verb as LPCWSTR;
    let fresh46 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh46 as isize) = RUSTCONV_WSTR_8D71B3FAAB82.as_ptr();
    let fresh48 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh48 as isize) = path as LPCWSTR;
    let fresh50 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh50 as isize) = RUSTCONV_WSTR_8D71B3FAAB82.as_ptr();
    let fresh52 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh52 as isize) = version as LPCWSTR;
    if use_cr != 0 {
        let fresh54 = n;
        n = n.wrapping_add(1);
        *req.offset(fresh54 as isize) = RUSTCONV_WSTR_43C66C260828.as_ptr();
    }
    let fresh56 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh56 as isize) = RUSTCONV_WSTR_075DE2B906DB.as_ptr();

    /* Append custom request headers */
    i = 0;
    while (i as DWORD) < (*request).nCustHeaders {
        if ((*(*request).custHeaders.offset(i as isize)).wFlags as ::core::ffi::c_int & (HDR_ISREQUEST as i32)) != 0 {
            let fresh58 = n;
            n = n.wrapping_add(1);
            *req.offset(fresh58 as isize) = (*(*request).custHeaders.offset(i as isize)).lpszField as LPCWSTR;
            let fresh60 = n;
            n = n.wrapping_add(1);
            *req.offset(fresh60 as isize) = RUSTCONV_WSTR_997B10FEC0D2.as_ptr();
            let fresh62 = n;
            n = n.wrapping_add(1);
            *req.offset(fresh62 as isize) = (*(*request).custHeaders.offset(i as isize)).lpszValue as LPCWSTR;
            if use_cr != 0 {
                let fresh64 = n;
                n = n.wrapping_add(1);
                *req.offset(fresh64 as isize) = RUSTCONV_WSTR_43C66C260828.as_ptr();
            }
            let fresh66 = n;
            n = n.wrapping_add(1);
            *req.offset(fresh66 as isize) = RUSTCONV_WSTR_075DE2B906DB.as_ptr();

            TRACE!(
                "Adding custom header %s (%s)\n",
                debugstr_w((*(*request).custHeaders.offset(i as isize)).lpszField as *const WCHAR),
                debugstr_w((*(*request).custHeaders.offset(i as isize)).lpszValue as *const WCHAR)
            );
        }
        i = i.wrapping_add(1);
    }
    if use_cr != 0 {
        let fresh68 = n;
        n = n.wrapping_add(1);
        *req.offset(fresh68 as isize) = RUSTCONV_WSTR_43C66C260828.as_ptr();
    }
    let fresh70 = n;
    n = n.wrapping_add(1);
    *req.offset(fresh70 as isize) = RUSTCONV_WSTR_075DE2B906DB.as_ptr();
    *req.offset(n as isize) = core::ptr::null();

    requestString = HTTP_build_req(req, 4);
    free(req as *mut core::ffi::c_void);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    return requestString as *mut WCHAR;
}

unsafe extern "C" fn build_response_header(request: *mut http_request_t, use_cr: BOOL) -> *mut WCHAR {
    let mut req: *mut *const WCHAR = core::ptr::null_mut();
    let mut ret: *mut WCHAR;
    let mut buf: [WCHAR; 14] = [0; 14];
    let mut i: DWORD;
    let mut n: DWORD = 0;

    EnterCriticalSection(&raw mut (*request).headers_section);

    req = malloc(
        ((*request).nCustHeaders.wrapping_mul(5).wrapping_add(8) as usize)
            .wrapping_mul(core::mem::size_of::<*const WCHAR>()),
    ) as *mut *const WCHAR;
    if req.is_null() {
        LeaveCriticalSection(&raw mut (*request).headers_section);
        return core::ptr::null_mut();
    }

    if (*request).status_code != 0 {
        *req.add(n as usize) = (*request).version as *const WCHAR;
        n = n.wrapping_add(1);
        _snwprintf(
            buf.as_mut_ptr(),
            ARRAY_SIZE!(buf) as usize,
            RUSTCONV_WSTR_C28D1B9A5150.as_ptr(),
            (*request).status_code,
        );
        *req.add(n as usize) = buf.as_mut_ptr() as *const WCHAR;
        n = n.wrapping_add(1);
        *req.add(n as usize) = (*request).statusText as *const WCHAR;
        n = n.wrapping_add(1);
        if use_cr != 0 {
            *req.add(n as usize) = RUSTCONV_WSTR_43C66C260828.as_ptr();
            n = n.wrapping_add(1);
        }
        *req.add(n as usize) = RUSTCONV_WSTR_075DE2B906DB.as_ptr();
        n = n.wrapping_add(1);
    }

    i = 0;
    while i < (*request).nCustHeaders {
        if ((*(*request).custHeaders.offset(i as isize)).wFlags & (HDR_ISREQUEST as u16)) == 0
            && wcscmp(
                (*(*request).custHeaders.offset(i as isize)).lpszField as *const WCHAR,
                RUSTCONV_WSTR_6DE973DF96C9.as_ptr(),
            ) != 0
        {
            *req.add(n as usize) = (*(*request).custHeaders.offset(i as isize)).lpszField as *const WCHAR;
            n = n.wrapping_add(1);
            *req.add(n as usize) = RUSTCONV_WSTR_997B10FEC0D2.as_ptr();
            n = n.wrapping_add(1);
            *req.add(n as usize) = (*(*request).custHeaders.offset(i as isize)).lpszValue as *const WCHAR;
            n = n.wrapping_add(1);
            if use_cr != 0 {
                *req.add(n as usize) = RUSTCONV_WSTR_43C66C260828.as_ptr();
                n = n.wrapping_add(1);
            }
            *req.add(n as usize) = RUSTCONV_WSTR_075DE2B906DB.as_ptr();
            n = n.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if use_cr != 0 {
        *req.add(n as usize) = RUSTCONV_WSTR_43C66C260828.as_ptr();
        n = n.wrapping_add(1);
    }
    *req.add(n as usize) = RUSTCONV_WSTR_075DE2B906DB.as_ptr();
    n = n.wrapping_add(1);
    *req.add(n as usize) = core::ptr::null();

    ret = HTTP_build_req(req, 0) as *mut WCHAR;
    free(req as *mut core::ffi::c_void);
    LeaveCriticalSection(&raw mut (*request).headers_section);
    return ret;
}

unsafe extern "C" fn HTTP_ProcessCookies(request: *mut http_request_t) {
    let mut HeaderIndex: ::core::ffi::c_int;
    let mut numCookies: ::core::ffi::c_int = 0;
    let mut setCookieHeader: LPHTTPHEADERW = ::core::ptr::null_mut::<HTTPHEADERW>();

    if ((*request).hdr.dwFlags & INTERNET_FLAG_NO_COOKIES) != 0 {
        return;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));

    loop {
        let fresh = numCookies;
        numCookies = numCookies + 1;
        HeaderIndex = HTTP_GetCustomHeaderIndex(
            request,
            RUSTCONV_WSTR_4F60B70F4EE7.as_ptr(),
            fresh,
            (FALSE) as BOOL,
        ) as ::core::ffi::c_int;
        if !(HeaderIndex != -1) {
            break;
        }

        let mut data: *const WCHAR = ::core::ptr::null::<WCHAR>();
        let mut name: substr_t = substr_t {
            str_: ::core::ptr::null::<WCHAR>(),
            len: 0,
        };

        setCookieHeader = (*request).custHeaders.offset(HeaderIndex as isize) as *mut HTTPHEADERW
            as LPHTTPHEADERW;

        if (*setCookieHeader).lpszValue.is_null() {
            continue;
        }

        data = wcschr((*setCookieHeader).lpszValue, '=' as WCHAR) as *const WCHAR;
        if data.is_null() {
            continue;
        }

        name = substr(
            (*setCookieHeader).lpszValue as *const WCHAR,
            data.offset_from((*setCookieHeader).lpszValue as *const WCHAR) as size_t,
        );
        data = data.offset(1);
        set_cookie(
            substrz((*(*request).server).name),
            substrz((*request).path as *const WCHAR),
            name,
            substrz(data),
            INTERNET_COOKIE_HTTPONLY,
        );
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
}

unsafe extern "C" fn strip_spaces(start: LPWSTR) {
    let mut str: LPWSTR = start;
    let mut end: LPWSTR = core::ptr::null_mut();

    while *str == ' ' as WCHAR {
        str = str.add(1);
    }

    if str != start {
        memmove(
            start as *mut core::ffi::c_void,
            str as *const core::ffi::c_void,
            core::mem::size_of::<WCHAR>()
                * ((lstrlenW(str as LPCWSTR) + 1) as usize),
        );
    }

    end = start.offset(
        (lstrlenW(start as LPCWSTR) - 1) as isize,
    );
    while end >= start && *end == ' ' as WCHAR {
        *end = '\0' as WCHAR;
        end = end.offset(-1);
    }
}

unsafe extern "C" fn is_basic_auth_value(pszAuthValue: LPCWSTR, pszRealm: *mut LPWSTR) -> BOOL {
    static szBasic: [u16; 5] = [0x0042u16, 0x0061, 0x0073, 0x0069, 0x0063]; /* Note: not nul-terminated */
    static szRealm: [u16; 5] = [0x0072u16, 0x0065, 0x0061, 0x006C, 0x006D]; /* Note: not nul-terminated */
    let mut is_basic: BOOL;
    is_basic = (wcsnicmp(pszAuthValue, szBasic.as_ptr(), ARRAY_SIZE!(szBasic) as usize) == 0
        && ((*pszAuthValue.add(ARRAY_SIZE!(szBasic) as usize) == ' ' as u16)
            || *pszAuthValue.add(ARRAY_SIZE!(szBasic) as usize) == 0)) as BOOL;
    if is_basic != 0 && !pszRealm.is_null() {
        let mut token: LPCWSTR;
        let mut ptr: LPCWSTR = pszAuthValue.add(ARRAY_SIZE!(szBasic) as usize);
        let mut realm: LPCWSTR;
        ptr = ptr.add(1);
        *pszRealm = core::ptr::null_mut();
        token = wcschr(ptr, '=' as u16) as LPCWSTR;
        if token.is_null() {
            return (TRUE) as BOOL;
        }
        realm = ptr;
        while *realm == ' ' as u16 {
            realm = realm.add(1);
        }
        if wcsnicmp(realm, szRealm.as_ptr(), ARRAY_SIZE!(szRealm) as usize) == 0
            && (*realm.add(ARRAY_SIZE!(szRealm) as usize) == ' ' as u16
                || *realm.add(ARRAY_SIZE!(szRealm) as usize) == '=' as u16)
        {
            token = token.add(1);
            while *token == ' ' as u16 {
                token = token.add(1);
            }
            if *token == '\0' as u16 {
                return (TRUE) as BOOL;
            }
            *pszRealm = wcsdup(token) as LPWSTR;
            strip_spaces(*pszRealm);
        }
    }

    return is_basic;
}

unsafe extern "C" fn destroy_authinfo(authinfo: *mut HttpAuthInfo) {
    if authinfo.is_null() {
        return;
    }

    if SecIsValidHandle!(core::ptr::addr_of_mut!((*authinfo).ctx)) != 0 {
        DeleteSecurityContext(core::ptr::addr_of_mut!((*authinfo).ctx));
    }
    if SecIsValidHandle!(core::ptr::addr_of_mut!((*authinfo).cred)) != 0 {
        FreeCredentialsHandle(core::ptr::addr_of_mut!((*authinfo).cred));
    }

    free((*authinfo).auth_data);
    free((*authinfo).scheme as *mut core::ffi::c_void);
    free(authinfo as *mut core::ffi::c_void);
}

unsafe extern "C" fn retrieve_cached_basic_authorization(
    req: *mut http_request_t,
    host: *const WCHAR,
    realm: *const WCHAR,
    auth_data: *mut *mut i8,
) -> UINT {
    let mut ad: *mut basicAuthorizationData = core::ptr::null_mut();
    let mut rc: UINT = 0;

    TRACE!("Looking for authorization for %s:%s\n", debugstr_w(host), debugstr_w(realm));

    EnterCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
    ad = ((*core::ptr::addr_of_mut!(basicAuthorizationCache)).next as *mut u8)
        .sub(core::mem::offset_of!(basicAuthorizationData, entry)) as *mut basicAuthorizationData;
    while core::ptr::addr_of_mut!((*ad).entry) != core::ptr::addr_of_mut!(basicAuthorizationCache) {
        if wcsicmp(host, (*ad).host) == 0
            && (realm.is_null() || wcscmp(realm, (*ad).realm) == 0)
        {
            let mut colon: *mut i8 = core::ptr::null_mut::<i8>();
            let mut length: DWORD = 0;

            TRACE!("Authorization found in cache\n");

            *auth_data = malloc((*ad).authorizationLen as usize) as *mut i8;
            memcpy(
                *auth_data as *mut core::ffi::c_void,
                (*ad).authorization as *const core::ffi::c_void,
                (*ad).authorizationLen as usize,
            );
            rc = (*ad).authorizationLen;

            /* update session username and password to reflect current credentials */
            colon = strchr((*ad).authorization as *const i8, ':' as i32);
            length = colon.offset_from((*ad).authorization) as i64 as DWORD;

            free((*(*req).session).userName as *mut core::ffi::c_void);
            free((*(*req).session).password as *mut core::ffi::c_void);

            (*(*req).session).userName = strndupAtoW(
                (*ad).authorization as *const i8,
                length as i32,
                core::ptr::addr_of_mut!(length),
            ) as LPWSTR;
            length += 1;
            (*(*req).session).password = strndupAtoW(
                (*ad).authorization.offset(length as isize) as *mut CHAR,
                ((*ad).authorizationLen as DWORD).wrapping_sub(length) as i32,
                core::ptr::addr_of_mut!(length),
            ) as LPWSTR;
            break;
        } else {
            ad = ((*ad).entry.next as *mut u8)
                .sub(core::mem::offset_of!(basicAuthorizationData, entry))
                as *mut basicAuthorizationData;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
    return rc;
}

unsafe extern "C" fn cache_basic_authorization(
    mut host: LPWSTR,
    mut realm: LPWSTR,
    mut auth_data: LPSTR,
    mut auth_data_len: UINT,
) {
    let mut cursor: *mut list = core::ptr::null_mut::<list>();
    let mut ad: *mut basicAuthorizationData = core::ptr::null_mut::<basicAuthorizationData>();
    WINE_TRACE!("caching authorization for %s:%s = %s\n", debugstr_w(host as *const WCHAR), debugstr_w(realm as *const WCHAR), debugstr_an( auth_data as *const ::core::ffi::c_char, auth_data_len as ::core::ffi::c_int, ));
    EnterCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
    cursor = (*core::ptr::addr_of_mut!(basicAuthorizationCache)).next;
    while cursor != core::ptr::addr_of_mut!(basicAuthorizationCache) {
        let mut check: *mut basicAuthorizationData = (cursor as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(basicAuthorizationData, entry) as isize),
        ) as *mut basicAuthorizationData;
        if wcsicmp(host as *const wchar_t, (*check).host as *const wchar_t) == 0
            && wcscmp(realm as *const wchar_t, (*check).realm as *const wchar_t) == 0
        {
            ad = check;
            break;
        } else {
            cursor = (*cursor).next;
        }
    }
    if !ad.is_null() {
        WINE_TRACE!("Found match in cache, replacing\n");
        free((*ad).authorization as *mut ::core::ffi::c_void);
        (*ad).authorization = malloc(auth_data_len as size_t) as LPSTR;
        memcpy(
            (*ad).authorization as *mut ::core::ffi::c_void,
            auth_data as *const ::core::ffi::c_void,
            auth_data_len as size_t,
        );
        (*ad).authorizationLen = auth_data_len;
    } else {
        ad = malloc(core::mem::size_of::<basicAuthorizationData>() as size_t)
            as *mut basicAuthorizationData;
        (*ad).host = wcsdup(host as *const wchar_t) as LPWSTR;
        (*ad).realm = wcsdup(realm as *const wchar_t) as LPWSTR;
        (*ad).authorization = malloc(auth_data_len as size_t) as LPSTR;
        memcpy(
            (*ad).authorization as *mut ::core::ffi::c_void,
            auth_data as *const ::core::ffi::c_void,
            auth_data_len as size_t,
        );
        (*ad).authorizationLen = auth_data_len;
        list_add_head(
            core::ptr::addr_of_mut!(basicAuthorizationCache),
            core::ptr::addr_of_mut!((*ad).entry),
        );
        WINE_TRACE!("authorization cached\n");
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
}

unsafe extern "C" fn retrieve_cached_authorization(
    mut host: LPWSTR,
    mut scheme: LPWSTR,
    mut nt_auth_identity: *mut SEC_WINNT_AUTH_IDENTITY_W,
) -> BOOL {
    let mut ad: *mut authorizationData = core::ptr::null_mut();

    EnterCriticalSection(&raw mut authcache_cs);
    ad = (authorizationCache.next as *mut u8).offset(
        -(core::mem::offset_of!(authorizationData, entry) as isize),
    ) as *mut authorizationData;
    while &raw mut (*ad).entry != &raw mut authorizationCache {
        if wcsicmp(host as *const WCHAR, (*ad).host as *const WCHAR) == 0
            && wcsicmp(scheme as *const WCHAR, (*ad).scheme as *const WCHAR) == 0
        {
            (*nt_auth_identity).User =
                wcsdup((*ad).user as *const WCHAR) as LPWSTR;
            (*nt_auth_identity).Password =
                wcsdup((*ad).password as *const WCHAR) as LPWSTR;
            (*nt_auth_identity).Domain = malloc(
                (core::mem::size_of::<WCHAR>()).wrapping_mul((*ad).domain_len as usize),
            ) as LPWSTR;
            if (*nt_auth_identity).User.is_null()
                || (*nt_auth_identity).Password.is_null()
                || ((*nt_auth_identity).Domain.is_null() && (*ad).domain_len != 0)
            {
                free((*nt_auth_identity).User as *mut core::ffi::c_void);
                free((*nt_auth_identity).Password as *mut core::ffi::c_void);
                free((*nt_auth_identity).Domain as *mut core::ffi::c_void);
                break;
            } else {
                (*nt_auth_identity).Flags = SEC_WINNT_AUTH_IDENTITY_UNICODE;
                (*nt_auth_identity).UserLength = (*ad).user_len;
                (*nt_auth_identity).PasswordLength = (*ad).password_len;
                memcpy(
                    (*nt_auth_identity).Domain as *mut core::ffi::c_void,
                    (*ad).domain as *const core::ffi::c_void,
                    (core::mem::size_of::<WCHAR>()).wrapping_mul((*ad).domain_len as usize),
                );
                (*nt_auth_identity).DomainLength = (*ad).domain_len;
                LeaveCriticalSection(&raw mut authcache_cs);
                return (TRUE) as BOOL;
            }
        } else {
            ad = ((*ad).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(authorizationData, entry) as isize),
            ) as *mut authorizationData;
        }
    }
    LeaveCriticalSection(&raw mut authcache_cs);

    return (FALSE) as BOOL;
}

unsafe extern "C" fn cache_authorization(
    mut host: LPWSTR,
    mut scheme: LPWSTR,
    mut nt_auth_identity: *mut SEC_WINNT_AUTH_IDENTITY_W,
) {
    let mut ad: *mut authorizationData = core::ptr::null_mut::<authorizationData>();
    let mut found: BOOL = (FALSE as i32);

    TRACE!(
        "Caching authorization for %s:%s\n",
        debugstr_w(host as *const u16),
        debugstr_w(scheme as *const u16)
    );

    EnterCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
    ad = (authorizationCache.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(authorizationData, entry) as isize),
    ) as *mut authorizationData;
    while core::ptr::addr_of_mut!((*ad).entry) != core::ptr::addr_of_mut!(authorizationCache) {
        if wcsicmp(host as *const u16, (*ad).host as *const u16) == 0
            && wcsicmp(scheme as *const u16, (*ad).scheme as *const u16) == 0
        {
            found = (TRUE as i32);
            break;
        }
        ad = ((*ad).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(authorizationData, entry) as isize),
        ) as *mut authorizationData;
    }

    if found != 0 {
        free((*ad).user as *mut core::ffi::c_void);
        free((*ad).password as *mut core::ffi::c_void);
        free((*ad).domain as *mut core::ffi::c_void);
    } else {
        ad = malloc(core::mem::size_of::<authorizationData>() as usize)
            as *mut authorizationData;
        if ad.is_null() {
            LeaveCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
            return;
        }

        (*ad).host = wcsdup(host as *const u16) as LPWSTR;
        (*ad).scheme = wcsdup(scheme as *const u16) as LPWSTR;
        list_add_head(
            core::ptr::addr_of_mut!(authorizationCache),
            core::ptr::addr_of_mut!((*ad).entry),
        );
    }

    (*ad).user = strndupW(
        (*nt_auth_identity).User,
        (*nt_auth_identity).UserLength as u32,
    ) as LPWSTR;
    (*ad).password = strndupW(
        (*nt_auth_identity).Password,
        (*nt_auth_identity).PasswordLength as u32,
    ) as LPWSTR;
    (*ad).domain = strndupW(
        (*nt_auth_identity).Domain,
        (*nt_auth_identity).DomainLength as u32,
    ) as LPWSTR;
    (*ad).user_len = (*nt_auth_identity).UserLength as u32;
    (*ad).password_len = (*nt_auth_identity).PasswordLength as u32;
    (*ad).domain_len = (*nt_auth_identity).DomainLength as u32;

    if (*ad).host.is_null()
        || (*ad).scheme.is_null()
        || (*ad).user.is_null()
        || (*ad).password.is_null()
        || (!(*nt_auth_identity).Domain.is_null() && (*ad).domain.is_null())
    {
        free((*ad).host as *mut core::ffi::c_void);
        free((*ad).scheme as *mut core::ffi::c_void);
        free((*ad).user as *mut core::ffi::c_void);
        free((*ad).password as *mut core::ffi::c_void);
        free((*ad).domain as *mut core::ffi::c_void);
        list_remove(core::ptr::addr_of_mut!((*ad).entry));
        free(ad as *mut core::ffi::c_void);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(authcache_cs));
}
#[no_mangle]
pub unsafe extern "C" fn free_authorization_cache() {
    let mut ad: *mut authorizationData = ::core::ptr::null_mut::<authorizationData>();
    let mut sa_safe: *mut authorizationData = ::core::ptr::null_mut::<authorizationData>();
    let mut basic: *mut basicAuthorizationData = ::core::ptr::null_mut::<basicAuthorizationData>();
    let mut basic_safe: *mut basicAuthorizationData =
        ::core::ptr::null_mut::<basicAuthorizationData>();
    EnterCriticalSection(&raw mut authcache_cs);
    basic = (basicAuthorizationCache.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(basicAuthorizationData, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut basicAuthorizationData;
    basic_safe = ((*basic).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(basicAuthorizationData, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut basicAuthorizationData;
    while &raw mut (*basic).entry != &raw mut basicAuthorizationCache {
        free((*basic).host as *mut ::core::ffi::c_void);
        free((*basic).realm as *mut ::core::ffi::c_void);
        free((*basic).authorization as *mut ::core::ffi::c_void);
        list_remove(&raw mut (*basic).entry);
        free(basic as *mut ::core::ffi::c_void);
        basic = basic_safe;
        basic_safe = ((*basic).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(basicAuthorizationData, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut basicAuthorizationData;
    }
    ad = (authorizationCache.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(authorizationData, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut authorizationData;
    sa_safe = ((*ad).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(authorizationData, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut authorizationData;
    while &raw mut (*ad).entry != &raw mut authorizationCache {
        free((*ad).host as *mut ::core::ffi::c_void);
        free((*ad).scheme as *mut ::core::ffi::c_void);
        free((*ad).user as *mut ::core::ffi::c_void);
        free((*ad).password as *mut ::core::ffi::c_void);
        free((*ad).domain as *mut ::core::ffi::c_void);
        list_remove(&raw mut (*ad).entry);
        free(ad as *mut ::core::ffi::c_void);
        ad = sa_safe;
        sa_safe = ((*ad).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(authorizationData, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut authorizationData;
    }
    LeaveCriticalSection(&raw mut authcache_cs);
}

unsafe extern "C" fn HTTP_DoAuthorization(
    request: *mut http_request_t,
    pszAuthValue: LPCWSTR,
    ppAuthInfo: *mut *mut HttpAuthInfo,
    domain_and_username: LPWSTR,
    password: LPWSTR,
    host: LPWSTR,
) -> BOOL {
    let mut sec_status: SECURITY_STATUS = 0;
    let mut pAuthInfo: *mut HttpAuthInfo = *ppAuthInfo;
    let mut first: BOOL = (FALSE as i32);
    let mut szRealm: LPWSTR = core::ptr::null_mut();

    TRACE!("%s\n", debugstr_w(pszAuthValue as *const WCHAR));

    if pAuthInfo.is_null() {
        let mut exp: TimeStamp = TimeStamp { LowPart: 0, HighPart: 0 };

        first = (TRUE as i32);
        pAuthInfo = malloc(core::mem::size_of::<HttpAuthInfo>() as size_t) as *mut HttpAuthInfo;
        if pAuthInfo.is_null() {
            return (FALSE) as BOOL;
        }

        SecInvalidateHandle!(core::ptr::addr_of_mut!((*pAuthInfo).cred));
        SecInvalidateHandle!(core::ptr::addr_of_mut!((*pAuthInfo).ctx));
        memset(
            core::ptr::addr_of_mut!((*pAuthInfo).exp) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<TimeStamp>() as size_t,
        );
        (*pAuthInfo).attr = 0 as ULONG;
        (*pAuthInfo).auth_data = core::ptr::null_mut();
        (*pAuthInfo).auth_data_len = 0 as core::ffi::c_uint;
        (*pAuthInfo).finished = (FALSE as i32);

        if is_basic_auth_value(pszAuthValue, core::ptr::null_mut()) != 0 {
            (*pAuthInfo).scheme = wcsdup(RUSTCONV_WSTR_2F930CE27772.as_ptr()) as LPWSTR;
            if (*pAuthInfo).scheme.is_null() {
                free(pAuthInfo as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }
        } else {
            let mut pAuthData: PVOID = core::ptr::null_mut();
            let mut nt_auth_identity: SEC_WINNT_AUTH_IDENTITY_W = SEC_WINNT_AUTH_IDENTITY_W {
                User: core::ptr::null_mut(),
                UserLength: 0,
                Domain: core::ptr::null_mut(),
                DomainLength: 0,
                Password: core::ptr::null_mut(),
                PasswordLength: 0,
                Flags: 0,
            };

            (*pAuthInfo).scheme = wcsdup(pszAuthValue) as LPWSTR;
            if (*pAuthInfo).scheme.is_null() {
                free(pAuthInfo as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }

            if !domain_and_username.is_null() {
                let mut user: *mut WCHAR =
                    wcschr(domain_and_username as *const wchar_t, '\\' as i32 as wchar_t) as *mut WCHAR;
                let mut domain: *mut WCHAR = domain_and_username;

                /* FIXME: make sure scheme accepts SEC_WINNT_AUTH_IDENTITY before calling AcquireCredentialsHandle */

                pAuthData = core::ptr::addr_of_mut!(nt_auth_identity) as PVOID;

                if !user.is_null() {
                    user = user.offset(1);
                } else {
                    user = domain_and_username;
                    domain = core::ptr::null_mut();
                }

                nt_auth_identity.Flags = SEC_WINNT_AUTH_IDENTITY_UNICODE as ULONG;
                nt_auth_identity.User = user as *mut core::ffi::c_ushort;
                nt_auth_identity.UserLength =
                    lstrlenW(nt_auth_identity.User as LPCWSTR) as ULONG;
                nt_auth_identity.Domain = domain as *mut core::ffi::c_ushort;
                nt_auth_identity.DomainLength = if !domain.is_null() {
                    (user.offset_from(domain) - 1 as isize) as ULONG
                } else {
                    0 as ULONG
                };
                nt_auth_identity.Password = password as *mut core::ffi::c_ushort;
                nt_auth_identity.PasswordLength =
                    lstrlenW(nt_auth_identity.Password as LPCWSTR) as ULONG;

                cache_authorization(host, (*pAuthInfo).scheme, core::ptr::addr_of_mut!(nt_auth_identity));
            } else if retrieve_cached_authorization(host, (*pAuthInfo).scheme, core::ptr::addr_of_mut!(nt_auth_identity)) != 0 {
                pAuthData = core::ptr::addr_of_mut!(nt_auth_identity) as PVOID;
            } else {
                /* use default credentials */
                pAuthData = core::ptr::null_mut();
            }

            sec_status = AcquireCredentialsHandleW(
                core::ptr::null_mut(),
                (*pAuthInfo).scheme as *mut SEC_WCHAR,
                SECPKG_CRED_OUTBOUND as ULONG,
                core::ptr::null_mut(),
                pAuthData,
                None,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!((*pAuthInfo).cred) as PCredHandle,
                core::ptr::addr_of_mut!(exp),
            );

            if !pAuthData.is_null() && domain_and_username.is_null() {
                free(nt_auth_identity.User as *mut core::ffi::c_void);
                free(nt_auth_identity.Domain as *mut core::ffi::c_void);
                free(nt_auth_identity.Password as *mut core::ffi::c_void);
            }

            if sec_status == SEC_E_OK {
                let mut sec_pkg_info: PSecPkgInfoW = core::ptr::null_mut();
                sec_status = QuerySecurityPackageInfoW(
                    (*pAuthInfo).scheme as *mut SEC_WCHAR,
                    core::ptr::addr_of_mut!(sec_pkg_info),
                );
                if sec_status == SEC_E_OK {
                    (*pAuthInfo).max_token = (*sec_pkg_info).cbMaxToken;
                    FreeContextBuffer(sec_pkg_info as PVOID);
                }
            }
            if sec_status != SEC_E_OK {
                WARN!(
                    "AcquireCredentialsHandleW for scheme %s failed with error 0x%08lx\n",
                    debugstr_w((*pAuthInfo).scheme as *const WCHAR),
                    sec_status
                );
                free((*pAuthInfo).scheme as *mut core::ffi::c_void);
                free(pAuthInfo as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }
        }
        *ppAuthInfo = pAuthInfo;
    } else if (*pAuthInfo).finished != 0 {
        return (FALSE) as BOOL;
    }

    if (lstrlenW(pszAuthValue) < lstrlenW((*pAuthInfo).scheme as LPCWSTR))
        || wcsnicmp(
            pszAuthValue as *const wchar_t,
            (*pAuthInfo).scheme as *const wchar_t,
            lstrlenW((*pAuthInfo).scheme as LPCWSTR) as size_t,
        ) != 0
    {
        ERR!(
            "authentication scheme changed from %s to %s\n",
            debugstr_w((*pAuthInfo).scheme as *const WCHAR),
            debugstr_w(pszAuthValue as *const WCHAR)
        );
        return (FALSE) as BOOL;
    }

    if is_basic_auth_value(pszAuthValue, core::ptr::addr_of_mut!(szRealm)) != 0 {
        let mut userlen: core::ffi::c_int;
        let mut passlen: core::ffi::c_int;
        let mut auth_data: *mut core::ffi::c_char = core::ptr::null_mut();
        let mut auth_data_len: UINT = 0 as UINT;

        TRACE!("basic authentication realm %s\n", debugstr_w(szRealm as *const WCHAR));

        if domain_and_username.is_null() {
            if !host.is_null() && !szRealm.is_null() {
                auth_data_len = retrieve_cached_basic_authorization(
                    request,
                    host as *const WCHAR,
                    szRealm as *const WCHAR,
                    core::ptr::addr_of_mut!(auth_data),
                ) as UINT;
            }
            if auth_data_len == 0 as UINT {
                free(szRealm as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }
        } else {
            userlen = WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                domain_and_username as LPCWSTR,
                lstrlenW(domain_and_username as LPCWSTR),
                core::ptr::null_mut(),
                0 as core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            passlen = WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                password as LPCWSTR,
                lstrlenW(password as LPCWSTR),
                core::ptr::null_mut(),
                0 as core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );

            /* length includes a nul terminator, which will be re-used for the ':' */
            auth_data = malloc(
                (userlen + 1 as core::ffi::c_int + passlen) as size_t,
            ) as *mut core::ffi::c_char;
            if auth_data.is_null() {
                free(szRealm as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }

            WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                domain_and_username as LPCWSTR,
                -(1 as core::ffi::c_int),
                auth_data as LPSTR,
                userlen,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            *auth_data.offset(userlen as isize) = ':' as i32 as core::ffi::c_char;
            WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                password as LPCWSTR,
                -(1 as core::ffi::c_int),
                auth_data.offset((userlen + 1 as core::ffi::c_int) as isize) as LPSTR,
                passlen,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            auth_data_len = (userlen + 1 as core::ffi::c_int + passlen) as UINT;
            if !host.is_null() && !szRealm.is_null() {
                cache_basic_authorization(host, szRealm, auth_data as LPSTR, auth_data_len);
            }
        }

        (*pAuthInfo).auth_data = auth_data as *mut core::ffi::c_void;
        (*pAuthInfo).auth_data_len = auth_data_len as core::ffi::c_uint;
        (*pAuthInfo).finished = (TRUE as i32);
        free(szRealm as *mut core::ffi::c_void);
        return (TRUE) as BOOL;
    } else {
        let mut pszAuthData: LPCWSTR = core::ptr::null();
        let mut out_desc: SecBufferDesc = SecBufferDesc {
            ulVersion: 0,
            cBuffers: 0,
            pBuffers: core::ptr::null_mut(),
        };
        let mut in_desc: SecBufferDesc = SecBufferDesc {
            ulVersion: 0,
            cBuffers: 0,
            pBuffers: core::ptr::null_mut(),
        };
        let mut out: SecBuffer = SecBuffer {
            cbBuffer: 0,
            BufferType: 0,
            pvBuffer: core::ptr::null_mut(),
        };
        let mut in_0: SecBuffer = SecBuffer {
            cbBuffer: 0,
            BufferType: 0,
            pvBuffer: core::ptr::null_mut(),
        };
        let mut buffer: *mut core::ffi::c_uchar = core::ptr::null_mut();
        let mut context_req: ULONG = (ISC_REQ_CONNECTION
            | ISC_REQ_USE_DCE_STYLE
            | ISC_REQ_MUTUAL_AUTH
            | ISC_REQ_DELEGATE) as ULONG;

        in_0.BufferType = SECBUFFER_TOKEN as ULONG;
        in_0.cbBuffer = 0 as ULONG;
        in_0.pvBuffer = core::ptr::null_mut();

        in_desc.ulVersion = 0 as ULONG;
        in_desc.cBuffers = 1 as ULONG;
        in_desc.pBuffers = core::ptr::addr_of_mut!(in_0) as PSecBuffer;

        pszAuthData = pszAuthValue.offset(lstrlenW((*pAuthInfo).scheme as LPCWSTR) as isize);
        if *pszAuthData as core::ffi::c_int == ' ' as i32 {
            pszAuthData = pszAuthData.offset(1);
            in_0.cbBuffer = HTTP_DecodeBase64(pszAuthData, core::ptr::null_mut()) as ULONG;
            in_0.pvBuffer = malloc(in_0.cbBuffer as size_t);
            HTTP_DecodeBase64(pszAuthData, in_0.pvBuffer as LPSTR);
        }

        buffer = malloc((*pAuthInfo).max_token as size_t) as *mut core::ffi::c_uchar;

        out.BufferType = SECBUFFER_TOKEN as ULONG;
        out.cbBuffer = (*pAuthInfo).max_token;
        out.pvBuffer = buffer as *mut core::ffi::c_void;

        out_desc.ulVersion = 0 as ULONG;
        out_desc.cBuffers = 1 as ULONG;
        out_desc.pBuffers = core::ptr::addr_of_mut!(out) as PSecBuffer;

        sec_status = InitializeSecurityContextW(
            if first != 0 {
                core::ptr::addr_of_mut!((*pAuthInfo).cred)
            } else {
                core::ptr::null_mut()
            },
            if first != 0 {
                core::ptr::null_mut()
            } else {
                core::ptr::addr_of_mut!((*pAuthInfo).ctx)
            },
            if first != 0 {
                (*(*request).server).name as *mut SEC_WCHAR
            } else {
                core::ptr::null_mut()
            },
            context_req,
            0 as ULONG,
            SECURITY_NETWORK_DREP as ULONG,
            if !in_0.pvBuffer.is_null() {
                core::ptr::addr_of_mut!(in_desc)
            } else {
                core::ptr::null_mut()
            },
            0 as ULONG,
            core::ptr::addr_of_mut!((*pAuthInfo).ctx),
            core::ptr::addr_of_mut!(out_desc),
            core::ptr::addr_of_mut!((*pAuthInfo).attr),
            core::ptr::addr_of_mut!((*pAuthInfo).exp),
        );

        if sec_status == SEC_E_OK {
            (*pAuthInfo).finished = (TRUE as i32);
            (*pAuthInfo).auth_data = out.pvBuffer;
            (*pAuthInfo).auth_data_len = out.cbBuffer as core::ffi::c_uint;

            TRACE!("sending last auth packet\n");
        } else if sec_status == SEC_I_CONTINUE_NEEDED {
            (*pAuthInfo).auth_data = out.pvBuffer;
            (*pAuthInfo).auth_data_len = out.cbBuffer as core::ffi::c_uint;

            TRACE!("sending next auth packet\n");
        } else {
            ERR!("InitializeSecurityContextW returned error 0x%08lx\n", sec_status);
            free(out.pvBuffer);
            destroy_authinfo(pAuthInfo);
            *ppAuthInfo = core::ptr::null_mut();
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn HTTP_HttpAddRequestHeadersW(
    mut request: *mut http_request_t,
    mut lpszHeader: LPCWSTR,
    mut dwHeaderLength: DWORD,
    mut dwModifier: DWORD,
) -> DWORD {
    let mut lpszStart: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut lpszEnd: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut buffer: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut res: DWORD = ERROR_HTTP_INVALID_HEADER;
    WINE_TRACE!("copying header: %s\n", debugstr_wn( lpszHeader as *const WCHAR, dwHeaderLength as ::core::ffi::c_int, ));
    if dwHeaderLength == !0 {
        len = lstrlenW(lpszHeader) as DWORD;
    } else {
        len = dwHeaderLength;
    }
    buffer = malloc(
        (::core::mem::size_of::<WCHAR>() as size_t)
            .wrapping_mul(len.wrapping_add(1) as size_t),
    ) as LPWSTR;
    lstrcpynW(
        buffer,
        lpszHeader,
        len.wrapping_add(1) as ::core::ffi::c_int,
    );

    lpszStart = buffer;

    loop {
        let mut pFieldAndValue: *mut LPWSTR = ::core::ptr::null_mut::<LPWSTR>();

        lpszEnd = lpszStart;

        while *lpszEnd as ::core::ffi::c_int != '\0' as i32 {
            if *lpszEnd as ::core::ffi::c_int == '\r' as i32
                || *lpszEnd as ::core::ffi::c_int == '\n' as i32
            {
                break;
            }
            lpszEnd = lpszEnd.offset(1);
        }

        if *lpszStart as ::core::ffi::c_int == '\0' as i32 {
            break;
        }

        if *lpszEnd as ::core::ffi::c_int == '\r' as i32
            || *lpszEnd as ::core::ffi::c_int == '\n' as i32
        {
            *lpszEnd = '\0' as i32 as WCHAR;
            lpszEnd = lpszEnd.offset(1);
        }

        WINE_TRACE!("interpreting header %s\n", debugstr_w(lpszStart as *const WCHAR));

        if *lpszStart as ::core::ffi::c_int == '\0' as i32 {
            /* Skip 0-length headers */
            lpszStart = lpszEnd;
            res = ERROR_SUCCESS;
        } else {
            pFieldAndValue = HTTP_InterpretHttpHeader(lpszStart as LPCWSTR);
            if !pFieldAndValue.is_null() {
                res = HTTP_ProcessHeader(
                    request,
                    *pFieldAndValue.offset(0 as isize) as LPCWSTR,
                    *pFieldAndValue.offset(1 as isize) as LPCWSTR,
                    dwModifier | HTTP_ADDHDR_FLAG_REQ as DWORD,
                );
                HTTP_FreeTokens(pFieldAndValue);
            }

            lpszStart = lpszEnd;
        }

        if !(res == ERROR_SUCCESS) {
            break;
        }
    }

    free(buffer as *mut ::core::ffi::c_void);
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn HttpAddRequestHeadersW(
    hHttpRequest: HINTERNET,
    lpszHeader: LPCWSTR,
    dwHeaderLength: DWORD,
    dwModifier: DWORD,
) -> BOOL {
    let mut request: *mut http_request_t = core::ptr::null_mut();
    let mut res: DWORD = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
    WINE_TRACE!("%p, %s, %lu, %08lx\n", hHttpRequest, debugstr_wn(lpszHeader as *const WCHAR, dwHeaderLength as core::ffi::c_int), dwHeaderLength, dwModifier);

    if lpszHeader.is_null() {
        return (TRUE) as BOOL;
    }

    request = get_handle_object(hHttpRequest) as *mut http_request_t;
    if !request.is_null() && (*request).hdr.htype as u32 == WH_HHTTPREQ as u32 {
        res = HTTP_HttpAddRequestHeadersW(request, lpszHeader, dwHeaderLength, dwModifier);
    }
    if !request.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*request).hdr));
    }

    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn HttpAddRequestHeadersA(
    mut hHttpRequest: HINTERNET,
    mut lpszHeader: LPCSTR,
    mut dwHeaderLength: DWORD,
    mut dwModifier: DWORD,
) -> BOOL {
    let mut headers: *mut WCHAR = core::ptr::null_mut();
    let mut r: BOOL = 0;

    // WINE_TRACE("%p, %s, %lu, %08lx\n", ...) omitted: trace-only macro with no crate equivalent.

    if !lpszHeader.is_null() {
        headers = strndupAtoW(
            lpszHeader as *const i8,
            dwHeaderLength as i32,
            core::ptr::addr_of_mut!(dwHeaderLength),
        );
    }

    r = HttpAddRequestHeadersW(hHttpRequest, headers as LPCWSTR, dwHeaderLength, dwModifier);

    free(headers as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn free_accept_types(accept_types: *mut *mut WCHAR) {
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut types: *mut *mut WCHAR = accept_types;
    if types.is_null() {
        return;
    }
    loop {
        ptr = *types;
        if ptr.is_null() {
            break;
        }
        free(ptr as *mut core::ffi::c_void);
        types = types.offset(1);
    }
    free(accept_types as *mut core::ffi::c_void);
}

unsafe extern "C" fn convert_accept_types(accept_types: *mut *const i8) -> *mut *mut WCHAR {
    let mut count: u32 = 0;
    let mut types: *mut *const i8 = accept_types;
    let mut typesW: *mut *mut WCHAR = core::ptr::null_mut();
    let mut invalid_pointer: BOOL = (FALSE as i32);
    if types.is_null() {
        return core::ptr::null_mut();
    }
    count = 0;
    while !(*types).is_null() {
        // http.c:1353 __TRY / __EXCEPT_PAGE_FAULT: a caller's accept-type pointer that does
        // not read is a NULL result, not a crash. The translation had kept the arm as dead
        // code behind `_SEH2_Volatile0`, so a bad pointer faulted the caller.
        let t = *types;
        match ntdll_sys::seh::page_fault_try(|| !t.is_null() && *t as i32 != 0) {
            Some(true) => {
                TRACE!("accept type: %s\n", debugstr_a(t));
                count = count.wrapping_add(1);
            }
            Some(false) => {}
            None => {
                WARN!("invalid accept type pointer\n");
                invalid_pointer = (TRUE as i32);
            }
        }
        types = types.offset(1);
    }
    if invalid_pointer != 0 {
        return core::ptr::null_mut();
    }
    typesW = malloc(
        (core::mem::size_of::<*mut WCHAR>() as size_t)
            .wrapping_mul(count.wrapping_add(1) as size_t),
    ) as *mut *mut WCHAR;
    if typesW.is_null() {
        return core::ptr::null_mut();
    }
    count = 0;
    types = accept_types;
    while !(*types).is_null() {
        if !(*types).is_null() && **types as i32 != 0 {
            let fresh73 = count;
            count = count.wrapping_add(1);
            *typesW.offset(fresh73 as isize) = strdupAtoW(*types);
        }
        types = types.offset(1);
    }
    *typesW.offset(count as isize) = core::ptr::null_mut();
    return typesW;
}

#[no_mangle]
pub unsafe extern "system" fn HttpOpenRequestA(
    hHttpSession: HINTERNET,
    lpszVerb: LPCSTR,
    lpszObjectName: LPCSTR,
    lpszVersion: LPCSTR,
    lpszReferrer: LPCSTR,
    lpszAcceptTypes: *mut LPCSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut szVerb: LPWSTR = core::ptr::null_mut();
    let mut szObjectName: LPWSTR = core::ptr::null_mut();
    let mut szVersion: LPWSTR = core::ptr::null_mut();
    let mut szReferrer: LPWSTR = core::ptr::null_mut();
    let mut szAcceptTypes: *mut LPWSTR = core::ptr::null_mut();
    let mut rc: HINTERNET = core::ptr::null_mut();

    'end: {
        if !lpszVerb.is_null() {
            szVerb = strdupAtoW(lpszVerb);
            if szVerb.is_null() {
                break 'end;
            }
        }

        if !lpszObjectName.is_null() {
            szObjectName = strdupAtoW(lpszObjectName);
            if szObjectName.is_null() {
                break 'end;
            }
        }

        if !lpszVersion.is_null() {
            szVersion = strdupAtoW(lpszVersion);
            if szVersion.is_null() {
                break 'end;
            }
        }

        if !lpszReferrer.is_null() {
            szReferrer = strdupAtoW(lpszReferrer);
            if szReferrer.is_null() {
                break 'end;
            }
        }

        szAcceptTypes = convert_accept_types(lpszAcceptTypes) as *mut LPWSTR;
        rc = HttpOpenRequestW(
            hHttpSession,
            szVerb as LPCWSTR,
            szObjectName as LPCWSTR,
            szVersion as LPCWSTR,
            szReferrer as LPCWSTR,
            szAcceptTypes as *mut LPCWSTR,
            dwFlags,
            dwContext,
        );
    }

    free_accept_types(szAcceptTypes);
    free(szReferrer as *mut core::ffi::c_void);
    free(szVersion as *mut core::ffi::c_void);
    free(szObjectName as *mut core::ffi::c_void);
    free(szVerb as *mut core::ffi::c_void);
    return rc;
}

unsafe extern "C" fn HTTP_EncodeBase64( mut bin: LPCSTR, mut len: UINT, mut base64: LPWSTR) -> UINT {
    let mut n: UINT = 0 as UINT;
    let mut x: UINT;
    static HTTP_Base64Enc: [u8; 65] =
        *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/\0";

    while len > 0 as UINT {
        /* first 6 bits, all from bin[0] */
        let fresh83 = n;
        n = n.wrapping_add(1);
        *base64.offset(fresh83 as isize) = HTTP_Base64Enc[((*bin.offset(0 as isize) as UINT
            & 0xfc as UINT)
            >> 2 as UINT) as usize] as WCHAR;
        x = ((*bin.offset(0 as isize) as UINT
            & 3 as UINT)
            << 4 as UINT) as UINT;

        /* next 6 bits, 2 from bin[0] and 4 from bin[1] */
        if len == 1 as UINT {
            let fresh84 = n;
            n = n.wrapping_add(1);
            *base64.offset(fresh84 as isize) = HTTP_Base64Enc[x as usize] as WCHAR;
            let fresh85 = n;
            n = n.wrapping_add(1);
            *base64.offset(fresh85 as isize) = '=' as i32 as WCHAR;
            let fresh86 = n;
            n = n.wrapping_add(1);
            *base64.offset(fresh86 as isize) = '=' as i32 as WCHAR;
            break;
        }
        let fresh87 = n;
        n = n.wrapping_add(1);
        *base64.offset(fresh87 as isize) = HTTP_Base64Enc[(x
            | ((*bin.offset(1 as isize) as UINT
                & 0xf0 as UINT)
                >> 4 as UINT) as UINT)
            as usize] as WCHAR;
        x = ((*bin.offset(1 as isize) as UINT
            & 0x0f as UINT)
            << 2 as UINT) as UINT;

        /* next 6 bits 4 from bin[1] and 2 from bin[2] */
        if len == 2 as UINT {
            let fresh88 = n;
            n = n.wrapping_add(1);
            *base64.offset(fresh88 as isize) = HTTP_Base64Enc[x as usize] as WCHAR;
            let fresh89 = n;
            n = n.wrapping_add(1);
            *base64.offset(fresh89 as isize) = '=' as i32 as WCHAR;
            break;
        }
        let fresh90 = n;
        n = n.wrapping_add(1);
        *base64.offset(fresh90 as isize) = HTTP_Base64Enc[(x
            | ((*bin.offset(2 as isize) as UINT
                & 0xc0 as UINT)
                >> 6 as UINT) as UINT)
            as usize] as WCHAR;

        /* last 6 bits, all from bin [2] */
        let fresh91 = n;
        n = n.wrapping_add(1);
        *base64.offset(fresh91 as isize) = HTTP_Base64Enc[(*bin.offset(2 as isize) as UINT
            & 0x3f as UINT) as usize] as WCHAR;
        bin = bin.offset(3 as isize);
        len = len.wrapping_sub(3 as UINT);
    }
    *base64.offset(n as isize) = 0 as WCHAR;
    return n;
}

unsafe extern "C" fn HTTP_DecodeBase64(mut base64: LPCWSTR, mut bin: LPSTR) -> UINT {
    let mut n: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while *base64 != 0 {
        let mut in_: [::core::ffi::c_schar; 4] = [0; 4];
        if (*base64.add(0) as usize) >= ARRAY_SIZE!(HTTP_Base64Dec) as usize
            || {
                in_[0] =
                    HTTP_Base64Dec[*base64.add(0) as usize];
                (in_[0] as ::core::ffi::c_int)
                    == -(1 as ::core::ffi::c_int)
            }
            || (*base64.add(1) as usize) >= ARRAY_SIZE!(HTTP_Base64Dec) as usize
            || {
                in_[1] =
                    HTTP_Base64Dec[*base64.add(1) as usize];
                (in_[1] as ::core::ffi::c_int)
                    == -(1 as ::core::ffi::c_int)
            }
        {
            WARN!("invalid base64: %s\n", debugstr_w(base64));
            return 0 as UINT;
        }
        if !bin.is_null() {
            *bin.add(n as usize) = (((in_[0] as ::core::ffi::c_int)
                << 2)
                | ((in_[1] as ::core::ffi::c_int)
                    >> 4)) as ::core::ffi::c_uchar as CHAR;
        }
        n = n.wrapping_add(1);

        if (*base64.add(2) as ::core::ffi::c_int == '=' as i32)
            && (*base64.add(3) as ::core::ffi::c_int == '=' as i32)
        {
            break;
        }
        if (*base64.add(2) as usize) > ARRAY_SIZE!(HTTP_Base64Dec) as usize
            || {
                in_[2] =
                    HTTP_Base64Dec[*base64.add(2) as usize];
                (in_[2] as ::core::ffi::c_int)
                    == -(1 as ::core::ffi::c_int)
            }
        {
            WARN!(
                "invalid base64: %s\n",
                debugstr_w(base64.add(2))
            );
            return 0 as UINT;
        }
        if !bin.is_null() {
            *bin.add(n as usize) = (((in_[1] as ::core::ffi::c_int)
                << 4)
                | ((in_[2] as ::core::ffi::c_int)
                    >> 2)) as ::core::ffi::c_uchar as CHAR;
        }
        n = n.wrapping_add(1);

        if *base64.add(3) as ::core::ffi::c_int == '=' as i32 {
            break;
        }
        if (*base64.add(3) as usize) > ARRAY_SIZE!(HTTP_Base64Dec) as usize
            || {
                in_[3] =
                    HTTP_Base64Dec[*base64.add(3) as usize];
                (in_[3] as ::core::ffi::c_int)
                    == -(1 as ::core::ffi::c_int)
            }
        {
            WARN!(
                "invalid base64: %s\n",
                debugstr_w(base64.add(3))
            );
            return 0 as UINT;
        }
        if !bin.is_null() {
            *bin.add(n as usize) = ((((in_[2] as ::core::ffi::c_int)
                << 6)
                & 0xc0)
                | (in_[3] as ::core::ffi::c_int))
                as ::core::ffi::c_uchar as CHAR;
        }
        n = n.wrapping_add(1);

        base64 = base64.add(4);
    }

    return n as UINT;
}

unsafe extern "C" fn encode_auth_data(
    scheme: *const WCHAR,
    data: *const ::core::ffi::c_char,
    data_len: UINT,
) -> *mut WCHAR {
    let mut ret: *mut WCHAR;
    let mut len: UINT;
    let scheme_len: UINT = lstrlenW(scheme as LPCWSTR) as UINT;

    /* scheme + space + base64 encoded data (3/2/1 bytes data -> 4 bytes of characters) */
    len = scheme_len + 1 + ((data_len + 2) * 4) / 3;
    ret = malloc(
        ((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    memcpy(
        ret as *mut ::core::ffi::c_void,
        scheme as *const ::core::ffi::c_void,
        (scheme_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    *ret.offset(scheme_len as isize) = ' ' as i32 as WCHAR;
    HTTP_EncodeBase64(
        data as LPCSTR,
        data_len as ::core::ffi::c_uint,
        ret.offset((scheme_len + 1) as isize),
    );
    return ret;
}

unsafe extern "C" fn HTTP_InsertAuthorization(
    mut request: *mut http_request_t,
    mut pAuthInfo: *mut HttpAuthInfo,
    mut header: LPCWSTR,
) -> BOOL {
    let mut host: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut authorization: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    if !pAuthInfo.is_null() {
        if (*pAuthInfo).auth_data_len != 0 {
            authorization = encode_auth_data(
                (*pAuthInfo).scheme as *const WCHAR,
                (*pAuthInfo).auth_data as *const core::ffi::c_char,
                (*pAuthInfo).auth_data_len as UINT,
            );
            if authorization.is_null() {
                return (FALSE) as BOOL;
            }
            if wcsicmp(
                (*pAuthInfo).scheme as *const wchar_t,
                RUSTCONV_WSTR_2F930CE27772.as_ptr() as *const wchar_t,
            ) != 0
            {
                free((*pAuthInfo).auth_data);
                (*pAuthInfo).auth_data = core::ptr::null_mut();
                (*pAuthInfo).auth_data_len = 0 as core::ffi::c_uint;
            }
        }

        WINE_TRACE!("Inserting authorization: %s\n", debugstr_w(authorization));
        HTTP_ProcessHeader(
            request,
            header,
            authorization as LPCWSTR,
            (HTTP_ADDHDR_FLAG_REQ | HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD) as DWORD,
        );
        free(authorization as *mut core::ffi::c_void);
    } else {
        let mut data_len: UINT = 0;
        let mut data: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();

        /* Don't use cached credentials when a username or Authorization was specified */
        if (!(*(*request).session).userName.is_null()
            && *(*(*request).session)
                .userName
                .offset(0 as isize)
                != 0)
            || wcscmp(
                header as *const wchar_t,
                RUSTCONV_WSTR_C10D0437E766.as_ptr() as *const wchar_t,
            ) != 0
        {
            return (TRUE) as BOOL;
        }

        host = get_host_header(request);
        if host.is_null() {
            return (TRUE) as BOOL;
        }

        data_len = retrieve_cached_basic_authorization(request, host, core::ptr::null::<WCHAR>(), &raw mut data);
        if data_len != 0 {
            WINE_TRACE!("Found cached basic authorization for %s\n", debugstr_w(host));

            authorization = encode_auth_data(RUSTCONV_WSTR_2F930CE27772.as_ptr(), data, data_len);
            if authorization.is_null() {
                free(data as *mut core::ffi::c_void);
                free(host as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }

            WINE_TRACE!("Inserting authorization: %s\n", debugstr_w(authorization));

            HTTP_ProcessHeader(
                request,
                header,
                authorization as LPCWSTR,
                (HTTP_ADDHDR_FLAG_REQ | HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD) as DWORD,
            );
            free(data as *mut core::ffi::c_void);
            free(authorization as *mut core::ffi::c_void);
        }
        free(host as *mut core::ffi::c_void);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn build_proxy_path_url(mut req: *mut http_request_t) -> *mut WCHAR {
    let mut size: DWORD = 0;
    let mut len: DWORD = 0;
    let mut url: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    len = lstrlenW((*(*req).server).scheme_host_port as LPCWSTR) as DWORD;
    size = len
        .wrapping_add(lstrlenW((*req).path as LPCWSTR) as DWORD)
        .wrapping_add(1 as DWORD);
    if *(*req).path as ::core::ffi::c_int != '/' as i32 {
        size = size.wrapping_add(1);
    }
    url = malloc(
        (size as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if url.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    memcpy(
        url as *mut ::core::ffi::c_void,
        (*(*req).server).scheme_host_port as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    if *(*req).path as ::core::ffi::c_int != '/' as i32 {
        let fresh82 = len;
        len = len.wrapping_add(1);
        *url.offset(fresh82 as isize) = '/' as i32 as WCHAR;
    }
    lstrcpyW(url.offset(len as isize), (*req).path as LPCWSTR);
    WINE_TRACE!("url=%s\n", debugstr_w(url));
    return url;
}

unsafe extern "C" fn HTTP_DomainMatches(mut server: LPCWSTR, mut domain: substr_t) -> BOOL {
    let mut dot: *const WCHAR;
    let mut ptr: *const WCHAR;
    let mut len: c_int;

    if domain.len == ARRAY_SIZE!(RUSTCONV_WSTR_54AD06F1837F) as usize - 1
        && wcsnicmp(domain.str_, RUSTCONV_WSTR_54AD06F1837F.as_ptr(), domain.len) == 0
        && wcschr(server, '.' as WCHAR).is_null()
    {
        return (TRUE) as BOOL;
    }

    if domain.len != 0 && *domain.str_ != '*' as WCHAR {
        return (domain.len == lstrlenW(server) as usize
            && wcsnicmp(server, domain.str_, domain.len) == 0) as BOOL;
    }

    if domain.len < 2
        || *domain.str_.offset(1 as isize) != '.' as WCHAR
    {
        return (FALSE) as BOOL;
    }

    /* For a hostname to match a wildcard, the last domain must match
     * the wildcard exactly.  E.g. if the wildcard is *.a.b, and the
     * hostname is www.foo.a.b, it matches, but a.b does not.
     */
    dot = wcschr(server, '.' as WCHAR);
    if dot.is_null() {
        return (FALSE) as BOOL;
    }

    len = lstrlenW(dot.offset(1 as isize));
    if (len as usize) < domain.len.wrapping_sub(2) {
        return (FALSE) as BOOL;
    }

    /* The server's domain is longer than the wildcard, so it
     * could be a subdomain.  Compare the last portion of the
     * server's domain.
     */
    ptr = dot
        .offset(1 as isize)
        .offset(len as isize)
        .offset(-(domain.len as isize))
        .offset(2 as isize);
    if wcsnicmp(
        ptr,
        domain.str_.offset(2 as isize),
        domain.len.wrapping_sub(2),
    ) == 0
    {
        /* This is only a match if the preceding character is
         * a '.', i.e. that it is a matching domain.  E.g.
         * if domain is '*.b.c' and server is 'www.ab.c' they
         * do not match.
         */
        return (*ptr.offset(-(1 as isize)) == '.' as WCHAR) as BOOL;
    }

    return ((len as usize) == domain.len.wrapping_sub(2)
        && wcsnicmp(
            dot.offset(1 as isize),
            domain.str_.offset(2 as isize),
            len as usize,
        ) == 0) as BOOL;
}

unsafe extern "C" fn HTTP_ShouldBypassProxy(lpwai: *mut appinfo_t, server: LPCWSTR) -> BOOL {
    let mut ptr: LPCWSTR;
    let mut ret: BOOL = (FALSE as i32);

    if (*lpwai).proxyBypass.is_null() {
        return (FALSE) as BOOL;
    }
    ptr = (*lpwai).proxyBypass as LPCWSTR;
    while 1 != 0 {
        let tmp: LPCWSTR = ptr;

        ptr = wcschr(ptr as *const WCHAR, ';' as i32 as WCHAR) as LPCWSTR;
        if ptr.is_null() {
            ptr = wcschr(tmp as *const WCHAR, ' ' as i32 as WCHAR) as LPCWSTR;
        }
        if ptr.is_null() {
            ptr = tmp.offset(lstrlenW(tmp) as isize);
        }
        ret = HTTP_DomainMatches(
            server,
            substr(tmp as *const WCHAR, ptr.offset_from(tmp) as ::core::ffi::c_longlong as size_t),
        );
        if ret != 0 || *ptr == 0 {
            break;
        }
        ptr = ptr.offset(1);
    }
    return ret;
}

unsafe extern "C" fn HTTP_DealWithProxy(
    hIC: *mut appinfo_t,
    session: *mut http_session_t,
    request: *mut http_request_t,
) -> BOOL {
    static mut szNul: [WCHAR; 1] = [0x0000u16];
    let mut UrlComponents: URL_COMPONENTSW = core::mem::zeroed();
    UrlComponents.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    let mut new_server: *mut server_t = core::ptr::null_mut::<server_t>();
    let mut proxy: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    proxy = INTERNET_FindProxyForProtocol((*hIC).proxy as LPCWSTR, RUSTCONV_WSTR_20103108DD5F.as_ptr());
    if proxy.is_null() {
        return (FALSE) as BOOL;
    }
    if CSTR_EQUAL != (CompareStringW(LOCALE_SYSTEM_DEFAULT, NORM_IGNORECASE,
                                    proxy as LPCWSTR, lstrlenW(RUSTCONV_WSTR_31DA8B28DF2D.as_ptr()), RUSTCONV_WSTR_31DA8B28DF2D.as_ptr(), lstrlenW(RUSTCONV_WSTR_31DA8B28DF2D.as_ptr()))) as u32 {
        let mut proxy_url: *mut WCHAR = malloc(
            (wcslen(proxy as LPCWSTR) as size_t)
                * (core::mem::size_of::<WCHAR>() as size_t)
                + (core::mem::size_of_val(&[0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0000]) as size_t),
        ) as *mut WCHAR;
        if proxy_url.is_null() {
            free(proxy as *mut core::ffi::c_void);
            return (FALSE) as BOOL;
        }
        lstrcpyW(proxy_url as LPWSTR, RUSTCONV_WSTR_31DA8B28DF2D.as_ptr());
        lstrcatW(proxy_url as LPWSTR, proxy as LPCWSTR);
        free(proxy as *mut core::ffi::c_void);
        proxy = proxy_url;
    }

    UrlComponents.dwHostNameLength = 1;
    if InternetCrackUrlW(
        proxy as LPCWSTR,
        0,
        0,
        core::ptr::addr_of_mut!(UrlComponents),
    ) != 0
        && UrlComponents.dwHostNameLength != 0
    {
        if (*request).path.is_null() {
            (*request).path = core::ptr::addr_of_mut!(szNul) as *mut WCHAR as LPWSTR;
        }
        new_server = get_server(
            substr(
                UrlComponents.lpszHostName as *const WCHAR,
                UrlComponents.dwHostNameLength as size_t,
            ),
            UrlComponents.nPort,
            (UrlComponents.nScheme as core::ffi::c_int
                == INTERNET_SCHEME_HTTPS as core::ffi::c_int) as core::ffi::c_int,
            (TRUE) as BOOL,
        );
    }
    free(proxy as *mut core::ffi::c_void);
    if new_server.is_null() {
        return (FALSE) as BOOL;
    }

    (*request).proxy = new_server;

    WINE_TRACE!("proxy server=%s port=%d\n", debugstr_w((*new_server).name), (*new_server).port as core::ffi::c_int);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn HTTP_ResolveName(request: *mut http_request_t) -> DWORD {
    let mut server: *mut server_t = if !(*request).proxy.is_null() {
        (*request).proxy
    } else {
        (*request).server
    };
    let mut addr_len: ::core::ffi::c_int = 0;

    if (*server).addr_len != 0 {
        return ERROR_SUCCESS;
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*request).hdr),
        (*request).hdr.dwContext,
        INTERNET_STATUS_RESOLVING_NAME as DWORD,
        (*server).name as LPVOID,
        (((lstrlenW((*server).name as LPCWSTR) + 1) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)) as DWORD,
    );

    addr_len = ::core::mem::size_of::<sockaddr_storage>() as ::core::ffi::c_int;
    if GetAddress(
        (*server).name,
        (*server).port,
        core::ptr::addr_of_mut!((*server).addr) as *mut SOCKADDR,
        core::ptr::addr_of_mut!(addr_len),
        core::ptr::addr_of_mut!((*server).addr_str) as *mut ::core::ffi::c_char,
    ) == 0
    {
        return ERROR_INTERNET_NAME_NOT_RESOLVED;
    }

    (*server).addr_len = addr_len;

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*request).hdr),
        (*request).hdr.dwContext,
        INTERNET_STATUS_NAME_RESOLVED as DWORD,
        core::ptr::addr_of_mut!((*server).addr_str) as *mut ::core::ffi::c_char as LPVOID,
        (strlen(
            core::ptr::addr_of_mut!((*server).addr_str) as *mut ::core::ffi::c_char,
        ) as usize)
            .wrapping_add(1 as usize) as DWORD,
    );

    TRACE!(
        "resolved %s to %s\n",
        debugstr_w((*server).name),
        core::ptr::addr_of_mut!((*server).addr_str) as *mut ::core::ffi::c_char
    );

    return ERROR_SUCCESS;
}

unsafe extern "C" fn compose_request_url(req: *mut http_request_t) -> *mut WCHAR {
    let mut host: *const WCHAR;
    let mut scheme: *const WCHAR;
    let mut buf: *mut WCHAR;
    let mut ptr: *mut WCHAR;
    let mut len: usize;

    host = (*(*req).server).canon_host_port;

    if (*(*req).server).is_https != 0 {
        scheme = RUSTCONV_WSTR_5514C59513B2.as_ptr();
    } else {
        scheme = RUSTCONV_WSTR_31DA8B28DF2D.as_ptr();
    }

    len = (lstrlenW(scheme as LPCWSTR) as usize
        + lstrlenW(host as LPCWSTR) as usize
        + (if (*(*req).path.offset(0 as isize) as i32) != '/' as i32 {
            1 as usize
        } else {
            0 as usize
        })
        + lstrlenW((*req).path as LPCWSTR) as usize) as usize;

    buf = malloc((len + 1 as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    ptr = buf;
    if !buf.is_null() {
        lstrcpyW(ptr as LPWSTR, scheme as LPCWSTR);
        ptr = ptr.offset(lstrlenW(ptr as LPCWSTR) as isize);

        lstrcpyW(ptr as LPWSTR, host as LPCWSTR);
        ptr = ptr.offset(lstrlenW(ptr as LPCWSTR) as isize);

        if (*(*req).path.offset(0 as isize) as i32) != '/' as i32 {
            let fresh43 = ptr;
            ptr = ptr.offset(1);
            *fresh43 = '/' as i32 as WCHAR;
        }

        lstrcpyW(ptr as LPWSTR, (*req).path as LPCWSTR);
        ptr = ptr.offset(lstrlenW(ptr as LPCWSTR) as isize);
        *ptr = 0 as WCHAR;
    }

    return buf;
}

unsafe extern "C" fn HTTPREQ_Destroy(mut hdr: *mut object_header_t) {
    let mut request: *mut http_request_t = hdr as *mut http_request_t;
    let mut i: DWORD = 0;
    WINE_TRACE!("\n");
    if !(*request).hCacheFile.is_null() {
        CloseHandle((*request).hCacheFile);
    }
    if !(*request).req_file.is_null() {
        req_file_release((*request).req_file);
    }
    (*(*request).headers_section.DebugInfo).__bindgen_anon_1.Spare
        [0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    (*(*request).read_section.DebugInfo).__bindgen_anon_1.Spare
        [0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*request).read_section));
    WININET_Release(core::ptr::addr_of_mut!((*(*request).session).hdr));

    destroy_authinfo(((*request).authInfo).cast());
    destroy_authinfo(((*request).proxyAuthInfo).cast());

    if !(*request).server.is_null() {
        server_release((*request).server);
    }
    if !(*request).proxy.is_null() {
        server_release((*request).proxy);
    }

    free((*request).path as *mut ::core::ffi::c_void);
    free((*request).verb as *mut ::core::ffi::c_void);
    free((*request).version as *mut ::core::ffi::c_void);
    free((*request).statusText as *mut ::core::ffi::c_void);

    i = 0 as DWORD;
    while i < (*request).nCustHeaders {
        free(
            (*(*request).custHeaders.offset(i as isize)).lpszField as *mut ::core::ffi::c_void,
        );
        free(
            (*(*request).custHeaders.offset(i as isize)).lpszValue as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    destroy_data_stream((*request).data_stream);
    free((*request).custHeaders as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn http_release_netconn(req: *mut http_request_t, reuse: BOOL) {
    WINE_TRACE!("%p %p %x\n", req, (*req).netconn, reuse);

    if is_valid_netconn((*req).netconn) == 0 {
        return;
    }

    if reuse != 0 && (*(*req).netconn).keep_alive != 0 {
        let mut run_collector: BOOL = 0;

        EnterCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

        list_add_head(
            core::ptr::addr_of_mut!((*(*(*req).netconn).server).conn_pool),
            core::ptr::addr_of_mut!((*(*req).netconn).pool_entry),
        );
        (*(*req).netconn).keep_until =
            GetTickCount64().wrapping_add((COLLECT_TIME as _)) as DWORD64;
        (*req).netconn = core::ptr::null_mut();

        run_collector = (collector_running == 0) as ::core::ffi::c_int as BOOL;
        collector_running = (TRUE as i32);

        LeaveCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

        if run_collector != 0 {
            let mut thread: HANDLE = core::ptr::null_mut();
            let mut module: HMODULE = core::ptr::null_mut();

            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
                WININET_hModule as LPCWSTR,
                core::ptr::addr_of_mut!(module),
            );
            if !module.is_null() {
                thread = CreateThread(
                    core::ptr::null_mut(),
                    0,
                    Some(
                        collect_connections_proc,
                    ),
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                );
            }
            if thread.is_null() {
                EnterCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));
                collector_running = (FALSE as i32);
                LeaveCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

                if !module.is_null() {
                    FreeLibrary(module);
                }
            } else {
                CloseHandle(thread);
            }
        }
        return;
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*req).hdr),
        (*req).hdr.dwContext,
        INTERNET_STATUS_CLOSING_CONNECTION,
        core::ptr::null_mut(),
        0,
    );

    close_netconn((*req).netconn);

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*req).hdr),
        (*req).hdr.dwContext,
        INTERNET_STATUS_CONNECTION_CLOSED,
        core::ptr::null_mut(),
        0,
    );
}

unsafe extern "C" fn has_token(mut str: *const WCHAR, mut token: *const WCHAR) -> BOOL {
    let mut len: UINT = wcslen(token) as UINT;
    let mut next: *const WCHAR = core::ptr::null::<WCHAR>();
    while *str != 0 {
        next = str.offset(wcscspn(str, RUSTCONV_WSTR_B4CDF03AEEEF.as_ptr()) as isize);
        'body: {
            if (next.offset_from(str) as i64) != (len as i64) {
                break 'body;
            }
            if wcsnicmp(str, token, len as size_t) != 0 {
                break 'body;
            }
            return (TRUE) as BOOL;
        }
        str = next.offset(wcsspn(next, RUSTCONV_WSTR_B4CDF03AEEEF.as_ptr()) as isize);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn has_keep_alive(version: *const WCHAR, connection: *const WCHAR) -> BOOL {
    return if wcsicmp(version, RUSTCONV_WSTR_C929203C8982.as_ptr()) == 0 {
        (has_token(connection, RUSTCONV_WSTR_02D6E0183021.as_ptr()) == 0) as BOOL
    } else {
        has_token(connection, RUSTCONV_WSTR_42EB27565792.as_ptr())
    };
}

unsafe extern "C" fn HTTP_KeepAlive(request: *mut http_request_t) -> BOOL {
    let mut szVersion: [WCHAR; 10] = [0; 10];
    let mut szConnectionResponse: [WCHAR; 20] = [0; 20];
    let mut dwBufferSize: DWORD = core::mem::size_of::<[WCHAR; 10]>() as DWORD;

    /* as per RFC 2068, S8.1.2.1, if the client is HTTP/1.1 then assume that
     * the connection is keep-alive by default */
    if HTTP_HttpQueryInfoW(
        request,
        HTTP_QUERY_VERSION as DWORD,
        core::ptr::addr_of_mut!(szVersion) as *mut WCHAR as LPVOID,
        core::ptr::addr_of_mut!(dwBufferSize),
        core::ptr::null_mut::<DWORD>(),
    ) != ERROR_SUCCESS as DWORD
    {
        *(core::ptr::addr_of_mut!(szVersion) as *mut WCHAR) = 0 as WCHAR;
    }

    dwBufferSize = core::mem::size_of::<[WCHAR; 20]>() as DWORD;
    if HTTP_HttpQueryInfoW(
        request,
        HTTP_QUERY_PROXY_CONNECTION as DWORD,
        core::ptr::addr_of_mut!(szConnectionResponse) as *mut WCHAR as LPVOID,
        core::ptr::addr_of_mut!(dwBufferSize),
        core::ptr::null_mut::<DWORD>(),
    ) != ERROR_SUCCESS as DWORD
        && HTTP_HttpQueryInfoW(
            request,
            HTTP_QUERY_CONNECTION as DWORD,
            core::ptr::addr_of_mut!(szConnectionResponse) as *mut WCHAR as LPVOID,
            core::ptr::addr_of_mut!(dwBufferSize),
            core::ptr::null_mut::<DWORD>(),
        ) != ERROR_SUCCESS as DWORD
    {
        *(core::ptr::addr_of_mut!(szConnectionResponse) as *mut WCHAR) =
            0 as WCHAR;
    }

    return has_keep_alive(
        core::ptr::addr_of_mut!(szVersion) as *mut WCHAR,
        core::ptr::addr_of_mut!(szConnectionResponse) as *mut WCHAR,
    );
}

unsafe extern "C" fn HTTPREQ_CloseConnection(hdr: *mut object_header_t) {
    let req: *mut http_request_t = hdr as *mut http_request_t;

    http_release_netconn(req, (drain_content(req, (FALSE) as BOOL) == ERROR_SUCCESS) as i32);
}

unsafe extern "C" fn str_to_buffer(
    str: *const WCHAR,
    buffer: *mut ::core::ffi::c_void,
    size: *mut DWORD,
    unicode: BOOL,
) -> DWORD {
    let mut len: ::core::ffi::c_int = 0;
    if unicode != 0 {
        let buf: *mut WCHAR = buffer as *mut WCHAR;
        if !str.is_null() {
            len = lstrlenW(str as LPCWSTR);
        } else {
            len = 0 as ::core::ffi::c_int;
        }
        if (*size as usize)
            < ((len + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
        {
            *size = ((len + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as DWORD;
            return ERROR_INSUFFICIENT_BUFFER as DWORD;
        }
        if !str.is_null() {
            lstrcpyW(buf as LPWSTR, str as LPCWSTR);
        } else {
            *buf.offset(0 as ::core::ffi::c_int as isize) =
                0 as WCHAR;
        }
        *size = len as DWORD;
        return ERROR_SUCCESS as DWORD;
    } else {
        let buf_0: *mut ::core::ffi::c_char = buffer as *mut ::core::ffi::c_char;
        if !str.is_null() {
            len = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                str as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            len = 1 as ::core::ffi::c_int;
        }
        if *size < len as DWORD {
            *size = len as DWORD;
            return ERROR_INSUFFICIENT_BUFFER as DWORD;
        }
        if !str.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                str as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                buf_0 as LPSTR,
                *size as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            *buf_0.offset(0 as ::core::ffi::c_int as isize) =
                0 as ::core::ffi::c_char;
        }
        *size = (len - 1 as ::core::ffi::c_int) as DWORD;
        return ERROR_SUCCESS as DWORD;
    }
}

unsafe extern "C" fn get_security_cert_struct(req: *mut http_request_t, info: *mut INTERNET_CERTIFICATE_INFOA) -> DWORD {
    let mut context: PCCERT_CONTEXT;
    let mut len: DWORD;

    context = NETCON_GetCert((*req).netconn) as PCCERT_CONTEXT;
    if context.is_null() {
        return ERROR_NOT_SUPPORTED;
    }

    memset(info as *mut core::ffi::c_void, 0, core::mem::size_of::<INTERNET_CERTIFICATE_INFOA>());
    (*info).ftExpiry = (*(*context).pCertInfo).NotAfter;
    (*info).ftStart = (*(*context).pCertInfo).NotBefore;
    len = CertNameToStrA((*context).dwCertEncodingType,
             core::ptr::addr_of_mut!((*(*context).pCertInfo).Subject), CERT_SIMPLE_NAME_STR|CERT_NAME_STR_CRLF_FLAG, core::ptr::null_mut::<CHAR>(), 0);
    (*info).lpszSubjectInfo = LocalAlloc(0, len as SIZE_T) as LPSTR;
    if !(*info).lpszSubjectInfo.is_null() {
        CertNameToStrA((*context).dwCertEncodingType,
                 core::ptr::addr_of_mut!((*(*context).pCertInfo).Subject), CERT_SIMPLE_NAME_STR|CERT_NAME_STR_CRLF_FLAG,
                 (*info).lpszSubjectInfo, len);
    }
    len = CertNameToStrA((*context).dwCertEncodingType,
             core::ptr::addr_of_mut!((*(*context).pCertInfo).Issuer), CERT_SIMPLE_NAME_STR|CERT_NAME_STR_CRLF_FLAG, core::ptr::null_mut::<CHAR>(), 0);
    (*info).lpszIssuerInfo = LocalAlloc(0, len as SIZE_T) as LPSTR;
    if !(*info).lpszIssuerInfo.is_null() {
        CertNameToStrA((*context).dwCertEncodingType,
                 core::ptr::addr_of_mut!((*(*context).pCertInfo).Issuer), CERT_SIMPLE_NAME_STR|CERT_NAME_STR_CRLF_FLAG,
                 (*info).lpszIssuerInfo, len);
    }
    (*info).dwKeySize = (NETCON_GetCipherStrength((*req).netconn)) as u32;

    CertFreeCertificateContext(context);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn HTTPREQ_QueryOption(
    mut hdr: *mut object_header_t,
    mut option: DWORD,
    mut buffer: *mut ::core::ffi::c_void,
    mut size: *mut DWORD,
    mut unicode: BOOL,
) -> DWORD {
    let mut req: *mut http_request_t = hdr as *mut http_request_t;
    's_855: {
        match option {
            INTERNET_OPTION_DIAGNOSTIC_SOCKET_INFO => {
                let mut info: *mut INTERNET_DIAGNOSTIC_SOCKET_INFO =
                    buffer as *mut INTERNET_DIAGNOSTIC_SOCKET_INFO;
                WINE_FIXME!("INTERNET_DIAGNOSTIC_SOCKET_INFO stub\n");
                if (*size as usize)
                    < ::core::mem::size_of::<INTERNET_DIAGNOSTIC_SOCKET_INFO>() as usize
                {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                *size = ::core::mem::size_of::<INTERNET_DIAGNOSTIC_SOCKET_INFO>() as DWORD;
                (*info).Socket = 0 as DWORD_PTR;
                (*info).SourcePort = 0 as DWORD;
                (*info).DestPort = (*(*req).server).port as DWORD;
                (*info).Flags = 0 as DWORD;
                if HTTP_KeepAlive(req) != 0 {
                    (*info).Flags |= IDSI_FLAG_KEEP_ALIVE as DWORD;
                }
                if !(*req).proxy.is_null() {
                    (*info).Flags |= IDSI_FLAG_PROXY as DWORD;
                }
                if is_valid_netconn((*req).netconn) != 0 && (*(*req).netconn).secure != 0 {
                    (*info).Flags |= IDSI_FLAG_SECURE as DWORD;
                }
                return ERROR_SUCCESS as DWORD;
            }
            98 => {
                WINE_TRACE!("Queried undocumented option 98, forwarding to INTERNET_OPTION_SECURITY_FLAGS\n");
            }
            INTERNET_OPTION_SECURITY_FLAGS => {}
            INTERNET_OPTION_HANDLE_TYPE => {
                WINE_TRACE!("INTERNET_OPTION_HANDLE_TYPE\n");
                if (*size as usize) < ::core::mem::size_of::<ULONG>() as usize {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                *size = ::core::mem::size_of::<DWORD>() as DWORD;
                *(buffer as *mut DWORD) = INTERNET_HANDLE_TYPE_HTTP_REQUEST as DWORD;
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_URL => {
                let mut url: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
                let mut res: DWORD = 0;
                WINE_TRACE!("INTERNET_OPTION_URL\n");
                url = compose_request_url(req);
                if url.is_null() {
                    return ERROR_OUTOFMEMORY as DWORD;
                }
                res = str_to_buffer(url, buffer, size, unicode);
                free(url as *mut ::core::ffi::c_void);
                return res;
            }
            INTERNET_OPTION_USER_AGENT => {
                return str_to_buffer(
                    (*(*(*req).session).appInfo).agent as *const WCHAR,
                    buffer,
                    size,
                    unicode,
                );
            }
            INTERNET_OPTION_USERNAME => {
                return str_to_buffer(
                    (*(*req).session).userName as *const WCHAR,
                    buffer,
                    size,
                    unicode,
                );
            }
            INTERNET_OPTION_PASSWORD => {
                return str_to_buffer(
                    (*(*req).session).password as *const WCHAR,
                    buffer,
                    size,
                    unicode,
                );
            }
            INTERNET_OPTION_PROXY_USERNAME => {
                return str_to_buffer(
                    (*(*(*req).session).appInfo).proxyUsername as *const WCHAR,
                    buffer,
                    size,
                    unicode,
                );
            }
            INTERNET_OPTION_PROXY_PASSWORD => {
                return str_to_buffer(
                    (*(*(*req).session).appInfo).proxyPassword as *const WCHAR,
                    buffer,
                    size,
                    unicode,
                );
            }
            INTERNET_OPTION_CACHE_TIMESTAMPS => {
                let mut info_0: *mut INTERNET_CACHE_ENTRY_INFOW =
                    ::core::ptr::null_mut::<INTERNET_CACHE_ENTRY_INFOW>();
                let mut ts: *mut INTERNET_CACHE_TIMESTAMPS =
                    buffer as *mut INTERNET_CACHE_TIMESTAMPS;
                let mut nbytes: DWORD = 0;
                let mut error: DWORD = 0;
                let mut ret: BOOL = 0;
                WINE_TRACE!("INTERNET_OPTION_CACHE_TIMESTAMPS\n");
                if (*req).req_file.is_null() {
                    return ERROR_FILE_NOT_FOUND as DWORD;
                }
                if (*size as usize) < ::core::mem::size_of::<INTERNET_CACHE_TIMESTAMPS>() as usize {
                    *size = ::core::mem::size_of::<INTERNET_CACHE_TIMESTAMPS>() as DWORD;
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                nbytes = 0 as DWORD;
                ret = GetUrlCacheEntryInfoW(
                    (*(*req).req_file).url as LPCWSTR,
                    ::core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(nbytes),
                );
                error = GetLastError();
                if ret == 0 && error == ERROR_INSUFFICIENT_BUFFER as DWORD {
                    info_0 = malloc(nbytes as size_t) as *mut INTERNET_CACHE_ENTRY_INFOW;
                    if info_0.is_null() {
                        return ERROR_OUTOFMEMORY as DWORD;
                    }
                    GetUrlCacheEntryInfoW(
                        (*(*req).req_file).url as LPCWSTR,
                        info_0 as LPINTERNET_CACHE_ENTRY_INFOW,
                        core::ptr::addr_of_mut!(nbytes),
                    );
                    (*ts).ftExpires = (*info_0).ExpireTime;
                    (*ts).ftLastModified = (*info_0).LastModifiedTime;
                    free(info_0 as *mut ::core::ffi::c_void);
                    *size = ::core::mem::size_of::<INTERNET_CACHE_TIMESTAMPS>() as DWORD;
                    return ERROR_SUCCESS as DWORD;
                }
                return error;
            }
            INTERNET_OPTION_DATAFILE_NAME => {
                let mut req_size: DWORD = 0;
                WINE_TRACE!("INTERNET_OPTION_DATAFILE_NAME\n");
                if (*req).req_file.is_null() {
                    *size = 0 as DWORD;
                    return ERROR_INTERNET_ITEM_NOT_FOUND as DWORD;
                }
                if unicode != 0 {
                    req_size = ((lstrlenW((*(*req).req_file).file_name as LPCWSTR)
                        + 1 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                        as DWORD;
                    if *size < req_size {
                        return ERROR_INSUFFICIENT_BUFFER as DWORD;
                    }
                    *size = req_size;
                    memcpy(
                        buffer,
                        (*(*req).req_file).file_name as *const ::core::ffi::c_void,
                        *size as size_t,
                    );
                    return ERROR_SUCCESS as DWORD;
                } else {
                    req_size = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*(*req).req_file).file_name as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<CHAR>(),
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    ) as DWORD;
                    if req_size > *size {
                        return ERROR_INSUFFICIENT_BUFFER as DWORD;
                    }
                    *size = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*(*req).req_file).file_name as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        buffer as LPSTR,
                        *size as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    ) as DWORD;
                    return ERROR_SUCCESS as DWORD;
                }
            }
            INTERNET_OPTION_SECURITY_CERTIFICATE_STRUCT => {
                if (*req).netconn.is_null() {
                    return ERROR_INTERNET_INVALID_OPERATION as DWORD;
                }
                if (*size as usize) < ::core::mem::size_of::<INTERNET_CERTIFICATE_INFOA>() as usize {
                    *size = ::core::mem::size_of::<INTERNET_CERTIFICATE_INFOA>() as DWORD;
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                return get_security_cert_struct(req, buffer as *mut INTERNET_CERTIFICATE_INFOA);
            }
            INTERNET_OPTION_SECURITY_CERTIFICATE => {
                let mut err: DWORD = 0;
                let mut needed: ::core::ffi::c_int = 0;
                let mut subject: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut issuer: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut effective: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut expiration: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut protocol: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut signature: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut encryption: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut privacy: [::core::ffi::c_char; 64] =
                    [0; 64];
                let mut bits: [::core::ffi::c_char; 16] =
                    [0; 16];
                let mut strength: [::core::ffi::c_char; 16] =
                    [0; 16];
                let mut start_date: [::core::ffi::c_char; 32] =
                    [0; 32];
                let mut start_time: [::core::ffi::c_char; 32] =
                    [0; 32];
                let mut expiry_date: [::core::ffi::c_char; 32] =
                    [0; 32];
                let mut expiry_time: [::core::ffi::c_char; 32] =
                    [0; 32];
                let mut start: SYSTEMTIME = core::mem::zeroed();
                let mut expiry: SYSTEMTIME = core::mem::zeroed();
                let mut info_1: INTERNET_CERTIFICATE_INFOA = core::mem::zeroed();

                if size.is_null() {
                    return ERROR_INVALID_PARAMETER as DWORD;
                }
                if (*req).netconn.is_null() {
                    *size = 0 as DWORD;
                    return ERROR_INTERNET_INVALID_OPERATION as DWORD;
                }
                if buffer.is_null() {
                    *size = 1 as DWORD;
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                err = get_security_cert_struct(req, core::ptr::addr_of_mut!(info_1));
                if err != 0 {
                    return err;
                }

                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_SUBJECT as UINT,
                    core::ptr::addr_of_mut!(subject) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_ISSUER as UINT,
                    core::ptr::addr_of_mut!(issuer) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_EFFECTIVE as UINT,
                    core::ptr::addr_of_mut!(effective) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_EXPIRATION as UINT,
                    core::ptr::addr_of_mut!(expiration) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_PROTOCOL as UINT,
                    core::ptr::addr_of_mut!(protocol) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_SIGNATURE as UINT,
                    core::ptr::addr_of_mut!(signature) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_ENCRYPTION as UINT,
                    core::ptr::addr_of_mut!(encryption) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_PRIVACY as UINT,
                    core::ptr::addr_of_mut!(privacy) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 64]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    (if info_1.dwKeySize >= 128 as DWORD {
                        IDS_CERT_HIGH
                    } else {
                        IDS_CERT_LOW
                    }) as UINT,
                    core::ptr::addr_of_mut!(strength) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 16]>() as ::core::ffi::c_int,
                );
                LoadStringA(
                    WININET_hModule as HINSTANCE,
                    IDS_CERT_BITS as UINT,
                    core::ptr::addr_of_mut!(bits) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 16]>() as ::core::ffi::c_int,
                );

                FileTimeToSystemTime(
                    core::ptr::addr_of_mut!(info_1.ftStart),
                    core::ptr::addr_of_mut!(start),
                );
                FileTimeToSystemTime(
                    core::ptr::addr_of_mut!(info_1.ftExpiry),
                    core::ptr::addr_of_mut!(expiry),
                );
                GetDateFormatA(
                    LOCALE_USER_DEFAULT as LCID,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(start),
                    ::core::ptr::null::<CHAR>(),
                    core::ptr::addr_of_mut!(start_date) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 32]>() as ::core::ffi::c_int,
                );
                GetTimeFormatA(
                    LOCALE_USER_DEFAULT as LCID,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(start),
                    ::core::ptr::null::<CHAR>(),
                    core::ptr::addr_of_mut!(start_time) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 32]>() as ::core::ffi::c_int,
                );
                GetDateFormatA(
                    LOCALE_USER_DEFAULT as LCID,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(expiry),
                    ::core::ptr::null::<CHAR>(),
                    core::ptr::addr_of_mut!(expiry_date) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 32]>() as ::core::ffi::c_int,
                );
                GetTimeFormatA(
                    LOCALE_USER_DEFAULT as LCID,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(expiry),
                    ::core::ptr::null::<CHAR>(),
                    core::ptr::addr_of_mut!(expiry_time) as LPSTR,
                    core::mem::size_of::<[::core::ffi::c_char; 32]>() as ::core::ffi::c_int,
                );

                needed = _scprintf(
                    b"%s:\r\n%s\r\n%s:\r\n%s\r\n%s:\t%s %s\r\n%s:\t%s %s\r\n%s:\t(null)\r\n%s:\t(null)\r\n%s:\t(null)\r\n%s:\t%s (%lu %s)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(subject) as *mut ::core::ffi::c_char,
                    info_1.lpszSubjectInfo,
                    core::ptr::addr_of_mut!(issuer) as *mut ::core::ffi::c_char,
                    info_1.lpszIssuerInfo,
                    core::ptr::addr_of_mut!(effective) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(start_date) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(start_time) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(expiration) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(expiry_date) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(expiry_time) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(protocol) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(signature) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(encryption) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(privacy) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(strength) as *mut ::core::ffi::c_char,
                    info_1.dwKeySize,
                    core::ptr::addr_of_mut!(bits) as *mut ::core::ffi::c_char,
                );

                if (needed as DWORD) < *size {
                    err = ERROR_SUCCESS as DWORD;
                    *size = snprintf(
                        buffer as *mut ::core::ffi::c_char,
                        *size as size_t,
                        b"%s:\r\n%s\r\n%s:\r\n%s\r\n%s:\t%s %s\r\n%s:\t%s %s\r\n%s:\t(null)\r\n%s:\t(null)\r\n%s:\t(null)\r\n%s:\t%s (%lu %s)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(subject) as *mut ::core::ffi::c_char,
                        info_1.lpszSubjectInfo,
                        core::ptr::addr_of_mut!(issuer) as *mut ::core::ffi::c_char,
                        info_1.lpszIssuerInfo,
                        core::ptr::addr_of_mut!(effective) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(start_date) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(start_time) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(expiration) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(expiry_date) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(expiry_time) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(protocol) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(signature) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(encryption) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(privacy) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(strength) as *mut ::core::ffi::c_char,
                        info_1.dwKeySize,
                        core::ptr::addr_of_mut!(bits) as *mut ::core::ffi::c_char,
                    ) as DWORD;
                } else {
                    err = ERROR_INSUFFICIENT_BUFFER as DWORD;
                    *size = 1 as DWORD;
                }

                LocalFree(info_1.lpszSubjectInfo as HLOCAL);
                LocalFree(info_1.lpszIssuerInfo as HLOCAL);
                LocalFree(info_1.lpszProtocolName as HLOCAL);
                LocalFree(info_1.lpszSignatureAlgName as HLOCAL);
                LocalFree(info_1.lpszEncryptionAlgName as HLOCAL);
                return err;
            }
            INTERNET_OPTION_CONNECT_TIMEOUT => {
                if (*size as usize) < ::core::mem::size_of::<ULONG>() as usize {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                *size = ::core::mem::size_of::<ULONG>() as DWORD;
                *(buffer as *mut ULONG) = (*hdr).connect_timeout;
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_REQUEST_FLAGS => {
                let mut flags: DWORD = 0 as DWORD;

                if (*size as usize) < ::core::mem::size_of::<DWORD>() as usize {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }

                if (*req).proxy.is_null() == false {
                    flags |= INTERNET_REQFLAG_VIA_PROXY as DWORD;
                }
                if (*req).status_code == 0 {
                    flags |= INTERNET_REQFLAG_NO_HEADERS as DWORD;
                }

                WINE_TRACE!("INTERNET_OPTION_REQUEST_FLAGS returning %lx\n", flags);

                *size = ::core::mem::size_of::<DWORD>() as DWORD;
                *(buffer as *mut DWORD) = flags;
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_ERROR_MASK => {
                WINE_TRACE!("INTERNET_OPTION_ERROR_MASK\n");
                if (*size as usize) < ::core::mem::size_of::<ULONG>() as usize {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                *(buffer as *mut ULONG) = (*hdr).ErrorMask;
                *size = ::core::mem::size_of::<ULONG>() as DWORD;
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_SERVER_CERT_CHAIN_CONTEXT => {
                WINE_TRACE!("INTERNET_OPTION_SERVER_CERT_CHAIN_CONTEXT\n");
                if (*size as usize) < ::core::mem::size_of::<PCCERT_CHAIN_CONTEXT>() as usize {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                if (*(*req).server).cert_chain.is_null() {
                    return ERROR_INTERNET_INCORRECT_HANDLE_STATE as DWORD;
                }
                *(buffer as *mut PCCERT_CHAIN_CONTEXT) =
                    CertDuplicateCertificateChain((*(*req).server).cert_chain as PCCERT_CHAIN_CONTEXT);
                *size = ::core::mem::size_of::<PCCERT_CHAIN_CONTEXT>() as DWORD;
                return ERROR_SUCCESS as DWORD;
            }
            _ => {
                break 's_855;
            }
        }
        let mut flags: DWORD = 0;
        if (*size as usize) < ::core::mem::size_of::<ULONG>() as usize {
            return ERROR_INSUFFICIENT_BUFFER as DWORD;
        }
        *size = ::core::mem::size_of::<DWORD>() as DWORD;
        flags = if is_valid_netconn((*req).netconn) != 0 {
            (*(*req).netconn).security_flags
        } else {
            (*req).security_flags | (*(*req).server).security_flags
        };
        *(buffer as *mut DWORD) = flags;
        WINE_TRACE!("INTERNET_OPTION_SECURITY_FLAGS %lx\n", flags);
        return ERROR_SUCCESS as DWORD;
    }
    return INET_QueryOption(hdr, option, buffer, size, unicode);
}

unsafe extern "C" fn HTTPREQ_SetOption(
    mut hdr: *mut object_header_t,
    mut option: DWORD,
    mut buffer: *mut ::core::ffi::c_void,
    mut size: DWORD,
) -> DWORD {
    let mut req: *mut http_request_t = hdr as *mut http_request_t;
    's_168: {
        match option {
            99 => {
                TRACE!("Undocumented option 99\n");
                if buffer.is_null() || size as usize != ::core::mem::size_of::<DWORD>() as usize {
                    return ERROR_INVALID_PARAMETER as DWORD;
                }
                if *(buffer as *mut DWORD) & !SECURITY_SET_MASK as DWORD != 0 {
                    return ERROR_INTERNET_OPTION_NOT_SETTABLE as DWORD;
                }
            }
            INTERNET_OPTION_SECURITY_FLAGS => {}
            INTERNET_OPTION_USERNAME => {
                free((*(*req).session).userName as *mut ::core::ffi::c_void);
                (*(*req).session).userName = wcsdup(buffer as *const wchar_t) as LPWSTR;
                if (*(*req).session).userName.is_null() {
                    return ERROR_OUTOFMEMORY as DWORD;
                }
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_PASSWORD => {
                free((*(*req).session).password as *mut ::core::ffi::c_void);
                (*(*req).session).password = wcsdup(buffer as *const wchar_t) as LPWSTR;
                if (*(*req).session).password.is_null() {
                    return ERROR_OUTOFMEMORY as DWORD;
                }
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_PROXY_USERNAME => {
                free((*(*(*req).session).appInfo).proxyUsername as *mut ::core::ffi::c_void);
                (*(*(*req).session).appInfo).proxyUsername =
                    wcsdup(buffer as *const wchar_t) as LPWSTR;
                if (*(*(*req).session).appInfo).proxyUsername.is_null() {
                    return ERROR_OUTOFMEMORY as DWORD;
                }
                return ERROR_SUCCESS as DWORD;
            }
            INTERNET_OPTION_PROXY_PASSWORD => {
                free((*(*(*req).session).appInfo).proxyPassword as *mut ::core::ffi::c_void);
                (*(*(*req).session).appInfo).proxyPassword =
                    wcsdup(buffer as *const wchar_t) as LPWSTR;
                if (*(*(*req).session).appInfo).proxyPassword.is_null() {
                    return ERROR_OUTOFMEMORY as DWORD;
                }
                return ERROR_SUCCESS as DWORD;
            }
            _ => {
                break 's_168;
            }
        }
        let mut flags: DWORD = 0;
        if buffer.is_null() || size as usize != ::core::mem::size_of::<DWORD>() as usize {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        flags = *(buffer as *mut DWORD);
        flags &= SECURITY_SET_MASK as DWORD;
        (*req).security_flags |= flags;
        if is_valid_netconn((*req).netconn) != 0 {
            (*(*req).netconn).security_flags |= flags;
        }
        return ERROR_SUCCESS as DWORD;
    }
    return INET_SetOption(hdr, option, buffer, size);
}

unsafe extern "C" fn commit_cache_entry(req: *mut http_request_t) {
    let mut header: *mut WCHAR = core::ptr::null_mut();
    let mut header_len: DWORD = 0;
    let mut res: BOOL = 0;

    CloseHandle((*req).hCacheFile);
    (*req).hCacheFile = core::ptr::null_mut();

    header = build_response_header(req, (TRUE) as BOOL);
    header_len = if !header.is_null() {
        lstrlenW(header as LPCWSTR) as DWORD
    } else {
        0
    };
    res = CommitUrlCacheEntryW(
        (*(*req).req_file).url as LPCWSTR,
        (*(*req).req_file).file_name as LPCWSTR,
        (*req).expires,
        (*req).last_modified,
        NORMAL_CACHE_ENTRY,
        header as LPWSTR,
        header_len,
        core::ptr::null_mut(),
        core::ptr::null(),
    );
    if res != 0 {
        (*(*req).req_file).is_committed = (TRUE as i32);
    } else {
        WARN!("CommitUrlCacheEntry failed: %lu\n", GetLastError());
    }
    free(header as *mut core::ffi::c_void);
}

unsafe extern "C" fn create_cache_entry(req: *mut http_request_t) {
    let mut file_name: [WCHAR; (MAX_PATH + 1) as _] = [0 as WCHAR; (MAX_PATH + 1) as _];
    let mut url: *mut WCHAR = core::ptr::null_mut();
    let mut b: BOOL = TRUE as BOOL;

    /* FIXME: We should free previous cache file earlier */
    if !(*req).req_file.is_null() {
        req_file_release((*req).req_file);
        (*req).req_file = core::ptr::null_mut();
    }
    if !(*req).hCacheFile.is_null() {
        CloseHandle((*req).hCacheFile);
        (*req).hCacheFile = core::ptr::null_mut();
    }

    if ((*req).hdr.dwFlags & INTERNET_FLAG_NO_CACHE_WRITE) != 0 {
        b = FALSE as BOOL;
    }

    if b != 0 {
        let mut header_idx: INT;

        EnterCriticalSection(core::ptr::addr_of_mut!((*req).headers_section));

        header_idx = HTTP_GetCustomHeaderIndex(req, RUSTCONV_WSTR_8608CDBEF6F5.as_ptr(), 0 as INT, FALSE as BOOL);
        if header_idx != -(1 as INT) {
            let mut ptr: *mut WCHAR;
            ptr = (*(*req).custHeaders.offset(header_idx as isize)).lpszValue as *mut WCHAR;
            while *ptr != 0 {
                let mut end: *mut WCHAR;

                while *ptr == (' ' as WCHAR) || *ptr == ('\t' as WCHAR) {
                    ptr = ptr.offset(1);
                }

                end = wcschr(ptr, (',' as WCHAR)) as *mut WCHAR;
                if end.is_null() {
                    end = ptr.offset(lstrlenW(ptr as LPCWSTR) as isize);
                }

                if wcsnicmp(ptr, RUSTCONV_WSTR_000DF753AB29.as_ptr(), ARRAY_SIZE!(RUSTCONV_WSTR_000DF753AB29) as usize - 1) == 0
                    || wcsnicmp(ptr, RUSTCONV_WSTR_D21BFAFB9C5C.as_ptr(), ARRAY_SIZE!(RUSTCONV_WSTR_D21BFAFB9C5C) as usize - 1) == 0
                {
                    b = FALSE as BOOL;
                    break;
                }

                ptr = end;
                if *ptr == (',' as WCHAR) {
                    ptr = ptr.offset(1);
                }
            }
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*req).headers_section));
    }

    if b == 0 {
        if ((*req).hdr.dwFlags & INTERNET_FLAG_NEED_FILE) == 0 {
            return;
        }

        FIXME!("INTERNET_FLAG_NEED_FILE is not supported correctly\n");
    }

    url = compose_request_url(req);
    if url.is_null() {
        WARN!("Could not get URL\n");
        return;
    }

    b = CreateUrlCacheEntryW(
        url as LPCWSTR,
        (if (*req).contentLength == !(0 as ULONGLONG) {
            0 as ULONGLONG
        } else {
            (*req).contentLength
        }) as DWORD,
        core::ptr::null::<WCHAR>(),
        core::ptr::addr_of_mut!(file_name) as LPWSTR,
        0 as DWORD,
    );
    if b == 0 {
        WARN!("Could not create cache entry: %08lx\n", GetLastError());
        return;
    }

    create_req_file(core::ptr::addr_of_mut!(file_name) as *mut WCHAR, core::ptr::addr_of_mut!((*req).req_file));
    (*(*req).req_file).url = url;
    (*req).content_pos = 0 as ULONGLONG;
    (*req).cache_size = 0 as ULONGLONG;

    (*req).hCacheFile = CreateFileW(
        core::ptr::addr_of_mut!(file_name) as *mut WCHAR as LPCWSTR,
        GENERIC_WRITE as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut(),
        CREATE_ALWAYS as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if (*req).hCacheFile == (INVALID_HANDLE_VALUE as HANDLE) {
        WARN!("Could not create file: %lu\n", GetLastError());
        (*req).hCacheFile = core::ptr::null_mut();
        return;
    }

    if (*req).read_size != 0 {
        let mut written: DWORD = 0;

        b = WriteFile(
            (*req).hCacheFile,
            (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).offset((*req).read_pos as isize) as LPCVOID,
            (*req).read_size,
            core::ptr::addr_of_mut!(written),
            core::ptr::null_mut(),
        );
        if b != 0 {
            (*req).cache_size = (*req).cache_size.wrapping_add(written as ULONGLONG);
        } else {
            FIXME!("WriteFile failed: %lu\n", GetLastError());
        }

        if (*(*(*req).data_stream).vtbl)
            .end_of_data
            .unwrap_unchecked()((*req).data_stream, req)
            != 0
        {
            commit_cache_entry(req);
        }
    }
}

unsafe extern "C" fn read_more_data(req: *mut http_request_t, mut maxlen: ::core::ffi::c_int) -> DWORD {
    let mut res: DWORD = 0;
    let mut len: ::core::ffi::c_int = 0;
    if (*req).read_pos != 0 {
        if (*req).read_size != 0 {
            memmove(
                core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE as *mut core::ffi::c_void,
                (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).offset((*req).read_pos as isize)
                    as *const core::ffi::c_void,
                (*req).read_size as usize,
            );
        }
        (*req).read_pos = 0 as DWORD;
    }
    if maxlen == -(1 as ::core::ffi::c_int) {
        maxlen = ::core::mem::size_of::<[BYTE; 8192]>() as ::core::ffi::c_int;
    }
    res = NETCON_recv(
        (*req).netconn,
        (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).offset((*req).read_size as isize)
            as *mut core::ffi::c_void,
        (maxlen as DWORD).wrapping_sub((*req).read_size) as usize,
        TRUE as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(len),
    );
    if res == ERROR_SUCCESS as DWORD {
        (*req).read_size = (*req).read_size.wrapping_add(len as DWORD);
    }
    return res;
}

unsafe extern "C" fn remove_data(req: *mut http_request_t, count: ::core::ffi::c_int) {
    (*req).read_size = (*req).read_size.wrapping_sub(count as DWORD);
    if (*req).read_size == 0 {
        (*req).read_pos = 0;
    } else {
        (*req).read_pos = (*req).read_pos.wrapping_add(count as DWORD);
    }
}

unsafe extern "C" fn read_line(req: *mut http_request_t, buffer: LPSTR, len: *mut DWORD) -> DWORD {
    let mut count: c_int;
    let mut bytes_read: c_int;
    let mut pos: c_int = 0;
    let mut res: DWORD;

    EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
    loop {
        let eol: *mut BYTE = memchr(
            (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).offset((*req).read_pos as isize)
                as *const c_void,
            '\n' as i32,
            (*req).read_size as usize,
        ) as *mut BYTE;

        if !eol.is_null() {
            count = eol.offset_from(
                (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).offset((*req).read_pos as isize),
            ) as c_int;
            bytes_read = count + 1;
        } else {
            bytes_read = (*req).read_size as c_int;
            count = bytes_read;
        }

        count = min!(count as DWORD, (*len).wrapping_sub(pos as DWORD)) as c_int;
        memcpy(
            buffer.offset(pos as isize) as *mut c_void,
            (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).offset((*req).read_pos as isize)
                as *const c_void,
            count as usize,
        );
        pos += count;
        remove_data(req, bytes_read);
        if !eol.is_null() {
            break;
        }

        res = read_more_data(req, -1);
        if res != 0 {
            WARN!("read failed %lu\n", res);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
            return res;
        }
        if (*req).read_size == 0 {
            *len = 0;
            TRACE!("returning empty string\n");
            LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
            return ERROR_SUCCESS;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));

    if (pos as DWORD) < *len {
        if pos != 0
            && *buffer.offset((pos - 1) as isize) as c_int == '\r' as c_int
        {
            pos -= 1;
        }
        *len = (pos + 1) as DWORD;
    }
    *buffer.offset((*len).wrapping_sub(1 as DWORD) as isize) =
        0 as CHAR;

    TRACE!("returning %s\n", debugstr_a(buffer as *const c_char));
    return ERROR_SUCCESS;
}

unsafe extern "C" fn end_of_read_data(req: *mut http_request_t) -> BOOL {
    return (!((*req).read_size != 0)
        && (*(*(*req).data_stream).vtbl)
            .end_of_data
            .unwrap_unchecked()((*req).data_stream, req) != 0) as i32;
}

unsafe extern "C" fn read_http_stream(req: *mut http_request_t, buf: *mut BYTE, size: DWORD, read: *mut DWORD, allow_blocking: BOOL) -> DWORD {
    let mut res: DWORD = 0;
    res = (*(*(*req).data_stream).vtbl)
        .read
        .unwrap_unchecked()((*req).data_stream, req, buf, size, read, allow_blocking);
    if res != ERROR_SUCCESS {
        *read = 0;
    }
    assert!(*read <= size);

    if !(*req).hCacheFile.is_null() {
        if *read != 0 {
            let mut bres: BOOL = 0;
            let mut written: DWORD = 0;
            bres = WriteFile(
                (*req).hCacheFile,
                buf as LPCVOID,
                *read,
                core::ptr::addr_of_mut!(written),
                core::ptr::null_mut(),
            );
            if bres != 0 {
                (*req).cache_size = (*req).cache_size.wrapping_add(written as ULONGLONG);
            } else {
                FIXME!("WriteFile failed: %lu\n", GetLastError());
            }
        }

        if (res == ERROR_SUCCESS && *read == 0)
            || (*(*(*req).data_stream).vtbl)
                .end_of_data
                .unwrap_unchecked()((*req).data_stream, req)
                != 0
        {
            commit_cache_entry(req);
        }
    }

    return res;
}

unsafe extern "C" fn refill_read_buffer(
    mut req: *mut http_request_t,
    mut allow_blocking: BOOL,
    mut read_bytes: *mut DWORD,
) -> DWORD {
    let mut res: DWORD = 0;
    let mut read: DWORD = 0;
    if (*req).read_size as usize == ::core::mem::size_of::<[BYTE; 8192]>() as usize {
        return ERROR_SUCCESS;
    }
    if (*req).read_pos != 0 {
        if (*req).read_size != 0 {
            memmove(
                &raw mut (*req).read_buf as *mut BYTE as *mut ::core::ffi::c_void,
                (&raw mut (*req).read_buf as *mut BYTE).offset((*req).read_pos as isize)
                    as *const ::core::ffi::c_void,
                (*req).read_size as size_t,
            );
        }
        (*req).read_pos = 0;
    }
    res = read_http_stream(
        req,
        (&raw mut (*req).read_buf as *mut BYTE).offset((*req).read_size as isize),
        (::core::mem::size_of::<[BYTE; 8192]>() as usize).wrapping_sub((*req).read_size as usize)
            as DWORD,
        &raw mut read,
        allow_blocking,
    );
    if res != ERROR_SUCCESS {
        return res;
    }
    (*req).read_size = (*req).read_size.wrapping_add(read);
    WINE_TRACE!("read %lu bytes, read_size %lu\n", read, (*req).read_size);
    if !read_bytes.is_null() {
        *read_bytes = read;
    }
    return res;
}

unsafe extern "C" fn netconn_end_of_data(
    stream: *mut data_stream_t,
    req: *mut http_request_t,
) -> BOOL {
    let netconn_stream: *mut netconn_stream_t = stream as *mut netconn_stream_t;
    return ((*netconn_stream).content_read == (*netconn_stream).content_length
        || is_valid_netconn((*req).netconn) == 0) as i32;
}

unsafe extern "C" fn netconn_read(stream: *mut data_stream_t, req: *mut http_request_t, buf: *mut BYTE, size: DWORD, read: *mut DWORD, allow_blocking: BOOL) -> DWORD {
    let mut netconn_stream: *mut netconn_stream_t = stream as *mut netconn_stream_t;
    let mut res: DWORD = ERROR_SUCCESS;
    let mut ret: ::core::ffi::c_int = 0;
    let mut size = size;

    size = min!(
        size as ULONGLONG,
        (*netconn_stream).content_length.wrapping_sub((*netconn_stream).content_read),
    ) as DWORD;

    if size != 0 && is_valid_netconn((*req).netconn) != 0 {
        res = NETCON_recv(
            (*req).netconn,
            buf as *mut ::core::ffi::c_void,
            size as size_t,
            allow_blocking,
            &raw mut ret,
        );
        if res == ERROR_SUCCESS {
            if ret == 0 {
                (*netconn_stream).content_length = (*netconn_stream).content_read;
            }
            (*netconn_stream).content_read = (*netconn_stream)
                .content_read
                .wrapping_add(ret as ULONGLONG);
        }
    }

    WINE_TRACE!("res %lu read %u bytes\n", res, ret);

    *read = ret as DWORD;
    return res;
}

unsafe extern "C" fn netconn_drain_content(
    mut stream: *mut data_stream_t,
    mut req: *mut http_request_t,
    mut allow_blocking: BOOL,
) -> DWORD {
    let mut netconn_stream: *mut netconn_stream_t = stream as *mut netconn_stream_t;
    let mut buf: [BYTE; 1024] = [0; 1024];
    let mut len: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut size: size_t = 0;

    if (*netconn_stream).content_length == !0 {
        return WSAEISCONN as DWORD;
    }

    while (*netconn_stream).content_read < (*netconn_stream).content_length {
        size = min!(
            core::mem::size_of::<[BYTE; 1024]>() as size_t,
            ((*netconn_stream).content_length - (*netconn_stream).content_read) as size_t,
        );
        res = NETCON_recv(
            (*req).netconn,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *mut ::core::ffi::c_void,
            size,
            allow_blocking,
            core::ptr::addr_of_mut!(len),
        ) as ::core::ffi::c_int;
        if res != 0 {
            return res as DWORD;
        }
        if len == 0 {
            return WSAECONNABORTED as DWORD;
        }

        (*netconn_stream).content_read += len as ULONGLONG;
    }

    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn netconn_destroy(stream: *mut data_stream_t) {}

unsafe extern "C" fn next_chunked_data_char(stream: *mut chunked_stream_t) -> c_char {
    ASSERT!((*stream).buf_size != 0);

    (*stream).buf_size -= 1;
    let fresh = (*stream).buf_pos;
    (*stream).buf_pos = (*stream).buf_pos.wrapping_add(1);
    return (*stream).buf[fresh as usize] as c_char;
}

unsafe extern "C" fn chunked_end_of_data(
    stream: *mut data_stream_t,
    req: *mut http_request_t,
) -> BOOL {
    let chunked_stream: *mut chunked_stream_t = stream as *mut chunked_stream_t;
    match ((*chunked_stream).state as ::core::ffi::c_uint) as i32 {
        CHUNKED_STREAM_STATE_DISCARD_EOL_AT_END | CHUNKED_STREAM_STATE_END_OF_STREAM | CHUNKED_STREAM_STATE_ERROR => {
            return (TRUE) as BOOL;
        }
        _ => {
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn chunked_read(
    stream: *mut data_stream_t,
    req: *mut http_request_t,
    buf: *mut BYTE,
    mut size: DWORD,
    read: *mut DWORD,
    mut allow_blocking: BOOL,
) -> DWORD {
    let chunked_stream: *mut chunked_stream_t = stream as *mut chunked_stream_t;
    let mut ret_read: DWORD = 0;
    let mut res: DWORD = ERROR_SUCCESS;
    let mut continue_read: BOOL = (TRUE as i32);
    let mut read_bytes: i32 = 0;
    let mut ch: ::core::ffi::c_char = 0;

    loop {
        'body: {
            /* Ensure that we have data in the buffer for states that need it. */
            if (*chunked_stream).buf_size == 0 {
                let mut blocking_read: BOOL = allow_blocking;
                let st1 = (*chunked_stream).state;
                if st1 == CHUNKED_STREAM_STATE_DISCARD_EOL_AT_END
                    || st1 == CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_SIZE
                    || st1 == CHUNKED_STREAM_STATE_READING_CHUNK_SIZE
                    || st1 == CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_DATA
                {
                    if st1 == CHUNKED_STREAM_STATE_DISCARD_EOL_AT_END || st1 == CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_SIZE {
                        /* never allow blocking after 0 chunk size */
                        if (*chunked_stream).chunk_size == 0 {
                            blocking_read = (FALSE as i32);
                        }
                        /* fall through */
                    }
                    (*chunked_stream).buf_pos = 0;
                    res = NETCON_recv(
                        (*req).netconn,
                        core::ptr::addr_of_mut!((*chunked_stream).buf) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<[BYTE; 8192]>(),
                        blocking_read,
                        core::ptr::addr_of_mut!(read_bytes),
                    );
                    if res == ERROR_SUCCESS && read_bytes != 0 {
                        (*chunked_stream).buf_size =
                            (*chunked_stream).buf_size.wrapping_add(read_bytes as DWORD);
                    } else if res == WSAEWOULDBLOCK {
                        if ret_read != 0 || allow_blocking != 0 {
                            res = ERROR_SUCCESS;
                        }
                        continue_read = (FALSE as i32);
                        break 'body;
                    } else {
                        (*chunked_stream).state = CHUNKED_STREAM_STATE_ERROR;
                    }
                }
            }

            let st = (*chunked_stream).state;
            'sw2: {
                if st == CHUNKED_STREAM_STATE_READING_CHUNK_SIZE {
                    ch = next_chunked_data_char(chunked_stream);

                    if ch as i32 >= '0' as i32 && ch as i32 <= '9' as i32 {
                        (*chunked_stream).chunk_size = (*chunked_stream)
                            .chunk_size
                            .wrapping_mul(16 as DWORD)
                            .wrapping_add(ch as DWORD)
                            .wrapping_sub('0' as i32 as DWORD);
                    } else if ch as i32 >= 'a' as i32 && ch as i32 <= 'f' as i32 {
                        (*chunked_stream).chunk_size = (*chunked_stream)
                            .chunk_size
                            .wrapping_mul(16 as DWORD)
                            .wrapping_add(ch as DWORD)
                            .wrapping_sub('a' as i32 as DWORD)
                            .wrapping_add(10 as DWORD);
                    } else if ch as i32 >= 'A' as i32 && ch as i32 <= 'F' as i32 {
                        (*chunked_stream).chunk_size = (*chunked_stream)
                            .chunk_size
                            .wrapping_mul(16 as DWORD)
                            .wrapping_add(ch as DWORD)
                            .wrapping_sub('A' as i32 as DWORD)
                            .wrapping_add(10 as DWORD);
                    } else if ch as i32 == ';' as i32
                        || ch as i32 == '\r' as i32
                        || ch as i32 == '\n' as i32
                    {
                        (*chunked_stream).buf_size = (*chunked_stream).buf_size.wrapping_add(1);
                        (*chunked_stream).buf_pos = (*chunked_stream).buf_pos.wrapping_sub(1);
                        if (*req).contentLength == !(0 as i32) as ULONGLONG {
                            (*req).contentLength = (*chunked_stream).chunk_size as ULONGLONG;
                        } else {
                            (*req).contentLength = (*req)
                                .contentLength
                                .wrapping_add((*chunked_stream).chunk_size as ULONGLONG);
                        }
                        (*chunked_stream).state = CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_SIZE;
                    }
                } else if st == CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_SIZE {
                    ch = next_chunked_data_char(chunked_stream);
                    if ch as i32 == '\n' as i32 {
                        (*chunked_stream).state = if (*chunked_stream).chunk_size != 0 {
                            CHUNKED_STREAM_STATE_READING_CHUNK
                        } else {
                            CHUNKED_STREAM_STATE_DISCARD_EOL_AT_END
                        };
                    } else if ch as i32 != '\r' as i32 {
                        WARN!("unexpected char '%c'\n", ch as i32);
                    }
                } else if st == CHUNKED_STREAM_STATE_READING_CHUNK {
                    assert!((((*chunked_stream).chunk_size as i32) != 0));
                    if size == 0 {
                        continue_read = (FALSE as i32);
                        break 'sw2;
                    }
                    read_bytes = min!(size, (*chunked_stream).chunk_size) as i32;

                    if (*chunked_stream).buf_size != 0 {
                        if read_bytes as DWORD > (*chunked_stream).buf_size {
                            read_bytes = (*chunked_stream).buf_size as i32;
                        }

                        memcpy(
                            buf.offset(ret_read as isize) as *mut ::core::ffi::c_void,
                            (core::ptr::addr_of_mut!((*chunked_stream).buf) as *mut BYTE)
                                .offset((*chunked_stream).buf_pos as isize)
                                as *const ::core::ffi::c_void,
                            read_bytes as usize,
                        );
                        (*chunked_stream).buf_pos =
                            (*chunked_stream).buf_pos.wrapping_add(read_bytes as DWORD);
                        (*chunked_stream).buf_size =
                            (*chunked_stream).buf_size.wrapping_sub(read_bytes as DWORD);
                    } else {
                        res = NETCON_recv(
                            (*req).netconn,
                            (buf as *mut ::core::ffi::c_char).offset(ret_read as isize)
                                as *mut ::core::ffi::c_void,
                            read_bytes as usize,
                            allow_blocking,
                            core::ptr::addr_of_mut!(read_bytes),
                        );
                        if res != ERROR_SUCCESS {
                            continue_read = (FALSE as i32);
                            break 'sw2;
                        }

                        if read_bytes == 0 {
                            (*chunked_stream).state = CHUNKED_STREAM_STATE_ERROR;
                            break 'body;
                        }
                    }

                    (*chunked_stream).chunk_size =
                        (*chunked_stream).chunk_size.wrapping_sub(read_bytes as DWORD);
                    size = size.wrapping_sub(read_bytes as DWORD);
                    ret_read = ret_read.wrapping_add(read_bytes as DWORD);
                    if (*chunked_stream).chunk_size == 0 {
                        (*chunked_stream).state = CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_DATA;
                    }
                    allow_blocking = (FALSE as i32);
                } else if st == CHUNKED_STREAM_STATE_DISCARD_EOL_AFTER_DATA {
                    ch = next_chunked_data_char(chunked_stream);
                    if ch as i32 == '\n' as i32 {
                        (*chunked_stream).state = CHUNKED_STREAM_STATE_READING_CHUNK_SIZE;
                    } else if ch as i32 != '\r' as i32 {
                        WARN!("unexpected char '%c'\n", ch as i32);
                    }
                } else if st == CHUNKED_STREAM_STATE_DISCARD_EOL_AT_END {
                    ch = next_chunked_data_char(chunked_stream);
                    if ch as i32 == '\n' as i32 {
                        (*chunked_stream).state = CHUNKED_STREAM_STATE_END_OF_STREAM;
                    } else if ch as i32 != '\r' as i32 {
                        WARN!("unexpected char '%c'\n", ch as i32);
                    }
                } else if st == CHUNKED_STREAM_STATE_END_OF_STREAM || st == CHUNKED_STREAM_STATE_ERROR {
                    continue_read = (FALSE as i32);
                }
            }
        }
        if !(continue_read != 0) {
            break;
        }
    }

    if ret_read != 0 {
        res = ERROR_SUCCESS;
    }
    if res != ERROR_SUCCESS {
        return res;
    }

    *read = ret_read;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn chunked_drain_content(stream: *mut data_stream_t, req: *mut http_request_t, allow_blocking: BOOL) -> DWORD {
    let chunked_stream: *mut chunked_stream_t = stream as *mut chunked_stream_t;
    let mut buf: [BYTE; 1024] = [0; 1024];
    let mut size: DWORD = core::mem::zeroed();
    let mut res: DWORD;

    while (*chunked_stream).state as ::core::ffi::c_uint != CHUNKED_STREAM_STATE_END_OF_STREAM as ::core::ffi::c_uint
        && (*chunked_stream).state as ::core::ffi::c_uint != CHUNKED_STREAM_STATE_ERROR as ::core::ffi::c_uint
    {
        res = chunked_read(stream, req, buf.as_mut_ptr(), core::mem::size_of::<[BYTE; 1024]>() as DWORD, &mut size as *mut DWORD, allow_blocking);
        if res != ERROR_SUCCESS as DWORD {
            return res;
        }
    }

    if (*chunked_stream).state as ::core::ffi::c_uint != CHUNKED_STREAM_STATE_END_OF_STREAM as ::core::ffi::c_uint {
        return ERROR_NO_DATA as DWORD;
    }
    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn chunked_destroy(stream: *mut data_stream_t) {
    let chunked_stream: *mut chunked_stream_t = stream as *mut chunked_stream_t;
    free(chunked_stream as *mut core::ffi::c_void);
}

unsafe extern "C" fn set_content_length(request: *mut http_request_t) -> DWORD {
    let mut contentLength: [WCHAR; 32] = [0; 32];
    let mut encoding: [WCHAR; 20] = [0; 20];
    let mut size: DWORD;

    if (*request).status_code == HTTP_STATUS_NO_CONTENT || (*request).status_code == HTTP_STATUS_NOT_MODIFIED ||
       // C: `!wcscmp(request->verb, L"HEAD")`: a HEAD response has no body. The translation
       // had `!= 0`, zeroing the content length of every request that is NOT a HEAD.
       wcscmp((*request).verb as *const WCHAR, RUSTCONV_WSTR_243FB8942E24.as_ptr()) == 0
    {
        if HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_ED17B3000797.as_ptr(), 0, (FALSE) as BOOL) == -1 ||
            wcscmp((*request).verb as *const WCHAR, RUSTCONV_WSTR_243FB8942E24.as_ptr()) == 0
        {
            (*request).read_size = 0;
        }
        (*request).netconn_stream.content_length = 0;
        (*request).contentLength = (*request).netconn_stream.content_length;
        return ERROR_SUCCESS;
    }

    size = core::mem::size_of::<[WCHAR; 32]>() as DWORD;
    if HTTP_HttpQueryInfoW(request, HTTP_QUERY_CONTENT_LENGTH,
                            core::ptr::addr_of_mut!(contentLength) as LPVOID,
                            core::ptr::addr_of_mut!(size),
                            core::ptr::null_mut()) != ERROR_SUCCESS ||
        StrToInt64ExW(core::ptr::addr_of_mut!(contentLength) as LPCWSTR, STIF_DEFAULT,
                               core::ptr::addr_of_mut!((*request).contentLength) as *mut LONGLONG) == 0
    {
        (*request).contentLength = !0;
    }

    (*request).netconn_stream.content_length = (*request).contentLength;
    (*request).netconn_stream.content_read = (*request).read_size as ULONGLONG;

    size = core::mem::size_of::<[WCHAR; 20]>() as DWORD;
    if HTTP_HttpQueryInfoW(request, HTTP_QUERY_TRANSFER_ENCODING, core::ptr::addr_of_mut!(encoding) as LPVOID,
                              core::ptr::addr_of_mut!(size), core::ptr::null_mut()) == ERROR_SUCCESS &&
        wcsicmp(core::ptr::addr_of_mut!(encoding) as *mut WCHAR, RUSTCONV_WSTR_D95F12DF0342.as_ptr()) == 0
    {
        let mut chunked_stream: *mut chunked_stream_t;

        chunked_stream = malloc(core::mem::size_of::<chunked_stream_t>() as size_t) as *mut chunked_stream_t;
        if chunked_stream.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        (*chunked_stream).data_stream.vtbl = core::ptr::addr_of!(chunked_stream_vtbl) as _;
        (*chunked_stream).buf_pos = 0;
        (*chunked_stream).buf_size = (*chunked_stream).buf_pos;
        (*chunked_stream).chunk_size = 0;
        (*chunked_stream).state = CHUNKED_STREAM_STATE_READING_CHUNK_SIZE;

        if (*request).read_size != 0 {
            memcpy(
                core::ptr::addr_of_mut!((*chunked_stream).buf) as *mut BYTE as *mut core::ffi::c_void,
                (core::ptr::addr_of_mut!((*request).read_buf) as *mut BYTE).offset((*request).read_pos as isize) as *const core::ffi::c_void,
                (*request).read_size as size_t,
            );
            (*chunked_stream).buf_size = (*request).read_size;
            (*request).read_pos = 0;
            (*request).read_size = (*request).read_pos;
        }

        (*request).data_stream = core::ptr::addr_of_mut!((*chunked_stream).data_stream);
        (*request).contentLength = !0;
    }

    if (*request).hdr.decoding != 0 {
        let mut encoding_idx: core::ffi::c_int;

        EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));

        encoding_idx = HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_D30AEB28D4A2.as_ptr(), 0, (FALSE) as BOOL);
        if encoding_idx != -1 {
            if wcsicmp((*(*request).custHeaders.offset(encoding_idx as isize)).lpszValue as *const WCHAR, RUSTCONV_WSTR_0F57306A5DA6.as_ptr()) == 0 {
                HTTP_DeleteCustomHeader(request, encoding_idx as DWORD);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                return init_gzip_stream(request, (TRUE) as BOOL);
            }
            if wcsicmp((*(*request).custHeaders.offset(encoding_idx as isize)).lpszValue as *const WCHAR, RUSTCONV_WSTR_2F260E25B902.as_ptr()) == 0 {
                HTTP_DeleteCustomHeader(request, encoding_idx as DWORD);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                return init_gzip_stream(request, (FALSE) as BOOL);
            }
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn send_request_complete(req: *mut http_request_t, result: DWORD_PTR, error: DWORD) {
    let mut iar: INTERNET_ASYNC_RESULT = core::mem::zeroed();

    iar.dwResult = result;
    iar.dwError = error;

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*req).hdr),
        (*req).hdr.dwContext,
        INTERNET_STATUS_REQUEST_COMPLETE,
        core::ptr::addr_of_mut!(iar) as LPVOID,
        core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
    );
}

unsafe extern "C" fn HTTP_ReceiveRequestData(req: *mut http_request_t) {
    let mut res: DWORD = 0;
    let mut read: DWORD = 0 as DWORD;

    EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));

    res = refill_read_buffer(req, (FALSE) as BOOL, core::ptr::addr_of_mut!(read));
    if res == ERROR_SUCCESS {
        read = read.wrapping_add((*req).read_size);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));

    if res != WSAEWOULDBLOCK && (res != ERROR_SUCCESS || read == 0) {
        WARN!("res %lu read %lu, closing connection\n", res, read);
        http_release_netconn(req, (FALSE) as BOOL);
    }

    if res != ERROR_SUCCESS && res != WSAEWOULDBLOCK {
        send_request_complete(req, 0, res);
        return;
    }

    send_request_complete(
        req,
        if ((*(*req).session).hdr.dwInternalFlags & INET_OPENURL) != 0 {
            (*req).hdr.hInternet as DWORD_PTR
        } else {
            1 as DWORD_PTR
        },
        0,
    );
}

unsafe extern "C" fn read_req_file(req: *mut http_request_t, buffer: *mut BYTE, size: DWORD, read: *mut DWORD, allow_blocking: BOOL) -> DWORD {
    let mut ret_read: DWORD = 0;
    let mut res: DWORD;
    let mut off: LARGE_INTEGER = core::mem::zeroed();
    let mut buf: [BYTE; 1024] = [0; 1024];

    while (*req).content_pos > (*req).cache_size {
        res = read_http_stream(
            req,
            core::ptr::addr_of_mut!(buf) as *mut BYTE,
            min!(
                core::mem::size_of::<[BYTE; 1024]>() as DWORD,
                ((*req).content_pos.wrapping_sub((*req).cache_size)) as u32,
            ),
            core::ptr::addr_of_mut!(ret_read),
            allow_blocking,
        );
        if res != ERROR_SUCCESS {
            return res;
        }
        if ret_read == 0 {
            *read = 0;
            return ERROR_SUCCESS;
        }
    }

    if (*req).content_pos < (*req).cache_size {
        off.QuadPart = (*req).content_pos as LONGLONG;
        if SetFilePointerEx(
            (*(*req).req_file).file_handle,
            off,
            core::ptr::null_mut::<LARGE_INTEGER>(),
            FILE_BEGIN as DWORD,
        ) == 0
        {
            return GetLastError();
        }
        if ReadFile(
            (*(*req).req_file).file_handle,
            buffer as PVOID,
            size,
            core::ptr::addr_of_mut!(ret_read),
            core::ptr::null_mut::<OVERLAPPED>(),
        ) == 0
        {
            return GetLastError();
        }
    }

    *read = ret_read;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn HTTPREQ_Read(req: *mut http_request_t, buffer: *mut c_void, size: DWORD, read: *mut DWORD, allow_blocking: BOOL) -> DWORD {
    let mut current_read: DWORD = 0;
    let mut ret_read: DWORD = 0;
    let mut res: DWORD = ERROR_SUCCESS;
    let mut allow_blocking = allow_blocking;

    EnterCriticalSection(&raw mut (*req).read_section);

    if (*req).read_size != 0 {
        ret_read = min!(size, (*req).read_size);
        memcpy(
            buffer,
            (&raw mut (*req).read_buf as *mut BYTE).offset((*req).read_pos as isize) as *const c_void,
            ret_read as usize,
        );
        (*req).read_size = (*req).read_size.wrapping_sub(ret_read);
        (*req).read_pos = (*req).read_pos.wrapping_add(ret_read);
        (*req).content_pos = (*req).content_pos.wrapping_add(ret_read as ULONGLONG);
        allow_blocking = (FALSE as i32);
    }

    if ret_read < size {
        res = read_http_stream(
            req,
            (buffer as *mut BYTE).offset(ret_read as isize),
            size.wrapping_sub(ret_read),
            &raw mut current_read,
            allow_blocking,
        );
        if res == ERROR_SUCCESS {
            ret_read = ret_read.wrapping_add(current_read);
            (*req).content_pos = (*req).content_pos.wrapping_add(current_read as ULONGLONG);
        } else if res == WSAEWOULDBLOCK && ret_read != 0 {
            res = ERROR_SUCCESS;
        }
    }

    LeaveCriticalSection(&raw mut (*req).read_section);

    *read = ret_read;

    if res != WSAEWOULDBLOCK {
        if res != ERROR_SUCCESS {
            http_release_netconn(req, (FALSE) as BOOL);
        } else if ret_read == 0 && drain_content(req, (FALSE) as BOOL) == ERROR_SUCCESS {
            http_release_netconn(req, (TRUE) as BOOL);
        }
    }

    return res;
}

unsafe extern "C" fn drain_content(req: *mut http_request_t, blocking: BOOL) -> DWORD {
    let mut res: DWORD;

    if is_valid_netconn((*req).netconn) == 0 {
        return ERROR_NO_DATA;
    }

    if wcscmp((*req).verb as *const u16, RUSTCONV_WSTR_243FB8942E24.as_ptr() as *const u16) == 0 {
        return ERROR_SUCCESS;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
    // The C calls vtbl->drain_content unconditionally, which faults if either pointer is NULL. Every
    // data_stream_vtbl_t in this file sets drain_content, so the None arm is not reached in practice; it
    // reports "no data" instead of dereferencing NULL.
    res = match (*(*req).data_stream).vtbl.as_ref().and_then(|vtbl| vtbl.drain_content) {
        Some(drain) => drain((*req).data_stream, req, blocking),
        None => ERROR_NO_DATA,
    };
    LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
    return res;
}

unsafe extern "C" fn async_read_file_proc(hdr: *mut task_header_t) {
    let task: *mut read_file_task_t = hdr as *mut read_file_task_t;
    let req: *mut http_request_t = (*task).hdr.hdr as *mut http_request_t;
    let mut res: DWORD = ERROR_SUCCESS;
    let mut read: DWORD = (*task).read_pos;
    let mut complete_arg: DWORD = 0;

    if !(*req).req_file.is_null() && !(*(*req).req_file).file_handle.is_null() {
        let mut ret: DWORD = 0;
        let mut ret_read: DWORD = 0;
        let mut buf: [BYTE; 1024] = [0; 1024];
        while (*req).content_pos > (*req).cache_size {
            ret = read_http_stream(
                req,
                core::ptr::addr_of_mut!(buf) as *mut BYTE,
                min!(
                    core::mem::size_of::<[BYTE; 1024]>() as DWORD,
                    ((*req).content_pos.wrapping_sub((*req).cache_size)) as u32,
                ),
                core::ptr::addr_of_mut!(ret_read),
                (TRUE) as BOOL,
            );
            if ret != ERROR_SUCCESS || ret_read == 0 {
                break;
            }
        }
    }

    if !(*task).buf.is_null() {
        let mut read_bytes: DWORD = 0;
        while read < (*task).size {
            res = HTTPREQ_Read(
                req,
                ((*task).buf as *mut core::ffi::c_char).add(read as usize) as *mut core::ffi::c_void,
                (*task).size.wrapping_sub(read),
                core::ptr::addr_of_mut!(read_bytes),
                (TRUE) as BOOL,
            );
            if res != ERROR_SUCCESS || read_bytes == 0 {
                break;
            }
            read = read.wrapping_add(read_bytes);
        }
    } else {
        EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
        res = refill_read_buffer(req, (TRUE) as BOOL, core::ptr::addr_of_mut!(read));
        LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));

        if !(*task).ret_read.is_null() {
            complete_arg = read; /* QueryDataAvailable reports read bytes in request complete notification */
        }
        if res != ERROR_SUCCESS || read == 0 {
            http_release_netconn(
                req,
                (drain_content(req, (FALSE) as BOOL) == ERROR_SUCCESS) as i32,
            );
        }
    }

    if !(*task).ret_read.is_null() {
        *(*task).ret_read = read;
    }

    /* FIXME: We should report bytes transferred before decoding content. */
    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*req).hdr),
        (*req).hdr.dwContext,
        INTERNET_STATUS_RESPONSE_RECEIVED,
        core::ptr::addr_of_mut!(read) as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    );

    if res != ERROR_SUCCESS {
        complete_arg = res;
    }
    send_request_complete(
        req,
        (res == ERROR_SUCCESS) as i32 as DWORD_PTR,
        complete_arg,
    );
}

unsafe extern "C" fn async_read(req: *mut http_request_t, buf: *mut core::ffi::c_void, size: DWORD, read_pos: DWORD, ret_read: *mut DWORD) -> DWORD {
    let mut task: *mut read_file_task_t = core::ptr::null_mut::<read_file_task_t>();

    task = alloc_async_task(
        core::ptr::addr_of_mut!((*req).hdr),
        Some(async_read_file_proc as unsafe extern "C" fn(*mut task_header_t) -> ()),
        core::mem::size_of::<read_file_task_t>() as size_t,
    ) as *mut read_file_task_t;
    if task.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    (*task).buf = buf;
    (*task).size = size;
    (*task).read_pos = read_pos;
    (*task).ret_read = ret_read;

    INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr));
    return ERROR_IO_PENDING;
}

unsafe extern "C" fn HTTPREQ_SetFilePointer(hdr: *mut object_header_t, lDistanceToMove: LONG, dwMoveContext: DWORD) -> DWORD {
    let mut req: *mut http_request_t = hdr as *mut http_request_t;
    let mut res: DWORD = INVALID_SET_FILE_POINTER;
    let mut err: DWORD = ERROR_SUCCESS;

    if (*req).hdr.dwFlags & (INTERNET_FLAG_DONT_CACHE | INTERNET_FLAG_NO_CACHE_WRITE) != 0 {
        SetLastError(ERROR_INTERNET_INVALID_OPERATION);
        return INVALID_SET_FILE_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));

    match dwMoveContext {
        FILE_BEGIN => {
            res = lDistanceToMove as DWORD;
        }
        FILE_CURRENT => {
            if (*req).content_pos != 0 && lDistanceToMove < 0 {
                err = ERROR_NEGATIVE_SEEK;
            } else {
                res = (*req).content_pos.wrapping_add(lDistanceToMove as ULONGLONG) as DWORD;
            }
        }
        FILE_END => {
            FIXME!("dwMoveContext FILE_END not implemented\n");
            err = ERROR_INTERNET_INVALID_OPERATION;
        }
        _ => {
            err = ERROR_INTERNET_INVALID_OPERATION;
        }
    }

    if err == ERROR_SUCCESS {
        (*req).content_pos = res as ULONGLONG;
        (*req).read_size = 0 as DWORD;
        (*req).read_pos = (*req).read_size;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
    SetLastError(err);
    return res;
}

unsafe extern "C" fn HTTPREQ_ReadFile(hdr: *mut object_header_t, buf: *mut ::core::ffi::c_void, size: DWORD, ret_read: *mut DWORD, flags: DWORD, context: DWORD_PTR) -> DWORD {
    let mut req: *mut http_request_t = hdr as *mut http_request_t;
    let mut res: DWORD = ERROR_SUCCESS as DWORD;
    let mut read: DWORD = 0 as DWORD;
    let mut cread: DWORD = 0;
    let mut error: DWORD = ERROR_SUCCESS as DWORD;
    let mut allow_blocking: BOOL = 0;
    let mut notify_received: BOOL = FALSE as BOOL;
    WINE_TRACE!("(%p %p %lu %lx)\n", req, buf, size, flags);
    if flags & !(IRF_ASYNC as DWORD | IRF_NO_WAIT as DWORD) != 0 {
        FIXME!("these dwFlags aren't implemented: 0x%lx\n", flags & !(IRF_ASYNC as DWORD | IRF_NO_WAIT as DWORD));
    }
    allow_blocking = ((((*(*(*req).session).appInfo).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD)) == 0)) as BOOL;
    if allow_blocking != 0 || TryEnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section)) != 0 {
        if allow_blocking != 0 {
            EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
        }
        if (*hdr).dwError == ERROR_SUCCESS as DWORD {
            (*hdr).dwError = INTERNET_HANDLE_IN_USE as DWORD;
        } else if (*hdr).dwError == INTERNET_HANDLE_IN_USE as DWORD {
            (*hdr).dwError = ERROR_INTERNET_INTERNAL_ERROR as DWORD;
        }
        if (*req).read_size != 0 {
            read = if size < (*req).read_size { size } else { (*req).read_size };
            // min(size, req->read_size) above
            memcpy(
                buf,
                (core::ptr::addr_of_mut!((*req).read_buf) as *mut BYTE).add((*req).read_pos as usize) as *const ::core::ffi::c_void,
                read as usize,
            );
            (*req).read_size = (*req).read_size.wrapping_sub(read);
            (*req).read_pos = (*req).read_pos.wrapping_add(read);
            (*req).content_pos = (*req).content_pos.wrapping_add(read as ULONGLONG);
        }
        if read < size && !(*req).req_file.is_null() && !(*(*req).req_file).file_handle.is_null() {
            res = read_req_file(
                req,
                (buf as *mut BYTE).add(read as usize),
                size.wrapping_sub(read),
                core::ptr::addr_of_mut!(cread),
                allow_blocking,
            );
            if res == ERROR_SUCCESS as DWORD {
                read = read.wrapping_add(cread);
                (*req).content_pos = (*req).content_pos.wrapping_add(cread as ULONGLONG);
            }
        }
        if res == ERROR_SUCCESS as DWORD
            && read < size
            && (read == 0 || !(flags & IRF_NO_WAIT as DWORD == 0 && false) && !(flags & IRF_NO_WAIT as DWORD != 0))
            && end_of_read_data(req) == 0
        {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
            INTERNET_SendCallback(
                core::ptr::addr_of_mut!((*req).hdr),
                (*req).hdr.dwContext,
                INTERNET_STATUS_RECEIVING_RESPONSE as DWORD,
                core::ptr::null_mut(),
                0 as DWORD,
            );
            EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
            notify_received = TRUE as BOOL;

            while read < size {
                res = HTTPREQ_Read(
                    req,
                    (buf as *mut ::core::ffi::c_char).add(read as usize) as *mut ::core::ffi::c_void,
                    size.wrapping_sub(read),
                    core::ptr::addr_of_mut!(cread),
                    allow_blocking,
                );
                read = read.wrapping_add(cread);
                if res != ERROR_SUCCESS as DWORD || cread == 0 {
                    break;
                }
            }
        }
        if (*hdr).dwError == INTERNET_HANDLE_IN_USE as DWORD {
            (*hdr).dwError = ERROR_SUCCESS as DWORD;
        } else {
            error = (*hdr).dwError;
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
    } else {
        res = WSAEWOULDBLOCK as DWORD;
    }
    if res == WSAEWOULDBLOCK as DWORD {
        if !(flags & IRF_NO_WAIT as DWORD != 0) {
            return async_read(req, buf, size, read, ret_read);
        }
        if read == 0 {
            return async_read(
                req,
                core::ptr::null_mut(),
                0 as DWORD,
                0 as DWORD,
                core::ptr::null_mut(),
            );
        }
        res = ERROR_SUCCESS as DWORD;
    }
    *ret_read = read;
    if res != ERROR_SUCCESS as DWORD {
        return res;
    }
    if notify_received != 0 {
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*req).hdr),
            (*req).hdr.dwContext,
            INTERNET_STATUS_RESPONSE_RECEIVED as DWORD,
            core::ptr::addr_of_mut!(read) as LPVOID,
            core::mem::size_of::<DWORD>() as DWORD,
        );
    }
    error
}

unsafe extern "C" fn HTTPREQ_WriteFile(hdr: *mut object_header_t, buffer: *const core::ffi::c_void, size: DWORD, written: *mut DWORD) -> DWORD {
    let mut res: DWORD = 0;
    let mut request: *mut http_request_t = hdr as *mut http_request_t;
    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*request).hdr),
        (*request).hdr.dwContext,
        INTERNET_STATUS_SENDING_REQUEST as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
    );
    *written = 0 as DWORD;
    res = NETCON_send(
        (*request).netconn,
        buffer,
        size as size_t,
        0 as core::ffi::c_int,
        written as *mut core::ffi::c_int,
    );
    if res == ERROR_SUCCESS as DWORD {
        (*request).bytesWritten = (*request).bytesWritten.wrapping_add(*written);
    }
    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*request).hdr),
        (*request).hdr.dwContext,
        INTERNET_STATUS_REQUEST_SENT as DWORD,
        written as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    );
    return res;
}

unsafe extern "C" fn HTTPREQ_QueryDataAvailable(
    hdr: *mut object_header_t,
    available: *mut DWORD,
    flags: DWORD,
    ctx: DWORD_PTR,
) -> DWORD {
    let req: *mut http_request_t = hdr as *mut http_request_t;
    let mut res: DWORD = ERROR_SUCCESS as DWORD;
    let mut avail: DWORD = 0 as DWORD;
    let mut error: DWORD = ERROR_SUCCESS as DWORD;
    let mut allow_blocking: BOOL = 0;
    let mut notify_received: BOOL = FALSE as BOOL;

    if flags & (!(IRF_ASYNC | IRF_NO_WAIT)) as DWORD != 0 {
        FIXME!(
            "these dwFlags aren't implemented: 0x%lx\n",
            flags & (!(IRF_ASYNC | IRF_NO_WAIT)) as DWORD
        );
    }

    *available = 0 as DWORD;
    allow_blocking = (((*(*(*req).session).appInfo).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD) == 0)
        as ::core::ffi::c_int as BOOL;

    if allow_blocking != 0 || TryEnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section)) != 0 {
        if allow_blocking != 0 {
            EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
        }
        if (*hdr).dwError == ERROR_SUCCESS as DWORD {
            (*hdr).dwError = INTERNET_HANDLE_IN_USE as DWORD;
        } else if (*hdr).dwError == INTERNET_HANDLE_IN_USE as DWORD {
            (*hdr).dwError = ERROR_INTERNET_INTERNAL_ERROR as DWORD;
        }

        avail = (*req).read_size;
        if (*req).cache_size > (*req).content_pos {
            avail = max!(avail as ULONGLONG, (*req).cache_size - (*req).content_pos) as DWORD;
        }

        if avail == 0 && end_of_read_data(req) == 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
            INTERNET_SendCallback(
                core::ptr::addr_of_mut!((*req).hdr),
                (*req).hdr.dwContext,
                INTERNET_STATUS_RECEIVING_RESPONSE as DWORD,
                core::ptr::null_mut(),
                0 as DWORD,
            );
            EnterCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
            notify_received = TRUE as BOOL;

            res = refill_read_buffer(req, allow_blocking, core::ptr::addr_of_mut!(avail));
        }

        if (*hdr).dwError == INTERNET_HANDLE_IN_USE as DWORD {
            (*hdr).dwError = ERROR_SUCCESS as DWORD;
        } else {
            error = (*hdr).dwError;
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*req).read_section));
    } else {
        res = WSAEWOULDBLOCK as DWORD;
    }

    if res == WSAEWOULDBLOCK as DWORD {
        return async_read(
            req,
            core::ptr::null_mut(),
            0 as DWORD,
            0 as DWORD,
            available,
        );
    }

    if res != ERROR_SUCCESS as DWORD {
        return res;
    }

    *available = avail;
    if notify_received != 0 {
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*req).hdr),
            (*req).hdr.dwContext,
            INTERNET_STATUS_RESPONSE_RECEIVED as DWORD,
            core::ptr::addr_of_mut!(avail) as LPVOID,
            ::core::mem::size_of::<DWORD>() as DWORD,
        );
    }
    return error;
}

unsafe extern "C" fn HTTPREQ_LockRequestFile(hdr: *mut object_header_t, ret: *mut *mut req_file_t) -> DWORD {
    let req: *mut http_request_t = hdr as *mut http_request_t;

    if (*req).req_file.is_null() {
        WARN!("No cache file name available\n");
        return ERROR_FILE_NOT_FOUND;
    }

    *ret = req_file_addref((*req).req_file);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn HTTP_HttpOpenRequestW(
    session: *mut http_session_t,
    lpszVerb: LPCWSTR,
    lpszObjectName: LPCWSTR,
    lpszVersion: LPCWSTR,
    lpszReferrer: LPCWSTR,
    lpszAcceptTypes: *mut LPCWSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
    ret: *mut HINTERNET,
) -> DWORD {
    let hIC: *mut appinfo_t = (*session).appInfo;
    let mut request: *mut http_request_t;
    let mut port: DWORD;
    let mut len: DWORD;

    request = alloc_object(
        core::ptr::addr_of_mut!((*session).hdr),
        core::ptr::addr_of!(HTTPREQVtbl),
        core::mem::size_of::<http_request_t>() as size_t,
    ) as *mut http_request_t;
    if request.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }

    (*request).hdr.htype = WH_HHTTPREQ;
    (*request).hdr.dwFlags = dwFlags;
    (*request).hdr.dwContext = dwContext;
    (*request).hdr.decoding = (*session).hdr.decoding;
    (*request).contentLength = (!(0)) as ULONGLONG;

    (*request).netconn_stream.data_stream.vtbl = core::ptr::addr_of!(netconn_stream_vtbl);
    (*request).data_stream = core::ptr::addr_of_mut!((*request).netconn_stream.data_stream);
    (*request).hdr.connect_timeout = (*session).hdr.connect_timeout;
    (*request).hdr.send_timeout = (*session).hdr.send_timeout;
    (*request).hdr.receive_timeout = (*session).hdr.receive_timeout;

    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*request).headers_section),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*request).headers_section.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);

    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*request).read_section),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*request).read_section.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);

    WININET_AddRef(core::ptr::addr_of_mut!((*session).hdr));
    (*request).session = session;
    list_add_head(
        core::ptr::addr_of_mut!((*session).hdr.children),
        core::ptr::addr_of_mut!((*request).hdr.entry),
    );

    port = (*session).hostPort as DWORD;
    if port == (INTERNET_INVALID_PORT_NUMBER as DWORD) {
        port = (if ((*session).hdr.dwFlags & (INTERNET_FLAG_SECURE as DWORD)) != 0 {
            INTERNET_DEFAULT_HTTPS_PORT
        } else {
            INTERNET_DEFAULT_HTTP_PORT
        }) as DWORD;
    }

    (*request).server = get_server(
        substrz((*session).hostName),
        port as INTERNET_PORT,
        (((dwFlags & (INTERNET_FLAG_SECURE as DWORD)) != (0 as DWORD)) as BOOL),
        TRUE as BOOL,
    );
    if (*request).server.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*request).hdr));
        return ERROR_OUTOFMEMORY as DWORD;
    }

    if (dwFlags & (INTERNET_FLAG_IGNORE_CERT_CN_INVALID as DWORD)) != 0 {
        (*request).security_flags |= SECURITY_FLAG_IGNORE_CERT_CN_INVALID as DWORD;
    }
    if (dwFlags & (INTERNET_FLAG_IGNORE_CERT_DATE_INVALID as DWORD)) != 0 {
        (*request).security_flags |= SECURITY_FLAG_IGNORE_CERT_DATE_INVALID as DWORD;
    }

    if !lpszObjectName.is_null() && *lpszObjectName != 0 {
        let mut rc: HRESULT;
        let mut dummy: WCHAR = core::mem::zeroed();

        len = 1 as DWORD;
        rc = UrlCanonicalizeW(
            lpszObjectName,
            core::ptr::addr_of_mut!(dummy),
            core::ptr::addr_of_mut!(len),
            URL_ESCAPE_SPACES_ONLY as DWORD,
        );
        if rc != (E_POINTER as HRESULT) {
            len = (lstrlenW(lpszObjectName) + (1 as INT)) as DWORD;
        }
        (*request).path = malloc(
            (len as size_t) * (core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        rc = UrlCanonicalizeW(
            lpszObjectName,
            (*request).path,
            core::ptr::addr_of_mut!(len),
            URL_ESCAPE_SPACES_ONLY as DWORD,
        );
        if rc != (S_OK as HRESULT) {
            ERR!(
                "Unable to escape string!(%s) (%ld)\n",
                debugstr_w(lpszObjectName),
                rc
            );
            lstrcpyW((*request).path, lpszObjectName);
        }
    } else {
        (*request).path = wcsdup(RUSTCONV_WSTR_BCE941D196C2.as_ptr()) as LPWSTR;
    }

    if !lpszReferrer.is_null() && *lpszReferrer != 0 {
        HTTP_ProcessHeader(
            request,
            RUSTCONV_WSTR_03C6DC099285.as_ptr(),
            lpszReferrer,
            (HTTP_ADDREQ_FLAG_ADD | HTTP_ADDHDR_FLAG_REQ) as DWORD,
        );
    }

    if !lpszAcceptTypes.is_null() {
        let mut i: ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while !(*lpszAcceptTypes.offset(i as isize)).is_null() {
            if *(*lpszAcceptTypes.offset(i as isize)) != 0 {
                HTTP_ProcessHeader(
                    request,
                    RUSTCONV_WSTR_C525ED6343E8.as_ptr(),
                    *lpszAcceptTypes.offset(i as isize),
                    ((HTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA as DWORD)
                        | (HTTP_ADDHDR_FLAG_REQ as DWORD)
                        | (if i == (0 as ::core::ffi::c_int) {
                            (HTTP_ADDREQ_FLAG_REPLACE as DWORD) | (HTTP_ADDREQ_FLAG_ADD as DWORD)
                        } else {
                            0 as DWORD
                        })) as DWORD,
                );
            }
            i += 1;
        }
    }

    (*request).verb = wcsdup(
        if !lpszVerb.is_null() && *lpszVerb != 0 {
            lpszVerb
        } else {
            RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()
        },
    ) as LPWSTR;
    (*request).version = wcsdup(
        if !lpszVersion.is_null() && *lpszVersion != 0 {
            lpszVersion
        } else {
            RUSTCONV_WSTR_C929203C8982.as_ptr()
        },
    ) as LPWSTR;

    if !(*hIC).proxy.is_null()
        && *(*hIC).proxy.offset(0 as isize) != 0
        && HTTP_ShouldBypassProxy(hIC, (*session).hostName) == 0
    {
        HTTP_DealWithProxy(hIC, session, request);
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*session).hdr),
        dwContext,
        INTERNET_STATUS_HANDLE_CREATED as DWORD,
        core::ptr::addr_of_mut!((*request).hdr.hInternet) as LPVOID,
        (core::mem::size_of::<HINTERNET>() as DWORD),
    );

    *ret = (*request).hdr.hInternet;
    return ERROR_SUCCESS as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn HttpOpenRequestW(
    hHttpSession: HINTERNET,
    lpszVerb: LPCWSTR,
    lpszObjectName: LPCWSTR,
    lpszVersion: LPCWSTR,
    lpszReferrer: LPCWSTR,
    lpszAcceptTypes: *mut LPCWSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut session: *mut http_session_t = core::ptr::null_mut();
    let mut handle: HINTERNET = core::ptr::null_mut();
    let mut res: DWORD = 0;

    if !lpszAcceptTypes.is_null() {
        let mut i: i32 = 0;
        i = 0;
        while !(*lpszAcceptTypes.offset(i as isize)).is_null() {
            TRACE!(
                "\taccept type: %s\n",
                debugstr_w(*lpszAcceptTypes.offset(i as isize))
            );
            i += 1;
        }
    }

    session = get_handle_object(hHttpSession) as *mut http_session_t;
    'lend: {
        if session.is_null() || (*session).hdr.htype != WH_HHTTPSESSION {
            res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE;
            break 'lend;
        }

        /*
         * My tests seem to show that the windows version does not
         * become asynchronous until after this point. And anyhow
         * if this call was asynchronous then how would you get the
         * necessary HINTERNET pointer returned by this function.
         *
         */
        res = HTTP_HttpOpenRequestW(
            session,
            lpszVerb,
            lpszObjectName,
            lpszVersion,
            lpszReferrer,
            lpszAcceptTypes,
            dwFlags,
            dwContext,
            core::ptr::addr_of_mut!(handle),
        );
    }

    if !session.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*session).hdr));
    }

    if res != ERROR_SUCCESS {
        SetLastError(res);
    }
    return handle;
}

unsafe extern "C" fn HTTP_HttpQueryInfoW(
    request: *mut http_request_t,
    dwInfoLevel: DWORD,
    lpBuffer: LPVOID,
    lpdwBufferLength: LPDWORD,
    lpdwIndex: LPDWORD,
) -> DWORD {
    let mut lphttpHdr: LPHTTPHEADERW = core::ptr::null_mut();
    let request_only: BOOL = ((dwInfoLevel & HTTP_QUERY_FLAG_REQUEST_HEADERS) != 0) as BOOL;
    let requested_index: INT = if !lpdwIndex.is_null() {
        *lpdwIndex as INT
    } else {
        0
    };
    let level: DWORD = dwInfoLevel & !HTTP_QUERY_MODIFIER_FLAGS_MASK;
    let mut index: INT = -1;

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));

    /* Find requested header structure */
    'sw: {
        match level {
            HTTP_QUERY_CUSTOM => {
                if lpBuffer.is_null() {
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_INVALID_PARAMETER;
                }
                index = HTTP_GetCustomHeaderIndex(request, lpBuffer as LPCWSTR, requested_index, request_only);
            }
            HTTP_QUERY_RAW_HEADERS_CRLF => {
                let mut headers: LPWSTR = core::ptr::null_mut();
                let mut len: DWORD = 0;
                let mut res: DWORD = ERROR_INVALID_PARAMETER;

                if request_only != 0 {
                    headers = build_request_header(
                        request,
                        (*request).verb as *const WCHAR,
                        (*request).path as *const WCHAR,
                        (*request).version as *const WCHAR,
                        (TRUE) as BOOL,
                    ) as LPWSTR;
                } else {
                    headers = build_response_header(request, (TRUE) as BOOL) as LPWSTR;
                }
                if headers.is_null() {
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_OUTOFMEMORY;
                }

                len = ((lstrlenW(headers) as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;
                if (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()) > (*lpdwBufferLength as usize) {
                    len = ((len as usize).wrapping_add(core::mem::size_of::<WCHAR>())) as DWORD;
                    res = ERROR_INSUFFICIENT_BUFFER;
                } else if !lpBuffer.is_null() {
                    memcpy(
                        lpBuffer,
                        headers as *const core::ffi::c_void,
                        (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()),
                    );
                    res = ERROR_SUCCESS;
                }
                *lpdwBufferLength = len;

                free(headers as *mut core::ffi::c_void);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                return res;
            }
            HTTP_QUERY_RAW_HEADERS => {
                let mut headers: LPWSTR = core::ptr::null_mut();
                let len: DWORD;

                if request_only != 0 {
                    headers = build_request_header(
                        request,
                        (*request).verb as *const WCHAR,
                        (*request).path as *const WCHAR,
                        (*request).version as *const WCHAR,
                        (FALSE) as BOOL,
                    ) as LPWSTR;
                } else {
                    headers = build_response_header(request, (FALSE) as BOOL) as LPWSTR;
                }

                if headers.is_null() {
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_OUTOFMEMORY;
                }

                len = ((lstrlenW(headers) as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;
                if len > *lpdwBufferLength {
                    *lpdwBufferLength = len;
                    free(headers as *mut core::ffi::c_void);
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_INSUFFICIENT_BUFFER;
                }

                if !lpBuffer.is_null() {
                    let mut i: DWORD;

                    i = 0;
                    while (i as usize) < (len as usize).wrapping_div(core::mem::size_of::<WCHAR>()) {
                        if *headers.offset(i as isize) == ('\n' as WCHAR) {
                            *headers.offset(i as isize) = 0;
                        }
                        i = i.wrapping_add(1);
                    }
                    memcpy(lpBuffer, headers as *const core::ffi::c_void, len as usize);
                }
                *lpdwBufferLength = (len as usize).wrapping_sub(core::mem::size_of::<WCHAR>()) as DWORD;

                free(headers as *mut core::ffi::c_void);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                return ERROR_SUCCESS;
            }
            HTTP_QUERY_STATUS_TEXT => {
                if !(*request).statusText.is_null() {
                    let len: DWORD = lstrlenW((*request).statusText as LPCWSTR) as DWORD;
                    if (len as usize).wrapping_add(1)
                        > ((*lpdwBufferLength as usize).wrapping_div(core::mem::size_of::<WCHAR>()))
                    {
                        *lpdwBufferLength = (((len as usize).wrapping_add(1))
                            .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;
                        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                        return ERROR_INSUFFICIENT_BUFFER;
                    }
                    if !lpBuffer.is_null() {
                        memcpy(
                            lpBuffer,
                            (*request).statusText as *const core::ffi::c_void,
                            ((len as usize).wrapping_add(1))
                                .wrapping_mul(core::mem::size_of::<WCHAR>()),
                        );
                    }
                    *lpdwBufferLength = ((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_SUCCESS;
                }
                break 'sw;
            }
            HTTP_QUERY_VERSION => {
                if !(*request).version.is_null() {
                    let len: DWORD = lstrlenW((*request).version as LPCWSTR) as DWORD;
                    if (len as usize).wrapping_add(1)
                        > ((*lpdwBufferLength as usize).wrapping_div(core::mem::size_of::<WCHAR>()))
                    {
                        *lpdwBufferLength = (((len as usize).wrapping_add(1))
                            .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;
                        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                        return ERROR_INSUFFICIENT_BUFFER;
                    }
                    if !lpBuffer.is_null() {
                        memcpy(
                            lpBuffer,
                            (*request).version as *const core::ffi::c_void,
                            ((len as usize).wrapping_add(1))
                                .wrapping_mul(core::mem::size_of::<WCHAR>()),
                        );
                    }
                    *lpdwBufferLength = ((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_SUCCESS;
                }
                break 'sw;
            }
            HTTP_QUERY_CONTENT_ENCODING => {
                index = HTTP_GetCustomHeaderIndex(
                    request,
                    header_lookup[(if (*request).read_gzip != 0 {
                        HTTP_QUERY_CONTENT_TYPE
                    } else {
                        level
                    }) as usize],
                    requested_index,
                    request_only,
                );
            }
            HTTP_QUERY_STATUS_CODE => {
                let mut res: DWORD = ERROR_SUCCESS;

                if request_only != 0 {
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    return ERROR_HTTP_INVALID_QUERY_REQUEST;
                }

                if requested_index != 0 {
                    break 'sw;
                }

                if (dwInfoLevel & HTTP_QUERY_FLAG_NUMBER) != 0 {
                    if (*lpdwBufferLength as usize) >= core::mem::size_of::<DWORD>() {
                        *(lpBuffer as *mut DWORD) = (*request).status_code;
                    } else {
                        res = ERROR_INSUFFICIENT_BUFFER;
                    }
                    *lpdwBufferLength = core::mem::size_of::<DWORD>() as DWORD;
                } else {
                    let mut buf: [WCHAR; 12] = [0; 12];
                    let mut size: DWORD;

                    size = ((_snwprintf(
                        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
                        ARRAY_SIZE!(buf) as usize,
                        RUSTCONV_WSTR_69A283E639E4.as_ptr(),
                        (*request).status_code,
                    ) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;

                    if size <= *lpdwBufferLength {
                        memcpy(
                            lpBuffer,
                            core::ptr::addr_of_mut!(buf) as *const core::ffi::c_void,
                            (size as usize).wrapping_add(core::mem::size_of::<WCHAR>()),
                        );
                    } else {
                        size = ((size as usize).wrapping_add(core::mem::size_of::<WCHAR>())) as DWORD;
                        res = ERROR_INSUFFICIENT_BUFFER;
                    }

                    *lpdwBufferLength = size;
                }
                LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                return res;
            }
            _ => {
                assert!(
                    ARRAY_SIZE!(header_lookup) == (HTTP_QUERY_UNLESS_MODIFIED_SINCE + 1),
                );

                if (level as usize) < ARRAY_SIZE!(header_lookup) as usize && !header_lookup[level as usize].is_null() {
                    index = HTTP_GetCustomHeaderIndex(
                        request,
                        header_lookup[level as usize],
                        requested_index,
                        request_only,
                    );
                }
            }
        }
    }

    if index >= 0 {
        lphttpHdr = (*request).custHeaders.offset(index as isize);
    }

    /* Ensure header satisfies requested attributes */
    if lphttpHdr.is_null()
        || ((dwInfoLevel & HTTP_QUERY_FLAG_REQUEST_HEADERS) != 0
            && (!((*lphttpHdr).wFlags as INT) & (HDR_ISREQUEST as i32)) != 0)
    {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
        return ERROR_HTTP_HEADER_NOT_FOUND;
    }

    /* coalesce value to requested type */
    if (dwInfoLevel & HTTP_QUERY_FLAG_NUMBER) != 0 && !lpBuffer.is_null() {
        let mut value: core::ffi::c_ulong;

        if (*lpdwBufferLength as usize) != core::mem::size_of::<DWORD>() {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return ERROR_HTTP_INVALID_HEADER;
        }

        *_errno() = 0;
        value = wcstoul(
            (*lphttpHdr).lpszValue,
            core::ptr::null_mut::<*mut WCHAR>(),
            10,
        );
        if value > UINT_MAX || (value == ULONG_MAX && *_errno() == (ERANGE as i32)) {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return ERROR_HTTP_INVALID_HEADER;
        }

        *(lpBuffer as *mut DWORD) = value as DWORD;
    } else if (dwInfoLevel & HTTP_QUERY_FLAG_SYSTEMTIME) != 0 && !lpBuffer.is_null() {
        let mut st: SYSTEMTIME = core::mem::zeroed();

        if InternetTimeToSystemTimeW(
            (*lphttpHdr).lpszValue as LPCWSTR,
            core::ptr::addr_of_mut!(st),
            0,
        ) == 0
        {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return ERROR_HTTP_INVALID_HEADER;
        }
        if (*lpdwBufferLength as usize) < core::mem::size_of::<SYSTEMTIME>() {
            *lpdwBufferLength = core::mem::size_of::<SYSTEMTIME>() as DWORD;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return ERROR_INSUFFICIENT_BUFFER;
        }
        memcpy(
            lpBuffer,
            core::ptr::addr_of_mut!(st) as *const core::ffi::c_void,
            core::mem::size_of::<SYSTEMTIME>(),
        );
        *lpdwBufferLength = core::mem::size_of::<SYSTEMTIME>() as DWORD;
    } else if !(*lphttpHdr).lpszValue.is_null() {
        let len: DWORD = (((lstrlenW((*lphttpHdr).lpszValue as LPCWSTR) + 1)
            as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>())) as DWORD;

        if len > *lpdwBufferLength {
            *lpdwBufferLength = len;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return ERROR_INSUFFICIENT_BUFFER;
        }
        if !lpBuffer.is_null() {
            memcpy(
                lpBuffer,
                (*lphttpHdr).lpszValue as *const core::ffi::c_void,
                len as usize,
            );
        }
        *lpdwBufferLength = (len as usize).wrapping_sub(core::mem::size_of::<WCHAR>()) as DWORD;
    }

    if !lpdwIndex.is_null() {
        *lpdwIndex = (*lpdwIndex).wrapping_add(1);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HttpQueryInfoW(
    hHttpRequest: HINTERNET,
    dwInfoLevel: DWORD,
    lpBuffer: LPVOID,
    lpdwBufferLength: LPDWORD,
    lpdwIndex: LPDWORD,
) -> BOOL {
    let mut request: *mut http_request_t = core::ptr::null_mut();
    let mut res: DWORD;

    if ((TRACE_ON!(__wine_dbch_wininet)) != 0) {
        static mut query_flags: [wininet_flag_info; 69] = [
            wininet_flag_info { val: HTTP_QUERY_MIME_VERSION, name: b"HTTP_QUERY_MIME_VERSION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_TYPE, name: b"HTTP_QUERY_CONTENT_TYPE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_TRANSFER_ENCODING, name: b"HTTP_QUERY_CONTENT_TRANSFER_ENCODING\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_ID, name: b"HTTP_QUERY_CONTENT_ID\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_DESCRIPTION, name: b"HTTP_QUERY_CONTENT_DESCRIPTION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_LENGTH, name: b"HTTP_QUERY_CONTENT_LENGTH\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_LANGUAGE, name: b"HTTP_QUERY_CONTENT_LANGUAGE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ALLOW, name: b"HTTP_QUERY_ALLOW\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_PUBLIC, name: b"HTTP_QUERY_PUBLIC\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_DATE, name: b"HTTP_QUERY_DATE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_EXPIRES, name: b"HTTP_QUERY_EXPIRES\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_LAST_MODIFIED, name: b"HTTP_QUERY_LAST_MODIFIED\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_MESSAGE_ID, name: b"HTTP_QUERY_MESSAGE_ID\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_URI, name: b"HTTP_QUERY_URI\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_DERIVED_FROM, name: b"HTTP_QUERY_DERIVED_FROM\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_COST, name: b"HTTP_QUERY_COST\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_LINK, name: b"HTTP_QUERY_LINK\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_PRAGMA, name: b"HTTP_QUERY_PRAGMA\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_VERSION, name: b"HTTP_QUERY_VERSION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_STATUS_CODE, name: b"HTTP_QUERY_STATUS_CODE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_STATUS_TEXT, name: b"HTTP_QUERY_STATUS_TEXT\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_RAW_HEADERS, name: b"HTTP_QUERY_RAW_HEADERS\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_RAW_HEADERS_CRLF, name: b"HTTP_QUERY_RAW_HEADERS_CRLF\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONNECTION, name: b"HTTP_QUERY_CONNECTION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ACCEPT, name: b"HTTP_QUERY_ACCEPT\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ACCEPT_CHARSET, name: b"HTTP_QUERY_ACCEPT_CHARSET\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ACCEPT_ENCODING, name: b"HTTP_QUERY_ACCEPT_ENCODING\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ACCEPT_LANGUAGE, name: b"HTTP_QUERY_ACCEPT_LANGUAGE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_AUTHORIZATION, name: b"HTTP_QUERY_AUTHORIZATION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_ENCODING, name: b"HTTP_QUERY_CONTENT_ENCODING\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_FORWARDED, name: b"HTTP_QUERY_FORWARDED\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_FROM, name: b"HTTP_QUERY_FROM\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_IF_MODIFIED_SINCE, name: b"HTTP_QUERY_IF_MODIFIED_SINCE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_LOCATION, name: b"HTTP_QUERY_LOCATION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ORIG_URI, name: b"HTTP_QUERY_ORIG_URI\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_REFERER, name: b"HTTP_QUERY_REFERER\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_RETRY_AFTER, name: b"HTTP_QUERY_RETRY_AFTER\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_SERVER, name: b"HTTP_QUERY_SERVER\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_TITLE, name: b"HTTP_QUERY_TITLE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_USER_AGENT, name: b"HTTP_QUERY_USER_AGENT\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_WWW_AUTHENTICATE, name: b"HTTP_QUERY_WWW_AUTHENTICATE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_PROXY_AUTHENTICATE, name: b"HTTP_QUERY_PROXY_AUTHENTICATE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ACCEPT_RANGES, name: b"HTTP_QUERY_ACCEPT_RANGES\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_SET_COOKIE, name: b"HTTP_QUERY_SET_COOKIE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_COOKIE, name: b"HTTP_QUERY_COOKIE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_REQUEST_METHOD, name: b"HTTP_QUERY_REQUEST_METHOD\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_REFRESH, name: b"HTTP_QUERY_REFRESH\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_DISPOSITION, name: b"HTTP_QUERY_CONTENT_DISPOSITION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_AGE, name: b"HTTP_QUERY_AGE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CACHE_CONTROL, name: b"HTTP_QUERY_CACHE_CONTROL\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_BASE, name: b"HTTP_QUERY_CONTENT_BASE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_LOCATION, name: b"HTTP_QUERY_CONTENT_LOCATION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_MD5, name: b"HTTP_QUERY_CONTENT_MD5\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CONTENT_RANGE, name: b"HTTP_QUERY_CONTENT_RANGE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_ETAG, name: b"HTTP_QUERY_ETAG\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_HOST, name: b"HTTP_QUERY_HOST\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_IF_MATCH, name: b"HTTP_QUERY_IF_MATCH\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_IF_NONE_MATCH, name: b"HTTP_QUERY_IF_NONE_MATCH\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_IF_RANGE, name: b"HTTP_QUERY_IF_RANGE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_IF_UNMODIFIED_SINCE, name: b"HTTP_QUERY_IF_UNMODIFIED_SINCE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_MAX_FORWARDS, name: b"HTTP_QUERY_MAX_FORWARDS\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_PROXY_AUTHORIZATION, name: b"HTTP_QUERY_PROXY_AUTHORIZATION\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_RANGE, name: b"HTTP_QUERY_RANGE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_TRANSFER_ENCODING, name: b"HTTP_QUERY_TRANSFER_ENCODING\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_UPGRADE, name: b"HTTP_QUERY_UPGRADE\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_VARY, name: b"HTTP_QUERY_VARY\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_VIA, name: b"HTTP_QUERY_VIA\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_WARNING, name: b"HTTP_QUERY_WARNING\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_CUSTOM, name: b"HTTP_QUERY_CUSTOM\0" as *const u8 as *const ::core::ffi::c_char },
        ];
        static mut modifier_flags: [wininet_flag_info; 4] = [
            wininet_flag_info { val: HTTP_QUERY_FLAG_REQUEST_HEADERS, name: b"HTTP_QUERY_FLAG_REQUEST_HEADERS\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_FLAG_SYSTEMTIME, name: b"HTTP_QUERY_FLAG_SYSTEMTIME\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_FLAG_NUMBER, name: b"HTTP_QUERY_FLAG_NUMBER\0" as *const u8 as *const ::core::ffi::c_char },
            wininet_flag_info { val: HTTP_QUERY_FLAG_COALESCE, name: b"HTTP_QUERY_FLAG_COALESCE\0" as *const u8 as *const ::core::ffi::c_char },
        ];
        let mut info_mod: DWORD = dwInfoLevel & HTTP_QUERY_MODIFIER_FLAGS_MASK;
        let mut info: DWORD = dwInfoLevel & (HTTP_QUERY_HEADER_MASK) as u32;
        let mut i: DWORD;

        i = 0;
        while i < ARRAY_SIZE!(query_flags) as DWORD {
            if query_flags[i as usize].val == info {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i == ARRAY_SIZE!(query_flags) as DWORD {
        }

        i = 0;
        while i < ARRAY_SIZE!(modifier_flags) as DWORD {
            if (modifier_flags[i as usize].val & info_mod) != 0 {
                info_mod &= !modifier_flags[i as usize].val;
            }
            i = i.wrapping_add(1);
        }

        if info_mod != 0 {
        }
    }

    request = get_handle_object(hHttpRequest) as *mut http_request_t;
    'lend: {
        if request.is_null() || (*request).hdr.htype != WH_HHTTPREQ {
            res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE;
            break 'lend;
        }

        if lpBuffer.is_null() {
            *lpdwBufferLength = 0;
        }
        res = HTTP_HttpQueryInfoW(request, dwInfoLevel, lpBuffer, lpdwBufferLength, lpdwIndex);
    }
    if !request.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*request).hdr));
    }

    SetLastError(res);
    return (res == ERROR_SUCCESS) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn HttpQueryInfoA(
    hHttpRequest: HINTERNET,
    dwInfoLevel: DWORD,
    lpBuffer: LPVOID,
    lpdwBufferLength: LPDWORD,
    lpdwIndex: LPDWORD,
) -> BOOL {
    let mut result: BOOL = 0;
    let mut len: DWORD = 0;
    let mut bufferW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    WINE_TRACE!("%p %lx\n", hHttpRequest, dwInfoLevel);

    if (dwInfoLevel & (HTTP_QUERY_FLAG_NUMBER as DWORD)) != 0
        || (dwInfoLevel & (HTTP_QUERY_FLAG_SYSTEMTIME as DWORD)) != 0
    {
        return HttpQueryInfoW(
            hHttpRequest,
            dwInfoLevel,
            lpBuffer,
            lpdwBufferLength,
            lpdwIndex,
        );
    }

    if !lpBuffer.is_null() {
        let mut alloclen: DWORD = 0;
        len = (*lpdwBufferLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
            as DWORD;
        if (dwInfoLevel & (HTTP_QUERY_HEADER_MASK as DWORD))
            == (HTTP_QUERY_CUSTOM as DWORD)
        {
            alloclen = (MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                lpBuffer as LPCSTR,
                -(1 as core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as core::ffi::c_int,
            ) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
                as DWORD;
            if alloclen < len {
                alloclen = len;
            }
        } else {
            alloclen = len;
        }
        bufferW = malloc(alloclen as size_t) as *mut WCHAR;
        if (dwInfoLevel & (HTTP_QUERY_HEADER_MASK as DWORD))
            == (HTTP_QUERY_CUSTOM as DWORD)
        {
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                lpBuffer as LPCSTR,
                -(1 as core::ffi::c_int),
                bufferW as LPWSTR,
                (alloclen as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                    as core::ffi::c_int,
            );
        }
    } else {
        bufferW = core::ptr::null_mut::<WCHAR>();
        len = 0 as DWORD;
    }

    result = HttpQueryInfoW(
        hHttpRequest,
        dwInfoLevel,
        bufferW as LPVOID,
        core::ptr::addr_of_mut!(len),
        lpdwIndex,
    );
    if result != 0 {
        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            bufferW as LPCWSTR,
            (len as usize)
                .wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                .wrapping_add(1 as usize) as core::ffi::c_int,
            lpBuffer as LPSTR,
            *lpdwBufferLength as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        *lpdwBufferLength = len.wrapping_sub(1 as DWORD);
        WINE_TRACE!("lpBuffer: %s\n", debugstr_a(lpBuffer as *const core::ffi::c_char));
    } else {
        *lpdwBufferLength =
            (len as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;
    }

    free(bufferW as *mut core::ffi::c_void);
    return result;
}

unsafe extern "C" fn get_redirect_url(request: *mut http_request_t) -> *mut WCHAR {
    static mut szHttp: [WCHAR; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0000];
    static mut szHttps: [WCHAR; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x0000];
    let mut session: *mut http_session_t = (*request).session;
    let mut urlComponents: URL_COMPONENTSW = core::mem::zeroed();
    urlComponents.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    let mut orig_url: *mut WCHAR = core::ptr::null_mut();
    let mut redirect_url: *mut WCHAR = core::ptr::null_mut();
    let mut combined_url: *mut WCHAR = core::ptr::null_mut();
    let mut url_length: DWORD = 0;
    let mut res: DWORD = 0;
    let mut b: BOOL = 0;

    url_length = 0;
    res = HTTP_HttpQueryInfoW(
        request,
        HTTP_QUERY_LOCATION,
        redirect_url as LPVOID,
        core::ptr::addr_of_mut!(url_length),
        core::ptr::null_mut(),
    );
    if res == ERROR_INSUFFICIENT_BUFFER {
        redirect_url = malloc(url_length as usize) as *mut WCHAR;
        res = HTTP_HttpQueryInfoW(
            request,
            HTTP_QUERY_LOCATION,
            redirect_url as LPVOID,
            core::ptr::addr_of_mut!(url_length),
            core::ptr::null_mut(),
        );
    }
    if res != ERROR_SUCCESS {
        free(redirect_url as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    }

    urlComponents.dwSchemeLength = 1;
    b = InternetCrackUrlW(
        redirect_url as LPCWSTR,
        url_length / (core::mem::size_of::<WCHAR>() as DWORD),
        0,
        core::ptr::addr_of_mut!(urlComponents),
    );
    if b != 0
        && urlComponents.dwSchemeLength != 0
        && (urlComponents.nScheme as ::core::ffi::c_int) != INTERNET_SCHEME_HTTP
        && (urlComponents.nScheme as ::core::ffi::c_int) != INTERNET_SCHEME_HTTPS
    {
        WINE_TRACE!("redirect to non-http URL\n");
        return core::ptr::null_mut();
    }

    urlComponents.lpszScheme = (if ((*request).hdr.dwFlags & INTERNET_FLAG_SECURE) != 0 {
        core::ptr::addr_of_mut!(szHttps) as *mut WCHAR
    } else {
        core::ptr::addr_of_mut!(szHttp) as *mut WCHAR
    }) as LPWSTR;
    urlComponents.dwSchemeLength = 0;
    urlComponents.lpszHostName = (*(*request).server).name as LPWSTR;
    urlComponents.nPort = (*(*request).server).port;
    urlComponents.lpszUserName = (*session).userName;
    urlComponents.lpszUrlPath = (*request).path;

    b = InternetCreateUrlW(
        core::ptr::addr_of_mut!(urlComponents),
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(url_length),
    );
    if b == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
        orig_url = malloc(url_length as usize) as *mut WCHAR;

        /* convert from bytes to characters */
        url_length = (url_length / (core::mem::size_of::<WCHAR>() as DWORD)) - 1;
        b = InternetCreateUrlW(
            core::ptr::addr_of_mut!(urlComponents),
            0,
            orig_url as LPWSTR,
            core::ptr::addr_of_mut!(url_length),
        );
    }

    if b != 0 {
        url_length = 0;
        b = InternetCombineUrlW(
            orig_url as LPCWSTR,
            redirect_url as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(url_length),
            ICU_ENCODE_SPACES_ONLY,
        );
        if b == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
            combined_url = malloc(
                (url_length as usize) * core::mem::size_of::<WCHAR>(),
            ) as *mut WCHAR;
            b = InternetCombineUrlW(
                orig_url as LPCWSTR,
                redirect_url as LPCWSTR,
                combined_url as LPWSTR,
                core::ptr::addr_of_mut!(url_length),
                ICU_ENCODE_SPACES_ONLY,
            );
            if b == 0 {
                free(combined_url as *mut ::core::ffi::c_void);
                combined_url = core::ptr::null_mut();
            }
        }
    }

    free(orig_url as *mut ::core::ffi::c_void);
    free(redirect_url as *mut ::core::ffi::c_void);
    return combined_url;
}

unsafe extern "C" fn HTTP_HandleRedirect(mut request: *mut http_request_t, mut url: *mut WCHAR) -> DWORD {
    let mut urlComponents: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: ::core::mem::size_of::<URL_COMPONENTSW>() as DWORD,
        lpszScheme: ::core::ptr::null_mut::<WCHAR>(),
        dwSchemeLength: 0,
        nScheme: INTERNET_SCHEME_DEFAULT,
        lpszHostName: ::core::ptr::null_mut::<WCHAR>(),
        dwHostNameLength: 0,
        nPort: 0,
        lpszUserName: ::core::ptr::null_mut::<WCHAR>(),
        dwUserNameLength: 0,
        lpszPassword: ::core::ptr::null_mut::<WCHAR>(),
        dwPasswordLength: 0,
        lpszUrlPath: ::core::ptr::null_mut::<WCHAR>(),
        dwUrlPathLength: 0,
        lpszExtraInfo: ::core::ptr::null_mut::<WCHAR>(),
        dwExtraInfoLength: 0,
    };
    let mut session: *mut http_session_t = (*request).session;
    let mut url_len: size_t = lstrlenW(url as LPCWSTR) as size_t;

    if *url.offset(0 as isize) as ::core::ffi::c_int == '/' as i32 {
        /* if it's an absolute path, keep the same session info */
        urlComponents.lpszUrlPath = url as LPWSTR;
        urlComponents.dwUrlPathLength = url_len as DWORD;
    } else {
        urlComponents.dwHostNameLength = 1 as DWORD;
        urlComponents.dwUserNameLength = 1 as DWORD;
        urlComponents.dwUrlPathLength = 1 as DWORD;
        if InternetCrackUrlW(
            url as LPCWSTR,
            url_len as DWORD,
            0 as DWORD,
            &raw mut urlComponents,
        ) == 0
        {
            return INTERNET_GetLastError();
        }

        if urlComponents.dwHostNameLength == 0 {
            return ERROR_INTERNET_INVALID_URL as DWORD;
        }
    }

    INTERNET_SendCallback(
        &raw mut (*request).hdr,
        (*request).hdr.dwContext,
        INTERNET_STATUS_REDIRECT as DWORD,
        url as LPVOID,
        ((url_len + 1 as size_t) * ::core::mem::size_of::<WCHAR>() as size_t) as DWORD,
    );

    if urlComponents.dwHostNameLength != 0 {
        let mut custom_port: BOOL = FALSE as BOOL;
        let mut host: substr_t = substr_t {
            str_: ::core::ptr::null::<WCHAR>(),
            len: 0,
        };

        if urlComponents.nScheme as ::core::ffi::c_int == INTERNET_SCHEME_HTTP as ::core::ffi::c_int {
            if ((*request).hdr.dwFlags & INTERNET_FLAG_SECURE as DWORD) != 0 {
                TRACE!("redirect from secure page to non-secure page\n");
                /* FIXME: warn about from secure redirect to non-secure page */
                (*request).hdr.dwFlags &= !(INTERNET_FLAG_SECURE as DWORD);
            }

            custom_port = (urlComponents.nPort as ::core::ffi::c_int != INTERNET_DEFAULT_HTTP_PORT as ::core::ffi::c_int) as ::core::ffi::c_int as BOOL;
        } else if urlComponents.nScheme as ::core::ffi::c_int == INTERNET_SCHEME_HTTPS as ::core::ffi::c_int {
            if ((*request).hdr.dwFlags & INTERNET_FLAG_SECURE as DWORD) == 0 {
                TRACE!("redirect from non-secure page to secure page\n");
                /* FIXME: notify about redirect to secure page */
                (*request).hdr.dwFlags |= INTERNET_FLAG_SECURE as DWORD;
            }

            custom_port = (urlComponents.nPort as ::core::ffi::c_int != INTERNET_DEFAULT_HTTPS_PORT as ::core::ffi::c_int) as ::core::ffi::c_int as BOOL;
        }

        free((*session).hostName as *mut ::core::ffi::c_void);

        (*session).hostName = strndupW(
            urlComponents.lpszHostName as *const WCHAR,
            urlComponents.dwHostNameLength as UINT,
        ) as LPWSTR;
        (*session).hostPort = urlComponents.nPort;

        free((*session).userName as *mut ::core::ffi::c_void);
        (*session).userName = ::core::ptr::null_mut::<WCHAR>();
        if urlComponents.dwUserNameLength != 0 {
            (*session).userName = strndupW(
                urlComponents.lpszUserName as *const WCHAR,
                urlComponents.dwUserNameLength as UINT,
            ) as LPWSTR;
        }

        reset_data_stream(request);

        host = substr(
            urlComponents.lpszHostName as *const WCHAR,
            urlComponents.dwHostNameLength as size_t,
        );

        if host.len != lstrlenW((*(*request).server).name as LPCWSTR) as size_t
            || wcsnicmp(
                (*(*request).server).name,
                host.str_ as *const WCHAR,
                host.len,
            ) != 0
            || (*(*request).server).port as ::core::ffi::c_int != urlComponents.nPort as ::core::ffi::c_int
        {
            let mut new_server: *mut server_t = ::core::ptr::null_mut::<server_t>();

            new_server = get_server(
                host,
                urlComponents.nPort,
                (urlComponents.nScheme as ::core::ffi::c_int == INTERNET_SCHEME_HTTPS as ::core::ffi::c_int) as ::core::ffi::c_int as BOOL,
                TRUE as BOOL,
            );
            server_release((*request).server);
            (*request).server = new_server;
        }

        if custom_port != 0 {
            HTTP_ProcessHeader(
                request,
                RUSTCONV_WSTR_586CEFC513BD.as_ptr(),
                (*(*request).server).host_port as LPCWSTR,
                (HTTP_ADDREQ_FLAG_ADD as DWORD) | (HTTP_ADDREQ_FLAG_REPLACE as DWORD) | (HTTP_ADDHDR_FLAG_REQ as DWORD),
            );
        } else {
            HTTP_ProcessHeader(
                request,
                RUSTCONV_WSTR_586CEFC513BD.as_ptr(),
                (*(*request).server).name as LPCWSTR,
                (HTTP_ADDREQ_FLAG_ADD as DWORD) | (HTTP_ADDREQ_FLAG_REPLACE as DWORD) | (HTTP_ADDHDR_FLAG_REQ as DWORD),
            );
        }
    }

    free((*request).path as *mut ::core::ffi::c_void);
    (*request).path = ::core::ptr::null_mut::<WCHAR>();
    if urlComponents.dwUrlPathLength != 0 {
        let mut needed: DWORD = 1 as DWORD;
        let mut rc: HRESULT = 0;
        let mut dummy: [WCHAR; 1] = [0x0000u16];
        let mut path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

        path = strndupW(
            urlComponents.lpszUrlPath as *const WCHAR,
            urlComponents.dwUrlPathLength as UINT,
        );
        rc = UrlEscapeW(
            path as LPCWSTR,
            &raw mut dummy as LPWSTR,
            &raw mut needed,
            URL_ESCAPE_SPACES_ONLY as DWORD,
        );
        if rc != E_POINTER as HRESULT {
            ERR!("Unable to escape string!(%s) (%ld)\n", debugstr_w(path), rc);
        }
        (*request).path = malloc(
            (needed as size_t) * ::core::mem::size_of::<WCHAR>() as size_t,
        ) as LPWSTR;
        rc = UrlEscapeW(
            path as LPCWSTR,
            (*request).path,
            &raw mut needed,
            URL_ESCAPE_SPACES_ONLY as DWORD,
        );
        if rc != S_OK as HRESULT {
            ERR!("Unable to escape string!(%s) (%ld)\n", debugstr_w(path), rc);
            lstrcpyW((*request).path, path as LPCWSTR);
        }
        free(path as *mut ::core::ffi::c_void);
    }

    /* Remove custom content-type/length headers on redirects.  */
    remove_header(request, RUSTCONV_WSTR_489D1155BA78.as_ptr(), TRUE as BOOL);
    remove_header(request, RUSTCONV_WSTR_ED17B3000797.as_ptr(), TRUE as BOOL);

    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn HTTP_build_req(mut list: *mut LPCWSTR, mut len: ::core::ffi::c_int) -> LPWSTR {
    let mut t: *mut LPCWSTR = ::core::ptr::null_mut::<LPCWSTR>();
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    t = list;
    while !(*t).is_null() {
        len += lstrlenW(*t);
        t = t.offset(1);
    }
    len += 1;
    str = malloc((len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>())) as LPWSTR;
    *str = 0;
    t = list;
    while !(*t).is_null() {
        lstrcatW(str, *t);
        t = t.offset(1);
    }
    return str;
}

unsafe extern "C" fn HTTP_InsertCookies(request: *mut http_request_t) {
    let mut cookies: *mut WCHAR = core::ptr::null_mut();
    let mut res: DWORD;

    res = get_cookie_header(
        (*(*request).server).name,
        (*request).path as LPCWSTR,
        core::ptr::addr_of_mut!(cookies),
    );
    if res != ERROR_SUCCESS as DWORD || cookies.is_null() {
        return;
    }

    HTTP_HttpAddRequestHeadersW(
        request,
        cookies as LPCWSTR,
        lstrlenW(cookies as LPCWSTR) as DWORD,
        (HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD) as DWORD,
    );
    free(cookies as *mut core::ffi::c_void);
}

unsafe extern "C" fn HTTP_ParseWkday(day: LPCWSTR) -> WORD {
    static mut days: [*const u16; 7] = [RUSTCONV_WSTR_3BEBC2141461.as_ptr(),
                                     RUSTCONV_WSTR_A1188EDF50E7.as_ptr(),
                                     RUSTCONV_WSTR_0777623C8D41.as_ptr(),
                                     RUSTCONV_WSTR_0D61863FC4A1.as_ptr(),
                                     RUSTCONV_WSTR_BE348124BAAF.as_ptr(),
                                     RUSTCONV_WSTR_1B6958EF5009.as_ptr(),
                                     RUSTCONV_WSTR_9147B3829381.as_ptr()];
    let _days_row_len: usize = 4;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(days) as usize {
        if wcsicmp(day, days[i as usize]) == 0 {
            return i as WORD;
        }
        i = i.wrapping_add(1);
    }
    return 7 as WORD;
}

unsafe extern "C" fn HTTP_ParseMonth(month: LPCWSTR) -> WORD {
    if wcsicmp(month, RUSTCONV_WSTR_589167B76E01.as_ptr()) == 0 { return 1; }
    if wcsicmp(month, RUSTCONV_WSTR_78A2F1779B2E.as_ptr()) == 0 { return 2; }
    if wcsicmp(month, RUSTCONV_WSTR_ECA1BC40305F.as_ptr()) == 0 { return 3; }
    if wcsicmp(month, RUSTCONV_WSTR_E020D49EA275.as_ptr()) == 0 { return 4; }
    if wcsicmp(month, RUSTCONV_WSTR_6A878054E630.as_ptr()) == 0 { return 5; }
    if wcsicmp(month, RUSTCONV_WSTR_4385FD4C72FE.as_ptr()) == 0 { return 6; }
    if wcsicmp(month, RUSTCONV_WSTR_AF0048A9DDAB.as_ptr()) == 0 { return 7; }
    if wcsicmp(month, RUSTCONV_WSTR_81712FEFC933.as_ptr()) == 0 { return 8; }
    if wcsicmp(month, RUSTCONV_WSTR_4032A6502CD5.as_ptr()) == 0 { return 9; }
    if wcsicmp(month, RUSTCONV_WSTR_CA79456DE6A2.as_ptr()) == 0 { return 10; }
    if wcsicmp(month, RUSTCONV_WSTR_A99042CBCD53.as_ptr()) == 0 { return 11; }
    if wcsicmp(month, RUSTCONV_WSTR_1AEB21D19073.as_ptr()) == 0 { return 12; }
    /* Invalid */
    return 0;
}

unsafe extern "C" fn HTTP_ParseTime(st: *mut SYSTEMTIME, str: *mut LPCWSTR) -> BOOL {
    let mut ptr: LPCWSTR = *str;
    let mut nextPtr: *mut WCHAR = core::ptr::null_mut();
    let mut num: core::ffi::c_ulong;

    while iswspace((*ptr as i32) as u16) != 0 {
        ptr = ptr.offset(1);
    }

    num = wcstoul(ptr, core::ptr::addr_of_mut!(nextPtr), 10);
    if nextPtr.is_null() || nextPtr <= ptr as *mut WCHAR || *nextPtr != ':' as u16 {
        ERR!("unexpected time format %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    if num > 23 {
        ERR!("unexpected hour in time format %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    ptr = nextPtr.offset(1 as isize) as LPCWSTR;
    (*st).wHour = num as WORD;
    num = wcstoul(ptr, core::ptr::addr_of_mut!(nextPtr), 10);
    if nextPtr.is_null() || nextPtr <= ptr as *mut WCHAR || *nextPtr != ':' as u16 {
        ERR!("unexpected time format %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    if num > 59 {
        ERR!("unexpected minute in time format %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    ptr = nextPtr.offset(1 as isize) as LPCWSTR;
    (*st).wMinute = num as WORD;
    num = wcstoul(ptr, core::ptr::addr_of_mut!(nextPtr), 10);
    if nextPtr.is_null() || nextPtr <= ptr as *mut WCHAR {
        ERR!("unexpected time format %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    if num > 59 {
        ERR!("unexpected second in time format %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    *str = nextPtr as LPCWSTR;
    (*st).wSecond = num as WORD;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn HTTP_ParseDateAsAsctime(value: LPCWSTR, ft: *mut FILETIME) -> BOOL {
    let mut day: [WCHAR; 4] = [0; 4];
    let mut dayPtr: *mut WCHAR;
    let mut month: [WCHAR; 4] = [0; 4];
    let mut monthPtr: *mut WCHAR;
    let mut nextPtr: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: LPCWSTR;
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut num: u32;

    ptr = value;
    dayPtr = day.as_mut_ptr();
    while *ptr != 0
        && iswspace(*ptr) == 0
        && ((dayPtr.offset_from(day.as_mut_ptr()) as usize) < ARRAY_SIZE!(day) as usize - 1)
    {
        *dayPtr = *ptr;
        ptr = ptr.offset(1);
        dayPtr = dayPtr.offset(1);
    }
    *dayPtr = 0;
    st.wDayOfWeek = HTTP_ParseWkday(day.as_ptr());
    if st.wDayOfWeek >= 7 {
        ERR!("unexpected weekday %s\n", debugstr_w(day.as_ptr()));
        return (FALSE) as BOOL;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    monthPtr = month.as_mut_ptr();
    while iswspace(*ptr) == 0
        && ((monthPtr.offset_from(month.as_mut_ptr()) as usize) < ARRAY_SIZE!(month) as usize - 1)
    {
        *monthPtr = *ptr;
        monthPtr = monthPtr.offset(1);
        ptr = ptr.offset(1);
    }
    *monthPtr = 0;
    st.wMonth = HTTP_ParseMonth(month.as_ptr());
    if st.wMonth == 0 || st.wMonth > 12 {
        ERR!("unexpected month %s\n", debugstr_w(month.as_ptr()));
        return (FALSE) as BOOL;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    num = wcstoul(
        ptr as *const WCHAR,
        core::ptr::addr_of_mut!(nextPtr) as *mut *mut WCHAR,
        10,
    );
    if nextPtr.is_null()
        || nextPtr <= ptr as *mut WCHAR
        || num == 0
        || num > 31
    {
        ERR!("unexpected day %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    ptr = nextPtr as LPCWSTR;
    st.wDay = num as WORD;

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if HTTP_ParseTime(core::ptr::addr_of_mut!(st), core::ptr::addr_of_mut!(ptr)) == 0 {
        return (FALSE) as BOOL;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    num = wcstoul(
        ptr as *const WCHAR,
        core::ptr::addr_of_mut!(nextPtr) as *mut *mut WCHAR,
        10,
    );
    if nextPtr.is_null()
        || nextPtr <= ptr as *mut WCHAR
        || num < 1601
        || num > 30827
    {
        ERR!("unexpected year %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    ptr = nextPtr as LPCWSTR;
    st.wYear = num as WORD;

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    /* asctime() doesn't report a timezone, but some web servers do, so accept
     * with or without GMT.
     */
    if *ptr != 0
        && (wcscmp(ptr, RUSTCONV_WSTR_36C38BB88E93.as_ptr()) != 0
            && wcscmp(ptr, RUSTCONV_WSTR_0F1CE9F221F0.as_ptr()) != 0)
    {
        ERR!("unexpected timezone %s\n", debugstr_w(ptr));
        return (FALSE) as BOOL;
    }
    return SystemTimeToFileTime(core::ptr::addr_of_mut!(st), ft as LPFILETIME);
}

unsafe extern "C" fn HTTP_ParseRfc1123Date(value: LPCWSTR, ft: *mut FILETIME) -> BOOL {
    let mut nextPtr: *mut WCHAR = core::ptr::null_mut();
    let mut day: [WCHAR; 4] = [0; 4];
    let mut month: [WCHAR; 4] = [0; 4];
    let mut monthPtr: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: LPCWSTR;
    let mut num: core::ffi::c_ulong;
    let mut st: SYSTEMTIME = core::mem::zeroed();

    ptr = wcschr(value, ',' as WCHAR) as LPCWSTR;
    if ptr.is_null() {
        return (FALSE) as BOOL;
    }
    if ptr.offset_from(value) as isize != 3 as isize {
        WARN!("unexpected weekday %s\n", debugstr_wn(value, ptr.offset_from(value) as core::ffi::c_int));
        return (FALSE) as BOOL;
    }
    memcpy(
        core::ptr::addr_of_mut!(day) as *mut core::ffi::c_void,
        value as *const core::ffi::c_void,
        (ptr.offset_from(value) as usize) * core::mem::size_of::<WCHAR>(),
    );
    day[3 as usize] = 0 as WCHAR;
    st.wDayOfWeek = HTTP_ParseWkday(core::ptr::addr_of_mut!(day) as *mut WCHAR as LPCWSTR);
    if (st.wDayOfWeek as i32) > 6 as i32 {
        WARN!("unexpected weekday %s\n", debugstr_wn(value, ptr.offset_from(value) as core::ffi::c_int));
        return (FALSE) as BOOL;
    }
    ptr = ptr.offset(1);

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    num = wcstoul(ptr as *const WCHAR, core::ptr::addr_of_mut!(nextPtr), 10 as core::ffi::c_int);
    if nextPtr.is_null()
        || (nextPtr as LPCWSTR) <= ptr
        || num == 0
        || num > 31 as core::ffi::c_ulong
    {
        WARN!("unexpected day %s\n", debugstr_w(value));
        return (FALSE) as BOOL;
    }
    ptr = nextPtr as LPCWSTR;
    st.wDay = num as WORD;

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    monthPtr = core::ptr::addr_of_mut!(month) as *mut WCHAR;
    while iswspace(*ptr) == 0
        && (monthPtr.offset_from(core::ptr::addr_of_mut!(month) as *mut WCHAR) as isize)
            < (ARRAY_SIZE!(month) as isize - 1 as isize)
    {
        *monthPtr = *ptr;
        monthPtr = monthPtr.offset(1);
        ptr = ptr.offset(1);
    }
    *monthPtr = 0 as WCHAR;
    st.wMonth = HTTP_ParseMonth(core::ptr::addr_of_mut!(month) as *mut WCHAR as LPCWSTR);
    if st.wMonth == 0 || (st.wMonth as i32) > 12 as i32 {
        WARN!("unexpected month %s\n", debugstr_w(core::ptr::addr_of_mut!(month) as *mut WCHAR as LPCWSTR));
        return (FALSE) as BOOL;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    num = wcstoul(ptr as *const WCHAR, core::ptr::addr_of_mut!(nextPtr), 10 as core::ffi::c_int);
    if nextPtr.is_null()
        || (nextPtr as LPCWSTR) <= ptr
        || num < 1601 as core::ffi::c_ulong
        || num > 30827 as core::ffi::c_ulong
    {
        ERR!("unexpected year %s\n", debugstr_w(value));
        return (FALSE) as BOOL;
    }
    ptr = nextPtr as LPCWSTR;
    st.wYear = num as WORD;

    if HTTP_ParseTime(core::ptr::addr_of_mut!(st), core::ptr::addr_of_mut!(ptr)) == 0 {
        return (FALSE) as BOOL;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if wcscmp(ptr as *const WCHAR, RUSTCONV_WSTR_36C38BB88E93.as_ptr()) != 0
        && wcscmp(ptr as *const WCHAR, RUSTCONV_WSTR_0F1CE9F221F0.as_ptr()) != 0
    {
        ERR!("unexpected time zone %s\n", debugstr_w(ptr as *const WCHAR));
        return (FALSE) as BOOL;
    }
    return SystemTimeToFileTime(core::ptr::addr_of_mut!(st), ft);
}

unsafe extern "C" fn HTTP_ParseWeekday(day: LPCWSTR) -> WORD {
    static mut days: [*const u16; 7] = [RUSTCONV_WSTR_D64F8938FF94.as_ptr(),
                                     RUSTCONV_WSTR_6A731798D94E.as_ptr(),
                                     RUSTCONV_WSTR_2FE99F0F43BD.as_ptr(),
                                     RUSTCONV_WSTR_A612E5605E46.as_ptr(),
                                     RUSTCONV_WSTR_8B94B01949FD.as_ptr(),
                                     RUSTCONV_WSTR_57B2B0AA2277.as_ptr(),
                                     RUSTCONV_WSTR_7AB381E1618D.as_ptr()];
    let _days_cols: usize = 10 as usize;
    let mut i: u32;
    i = 0 as u32;
    while (i as usize) < (ARRAY_SIZE!(days) as usize) {
        let row: *const u16 = *(&raw const days as *const *const u16).add(i as usize);
        if wcsicmp(day, row) == 0 {
            return i as WORD;
        }
        i = i.wrapping_add(1);
    }

    /* Invalid */
    return 7 as WORD;
}

unsafe extern "C" fn HTTP_ParseRfc850Date(value: LPCWSTR, ft: *mut FILETIME) -> BOOL {
    let mut nextPtr: *mut WCHAR = core::ptr::null_mut();
    let mut day: [WCHAR; 10] = [0; 10];
    let mut month: [WCHAR; 4] = [0; 4];
    let mut monthPtr: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: LPCWSTR = core::ptr::null();
    let mut num: core::ffi::c_ulong = 0;
    let mut st: SYSTEMTIME = core::mem::zeroed();

    ptr = wcschr(value, ',' as WCHAR) as LPCWSTR;
    if ptr.is_null() {
        return FALSE as BOOL;
    }
    if ptr.offset_from(value) as core::ffi::c_longlong == 3 as core::ffi::c_longlong {
        memcpy(
            day.as_mut_ptr() as *mut core::ffi::c_void,
            value as *const core::ffi::c_void,
            (ptr.offset_from(value) as usize) * core::mem::size_of::<WCHAR>(),
        );
        day[3 as usize] = 0 as WCHAR;
        st.wDayOfWeek = HTTP_ParseWkday(day.as_ptr());
        if st.wDayOfWeek > 6 as WORD {
            ERR!(
                "unexpected weekday %s\n",
                debugstr_wn(value, ptr.offset_from(value) as core::ffi::c_int)
            );
            return FALSE as BOOL;
        }
    } else if (ptr.offset_from(value) as usize) < ARRAY_SIZE!(day) as usize {
        memcpy(
            day.as_mut_ptr() as *mut core::ffi::c_void,
            value as *const core::ffi::c_void,
            (ptr.offset_from(value) as usize) * core::mem::size_of::<WCHAR>(),
        );
        day[(ptr.offset_from(value) as usize) + 1 as usize] = 0 as WCHAR;
        st.wDayOfWeek = HTTP_ParseWeekday(day.as_ptr());
        if st.wDayOfWeek > 6 as WORD {
            ERR!(
                "unexpected weekday %s\n",
                debugstr_wn(value, ptr.offset_from(value) as core::ffi::c_int)
            );
            return FALSE as BOOL;
        }
    } else {
        ERR!(
            "unexpected weekday %s\n",
            debugstr_wn(value, ptr.offset_from(value) as core::ffi::c_int)
        );
        return FALSE as BOOL;
    }
    ptr = ptr.offset(1);

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    num = wcstoul(ptr, core::ptr::addr_of_mut!(nextPtr), 10 as core::ffi::c_int);
    if nextPtr.is_null()
        || nextPtr <= ptr as *mut WCHAR
        || num == 0
        || num > 31 as core::ffi::c_ulong
    {
        ERR!("unexpected day %s\n", debugstr_w(value));
        return FALSE as BOOL;
    }
    ptr = nextPtr as LPCWSTR;
    st.wDay = num as WORD;

    if *ptr != '-' as WCHAR {
        ERR!("unexpected month format %s\n", debugstr_w(ptr));
        return FALSE as BOOL;
    }
    ptr = ptr.offset(1);

    monthPtr = month.as_mut_ptr();
    while *ptr != '-' as WCHAR
        && (monthPtr.offset_from(month.as_mut_ptr()) as usize) < ARRAY_SIZE!(month) as usize - 1 as usize
    {
        *monthPtr = *ptr;
        monthPtr = monthPtr.offset(1);
        ptr = ptr.offset(1);
    }
    *monthPtr = 0 as WCHAR;
    st.wMonth = HTTP_ParseMonth(month.as_ptr());
    if st.wMonth == 0 || st.wMonth > 12 as WORD {
        ERR!("unexpected month %s\n", debugstr_w(month.as_ptr()));
        return FALSE as BOOL;
    }

    if *ptr != '-' as WCHAR {
        ERR!("unexpected year format %s\n", debugstr_w(ptr));
        return FALSE as BOOL;
    }
    ptr = ptr.offset(1);

    num = wcstoul(ptr, core::ptr::addr_of_mut!(nextPtr), 10 as core::ffi::c_int);
    if nextPtr.is_null()
        || nextPtr <= ptr as *mut WCHAR
        || num < 1601 as core::ffi::c_ulong
        || num > 30827 as core::ffi::c_ulong
    {
        ERR!("unexpected year %s\n", debugstr_w(value));
        return FALSE as BOOL;
    }
    ptr = nextPtr as LPCWSTR;
    st.wYear = num as WORD;

    if HTTP_ParseTime(core::ptr::addr_of_mut!(st), core::ptr::addr_of_mut!(ptr)) == 0 {
        return FALSE as BOOL;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if (wcscmp(ptr, RUSTCONV_WSTR_36C38BB88E93.as_ptr()) != 0)
        && (wcscmp(ptr, RUSTCONV_WSTR_0F1CE9F221F0.as_ptr()) != 0)
    {
        ERR!("unexpected time zone %s\n", debugstr_w(ptr));
        return FALSE as BOOL;
    }
    return SystemTimeToFileTime(core::ptr::addr_of_mut!(st), ft);
}

unsafe extern "C" fn HTTP_ParseDate(value: LPCWSTR, ft: *mut FILETIME) -> BOOL {
    let mut ret: BOOL;
    if wcscmp(value, RUSTCONV_WSTR_4F8320D91E97.as_ptr()) == 0 {
        (*ft).dwHighDateTime = 0;
        (*ft).dwLowDateTime = (*ft).dwHighDateTime;
        ret = (TRUE as i32);
    } else if !wcschr(value, ',' as u16).is_null() {
        ret = HTTP_ParseRfc1123Date(value, ft);
        if ret == 0 {
            ret = HTTP_ParseRfc850Date(value, ft);
            if ret == 0 {
                ERR!("unexpected date format %s\n", debugstr_w(value));
            }
        }
    } else {
        ret = HTTP_ParseDateAsAsctime(value, ft);
        if ret == 0 {
            ERR!("unexpected date format %s\n", debugstr_w(value));
        }
    }
    return ret;
}

unsafe extern "C" fn HTTP_ProcessExpires(mut request: *mut http_request_t) {
    let mut expirationFound: BOOL = (FALSE as i32);
    let mut headerIndex: i32;

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));

    /* Look for a Cache-Control header with a max-age directive, as it takes
     * precedence over the Expires header.
     */
    headerIndex = HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_8608CDBEF6F5.as_ptr(), 0, (FALSE) as BOOL);
    if headerIndex != -1 {
        let ccHeader: LPHTTPHEADERW = (*request).custHeaders.offset(headerIndex as isize);
        let mut ptr: LPWSTR;

        ptr = (*ccHeader).lpszValue;
        while !ptr.is_null() && *ptr != 0 {
            let mut comma: LPWSTR = wcschr(ptr, ',' as u16) as LPWSTR;
            let mut end: LPWSTR;
            let mut equal: LPWSTR;

            if !comma.is_null() {
                end = comma;
            } else {
                end = ptr.offset(lstrlenW(ptr) as isize);
            }
            equal = end.offset(-(1 as isize));
            while equal > ptr && *equal != '=' as u16 {
                equal = equal.offset(-1);
            }
            if *equal == '=' as u16 {
                if wcsnicmp(
                    ptr,
                    RUSTCONV_WSTR_6B7CD1B6E666.as_ptr(),
                    (equal.offset_from(ptr) - 1 as isize) as usize,
                ) == 0
                {
                    let mut nextPtr: LPWSTR = core::mem::zeroed();
                    let mut age: u32;

                    age = wcstoul(
                        equal.offset(1 as isize),
                        core::ptr::addr_of_mut!(nextPtr),
                        10,
                    );
                    if nextPtr > equal.offset(1 as isize) {
                        let mut ft: LARGE_INTEGER = core::mem::zeroed();

                        NtQuerySystemTime(core::ptr::addr_of_mut!(ft));
                        /* Age is in seconds, FILETIME resolution is in
                         * 100 nanosecond intervals.
                         */
                        ft.QuadPart += (age as i64) * (1000000 as i64);
                        (*request).expires.dwLowDateTime = ft.u.LowPart;
                        (*request).expires.dwHighDateTime = ft.u.HighPart as DWORD;
                        expirationFound = (TRUE as i32);
                    }
                }
            }
            if !comma.is_null() {
                ptr = comma.offset(1 as isize);
                while iswspace((*ptr as i32) as u16) != 0 {
                    ptr = ptr.offset(1);
                }
            } else {
                ptr = core::ptr::null_mut();
            }
        }
    }
    if expirationFound == 0 {
        headerIndex = HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_6334819878A8.as_ptr(), 0, (FALSE) as BOOL);
        if headerIndex != -1 {
            let expiresHeader: LPHTTPHEADERW = (*request).custHeaders.offset(headerIndex as isize);
            let mut ft: FILETIME = core::mem::zeroed();

            if HTTP_ParseDate((*expiresHeader).lpszValue, core::ptr::addr_of_mut!(ft)) != 0 {
                expirationFound = (TRUE as i32);
                (*request).expires = ft;
            }
        }
    }
    if expirationFound == 0 {
        let mut t: LARGE_INTEGER = core::mem::zeroed();

        /* With no known age, default to 10 minutes until expiration. */
        NtQuerySystemTime(core::ptr::addr_of_mut!(t));
        // http.c:4858 `10 * 60 * (ULONGLONG)10000000`: the cast makes the product 64-bit.
        t.QuadPart += 10 * 60 * 10_000_000i64;
        (*request).expires.dwLowDateTime = t.u.LowPart;
        (*request).expires.dwHighDateTime = t.u.HighPart as DWORD;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
}

unsafe extern "C" fn HTTP_ProcessLastModified(request: *mut http_request_t) {
    let mut headerIndex: i32;

    EnterCriticalSection(&raw mut (*request).headers_section);

    headerIndex = HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_D0CD3835A5E1.as_ptr(), 0, (FALSE) as BOOL);
    if headerIndex != -1 {
        let mut expiresHeader: LPHTTPHEADERW = (*request).custHeaders.offset(headerIndex as isize);
        let mut ft: FILETIME = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };

        if HTTP_ParseDate((*expiresHeader).lpszValue, &raw mut ft) != 0 {
            (*request).last_modified = ft;
        }
    }

    LeaveCriticalSection(&raw mut (*request).headers_section);
}

unsafe extern "C" fn http_process_keep_alive(req: *mut http_request_t) {
    let mut connection: *const u16 = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    let mut index: ::core::ffi::c_int;

    EnterCriticalSection(core::ptr::addr_of_mut!((*req).headers_section));

    if {
        index = HTTP_GetCustomHeaderIndex(req, RUSTCONV_WSTR_A3152422BF09.as_ptr(), 0, (FALSE) as BOOL) as ::core::ffi::c_int;
        index != -1
    } || {
        index = HTTP_GetCustomHeaderIndex(req, RUSTCONV_WSTR_88A4A8D1971F.as_ptr(), 0, (FALSE) as BOOL) as ::core::ffi::c_int;
        index != -1
    } {
        connection = (*(*req).custHeaders.offset(index as isize)).lpszValue as *const u16;
    }
    (*(*req).netconn).keep_alive = has_keep_alive((*req).version as *const u16, connection);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*req).headers_section));
}

unsafe extern "C" fn open_http_connection(request: *mut http_request_t, reusing: *mut BOOL) -> DWORD {
    let mut netconn: *mut netconn_t = core::ptr::null_mut::<netconn_t>();
    let mut res: DWORD = 0;

    if !(*request).netconn.is_null() {
        if NETCON_is_alive((*request).netconn) != 0
            && drain_content(request, (TRUE) as BOOL) == ERROR_SUCCESS
        {
            reset_data_stream(request);
            *reusing = (TRUE as i32);
            return ERROR_SUCCESS;
        }

        free_netconn((*request).netconn);
        (*request).netconn = core::ptr::null_mut::<netconn_t>();
    }

    reset_data_stream(request);

    res = HTTP_ResolveName(request);
    if res != ERROR_SUCCESS {
        return res;
    }

    EnterCriticalSection(&raw mut connection_pool_cs);

    while list_empty(&raw mut (*(*request).server).conn_pool) == 0 {
        netconn = (list_head(&raw mut (*(*request).server).conn_pool) as *mut ::core::ffi::c_char)
            .offset(
                -(core::mem::offset_of!(netconn_t, pool_entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut netconn_t;
        list_remove(&raw mut (*netconn).pool_entry);

        if is_valid_netconn(netconn) != 0 && NETCON_is_alive(netconn) != 0 {
            break;
        }

        free_netconn(netconn);
        netconn = core::ptr::null_mut::<netconn_t>();
    }

    LeaveCriticalSection(&raw mut connection_pool_cs);

    if !netconn.is_null() {
        (*request).netconn = netconn;
        *reusing = (TRUE as i32);
        return ERROR_SUCCESS;
    }

    INTERNET_SendCallback(
        &raw mut (*request).hdr,
        (*request).hdr.dwContext,
        INTERNET_STATUS_CONNECTING_TO_SERVER,
        &raw mut (*(*request).server).addr_str as *mut ::core::ffi::c_char as LPVOID,
        strlen(&raw mut (*(*request).server).addr_str as *mut ::core::ffi::c_char)
            .wrapping_add(1 as size_t) as DWORD,
    );

    res = create_netconn(
        if !(*request).proxy.is_null() {
            (*request).proxy
        } else {
            (*request).server
        },
        (*request).security_flags,
        (((*request).hdr.ErrorMask & INTERNET_ERROR_MASK_COMBINED_SEC_CERT) != 0)
            as ::core::ffi::c_int,
        (*request).hdr.connect_timeout as DWORD,
        &raw mut netconn,
    );
    if res != ERROR_SUCCESS {
        ERR!("create_netconn failed: %lu\n", res);
        return res;
    }

    (*request).netconn = netconn;

    INTERNET_SendCallback(
        &raw mut (*request).hdr,
        (*request).hdr.dwContext,
        INTERNET_STATUS_CONNECTED_TO_SERVER,
        &raw mut (*(*request).server).addr_str as *mut ::core::ffi::c_char as LPVOID,
        strlen(&raw mut (*(*request).server).addr_str as *mut ::core::ffi::c_char)
            .wrapping_add(1 as size_t) as DWORD,
    );

    *reusing = (FALSE as i32);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn build_ascii_request(
    str: *const WCHAR,
    data: *mut ::core::ffi::c_void,
    data_len: DWORD,
    out_len: *mut DWORD,
) -> *mut ::core::ffi::c_char {
    let mut len: ::core::ffi::c_int = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        str as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    ret = malloc((len as DWORD).wrapping_add(data_len) as size_t) as *mut ::core::ffi::c_char;
    if ret.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        str as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ret as LPSTR,
        len,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    if data_len != 0 {
        memcpy(
            ret.offset(len as isize)
                .offset(-(1 as ::core::ffi::c_int as isize))
                as *mut ::core::ffi::c_void,
            data,
            data_len as size_t,
        );
    }
    *out_len = (len as DWORD)
        .wrapping_add(data_len)
        .wrapping_sub(1 as DWORD);
    *ret.offset(*out_len as isize) = 0 as ::core::ffi::c_char;
    return ret;
}

unsafe extern "C" fn set_content_length_header(request: *mut http_request_t, len: DWORD, flags: DWORD) {
    let mut buf = [0 as WCHAR; ARRAY_SIZE!(RUSTCONV_WSTR_AB686C5069C2) as usize + 10];

    _snwprintf(
        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
        ARRAY_SIZE!(buf) as usize,
        RUSTCONV_WSTR_AB686C5069C2.as_ptr(),
        len,
    );
    HTTP_HttpAddRequestHeadersW(
        request,
        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
        !(0),
        flags,
    );
}

unsafe extern "C" fn HTTP_HttpSendRequestW(
    request: *mut http_request_t,
    lpszHeaders: LPCWSTR,
    mut dwHeaderLength: DWORD,
    lpOptional: LPVOID,
    dwOptionalLength: DWORD,
    dwContentLength: DWORD,
    bEndRequest: BOOL,
) -> DWORD {
    let mut redirected: BOOL = (FALSE as i32);
    let mut secure_proxy_connect: BOOL = (FALSE as i32);
    let mut loop_next: BOOL = 0;
    let mut request_header: *mut WCHAR = core::ptr::null_mut();
    let mut responseLen: INT = 0;
    let mut cnt: INT = 0;
    let mut res: DWORD = 0;
    let mut appinfo_agent: *const WCHAR = core::ptr::null();

    if TRACE_ON!(__wine_dbch_wininet) != 0 {
        TRACE!("--> %p\n", request);
    }

    assert!((*request).hdr.htype == WH_HHTTPREQ);

    /* if the verb is NULL default to GET */
    if (*request).verb.is_null() {
        (*request).verb = wcsdup(RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()) as LPWSTR;
    }

    HTTP_ProcessHeader(request, RUSTCONV_WSTR_586CEFC513BD.as_ptr(), (*(*request).server).canon_host_port,
                       HTTP_ADDREQ_FLAG_ADD_IF_NEW | HTTP_ADDHDR_FLAG_REQ);

    if dwContentLength != 0 || wcscmp((*request).verb, RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()) != 0
    {
        set_content_length_header(request, dwContentLength, HTTP_ADDREQ_FLAG_ADD_IF_NEW);
        (*request).bytesToWrite = dwContentLength;
    }

    appinfo_agent = (*(*(*request).session).appInfo).agent as *const WCHAR;

    if !appinfo_agent.is_null() && *appinfo_agent != 0 {
        let mut agent_header: *mut WCHAR = core::ptr::null_mut();
        let mut len: core::ffi::c_int;

        len = lstrlenW(appinfo_agent) + lstrlenW(RUSTCONV_WSTR_C91DF765AA08.as_ptr());
        agent_header = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        _snwprintf(agent_header, len as usize, RUSTCONV_WSTR_C91DF765AA08.as_ptr(), appinfo_agent);

        HTTP_HttpAddRequestHeadersW(request, agent_header, (lstrlenW(agent_header)) as DWORD, HTTP_ADDREQ_FLAG_ADD_IF_NEW);
        free((agent_header).cast());
    }
    if (*request).hdr.dwFlags & INTERNET_FLAG_PRAGMA_NOCACHE != 0
    {
        HTTP_HttpAddRequestHeadersW(request, RUSTCONV_WSTR_B4B1F2A9F910.as_ptr(),
                                    (lstrlenW(RUSTCONV_WSTR_B4B1F2A9F910.as_ptr())) as DWORD, HTTP_ADDREQ_FLAG_ADD_IF_NEW);
    }
    if ((*request).hdr.dwFlags & INTERNET_FLAG_NO_CACHE_WRITE != 0)
        && wcscmp((*request).verb, RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()) != 0
    {
        HTTP_HttpAddRequestHeadersW(request, RUSTCONV_WSTR_2A26A0663E22.as_ptr(),
                                    (lstrlenW(RUSTCONV_WSTR_2A26A0663E22.as_ptr())) as DWORD, HTTP_ADDREQ_FLAG_ADD_IF_NEW);
    }

    /* add the headers the caller supplied */
    if !lpszHeaders.is_null() {
        if dwHeaderLength == 0 {
            dwHeaderLength = lstrlenW(lpszHeaders) as DWORD;
        }

        HTTP_HttpAddRequestHeadersW(request, lpszHeaders, dwHeaderLength, HTTP_ADDREQ_FLAG_ADD | HTTP_ADDREQ_FLAG_REPLACE);
    }

    'lend: {
        'retry: loop {
            'body: {
                let mut len: DWORD = 0;
                let mut data_len: DWORD = dwOptionalLength;
                let mut reusing_connection: BOOL = 0;
                let mut ascii_req: *mut core::ffi::c_char = core::ptr::null_mut();

                loop_next = (FALSE as i32);

                if redirected != 0 {
                    (*request).contentLength = (!(0)) as ULONGLONG;
                    (*request).bytesToWrite = 0;
                }

                if TRACE_ON!(__wine_dbch_wininet) != 0 {
                    let mut host: *mut HTTPHEADERW = core::ptr::null_mut();

                    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                    host = HTTP_GetHeader(request, RUSTCONV_WSTR_586CEFC513BD.as_ptr()) as *mut HTTPHEADERW;
                    TRACE!("Going to url %s %s\n",
                        debugstr_w((*host).lpszValue as *const WCHAR),
                        debugstr_w((*request).path as *const WCHAR));
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
                }

                HTTP_FixURL(request);
                if (*request).hdr.dwFlags & INTERNET_FLAG_KEEP_CONNECTION != 0
                {
                    HTTP_ProcessHeader(request, RUSTCONV_WSTR_A3152422BF09.as_ptr(), RUSTCONV_WSTR_42EB27565792.as_ptr(),
                               HTTP_ADDHDR_FLAG_REQ | HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD);
                }
                HTTP_InsertAuthorization(request, ((*request).authInfo).cast(), RUSTCONV_WSTR_C10D0437E766.as_ptr());
                HTTP_InsertAuthorization(request, ((*request).proxyAuthInfo).cast(), RUSTCONV_WSTR_322785C37DFA.as_ptr());

                if (*request).hdr.dwFlags & INTERNET_FLAG_NO_COOKIES == 0
                {
                    HTTP_InsertCookies(request);
                }

                res = open_http_connection(request, core::ptr::addr_of_mut!(reusing_connection));
                if res != ERROR_SUCCESS {
                    break 'retry;
                }

                if reusing_connection == 0 && ((*request).hdr.dwFlags & INTERNET_FLAG_SECURE != 0)
                {
                    if !(*request).proxy.is_null() {
                        secure_proxy_connect = (TRUE as i32);
                    } else {
                        res = NETCON_secure_connect((*request).netconn, (*request).server);
                        if res != ERROR_SUCCESS {
                            WARN!("failed to upgrade to secure connection\n");
                            http_release_netconn(request, (FALSE) as BOOL);
                            break 'retry;
                        }
                    }
                }
                if secure_proxy_connect != 0 {
                    let target: *const WCHAR = (*(*request).server).host_port;

                    if HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_ED17B3000797.as_ptr(), 0, (TRUE) as BOOL) >= 0
                    {
                        set_content_length_header(request, 0, HTTP_ADDREQ_FLAG_REPLACE);
                    }

                    request_header = build_request_header(request, RUSTCONV_WSTR_F870C78342B8.as_ptr(), target, RUSTCONV_WSTR_C929203C8982.as_ptr(), (TRUE) as BOOL);
                } else if !(*request).proxy.is_null() && ((*request).hdr.dwFlags & INTERNET_FLAG_SECURE == 0)
                {
                    let url: *mut WCHAR = build_proxy_path_url(request);
                    request_header = build_request_header(request, (*request).verb, url, (*request).version, (TRUE) as BOOL);
                    free((url).cast());
                } else {
                    if !(*request).proxy.is_null() && HTTP_GetCustomHeaderIndex(request, RUSTCONV_WSTR_ED17B3000797.as_ptr(), 0, (TRUE) as BOOL) >= 0
                    {
                        set_content_length_header(request, dwContentLength, HTTP_ADDREQ_FLAG_REPLACE);
                    }

                    request_header = build_request_header(request, (*request).verb, (*request).path, (*request).version, (TRUE) as BOOL);
                }

                /* send the request as ASCII, tack on the optional data */
                if lpOptional.is_null() || redirected != 0 || secure_proxy_connect != 0 {
                    data_len = 0;
                }

                ascii_req = build_ascii_request(request_header, lpOptional, data_len, core::ptr::addr_of_mut!(len));
                free((request_header).cast());

                INTERNET_SendCallback(core::ptr::addr_of_mut!((*request).hdr), (*request).hdr.dwContext,
                              INTERNET_STATUS_SENDING_REQUEST, core::ptr::null_mut(), 0);

                NETCON_set_timeout((*request).netconn, (TRUE) as BOOL, (*request).hdr.send_timeout);
                res = NETCON_send((*request).netconn, ascii_req as *const c_void, (len) as size_t, 0, core::ptr::addr_of_mut!(cnt));
                free((ascii_req).cast());
                if res != ERROR_SUCCESS {
                    TRACE!("send failed: %lu\n", res);
                    if reusing_connection == 0 {
                        break 'retry;
                    }
                    http_release_netconn(request, (FALSE) as BOOL);
                    loop_next = (TRUE as i32);
                    break 'body;
                }

                (*request).bytesWritten = data_len;

                INTERNET_SendCallback(core::ptr::addr_of_mut!((*request).hdr), (*request).hdr.dwContext,
                              INTERNET_STATUS_REQUEST_SENT,
                              core::ptr::addr_of_mut!(len) as LPVOID, core::mem::size_of::<DWORD>() as DWORD);

                if bEndRequest != 0
                {
                    let mut dwBufferSize: DWORD = 0;

                    INTERNET_SendCallback(core::ptr::addr_of_mut!((*request).hdr), (*request).hdr.dwContext,
                                INTERNET_STATUS_RECEIVING_RESPONSE, core::ptr::null_mut(), 0);

                    if HTTP_GetResponseHeaders(request, core::ptr::addr_of_mut!(responseLen)) != 0
                    {
                        http_release_netconn(request, (FALSE) as BOOL);
                        res = ERROR_INTERNET_CONNECTION_ABORTED;
                        break 'lend;
                    }
                    /* FIXME: We should know that connection is closed before sending
                     * headers. Otherwise wrong callbacks are executed */
                    if responseLen == 0 && reusing_connection != 0 {
                        http_release_netconn(request, (FALSE) as BOOL);
                        loop_next = (TRUE as i32);
                        break 'body;
                    }

                    INTERNET_SendCallback(core::ptr::addr_of_mut!((*request).hdr), (*request).hdr.dwContext,
                                INTERNET_STATUS_RESPONSE_RECEIVED, (core::ptr::addr_of_mut!(responseLen)).cast(),
                                core::mem::size_of::<DWORD>() as DWORD);

                    http_process_keep_alive(request);
                    HTTP_ProcessCookies(request);
                    HTTP_ProcessExpires(request);
                    HTTP_ProcessLastModified(request);

                    res = set_content_length(request);
                    if res != ERROR_SUCCESS {
                        break 'lend;
                    }
                    if (*request).contentLength == 0 && secure_proxy_connect == 0 {
                        http_release_netconn(request, (TRUE) as BOOL);
                    }

                    if (*request).hdr.dwFlags & INTERNET_FLAG_NO_AUTO_REDIRECT == 0 && responseLen != 0
                    {
                        let mut new_url: *mut WCHAR = core::ptr::null_mut();

                        match (*request).status_code {
                            HTTP_STATUS_REDIRECT | HTTP_STATUS_MOVED | HTTP_STATUS_REDIRECT_KEEP_VERB | HTTP_STATUS_REDIRECT_METHOD => {
                                'sw: {
                                    new_url = get_redirect_url(request);
                                    if new_url.is_null() {
                                        break 'sw;
                                    }

                                    if wcscmp((*request).verb, RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()) != 0 && wcscmp((*request).verb, RUSTCONV_WSTR_243FB8942E24.as_ptr()) != 0 &&
                                        (*request).status_code != HTTP_STATUS_REDIRECT_KEEP_VERB
                                    {
                                        free(((*request).verb).cast());
                                        (*request).verb = wcsdup(RUSTCONV_WSTR_E74DEDC2DB88.as_ptr());
                                    }
                                    http_release_netconn(request, ((drain_content(request, (FALSE) as BOOL) == ERROR_SUCCESS)) as i32);
                                    res = HTTP_HandleRedirect(request, new_url);
                                    free((new_url).cast());
                                    if res == ERROR_SUCCESS {
                                        loop_next = (TRUE as i32);
                                    }
                                    redirected = (TRUE as i32);
                                }
                            }
                            _ => {}
                        }
                    }
                    if (*request).hdr.dwFlags & INTERNET_FLAG_NO_AUTH == 0 && res == ERROR_SUCCESS
                    {
                        let mut szAuthValue: [WCHAR; 2048] = [0; 2048];
                        dwBufferSize = 2048;
                        if (*request).status_code == HTTP_STATUS_DENIED
                        {
                            let mut host: *mut WCHAR = wcsdup((*(*request).server).canon_host_port) as *mut WCHAR;
                            let mut dwIndex: DWORD = 0;
                            while HTTP_HttpQueryInfoW(request, HTTP_QUERY_WWW_AUTHENTICATE, core::ptr::addr_of_mut!(szAuthValue) as LPVOID, core::ptr::addr_of_mut!(dwBufferSize), core::ptr::addr_of_mut!(dwIndex)) == ERROR_SUCCESS
                            {
                                if HTTP_DoAuthorization(request, core::ptr::addr_of_mut!(szAuthValue) as *mut WCHAR as LPCWSTR,
                                                         (core::ptr::addr_of_mut!((*request).authInfo)).cast(),
                                                         (*(*request).session).userName,
                                                         (*(*request).session).password, host as LPWSTR) != 0
                                {
                                    if drain_content(request, (TRUE) as BOOL) != ERROR_SUCCESS
                                    {
                                        http_release_netconn(request, (FALSE) as BOOL);
                                    }
                                    loop_next = (TRUE as i32);
                                    break;
                                }

                                dwBufferSize = 2048;
                            }
                            free((host).cast());

                            if loop_next == 0 {
                                destroy_authinfo(((*request).authInfo).cast());
                                (*request).authInfo = core::ptr::null_mut();
                            }
                        }
                        if (*request).status_code == HTTP_STATUS_PROXY_AUTH_REQ
                        {
                            let mut dwIndex: DWORD = 0;
                            while HTTP_HttpQueryInfoW(request, HTTP_QUERY_PROXY_AUTHENTICATE, core::ptr::addr_of_mut!(szAuthValue) as LPVOID, core::ptr::addr_of_mut!(dwBufferSize), core::ptr::addr_of_mut!(dwIndex)) == ERROR_SUCCESS
                            {
                                if HTTP_DoAuthorization(request, core::ptr::addr_of_mut!(szAuthValue) as *mut WCHAR as LPCWSTR,
                                                         (core::ptr::addr_of_mut!((*request).proxyAuthInfo)).cast(),
                                                         (*(*(*request).session).appInfo).proxyUsername,
                                                         (*(*(*request).session).appInfo).proxyPassword,
                                                         core::ptr::null_mut()) != 0
                                {
                                    if drain_content(request, (TRUE) as BOOL) != ERROR_SUCCESS
                                    {
                                        http_release_netconn(request, (FALSE) as BOOL);
                                    }
                                    loop_next = (TRUE as i32);
                                    break;
                                }

                                dwBufferSize = 2048;
                            }

                            if loop_next == 0 {
                                destroy_authinfo(((*request).proxyAuthInfo).cast());
                                (*request).proxyAuthInfo = core::ptr::null_mut();
                            }
                        }
                    }
                    if secure_proxy_connect != 0 && (*request).status_code == HTTP_STATUS_OK
                    {
                        res = NETCON_secure_connect((*request).netconn, (*request).server);
                        if res != ERROR_SUCCESS
                        {
                            WARN!("failed to upgrade to secure proxy connection\n");
                            http_release_netconn(request, (FALSE) as BOOL);
                            break 'retry;
                        }
                        remove_header(request, RUSTCONV_WSTR_322785C37DFA.as_ptr(), (TRUE) as BOOL);
                        destroy_authinfo(((*request).proxyAuthInfo).cast());
                        (*request).proxyAuthInfo = core::ptr::null_mut();
                        (*request).contentLength = 0;
                        (*request).netconn_stream.content_length = 0;

                        secure_proxy_connect = (FALSE as i32);
                        loop_next = (TRUE as i32);
                    }
                } else {
                    res = ERROR_SUCCESS;
                }
            }
            if loop_next == 0 {
                break;
            }
        }
    }

    /* TODO: send notification for P3P header */

    if res == ERROR_SUCCESS {
        create_cache_entry(request);
    }

    if (*(*(*request).session).appInfo).hdr.dwFlags & INTERNET_FLAG_ASYNC != 0
    {
        if res == ERROR_SUCCESS {
            if bEndRequest != 0 && (*request).contentLength != 0 && (*request).bytesWritten == (*request).bytesToWrite {
                HTTP_ReceiveRequestData(request);
            } else {
                send_request_complete(request,
                        if (*(*request).session).hdr.dwInternalFlags & INET_OPENURL != 0 { (*request).hdr.hInternet as DWORD_PTR } else { 1 }, 0);
            }
        } else {
            send_request_complete(request, 0, res);
        }
    }

    TRACE!("<--\n");
    return res;
}

unsafe extern "C" fn AsyncHttpSendRequestProc(hdr: *mut task_header_t) {
    let task: *mut send_request_task_t = hdr as *mut send_request_task_t;
    let request: *mut http_request_t = (*task).hdr.hdr as *mut http_request_t;
    TRACE!("%p\n", request);
    HTTP_HttpSendRequestW(
        request,
        (*task).headers as LPCWSTR,
        (*task).headers_len,
        (*task).optional as LPVOID,
        (*task).optional_len,
        (*task).content_len,
        (*task).end_request,
    );
    free((*task).headers as *mut core::ffi::c_void);
}

unsafe extern "C" fn HTTP_HttpEndRequestW(
    request: *mut http_request_t,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> DWORD {
    let mut responseLen: INT = 0;
    let mut res: DWORD = ERROR_SUCCESS;

    if is_valid_netconn((*request).netconn) == 0 {
        WARN!("Not connected\n");
        send_request_complete(request, 0, ERROR_INTERNET_OPERATION_CANCELLED);
        return ERROR_INTERNET_OPERATION_CANCELLED;
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*request).hdr),
        (*request).hdr.dwContext,
        INTERNET_STATUS_RECEIVING_RESPONSE,
        core::ptr::null_mut(),
        0,
    );

    if HTTP_GetResponseHeaders(request, core::ptr::addr_of_mut!(responseLen)) != 0 || responseLen == 0 {
        res = ERROR_HTTP_HEADER_NOT_FOUND;
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*request).hdr),
        (*request).hdr.dwContext,
        INTERNET_STATUS_RESPONSE_RECEIVED,
        core::ptr::addr_of_mut!(responseLen) as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    );

    /* process cookies here. Is this right? */
    http_process_keep_alive(request);
    HTTP_ProcessCookies(request);
    HTTP_ProcessExpires(request);
    HTTP_ProcessLastModified(request);

    res = set_content_length(request);
    if res == ERROR_SUCCESS {
        if (*request).contentLength == 0 {
            http_release_netconn(request, (TRUE) as BOOL);
        }
    }

    if res == ERROR_SUCCESS && ((*request).hdr.dwFlags & INTERNET_FLAG_NO_AUTO_REDIRECT) == 0 {
        'sw: {
            match (*request).status_code {
                HTTP_STATUS_REDIRECT | HTTP_STATUS_MOVED | HTTP_STATUS_REDIRECT_METHOD | HTTP_STATUS_REDIRECT_KEEP_VERB => {
                    let mut new_url: *mut WCHAR;

                    new_url = get_redirect_url(request);
                    if new_url.is_null() {
                        break 'sw;
                    }

                    if wcscmp((*request).verb as *const u16, RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()) != 0
                        && wcscmp((*request).verb as *const u16, RUSTCONV_WSTR_243FB8942E24.as_ptr()) != 0
                        && (*request).status_code != HTTP_STATUS_REDIRECT_KEEP_VERB
                    {
                        free((*request).verb as *mut core::ffi::c_void);
                        (*request).verb = wcsdup(RUSTCONV_WSTR_E74DEDC2DB88.as_ptr()) as LPWSTR;
                    }
                    http_release_netconn(
                        request,
                        (drain_content(request, (FALSE) as BOOL) == ERROR_SUCCESS) as core::ffi::c_int,
                    );
                    res = HTTP_HandleRedirect(request, new_url);
                    free(new_url as *mut core::ffi::c_void);
                    if res == ERROR_SUCCESS {
                        res = HTTP_HttpSendRequestW(
                            request,
                            core::ptr::null_mut(),
                            0,
                            core::ptr::null_mut(),
                            0,
                            0,
                            (TRUE) as BOOL,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    if res == ERROR_SUCCESS {
        create_cache_entry(request);
    }

    if res == ERROR_SUCCESS && (*request).contentLength != 0 {
        HTTP_ReceiveRequestData(request);
    } else {
        send_request_complete(request, (res == ERROR_SUCCESS) as DWORD_PTR, res);
    }

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn HttpEndRequestA(
    hRequest: HINTERNET,
    lpBuffersOut: LPINTERNET_BUFFERSA,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    if !lpBuffersOut.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    return HttpEndRequestW(hRequest, core::ptr::null_mut(), dwFlags, dwContext);
}

unsafe extern "C" fn AsyncHttpEndRequestProc(hdr: *mut task_header_t) {
    let task: *mut end_request_task_t = hdr as *mut end_request_task_t;
    let req: *mut http_request_t = (*task).hdr.hdr as *mut http_request_t;

    HTTP_HttpEndRequestW(req, (*task).flags, (*task).context as DWORD_PTR);
}

#[no_mangle]
pub unsafe extern "system" fn HttpEndRequestW(
    hRequest: HINTERNET,
    lpBuffersOut: LPINTERNET_BUFFERSW,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut request: *mut http_request_t = core::ptr::null_mut();
    let mut res: DWORD = 0;

    if !lpBuffersOut.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    request = get_handle_object(hRequest) as *mut http_request_t;

    if request.is_null()
        || (*request).hdr.htype as ::core::ffi::c_uint
            != WH_HHTTPREQ as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
        if !request.is_null() {
            WININET_Release(core::ptr::addr_of_mut!((*request).hdr));
        }
        return (FALSE) as BOOL;
    }
    (*request).hdr.dwFlags |= dwFlags;

    if ((*(*(*request).session).appInfo).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD)) != 0 {
        let mut task: *mut end_request_task_t = core::ptr::null_mut();

        task = alloc_async_task(
            core::ptr::addr_of_mut!((*request).hdr),
            Some(AsyncHttpEndRequestProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
            core::mem::size_of::<end_request_task_t>() as size_t,
        ) as *mut end_request_task_t;
        (*task).flags = dwFlags;
        (*task).context = dwContext as DWORD;

        INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr));
        res = ERROR_IO_PENDING as DWORD;
    } else {
        res = HTTP_HttpEndRequestW(request, dwFlags, dwContext);
    }

    WININET_Release(core::ptr::addr_of_mut!((*request).hdr));

    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn HttpSendRequestExA(
    hRequest: HINTERNET,
    lpBuffersIn: LPINTERNET_BUFFERSA,
    lpBuffersOut: LPINTERNET_BUFFERSA,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut BuffersInW: INTERNET_BUFFERSW = core::mem::zeroed();
    let mut rc: BOOL = (FALSE as i32);
    let mut headerlen: DWORD = 0;
    let mut header: LPWSTR = core::ptr::null_mut();

    if !lpBuffersIn.is_null() {
        BuffersInW.dwStructSize = core::mem::size_of::<LPINTERNET_BUFFERSW>() as DWORD;
        if !(*lpBuffersIn).lpcszHeader.is_null() {
            if (*lpBuffersIn).dwHeadersLength == 0
                && *(*lpBuffersIn).lpcszHeader != '\0' as core::ffi::c_char
            {
                SetLastError(ERROR_INVALID_PARAMETER);
                return (FALSE) as BOOL;
            }

            headerlen = MultiByteToWideChar(
                CP_ACP,
                0,
                (*lpBuffersIn).lpcszHeader,
                (*lpBuffersIn).dwHeadersLength as core::ffi::c_int,
                core::ptr::null_mut(),
                0,
            ) as DWORD;
            header = malloc(
                (headerlen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as LPWSTR;
            BuffersInW.lpcszHeader = header as LPCWSTR;
            if BuffersInW.lpcszHeader.is_null() {
                SetLastError(ERROR_OUTOFMEMORY);
                return (FALSE) as BOOL;
            }
            BuffersInW.dwHeadersLength = MultiByteToWideChar(
                CP_ACP,
                0,
                (*lpBuffersIn).lpcszHeader,
                (*lpBuffersIn).dwHeadersLength as core::ffi::c_int,
                header,
                headerlen as core::ffi::c_int,
            ) as DWORD;
        } else {
            BuffersInW.lpcszHeader = core::ptr::null::<WCHAR>();
        }
        BuffersInW.dwHeadersTotal = (*lpBuffersIn).dwHeadersTotal;
        BuffersInW.lpvBuffer = (*lpBuffersIn).lpvBuffer;
        BuffersInW.dwBufferLength = (*lpBuffersIn).dwBufferLength;
        BuffersInW.dwBufferTotal = (*lpBuffersIn).dwBufferTotal;
        BuffersInW.Next = core::ptr::null_mut();
    }

    rc = HttpSendRequestExW(
        hRequest,
        if !lpBuffersIn.is_null() {
            core::ptr::addr_of_mut!(BuffersInW)
        } else {
            core::ptr::null_mut()
        },
        core::ptr::null_mut(),
        dwFlags,
        dwContext,
    );

    free(header as *mut core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn HttpSendRequestExW(
    hRequest: HINTERNET,
    lpBuffersIn: LPINTERNET_BUFFERSW,
    lpBuffersOut: LPINTERNET_BUFFERSW,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut request: *mut http_request_t = core::ptr::null_mut();
    let mut session: *mut http_session_t = core::ptr::null_mut();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut res: DWORD = 0;

    'lend: {
        request = get_handle_object(hRequest) as *mut http_request_t;

        if request.is_null() || (*request).hdr.htype as DWORD != WH_HHTTPREQ as DWORD {
            res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
            break 'lend;
        }

        session = (*request).session;
        assert!((*session).hdr.htype as DWORD == WH_HHTTPSESSION as DWORD);
        hIC = (*session).appInfo;
        assert!((*hIC).hdr.htype as DWORD == WH_HINIT as DWORD);

        if ((*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD) != 0 {
            let mut task: *mut send_request_task_t = core::ptr::null_mut();

            task = alloc_async_task(
                core::ptr::addr_of_mut!((*request).hdr),
                Some(AsyncHttpSendRequestProc),
                core::mem::size_of::<send_request_task_t>() as size_t,
            ) as *mut send_request_task_t;

            if !lpBuffersIn.is_null() {
                let mut size: DWORD = 0 as DWORD;

                if !(*lpBuffersIn).lpcszHeader.is_null() {
                    if (*lpBuffersIn).dwHeadersLength == !(0 as DWORD) {
                        size = ((lstrlenW((*lpBuffersIn).lpcszHeader)
                            + 1 as core::ffi::c_int) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
                            as DWORD;
                    } else {
                        size = ((*lpBuffersIn).dwHeadersLength as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
                            as DWORD;
                    }

                    (*task).headers = malloc(size as size_t) as *mut WCHAR;
                    memcpy(
                        (*task).headers as *mut core::ffi::c_void,
                        (*lpBuffersIn).lpcszHeader as *const core::ffi::c_void,
                        size as size_t,
                    );
                } else {
                    (*task).headers = core::ptr::null_mut();
                }

                (*task).headers_len =
                    (size as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;
                (*task).optional = (*lpBuffersIn).lpvBuffer;
                (*task).optional_len = (*lpBuffersIn).dwBufferLength;
                (*task).content_len = (*lpBuffersIn).dwBufferTotal;
            } else {
                (*task).headers = core::ptr::null_mut();
                (*task).headers_len = 0 as DWORD;
                (*task).optional = core::ptr::null_mut();
                (*task).optional_len = 0 as DWORD;
                (*task).content_len = 0 as DWORD;
            }

            (*task).end_request = FALSE as BOOL;

            INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr));
            res = ERROR_IO_PENDING as DWORD;
        } else {
            if !lpBuffersIn.is_null() {
                res = HTTP_HttpSendRequestW(
                    request,
                    (*lpBuffersIn).lpcszHeader,
                    (*lpBuffersIn).dwHeadersLength,
                    (*lpBuffersIn).lpvBuffer,
                    (*lpBuffersIn).dwBufferLength,
                    (*lpBuffersIn).dwBufferTotal,
                    FALSE as BOOL,
                );
            } else {
                res = HTTP_HttpSendRequestW(
                    request,
                    core::ptr::null(),
                    0 as DWORD,
                    core::ptr::null_mut(),
                    0 as DWORD,
                    0 as DWORD,
                    FALSE as BOOL,
                );
            }
        }
    }

    if !request.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*request).hdr));
    }

    SetLastError(res);
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn HttpSendRequestW(
    hHttpRequest: HINTERNET,
    lpszHeaders: LPCWSTR,
    dwHeaderLength: DWORD,
    lpOptional: LPVOID,
    dwOptionalLength: DWORD,
) -> BOOL {
    let mut request: *mut http_request_t = core::ptr::null_mut::<http_request_t>();
    let mut session: *mut http_session_t = core::ptr::null_mut::<http_session_t>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();
    let mut res: DWORD = ERROR_SUCCESS as DWORD;
    WINE_TRACE!("%p, %s, %li, %p, %li)\n", hHttpRequest, debugstr_wn( lpszHeaders as *const WCHAR, dwHeaderLength as ::core::ffi::c_int, ), dwHeaderLength, lpOptional, dwOptionalLength);
    'lend: {
        request = get_handle_object(hHttpRequest) as *mut http_request_t;
        if request.is_null()
            || (*request).hdr.htype as ::core::ffi::c_uint
                != WH_HHTTPREQ as ::core::ffi::c_uint
        {
            res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
            break 'lend;
        }

        session = (*request).session;
        if session.is_null()
            || (*session).hdr.htype as ::core::ffi::c_uint
                != WH_HHTTPSESSION as ::core::ffi::c_uint
        {
            res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
            break 'lend;
        }

        hIC = (*session).appInfo;
        if hIC.is_null()
            || (*hIC).hdr.htype as ::core::ffi::c_uint
                != WH_HINIT as ::core::ffi::c_uint
        {
            res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
            break 'lend;
        }

        if ((*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD) != 0 {
            let mut task: *mut send_request_task_t =
                core::ptr::null_mut::<send_request_task_t>();

            task = alloc_async_task(
                core::ptr::addr_of_mut!((*request).hdr),
                Some(
                    AsyncHttpSendRequestProc as unsafe extern "C" fn(*mut task_header_t) -> (),
                ),
                core::mem::size_of::<send_request_task_t>() as size_t,
            ) as *mut send_request_task_t;
            if !lpszHeaders.is_null() {
                let mut size: DWORD = 0;
                if dwHeaderLength == !(0 as DWORD) {
                    size = ((lstrlenW(lpszHeaders)
                        + 1 as ::core::ffi::c_int)
                        as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
                        as DWORD;
                } else {
                    size = (dwHeaderLength as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
                        as DWORD;
                }

                (*task).headers = malloc(size as size_t) as *mut WCHAR;
                memcpy(
                    (*task).headers as *mut ::core::ffi::c_void,
                    lpszHeaders as *const ::core::ffi::c_void,
                    size as size_t,
                );
            } else {
                (*task).headers = core::ptr::null_mut::<WCHAR>();
            }
            (*task).headers_len = dwHeaderLength;
            (*task).optional = lpOptional as *mut ::core::ffi::c_void;
            (*task).optional_len = dwOptionalLength;
            (*task).content_len = dwOptionalLength;
            (*task).end_request = TRUE as BOOL;

            INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr));
            res = ERROR_IO_PENDING as DWORD;
        } else {
            res = HTTP_HttpSendRequestW(
                request,
                lpszHeaders,
                dwHeaderLength,
                lpOptional,
                dwOptionalLength,
                dwOptionalLength,
                TRUE as BOOL,
            );
        }
    }
    if !request.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*request).hdr));
    }

    SetLastError(res);
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn HttpSendRequestA(
    hHttpRequest: HINTERNET,
    lpszHeaders: LPCSTR,
    dwHeaderLength: DWORD,
    lpOptional: LPVOID,
    dwOptionalLength: DWORD,
) -> BOOL {
    let mut result: BOOL = 0;
    let mut szHeaders: LPWSTR = core::ptr::null_mut();
    let mut nLen: DWORD = dwHeaderLength;
    if !lpszHeaders.is_null() {
        if dwHeaderLength == 0 && *lpszHeaders as core::ffi::c_int != '\0' as core::ffi::c_int {
            SetLastError(ERROR_INVALID_PARAMETER);
            return (FALSE) as BOOL;
        }

        nLen = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            lpszHeaders,
            dwHeaderLength as core::ffi::c_int,
            core::ptr::null_mut(),
            0 as core::ffi::c_int,
        ) as DWORD;
        szHeaders = malloc(
            (nLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
        ) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            lpszHeaders,
            dwHeaderLength as core::ffi::c_int,
            szHeaders,
            nLen as core::ffi::c_int,
        );
    }
    result = HttpSendRequestW(hHttpRequest, szHeaders as LPCWSTR, nLen, lpOptional, dwOptionalLength);
    free(szHeaders as *mut core::ffi::c_void);
    return result;
}

unsafe extern "C" fn HTTPSESSION_Destroy(hdr: *mut object_header_t) {
    let mut session: *mut http_session_t = hdr as *mut http_session_t;

    WININET_Release(core::ptr::addr_of_mut!((*(*session).appInfo).hdr));

    free((*session).hostName as *mut core::ffi::c_void);
    free((*session).password as *mut core::ffi::c_void);
    free((*session).userName as *mut core::ffi::c_void);
}

unsafe extern "C" fn HTTPSESSION_QueryOption(hdr: *mut object_header_t, option: DWORD, buffer: *mut core::ffi::c_void, size: *mut DWORD, unicode: BOOL) -> DWORD {
    match option {
        INTERNET_OPTION_HANDLE_TYPE => {
            TRACE!("INTERNET_OPTION_HANDLE_TYPE\n");

            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<DWORD>() as DWORD;
            *(buffer as *mut DWORD) = INTERNET_HANDLE_TYPE_CONNECT_HTTP as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        _ => {}
    }

    return INET_QueryOption(hdr, option, buffer, size, unicode);
}

unsafe extern "C" fn HTTPSESSION_SetOption(hdr: *mut object_header_t, option: DWORD, buffer: *mut ::core::ffi::c_void, size: DWORD) -> DWORD {
    let ses: *mut http_session_t = hdr as *mut http_session_t;

    match option {
        INTERNET_OPTION_USERNAME => {
            free((*ses).userName as *mut ::core::ffi::c_void);
            (*ses).userName = wcsdup(buffer as *const wchar_t) as LPWSTR;
            if (*ses).userName.is_null() {
                return ERROR_OUTOFMEMORY as DWORD;
            }
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_PASSWORD => {
            free((*ses).password as *mut ::core::ffi::c_void);
            (*ses).password = wcsdup(buffer as *const wchar_t) as LPWSTR;
            if (*ses).password.is_null() {
                return ERROR_OUTOFMEMORY as DWORD;
            }
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_PROXY_USERNAME => {
            free((*(*ses).appInfo).proxyUsername as *mut ::core::ffi::c_void);
            (*(*ses).appInfo).proxyUsername = wcsdup(buffer as *const wchar_t) as LPWSTR;
            if (*(*ses).appInfo).proxyUsername.is_null() {
                return ERROR_OUTOFMEMORY as DWORD;
            }
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_PROXY_PASSWORD => {
            free((*(*ses).appInfo).proxyPassword as *mut ::core::ffi::c_void);
            (*(*ses).appInfo).proxyPassword = wcsdup(buffer as *const wchar_t) as LPWSTR;
            if (*(*ses).appInfo).proxyPassword.is_null() {
                return ERROR_OUTOFMEMORY as DWORD;
            }
            return ERROR_SUCCESS as DWORD;
        }
        _ => {}
    }

    return INET_SetOption(hdr, option, buffer, size);
}
#[no_mangle]
pub unsafe extern "C" fn HTTP_Connect(hIC: *mut appinfo_t, lpszServerName: LPCWSTR, serverPort: INTERNET_PORT, lpszUserName: LPCWSTR, lpszPassword: LPCWSTR, dwFlags: DWORD, dwContext: DWORD_PTR, dwInternalFlags: DWORD, ret: *mut HINTERNET) -> DWORD {
    let mut session: *mut http_session_t = core::ptr::null_mut::<http_session_t>();

    WINE_TRACE!("-->\n");

    if lpszServerName.is_null() || *lpszServerName.offset(0) == 0 {
        return ERROR_INVALID_PARAMETER as DWORD;
    }

    assert!((*hIC).hdr.htype == WH_HINIT);

    session = alloc_object(
        &raw mut (*hIC).hdr,
        &raw const HTTPSESSIONVtbl,
        core::mem::size_of::<http_session_t>() as usize,
    ) as *mut http_session_t;
    if session.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }

    (*session).hdr.htype = WH_HHTTPSESSION;
    (*session).hdr.dwFlags = dwFlags;
    (*session).hdr.dwContext = dwContext;
    (*session).hdr.dwInternalFlags |= dwInternalFlags;
    (*session).hdr.decoding = (*hIC).hdr.decoding;

    WININET_AddRef(&raw mut (*hIC).hdr);
    (*session).appInfo = hIC;
    list_add_head(&raw mut (*hIC).hdr.children, &raw mut (*session).hdr.entry);

    (*session).hostName = wcsdup(lpszServerName as *const wchar_t) as LPWSTR;
    if !lpszUserName.is_null() && *lpszUserName.offset(0) != 0 {
        (*session).userName = wcsdup(lpszUserName as *const wchar_t) as LPWSTR;
    }
    (*session).password = wcsdup(lpszPassword as *const wchar_t) as LPWSTR;
    (*session).hostPort = serverPort;
    (*session).hdr.connect_timeout = (*hIC).hdr.connect_timeout;
    (*session).hdr.send_timeout = (*hIC).hdr.send_timeout;
    (*session).hdr.receive_timeout = (*hIC).hdr.receive_timeout;

    /* Don't send a handle created callback if this handle was created with InternetOpenUrl */
    if !((*session).hdr.dwInternalFlags & INET_OPENURL != 0) {
        INTERNET_SendCallback(
            &raw mut (*hIC).hdr,
            dwContext,
            INTERNET_STATUS_HANDLE_CREATED as DWORD,
            &raw mut (*session).hdr.hInternet as LPVOID,
            core::mem::size_of::<HINTERNET>() as DWORD,
        );
    }

    WINE_TRACE!("%p --> %p\n", hIC, session);

    *ret = (*session).hdr.hInternet;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn HTTP_clear_response_headers(mut request: *mut http_request_t) {
    let mut i: DWORD = 0;
    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    i = 0 as DWORD;
    while i < (*request).nCustHeaders {
        if !(*(*request).custHeaders.offset(i as isize))
            .lpszField
            .is_null()
        {
            if !(*(*request).custHeaders.offset(i as isize))
                .lpszValue
                .is_null()
            {
                if !(((*(*request).custHeaders.offset(i as isize)).wFlags as ::core::ffi::c_int
                    & HDR_ISREQUEST as ::core::ffi::c_int)
                    != 0)
                {
                    HTTP_DeleteCustomHeader(request, i);
                    i = i.wrapping_sub(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
}

unsafe extern "C" fn HTTP_GetResponseHeaders(request: *mut http_request_t, len: *mut INT) -> DWORD {
    let mut cbreaks: INT = 0 as INT;
    let mut buffer: [WCHAR; (MAX_REPLY_LEN) as _] = [0 as WCHAR; (MAX_REPLY_LEN) as _];
    let mut buflen: DWORD = MAX_REPLY_LEN as DWORD;
    let mut rc: INT = 0 as INT;
    let mut bufferA: [core::ffi::c_char; (MAX_REPLY_LEN) as _] = [0; (MAX_REPLY_LEN) as _];
    let mut status_code: LPWSTR = core::ptr::null_mut();
    let mut status_text: LPWSTR = core::ptr::null_mut();
    let mut res: DWORD = ERROR_HTTP_INVALID_SERVER_RESPONSE as DWORD;
    let mut codeHundred: BOOL = FALSE as BOOL;

    'lend: {
        if is_valid_netconn((*request).netconn) == 0 {
            break 'lend;
        }

        /* clear old response headers (eg. from a redirect response) */
        HTTP_clear_response_headers(request);

        NETCON_set_timeout((*request).netconn, FALSE as BOOL, (*request).hdr.receive_timeout as DWORD);
        loop {
            /*
             * We should first receive 'HTTP/1.x nnn OK' where nnn is the status code.
             */
            buflen = MAX_REPLY_LEN as DWORD;
            res = read_line(request, bufferA.as_mut_ptr() as LPSTR, core::ptr::addr_of_mut!(buflen));
            if res != 0 {
                break 'lend;
            }

            if buflen == 0 {
                break 'lend;
            }

            rc = (rc as DWORD).wrapping_add(buflen) as INT;
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                bufferA.as_mut_ptr() as LPCSTR,
                buflen as core::ffi::c_int,
                buffer.as_mut_ptr() as LPWSTR,
                MAX_REPLY_LEN as core::ffi::c_int,
            );
            /* check is this a status code line? */
            if wcsncmp(buffer.as_mut_ptr(), RUSTCONV_WSTR_C361B6DFC441.as_ptr(), 4 as usize) == 0 {
                /* split the version from the status code */
                status_code = wcschr(buffer.as_mut_ptr(), ' ' as u16) as LPWSTR;
                if status_code.is_null() {
                    break 'lend;
                }
                *status_code = 0 as WCHAR;
                status_code = status_code.add(1);

                /* split the status code from the status text */
                status_text = wcschr(status_code, ' ' as u16) as LPWSTR;
                if !status_text.is_null() {
                    *status_text = 0 as WCHAR;
                    status_text = status_text.add(1);
                }

                (*request).status_code = wcstol(status_code, core::ptr::null_mut(), 10 as core::ffi::c_int) as DWORD;

                codeHundred = ((*request).status_code == HTTP_STATUS_CONTINUE as DWORD) as BOOL;
            } else if codeHundred == 0 {
                WARN!("No status line at head of response (%s)\n", debugstr_w(buffer.as_mut_ptr()));

                free((*request).version as *mut core::ffi::c_void);
                free((*request).statusText as *mut core::ffi::c_void);

                (*request).status_code = HTTP_STATUS_OK as DWORD;
                (*request).version = wcsdup(RUSTCONV_WSTR_C361B6DFC441.as_ptr()) as LPWSTR;
                (*request).statusText = wcsdup(RUSTCONV_WSTR_09C0D8FDD014.as_ptr()) as LPWSTR;

                break 'lend;
            }
            if !(codeHundred != 0) {
                break;
            }
        }

        /* Add status code */
        HTTP_ProcessHeader(
            request,
            RUSTCONV_WSTR_6DE973DF96C9.as_ptr(),
            status_code as LPCWSTR,
            (HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD) as DWORD,
        );

        free((*request).version as *mut core::ffi::c_void);
        free((*request).statusText as *mut core::ffi::c_void);

        (*request).version = wcsdup(buffer.as_mut_ptr()) as LPWSTR;
        (*request).statusText = wcsdup(if !status_text.is_null() {
            status_text as *const u16
        } else {
            RUSTCONV_WSTR_96A296D224F2.as_ptr()
        }) as LPWSTR;

        /* Restore the spaces */
        *status_code.offset(-(1 as isize)) = ' ' as WCHAR;
        if !status_text.is_null() {
            *status_text.offset(-(1 as isize)) = ' ' as WCHAR;
        }

        /* Parse each response line */
        loop {
            buflen = MAX_REPLY_LEN as DWORD;
            if read_line(request, bufferA.as_mut_ptr() as LPSTR, core::ptr::addr_of_mut!(buflen)) == 0 && buflen != 0 {
                let mut pFieldAndValue: *mut LPWSTR;

                if bufferA[0 as usize] == 0 {
                    break;
                }
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    bufferA.as_mut_ptr() as LPCSTR,
                    buflen as core::ffi::c_int,
                    buffer.as_mut_ptr() as LPWSTR,
                    MAX_REPLY_LEN as core::ffi::c_int,
                );

                pFieldAndValue = HTTP_InterpretHttpHeader(buffer.as_mut_ptr() as LPCWSTR);
                if !pFieldAndValue.is_null() {
                    HTTP_ProcessHeader(
                        request,
                        *pFieldAndValue.offset(0 as isize) as LPCWSTR,
                        *pFieldAndValue.offset(1 as isize) as LPCWSTR,
                        HTTP_ADDREQ_FLAG_ADD as DWORD,
                    );
                    HTTP_FreeTokens(pFieldAndValue);
                }
            } else {
                cbreaks += 1;
                if cbreaks >= 2 as INT {
                    break;
                }
            }
            if 1 == 0 {
                break;
            }
        }

        res = ERROR_SUCCESS as DWORD;
    }

    *len = rc;
    return res;
}

unsafe extern "C" fn HTTP_InterpretHttpHeader(buffer: LPCWSTR) -> *mut LPWSTR {
    let mut pTokenPair: *mut LPWSTR;
    let mut pszColon: LPWSTR;
    let mut len: INT;

    pTokenPair = calloc((3 as size_t) as _, (core::mem::size_of::<LPWSTR>() as size_t) as _) as *mut LPWSTR;

    pszColon = wcschr(buffer as *const WCHAR, ':' as u16 as WCHAR) as LPWSTR;
    /* must have two tokens */
    if pszColon.is_null() {
        HTTP_FreeTokens(pTokenPair);
        if *buffer.offset(0 as isize) != 0 {
            TRACE!("No ':' in line: %s\n", debugstr_w(buffer as *const WCHAR));
        }
        return core::ptr::null_mut::<LPWSTR>();
    }

    *pTokenPair.offset(0 as isize) = malloc(
        ((pszColon.offset_from(buffer) as isize + 1 as isize) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if (*pTokenPair.offset(0 as isize)).is_null() {
        HTTP_FreeTokens(pTokenPair);
        return core::ptr::null_mut::<LPWSTR>();
    }
    memcpy(
        *pTokenPair.offset(0 as isize) as *mut core::ffi::c_void,
        buffer as *const core::ffi::c_void,
        (pszColon.offset_from(buffer) as isize as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    *(*pTokenPair.offset(0 as isize))
        .offset(pszColon.offset_from(buffer) as isize) = 0 as WCHAR;

    /* skip colon */
    pszColon = pszColon.offset(1);
    len = lstrlenW(pszColon as LPCWSTR) as INT;
    *pTokenPair.offset(1 as isize) = malloc(
        ((len + 1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if (*pTokenPair.offset(1 as isize)).is_null() {
        HTTP_FreeTokens(pTokenPair);
        return core::ptr::null_mut::<LPWSTR>();
    }
    memcpy(
        *pTokenPair.offset(1 as isize) as *mut core::ffi::c_void,
        pszColon as *const core::ffi::c_void,
        ((len + 1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );

    strip_spaces(*pTokenPair.offset(0 as isize));
    strip_spaces(*pTokenPair.offset(1 as isize));

    TRACE!(
        "field(%s) Value(%s)\n",
        debugstr_w(*pTokenPair.offset(0) as *const WCHAR),
        debugstr_w(*pTokenPair.offset(1) as *const WCHAR)
    );
    return pTokenPair;
}

unsafe extern "C" fn HTTP_ProcessHeader(request: *mut http_request_t, field: LPCWSTR, value: LPCWSTR, mut dwModifier: DWORD) -> DWORD {
    let mut lphttpHdr: LPHTTPHEADERW = core::ptr::null_mut();
    let mut index: INT = 0;
    let request_only: BOOL = ((dwModifier & HTTP_ADDHDR_FLAG_REQ) != 0) as BOOL;
    let mut res: DWORD = ERROR_HTTP_INVALID_HEADER;

    TRACE!("--> %s: %s - 0x%08lx\n", debugstr_w(field), debugstr_w(value), dwModifier);

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));

    /* REPLACE wins out over ADD */
    if (dwModifier & HTTP_ADDREQ_FLAG_REPLACE) != 0 {
        dwModifier &= !HTTP_ADDREQ_FLAG_ADD;
    }

    if (dwModifier & HTTP_ADDREQ_FLAG_ADD) != 0 {
        index = -1;
    } else {
        index = HTTP_GetCustomHeaderIndex(request, field, 0, request_only);
    }

    if index >= 0 {
        if (dwModifier & HTTP_ADDREQ_FLAG_ADD_IF_NEW) != 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return ERROR_HTTP_INVALID_HEADER;
        }
        lphttpHdr = (*request).custHeaders.offset(index as isize);
    } else if !value.is_null() {
        let mut hdr: HTTPHEADERW = HTTPHEADERW {
            lpszField: core::ptr::null_mut(),
            lpszValue: core::ptr::null_mut(),
            wFlags: 0,
            wCount: 0,
        };

        hdr.lpszField = field as LPWSTR;
        hdr.lpszValue = value as LPWSTR;
        hdr.wFlags = 0;
        hdr.wCount = 0;

        if (dwModifier & HTTP_ADDHDR_FLAG_REQ) != 0 {
            hdr.wFlags |= (HDR_ISREQUEST as u16);
        }

        res = HTTP_InsertCustomHeader(request, &mut hdr);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
        return res;
    }
    /* no value to delete */
    else {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
        return ERROR_SUCCESS;
    }

    if (dwModifier & HTTP_ADDHDR_FLAG_REQ) != 0 {
        (*lphttpHdr).wFlags |= (HDR_ISREQUEST as u16);
    } else {
        (*lphttpHdr).wFlags &= (!HDR_ISREQUEST) as u16;
    }

    if (dwModifier & HTTP_ADDREQ_FLAG_REPLACE) != 0 {
        HTTP_DeleteCustomHeader(request, index as DWORD);

        if !value.is_null() && *value.offset(0 as isize) != 0 {
            let mut hdr: HTTPHEADERW = HTTPHEADERW {
                lpszField: core::ptr::null_mut(),
                lpszValue: core::ptr::null_mut(),
                wFlags: 0,
                wCount: 0,
            };

            hdr.lpszField = field as LPWSTR;
            hdr.lpszValue = value as LPWSTR;
            hdr.wFlags = 0;
            hdr.wCount = 0;

            if (dwModifier & HTTP_ADDHDR_FLAG_REQ) != 0 {
                hdr.wFlags |= (HDR_ISREQUEST as u16);
            }

            res = HTTP_InsertCustomHeader(request, &mut hdr);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
            return res;
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
        return ERROR_SUCCESS;
    } else if (dwModifier & COALESCEFLAGS) != 0 {
        let mut lpsztmp: LPWSTR;
        let mut ch: WCHAR = 0;
        let mut len: INT = 0;
        let mut origlen: INT = lstrlenW((*lphttpHdr).lpszValue as LPCWSTR);
        let mut valuelen: INT = lstrlenW(value);

        if (dwModifier & HTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA) != 0 {
            ch = ',' as WCHAR;
            (*lphttpHdr).wFlags |= (HDR_COMMADELIMITED as u16);
        } else if (dwModifier & HTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON) != 0 {
            ch = ';' as WCHAR;
            (*lphttpHdr).wFlags |= (HDR_COMMADELIMITED as u16);
        }

        len = origlen + valuelen + (if ch > 0 { 2 } else { 0 });

        lpsztmp = realloc(
            (*lphttpHdr).lpszValue as *mut core::ffi::c_void,
            ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
        ) as LPWSTR;
        if !lpsztmp.is_null() {
            (*lphttpHdr).lpszValue = lpsztmp;
            /* FIXME: Increment lphttpHdr->wCount. Perhaps lpszValue should be an array */
            if ch > 0 {
                *(*lphttpHdr).lpszValue.offset(origlen as isize) = ch;
                origlen += 1;
                *(*lphttpHdr).lpszValue.offset(origlen as isize) = ' ' as WCHAR;
                origlen += 1;
            }

            memcpy(
                (*lphttpHdr).lpszValue.offset(origlen as isize) as *mut core::ffi::c_void,
                value as *const core::ffi::c_void,
                (valuelen as usize) * core::mem::size_of::<WCHAR>(),
            );
            *(*lphttpHdr).lpszValue.offset(len as isize) = '\0' as WCHAR;
            res = ERROR_SUCCESS;
        } else {
            WARN!("realloc (%d bytes) failed\n", len + 1);
            res = ERROR_OUTOFMEMORY;
        }
    }

    TRACE!("<-- %ld\n", res);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).headers_section));
    return res;
}

unsafe extern "C" fn HTTP_GetCustomHeaderIndex(
    mut request: *mut http_request_t,
    mut lpszField: LPCWSTR,
    mut requested_index: ::core::ffi::c_int,
    mut request_only: BOOL,
) -> INT {
    let mut index: DWORD;

    index = 0;
    'cust: while index < (*request).nCustHeaders {
        'next: {
            if wcsicmp(
                (*(*request).custHeaders.offset(index as isize)).lpszField,
                lpszField,
            ) != 0
            {
                break 'next;
            }

            if request_only != 0
                && ((*(*request).custHeaders.offset(index as isize)).wFlags as DWORD
                    & HDR_ISREQUEST)
                    == 0
            {
                break 'next;
            }

            if request_only == 0
                && ((*(*request).custHeaders.offset(index as isize)).wFlags as DWORD
                    & HDR_ISREQUEST)
                    != 0
            {
                break 'next;
            }

            if requested_index == 0 as ::core::ffi::c_int {
                break 'cust;
            }
            requested_index -= 1;
        }
        index += 1;
    }

    if index >= (*request).nCustHeaders {
        index = (-(1 as INT)) as DWORD;
    }

    return index as INT;
}

unsafe extern "C" fn HTTP_InsertCustomHeader(
    request: *mut http_request_t,
    lpHdr: LPHTTPHEADERW,
) -> DWORD {
    let mut count: INT = 0;
    let mut lph: LPHTTPHEADERW = core::ptr::null_mut::<HTTPHEADERW>();
    WINE_TRACE!("--> %s: %s\n", debugstr_w((*lpHdr).lpszField as *const WCHAR), debugstr_w((*lpHdr).lpszValue as *const WCHAR));
    count = (*request).nCustHeaders.wrapping_add(1) as INT;
    lph = realloc(
        (*request).custHeaders as *mut core::ffi::c_void,
        (core::mem::size_of::<HTTPHEADERW>() as usize).wrapping_mul(count as usize),
    ) as LPHTTPHEADERW;

    if lph.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }

    (*request).custHeaders = lph as *mut HTTPHEADERW;
    let fresh15 = &mut (*(*request)
        .custHeaders
        .offset((count - 1) as isize))
    .lpszField;
    *fresh15 = wcsdup((*lpHdr).lpszField as *const WCHAR) as LPWSTR;
    let fresh16 = &mut (*(*request)
        .custHeaders
        .offset((count - 1) as isize))
    .lpszValue;
    *fresh16 = wcsdup((*lpHdr).lpszValue as *const WCHAR) as LPWSTR;
    (*(*request)
        .custHeaders
        .offset((count - 1) as isize))
    .wFlags = (*lpHdr).wFlags;
    (*(*request)
        .custHeaders
        .offset((count - 1) as isize))
    .wCount = (*lpHdr).wCount;
    (*request).nCustHeaders = (*request).nCustHeaders.wrapping_add(1);

    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn HTTP_DeleteCustomHeader(request: *mut http_request_t, index: DWORD) -> BOOL {
    if (*request).nCustHeaders <= 0 {
        return (FALSE) as BOOL;
    }
    if index >= (*request).nCustHeaders {
        return (FALSE) as BOOL;
    }
    (*request).nCustHeaders = (*request).nCustHeaders.wrapping_sub(1);

    free((*(*request).custHeaders.offset(index as isize)).lpszField as *mut ::core::ffi::c_void);
    free((*(*request).custHeaders.offset(index as isize)).lpszValue as *mut ::core::ffi::c_void);

    memmove(
        (*request).custHeaders.offset(index as isize) as *mut ::core::ffi::c_void,
        (*request).custHeaders.offset(index.wrapping_add(1) as isize) as *const ::core::ffi::c_void,
        ((*request).nCustHeaders.wrapping_sub(index) as size_t)
            .wrapping_mul(::core::mem::size_of::<HTTPHEADERW>() as size_t),
    );
    memset(
        (*request).custHeaders.offset((*request).nCustHeaders as isize) as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<HTTPHEADERW>() as size_t,
    );

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn IsHostInProxyBypassList(
    scheme: INTERNET_SCHEME,
    szHost: LPCSTR,
    length: DWORD,
) -> BOOL {
    // FIXME("STUB: scheme=%d host=%s length=%ld\n", scheme, szHost, length);
    (FALSE as i32)
}
