use crate::msi::action::ACTION_PerformAction;
use crate::msi::action::msi_get_loaded_folder;
use crate::msi::action::msi_validate_product_id;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_010DE23E4B75: [u16; 43] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0042, 0x0069, 0x006E, 0x0061, 0x0072,
    0x0079, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x004E, 0x0061, 0x006D, 0x0065, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025,
    0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_01AE8BCA3FED: [u16; 2] = [0x0026u16, 0x0000];
pub static RUSTCONV_WSTR_0758A1C76ED5: [u16; 12] = [
    0x0053u16, 0x0065, 0x0074, 0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0065, 0x0073,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_080FB1D6684D: [u16; 45] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0044, 0x0069, 0x0061, 0x006C, 0x006F,
    0x0067, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x0044, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0060, 0x0020, 0x003D, 0x0020,
    0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_0EEE64F79429: [u16; 15] = [
    0x0044u16, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0020, 0x0063, 0x0072, 0x0065,
    0x0061, 0x0074, 0x0065, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_1275BCADD056: [u16; 8] = [0x0053u16, 0x0063, 0x0072, 0x0065, 0x0065, 0x006E, 0x0058, 0x0000];
pub static RUSTCONV_WSTR_139C5744F525: [u16; 7] = [0x0052u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_177F5727926F: [u16; 12] = [
    0x0050u16, 0x0072, 0x0065, 0x0073, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0065,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_21220EF2929F: [u16; 5] = [0x0045u16, 0x0078, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_2567473997EB: [u16; 14] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0055, 0x0049, 0x0046,
    0x006F, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_2742CD8F7DE1: [u16; 5] = [0x0045u16, 0x0064, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_28276425D458: [u16; 2] = [0x002Du16, 0x0000];
pub static RUSTCONV_WSTR_2A99279A6976: [u16; 8] = [0x0025u16, 0x0073, 0x0025, 0x0073, 0x0020, 0x0025, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_3697CED49341: [u16; 42] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0055, 0x0049, 0x0054, 0x0065, 0x0078,
    0x0074, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x004B, 0x0065, 0x0079, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073,
    0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_381CAED2E318: [u16; 15] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x0043,
    0x006F, 0x006D, 0x0062, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_39CDE5D97C33: [u16; 8] = [0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_3D44317232D6: [u16; 7] = [0x0053u16, 0x0074, 0x0061, 0x0074, 0x0069, 0x0063, 0x0000];
pub static RUSTCONV_WSTR_3FE768DDD628: [u16; 9] = [0x0050u16, 0x0061, 0x0074, 0x0068, 0x0045, 0x0064, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_491507152B61: [u16; 13] = [
    0x004Du16, 0x0053, 0x0020, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0020, 0x0044,
    0x006C, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_4F8320D91E97: [u16; 2] = [0x0030u16, 0x0000];
pub static RUSTCONV_WSTR_5191779A970C: [u16; 49] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x0068, 0x0065, 0x0063, 0x006B,
    0x0042, 0x006F, 0x0078, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079,
    0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_5778B252DA8D: [u16; 3] = [0x007Bu16, 0x007D, 0x0000];
pub static RUSTCONV_WSTR_589443647ECA: [u16; 12] = [
    0x0052u16, 0x0069, 0x0063, 0x0068, 0x0045, 0x0064, 0x0069, 0x0074, 0x0032, 0x0030,
    0x0057, 0x0000,
];
pub static RUSTCONV_WSTR_58F95522EF5A: [u16; 26] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0054, 0x0065, 0x0078, 0x0074, 0x0053,
    0x0074, 0x0079, 0x006C, 0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_5E9E6DB80E5F: [u16; 8] = [0x0053u16, 0x0063, 0x0072, 0x0065, 0x0065, 0x006E, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_60864AAE2645: [u16; 2] = [0x0031u16, 0x0000];
pub static RUSTCONV_WSTR_61F885AFBBFF: [u16; 5] = [0x0054u16, 0x0065, 0x0078, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_67AE45749E58: [u16; 14] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x004C,
    0x0069, 0x0073, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_685C00D6190E: [u16; 10] = [0x0052u16, 0x0045, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_71E63600F36F: [u16; 45] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0046, 0x0065, 0x0061, 0x0074, 0x0075,
    0x0072, 0x0065, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020,
    0x0060, 0x0054, 0x0069, 0x0074, 0x006C, 0x0065, 0x0060, 0x0020, 0x003D, 0x0020,
    0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_73787BDEBAD1: [u16; 74] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0045, 0x0076, 0x0065, 0x006E, 0x0074,
    0x004D, 0x0061, 0x0070, 0x0070, 0x0069, 0x006E, 0x0067, 0x0060, 0x0020, 0x0057,
    0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0044, 0x0069, 0x0061, 0x006C,
    0x006F, 0x0067, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073,
    0x0027, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0043, 0x006F, 0x006E,
    0x0074, 0x0072, 0x006F, 0x006C, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_75328054A0FA: [u16; 5] = [0x0053u16, 0x0068, 0x006F, 0x0077, 0x0000];
pub static RUSTCONV_WSTR_77ECA80E282A: [u16; 3] = [0x002Eu16, 0x002E, 0x0000];
pub static RUSTCONV_WSTR_7D84DC8E24A2: [u16; 5] = [0x0068u16, 0x0072, 0x0065, 0x0066, 0x0000];
pub static RUSTCONV_WSTR_7E7BF63A655C: [u16; 15] = [
    0x0053u16, 0x0063, 0x0072, 0x006F, 0x006C, 0x006C, 0x0061, 0x0062, 0x006C, 0x0065,
    0x0054, 0x0065, 0x0078, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_7EF8D2448D12: [u16; 4] = [0x0041u16, 0x004C, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_7FFE9F507F99: [u16; 47] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072,
    0x006F, 0x006C, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020,
    0x0060, 0x0044, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x005F, 0x0060, 0x0020,
    0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_8042AC039E4D: [u16; 14] = [
    0x004Du16, 0x0053, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020, 0x0053, 0x0065,
    0x0072, 0x0069, 0x0066, 0x0000,
];
pub static RUSTCONV_WSTR_81AA68DBD32D: [u16; 21] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0044,
    0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0000,
];
pub static RUSTCONV_WSTR_82DB442E7A60: [u16; 5] = [0x006Fu16, 0x0070, 0x0065, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_82F9EE2ACFE3: [u16; 66] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004C, 0x0069, 0x0073, 0x0074, 0x0056,
    0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079,
    0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0020, 0x004F,
    0x0052, 0x0044, 0x0045, 0x0052, 0x0020, 0x0042, 0x0059, 0x0020, 0x0060, 0x004F,
    0x0072, 0x0064, 0x0065, 0x0072, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_8C0AC8B18442: [u16; 8] = [0x0044u16, 0x0069, 0x0073, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_90BF97774233: [u16; 52] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0052, 0x0061, 0x0064, 0x0069, 0x006F,
    0x0042, 0x0075, 0x0074, 0x0074, 0x006F, 0x006E, 0x0060, 0x0020, 0x0057, 0x0048,
    0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065,
    0x0072, 0x0074, 0x0079, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073,
    0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_9247A9E5BEE3: [u16; 56] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072,
    0x006F, 0x006C, 0x0043, 0x006F, 0x006E, 0x0064, 0x0069, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x0044, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x005F, 0x0060, 0x0020, 0x003D,
    0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_9484189E3625: [u16; 5] = [0x0048u16, 0x0069, 0x0064, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9BD8DA1B3E93: [u16; 7] = [0x0044u16, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_ABDA7F72ED97: [u16; 7] = [0x0049u16, 0x0067, 0x006E, 0x006F, 0x0072, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_ACB4E7FFDFAF: [u16; 9] = [0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0065, 0x0073, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_AE7BD587A783: [u16; 8] = [0x004Du16, 0x0053, 0x0049, 0x0044, 0x0041, 0x0054, 0x0041, 0x0000];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_C008BE4EFB9E: [u16; 6] = [0x0052u16, 0x0065, 0x0074, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_C05D3107CA9A: [u16; 5] = [0x004Cu16, 0x0069, 0x006E, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];
pub static RUSTCONV_WSTR_C81CD76F2DC0: [u16; 94] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072,
    0x006F, 0x006C, 0x0045, 0x0076, 0x0065, 0x006E, 0x0074, 0x0060, 0x0020, 0x0057,
    0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0044, 0x0069, 0x0061, 0x006C,
    0x006F, 0x0067, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073,
    0x0027, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0043, 0x006F, 0x006E,
    0x0074, 0x0072, 0x006F, 0x006C, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0020, 0x004F, 0x0052, 0x0044, 0x0045, 0x0052, 0x0020,
    0x0042, 0x0059, 0x0020, 0x0060, 0x004F, 0x0072, 0x0064, 0x0065, 0x0072, 0x0069,
    0x006E, 0x0067, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_CFE0793F3EC8: [u16; 16] = [
    0x004Du16, 0x0073, 0x0069, 0x0048, 0x0069, 0x0064, 0x0064, 0x0065, 0x006E, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0000,
];
pub static RUSTCONV_WSTR_D0065156FE9C: [u16; 7] = [0x0045u16, 0x006E, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D43BE908453D: [u16; 66] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x006F, 0x006D, 0x0062, 0x006F,
    0x0042, 0x006F, 0x0078, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079,
    0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0020, 0x004F,
    0x0052, 0x0044, 0x0045, 0x0052, 0x0020, 0x0042, 0x0059, 0x0020, 0x0060, 0x004F,
    0x0072, 0x0064, 0x0065, 0x0072, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_E2FC0BC0717C: [u16; 20] = [
    0x004Du16, 0x0073, 0x0069, 0x0044, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0043,
    0x006C, 0x006F, 0x0073, 0x0065, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_E894B8179A14: [u16; 14] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0050,
    0x0061, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];
pub static RUSTCONV_WSTR_E8ECEDB861EA: [u16; 9] = [0x0050u16, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_FBFFABFC450B: [u16; 14] = [
    0x0052u16, 0x0045, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x004D,
    0x004F, 0x0044, 0x0045, 0x0000,
];
pub static RUSTCONV_WSTR_FF1A5C73649D: [u16; 65] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004C, 0x0069, 0x0073, 0x0074, 0x0042,
    0x006F, 0x0078, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020,
    0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060,
    0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0020, 0x004F, 0x0052,
    0x0044, 0x0045, 0x0052, 0x0020, 0x0042, 0x0059, 0x0020, 0x0060, 0x004F, 0x0072,
    0x0064, 0x0065, 0x0072, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_FFF8B798FDE6: [u16; 7] = [0x0042u16, 0x0055, 0x0054, 0x0054, 0x004F, 0x004E, 0x0000];

use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_033C101FC31E: [u16; 14] = [
    0x0053u16, 0x0065, 0x0074, 0x0054, 0x0061, 0x0072, 0x0067, 0x0065, 0x0074, 0x0050,
    0x0061, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0A841D7C1793: [u16; 10] = [0x004Eu16, 0x0065, 0x0077, 0x0044, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_0BF85678C944: [u16; 9] = [0x0043u16, 0x006F, 0x006D, 0x0062, 0x006F, 0x0042, 0x006F, 0x0078, 0x0000];
pub static RUSTCONV_C2R_WSTR_0DD11F50ACDC: [u16; 9] = [0x0047u16, 0x0072, 0x006F, 0x0075, 0x0070, 0x0042, 0x006F, 0x0078, 0x0000];
pub static RUSTCONV_C2R_WSTR_21619818D413: [u16; 14] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0054,
    0x0072, 0x0065, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2742CD8F7DE1: [u16; 5] = [0x0045u16, 0x0064, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_2CDB9772A072: [u16; 16] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0042,
    0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2DE3C619A41E: [u16; 14] = [
    0x0052u16, 0x0065, 0x0069, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x004D,
    0x006F, 0x0064, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_381CAED2E318: [u16; 15] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x0043,
    0x006F, 0x006D, 0x0062, 0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3CE7229DA0F9: [u16; 10] = [0x0052u16, 0x0065, 0x0069, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_3F8B12889796: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0065, 0x0073, 0x0073, 0x0042, 0x0061,
    0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3FE768DDD628: [u16; 9] = [0x0050u16, 0x0061, 0x0074, 0x0068, 0x0045, 0x0064, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_459CAB7C6A98: [u16; 15] = [
    0x0056u16, 0x006F, 0x006C, 0x0075, 0x006D, 0x0065, 0x0043, 0x006F, 0x0073, 0x0074,
    0x004C, 0x0069, 0x0073, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5A0CB0BBF790: [u16; 18] = [
    0x0056u16, 0x0061, 0x006C, 0x0069, 0x0064, 0x0061, 0x0074, 0x0065, 0x0050, 0x0072,
    0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0049, 0x0044, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5AD477A47343: [u16; 16] = [
    0x0053u16, 0x0070, 0x0061, 0x0077, 0x006E, 0x0057, 0x0061, 0x0069, 0x0074, 0x0044,
    0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5FFE2A98CFCF: [u16; 5] = [0x0049u16, 0x0063, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_61F885AFBBFF: [u16; 5] = [0x0054u16, 0x0065, 0x0078, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_62707FCA9802: [u16; 17] = [
    0x0052u16, 0x0061, 0x0064, 0x0069, 0x006F, 0x0042, 0x0075, 0x0074, 0x0074, 0x006F,
    0x006E, 0x0047, 0x0072, 0x006F, 0x0075, 0x0070, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_67AE45749E58: [u16; 14] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x004C,
    0x0069, 0x0073, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_747332CEF5FA: [u16; 9] = [0x0041u16, 0x0064, 0x0064, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_7B45D91B3A0B: [u16; 17] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x004C,
    0x0069, 0x0073, 0x0074, 0x004E, 0x0065, 0x0077, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7E7BF63A655C: [u16; 15] = [
    0x0053u16, 0x0063, 0x0072, 0x006F, 0x006C, 0x006C, 0x0061, 0x0062, 0x006C, 0x0065,
    0x0054, 0x0065, 0x0078, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7FB7EFE230C4: [u16; 10] = [0x0045u16, 0x006E, 0x0064, 0x0044, 0x0069, 0x0061, 0x006C, 0x006F, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_8213D6115CD1: [u16; 7] = [0x0042u16, 0x0069, 0x0074, 0x006D, 0x0061, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_8E1233D4A203: [u16; 10] = [0x0041u16, 0x0064, 0x0064, 0x0053, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_928FEC9F28F1: [u16; 6] = [0x0052u16, 0x0065, 0x0073, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_9840E7B22B53: [u16; 11] = [
    0x004Du16, 0x0061, 0x0073, 0x006B, 0x0065, 0x0064, 0x0045, 0x0064, 0x0069, 0x0074,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_ACA00FB65175: [u16; 9] = [0x0043u16, 0x0068, 0x0065, 0x0063, 0x006B, 0x0042, 0x006F, 0x0078, 0x0000];
pub static RUSTCONV_C2R_WSTR_B1FBA045E664: [u16; 16] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x004C,
    0x0069, 0x0073, 0x0074, 0x0055, 0x0070, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B4573FC8D6B8: [u16; 8] = [0x004Cu16, 0x0069, 0x0073, 0x0074, 0x0042, 0x006F, 0x0078, 0x0000];
pub static RUSTCONV_C2R_WSTR_B84E2BD81D94: [u16; 9] = [0x0044u16, 0x006F, 0x0041, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA4760B5B67A: [u16; 7] = [0x0052u16, 0x0065, 0x006D, 0x006F, 0x0076, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_C05D3107CA9A: [u16; 5] = [0x004Cu16, 0x0069, 0x006E, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_C9BF5D26B013: [u16; 16] = [
    0x0053u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C,
    0x004C, 0x0065, 0x0076, 0x0065, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D0A27345BE13: [u16; 9] = [0x004Cu16, 0x0069, 0x0073, 0x0074, 0x0056, 0x0069, 0x0065, 0x0077, 0x0000];
pub static RUSTCONV_C2R_WSTR_D0EA49D51DE8: [u16; 10] = [0x0048u16, 0x0079, 0x0070, 0x0065, 0x0072, 0x004C, 0x0069, 0x006E, 0x006B, 0x0000];
pub static RUSTCONV_C2R_WSTR_D49541B7E000: [u16; 18] = [
    0x0056u16, 0x006F, 0x006C, 0x0075, 0x006D, 0x0065, 0x0053, 0x0065, 0x006C, 0x0065,
    0x0063, 0x0074, 0x0043, 0x006F, 0x006D, 0x0062, 0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_ED39CEF61482: [u16; 12] = [
    0x0053u16, 0x0070, 0x0061, 0x0077, 0x006E, 0x0044, 0x0069, 0x0061, 0x006C, 0x006F,
    0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F15F8A2EAB34: [u16; 11] = [
    0x0050u16, 0x0075, 0x0073, 0x0068, 0x0042, 0x0075, 0x0074, 0x0074, 0x006F, 0x006E,
    0x0000,
];

pub static PROGRESS_CLASSW: [::core::ffi::c_ushort; 18] = unsafe {
    ::core::mem::transmute::<[u8; 36], [::core::ffi::c_ushort; 18]>(
        *b"m\0s\0c\0t\0l\0s\0_\0p\0r\0o\0g\0r\0e\0s\0s\x003\x002\0\0\0",
    )
};

pub const WC_LISTVIEWW: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"S\0y\0s\0L\0i\0s\0t\0V\0i\0e\0w\x003\x002\0\0\0",
    )
};

pub const WC_TREEVIEWW: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"S\0y\0s\0T\0r\0e\0e\0V\0i\0e\0w\x003\x002\0\0\0",
    )
};

pub const WC_BUTTONW: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"B\0u\0t\0t\0o\0n\0\0\0")
};

pub const WC_LISTBOXW: [::core::ffi::c_ushort; 8] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(*b"L\0i\0s\0t\0B\0o\0x\0\0\0")
};

pub const WC_COMBOBOXW: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"C\0o\0m\0b\0o\0B\0o\0x\0\0\0")
};

pub const L_MAX_URL_LENGTH: usize = ((2048 as ::core::ffi::c_int + 32 as ::core::ffi::c_int)
    as usize)
    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize);

pub static WC_LINK: [::core::ffi::c_ushort; 8] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(*b"S\0y\0s\0L\0i\0n\0k\0\0\0")
};

static mut uiThreadId: DWORD = 0;

static mut hMsiHiddenWindow: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

static mut column_keys: [[WCHAR; 80]; 5] = unsafe {
    [
        ::core::mem::transmute::<
            [u8; 160],
            [WCHAR; 80],
        >(
            *b"V\0o\0l\0u\0m\0e\0C\0o\0s\0t\0V\0o\0l\0u\0m\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        ::core::mem::transmute::<
            [u8; 160],
            [WCHAR; 80],
        >(
            *b"V\0o\0l\0u\0m\0e\0C\0o\0s\0t\0S\0i\0z\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        ::core::mem::transmute::<
            [u8; 160],
            [WCHAR; 80],
        >(
            *b"V\0o\0l\0u\0m\0e\0C\0o\0s\0t\0A\0v\0a\0i\0l\0a\0b\0l\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        ::core::mem::transmute::<
            [u8; 160],
            [WCHAR; 80],
        >(
            *b"V\0o\0l\0u\0m\0e\0C\0o\0s\0t\0R\0e\0q\0u\0i\0r\0e\0d\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        ::core::mem::transmute::<
            [u8; 160],
            [WCHAR; 80],
        >(
            *b"V\0o\0l\0u\0m\0e\0C\0o\0s\0t\0D\0i\0f\0f\0e\0r\0e\0n\0c\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
    ]
};

static mut msi_dialog_handler: [control_handler; 22] =
    [
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_61F885AFBBFF.as_ptr() as LPCWSTR,
            func: Some(
                dialog_text_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_F15F8A2EAB34.as_ptr() as LPCWSTR,
            func: Some(
                dialog_button_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_C05D3107CA9A.as_ptr() as LPCWSTR,
            func: Some(
                dialog_line_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_8213D6115CD1.as_ptr() as LPCWSTR,
            func: Some(
                dialog_bitmap_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_ACA00FB65175.as_ptr() as LPCWSTR,
            func: Some(
                dialog_checkbox_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_7E7BF63A655C.as_ptr() as LPCWSTR,
            func: Some(
                dialog_scrolltext_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_0BF85678C944.as_ptr() as LPCWSTR,
            func: Some(
                dialog_combo_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_2742CD8F7DE1.as_ptr() as LPCWSTR,
            func: Some(
                dialog_edit_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_9840E7B22B53.as_ptr() as LPCWSTR,
            func: Some(
                dialog_maskedit_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_3FE768DDD628.as_ptr() as LPCWSTR,
            func: Some(
                dialog_pathedit_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_3F8B12889796.as_ptr() as LPCWSTR,
            func: Some(
                dialog_progress_bar
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_62707FCA9802.as_ptr() as LPCWSTR,
            func: Some(
                dialog_radiogroup_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_5FFE2A98CFCF.as_ptr() as LPCWSTR,
            func: Some(
                dialog_icon_control
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_21619818D413.as_ptr() as LPCWSTR,
            func: Some(
                dialog_selection_tree
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_0DD11F50ACDC.as_ptr() as LPCWSTR,
            func: Some(
                dialog_group_box as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_B4573FC8D6B8.as_ptr() as LPCWSTR,
            func: Some(
                dialog_list_box as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_381CAED2E318.as_ptr() as LPCWSTR,
            func: Some(
                dialog_directory_combo
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_67AE45749E58.as_ptr() as LPCWSTR,
            func: Some(
                dialog_directory_list
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_459CAB7C6A98.as_ptr() as LPCWSTR,
            func: Some(
                dialog_volumecost_list
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_D49541B7E000.as_ptr() as LPCWSTR,
            func: Some(
                dialog_volumeselect_combo
                    as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_D0EA49D51DE8.as_ptr() as LPCWSTR,
            func: Some(
                dialog_hyperlink as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
        control_handler {
            control_type: RUSTCONV_C2R_WSTR_D0A27345BE13.as_ptr() as LPCWSTR,
            func: Some(
                dialog_listview as unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT,
            ),
        },
    ];

static mut control_events: [control_event; 18] =
    [
        control_event {
            event: RUSTCONV_C2R_WSTR_7FB7EFE230C4.as_ptr() as *const WCHAR,
            handler: Some(
                pending_event_end_dialog
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_0A841D7C1793.as_ptr() as *const WCHAR,
            handler: Some(
                pending_event_new_dialog
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_ED39CEF61482.as_ptr() as *const WCHAR,
            handler: Some(
                pending_event_spawn_dialog
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_5AD477A47343.as_ptr() as *const WCHAR,
            handler: Some(
                event_spawn_wait_dialog
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_B84E2BD81D94.as_ptr() as *const WCHAR,
            handler: Some(
                event_do_action as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_747332CEF5FA.as_ptr() as *const WCHAR,
            handler: Some(
                event_add_local as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_BA4760B5B67A.as_ptr() as *const WCHAR,
            handler: Some(
                event_remove as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_8E1233D4A203.as_ptr() as *const WCHAR,
            handler: Some(
                event_add_source as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_033C101FC31E.as_ptr() as *const WCHAR,
            handler: Some(
                event_set_target_path
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_928FEC9F28F1.as_ptr() as *const WCHAR,
            handler: Some(
                event_reset as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_C9BF5D26B013.as_ptr() as *const WCHAR,
            handler: Some(
                event_set_install_level
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_B1FBA045E664.as_ptr() as *const WCHAR,
            handler: Some(
                event_directory_list_up
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_7B45D91B3A0B.as_ptr() as *const WCHAR,
            handler: Some(
                event_directory_list_new
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_2CDB9772A072.as_ptr() as *const WCHAR,
            handler: Some(
                event_spawn_dialog as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_2DE3C619A41E.as_ptr() as *const WCHAR,
            handler: Some(
                event_reinstall_mode as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_3CE7229DA0F9.as_ptr() as *const WCHAR,
            handler: Some(
                event_reinstall as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: RUSTCONV_C2R_WSTR_5A0CB0BBF790.as_ptr() as *const WCHAR,
            handler: Some(
                event_validate_product_id
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT,
            ),
        },
        control_event {
            event: ::core::ptr::null::<WCHAR>(),
            handler: None,
        },
    ];

// #define COBJMACROS: no Rust equivalent, skipped.
// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug channel macro, handled by the crate's macros.
// extern HINSTANCE msi_hInstance: defined elsewhere in the crate (extern declaration, not emitted here).

#[repr(C)]
pub struct control {
    pub entry: list,
    pub hwnd: HWND,
    pub handler: Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>,
    pub update: Option<unsafe extern "C" fn(*mut msi_dialog, *mut control)>,
    pub property: LPWSTR,
    pub value: LPWSTR,
    pub hBitmap: HBITMAP,
    pub hIcon: HICON,
    pub hImageList: HIMAGELIST,
    pub tabnext: LPWSTR,
    pub type_: LPWSTR,
    pub hDll: HMODULE,
    pub progress_current: f32,
    pub progress_max: f32,
    pub progress_backwards: BOOL,
    pub attributes: DWORD,
    pub name: [WCHAR; 1],
}
pub type Pcontrol = *mut control;

#[repr(C)]
pub struct font {
    pub entry: list,
    pub hfont: HFONT,
    pub color: COLORREF,
    pub name: [WCHAR; 1],
}
pub type Pfont = *mut font;

pub type Pmsi_dialog = *mut msi_dialog;

#[repr(C)]
pub struct subscriber {
    pub entry: list,
    pub dialog: *mut msi_dialog,
    pub event: *mut WCHAR,
    pub control: *mut WCHAR,
    pub attribute: *mut WCHAR,
}
pub type Psubscriber = *mut subscriber;

#[repr(C)]
pub struct control_handler {
    pub control_type: LPCWSTR,
    pub func: Option<unsafe extern "C" fn(*mut msi_dialog, *mut MSIRECORD) -> UINT>,
}

#[repr(C)]
pub struct radio_button_group_descr {
    pub dialog: *mut msi_dialog,
    pub parent: *mut control,
    pub propval: *mut WCHAR,
}

pub const WM_MSI_DIALOG_CREATE: u32 = WM_USER + 0x100;
pub const WM_MSI_DIALOG_DESTROY: u32 = WM_USER + 0x101;
pub const USER_INSTALLSTATE_ALL: u32 = 0x1000;

#[repr(C)]
pub struct msi_selection_tree_info {
    pub dialog: *mut msi_dialog,
    pub hwnd: HWND,
    pub oldproc: WNDPROC,
    pub selected: HTREEITEM,
}

#[repr(C)]
pub struct dialog_control {
    pub dialog: *mut msi_dialog,
    pub control: *const WCHAR,
}

#[repr(C)]
pub struct msi_text_info {
    pub font: *mut font,
    pub oldproc: WNDPROC,
    pub attributes: DWORD,
}

#[repr(C)]
pub struct msi_scrolltext_info {
    pub dialog: *mut msi_dialog,
    pub control: *mut control,
    pub oldproc: WNDPROC,
}

#[repr(C)]
pub struct msi_streamin_info {
    pub string: LPSTR,
    pub offset: DWORD,
    pub length: DWORD,
}

#[repr(C)]
pub struct msi_combobox_info {
    pub dialog: *mut msi_dialog,
    pub hwnd: HWND,
    pub oldproc: WNDPROC,
    pub num_items: DWORD,
    pub addpos_items: DWORD,
    pub items: *mut LPWSTR,
}

pub const MAX_NUM_DIGITS: i32 = 11;
pub const MASK_MAX_GROUPS: usize = 20;

#[repr(C)]
pub struct msi_mask_group {
    pub len: UINT,
    pub ofs: UINT,
    pub type_: WCHAR,
    pub hwnd: HWND,
}

#[repr(C)]
pub struct msi_maskedit_info {
    pub dialog: *mut msi_dialog,
    pub oldproc: WNDPROC,
    pub hwnd: HWND,
    pub prop: LPWSTR,
    pub num_chars: UINT,
    pub num_groups: UINT,
    pub group: [msi_mask_group; MASK_MAX_GROUPS],
}

#[repr(C)]
pub struct msi_pathedit_info {
    pub dialog: *mut msi_dialog,
    pub control: *mut control,
    pub oldproc: WNDPROC,
}

#[repr(C)]
pub struct msi_listbox_info {
    pub dialog: *mut msi_dialog,
    pub hwnd: HWND,
    pub oldproc: WNDPROC,
    pub num_items: DWORD,
    pub addpos_items: DWORD,
    pub items: *mut LPWSTR,
}

// column_keys: defined exactly by c2rust's file-scope data -- not emitted here.

#[repr(C)]
pub struct listview_param {
    pub dialog: *mut msi_dialog,
    pub control: *mut control,
}

// msi_dialog_handler: defined exactly by c2rust's file-scope data -- not emitted here.

#[repr(C)]
pub struct control_event {
    pub event: *const WCHAR,
    pub handler: Option<unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT>,
}

// static UINT dialog_event_handler(...) is a function prototype; not emitted here.
// control_events: defined exactly by c2rust's file-scope data -- not emitted here.

unsafe extern "C" fn get_window_text(hwnd: HWND) -> *mut WCHAR {
    let mut sz: UINT;
    let mut r: UINT;
    let mut buf: *mut WCHAR;
    let mut new_buf: *mut WCHAR;
    sz = 0x20 as UINT;
    buf = malloc((sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    while !buf.is_null() {
        r = GetWindowTextW(hwnd, buf, sz as core::ffi::c_int) as UINT;
        if r < sz.wrapping_sub(1 as UINT) {
            break;
        }
        sz = sz.wrapping_mul(2 as UINT);
        new_buf = realloc(
            buf as *mut core::ffi::c_void,
            (sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if new_buf.is_null() {
            free(buf as *mut core::ffi::c_void);
        }
        buf = new_buf;
    }

    return buf;
}

unsafe extern "C" fn dialog_scale_unit(dialog: *mut msi_dialog, val: INT) -> INT {
    return MulDiv(val, (*dialog).scale, 12);
}

unsafe extern "C" fn dialog_find_control(mut dialog: *mut msi_dialog, mut name: *const WCHAR) -> *mut control {
    let mut control: *mut control = core::ptr::null_mut();
    if name.is_null() {
        return core::ptr::null_mut();
    }
    if (*dialog).hwnd.is_null() {
        return core::ptr::null_mut();
    }
    control = ((*dialog).controls.next as *mut u8).sub(core::mem::offset_of!(control, entry)) as *mut control;
    while core::ptr::addr_of_mut!((*control).entry) != core::ptr::addr_of_mut!((*dialog).controls) {
        if wcscmp(
            core::ptr::addr_of_mut!((*control).name) as *mut WCHAR,
            name as *const WCHAR,
        ) == 0
        {
            return control;
        }
        control = ((*control).entry.next as *mut u8).sub(core::mem::offset_of!(control, entry)) as *mut control;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn dialog_find_control_by_type( dialog: *mut msi_dialog, type_: *const WCHAR, ) -> *mut control {
    let mut control: *mut control;

    if type_.is_null() {
        return core::ptr::null_mut();
    }
    if (*dialog).hwnd.is_null() {
        return core::ptr::null_mut();
    }
    control = ((*dialog).controls.next as *mut u8).offset(
        -(core::mem::offset_of!(control, entry) as isize),
    ) as *mut control;
    while core::ptr::addr_of_mut!((*control).entry) != core::ptr::addr_of_mut!((*dialog).controls) {
        if wcscmp(
            (*control).type_ as *const WCHAR,
            type_,
        ) == 0
        {
            return control;
        }
        control = ((*control).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(control, entry) as isize),
        ) as *mut control;
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn dialog_find_control_by_hwnd(
    mut dialog: *mut msi_dialog,
    mut hwnd: HWND,
) -> *mut control {
    let mut control: *mut control = core::ptr::null_mut();
    if (*dialog).hwnd.is_null() {
        return core::ptr::null_mut();
    }
    control = ((*dialog).controls.next as *mut u8)
        .offset(-(core::mem::offset_of!(control, entry) as isize)) as *mut control;
    while core::ptr::addr_of_mut!((*control).entry) != core::ptr::addr_of_mut!((*dialog).controls) {
        if hwnd == (*control).hwnd {
            return control;
        }
        control = ((*control).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(control, entry) as isize)) as *mut control;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn get_deformatted_field(
    mut package: *mut MSIPACKAGE,
    mut rec: *mut MSIRECORD,
    mut field: ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut str: LPCWSTR = MSI_RecordGetString(rec, field as UINT) as LPCWSTR;
    let mut ret: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    if !str.is_null() {
        deformat_string(package, str, &raw mut ret);
    }
    return ret as *mut WCHAR;
}

unsafe extern "C" fn dialog_dup_property(
    mut dialog: *mut msi_dialog,
    mut property: *const WCHAR,
    mut indirect: BOOL,
) -> *mut WCHAR {
    let mut prop: LPWSTR = core::ptr::null_mut();

    if property.is_null() {
        return core::ptr::null_mut();
    }

    if indirect != 0 {
        prop = msi_dup_property((*(*dialog).package).db, property) as LPWSTR;
    }

    if prop.is_null() {
        prop = wcsdup(property as *const WCHAR) as LPWSTR;
    }

    return prop as *mut WCHAR;
}

unsafe extern "C" fn dialog_get_style(mut p: *const WCHAR, rest: *mut *const WCHAR) -> *mut WCHAR {
    let mut ret: LPWSTR = core::ptr::null_mut();
    let mut q: LPCWSTR = core::ptr::null();
    let mut i: LPCWSTR = core::ptr::null();
    let mut first: LPCWSTR = core::ptr::null();
    let mut len: DWORD = 0;

    q = core::ptr::null();
    *rest = p;
    if p.is_null() {
        return core::ptr::null_mut();
    }
    loop {
        first = wcschr(p, '{' as WCHAR) as LPCWSTR;
        if !(!first.is_null() && {
            q = wcschr(first.offset(1 as isize), '}' as WCHAR) as LPCWSTR;
            !q.is_null()
        }) {
            break;
        }
        p = first.offset(1 as isize) as *const WCHAR;
        if *p != '\\' as WCHAR && *p != '&' as WCHAR {
            return core::ptr::null_mut();
        }
        p = p.offset(1);
        i = p as LPCWSTR;
        while i < q {
            if *i == '}' as WCHAR || *i == '\\' as WCHAR {
                return core::ptr::null_mut();
            }
            i = i.offset(1);
        }
    }
    if q.is_null() {
        return core::ptr::null_mut();
    }
    q = q.offset(1);
    *rest = q as *const WCHAR;
    len = q.offset_from(p) as DWORD;
    ret = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
    if ret.is_null() {
        return ret as *mut WCHAR;
    }
    memcpy(
        ret as *mut core::ffi::c_void,
        p as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *ret.offset(len.wrapping_sub(1 as DWORD) as isize) = 0 as WCHAR;
    return ret as *mut WCHAR;
}

unsafe extern "C" fn dialog_add_font(
    rec: *mut MSIRECORD,
    param: *mut ::core::ffi::c_void,
) -> UINT {
    let mut dialog: *mut msi_dialog = param as *mut msi_dialog;
    let mut font: *mut font = ::core::ptr::null_mut::<font>();
    let mut face: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut name: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut lf: LOGFONTW = tagLOGFONTW {
        lfHeight: 0,
        lfWidth: 0,
        lfEscapement: 0,
        lfOrientation: 0,
        lfWeight: 0,
        lfItalic: 0,
        lfUnderline: 0,
        lfStrikeOut: 0,
        lfCharSet: 0,
        lfOutPrecision: 0,
        lfClipPrecision: 0,
        lfQuality: 0,
        lfPitchAndFamily: 0,
        lfFaceName: [0; 32],
    };
    let mut style: INT = 0;
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();

    /* create a font and add it to the list */
    name = MSI_RecordGetString(rec, 1 as UINT) as LPCWSTR;
    font = malloc((FIELD_OFFSET!(font, name[wcslen(name as *const wchar_t) as usize + 1 as usize]) as usize) as size_t) as *mut font;
    lstrcpyW(&raw mut (*font).name as LPWSTR, name);
    list_add_head(&raw mut (*dialog).fonts, &raw mut (*font).entry);

    (*font).color = MSI_RecordGetInteger(rec, 4 as UINT) as COLORREF;

    memset(
        &raw mut lf as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<LOGFONTW>() as size_t,
    );
    face = MSI_RecordGetString(rec, 2 as UINT) as LPCWSTR;
    lf.lfHeight = MSI_RecordGetInteger(rec, 3 as UINT) as LONG;
    style = MSI_RecordGetInteger(rec, 5 as UINT) as INT;
    if style as ::core::ffi::c_int & msidbTextStyleStyleBitsBold as ::core::ffi::c_int != 0 {
        lf.lfWeight = FW_BOLD as LONG;
    }
    if style as ::core::ffi::c_int & msidbTextStyleStyleBitsItalic as ::core::ffi::c_int != 0 {
        lf.lfItalic = TRUE as BYTE;
    }
    if style as ::core::ffi::c_int & msidbTextStyleStyleBitsUnderline as ::core::ffi::c_int != 0 {
        lf.lfUnderline = TRUE as BYTE;
    }
    if style as ::core::ffi::c_int & msidbTextStyleStyleBitsStrike as ::core::ffi::c_int != 0 {
        lf.lfStrikeOut = TRUE as BYTE;
    }
    lstrcpynW(
        &raw mut lf.lfFaceName as LPWSTR,
        face,
        LF_FACESIZE as ::core::ffi::c_int,
    );

    /* adjust the height */
    hdc = GetDC((*dialog).hwnd);
    if !hdc.is_null() {
        lf.lfHeight = -MulDiv(
            lf.lfHeight as ::core::ffi::c_int,
            GetDeviceCaps(hdc, LOGPIXELSY as ::core::ffi::c_int),
            72 as ::core::ffi::c_int,
        ) as LONG;
        ReleaseDC((*dialog).hwnd, hdc);
    }

    (*font).hfont = CreateFontIndirectW(&raw mut lf);

    WINE_TRACE!("Adding font style %s\n", debugstr_w(&raw mut (*font).name as *mut WCHAR));

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_find_font(dialog: *mut msi_dialog, name: *const WCHAR) -> *mut font {
    let mut font: *mut font = core::ptr::null_mut();
    font = ((*dialog).fonts.next as *mut u8)
        .offset(-(core::mem::offset_of!(font, entry) as isize)) as *mut font;
    while core::ptr::addr_of_mut!((*font).entry) != core::ptr::addr_of_mut!((*dialog).fonts) {
        /* FIXME: case sensitive? */
        if wcscmp(core::ptr::addr_of_mut!((*font).name) as *mut WCHAR, name) == 0 {
            break;
        }
        font = ((*font).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(font, entry) as isize)) as *mut font;
    }
    return font;
}

unsafe extern "C" fn dialog_set_font(dialog: *mut msi_dialog, hwnd: HWND, name: *const WCHAR) -> UINT {
    let mut font: *mut font = core::ptr::null_mut();
    font = dialog_find_font(dialog, name);
    if !font.is_null() {
        SendMessageW(hwnd, WM_SETFONT, (*font).hfont as WPARAM, (TRUE) as LPARAM);
    } else {
        ERR!("No font entry for %s\n", debugstr_w(name));
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_build_font_list(dialog: *mut msi_dialog) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut r: UINT;

    r = MSI_OpenQuery((*(*dialog).package).db, &raw mut view, RUSTCONV_WSTR_58F95522EF5A.as_ptr());
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSI_IterateRecords(view, core::ptr::null_mut(), Some(dialog_add_font), dialog as LPVOID);
    msiobj_release(&raw mut (*view).hdr);
    return r;
}

unsafe extern "C" fn destroy_control(t: *mut control) {
    list_remove(core::ptr::addr_of_mut!((*t).entry));
    /* leave dialog->hwnd - destroying parent destroys child windows */
    free((*t).property as *mut ::core::ffi::c_void);
    free((*t).value as *mut ::core::ffi::c_void);
    if !(*t).hBitmap.is_null() {
        DeleteObject((*t).hBitmap as HGDIOBJ);
    }
    if !(*t).hIcon.is_null() {
        DestroyIcon((*t).hIcon);
    }
    if !(*t).hImageList.is_null() {
        ImageList_Destroy((*t).hImageList);
    }
    free((*t).tabnext as *mut ::core::ffi::c_void);
    free((*t).type_ as *mut ::core::ffi::c_void);
    if !(*t).hDll.is_null() {
        FreeLibrary((*t).hDll);
    }
    free(t as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn dialog_create_window(
    dialog: *mut msi_dialog,
    rec: *mut MSIRECORD,
    exstyle: DWORD,
    szCls: *const WCHAR,
    name: *const WCHAR,
    text: *const WCHAR,
    mut style: DWORD,
    parent: HWND,
) -> *mut control {
    let mut x: DWORD = 0;
    let mut y: DWORD = 0;
    let mut width: DWORD = 0;
    let mut height: DWORD = 0;
    let mut font: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut title_font: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut title: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut control: *mut control = core::ptr::null_mut::<control>();

    style |= WS_CHILD as DWORD;

    control = malloc(
        core::mem::offset_of!(control, name)
            + (wcslen(name) as usize + 1 as usize)
                * core::mem::size_of::<WCHAR>(),
    ) as *mut control;
    if control.is_null() {
        return core::ptr::null_mut();
    }

    lstrcpyW(core::ptr::addr_of_mut!((*control).name) as LPWSTR, name as LPCWSTR);
    list_add_tail(
        core::ptr::addr_of_mut!((*dialog).controls),
        core::ptr::addr_of_mut!((*control).entry),
    );
    (*control).handler = None;
    (*control).update = None;
    (*control).property = core::ptr::null_mut::<WCHAR>();
    (*control).value = core::ptr::null_mut::<WCHAR>();
    (*control).hBitmap = core::ptr::null_mut();
    (*control).hIcon = core::ptr::null_mut();
    (*control).hImageList = core::ptr::null_mut();
    (*control).hDll = core::ptr::null_mut();
    (*control).tabnext = wcsdup(
        MSI_RecordGetString(rec, 11 as UINT) as *const WCHAR,
    ) as LPWSTR;
    (*control).type_ = wcsdup(
        MSI_RecordGetString(rec, 3 as UINT) as *const WCHAR,
    ) as LPWSTR;
    (*control).progress_current = 0 as f32;
    (*control).progress_max = 100 as f32;
    (*control).progress_backwards = FALSE as BOOL;

    x = MSI_RecordGetInteger(rec, 4 as UINT) as DWORD;
    y = MSI_RecordGetInteger(rec, 5 as UINT) as DWORD;
    width = MSI_RecordGetInteger(rec, 6 as UINT) as DWORD;
    height = MSI_RecordGetInteger(rec, 7 as UINT) as DWORD;

    x = dialog_scale_unit(dialog, x as INT) as DWORD;
    y = dialog_scale_unit(dialog, y as INT) as DWORD;
    width = dialog_scale_unit(dialog, width as INT) as DWORD;
    height = dialog_scale_unit(dialog, height as INT) as DWORD;

    if !text.is_null() {
        deformat_string((*dialog).package, text as LPCWSTR, core::ptr::addr_of_mut!(title_font));
        font = dialog_get_style(title_font as *const WCHAR, core::ptr::addr_of_mut!(title)) as LPWSTR;
    }

    if wcsicmp(
        MSI_RecordGetString(rec, 3 as UINT) as *const WCHAR,
        RUSTCONV_WSTR_C05D3107CA9A.as_ptr(),
    ) == 0
    {
        height = 2 as DWORD; /* line is exactly 2 units in height */
    }

    (*control).hwnd = CreateWindowExW(
        exstyle,
        szCls as LPCWSTR,
        title,
        style,
        x as core::ffi::c_int,
        y as core::ffi::c_int,
        width as core::ffi::c_int,
        height as core::ffi::c_int,
        parent,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    dialog_set_font(
        dialog,
        (*control).hwnd,
        (if !font.is_null() { font } else { (*dialog).default_font }) as *const WCHAR,
    );

    free(title_font as *mut core::ffi::c_void);
    free(font as *mut core::ffi::c_void);

    return control;
}

unsafe extern "C" fn dialog_get_uitext(dialog: *mut msi_dialog, key: *const WCHAR) -> *mut WCHAR {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut text: LPWSTR = core::ptr::null_mut();
    rec = MSI_QueryGetRecord((*(*dialog).package).db, RUSTCONV_WSTR_3697CED49341.as_ptr(), key) as *mut MSIRECORD;
    if rec.is_null() {
        return core::ptr::null_mut();
    }
    text = wcsdup(MSI_RecordGetString(rec, 2 as UINT) as *const WCHAR) as LPWSTR;
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return text as *mut WCHAR;
}

unsafe extern "C" fn load_image(db: *mut MSIDATABASE, name: *const WCHAR, type_: UINT, cx: UINT, cy: UINT, flags: UINT) -> HANDLE {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut himage: HANDLE = core::ptr::null_mut();
    let mut tmp: LPWSTR = core::ptr::null_mut();
    let mut r: UINT;

    tmp = msi_create_temp_file(db) as LPWSTR;
    if tmp.is_null() {
        return core::ptr::null_mut();
    }

    rec = MSI_QueryGetRecord(db, RUSTCONV_WSTR_010DE23E4B75.as_ptr(), name) as *mut MSIRECORD;
    if !rec.is_null() {
        r = MSI_RecordStreamToFile(rec, 2, tmp) as UINT;
        if r == ERROR_SUCCESS {
            himage = LoadImageW(core::ptr::null_mut(), tmp, type_, (cx) as i32, (cy) as i32, flags) as HANDLE;
        }
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    DeleteFileW(tmp);

    free(tmp as *mut core::ffi::c_void);
    return himage;
}

unsafe extern "C" fn load_icon(db: *mut MSIDATABASE, text: *const WCHAR, attributes: UINT) -> HICON {
    let mut cx: DWORD = 0 as DWORD;
    let mut cy: DWORD = 0 as DWORD;
    let mut flags: DWORD;

    flags = (LR_LOADFROMFILE as DWORD) | (LR_DEFAULTSIZE as DWORD);
    if attributes & (msidbControlAttributesFixedSize as UINT) != 0 {
        flags &= !(LR_DEFAULTSIZE as DWORD);
        if attributes & (msidbControlAttributesIconSize16 as UINT) != 0 {
            cx = cx.wrapping_add(16 as DWORD);
            cy = cy.wrapping_add(16 as DWORD);
        }
        if attributes & (msidbControlAttributesIconSize32 as UINT) != 0 {
            cx = cx.wrapping_add(32 as DWORD);
            cy = cy.wrapping_add(32 as DWORD);
        }
        /* msidbControlAttributesIconSize48 handled by above logic */
    }
    return load_image(
        db,
        text,
        IMAGE_ICON as UINT,
        cx as UINT,
        cy as UINT,
        flags as UINT,
    ) as HICON;
}

unsafe extern "C" fn dialog_update_controls(
    dialog: *mut msi_dialog,
    property: *const WCHAR,
) {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    control = ((*dialog).controls.next as *mut u8).offset(
        -(core::mem::offset_of!(control, entry) as isize),
    ) as *mut control;
    while !core::ptr::addr_of_mut!((*control).entry).eq(&(&mut (*dialog).controls as *mut _)) {
        if !(*control).property.is_null()
            && wcscmp((*control).property as *const u16, property as *const u16) == 0
            && (*control).update.is_some()
        {
            (*control).update.unwrap_unchecked()(dialog, control);
        }
        control = ((*control).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(control, entry) as isize),
        ) as *mut control;
    }
}

unsafe extern "C" fn dialog_update_all_controls(dialog: *mut msi_dialog) {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    control = ((*dialog).controls.next as *mut u8).offset(
        -(core::mem::offset_of!(control, entry) as isize),
    ) as *mut control;
    while core::ptr::addr_of_mut!((*control).entry) != core::ptr::addr_of_mut!((*dialog).controls) {
        if !(*control).property.is_null() && (*control).update.is_some() {
            (*control).update.unwrap_unchecked()(dialog, control);
        }
        control = ((*control).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(control, entry) as isize),
        ) as *mut control;
    }
}

unsafe extern "C" fn dialog_set_property( package: *mut MSIPACKAGE, property: *const WCHAR, value: *const WCHAR, ) {
    let mut r: UINT = msi_set_property((*package).db, property, value, -(1 as core::ffi::c_int));
    if r == ERROR_SUCCESS as UINT && wcscmp(property, RUSTCONV_WSTR_1645A6D77C8B.as_ptr()) == 0 {
        msi_reset_source_folders(package);
    }
}

unsafe extern "C" fn seltree_feature_from_item(hwnd: HWND, hItem: HTREEITEM) -> *mut MSIFEATURE {
    let mut tvi: TVITEMW = core::mem::zeroed();

    /* get the feature from the item */
    memset(
        core::ptr::addr_of_mut!(tvi) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<TVITEMW>() as size_t,
    );
    tvi.hItem = hItem;
    tvi.mask = (TVIF_PARAM | TVIF_HANDLE) as UINT;
    SendMessageW(
        hwnd,
        TVM_GETITEMW as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(tvi) as LPARAM,
    );
    return tvi.lParam as *mut MSIFEATURE;
}

unsafe extern "C" fn seltree_get_selected_feature(mut control: *mut control) -> *mut MSIFEATURE {
    let mut info: *mut msi_selection_tree_info = GetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr() as *const u16) as *mut msi_selection_tree_info;
    return seltree_feature_from_item((*control).hwnd, (*info).selected);
}

unsafe extern "C" fn dialog_handle_event(
    dialog: *mut msi_dialog,
    control: *const WCHAR,
    attribute: *const WCHAR,
    rec: *mut MSIRECORD,
) {
    let mut ctrl: *mut control = core::ptr::null_mut();

    ctrl = dialog_find_control(dialog, control);
    if ctrl.is_null() {
        return;
    }
    if wcscmp(attribute, RUSTCONV_WSTR_61F885AFBBFF.as_ptr()) == 0 {
        let mut font_text: *const WCHAR = core::ptr::null();
        let mut text: *const WCHAR = core::ptr::null();
        let mut font: *mut WCHAR = core::ptr::null_mut();
        let mut text_fmt: *mut WCHAR = core::ptr::null_mut();

        font_text = MSI_RecordGetString(rec, 1);
        font = dialog_get_style(font_text, core::ptr::addr_of_mut!(text));
        deformat_string((*dialog).package, text, core::ptr::addr_of_mut!(text_fmt));
        if !text_fmt.is_null() {
            text = text_fmt as *const WCHAR;
        } else {
            text = RUSTCONV_WSTR_96A296D224F2.as_ptr();
        }

        SetWindowTextW((*ctrl).hwnd, text);

        free(font as *mut ::core::ffi::c_void);
        free(text_fmt as *mut ::core::ffi::c_void);
        msi_dialog_check_messages(core::ptr::null_mut());
    } else if wcscmp(attribute, RUSTCONV_WSTR_ACB4E7FFDFAF.as_ptr()) == 0 {
        let mut func: DWORD;
        let mut val1: DWORD;
        let mut val2: DWORD;
        let mut units: DWORD;

        func = MSI_RecordGetInteger(rec, 1) as DWORD;
        val1 = MSI_RecordGetInteger(rec, 2) as DWORD;
        val2 = MSI_RecordGetInteger(rec, 3) as DWORD;

        TRACE!(
            b"progress: func %lu val1 %lu val2 %lu\n\0".as_ptr() as *const i8,
            func,
            val1,
            val2
        );

        units = val1 / 512;
        match func {
            0 => {
                /* init */
                SendMessageW(
                    (*ctrl).hwnd,
                    PBM_SETRANGE,
                    0,
                    MAKELPARAM!(0, 100),
                );
                if val2 != 0 {
                    (*ctrl).progress_max = (if units != 0 {
                        units
                    } else {
                        100
                    }) as f32;
                    (*ctrl).progress_current = units as f32;
                    (*ctrl).progress_backwards = (TRUE as i32);
                    SendMessageW(
                        (*ctrl).hwnd,
                        PBM_SETPOS,
                        100,
                        0,
                    );
                } else {
                    (*ctrl).progress_max = (if units != 0 {
                        units
                    } else {
                        100
                    }) as f32;
                    (*ctrl).progress_current = 0.0;
                    (*ctrl).progress_backwards = (FALSE as i32);
                    SendMessageW(
                        (*ctrl).hwnd,
                        PBM_SETPOS,
                        0,
                        0,
                    );
                }
            }
            1 => {
                /* action data increment */
                if val2 != 0 {
                    (*(*dialog).package).action_progress_increment = val1;
                } else {
                    (*(*dialog).package).action_progress_increment = 0;
                }
            }
            2 => {
                /* move */
                if (*ctrl).progress_backwards != 0 {
                    if (units as f32) >= (*ctrl).progress_current {
                        (*ctrl).progress_current -= units as f32;
                    } else {
                        (*ctrl).progress_current = 0.0;
                    }
                } else if ((*ctrl).progress_current + units as f32) < (*ctrl).progress_max {
                    (*ctrl).progress_current += units as f32;
                } else {
                    (*ctrl).progress_current = (*ctrl).progress_max;
                }
                SendMessageW(
                    (*ctrl).hwnd,
                    PBM_SETPOS,
                    (MulDiv(
                        100,
                        (*ctrl).progress_current as core::ffi::c_int,
                        (*ctrl).progress_max as core::ffi::c_int,
                    )) as WPARAM,
                    0,
                );
            }
            3 => {
                /* add */
                (*ctrl).progress_max += units as f32;
            }
            _ => {
                FIXME!(
                    b"unknown progress message %lu\n\0".as_ptr() as *const i8,
                    func
                );
            }
        }
    } else if wcscmp(attribute, RUSTCONV_WSTR_E8ECEDB861EA.as_ptr()) == 0 {
        let feature: *mut MSIFEATURE = seltree_get_selected_feature(ctrl);
        if !feature.is_null() {
            dialog_set_property((*dialog).package, (*ctrl).property, (*feature).Directory);
        }
    } else if wcscmp(attribute, RUSTCONV_WSTR_E894B8179A14.as_ptr()) == 0 {
        let indirect: BOOL = ((*ctrl).attributes & msidbControlAttributesIndirect) as BOOL;
        let path: *mut WCHAR = dialog_dup_property(dialog, (*ctrl).property, indirect);
        if path.is_null() {
            return;
        }
        SetWindowTextW((*ctrl).hwnd, path);
        free(path as *mut ::core::ffi::c_void);
    } else {
        FIXME!(
            b"Attribute %s not being set\n\0".as_ptr() as *const i8,
            debugstr_w(attribute)
        );
        return;
    }
}

unsafe extern "C" fn event_subscribe(
    mut dialog: *mut msi_dialog,
    mut event: *const WCHAR,
    mut control: *const WCHAR,
    mut attribute: *const WCHAR,
) {
    let mut sub: *mut subscriber = core::ptr::null_mut::<subscriber>();
    WINE_TRACE!("dialog %s event %s control %s attribute %s\n", debugstr_w(core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR), debugstr_w(event), debugstr_w(control), debugstr_w(attribute));
    sub = ((*(*dialog).package).subscriptions.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(subscriber, entry)
            as core::ffi::c_ulonglong as isize),
    ) as *mut subscriber;
    while core::ptr::addr_of_mut!((*sub).entry)
        != core::ptr::addr_of_mut!((*(*dialog).package).subscriptions)
    {
        if (*sub).dialog == dialog
            && wcsicmp((*sub).event, event) == 0
            && wcsicmp((*sub).control, control) == 0
            && wcsicmp((*sub).attribute, attribute) == 0
        {
            WINE_TRACE!("already subscribed\n");
            return;
        }
        sub = ((*sub).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(subscriber, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut subscriber;
    }
    if {
        sub = malloc(core::mem::size_of::<subscriber>() as size_t)
            as *mut subscriber;
        sub.is_null()
    } {
        return;
    }
    (*sub).dialog = dialog;
    (*sub).event = wcsdup(event as *const wchar_t) as *mut WCHAR;
    (*sub).control = wcsdup(control as *const wchar_t) as *mut WCHAR;
    (*sub).attribute = wcsdup(attribute as *const wchar_t) as *mut WCHAR;
    list_add_tail(
        core::ptr::addr_of_mut!((*(*dialog).package).subscriptions),
        core::ptr::addr_of_mut!((*sub).entry),
    );
}

unsafe extern "C" fn map_event(row: *mut MSIRECORD, param: *mut core::ffi::c_void) -> UINT {
    let dc: *mut dialog_control = param as *mut dialog_control;
    let event: *const WCHAR = MSI_RecordGetString(row, 3 as UINT);
    let attribute: *const WCHAR = MSI_RecordGetString(row, 4 as UINT);
    event_subscribe((*dc).dialog, event, (*dc).control, attribute);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_map_events(dialog: *mut msi_dialog, control: *const WCHAR) {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut dialog_control: dialog_control = dialog_control {
        dialog: dialog,
        control: control,
    };
    if MSI_OpenQuery(
        (*(*dialog).package).db,
        core::ptr::addr_of_mut!(view),
        RUSTCONV_WSTR_73787BDEBAD1.as_ptr(),
        core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR,
        control,
    ) == 0
    {
        MSI_IterateRecords(
            view,
            core::ptr::null_mut(),
            Some(map_event as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT),
            core::ptr::addr_of_mut!(dialog_control) as LPVOID,
        );
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    }
}

unsafe extern "C" fn dialog_add_control(
    mut dialog: *mut msi_dialog,
    mut rec: *mut MSIRECORD,
    mut szCls: *const WCHAR,
    mut style: DWORD,
) -> *mut control {
    let mut attributes: DWORD = 0;
    let mut text: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut name: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut control_type: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut exstyle: DWORD = 0 as DWORD;
    name = MSI_RecordGetString(rec, 2 as UINT);
    control_type = MSI_RecordGetString(rec, 3 as UINT);
    attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    if wcscmp(control_type, RUSTCONV_WSTR_7E7BF63A655C.as_ptr()) != 0 {
        text = MSI_RecordGetString(rec, 10 as UINT);
    }
    WINE_TRACE!("%s, %s, %#lx, %s, %#lx\n", debugstr_w(szCls), debugstr_w(name), attributes, debugstr_w(text), style);
    if attributes & msidbControlAttributesVisible as DWORD != 0 {
        style |= WS_VISIBLE as DWORD;
    }
    if !attributes & msidbControlAttributesEnabled as DWORD != 0 {
        style |= WS_DISABLED as DWORD;
    }
    if attributes & msidbControlAttributesSunken as DWORD != 0 {
        exstyle |= WS_EX_CLIENTEDGE as DWORD;
    }
    dialog_map_events(dialog, name);
    return dialog_create_window(
        dialog,
        rec,
        exstyle,
        szCls,
        name,
        text,
        style,
        (*dialog).hwnd,
    );
}

unsafe extern "C" fn text_on_settext(hWnd: HWND) {
    let mut hParent: HWND = core::ptr::null_mut();
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    hParent = GetParent(hWnd);
    GetWindowRect(hWnd, core::ptr::addr_of_mut!(rc));
    MapWindowPoints(
        core::ptr::null_mut(),
        hParent,
        core::ptr::addr_of_mut!(rc) as LPPOINT,
        2 as UINT,
    );
    InvalidateRect(
        hParent,
        core::ptr::addr_of_mut!(rc) as LPCRECT,
        (TRUE) as BOOL,
    );
}
unsafe extern "system" fn MSIText_WndProc(
    mut hWnd: HWND,
    mut msg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> LRESULT {
    let mut info: *mut msi_text_info = core::ptr::null_mut();
    let mut r: LRESULT = 0;

    info = GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_text_info;

    if msg == WM_CTLCOLORSTATIC
        && ((*info).attributes & msidbControlAttributesTransparent as DWORD) != 0
    {
        SetBkMode(wParam as HDC, (TRANSPARENT as i32));
        return GetStockObject((NULL_BRUSH as i32)) as LRESULT;
    }

    r = CallWindowProcW((*info).oldproc, hWnd, msg, wParam, lParam);
    if !(*info).font.is_null() {
        SetTextColor(wParam as HDC, (*(*info).font).color);
    }

    if msg == WM_SETTEXT {
        text_on_settext(hWnd);
    } else if msg == WM_NCDESTROY {
        free(info as *mut core::ffi::c_void);
        RemovePropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr());
    }

    return r;
}

unsafe extern "C" fn dialog_text_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = core::ptr::null_mut();
    let mut info: *mut msi_text_info = core::ptr::null_mut();
    let mut text: LPCWSTR = core::ptr::null();
    let mut ptr: LPCWSTR = core::ptr::null();
    let mut prop: LPCWSTR = core::ptr::null();
    let mut control_name: LPCWSTR = core::ptr::null();
    let mut font_name: LPWSTR = core::ptr::null_mut();

    control = dialog_add_control(
        dialog,
        rec,
        RUSTCONV_WSTR_3D44317232D6.as_ptr(),
        (SS_LEFT | WS_GROUP) as DWORD,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    info = malloc(core::mem::size_of::<msi_text_info>()) as *mut msi_text_info;
    if info.is_null() {
        return ERROR_SUCCESS as UINT;
    }

    control_name = MSI_RecordGetString(rec, 2 as UINT) as LPCWSTR;
    (*control).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property = dialog_dup_property(
        dialog,
        prop as *const WCHAR,
        (FALSE) as BOOL,
    ) as LPWSTR;

    text = MSI_RecordGetString(rec, 10 as UINT) as LPCWSTR;
    font_name = dialog_get_style(text as *const WCHAR, core::ptr::addr_of_mut!(ptr)) as LPWSTR;
    (*info).font = if !font_name.is_null() {
        dialog_find_font(dialog, font_name as *const WCHAR)
    } else {
        core::ptr::null_mut()
    };
    free(font_name as *mut core::ffi::c_void);

    (*info).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    if ((*info).attributes & (0x00010000 as DWORD)) != 0 {
        // msidbControlAttributesTransparent
        SetWindowLongPtrW(
            (*control).hwnd,
            GWL_EXSTYLE,
            WS_EX_TRANSPARENT as LONG_PTR,
        );
    }

    (*info).oldproc = core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
        (*control).hwnd,
        GWLP_WNDPROC,
        MSIText_WndProc as usize as LONG_PTR,
    ));
    SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), info as HANDLE);

    event_subscribe(
        dialog,
        RUSTCONV_WSTR_E894B8179A14.as_ptr(),
        control_name as *const WCHAR,
        RUSTCONV_WSTR_E894B8179A14.as_ptr(),
    );
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_binary_name(package: *mut MSIPACKAGE, rec: *mut MSIRECORD) -> *mut WCHAR {
    let mut p: *mut WCHAR;
    let mut text: *mut WCHAR;

    text = get_deformatted_field(package, rec, 10);
    if text.is_null() {
        return core::ptr::null_mut();
    }

    p = text;
    while *p != 0 && *p != '{' as u16 {
        p = p.offset(1);
    }
    let fresh22 = p;
    p = p.offset(1);
    if *fresh22 == 0 {
        return text;
    }

    while *p != 0 && *p != '}' as u16 {
        p = p.offset(1);
    }
    let fresh23 = p;
    p = p.offset(1);
    if *fresh23 == 0 {
        return text;
    }

    p = wcsdup(p);
    free(text as *mut core::ffi::c_void);
    return p;
}

unsafe extern "C" fn dialog_set_property_event(dialog: *mut msi_dialog, event: *const WCHAR, arg: *const WCHAR) -> UINT {
    let mut p: LPWSTR = core::ptr::null_mut();
    let mut prop: LPWSTR = core::ptr::null_mut();
    let mut arg_fmt: LPWSTR = core::ptr::null_mut();
    let mut len: UINT;

    len = lstrlenW(event as LPCWSTR) as UINT;
    prop = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    lstrcpyW(prop, event.offset(1 as isize) as LPCWSTR);
    p = wcschr(prop as *const WCHAR, ']' as WCHAR) as LPWSTR;
    if !p.is_null()
        && (*p.offset(1 as isize) == 0
            || *p.offset(1 as isize) == ' ' as WCHAR)
    {
        *p = 0;
        if wcscmp(RUSTCONV_WSTR_5778B252DA8D.as_ptr(), arg as *const WCHAR) != 0 {
            deformat_string((*dialog).package, arg as LPCWSTR, core::ptr::addr_of_mut!(arg_fmt));
        }
        dialog_set_property((*dialog).package, prop as *const WCHAR, arg_fmt as *const WCHAR);
        dialog_update_controls(dialog, prop as *const WCHAR);
        free(arg_fmt as *mut core::ffi::c_void);
    } else {
        ERR!("Badly formatted property string - what happens?\n");
    }
    free(prop as *mut core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_send_event(
    mut dialog: *mut msi_dialog,
    mut event: *const WCHAR,
    mut arg: *const WCHAR,
) -> UINT {
    let mut event_fmt: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut arg_fmt: LPWSTR = core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("Sending control event %s %s\n", debugstr_w(event), debugstr_w(arg));
    deformat_string((*dialog).package, event as LPCWSTR, core::ptr::addr_of_mut!(event_fmt));
    deformat_string((*dialog).package, arg as LPCWSTR, core::ptr::addr_of_mut!(arg_fmt));
    (*dialog).event_handler.unwrap_unchecked()(
        dialog,
        event_fmt as *const WCHAR,
        arg_fmt as *const WCHAR,
    );
    free(event_fmt as *mut ::core::ffi::c_void);
    free(arg_fmt as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_control_event(
    mut rec: *mut MSIRECORD,
    mut param: *mut ::core::ffi::c_void,
) -> UINT {
    let mut dialog: *mut msi_dialog = param as *mut msi_dialog;
    let mut condition: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut event: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut arg: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut r: UINT = 0;
    condition = MSI_RecordGetString(rec, 5 as UINT) as LPCWSTR;
    r = MSI_EvaluateConditionW((*dialog).package, condition) as UINT;
    if r == MSICONDITION_TRUE as UINT || r == MSICONDITION_NONE as UINT {
        event = MSI_RecordGetString(rec, 3 as UINT) as LPCWSTR;
        arg = MSI_RecordGetString(rec, 4 as UINT) as LPCWSTR;
        if *event.offset(0 as isize) as ::core::ffi::c_int == '[' as i32 {
            dialog_set_property_event(dialog, event as *const WCHAR, arg as *const WCHAR);
        } else {
            dialog_send_event(dialog, event as *const WCHAR, arg as *const WCHAR);
        }
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_button_handler(
    dialog: *mut msi_dialog,
    control: *mut control,
    param: WPARAM,
) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut r: UINT;

    if HIWORD!(param) != (BN_CLICKED as u16) {
        return ERROR_SUCCESS;
    }

    r = MSI_OpenQuery(
        (*(*dialog).package).db,
        &raw mut view,
        RUSTCONV_WSTR_C81CD76F2DC0.as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR,
        core::ptr::addr_of_mut!((*control).name) as *mut WCHAR,
    );
    if r != ERROR_SUCCESS {
        ERR!("query failed\n");
        return ERROR_SUCCESS;
    }
    r = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(
            dialog_control_event
                as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT,
        ),
        dialog as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));

    /* dialog control events must be processed last regardless of ordering */
    if (*dialog).pending_event.is_some() {
        r = (*dialog).pending_event.unwrap_unchecked()(
            dialog,
            (*dialog).pending_argument as *const WCHAR,
        );

        free((*dialog).pending_argument as *mut core::ffi::c_void);
        (*dialog).pending_event = None;
        (*dialog).pending_argument = core::ptr::null_mut::<WCHAR>();
    }
    return r;
}

unsafe extern "C" fn load_picture(
    mut db: *mut MSIDATABASE,
    mut name: *const WCHAR,
    mut cx: INT,
    mut cy: INT,
    mut flags: DWORD,
) -> HBITMAP {
    let mut hOleBitmap: HBITMAP = core::ptr::null_mut();
    let mut hBitmap: HBITMAP = core::ptr::null_mut();
    let mut hOldSrcBitmap: HBITMAP = core::ptr::null_mut();
    let mut hOldDestBitmap: HBITMAP = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut pic: *mut IPicture = core::ptr::null_mut();
    let mut srcdc: HDC = core::ptr::null_mut();
    let mut destdc: HDC = core::ptr::null_mut();
    let mut bm: BITMAP = core::mem::zeroed();
    let mut r: UINT = 0;

    'end: {
        rec = MSI_QueryGetRecord(db, RUSTCONV_WSTR_010DE23E4B75.as_ptr(), name);
        if rec.is_null() {
            break 'end;
        }

        r = MSI_RecordGetIStream(rec, 2, &raw mut stm);
        msiobj_release(&raw mut (*rec).hdr);
        if r != ERROR_SUCCESS {
            break 'end;
        }

        r = OleLoadPicture(
            stm as LPSTREAM,
            0,
            (TRUE) as BOOL,
            &raw const IID_IPicture,
            &raw mut pic as *mut LPVOID,
        ) as UINT;
        IStream_Release(stm);
        if (r as HRESULT) < 0 {
            ERR!("failed to load picture\n");
            break 'end;
        }

        r = IPicture_get_Handle(pic, &raw mut hOleBitmap as *mut OLE_HANDLE) as UINT;
        if (r as HRESULT) < 0 {
            ERR!("failed to get bitmap handle\n");
            break 'end;
        }

        /* make the bitmap the desired size */
        r = GetObjectW(
            hOleBitmap as HANDLE,
            core::mem::size_of::<BITMAP>() as INT,
            &raw mut bm as LPVOID,
        ) as UINT;
        if r as usize != core::mem::size_of::<BITMAP>() {
            ERR!("failed to get bitmap size\n");
            break 'end;
        }

        if (flags & LR_DEFAULTSIZE) != 0 {
            cx = bm.bmWidth as INT;
            cy = bm.bmHeight as INT;
        }

        srcdc = CreateCompatibleDC(core::ptr::null_mut());
        hOldSrcBitmap = SelectObject(srcdc, hOleBitmap as HGDIOBJ) as HBITMAP;
        destdc = CreateCompatibleDC(core::ptr::null_mut());
        hBitmap = CreateCompatibleBitmap(srcdc, cx, cy);
        hOldDestBitmap = SelectObject(destdc, hBitmap as HGDIOBJ) as HBITMAP;
        StretchBlt(
            destdc,
            0,
            0,
            cx,
            cy,
            srcdc,
            0,
            0,
            bm.bmWidth as INT,
            bm.bmHeight as INT,
            SRCCOPY,
        );
        SelectObject(srcdc, hOldSrcBitmap as HGDIOBJ);
        SelectObject(destdc, hOldDestBitmap as HGDIOBJ);
        DeleteDC(srcdc);
        DeleteDC(destdc);
    }
    if !pic.is_null() {
        IPicture_Release(pic);
    }
    return hBitmap;
}

unsafe extern "C" fn dialog_button_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = core::ptr::null_mut();
    let mut attributes: UINT = 0;
    let mut style: UINT = 0;
    let mut cx: UINT = 0 as UINT;
    let mut cy: UINT = 0 as UINT;
    let mut flags: UINT = 0 as UINT;
    let mut name: *mut WCHAR = core::ptr::null_mut();

    TRACE!("%p %p\n", dialog, rec);

    style = WS_TABSTOP as UINT;
    attributes = MSI_RecordGetInteger(rec, 8) as UINT;
    if attributes & msidbControlAttributesIcon as UINT != 0 {
        style |= BS_ICON as UINT;
    } else if attributes & msidbControlAttributesBitmap as UINT != 0 {
        style |= BS_BITMAP as UINT;
        if attributes & msidbControlAttributesFixedSize as UINT != 0 {
            flags |= LR_DEFAULTSIZE as UINT;
        } else {
            cx = dialog_scale_unit(dialog, MSI_RecordGetInteger(rec, 6) as INT) as UINT;
            cy = dialog_scale_unit(dialog, MSI_RecordGetInteger(rec, 7) as INT) as UINT;
        }
    }

    control = dialog_add_control(
        dialog,
        rec,
        RUSTCONV_WSTR_FFF8B798FDE6.as_ptr(),
        style as DWORD,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    (*control).handler = Some(
        dialog_button_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;

    if attributes & msidbControlAttributesIcon as UINT != 0 {
        name = get_binary_name((*dialog).package, rec);
        (*control).hIcon = load_icon((*(*dialog).package).db, name, attributes);
        if !(*control).hIcon.is_null() {
            SendMessageW(
                (*control).hwnd,
                BM_SETIMAGE as UINT,
                IMAGE_ICON as WPARAM,
                (*control).hIcon as LPARAM,
            );
        } else {
            ERR!("Failed to load icon %s\n", debugstr_w(name));
        }
    } else if attributes & msidbControlAttributesBitmap as UINT != 0 {
        name = get_binary_name((*dialog).package, rec);
        (*control).hBitmap = load_picture(
            (*(*dialog).package).db,
            name,
            cx as INT,
            cy as INT,
            flags as DWORD,
        );
        if !(*control).hBitmap.is_null() {
            SendMessageW(
                (*control).hwnd,
                BM_SETIMAGE as UINT,
                IMAGE_BITMAP as WPARAM,
                (*control).hBitmap as LPARAM,
            );
        } else {
            ERR!("Failed to load bitmap %s\n", debugstr_w(name));
        }
    }

    free(name as *mut core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_checkbox_value(dialog: *mut msi_dialog, prop: *const WCHAR) -> *mut WCHAR {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: LPWSTR = core::ptr::null_mut();

    /* find if there is a value associated with the checkbox */
    rec = MSI_QueryGetRecord((*(*dialog).package).db, RUSTCONV_WSTR_5191779A970C.as_ptr(), prop);
    if rec.is_null() {
        return ret;
    }

    ret = get_deformatted_field((*dialog).package, rec, 2 as ::core::ffi::c_int);
    if !ret.is_null() && *ret.offset(0 as isize) == 0 {
        free(ret as *mut ::core::ffi::c_void);
        ret = core::ptr::null_mut();
    }
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    if !ret.is_null() {
        return ret;
    }

    ret = msi_dup_property((*(*dialog).package).db, prop) as LPWSTR;
    if !ret.is_null() && *ret.offset(0 as isize) == 0 {
        free(ret as *mut ::core::ffi::c_void);
        ret = core::ptr::null_mut();
    }

    return ret;
}

unsafe extern "C" fn dialog_get_checkbox_state(dialog: *mut msi_dialog, control: *mut control) -> UINT {
    let mut state: [WCHAR; 2] = [0 as WCHAR; 2];
    let mut sz: DWORD = 2;

    msi_get_property(
        (*(*dialog).package).db,
        (*control).property as LPCWSTR,
        core::ptr::addr_of_mut!(state) as LPWSTR,
        core::ptr::addr_of_mut!(sz),
    );
    return if state[0] != 0 {
        1
    } else {
        0
    };
}

unsafe extern "C" fn dialog_set_checkbox_state(dialog: *mut msi_dialog, control: *mut control, state: UINT) {
    let mut val: *const u16;
    if state == 0 {
        dialog_set_property((*dialog).package, (*control).property as *const u16, core::ptr::null());
        return;
    }
    if !(*control).value.is_null() && *(*control).value.offset(0 as isize) != 0 {
        val = (*control).value as *const u16;
    } else {
        val = RUSTCONV_WSTR_60864AAE2645.as_ptr();
    }
    dialog_set_property((*dialog).package, (*control).property as *const u16, val);
}

unsafe extern "C" fn dialog_checkbox_sync_state(dialog: *mut msi_dialog, control: *mut control) {
    let state: UINT = dialog_get_checkbox_state(dialog, control);
    SendMessageW(
        (*control).hwnd,
        BM_SETCHECK as UINT,
        (if state != 0 { BST_CHECKED } else { BST_UNCHECKED }) as WPARAM,
        0 as LPARAM,
    );
}

unsafe extern "C" fn dialog_checkbox_handler(dialog: *mut msi_dialog, control: *mut control, param: WPARAM) -> UINT {
    let mut state: UINT;

    if HIWORD!(param) != (BN_CLICKED as u16) {
        return ERROR_SUCCESS;
    }

    state = dialog_get_checkbox_state(dialog, control);
    state = if state != 0 { 0 } else { 1 };
    dialog_set_checkbox_state(dialog, control, state);
    dialog_checkbox_sync_state(dialog, control);

    return dialog_button_handler(dialog, control, param);
}

unsafe extern "C" fn dialog_checkbox_control(
    mut dialog: *mut msi_dialog,
    mut rec: *mut MSIRECORD,
) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = ::core::ptr::null::<WCHAR>();
    WINE_TRACE!("%p %p\n", dialog, rec);
    control = dialog_add_control(
        dialog,
        rec,
        RUSTCONV_WSTR_FFF8B798FDE6.as_ptr(),
        (BS_CHECKBOX | BS_MULTILINE | WS_TABSTOP) as DWORD,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT; // Wine a9659622
    }
    (*control).handler = Some(
        dialog_checkbox_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;
    (*control).update = Some(
        dialog_checkbox_sync_state as unsafe extern "C" fn(*mut msi_dialog, *mut control) -> (),
    ) as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control) -> ()>;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    if !prop.is_null() {
        (*control).property = wcsdup(prop as *const wchar_t) as LPWSTR;
        (*control).value = get_checkbox_value(dialog, prop as *const WCHAR) as LPWSTR;
        WINE_TRACE!("control %s value %s\n", debugstr_w((*control).property as *const WCHAR), debugstr_w((*control).value as *const WCHAR));
    }
    dialog_checkbox_sync_state(dialog, control);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_line_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    if dialog_add_control(dialog, rec, RUSTCONV_WSTR_3D44317232D6.as_ptr(), SS_ETCHEDHORZ | SS_SUNKEN).is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    return ERROR_SUCCESS;
}

unsafe extern "system" fn MSIScrollText_WndProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut info: *mut msi_scrolltext_info = core::ptr::null_mut();
    // LRESULT, not HRESULT: the C truncated a pointer-sized result on 64-bit (Wine 21b98df4)
    let mut r: LRESULT;

    info = GetPropW( hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr() ) as *mut msi_scrolltext_info;

    r = CallWindowProcW( (*info).oldproc, hWnd, msg, wParam, lParam );

    match msg {
        WM_GETDLGCODE => {
            return (DLGC_WANTARROWS) as LRESULT;
        }
        WM_NCDESTROY => {
            free( (info).cast() );
            RemovePropW( hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr() );
        }
        WM_PAINT => {
            // native MSI sets a wait cursor here
            dialog_button_handler( (*info).dialog, (*info).control, (BN_CLICKED) as WPARAM );
        }
        _ => {}
    }
    return r;
}

unsafe extern "system" fn richedit_stream_in(
    arg: DWORD_PTR,
    buffer: *mut BYTE,
    mut count: LONG,
    pcb: *mut LONG,
) -> DWORD {
    let info: *mut msi_streamin_info = arg as *mut msi_streamin_info;

    if (count as DWORD).wrapping_add((*info).offset) > (*info).length {
        count = (*info).length.wrapping_sub((*info).offset) as LONG;
    }
    memcpy(
        buffer as *mut core::ffi::c_void,
        (*info).string.offset((*info).offset as isize) as *const core::ffi::c_void,
        count as usize,
    );
    *pcb = count;
    (*info).offset = (*info).offset.wrapping_add(count as DWORD);

    return 0;
}

unsafe extern "C" fn scrolltext_add_text(mut control: *mut control, mut text: *const WCHAR) {
    let mut info: msi_streamin_info = msi_streamin_info {
        string: ::core::ptr::null_mut::<CHAR>(),
        offset: 0,
        length: 0,
    };
    let mut es: EDITSTREAM = _editstream {
        dwCookie: 0,
        dwError: 0,
        pfnCallback: None,
    };
    info.string = strdupWtoA(text as LPCWSTR) as LPSTR;
    info.offset = 0 as DWORD;
    info.length = (lstrlenA(info.string as LPCSTR) + 1 as ::core::ffi::c_int) as DWORD;
    es.dwCookie = &raw mut info as DWORD_PTR;
    es.dwError = 0 as DWORD;
    es.pfnCallback = Some(richedit_stream_in);
    SendMessageW(
        (*control).hwnd,
        EM_STREAMIN as UINT,
        SF_RTF as WPARAM,
        &raw mut es as LPARAM,
    );
    free(info.string as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn dialog_scrolltext_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut info: *mut msi_scrolltext_info = core::ptr::null_mut();
    let mut control: *mut control = core::ptr::null_mut();
    let mut hRichedit: HMODULE = core::ptr::null_mut();
    let mut text: LPCWSTR = core::ptr::null();
    let mut style: DWORD = 0;

    info = malloc(core::mem::size_of::<msi_scrolltext_info>() as size_t) as *mut msi_scrolltext_info;
    if info.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    hRichedit = LoadLibraryA(b"riched20\0".as_ptr() as LPCSTR) as HMODULE;

    style = WS_BORDER | ES_MULTILINE | WS_VSCROLL | ES_READONLY | ES_AUTOVSCROLL | WS_TABSTOP;
    control = dialog_add_control(dialog, rec, RUSTCONV_WSTR_589443647ECA.as_ptr(), style);
    if control.is_null() {
        FreeLibrary(hRichedit);
        free(info as *mut core::ffi::c_void);
        return ERROR_FUNCTION_FAILED;
    }

    (*control).hDll = hRichedit;

    (*info).dialog = dialog;
    (*info).control = control;

    /* subclass the static control */
    let oldproc_raw: LONG_PTR = SetWindowLongPtrW((*control).hwnd, GWLP_WNDPROC, MSIScrollText_WndProc as usize as LONG_PTR);
    (*info).oldproc = core::ptr::read(&oldproc_raw as *const LONG_PTR as *const WNDPROC);
    SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), info as HANDLE);

    /* add the text into the richedit */
    text = MSI_RecordGetString(rec, 10) as LPCWSTR;
    if !text.is_null() {
        scrolltext_add_text(control, text);
    }

    ERROR_SUCCESS
}

unsafe extern "C" fn dialog_bitmap_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut cx: UINT = 0;
    let mut cy: UINT = 0;
    let mut flags: UINT = 0;
    let mut style: UINT = 0;
    let mut attributes: UINT = 0;
    let mut control: *mut control = core::ptr::null_mut();
    let mut name: LPWSTR = core::ptr::null_mut();

    flags = LR_LOADFROMFILE as UINT;
    style = (SS_BITMAP | SS_LEFT | WS_GROUP) as UINT;

    attributes = MSI_RecordGetInteger(rec, 8) as UINT;
    if attributes & (msidbControlAttributesFixedSize as UINT) != 0 {
        flags |= LR_DEFAULTSIZE as UINT;
        style |= SS_CENTERIMAGE as UINT;
    }

    control = dialog_add_control(dialog, rec, RUSTCONV_WSTR_3D44317232D6.as_ptr(), style as DWORD);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT; // Wine a9659622
    }
    cx = MSI_RecordGetInteger(rec, 6) as UINT;
    cy = MSI_RecordGetInteger(rec, 7) as UINT;
    cx = dialog_scale_unit(dialog, cx as INT) as UINT;
    cy = dialog_scale_unit(dialog, cy as INT) as UINT;

    name = get_binary_name((*dialog).package, rec) as LPWSTR;
    (*control).hBitmap = load_picture(
        (*(*dialog).package).db,
        name as *const WCHAR,
        cx as INT,
        cy as INT,
        flags as DWORD,
    );
    if !(*control).hBitmap.is_null() {
        SendMessageW(
            (*control).hwnd,
            STM_SETIMAGE as UINT,
            IMAGE_BITMAP as WPARAM,
            (*control).hBitmap as LPARAM,
        );
    } else {
        ERR!("Failed to load bitmap %s\n", debugstr_w(name as *const WCHAR));
    }

    free(name as *mut core::ffi::c_void);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_icon_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control;
    let mut attributes: DWORD;
    let mut name: LPWSTR;

    control = dialog_add_control(
        dialog,
        rec,
        RUSTCONV_WSTR_3D44317232D6.as_ptr(),
        (SS_ICON | SS_CENTERIMAGE | WS_GROUP) as DWORD,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT; // Wine a9659622
    }

    attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    name = get_binary_name((*dialog).package, rec) as LPWSTR;
    (*control).hIcon = load_icon(
        (*(*dialog).package).db,
        name as *const WCHAR,
        attributes as UINT,
    );
    if !(*control).hIcon.is_null() {
        SendMessageW(
            (*control).hwnd,
            STM_SETICON as UINT,
            (*control).hIcon as WPARAM,
            0 as LPARAM,
        );
    } else {
        ERR!("Failed to load bitmap %s\n", debugstr_w(name as *const WCHAR));
    }
    free(name as *mut core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "system" fn MSIComboBox_WndProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut info: *mut msi_combobox_info;
    let mut r: LRESULT;
    let mut j: DWORD;

    info = GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_combobox_info;
    if info.is_null() {
        return 0 as LRESULT;
    }

    r = CallWindowProcW((*info).oldproc, hWnd, msg, wParam, lParam);

    match msg {
        // Show the chosen item's value, or its list text when it has none (Wine d2432859)
        WM_COMMAND if HIWORD!(wParam) as UINT == CBN_SELCHANGE as UINT => {
            let index = SendMessageW(hWnd, CB_GETCURSEL, 0, 0) as INT;
            if index != CB_ERR as INT {
                let value = SendMessageW(hWnd, CB_GETITEMDATA, index as WPARAM, 0) as LPWSTR;
                if !value.is_null() {
                    SetWindowTextW(hWnd, value as LPCWSTR);
                } else {
                    let len = SendMessageW(hWnd, CB_GETLBTEXTLEN, index as WPARAM, 0) as INT;
                    if len != CB_ERR as INT && len >= 0 {
                        let text = malloc((len as usize + 1) * core::mem::size_of::<WCHAR>()) as LPWSTR;
                        if !text.is_null() {
                            SendMessageW(hWnd, CB_GETLBTEXT, index as WPARAM, text as LPARAM);
                            SetWindowTextW(hWnd, text as LPCWSTR);
                            free(text as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
        }
        WM_NCDESTROY => {
            j = 0 as DWORD;
            while j < (*info).num_items {
                free(*(*info).items.offset(j as isize) as *mut ::core::ffi::c_void);
                j = j.wrapping_add(1);
            }
            free((*info).items as *mut ::core::ffi::c_void);
            free(info as *mut ::core::ffi::c_void);
            RemovePropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr());
        }
        _ => {}
    }

    return r;
}

unsafe extern "C" fn combobox_add_item(
    mut rec: *mut MSIRECORD,
    mut param: *mut ::core::ffi::c_void,
) -> UINT {
    let mut info: *mut msi_combobox_info = param as *mut msi_combobox_info;
    let mut value: LPCWSTR = core::ptr::null_mut();
    let mut text: LPCWSTR = core::ptr::null_mut();
    let mut pos: ::core::ffi::c_int = 0;
    value = MSI_RecordGetString(rec, 3 as UINT) as LPCWSTR;
    text = MSI_RecordGetString(rec, 4 as UINT) as LPCWSTR;
    *(*info).items.offset((*info).addpos_items as isize) =
        wcsdup(value as *const WCHAR) as LPWSTR;
    pos = SendMessageW(
        (*info).hwnd,
        CB_ADDSTRING as UINT,
        0 as WPARAM,
        (if !text.is_null() { text } else { value }) as LPARAM,
    ) as ::core::ffi::c_int;
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    let _unused_non_reactos_add = SendMessageW(
        (*info).hwnd,
        CB_ADDSTRING as UINT,
        0 as WPARAM,
        text as LPARAM,
    );
    SendMessageW(
        (*info).hwnd,
        CB_SETITEMDATA as UINT,
        pos as WPARAM,
        *(*info).items.offset((*info).addpos_items as isize) as LPARAM,
    );
    (*info).addpos_items = (*info).addpos_items.wrapping_add(1);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn combobox_add_items(info: *mut msi_combobox_info, property: *const WCHAR) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut count: DWORD;
    let mut r: UINT;

    r = MSI_OpenQuery(
        (*(*(*info).dialog).package).db,
        core::ptr::addr_of_mut!(view),
        RUSTCONV_WSTR_D43BE908453D.as_ptr(),
        property,
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    /* just get the number of records */
    count = 0;
    r = MSI_IterateRecords(
        view,
        core::ptr::addr_of_mut!(count),
        None,
        core::ptr::null_mut(),
    );
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return r;
    }
    (*info).num_items = count;
    // C: malloc( sizeof(*info->items) * count ) -- an array of LPWSTR. The paid body sized
    // WCHAR (2 bytes, not a pointer's 4/8), so every add_item past count/4 wrote off the heap
    // block.
    (*info).items = malloc(
        core::mem::size_of::<LPWSTR>().wrapping_mul(count as usize),
    ) as *mut LPWSTR;

    r = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(
            combobox_add_item
                as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT,
        ),
        info as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return r;
}

unsafe extern "C" fn dialog_set_control_condition(rec: *mut MSIRECORD, param: *mut core::ffi::c_void) -> UINT {
    let mut dialog: *mut msi_dialog = param as *mut msi_dialog;
    let mut control: *mut control = core::ptr::null_mut();
    let mut name: LPCWSTR;
    let mut action: LPCWSTR;
    let mut condition: LPCWSTR;
    let mut r: UINT;

    name = MSI_RecordGetString(rec, 2);
    action = MSI_RecordGetString(rec, 3);
    condition = MSI_RecordGetString(rec, 4);
    r = MSI_EvaluateConditionW((*dialog).package, condition);
    control = dialog_find_control(dialog, name);
    if r == MSICONDITION_TRUE && !control.is_null() {

        /* FIXME: case sensitive? */
        if wcscmp(action, RUSTCONV_WSTR_9484189E3625.as_ptr()) == 0 {
            ShowWindow((*control).hwnd, (SW_HIDE as i32));
        } else if wcscmp(action, RUSTCONV_WSTR_75328054A0FA.as_ptr()) == 0 {
            ShowWindow((*control).hwnd, (SW_SHOW as i32));
        } else if wcscmp(action, RUSTCONV_WSTR_8C0AC8B18442.as_ptr()) == 0 {
            EnableWindow((*control).hwnd, (FALSE) as BOOL);
        } else if wcscmp(action, RUSTCONV_WSTR_D0065156FE9C.as_ptr()) == 0 {
            EnableWindow((*control).hwnd, (TRUE) as BOOL);
        } else if wcscmp(action, RUSTCONV_WSTR_39CDE5D97C33.as_ptr()) == 0 {
            SetFocus((*control).hwnd);
        } else {
            FIXME!("Unhandled action %s\n", debugstr_w(action));
        }
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_evaluate_control_conditions(dialog: *mut msi_dialog) -> UINT {
    let mut r: UINT;
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let package: *mut MSIPACKAGE = (*dialog).package;

    /* query the Control table for all the elements of the control */
    r = MSI_OpenQuery((*package).db, &mut view, RUSTCONV_WSTR_9247A9E5BEE3.as_ptr(), (*dialog).name.as_mut_ptr());
    if r != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    r = MSI_IterateRecords(view, core::ptr::null_mut(), Some(dialog_set_control_condition), dialog as *mut core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return r;
}

unsafe extern "C" fn dialog_combobox_handler(
    mut dialog: *mut msi_dialog,
    mut control: *mut control,
    mut param: WPARAM,
) -> UINT {
    let mut info: *mut msi_combobox_info = ::core::ptr::null_mut::<msi_combobox_info>();
    let mut index: ::core::ffi::c_int = 0;
    let mut value: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    if HIWORD!(param) as ::core::ffi::c_int != (CBN_SELCHANGE as i32)
        && HIWORD!(param) as ::core::ffi::c_int != (CBN_EDITCHANGE as i32)
    {
        return ERROR_SUCCESS;
    }
    info = GetPropW(
        (*control).hwnd,
        RUSTCONV_WSTR_AE7BD587A783.as_ptr(),
    ) as *mut msi_combobox_info;
    index = SendMessageW(
        (*control).hwnd,
        CB_GETCURSEL,
        0,
        0,
    ) as ::core::ffi::c_int;
    if index == CB_ERR {
        value = get_window_text((*control).hwnd) as LPWSTR;
    } else {
        value = SendMessageW(
            (*control).hwnd,
            CB_GETITEMDATA,
            index as WPARAM,
            0,
        ) as LPWSTR;
    }
    dialog_set_property(
        (*(*info).dialog).package,
        (*control).property as *const WCHAR,
        value as *const WCHAR,
    );
    dialog_evaluate_control_conditions((*info).dialog);
    if index == CB_ERR {
        free(value as *mut ::core::ffi::c_void);
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_combobox_update(dialog: *mut msi_dialog, control: *mut control) {
    let mut info: *mut msi_combobox_info = ::core::ptr::null_mut::<msi_combobox_info>();
    let mut value: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut tmp: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut j: DWORD = 0;

    info = GetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_combobox_info;

    value = msi_dup_property((*(*dialog).package).db, (*control).property as *const WCHAR) as LPWSTR;
    if value.is_null() {
        SendMessageW(
            (*control).hwnd,
            CB_SETCURSEL,
            (-(1 as ::core::ffi::c_int)) as WPARAM,
            0 as LPARAM,
        );
        return;
    }

    // An item added with no value has no item data: match it by its list text
    // (Wine 3bc60211, in the form 1b7689ef fixed: `text` is per item, so a later
    // item can no longer compare against a freed buffer).
    j = 0 as DWORD;
    while j < (*info).num_items {
        let mut text: LPWSTR = core::ptr::null_mut();
        tmp = SendMessageW((*control).hwnd, CB_GETITEMDATA, j as WPARAM, 0 as LPARAM) as LPWSTR;
        if tmp.is_null() {
            let len = SendMessageW((*control).hwnd, CB_GETLBTEXTLEN, j as WPARAM, 0 as LPARAM) as INT;
            if len != CB_ERR as INT && len >= 0 {
                text = malloc((len as usize + 1) * core::mem::size_of::<WCHAR>()) as LPWSTR;
                if !text.is_null() {
                    SendMessageW((*control).hwnd, CB_GETLBTEXT, j as WPARAM, text as LPARAM);
                }
            }
        }
        if (!tmp.is_null() && wcscmp(value as *const u16, tmp as *const u16) == 0)
            || (!text.is_null() && wcscmp(value as *const u16, text as *const u16) == 0)
        {
            SendMessageW((*control).hwnd, CB_SETCURSEL, j as WPARAM, 0 as LPARAM);
            SetWindowTextW((*control).hwnd, (if !tmp.is_null() { tmp } else { text }) as LPCWSTR);
            free(value as *mut ::core::ffi::c_void);
            free(text as *mut ::core::ffi::c_void);
            return;
        }
        free(text as *mut ::core::ffi::c_void);
        j = j.wrapping_add(1);
    }

    SendMessageW((*control).hwnd, CB_SETCURSEL, (-(1 as ::core::ffi::c_int)) as WPARAM, 0 as LPARAM);
    SetWindowTextW((*control).hwnd, value as LPCWSTR);
    free(value as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn dialog_combo_control(mut dialog: *mut msi_dialog, mut rec: *mut MSIRECORD) -> UINT {
    let mut info: *mut msi_combobox_info = ::core::ptr::null_mut::<msi_combobox_info>();
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut attributes: DWORD = 0;
    let mut style: DWORD = 0;
    let mut prop: LPCWSTR = ::core::ptr::null::<WCHAR>();

    info = malloc(::core::mem::size_of::<msi_combobox_info>() as size_t) as *mut msi_combobox_info;
    if info.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    style = (CBS_AUTOHSCROLL | WS_TABSTOP | WS_GROUP | WS_CHILD) as DWORD;
    attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    if (!attributes & (msidbControlAttributesSorted as DWORD)) != 0 {
        style |= CBS_SORT as DWORD;
    }
    if (attributes & (msidbControlAttributesComboList as DWORD)) != 0 {
        style |= CBS_DROPDOWNLIST as DWORD;
    } else {
        style |= CBS_DROPDOWN as DWORD;
    }

    control = dialog_add_control(dialog, rec, (WC_COMBOBOXW).as_ptr(), style);
    if control.is_null() {
        free(info as *mut ::core::ffi::c_void);
        return ERROR_FUNCTION_FAILED;
    }

    (*control).handler = Some(
        dialog_combobox_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    );
    (*control).update = Some(
        dialog_combobox_update as unsafe extern "C" fn(*mut msi_dialog, *mut control),
    );

    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property = dialog_dup_property(dialog, prop as *const WCHAR, (FALSE) as BOOL) as LPWSTR;

    /* subclass */
    (*info).dialog = dialog;
    (*info).hwnd = (*control).hwnd;
    (*info).items = ::core::ptr::null_mut::<LPWSTR>();
    (*info).addpos_items = 0 as DWORD;
    (*info).oldproc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
        (*control).hwnd,
        GWLP_WNDPROC,
        MSIComboBox_WndProc as usize as LONG_PTR,
    ));
    SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), info as HANDLE);

    if !(*control).property.is_null() {
        combobox_add_items(info, (*control).property as *const WCHAR);
    }

    dialog_combobox_update(dialog, control);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_edit_handler(
    dialog: *mut msi_dialog,
    control: *mut control,
    param: WPARAM,
) -> UINT {
    let mut buf: LPWSTR;

    if HIWORD!(param) != (EN_CHANGE as u16) {
        return ERROR_SUCCESS;
    }

    buf = get_window_text((*control).hwnd);
    dialog_set_property(
        (*dialog).package,
        (*control).property as *const WCHAR,
        buf as *const WCHAR,
    );
    free(buf as *mut ::core::ffi::c_void);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_edit_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut text: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut val: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut begin: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut end: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut num: [WCHAR; (MAX_NUM_DIGITS as _)] = [0; (MAX_NUM_DIGITS as _)];
    let mut limit: DWORD = 0;

    control = dialog_add_control(
        dialog,
        rec,
        RUSTCONV_WSTR_2742CD8F7DE1.as_ptr(),
        (WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL) as DWORD,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT; // Wine a9659622
    }
    (*control).handler = Some(
        dialog_edit_handler as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;

    text = MSI_RecordGetString(rec, 10 as UINT) as LPCWSTR;
    if !text.is_null() {
        begin = wcschr(text as *const WCHAR, '{' as WCHAR) as LPWSTR;
        end = wcschr(text as *const WCHAR, '}' as WCHAR) as LPWSTR;

        if !begin.is_null()
            && !end.is_null()
            && end > begin
            && *begin.offset(0 as isize) >= '0' as WCHAR
            && *begin.offset(0 as isize) <= '9' as WCHAR
            && (end.offset_from(begin) as core::ffi::c_longlong)
                < MAX_NUM_DIGITS as core::ffi::c_longlong
        {
            lstrcpynW(
                &raw mut num as LPWSTR,
                begin.offset(1 as isize) as LPCWSTR,
                end.offset_from(begin) as core::ffi::c_longlong as core::ffi::c_int,
            );
            limit = wcstol(
                &raw mut num as *mut WCHAR,
                core::ptr::null_mut::<*mut WCHAR>(),
                10 as core::ffi::c_int,
            ) as DWORD;

            SendMessageW(
                (*control).hwnd,
                EM_SETLIMITTEXT as UINT,
                limit as WPARAM,
                0 as LPARAM,
            );
        }
    }

    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    if !prop.is_null() {
        (*control).property = wcsdup(prop as *const WCHAR) as LPWSTR;
    }

    val = msi_dup_property(
        (*(*dialog).package).db,
        (*control).property as *const WCHAR,
    ) as LPWSTR;
    SetWindowTextW((*control).hwnd, val as LPCWSTR);
    free(val as *mut core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn mask_editable(mut type_0: WCHAR) -> BOOL {
    match type_0 as ::core::ffi::c_int {
        37 | 35 | 38 | 96 | 63 | 94 => return (TRUE as i32),
        _ => {}
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn mask_control_change(info: *mut msi_maskedit_info) {
    let mut val: LPWSTR;
    let mut i: UINT;
    let mut n: UINT;
    let mut r: UINT;

    val = malloc(
        ((*info).num_chars.wrapping_add(1 as UINT) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    i = 0 as UINT;
    n = 0 as UINT;
    while i < (*info).num_groups {
        if (*info).group[i as usize].len == !(0 as UINT) {
            let mut len: UINT = SendMessageW(
                (*info).group[i as usize].hwnd,
                WM_GETTEXTLENGTH as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as UINT;
            val = realloc(
                val as *mut core::ffi::c_void,
                ((len.wrapping_add(1 as UINT)) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            GetWindowTextW(
                (*info).group[i as usize].hwnd,
                val,
                len.wrapping_add(1 as UINT) as core::ffi::c_int,
            );
        } else {
            if (*info).group[i as usize].len.wrapping_add(n) > (*info).num_chars {
                ERR!("can't fit control %d text into template\n", i);
                break;
            }
            if mask_editable((*info).group[i as usize].type_) == 0 {
                r = 0 as UINT;
                while r < (*info).group[i as usize].len {
                    *val.offset(n.wrapping_add(r) as isize) = (*info).group[i as usize].type_;
                    r = r.wrapping_add(1);
                }
                *val.offset(n.wrapping_add(r) as isize) = 0 as WCHAR;
            } else {
                r = GetWindowTextW(
                    (*info).group[i as usize].hwnd,
                    val.offset(n as isize) as LPWSTR,
                    (*info).group[i as usize]
                        .len
                        .wrapping_add(1 as UINT) as core::ffi::c_int,
                ) as UINT;
                if r != (*info).group[i as usize].len {
                    break;
                }
            }
            n = n.wrapping_add(r);
        }
        i = i.wrapping_add(1);
    }

    if i == (*info).num_groups {
        dialog_set_property(
            (*(*info).dialog).package,
            (*info).prop as *const WCHAR,
            val as *const WCHAR,
        );
        dialog_evaluate_control_conditions((*info).dialog);
    }
    free(val as *mut core::ffi::c_void);
}

unsafe extern "C" fn mask_next_control(info: *mut msi_maskedit_info, hWnd: HWND) {
    let mut hWndNext: HWND = ::core::ptr::null_mut::<HWND__>();
    let mut len: UINT = 0;
    let mut i: UINT = 0;
    i = 0 as UINT;
    while i < (*info).num_groups {
        if (*info).group[i as usize].hwnd == hWnd {
            break;
        }
        i = i.wrapping_add(1);
    }
    /* don't move from the last control */
    if i >= (*info).num_groups.wrapping_sub(1 as UINT) {
        return;
    }
    len = SendMessageW(hWnd, WM_GETTEXTLENGTH as UINT, 0 as WPARAM, 0 as LPARAM) as UINT;
    if len < (*info).group[i as usize].len {
        return;
    }
    hWndNext = GetNextDlgTabItem(GetParent(hWnd), hWnd, FALSE as BOOL);
    SetFocus(hWndNext);
}

unsafe extern "system" fn MSIMaskedEdit_WndProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut info: *mut msi_maskedit_info;
    let mut r: LRESULT;

    info = GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_maskedit_info;

    r = CallWindowProcW((*info).oldproc, hWnd, msg, wParam, lParam);

    if msg == WM_COMMAND {
        if HIWORD!(wParam) == (EN_CHANGE as u16) {
            mask_control_change(info);
            mask_next_control(info, lParam as HWND);
        }
    } else if msg == WM_NCDESTROY {
        free((*info).prop as *mut core::ffi::c_void);
        free(info as *mut core::ffi::c_void);
        RemovePropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr());
    }

    return r;
}

unsafe extern "C" fn maskedit_set_text(info: *mut msi_maskedit_info, text: *const WCHAR) {
    let mut p: LPCWSTR;
    let mut i: UINT;

    p = text;
    i = 0;
    while i < (*info).num_groups {
        if (*info).group[i as usize].len < lstrlenW(p) as UINT {
            let chunk: *mut WCHAR = wcsdup(p as *const WCHAR) as *mut WCHAR;
            *chunk.offset((*info).group[i as usize].len as isize) = 0;
            SetWindowTextW((*info).group[i as usize].hwnd, chunk as LPCWSTR);
            free(chunk as *mut core::ffi::c_void);
        } else {
            SetWindowTextW((*info).group[i as usize].hwnd, p);
            break;
        }
        p = p.offset((*info).group[i as usize].len as isize);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn dialog_parse_groups(mut mask: *const WCHAR) -> *mut msi_maskedit_info {
    let mut info: *mut msi_maskedit_info = ::core::ptr::null_mut::<msi_maskedit_info>();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut total: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut p: LPCWSTR = ::core::ptr::null::<WCHAR>();
    WINE_TRACE!("masked control, template %s\n", debugstr_w(mask));
    if mask.is_null() {
        return ::core::ptr::null_mut::<msi_maskedit_info>();
    }
    info = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<msi_maskedit_info>() as size_t) as _,
    ) as *mut msi_maskedit_info;
    if info.is_null() {
        return info;
    }
    p = wcschr(mask as *const wchar_t, '<' as i32 as wchar_t) as LPCWSTR;
    if !p.is_null() {
        p = p.offset(1);
    } else {
        p = mask as LPCWSTR;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MASK_MAX_GROUPS as ::core::ffi::c_int {
        if *p.offset(0 as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
            || *p.offset(0 as isize) as ::core::ffi::c_int == '>' as i32
        {
            if total == 0 {
                (*info).group[0 as usize].type_ = '&' as i32 as WCHAR;
                (*info).group[0 as usize].len =
                    !(0 as ::core::ffi::c_uint) as UINT;
                i = 1 as ::core::ffi::c_int;
            }
            break;
        } else {
            n = 0 as ::core::ffi::c_int;
            while *p.offset(n as isize) as ::core::ffi::c_int
                == *p.offset(0 as isize) as ::core::ffi::c_int
            {
                n += 1;
            }
            (*info).group[i as usize].ofs = total as UINT;
            (*info).group[i as usize].type_ =
                *p.offset(0 as isize);
            if *p.offset(n as isize) as ::core::ffi::c_int == '=' as i32 {
                n += 1;
                total += 1;
            }
            (*info).group[i as usize].len = n as UINT;
            total += n;
            p = p.offset(n as isize);
            i += 1;
        }
    }
    WINE_TRACE!("%d characters in %d groups\n", total, i);
    if i == MASK_MAX_GROUPS as ::core::ffi::c_int {
        WINE_ERR!("too many groups in PIDTemplate %s\n", debugstr_w(mask));
        ERR!(
            "too many groups in PIDTemplate %s\n",
            debugstr_w(mask)
        );
    }
    (*info).num_chars = total as UINT;
    (*info).num_groups = i as UINT;
    return info;
}

unsafe extern "C" fn maskedit_create_children(info: *mut msi_maskedit_info, font: *const WCHAR) {
    let mut width: DWORD = 0;
    let mut height: DWORD = 0;
    let mut style: DWORD = 0;
    let mut wx: DWORD = 0;
    let mut ww: DWORD = 0;
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut i: UINT = 0;

    style = WS_CHILD | WS_BORDER | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL;

    GetClientRect((*info).hwnd, core::ptr::addr_of_mut!(rect));

    width = (rect.right - rect.left) as DWORD;
    height = (rect.bottom - rect.top) as DWORD;

    i = 0 as UINT;
    while i < (*info).num_groups {
        if mask_editable((*info).group[i as usize].type_) != 0 {
            if (*info).num_chars != 0 {
                wx = ((*info).group[i as usize].ofs as DWORD)
                    .wrapping_mul(width)
                    .wrapping_div((*info).num_chars as DWORD);
                ww = ((*info).group[i as usize].len as DWORD)
                    .wrapping_mul(width)
                    .wrapping_div((*info).num_chars as DWORD);
            } else {
                wx = 0 as DWORD;
                ww = width;
            }
            hwnd = CreateWindowW!(
                RUSTCONV_WSTR_2742CD8F7DE1.as_ptr(),
                core::ptr::null(),
                style,
                wx as i32,
                0 as i32,
                ww as i32,
                height as i32,
                (*info).hwnd,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if hwnd.is_null() {
                ERR!("failed to create mask edit sub window\n");
                break;
            }

            SendMessageW(
                hwnd,
                EM_LIMITTEXT as UINT,
                (*info).group[i as usize].len as WPARAM,
                0 as LPARAM,
            );

            dialog_set_font(
                (*info).dialog,
                hwnd,
                if !font.is_null() {
                    font
                } else {
                    (*(*info).dialog).default_font as *const WCHAR
                },
            );
            (*info).group[i as usize].hwnd = hwnd;
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn dialog_maskedit_control(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut font_mask: LPWSTR = core::ptr::null_mut();
    let mut val: LPWSTR = core::ptr::null_mut();
    let mut font: LPWSTR = core::ptr::null_mut();
    let mut info: *mut msi_maskedit_info = core::ptr::null_mut();
    let mut ret: UINT = ERROR_SUCCESS;
    let mut control: *mut control = core::ptr::null_mut();
    let mut prop: LPCWSTR = core::ptr::null();
    let mut mask: LPCWSTR = core::ptr::null();

    font_mask = get_deformatted_field((*dialog).package, rec, 10);
    font = dialog_get_style(font_mask, core::ptr::addr_of_mut!(mask));
    'end: {
        if mask.is_null() {
            WARN!("mask template is empty\n");
            break 'end;
        }

        info = dialog_parse_groups(mask);
        if info.is_null() {
            ERR!("template %s is invalid\n", debugstr_w(mask));
            break 'end;
        }

        (*info).dialog = dialog;

        control = dialog_add_control(
            dialog,
            rec,
            RUSTCONV_WSTR_3D44317232D6.as_ptr(),
            SS_OWNERDRAW | WS_GROUP | WS_VISIBLE,
        );
        if control.is_null() {
            ERR!("Failed to create maskedit container\n");
            ret = ERROR_FUNCTION_FAILED;
            break 'end;
        }
        SetWindowLongPtrW((*control).hwnd, GWL_EXSTYLE, (WS_EX_CONTROLPARENT) as LONG_PTR);

        (*info).hwnd = (*control).hwnd;

        /* subclass the static control */
        (*info).oldproc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
            (*info).hwnd,
            GWLP_WNDPROC,
            MSIMaskedEdit_WndProc as LONG_PTR,
        ));
        SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), (info).cast());

        prop = MSI_RecordGetString(rec, 9) as LPCWSTR;
        if !prop.is_null() {
            (*info).prop = wcsdup(prop);
        }

        maskedit_create_children(info, font);

        if !prop.is_null() {
            val = msi_dup_property((*(*dialog).package).db, prop);
            if !val.is_null() {
                maskedit_set_text(info, val);
                free((val).cast());
            }
        }
    }

    if ret != ERROR_SUCCESS {
        free(info as *mut ::core::ffi::c_void);
    }
    free(font_mask as *mut ::core::ffi::c_void);
    free(font as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn dialog_progress_bar(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut attributes: DWORD = 0;
    let mut style: DWORD = 0;
    style = WS_VISIBLE as DWORD;
    attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    if (attributes & msidbControlAttributesProgress95 as DWORD) == 0 {
        style |= PBS_SMOOTH as DWORD;
    }
    control = dialog_add_control(
        dialog,
        rec,
        PROGRESS_CLASSW.as_ptr() as *const WCHAR,
        style,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    event_subscribe(
        dialog,
        RUSTCONV_WSTR_0758A1C76ED5.as_ptr(),
        &raw mut (*control).name as *mut WCHAR,
        RUSTCONV_WSTR_ACB4E7FFDFAF.as_ptr(),
    );
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_path_property(
    mut dialog: *mut msi_dialog,
    mut control: *mut control,
) -> *mut WCHAR {
    let mut prop: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut indirect: BOOL = ((*control).attributes
        & msidbControlAttributesIndirect as ::core::ffi::c_int as DWORD)
        as BOOL;
    prop = dialog_dup_property(dialog, (*control).property as *const WCHAR, indirect);
    if prop.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    path = dialog_dup_property(dialog, prop, (TRUE) as BOOL);
    free(prop as *mut ::core::ffi::c_void);
    return path;
}

unsafe extern "C" fn dialog_update_pathedit(
    mut dialog: *mut msi_dialog,
    mut control: *mut control,
) {
    let mut path: *mut WCHAR;

    if control.is_null() && {
        control = dialog_find_control_by_type(dialog, RUSTCONV_WSTR_3FE768DDD628.as_ptr());
        control.is_null()
    } {
        return;
    }

    path = get_path_property(dialog, control);
    if path.is_null() {
        return;
    }
    SetWindowTextW((*control).hwnd, path);
    SendMessageW(
        (*control).hwnd,
        EM_SETSEL,
        0,
        -1,
    );
    free(path as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn dialog_verify_path(path: *const WCHAR) -> BOOL {
    if *path.offset(0 as isize) == 0 {
        return (FALSE) as BOOL;
    }

    if PathIsRelativeW(path as LPCWSTR) != 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn dialog_onkillfocus(dialog: *mut msi_dialog, control: *mut control) -> BOOL {
    let mut buf: LPWSTR = core::ptr::null_mut();
    let mut prop: LPWSTR = core::ptr::null_mut();
    let mut indirect: BOOL = 0;
    let mut valid: BOOL = 0;

    indirect = ((*control).attributes & msidbControlAttributesIndirect as DWORD) as BOOL;
    prop = dialog_dup_property(dialog, (*control).property as *const WCHAR, indirect) as LPWSTR;

    buf = get_window_text((*control).hwnd) as LPWSTR;

    if dialog_verify_path(buf as *const WCHAR) == 0 {
        /* FIXME: display an error message box */
        ERR!("Invalid path %s\n", debugstr_w(buf as *const WCHAR));
        valid = (FALSE) as BOOL;
        SetFocus((*control).hwnd);
    } else {
        valid = (TRUE) as BOOL;
        dialog_set_property((*dialog).package, prop as *const WCHAR, buf as *const WCHAR);
    }

    dialog_update_pathedit(dialog, control);

    free(buf as *mut core::ffi::c_void);
    free(prop as *mut core::ffi::c_void);

    return valid;
}
unsafe extern "system" fn MSIPathEdit_WndProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let info: *mut msi_pathedit_info = GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_pathedit_info;
    let mut r: LRESULT = 0;

    if msg == WM_KILLFOCUS {
        /* if the path is invalid, don't handle this message */
        if dialog_onkillfocus((*info).dialog, (*info).control) == 0 {
            return 0;
        }
    }

    r = CallWindowProcW((*info).oldproc, hWnd, msg, wParam, lParam);

    if msg == WM_NCDESTROY {
        free(info as *mut core::ffi::c_void);
        RemovePropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr());
    }

    return r;
}

unsafe extern "C" fn dialog_pathedit_control(mut dialog: *mut msi_dialog, mut rec: *mut MSIRECORD) -> UINT {
    let mut info: *mut msi_pathedit_info = core::ptr::null_mut::<msi_pathedit_info>();
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = core::ptr::null::<WCHAR>();

    info = malloc(core::mem::size_of::<msi_pathedit_info>() as size_t) as *mut msi_pathedit_info;
    if info.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    control = dialog_add_control(
        dialog,
        rec,
        RUSTCONV_WSTR_2742CD8F7DE1.as_ptr(),
        (WS_BORDER | WS_TABSTOP) as DWORD,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT; // Wine a9659622
    }
    (*control).attributes = MSI_RecordGetInteger(rec, 8) as DWORD;
    prop = MSI_RecordGetString(rec, 9) as LPCWSTR;
    (*control).property = dialog_dup_property(dialog, prop as *const WCHAR, FALSE as BOOL) as LPWSTR;
    (*control).update =
        Some(dialog_update_pathedit as unsafe extern "C" fn(*mut msi_dialog, *mut control) -> ())
            as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control) -> ()>;

    (*info).dialog = dialog;
    (*info).control = control;
    (*info).oldproc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
        (*control).hwnd,
        GWLP_WNDPROC,
        ::core::mem::transmute::<
            Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
            LONG_PTR,
        >(Some(
            MSIPathEdit_WndProc,
        )),
    ) as LONG_PTR);
    SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), info as HANDLE);

    dialog_update_pathedit(dialog, control);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_radiogroup_handler(dialog: *mut msi_dialog, control: *mut control, param: WPARAM) -> UINT {
    if HIWORD!(param) as UINT != BN_CLICKED {
        return ERROR_SUCCESS as UINT;
    }

    dialog_set_property((*dialog).package, (*control).property, core::ptr::addr_of_mut!((*control).name) as *mut WCHAR);

    return dialog_button_handler(dialog, control, param);
}

unsafe extern "C" fn dialog_create_radiobutton(mut rec: *mut MSIRECORD, mut param: *mut ::core::ffi::c_void) -> UINT {
    let mut group: *mut radio_button_group_descr = param as *mut radio_button_group_descr;
    let mut dialog: *mut msi_dialog = (*group).dialog;
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut text: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut name: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut style: DWORD = WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTORADIOBUTTON | BS_MULTILINE;

    name = MSI_RecordGetString(rec, 3) as LPCWSTR;
    text = MSI_RecordGetString(rec, 8) as LPCWSTR;

    control = dialog_create_window(
        dialog,
        rec,
        0,
        RUSTCONV_WSTR_FFF8B798FDE6.as_ptr(),
        name,
        text,
        style,
        (*(*group).parent).hwnd,
    );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    (*control).handler = Some(
        dialog_radiogroup_handler as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    );

    if !(*group).propval.is_null()
        && wcscmp(core::ptr::addr_of_mut!((*control).name) as *mut WCHAR, (*group).propval) == 0
    {
        SendMessageW(
            (*control).hwnd,
            BM_SETCHECK,
            (BST_CHECKED) as WPARAM,
            0,
        );
    }

    prop = MSI_RecordGetString(rec, 1) as LPCWSTR;
    if !prop.is_null() {
        (*control).property = wcsdup(prop as *const wchar_t) as LPWSTR;
    }

    return ERROR_SUCCESS;
}

unsafe extern "system" fn radioground_child_enum(hWnd: HWND, lParam: LPARAM) -> BOOL {
    EnableWindow(hWnd, lParam as BOOL);
    return (TRUE) as BOOL;
}

unsafe extern "system" fn MSIRadioGroup_WndProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut oldproc: WNDPROC = core::mem::transmute::<HANDLE, WNDPROC>(GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr() as LPCWSTR));
    let mut r: LRESULT = 0;

    if msg == WM_COMMAND {
        SendMessageW(GetParent(hWnd), msg, wParam, lParam);
    }

    r = CallWindowProcW(oldproc, hWnd, msg, wParam, lParam);

    if msg == WM_ENABLE {
        EnumChildWindows(hWnd, Some(radioground_child_enum), wParam as LPARAM);
    }

    return r;
}

unsafe extern "C" fn dialog_radiogroup_control(mut dialog: *mut msi_dialog, mut rec: *mut MSIRECORD) -> UINT {
    let mut r: UINT;
    let mut prop: LPCWSTR;
    let mut control: *mut control;
    let mut view: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut group: radio_button_group_descr = radio_button_group_descr {
        dialog: core::ptr::null_mut::<msi_dialog>(),
        parent: core::ptr::null_mut::<control>(),
        propval: core::ptr::null_mut::<WCHAR>(),
    };
    let mut package: *mut MSIPACKAGE = (*dialog).package;
    let mut oldproc: WNDPROC;
    let mut attr: DWORD;
    let mut style: DWORD = WS_GROUP as DWORD;

    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;

    attr = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    if attr & msidbControlAttributesVisible as DWORD != 0 {
        style |= WS_VISIBLE as DWORD;
    }
    if !attr & msidbControlAttributesEnabled as DWORD != 0 {
        style |= WS_DISABLED as DWORD;
    }
    if attr & msidbControlAttributesHasBorder as DWORD != 0 {
        style |= BS_GROUPBOX as DWORD;
    } else {
        style |= BS_OWNERDRAW as DWORD;
    }

    /* Create parent group box to hold radio buttons */
    control = dialog_add_control(dialog, rec, RUSTCONV_WSTR_FFF8B798FDE6.as_ptr(), style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    oldproc = core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
        (*control).hwnd,
        GWLP_WNDPROC as i32,
        (MSIRadioGroup_WndProc as usize) as LONG_PTR,
    ));
    SetPropW(
        (*control).hwnd,
        RUSTCONV_WSTR_AE7BD587A783.as_ptr(),
        core::mem::transmute::<WNDPROC, HANDLE>(oldproc),
    );
    SetWindowLongPtrW(
        (*control).hwnd,
        GWL_EXSTYLE as i32,
        WS_EX_CONTROLPARENT as LONG_PTR,
    );

    if !prop.is_null() {
        (*control).property = wcsdup(prop as *const wchar_t) as LPWSTR;
    }

    /* query the Radio Button table for all control in this group */
    r = MSI_OpenQuery(
        (*package).db,
        &raw mut view,
        RUSTCONV_WSTR_90BF97774233.as_ptr(),
        prop,
    );
    if r != ERROR_SUCCESS as UINT {
        ERR!(
            "query failed for dialog %s radio group %s\n",
            debugstr_w(&raw mut (*dialog).name as *mut WCHAR),
            debugstr_w(prop as *const WCHAR)
        );
        return ERROR_INVALID_PARAMETER as UINT;
    }

    group.dialog = dialog;
    group.parent = control;
    group.propval = msi_dup_property((*(*dialog).package).db, (*control).property as *const WCHAR);

    r = MSI_IterateRecords(
        view,
        0 as *mut DWORD,
        Some(
            dialog_create_radiobutton
                as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT,
        ),
        &raw mut group as LPVOID,
    );
    msiobj_release(&raw mut (*view).hdr);
    free(group.propval as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn seltree_sync_item_state(hwnd: HWND, feature: *mut MSIFEATURE, hItem: HTREEITEM) {
    let mut tvi: TVITEMW = core::mem::zeroed();
    let mut index: DWORD = (*feature).ActionRequest as DWORD;

    if index == (INSTALLSTATE_UNKNOWN) as u32 {
        index = (INSTALLSTATE_ABSENT) as DWORD;
    }

    tvi.mask = TVIF_STATE;
    tvi.hItem = hItem;
    tvi.state = INDEXTOSTATEIMAGEMASK!(index);
    tvi.stateMask = TVIS_STATEIMAGEMASK;

    SendMessageW(
        hwnd,
        TVM_SETITEMW,
        0,
        core::ptr::addr_of_mut!(tvi) as LPARAM,
    );
}

unsafe extern "C" fn seltree_popup_menu(hwnd: HWND, x: INT, y: INT) -> UINT {
    let mut hMenu: HMENU;
    let mut r: INT;

    /* create a menu to display */
    hMenu = CreatePopupMenu();

    /* FIXME: load strings from resources */
    AppendMenuA(hMenu, MF_ENABLED as UINT, INSTALLSTATE_LOCAL as UINT_PTR, b"Install feature locally\0".as_ptr() as LPCSTR);
    AppendMenuA(hMenu, MF_ENABLED as UINT, USER_INSTALLSTATE_ALL as UINT_PTR, b"Install entire feature\0".as_ptr() as LPCSTR);
    AppendMenuA(hMenu, MF_ENABLED as UINT, INSTALLSTATE_ADVERTISED as UINT_PTR, b"Install on demand\0".as_ptr() as LPCSTR);
    AppendMenuA(hMenu, MF_ENABLED as UINT, INSTALLSTATE_ABSENT as UINT_PTR, b"Don't install\0".as_ptr() as LPCSTR);
    r = TrackPopupMenu(
        hMenu,
        (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD) as UINT,
        x,
        y,
        0 as INT,
        hwnd,
        core::ptr::null::<RECT>(),
    ) as INT;
    DestroyMenu(hMenu);
    return r as UINT;
}

unsafe extern "C" fn seltree_update_feature_installstate(
    mut hwnd: HWND,
    mut hItem: HTREEITEM,
    mut package: *mut MSIPACKAGE,
    mut feature: *mut MSIFEATURE,
    mut state: INSTALLSTATE,
) {
    (*feature).ActionRequest = state;
    seltree_sync_item_state(hwnd, feature, hItem);
    ACTION_UpdateComponentStates(package, feature);
}

unsafe extern "C" fn seltree_update_siblings_and_children_installstate(
    mut hwnd: HWND,
    mut curr: HTREEITEM,
    mut package: *mut MSIPACKAGE,
    mut state: INSTALLSTATE,
) {
    /* update all siblings */
    loop {
        let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();
        let mut child: HTREEITEM = core::ptr::null_mut::<_TREEITEM>();

        feature = seltree_feature_from_item(hwnd, curr);
        seltree_update_feature_installstate(hwnd, curr, package, feature, state);

        /* update this sibling's children */
        child = SendMessageW(
            hwnd,
            TVM_GETNEXTITEM as UINT,
            TVGN_CHILD as WPARAM,
            curr as LPARAM,
        ) as HTREEITEM;
        if !child.is_null() {
            seltree_update_siblings_and_children_installstate(hwnd, child, package, state);
        }

        curr = SendMessageW(
            hwnd,
            TVM_GETNEXTITEM as UINT,
            TVGN_NEXT as WPARAM,
            curr as LPARAM,
        ) as HTREEITEM;
        if curr.is_null() {
            break;
        }
    }
}

unsafe extern "C" fn seltree_menu(mut hwnd: HWND, mut hItem: HTREEITEM) -> LRESULT {
    #[repr(C)]
    union U {
        rc: RECT,
        pt: [POINT; 2],
        hItem: HTREEITEM,
    }
    let mut info: *mut msi_selection_tree_info;
    let mut feature: *mut MSIFEATURE;
    let mut package: *mut MSIPACKAGE;
    let mut u: U = U { rc: RECT { left: 0, top: 0, right: 0, bottom: 0 } };
    let mut r: UINT;

    info = GetPropW(hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_selection_tree_info;
    package = (*(*info).dialog).package;

    feature = seltree_feature_from_item(hwnd, hItem);
    if feature.is_null() {
        ERR!("item %p feature was NULL\n", hItem);
        return 0;
    }

    /* get the item's rectangle to put the menu just below it */
    u.hItem = hItem;
    SendMessageW(
        hwnd,
        TVM_GETITEMRECT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(u.rc) as LPARAM,
    );
    MapWindowPoints(
        hwnd,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(u.pt) as *mut POINT,
        2,
    );

    r = seltree_popup_menu(hwnd, u.rc.left, u.rc.top);

    let mut at: u8 = match (r) as i32 {
        _ if r == USER_INSTALLSTATE_ALL => 0,
        INSTALLSTATE_ADVERTISED | INSTALLSTATE_ABSENT => 1,
        INSTALLSTATE_LOCAL => 2,
        _ => 3,
    };
    loop {
        match at {
            0 => {
                r = (INSTALLSTATE_LOCAL) as UINT;
                /* fall-through */
                at = 1;
                continue;
            }
            1 => {
                {
                    let mut child: HTREEITEM;
                    child = SendMessageW(
                        hwnd,
                        TVM_GETNEXTITEM,
                        TVGN_CHILD as WPARAM,
                        hItem as LPARAM,
                    ) as HTREEITEM;
                    if !child.is_null() {
                        seltree_update_siblings_and_children_installstate(hwnd, child, package, (r) as INSTALLSTATE);
                    }
                }
                /* fall-through */
                at = 2;
                continue;
            }
            2 => {
                seltree_update_feature_installstate(hwnd, hItem, package, feature, (r) as INSTALLSTATE);
                break;
            }
            _ => break,
        }
    }

    return 0;
}

unsafe extern "system" fn MSISelectionTree_WndProc(
    hWnd: HWND,
    msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> LRESULT {
    let mut info: *mut msi_selection_tree_info = core::ptr::null_mut::<msi_selection_tree_info>();
    let mut tvhti: TVHITTESTINFO = tagTVHITTESTINFO {
        pt: tagPOINT { x: 0, y: 0 },
        flags: 0,
        hItem: core::ptr::null_mut::<_TREEITEM>(),
    };
    let mut r: LRESULT = 0;

    TRACE!("%p %04x %#Ix %#Ix\n", hWnd, msg, wParam, lParam);

    info = GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_selection_tree_info;

    match msg {
        WM_LBUTTONDOWN => {
            tvhti.pt.x = (LOWORD!(lParam) as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_short as LONG;
            tvhti.pt.y = (HIWORD!(lParam) as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_short as LONG;
            tvhti.flags = 0;
            tvhti.hItem = core::ptr::null_mut();
            CallWindowProcW(
                (*info).oldproc,
                hWnd,
                TVM_HITTEST,
                0,
                &raw mut tvhti as LPARAM,
            );
            if tvhti.flags & TVHT_ONITEMSTATEICON != 0 {
                return seltree_menu(hWnd, tvhti.hItem);
            }
        }
        _ => {}
    }
    r = CallWindowProcW((*info).oldproc, hWnd, msg, wParam, lParam);

    match msg {
        WM_NCDESTROY => {
            free((info).cast());
            RemovePropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr());
        }
        _ => {}
    }
    return r;
}

unsafe extern "C" fn seltree_add_child_features(
    package: *mut MSIPACKAGE,
    hwnd: HWND,
    parent: *const WCHAR,
    hParent: HTREEITEM,
) {
    let info: *mut msi_selection_tree_info = GetPropW(hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_selection_tree_info;
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut();
    let mut tvis: TVINSERTSTRUCTW = core::mem::zeroed();
    let mut hitem: HTREEITEM = core::ptr::null_mut();
    let mut hfirst: HTREEITEM = core::ptr::null_mut();

    feature = ((*package).features.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
    ) as *mut MSIFEATURE;
    while core::ptr::addr_of_mut!((*feature).entry) != core::ptr::addr_of_mut!((*package).features) {
        'next: {
            if !parent.is_null()
                && !(*feature).Feature_Parent.is_null()
                && wcscmp(parent, (*feature).Feature_Parent) != 0
            {
                break 'next;
            } else if !parent.is_null() && (*feature).Feature_Parent.is_null() {
                break 'next;
            } else if parent.is_null() && !(*feature).Feature_Parent.is_null() {
                break 'next;
            }

            if (*feature).Title.is_null() {
                break 'next;
            }

            if (*feature).Display == 0 {
                break 'next;
            }

            memset(
                core::ptr::addr_of_mut!(tvis) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<TVINSERTSTRUCTW>(),
            );
            tvis.hParent = hParent;
            tvis.hInsertAfter = TVI_LAST;
            tvis.__bindgen_anon_1.item.mask = (TVIF_TEXT | TVIF_PARAM) as UINT;
            tvis.__bindgen_anon_1.item.pszText = (*feature).Title;
            tvis.__bindgen_anon_1.item.lParam = feature as LPARAM;

            hitem = SendMessageW(
                hwnd,
                TVM_INSERTITEMW as UINT,
                0 as WPARAM,
                core::ptr::addr_of_mut!(tvis) as LPARAM,
            ) as HTREEITEM;
            if hitem.is_null() {
                break 'next;
            }

            if hfirst.is_null() {
                hfirst = hitem;
            }

            seltree_sync_item_state(hwnd, feature, hitem);
            seltree_add_child_features(
                package,
                hwnd,
                (*feature).Feature as *const WCHAR,
                hitem,
            );

            /* the node is expanded if Display is odd */
            if (*feature).Display % 2 != 0 {
                SendMessageW(
                    hwnd,
                    TVM_EXPAND as UINT,
                    TVE_EXPAND as WPARAM,
                    hitem as LPARAM,
                );
            }
        }

        feature = ((*feature).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
        ) as *mut MSIFEATURE;
    }

    /* select the first item */
    SendMessageW(
        hwnd,
        TVM_SELECTITEM as UINT,
        (TVGN_CARET | TVGN_DROPHILITE) as WPARAM,
        hfirst as LPARAM,
    );
    (*info).selected = hfirst;
}

unsafe extern "C" fn seltree_create_imagelist(hwnd: HWND) {
    const bm_width: ::core::ffi::c_int = 32;
    const bm_height: ::core::ffi::c_int = 16;
    const bm_count: ::core::ffi::c_int = 3;
    const bm_resource: ::core::ffi::c_int = 0x1001;
    let mut himl: HIMAGELIST;
    let mut i: ::core::ffi::c_int;
    let mut hbmp: HBITMAP;

    himl = ImageList_Create(bm_width, bm_height, FALSE, 4, 0);
    if himl.is_null() {
        ERR!("failed to create image list\n");
        return;
    }

    i = 0;
    while i < bm_count {
        hbmp = LoadBitmapW(msi_hInstance, MAKEINTRESOURCEW!(i + bm_resource));
        if hbmp.is_null() {
            ERR!("failed to load bitmap %d\n", i);
            break;
        }

        /*
         * Add a dummy bitmap at offset zero because the treeview
         * can't use it as a state mask (zero means no user state).
         */
        if i == 0 {
            ImageList_Add(himl, hbmp, core::ptr::null_mut());
        }

        ImageList_Add(himl, hbmp, core::ptr::null_mut());
        i += 1;
    }

    SendMessageW(hwnd, TVM_SETIMAGELIST, (TVSIL_STATE) as WPARAM, himl as LPARAM);
}

unsafe extern "C" fn dialog_seltree_handler(
    mut dialog: *mut msi_dialog,
    mut control: *mut control,
    mut param: WPARAM,
) -> UINT {
    let mut info: *mut msi_selection_tree_info = GetPropW(
        (*control).hwnd,
        RUSTCONV_WSTR_AE7BD587A783.as_ptr(),
    ) as *mut msi_selection_tree_info;
    let mut tv: LPNMTREEVIEWW = param as LPNMTREEVIEWW;
    let mut row: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut folder: *mut MSIFOLDER = core::ptr::null_mut::<MSIFOLDER>();
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();
    let mut dir: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut title: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut r: UINT = ERROR_SUCCESS as UINT;

    if (*tv).hdr.code != TVN_SELCHANGINGW as UINT {
        return ERROR_SUCCESS as UINT;
    }

    (*info).selected = (*tv).itemNew.hItem;

    if ((*tv).itemNew.mask & TVIF_TEXT as UINT) == 0 {
        feature = seltree_feature_from_item((*control).hwnd, (*tv).itemNew.hItem);
        if !feature.is_null() {
            title = (*feature).Title as LPCWSTR;
        }
    } else {
        title = (*tv).itemNew.pszText as LPCWSTR;
    }

    row = MSI_QueryGetRecord(
        (*(*dialog).package).db,
        RUSTCONV_WSTR_71E63600F36F.as_ptr(),
        title,
    );
    if row.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    rec = MSI_CreateRecord(1 as UINT);

    MSI_RecordSetStringW(
        rec,
        1 as UINT,
        MSI_RecordGetString(row, 4 as UINT) as LPCWSTR,
    );
    msi_event_fire((*dialog).package, RUSTCONV_WSTR_81AA68DBD32D.as_ptr(), rec);

    dir = MSI_RecordGetString(row, 7 as UINT) as LPCWSTR;
    'done: {
        if !dir.is_null() {
            folder = msi_get_loaded_folder((*dialog).package, dir as *const WCHAR);
            if folder.is_null() {
                r = ERROR_FUNCTION_FAILED as UINT;
                break 'done;
            }
            MSI_RecordSetStringW(
                rec,
                1 as UINT,
                (*folder).ResolvedTarget as LPCWSTR,
            );
        } else {
            MSI_RecordSetStringW(
                rec,
                1 as UINT,
                core::ptr::null::<WCHAR>(),
            );
        }

        msi_event_fire((*dialog).package, RUSTCONV_WSTR_E894B8179A14.as_ptr(), rec);
    }

    msiobj_release(&raw mut (*row).hdr);
    msiobj_release(&raw mut (*rec).hdr);

    return r;
}

unsafe extern "C" fn dialog_selection_tree(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut control_name: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut package: *mut MSIPACKAGE = (*dialog).package;
    let mut style: DWORD = 0;
    let mut info: *mut msi_selection_tree_info = ::core::ptr::null_mut::<msi_selection_tree_info>();

    info = malloc(::core::mem::size_of::<msi_selection_tree_info>() as size_t)
        as *mut msi_selection_tree_info;
    if info.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* create the treeview control */
    style = (TVS_HASLINES | TVS_HASBUTTONS | TVS_LINESATROOT) as DWORD;
    style |= (WS_GROUP | WS_VSCROLL | WS_TABSTOP) as DWORD;
    control = dialog_add_control(dialog, rec, (WC_TREEVIEWW).as_ptr() as *const WCHAR, style);
    if control.is_null() {
        free(info as *mut ::core::ffi::c_void);
        return ERROR_FUNCTION_FAILED as UINT;
    }

    (*control).handler = Some(
        dialog_seltree_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;
    control_name = MSI_RecordGetString(rec, 2 as UINT) as LPCWSTR;
    (*control).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property =
        dialog_dup_property(dialog, prop as *const WCHAR, FALSE as BOOL) as LPWSTR;

    /* subclass */
    (*info).dialog = dialog;
    (*info).hwnd = (*control).hwnd;
    (*info).oldproc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(
        SetWindowLongPtrW(
            (*control).hwnd,
            GWLP_WNDPROC as i32,
            ::core::mem::transmute::<
                Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
                LONG_PTR,
            >(Some(
                MSISelectionTree_WndProc,
            )),
        ) as LONG_PTR,
    );
    SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), info as HANDLE);

    event_subscribe(
        dialog,
        RUSTCONV_WSTR_E894B8179A14.as_ptr(),
        control_name as *const WCHAR,
        RUSTCONV_WSTR_E8ECEDB861EA.as_ptr(),
    );

    /* initialize it */
    seltree_create_imagelist((*control).hwnd);
    seltree_add_child_features(
        package,
        (*control).hwnd,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null_mut::<_TREEITEM>(),
    );

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_group_box(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut style: DWORD = 0;

    style = (BS_GROUPBOX | WS_CHILD | WS_GROUP) as DWORD;
    control = dialog_add_control(dialog, rec, (WC_BUTTONW).as_ptr(), style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "system" fn MSIListBox_WndProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut info: *mut msi_listbox_info;
    let mut r: LRESULT;
    let mut j: DWORD;

    info = GetPropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_listbox_info;
    if info.is_null() {
        return 0;
    }

    r = CallWindowProcW((*info).oldproc, hWnd, msg, wParam, lParam);

    match msg {
        WM_NCDESTROY => {
            j = 0;
            while j < (*info).num_items {
                free(*(*info).items.offset(j as isize) as *mut core::ffi::c_void);
                j = j.wrapping_add(1);
            }
            free((*info).items as *mut core::ffi::c_void);
            free(info as *mut core::ffi::c_void);
            RemovePropW(hWnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr());
        }
        _ => {}
    }

    return r;
}

unsafe extern "C" fn listbox_add_item(rec: *mut MSIRECORD, param: *mut core::ffi::c_void) -> UINT {
    let info: *mut msi_listbox_info = param as *mut msi_listbox_info;
    let mut value: LPCWSTR = core::ptr::null_mut();
    let mut text: LPCWSTR = core::ptr::null_mut();
    let mut pos: i32 = 0;

    value = MSI_RecordGetString(rec, 3) as LPCWSTR;
    text = MSI_RecordGetString(rec, 4) as LPCWSTR;

    *(*info).items.offset((*info).addpos_items as isize) = wcsdup(value as *const WCHAR) as LPWSTR;

    pos = SendMessageW((*info).hwnd, LB_ADDSTRING, 0, text as LPARAM) as i32;
    SendMessageW((*info).hwnd, LB_SETITEMDATA, pos as WPARAM, *(*info).items.offset((*info).addpos_items as isize) as LPARAM);
    (*info).addpos_items = (*info).addpos_items.wrapping_add(1);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn listbox_add_items(
    mut info: *mut msi_listbox_info,
    mut property: *const WCHAR,
) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut count: DWORD;
    let mut r: UINT;

    r = MSI_OpenQuery(
        (*(*(*info).dialog).package).db,
        &raw mut view,
        RUSTCONV_WSTR_FF1A5C73649D.as_ptr(),
        property,
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    /* just get the number of records */
    count = 0;
    r = MSI_IterateRecords(view, &raw mut count, None, core::ptr::null_mut());
    if r != ERROR_SUCCESS {
        msiobj_release(&raw mut (*view).hdr);
        return r;
    }
    (*info).num_items = count;
    // C: malloc( sizeof(*info->items) * count ) -- an array of LPWSTR. The paid body sized
    // WCHAR (2 bytes, not a pointer's 4/8), so every add_item past count/4 wrote off the heap
    // block.
    (*info).items = malloc(
        core::mem::size_of::<LPWSTR>().wrapping_mul(count as usize),
    ) as *mut LPWSTR;

    r = MSI_IterateRecords(view, core::ptr::null_mut(), Some(listbox_add_item), info as LPVOID);
    msiobj_release(&raw mut (*view).hdr);
    return r;
}

unsafe extern "C" fn dialog_listbox_handler(
    dialog: *mut msi_dialog,
    control: *mut control,
    param: WPARAM,
) -> UINT {
    let mut info: *mut msi_listbox_info = core::ptr::null_mut::<msi_listbox_info>();
    let mut index: ::core::ffi::c_int = 0;
    let mut value: LPCWSTR = core::ptr::null::<WCHAR>();

    if (HIWORD!(param) as WORD as ::core::ffi::c_int) != (LBN_SELCHANGE as i32) {
        return ERROR_SUCCESS;
    }

    info = GetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr()) as *mut msi_listbox_info;
    index = SendMessageW(
        (*control).hwnd,
        LB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;
    value = SendMessageW(
        (*control).hwnd,
        LB_GETITEMDATA as UINT,
        index as WPARAM,
        0 as LPARAM,
    ) as LPCWSTR;

    dialog_set_property(
        (*(*info).dialog).package,
        (*control).property as *const WCHAR,
        value as *const WCHAR,
    );
    dialog_evaluate_control_conditions((*info).dialog);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_list_box(mut dialog: *mut msi_dialog, mut rec: *mut MSIRECORD) -> UINT {
    let mut info: *mut msi_listbox_info = ::core::ptr::null_mut::<msi_listbox_info>();
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut attributes: DWORD = 0;
    let mut style: DWORD = 0;
    let mut prop: LPCWSTR = ::core::ptr::null::<WCHAR>();
    info = malloc(::core::mem::size_of::<msi_listbox_info>() as size_t) as *mut msi_listbox_info;
    if info.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    style = (WS_TABSTOP | WS_GROUP | WS_CHILD | LBS_NOTIFY | WS_VSCROLL | WS_BORDER) as DWORD;
    attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    if (!attributes & (msidbControlAttributesSorted as DWORD)) != 0 {
        style |= LBS_SORT as DWORD;
    }
    control = dialog_add_control(dialog, rec, (WC_LISTBOXW).as_ptr(), style);
    if control.is_null() {
        free(info as *mut ::core::ffi::c_void);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    (*control).handler = Some(
        dialog_listbox_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property = dialog_dup_property(dialog, prop as *const WCHAR, (FALSE) as BOOL) as LPWSTR;

    /* subclass */
    (*info).dialog = dialog;
    (*info).hwnd = (*control).hwnd;
    (*info).items = ::core::ptr::null_mut::<LPWSTR>();
    (*info).addpos_items = 0 as DWORD;
    (*info).oldproc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
        (*control).hwnd,
        GWLP_WNDPROC,
        ::core::mem::transmute::<
            Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
            LONG_PTR,
        >(Some(
            MSIListBox_WndProc,
        )),
    ) as LONG_PTR);
    SetPropW((*control).hwnd, RUSTCONV_WSTR_AE7BD587A783.as_ptr(), info as HANDLE);

    if !(*control).property.is_null() {
        listbox_add_items(info, (*control).property as *const WCHAR);
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_update_directory_combo(mut dialog: *mut msi_dialog, mut control: *mut control) {
    let mut path: *mut WCHAR = core::ptr::null_mut();
    if control.is_null() && {
        control = dialog_find_control_by_type(dialog, RUSTCONV_WSTR_381CAED2E318.as_ptr());
        control.is_null()
    } {
        return;
    }
    path = get_path_property(dialog, control);
    if path.is_null() {
        return;
    }
    PathStripPathW(path as LPWSTR);
    PathRemoveBackslashW(path as LPWSTR);

    SendMessageW((*control).hwnd, CB_INSERTSTRING, 0, path as LPARAM);
    SendMessageW((*control).hwnd, CB_SETCURSEL, 0, 0);

    free(path as *mut core::ffi::c_void);
}

unsafe extern "C" fn dialog_directory_combo(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut style: DWORD = 0;

    /* FIXME: use CBS_OWNERDRAWFIXED and add owner draw code */
    style = (CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_CHILD | WS_GROUP | WS_TABSTOP | WS_VSCROLL) as DWORD;
    control = dialog_add_control(dialog, rec, (WC_COMBOBOXW).as_ptr(), style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    (*control).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property = dialog_dup_property(dialog, prop as *const WCHAR, (FALSE) as BOOL) as LPWSTR;

    dialog_update_directory_combo(dialog, control);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_update_directory_list(mut dialog: *mut msi_dialog, mut control: *mut control) {
    let mut dir_spec: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut wfd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut item: LVITEMW = core::mem::zeroed();
    let mut file: HANDLE = core::ptr::null_mut();

    if control.is_null() {
        control = dialog_find_control_by_type(dialog, RUSTCONV_WSTR_67AE45749E58.as_ptr());
        if control.is_null() {
            return;
        }
    }

    /* clear the list-view */
    SendMessageW(
        (*control).hwnd,
        LVM_DELETEALLITEMS as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );

    path = get_path_property(dialog, control);
    if path.is_null() {
        return;
    }
    lstrcpyW(core::ptr::addr_of_mut!(dir_spec) as *mut WCHAR, path);
    lstrcatW(core::ptr::addr_of_mut!(dir_spec) as *mut WCHAR, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr());

    file = FindFirstFileW(
        core::ptr::addr_of_mut!(dir_spec) as *mut WCHAR,
        core::ptr::addr_of_mut!(wfd),
    );
    if file == INVALID_HANDLE_VALUE {
        free(path as *mut core::ffi::c_void);
        return;
    }

    loop {
        'body: {
            if wfd.dwFileAttributes != FILE_ATTRIBUTE_DIRECTORY as DWORD {
                break 'body;
            }

            if wcscmp(
                core::ptr::addr_of_mut!(wfd.cFileName) as *mut WCHAR,
                RUSTCONV_WSTR_C245AFF91259.as_ptr(),
            ) == 0
                || wcscmp(
                    core::ptr::addr_of_mut!(wfd.cFileName) as *mut WCHAR,
                    RUSTCONV_WSTR_77ECA80E282A.as_ptr(),
                ) == 0
            {
                break 'body;
            }

            item.mask = LVIF_TEXT as UINT;
            item.cchTextMax = MAX_PATH as _;
            item.iItem = 0 as _;
            item.iSubItem = 0 as _;
            item.pszText = core::ptr::addr_of_mut!(wfd.cFileName) as *mut WCHAR as LPWSTR;

            SendMessageW(
                (*control).hwnd,
                LVM_INSERTITEMW as UINT,
                0 as WPARAM,
                core::ptr::addr_of_mut!(item) as LPARAM,
            );
        }
        if !(FindNextFileW(file, core::ptr::addr_of_mut!(wfd)) != 0) {
            break;
        }
    }

    free(path as *mut core::ffi::c_void);
    FindClose(file);
}

unsafe extern "C" fn dialog_directorylist_up(dialog: *mut msi_dialog) -> UINT {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut prop: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut path: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut ptr: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut indirect: BOOL = 0;

    control = dialog_find_control_by_type(dialog, RUSTCONV_WSTR_67AE45749E58.as_ptr());
    indirect = ((*control).attributes & msidbControlAttributesIndirect as DWORD) as BOOL;
    prop = dialog_dup_property(dialog, (*control).property as *const WCHAR, indirect) as LPWSTR;
    path = dialog_dup_property(dialog, prop as *const WCHAR, (TRUE) as BOOL) as LPWSTR;

    /* strip off the last directory */
    ptr = PathFindFileNameW(path as LPCWSTR);
    if ptr != path {
        *ptr.offset(-(1 as isize)) = '\0' as WCHAR;
        PathAddBackslashW(path);
    }

    dialog_set_property((*dialog).package, prop as *const WCHAR, path as *const WCHAR);

    dialog_update_directory_list(dialog, core::ptr::null_mut::<control>());
    dialog_update_directory_combo(dialog, core::ptr::null_mut::<control>());
    dialog_update_pathedit(dialog, core::ptr::null_mut::<control>());

    free(path as *mut core::ffi::c_void);
    free(prop as *mut core::ffi::c_void);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_unique_folder_name(root: *const WCHAR, ret_len: *mut ::core::ffi::c_int) -> *mut WCHAR {
    let mut newfolder: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut path: *mut WCHAR;
    let mut ptr: *mut WCHAR;
    let mut len: ::core::ffi::c_int;
    let mut count: ::core::ffi::c_int = 2;

    len = LoadStringW(
        msi_hInstance,
        IDS_NEWFOLDER as UINT,
        ::core::ptr::addr_of_mut!(newfolder) as LPWSTR,
        ARRAY_SIZE!(newfolder) as ::core::ffi::c_int,
    );
    len += lstrlenW(root as LPCWSTR) + 1;
    path = malloc(
        ((len + 4) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if path.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    lstrcpyW(path as LPWSTR, root as LPCWSTR);
    lstrcatW(path as LPWSTR, ::core::ptr::addr_of_mut!(newfolder) as LPCWSTR);

    loop {
        if GetFileAttributesW(path as LPCWSTR) == INVALID_FILE_ATTRIBUTES {
            break;
        }
        if count > 99 {
            free(path as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<WCHAR>();
        }
        let fresh25 = count;
        count = count + 1;
        swprintf(
            path as *mut wchar_t,
            (len + 4) as size_t,
            RUSTCONV_WSTR_2A99279A6976.as_ptr() as *const wchar_t,
            root,
            ::core::ptr::addr_of_mut!(newfolder) as *mut WCHAR,
            fresh25,
        );
    }

    ptr = wcsrchr(path, '\\' as i32 as wchar_t)
        .offset(1 as isize) as *mut WCHAR;
    *ret_len = lstrlenW(ptr as LPCWSTR);
    memmove(
        path as *mut ::core::ffi::c_void,
        ptr as *const ::core::ffi::c_void,
        (*ret_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    return path;
}

unsafe extern "C" fn dialog_directorylist_new(dialog: *mut msi_dialog) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut item: LVITEMW = tagLVITEMW {
        mask: 0,
        iItem: 0,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: ::core::ptr::null_mut::<WCHAR>(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    };
    let mut index: ::core::ffi::c_int = 0;

    control = dialog_find_control_by_type(dialog, RUSTCONV_WSTR_67AE45749E58.as_ptr());

    path = get_path_property(dialog, control);
    if path.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    item.mask = LVIF_TEXT;
    item.iItem = 0;
    item.iSubItem = 0;
    item.pszText = get_unique_folder_name(path, &raw mut item.cchTextMax) as LPWSTR;

    index = SendMessageW(
        (*control).hwnd,
        LVM_INSERTITEMW,
        0,
        &raw mut item as LPARAM,
    ) as ::core::ffi::c_int;
    SendMessageW(
        (*control).hwnd,
        LVM_ENSUREVISIBLE,
        index as WPARAM,
        0,
    );
    SendMessageW(
        (*control).hwnd,
        LVM_EDITLABELW,
        index as WPARAM,
        -1 as LPARAM,
    );

    free(path as *mut ::core::ffi::c_void);
    free(item.pszText as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_dirlist_handler(
    dialog: *mut msi_dialog,
    control: *mut control,
    param: WPARAM,
) -> UINT {
    let nmhdr: *mut NMHDR = param as *mut NMHDR;
    let mut text: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut new_path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut prop: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut indirect: BOOL;

    match ((*nmhdr).code) as i32 {
        LVN_ENDLABELEDITW => {
            let info: *mut NMLVDISPINFOW = param as *mut NMLVDISPINFOW;
            if (*info).item.pszText.is_null() {
                return ERROR_SUCCESS as UINT;
            }
            lstrcpynW(
                &raw mut text as *mut WCHAR,
                (*info).item.pszText as LPCWSTR,
                ARRAY_SIZE!(text) as core::ffi::c_int,
            );
            text[ARRAY_SIZE!(text) as usize - 1 as usize] =
                0 as WCHAR;
        }
        LVN_ITEMACTIVATE => {
            let mut item: LVITEMW = core::mem::zeroed();
            let index: core::ffi::c_int = SendMessageW(
                (*control).hwnd,
                LVM_GETNEXTITEM as UINT,
                -(1 as core::ffi::c_int) as WPARAM,
                LVNI_SELECTED as LPARAM,
            ) as core::ffi::c_int;
            if index < 0 as core::ffi::c_int {
                ERR!("no list-view item selected\n");
                return ERROR_FUNCTION_FAILED as UINT;
            }

            item.iSubItem = 0 as core::ffi::c_int;
            item.pszText = &raw mut text as *mut WCHAR as LPWSTR;
            item.cchTextMax = MAX_PATH as core::ffi::c_int;
            SendMessageW(
                (*control).hwnd,
                LVM_GETITEMTEXTW as UINT,
                index as WPARAM,
                &raw mut item as LPARAM,
            );
            text[ARRAY_SIZE!(text) as usize - 1 as usize] =
                0 as WCHAR;
        }
        _ => {
            return ERROR_SUCCESS as UINT;
        }
    }

    indirect = ((*control).attributes & msidbControlAttributesIndirect as DWORD) as BOOL;
    prop = dialog_dup_property(dialog, (*control).property as *const WCHAR, indirect);
    path = dialog_dup_property(dialog, prop, TRUE as BOOL);

    new_path = malloc(
        (wcslen(path as *const WCHAR)
            .wrapping_add(wcslen(&raw mut text as *mut WCHAR))
            .wrapping_add(2 as size_t))
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if new_path.is_null() {
        free(prop as *mut core::ffi::c_void);
        free(path as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    lstrcpyW(new_path as LPWSTR, path as LPCWSTR);
    lstrcatW(new_path as LPWSTR, &raw mut text as *mut WCHAR as LPCWSTR);
    if (*nmhdr).code == (LVN_ENDLABELEDITW) as u32 {
        CreateDirectoryW(new_path as LPCWSTR, core::ptr::null_mut::<_SECURITY_ATTRIBUTES>());
    }
    lstrcatW(new_path as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());

    dialog_set_property((*dialog).package, prop, new_path);

    dialog_update_directory_list(dialog, core::ptr::null_mut::<control>());
    dialog_update_directory_combo(dialog, core::ptr::null_mut::<control>());
    dialog_update_pathedit(dialog, core::ptr::null_mut::<control>());

    free(prop as *mut core::ffi::c_void);
    free(path as *mut core::ffi::c_void);
    free(new_path as *mut core::ffi::c_void);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_directory_list(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut style: DWORD = 0;

    style = (LVS_LIST | WS_VSCROLL | LVS_SHAREIMAGELISTS | LVS_EDITLABELS |
            LVS_AUTOARRANGE | LVS_SINGLESEL | WS_BORDER |
            LVS_SORTASCENDING | WS_CHILD | WS_GROUP | WS_TABSTOP) as DWORD;
    control = dialog_add_control(dialog, rec, (WC_LISTVIEWW).as_ptr(), style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    (*control).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    (*control).handler = Some(
        dialog_dirlist_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property = dialog_dup_property(dialog, prop as *const WCHAR, (FALSE) as BOOL) as LPWSTR;

    /* double click to activate an item in the list */
    SendMessageW(
        (*control).hwnd,
        LVM_SETEXTENDEDLISTVIEWSTYLE as UINT,
        0 as WPARAM,
        LVS_EX_TWOCLICKACTIVATE as LPARAM,
    );

    dialog_update_directory_list(dialog, control);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn str_is_number(str: LPCWSTR) -> BOOL {
    let mut i: i32;
    i = 0;
    while i < lstrlenW(str) {
        if iswdigit(*str.offset(i as isize) as _) == 0 {
            return (FALSE) as BOOL;
        }
        i += 1;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn dialog_vcl_add_columns(
    mut dialog: *mut msi_dialog,
    mut control: *mut control,
    mut rec: *mut MSIRECORD,
) {
    let mut text: LPCWSTR = MSI_RecordGetString(rec, 10) as LPCWSTR;
    let mut begin: LPCWSTR = text;
    let mut end: LPCWSTR = core::ptr::null();
    let mut num: *mut WCHAR = core::ptr::null_mut();
    let mut lvc: LVCOLUMNW = core::mem::zeroed();
    let mut count: DWORD = 0;

    if text.is_null() {
        return;
    }

    loop {
        begin = wcschr(begin as *const WCHAR, '{' as WCHAR) as LPCWSTR;
        if !(!begin.is_null() && count < 5) {
            break;
        }

        end = wcschr(begin as *const WCHAR, '}' as WCHAR) as LPCWSTR;
        if end.is_null() {
            return;
        }

        num = malloc(
            ((end.offset_from(begin) + 1) as usize)
                * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        if num.is_null() {
            return;
        }

        lstrcpynW(
            num as LPWSTR,
            begin.offset(1 as isize),
            end.offset_from(begin) as i32,
        );
        begin = begin.offset((end.offset_from(begin) + 1) as isize);

        /* empty braces or '0' hides the column */
        if *num.offset(0 as isize) == 0
            || wcscmp(num as *const WCHAR, RUSTCONV_WSTR_4F8320D91E97.as_ptr()) == 0
        {
            count = count.wrapping_add(1);
            free(num as *mut core::ffi::c_void);
            continue;
        }

        /* the width must be a positive number
         * if a width is invalid, all remaining columns are hidden
         */
        if wcsncmp(num as *const WCHAR, RUSTCONV_WSTR_28276425D458.as_ptr(), 1) == 0
            || str_is_number(num as LPCWSTR) == 0
        {
            // Skip in case of prefix the string of displayed characters with {\style} or {&style}.
            if count == 0
                && (wcsncmp(num as *const WCHAR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr(), 1) == 0
                    || wcsncmp(num as *const WCHAR, RUSTCONV_WSTR_01AE8BCA3FED.as_ptr(), 1) == 0)
            {
                free(num as *mut core::ffi::c_void);
                continue;
            }
            free(num as *mut core::ffi::c_void);
            return;
        }

        ZeroMemory!(
            core::ptr::addr_of_mut!(lvc) as *mut core::ffi::c_void,
            core::mem::size_of::<LVCOLUMNW>(),
        );
        lvc.mask = (LVCF_TEXT | LVCF_WIDTH | LVCF_SUBITEM) as UINT;
        lvc.cx = wcstol(
            num as *const WCHAR,
            core::ptr::null_mut(),
            10,
        ) as i32;
        lvc.pszText = dialog_get_uitext(
            dialog,
            (core::ptr::addr_of!(column_keys) as *const WCHAR).add((count as usize) * 80),
        ) as LPWSTR;

        let fresh = count;
        count = count.wrapping_add(1);
        SendMessageW(
            (*control).hwnd,
            LVM_INSERTCOLUMNW as UINT,
            fresh as WPARAM,
            core::ptr::addr_of_mut!(lvc) as LPARAM,
        );
        free(lvc.pszText as *mut core::ffi::c_void);
        free(num as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn vcl_get_cost(dialog: *mut msi_dialog) -> LONGLONG {
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();
    let mut each_cost: INT = 0;
    let mut total_cost: LONGLONG = 0;
    feature = ((*(*dialog).package).features.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
    ) as *mut MSIFEATURE;
    while core::ptr::addr_of_mut!((*feature).entry) != core::ptr::addr_of_mut!((*(*dialog).package).features) {
        if ERROR_SUCCESS
            == MSI_GetFeatureCost(
                (*dialog).package,
                feature,
                MSICOSTTREE_SELFONLY,
                INSTALLSTATE_LOCAL,
                core::ptr::addr_of_mut!(each_cost),
            )
        {
            total_cost += each_cost as LONGLONG;
        }
        if ERROR_SUCCESS
            == MSI_GetFeatureCost(
                (*dialog).package,
                feature,
                MSICOSTTREE_SELFONLY,
                INSTALLSTATE_ABSENT,
                core::ptr::addr_of_mut!(each_cost),
            )
        {
            total_cost -= each_cost as LONGLONG;
        }
        feature = ((*feature).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
        ) as *mut MSIFEATURE;
    }
    return total_cost;
}

unsafe extern "C" fn dialog_vcl_add_drives(dialog: *mut msi_dialog, control: *mut control) {
    let mut total: ULARGE_INTEGER = _ULARGE_INTEGER {
        __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
            HighPart: 0,
        },
    };
    let mut unused: ULARGE_INTEGER = _ULARGE_INTEGER {
        __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
            HighPart: 0,
        },
    };
    let mut difference: LONGLONG = 0;
    let mut cost: LONGLONG = 0;
    let mut size_text: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut cost_text: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut drives: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut ptr: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut lvitem: LVITEMW = tagLVITEMW {
        mask: 0,
        iItem: 0,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: core::ptr::null_mut::<WCHAR>(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: core::ptr::null_mut::<::core::ffi::c_uint>(),
    };
    let mut size: DWORD = 0;
    let mut flags: DWORD = 0;
    // REACTOS branch is the active one; the non-REACTOS branch is kept as the alternative.
    let use_reactos: bool = true;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

    cost = vcl_get_cost(dialog) * 512 as LONGLONG;
    StrFormatByteSizeW(cost, core::ptr::addr_of_mut!(cost_text) as LPWSTR, MAX_PATH as UINT);

    size = GetLogicalDriveStringsW(0 as DWORD, core::ptr::null_mut::<WCHAR>());
    if size == 0 {
        return;
    }

    drives = malloc(
        (size.wrapping_add(1 as DWORD) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if drives.is_null() {
        return;
    }

    GetLogicalDriveStringsW(size, drives);

    ptr = drives;
    while *ptr != 0 {
        let skip: bool = if use_reactos {
            GetDriveTypeW(ptr as LPCWSTR) != DRIVE_FIXED as UINT
        } else {
            GetVolumeInformationW(
                ptr as LPCWSTR,
                core::ptr::null_mut::<WCHAR>(),
                0 as DWORD,
                core::ptr::null_mut::<DWORD>(),
                core::ptr::null_mut::<DWORD>(),
                core::ptr::addr_of_mut!(flags),
                core::ptr::null_mut::<WCHAR>(),
                0 as DWORD,
            ) == 0
                || (flags & FILE_READ_ONLY_VOLUME as DWORD) != 0
        };
        // A drive whose size can't be read (an empty CD) was listed with whatever
        // the previous drive left in unused/total (Wine ab22fef3).
        if skip
            || GetDiskFreeSpaceExW(
                ptr as LPCWSTR,
                core::ptr::addr_of_mut!(unused),
                core::ptr::addr_of_mut!(total),
                core::ptr::null_mut::<_ULARGE_INTEGER>(),
            ) == 0
        {
            ptr = ptr.offset((lstrlenW(ptr as LPCWSTR) + 1 as ::core::ffi::c_int) as isize);
            continue;
        }

        lvitem.mask = LVIF_TEXT as UINT;
        lvitem.iItem = i;
        lvitem.iSubItem = 0 as ::core::ffi::c_int;
        lvitem.pszText = ptr;
        lvitem.cchTextMax = lstrlenW(ptr as LPCWSTR) + 1 as ::core::ffi::c_int;
        SendMessageW(
            (*control).hwnd,
            LVM_INSERTITEMW as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(lvitem) as LPARAM,
        );

        difference = unused.QuadPart.wrapping_sub(cost as ULONGLONG) as LONGLONG;

        StrFormatByteSizeW(
            total.QuadPart as LONGLONG,
            core::ptr::addr_of_mut!(size_text) as LPWSTR,
            MAX_PATH as UINT,
        );
        lvitem.iSubItem = 1 as ::core::ffi::c_int;
        lvitem.pszText = core::ptr::addr_of_mut!(size_text) as *mut WCHAR as LPWSTR;
        lvitem.cchTextMax = lstrlenW(core::ptr::addr_of_mut!(size_text) as *mut WCHAR as LPCWSTR) + 1 as ::core::ffi::c_int;
        SendMessageW(
            (*control).hwnd,
            LVM_SETITEMW as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(lvitem) as LPARAM,
        );

        StrFormatByteSizeW(
            unused.QuadPart as LONGLONG,
            core::ptr::addr_of_mut!(size_text) as LPWSTR,
            MAX_PATH as UINT,
        );
        lvitem.iSubItem = 2 as ::core::ffi::c_int;
        lvitem.pszText = core::ptr::addr_of_mut!(size_text) as *mut WCHAR as LPWSTR;
        lvitem.cchTextMax = lstrlenW(core::ptr::addr_of_mut!(size_text) as *mut WCHAR as LPCWSTR) + 1 as ::core::ffi::c_int;
        SendMessageW(
            (*control).hwnd,
            LVM_SETITEMW as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(lvitem) as LPARAM,
        );

        lvitem.iSubItem = 3 as ::core::ffi::c_int;
        lvitem.pszText = core::ptr::addr_of_mut!(cost_text) as *mut WCHAR as LPWSTR;
        lvitem.cchTextMax = lstrlenW(core::ptr::addr_of_mut!(cost_text) as *mut WCHAR as LPCWSTR) + 1 as ::core::ffi::c_int;
        SendMessageW(
            (*control).hwnd,
            LVM_SETITEMW as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(lvitem) as LPARAM,
        );

        StrFormatByteSizeW(
            difference,
            core::ptr::addr_of_mut!(size_text) as LPWSTR,
            MAX_PATH as UINT,
        );
        lvitem.iSubItem = 4 as ::core::ffi::c_int;
        lvitem.pszText = core::ptr::addr_of_mut!(size_text) as *mut WCHAR as LPWSTR;
        lvitem.cchTextMax = lstrlenW(core::ptr::addr_of_mut!(size_text) as *mut WCHAR as LPCWSTR) + 1 as ::core::ffi::c_int;
        SendMessageW(
            (*control).hwnd,
            LVM_SETITEMW as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(lvitem) as LPARAM,
        );

        ptr = ptr.offset((lstrlenW(ptr as LPCWSTR) + 1 as ::core::ffi::c_int) as isize);
        i += 1;
    }

    free(drives as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn dialog_volumecost_list(mut dialog: *mut msi_dialog, mut rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = core::ptr::null_mut();
    let mut style: DWORD = 0;
    style = (LVS_REPORT
        | WS_VSCROLL
        | WS_HSCROLL
        | LVS_SHAREIMAGELISTS
        | LVS_AUTOARRANGE
        | LVS_SINGLESEL
        | WS_BORDER
        | WS_CHILD
        | WS_TABSTOP
        | WS_GROUP) as DWORD;
    control = dialog_add_control(dialog, rec, (WC_LISTVIEWW).as_ptr(), style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    dialog_vcl_add_columns(dialog, control, rec);
    dialog_vcl_add_drives(dialog, control);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_volsel_handler(
    dialog: *mut msi_dialog,
    control: *mut control,
    param: WPARAM,
) -> UINT {
    let mut text: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut prop: LPWSTR;
    let mut indirect: BOOL;
    let mut index: ::core::ffi::c_int;

    if (HIWORD!(param) as ::core::ffi::c_int) != (CBN_SELCHANGE as i32) {
        return ERROR_SUCCESS;
    }

    index = SendMessageW(
        (*control).hwnd,
        CB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;
    if index == CB_ERR {
        ERR!("No ComboBox item selected!\n");
        return ERROR_FUNCTION_FAILED;
    }

    SendMessageW(
        (*control).hwnd,
        CB_GETLBTEXT as UINT,
        index as WPARAM,
        core::ptr::addr_of_mut!(text) as *mut WCHAR as LPARAM,
    );

    indirect = ((*control).attributes & msidbControlAttributesIndirect as DWORD) as BOOL;
    prop = dialog_dup_property(dialog, (*control).property as *const WCHAR, indirect) as LPWSTR;

    dialog_set_property(
        (*dialog).package,
        prop as *const WCHAR,
        core::ptr::addr_of_mut!(text) as *mut WCHAR,
    );

    free(prop as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_vsc_add_drives(dialog: *mut msi_dialog, control: *mut control) {
    let mut drives: LPWSTR = core::ptr::null_mut();
    let mut ptr: LPWSTR = core::ptr::null_mut();
    let mut size: DWORD;

    size = GetLogicalDriveStringsW(0, core::ptr::null_mut());
    if size == 0 {
        return;
    }

    drives = malloc(
        (size.wrapping_add(1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    if drives.is_null() {
        return;
    }

    GetLogicalDriveStringsW(size, drives);

    ptr = drives;
    while *ptr != 0 {
        SendMessageW(
            (*control).hwnd,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            ptr as LPARAM,
        );
        ptr = ptr.offset(
            (lstrlenW(ptr as LPCWSTR) + 1) as isize,
        );
    }

    free(drives as *mut core::ffi::c_void);
}

unsafe extern "C" fn dialog_volumeselect_combo(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut style: DWORD = 0;

    /* FIXME: CBS_OWNERDRAWFIXED */
    style = (WS_CHILD
        | WS_VISIBLE
        | WS_GROUP
        | WS_TABSTOP
        | CBS_DROPDOWNLIST
        | CBS_SORT
        | CBS_HASSTRINGS
        | WS_EX_LEFT
        | WS_EX_LTRREADING
        | WS_EX_RIGHTSCROLLBAR) as DWORD;
    control = dialog_add_control(dialog, rec, (WC_COMBOBOXW).as_ptr(), style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    (*control).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    (*control).handler = Some(
        dialog_volsel_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;
    prop = MSI_RecordGetString(rec, 9 as UINT) as LPCWSTR;
    (*control).property =
        dialog_dup_property(dialog, prop as *const WCHAR, (FALSE) as BOOL) as LPWSTR;

    dialog_vsc_add_drives(dialog, control);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_hyperlink_handler(dialog: *mut msi_dialog, control: *mut control, param: WPARAM) -> UINT {
    let mut len: core::ffi::c_int = 0;
    let mut len_href: core::ffi::c_int = (ARRAY_SIZE!(RUSTCONV_WSTR_7D84DC8E24A2) as core::ffi::c_int) - 1;
    let mut p: *const WCHAR = core::ptr::null();
    let mut q: *const WCHAR = core::ptr::null();
    let mut quote: WCHAR = 0;
    let mut item: LITEM = core::mem::zeroed();

    item.mask = LIF_ITEMINDEX | LIF_URL;
    item.iLink = 0;
    item.szUrl[0] = 0;

    SendMessageW((*control).hwnd, LM_GETITEM, 0, core::ptr::addr_of_mut!(item) as LPARAM);

    p = core::ptr::addr_of!(item.szUrl) as *const WCHAR;
    while *p != 0 && *p != '<' as WCHAR {
        p = p.offset(1);
    }
    let fresh_a = p;
    p = p.offset(1);
    if *fresh_a == 0 {
        return ERROR_SUCCESS;
    }
    let fresh_b = p;
    p = p.offset(1);
    if (towupper(*fresh_b)) as u32 != 'A' as u32 || {
        let fresh_c = p;
        p = p.offset(1);
        iswspace(*fresh_c) == 0
    } {
        return ERROR_SUCCESS;
    }
    while *p != 0 && iswspace(*p) != 0 {
        p = p.offset(1);
    }

    len = lstrlenW(p);
    if len > len_href && wcsnicmp(p, RUSTCONV_WSTR_7D84DC8E24A2.as_ptr(), len_href as usize) == 0 {
        p = p.offset(len_href as isize);
        while *p != 0 && iswspace(*p) != 0 {
            p = p.offset(1);
        }
        if *p == 0 || {
            let fresh_d = p;
            p = p.offset(1);
            *fresh_d != '=' as WCHAR
        } {
            return ERROR_SUCCESS;
        }
        while *p != 0 && iswspace(*p) != 0 {
            p = p.offset(1);
        }

        if *p == '"' as WCHAR || *p == '\'' as WCHAR {
            let fresh_e = p;
            p = p.offset(1);
            quote = *fresh_e;
        }
        q = p;
        if quote != 0 {
            while *q != 0 && *q != quote {
                q = q.offset(1);
            }
            if *q != quote {
                return ERROR_SUCCESS;
            }
        } else {
            while *q != 0 && *q != '>' as WCHAR && iswspace(*q) == 0 {
                q = q.offset(1);
            }
            if *q == 0 {
                return ERROR_SUCCESS;
            }
        }
        item.szUrl[q.offset_from(core::ptr::addr_of!(item.szUrl) as *const WCHAR) as usize] = 0;
        ShellExecuteW(core::ptr::null_mut(), RUSTCONV_WSTR_82DB442E7A60.as_ptr(), p, core::ptr::null_mut(), core::ptr::null_mut(), (SW_SHOWNORMAL) as INT);
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_hyperlink(
    mut dialog: *mut msi_dialog,
    mut rec: *mut MSIRECORD,
) -> UINT {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut style: DWORD = (WS_CHILD | WS_TABSTOP | WS_GROUP) as DWORD;
    let mut text: *const WCHAR = MSI_RecordGetString(rec, 10 as UINT);
    let mut len: ::core::ffi::c_int = lstrlenW(text as LPCWSTR);
    let mut item: LITEM = tagLITEM {
        mask: 0,
        iLink: 0,
        state: 0,
        stateMask: 0,
        szID: [0; 48],
        szUrl: [0; 2084],
    };
    control = dialog_add_control(dialog, rec, WC_LINK.as_ptr() as *const WCHAR, style);
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    (*control).attributes = MSI_RecordGetInteger(rec, 8 as UINT) as DWORD;
    (*control).handler = Some(
        dialog_hyperlink_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;

    item.mask = (LIF_ITEMINDEX | LIF_STATE | LIF_URL) as UINT;
    item.iLink = 0 as ::core::ffi::c_int;
    item.state = LIS_ENABLED as UINT;
    item.stateMask = LIS_ENABLED as UINT;
    // a NULL Text column was copied from NULL (Wine 2d9a31a5)
    if !text.is_null() && (len as usize) < L_MAX_URL_LENGTH as usize {
        lstrcpyW(core::ptr::addr_of_mut!(item.szUrl) as LPWSTR, text as LPCWSTR);
    } else {
        item.szUrl[0 as usize] = 0 as WCHAR;
    }

    SendMessageW(
        (*control).hwnd,
        LM_SETITEM as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(item) as LPARAM,
    );

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_listview_handler(
    dialog: *mut msi_dialog,
    control: *mut control,
    param: WPARAM,
) -> UINT {
    let nmhdr: *mut NMHDR = param as *mut NMHDR;
    WINE_FIXME!("code %#x (%d)\n", (*nmhdr).code, (*nmhdr).code);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn listview_add_item(mut rec: *mut MSIRECORD, mut param: *mut ::core::ffi::c_void) -> UINT {
    let mut lv_param: *mut listview_param = param as *mut listview_param;
    let mut text: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut binary: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut item: LVITEMW = ::core::mem::zeroed();
    let mut hIcon: HICON = ::core::ptr::null_mut::<HICON__>();
    text = MSI_RecordGetString(rec, 4) as LPCWSTR;
    binary = MSI_RecordGetString(rec, 5) as LPCWSTR;
    hIcon = load_icon(
        (*(*(*lv_param).dialog).package).db,
        binary as *const WCHAR,
        0 as UINT,
    );
    WINE_TRACE!("Adding: text %s, binary %s, icon %p\n", debugstr_w(text as *const WCHAR), debugstr_w(binary as *const WCHAR), hIcon);
    memset(
        &raw mut item as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<LVITEMW>() as size_t,
    );
    item.mask = (LVIF_TEXT | LVIF_IMAGE) as UINT;
    deformat_string((*(*lv_param).dialog).package, text, &raw mut item.pszText);
    item.iImage = ImageList_AddIcon!((*(*lv_param).control).hImageList, hIcon);
    item.iItem = item.iImage;
    SendMessageW(
        (*(*lv_param).control).hwnd,
        LVM_INSERTITEMW as UINT,
        0 as WPARAM,
        &raw mut item as LPARAM,
    );
    DestroyIcon(hIcon);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn listview_add_items(
    mut dialog: *mut msi_dialog,
    mut control: *mut control,
) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut lv_param: listview_param = listview_param {
        dialog: dialog,
        control: control,
    };

    if MSI_OpenQuery(
        (*(*dialog).package).db,
        &raw mut view,
        RUSTCONV_WSTR_82F9EE2ACFE3.as_ptr(),
        (*control).property,
    ) == ERROR_SUCCESS
    {
        MSI_IterateRecords(
            view,
            core::ptr::null_mut(),
            Some(listview_add_item),
            &raw mut lv_param as *mut core::ffi::c_void,
        );
        msiobj_release(&raw mut (*view).hdr);
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_listview(dialog: *mut msi_dialog, rec: *mut MSIRECORD) -> UINT {
    let mut control: *mut control = core::ptr::null_mut::<control>();
    let mut prop: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut style: DWORD;
    let mut attributes: DWORD;
    let mut col: LVCOLUMNW = core::mem::zeroed();
    let mut rc: RECT = core::mem::zeroed();

    style = (LVS_REPORT | LVS_NOCOLUMNHEADER | LVS_SHAREIMAGELISTS | LVS_SINGLESEL |
            LVS_SHOWSELALWAYS | WS_VSCROLL | WS_HSCROLL | WS_BORDER | WS_TABSTOP | WS_CHILD) as DWORD;
    attributes = MSI_RecordGetInteger( rec, 8 ) as DWORD;
    if ( !attributes & msidbControlAttributesSorted as DWORD ) != 0 {
        style |= LVS_SORTASCENDING as DWORD;
    }
    control = dialog_add_control( dialog, rec, (WC_LISTVIEWW).as_ptr(), style );
    if control.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    prop = MSI_RecordGetString( rec, 9 ) as LPCWSTR;
    (*control).property = dialog_dup_property( dialog, prop as *const WCHAR, (FALSE) as BOOL ) as LPWSTR;

    (*control).hImageList = ImageList_Create( 16, 16, ILC_COLOR32, 0, 1 );
    SendMessageW( (*control).hwnd, LVM_SETIMAGELIST, LVSIL_SMALL as WPARAM, (*control).hImageList as LPARAM );

    col.mask = (LVCF_FMT | LVCF_WIDTH) as UINT;
    col.fmt = (LVCFMT_LEFT as i32);
    col.cx = 16;
    SendMessageW( (*control).hwnd, LVM_INSERTCOLUMNW, 0 as WPARAM, &raw mut col as LPARAM );

    GetClientRect( (*control).hwnd, &raw mut rc );
    col.cx = (rc.right - 16 as LONG) as ::core::ffi::c_int;
    SendMessageW( (*control).hwnd, LVM_INSERTCOLUMNW, 0 as WPARAM, &raw mut col as LPARAM );

    if !(*control).property.is_null() {
        listview_add_items( dialog, control );
    }

    (*control).handler = Some(
        dialog_listview_handler
            as unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT,
    )
        as Option<unsafe extern "C" fn(*mut msi_dialog, *mut control, WPARAM) -> UINT>;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dialog_create_controls(mut rec: *mut MSIRECORD, mut param: *mut core::ffi::c_void) -> UINT {
    let mut dialog: *mut msi_dialog = param as *mut msi_dialog;
    let mut control_type: LPCWSTR;
    let mut i: UINT;

    /* find and call the function that can create this type of control */
    control_type = MSI_RecordGetString(rec, 3) as LPCWSTR;
    i = 0;
    while i < ARRAY_SIZE!(msi_dialog_handler) as UINT {
        if wcsicmp((*msi_dialog_handler.as_ptr().add(i as usize)).control_type, control_type) == 0 {
            break;
        }
        i += 1;
    }
    if i != ARRAY_SIZE!(msi_dialog_handler) as UINT {
        (((*msi_dialog_handler.as_ptr().add(i as usize)).func).unwrap_unchecked())(dialog, rec);
    } else {
        ERR!("no handler for element type %s\n", debugstr_w(control_type));
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn dialog_fill_controls(dialog: *mut msi_dialog) -> UINT {
    let mut r: UINT;
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let package: *mut MSIPACKAGE = (*dialog).package;

    /* query the Control table for all the elements of the control */
    r = MSI_OpenQuery(
        (*package).db,
        core::ptr::addr_of_mut!(view),
        RUSTCONV_WSTR_7FFE9F507F99.as_ptr(),
        core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR,
    );
    if r != ERROR_SUCCESS {
        ERR!(
            "query failed for dialog %s\n",
            debugstr_w(core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR)
        );
        return ERROR_INVALID_PARAMETER;
    }

    r = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(dialog_create_controls
            as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT),
        dialog as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return r;
}

unsafe extern "C" fn dialog_reset(dialog: *mut msi_dialog) -> UINT {
    dialog_evaluate_control_conditions(dialog)
}

unsafe extern "C" fn dialog_get_sans_serif_height(mut hwnd: HWND) -> INT {
    let mut lf: LOGFONTW = core::mem::zeroed();
    let mut tm: TEXTMETRICW = core::mem::zeroed();
    let mut r: BOOL;
    let mut height: LONG = 0;
    let mut hFont: HFONT;
    let mut hOldFont: HFONT;
    let mut hdc: HDC;

    hdc = GetDC(hwnd);
    if !hdc.is_null() {
        memset(
            &raw mut lf as *mut ::core::ffi::c_void,
            0,
            ::core::mem::size_of::<LOGFONTW>() as size_t,
        );
        lf.lfHeight = MulDiv(
            12,
            GetDeviceCaps(hdc, (LOGPIXELSY as i32)),
            72,
        ) as LONG;
        lstrcpyW(
            &raw mut lf.lfFaceName as LPWSTR,
            RUSTCONV_WSTR_8042AC039E4D.as_ptr() as LPCWSTR,
        );
        hFont = CreateFontIndirectW(&raw mut lf);
        if !hFont.is_null() {
            hOldFont = SelectObject(hdc, hFont as HGDIOBJ) as HFONT;
            r = GetTextMetricsW(hdc, &raw mut tm);
            if r != 0 {
                height = tm.tmHeight;
            }
            SelectObject(hdc, hOldFont as HGDIOBJ);
            DeleteObject(hFont as HGDIOBJ);
        }
        ReleaseDC(hwnd, hdc);
    }
    return height as INT;
}

unsafe extern "C" fn get_dialog_record(dialog: *mut msi_dialog) -> *mut MSIRECORD {
    let package: *mut MSIPACKAGE = (*dialog).package;
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();

    rec = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_080FB1D6684D.as_ptr(), &raw mut (*dialog).name as *mut WCHAR);
    if rec.is_null() {
        WARN!("query failed for dialog %s\n", debugstr_w(&raw mut (*dialog).name as *mut WCHAR));
    }

    return rec;
}

unsafe extern "C" fn dialog_adjust_dialog_pos(
    dialog: *mut msi_dialog,
    rec: *mut MSIRECORD,
    pos: *mut RECT,
) {
    let mut xres: UINT = 0;
    let mut yres: UINT = 0;
    let mut center: POINT = POINT { x: 0, y: 0 };
    let mut sz: SIZE = SIZE { cx: 0, cy: 0 };
    let mut style: LONG = 0;

    center.x = MSI_RecordGetInteger(rec, 2) as LONG;
    center.y = MSI_RecordGetInteger(rec, 3) as LONG;

    sz.cx = MSI_RecordGetInteger(rec, 4) as LONG;
    sz.cy = MSI_RecordGetInteger(rec, 5) as LONG;

    sz.cx = dialog_scale_unit(dialog, sz.cx as INT) as LONG;
    sz.cy = dialog_scale_unit(dialog, sz.cy as INT) as LONG;

    xres = msi_get_property_int(
        (*(*dialog).package).db,
        RUSTCONV_WSTR_1275BCADD056.as_ptr(),
        0,
    ) as UINT;
    yres = msi_get_property_int(
        (*(*dialog).package).db,
        RUSTCONV_WSTR_5E9E6DB80E5F.as_ptr(),
        0,
    ) as UINT;

    center.x = MulDiv(center.x as INT, xres as INT, 100) as LONG;
    center.y = MulDiv(center.y as INT, yres as INT, 100) as LONG;

    /* turn the client pos into the window rectangle */
    if (*(*dialog).package).center_x != 0.0 && (*(*dialog).package).center_y != 0.0 {
        (*pos).left = ((*(*dialog).package).center_x as f64 - sz.cx as f64 / 2.0) as LONG;
        (*pos).right = (*pos).left + sz.cx;
        (*pos).top = ((*(*dialog).package).center_y as f64 - sz.cy as f64 / 2.0) as LONG;
        (*pos).bottom = (*pos).top + sz.cy;
    } else {
        (*pos).left = center.x - sz.cx / 2;
        (*pos).right = (*pos).left + sz.cx;
        (*pos).top = center.y - sz.cy / 2;
        (*pos).bottom = (*pos).top + sz.cy;

        /* save the center */
        (*(*dialog).package).center_x = center.x as f32;
        (*(*dialog).package).center_y = center.y as f32;
    }

    (*dialog).size.cx = sz.cx;
    (*dialog).size.cy = sz.cy;

    if ((*__wine_dbch___default).flags as INT & ((1 as INT) << (__WINE_DBCL_TRACE as INT))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/msi/dialog.c\0".as_ptr() as *const i8,
            b"dialog_adjust_dialog_pos\0".as_ptr() as *const i8,
            3641 as INT,
            b"%s\n\0".as_ptr() as *const i8,
            wine_dbgstr_rect(pos),
        );
    }

    style = GetWindowLongPtrW((*dialog).hwnd, GWL_STYLE) as LONG;
    AdjustWindowRect(pos, style as DWORD, (FALSE) as BOOL);
}

unsafe extern "C" fn dialog_set_tab_order(mut dialog: *mut msi_dialog, mut first: *const WCHAR) {
    let mut tab_chain: list = list {
        next: ::core::ptr::null_mut::<list>(),
        prev: ::core::ptr::null_mut::<list>(),
    };
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    let mut prev: HWND = HWND_TOP;
    list_init(&raw mut tab_chain);
    control = dialog_find_control(dialog, first);
    if control.is_null() {
        return;
    }
    (*dialog).hWndFocus = (*control).hwnd;
    while !control.is_null() {
        list_remove(&raw mut (*control).entry);
        list_add_tail(&raw mut tab_chain, &raw mut (*control).entry);
        if (*control).tabnext.is_null() {
            break;
        }
        control = dialog_find_control(dialog, (*control).tabnext as *const WCHAR);
    }

    control = (tab_chain.next as *mut ::core::ffi::c_char)
        .offset(-(core::mem::offset_of!(control, entry) as isize)) as *mut control;
    while &raw mut (*control).entry != &raw mut tab_chain {
        SetWindowPos(
            (*control).hwnd,
            prev,
            0,
            0,
            0,
            0,
            (SWP_NOMOVE
                | SWP_NOOWNERZORDER
                | SWP_NOREDRAW
                | SWP_NOREPOSITION
                | SWP_NOSENDCHANGING
                | SWP_NOSIZE) as UINT,
        );
        prev = (*control).hwnd;
        control = ((*control).entry.next as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(control, entry) as isize)) as *mut control;
    }

    /* put them back on the main list */
    list_move_head(&raw mut (*dialog).controls, &raw mut tab_chain);
}

unsafe extern "C" fn dialog_oncreate(hwnd: HWND, cs: *mut CREATESTRUCTW) -> LRESULT {
    let mut dialog: *mut msi_dialog = (*cs).lpCreateParams as *mut msi_dialog;
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut title: LPWSTR = core::ptr::null_mut();
    let mut pos: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    (*dialog).hwnd = hwnd;
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, dialog as LONG_PTR);

    rec = get_dialog_record(dialog);
    if rec.is_null() {
        return -1 as LRESULT;
    }

    (*dialog).scale = dialog_get_sans_serif_height((*dialog).hwnd);

    dialog_adjust_dialog_pos(dialog, rec, &raw mut pos);

    (*dialog).attributes = MSI_RecordGetInteger(rec, 6) as DWORD;

    (*dialog).default_font = msi_dup_property((*(*dialog).package).db, RUSTCONV_WSTR_2567473997EB.as_ptr()) as LPWSTR;
    if (*dialog).default_font.is_null() {
        (*dialog).default_font = wcsdup(RUSTCONV_WSTR_491507152B61.as_ptr()) as LPWSTR;
        if (*dialog).default_font.is_null() {
            msiobj_release(&raw mut (*rec).hdr);
            return -1 as LRESULT;
        }
    }

    title = get_deformatted_field((*dialog).package, rec, 7) as LPWSTR;
    SetWindowTextW(hwnd, title as LPCWSTR);
    free(title as *mut core::ffi::c_void);

    SetWindowPos(
        hwnd,
        core::ptr::null_mut(),
        pos.left,
        pos.top,
        pos.right - pos.left,
        pos.bottom - pos.top,
        SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW,
    );

    dialog_build_font_list(dialog);
    dialog_fill_controls(dialog);
    dialog_evaluate_control_conditions(dialog);
    dialog_set_tab_order(dialog, MSI_RecordGetString(rec, 8));
    msiobj_release(&raw mut (*rec).hdr);

    return 0 as LRESULT;
}

unsafe extern "C" fn dialog_oncommand(
    mut dialog: *mut msi_dialog,
    mut param: WPARAM,
    mut hwnd: HWND,
) -> LRESULT {
    let mut control: *mut control = ::core::ptr::null_mut::<control>();
    WINE_TRACE!("%p, %#Ix, %p\n", dialog, param, hwnd);
    match param {
        1 => {
            control = dialog_find_control(dialog, (*dialog).control_default as *const WCHAR);
        }
        2 => {
            control = dialog_find_control(dialog, (*dialog).control_cancel as *const WCHAR);
        }
        _ => {
            control = dialog_find_control_by_hwnd(dialog, hwnd);
        }
    }
    if !control.is_null() {
        if (*control).handler.is_some() {
            (*control).handler.unwrap_unchecked()(dialog, control, param);
            dialog_evaluate_control_conditions(dialog);
        }
    }
    return 0 as LRESULT;
}

unsafe extern "C" fn dialog_onnotify(dialog: *mut msi_dialog, param: LPARAM) -> LRESULT {
    let nmhdr: LPNMHDR = param as LPNMHDR;
    let control: *mut control = dialog_find_control_by_hwnd(dialog, (*nmhdr).hwndFrom);

    TRACE!("%p %p\n", dialog, (*nmhdr).hwndFrom);

    if !control.is_null() && (*control).handler.is_some() {
        (*control).handler.unwrap_unchecked()(dialog, control, param as WPARAM);
    }

    return 0;
}

unsafe extern "C" fn dialog_setfocus(mut dialog: *mut msi_dialog) {
    let mut hwnd: HWND = (*dialog).hWndFocus;

    hwnd = GetNextDlgTabItem((*dialog).hwnd, hwnd, (TRUE) as BOOL);
    hwnd = GetNextDlgTabItem((*dialog).hwnd, hwnd, (FALSE) as BOOL);
    SetFocus(hwnd);
    (*dialog).hWndFocus = hwnd;
}

unsafe extern "system" fn MSIDialog_WndProc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut dialog: *mut msi_dialog = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as LPVOID as *mut msi_dialog;

    TRACE!("0x%04x\n", msg);

    match msg {
        WM_MOVE => {
            (*(*dialog).package).center_x = (LOWORD!(lParam as DWORD) as f64 + (*dialog).size.cx as f64 / 2.0) as f32;
            (*(*dialog).package).center_y = (HIWORD!(lParam as DWORD) as f64 + (*dialog).size.cy as f64 / 2.0) as f32;
        }

        WM_CREATE => {
            return dialog_oncreate(hwnd, lParam as LPCREATESTRUCTW);
        }

        WM_COMMAND => {
            return dialog_oncommand(dialog, wParam, lParam as HWND);
        }

        WM_CLOSE => {
            /* Simulate escape press */
            return dialog_oncommand(dialog, 2 as WPARAM, ::core::ptr::null_mut());
        }

        WM_ACTIVATE => {
            if LOWORD!(wParam as DWORD) as ::core::ffi::c_int == (WA_INACTIVE as i32) {
                (*dialog).hWndFocus = GetFocus();
            } else {
                dialog_setfocus(dialog);
            }
            return 0 as LRESULT;
        }

        WM_SETFOCUS => {
            dialog_setfocus(dialog);
            return 0 as LRESULT;
        }

        /* bounce back to our subclassed static control */
        WM_CTLCOLORSTATIC => {
            return SendMessageW(lParam as HWND, WM_CTLCOLORSTATIC as UINT, wParam, lParam);
        }

        WM_DESTROY => {
            (*dialog).hwnd = ::core::ptr::null_mut();
            return 0 as LRESULT;
        }
        WM_NOTIFY => {
            return dialog_onnotify(dialog, lParam);
        }
        _ => {}
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn process_pending_messages(hdlg: HWND) {
    let mut msg: MSG = core::mem::zeroed();
    while PeekMessageW(core::ptr::addr_of_mut!(msg), core::ptr::null_mut(), 0, 0, PM_REMOVE) != 0
    {
        if !hdlg.is_null() && IsDialogMessageW(hdlg, core::ptr::addr_of_mut!(msg)) != 0 {
            continue;
        }
        TranslateMessage(core::ptr::addr_of_mut!(msg));
        DispatchMessageW(core::ptr::addr_of_mut!(msg));
    }
}

unsafe extern "C" fn dialog_run_message_loop(dialog: *mut msi_dialog) -> UINT {
    let mut style: DWORD;
    let mut hwnd: HWND;
    let mut parent: HWND;

    if uiThreadId != GetCurrentThreadId() {
        return SendMessageW(
            hMsiHiddenWindow,
            WM_MSI_DIALOG_CREATE,
            0,
            dialog as LPARAM,
        ) as UINT;
    }

    /* create the dialog window, don't show it yet */
    style = (WS_OVERLAPPED | WS_SYSMENU) as DWORD;
    if ((*dialog).attributes & msidbDialogAttributesVisible as DWORD) != 0 {
        style |= WS_VISIBLE as DWORD;
    }

    if (*dialog).parent.is_null() && ((*dialog).attributes & msidbDialogAttributesMinimize as DWORD) != 0 {
        style |= WS_MINIMIZEBOX as DWORD;
    }

    parent = if !(*dialog).parent.is_null() {
        (*(*dialog).parent).hwnd
    } else {
        core::ptr::null_mut()
    };

    hwnd = CreateWindowW!(
        RUSTCONV_WSTR_E2FC0BC0717C.as_ptr(),
        core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR as LPCWSTR,
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        parent,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        dialog as LPVOID,
    );
    if hwnd.is_null() {
        ERR!(
            "Failed to create dialog %s\n",
            debugstr_w(core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR)
        );
        return ERROR_FUNCTION_FAILED;
    }

    ShowWindow(hwnd, (SW_SHOW as i32));
    /* UpdateWindow( hwnd ); - and causes the transparent static controls not to paint */

    if ((*dialog).attributes & msidbDialogAttributesModal as DWORD) != 0 {
        while (*dialog).finished == 0 {
            MsgWaitForMultipleObjects(
                0,
                core::ptr::null_mut(),
                0,
                INFINITE,
                QS_ALLINPUT,
            );
            process_pending_messages((*dialog).hwnd);
        }
    } else {
        return ERROR_IO_PENDING;
    }

    return ERROR_SUCCESS;
}

unsafe extern "system" fn MSIHiddenWindowProc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut dialog: *mut msi_dialog = lParam as *mut msi_dialog;

    match msg {
        WM_MSI_DIALOG_CREATE => {
            return dialog_run_message_loop(dialog) as LRESULT;
        }
        WM_MSI_DIALOG_DESTROY => {
            msi_dialog_destroy(dialog);
            return 0 as LRESULT;
        }
        _ => {}
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn dialog_register_class() -> BOOL {
    let mut cls: WNDCLASSW = core::mem::zeroed();

    ZeroMemory!(
        core::ptr::addr_of_mut!(cls) as *mut core::ffi::c_void,
        core::mem::size_of::<WNDCLASSW>(),
    );
    cls.lpfnWndProc =
        Some(MSIDialog_WndProc);
    cls.hInstance = core::ptr::null_mut::<HINSTANCE__>();
    cls.hIcon = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPWSTR as LPCWSTR,
    ) as HICON;
    cls.hCursor = LoadCursorW(
        core::ptr::null_mut(),
        IDC_ARROW as LPWSTR as LPCWSTR,
    ) as HICON;
    cls.hbrBackground = (COLOR_3DFACE + 1) as usize as HBRUSH;
    cls.lpszMenuName = core::ptr::null::<WCHAR>();
    cls.lpszClassName = RUSTCONV_WSTR_E2FC0BC0717C.as_ptr();

    if !(RegisterClassW(core::ptr::addr_of_mut!(cls)) != 0) {
        return (FALSE) as BOOL;
    }

    cls.lpfnWndProc =
        Some(MSIHiddenWindowProc);
    cls.lpszClassName = RUSTCONV_WSTR_CFE0793F3EC8.as_ptr();

    if !(RegisterClassW(core::ptr::addr_of_mut!(cls)) != 0) {
        return (FALSE) as BOOL;
    }

    uiThreadId = GetCurrentThreadId();

    hMsiHiddenWindow = CreateWindowW!(
        RUSTCONV_WSTR_CFE0793F3EC8.as_ptr(),
        core::ptr::null(),
        WS_OVERLAPPED,
        0,
        0,
        100,
        100,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if hMsiHiddenWindow.is_null() {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn dialog_create(
    mut package: *mut MSIPACKAGE,
    mut name: *const WCHAR,
    mut parent: *mut msi_dialog,
    mut event_handler: Option<unsafe extern "C" fn(*mut msi_dialog, *const WCHAR, *const WCHAR) -> UINT>,
) -> *mut msi_dialog {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut dialog: *mut msi_dialog = core::ptr::null_mut();

    if hMsiHiddenWindow.is_null() {
        dialog_register_class();
    }

    /* allocate the structure for the dialog to use */
    dialog = calloc(
        (1 as usize) as _,
        (core::mem::offset_of!(msi_dialog, name)
            + (wcslen(name) as usize + 1 as usize)
                * core::mem::size_of::<WCHAR>()) as _,
    ) as *mut msi_dialog;
    if dialog.is_null() {
        return core::ptr::null_mut();
    }
    lstrcpyW(core::ptr::addr_of_mut!((*dialog).name) as LPWSTR, name as LPCWSTR);
    (*dialog).parent = parent;
    (*dialog).package = package;
    (*dialog).event_handler = event_handler;
    (*dialog).finished = 0 as BOOL;
    list_init(core::ptr::addr_of_mut!((*dialog).controls));
    list_init(core::ptr::addr_of_mut!((*dialog).fonts));

    /* verify that the dialog exists */
    rec = get_dialog_record(dialog);
    if rec.is_null() {
        free((dialog).cast());
        return core::ptr::null_mut();
    }
    (*dialog).attributes = MSI_RecordGetInteger(rec, 6 as UINT) as DWORD;
    (*dialog).control_default = wcsdup(
        MSI_RecordGetString(rec, 9 as UINT) as *const WCHAR,
    ) as LPWSTR;
    (*dialog).control_cancel = wcsdup(
        MSI_RecordGetString(rec, 10 as UINT) as *const WCHAR,
    ) as LPWSTR;
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));

    rec = MSI_CreateRecord(2 as UINT);
    if rec.is_null() {
        msi_dialog_destroy(dialog);
        return core::ptr::null_mut();
    }
    MSI_RecordSetStringW(rec, 1 as UINT, name as LPCWSTR);
    MSI_RecordSetStringW(rec, 2 as UINT, RUSTCONV_WSTR_0EEE64F79429.as_ptr() as LPCWSTR);
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONSTART, rec);
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));

    return dialog;
}

unsafe extern "C" fn dialog_end_dialog(dialog: *mut msi_dialog) {
    (*dialog).finished = 1;
    PostMessageW((*dialog).hwnd, WM_NULL, 0, 0);
}
#[no_mangle]
pub unsafe extern "C" fn msi_dialog_check_messages(mut handle: HANDLE) {
    let mut r: DWORD = 0;

    /* in threads other than the UI thread, block */
    if uiThreadId != GetCurrentThreadId() {
        if handle.is_null() {
            return;
        }
        while MsgWaitForMultipleObjectsEx(
            1 as DWORD,
            &raw mut handle,
            INFINITE as DWORD,
            QS_ALLINPUT as DWORD,
            0 as DWORD,
        ) == (WAIT_OBJECT_0 + 1) as DWORD
        {
            let mut msg: MSG = core::mem::zeroed();
            while PeekMessageW(
                &raw mut msg,
                core::ptr::null_mut::<HWND__>(),
                0 as UINT,
                0 as UINT,
                PM_REMOVE as UINT,
            ) != 0
            {
                TranslateMessage(&raw mut msg);
                DispatchMessageW(&raw mut msg);
            }
        }
        return;
    }

    /* there are two choices for the UI thread */
    while 1 != 0 {
        process_pending_messages(core::ptr::null_mut::<HWND__>());

        if handle.is_null() {
            break;
        }

        /*
         * block here until somebody creates a new dialog or
         * the handle we're waiting on becomes ready
         */
        r = MsgWaitForMultipleObjects(
            1 as DWORD,
            &raw mut handle,
            0 as BOOL,
            INFINITE as DWORD,
            QS_ALLINPUT as DWORD,
        );
        if r == WAIT_OBJECT_0 as DWORD {
            break;
        }
    }
}

unsafe extern "C" fn dialog_do_preview(dialog: *mut msi_dialog) {
    (*dialog).attributes |= msidbDialogAttributesVisible as DWORD;
    (*dialog).attributes &= !(msidbDialogAttributesModal as DWORD);
    dialog_run_message_loop(dialog);
}

unsafe extern "C" fn free_subscriber(sub: *mut subscriber) {
    free((*sub).event as *mut core::ffi::c_void);
    free((*sub).control as *mut core::ffi::c_void);
    free((*sub).attribute as *mut core::ffi::c_void);
    free(sub as *mut core::ffi::c_void);
}

unsafe extern "C" fn event_cleanup_subscriptions(
    mut package: *mut MSIPACKAGE,
    mut dialog: *const WCHAR,
) {
    let mut item: *mut list = ::core::ptr::null_mut::<list>();
    let mut next: *mut list = ::core::ptr::null_mut::<list>();
    item = (*package).subscriptions.next;
    next = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).subscriptions) {
        let mut sub: *mut subscriber = (item as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(subscriber, entry) as isize),
        ) as *mut subscriber;
        if !(wcscmp(
            core::ptr::addr_of_mut!((*(*sub).dialog).name) as *mut WCHAR,
            dialog as *const WCHAR,
        ) != 0)
        {
            list_remove(core::ptr::addr_of_mut!((*sub).entry));
            free_subscriber(sub);
        }
        item = next;
        next = (*item).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn msi_dialog_destroy(dialog: *mut msi_dialog) {
    let mut font: *mut font = core::ptr::null_mut::<font>();
    let mut next: *mut font = core::ptr::null_mut::<font>();
    if uiThreadId != GetCurrentThreadId() {
        SendMessageW(
            hMsiHiddenWindow,
            WM_MSI_DIALOG_DESTROY as UINT,
            0 as WPARAM,
            dialog as LPARAM,
        );
        return;
    }
    if !(*dialog).hwnd.is_null() {
        ShowWindow((*dialog).hwnd, (SW_HIDE as i32));
        DestroyWindow((*dialog).hwnd);
    }

    /* unsubscribe events */
    event_cleanup_subscriptions((*dialog).package, &raw mut (*dialog).name as *mut WCHAR);

    /* destroy the list of controls */
    while list_empty(&raw mut (*dialog).controls) == 0 {
        let mut t: *mut control = core::ptr::null_mut::<control>();

        t = (list_head(&raw mut (*dialog).controls) as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(control, entry) as core::ffi::c_ulonglong
                as isize),
        ) as *mut control;
        destroy_control(t);
    }

    /* destroy the list of fonts */
    font = ((*dialog).fonts.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(font, entry) as core::ffi::c_ulonglong as isize),
    ) as *mut font;
    next = ((*font).entry.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(font, entry) as core::ffi::c_ulonglong as isize),
    ) as *mut font;
    while &raw mut (*font).entry != &raw mut (*dialog).fonts {
        list_remove(&raw mut (*font).entry);
        DeleteObject((*font).hfont as HGDIOBJ);
        free(font as *mut core::ffi::c_void);
        font = next;
        next = ((*font).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(font, entry) as core::ffi::c_ulonglong as isize),
        ) as *mut font;
    }
    free((*dialog).default_font as *mut core::ffi::c_void);

    free((*dialog).control_default as *mut core::ffi::c_void);
    free((*dialog).control_cancel as *mut core::ffi::c_void);
    (*dialog).package = core::ptr::null_mut::<MSIPACKAGE>();
    free(dialog as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn msi_dialog_unregister_class() {
    DestroyWindow(hMsiHiddenWindow);
    hMsiHiddenWindow = core::ptr::null_mut();
    UnregisterClassW(RUSTCONV_WSTR_E2FC0BC0717C.as_ptr(), core::ptr::null_mut());
    UnregisterClassW(RUSTCONV_WSTR_CFE0793F3EC8.as_ptr(), core::ptr::null_mut());
    uiThreadId = 0;
}
#[no_mangle]
pub unsafe extern "C" fn msi_event_cleanup_all_subscriptions(package: *mut MSIPACKAGE) {
    let mut item: *mut list = core::ptr::null_mut();
    let mut next: *mut list = core::ptr::null_mut();
    item = (*package).subscriptions.next;
    next = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).subscriptions) {
        let sub: *mut subscriber =
            (item as *mut u8).sub(core::mem::offset_of!(subscriber, entry)) as *mut subscriber;
        list_remove(core::ptr::addr_of_mut!((*sub).entry));
        free_subscriber(sub);
        item = next;
        next = (*item).next;
    }
}

unsafe extern "C" fn MSI_ClosePreview(arg: *mut MSIOBJECTHDR) {
    let preview: *mut MSIPREVIEW = arg as *mut MSIPREVIEW;
    msiobj_release(core::ptr::addr_of_mut!((*(*preview).package).hdr));
}

unsafe extern "C" fn MSI_EnableUIPreview(db: *mut MSIDATABASE) -> *mut MSIPREVIEW {
    let mut preview: *mut MSIPREVIEW = core::ptr::null_mut();
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();

    package = MSI_CreatePackage(db);
    if !package.is_null() {
        preview = alloc_msiobject(
            MSIHANDLETYPE_PREVIEW as UINT,
            core::mem::size_of::<MSIPREVIEW>() as UINT,
            Some(MSI_ClosePreview as unsafe extern "C" fn(*mut MSIOBJECTHDR)),
        ) as *mut MSIPREVIEW;
        if !preview.is_null() {
            (*preview).package = package;
            msiobj_addref(core::ptr::addr_of_mut!((*package).hdr));
        }
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    }
    return preview;
}

#[no_mangle]
pub unsafe extern "system" fn MsiEnableUIPreview(hdb: MSIHANDLE, phPreview: *mut MSIHANDLE) -> UINT {
    let mut db: *mut MSIDATABASE;
    let mut preview: *mut MSIPREVIEW;
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;

    db = msihandle2msiinfo(hdb, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
    if db.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    preview = MSI_EnableUIPreview(db);
    if !preview.is_null() {
        *phPreview = alloc_msihandle(&raw mut (*preview).hdr);
        msiobj_release(&raw mut (*preview).hdr);
        r = ERROR_SUCCESS as UINT;
        if *phPreview == 0 {
            r = ERROR_NOT_ENOUGH_MEMORY as UINT;
        }
    }
    msiobj_release(&raw mut (*db).hdr);
    return r;
}

unsafe extern "C" fn preview_event_handler(
    dialog: *mut msi_dialog,
    event: *const WCHAR,
    argument: *const WCHAR,
) -> UINT {
    // MESSAGE("Preview dialog event '%s' (arg='%s')\n", debugstr_w(event), debugstr_w(argument));
    ERROR_SUCCESS
}

unsafe extern "C" fn MSI_PreviewDialogW(
    mut preview: *mut MSIPREVIEW,
    mut szDialogName: LPCWSTR,
) -> UINT {
    let mut dialog: *mut msi_dialog = core::ptr::null_mut::<msi_dialog>();
    let mut r: UINT = ERROR_SUCCESS as UINT;

    if !(*preview).dialog.is_null() {
        msi_dialog_destroy((*preview).dialog as *mut msi_dialog);
    }

    /* an empty name means we should just destroy the current preview dialog */
    if !szDialogName.is_null() {
        dialog = dialog_create(
            (*preview).package,
            szDialogName as *const WCHAR,
            core::ptr::null_mut::<msi_dialog>(),
            Some(
                preview_event_handler
                    as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR, *const WCHAR) -> UINT,
            ),
        );
        if !dialog.is_null() {
            dialog_do_preview(dialog);
        } else {
            r = ERROR_FUNCTION_FAILED as UINT;
        }
    }

    (*preview).dialog = dialog as *mut _;
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiPreviewDialogW(hPreview: MSIHANDLE, szDialogName: LPCWSTR) -> UINT {
    let mut preview: *mut MSIPREVIEW = core::ptr::null_mut();
    let mut r: UINT = 0;
    WINE_TRACE!("%lu %s\n", hPreview, debugstr_w(szDialogName as *const WCHAR));
    preview = msihandle2msiinfo(hPreview, MSIHANDLETYPE_PREVIEW) as *mut MSIPREVIEW;
    if preview.is_null() {
        return ERROR_INVALID_HANDLE;
    }
    r = MSI_PreviewDialogW(preview, szDialogName);
    msiobj_release(core::ptr::addr_of_mut!((*preview).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiPreviewDialogA(hPreview: MSIHANDLE, szDialogName: LPCSTR) -> UINT {
    let mut r: UINT;
    let mut strW: LPWSTR = core::ptr::null_mut();

    if !szDialogName.is_null() {
        strW = strdupAtoW(szDialogName);
        if strW.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }
    r = MsiPreviewDialogW(hPreview, strW as LPCWSTR);
    free(strW as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiPreviewBillboardW(
    hPreview: MSIHANDLE,
    szControlName: *const WCHAR,
    szBillboard: *const WCHAR,
) -> UINT {
    // FIXME( "%lu %s %s\n", hPreview, debugstr_w(szControlName), debugstr_w(szBillboard) );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiPreviewBillboardA(
    hPreview: MSIHANDLE,
    szControlName: *const i8,
    szBillboard: *const i8,
) -> UINT {
    // FIXME( "%lu %s %s\n", hPreview, debugstr_a(szControlName), debugstr_a(szBillboard) );
    ERROR_CALL_NOT_IMPLEMENTED
}

unsafe extern "C" fn event_do_dialog(
    mut package: *mut MSIPACKAGE,
    mut name: *const WCHAR,
    mut parent: *mut msi_dialog,
    mut destroy_modeless: BOOL,
) -> INT {
    let mut dialog: *mut msi_dialog = ::core::ptr::null_mut::<msi_dialog>();
    let mut r: UINT = 0;
    let mut retval: INT = 0;
    dialog = dialog_create(
        package,
        name,
        parent,
        Some(
            dialog_event_handler
                as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR, *const WCHAR) -> UINT,
        ),
    );
    if !dialog.is_null() {
        if destroy_modeless != 0 && !(*package).dialog.is_null() {
            msi_dialog_destroy((*package).dialog as *mut msi_dialog);
            (*package).dialog = ::core::ptr::null_mut();
        }
        r = dialog_run_message_loop(dialog);
        if r == ERROR_SUCCESS {
            retval = (*dialog).retval;
            msi_dialog_destroy(dialog);
            return retval;
        } else {
            (*package).dialog = dialog as *mut _;
            return (IDOK) as INT;
        }
    } else {
        return 0;
    }
}

unsafe extern "C" fn event_end_dialog(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    if wcscmp(argument, RUSTCONV_WSTR_21220EF2929F.as_ptr()) == 0 {
        (*dialog).retval = IDCANCEL as i32;
    } else if wcscmp(argument, RUSTCONV_WSTR_C008BE4EFB9E.as_ptr()) == 0 {
        (*dialog).retval = IDRETRY as i32;
    } else if wcscmp(argument, RUSTCONV_WSTR_ABDA7F72ED97.as_ptr()) == 0 {
        (*dialog).retval = IDOK as i32;
    } else if wcscmp(argument, RUSTCONV_WSTR_139C5744F525.as_ptr()) == 0 {
        (*dialog).retval = 0;
    } else {
        ERR!("Unknown argument string %s\n", debugstr_w(argument));
        (*dialog).retval = IDABORT as i32;
    }
    event_cleanup_subscriptions((*dialog).package, core::ptr::addr_of_mut!((*dialog).name) as *mut WCHAR);
    dialog_end_dialog(dialog);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn pending_event_end_dialog(
    dialog: *mut msi_dialog,
    argument: *const WCHAR,
) -> UINT {
    (*dialog).pending_event =
        Some(event_end_dialog as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT);
    free((*dialog).pending_argument as *mut core::ffi::c_void);
    (*dialog).pending_argument = wcsdup(argument as *const wchar_t) as LPWSTR;
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn event_new_dialog(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    (*(*dialog).package).next_dialog = wcsdup(argument as *const wchar_t) as LPWSTR;
    msi_event_cleanup_all_subscriptions((*dialog).package);
    dialog_end_dialog(dialog);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn pending_event_new_dialog(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    (*dialog).pending_event = Some(event_new_dialog as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT);
    free((*dialog).pending_argument as *mut ::core::ffi::c_void);
    (*dialog).pending_argument = wcsdup(argument as *const wchar_t) as LPWSTR;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn event_spawn_dialog(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    let mut r: INT;
    /* don't destroy a modeless dialogs that might be our parent */
    r = event_do_dialog((*dialog).package, argument, dialog, (FALSE) as BOOL);
    if r != 0 {
        (*dialog).retval = r;
        dialog_end_dialog(dialog);
    } else {
        dialog_update_all_controls(dialog);
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn pending_event_spawn_dialog(mut dialog: *mut msi_dialog, mut argument: *const WCHAR) -> UINT {
    (*dialog).pending_event =
        Some(event_spawn_dialog as unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT)
            as Option<unsafe extern "C" fn(*mut msi_dialog, *const WCHAR) -> UINT>;
    free((*dialog).pending_argument as *mut core::ffi::c_void);
    (*dialog).pending_argument = wcsdup(argument as *const WCHAR) as LPWSTR;
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn event_spawn_wait_dialog(
    dialog: *mut msi_dialog,
    argument: *const WCHAR,
) -> UINT {
    // FIXME("doing nothing\n");
    ERROR_SUCCESS
}

unsafe extern "C" fn event_do_action(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    ACTION_PerformAction((*dialog).package, argument);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn event_add_local(mut dialog: *mut msi_dialog, mut argument: *const WCHAR) -> UINT {
    let mut feature: *mut MSIFEATURE = ::core::ptr::null_mut::<MSIFEATURE>();
    feature = ((*(*dialog).package).features.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
    ) as *mut MSIFEATURE;
    while core::ptr::addr_of_mut!((*feature).entry)
        != core::ptr::addr_of_mut!((*(*dialog).package).features)
    {
        if wcscmp(argument, (*feature).Feature as *const WCHAR) == 0
            || wcscmp(argument, RUSTCONV_WSTR_7EF8D2448D12.as_ptr()) == 0
        {
            if (*feature).ActionRequest as ::core::ffi::c_int
                != INSTALLSTATE_LOCAL as ::core::ffi::c_int
            {
                msi_set_property(
                    (*(*dialog).package).db,
                    RUSTCONV_WSTR_177F5727926F.as_ptr(),
                    RUSTCONV_WSTR_60864AAE2645.as_ptr(),
                    -1,
                );
            }
            MSI_SetFeatureStateW(
                (*dialog).package,
                (*feature).Feature as LPCWSTR,
                INSTALLSTATE_LOCAL,
            );
        }
        feature = ((*feature).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
        ) as *mut MSIFEATURE;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn event_remove(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut();
    feature = ((*(*dialog).package).features.next as *mut u8)
        .sub(core::mem::offset_of!(MSIFEATURE, entry))
        as *mut MSIFEATURE;
    while core::ptr::addr_of_mut!((*feature).entry)
        != core::ptr::addr_of_mut!((*(*dialog).package).features)
    {
        if wcscmp(argument, (*feature).Feature as *const WCHAR) == 0
            || wcscmp(argument, RUSTCONV_WSTR_7EF8D2448D12.as_ptr()) == 0
        {
            if (*feature).ActionRequest != INSTALLSTATE_ABSENT {
                msi_set_property(
                    (*(*dialog).package).db,
                    RUSTCONV_WSTR_177F5727926F.as_ptr(),
                    RUSTCONV_WSTR_60864AAE2645.as_ptr(),
                    -1,
                );
            }
            MSI_SetFeatureStateW(
                (*dialog).package,
                (*feature).Feature as LPCWSTR,
                INSTALLSTATE_ABSENT,
            );
        }
        feature = ((*feature).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIFEATURE, entry))
            as *mut MSIFEATURE;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn event_add_source(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    let mut feature: *mut MSIFEATURE = ((*(*dialog).package).features.next as *mut ::core::ffi::c_char)
        .sub(core::mem::offset_of!(MSIFEATURE, entry))
        as *mut MSIFEATURE;
    while core::ptr::addr_of_mut!((*feature).entry) != core::ptr::addr_of_mut!((*(*dialog).package).features) {
        if wcscmp(argument, (*feature).Feature as *const WCHAR) == 0
            || wcscmp(argument, RUSTCONV_WSTR_7EF8D2448D12.as_ptr()) == 0
        {
            if (*feature).ActionRequest as ::core::ffi::c_int != INSTALLSTATE_SOURCE {
                msi_set_property(
                    (*(*dialog).package).db,
                    RUSTCONV_WSTR_177F5727926F.as_ptr(),
                    RUSTCONV_WSTR_60864AAE2645.as_ptr(),
                    -(1),
                );
            }
            MSI_SetFeatureStateW(
                (*dialog).package,
                (*feature).Feature as LPCWSTR,
                INSTALLSTATE_SOURCE,
            );
        }
        feature = ((*feature).entry.next as *mut ::core::ffi::c_char)
            .sub(core::mem::offset_of!(MSIFEATURE, entry))
            as *mut MSIFEATURE;
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_event_fire(mut package: *mut MSIPACKAGE, mut event: *const WCHAR, mut rec: *mut MSIRECORD) {
    let mut sub: *mut subscriber = ::core::ptr::null_mut::<subscriber>();
    WINE_TRACE!("firing event %s\n", debugstr_w(event));
    sub = ((*package).subscriptions.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(subscriber, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut subscriber;
    while &raw mut (*sub).entry != &raw mut (*package).subscriptions {
        if !(wcsicmp((*sub).event, event as *const wchar_t) != 0) {
            dialog_handle_event((*sub).dialog, (*sub).control, (*sub).attribute, rec);
        }
        sub = ((*sub).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(subscriber, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut subscriber;
    }
}

unsafe extern "C" fn event_set_target_path(
    mut dialog: *mut msi_dialog,
    mut argument: *const WCHAR,
) -> UINT {
    let mut path: *mut WCHAR = msi_dup_property((*(*dialog).package).db, argument);
    let mut rec: *mut MSIRECORD = MSI_CreateRecord(1);
    let mut r: UINT = ERROR_SUCCESS;

    MSI_RecordSetStringW(rec, 1, path);
    msi_event_fire((*dialog).package, RUSTCONV_WSTR_E894B8179A14.as_ptr() as *const WCHAR, rec);
    if !path.is_null() {
        r = MSI_SetTargetPathW((*dialog).package, argument, path);
        free((path).cast());
    }
    msiobj_release(&raw mut (*rec).hdr);
    return r;
}

unsafe extern "C" fn event_reset(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    dialog_reset(dialog);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_ShowDialog(package: *mut MSIPACKAGE, dialog: *const WCHAR) -> INT {
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut rc: INT;

    if TABLE_Exists((*package).db, RUSTCONV_WSTR_9BD8DA1B3E93.as_ptr()) == 0 {
        return 0;
    }

    row = MSI_CreateRecord(0);
    if row.is_null() {
        return -1;
    }
    MSI_RecordSetStringW(row, 0, dialog);
    rc = MSI_ProcessMessage(package, INSTALLMESSAGE_SHOWDIALOG, row);
    msiobj_release(core::ptr::addr_of_mut!((*row).hdr));

    if rc == -2 {
        rc = 0;
    }

    if rc == 0 {
        let row: *mut MSIRECORD = MSI_CreateRecord(2);
        if row.is_null() {
            return -1;
        }
        MSI_RecordSetInteger(row, 1, 2726);
        MSI_RecordSetStringW(row, 2, dialog);
        MSI_ProcessMessage(package, INSTALLMESSAGE_INFO, row);

        msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    }
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_DialogBox(mut package: *mut MSIPACKAGE, mut dialog: LPCWSTR) -> INT {
    let mut r: INT;
    if !(*package).next_dialog.is_null() {
        ERR!("Already got next dialog... ignoring it\n");
    }
    (*package).next_dialog = core::ptr::null_mut();

    /* Dialogs are chained through NewDialog, which sets the next_dialog member.
     * We fall out of the loop if we reach a modeless dialog, which immediately
     * returns IDOK, or an EndDialog event, which returns the value corresponding
     * to its argument.
     */
    r = event_do_dialog(package, dialog, core::ptr::null_mut(), (TRUE) as BOOL);
    while !(*package).next_dialog.is_null() {
        let mut name: *mut WCHAR = (*package).next_dialog;

        (*package).next_dialog = core::ptr::null_mut();
        r = event_do_dialog(package, name, core::ptr::null_mut(), (TRUE) as BOOL);
        free(name as *mut core::ffi::c_void);
    }
    return r;
}

unsafe extern "C" fn event_set_install_level(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    let mut level: i32 = wcstol(argument, core::ptr::null_mut(), 10) as i32;

    return MSI_SetInstallLevel((*dialog).package, level);
}

unsafe extern "C" fn event_directory_list_up(
    mut dialog: *mut msi_dialog,
    mut argument: *const WCHAR,
) -> UINT {
    return dialog_directorylist_up(dialog);
}

unsafe extern "C" fn event_directory_list_new(
    dialog: *mut msi_dialog,
    argument: *const WCHAR,
) -> UINT {
    return dialog_directorylist_new(dialog);
}

unsafe extern "C" fn event_reinstall_mode(
    mut dialog: *mut msi_dialog,
    mut argument: *const WCHAR,
) -> UINT {
    return msi_set_property(
        (*(*dialog).package).db,
        RUSTCONV_WSTR_FBFFABFC450B.as_ptr(),
        argument,
        -1,
    );
}

unsafe extern "C" fn event_reinstall(dialog: *mut msi_dialog, argument: *const WCHAR) -> UINT {
    return msi_set_property((*(*dialog).package).db, RUSTCONV_WSTR_685C00D6190E.as_ptr() as *const WCHAR, argument, -1);
}

unsafe extern "C" fn event_validate_product_id(
    dialog: *mut msi_dialog,
    argument: *const WCHAR,
) -> UINT {
    let _ = argument;
    return msi_validate_product_id((*dialog).package);
}

unsafe extern "C" fn dialog_event_handler(dialog: *mut msi_dialog, event: *const WCHAR, argument: *const WCHAR) -> UINT {
    let mut i: u32 = 0;
    if event.is_null() {
        return ERROR_SUCCESS as UINT;
    }
    i = 0 as u32;
    while !control_events[i as usize].event.is_null() {
        if wcscmp(control_events[i as usize].event, event) == 0 {
            return (control_events[i as usize].handler.unwrap_unchecked())(dialog, argument);
        }
        i = i.wrapping_add(1);
    }
    return ERROR_SUCCESS as UINT;
}
