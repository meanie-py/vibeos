use crate::dwrite::direction::bidi_direction_table;
use crate::dwrite::linebreak::wine_linebreak_table;
use crate::dwrite::scripts::wine_scripts_table;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_FCB7E8834765: [u16; 3] = [0x0061u16, 0x0072, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_026161F6E27A: [u16; 20] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004D, 0x006F, 0x006E, 0x0067, 0x006F, 0x006C, 0x0069, 0x0061, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_068A45636EEB: [u16; 21] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0044, 0x0065, 0x0076, 0x0061, 0x006E, 0x0061, 0x0067, 0x0061, 0x0072, 0x0069,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_08B1EF2969D7: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0065, 0x0072, 0x0069, 0x0066,
    0x0020, 0x0054, 0x0069, 0x0062, 0x0065, 0x0074, 0x0061, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0B06855B24CE: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0042, 0x0075, 0x0067, 0x0069, 0x006E, 0x0065, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0B4148DA998C: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004F, 0x0067, 0x0068, 0x0061, 0x006D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0F5BFD0F129B: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0047, 0x0065, 0x006F, 0x0072, 0x0067, 0x0069, 0x0061, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0FF4A0763972: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004D, 0x0061, 0x006E, 0x0064, 0x0061, 0x0069, 0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_13343E9E0030: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0050, 0x0068, 0x0061, 0x0067, 0x0073, 0x0050, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_13F1A464FD16: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1A86A98D5BB1: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0069, 0x006E, 0x0068, 0x0061, 0x006C, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1FF9DA65057D: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0061, 0x0069, 0x0020, 0x0054, 0x0068, 0x0061, 0x006D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_264EFDA4C25C: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0043, 0x006F, 0x0070, 0x0074, 0x0069, 0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_29932DD5A622: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0043, 0x004A, 0x004B, 0x0020, 0x0054, 0x0043, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2EE1DE238FC4: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0069, 0x0066, 0x0069, 0x006E, 0x0061, 0x0067, 0x0068, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3071FF857D92: [u16; 20] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0075, 0x006E, 0x0064, 0x0061, 0x006E, 0x0065, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3771BE532278: [u16; 3] = [0x006Bu16, 0x006F, 0x0000];
pub static RUSTCONV_C2R_WSTR_3FD82B51FBB5: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0042, 0x0075, 0x0068, 0x0069, 0x0064, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_431F923EF9F9: [u16; 14] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0056, 0x0061, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_44B12E479208: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0042, 0x0061, 0x006D, 0x0075, 0x006D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_48A023455972: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004C, 0x0065, 0x0070, 0x0063, 0x0068, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_48B6E420D42C: [u16; 8] = [0x007Au16, 0x0068, 0x002D, 0x0048, 0x0061, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_515A7076F60C: [u16; 23] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x006C, 0x006F, 0x0074, 0x0069, 0x0020, 0x004E, 0x0061, 0x0067,
    0x0072, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_525AE6532374: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0043, 0x004A, 0x004B, 0x0020, 0x004B, 0x0052, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_54904D8EFE12: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0041, 0x0072, 0x0061, 0x0062, 0x0069, 0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5508944DA049: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0061, 0x006D, 0x0069, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5957E8D2CBD7: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0052, 0x0065, 0x006A, 0x0061, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5C6DFA6CA4DA: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x0072, 0x0069, 0x0061, 0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5D62D3E4043B: [u16; 15] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004C, 0x0069, 0x0073, 0x0075, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_64242C0ACF48: [u16; 15] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0043, 0x0068, 0x0061, 0x006D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_65F3CBF437A3: [u16; 40] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0073, 0x0032, 0x002C, 0x0020,
    0x004E, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0073, 0x0020, 0x0032, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_68264181FEF1: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004F, 0x0072, 0x0069, 0x0079, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_69BE2E3F4A5C: [u16; 7] = [0x0054u16, 0x0061, 0x0068, 0x006F, 0x006D, 0x0061, 0x0000];
pub static RUSTCONV_C2R_WSTR_6FAD8A542558: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0052, 0x0075, 0x006E, 0x0069, 0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_731658C542DC: [u16; 59] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0073, 0x0032, 0x002C, 0x0020,
    0x004E, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0073, 0x0020, 0x0032, 0x002C,
    0x0020, 0x004E, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073,
    0x0020, 0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_77FA568D3317: [u16; 14] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004E, 0x004B, 0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7F3F40883534: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0061, 0x0067, 0x0061, 0x006C, 0x006F, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_813EBE92F858: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0061, 0x0067, 0x0062, 0x0061, 0x006E, 0x0077, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_81F893F9B7C4: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0061, 0x0069, 0x0020, 0x004C, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_82F2743CFC8F: [u16; 13] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0059, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_835F9C4D764B: [u16; 20] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0061, 0x006D, 0x0061, 0x0072, 0x0069, 0x0074, 0x0061, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_84F9912A05ED: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0047, 0x0075, 0x006A, 0x0061, 0x0072, 0x0061, 0x0074, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_91084001E70D: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004C, 0x0069, 0x006D, 0x0062, 0x0075, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_91B066E92C71: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0041, 0x0072, 0x006D, 0x0065, 0x006E, 0x0069, 0x0061, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_92265BF4CDA1: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0048, 0x0061, 0x006E, 0x0075, 0x006E, 0x006F, 0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_947FC4D74D15: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0068, 0x0061, 0x0061, 0x006E, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_97C56C107D78: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004B, 0x0061, 0x006E, 0x006E, 0x0061, 0x0064, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9B1D119C4023: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0048, 0x0065, 0x0062, 0x0072, 0x0065, 0x0077, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A48189213953: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004D, 0x0079, 0x0061, 0x006E, 0x006D, 0x0061, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A5B2A619C7CD: [u16; 18] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0042, 0x0065, 0x006E, 0x0067, 0x0061, 0x006C, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A6067CCEA896: [u16; 14] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004C, 0x0061, 0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A73C7FF20644: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004F, 0x006C, 0x0020, 0x0043, 0x0068, 0x0069, 0x006B, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_AF7E4153743D: [u16; 20] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004D, 0x0061, 0x006C, 0x0061, 0x0079, 0x0061, 0x006C, 0x0061, 0x006D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B54C593F7A29: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0043, 0x004A, 0x004B, 0x0020, 0x0053, 0x0043, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B8DF19CF6704: [u16; 8] = [0x007Au16, 0x0068, 0x002D, 0x0048, 0x0061, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_BAE102C1B654: [u16; 21] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0053, 0x0061, 0x0075, 0x0072, 0x0061, 0x0073, 0x0068, 0x0074, 0x0072, 0x0061,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_BBDB821420D1: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0065, 0x006C, 0x0075, 0x0067, 0x0075, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_BD10CF5049A2: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0047, 0x0075, 0x0072, 0x006D, 0x0075, 0x006B, 0x0068, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_BE0CC9C37971: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0042, 0x0061, 0x006C, 0x0069, 0x006E, 0x0065, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C21588F4A349: [u16; 22] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004E, 0x0065, 0x0077, 0x0020, 0x0054, 0x0061, 0x0069, 0x0020, 0x004C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_CFA191899AF2: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004A, 0x0061, 0x0076, 0x0061, 0x006E, 0x0065, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_DA397BB75C50: [u16; 17] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0043, 0x004A, 0x004B, 0x0020, 0x004A, 0x0050, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_DAF60F5FEBE6: [u16; 10] = [0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_E34989C38770: [u16; 16] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0042, 0x0061, 0x0074, 0x0061, 0x006B, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E57AC66A057D: [u16; 15] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x0054, 0x0068, 0x0061, 0x0069, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EACD749A9D40: [u16; 3] = [0x006Au16, 0x0061, 0x0000];
pub static RUSTCONV_C2R_WSTR_F6CE3AD4CF66: [u16; 19] = [
    0x004Eu16, 0x006F, 0x0074, 0x006F, 0x0020, 0x0053, 0x0061, 0x006E, 0x0073, 0x0020,
    0x004B, 0x0061, 0x0079, 0x0061, 0x0068, 0x0020, 0x004C, 0x0069, 0x0000,
];

static mut dwritescripts_properties: [dwritescript_properties; 171] = [
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7a7a7a5a as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 999 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x00, 0x00, 0x00, 0x00]),
                },
            scripttags: [0; 3],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7979795a as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 998 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [0; 3],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x686e695a as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 994 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x01, 0x00, 0x00, 0x00]),
                },
            scripttags: [0; 3],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x62617241 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 160 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x640 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6e6d7241 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 230 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('n' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x74737641 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 134 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('v' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x696c6142 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 360 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x756d6142 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 435 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6b746142 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 365 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('k' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6542 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 325 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f706f42 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 285 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x68617242 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 300 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69617242 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 570 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69677542 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 367 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x64687542 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 372 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x736e6143 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 440 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('s' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69726143 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 201 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d616843 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 358 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72656843 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 445 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x74706f43 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 204 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x78757358 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 20 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('x' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'x' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x74727043 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 403 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6c727943 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 220 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('l' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x74727344 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 250 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'd' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61766544 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 315 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('v' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'd' as i32 as UINT8 as UINT32,
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('v' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'd' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x70796745 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 50 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('p' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'e' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69687445 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 430 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'e' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726f6547 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 240 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x67616c47 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 225 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x68746f47 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 206 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6b657247 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 200 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('k' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726a7547 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 320 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('j' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('j' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x75727547 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 310 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x696e6148 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 500 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6148 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 286 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0f, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f6e6148 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 371 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72626548 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 125 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('b' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61726948 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 410 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x696d7241 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 124 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x696c6850 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 131 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69747250 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 130 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6176614a as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 361 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('v' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'j' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6968744b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 317 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61646e4b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 345 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x616e614b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 411 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x696c614b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 357 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7261684b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 305 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726d684b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 355 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x15, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f6f614c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 356 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x15, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                (' ' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6e74614c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 215 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('n' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6370654c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 335 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('c' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x626d694c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 336 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x626e694c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 401 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7573694c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 399 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6963794c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 202 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('c' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6964794c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 116 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d796c4d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 347 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x646e614d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 140 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x640 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6965744d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 337 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6f4d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 145 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726d794d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 350 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x756c6154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 354 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f6f6b4e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 165 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                (' ' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d61674f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 212 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x1680 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x22, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6b636c4f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 261 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('k' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('c' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6c617449 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 210 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('l' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'i' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f657058 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 30 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0e, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'x' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x62726153 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 105 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x686b724f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 175 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6179724f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 327 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x616d734f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 260 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x67616850 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 331 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x786e6850 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 115 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('x' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6a52 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 363 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('j' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'r' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726e7552 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 211 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'r' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726d6153 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 123 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72756153 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 344 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x77616853 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 281 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('w' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x686e6953 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 348 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x646e7553 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 362 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f6c7953 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 316 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x63727953 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 135 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x640 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('c' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676c6754 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 370 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x62676154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 373 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x656c6154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 353 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('e' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x616e614c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 351 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x74766154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 359 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x15, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('v' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6c6d6154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 346 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                ('l' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x756c6554 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 340 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('2' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61616854 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 170 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69616854 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 352 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x15, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x74626954 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 330 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('b' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6654 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 120 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('f' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72616755 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 40 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'u' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69696156 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 470 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                (' ' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'v' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69696959 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 460 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                (' ' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | (' ' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'y' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d6b6143 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 349 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6372654d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 101 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('c' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f72654d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 100 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0e, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x64726c50 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 282 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x64726853 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 319 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61726f53 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 398 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x726b6154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 321 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x73736142 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 259 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('s' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x62686741 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 239 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6c707544 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 755 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('l' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'd' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61626c45 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 226 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('b' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'e' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6e617247 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 343 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('n' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6a6f684b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 322 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('j' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x646e6953 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 318 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x616e694c as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 400 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'l' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6a68614d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 314 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('j' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x696e614d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 139 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x640 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x646e654d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 438 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x69646f4d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 324 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f6f724d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 199 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7461624e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 159 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('b' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6272614e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 106 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d726550 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 227 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6d48 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 450 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d6c6150 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 126 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x63756150 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 263 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('c' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x706c6850 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 132 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x640 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('p' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'p' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x64646953 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 302 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0d, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x68726954 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 326 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61726157 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 262 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'w' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d6c6441 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 166 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d6f6841 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 338 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'a' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x77756c48 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 80 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('w' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x736b6842 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 334 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('s' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'b' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72746148 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 127 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6372614d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 332 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('c' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x746c754d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 323 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('t' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6177654e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 333 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('w' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e7548 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 176 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6567734f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 219 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('e' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x776e6753 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 95 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('w' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6154 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 520 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d6e6f47 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 313 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7568734e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 499 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f796f53 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 329 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x626e615a as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 339 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('b' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'z' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72676f44 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 328 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'd' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x676e6f47 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 312 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x67686f52 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 167 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'r' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x616b614d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 366 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6664654d as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 265 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('f' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'm' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f676f53 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 142 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x64676f53 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 141 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x63, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d796c45 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 128 as UINT32,
                    clusterLookahead: 1 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x04, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('y' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('l' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'e' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x706e6d48 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 451 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x03, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('p' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'h' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x646e614e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 311 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x23, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('d' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f686357 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 283 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x03, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('c' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'w' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x73726843 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 109 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('s' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('h' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6b616944 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 342 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x03, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('k' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'd' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7374694b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 288 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0d, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('s' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x697a6559 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 192 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('z' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('e' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'y' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6e6d7043 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 402 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x0c, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('n' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('m' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('p' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'c' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6977614b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 368 as UINT32,
                    clusterLookahead: 15 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x05, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('w' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6d67614e as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 295 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('m' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'n' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x7267754f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 143 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x62, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('g' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61736e54 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 275 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('s' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f746f54 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 294 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x68746956 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 228 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('i' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'v' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x61726147 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 164 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('a' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x686b7547 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 397 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('h' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('k' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'g' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6961724b as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 396 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('i' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('r' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'k' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x6f616e4f as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 296 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('o' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('a' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 'o' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x756e7553 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 274 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('u' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('n' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 's' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x72646f54 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 229 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x06, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('r' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('d' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('o' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
        dwritescript_properties {
            props: DWRITE_SCRIPT_PROPERTIES {
                    isoScriptCode: 0x67747554 as ::core::ffi::c_int as UINT32,
                    isoScriptNumber: 341 as UINT32,
                    clusterLookahead: 8 as UINT32,
                    justificationCharacter: 0x20 as UINT32,
                    _bitfield_1: __BindgenBitfieldUnit::new([0x07, 0x00, 0x00, 0x00]),
                },
            scripttags: [
                ('g' as i32 as UINT8 as UINT32) << 24 as ::core::ffi::c_int
                    | ('t' as i32 as UINT8 as UINT32) << 16 as ::core::ffi::c_int
                    | ('u' as i32 as UINT8 as UINT32) << 8 as ::core::ffi::c_int
                    | 't' as i32 as UINT8 as UINT32,
                0,
                0,
            ],
        },
    ];

static mut system_fallback_config: [fallback_description; 88] = unsafe {
    [
        fallback_description {
            ranges: b"0000-007F, 0080-00FF, 0100-017F, 0180-024F, 0250-02AF, 02B0-02FF, 0300-036F\0"
                as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_69BE2E3F4A5C.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0400-052F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_69BE2E3F4A5C.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0530-058F, FB10-FB1C\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_91B066E92C71.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0590-05FF, FB1D-FB4F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_9B1D119C4023.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0600-06FF, 0750-077F, 08A0-08FF, FB50-FDCF, FDF0-FDFF, FE70-FEFE\0"
                as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_54904D8EFE12.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0700-074F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_5C6DFA6CA4DA.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0780-07BF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_947FC4D74D15.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"07C0-07FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_77FA568D3317.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0800-083F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_835F9C4D764B.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0840-085F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_0FF4A0763972.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0900-097F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_068A45636EEB.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0980-09FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_A5B2A619C7CD.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0A00-0A7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_BD10CF5049A2.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0A80-0AFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_84F9912A05ED.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0B00-0B7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_68264181FEF1.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0B80-0BFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_5508944DA049.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0C00-0C7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_BBDB821420D1.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0C80-0CFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_97C56C107D78.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0D00-0D7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_AF7E4153743D.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0D80-0DFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_1A86A98D5BB1.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0E00-0E7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_E57AC66A057D.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0E80-0EFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_A6067CCEA896.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"0F00-0FFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_08B1EF2969D7.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1000-109F, A9E0-A9FF, AA60-AA7F\0" as *const u8
                as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_A48189213953.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"10A0-10FF, 2D00-2D2F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_0F5BFD0F129B.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1100-11FF, 3130-318F, 3200-321F, 3260-327F, A960-A97F, AC00-D7FF, D7B0-D7FF\0"
                as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1680-169F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_0B4148DA998C.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"16A0-16FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_6FAD8A542558.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1700-171F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_7F3F40883534.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1720-173F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_92265BF4CDA1.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1740-175F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_3FD82B51FBB5.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1760-177F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_813EBE92F858.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1800-18AF, 202F, 11660-1167F\0" as *const u8
                as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_026161F6E27A.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1900-194F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_91084001E70D.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1950-197F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_81F893F9B7C4.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1980-19DF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_C21588F4A349.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1A00-1A1F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_0B06855B24CE.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1A20-1AAF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_1FF9DA65057D.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1B00-1B7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_BE0CC9C37971.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1B80-1BBF, 1CC0-1CCF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_3071FF857D92.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1BC0-1BFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_E34989C38770.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1C00-1C4F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_48A023455972.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1C50-1C7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_A73C7FF20644.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1D00-1D7F, 1D80-1DBF, 1E00-1EFF\0" as *const u8
                as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_DAF60F5FEBE6.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2190-21FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_13F1A464FD16.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2600-26FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_731658C542DC.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2700-27BF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_65F3CBF437A3.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2B00-2BFF, 1F800-1F8FF\0" as *const u8
                as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_65F3CBF437A3.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2C80-2CFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_264EFDA4C25C.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2D30-2D7F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_2EE1DE238FC4.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"2E80-2EFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"2E80-2EFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_48B6E420D42C.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"2E80-2EFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3000-30FF, 31F0-31FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3000-30FF, 31F0-31FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_48B6E420D42C.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3000-30FF, 31F0-31FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3000-30FF, 31F0-31FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_DA397BB75C50.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"3400-4DBF, 4E00-9FFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3400-4DBF, 4E00-9FFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_48B6E420D42C.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3400-4DBF, 4E00-9FFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"3400-4DBF, 4E00-9FFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_DA397BB75C50.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A000-A4CF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_82F2743CFC8F.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A4D0-A4FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_5D62D3E4043B.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A500-A63F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_431F923EF9F9.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A6A0-A6FF, 16800-16A38\0" as *const u8
                as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_44B12E479208.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A800-A82F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_515A7076F60C.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A840-A87F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_13343E9E0030.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A880-A8DF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_BAE102C1B654.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A900-A92F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_F6CE3AD4CF66.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A930-A95F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_5957E8D2CBD7.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"A980-A9DF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_CFA191899AF2.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"AA00-AA5F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_64242C0ACF48.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"F900-FAFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"F900-FAFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_48B6E420D42C.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"F900-FAFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"F900-FAFF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_DA397BB75C50.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"FE10-FE1F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FE10-FE1F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FE10-FE1F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"FE30-FE6F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FE30-FE6F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FE30-FE6F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_DA397BB75C50.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_EACD749A9D40.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FE30-FE6F\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"FF00-FFEF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_B54C593F7A29.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_B8DF19CF6704.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FF00-FFEF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_29932DD5A622.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_48B6E420D42C.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FF00-FFEF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_525AE6532374.as_ptr() as *const WCHAR,
            locale: RUSTCONV_C2R_WSTR_3771BE532278.as_ptr() as *const WCHAR,
        },
        fallback_description {
            ranges: b"FF00-FFEF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_DA397BB75C50.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
        fallback_description {
            ranges: b"1F800-1F8FF\0" as *const u8 as *const ::core::ffi::c_char,
            families: RUSTCONV_C2R_WSTR_65F3CBF437A3.as_ptr() as *const WCHAR,
            locale: ::core::ptr::null::<WCHAR>(),
        },
    ]
};

/// The C marks the system fallback with `data.count = ~0u` and tests `count == ~0u`. `count`
/// is a size_t and `~0u` a 32-bit unsigned, so on 64-bit both ends mean 0x0000_0000_FFFF_FFFF.
/// The translation stored that but compared with `!0`, inferred as usize::MAX, so the test never
/// held: the system fallback read its own empty `data` as ~4 billion mappings, and the first
/// MapCharacters (windowed Chrome's first UI string) dereferenced garbage family names. One
/// constant for both ends.
const SYSTEM_FALLBACK_COUNT: size_t = !0u32 as size_t;

static mut system_fallback: fallback_data = fallback_data {
        mappings: ::core::ptr::null_mut::<fallback_mapping>(),
        count: 0,
        locales: list {
            next: unsafe { &raw mut system_fallback.locales },
            prev: unsafe { &raw mut system_fallback.locales },
        },
    };

static mut textanalyzer: IDWriteTextAnalyzer2 = unsafe {
    IDWriteTextAnalyzer2 {
        lpVtbl: &raw const textanalyzervtbl,
    }
};

static mut init_system_fallback_once: INIT_ONCE = _RTL_RUN_ONCE {
    Ptr: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
};

pub const NATIVE_DIGITS_LEN: usize = 11;


#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwritescript_properties {
    pub props: DWRITE_SCRIPT_PROPERTIES,
    pub scripttags: [UINT32; 3],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fallback_description {
    pub ranges: *const i8,
    pub families: *const WCHAR,
    pub locale: *const WCHAR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct text_source_context {
    pub source: *mut IDWriteTextAnalysisSource,

    pub position: UINT32,
    pub length: UINT32,
    pub consumed: UINT32,

    pub chunk_length: UINT32,
    pub text: *const WCHAR,
    pub cursor: UINT32,
    pub status: HRESULT,
    pub end: BOOL,

    pub ch: UINT32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fallback_mapping {
    pub ranges: *mut DWRITE_UNICODE_RANGE,
    pub ranges_count: UINT32,
    pub families: *mut *mut WCHAR,
    pub families_count: UINT32,
    pub collection: *mut IDWriteFontCollection,
    pub scale: FLOAT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fallback_locale_ranges {
    pub data: *mut usize,
    pub count: usize,
    pub size: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fallback_locale {
    pub entry: list,
    pub name: [WCHAR; (LOCALE_NAME_MAX_LENGTH as _)],
    pub ranges: fallback_locale_ranges,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fallback_data {
    pub mappings: *mut fallback_mapping,
    pub count: usize,
    pub locales: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_fontfallback {
    pub IDWriteFontFallback1_iface: IDWriteFontFallback1,
    pub refcount: LONG,
    pub factory: *mut IDWriteFactory7,
    pub systemcollection: *mut IDWriteFontCollection,
    pub data: fallback_data,
    pub mappings_size: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_fontfallback_builder {
    pub IDWriteFontFallbackBuilder_iface: IDWriteFontFallbackBuilder,
    pub refcount: LONG,
    pub factory: *mut IDWriteFactory7,
    pub data: fallback_data,
    pub mappings_size: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwrite_numbersubstitution {
    pub IDWriteNumberSubstitution_iface: IDWriteNumberSubstitution,
    pub refcount: LONG,

    pub method: DWRITE_NUMBER_SUBSTITUTION_METHOD,
    pub locale: *mut WCHAR,
    pub ignore_user_override: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct break_index {
    pub index: u32,
    pub length: UINT8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct linebreaking_state {
    pub breakpoints: *mut DWRITE_LINE_BREAKPOINT,
    pub breaks: *mut break_index,
    pub count: UINT32,
}

pub const BreakConditionBefore: i32 = 0;
pub const BreakConditionAfter: i32 = 1;

pub const b_BK: i32 = 1;
pub const b_CR: i32 = 2;
pub const b_LF: i32 = 3;
pub const b_CM: i32 = 4;
pub const b_SG: i32 = 5;
pub const b_GL: i32 = 6;
pub const b_CB: i32 = 7;
pub const b_SP: i32 = 8;
pub const b_ZW: i32 = 9;
pub const b_NL: i32 = 10;
pub const b_WJ: i32 = 11;
pub const b_JL: i32 = 12;
pub const b_JV: i32 = 13;
pub const b_JT: i32 = 14;
pub const b_H2: i32 = 15;
pub const b_H3: i32 = 16;
pub const b_XX: i32 = 17;
pub const b_OP: i32 = 18;
pub const b_CL: i32 = 19;
pub const b_CP: i32 = 20;
pub const b_QU: i32 = 21;
pub const b_NS: i32 = 22;
pub const b_EX: i32 = 23;
pub const b_SY: i32 = 24;
pub const b_IS: i32 = 25;
pub const b_PR: i32 = 26;
pub const b_PO: i32 = 27;
pub const b_NU: i32 = 28;
pub const b_AL: i32 = 29;
pub const b_ID: i32 = 30;
pub const b_IN: i32 = 31;
pub const b_HY: i32 = 32;
pub const b_BB: i32 = 33;
pub const b_BA: i32 = 34;
pub const b_SA: i32 = 35;
pub const b_AI: i32 = 36;
pub const b_B2: i32 = 37;
pub const b_HL: i32 = 38;
pub const b_CJ: i32 = 39;
pub const b_RI: i32 = 40;
pub const b_EB: i32 = 41;
pub const b_EM: i32 = 42;
pub const b_ZWJ: i32 = 43;
pub const b_AK: i32 = 44;
pub const b_AP: i32 = 45;
pub const b_AS: i32 = 46;
pub const b_VF: i32 = 47;
pub const b_VI: i32 = 48;
pub const b_HH: i32 = 49;

const Script_Unknown: UINT16 = 0;
const Script_Inherited: UINT16 = 2;
#[no_mangle]
pub unsafe extern "C" fn debugstr_sa_script(script: UINT16) -> *const ::core::ffi::c_char {
    return if (script as i32) < Script_LastId as i32 {
        debugstr_fourcc(
            dwritescripts_properties[script as usize]
                .props
                .isoScriptCode,
        )
    } else {
        b"undefined\0".as_ptr() as *const core::ffi::c_char
    };
}

unsafe extern "C" fn text_source_get_char_length(context: *const text_source_context) -> UINT32 {
    return if (*context).ch > 0xffff { 2 } else { 1 };
}

unsafe extern "C" fn text_source_read_more(context: *mut text_source_context) {
    if (*context).chunk_length.wrapping_sub((*context).cursor) > 1 {
        return;
    }

    (*context).position = (*context).position.wrapping_add((*context).cursor);
    (*context).cursor = 0;
    (*context).status = IDWriteTextAnalysisSource_GetTextAtPosition(
        (*context).source,
        (*context).position,
        core::ptr::addr_of_mut!((*context).text),
        core::ptr::addr_of_mut!((*context).chunk_length),
    );
    if (*context).status < 0 {
        (*context).end = (TRUE as i32);
    }
}

unsafe extern "C" fn text_source_get_u32_char(context: *mut text_source_context) {
    let mut text: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut available: UINT32 = 0;

    /* Make sure to have full pair of surrogates */
    text_source_read_more(context);

    available = (*context).chunk_length.wrapping_sub((*context).cursor);
    text = (*context).text.add((*context).cursor as usize);

    if available > 1 && ((IS_HIGH_SURROGATE!(*text)) != 0) && ((IS_LOW_SURROGATE!(*text.add(1))) != 0)
    {
        (*context).cursor = (*context).cursor.wrapping_add(2);
        (*context).consumed = (*context).consumed.wrapping_add(2);
        (*context).ch = (0x10000
            + ((*text as i32 - 0xd800) << 10)
            + *text.add(1) as i32
            - 0xdc00) as UINT32;
        return;
    }

    (*context).cursor = (*context).cursor.wrapping_add(1);
    (*context).consumed = (*context).consumed.wrapping_add(1);
    (*context).ch = *text as UINT32;
}

unsafe extern "C" fn text_source_context_init(context: *mut text_source_context, source: *mut IDWriteTextAnalysisSource, position: UINT32, length: UINT32) -> HRESULT {
    memset(context as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<text_source_context>() as size_t);
    (*context).source = source;
    (*context).position = position;
    (*context).length = length;

    return IDWriteTextAnalysisSource_GetTextAtPosition(source, position, core::ptr::addr_of_mut!((*context).text), core::ptr::addr_of_mut!((*context).chunk_length));
}

unsafe extern "C" fn text_source_get_next_u32_char(context: *mut text_source_context) -> BOOL {
    if (*context).consumed == (*context).length {
        (*context).ch = 0;
        (*context).end = (TRUE as i32);
    } else if (*context).cursor < (*context).chunk_length {
        text_source_get_u32_char(context);
    } else {
        text_source_read_more(context);
        /* Normal end-of-text condition. */
        if (*context).text.is_null() || (*context).chunk_length == 0 {
            (*context).end = (TRUE as i32);
        } else {
            text_source_get_u32_char(context);
        }
    }

    return (*context).end;
}

unsafe extern "C" fn fallback_locale_list_destroy(locales: *mut list) {
    let mut cur: *mut fallback_locale = ((*locales).next as *mut u8)
        .sub(core::mem::offset_of!(fallback_locale, entry)) as *mut fallback_locale;
    let mut cur2: *mut fallback_locale = ((*cur).entry.next as *mut u8)
        .sub(core::mem::offset_of!(fallback_locale, entry)) as *mut fallback_locale;
    while &raw mut (*cur).entry != locales {
        list_remove(&raw mut (*cur).entry);
        free((*cur).ranges.data as *mut core::ffi::c_void);
        free(cur as *mut core::ffi::c_void);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut u8)
            .sub(core::mem::offset_of!(fallback_locale, entry)) as *mut fallback_locale;
    }
}

unsafe extern "C" fn fallback_locale_add_mapping(locale: *mut fallback_locale, index: size_t) -> HRESULT {
    let mut count: size_t = (*locale).ranges.count;

    /* Append to last range, or start a new one. */
    if count != 0
        && *(*locale).ranges.data.add(count.wrapping_sub(1) as usize)
            == index.wrapping_sub(1)
    {
        *(*locale).ranges.data.add(count.wrapping_sub(1) as usize) = index;
        return S_OK;
    }

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*locale).ranges.data) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*locale).ranges.size),
        count.wrapping_add(2),
        core::mem::size_of::<size_t>() as size_t,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    let fresh38 = &mut *(*locale).ranges.data.add(count.wrapping_add(1) as usize);
    *fresh38 = index;
    *(*locale).ranges.data.add(count as usize) = *fresh38;
    (*locale).ranges.count = (*locale).ranges.count.wrapping_add(2);

    return S_OK;
}

unsafe extern "C" fn font_fallback_get_locale(
    mut locales: *const list,
    mut locale_name: *const WCHAR,
    mut use_neutral: bool,
) -> *mut fallback_locale {
    let mut locale: *mut fallback_locale = core::ptr::null_mut();
    let mut neutral: *mut fallback_locale = core::ptr::null_mut();
    locale = ((*locales).next as *mut u8).offset(
        -(core::mem::offset_of!(fallback_locale, entry) as isize),
    ) as *mut fallback_locale;
    while &raw mut (*locale).entry != locales as *mut list {
        if wcsicmp(
            core::ptr::addr_of_mut!((*locale).name) as *mut WCHAR,
            locale_name as *const WCHAR,
        ) == 0
        {
            return locale;
        }
        if use_neutral && *(core::ptr::addr_of_mut!((*locale).name) as *mut WCHAR) == 0 {
            neutral = locale;
        }
        locale = ((*locale).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(fallback_locale, entry) as isize),
        ) as *mut fallback_locale;
    }
    return neutral;
}

unsafe extern "C" fn release_fallback_mapping(mut mapping: *mut fallback_mapping) {
    let mut i: u32 = 0;
    free((*mapping).ranges as *mut core::ffi::c_void);
    i = 0;
    while i < (*mapping).families_count {
        free(*(*mapping).families.add(i as usize) as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*mapping).families as *mut core::ffi::c_void);
    if !(*mapping).collection.is_null() {
        IDWriteFontCollection_Release((*mapping).collection);
    }
}

unsafe extern "C" fn release_fallback_data(data: *mut fallback_data) {
    let mut i: size_t = 0;
    while i < (*data).count {
        release_fallback_mapping((*data).mappings.add(i) as *mut fallback_mapping);
        i += 1;
    }
    free((*data).mappings as *mut ::core::ffi::c_void);
    fallback_locale_list_destroy(core::ptr::addr_of_mut!((*data).locales));
}

unsafe extern "C" fn fallback_mapping_contains_character(mapping: *const fallback_mapping, ch: UINT32) -> BOOL {
    let mut i: size_t = 0;
    while i < (*mapping).ranges_count as size_t {
        let range: *const DWRITE_UNICODE_RANGE = (*mapping).ranges.add(i as usize) as *const DWRITE_UNICODE_RANGE;
        if (*range).first <= ch && (*range).last >= ch {
            return (TRUE) as BOOL;
        }
        i += 1;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn find_fallback_mapping(
    mut fallback: *const fallback_data,
    mut locale: *const fallback_locale,
    mut ch: UINT32,
) -> *const fallback_mapping {
    let mut mapping: *const fallback_mapping = core::ptr::null::<fallback_mapping>();
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as size_t;
    while i < (*locale).ranges.count {
        let mut start: size_t = *(*locale).ranges.data.offset(i as isize);
        let mut end: size_t = *(*locale)
            .ranges
            .data
            .offset(i.wrapping_add(1 as size_t) as isize);
        j = start;
        while j <= end {
            mapping = (*fallback).mappings.offset(j as isize) as *mut fallback_mapping;
            if fallback_mapping_contains_character(mapping, ch) != 0 {
                return mapping;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(2 as size_t);
    }
    mapping = core::ptr::null::<fallback_mapping>();
    if *(&raw const (*locale).name as *const WCHAR) != 0 {
        locale = font_fallback_get_locale(
            &raw const (*fallback).locales,
            RUSTCONV_WSTR_96A296D224F2.as_ptr(),
            true,
        );
        mapping = find_fallback_mapping(fallback, locale, ch);
    }
    return mapping;
}

unsafe extern "C" fn impl_from_IDWriteNumberSubstitution(
    iface: *mut IDWriteNumberSubstitution,
) -> *mut dwrite_numbersubstitution {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(dwrite_numbersubstitution, IDWriteNumberSubstitution_iface),
    ) as *mut dwrite_numbersubstitution;
}

unsafe extern "C" fn impl_from_IDWriteFontFallback1(iface: *mut IDWriteFontFallback1) -> *mut dwrite_fontfallback {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dwrite_fontfallback, IDWriteFontFallback1_iface)) as *mut dwrite_fontfallback;
}

unsafe extern "C" fn impl_from_IDWriteFontFallbackBuilder(iface: *mut IDWriteFontFallbackBuilder) -> *mut dwrite_fontfallback_builder {
    return CONTAINING_RECORD!(iface, dwrite_fontfallback_builder, IDWriteFontFallbackBuilder_iface);
}

unsafe extern "C" fn get_char_script(c: UINT32) -> UINT16 {
    let script: UINT16 = get_table_entry_32(&raw const wine_scripts_table as *const UINT16, c) as UINT16;
    return if script == Script_Inherited { Script_Unknown } else { script };
}

unsafe extern "C" fn get_char_sa(c: UINT32) -> DWRITE_SCRIPT_ANALYSIS {
    let mut sa: DWRITE_SCRIPT_ANALYSIS = core::mem::zeroed();
    sa.script = get_char_script(c);
    sa.shapes = DWRITE_SCRIPT_SHAPES_DEFAULT;
    if (c <= 0x001f)
        || (c >= 0x007f && c <= 0x009f)
        || (c == 0x00ad)
        || (c >= 0x200b && c <= 0x200f)
        || (c >= 0x2028 && c <= 0x202e)
        || (c >= 0x2060 && c <= 0x2064)
        || (c >= 0x2066 && c <= 0x2069)
        || (c >= 0x206a && c <= 0x206f)
        || (c == 0xfeff)
        || (c == 0xfff9)
        || (c == 0xfffa)
        || (c == 0xfffb)
        || (c >= 0x1bca0 && c <= 0x1bca3)
        || (c >= 0x1d173 && c <= 0x1d17a)
        || (c == 0xe0001)
        || (c >= 0xe0020 && c <= 0xe007f)
    {
        sa.shapes = DWRITE_SCRIPT_SHAPES_NO_VISUAL;
    } else {
        sa.shapes = DWRITE_SCRIPT_SHAPES_DEFAULT;
    }

    return sa;
}

unsafe extern "C" fn analyze_script(context: *mut text_source_context, sink: *mut IDWriteTextAnalysisSink) -> HRESULT {
    let mut sa: DWRITE_SCRIPT_ANALYSIS;
    let mut pos: UINT32;
    let mut length: UINT32;
    let mut hr: HRESULT;

    text_source_get_next_u32_char(context);

    sa = get_char_sa((*context).ch);

    pos = (*context).position;
    length = text_source_get_char_length(context) as UINT32;

    while !(text_source_get_next_u32_char(context) != 0) {
        let mut cur_sa: DWRITE_SCRIPT_ANALYSIS = get_char_sa((*context).ch);

        /* Unknown type is ignored when preceded or followed by another script */
        match sa.script as i32 {
            0 => {
                sa.script = cur_sa.script;
            }
            1 => {
                if cur_sa.script as i32 == 0 {
                    cur_sa.script = sa.script;
                } else if (cur_sa.script as i32 != 1) && (sa.shapes as u32 == DWRITE_SCRIPT_SHAPES_DEFAULT as u32) {
                    sa.script = cur_sa.script;
                }
            }
            _ => {
                if (cur_sa.script as i32 == 1 && cur_sa.shapes as u32 == DWRITE_SCRIPT_SHAPES_DEFAULT as u32) || cur_sa.script as i32 == 0 {
                    cur_sa.script = sa.script;
                }
            }
        }

        /* this is a length of a sequence to be reported next */
        if sa.script == cur_sa.script && sa.shapes == cur_sa.shapes {
            length = length.wrapping_add(text_source_get_char_length(context) as UINT32);
        } else {
            hr = IDWriteTextAnalysisSink_SetScriptAnalysis(sink, pos, length, core::ptr::addr_of_mut!(sa));
            if hr < 0 {
                return hr;
            }
            pos = pos.wrapping_add(length);
            length = text_source_get_char_length(context) as UINT32;
            sa = cur_sa;
        }
    }

    /* one char length case or normal completion call */
    return IDWriteTextAnalysisSink_SetScriptAnalysis(sink, pos, length, core::ptr::addr_of_mut!(sa));
}

unsafe extern "C" fn has_strong_condition(old_condition: DWRITE_BREAK_CONDITION, new_condition: DWRITE_BREAK_CONDITION) -> BOOL {
    if old_condition == DWRITE_BREAK_CONDITION_MAY_NOT_BREAK || old_condition == DWRITE_BREAK_CONDITION_MUST_BREAK {
        return (TRUE) as BOOL;
    }

    if old_condition == DWRITE_BREAK_CONDITION_CAN_BREAK && new_condition != DWRITE_BREAK_CONDITION_MUST_BREAK {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn set_break_condition(
    mut pos: UINT32,
    mut location: BreakConditionLocation,
    mut condition: DWRITE_BREAK_CONDITION,
    mut state: *mut linebreaking_state,
) {
    let mut index: ::core::ffi::c_uint = (*(*state).breaks.add(pos as usize)).index;

    if location as ::core::ffi::c_uint
        == BreakConditionBefore as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if has_strong_condition(
            (*(*state).breakpoints.add(index as usize)).breakConditionBefore()
                as DWRITE_BREAK_CONDITION,
            condition,
        ) != 0
        {
            return;
        }
        (*(*state).breakpoints.add(index as usize))
            .set_breakConditionBefore(condition as UINT8);
        if pos != 0 {
            pos = pos.wrapping_sub(1);

            index = (*(*state).breaks.add(pos as usize)).index;
            if (*(*state).breaks.add(pos as usize)).length as ::core::ffi::c_int
                > 1 as ::core::ffi::c_int
            {
                index = index.wrapping_add(1);
            }

            (*(*state).breakpoints.add(index as usize))
                .set_breakConditionAfter(condition as UINT8);
        }
    } else {
        if (*(*state).breaks.add(pos as usize)).length as ::core::ffi::c_int
            > 1 as ::core::ffi::c_int
        {
            index = index.wrapping_add(1);
        }

        if has_strong_condition(
            (*(*state).breakpoints.add(index as usize)).breakConditionAfter()
                as DWRITE_BREAK_CONDITION,
            condition,
        ) != 0
        {
            return;
        }
        (*(*state).breakpoints.add(index as usize))
            .set_breakConditionAfter(condition as UINT8);

        if pos.wrapping_add(1 as UINT32) < (*state).count {
            index = (*(*state)
                .breaks
                .add(pos.wrapping_add(1 as UINT32) as usize))
            .index;
            (*(*state).breakpoints.add(index as usize))
                .set_breakConditionBefore(condition as UINT8);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lb_is_newline_char(ch: WCHAR) -> BOOL {
    let c: i16 = get_table_entry_32(core::ptr::addr_of!(wine_linebreak_table) as *const u16, ch as UINT) as i16;
    return (c as i32 == 3 /* b_LF */
        || c as i32 == 10 /* b_NL */
        || c as i32 == 2 /* b_CR */
        || c as i32 == 1 /* b_BK */) as BOOL;
}

unsafe extern "C" fn analyze_linebreaks(
    source: *mut IDWriteTextAnalysisSource,
    position: UINT32,
    length: UINT32,
    breakpoints: *mut DWRITE_LINE_BREAKPOINT,
) -> HRESULT {
    let mut context: text_source_context = core::mem::zeroed();
    let mut state: linebreaking_state = core::mem::zeroed();
    let mut breaks: *mut break_index = core::ptr::null_mut();
    let mut count: u32 = 0;
    let mut index: u32 = 0;
    let mut break_class: *mut i16 = core::ptr::null_mut();
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut hr: HRESULT = 0;

    hr = text_source_context_init(core::ptr::addr_of_mut!(context), source, position, length);
    if hr < 0 {
        return hr;
    }

    breaks = calloc(length as usize, core::mem::size_of::<break_index>()) as *mut break_index;
    if breaks.is_null() {
        return E_OUTOFMEMORY;
    }

    break_class = calloc(length as usize, core::mem::size_of::<i16>()) as *mut i16;
    if break_class.is_null() {
        free(breaks as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    index = 0;
    count = index;
    while text_source_get_next_u32_char(core::ptr::addr_of_mut!(context)) == 0 {
        *break_class.offset(count as isize) =
            get_table_entry_32(core::ptr::addr_of!(wine_linebreak_table) as *const u16, context.ch) as i16;
        (*breaks.offset(count as isize)).length =
            text_source_get_char_length(core::ptr::addr_of_mut!(context)) as UINT8;
        (*breaks.offset(count as isize)).index = index;

        /* LB1 - resolve some classes. TODO: use external algorithms for these classes. */
        match *break_class.offset(count as isize) as i32 {
            36 | 35 | 5 | 17 => {
                *break_class.offset(count as isize) = b_AL as i16;
            }
            39 => {
                *break_class.offset(count as isize) = b_NS as i16;
            }
            _ => {}
        }

        (*breakpoints.offset(index as isize)).set_breakConditionBefore(DWRITE_BREAK_CONDITION_NEUTRAL as UINT8);
        (*breakpoints.offset(index as isize)).set_breakConditionAfter(DWRITE_BREAK_CONDITION_NEUTRAL as UINT8);
        (*breakpoints.offset(index as isize)).set_isWhitespace(opentype_is_whitespace(context.ch) as UINT8);
        (*breakpoints.offset(index as isize)).set_isSoftHyphen((context.ch == 0x00ad) as UINT8);
        (*breakpoints.offset(index as isize)).set_padding(0 as UINT8);
        index = index.wrapping_add(1);

        if (*breaks.offset(count as isize)).length as i32 > 1 {
            *breakpoints.offset(index as isize) =
                *breakpoints.offset(index.wrapping_sub(1) as isize);
            (*breakpoints.offset(index.wrapping_sub(1) as isize))
                .set_breakConditionAfter(DWRITE_BREAK_CONDITION_MAY_NOT_BREAK as UINT8);
            (*breakpoints.offset(index as isize)).set_breakConditionBefore(DWRITE_BREAK_CONDITION_MAY_NOT_BREAK as UINT8);
            index = index.wrapping_add(1);
        }

        count = count.wrapping_add(1);
    }

    state.breakpoints = breakpoints;
    state.breaks = breaks;
    state.count = count;

    /* LB2 - never break at the start */
    set_break_condition(0, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
    /* LB3 - always break at the end. */
    set_break_condition(count.wrapping_sub(1), (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));

    /* LB4 - LB6 - mandatory breaks. */
    i = 0;
    while (i as u32) < count {
        match *break_class.offset(i as isize) as i32 {
            /* LB4 - LB6 */
            2 => {
                /* LB5 - don't break CR x LF */
                if (i as u32) < count.wrapping_sub(1)
                    && *break_class.offset((i + 1) as isize) as i32 == b_LF as i32
                {
                    set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                    set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                } else {
                    /* fallthrough from b_CR into b_LF / b_NL / b_BK */
                    set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MUST_BREAK, core::ptr::addr_of_mut!(state));
                    set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            3 | 10 | 1 => {
                /* LB4 - LB5 - always break after hard breaks */
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MUST_BREAK, core::ptr::addr_of_mut!(state));
                /* LB6 - do not break before hard breaks */
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            _ => {}
        }
        i += 1;
    }

    /* LB7 - LB8 - explicit breaks and non-breaks */
    i = 0;
    while (i as u32) < count {
        match *break_class.offset(i as isize) as i32 {
            /* LB7 - do not break before spaces or zero-width space */
            8 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            9 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));

                /* LB8 - break before character after zero-width space, skip spaces in-between */
                j = i;
                while (j as u32) < count.wrapping_sub(1)
                    && *break_class.offset((j + 1) as isize) as i32 == b_SP as i32
                {
                    j += 1;
                }
                if (j as u32) < count.wrapping_sub(1)
                    && *break_class.offset((j + 1) as isize) as i32 != b_ZW as i32
                {
                    set_break_condition(j as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            /* LB8a - do not break after ZWJ */
            43 => {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            _ => {}
        }
        i += 1;
    }

    /* LB9 - LB10 - combining marks */
    i = 0;
    while (i as u32) < count {
        if *break_class.offset(i as isize) as i32 == b_CM as i32
            || *break_class.offset(i as isize) as i32 == b_ZWJ as i32
        {
            if i > 0 {
                match *break_class.offset((i - 1) as isize) as i32 {
                    8 | 1 | 2 | 3 | 10 | 9 => {
                        *break_class.offset(i as isize) = b_AL as i16;
                    }
                    _ => {
                        *break_class.offset(i as isize) =
                            *break_class.offset((i - 1) as isize);
                        set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                    }
                }
            } else {
                *break_class.offset(i as isize) = b_AL as i16;
            }
        }
        i += 1;
    }

    i = 0;
    while (i as u32) < count {
        match *break_class.offset(i as isize) as i32 {
            /* LB11 - don't break before and after word joiner */
            11 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            /* LB12 - don't break after glue */
            6 => {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                /* LB12a */
                if i > 0 {
                    if *break_class.offset((i - 1) as isize) as i32 != b_SP as i32
                        && *break_class.offset((i - 1) as isize) as i32 != b_BA as i32
                        && *break_class.offset((i - 1) as isize) as i32 != b_HY as i32
                        && *break_class.offset((i - 1) as isize) as i32 != b_HH as i32
                    {
                        set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                    }
                }
            }
            /* LB13 */
            19 | 20 | 23 | 25 | 24 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            /* LB14 - do not break after OP, even after spaces */
            18 => {
                j = i;
                while (j as u32) < count.wrapping_sub(1)
                    && *break_class.offset((j + 1) as isize) as i32 == b_SP as i32
                {
                    j += 1;
                }
                set_break_condition(j as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            /* LB15 - do not break within QU-OP, even with intervening spaces */
            21 => {
                j = i;
                while (j as u32) < count.wrapping_sub(1)
                    && *break_class.offset((j + 1) as isize) as i32 == b_SP as i32
                {
                    j += 1;
                }
                if (j as u32) < count.wrapping_sub(1)
                    && *break_class.offset((j + 1) as isize) as i32 == b_OP as i32
                {
                    set_break_condition(j as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            /* LB16 */
            22 => {
                j = i - 1;
                while j > 0 && *break_class.offset(j as isize) as i32 == b_SP as i32 {
                    j -= 1;
                }
                if *break_class.offset(j as isize) as i32 == b_CL as i32
                    || *break_class.offset(j as isize) as i32 == b_CP as i32
                {
                    j += 1;
                    while j <= i {
                        set_break_condition(j as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                        j += 1;
                    }
                }
            }
            /* LB17 - do not break within B2, even with intervening spaces */
            37 => {
                j = i;
                while (j as u32) < count
                    && *break_class.offset((j + 1) as isize) as i32 == b_SP as i32
                {
                    j += 1;
                }
                if (j as u32) < count.wrapping_sub(1)
                    && *break_class.offset((j + 1) as isize) as i32 == b_B2 as i32
                {
                    set_break_condition(j as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            _ => {}
        }
        i += 1;
    }

    i = 0;
    while (i as u32) < count {
        match *break_class.offset(i as isize) as i32 {
            /* LB18 - break is allowed after space */
            8 => {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));
            }
            /* LB19 - don't break before or after quotation mark */
            21 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            /* LB20 */
            7 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));
                if (i as u32) < count.wrapping_sub(1)
                    && *break_class.offset((i + 1) as isize) as i32 != b_QU as i32
                {
                    set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            /* LB21 */
            34 | 32 | 49 | 22 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            33 => {
                if (i as u32) < count.wrapping_sub(1)
                    && *break_class.offset((i + 1) as isize) as i32 != b_CB as i32
                {
                    set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            /* LB21a, LB21b */
            38 => {
                /* LB21a */
                if (i as u32) < count.wrapping_sub(1) {
                    match *break_class.offset((i + 1) as isize) as i32 {
                        32 | 49 | 34 => {
                            set_break_condition((i + 1) as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                        }
                        _ => {}
                    }
                }
                /* LB21b */
                if i > 0 && *break_class.offset((i - 1) as isize) as i32 == b_SY as i32 {
                    set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                }
            }
            /* LB22 */
            31 => {
                set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            _ => {}
        }

        if (i as u32) < count.wrapping_sub(1) {
            /* LB23 - do not break between digits and letters */
            if (*break_class.offset(i as isize) as i32 == b_AL as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_HL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_NU as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_AL as i32)
                || (*break_class.offset(i as isize) as i32 == b_NU as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_HL as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB23a - do not break between numeric prefixes and ideographs, or between ideographs and numeric postfixes */
            if (*break_class.offset(i as isize) as i32 == b_PR as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_ID as i32)
                || (*break_class.offset(i as isize) as i32 == b_PR as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_EB as i32)
                || (*break_class.offset(i as isize) as i32 == b_PR as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_EM as i32)
                || (*break_class.offset(i as isize) as i32 == b_ID as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
                || (*break_class.offset(i as isize) as i32 == b_EM as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
                || (*break_class.offset(i as isize) as i32 == b_EB as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB24 - do not break between numeric prefix/postfix and letters, or letters and prefix/postfix */
            if (*break_class.offset(i as isize) as i32 == b_PR as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_AL as i32)
                || (*break_class.offset(i as isize) as i32 == b_PR as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_HL as i32)
                || (*break_class.offset(i as isize) as i32 == b_PO as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_AL as i32)
                || (*break_class.offset(i as isize) as i32 == b_PO as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_HL as i32)
                || (*break_class.offset(i as isize) as i32 == b_AL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PR as i32)
                || (*break_class.offset(i as isize) as i32 == b_HL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PR as i32)
                || (*break_class.offset(i as isize) as i32 == b_AL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
                || (*break_class.offset(i as isize) as i32 == b_HL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB25 */
            if (*break_class.offset(i as isize) as i32 == b_CL as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
                || (*break_class.offset(i as isize) as i32 == b_CP as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
                || (*break_class.offset(i as isize) as i32 == b_CL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PR as i32)
                || (*break_class.offset(i as isize) as i32 == b_CP as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PR as i32)
                || (*break_class.offset(i as isize) as i32 == b_NU as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PO as i32)
                || (*break_class.offset(i as isize) as i32 == b_NU as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_PR as i32)
                || (*break_class.offset(i as isize) as i32 == b_PO as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_OP as i32)
                || (*break_class.offset(i as isize) as i32 == b_PO as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_PR as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_OP as i32)
                || (*break_class.offset(i as isize) as i32 == b_PR as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_HY as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_IS as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_NU as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
                || (*break_class.offset(i as isize) as i32 == b_SY as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB26 */
            if *break_class.offset(i as isize) as i32 == b_JL as i32 {
                match *break_class.offset((i + 1) as isize) as i32 {
                    12 | 13 | 15 | 16 => {
                        set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                    }
                    _ => {}
                }
            }
            if (*break_class.offset(i as isize) as i32 == b_JV as i32
                || *break_class.offset(i as isize) as i32 == b_H2 as i32)
                && (*break_class.offset((i + 1) as isize) as i32 == b_JV as i32
                    || *break_class.offset((i + 1) as isize) as i32 == b_JT as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            if (*break_class.offset(i as isize) as i32 == b_JT as i32
                || *break_class.offset(i as isize) as i32 == b_H3 as i32)
                && *break_class.offset((i + 1) as isize) as i32 == b_JT as i32
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB27 */
            match *break_class.offset(i as isize) as i32 {
                12 | 13 | 14 | 15 | 16 => {
                    if *break_class.offset((i + 1) as isize) as i32 == b_IN as i32
                        || *break_class.offset((i + 1) as isize) as i32 == b_PO as i32
                    {
                        set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                    }
                }
                _ => {}
            }
            if *break_class.offset(i as isize) as i32 == b_PR as i32 {
                match *break_class.offset((i + 1) as isize) as i32 {
                    12 | 13 | 14 | 15 | 16 => {
                        set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                    }
                    _ => {}
                }
            }

            /* LB28 */
            if (*break_class.offset(i as isize) as i32 == b_AL as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_AL as i32)
                || (*break_class.offset(i as isize) as i32 == b_AL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_HL as i32)
                || (*break_class.offset(i as isize) as i32 == b_HL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_AL as i32)
                || (*break_class.offset(i as isize) as i32 == b_HL as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_HL as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB29 */
            if (*break_class.offset(i as isize) as i32 == b_IS as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_AL as i32)
                || (*break_class.offset(i as isize) as i32 == b_IS as i32
                    && *break_class.offset((i + 1) as isize) as i32 == b_HL as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB30 */
            if (*break_class.offset(i as isize) as i32 == b_AL as i32
                || *break_class.offset(i as isize) as i32 == b_HL as i32
                || *break_class.offset(i as isize) as i32 == b_NU as i32)
                && *break_class.offset((i + 1) as isize) as i32 == b_OP as i32
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
            if *break_class.offset(i as isize) as i32 == b_CP as i32
                && (*break_class.offset((i + 1) as isize) as i32 == b_AL as i32
                    || *break_class.offset((i + 1) as isize) as i32 == b_HL as i32
                    || *break_class.offset((i + 1) as isize) as i32 == b_NU as i32)
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }

            /* LB30a - break between two RIs if and only if there are an even number of RIs preceding position of the break */
            if *break_class.offset(i as isize) as i32 == b_RI as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_RI as i32
            {
                let mut c: u32 = 0;

                j = i + 1;
                while j > 0 && {
                    j -= 1;
                    *break_class.offset(j as isize) as i32 == b_RI as i32
                } {
                    c = c.wrapping_add(1);
                }

                if (c & 1) == 0 {
                    set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
                }
            }

            /* LB30b - do not break between an emoji base and an emoji modifier */
            if *break_class.offset(i as isize) as i32 == b_EB as i32
                && *break_class.offset((i + 1) as isize) as i32 == b_EM as i32
            {
                set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_MAY_NOT_BREAK, core::ptr::addr_of_mut!(state));
            }
        }
        i += 1;
    }

    /* LB31 - allow breaks everywhere else. */
    i = 0;
    while (i as u32) < count {
        set_break_condition(i as u32, (BreakConditionBefore) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));
        set_break_condition(i as u32, (BreakConditionAfter) as BreakConditionLocation, DWRITE_BREAK_CONDITION_CAN_BREAK, core::ptr::addr_of_mut!(state));
        i += 1;
    }

    free(break_class as *mut core::ffi::c_void);
    free(breaks as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "system" fn dwritetextanalyzer_QueryInterface(iface: *mut IDWriteTextAnalyzer2, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalyzer2))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalyzer1))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteTextAnalyzer))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
    {
        *obj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn dwritetextanalyzer_AddRef(
    iface: *mut IDWriteTextAnalyzer2,
) -> ULONG {
    2
}
unsafe extern "system" fn dwritetextanalyzer_Release(
    iface: *mut IDWriteTextAnalyzer2,
) -> ULONG {
    1
}

unsafe extern "system" fn dwritetextanalyzer_AnalyzeScript(
    iface: *mut IDWriteTextAnalyzer2,
    source: *mut IDWriteTextAnalysisSource,
    position: UINT32,
    length: UINT32,
    sink: *mut IDWriteTextAnalysisSink,
) -> HRESULT {
    let mut context: text_source_context = core::mem::zeroed();
    let mut hr: HRESULT;

    if length == 0 {
        return S_OK;
    }

    hr = text_source_context_init(core::ptr::addr_of_mut!(context), source, position, length);
    if hr < 0 {
        return hr;
    }

    return analyze_script(core::ptr::addr_of_mut!(context), sink);
}

unsafe extern "C" fn get_bidi_char_length(c: *const bidi_char) -> UINT32 {
    return if (*c).ch > 0xffff { 2 } else { 1 };
}

unsafe extern "C" fn get_char_bidi_class(ch: UINT32) -> UINT8 {
    return get_table_entry_32(
        core::ptr::addr_of!(bidi_direction_table) as *const u16,
        ch,
    ) as UINT8;
}

unsafe extern "system" fn dwritetextanalyzer_AnalyzeBidi(
    iface: *mut IDWriteTextAnalyzer2,
    source: *mut IDWriteTextAnalysisSource,
    position: UINT32,
    length: UINT32,
    sink: *mut IDWriteTextAnalysisSink,
) -> HRESULT {
    let mut context: text_source_context = core::mem::zeroed();
    let mut baselevel: UINT8 = 0;
    let mut resolved: UINT8 = 0;
    let mut explicit: UINT8 = 0;
    let mut i: u32 = 0;
    let mut chars_count: u32 = 0;
    let mut chars: *mut bidi_char = core::ptr::null_mut();
    let mut ptr: *mut bidi_char = core::ptr::null_mut();
    let mut pos: UINT32 = 0;
    let mut seq_length: UINT32 = 0;
    let mut hr: HRESULT = 0;

    if length == 0 {
        return S_OK;
    }

    chars = calloc(length as usize, core::mem::size_of::<bidi_char>() as usize) as *mut bidi_char;
    if chars.is_null() {
        return E_OUTOFMEMORY;
    }

    ptr = chars;
    text_source_context_init(core::ptr::addr_of_mut!(context), source, position, length);
    while text_source_get_next_u32_char(core::ptr::addr_of_mut!(context)) == 0 {
        (*ptr).ch = context.ch;
        (*ptr).bidi_class = get_char_bidi_class(context.ch);
        (*ptr).nominal_bidi_class = (*ptr).bidi_class;
        ptr = ptr.offset(1);

        chars_count = chars_count.wrapping_add(1);
    }

    /* Resolve levels using utf-32 codepoints, size differences are accounted for
       when levels are reported with SetBidiLevel(). */

    'done: {
        baselevel = IDWriteTextAnalysisSource_GetParagraphReadingDirection(source) as UINT8;
        hr = bidi_computelevels(chars, chars_count, baselevel);
        if hr < 0 {
            break 'done;
        }

        pos = position;
        resolved = (*chars).resolved;
        explicit = (*chars).explicit;
        seq_length = get_bidi_char_length(chars) as UINT32;

        i = 1;
        ptr = chars.offset(1 as isize);
        while i < chars_count {
            if (*ptr).resolved == resolved && (*ptr).explicit == explicit {
                seq_length = seq_length.wrapping_add(get_bidi_char_length(ptr) as UINT32);
            } else {
                hr = IDWriteTextAnalysisSink_SetBidiLevel(sink, pos, seq_length, explicit, resolved);
                if hr < 0 {
                    break 'done;
                }

                pos = pos.wrapping_add(seq_length);
                seq_length = get_bidi_char_length(ptr) as UINT32;
                resolved = (*ptr).resolved;
                explicit = (*ptr).explicit;
            }
            i = i.wrapping_add(1);
            ptr = ptr.offset(1);
        }

        /* one char length case or normal completion call */
        hr = IDWriteTextAnalysisSink_SetBidiLevel(sink, pos, seq_length, explicit, resolved);
    }

    free(chars as *mut core::ffi::c_void);

    return hr;
}
unsafe extern "system" fn dwritetextanalyzer_AnalyzeNumberSubstitution(iface: *mut IDWriteTextAnalyzer2, source: *mut IDWriteTextAnalysisSource, position: UINT32, length: UINT32, sink: *mut IDWriteTextAnalysisSink) -> HRESULT {
    static mut once: i32 = 0;

    let fresh0 = once;
    once += 1;
    if fresh0 == 0 {
        FIXME!("(%p %u %u %p): stub\n", source, position, length, sink);
    }
    return S_OK;
}

unsafe extern "system" fn dwritetextanalyzer_AnalyzeLineBreakpoints(
    iface: *mut IDWriteTextAnalyzer2,
    source: *mut IDWriteTextAnalysisSource,
    position: UINT32,
    length: UINT32,
    sink: *mut IDWriteTextAnalysisSink,
) -> HRESULT {
    let mut breakpoints: *mut DWRITE_LINE_BREAKPOINT = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %u, %u, %p.\n", source, position, length, sink);

    if length == 0 {
        return S_OK;
    }

    breakpoints = calloc(
        length as size_t,
        core::mem::size_of::<DWRITE_LINE_BREAKPOINT>() as size_t,
    ) as *mut DWRITE_LINE_BREAKPOINT;
    if breakpoints.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = analyze_linebreaks(source, position, length, breakpoints);
    if hr >= 0 {
        hr = IDWriteTextAnalysisSink_SetLineBreakpoints(sink, position, length, breakpoints);
    }

    free(breakpoints as *mut ::core::ffi::c_void);

    return hr;
}

unsafe extern "C" fn get_opentype_language(locale: *const WCHAR) -> UINT32 {
    let mut language: UINT32 = DWRITE_MAKE_OPENTYPE_TAG!('d' as UINT8, 'f' as UINT8, 'l' as UINT8, 't' as UINT8);

    if !locale.is_null() {
        let mut tag: [WCHAR; 5] = [0; 5];
        if GetLocaleInfoEx(locale as LPCWSTR, LOCALE_SOPENTYPELANGUAGETAG as LCTYPE, tag.as_mut_ptr() as LPWSTR, ARRAY_SIZE!(tag) as i32) != 0 {
            language = DWRITE_MAKE_OPENTYPE_TAG!(
                tag[0] as UINT8,
                tag[1] as UINT8,
                tag[2] as UINT8,
                tag[3] as UINT8,
            );
        }
    }

    return language;
}

unsafe extern "C" fn get_number_substitutes(
    mut substitution: *mut IDWriteNumberSubstitution,
    mut is_rtl: BOOL,
    mut digits: *mut WCHAR,
) {
    let mut numbersubst: *mut dwrite_numbersubstitution =
        unsafe_impl_from_IDWriteNumberSubstitution(substitution);
    let mut method: DWRITE_NUMBER_SUBSTITUTION_METHOD;
    let mut isolang: [WCHAR; 9] = [0; 9];
    let mut lctype: DWORD;

    *digits.offset(0 as isize) = 0 as WCHAR;

    if numbersubst.is_null() {
        return;
    }

    lctype = (if (*numbersubst).ignore_user_override != 0 {
        LOCALE_NOUSEROVERRIDE as ::core::ffi::c_uint
    } else {
        0 as ::core::ffi::c_uint
    }) as DWORD;

    if (*numbersubst).method as ::core::ffi::c_uint
        == DWRITE_NUMBER_SUBSTITUTION_METHOD_FROM_CULTURE as ::core::ffi::c_uint
    {
        let mut value: DWORD = 0;

        method = DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE;
        if GetLocaleInfoEx(
            (*numbersubst).locale as LPCWSTR,
            lctype as LCTYPE | LOCALE_IDIGITSUBSTITUTION as LCTYPE | LOCALE_RETURN_NUMBER as LCTYPE,
            core::ptr::addr_of_mut!(value) as LPWSTR,
            2 as ::core::ffi::c_int,
        ) != 0
        {
            match value {
                0 => {
                    method = DWRITE_NUMBER_SUBSTITUTION_METHOD_CONTEXTUAL;
                }
                2 => {
                    method = DWRITE_NUMBER_SUBSTITUTION_METHOD_NATIONAL;
                }
                1 | _ => {
                    if value != 1 as DWORD {
                        WARN!(
                            "Unknown IDIGITSUBSTITUTION value %lu, locale %s.\n",
                            value,
                            debugstr_w((*numbersubst).locale)
                        );
                    }
                }
            }
        } else {
            WARN!(
                "Failed to get IDIGITSUBSTITUTION for locale %s\n",
                debugstr_w((*numbersubst).locale)
            );
        }
    } else {
        method = (*numbersubst).method;
    }

    'sw: {
        match method as ::core::ffi::c_uint {
            DWRITE_NUMBER_SUBSTITUTION_METHOD_NATIONAL => {
                GetLocaleInfoEx(
                    (*numbersubst).locale as LPCWSTR,
                    lctype as LCTYPE | LOCALE_SNATIVEDIGITS as LCTYPE,
                    digits as LPWSTR,
                    NATIVE_DIGITS_LEN as ::core::ffi::c_int,
                );
                break 'sw;
            }
            DWRITE_NUMBER_SUBSTITUTION_METHOD_CONTEXTUAL | DWRITE_NUMBER_SUBSTITUTION_METHOD_TRADITIONAL => {
                if GetLocaleInfoEx(
                    (*numbersubst).locale as LPCWSTR,
                    LOCALE_SISO639LANGNAME as LCTYPE,
                    core::ptr::addr_of_mut!(isolang) as LPWSTR,
                    ARRAY_SIZE!(isolang) as ::core::ffi::c_int,
                ) != 0
                {
                    static arabicW: [u16; 11] = [
    0x0640u16, 0x0641, 0x0642, 0x0643, 0x0644, 0x0645, 0x0646, 0x0647, 0x0648, 0x0649,
    0x0000,
];

                    /* For some Arabic locales Latin digits are returned for SNATIVEDIGITS */
                    if wcscmp(
                        RUSTCONV_WSTR_FCB7E8834765.as_ptr(),
                        isolang.as_mut_ptr(),
                    ) == 0
                    {
                        wcscpy(digits, arabicW.as_ptr());
                        break 'sw;
                    }
                }
                GetLocaleInfoEx(
                    (*numbersubst).locale as LPCWSTR,
                    lctype as LCTYPE | LOCALE_SNATIVEDIGITS as LCTYPE,
                    digits as LPWSTR,
                    NATIVE_DIGITS_LEN as ::core::ffi::c_int,
                );
                break 'sw;
            }
            _ => {
                ;
            }
        }
    }

    if method as ::core::ffi::c_uint != DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE as ::core::ffi::c_uint
        && *digits == 0
    {
        WARN!(
            "Failed to get number substitutes for locale %s, method %d\n",
            debugstr_w((*numbersubst).locale),
            method as ::core::ffi::c_uint
        );
        method = DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE;
    }

    if (method as ::core::ffi::c_uint == DWRITE_NUMBER_SUBSTITUTION_METHOD_CONTEXTUAL as ::core::ffi::c_uint
        && is_rtl == 0)
        || method as ::core::ffi::c_uint == DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE as ::core::ffi::c_uint
    {
        *digits.offset(0 as isize) = 0 as WCHAR;
    }
}

unsafe extern "C" fn analyzer_dump_user_features(
    features: *const *const DWRITE_TYPOGRAPHIC_FEATURES,
    feature_range_lengths: *const UINT32,
    feature_ranges: UINT32,
) {
    let mut i: UINT32;
    let mut j: UINT32;
    let mut start: UINT32;

    if TRACE_ON!(__wine_dbch_dwrite) == 0 || features.is_null() {
        return;
    }

    i = 0;
    start = 0;
    while i < feature_ranges {
        TRACE!(
            "feature range [%u,%u)\n",
            start,
            start.wrapping_add(*feature_range_lengths.offset(i as isize))
        );
        j = 0;
        while j < (**features.offset(i as isize)).featureCount {
            TRACE!(
                "feature %s, parameter %u\n",
                debugstr_fourcc(
                    (*(**features.offset(i as isize)).features.offset(j as isize)).nameTag
                ),
                (*(**features.offset(i as isize)).features.offset(j as isize)).parameter
            );
            j = j.wrapping_add(1);
        }
        let fresh20 = i;
        i = i.wrapping_add(1);
        start = start.wrapping_add(*feature_range_lengths.offset(fresh20 as isize));
    }
}

unsafe extern "system" fn dwritetextanalyzer_GetGlyphs(
    mut iface: *mut IDWriteTextAnalyzer2,
    mut text: *const WCHAR,
    mut length: UINT32,
    mut fontface: *mut IDWriteFontFace,
    mut is_sideways: BOOL,
    mut is_rtl: BOOL,
    mut analysis: *const DWRITE_SCRIPT_ANALYSIS,
    mut locale: *const WCHAR,
    mut substitution: *mut IDWriteNumberSubstitution,
    mut features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES,
    mut feature_range_lengths: *const UINT32,
    mut feature_ranges: UINT32,
    mut max_glyph_count: UINT32,
    mut clustermap: *mut UINT16,
    mut text_props: *mut DWRITE_SHAPING_TEXT_PROPERTIES,
    mut glyphs: *mut UINT16,
    mut glyph_props: *mut DWRITE_SHAPING_GLYPH_PROPERTIES,
    mut actual_glyph_count: *mut UINT32,
) -> HRESULT {
    let mut scriptprops: *const dwritescript_properties =
        ::core::ptr::null::<dwritescript_properties>();
    let mut context: scriptshaping_context = {
        let mut init = scriptshaping_context {
            _bitfield_1: __BindgenBitfieldUnit::new([0; 1]), // has_gpos_attachment, set below
            cache: ::core::ptr::null_mut::<scriptshaping_cache>(),
            shaper: ::core::ptr::null::<shaper>(),
            script: 0,
            language_tag: 0,
            text: ::core::ptr::null::<WCHAR>(),
            length: 0,
            is_rtl: 0,
            is_sideways: 0,
            u: scriptshaping_context__bindgen_ty_1 { pos: scriptshaping_context__bindgen_ty_1__bindgen_ty_1 { glyphs: ::core::ptr::null::<UINT16>(),
                    glyph_props: ::core::ptr::null::<DWRITE_SHAPING_GLYPH_PROPERTIES>(),
                    text_props: ::core::ptr::null_mut::<DWRITE_SHAPING_TEXT_PROPERTIES>(),
                    clustermap: ::core::ptr::null::<UINT16>(),
                    apply_context_lookup: None,
                },
            },
            table: ::core::ptr::null::<ot_gsubgpos_table>(),
            user_features: scriptshaping_context__bindgen_ty_2 { features: ::core::ptr::null_mut::<*const DWRITE_TYPOGRAPHIC_FEATURES>(),
                range_lengths: ::core::ptr::null::<::core::ffi::c_uint>(),
                range_count: 0,
            },
            global_mask: 0,
            lookup_mask: 0,
            auto_zwj: 0,
            auto_zwnj: 0,
            glyph_infos: ::core::ptr::null_mut::<shaping_glyph_info>(),
            cur: 0,
            glyph_count: 0,
            nesting_level_left: 0,
            emsize: 0.,
            measuring_mode: DWRITE_MEASURING_MODE_NATURAL,
            advances: ::core::ptr::null_mut::<::core::ffi::c_float>(),
            offsets: ::core::ptr::null_mut::<DWRITE_GLYPH_OFFSET>(),
        };
        init.set_has_gpos_attachment(0);
        init
    };
    let mut font_obj: *mut dwrite_fontface = ::core::ptr::null_mut::<dwrite_fontface>();
    let mut digits: [WCHAR; NATIVE_DIGITS_LEN] = [0; NATIVE_DIGITS_LEN];
    let mut glyph_count: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%s:%u, %p, %d, %d, %s, %s, %p, %p, %p, %u, %u, %p, %p, %p, %p, %p.\n", debugstr_wn(text, length as ::core::ffi::c_int), length, fontface, is_sideways, is_rtl, debugstr_sa_script((*analysis).script), debugstr_w(locale), substitution, features, feature_range_lengths, feature_ranges, max_glyph_count, clustermap, text_props, glyphs, glyph_props, actual_glyph_count);
    analyzer_dump_user_features(features, feature_range_lengths, feature_ranges);

    get_number_substitutes(substitution, is_rtl, &raw mut digits as *mut WCHAR);
    font_obj = unsafe_impl_from_IDWriteFontFace(fontface);
    glyph_count = (if max_glyph_count > length {
        max_glyph_count
    } else {
        length
    }) as ::core::ffi::c_uint;

    context.cache = fontface_get_shaping_cache(font_obj);
    context.script =
        (if (*analysis).script as ::core::ffi::c_int > Script_LastId as ::core::ffi::c_int {
            Script_Unknown as ::core::ffi::c_int
        } else {
            (*analysis).script as ::core::ffi::c_int
        }) as ::core::ffi::c_uint;
    context.text = text;
    context.length = length as ::core::ffi::c_uint;
    context.is_rtl = is_rtl;
    context.is_sideways = is_sideways;
    context.u.subst.glyphs = calloc(
        glyph_count as size_t,
        ::core::mem::size_of::<UINT16>() as size_t,
    ) as *mut UINT16;
    context.u.subst.glyph_props = calloc(
        glyph_count as size_t,
        ::core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>() as size_t,
    ) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES;
    context.u.subst.text_props = text_props;
    context.u.subst.clustermap = clustermap;
    context.u.subst.max_glyph_count = max_glyph_count as ::core::ffi::c_uint;
    context.u.subst.capacity = glyph_count;
    context.u.subst.digits = &raw mut digits as *mut WCHAR;
    context.language_tag = get_opentype_language(locale);
    context.user_features.features = features;
    context.user_features.range_lengths = feature_range_lengths as *const ::core::ffi::c_uint;
    context.user_features.range_count = feature_ranges as ::core::ffi::c_uint;
    context.glyph_infos = calloc(
        glyph_count as size_t,
        ::core::mem::size_of::<shaping_glyph_info>() as size_t,
    ) as *mut shaping_glyph_info;
    context.table = &raw mut (*context.cache).gsub;

    *actual_glyph_count = 0 as UINT32;

    'failed: {
        if context.u.subst.glyphs.is_null()
            || context.u.subst.glyph_props.is_null()
            || context.glyph_infos.is_null()
        {
            hr = E_OUTOFMEMORY;
            break 'failed;
        }

        scriptprops = (&raw const dwritescripts_properties as *const dwritescript_properties)
            .offset(context.script as isize)
            as *const dwritescript_properties;
        hr = shape_get_glyphs(
            &raw mut context,
            &raw const (*scriptprops).scripttags as *const ::core::ffi::c_uint,
        );
        if hr >= 0 {
            *actual_glyph_count = context.glyph_count as UINT32;
            memcpy(
                glyphs as *mut ::core::ffi::c_void,
                context.u.subst.glyphs as *const ::core::ffi::c_void,
                (context.glyph_count as size_t)
                    .wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
            );
            memcpy(
                glyph_props as *mut ::core::ffi::c_void,
                context.u.subst.glyph_props as *const ::core::ffi::c_void,
                (context.glyph_count as size_t).wrapping_mul(::core::mem::size_of::<
                    DWRITE_SHAPING_GLYPH_PROPERTIES,
                >() as size_t),
            );
        }
    }

    free(context.u.subst.glyph_props as *mut ::core::ffi::c_void);
    free(context.u.subst.glyphs as *mut ::core::ffi::c_void);
    free(context.glyph_infos as *mut ::core::ffi::c_void);

    return hr;
}

unsafe extern "system" fn dwritetextanalyzer_GetGlyphPlacements(
    iface: *mut IDWriteTextAnalyzer2,
    text: *const WCHAR,
    clustermap: *const UINT16,
    text_props: *mut DWRITE_SHAPING_TEXT_PROPERTIES,
    text_len: UINT32,
    glyphs: *const UINT16,
    glyph_props: *const DWRITE_SHAPING_GLYPH_PROPERTIES,
    glyph_count: UINT32,
    fontface: *mut IDWriteFontFace,
    emSize: f32,
    is_sideways: BOOL,
    is_rtl: BOOL,
    analysis: *const DWRITE_SCRIPT_ANALYSIS,
    locale: *const WCHAR,
    features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES,
    feature_range_lengths: *const UINT32,
    feature_ranges: UINT32,
    advances: *mut f32,
    offsets: *mut DWRITE_GLYPH_OFFSET,
) -> HRESULT {
    let mut scriptprops: *const dwritescript_properties = core::ptr::null();
    let mut context: scriptshaping_context = core::mem::zeroed();
    let mut font_obj: *mut dwrite_fontface = core::ptr::null_mut();
    let mut i: UINT32 = 0;
    let mut hr: HRESULT = 0;

    analyzer_dump_user_features(features, feature_range_lengths, feature_ranges);

    if glyph_count == 0 {
        return S_OK;
    }

    font_obj = unsafe_impl_from_IDWriteFontFace(fontface);

    i = 0;
    while i < glyph_count {
        if (*glyph_props.offset(i as isize)).isZeroWidthSpace() != 0 {
            *advances.offset(i as isize) = 0.0f32;
        } else {
            *advances.offset(i as isize) = fontface_get_scaled_design_advance(
                font_obj,
                DWRITE_MEASURING_MODE_NATURAL,
                emSize,
                1.0f32,
                core::ptr::null(),
                *glyphs.offset(i as isize),
                is_sideways,
            );
        }
        (*offsets.offset(i as isize)).advanceOffset = 0.0f32;
        (*offsets.offset(i as isize)).ascenderOffset = 0.0f32;
        i = i.wrapping_add(1);
    }

    context.cache = fontface_get_shaping_cache(font_obj);
    context.script = (if (*analysis).script as i32 > Script_LastId as i32 {
        Script_Unknown as u32
    } else {
        (*analysis).script as u32
    }) as UINT32;
    context.text = text;
    context.length = text_len;
    context.is_rtl = is_rtl;
    context.is_sideways = is_sideways;
    context.u.pos.glyphs = glyphs;
    context.u.pos.glyph_props = glyph_props;
    context.u.pos.text_props = text_props;
    context.u.pos.clustermap = clustermap;
    context.glyph_count = glyph_count;
    context.emsize = emSize;
    context.measuring_mode = DWRITE_MEASURING_MODE_NATURAL;
    context.advances = advances;
    context.offsets = offsets;
    context.language_tag = get_opentype_language(locale);
    context.user_features.features = features;
    context.user_features.range_lengths = feature_range_lengths;
    context.user_features.range_count = feature_ranges;
    context.glyph_infos = calloc(
        glyph_count as usize,
        core::mem::size_of::<shaping_glyph_info>() as usize,
    ) as *mut shaping_glyph_info;
    context.table = core::ptr::addr_of_mut!((*context.cache).gpos);

    'failed: {
        if context.glyph_infos.is_null() {
            hr = E_OUTOFMEMORY;
            break 'failed;
        }

        scriptprops = (core::ptr::addr_of!(dwritescripts_properties)
            as *const dwritescript_properties)
            .offset(context.script as isize);
        hr = shape_get_positions(
            core::ptr::addr_of_mut!(context),
            core::ptr::addr_of!((*scriptprops).scripttags) as *const UINT32,
        );
    }

    free(context.glyph_infos as *mut core::ffi::c_void);

    return hr;
}
unsafe extern "system" fn dwritetextanalyzer_GetGdiCompatibleGlyphPlacements(
    iface: *mut IDWriteTextAnalyzer2,
    text: *const WCHAR,
    clustermap: *const UINT16,
    text_props: *mut DWRITE_SHAPING_TEXT_PROPERTIES,
    text_len: UINT32,
    glyphs: *const UINT16,
    glyph_props: *const DWRITE_SHAPING_GLYPH_PROPERTIES,
    glyph_count: UINT32,
    fontface: *mut IDWriteFontFace,
    emSize: f32,
    ppdip: f32,
    transform: *const DWRITE_MATRIX,
    use_gdi_natural: BOOL,
    is_sideways: BOOL,
    is_rtl: BOOL,
    analysis: *const DWRITE_SCRIPT_ANALYSIS,
    locale: *const WCHAR,
    features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES,
    feature_range_lengths: *const UINT32,
    feature_ranges: UINT32,
    advances: *mut f32,
    offsets: *mut DWRITE_GLYPH_OFFSET,
) -> HRESULT {
    let mut scriptprops: *const dwritescript_properties = core::ptr::null();
    let mut context: scriptshaping_context = core::mem::zeroed();
    let mut measuring_mode: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE_NATURAL;
    let mut font_obj: *mut dwrite_fontface = core::ptr::null_mut();
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;

    WINE_TRACE!("%s, %p, %p, %u, %p, %p, %u, %p, %.2f, %.2f, %p, %d, %d, %d, %s, %s, %p, %p, %u, %p, %p.\n", debugstr_wn(text, text_len as ::core::ffi::c_int), clustermap, text_props, text_len, glyphs, glyph_props, glyph_count, fontface, emSize as ::core::ffi::c_double, ppdip as ::core::ffi::c_double, transform, use_gdi_natural, is_sideways, is_rtl, debugstr_sa_script((*analysis).script), debugstr_w(locale), features, feature_range_lengths, feature_ranges, advances, offsets);

    analyzer_dump_user_features(features, feature_range_lengths, feature_ranges);

    if glyph_count == 0 {
        return S_OK;
    }

    font_obj = unsafe_impl_from_IDWriteFontFace(fontface);

    measuring_mode = (if use_gdi_natural != 0 {
        DWRITE_MEASURING_MODE_GDI_NATURAL
    } else {
        DWRITE_MEASURING_MODE_GDI_CLASSIC
    }) as DWRITE_MEASURING_MODE;

    i = 0;
    while i < glyph_count {
        if (*glyph_props.offset(i as isize)).isZeroWidthSpace() != 0 {
            *advances.offset(i as isize) = 0.0f32;
        } else {
            *advances.offset(i as isize) = fontface_get_scaled_design_advance(
                font_obj,
                measuring_mode,
                emSize,
                ppdip,
                transform,
                *glyphs.offset(i as isize),
                is_sideways,
            );
        }
        (*offsets.offset(i as isize)).advanceOffset = 0.0f32 as FLOAT;
        (*offsets.offset(i as isize)).ascenderOffset = 0.0f32 as FLOAT;
        i = i.wrapping_add(1);
    }

    context.cache = fontface_get_shaping_cache(font_obj);
    context.script =
        (if (*analysis).script as ::core::ffi::c_int > Script_LastId as ::core::ffi::c_int {
            Script_Unknown as ::core::ffi::c_int
        } else {
            (*analysis).script as ::core::ffi::c_int
        }) as ::core::ffi::c_uint;
    context.text = text;
    context.length = text_len as ::core::ffi::c_uint;
    context.is_rtl = is_rtl;
    context.is_sideways = is_sideways;
    context.u.pos.glyphs = glyphs;
    context.u.pos.glyph_props = glyph_props;
    context.u.pos.text_props = text_props;
    context.u.pos.clustermap = clustermap;
    context.glyph_count = glyph_count as ::core::ffi::c_uint;
    context.emsize = emSize * ppdip;
    context.measuring_mode = measuring_mode;
    context.advances = advances;
    context.offsets = offsets;
    context.language_tag = get_opentype_language(locale);
    context.user_features.features = features;
    context.user_features.range_lengths = feature_range_lengths as *const ::core::ffi::c_uint;
    context.user_features.range_count = feature_ranges as ::core::ffi::c_uint;
    context.glyph_infos = calloc(
        glyph_count as size_t,
        core::mem::size_of::<shaping_glyph_info>() as size_t,
    ) as *mut shaping_glyph_info;
    context.table = core::ptr::addr_of_mut!((*context.cache).gpos);

    'failed: {
        if context.glyph_infos.is_null() {
            hr = E_OUTOFMEMORY;
            break 'failed;
        }

        scriptprops = (core::ptr::addr_of!(dwritescripts_properties) as *const dwritescript_properties)
            .offset(context.script as isize) as *const dwritescript_properties;
        hr = shape_get_positions(
            core::ptr::addr_of_mut!(context),
            core::ptr::addr_of!((*scriptprops).scripttags) as *const ::core::ffi::c_uint,
        );
    }

    free(context.glyph_infos as *mut ::core::ffi::c_void);

    return hr;
}

unsafe extern "C" fn apply_cluster_spacing(
    mut leading_spacing: f32,
    mut trailing_spacing: f32,
    mut min_advance_width: f32,
    mut start: u32,
    mut end: u32,
    mut advances: *const f32,
    mut offsets: *const DWRITE_GLYPH_OFFSET,
    mut glyph_props: *const DWRITE_SHAPING_GLYPH_PROPERTIES,
    mut modified_advances: *mut f32,
    mut modified_offsets: *mut DWRITE_GLYPH_OFFSET,
) -> HRESULT {
    let mut reduced: BOOL = (leading_spacing < 0.0f32 || trailing_spacing < 0.0f32) as i32;
    let mut first_spacing: u32 = 0;
    let mut last_spacing: u32 = 0;
    let mut i: u32 = 0;
    let mut advance: f32 = 0.0f32;
    let mut origin: f32 = 0.0f32;
    let mut deltas: *mut f32 = core::ptr::null_mut::<f32>();
    let mut is_spacing_cluster: BOOL = (FALSE) as BOOL;
    if modified_advances != advances as *mut f32 {
        memcpy(
            modified_advances.offset(start as isize) as *mut core::ffi::c_void,
            advances.offset(start as isize) as *const core::ffi::c_void,
            (end.wrapping_sub(start).wrapping_add(1) as size_t)
                .wrapping_mul(core::mem::size_of::<f32>() as size_t),
        );
    }
    if modified_offsets != offsets as *mut DWRITE_GLYPH_OFFSET {
        memcpy(
            modified_offsets.offset(start as isize) as *mut core::ffi::c_void,
            offsets.offset(start as isize) as *const core::ffi::c_void,
            (end.wrapping_sub(start).wrapping_add(1) as size_t)
                .wrapping_mul(core::mem::size_of::<DWRITE_GLYPH_OFFSET>() as size_t),
        );
    }
    first_spacing = start;
    while first_spacing <= end {
        is_spacing_cluster = ((*glyph_props.offset(first_spacing as isize)).isZeroWidthSpace() == 0)
            as i32;
        if is_spacing_cluster != 0 {
            break;
        }
        first_spacing = first_spacing.wrapping_add(1);
    }
    if is_spacing_cluster == 0 {
        return S_OK;
    }
    last_spacing = end;
    while last_spacing >= start {
        if (*glyph_props.offset(last_spacing as isize)).isZeroWidthSpace() == 0 {
            break;
        }
        last_spacing = last_spacing.wrapping_sub(1);
    }
    deltas = calloc(
        end.wrapping_sub(start).wrapping_add(1) as size_t,
        core::mem::size_of::<f32>() as size_t,
    ) as *mut f32;
    if deltas.is_null() {
        return E_OUTOFMEMORY;
    }
    origin = (*offsets.offset(start as isize)).advanceOffset as f32;
    i = start;
    advance = 0.0f32;
    while i <= end {
        let mut cur: f32 = advance + (*offsets.offset(i as isize)).advanceOffset as f32;
        *deltas.offset(i.wrapping_sub(start) as isize) = cur - origin;
        advance += *advances.offset(i as isize);
        origin = cur;
        i = i.wrapping_add(1);
    }
    if leading_spacing < 0.0f32 {
        advance += leading_spacing;
        *modified_advances.offset(first_spacing as isize) += leading_spacing;
        (*modified_offsets.offset(first_spacing as isize)).advanceOffset += leading_spacing;
    }
    if trailing_spacing < 0.0f32 {
        advance += trailing_spacing;
        *modified_advances.offset(last_spacing as isize) += trailing_spacing;
    }
    advance = min_advance_width - advance;
    if advance > 0.0f32 {
        let mut half: f32 = advance / 2.0f32;
        if reduced == 0 {
            *modified_advances.offset(first_spacing as isize) += half;
            *modified_advances.offset(last_spacing as isize) += half;
            (*modified_offsets.offset(first_spacing as isize)).advanceOffset += half;
        } else if leading_spacing < 0.0f32 && trailing_spacing < 0.0f32 {
            *modified_advances.offset(first_spacing as isize) += half;
            *modified_advances.offset(last_spacing as isize) += half;
            (*modified_offsets.offset(first_spacing as isize)).advanceOffset += half;
        } else if leading_spacing < 0.0f32 {
            *modified_advances.offset(first_spacing as isize) += advance;
            (*modified_offsets.offset(first_spacing as isize)).advanceOffset += advance;
        } else {
            *modified_advances.offset(last_spacing as isize) += advance;
        }
    }
    if leading_spacing > 0.0f32 {
        *modified_advances.offset(first_spacing as isize) += leading_spacing;
        (*modified_offsets.offset(first_spacing as isize)).advanceOffset += leading_spacing;
    }
    if trailing_spacing > 0.0f32 {
        *modified_advances.offset(last_spacing as isize) += trailing_spacing;
    }
    i = first_spacing;
    while i > start {
        let mut cur_0: u32 = i.wrapping_sub(1);
        (*modified_offsets.offset(cur_0 as isize)).advanceOffset =
            *modified_advances.offset(cur_0 as isize)
                + (*modified_offsets.offset(i as isize)).advanceOffset as f32
                - *deltas.offset(i.wrapping_sub(start) as isize);
        i = i.wrapping_sub(1);
    }
    i = first_spacing.wrapping_add(1);
    while i <= end {
        (*modified_offsets.offset(i as isize)).advanceOffset =
            *deltas.offset(i.wrapping_sub(start) as isize)
                + (*modified_offsets.offset(i.wrapping_sub(1) as isize))
                    .advanceOffset as f32
                - *modified_advances.offset(i.wrapping_sub(1) as isize);
        i = i.wrapping_add(1);
    }
    free(deltas as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn get_cluster_length(clustermap: *const UINT16, mut start: UINT32, text_len: UINT32) -> UINT32 {
    let g: UINT16 = *clustermap.offset(start as isize);
    let mut length: UINT32 = 1;

    while start < text_len.wrapping_sub(1) && {
        start = start.wrapping_add(1);
        *clustermap.offset(start as isize) == g
    } {
        length = length.wrapping_add(1);
    }
    return length;
}

unsafe extern "system" fn dwritetextanalyzer1_ApplyCharacterSpacing(
    iface: *mut IDWriteTextAnalyzer2,
    leading_spacing: FLOAT,
    trailing_spacing: FLOAT,
    min_advance_width: FLOAT,
    len: UINT32,
    glyph_count: UINT32,
    clustermap: *const UINT16,
    advances: *const FLOAT,
    offsets: *const DWRITE_GLYPH_OFFSET,
    props: *const DWRITE_SHAPING_GLYPH_PROPERTIES,
    modified_advances: *mut FLOAT,
    modified_offsets: *mut DWRITE_GLYPH_OFFSET,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("%.2f, %.2f, %.2f, %u, %u, %p, %p, %p, %p, %p, %p.\n", leading_spacing as ::core::ffi::c_double, trailing_spacing as ::core::ffi::c_double, min_advance_width as ::core::ffi::c_double, len, glyph_count, clustermap, advances, offsets, props, modified_advances, modified_offsets);
    if min_advance_width < 0.0f32 {
        if modified_advances != advances as *mut FLOAT {
            memset(
                modified_advances as *mut ::core::ffi::c_void,
                0,
                (glyph_count as usize).wrapping_mul(::core::mem::size_of::<FLOAT>() as usize),
            );
        }
        return E_INVALIDARG;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < len {
        let mut length: ::core::ffi::c_uint =
            get_cluster_length(clustermap, i as UINT32, len) as ::core::ffi::c_uint;
        let mut start: ::core::ffi::c_uint = 0;
        let mut end: ::core::ffi::c_uint = 0;
        start = *clustermap.offset(i as isize) as ::core::ffi::c_uint;
        end = (if i.wrapping_add(length) < len {
            *clustermap.offset(i.wrapping_add(length) as isize) as UINT32
        } else {
            glyph_count
        }) as ::core::ffi::c_uint;
        apply_cluster_spacing(
            leading_spacing as ::core::ffi::c_float,
            trailing_spacing as ::core::ffi::c_float,
            min_advance_width as ::core::ffi::c_float,
            start,
            end.wrapping_sub(1 as ::core::ffi::c_uint),
            advances as *const ::core::ffi::c_float,
            offsets,
            props,
            modified_advances as *mut ::core::ffi::c_float,
            modified_offsets,
        );
        i = i.wrapping_add(length);
    }
    return S_OK;
}

unsafe extern "system" fn dwritetextanalyzer1_GetBaseline(
    iface: *mut IDWriteTextAnalyzer2,
    fontface: *mut IDWriteFontFace,
    mut baseline: DWRITE_BASELINE,
    vertical: BOOL,
    is_simulation_allowed: BOOL,
    sa: DWRITE_SCRIPT_ANALYSIS,
    localeName: *const WCHAR,
    baseline_coord: *mut INT32,
    exists: *mut BOOL,
) -> HRESULT {
    let mut font_obj: *mut dwrite_fontface = core::ptr::null_mut();
    let mut metrics: *const DWRITE_FONT_METRICS1 = core::ptr::null();

    *exists = (FALSE as i32);
    *baseline_coord = 0;

    if (baseline as u32) == DWRITE_BASELINE_DEFAULT {
        baseline = (if vertical != 0 { DWRITE_BASELINE_CENTRAL } else { DWRITE_BASELINE_ROMAN }) as DWRITE_BASELINE;
    }

    if (baseline as u32) > DWRITE_BASELINE_MAXIMUM {
        return E_INVALIDARG;
    }

    /* TODO: fetch BASE table data if available. */

    if *exists == 0 && is_simulation_allowed != 0 {
        font_obj = unsafe_impl_from_IDWriteFontFace(fontface);
        metrics = core::ptr::addr_of!((*font_obj).metrics);

        match baseline as u32 {
            DWRITE_BASELINE_ROMAN => {
                *baseline_coord = (if vertical != 0 {
                    (*metrics).descent as i32
                } else {
                    0
                }) as INT32;
            }
            DWRITE_BASELINE_CENTRAL => {
                *baseline_coord = (if vertical != 0 {
                    ((*metrics).ascent as i32 + (*metrics).descent as i32) / 2
                } else {
                    -((*metrics).ascent as i32 - (*metrics).descent as i32) / 2
                }) as INT32;
            }
            DWRITE_BASELINE_MATH => {
                *baseline_coord = (if vertical != 0 {
                    ((*metrics).ascent as i32 + (*metrics).descent as i32) / 2
                } else {
                    -((*metrics).ascent as i32 + (*metrics).descent as i32) / 2
                }) as INT32;
            }
            DWRITE_BASELINE_HANGING => {
                /* FIXME: this one isn't accurate, but close. */
                *baseline_coord = (if vertical != 0 {
                    (*metrics).capHeight as i32 * 6 / 7
                        + (*metrics).descent as i32
                } else {
                    (*metrics).capHeight as i32 * 6 / 7
                }) as INT32;
            }
            DWRITE_BASELINE_IDEOGRAPHIC_BOTTOM | DWRITE_BASELINE_MINIMUM => {
                *baseline_coord = (if vertical != 0 {
                    0
                } else {
                    (*metrics).descent as i32
                }) as INT32;
            }
            DWRITE_BASELINE_IDEOGRAPHIC_TOP | DWRITE_BASELINE_MAXIMUM => {
                *baseline_coord = (if vertical != 0 {
                    (*metrics).ascent as i32 + (*metrics).descent as i32
                } else {
                    -((*metrics).ascent as i32)
                }) as INT32;
            }
            _ => {}
        }
    }

    return S_OK;
}
unsafe extern "system" fn dwritetextanalyzer1_AnalyzeVerticalGlyphOrientation(
    iface: *mut IDWriteTextAnalyzer2,
    source: *mut IDWriteTextAnalysisSource1,
    text_pos: UINT32,
    len: UINT32,
    sink: *mut IDWriteTextAnalysisSink1,
) -> HRESULT {
    // FIXME("(%p %u %u %p): stub\n", source, text_pos, len, sink);
    E_NOTIMPL
}

unsafe extern "system" fn dwritetextanalyzer1_GetGlyphOrientationTransform(
    iface: *mut IDWriteTextAnalyzer2,
    angle: DWRITE_GLYPH_ORIENTATION_ANGLE,
    is_sideways: BOOL,
    transform: *mut DWRITE_MATRIX,
) -> HRESULT {
    return IDWriteTextAnalyzer2_GetGlyphOrientationTransform(iface, angle, is_sideways, 0.0f32, 0.0f32, transform);
}

unsafe extern "system" fn dwritetextanalyzer1_GetScriptProperties(
    iface: *mut IDWriteTextAnalyzer2,
    sa: DWRITE_SCRIPT_ANALYSIS,
    props: *mut DWRITE_SCRIPT_PROPERTIES,
) -> HRESULT {
    if sa.script as core::ffi::c_int > Script_LastId as core::ffi::c_int {
        return E_INVALIDARG;
    }
    *props = dwritescripts_properties[sa.script as usize].props;
    return S_OK;
}

unsafe extern "C" fn is_simple_script(mut script: UINT16) -> BOOL {
    match script as i32 {
        // Script_Unknown through Script_Ugaritic (simple scripts)
        0 | 1 | 2 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 13 | 14 | 16 | 17 | 19 | 20 | 21 | 22 | 25
        | 27 | 28 | 29 | 30 | 33 | 35 | 37 | 38 | 39 | 40 | 41 | 42 | 44 | 45 | 46 | 49 | 50
        | 51 | 52 | 53 | 54 | 55 | 57 | 58 | 64 | 65 | 67 | 68 | 72 | 73 | 75 | 76 | 77 | 79
        | 80 | 82 | 83 | 85 | 86 | 93 => return (TRUE as i32),
        _ => return (FALSE as i32),
    }
}

unsafe extern "C" fn is_char_from_simple_script(c: WCHAR) -> BOOL {
    if IS_HIGH_SURROGATE!(c) != 0 || IS_LOW_SURROGATE!(c) != 0 ||
            // LRM, RLM, LRE, RLE, PDF, LRO, RLO
            c == 0x200e || c == 0x200f || (c >= 0x202a && c <= 0x202e)
    {
        return (FALSE) as BOOL;
    }

    return is_simple_script(get_char_script((c) as UINT32));
}

unsafe extern "system" fn dwritetextanalyzer1_GetTextComplexity(
    iface: *mut IDWriteTextAnalyzer2,
    text: *const WCHAR,
    len: UINT32,
    face: *mut IDWriteFontFace,
    is_simple: *mut BOOL,
    len_read: *mut UINT32,
    indices: *mut UINT16,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut i: ::core::ffi::c_int = 0;

    *is_simple = (FALSE as i32);
    *len_read = 0;

    if face.is_null() {
        return E_INVALIDARG;
    }

    if len == 0 {
        *is_simple = (TRUE as i32);
        return S_OK;
    }

    *is_simple = (*text.offset(0 as isize) != 0
        && is_char_from_simple_script(*text.offset(0 as isize)) != 0) as BOOL;
    i = 1;
    while (i as UINT32) < len && *text.offset(i as isize) != 0 {
        if is_char_from_simple_script(*text.offset(i as isize)) != 0 {
            if *is_simple == 0 {
                break;
            }
        } else {
            *is_simple = (FALSE as i32);
        }
        i += 1;
    }

    *len_read = i as UINT32;

    if *is_simple != 0 && !indices.is_null() {
        let mut codepoints: *mut UINT32 = ::core::ptr::null_mut::<UINT32>();

        codepoints = calloc(
            *len_read as usize,
            ::core::mem::size_of::<UINT32>(),
        ) as *mut UINT32;
        if codepoints.is_null() {
            return E_OUTOFMEMORY;
        }

        i = 0;
        while (i as UINT32) < *len_read {
            *codepoints.offset(i as isize) = *text.offset(i as isize) as UINT32;
            i += 1;
        }

        hr = IDWriteFontFace_GetGlyphIndices(face, codepoints, *len_read, indices);
        free(codepoints as *mut ::core::ffi::c_void);
    }

    return hr;
}
unsafe extern "system" fn dwritetextanalyzer1_GetJustificationOpportunities(
    iface: *mut IDWriteTextAnalyzer2,
    face: *mut IDWriteFontFace,
    font_em_size: FLOAT,
    sa: DWRITE_SCRIPT_ANALYSIS,
    length: UINT32,
    glyph_count: UINT32,
    text: *const WCHAR,
    clustermap: *const UINT16,
    prop: *const DWRITE_SHAPING_GLYPH_PROPERTIES,
    jo: *mut DWRITE_JUSTIFICATION_OPPORTUNITY,
) -> HRESULT {
    // FIXME("(%p %.2f %u %u %u %s %p %p %p): stub\n", face, font_em_size, sa.script, length, glyph_count, debugstr_wn(text, length), clustermap, prop, jo);
    E_NOTIMPL
}
unsafe extern "system" fn dwritetextanalyzer1_JustifyGlyphAdvances(
    iface: *mut IDWriteTextAnalyzer2,
    width: FLOAT,
    glyph_count: UINT32,
    jo: *const DWRITE_JUSTIFICATION_OPPORTUNITY,
    advances: *const FLOAT,
    offsets: *const DWRITE_GLYPH_OFFSET,
    justifiedadvances: *mut FLOAT,
    justifiedoffsets: *mut DWRITE_GLYPH_OFFSET,
) -> HRESULT {
    // FIXME("(%.2f %u %p %p %p %p %p): stub\n", width, glyph_count, jo, advances, offsets, justifiedadvances, justifiedoffsets);
    E_NOTIMPL
}
unsafe extern "system" fn dwritetextanalyzer1_GetJustifiedGlyphs(
    iface: *mut IDWriteTextAnalyzer2,
    face: *mut IDWriteFontFace,
    font_em_size: FLOAT,
    sa: DWRITE_SCRIPT_ANALYSIS,
    length: UINT32,
    glyph_count: UINT32,
    max_glyphcount: UINT32,
    clustermap: *const UINT16,
    indices: *const UINT16,
    advances: *const FLOAT,
    justifiedadvances: *const FLOAT,
    justifiedoffsets: *const DWRITE_GLYPH_OFFSET,
    prop: *const DWRITE_SHAPING_GLYPH_PROPERTIES,
    actual_count: *mut UINT32,
    modified_clustermap: *mut UINT16,
    modified_indices: *mut UINT16,
    modified_advances: *mut FLOAT,
    modified_offsets: *mut DWRITE_GLYPH_OFFSET,
) -> HRESULT {
    // FIXME("(%p %.2f %u %u %u %u %p %p %p %p %p %p %p %p %p %p %p): stub\n", face, font_em_size, sa.script, length, glyph_count, max_glyphcount, clustermap, indices, advances, justifiedadvances, justifiedoffsets, prop, actual_count, modified_clustermap, modified_indices, modified_advances, modified_offsets);
    E_NOTIMPL
}

unsafe extern "system" fn dwritetextanalyzer2_GetGlyphOrientationTransform(iface: *mut IDWriteTextAnalyzer2, mut angle: DWRITE_GLYPH_ORIENTATION_ANGLE, is_sideways: BOOL, originX: FLOAT, originY: FLOAT, m: *mut DWRITE_MATRIX) -> HRESULT {
    static transforms: [DWRITE_MATRIX; 4] = [
        DWRITE_MATRIX { m11: 1.0f32, m12: 0.0f32, m21: 0.0f32, m22: 1.0f32, dx: 0.0f32, dy: 0.0f32 },
        DWRITE_MATRIX { m11: 0.0f32, m12: 1.0f32, m21: -1.0f32, m22: 0.0f32, dx: 0.0f32, dy: 0.0f32 },
        DWRITE_MATRIX { m11: -1.0f32, m12: 0.0f32, m21: 0.0f32, m22: -1.0f32, dx: 0.0f32, dy: 0.0f32 },
        DWRITE_MATRIX { m11: 0.0f32, m12: -1.0f32, m21: 1.0f32, m22: 0.0f32, dx: 0.0f32, dy: 0.0f32 },
    ];

    if (angle as UINT32) > DWRITE_GLYPH_ORIENTATION_ANGLE_270_DEGREES {
        memset(m as *mut core::ffi::c_void, 0, core::mem::size_of::<DWRITE_MATRIX>() as size_t);
        return E_INVALIDARG;
    }

    /* for sideways case simply rotate 90 degrees more */
    if is_sideways != 0 {
        match angle as UINT32 {
            DWRITE_GLYPH_ORIENTATION_ANGLE_0_DEGREES => {
                angle = DWRITE_GLYPH_ORIENTATION_ANGLE_90_DEGREES;
            }
            DWRITE_GLYPH_ORIENTATION_ANGLE_90_DEGREES => {
                angle = DWRITE_GLYPH_ORIENTATION_ANGLE_180_DEGREES;
            }
            DWRITE_GLYPH_ORIENTATION_ANGLE_180_DEGREES => {
                angle = DWRITE_GLYPH_ORIENTATION_ANGLE_270_DEGREES;
            }
            DWRITE_GLYPH_ORIENTATION_ANGLE_270_DEGREES => {
                angle = DWRITE_GLYPH_ORIENTATION_ANGLE_0_DEGREES;
            }
            _ => {}
        }
    }

    *m = transforms[angle as usize];

    /* shift components represent transform necessary to get from original point to
       rotated one in new coordinate system */
    if (originX != 0.0f32 || originY != 0.0f32) && (angle as UINT32) != DWRITE_GLYPH_ORIENTATION_ANGLE_0_DEGREES {
        (*m).dx = originX - ((*m).m11 * originX + (*m).m21 * originY);
        (*m).dy = originY - ((*m).m12 * originX + (*m).m22 * originY);
    }

    return S_OK;
}
unsafe extern "system" fn dwritetextanalyzer2_GetTypographicFeatures(
    iface: *mut IDWriteTextAnalyzer2,
    fontface: *mut IDWriteFontFace,
    sa: DWRITE_SCRIPT_ANALYSIS,
    locale: *const WCHAR,
    max_tagcount: UINT32,
    actual_tagcount: *mut UINT32,
    tags: *mut DWRITE_FONT_FEATURE_TAG,
) -> HRESULT {
    let mut context: scriptshaping_context = core::mem::zeroed::<scriptshaping_context>();
    let mut props: *const dwritescript_properties = core::ptr::null::<dwritescript_properties>();
    let mut font_obj: *mut dwrite_fontface = core::ptr::null_mut::<dwrite_fontface>();

    WINE_TRACE!("%p, %p, %u, %s, %u, %p, %p.\n", iface, fontface, sa.script as ::core::ffi::c_int, debugstr_w(locale), max_tagcount, actual_tagcount, tags);

    if sa.script as ::core::ffi::c_int > Script_LastId as ::core::ffi::c_int {
        return E_INVALIDARG;
    }

    font_obj = unsafe_impl_from_IDWriteFontFace(fontface);
    context.cache = fontface_get_shaping_cache(font_obj);
    context.language_tag = get_opentype_language(locale);
    props = (core::ptr::addr_of!(dwritescripts_properties) as *const dwritescript_properties)
        .offset(sa.script as isize) as *const dwritescript_properties;

    return shape_get_typographic_features(
        core::ptr::addr_of_mut!(context),
        core::ptr::addr_of!((*props).scripttags) as *const ::core::ffi::c_uint,
        max_tagcount as ::core::ffi::c_uint,
        actual_tagcount as *mut ::core::ffi::c_uint,
        tags,
    );
}

unsafe extern "system" fn dwritetextanalyzer2_CheckTypographicFeature(iface: *mut IDWriteTextAnalyzer2, fontface: *mut IDWriteFontFace, sa: DWRITE_SCRIPT_ANALYSIS, locale: *const WCHAR, feature: DWRITE_FONT_FEATURE_TAG, glyph_count: UINT32, glyphs: *const UINT16, feature_applies: *mut UINT8) -> HRESULT {
    let mut context: scriptshaping_context = core::mem::zeroed();
    let mut props: *const dwritescript_properties;
    let mut font_obj: *mut dwrite_fontface;
    let mut hr: HRESULT;

    if (sa.script) as u32 > Script_LastId {
        return E_INVALIDARG;
    }

    font_obj = unsafe_impl_from_IDWriteFontFace(fontface);

    context.cache = fontface_get_shaping_cache(font_obj);
    context.language_tag = get_opentype_language(locale);
    context.glyph_infos = calloc(glyph_count as size_t, core::mem::size_of::<shaping_glyph_info>() as size_t) as *mut shaping_glyph_info;
    if context.glyph_infos.is_null() {
        return E_OUTOFMEMORY;
    }

    props = (core::ptr::addr_of!(dwritescripts_properties) as *const dwritescript_properties).offset(sa.script as isize);

    hr = shape_check_typographic_feature(core::ptr::addr_of_mut!(context), core::ptr::addr_of!((*props).scripttags) as *const UINT32, feature, glyph_count, glyphs, feature_applies);

    free(context.glyph_infos as *mut core::ffi::c_void);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn get_text_analyzer() -> *mut IDWriteTextAnalyzer2 {
    return core::ptr::addr_of_mut!(textanalyzer);
}

unsafe extern "system" fn dwritenumbersubstitution_QueryInterface(iface: *mut IDWriteNumberSubstitution, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteNumberSubstitution)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteNumberSubstitution_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritenumbersubstitution_AddRef(iface: *mut IDWriteNumberSubstitution) -> ULONG {
    let object: *mut dwrite_numbersubstitution = impl_from_IDWriteNumberSubstitution(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*object).refcount) as *mut LONG) as ULONG;

    return refcount;
}
unsafe extern "system" fn dwritenumbersubstitution_Release(iface: *mut IDWriteNumberSubstitution) -> ULONG {
    let object: *mut dwrite_numbersubstitution = impl_from_IDWriteNumberSubstitution(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*object).refcount) as *mut i32) as ULONG;

    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);

    if refcount == 0 {
        free((*object).locale as *mut core::ffi::c_void);
        free(object as *mut core::ffi::c_void);
    }

    return refcount;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDWriteNumberSubstitution(
    iface: *mut IDWriteNumberSubstitution,
) -> *mut dwrite_numbersubstitution {
    if iface.is_null() || (*iface).lpVtbl != &raw const numbersubstitutionvtbl {
        return core::ptr::null_mut();
    }
    return (iface as *mut u8).sub(core::mem::offset_of!(dwrite_numbersubstitution, IDWriteNumberSubstitution_iface))
        as *mut dwrite_numbersubstitution;
}
#[no_mangle]
pub unsafe extern "C" fn create_numbersubstitution(mut method: DWRITE_NUMBER_SUBSTITUTION_METHOD, mut locale: *const WCHAR, mut ignore_user_override: BOOL, mut ret: *mut *mut IDWriteNumberSubstitution) -> HRESULT {
    let mut substitution: *mut dwrite_numbersubstitution =
        ::core::ptr::null_mut::<dwrite_numbersubstitution>();
    *ret = ::core::ptr::null_mut::<IDWriteNumberSubstitution>();
    if method as UINT32 > DWRITE_NUMBER_SUBSTITUTION_METHOD_TRADITIONAL as UINT32 {
        return E_INVALIDARG;
    }
    if method as ::core::ffi::c_uint != DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE as ::core::ffi::c_uint
        && IsValidLocaleName(locale as LPCWSTR) == 0
    {
        return E_INVALIDARG;
    }
    substitution = calloc(
        1 as size_t,
        ::core::mem::size_of::<dwrite_numbersubstitution>() as size_t,
    ) as *mut dwrite_numbersubstitution;
    if substitution.is_null() {
        return E_OUTOFMEMORY;
    }
    (*substitution).IDWriteNumberSubstitution_iface.lpVtbl = &raw const numbersubstitutionvtbl;
    (*substitution).refcount = 1 as LONG;
    (*substitution).ignore_user_override = ignore_user_override;
    (*substitution).method = method;
    (*substitution).locale = wcsdup(locale as *const wchar_t) as *mut WCHAR;
    if !locale.is_null() && (*substitution).locale.is_null() {
        free(substitution as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    *ret = &raw mut (*substitution).IDWriteNumberSubstitution_iface;
    return S_OK;
}

unsafe extern "system" fn fontfallback_QueryInterface(iface: *mut IDWriteFontFallback1, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteFontFallback1)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteFontFallback)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteFontFallback1_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn fontfallback_AddRef(iface: *mut IDWriteFontFallback1) -> ULONG {
    let mut fallback: *mut dwrite_fontfallback = impl_from_IDWriteFontFallback1(iface);
    WINE_TRACE!("%p.\n", iface);
    return IDWriteFactory7_AddRef((*fallback).factory);
}
unsafe extern "system" fn fontfallback_Release(iface: *mut IDWriteFontFallback1) -> ULONG {
    let fallback: *mut dwrite_fontfallback = impl_from_IDWriteFontFallback1(iface);

    return IDWriteFactory7_Release((*fallback).factory);
}

unsafe extern "C" fn fallback_is_uvs(context: *const text_source_context) -> BOOL {
    if (*context).ch >= 0x180b && (*context).ch <= 0x180d {
        return (TRUE) as BOOL;
    }
    if (*context).ch >= 0xfe00 && (*context).ch <= 0xfe0f {
        return (TRUE) as BOOL;
    }
    if (*context).ch >= 0xe0100 && (*context).ch <= 0xe01ef {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn fallback_font_get_supported_length(mut font: *mut IDWriteFont3, mut source: *mut IDWriteTextAnalysisSource, mut position: UINT32, mut length: UINT32) -> UINT32 {
    let mut context: text_source_context = core::mem::zeroed();
    let mut mapped: UINT32 = 0;

    text_source_context_init(core::ptr::addr_of_mut!(context), source, position, length);
    while text_source_get_next_u32_char(core::ptr::addr_of_mut!(context)) == 0 {
        /* Ignore selectors that are not leading. */
        if mapped == 0 || fallback_is_uvs(core::ptr::addr_of!(context)) == 0 {
            if IDWriteFont3_HasCharacter(font, context.ch) == 0 {
                break;
            }
        }
        mapped = mapped.wrapping_add(text_source_get_char_length(core::ptr::addr_of!(context)));
    }

    return mapped;
}

unsafe extern "C" fn fallback_map_characters(
    fallback: *const dwrite_fontfallback,
    source: *mut IDWriteTextAnalysisSource,
    position: UINT32,
    text_length: UINT32,
    weight: DWRITE_FONT_WEIGHT,
    style: DWRITE_FONT_STYLE,
    stretch: DWRITE_FONT_STRETCH,
    ret_font: *mut *mut IDWriteFont,
    ret_length: *mut UINT32,
    scale: *mut f32,
) -> HRESULT {
    let mut mapping: *const fallback_mapping = core::ptr::null();
    let mut context: text_source_context = core::mem::zeroed();
    let mut data: *const fallback_data;
    let mut locale_name: *const u16 = core::ptr::null();
    let mut locale: *mut fallback_locale;
    let mut i: UINT32;
    let mut length: UINT32 = 0;
    let mut mapped: UINT32;
    let mut font: *mut IDWriteFont3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    /* ~0u is a marker for system fallback data */
    data = if (*fallback).data.count == SYSTEM_FALLBACK_COUNT {
        &raw const system_fallback
    } else {
        &raw const (*fallback).data
    };

    /* We will try to map as much of given input as GetLocaleName() says. It's assumed that returned length covers
       whole span of characters set with that locale, so callback is only used once. */
    hr = IDWriteTextAnalysisSource_GetLocaleName(source, position, &raw mut length, &raw mut locale_name);
    if hr < 0 {
        return hr;
    }

    length = if length != 0 {
        min!(length, text_length)
    } else {
        text_length
    };
    if locale_name.is_null() {
        locale_name = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }

    /* Lookup locale entry once, if specific locale is missing neutral one will be returned. */
    locale = font_fallback_get_locale(&raw const (*data).locales, locale_name, true);

    hr = text_source_context_init(&raw mut context, source, position, length);
    if hr < 0 {
        return hr;
    }

    /* Find a mapping for given locale. */
    text_source_get_next_u32_char(&raw mut context);
    mapping = find_fallback_mapping(data, locale, context.ch);
    mapped = text_source_get_char_length(&raw mut context);
    while text_source_get_next_u32_char(&raw mut context) == 0 {
        if find_fallback_mapping(data, locale, context.ch) != mapping {
            break;
        }
        mapped = mapped.wrapping_add(text_source_get_char_length(&raw mut context));
    }

    if mapping.is_null() {
        *ret_font = core::ptr::null_mut();
        *ret_length = mapped;

        return S_OK;
    }

    /* Go through families in the mapping, use first family that supports some of the input. */
    i = 0;
    while i < (*mapping).families_count {
        if create_matching_font(
            if !(*mapping).collection.is_null() {
                (*mapping).collection
            } else {
                (*fallback).systemcollection
            },
            *(*mapping).families.offset(i as isize),
            weight,
            style,
            stretch,
            &raw const IID_IDWriteFont3,
            &raw mut font as *mut *mut core::ffi::c_void,
        ) >= 0
        {
            *ret_length = fallback_font_get_supported_length(font, source, position, mapped);
            if *ret_length == 0 {
                IDWriteFont3_Release(font);
                i = i.wrapping_add(1);
                continue;
            }

            *ret_font = font as *mut IDWriteFont;
            *scale = (*mapping).scale;

            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    /* Mapping was found, but either font couldn't be created or there's no font that supports given input. */
    *ret_font = core::ptr::null_mut();
    *ret_length = length;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_matching_font(collection: *mut IDWriteFontCollection, name: *const WCHAR, weight: DWRITE_FONT_WEIGHT, style: DWRITE_FONT_STYLE, stretch: DWRITE_FONT_STRETCH, riid: *const IID, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut family: *mut IDWriteFontFamily = core::ptr::null_mut();
    let mut exists: BOOL = (FALSE) as BOOL;
    let mut font: *mut IDWriteFont = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut i: UINT32 = 0;

    *obj = core::ptr::null_mut();

    hr = IDWriteFontCollection_FindFamilyName(
        collection,
        name,
        core::ptr::addr_of_mut!(i),
        core::ptr::addr_of_mut!(exists),
    );
    if hr < 0 {
        return hr;
    }

    if exists == 0 {
        return E_FAIL;
    }

    hr = IDWriteFontCollection_GetFontFamily(collection, i, core::ptr::addr_of_mut!(family));
    if hr < 0 {
        return hr;
    }

    hr = IDWriteFontFamily_GetFirstMatchingFont(
        family,
        weight,
        stretch,
        style,
        core::ptr::addr_of_mut!(font),
    );
    IDWriteFontFamily_Release(family);

    if hr >= 0 {
        hr = IDWriteFont_QueryInterface(font, riid, obj);
        IDWriteFont_Release(font);
    }

    return hr;
}

unsafe extern "system" fn fontfallback_MapCharacters(
    mut iface: *mut IDWriteFontFallback1,
    mut source: *mut IDWriteTextAnalysisSource,
    mut position: UINT32,
    mut length: UINT32,
    mut basecollection: *mut IDWriteFontCollection,
    mut basefamily: *const WCHAR,
    mut weight: DWRITE_FONT_WEIGHT,
    mut style: DWRITE_FONT_STYLE,
    mut stretch: DWRITE_FONT_STRETCH,
    mut mapped_length: *mut UINT32,
    mut ret_font: *mut *mut IDWriteFont,
    mut scale: *mut ::core::ffi::c_float,
) -> HRESULT {
    let mut fallback: *mut dwrite_fontfallback = impl_from_IDWriteFontFallback1(iface);
    let mut font: *mut IDWriteFont3 = ::core::ptr::null_mut::<IDWriteFont3>();
    WINE_TRACE!("%p, %p, %u, %u, %p, %s, %u, %u, %u, %p, %p, %p.\n", iface, source, position, length, basecollection, debugstr_w(basefamily), weight as ::core::ffi::c_uint, style as ::core::ffi::c_uint, stretch as ::core::ffi::c_uint, mapped_length, ret_font, scale);
    *mapped_length = 0 as UINT32;
    *ret_font = ::core::ptr::null_mut::<IDWriteFont>();
    *scale = 1.0f32;
    if source.is_null() {
        return E_INVALIDARG;
    }
    if length == 0 {
        return S_OK;
    }
    if basecollection.is_null() {
        basecollection = (*fallback).systemcollection;
    }
    if !basefamily.is_null() && *basefamily as ::core::ffi::c_int != 0 {
        if create_matching_font(
            basecollection,
            basefamily,
            weight,
            style,
            stretch,
            &raw const IID_IDWriteFont,
            &raw mut font as *mut *mut ::core::ffi::c_void,
        ) >= 0 as HRESULT
        {
            *mapped_length = fallback_font_get_supported_length(font, source, position, length);
            if *mapped_length != 0 {
                *ret_font = font as *mut IDWriteFont;
                *scale = 1.0f32;
                return S_OK;
            }
            IDWriteFont3_Release(font);
        }
    }
    return fallback_map_characters(
        fallback,
        source,
        position,
        length,
        weight,
        style,
        stretch,
        ret_font,
        mapped_length,
        scale,
    );
}
unsafe extern "system" fn fontfallback1_MapCharacters(
    iface: *mut IDWriteFontFallback1,
    source: *mut IDWriteTextAnalysisSource,
    position: UINT32,
    length: UINT32,
    basecollection: *mut IDWriteFontCollection,
    basefamily: *const WCHAR,
    axis_values: *const DWRITE_FONT_AXIS_VALUE,
    values_count: UINT32,
    mapped_length: *mut UINT32,
    scale: *mut FLOAT,
    ret_fontface: *mut *mut IDWriteFontFace5,
) -> HRESULT {
    // FIXME("%p, %p, %u, %u, %p, %s, %p, %u, %p, %p, %p.\n", iface, source, position, length, basecollection, debugstr_w(basefamily), axis_values, values_count, mapped_length, scale, ret_fontface);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn release_system_fontfallback(mut iface: *mut IDWriteFontFallback1) {
    let mut fallback: *mut dwrite_fontfallback = impl_from_IDWriteFontFallback1(iface);
    IDWriteFontCollection_Release((*fallback).systemcollection);
    free(fallback as *mut ::core::ffi::c_void);
}

unsafe extern "system" fn customfontfallback_AddRef(iface: *mut IDWriteFontFallback1) -> ULONG {
    let fallback: *mut dwrite_fontfallback = impl_from_IDWriteFontFallback1(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*fallback).refcount) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn customfontfallback_Release(iface: *mut IDWriteFontFallback1) -> ULONG {
    let fallback: *mut dwrite_fontfallback = impl_from_IDWriteFontFallback1(iface);
    let refcount: ULONG = InterlockedDecrement(
        &raw mut (*fallback).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);

    if refcount == 0 {
        IDWriteFactory7_Release((*fallback).factory);
        if !(*fallback).systemcollection.is_null() {
            IDWriteFontCollection_Release((*fallback).systemcollection);
        }
        release_fallback_data(&raw mut (*fallback).data);
        free(fallback as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn fontfallbackbuilder_QueryInterface(iface: *mut IDWriteFontFallbackBuilder, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteFontFallbackBuilder)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteFontFallbackBuilder_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn fontfallbackbuilder_AddRef(iface: *mut IDWriteFontFallbackBuilder) -> ULONG {
    let fallbackbuilder: *mut dwrite_fontfallback_builder = impl_from_IDWriteFontFallbackBuilder(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*fallbackbuilder).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    return refcount;
}

unsafe extern "system" fn fontfallbackbuilder_Release(iface: *mut IDWriteFontFallbackBuilder) -> ULONG {
    let builder: *mut dwrite_fontfallback_builder = impl_from_IDWriteFontFallbackBuilder(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*builder).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);

    if refcount == 0 {
        IDWriteFactory7_Release((*builder).factory);
        release_fallback_data(core::ptr::addr_of_mut!((*builder).data));
        free(builder as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "C" fn fallback_builder_add_locale(builder: *mut dwrite_fontfallback_builder, mut locale_name: *const WCHAR) -> *mut fallback_locale {
    let mut locale: *mut fallback_locale = core::ptr::null_mut();
    if locale_name.is_null() {
        locale_name = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }
    locale = font_fallback_get_locale(&raw mut (*builder).data.locales, locale_name, false);
    if !locale.is_null() {
        return locale;
    }
    locale = calloc(
        1 as size_t,
        core::mem::size_of::<fallback_locale>() as size_t,
    ) as *mut fallback_locale;
    if locale.is_null() {
        return core::ptr::null_mut();
    }
    lstrcpynW(
        &raw mut (*locale).name as LPWSTR,
        locale_name as LPCWSTR,
        (*locale).name.len() as core::ffi::c_int,
    );
    list_add_tail(&raw mut (*builder).data.locales, &raw mut (*locale).entry);
    return locale;
}

unsafe extern "system" fn fontfallbackbuilder_AddMapping(
    iface: *mut IDWriteFontFallbackBuilder,
    ranges: *const DWRITE_UNICODE_RANGE,
    ranges_count: UINT32,
    families: *mut *const WCHAR, // C: const WCHAR **families
    families_count: UINT32,
    collection: *mut IDWriteFontCollection,
    locale_name: *const WCHAR,
    base_family: *const WCHAR,
    scale: f32,
) -> HRESULT {
    let builder: *mut dwrite_fontfallback_builder = impl_from_IDWriteFontFallbackBuilder(iface);
    let mut mapping: *mut fallback_mapping = core::ptr::null_mut();
    let mut locale: *mut fallback_locale = core::ptr::null_mut();
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut m: u32 = 0;
    let mut count: u32 = 0;

    TRACE!(
        "%p, %p, %u, %p, %u, %p, %s, %s, %f.\n",
        iface,
        ranges,
        ranges_count,
        families,
        families_count,
        collection,
        debugstr_w(locale_name),
        debugstr_w(base_family),
        scale as f64
    );

    if ranges.is_null()
        || ranges_count == 0
        || families.is_null()
        || families_count == 0
        || scale < 0.0f32
    {
        return E_INVALIDARG;
    }

    if !base_family.is_null() {
        FIXME!("base family ignored.\n");
    }

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*builder).data.mappings) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*builder).mappings_size),
        (*builder).data.count.wrapping_add(1 as size_t),
        core::mem::size_of::<fallback_mapping>() as size_t,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    mapping = (*builder)
        .data
        .mappings
        .offset((*builder).data.count as isize);
    memset(
        mapping as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<fallback_mapping>() as size_t,
    );

    locale = fallback_builder_add_locale(builder, locale_name);
    if locale.is_null() {
        return E_FAIL;
    }

    'failed: {
        (*mapping).ranges = calloc(
            ranges_count as size_t,
            core::mem::size_of::<DWRITE_UNICODE_RANGE>() as size_t,
        ) as *mut DWRITE_UNICODE_RANGE;
        if (*mapping).ranges.is_null() {
            break 'failed;
        }

        i = 0 as u32;
        count = 0 as u32;
        while i < ranges_count {
            'iter: {
                if (*ranges.offset(i as isize)).first > (*ranges.offset(i as isize)).last {
                    break 'iter;
                }
                if (*ranges.offset(i as isize)).first > 0x10ffff {
                    break 'iter;
                }
                (*(*mapping).ranges.offset(count as isize)).first =
                    (*ranges.offset(i as isize)).first;
                (*(*mapping).ranges.offset(count as isize)).last = min!(
                    (*ranges.offset(i as isize)).last,
                    0x10ffff,
                );
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if count == 0 {
            release_fallback_mapping(mapping);
            return S_OK;
        }

        (*mapping).ranges_count = count as UINT32;

        (*mapping).families = calloc(
            families_count as size_t,
            core::mem::size_of::<*mut WCHAR>() as size_t,
        ) as *mut *mut WCHAR;
        if (*mapping).families.is_null() {
            break 'failed;
        }
        (*mapping).families_count = families_count;

        i = 0 as u32;
        while i < families_count {
            let slot: *mut *mut WCHAR = (*mapping).families.offset(i as isize);
            *slot = wcsdup(*families.offset(i as isize)) as *mut WCHAR;
            if (*slot).is_null() {
                break 'failed;
            }
            i = i.wrapping_add(1);
        }

        (*mapping).scale = scale;

        if fallback_locale_add_mapping(locale, (*builder).data.count) < 0 {
            break 'failed;
        }

        (*mapping).collection = collection;
        if !(*mapping).collection.is_null() {
            IDWriteFontCollection_AddRef((*mapping).collection);

            m = 0 as u32;
            while (m as size_t) < (*builder).data.count {
                'iter_m: {
                    let c: *mut fallback_mapping = (*builder).data.mappings.offset(m as isize);
                    if !(*c).collection.is_null() {
                        break 'iter_m;
                    }
                    i = 0 as u32;
                    while i < count {
                        let new_range: *const DWRITE_UNICODE_RANGE =
                            (*mapping).ranges.offset(i as isize) as *const DWRITE_UNICODE_RANGE;

                        j = 0 as u32;
                        while j < (*c).ranges_count {
                            let range: *mut DWRITE_UNICODE_RANGE =
                                (*c).ranges.offset(j as isize) as *mut DWRITE_UNICODE_RANGE;

                            /* In case existing ranges intersect, disable or reduce them */
                            if (*range).first >= (*new_range).first
                                && (*range).last <= (*new_range).last
                            {
                                (*range).last =
                                    !(0 as core::ffi::c_uint) as UINT32;
                                (*range).first = (*range).last;
                            } else if (*range).first >= (*new_range).first
                                && (*range).first <= (*new_range).last
                            {
                                (*range).first = (*new_range).last;
                            } else if (*range).last >= (*new_range).first
                                && (*range).last <= (*new_range).last
                            {
                                (*range).last = (*new_range).first;
                            }
                            j = j.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                }
                m = m.wrapping_add(1);
            }
        }

        (*builder).data.count = (*builder).data.count.wrapping_add(1);
        return S_OK;
    }

    release_fallback_mapping(mapping);
    return E_OUTOFMEMORY;
}
unsafe extern "system" fn fontfallbackbuilder_AddMappings(
    iface: *mut IDWriteFontFallbackBuilder,
    fallback: *mut IDWriteFontFallback,
) -> HRESULT {
    // FIXME("%p, %p stub.\n", iface, fallback);
    E_NOTIMPL
}

unsafe extern "C" fn fallbackbuilder_init_fallback_data(builder: *const dwrite_fontfallback_builder, data: *mut fallback_data) -> HRESULT {
    let mut iter: *mut fallback_locale = ::core::ptr::null_mut::<fallback_locale>();
    let mut locale: *mut fallback_locale = ::core::ptr::null_mut::<fallback_locale>();
    let mut i: size_t = 0;
    let mut j: size_t = 0;

    /* Duplicate locales list. */
    list_init(&raw mut (*data).locales);
    'failed: {
        iter = ((*builder).data.locales.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(fallback_locale, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut fallback_locale;
        loop {
            if !(&raw mut (*iter).entry != &raw const (*builder).data.locales as *mut list) {
                break;
            }
            locale = calloc(
                1 as size_t,
                ::core::mem::size_of::<fallback_locale>() as size_t,
            ) as *mut fallback_locale;
            if locale.is_null() {
                break 'failed;
            }
            wcscpy(
                &raw mut (*locale).name as *mut wchar_t,
                &raw mut (*iter).name as *mut WCHAR,
            );
            (*locale).ranges.count = (*iter).ranges.count;
            (*locale).ranges.size = (*iter).ranges.count;
            (*locale).ranges.data = malloc(
                (*iter)
                    .ranges
                    .count
                    .wrapping_mul(::core::mem::size_of::<size_t>() as size_t),
            ) as *mut size_t;
            if (*locale).ranges.data.is_null() {
                free(locale as *mut ::core::ffi::c_void);
                break 'failed;
            }
            memcpy(
                (*locale).ranges.data as *mut ::core::ffi::c_void,
                (*iter).ranges.data as *const ::core::ffi::c_void,
                (*iter)
                    .ranges
                    .count
                    .wrapping_mul(::core::mem::size_of::<size_t>() as size_t),
            );
            list_add_tail(&raw mut (*data).locales, &raw mut (*locale).entry);
            iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(fallback_locale, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut fallback_locale;
        }

        /* Duplicate mappings. */
        (*data).mappings = calloc(
            (*builder).data.count,
            ::core::mem::size_of::<fallback_mapping>() as size_t,
        ) as *mut fallback_mapping;
        if (*data).mappings.is_null() {
            break 'failed;
        }

        (*data).count = (*builder).data.count;
        i = 0;
        while i < (*data).count {
            let src: *mut fallback_mapping =
                (*builder).data.mappings.offset(i as isize) as *mut fallback_mapping;
            let dst: *mut fallback_mapping = (*data).mappings.offset(i as isize) as *mut fallback_mapping;

            (*dst).ranges = calloc(
                (*src).ranges_count as size_t,
                ::core::mem::size_of::<DWRITE_UNICODE_RANGE>() as size_t,
            ) as *mut DWRITE_UNICODE_RANGE;
            if (*dst).ranges.is_null() {
                break 'failed;
            }
            memcpy(
                (*dst).ranges as *mut ::core::ffi::c_void,
                (*src).ranges as *const ::core::ffi::c_void,
                ((*src).ranges_count as size_t)
                    .wrapping_mul(::core::mem::size_of::<DWRITE_UNICODE_RANGE>() as size_t),
            );
            (*dst).ranges_count = (*src).ranges_count;

            (*dst).families = calloc(
                (*src).families_count as size_t,
                ::core::mem::size_of::<*mut WCHAR>() as size_t,
            ) as *mut *mut WCHAR;
            if (*dst).families.is_null() {
                break 'failed;
            }
            (*dst).families_count = (*src).families_count;
            j = 0;
            while j < (*src).families_count as size_t {
                *(*dst).families.offset(j as isize) =
                    wcsdup(*(*src).families.offset(j as isize)) as *mut WCHAR;
                if (*(*dst).families.offset(j as isize)).is_null() {
                    break 'failed;
                }
                j = j.wrapping_add(1);
            }

            (*dst).collection = (*src).collection;
            if !(*dst).collection.is_null() {
                IDWriteFontCollection_AddRef((*dst).collection);
            }
            (*dst).scale = (*src).scale;
            i = i.wrapping_add(1);
        }

        return S_OK;
    }

    return E_OUTOFMEMORY;
}

unsafe extern "C" fn fallbackbuilder_create_fallback(
    builder: *mut dwrite_fontfallback_builder,
    ret: *mut *mut dwrite_fontfallback,
) -> HRESULT {
    let mut fallback: *mut dwrite_fontfallback = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    fallback = calloc(
        1 as size_t,
        core::mem::size_of::<dwrite_fontfallback>() as size_t,
    ) as *mut dwrite_fontfallback;
    if fallback.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fallback).IDWriteFontFallback1_iface.lpVtbl = &raw const customfontfallbackvtbl;
    (*fallback).refcount = 1 as LONG;
    (*fallback).factory = (*builder).factory;
    IDWriteFactory7_AddRef((*fallback).factory);

    'done: {
        hr = IDWriteFactory_GetSystemFontCollection(
            (*fallback).factory as *mut IDWriteFactory,
            &raw mut (*fallback).systemcollection,
            FALSE as BOOL,
        );
        if hr < 0 {
            break 'done;
        }

        hr = fallbackbuilder_init_fallback_data(builder, &raw mut (*fallback).data);
        if hr < 0 {
            break 'done;
        }

        *ret = fallback;

        return S_OK;
    }

    IDWriteFontFallback1_Release(&raw mut (*fallback).IDWriteFontFallback1_iface);
    return hr;
}

unsafe extern "system" fn fontfallbackbuilder_CreateFontFallback(
    mut iface: *mut IDWriteFontFallbackBuilder,
    mut ret: *mut *mut IDWriteFontFallback,
) -> HRESULT {
    let mut builder: *mut dwrite_fontfallback_builder = impl_from_IDWriteFontFallbackBuilder(iface);
    let mut fallback: *mut dwrite_fontfallback = core::ptr::null_mut::<dwrite_fontfallback>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %p.\n", iface, ret);

    *ret = core::ptr::null_mut::<IDWriteFontFallback>();

    hr = fallbackbuilder_create_fallback(builder, core::ptr::addr_of_mut!(fallback));
    if (hr >= (0 as HRESULT)) {
        *ret = core::ptr::addr_of_mut!((*fallback).IDWriteFontFallback1_iface)
            as *mut IDWriteFontFallback;
    }

    return hr;
}

unsafe extern "C" fn create_fontfallback_builder_internal(factory: *mut IDWriteFactory7, ret: *mut *mut dwrite_fontfallback_builder) -> HRESULT {
    let mut builder: *mut dwrite_fontfallback_builder = core::ptr::null_mut();

    *ret = core::ptr::null_mut();

    builder = calloc(1, core::mem::size_of::<dwrite_fontfallback_builder>()) as *mut dwrite_fontfallback_builder;
    if builder.is_null() {
        return E_OUTOFMEMORY;
    }

    (*builder).IDWriteFontFallbackBuilder_iface.lpVtbl = core::ptr::addr_of!(fontfallbackbuildervtbl);
    (*builder).refcount = 1;
    (*builder).factory = factory;
    IDWriteFactory7_AddRef((*builder).factory);
    list_init(core::ptr::addr_of_mut!((*builder).data.locales));

    *ret = builder;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_fontfallback_builder(factory: *mut IDWriteFactory7, ret: *mut *mut IDWriteFontFallbackBuilder) -> HRESULT {
    let mut builder: *mut dwrite_fontfallback_builder = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret = core::ptr::null_mut();

    hr = create_fontfallback_builder_internal(factory, core::ptr::addr_of_mut!(builder));
    if hr >= 0 {
        *ret = core::ptr::addr_of_mut!((*builder).IDWriteFontFallbackBuilder_iface);
    }

    return hr;
}

unsafe extern "C" fn system_fallback_parse_ranges(
    mut str: *const ::core::ffi::c_char,
    mut ranges: *mut DWRITE_UNICODE_RANGE,
    mut max_count: ::core::ffi::c_uint,
    mut ret: *mut ::core::ffi::c_uint,
) {
    let mut count: ::core::ffi::c_uint = 0;
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while *str as ::core::ffi::c_int != 0 && count < max_count {
        (*ranges.add(count as usize)).last = strtoul(
            str,
            ::core::ptr::addr_of_mut!(end),
            16,
        ) as UINT32;
        (*ranges.add(count as usize)).first = (*ranges.add(count as usize)).last;
        if *end as ::core::ffi::c_int == '-' as i32 {
            str = end.add(1 as usize);
            (*ranges.add(count as usize)).last = strtoul(
                str,
                ::core::ptr::addr_of_mut!(end),
                16,
            ) as UINT32;
        }
        str = end;
        if *str as ::core::ffi::c_int == ',' as i32 {
            str = str.add(1);
        }
        count = count.wrapping_add(1);
    }
    *ret = count;
}

unsafe extern "C" fn system_fallback_parse_families(str: *mut WCHAR, families: *mut *mut WCHAR, max_count: ::core::ffi::c_uint, ret: *mut ::core::ffi::c_uint) {
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut family: *mut WCHAR = core::ptr::null_mut();
    let mut ctx: *mut WCHAR = core::ptr::null_mut();

    family = wcstok_s(str, RUSTCONV_WSTR_32434DC5B0F7.as_ptr() as *mut WCHAR, &mut ctx as *mut *mut WCHAR) as *mut WCHAR;
    while !family.is_null() && count < max_count {
        while *family as ::core::ffi::c_int == ' ' as i32 {
            family = family.offset(1);
        }
        let fresh34 = count;
        count = count.wrapping_add(1);
        *families.offset(fresh34 as isize) = family;
        family = wcstok_s(core::ptr::null_mut(), RUSTCONV_WSTR_32434DC5B0F7.as_ptr() as *mut WCHAR, &mut ctx as *mut *mut WCHAR) as *mut WCHAR;
    }

    *ret = count;
}

unsafe extern "system" fn dwrite_system_fallback_initonce(once: *mut INIT_ONCE, param: *mut core::ffi::c_void, context: *mut *mut core::ffi::c_void) -> BOOL {
    let mut builder: *mut dwrite_fontfallback_builder = core::ptr::null_mut();
    let mut builder_iface: *mut IDWriteFontFallbackBuilder = core::ptr::null_mut();
    let mut range_count: u32 = 0;
    let mut families_count: u32 = 0;
    let mut factory: *mut IDWriteFactory7 = param as *mut IDWriteFactory7;
    let mut ranges: [DWRITE_UNICODE_RANGE; 16] = core::mem::zeroed();
    let mut families: [*mut WCHAR; 4] = [core::ptr::null_mut(); 4];
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut i: usize = 0;

    if (create_fontfallback_builder_internal(factory, &raw mut builder) < 0) {
        return (FALSE) as BOOL;
    }
    builder_iface = &raw mut (*builder).IDWriteFontFallbackBuilder_iface;

    i = 0 as usize;
    while (i as usize) < (ARRAY_SIZE!(system_fallback_config) as usize) {
        let entry: *const fallback_description =
            (&raw const system_fallback_config as *const fallback_description).offset(i as isize);

        system_fallback_parse_ranges(
            (*entry).ranges,
            &raw mut ranges as *mut DWRITE_UNICODE_RANGE,
            ARRAY_SIZE!(ranges) as u32,
            &raw mut range_count,
        );

        /* TODO: reuse the buffer */
        str = wcsdup((*entry).families as *const wchar_t) as *mut WCHAR;
        system_fallback_parse_families(
            str,
            &raw mut families as *mut *mut WCHAR,
            ARRAY_SIZE!(families) as u32,
            &raw mut families_count,
        );

        hr = IDWriteFontFallbackBuilder_AddMapping(
            builder_iface,
            &raw mut ranges as *mut DWRITE_UNICODE_RANGE,
            range_count as UINT32,
            &raw mut families as *mut *mut WCHAR as *mut *const WCHAR,
            families_count as UINT32,
            core::ptr::null_mut::<IDWriteFontCollection>(),
            (*entry).locale,
            core::ptr::null::<WCHAR>(),
            1.0f32,
        );
        if (hr < 0) {
            WARN!("Failed to add mapping, hr %#lx.\n", hr);
        }

        free(str as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }

    hr = fallbackbuilder_init_fallback_data(builder, &raw mut system_fallback);
    IDWriteFontFallbackBuilder_Release(builder_iface);

    return (hr == S_OK) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn release_system_fallback_data() {
    release_fallback_data(core::ptr::addr_of_mut!(system_fallback));
}
#[no_mangle]
pub unsafe extern "C" fn create_system_fontfallback(factory: *mut IDWriteFactory7, ret: *mut *mut IDWriteFontFallback1) -> HRESULT {
    let mut fallback: *mut dwrite_fontfallback = core::ptr::null_mut();

    *ret = core::ptr::null_mut();

    if InitOnceExecuteOnce(
        core::ptr::addr_of_mut!(init_system_fallback_once),
        Some(dwrite_system_fallback_initonce),
        factory as PVOID,
        core::ptr::null_mut(),
    ) == 0
    {
        WARN!("Failed to initialize system fallback data.\n");
        return E_FAIL;
    }

    fallback = calloc(1, core::mem::size_of::<dwrite_fontfallback>() as size_t) as *mut dwrite_fontfallback;
    if fallback.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fallback).IDWriteFontFallback1_iface.lpVtbl = core::ptr::addr_of!(fontfallbackvtbl);
    (*fallback).factory = factory;
    (*fallback).data.count = SYSTEM_FALLBACK_COUNT;
    IDWriteFactory_GetSystemFontCollection(
        (*fallback).factory as *mut IDWriteFactory,
        core::ptr::addr_of_mut!((*fallback).systemcollection),
        (FALSE) as BOOL,
    );

    *ret = core::ptr::addr_of_mut!((*fallback).IDWriteFontFallback1_iface);

    return S_OK;
}

// COM vtable tables — generated from analyzer.c by vtbl_gen.py
/// analyzer.c:2327 `static const IDWriteTextAnalyzer2Vtbl textanalyzervtbl`  (slot order: rust:types_amd64.rs)
pub static textanalyzervtbl: IDWriteTextAnalyzer2Vtbl = IDWriteTextAnalyzer2Vtbl {
    QueryInterface: Some(dwritetextanalyzer_QueryInterface),
    AddRef: Some(dwritetextanalyzer_AddRef),
    Release: Some(dwritetextanalyzer_Release),
    AnalyzeScript: Some(dwritetextanalyzer_AnalyzeScript),
    AnalyzeBidi: Some(dwritetextanalyzer_AnalyzeBidi),
    AnalyzeNumberSubstitution: Some(dwritetextanalyzer_AnalyzeNumberSubstitution),
    AnalyzeLineBreakpoints: Some(dwritetextanalyzer_AnalyzeLineBreakpoints),
    GetGlyphs: Some(dwritetextanalyzer_GetGlyphs),
    GetGlyphPlacements: Some(dwritetextanalyzer_GetGlyphPlacements),
    GetGdiCompatibleGlyphPlacements: Some(dwritetextanalyzer_GetGdiCompatibleGlyphPlacements),
    ApplyCharacterSpacing: Some(dwritetextanalyzer1_ApplyCharacterSpacing),
    GetBaseline: Some(dwritetextanalyzer1_GetBaseline),
    AnalyzeVerticalGlyphOrientation: Some(dwritetextanalyzer1_AnalyzeVerticalGlyphOrientation),
    GetGlyphOrientationTransform: Some(dwritetextanalyzer1_GetGlyphOrientationTransform),
    GetScriptProperties: Some(dwritetextanalyzer1_GetScriptProperties),
    GetTextComplexity: Some(dwritetextanalyzer1_GetTextComplexity),
    GetJustificationOpportunities: Some(dwritetextanalyzer1_GetJustificationOpportunities),
    JustifyGlyphAdvances: Some(dwritetextanalyzer1_JustifyGlyphAdvances),
    GetJustifiedGlyphs: Some(dwritetextanalyzer1_GetJustifiedGlyphs),
    IDWriteTextAnalyzer2_GetGlyphOrientationTransform: Some(dwritetextanalyzer2_GetGlyphOrientationTransform),
    GetTypographicFeatures: Some(dwritetextanalyzer2_GetTypographicFeatures),
    CheckTypographicFeature: Some(dwritetextanalyzer2_CheckTypographicFeature),
};

/// analyzer.c:2405 `static const IDWriteNumberSubstitutionVtbl numbersubstitutionvtbl`  (slot order: rust:types_amd64.rs)
pub static numbersubstitutionvtbl: IDWriteNumberSubstitutionVtbl = IDWriteNumberSubstitutionVtbl {
    QueryInterface: Some(dwritenumbersubstitution_QueryInterface),
    AddRef: Some(dwritenumbersubstitution_AddRef),
    Release: Some(dwritenumbersubstitution_Release),
};

/// analyzer.c:2679 `static const IDWriteFontFallback1Vtbl fontfallbackvtbl`  (slot order: rust:types_amd64.rs)
pub static fontfallbackvtbl: IDWriteFontFallback1Vtbl = IDWriteFontFallback1Vtbl {
    QueryInterface: Some(fontfallback_QueryInterface),
    AddRef: Some(fontfallback_AddRef),
    Release: Some(fontfallback_Release),
    MapCharacters: Some(fontfallback_MapCharacters),
    IDWriteFontFallback1_MapCharacters: Some(fontfallback1_MapCharacters),
};

/// analyzer.c:2724 `static const IDWriteFontFallback1Vtbl customfontfallbackvtbl`  (slot order: rust:types_amd64.rs)
pub static customfontfallbackvtbl: IDWriteFontFallback1Vtbl = IDWriteFontFallback1Vtbl {
    QueryInterface: Some(fontfallback_QueryInterface),
    AddRef: Some(customfontfallback_AddRef),
    Release: Some(customfontfallback_Release),
    MapCharacters: Some(fontfallback_MapCharacters),
    IDWriteFontFallback1_MapCharacters: Some(fontfallback1_MapCharacters),
};

/// analyzer.c:3012 `static const IDWriteFontFallbackBuilderVtbl fontfallbackbuildervtbl`  (slot order: rust:types_amd64.rs)
pub static fontfallbackbuildervtbl: IDWriteFontFallbackBuilderVtbl = IDWriteFontFallbackBuilderVtbl {
    QueryInterface: Some(fontfallbackbuilder_QueryInterface),
    AddRef: Some(fontfallbackbuilder_AddRef),
    Release: Some(fontfallbackbuilder_Release),
    AddMapping: Some(fontfallbackbuilder_AddMapping),
    AddMappings: Some(fontfallbackbuilder_AddMappings),
    CreateFontFallback: Some(fontfallbackbuilder_CreateFontFallback),
};
