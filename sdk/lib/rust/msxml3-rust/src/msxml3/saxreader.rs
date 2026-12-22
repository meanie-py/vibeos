use crate::msxml3::bsc::bind_url;
use crate::msxml3::bsc::create_moniker_from_url;
use crate::msxml3::bsc::detach_bsc;
use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::node::domnode_get_attribute;
use crate::msxml3::node::domnode_get_first_attribute;
use crate::msxml3::node::domnode_get_first_child;
use crate::msxml3::node::domnode_get_next_attribute_sibling;
use crate::msxml3::node::domnode_get_next_sibling;
use crate::msxml3::node::domnode_get_root_element;
use crate::msxml3::dispex::get_typeinfo;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::xmlregexp::xmlregex_exec_push_string;
use crate::msxml3::xmlregexp::xmlregex_free;
use crate::msxml3::xmlregexp::xmlregex_free_exec_context;
use crate::msxml3::xmlregexp::xmlregex_free_parser_context;
use crate::msxml3::xmlregexp::xmlregex_is_determinist;
use crate::msxml3::xmlregexp::xmlregex_new_exec_context;
use crate::msxml3::xmlregexp::xmlregex_new_fa;
use crate::msxml3::xmlregexp::xmlregex_parser_compile;
use crate::msxml3::xmlregexp::xmlregex_parser_get_init_state;
use crate::msxml3::xmlregexp::xmlregex_parser_new_epsilon;
use crate::msxml3::xmlregexp::xmlregex_parser_new_transition;
use crate::msxml3::xmlregexp::xmlregex_parser_push_state;
use crate::msxml3::xmlregexp::xmlregex_parser_set_final_state;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;


pub static RUSTCONV_WSTR_0015D8943C43: [u16; 9] = [0x0065u16, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_00C6241C3611: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0039,
    0x0000,
];
pub static RUSTCONV_WSTR_01AE8BCA3FED: [u16; 2] = [0x0026u16, 0x0000];
pub static RUSTCONV_WSTR_041F8C928EFC: [u16; 2] = [0x007Cu16, 0x0000];
pub static RUSTCONV_WSTR_05618546A330: [u16; 8] = [0x0023u16, 0x0050, 0x0043, 0x0044, 0x0041, 0x0054, 0x0041, 0x0000];
pub static RUSTCONV_WSTR_071387C1C40A: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0034,
    0x0000,
];
pub static RUSTCONV_WSTR_075DE2B906DB: [u16; 2] = [0x000Au16, 0x0000];
pub static RUSTCONV_WSTR_0A6EE9F1CD00: [u16; 11] = [
    0x0073u16, 0x0074, 0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_10E6812E482F: [u16; 7] = [0x0067u16, 0x0062, 0x0032, 0x0033, 0x0031, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_1111718DF3E8: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0033, 0x0000,
];
pub static RUSTCONV_WSTR_166D3265D22D: [u16; 8] = [0x0063u16, 0x0068, 0x0061, 0x0072, 0x0073, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_16BE4AB09160: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0031, 0x0000,
];
pub static RUSTCONV_WSTR_1A00F51F3029: [u16; 2] = [0x0028u16, 0x0000];
pub static RUSTCONV_WSTR_1B9334FEECE6: [u16; 2] = [0x0022u16, 0x0000];
pub static RUSTCONV_WSTR_1B9E0FE7B740: [u16; 2] = [0x003Fu16, 0x0000];
pub static RUSTCONV_WSTR_1F5E3113EC92: [u16; 3] = [0x003Cu16, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_246E5E0BC849: [u16; 17] = [
    0x0078u16, 0x006D, 0x006C, 0x0064, 0x0065, 0x0063, 0x006C, 0x002D, 0x0065, 0x006E,
    0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_24F03B403EB7: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0032,
    0x0000,
];
pub static RUSTCONV_WSTR_252DEF02229B: [u16; 7] = [0x0045u16, 0x004E, 0x0054, 0x0049, 0x0054, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_273B81FE2F12: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0030, 0x0000,
];
pub static RUSTCONV_WSTR_290B56F1D5B7: [u16; 10] = [0x0069u16, 0x0073, 0x006F, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0031, 0x0000];
pub static RUSTCONV_WSTR_292C96544132: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0034, 0x0000,
];
pub static RUSTCONV_WSTR_298AA1513E7A: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0037,
    0x0000,
];
pub static RUSTCONV_WSTR_2A9A62982560: [u16; 3] = [0x003Cu16, 0x003F, 0x0000];
pub static RUSTCONV_WSTR_2B3CF796D394: [u16; 19] = [
    0x0078u16, 0x006D, 0x006C, 0x0064, 0x0065, 0x0063, 0x006C, 0x002D, 0x0073, 0x0074,
    0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_2B77F75131E8: [u16; 9] = [0x0045u16, 0x004E, 0x0054, 0x0049, 0x0054, 0x0049, 0x0045, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_2EA111B9F81F: [u16; 2] = [0x005Bu16, 0x0000];
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_35DCCE0CEFEF: [u16; 10] = [0x004Eu16, 0x004F, 0x0054, 0x0041, 0x0054, 0x0049, 0x004F, 0x004E, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_3ABFFC2BA08F: [u16; 10] = [0x003Cu16, 0x0021, 0x005B, 0x0043, 0x0044, 0x0041, 0x0054, 0x0041, 0x005B, 0x0000];
pub static RUSTCONV_WSTR_415A7A584334: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_43C66C260828: [u16; 2] = [0x000Du16, 0x0000];
pub static RUSTCONV_WSTR_45073E4BBC8E: [u16; 37] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0077, 0x0077,
    0x002E, 0x0077, 0x0033, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0058, 0x004D,
    0x004C, 0x002F, 0x0031, 0x0039, 0x0039, 0x0038, 0x002F, 0x006E, 0x0061, 0x006D,
    0x0065, 0x0073, 0x0070, 0x0061, 0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_48077B3A03B9: [u16; 6] = [0x004Eu16, 0x0044, 0x0041, 0x0054, 0x0041, 0x0000];
pub static RUSTCONV_WSTR_4A633A0962CC: [u16; 4] = [0x002Du16, 0x002D, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_4B05070FDA90: [u16; 6] = [0x003Cu16, 0x003F, 0x0078, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_4B0AFDDF86F4: [u16; 5] = [0x0061u16, 0x0070, 0x006F, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_4B4C91EDBEEC: [u16; 2] = [0x003Du16, 0x0000];
pub static RUSTCONV_WSTR_4D70F4A881C7: [u16; 2] = [0x003Au16, 0x0000];
pub static RUSTCONV_WSTR_4F2D892D6AF4: [u16; 2] = [0x0029u16, 0x0000];
pub static RUSTCONV_WSTR_50F0850F7C8A: [u16; 10] = [0x0073u16, 0x0068, 0x0069, 0x0066, 0x0074, 0x002D, 0x006A, 0x0069, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_531ACAE5B0E4: [u16; 7] = [0x0023u16, 0x0046, 0x0049, 0x0058, 0x0045, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_53EB35CFA6D9: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0038, 0x0000,
];
pub static RUSTCONV_WSTR_54DC1EE42EAA: [u16; 27] = [
    0x0073u16, 0x0063, 0x0068, 0x0065, 0x006D, 0x0061, 0x002D, 0x0064, 0x0065, 0x0063,
    0x006C, 0x0061, 0x0072, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x002D, 0x0068,
    0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_55347A6E16B1: [u16; 6] = [0x0045u16, 0x004D, 0x0050, 0x0054, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_56584A1ACF23: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0038,
    0x0000,
];
pub static RUSTCONV_WSTR_57775B4BEF28: [u16; 9] = [0x0075u16, 0x0073, 0x002D, 0x0061, 0x0073, 0x0063, 0x0069, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_578E89C9480F: [u16; 3] = [0x0049u16, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_5A51EC5BB943: [u16; 3] = [0x006Cu16, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_5E1D9BFF4231: [u16; 4] = [0x0041u16, 0x004E, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_5FCBEDD9E5AA: [u16; 7] = [0x0049u16, 0x0044, 0x0052, 0x0045, 0x0046, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_61CB68DF8E13: [u16; 3] = [0x002Du16, 0x002D, 0x0000];
pub static RUSTCONV_WSTR_61DB000D4293: [u16; 5] = [0x0071u16, 0x0075, 0x006F, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_621293836CAF: [u16; 2] = [0x003Cu16, 0x0000];
pub static RUSTCONV_WSTR_63EA970388DB: [u16; 10] = [0x003Cu16, 0x0021, 0x0045, 0x004C, 0x0045, 0x004D, 0x0045, 0x004E, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_6D1618CC9381: [u16; 4] = [0x0079u16, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_6ECEF2858E29: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0036, 0x0000,
];
pub static RUSTCONV_WSTR_70FBE927B69A: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0036,
    0x0000,
];
pub static RUSTCONV_WSTR_71FD03B0C186: [u16; 3] = [0x002Fu16, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_72C9C2A1E5D3: [u16; 7] = [0x0050u16, 0x0055, 0x0042, 0x004C, 0x0049, 0x0043, 0x0000];
pub static RUSTCONV_WSTR_740642A5B98D: [u16; 39] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0070,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x002F,
    0x0064, 0x006F, 0x006D, 0x002D, 0x006E, 0x006F, 0x0064, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_74A49434A849: [u16; 9] = [0x004Eu16, 0x004F, 0x0054, 0x0041, 0x0054, 0x0049, 0x004F, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_7759365BDB6C: [u16; 30] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0077, 0x0077,
    0x002E, 0x0077, 0x0033, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0032, 0x0030,
    0x0030, 0x0030, 0x002F, 0x0078, 0x006D, 0x006C, 0x006E, 0x0073, 0x002F, 0x0000,
];
pub static RUSTCONV_WSTR_787E7D09E33C: [u16; 11] = [
    0x003Cu16, 0x0021, 0x004E, 0x004F, 0x0054, 0x0041, 0x0054, 0x0049, 0x004F, 0x004E,
    0x0000,
];
pub static RUSTCONV_WSTR_79F036CF0D9B: [u16; 3] = [0x003Fu16, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_7B33C69ABB61: [u16; 10] = [0x003Cu16, 0x0021, 0x0041, 0x0054, 0x0054, 0x004C, 0x0049, 0x0053, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_7C60158E705C: [u16; 8] = [0x0076u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_7C9BF6A88AED: [u16; 2] = [0x002Bu16, 0x0000];
pub static RUSTCONV_WSTR_80CA3E003AE9: [u16; 51] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0069, 0x006E,
    0x0065, 0x0068, 0x0071, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061,
    0x0078, 0x002F, 0x0070, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069,
    0x0065, 0x0073, 0x002F, 0x0065, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069,
    0x006F, 0x006E, 0x002D, 0x0068, 0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_833AD7EF6992: [u16; 3] = [0x006Eu16, 0x006F, 0x0000];
pub static RUSTCONV_WSTR_84064C43B6B9: [u16; 9] = [0x004Eu16, 0x004D, 0x0054, 0x004F, 0x004B, 0x0045, 0x004E, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_856A36E7BC4D: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0031,
    0x0000,
];
pub static RUSTCONV_WSTR_881144EBE177: [u16; 8] = [0x004Eu16, 0x004D, 0x0054, 0x004F, 0x004B, 0x0045, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_8D71B3FAAB82: [u16; 2] = [0x0020u16, 0x0000];
pub static RUSTCONV_WSTR_94D0BB929DB3: [u16; 6] = [0x0049u16, 0x0044, 0x0052, 0x0045, 0x0046, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_977D1A863CF9: [u16; 2] = [0x0027u16, 0x0000];
pub static RUSTCONV_WSTR_9A4FB88A8638: [u16; 10] = [0x0023u16, 0x0052, 0x0045, 0x0051, 0x0055, 0x0049, 0x0052, 0x0045, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_9C6F01D37E6F: [u16; 13] = [
    0x006Du16, 0x0061, 0x0078, 0x002D, 0x0078, 0x006D, 0x006C, 0x002D, 0x0073, 0x0069,
    0x007A, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_9F076B7EB7FD: [u16; 2] = [0x0009u16, 0x0000];
pub static RUSTCONV_WSTR_A5A8BBA12976: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0033,
    0x0000,
];
pub static RUSTCONV_WSTR_A76E4FAD93B7: [u16; 10] = [0x0073u16, 0x0068, 0x0069, 0x0066, 0x0074, 0x005F, 0x006A, 0x0069, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_A8D4D2D587BF: [u16; 3] = [0x003Cu16, 0x0021, 0x0000];
pub static RUSTCONV_WSTR_AD3754905625: [u16; 7] = [0x0075u16, 0x0074, 0x0066, 0x002D, 0x0031, 0x0036, 0x0000];
pub static RUSTCONV_WSTR_B37E30E838DA: [u16; 4] = [0x0061u16, 0x006D, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_C0E7FA9CFB06: [u16; 3] = [0x0026u16, 0x0023, 0x0000];
pub static RUSTCONV_WSTR_C46FF937C94F: [u16; 18] = [
    0x006Du16, 0x0061, 0x0078, 0x002D, 0x0065, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E,
    0x0074, 0x002D, 0x0064, 0x0065, 0x0070, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_C4CFC097755E: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_C53F1704ADF8: [u16; 2] = [0x003Bu16, 0x0000];
pub static RUSTCONV_WSTR_C8EDD75B0565: [u16; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_C9A96A98ED9B: [u16; 46] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0070,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x002F,
    0x006C, 0x0065, 0x0078, 0x0069, 0x0063, 0x0061, 0x006C, 0x002D, 0x0068, 0x0061,
    0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_CD7E000E0CAD: [u16; 16] = [
    0x0078u16, 0x006D, 0x006C, 0x0064, 0x0065, 0x0063, 0x006C, 0x002D, 0x0076, 0x0065,
    0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_CE5B66F40FC7: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0037, 0x0000,
];
pub static RUSTCONV_WSTR_CF23D4B2532B: [u16; 6] = [0x0075u16, 0x0074, 0x0066, 0x002D, 0x0038, 0x0000];
pub static RUSTCONV_WSTR_D3C3D793ACFA: [u16; 6] = [0x0043u16, 0x0044, 0x0041, 0x0054, 0x0041, 0x0000];
pub static RUSTCONV_WSTR_D698E77C4A4C: [u16; 4] = [0x0031u16, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_D7B4A448BD37: [u16; 10] = [0x003Cu16, 0x0021, 0x0044, 0x004F, 0x0043, 0x0054, 0x0059, 0x0050, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_D9CD04DD4510: [u16; 11] = [
    0x0069u16, 0x0073, 0x006F, 0x002D, 0x0038, 0x0038, 0x0035, 0x0039, 0x002D, 0x0035,
    0x0000,
];
pub static RUSTCONV_WSTR_DCD1430B981B: [u16; 2] = [0x0025u16, 0x0000];
pub static RUSTCONV_WSTR_DD1F0562DA85: [u16; 4] = [0x0067u16, 0x0062, 0x006B, 0x0000];
pub static RUSTCONV_WSTR_E21B8A22AFA7: [u16; 13] = [
    0x0069u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x002D, 0x0073, 0x006F, 0x0075, 0x0072,
    0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];
pub static RUSTCONV_WSTR_EEA078F18CE7: [u16; 5] = [0x003Cu16, 0x0021, 0x002D, 0x002D, 0x0000];
pub static RUSTCONV_WSTR_EF35E773779F: [u16; 9] = [0x0023u16, 0x0049, 0x004D, 0x0050, 0x004C, 0x0049, 0x0045, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_F16013A12CB2: [u16; 2] = [0x005Du16, 0x0000];
pub static RUSTCONV_WSTR_F32E9C993F42: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x002D, 0x0031, 0x0032,
    0x0035, 0x0035, 0x0000,
];
pub static RUSTCONV_WSTR_F3C3213C1E13: [u16; 9] = [0x003Cu16, 0x0021, 0x0045, 0x004E, 0x0054, 0x0049, 0x0054, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_F5411BD97DAA: [u16; 4] = [0x005Du16, 0x005D, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_F57DA2F3C856: [u16; 3] = [0x0067u16, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_F5DE841BA3F9: [u16; 50] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0070,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x002F,
    0x0064, 0x0065, 0x0063, 0x006C, 0x0061, 0x0072, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x002D, 0x0068, 0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_F9F36001AF87: [u16; 7] = [0x0053u16, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x0000];
pub static RUSTCONV_WSTR_FA802ED35611: [u16; 2] = [0x003Eu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_04F162B47B6C: [u16; 63] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0066,
    0x0065, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x002F, 0x006C, 0x0065,
    0x0078, 0x0069, 0x0063, 0x0061, 0x006C, 0x002D, 0x0068, 0x0061, 0x006E, 0x0064,
    0x006C, 0x0065, 0x0072, 0x002F, 0x0070, 0x0061, 0x0072, 0x0061, 0x006D, 0x0065,
    0x0074, 0x0065, 0x0072, 0x002D, 0x0065, 0x006E, 0x0074, 0x0069, 0x0074, 0x0069,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_497F2CF16B1D: [u16; 56] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0066,
    0x0065, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x002F, 0x0065, 0x0078,
    0x0074, 0x0065, 0x0072, 0x006E, 0x0061, 0x006C, 0x002D, 0x0070, 0x0061, 0x0072,
    0x0061, 0x006D, 0x0065, 0x0074, 0x0065, 0x0072, 0x002D, 0x0065, 0x006E, 0x0074,
    0x0069, 0x0074, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5B0E136220F0: [u16; 18] = [
    0x0065u16, 0x0078, 0x0068, 0x0061, 0x0075, 0x0073, 0x0074, 0x0069, 0x0076, 0x0065,
    0x002D, 0x0065, 0x0072, 0x0072, 0x006F, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_611C3E67F0B7: [u16; 54] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0066,
    0x0065, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x002F, 0x0065, 0x0078,
    0x0074, 0x0065, 0x0072, 0x006E, 0x0061, 0x006C, 0x002D, 0x0067, 0x0065, 0x006E,
    0x0065, 0x0072, 0x0061, 0x006C, 0x002D, 0x0065, 0x006E, 0x0074, 0x0069, 0x0074,
    0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7243B8380377: [u16; 47] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0066,
    0x0065, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x002F, 0x006E, 0x0061,
    0x006D, 0x0065, 0x0073, 0x0070, 0x0061, 0x0063, 0x0065, 0x002D, 0x0070, 0x0072,
    0x0065, 0x0066, 0x0069, 0x0078, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7D701FF71924: [u16; 39] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0066,
    0x0065, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x002F, 0x006E, 0x0061,
    0x006D, 0x0065, 0x0073, 0x0070, 0x0061, 0x0063, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_80D6B685A9BD: [u16; 22] = [
    0x006Eu16, 0x006F, 0x0072, 0x006D, 0x0061, 0x006C, 0x0069, 0x007A, 0x0065, 0x002D,
    0x006C, 0x0069, 0x006E, 0x0065, 0x002D, 0x0062, 0x0072, 0x0065, 0x0061, 0x006B,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E064D5EFEAC8: [u16; 18] = [
    0x0073u16, 0x0063, 0x0068, 0x0065, 0x006D, 0x0061, 0x002D, 0x0076, 0x0061, 0x006C,
    0x0069, 0x0064, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E5A4CC049F6B: [u16; 13] = [
    0x0070u16, 0x0072, 0x006F, 0x0068, 0x0069, 0x0062, 0x0069, 0x0074, 0x002D, 0x0064,
    0x0074, 0x0064, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EA22493F9E34: [u16; 27] = [
    0x006Eu16, 0x006F, 0x0072, 0x006D, 0x0061, 0x006C, 0x0069, 0x007A, 0x0065, 0x002D,
    0x0061, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x002D,
    0x0076, 0x0061, 0x006C, 0x0075, 0x0065, 0x0073, 0x0000,
];

#[no_mangle]
pub static mut IID_ISAXExtensionHandler: GUID = _GUID {
    Data1: 0x437d6b59 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x62b8 as ::core::ffi::c_ushort,
    Data3: 0x4adb as ::core::ffi::c_ushort,
    Data4: [
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISAXXMLReaderExtension: GUID = _GUID {
    Data1: 0xb16ef36b as ::core::ffi::c_uint,
    Data2: 0x72ed as ::core::ffi::c_ushort,
    Data3: 0x4caa as ::core::ffi::c_ushort,
    Data4: [
        0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut saxreader_feature_map: [saxreader_feature_pair; 10] =
    [
        saxreader_feature_pair {
            feature: ExhaustiveErrors,
            name: RUSTCONV_C2R_WSTR_5B0E136220F0.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: ExternalGeneralEntities,
            name: RUSTCONV_C2R_WSTR_611C3E67F0B7.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: ExternalParameterEntities,
            name: RUSTCONV_C2R_WSTR_497F2CF16B1D.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: LexicalHandlerParEntities,
            name: RUSTCONV_C2R_WSTR_04F162B47B6C.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: NamespacePrefixes,
            name: RUSTCONV_C2R_WSTR_7243B8380377.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: Namespaces,
            name: RUSTCONV_C2R_WSTR_7D701FF71924.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: NormalizeAttributeValues,
            name: RUSTCONV_C2R_WSTR_EA22493F9E34.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: NormalizeLineBreaks,
            name: RUSTCONV_C2R_WSTR_80D6B685A9BD.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: ProhibitDTD,
            name: RUSTCONV_C2R_WSTR_E5A4CC049F6B.as_ptr() as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: SchemaValidation,
            name: RUSTCONV_C2R_WSTR_E064D5EFEAC8.as_ptr() as *const WCHAR,
        },
    ];

static mut empty_str: WCHAR = 0;

static mut saxreader_iface_tids: [tid_t; 2] = [IVBSAXXMLReader_tid, NULL_tid];

static mut saxreader_dispex: dispex_static_data_t =
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IVBSAXXMLReader_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const saxreader_iface_tids as *const tid_t,
    };

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel macro, no Rust declaration emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct stream_wrapper {
    pub ISequentialStream_iface: ISequentialStream,
    pub refcount: LONG,
    pub buffer: *const BYTE,
    pub size: DWORD,
    pub position: DWORD,
}

pub type attribute_type = i32;
pub const ATTR_TYPE_INVALID: attribute_type = 0;
pub const ATTR_TYPE_CDATA: attribute_type = 1;
pub const ATTR_TYPE_ID: attribute_type = 2;
pub const ATTR_TYPE_IDREF: attribute_type = 3;
pub const ATTR_TYPE_IDREFS: attribute_type = 4;
pub const ATTR_TYPE_ENTITY: attribute_type = 5;
pub const ATTR_TYPE_ENTITIES: attribute_type = 6;
pub const ATTR_TYPE_NMTOKEN: attribute_type = 7;
pub const ATTR_TYPE_NMTOKENS: attribute_type = 8;
pub const ATTR_TYPE_NOTATION: attribute_type = 9;
pub const ATTR_TYPE_ENUMERATION: attribute_type = 10;

pub type attribute_default_type = i32;
pub const ATTR_DEF_TYPE_NONE: attribute_default_type = 0;
pub const ATTR_DEF_TYPE_REQUIRED: attribute_default_type = 1;
pub const ATTR_DEF_TYPE_IMPLIED: attribute_default_type = 2;
pub const ATTR_DEF_TYPE_FIXED: attribute_default_type = 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub uri: BSTR,
    pub local: BSTR,
    pub qname: BSTR,
    pub value: BSTR,
    pub prefix: BSTR,
    pub nsdef: bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumeration {
    pub values: *mut BSTR,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct attlist_attr {
    pub name: parsed_name,
    pub type_: attribute_type,
    pub valuelist: enumeration,
    pub valuetype: attribute_default_type,
    pub value: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct attlist_decl {
    pub entry: list,
    pub name: BSTR,
    pub attributes: *mut attlist_attr,
    pub count: usize,
    pub capacity: usize,
}

pub type element_type = i32;
pub const ELEMENT_TYPE_UNDEFINED: element_type = 0;
pub const ELEMENT_TYPE_EMPTY: element_type = 1;
pub const ELEMENT_TYPE_ANY: element_type = 2;
pub const ELEMENT_TYPE_MIXED: element_type = 3;
pub const ELEMENT_TYPE_ELEMENT: element_type = 4;

pub type element_content_type = i32;
pub const ELEMENT_CONTENT_PCDATA: element_content_type = 1;
pub const ELEMENT_CONTENT_ELEMENT: element_content_type = 2;
pub const ELEMENT_CONTENT_SEQ: element_content_type = 3;
pub const ELEMENT_CONTENT_OR: element_content_type = 4;

pub type element_content_occurrence = i32;
pub const ELEMENT_CONTENT_ONCE: element_content_occurrence = 1;
pub const ELEMENT_CONTENT_OPT: element_content_occurrence = 2;
pub const ELEMENT_CONTENT_MULT: element_content_occurrence = 3;
pub const ELEMENT_CONTENT_PLUS: element_content_occurrence = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct element_content {
    pub name: BSTR,
    pub type_: element_content_type,
    pub occurrence: element_content_occurrence,
    pub left: *mut element_content,
    pub right: *mut element_content,
    pub parent: *mut element_content,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct element_decl {
    pub entry: list,
    pub name: BSTR,
    pub type_: element_type,
    pub content: *mut element_content,
    pub regex: *mut xmlregex,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct entity_part {
    pub value: BSTR,
    pub reference: bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct text_position {
    pub line: i32,
    pub column: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct entity_decl_content {
    pub parts: *mut entity_part,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct entity_decl {
    pub entry: list,
    pub name: BSTR,
    pub sysid: BSTR,
    pub value: BSTR,
    pub content: entity_decl_content,
    pub unparsed: bool,

    pub input_entry: list,
    pub visited: bool,
    pub remaining: usize,
    pub position: text_position,
}

pub type saxreader_feature = u32;
pub const FeatureUnknown: saxreader_feature = 0x00000000;
pub const ExhaustiveErrors: saxreader_feature = 0x00000001;
pub const ExternalGeneralEntities: saxreader_feature = 0x00000002;
pub const ExternalParameterEntities: saxreader_feature = 0x00000004;
pub const ForcedResync: saxreader_feature = 0x00000008;
pub const NamespacePrefixes: saxreader_feature = 0x00000010;
pub const Namespaces: saxreader_feature = 0x00000020;
pub const ParameterEntities: saxreader_feature = 0x00000040;
pub const PreserveSystemIndentifiers: saxreader_feature = 0x00000080;
pub const ProhibitDTD: saxreader_feature = 0x00000100;
pub const SchemaValidation: saxreader_feature = 0x00000200;
pub const ServerHttpRequest: saxreader_feature = 0x00000400;
pub const SuppressValidationfatalError: saxreader_feature = 0x00000800;
pub const UseInlineSchema: saxreader_feature = 0x00001000;
pub const UseSchemaLocation: saxreader_feature = 0x00002000;
pub const LexicalHandlerParEntities: saxreader_feature = 0x00004000;
pub const NormalizeLineBreaks: saxreader_feature = 0x00008000;
pub const NormalizeAttributeValues: saxreader_feature = 0x00010000;
pub const FeatureForceDWord: saxreader_feature = 0xffffffff;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxreader_feature_pair {
    pub feature: saxreader_feature,
    pub name: *const WCHAR,
}

// saxreader_feature_map: defined exactly by c2rust's file-scope data -- not emitted here.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ns {
    pub prefix: BSTR,
    pub uri: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct element_ns {
    pub entries: *mut ns,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct element {
    pub entry: list,
    pub name: parsed_name,
    pub uri: BSTR,
    pub ns: element_ns,
}

pub type saxhandler_type = i32;
pub const SAXContentHandler: saxhandler_type = 0;
pub const SAXDeclHandler: saxhandler_type = 1;
pub const SAXDTDHandler: saxhandler_type = 2;
pub const SAXEntityResolver: saxhandler_type = 3;
pub const SAXErrorHandler: saxhandler_type = 4;
pub const SAXLexicalHandler: saxhandler_type = 5;
pub const SAXExtensionHandler: saxhandler_type = 6;
pub const SAXHandler_Last: saxhandler_type = 7;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxanyhandler_iface {
    pub handler: *mut IUnknown,
    pub vbhandler: *mut IUnknown,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxcontenthandler_iface {
    pub handler: *mut ISAXContentHandler,
    pub vbhandler: *mut IVBSAXContentHandler,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxextensionhandler_iface {
    pub handler: *mut ISAXExtensionHandler,
    pub vbhandler: *mut IDispatch,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxerrorhandler_iface {
    pub handler: *mut ISAXErrorHandler,
    pub vbhandler: *mut IVBSAXErrorHandler,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxlexicalhandler_iface {
    pub handler: *mut ISAXLexicalHandler,
    pub vbhandler: *mut IVBSAXLexicalHandler,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxdtdhandler_iface {
    pub handler: *mut ISAXDTDHandler,
    pub vbhandler: *mut IVBSAXDTDHandler,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxdeclhandler_iface {
    pub handler: *mut ISAXDeclHandler,
    pub vbhandler: *mut IVBSAXDeclHandler,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxentityresolver_iface {
    pub handler: *mut ISAXEntityResolver,
    pub vbhandler: *mut IVBSAXEntityResolver,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union saxhandler_iface_u {
    pub content: saxcontenthandler_iface,
    pub entityresolver: saxentityresolver_iface,
    pub error: saxerrorhandler_iface,
    pub lexical: saxlexicalhandler_iface,
    pub dtd: saxdtdhandler_iface,
    pub decl: saxdeclhandler_iface,
    pub extension: saxextensionhandler_iface,
    pub anyhandler: saxanyhandler_iface,}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxhandler_iface {
    pub u: saxhandler_iface_u,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxreader {
    pub dispex: DispatchEx,
    pub IVBSAXXMLReader_iface: IVBSAXXMLReader,
    pub ISAXXMLReader_iface: ISAXXMLReader,
    pub ISAXXMLReaderExtension_iface: ISAXXMLReaderExtension,
    pub refcount: LONG,

    pub saxhandlers: [saxhandler_iface; SAXHandler_Last as usize],
    pub isParsing: BOOL,
    pub features: saxreader_feature,
    pub xmldecl_version: BSTR,
    pub xmldecl_standalone: BSTR,
    pub xmldecl_encoding: BSTR,
    pub max_xml_size: i32,
    pub max_element_depth: i32,
    pub empty_bstr: BSTR,
    pub version: MSXML_VERSION,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct encoded_buffer {
    pub data: *mut i8,
    pub cur: usize,
    pub allocated: usize,
    pub written: usize,
}

pub type xmlencoding = u32;
pub const XML_ENCODING_UNKNOWN: xmlencoding = 0;
pub const XML_ENCODING_UTF16LE: xmlencoding = 1;
pub const XML_ENCODING_UTF16BE: xmlencoding = 2;
pub const XML_ENCODING_UCS4BE: xmlencoding = 3;
pub const XML_ENCODING_UCS4LE: xmlencoding = 4;
pub const XML_ENCODING_UTF8: xmlencoding = 5;
pub const XML_ENCODING_LAST: xmlencoding = XML_ENCODING_UTF8;
pub const XML_ENCODING_FORCE_DWORD: xmlencoding = 0xffffffff;

pub type p_converter = Option<
    unsafe extern "C" fn(cp: UINT, src: *const i8, src_size: i32, buffer: *mut WCHAR, buffer_length: i32) -> i32,
>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_buffer {
    pub utf16: encoded_buffer,
    pub raw: encoded_buffer,
    pub encoding: xmlencoding,
    pub switched_encoding: bool,
    pub converter: p_converter,
    pub code_page: UINT,
    pub position: text_position,
    pub consumed: usize,
    pub raw_size: usize,
    pub last_cr: bool,

    pub chunk_size: u32,
    pub entities: list,
}

pub type saxreader_state = i32;
pub const SAX_PARSER_START: saxreader_state = 0;
pub const SAX_PARSER_MISC: saxreader_state = 1;
pub const SAX_PARSER_PI: saxreader_state = 2;
pub const SAX_PARSER_COMMENT: saxreader_state = 3;
pub const SAX_PARSER_START_TAG: saxreader_state = 4;
pub const SAX_PARSER_CONTENT: saxreader_state = 5;
pub const SAX_PARSER_CDATA: saxreader_state = 6;
pub const SAX_PARSER_END_TAG: saxreader_state = 7;
pub const SAX_PARSER_EPILOG: saxreader_state = 8;
pub const SAX_PARSER_XML_DECL: saxreader_state = 9;
pub const SAX_PARSER_EOF: saxreader_state = 10;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct string_buffer {
    pub data: *mut WCHAR,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dtd {
    pub refcount: u32,
    pub attr_decls: list,
    pub elements: list,
    pub entities: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxlocator_attributes {
    pub entries: *mut attribute,
    pub count: usize,
    pub capacity: usize,
    pub map: *mut usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxlocator_strings {
    pub xmlns_uri: BSTR,
    pub xml_uri: BSTR,
    pub null_uri: BSTR,
    pub typenames: [BSTR; ATTR_TYPE_NMTOKENS as usize + 1],
    pub valuenames: [BSTR; ATTR_DEF_TYPE_FIXED as usize + 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct saxlocator {
    pub IVBSAXLocator_iface: IVBSAXLocator,
    pub ISAXLocator_iface: ISAXLocator,
    pub IVBSAXAttributes_iface: IVBSAXAttributes,
    pub ISAXAttributes_iface: ISAXAttributes,
    pub refcount: LONG,
    pub saxreader: *mut saxreader,
    pub ret: HRESULT,
    pub line: i32,
    pub column: i32,
    pub vbInterface: bool,
    pub elements: list,
    pub state: saxreader_state,
    pub depth: i32,

    pub stream: *mut ISequentialStream,
    pub eos: bool,

    pub attributes: saxlocator_attributes,

    pub dtd: *mut dtd,

    pub strings: saxlocator_strings,

    pub collect: bool,
    pub scratch: string_buffer,
    pub buffer: input_buffer,
    pub start_document_position: text_position,
    pub status: HRESULT,
}

// Prototypes (saxlocator_standalone_init, saxreader_skipspaces, saxreader_parse_name,
// saxlocator_end_entity, saxreader_parse_xmldecl_attribute,
// saxreader_parse_children_contentspec) are function declarations and are not emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct content_model_build_context {
    pub ctxt: *mut xmlregex_parser_context,
    pub state: *mut xmlregex_state,
    pub status: HRESULT,
}

// ivbsaxattributes_vtbl, isaxattributes_vtbl, VBSAXLocatorVtbl, SAXLocatorVtbl,
// vbsaxxmlreadervtbl, saxxmlreadervtbl, saxxmlreaderextensionvtbl: COM vtable tables,
// generated separately (vtbl_gen.py) and not emitted here.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct chardata_context {
    pub buffer: string_buffer,
    pub position: text_position,
    pub count: usize,
    pub ch: WCHAR,
}

// saxreader_iface_tids and saxreader_dispex: defined exactly by c2rust's file-scope data -- not emitted here.
unsafe extern "C" fn bstr_equal(s1: BSTR, s2: BSTR) -> bool {
    if SysStringLen(s1) != SysStringLen(s2) {
        return false;
    }
    return !(memcmp(
        s1 as *const core::ffi::c_void,
        s2 as *const core::ffi::c_void,
        (SysStringLen(s1) as usize) * core::mem::size_of::<WCHAR>(),
    ) != 0);
}

unsafe extern "C" fn impl_from_ISequentialStream(iface: *mut ISequentialStream) -> *mut stream_wrapper {
    return CONTAINING_RECORD!(iface, stream_wrapper, ISequentialStream_iface);
}

unsafe extern "system" fn stream_wrapper_QueryInterface(iface: *mut ISequentialStream, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 ||
        IsEqualIID!(riid, &raw const IID_ISequentialStream) != 0
    {
        *out = iface as *mut core::ffi::c_void;
        ISequentialStream_AddRef(iface);
        return S_OK;
    }

    *out = core::ptr::null_mut();
    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn stream_wrapper_AddRef(iface: *mut ISequentialStream) -> ULONG {
    let stream: *mut stream_wrapper = impl_from_ISequentialStream(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*stream).refcount)) as ULONG;

    refcount
}
unsafe extern "system" fn stream_wrapper_Release(iface: *mut ISequentialStream) -> ULONG {
    let stream: *mut stream_wrapper = impl_from_ISequentialStream(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*stream).refcount)) as ULONG;

    if refcount == 0 {
        free(stream as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn stream_wrapper_Read(
    iface: *mut ISequentialStream,
    buff: *mut core::ffi::c_void,
    buff_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    let stream: *mut stream_wrapper = impl_from_ISequentialStream(iface);
    let mut size: DWORD;

    if (*stream).position >= (*stream).size {
        if !read_len.is_null() {
            *read_len = 0;
        }
        return S_FALSE;
    }

    size = (*stream).size - (*stream).position;
    if buff_size < size {
        size = buff_size;
    }

    memmove(buff, (*stream).buffer.add((*stream).position as usize) as *const core::ffi::c_void, size as usize);
    (*stream).position += size;

    if !read_len.is_null() {
        *read_len = size;
    }

    return S_OK;
}
unsafe extern "system" fn stream_wrapper_Write(
    iface: *mut ISequentialStream,
    buff: *const core::ffi::c_void,
    buff_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    TRACE!("%p, %p, %lu, %p.\n", iface, buff, buff_size, written);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn stream_wrapper_create(buffer: *const ::core::ffi::c_void, size: DWORD, ret: *mut *mut ISequentialStream) -> HRESULT {
    let mut object: *mut stream_wrapper = core::ptr::null_mut::<stream_wrapper>();

    object = calloc(1, (core::mem::size_of::<stream_wrapper>()) as _) as *mut stream_wrapper;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ISequentialStream_iface.lpVtbl = core::ptr::addr_of!(stream_wrapper_vtbl);
    (*object).refcount = 1;
    (*object).buffer = buffer as *const BYTE;
    (*object).size = size;

    *ret = core::ptr::addr_of_mut!((*object).ISequentialStream_iface);

    return S_OK;
}

unsafe extern "C" fn get_saxreader_feature(name: *const WCHAR) -> saxreader_feature {
    let mut min: i32;
    let mut max: i32;
    let mut n: i32;
    let mut c: i32;

    min = 0;
    max = (core::mem::size_of::<[saxreader_feature_pair; 10]>() / core::mem::size_of::<saxreader_feature_pair>()) as i32 - 1;

    while min <= max {
        n = (min + max) / 2;

        c = wcscmp(saxreader_feature_map[n as usize].name, name);
        if c == 0 {
            return saxreader_feature_map[n as usize].feature;
        }

        if c > 0 {
            max = n - 1;
        } else {
            min = n + 1;
        }
    }

    return FeatureUnknown;
}

unsafe extern "C" fn saxreader_put_handler(reader: *mut saxreader, type_: saxhandler_type, ptr: *mut core::ffi::c_void, vb: bool) -> HRESULT {
    let iface: *mut saxanyhandler_iface = &raw mut (*reader).saxhandlers[type_ as usize].u.anyhandler;
    let unk: *mut IUnknown = ptr as *mut IUnknown;

    if !unk.is_null() {
        IUnknown_AddRef(unk);
    }

    if (vb && !(*iface).vbhandler.is_null()) || (!vb && !(*iface).handler.is_null()) {
        IUnknown_Release(if vb { (*iface).vbhandler } else { (*iface).handler });
    }

    if vb {
        (*iface).vbhandler = unk;
    } else {
        (*iface).handler = unk;
    }

    S_OK
}

unsafe extern "C" fn saxreader_get_handler(
    reader: *const saxreader,
    type_: saxhandler_type,
    vb: bool,
    ret: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let iface: *const saxanyhandler_iface =
        core::ptr::addr_of!((*reader).saxhandlers[type_ as usize].u.anyhandler);

    if ret.is_null() {
        return E_POINTER;
    }

    if (vb && !(*iface).vbhandler.is_null()) || (!vb && !(*iface).handler.is_null()) {
        if vb {
            (((*(*(*iface).vbhandler).lpVtbl).AddRef).unwrap_unchecked())((*iface).vbhandler);
        } else {
            (((*(*(*iface).handler).lpVtbl).AddRef).unwrap_unchecked())((*iface).handler);
        }
    }

    *ret = (if vb { (*iface).vbhandler } else { (*iface).handler }) as *mut core::ffi::c_void;

    return S_OK;
}

unsafe extern "C" fn saxreader_get_contenthandler(reader: *mut saxreader) -> *mut saxcontenthandler_iface {
    return &raw mut (*reader).saxhandlers[SAXContentHandler as usize].u.content;
}

unsafe extern "C" fn saxreader_get_extensionhandler(
    reader: *mut saxreader,
) -> *mut saxextensionhandler_iface {
    return &raw mut (*(&raw mut (*reader).saxhandlers as *mut saxhandler_iface)
        .offset(SAXExtensionHandler as isize))
    .u
    .extension;
}

unsafe extern "C" fn saxreader_get_errorhandler(
    reader: *mut saxreader,
) -> *mut saxerrorhandler_iface {
    return core::ptr::addr_of_mut!(
        (*(*reader).saxhandlers.as_mut_ptr().offset(SAXErrorHandler as isize)).u.error
    );
}

unsafe extern "C" fn saxreader_get_lexicalhandler(
    reader: *mut saxreader,
) -> *mut saxlexicalhandler_iface {
    return &raw mut (*reader).saxhandlers[SAXLexicalHandler as usize].u.lexical;
}

unsafe extern "C" fn saxreader_get_dtdhandler(reader: *mut saxreader) -> *mut saxdtdhandler_iface {
    return &raw mut (*reader).saxhandlers[SAXDTDHandler as usize].u.dtd;
}

unsafe extern "C" fn saxreader_get_declhandler(reader: *mut saxreader) -> *mut saxdeclhandler_iface {
    return core::ptr::addr_of_mut!(
        (*(*reader).saxhandlers.as_mut_ptr().add(SAXDeclHandler as usize)).u.decl
    );
}

unsafe extern "C" fn encoded_buffer_cleanup(buffer: *mut encoded_buffer) {
    free((*buffer).data as *mut ::core::ffi::c_void);
    memset(buffer as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<encoded_buffer>());
}

unsafe extern "C" fn saxreader_get_encoding_name(encoding: xmlencoding) -> *const ::core::ffi::c_char {
    let mut names: [*const ::core::ffi::c_char; 6] = [core::ptr::null(); 6];
    names[XML_ENCODING_UNKNOWN as usize] = b"unknown\0" as *const u8 as *const ::core::ffi::c_char;
    names[XML_ENCODING_UTF16LE as usize] = b"utf16le\0" as *const u8 as *const ::core::ffi::c_char;
    names[XML_ENCODING_UTF16BE as usize] = b"utf16be\0" as *const u8 as *const ::core::ffi::c_char;
    names[XML_ENCODING_UCS4BE as usize] = b"ucs4be\0" as *const u8 as *const ::core::ffi::c_char;
    names[XML_ENCODING_UCS4LE as usize] = b"ucs4le\0" as *const u8 as *const ::core::ffi::c_char;
    names[XML_ENCODING_UTF8 as usize] = b"utf8\0" as *const u8 as *const ::core::ffi::c_char;
    if encoding as ::core::ffi::c_uint > XML_ENCODING_LAST as ::core::ffi::c_uint {
        return b"<out-of-bounds>\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return names[encoding as usize];
}

unsafe extern "C" fn saxreader_get_encoding_codepage(name: *const WCHAR, codepage: *mut UINT) -> bool {
    struct EncodingEntry {
        name: *const u16,
        codepage: UINT,
    }
    static mut encodings: [EncodingEntry; 24] = [
        EncodingEntry { name: RUSTCONV_WSTR_A76E4FAD93B7.as_ptr(), codepage: 932 },
        EncodingEntry { name: RUSTCONV_WSTR_50F0850F7C8A.as_ptr(), codepage: 932 },
        EncodingEntry { name: RUSTCONV_WSTR_DD1F0562DA85.as_ptr(), codepage: 936 },
        EncodingEntry { name: RUSTCONV_WSTR_10E6812E482F.as_ptr(), codepage: 936 },
        EncodingEntry { name: RUSTCONV_WSTR_57775B4BEF28.as_ptr(), codepage: 20127 },
        EncodingEntry { name: RUSTCONV_WSTR_290B56F1D5B7.as_ptr(), codepage: 28591 },
        EncodingEntry { name: RUSTCONV_WSTR_856A36E7BC4D.as_ptr(), codepage: 28591 },
        EncodingEntry { name: RUSTCONV_WSTR_24F03B403EB7.as_ptr(), codepage: 28592 },
        EncodingEntry { name: RUSTCONV_WSTR_A5A8BBA12976.as_ptr(), codepage: 28593 },
        EncodingEntry { name: RUSTCONV_WSTR_071387C1C40A.as_ptr(), codepage: 28594 },
        EncodingEntry { name: RUSTCONV_WSTR_D9CD04DD4510.as_ptr(), codepage: 28595 },
        EncodingEntry { name: RUSTCONV_WSTR_70FBE927B69A.as_ptr(), codepage: 28596 },
        EncodingEntry { name: RUSTCONV_WSTR_298AA1513E7A.as_ptr(), codepage: 28597 },
        EncodingEntry { name: RUSTCONV_WSTR_56584A1ACF23.as_ptr(), codepage: 28598 },
        EncodingEntry { name: RUSTCONV_WSTR_00C6241C3611.as_ptr(), codepage: 28599 },
        EncodingEntry { name: RUSTCONV_WSTR_273B81FE2F12.as_ptr(), codepage: 1250 },
        EncodingEntry { name: RUSTCONV_WSTR_16BE4AB09160.as_ptr(), codepage: 1251 },
        EncodingEntry { name: RUSTCONV_WSTR_C4CFC097755E.as_ptr(), codepage: 1252 },
        EncodingEntry { name: RUSTCONV_WSTR_1111718DF3E8.as_ptr(), codepage: 1253 },
        EncodingEntry { name: RUSTCONV_WSTR_292C96544132.as_ptr(), codepage: 1254 },
        EncodingEntry { name: RUSTCONV_WSTR_F32E9C993F42.as_ptr(), codepage: 1255 },
        EncodingEntry { name: RUSTCONV_WSTR_6ECEF2858E29.as_ptr(), codepage: 1256 },
        EncodingEntry { name: RUSTCONV_WSTR_CE5B66F40FC7.as_ptr(), codepage: 1257 },
        EncodingEntry { name: RUSTCONV_WSTR_53EB35CFA6D9.as_ptr(), codepage: 1258 },
    ];

    let mut i: i32 = 0;
    while (i as usize) < ARRAYSIZE!(encodings) as usize {
        if wcsicmp(name, encodings[i as usize].name) == 0 {
            *codepage = encodings[i as usize].codepage;
            return true;
        }
        i += 1;
    }

    false
}

unsafe extern "C" fn saxreader_can_ignore_encoding(encoding: *const WCHAR) -> bool {
    static mut encodings: [*const WCHAR; 2] = [RUSTCONV_WSTR_AD3754905625.as_ptr(), RUSTCONV_WSTR_CF23D4B2532B.as_ptr()];

    let mut i: i32 = 0;
    while (i as usize) < ARRAYSIZE!(encodings) as usize {
        if ((wcsicmp(encoding, encodings[i as usize])) == 0) {
            return true;
        }
        i += 1;
    }

    false
}

unsafe extern "C" fn convert_mbtowc(
    cp: UINT,
    src: *const i8,
    src_size: i32,
    buffer: *mut u16,
    buffer_length: i32,
) -> i32 {
    return MultiByteToWideChar(cp, 0, src, src_size, buffer, buffer_length);
}

unsafe extern "C" fn convert_utf16be(
    cp: UINT,
    src: *const ::core::ffi::c_char,
    src_size: ::core::ffi::c_int,
    buffer: *mut WCHAR,
    buffer_length: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let size: size_t = min!(src_size / 2, buffer_length) as size_t;

    if buffer.is_null() {
        return src_size / 2;
    }

    let mut i: ::core::ffi::c_int = 0;
    while (i as size_t) < size {
        *buffer.offset(i as isize) = (*src
            .offset((2 * i + 1) as isize)
            as ::core::ffi::c_int
            | (*src.offset((2 * i) as isize) as ::core::ffi::c_int)
                << 8) as WCHAR;
        i += 1;
    }
    return size as ::core::ffi::c_int;
}
unsafe extern "C" fn saxreader_convert_u32_to_u16(ch: UINT32, out: *mut WCHAR) -> u32 {
    if ch < 0x10000 {
        *out.offset(0 as isize) = ch as WCHAR;
        *out.offset(1 as isize) = 0 as WCHAR;
        *out.offset(2 as isize) = 0 as WCHAR;
        return 1;
    } else {
        *out.offset(0 as isize) =
            (((ch.wrapping_sub(0x10000)) >> 10)
                .wrapping_add(0xd800)) as WCHAR;
        *out.offset(1 as isize) =
            (((ch.wrapping_sub(0x10000)) & 0x3ff)
                .wrapping_add(0xdc00)) as WCHAR;
        *out.offset(2 as isize) = 0 as WCHAR;
        return 2;
    }
}

unsafe extern "C" fn convert_ucs4le(
    cp: UINT,
    src: *const ::core::ffi::c_char,
    src_size: ::core::ffi::c_int,
    buffer: *mut WCHAR,
    buffer_length: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut buffer = buffer;
    let mut buffer_length = buffer_length;
    let mut src_size = src_size;
    let mut u: *const UINT32 = src as *const UINT32;
    let mut size: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int;
    let p: *mut WCHAR = buffer;

    if src_size % 4 != 0 {
        return 0;
    }

    if buffer.is_null() {
        let mut i: ::core::ffi::c_int = 0;
        while i < src_size / 4 {
            size += 1;
            if *u.offset(i as isize) > 0xffff {
                size += 1;
            }
            i += 1;
        }
        return size;
    }

    while buffer_length != 0 && src_size != 0 {
        if *u > 0xffff && buffer_length < 2 {
            break;
        }
        len = saxreader_convert_u32_to_u16(*u, buffer) as ::core::ffi::c_int;
        buffer_length -= len;
        buffer = buffer.offset(len as isize);
        u = u.offset(1);
    }

    buffer.offset_from(p) as ::core::ffi::c_int
}

unsafe extern "C" fn convert_ucs4be(
    cp: UINT,
    src: *const ::core::ffi::c_char,
    src_size: ::core::ffi::c_int,
    buffer: *mut WCHAR,
    buffer_length: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let u: *const UINT32 = src as *const UINT32;
    let mut size: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int;
    let mut buffer = buffer;
    let p: *mut WCHAR = buffer;
    let mut _u: UINT32;
    let mut u = u;
    let mut buffer_length = buffer_length;
    let mut src_size = src_size;

    if src_size % 4 != 0 {
        return 0;
    }

    if buffer.is_null() {
        let mut i: ::core::ffi::c_int = 0;
        while i < src_size / 4 {
            size += 1;
            if *u.offset(i as isize) & 0xffff != 0 {
                size += 1;
            }
            i += 1;
        }
        return size;
    }

    while buffer_length != 0 && src_size != 0 {
        _u = RtlUlongByteSwap(*u);
        if _u > 0xffff && buffer_length < 2 {
            break;
        }
        len = saxreader_convert_u32_to_u16(_u, buffer) as ::core::ffi::c_int;
        buffer_length -= len;
        buffer = buffer.offset(len as isize);
        u = u.offset(1);
    }

    buffer.offset_from(p) as ::core::ffi::c_int
}

unsafe extern "C" fn convert_get_converter(encoding: xmlencoding) -> p_converter {
    match encoding as u32 {
        XML_ENCODING_UCS4BE => {
            return Some(convert_ucs4be);
        }
        XML_ENCODING_UCS4LE => {
            return Some(convert_ucs4le);
        }
        XML_ENCODING_UTF16BE => {
            return Some(convert_utf16be);
        }
        XML_ENCODING_UTF8 => {
            return Some(convert_mbtowc);
        }
        XML_ENCODING_UTF16LE | _ => {}
    }

    None
}

unsafe extern "C" fn convert_get_codepage(encoding: xmlencoding) -> UINT {
    match encoding {
        XML_ENCODING_UTF16LE => {
            return 1200;
        }
        XML_ENCODING_UTF8 => {
            return CP_UTF8;
        }
        _ => {}
    }

    return 0;
}

unsafe extern "C" fn convert_estimate_raw_size(encoding: xmlencoding, size: ULONG) -> ULONG {
    match encoding as u32 {
        XML_ENCODING_UTF16LE | XML_ENCODING_UTF16BE => {
            return size.wrapping_mul(2);
        }
        XML_ENCODING_UTF8 => {
            return size.wrapping_mul(3);
        }
        XML_ENCODING_UCS4BE | XML_ENCODING_UCS4LE => {
            return size.wrapping_mul(4);
        }
        _ => {
            return 0;
        }
    }
}

unsafe extern "C" fn is_mb_codepage(codepage: UINT) -> bool {
    return codepage == 932 || codepage == 936;
}

unsafe extern "C" fn convert_get_raw_length(buffer: *mut input_buffer) -> size_t {
    let raw: *const encoded_buffer = &raw const (*buffer).raw;
    let mut size: size_t = (*raw).written;

    if (*buffer).encoding as ::core::ffi::c_uint
        == XML_ENCODING_UTF8 as ::core::ffi::c_uint
    {
        if (*buffer).code_page == CP_UTF8 as UINT {
            /* Incomplete single byte char, look for a start byte of multibyte char. */
            if *(*raw).data.offset(size.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int
                & 0x80 as ::core::ffi::c_int
                != 0
            {
                loop {
                    size = size.wrapping_sub(1);
                    if !(size != 0
                        && *(*raw).data.offset(size as isize) as ::core::ffi::c_int
                            & 0xc0 as ::core::ffi::c_int
                            == 0)
                    {
                        break;
                    }
                }
            }
        } else if is_mb_codepage((*buffer).code_page) {
            /* Attempt to skip incomplete character */
            if size > 2 as size_t
                && IsDBCSLeadByteEx(
                    (*buffer).code_page,
                    *(*raw).data.offset(size.wrapping_sub(1 as size_t) as isize)
                        as BYTE,
                ) != 0
                && IsDBCSLeadByteEx(
                    (*buffer).code_page,
                    *(*raw).data.offset(size.wrapping_sub(2 as size_t) as isize)
                        as BYTE,
                ) == 0
            {
                size = size.wrapping_sub(1);
            }
        }
    }

    return size.wrapping_sub((*raw).cur);
}
unsafe extern "C" fn impl_from_IVBSAXXMLReader(iface: *mut IVBSAXXMLReader) -> *mut saxreader {
    CONTAINING_RECORD!(iface, saxreader, IVBSAXXMLReader_iface)
}

unsafe extern "C" fn impl_from_ISAXXMLReader(iface: *mut ISAXXMLReader) -> *mut saxreader {
    return CONTAINING_RECORD!(iface, saxreader, ISAXXMLReader_iface);
}
unsafe extern "C" fn impl_from_ISAXXMLReaderExtension(iface: *mut ISAXXMLReaderExtension) -> *mut saxreader {
    CONTAINING_RECORD!(iface, saxreader, ISAXXMLReaderExtension_iface)
}

unsafe extern "C" fn impl_from_IVBSAXLocator(iface: *mut IVBSAXLocator) -> *mut saxlocator {
    return CONTAINING_RECORD!(iface, saxlocator, IVBSAXLocator_iface);
}
unsafe extern "C" fn impl_from_ISAXLocator(iface: *mut ISAXLocator) -> *mut saxlocator {
    CONTAINING_RECORD!(iface, saxlocator, ISAXLocator_iface)
}

unsafe extern "C" fn impl_from_IVBSAXAttributes(iface: *mut IVBSAXAttributes) -> *mut saxlocator {
    return CONTAINING_RECORD!(iface, saxlocator, IVBSAXAttributes_iface);
}

unsafe extern "C" fn impl_from_ISAXAttributes(iface: *mut ISAXAttributes) -> *mut saxlocator {
    return CONTAINING_RECORD!(iface, saxlocator, ISAXAttributes_iface);
}

unsafe extern "C" fn saxreader_has_handler(
    locator: *const saxlocator,
    type_: saxhandler_type,
) -> bool {
    let iface: *mut saxanyhandler_iface =
        core::ptr::addr_of_mut!((*(*locator).saxreader).saxhandlers[type_ as usize].u.anyhandler);
    return ((*locator).vbInterface && !(*iface).vbhandler.is_null())
        || (!(*locator).vbInterface && !(*iface).handler.is_null());
}

unsafe extern "C" fn set_feature_value(
    reader: *mut saxreader,
    feature: saxreader_feature,
    mut value: VARIANT_BOOL,
) -> HRESULT {
    if ((*reader).version as u32) < MSXML4 as u32 && value != VARIANT_TRUE {
        value = VARIANT_FALSE;
    }
    if ((*reader).version as u32) >= MSXML4 as u32 && value != VARIANT_FALSE {
        value = VARIANT_TRUE;
    }

    if value == VARIANT_TRUE {
        (*reader).features = core::mem::transmute::<u32, saxreader_feature>(
            (*reader).features as u32 | feature as u32,
        );
    } else {
        (*reader).features = core::mem::transmute::<u32, saxreader_feature>(
            (*reader).features as u32 & !(feature as u32),
        );
    }

    S_OK
}

unsafe extern "C" fn get_feature_value(
    reader: *const saxreader,
    feature: saxreader_feature,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    *value = if (*reader).features as u32 & feature as u32 != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    S_OK
}

unsafe extern "C" fn saxreader_set_error(locator: *mut saxlocator, status: HRESULT) {
    if (*locator).status == S_OK {
        (*locator).status = status;
    }
}

unsafe extern "C" fn saxreader_new_dtd(locator: *mut saxlocator) -> *mut dtd {
    let mut dtd: *mut dtd;

    dtd = calloc(1, (core::mem::size_of::<dtd>()) as _) as *mut dtd;
    if dtd.is_null() {
        saxreader_set_error(locator, E_OUTOFMEMORY);
        return core::ptr::null_mut();
    }

    (*dtd).refcount = 1;
    list_init(core::ptr::addr_of_mut!((*dtd).elements));
    list_init(core::ptr::addr_of_mut!((*dtd).attr_decls));
    list_init(core::ptr::addr_of_mut!((*dtd).entities));

    dtd
}

unsafe extern "C" fn saxreader_clear_enumeration(list: *mut enumeration) {
    let mut i: size_t = 0 as size_t;
    while i < (*list).count {
        SysFreeString(*(*list).values.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free((*list).values as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn saxreader_free_name(name: *mut parsed_name) {
    SysFreeString((*name).prefix);
    SysFreeString((*name).local);
    SysFreeString((*name).qname);
    memset(name as *mut core::ffi::c_void, 0, core::mem::size_of::<parsed_name>());
}

unsafe extern "C" fn saxreader_free_attlist(decl: *mut attlist_decl) {
    let mut i: size_t = 0;
    while i < (*decl).count {
        let attr: *mut attlist_attr = (*decl).attributes.offset(i as isize) as *mut attlist_attr;
        saxreader_free_name(&raw mut (*attr).name);
        saxreader_clear_enumeration(&raw mut (*attr).valuelist);
        SysFreeString((*attr).value);
        i = i.wrapping_add(1);
    }
    SysFreeString((*decl).name);
    free((*decl).attributes as *mut ::core::ffi::c_void);
    free(decl as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn saxreader_free_entity(entity: *mut entity_decl) {
    SysFreeString((*entity).name);
    SysFreeString((*entity).sysid);
    SysFreeString((*entity).value);
    free(entity as *mut core::ffi::c_void);
}

unsafe extern "C" fn saxreader_free_element_content(mut c: *mut element_content) -> *mut element_content {
    let mut depth: i32 = 0;

    loop {
        let mut parent: *mut element_content;

        while !(*c).left.is_null() || !(*c).right.is_null() {
            c = if !(*c).left.is_null() { (*c).left } else { (*c).right };
            depth += 1;
        }

        SysFreeString((*c).name);
        parent = (*c).parent;
        if depth == 0 || parent.is_null() {
            free(c as *mut core::ffi::c_void);
            break;
        }
        if c == (*parent).left {
            (*parent).left = core::ptr::null_mut();
        } else {
            (*parent).right = core::ptr::null_mut();
        }
        free(c as *mut core::ffi::c_void);

        if !(*parent).right.is_null() {
            c = (*parent).right;
        } else {
            depth -= 1;
            c = parent;
        }
    }

    core::ptr::null_mut()
}
unsafe extern "C" fn saxreader_free_element_decl(decl: *mut element_decl) {
    if !(*decl).content.is_null() {
        saxreader_free_element_content((*decl).content);
    }
    SysFreeString((*decl).name);
    xmlregex_free((*decl).regex);
    free(decl as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_get_element_decl(dtd: *mut dtd, name: BSTR) -> *mut element_decl {
    let mut decl: *mut element_decl = ::core::ptr::null_mut::<element_decl>();
    decl = ((*dtd).elements.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(element_decl, entry) as isize),
    ) as *mut element_decl;
    while core::ptr::addr_of_mut!((*decl).entry) != core::ptr::addr_of_mut!((*dtd).elements) {
        if bstr_equal((*decl).name, name) {
            return decl as *mut element_decl;
        }
        decl = ((*decl).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(element_decl, entry) as isize),
        ) as *mut element_decl;
    }
    return ::core::ptr::null_mut::<element_decl>();
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_get_attr_decl(dtd: *mut dtd, attr: *mut domnode) -> *mut attlist_attr {
    let elem: *mut domnode = (*attr).parent;
    let mut decl: *mut attlist_decl = core::ptr::null_mut::<attlist_decl>();
    decl = ((*dtd).attr_decls.next as *mut u8).offset(
        -(core::mem::offset_of!(attlist_decl, entry) as isize),
    ) as *mut attlist_decl;
    while core::ptr::addr_of_mut!((*decl).entry) != core::ptr::addr_of_mut!((*dtd).attr_decls) {
        if bstr_equal((*decl).name, (*elem).qname) != false {
            let mut i: size_t = 0;
            while i < (*decl).count {
                if bstr_equal((*(*decl).attributes.offset(i as isize)).name.qname, (*attr).qname) != false {
                    return (*decl).attributes.offset(i as isize) as *mut attlist_attr;
                }
                i = i.wrapping_add(1);
            }
        }
        decl = ((*decl).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(attlist_decl, entry) as isize),
        ) as *mut attlist_decl;
    }
    core::ptr::null_mut::<attlist_attr>()
}

unsafe extern "C" fn parser_dtd_has_id(ctxt: *mut validation_context, value: BSTR) -> bool {
    let mut i: size_t = 0 as size_t;
    while i < (*ctxt).id.count {
        if bstr_equal(*(*ctxt).id.values.offset(i as isize), value) {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

unsafe extern "C" fn parser_dtd_validate_add_id(ctxt: *mut validation_context, value: BSTR) -> bool {
    if parser_dtd_has_id(ctxt, value) {
        return false;
    }

    if !array_reserve(
        &raw mut (*ctxt).id.values as *mut *mut ::core::ffi::c_void,
        &raw mut (*ctxt).id.capacity,
        (*ctxt).id.count + 1,
        ::core::mem::size_of::<BSTR>() /* C: sizeof(*ctxt->id.values) */,
    ) {
        return false;
    }

    let idx = (*ctxt).id.count;
    (*ctxt).id.count += 1;
    *(*ctxt).id.values.add(idx) = SysAllocString(value as *const OLECHAR);
    return true;
}

unsafe extern "C" fn parser_dtd_validate_add_idref(
    ctxt: *mut validation_context,
    decl: *mut attlist_attr,
    value: BSTR,
) -> bool {
    if !array_reserve(
        &raw mut (*ctxt).idref.refs as *mut *mut ::core::ffi::c_void,
        &raw mut (*ctxt).idref.capacity,
        (*ctxt).idref.count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<validation_context__bindgen_ty_2__bindgen_ty_1>() as size_t, // C: sizeof(*ctxt->idref.refs)
    ) {
        return false;
    }
    let fresh25 = &raw mut (*(*ctxt).idref.refs.offset((*ctxt).idref.count as isize)).value;
    *fresh25 = SysAllocString(value as *const OLECHAR);
    let fresh26 = &raw mut (*(*ctxt).idref.refs.offset((*ctxt).idref.count as isize)).decl;
    *fresh26 = decl as *mut attlist_attr;
    (*ctxt).idref.count = (*ctxt).idref.count.wrapping_add(1);
    return true;
}

unsafe extern "C" fn parser_dtd_validate_idrefs(ctxt: *mut validation_context, value: BSTR) -> bool {
    let mut locator: saxlocator = saxlocator {
        IVBSAXLocator_iface: IVBSAXLocator {
            lpVtbl: core::ptr::null::<IVBSAXLocatorVtbl>(),
        },
        ISAXLocator_iface: ISAXLocator {
            lpVtbl: core::ptr::null::<ISAXLocatorVtbl>(),
        },
        IVBSAXAttributes_iface: IVBSAXAttributes {
            lpVtbl: core::ptr::null::<IVBSAXAttributesVtbl>(),
        },
        ISAXAttributes_iface: ISAXAttributes {
            lpVtbl: core::ptr::null::<ISAXAttributesVtbl>(),
        },
        refcount: 0,
        saxreader: core::ptr::null_mut::<saxreader>(),
        ret: 0,
        line: 0,
        column: 0,
        vbInterface: false,
        elements: list {
            next: core::ptr::null_mut::<list>(),
            prev: core::ptr::null_mut::<list>(),
        },
        state: SAX_PARSER_START,
        depth: 0,
        stream: core::ptr::null_mut::<ISequentialStream>(),
        eos: false,
        attributes: saxlocator_attributes {
            entries: core::ptr::null_mut::<attribute>(),
            count: 0,
            capacity: 0,
            map: core::ptr::null_mut::<size_t>(),
        },
        dtd: core::ptr::null_mut::<dtd>(),
        strings: saxlocator_strings {
            xmlns_uri: core::ptr::null_mut::<OLECHAR>(),
            xml_uri: core::ptr::null_mut::<OLECHAR>(),
            null_uri: core::ptr::null_mut::<OLECHAR>(),
            typenames: [core::ptr::null_mut::<OLECHAR>(); 9],
            valuenames: [core::ptr::null_mut::<OLECHAR>(); 4],
        },
        collect: false,
        scratch: string_buffer {
            data: core::ptr::null_mut::<WCHAR>(),
            count: 0,
            capacity: 0,
        },
        buffer: input_buffer {
            utf16: encoded_buffer {
                data: core::ptr::null_mut::<core::ffi::c_char>(),
                cur: 0,
                allocated: 0,
                written: 0,
            },
            raw: encoded_buffer {
                data: core::ptr::null_mut::<core::ffi::c_char>(),
                cur: 0,
                allocated: 0,
                written: 0,
            },
            encoding: XML_ENCODING_UNKNOWN,
            switched_encoding: false,
            converter: None,
            code_page: 0,
            position: text_position { line: 0, column: 0 },
            consumed: 0,
            raw_size: 0,
            last_cr: false,
            chunk_size: 0,
            entities: list {
                next: core::ptr::null_mut::<list>(),
                prev: core::ptr::null_mut::<list>(),
            },
        },
        start_document_position: text_position { line: 0, column: 0 },
        status: 0,
    };
    let mut stream: *mut ISequentialStream = core::ptr::null_mut::<ISequentialStream>();
    let mut hr: HRESULT = 0;
    let mut part: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ret: bool = false;

    hr = stream_wrapper_create(
        value as *const core::ffi::c_void,
        (SysStringLen(value) as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
            as DWORD,
        &raw mut stream,
    );
    if ((hr) < 0) {
        (*ctxt).code = hr as LONG;
        return false;
    }
    saxlocator_standalone_init(&raw mut locator, stream);

    while !locator.eos {
        saxreader_skipspaces(&raw mut locator);
        saxreader_parse_name(&raw mut locator, &raw mut part);
        if locator.status != S_OK {
            (*ctxt).code = locator.status as LONG;
            break;
        } else {
            saxreader_skipspaces(&raw mut locator);
            ret = parser_dtd_has_id(ctxt, part);
            SysFreeString(part);
            if ret {
                continue;
            }
            (*ctxt).code = E_DOM_ELEMENT_ID_NOT_FOUND as core::ffi::c_uint as LONG;
            break;
        }
    }

    encoded_buffer_cleanup(&raw mut locator.buffer.utf16);
    ISequentialStream_Release(stream);

    return (*ctxt).code == S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_validate_references(ctxt: *mut validation_context) -> bool {
    let mut i: size_t = 0;
    while i < (*ctxt).idref.count {
        if (*(*(*ctxt).idref.refs.offset(i as isize)).decl).type_ == ATTR_TYPE_IDREF {
            if !parser_dtd_has_id(ctxt, (*(*ctxt).idref.refs.offset(i as isize)).value) {
                (*ctxt).code = (E_DOM_ELEMENT_ID_NOT_FOUND) as i32;
                return false;
            }
        } else if (*(*(*ctxt).idref.refs.offset(i as isize)).decl).type_ == ATTR_TYPE_IDREFS {
            if !parser_dtd_validate_idrefs(ctxt, (*(*ctxt).idref.refs.offset(i as isize)).value) {
                return false;
            }
        }
        i = i.wrapping_add(1);
    }
    return true;
}

#[no_mangle]
pub unsafe extern "C" fn parser_dtd_validate_attribute_value(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    decl: *mut attlist_attr,
    attr: *mut domnode,
) -> bool {
    let mut ret: bool = true;
    let mut hr: HRESULT;
    let mut value: BSTR = core::ptr::null_mut();

    hr = node_get_text(attr, &mut value);
    if hr < 0 {
        (*ctxt).code = hr;
        return false;
    }

    /* Instances must have same value for #FIXED defaults. */
    if (*decl).valuetype == ATTR_DEF_TYPE_FIXED && ((wcscmp(value, (*decl).value)) != 0) {
        (*ctxt).code = (E_DOM_ATTRIBUTE_FIXED) as i32;
        ret = false;
    }

    if ret && (*decl).type_ == ATTR_TYPE_ENUMERATION {
        ret = false;
        let mut i: usize = 0;
        while i < (*decl).valuelist.count {
            if ((wcscmp(*(*decl).valuelist.values.add(i), value)) == 0) {
                ret = true;
                break;
            }
            i += 1;
        }

        if !ret {
            (*ctxt).code = (E_DOM_ATTRIBUTE_VALUE) as i32;
        }
    }

    if ret && (*decl).type_ == ATTR_TYPE_ID && !parser_dtd_validate_add_id(ctxt, value) {
        (*ctxt).code = (E_DOM_DUPLICATE_ID_VALUE) as i32;
        ret = false;
    }

    if (*decl).type_ == ATTR_TYPE_IDREF || (*decl).type_ == ATTR_TYPE_IDREFS {
        parser_dtd_validate_add_idref(ctxt, decl, value);
    }

    SysFreeString(value);

    ret
}

unsafe extern "C" fn parser_dtd_validate_element_mixed_content(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    decl: *mut element_decl,
    elem: *mut domnode,
) -> bool {
    let mut child: *mut domnode = domnode_get_first_child(elem);
    let mut content: *mut element_content;

    while !child.is_null() {
        if (*child).type_ as u32 == NODE_ELEMENT as u32 {
            content = (*decl).content;
            while !content.is_null() {
                if (*content).type_ as u32 == ELEMENT_CONTENT_ELEMENT as u32 {
                    if bstr_equal((*content).name, (*elem).qname) {
                        break;
                    }
                } else if (*content).type_ as u32 == ELEMENT_CONTENT_OR as u32
                    && !(*content).left.is_null()
                    && (*(*content).left).type_ as u32 == ELEMENT_CONTENT_ELEMENT as u32
                {
                    if bstr_equal((*(*content).left).name, (*elem).qname) {
                        break;
                    }
                }

                content = (*content).right;
            }

            if content.is_null() {
                (*ctxt).code = E_DOM_INVALID_CONTENT as _;
                return false;
            }
        }

        child = domnode_get_next_sibling(child);
    }

    true
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_check_required_attributes(ctxt: *mut validation_context, dtd: *mut dtd, elem: *mut domnode) -> bool {
    let mut attlist_decl: *mut attlist_decl;
    let mut attr: *mut domnode = core::ptr::null_mut();

    attlist_decl = ((*dtd).attr_decls.next as *mut u8).offset(
        -(core::mem::offset_of!(attlist_decl, entry) as isize),
    ) as *mut attlist_decl;
    while core::ptr::addr_of_mut!((*attlist_decl).entry) != core::ptr::addr_of_mut!((*dtd).attr_decls) {
        if bstr_equal((*attlist_decl).name, (*elem).qname) {
            let mut i: size_t = 0;
            while i < (*attlist_decl).count {
                if (*(*attlist_decl).attributes.offset(i as isize)).valuetype == ATTR_DEF_TYPE_REQUIRED {
                    if domnode_get_attribute(
                        elem,
                        (*(*attlist_decl).attributes.offset(i as isize)).name.qname as *const WCHAR,
                        &mut attr,
                    ) != S_OK {
                        (*ctxt).code = (E_DOM_REQUIRED_ATTRIBUTE_MISSING) as i32;
                        return false;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        attlist_decl = ((*attlist_decl).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(attlist_decl, entry) as isize),
        ) as *mut attlist_decl;
    }

    true
}

unsafe extern "C" fn parse_dtd_build_content_model(
    c: *mut content_model_build_context,
    mut content: *mut element_content,
    name: *const WCHAR,
) {
    let mut oldstate: *mut xmlregex_state = core::ptr::null_mut();
    let mut oldend: *mut xmlregex_state = core::ptr::null_mut();
    let mut o: element_content_occurrence;

    match (*content).type_ {
        ELEMENT_CONTENT_PCDATA => {
            (*c).status = E_UNEXPECTED;
        }
        ELEMENT_CONTENT_ELEMENT => {
            oldstate = (*c).state;
            match (*content).occurrence {
                ELEMENT_CONTENT_ONCE => {
                    (*c).state = xmlregex_parser_new_transition((*c).ctxt, (*c).state, core::ptr::null_mut(), (*content).name, core::ptr::null_mut());
                }
                ELEMENT_CONTENT_OPT => {
                    (*c).state = xmlregex_parser_new_transition((*c).ctxt, (*c).state, core::ptr::null_mut(), (*content).name, core::ptr::null_mut());
                    xmlregex_parser_new_epsilon((*c).ctxt, oldstate, (*c).state);
                }
                ELEMENT_CONTENT_PLUS => {
                    (*c).state = xmlregex_parser_new_transition((*c).ctxt, (*c).state, core::ptr::null_mut(), (*content).name, core::ptr::null_mut());
                    xmlregex_parser_new_transition((*c).ctxt, (*c).state, (*c).state, (*content).name, core::ptr::null_mut());
                }
                ELEMENT_CONTENT_MULT => {
                    (*c).state = xmlregex_parser_new_epsilon((*c).ctxt, (*c).state, core::ptr::null_mut());
                    xmlregex_parser_new_transition((*c).ctxt, (*c).state, (*c).state, (*content).name, core::ptr::null_mut());
                }
                _ => {}
            }
        }
        // C spells libxml2's XML_ELEMENT_CONTENT_SEQ here (== ELEMENT_CONTENT_SEQ, 3).
        x if x == XML_ELEMENT_CONTENT_SEQ as element_content_type => {
            oldstate = (*c).state;
            o = (*content).occurrence;

            if o != ELEMENT_CONTENT_ONCE {
                (*c).state = xmlregex_parser_new_epsilon((*c).ctxt, oldstate, core::ptr::null_mut());
                oldstate = (*c).state;
            }

            loop {
                parse_dtd_build_content_model(c, (*content).left, name);
                content = (*content).right;
                if !((*content).type_ == ELEMENT_CONTENT_SEQ && (*content).occurrence == ELEMENT_CONTENT_ONCE) {
                    break;
                }
            }
            parse_dtd_build_content_model(c, content, name);

            oldend = (*c).state;
            (*c).state = xmlregex_parser_new_epsilon((*c).ctxt, oldend, core::ptr::null_mut());
            match o {
                ELEMENT_CONTENT_ONCE => {}
                ELEMENT_CONTENT_OPT => {
                    xmlregex_parser_new_epsilon((*c).ctxt, oldstate, (*c).state);
                }
                ELEMENT_CONTENT_MULT => {
                    xmlregex_parser_new_epsilon((*c).ctxt, oldstate, (*c).state);
                    xmlregex_parser_new_epsilon((*c).ctxt, oldend, oldstate);
                }
                ELEMENT_CONTENT_PLUS => {
                    xmlregex_parser_new_epsilon((*c).ctxt, oldend, oldstate);
                }
                _ => {}
            }
        }
        ELEMENT_CONTENT_OR => {
            o = (*content).occurrence;
            if o == ELEMENT_CONTENT_PLUS || o == ELEMENT_CONTENT_MULT {
                (*c).state = xmlregex_parser_new_epsilon((*c).ctxt, (*c).state, core::ptr::null_mut());
            }

            oldstate = (*c).state;
            oldend = xmlregex_parser_push_state((*c).ctxt);

            loop {
                (*c).state = oldstate;
                parse_dtd_build_content_model(c, (*content).left, name);
                xmlregex_parser_new_epsilon((*c).ctxt, (*c).state, oldend);
                content = (*content).right;
                if !((*content).type_ == ELEMENT_CONTENT_OR && (*content).occurrence == ELEMENT_CONTENT_ONCE) {
                    break;
                }
            }
            (*c).state = oldstate;
            parse_dtd_build_content_model(c, content, name);
            xmlregex_parser_new_epsilon((*c).ctxt, (*c).state, oldend);
            (*c).state = xmlregex_parser_new_epsilon((*c).ctxt, oldend, core::ptr::null_mut());
            match o {
                ELEMENT_CONTENT_ONCE => {}
                ELEMENT_CONTENT_OPT => {
                    xmlregex_parser_new_epsilon((*c).ctxt, oldstate, (*c).state);
                }
                ELEMENT_CONTENT_MULT => {
                    xmlregex_parser_new_epsilon((*c).ctxt, oldstate, (*c).state);
                    xmlregex_parser_new_epsilon((*c).ctxt, oldend, oldstate);
                }
                ELEMENT_CONTENT_PLUS => {
                    xmlregex_parser_new_epsilon((*c).ctxt, oldend, oldstate);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

unsafe extern "C" fn create_content_model_regex(decl: *mut element_decl) -> *mut xmlregex {
    let mut c: content_model_build_context = content_model_build_context {
        ctxt: core::ptr::null_mut::<xmlregex_parser_context>(),
        state: core::ptr::null_mut::<xmlregex_state>(),
        status: 0,
    };
    let mut ret: *mut xmlregex = core::ptr::null_mut::<xmlregex>();

    c.ctxt = xmlregex_new_fa();
    if c.ctxt.is_null() {
        return core::ptr::null_mut::<xmlregex>();
    }

    c.state = xmlregex_parser_get_init_state(c.ctxt);
    parse_dtd_build_content_model(&raw mut c, (*decl).content, (*decl).name as *const WCHAR);
    xmlregex_parser_set_final_state(c.ctxt, c.state);
    ret = xmlregex_parser_compile(c.ctxt);

    c.state = core::ptr::null_mut::<xmlregex_state>();
    xmlregex_free_parser_context(c.ctxt);

    ret
}
unsafe extern "C" fn parser_dtd_is_textual_node(node: *const domnode) -> bool {
    match (*node).type_ {
        NODE_PROCESSING_INSTRUCTION |
        NODE_ENTITY_REFERENCE |
        NODE_CDATA_SECTION |
        NODE_COMMENT |
        NODE_TEXT => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

unsafe extern "C" fn parser_dtd_validate_element_complex(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    decl: *mut element_decl,
    elem: *mut domnode,
) -> bool {
    let mut exec: *mut xmlregex_exec_context = core::ptr::null_mut();
    let mut child: *mut domnode;
    let has_children: bool;

    if (*decl).regex.is_null() {
        (*decl).regex = create_content_model_regex(decl);
    }

    if (*decl).regex.is_null() {
        WARN!("Failed to create regex representation of content model.\n");
        (*ctxt).code = E_FAIL;
        return false;
    }

    if xmlregex_is_determinist((*decl).regex) == 0 {
        return false;
    }

    exec = xmlregex_new_exec_context((*decl).regex, None, core::ptr::null_mut());
    if exec.is_null() {
        return false;
    }

    child = domnode_get_first_child(elem);
    has_children = !child.is_null();
    while !child.is_null() {
        if parser_dtd_is_textual_node(child) {
            (*ctxt).code = (E_DOM_ILLEGAL_TEXT) as i32;
            break;
        } else if (*child).type_ == NODE_ELEMENT {
            xmlregex_exec_push_string(exec, (*child).qname, core::ptr::null_mut());
        }

        child = domnode_get_next_sibling(child);
    }

    if (*ctxt).code == S_OK
        && (xmlregex_exec_push_string(exec, core::ptr::null(), core::ptr::null_mut()) != 1)
    {
        (*ctxt).code = if has_children {
            (E_DOM_INVALID_CONTENT) as i32
        } else {
            (E_DOM_EMPTY_NOT_ALLOWED) as i32
        };
    }

    xmlregex_free_exec_context(exec);

    (*ctxt).code == S_OK
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_validate_element_content(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    decl: *mut element_decl,
    elem: *mut domnode,
) -> bool {
    let mut child: *mut domnode = core::ptr::null_mut();

    if (*decl).type_ == ELEMENT_TYPE_EMPTY {
        child = domnode_get_first_child(elem);
        if !child.is_null() {
            match (*child).type_ {
                NODE_PROCESSING_INSTRUCTION
                | NODE_ENTITY_REFERENCE
                | NODE_CDATA_SECTION
                | NODE_COMMENT
                | NODE_TEXT => {
                    (*ctxt).code = (E_DOM_ILLEGAL_TEXT) as i32;
                }
                _ => {
                    (*ctxt).code = (E_DOM_INVALID_CONTENT) as i32;
                }
            }

            return false;
        }
    } else if (*decl).type_ == ELEMENT_TYPE_MIXED {
        return parser_dtd_validate_element_mixed_content(ctxt, dtd, decl, elem);
    } else if (*decl).type_ == ELEMENT_TYPE_ELEMENT {
        return parser_dtd_validate_element_complex(ctxt, dtd, decl, elem);
    }

    true
}

unsafe extern "C" fn parser_dtd_collect_attribute_id(
    mut ctxt: *mut validation_context,
    mut dtd: *mut dtd,
    mut decl: *mut attlist_attr,
    mut attr: *mut domnode,
) {
    let mut value: BSTR = core::ptr::null_mut();
    if (*decl).type_ != ATTR_TYPE_ID {
        return;
    }
    if node_get_text(attr, &mut value) == S_OK {
        parser_dtd_validate_add_id(ctxt, value);
        SysFreeString(value);
    }
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_collect_ids(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    subtree: *mut domnode,
) {
    let mut root: *mut domnode;
    let mut node: *mut domnode;
    let mut child: *mut domnode;
    let mut attr: *mut domnode;
    let mut decl: *mut attlist_attr;

    root = domnode_get_root_element((*subtree).owner);
    node = root;
    loop {
        if (*node).type_ as ::core::ffi::c_uint
            == NODE_ELEMENT as ::core::ffi::c_uint
            && node != subtree
        {
            attr = domnode_get_first_attribute(node);

            while !attr.is_null() {
                decl = parser_dtd_get_attr_decl(dtd, attr);
                if !decl.is_null() {
                    parser_dtd_collect_attribute_id(ctxt, dtd, decl, attr);
                }
                attr = domnode_get_next_attribute_sibling(attr);
            }

            child = domnode_get_first_child(node);
            if !child.is_null() {
                node = child;
                continue;
            }
        }

        loop {
            if node == root {
                return;
            }
            if !domnode_get_next_sibling(node).is_null() {
                break;
            }
            node = (*node).parent;
        }

        node = domnode_get_next_sibling(node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_addref(dtd: *mut dtd) -> *mut dtd {
    if !dtd.is_null() {
        (*dtd).refcount = (*dtd).refcount.wrapping_add(1);
    }
    return dtd;
}
#[no_mangle]
pub unsafe extern "C" fn parser_dtd_release(dtd: *mut dtd) {
    let mut element: *mut element_decl;
    let mut element_next: *mut element_decl;
    let mut entity: *mut entity_decl;
    let mut entity_next: *mut entity_decl;
    let mut attr: *mut attlist_decl;
    let mut attr_next: *mut attlist_decl;

    if dtd.is_null() || {
        (*dtd).refcount = (*dtd).refcount.wrapping_sub(1);
        (*dtd).refcount != 0
    } {
        return;
    }

    entity = ((*dtd).entities.next as *mut u8)
        .offset(-(core::mem::offset_of!(entity_decl, entry) as isize)) as *mut entity_decl;
    entity_next = ((*entity).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(entity_decl, entry) as isize)) as *mut entity_decl;
    while core::ptr::addr_of_mut!((*entity).entry) != core::ptr::addr_of_mut!((*dtd).entities) {
        list_remove(core::ptr::addr_of_mut!((*entity).entry));
        saxreader_free_entity(entity);
        entity = entity_next;
        entity_next = ((*entity).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(entity_decl, entry) as isize)) as *mut entity_decl;
    }

    attr = ((*dtd).attr_decls.next as *mut u8)
        .offset(-(core::mem::offset_of!(attlist_decl, entry) as isize)) as *mut attlist_decl;
    attr_next = ((*attr).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(attlist_decl, entry) as isize)) as *mut attlist_decl;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*dtd).attr_decls) {
        list_remove(core::ptr::addr_of_mut!((*attr).entry));
        saxreader_free_attlist(attr);
        attr = attr_next;
        attr_next = ((*attr).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(attlist_decl, entry) as isize)) as *mut attlist_decl;
    }

    element = ((*dtd).elements.next as *mut u8)
        .offset(-(core::mem::offset_of!(element_decl, entry) as isize)) as *mut element_decl;
    element_next = ((*element).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(element_decl, entry) as isize)) as *mut element_decl;
    while core::ptr::addr_of_mut!((*element).entry) != core::ptr::addr_of_mut!((*dtd).elements) {
        list_remove(core::ptr::addr_of_mut!((*element).entry));
        saxreader_free_element_decl(element);
        element = element_next;
        element_next = ((*element).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(element_decl, entry) as isize)) as *mut element_decl;
    }

    free((dtd).cast());
}

unsafe extern "C" fn saxreader_alloc_string(
    locator: *mut saxlocator,
    str: *const WCHAR,
) -> BSTR {
    let mut ret: BSTR;

    if str.is_null() {
        return core::ptr::null_mut();
    }

    ret = SysAllocString(str);
    if ret.is_null() {
        saxreader_set_error(locator, E_OUTOFMEMORY);
    }

    ret
}

unsafe extern "C" fn saxreader_alloc_stringlen(
    locator: *mut saxlocator,
    str: *const WCHAR,
    len: UINT,
) -> BSTR {
    let mut ret: BSTR;

    ret = SysAllocStringLen(str as *const OLECHAR, len);
    if ret.is_null() {
        saxreader_set_error(locator, E_OUTOFMEMORY);
    }

    return ret;
}
unsafe extern "C" fn saxreader_ensure_dtd_typenames(locator: *mut saxlocator) {
    if !(*locator).strings.typenames[(ATTR_TYPE_CDATA) as usize].is_null() {
        return;
    }

    (*locator).strings.typenames[(ATTR_TYPE_CDATA) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_D3C3D793ACFA.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_ID) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_578E89C9480F.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_IDREF) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_94D0BB929DB3.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_IDREFS) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_5FCBEDD9E5AA.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_ENTITY) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_252DEF02229B.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_ENTITIES) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_2B77F75131E8.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_NMTOKEN) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_881144EBE177.as_ptr());
    (*locator).strings.typenames[(ATTR_TYPE_NMTOKENS) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_84064C43B6B9.as_ptr());

    (*locator).strings.valuenames[(ATTR_DEF_TYPE_REQUIRED) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_9A4FB88A8638.as_ptr());
    (*locator).strings.valuenames[(ATTR_DEF_TYPE_IMPLIED) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_EF35E773779F.as_ptr());
    (*locator).strings.valuenames[(ATTR_DEF_TYPE_FIXED) as usize] = saxreader_alloc_string(locator, RUSTCONV_WSTR_531ACAE5B0E4.as_ptr());
}
unsafe extern "C" fn is_namespaces_enabled(reader: *const saxreader) -> bool {
    return ((*reader).version as u32) < MSXML4 as u32
        || ((*reader).features as u32) & (Namespaces as u32) != 0;
}

unsafe extern "C" fn saxreader_free_element(element: *mut element) {
    let mut i: i32 = 0;

    saxreader_free_name(&raw mut (*element).name);

    while (i as usize) < (*element).ns.count {
        SysFreeString((*(*element).ns.entries.offset(i as isize)).prefix);
        SysFreeString((*(*element).ns.entries.offset(i as isize)).uri);
        i += 1;
    }

    free((*element).ns.entries as *mut core::ffi::c_void);
    free(element as *mut core::ffi::c_void);
}

unsafe extern "system" fn ivbsaxattributes_QueryInterface(
    iface: *mut IVBSAXAttributes,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return IVBSAXLocator_QueryInterface(&raw mut (*locator).IVBSAXLocator_iface, riid, obj);
}

unsafe extern "system" fn ivbsaxattributes_AddRef(iface: *mut IVBSAXAttributes) -> ULONG {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return IVBSAXLocator_AddRef(core::ptr::addr_of_mut!((*locator).IVBSAXLocator_iface));
}

unsafe extern "system" fn ivbsaxattributes_Release(iface: *mut IVBSAXAttributes) -> ULONG {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return IVBSAXLocator_Release(core::ptr::addr_of_mut!((*locator).IVBSAXLocator_iface));
}
unsafe extern "system" fn ivbsaxattributes_GetTypeInfoCount(
    iface: *mut IVBSAXAttributes,
    count: *mut UINT,
) -> HRESULT {
    *count = 1;

    return S_OK;
}

unsafe extern "system" fn ivbsaxattributes_GetTypeInfo(
    iface: *mut IVBSAXAttributes,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    get_typeinfo(IVBSAXAttributes_tid, ppTInfo)
}

unsafe extern "system" fn ivbsaxattributes_GetIDsOfNames(
    iface: *mut IVBSAXAttributes,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IVBSAXAttributes_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }

    hr
}

unsafe extern "system" fn ivbsaxattributes_Invoke(iface: *mut IVBSAXAttributes, dispIdMember: DISPID, riid: *const IID, lcid: LCID, flags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, ei: *mut EXCEPINFO, arg_err: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IVBSAXAttributes_tid, &mut typeinfo);
    if SUCCEEDED!(hr) != 0 {
        hr = ITypeInfo_Invoke(typeinfo, (iface).cast(), dispIdMember, flags, pDispParams, pVarResult, ei, arg_err);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn ivbsaxattributes_get_length(iface: *mut IVBSAXAttributes, length: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);

    *length = (*locator).attributes.count as i32;

    S_OK
}

unsafe extern "C" fn saxlocator_get_attribute(
    locator: *const saxlocator,
    index: i32,
) -> *const attribute {
    if index as size_t >= (*locator).attributes.count || index < 0 {
        return core::ptr::null();
    }
    if !(*locator).attributes.map.is_null() {
        return (*locator)
            .attributes
            .entries
            .offset(*(*locator).attributes.map.offset(index as isize) as isize)
            as *const attribute;
    }
    return (*locator).attributes.entries.offset(index as isize) as *const attribute;
}

unsafe extern "C" fn saxlocator_get_attribute_by_name(
    locator: *const saxlocator,
    uri: *const WCHAR,
    uri_length: ::core::ffi::c_int,
    local: *const WCHAR,
    local_length: ::core::ffi::c_int,
    index: *mut ::core::ffi::c_int,
) -> *const attribute {
    let mut attr: *const attribute = ::core::ptr::null::<attribute>();
    let mut i: ::core::ffi::c_int = 0;
    while (i as size_t) < (*locator).attributes.count {
        attr = saxlocator_get_attribute(locator, i);
        if !(uri_length as UINT != SysStringLen((*attr).uri)
            || local_length as UINT != SysStringLen((*attr).local))
        {
            if !(uri_length != 0
                && memcmp(
                    uri as *const ::core::ffi::c_void,
                    (*attr).uri as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<WCHAR>() as size_t).wrapping_mul(uri_length as size_t),
                ) != 0)
            {
                if !(local_length != 0
                    && memcmp(
                        local as *const ::core::ffi::c_void,
                        (*attr).local as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<WCHAR>() as size_t)
                            .wrapping_mul(local_length as size_t),
                    ) != 0)
                {
                    *index = i;
                    return attr;
                }
            }
        }
        i += 1;
    }
    return ::core::ptr::null::<attribute>();
}

unsafe extern "C" fn saxlocator_get_attribute_by_qname(
    locator: *const saxlocator,
    name: *const WCHAR,
    length: core::ffi::c_int,
    index: *mut core::ffi::c_int,
) -> *const attribute {
    let mut attr: *const attribute;
    let mut i: core::ffi::c_int = 0;
    while (i as size_t) < (*locator).attributes.count {
        attr = saxlocator_get_attribute(locator, i);

        if length as UINT != SysStringLen((*attr).qname) {
            i += 1;
            continue;
        }
        if memcmp(
            name as *const core::ffi::c_void,
            (*attr).qname as *const core::ffi::c_void,
            (core::mem::size_of::<WCHAR>() as size_t).wrapping_mul(length as size_t),
        ) != 0
        {
            i += 1;
            continue;
        }

        *index = i;
        return attr;
    }

    core::ptr::null::<attribute>()
}

unsafe extern "system" fn ivbsaxattributes_getURI(iface: *mut IVBSAXAttributes, index: i32, uri: *mut BSTR) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute;

    if uri.is_null() {
        return E_POINTER;
    }

    *uri = core::ptr::null_mut();

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return return_bstrn((*attr).uri, (SysStringLen((*attr).uri)) as i32, uri);
}

unsafe extern "system" fn ivbsaxattributes_getLocalName(iface: *mut IVBSAXAttributes, index: i32, name: *mut BSTR) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute;

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut();

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return return_bstrn((*attr).local as *const u16, SysStringLen((*attr).local) as i32, name);
}
unsafe extern "system" fn ivbsaxattributes_getQName(
    iface: *mut IVBSAXAttributes,
    index: i32,
    name: *mut BSTR,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute;

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut();

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return return_bstrn((*attr).qname, (SysStringLen((*attr).qname)) as i32, name);
}
unsafe extern "system" fn ivbsaxattributes_getIndexFromName(
    mut iface: *mut IVBSAXAttributes,
    mut uri: BSTR,
    mut name: BSTR,
    mut index: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute = ::core::ptr::null::<attribute>();

    attr = saxlocator_get_attribute_by_name(
        locator,
        uri as *const WCHAR,
        SysStringLen(uri) as ::core::ffi::c_int,
        name as *const WCHAR,
        SysStringLen(name) as ::core::ffi::c_int,
        index,
    );

    return if !attr.is_null() { S_OK } else { E_INVALIDARG };
}
unsafe extern "system" fn ivbsaxattributes_getIndexFromQName(iface: *mut IVBSAXAttributes, name: BSTR, index: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute;

    if name.is_null() || index.is_null() {
        return E_POINTER;
    }

    attr = saxlocator_get_attribute_by_qname(locator, name as *const WCHAR, SysStringLen(name) as i32, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return S_OK;
}

unsafe extern "system" fn ivbsaxattributes_getType(
    iface: *mut IVBSAXAttributes,
    index: i32,
    type_: *mut BSTR,
) -> HRESULT {
    WINE_FIXME!("%p, %d, %p stub\n", iface, index, type_);
    if type_.is_null() {
        return E_POINTER;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ivbsaxattributes_getTypeFromName(iface: *mut IVBSAXAttributes, uri: BSTR, name: BSTR, type_: *mut BSTR) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub\n", iface, debugstr_w(uri as *const WCHAR), debugstr_w(name as *const WCHAR), type_);

    if type_.is_null() {
        return E_POINTER;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ivbsaxattributes_getTypeFromQName(iface: *mut IVBSAXAttributes, name: BSTR, type_: *mut BSTR) -> HRESULT {
    WINE_FIXME!("%p, %s, %p stub\n", iface, debugstr_w(name as *const WCHAR), type_);
    if type_.is_null() {
        return E_POINTER;
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn ivbsaxattributes_getValue(iface: *mut IVBSAXAttributes, index: i32, value: *mut BSTR) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute;

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return return_bstrn((*attr).value as *const u16, SysStringLen((*attr).value) as i32, value);
}

unsafe extern "system" fn ivbsaxattributes_getValueFromName(
    iface: *mut IVBSAXAttributes,
    uri: BSTR,
    name: BSTR,
    value: *mut BSTR,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute = core::ptr::null::<attribute>();
    let mut index: i32 = 0;

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();

    attr = saxlocator_get_attribute_by_name(
        locator,
        uri as *const WCHAR,
        SysStringLen(uri) as i32,
        name as *const WCHAR,
        SysStringLen(name) as i32,
        &mut index,
    );
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return_bstrn((*attr).value as *const WCHAR, SysStringLen((*attr).value) as i32, value)
}

unsafe extern "system" fn ivbsaxattributes_getValueFromQName(iface: *mut IVBSAXAttributes, name: BSTR, value: *mut BSTR) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut attr: *const attribute;
    let mut index: i32 = core::mem::zeroed();

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();

    attr = saxlocator_get_attribute_by_qname(locator, name as *const WCHAR, SysStringLen(name) as i32, &mut index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    return_bstrn((*attr).value as *const WCHAR, SysStringLen((*attr).value) as i32, value)
}
unsafe extern "system" fn isaxattributes_QueryInterface(iface: *mut ISAXAttributes, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    return ISAXLocator_QueryInterface(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface), riid, obj);
}

unsafe extern "system" fn isaxattributes_AddRef(iface: *mut ISAXAttributes) -> ULONG {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    return ISAXLocator_AddRef(&raw mut (*locator).ISAXLocator_iface);
}

unsafe extern "system" fn isaxattributes_Release(iface: *mut ISAXAttributes) -> ULONG {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    return ISAXLocator_Release(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
}

unsafe extern "system" fn isaxattributes_getLength(iface: *mut ISAXAttributes, length: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);

    *length = (*locator).attributes.count as i32;

    S_OK
}

unsafe extern "C" fn saxlocator_return_string(
    mut str: BSTR,
    mut p: *mut *const WCHAR,
    mut length: *mut i32,
) -> HRESULT {
    if p.is_null() || length.is_null() {
        return E_POINTER;
    }

    *length = SysStringLen(str) as i32;
    *p = str as *const WCHAR;

    return S_OK;
}

unsafe extern "system" fn isaxattributes_getURI(iface: *mut ISAXAttributes, index: i32, url: *mut *const WCHAR, length: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute = core::ptr::null();

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }
    return saxlocator_return_string((*attr).uri, url, length);
}

unsafe extern "system" fn isaxattributes_getLocalName(iface: *mut ISAXAttributes, index: i32, name: *mut *const WCHAR, length: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute;

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }
    return saxlocator_return_string((*attr).local, name, length);
}

unsafe extern "system" fn isaxattributes_getQName(iface: *mut ISAXAttributes, index: i32, name: *mut *const WCHAR, length: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute;

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() { return E_INVALIDARG; }
    return saxlocator_return_string((*attr).qname, name, length);
}

unsafe extern "system" fn isaxattributes_getName(
    iface: *mut ISAXAttributes,
    index: core::ffi::c_int,
    uri: *mut *const WCHAR,
    uri_length: *mut core::ffi::c_int,
    local: *mut *const WCHAR,
    local_length: *mut core::ffi::c_int,
    qname: *mut *const WCHAR,
    qname_length: *mut core::ffi::c_int,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let attr: *const attribute;

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }
    if uri.is_null() || uri_length.is_null() || local.is_null() || local_length.is_null() || qname.is_null() || qname_length.is_null() {
        return E_POINTER;
    }

    saxlocator_return_string((*attr).uri, uri, uri_length);
    saxlocator_return_string((*attr).local, local, local_length);
    saxlocator_return_string((*attr).qname, qname, qname_length);

    return S_OK;
}
unsafe extern "system" fn isaxattributes_getIndexFromName(
    iface: *mut ISAXAttributes,
    uri: *const WCHAR,
    uri_length: i32,
    local: *const WCHAR,
    local_length: i32,
    index: *mut i32,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute;

    if uri.is_null() || local.is_null() || index.is_null() {
        return E_POINTER;
    }

    attr = saxlocator_get_attribute_by_name(locator, uri, uri_length, local, local_length, index);

    if !attr.is_null() { S_OK } else { E_INVALIDARG }
}

unsafe extern "system" fn isaxattributes_getIndexFromQName(iface: *mut ISAXAttributes, name: *const WCHAR, length: i32, index: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let attr: *const attribute;

    if name.is_null() || index.is_null() { return E_POINTER; }
    if length == 0 { return E_INVALIDARG; }

    attr = saxlocator_get_attribute_by_qname(locator, name, length, index);

    return if !attr.is_null() { S_OK } else { E_INVALIDARG };
}
unsafe extern "system" fn isaxattributes_getType(
    iface: *mut ISAXAttributes,
    index: i32,
    r#type: *mut *const WCHAR,
    length: *mut i32,
) -> HRESULT {
    FIXME!("%p, %d, %p, %p stub\n", iface, index, r#type, length);
    E_NOTIMPL
}
unsafe extern "system" fn isaxattributes_getTypeFromName(
    iface: *mut ISAXAttributes,
    uri: *const WCHAR,
    uri_length: i32,
    name: *const WCHAR,
    name_length: i32,
    r#type: *mut *const WCHAR,
    type_length: *mut i32,
) -> HRESULT {
    FIXME!("%p, %s, %d, %s, %d, %p, %p stub\n", iface, debugstr_w(uri), uri_length, debugstr_w(name), name_length, r#type, type_length);
    E_NOTIMPL
}
unsafe extern "system" fn isaxattributes_getTypeFromQName(
    iface: *mut ISAXAttributes,
    name: *const WCHAR,
    name_length: i32,
    r#type: *mut *const WCHAR,
    type_length: *mut i32,
) -> HRESULT {
    FIXME!("%p, %s, %d, %p, %p stub\n", iface, debugstr_w(name), name_length, r#type, type_length);
    E_NOTIMPL
}

unsafe extern "system" fn isaxattributes_getValue(iface: *mut ISAXAttributes, index: i32, value: *mut *const WCHAR, length: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute;

    attr = saxlocator_get_attribute(locator, index);
    if attr.is_null() { return E_INVALIDARG; }
    return saxlocator_return_string((*attr).value, value, length);
}

unsafe extern "system" fn isaxattributes_getValueFromName(
    iface: *mut ISAXAttributes,
    uri: *const WCHAR,
    uri_length: core::ffi::c_int,
    name: *const WCHAR,
    name_length: core::ffi::c_int,
    value: *mut *const WCHAR,
    length: *mut core::ffi::c_int,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute;
    let mut index: core::ffi::c_int = core::mem::zeroed();

    if uri.is_null() || name.is_null() {
        return E_POINTER;
    }

    attr = saxlocator_get_attribute_by_name(locator, uri, uri_length, name, name_length, &mut index);
    if !attr.is_null() {
        return saxlocator_return_string((*attr).value, value, length);
    }

    return E_INVALIDARG;
}
unsafe extern "system" fn isaxattributes_getValueFromQName(
    iface: *mut ISAXAttributes,
    name: *const WCHAR,
    name_length: i32,
    value: *mut *const WCHAR,
    length: *mut i32,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut attr: *const attribute;
    let mut index: i32 = 0;

    if name.is_null() {
        return E_POINTER;
    }

    attr = saxlocator_get_attribute_by_qname(locator, name, name_length, &mut index);
    if !attr.is_null() {
        return saxlocator_return_string((*attr).value, value, length);
    }

    return E_INVALIDARG;
}

unsafe extern "C" fn saxreader_free_bstr(str: *mut BSTR) {
    if !str.is_null() {
        SysFreeString(*str);
        *str = core::ptr::null_mut();
    }
}

unsafe extern "C" fn saxreader_clear_attributes(locator: *mut saxlocator) {
    let mut i: size_t = 0 as size_t;
    while i < (*locator).attributes.count {
        let attr: *mut attribute = (*locator).attributes.entries.offset(i as isize) as *mut attribute;

        saxreader_free_bstr(core::ptr::addr_of_mut!((*attr).local));
        saxreader_free_bstr(core::ptr::addr_of_mut!((*attr).value));
        saxreader_free_bstr(core::ptr::addr_of_mut!((*attr).qname));
        saxreader_free_bstr(core::ptr::addr_of_mut!((*attr).prefix));
        i = i.wrapping_add(1);
    }

    free((*locator).attributes.map as *mut ::core::ffi::c_void);
    (*locator).attributes.map = core::ptr::null_mut::<size_t>();
    (*locator).attributes.count = 0 as size_t;
}
unsafe extern "system" fn ivbsaxlocator_QueryInterface(
    iface: *mut IVBSAXLocator,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXLocator(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IVBSAXLocator)
    {
        *obj = iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVBSAXAttributes) {
        *obj = &raw mut (*locator).IVBSAXAttributes_iface as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IVBSAXLocator_AddRef(iface);

    S_OK
}

unsafe extern "system" fn ivbsaxlocator_AddRef(iface: *mut IVBSAXLocator) -> ULONG {
    let locator: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_AddRef(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
}
unsafe extern "system" fn ivbsaxlocator_Release(iface: *mut IVBSAXLocator) -> ULONG {
    let locator: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_Release(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
}
unsafe extern "system" fn ivbsaxlocator_GetTypeInfoCount(iface: *mut IVBSAXLocator, count: *mut UINT) -> HRESULT {
    *count = 1;

    return S_OK;
}

unsafe extern "system" fn ivbsaxlocator_GetTypeInfo(iface: *mut IVBSAXLocator, index: UINT, lcid: LCID, ti: *mut *mut ITypeInfo) -> HRESULT {
    let _ = (iface, index, lcid);
    return get_typeinfo(IVBSAXLocator_tid, ti);
}
unsafe extern "system" fn ivbsaxlocator_GetIDsOfNames(
    iface: *mut IVBSAXLocator,
    riid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IVBSAXLocator_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid);
        ITypeInfo_Release(typeinfo);
    }

    hr
}

unsafe extern "system" fn ivbsaxlocator_Invoke(iface: *mut IVBSAXLocator, dispid: DISPID, riid: REFIID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, result: *mut VARIANT, ei: *mut EXCEPINFO, argerr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IVBSAXLocator_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, dispid as MEMBERID, flags, params, result, ei, argerr);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}
unsafe extern "system" fn ivbsaxlocator_get_columnNumber(
    iface: *mut IVBSAXLocator,
    column: *mut i32,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_getColumnNumber(&raw mut (*locator).ISAXLocator_iface, column);
}
unsafe extern "system" fn ivbsaxlocator_get_lineNumber(
    iface: *mut IVBSAXLocator,
    line: *mut i32,
) -> HRESULT {
    let locator: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_getLineNumber(&raw mut (*locator).ISAXLocator_iface, line);
}

unsafe extern "system" fn ivbsaxlocator_get_publicId(iface: *mut IVBSAXLocator, ret: *mut BSTR) -> HRESULT {
    if ret.is_null() {
        return E_POINTER;
    }

    *ret = core::ptr::null_mut();

    return S_OK;
}

unsafe extern "system" fn ivbsaxlocator_get_systemId(iface: *mut IVBSAXLocator, ret: *mut BSTR) -> HRESULT {
    if ret.is_null() {
        return E_POINTER;
    }

    *ret = core::ptr::null_mut();

    return S_OK;
}

unsafe extern "system" fn isaxlocator_QueryInterface(iface: *mut ISAXLocator, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXLocator(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false ||
            IsEqualGUID!(riid, &raw const IID_ISAXLocator) != false
    {
        *obj = iface as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(riid, &raw const IID_ISAXAttributes) != false
    {
        *obj = &raw mut (*locator).ISAXAttributes_iface as *mut core::ffi::c_void;
    }
    else
    {
        WARN!("interface %s not implemented\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    ISAXLocator_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn isaxlocator_AddRef(iface: *mut ISAXLocator) -> ULONG {
    let locator: *mut saxlocator = impl_from_ISAXLocator(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*locator).refcount)) as ULONG;
    return refcount;
}

unsafe extern "C" fn saxreader_clear_strings(locator: *mut saxlocator) {
    let mut i: ::core::ffi::c_int = 0;
    loop {
        if !((i as ::core::ffi::c_ulonglong)
            < (ARRAYSIZE!((*locator).strings.typenames) as ::core::ffi::c_ulonglong))
        {
            break;
        }
        SysFreeString((*locator).strings.typenames[i as usize]);
        i += 1;
    }
    let mut i_0: ::core::ffi::c_int = 0;
    loop {
        if !((i_0 as ::core::ffi::c_ulonglong)
            < (ARRAYSIZE!((*locator).strings.valuenames) as ::core::ffi::c_ulonglong))
        {
            break;
        }
        SysFreeString((*locator).strings.valuenames[i_0 as usize]);
        i_0 += 1;
    }

    SysFreeString((*locator).strings.xmlns_uri);
    SysFreeString((*locator).strings.xml_uri);
    SysFreeString((*locator).strings.null_uri);
}

unsafe extern "system" fn isaxlocator_Release(iface: *mut ISAXLocator) -> ULONG {
    let locator: *mut saxlocator = impl_from_ISAXLocator(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*locator).refcount as *mut LONG) as ULONG;

    if refcount == 0 {
        let mut element: *mut element;
        let mut element2: *mut element;

        saxreader_clear_attributes(locator);
        free(((*locator).attributes.entries).cast());

        saxreader_clear_strings(locator);
        if !(*locator).dtd.is_null() {
            parser_dtd_release((*locator).dtd);
        }
        (*locator).dtd = core::ptr::null_mut();

        /* element stack */
        element = ((*locator).elements.next as *mut u8)
            .offset(-(core::mem::offset_of!(element, entry) as isize)) as *mut element;
        element2 = ((*element).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(element, entry) as isize)) as *mut element;
        while &raw mut (*element).entry != &raw mut (*locator).elements {
            list_remove(&raw mut (*element).entry);
            saxreader_free_element(element);
            element = element2;
            element2 = ((*element).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(element, entry) as isize)) as *mut element;
        }

        encoded_buffer_cleanup(&raw mut (*locator).buffer.utf16);
        encoded_buffer_cleanup(&raw mut (*locator).buffer.raw);

        if !(*locator).stream.is_null() {
            ISequentialStream_Release((*locator).stream);
        }
        ISAXXMLReader_Release(&raw mut (*(*locator).saxreader).ISAXXMLReader_iface);
        free((locator).cast());
    }

    refcount
}

unsafe extern "system" fn isaxlocator_getColumnNumber(iface: *mut ISAXLocator, column: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXLocator(iface);

    *column = (*locator).column;
    return S_OK;
}

unsafe extern "system" fn isaxlocator_getLineNumber(iface: *mut ISAXLocator, line: *mut i32) -> HRESULT {
    let locator: *mut saxlocator = impl_from_ISAXLocator(iface);

    *line = (*locator).line;
    return S_OK;
}
unsafe extern "system" fn isaxlocator_getPublicId(iface: *mut ISAXLocator, value: *mut *const WCHAR) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, value);
    *value = core::ptr::null();
    S_OK
}

unsafe extern "system" fn isaxlocator_getSystemId(iface: *mut ISAXLocator, value: *mut *const WCHAR) -> HRESULT {
    *value = core::ptr::null();
    return S_OK;
}

unsafe extern "C" fn saxlocator_create(
    reader: *mut saxreader,
    stream: *mut ISequentialStream,
    vbInterface: bool,
    obj: *mut *mut saxlocator,
) -> HRESULT {
    let mut locator: *mut saxlocator = core::ptr::null_mut();
    let mut hr: HRESULT;

    *obj = core::ptr::null_mut();

    locator = calloc(1, (core::mem::size_of::<saxlocator>()) as _) as *mut saxlocator;
    if locator.is_null() {
        return E_OUTOFMEMORY;
    }

    (*locator).IVBSAXLocator_iface.lpVtbl = &raw const VBSAXLocatorVtbl as *const _;
    (*locator).ISAXLocator_iface.lpVtbl = &raw const SAXLocatorVtbl as *const _;
    (*locator).IVBSAXAttributes_iface.lpVtbl = &raw const ivbsaxattributes_vtbl as *const _;
    (*locator).ISAXAttributes_iface.lpVtbl = &raw const isaxattributes_vtbl as *const _;
    (*locator).refcount = 1;
    (*locator).vbInterface = vbInterface;

    (*locator).saxreader = reader;
    ISAXXMLReader_AddRef(&raw mut (*reader).ISAXXMLReader_iface);

    (*locator).stream = stream;
    ISequentialStream_AddRef((*locator).stream);

    (*locator).line = if (*reader).version < MSXML4 { 0 } else { 1 };
    (*locator).column = 0;
    (*locator).buffer.position.line = 1;
    (*locator).buffer.position.column = 1;
    (*locator).buffer.chunk_size = 4096;
    list_init(&raw mut (*locator).buffer.entities);

    (*locator).ret = S_OK;

    (*locator).strings.xml_uri = saxreader_alloc_string(locator, RUSTCONV_WSTR_45073E4BBC8E.as_ptr());
    (*locator).strings.null_uri = saxreader_alloc_stringlen(locator, core::ptr::null(), 0);
    if (*(*locator).saxreader).version >= MSXML6 {
        (*locator).strings.xmlns_uri = saxreader_alloc_string(locator, RUSTCONV_WSTR_7759365BDB6C.as_ptr());
    } else {
        (*locator).strings.xmlns_uri = saxreader_alloc_stringlen(locator, core::ptr::null(), 0);
    }

    list_init(&raw mut (*locator).elements);

    if (*locator).status < 0 {
        hr = (*locator).status;
        ISAXLocator_Release(&raw mut (*locator).ISAXLocator_iface);
        return hr;
    }

    *obj = locator;

    return S_OK;
}

unsafe extern "C" fn saxreader_array_reserve(locator: *mut saxlocator, elements: *mut *mut core::ffi::c_void, capacity: *mut size_t, count: size_t, size: size_t) -> bool {
    let mut ret: bool;

    ret = array_reserve(elements, capacity, count, size);
    if !ret {
        saxreader_set_error(locator, E_OUTOFMEMORY);
    }

    return ret;
}

unsafe extern "C" fn saxreader_reserve_buffer(locator: *mut saxlocator, buffer: *mut encoded_buffer, size: size_t) -> bool {
    return saxreader_array_reserve(
        locator,
        &raw mut (*buffer).data as *mut *mut ::core::ffi::c_void,
        &raw mut (*buffer).allocated,
        (*buffer).written.wrapping_add(size),
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
    );
}

unsafe extern "C" fn saxreader_string_to_bstr(locator: *mut saxlocator, buffer: *mut string_buffer) -> BSTR {
    let str: BSTR = saxreader_alloc_stringlen(locator, (*buffer).data, (*buffer).count as UINT);
    free((*buffer).data as *mut core::ffi::c_void);
    memset(buffer as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<string_buffer>());
    return str;
}

unsafe extern "C" fn saxreader_limit_xml_size(locator: *mut saxlocator, read: ULONG) -> bool {
    if !(*locator).saxreader.is_null()
        && (*(*locator).saxreader).max_xml_size > 0
    {
        (*locator).buffer.raw_size = (*locator).buffer.raw_size.wrapping_add(read as size_t);
        if (*locator).buffer.raw_size
            > ((*(*locator).saxreader).max_xml_size * 1024) as size_t
        {
            saxreader_set_error(locator, E_FAIL);
            (*locator).eos = true;
            return false;
        }
    }

    return true;
}

unsafe extern "C" fn saxreader_stream_read(
    locator: *mut saxlocator,
    buffer: *mut core::ffi::c_void,
    size: ULONG,
    read: *mut ULONG,
) -> bool {
    let mut hr: HRESULT;

    if (*locator).eos {
        return false;
    }

    hr = ISequentialStream_Read((*locator).stream, buffer, size, read);
    if hr < 0 {
        saxreader_set_error(locator, hr);
        (*locator).eos = true;
        return false;
    }

    if !saxreader_limit_xml_size(locator, *read) {
        return false;
    }

    (*locator).eos = *read == 0;
    true
}

unsafe extern "C" fn saxreader_convert_input(locator: *mut saxlocator, switch_encoding: bool) {
    let utf16: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let raw: *mut encoded_buffer = &raw mut (*locator).buffer.raw;
    let mut read: ULONG = 0;
    let mut size: ULONG;

    /* First conversion attempt with a new codepage. */

    if switch_encoding {
        size = (*raw).cur as ULONG;
        (*raw).cur = 0;
    } else {
        size = convert_get_raw_length(&raw mut (*locator).buffer) as ULONG;
    }

    read = (*locator).buffer.converter.unwrap_unchecked()(
        (*locator).buffer.code_page,
        (*raw).data.offset((*raw).cur as isize),
        size as ::core::ffi::c_int,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as ULONG;

    if saxreader_reserve_buffer(
        locator,
        utf16,
        (read.wrapping_add(1 as ULONG) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) {
        (*locator).buffer.converter.unwrap_unchecked()(
            (*locator).buffer.code_page,
            (*raw).data.offset((*raw).cur as isize),
            size as ::core::ffi::c_int,
            (*utf16).data.offset((*utf16).written as isize) as *mut WCHAR,
            read as ::core::ffi::c_int,
        );

        (*utf16).written = (*utf16).written.wrapping_add(
            (read as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        *((*utf16).data.offset((*utf16).written as isize) as *mut WCHAR) = 0;

        /* Discard processed raw data */
        if (*locator).buffer.switched_encoding {
            if (size as size_t) < (*raw).written {
                memmove(
                    (*raw).data as *mut ::core::ffi::c_void,
                    (*raw).data.offset(size as isize) as *const ::core::ffi::c_void,
                    (*raw).written.wrapping_sub(size as size_t),
                );
            }
            (*raw).written = (*raw).written.wrapping_sub(size as size_t);
        } else {
            (*raw).cur = (*raw).cur.wrapping_add(size as size_t);
        }
    }
}

unsafe extern "C" fn saxreader_more(locator: *mut saxlocator) {
    let utf16: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let raw: *mut encoded_buffer = &raw mut (*locator).buffer.raw;
    let mut read: ULONG = 0;
    let mut size: ULONG;

    if (*locator).buffer.encoding == XML_ENCODING_UTF16LE {
        let needed: ULONG = (*locator).buffer.chunk_size * core::mem::size_of::<WCHAR>() as ULONG;

        if !saxreader_reserve_buffer(locator, utf16, needed as size_t + core::mem::size_of::<WCHAR>() as size_t) {
            return;
        }

        if !saxreader_stream_read(
            locator,
            (*utf16).data.offset((*utf16).written as isize) as *mut core::ffi::c_void,
            needed,
            &raw mut read,
        ) {
            return;
        }
        (*utf16).written = (*utf16).written.wrapping_add(read as size_t);
        *((*utf16).data.offset((*utf16).written as isize) as *mut WCHAR) = 0;

        return;
    }

    size = convert_estimate_raw_size((*locator).buffer.encoding, (*locator).buffer.chunk_size as ULONG);
    if !saxreader_reserve_buffer(locator, raw, size as size_t) {
        return;
    }

    if !saxreader_stream_read(
        locator,
        (*raw).data.offset((*raw).written as isize) as *mut core::ffi::c_void,
        size,
        &raw mut read,
    ) {
        return;
    }
    (*raw).written = (*raw).written.wrapping_add(read as size_t);

    /* Convert complete part of the input */
    saxreader_convert_input(locator, false);
}

unsafe extern "C" fn saxreader_shrink(locator: *mut saxlocator) {
    let buffer: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let mut size: size_t = 0;

    if (*buffer).cur > 3 * (*locator).buffer.chunk_size as size_t / 8 {
        size = (*buffer).written - (*buffer).cur * core::mem::size_of::<WCHAR>();
        if size != 0 {
            memmove(
                (*buffer).data as *mut core::ffi::c_void,
                ((*buffer).data as *mut WCHAR).add((*buffer).cur) as *const core::ffi::c_void,
                size,
            );
        }

        (*buffer).written = size;
        (*buffer).cur = 0;
    }
}

unsafe extern "C" fn saxreader_get_ptr(locator: *mut saxlocator) -> *mut WCHAR {
    let buffer: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let ptr: *mut WCHAR = ((*buffer).data as *mut WCHAR).offset((*buffer).cur as isize);
    if *ptr == 0 {
        saxreader_more(locator);
    }
    return ((*buffer).data as *mut WCHAR).offset((*buffer).cur as isize);
}

unsafe extern "C" fn saxreader_get_char(locator: *mut saxlocator, pos: i32) -> WCHAR {
    let buffer: *mut encoded_buffer = core::ptr::addr_of_mut!((*locator).buffer.utf16);
    if ((*buffer).written as usize).wrapping_sub((*buffer).cur as usize)
        < (pos as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
    {
        return 0;
    }
    return *((*buffer)
        .data
        .offset((*buffer).cur as isize)
        .offset((pos as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as isize)
        as *mut WCHAR);
}

unsafe extern "C" fn saxreader_get_ptr_noread(locator: *mut saxlocator) -> *mut WCHAR {
    let buffer: *mut encoded_buffer = core::ptr::addr_of_mut!((*locator).buffer.utf16);
    return ((*buffer).data as *mut WCHAR).offset((*buffer).cur as isize);
}

unsafe extern "C" fn saxreader_update_position(locator: *mut saxlocator, ch: WCHAR) {
    let input: *mut input_buffer = core::ptr::addr_of_mut!((*locator).buffer);

    /* Treat \r\n -> \n */
    if ch as i32 == '\r' as i32 || (!(*input).last_cr && ch as i32 == '\n' as i32) {
        (*input).position.line += 1;
        (*input).position.column = 1;
    } else if !((*input).last_cr && ch as i32 == '\n' as i32) {
        (*input).position.column += 1;
    }
    (*input).last_cr = ch as i32 == '\r' as i32;
}

unsafe extern "C" fn saxreader_pop_entity(mut locator: *mut saxlocator) -> bool {
    let mut input: *mut input_buffer = &raw mut (*locator).buffer;
    let mut entity: *mut entity_decl = ::core::ptr::null_mut::<entity_decl>();
    if list_empty(&raw mut (*input).entities) != 0 {
        return true;
    }
    entity = (list_head(&raw mut (*input).entities) as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(entity_decl, input_entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut entity_decl;
    if (*entity).remaining != 0 {
        (*entity).remaining = (*entity).remaining.wrapping_sub(1);
        return false;
    }
    (*entity).visited = false;
    list_remove(&raw mut (*entity).input_entry);
    saxlocator_end_entity(locator, &raw const (*entity).position, (*entity).name);
    return list_empty(&raw mut (*input).entities) != 0;
}

unsafe extern "C" fn saxreader_string_append(
    locator: *mut saxlocator,
    buffer: *mut string_buffer,
    str: *const WCHAR,
    len: UINT,
) {
    if !saxreader_array_reserve(
        locator,
        core::ptr::addr_of_mut!((*buffer).data) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*buffer).capacity),
        (*buffer).count.wrapping_add(len as size_t),
        core::mem::size_of::<WCHAR>() as size_t,
    ) {
        saxreader_set_error(locator, E_OUTOFMEMORY);
        return;
    }

    memcpy(
        (*buffer).data.offset((*buffer).count as isize) as *mut core::ffi::c_void,
        str as *const core::ffi::c_void,
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    (*buffer).count = (*buffer).count.wrapping_add(len as size_t);
}

unsafe extern "C" fn saxreader_skip(locator: *mut saxlocator, mut n: i32) {
    let buffer: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let input: *mut input_buffer = &raw mut (*locator).buffer;
    let mut ch: WCHAR = 0;
    while (*locator).status == S_OK
        && {
            ch = *saxreader_get_ptr(locator);
            ch as i32 != 0
        }
        && {
            let fresh = n;
            n = n.wrapping_sub(1);
            fresh != 0
        }
    {
        if (*locator).collect {
            saxreader_string_append(locator, &raw mut (*locator).scratch, &raw mut ch, 1);
        }

        if saxreader_pop_entity(locator) {
            saxreader_update_position(locator, ch);
        }

        (*buffer).cur = (*buffer).cur.wrapping_add(1);
        (*input).consumed = (*input).consumed.wrapping_add(1);
    }
}

unsafe extern "C" fn saxreader_peek(
    locator: *mut saxlocator,
    str: *const WCHAR,
    count: size_t,
) -> bool {
    let buffer: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let ptr: *mut WCHAR = ((*buffer).data as *mut WCHAR).offset((*buffer).cur as isize);

    if (*locator).status < 0 {
        return false;
    }

    if (*buffer).written.wrapping_sub((*buffer).cur) < count {
        return false;
    }

    return memcmp(
        ptr as *const ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        count.wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) == 0;
}

unsafe extern "C" fn saxreader_cmp(locator: *mut saxlocator, str: *const WCHAR) -> bool {
    let mut ptr: *const WCHAR;
    let mut i: size_t = 0 as size_t;

    if (*locator).status < 0 {
        return false;
    }

    ptr = saxreader_get_ptr(locator);
    while *str.offset(i as isize) != 0 {
        if *ptr.offset(i as isize) == 0 {
            saxreader_more(locator);
            ptr = saxreader_get_ptr(locator);
        }
        if *str.offset(i as isize) != *ptr.offset(i as isize) {
            return false;
        }
        i = i.wrapping_add(1);
    }
    saxreader_skip(locator, i as core::ffi::c_int);
    return true;
}

unsafe extern "C" fn saxreader_fatal_error(locator: *mut saxlocator) {
    let handler: *mut saxerrorhandler_iface = saxreader_get_errorhandler((*locator).saxreader);

    if saxreader_has_handler(locator, SAXErrorHandler) {
        let mut msg: [WCHAR; 1024] = [0; 1024];

        if FormatMessageW(
            (FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_FROM_HMODULE) as DWORD,
            MSXML_hInstance as LPCVOID,
            (*locator).status as DWORD,
            0 as DWORD,
            &raw mut msg as LPWSTR,
            (::core::mem::size_of::<[WCHAR; 1024]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as DWORD,
            ::core::ptr::null_mut(),
        ) == 0
        {
            *(&raw mut msg as *mut WCHAR) = 0 as WCHAR;
        }

        if (*locator).vbInterface {
            let mut s: BSTR = SysAllocString(&raw mut msg as *mut WCHAR);
            IVBSAXErrorHandler_fatalError(
                (*handler).vbhandler,
                &raw mut (*locator).IVBSAXLocator_iface,
                &raw mut s,
                (*locator).status as LONG,
            );
            SysFreeString(s);
        } else {
            ISAXErrorHandler_fatalError(
                (*handler).handler,
                &raw mut (*locator).ISAXLocator_iface,
                &raw mut msg as *mut WCHAR,
                (*locator).status,
            );
        }
    }
}

unsafe extern "C" fn saxlocator_callback_result(
    locator: *mut saxlocator,
    hr: HRESULT,
) -> HRESULT {
    if (*(*locator).saxreader).version as u32 >= MSXML4 {
        return if hr < 0 { hr } else { S_OK };
    }
    return hr;
}

unsafe extern "C" fn saxlocator_put_document_locator(locator: *mut saxlocator) {
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).start_document_position = (*locator).buffer.position;
    if (*locator).start_document_position.column != 0 {
        (*locator).start_document_position.column -= 1;
    }

    if saxreader_has_handler(locator, SAXContentHandler) {
        if (*locator).vbInterface {
            hr = IVBSAXContentHandler_putref_documentLocator((*handler).vbhandler, &raw mut (*locator).IVBSAXLocator_iface);
        } else {
            hr = ISAXContentHandler_putDocumentLocator((*handler).handler, &raw mut (*locator).ISAXLocator_iface);
        }
    }

    if hr < 0 {
        (*locator).status = hr;
    }
}

unsafe extern "C" fn saxlocator_xmldecl(locator: *mut saxlocator) {
    let handler: *mut saxextensionhandler_iface = saxreader_get_extensionhandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;

    if (*locator).status != S_OK {
        return;
    }

    if (*(*locator).saxreader).xmldecl_version.is_null() {
        return;
    }

    if saxreader_has_handler(locator, SAXExtensionHandler) != false {
        if (*locator).vbInterface == false {
            hr = ISAXExtensionHandler_xmldecl(
                (*handler).handler,
                (*(*locator).saxreader).xmldecl_version,
                (*(*locator).saxreader).xmldecl_encoding,
                (*(*locator).saxreader).xmldecl_standalone,
            );
        }
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_start_document(locator: *mut saxlocator) {
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;

    if (*locator).status != S_OK {
        return;
    }

    if (*(*locator).saxreader).version >= MSXML4 {
        (*locator).line = (*locator).start_document_position.line;
        (*locator).column = (*locator).start_document_position.column;
    } else {
        (*locator).line = 0;
        (*locator).column = 0;
    }

    if saxreader_has_handler(locator, SAXContentHandler) {
        if (*locator).vbInterface {
            hr = IVBSAXContentHandler_startDocument((*handler).vbhandler);
        } else {
            hr = ISAXContentHandler_startDocument((*handler).handler);
        }
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_end_document(mut locator: *mut saxlocator) {
    let mut handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;
    if (*locator).status != S_OK {
        return;
    }
    if (*(*locator).saxreader).version as ::core::ffi::c_uint
        >= MSXML4 as ::core::ffi::c_uint
    {
        (*locator).line = (*locator).buffer.position.line;
        (*locator).column = (*locator).buffer.position.column - 1;
    } else {
        (*locator).line = 0;
        (*locator).column = 0;
    }
    if saxreader_has_handler(locator, SAXContentHandler) {
        if (*locator).vbInterface {
            hr = IVBSAXContentHandler_endDocument((*handler).vbhandler);
        } else {
            hr = ISAXContentHandler_endDocument((*handler).handler);
        }
    }
    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_start_element(
    locator: *mut saxlocator,
    position: *const text_position,
    element: *mut element,
    is_empty: bool,
) {
    let extension_handler: *mut saxextensionhandler_iface = saxreader_get_extensionhandler((*locator).saxreader);
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let max_depth: i32 = (*(*locator).saxreader).max_element_depth;
    let version: MSXML_VERSION = (*(*locator).saxreader).version;
    let mut uri: BSTR = core::ptr::null_mut();
    let mut local: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).depth += 1;
    if max_depth != 0 && (*locator).depth > max_depth {
        return saxreader_set_error(
            locator,
            (if (version as u32) < MSXML6 as u32 {
                E_ABORT as u32
            } else {
                E_SAX_MAX_ELEMENT_DEPTH as u32
            }) as HRESULT,
        );
    }

    if !saxreader_has_handler(locator, SAXContentHandler) {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;
    /* Point to the closing '>' */
    if version as u32 >= MSXML4 as u32 {
        (*locator).column -= 1;
    }

    if is_namespaces_enabled((*locator).saxreader) {
        let mut i: usize = 0 as usize;
        while i < (*element).ns.count && saxreader_has_handler(locator, SAXContentHandler) {
            let ns: *mut ns = (*element).ns.entries.add(i);

            if (*locator).vbInterface {
                hr = IVBSAXContentHandler_startPrefixMapping(
                    (*handler).vbhandler,
                    &raw mut (*ns).prefix,
                    &raw mut (*ns).uri,
                );
            } else {
                hr = ISAXContentHandler_startPrefixMapping(
                    (*handler).handler,
                    (*ns).prefix as *const WCHAR,
                    SysStringLen((*ns).prefix) as i32,
                    (*ns).uri as *const WCHAR,
                    SysStringLen((*ns).uri) as i32,
                );
            }

            hr = saxlocator_callback_result(locator, hr);
            if hr < 0 {
                (*locator).status = hr;
                return;
            }

            i += 1;
        }

        uri = (*element).uri;
        local = (*element).name.local;
    }

    if is_empty && saxreader_has_handler(locator, SAXExtensionHandler) {
        hr = ISAXExtensionHandler_startEmptyElement(
            (*extension_handler).handler,
            if !uri.is_null() { uri as *const WCHAR } else { &raw const empty_str },
            SysStringLen(uri) as i32,
            if !local.is_null() { local as *const WCHAR } else { &raw const empty_str },
            SysStringLen(local) as i32,
            (*element).name.qname as *const WCHAR,
            SysStringLen((*element).name.qname) as i32,
            &raw mut (*locator).ISAXAttributes_iface,
        );
    } else if (*locator).vbInterface {
        if uri.is_null() {
            uri = (*(*locator).saxreader).empty_bstr;
        }
        hr = IVBSAXContentHandler_startElement(
            (*handler).vbhandler,
            &raw mut uri,
            &raw mut local,
            &raw mut (*element).name.qname,
            &raw mut (*locator).IVBSAXAttributes_iface,
        );
    } else {
        hr = ISAXContentHandler_startElement(
            (*handler).handler,
            if !uri.is_null() { uri as *const WCHAR } else { &raw const empty_str },
            SysStringLen(uri) as i32,
            if !local.is_null() { local as *const WCHAR } else { &raw const empty_str },
            SysStringLen(local) as i32,
            (*element).name.qname as *const WCHAR,
            SysStringLen((*element).name.qname) as i32,
            &raw mut (*locator).ISAXAttributes_iface,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_end_element(
    locator: *mut saxlocator,
    position: *const text_position,
    element: *mut element,
    is_empty: bool,
) {
    let extension_handler: *mut saxextensionhandler_iface =
        saxreader_get_extensionhandler((*locator).saxreader);
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let mut uri: BSTR = core::ptr::null_mut();
    let mut local: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).depth -= 1;
    (*locator).line = (*position).line;
    /* Point to the closing '>' */
    if (*(*locator).saxreader).version >= MSXML4 {
        (*locator).column = (*locator).buffer.position.column - 1;
    } else {
        (*locator).column = (*position).column;
    }

    if saxreader_has_handler(locator, SAXContentHandler) {
        if is_namespaces_enabled((*locator).saxreader) {
            uri = (*element).uri;
            local = (*element).name.local;
        }

        if is_empty && saxreader_has_handler(locator, SAXExtensionHandler) {
            hr = ISAXExtensionHandler_endEmptyElement(
                (*extension_handler).handler,
                if !uri.is_null() { uri as *const WCHAR } else { core::ptr::addr_of!(empty_str) },
                SysStringLen(uri) as i32,
                if !local.is_null() { local as *const WCHAR } else { core::ptr::addr_of!(empty_str) },
                SysStringLen(local) as i32,
                (*element).name.qname as *const WCHAR,
                SysStringLen((*element).name.qname) as i32,
            );
        } else if (*locator).vbInterface {
            if uri.is_null() {
                uri = (*(*locator).saxreader).empty_bstr;
            }
            hr = IVBSAXContentHandler_endElement(
                (*handler).vbhandler,
                core::ptr::addr_of_mut!(uri),
                core::ptr::addr_of_mut!(local),
                core::ptr::addr_of_mut!((*element).name.qname),
            );
        } else {
            hr = ISAXContentHandler_endElement(
                (*handler).handler,
                if !uri.is_null() { uri as *const WCHAR } else { core::ptr::addr_of!(empty_str) },
                SysStringLen(uri) as i32,
                if !local.is_null() { local as *const WCHAR } else { core::ptr::addr_of!(empty_str) },
                SysStringLen(local) as i32,
                (*element).name.qname as *const WCHAR,
                SysStringLen((*element).name.qname) as i32,
            );
        }

        (*locator).status = saxlocator_callback_result(locator, hr);
    }

    if (*locator).status != S_OK {
        return;
    }

    if is_namespaces_enabled((*locator).saxreader) {
        let mut i: usize = 0;
        while i < (*element).ns.count && saxreader_has_handler(locator, SAXContentHandler) {
            let index: usize = if (*(*locator).saxreader).version >= MSXML4 {
                i
            } else {
                (*element).ns.count - 1 - i
            };
            let ns: *mut ns = (*element).ns.entries.add(index);

            if (*locator).vbInterface {
                hr = IVBSAXContentHandler_endPrefixMapping((*handler).vbhandler, core::ptr::addr_of_mut!((*ns).prefix));
            } else {
                hr = ISAXContentHandler_endPrefixMapping(
                    (*handler).handler,
                    (*ns).prefix as *const WCHAR,
                    SysStringLen((*ns).prefix) as i32,
                );
            }

            (*locator).status = saxlocator_callback_result(locator, hr);
            if (*locator).status != S_OK {
                break;
            }
            i += 1;
        }
    }
}

unsafe extern "C" fn saxlocator_start_cdata(
    locator: *mut saxlocator,
    position: *const text_position,
) {
    let lexical: *mut saxlexicalhandler_iface =
        saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;
    /* Point to the closing '[' */
    if (*(*locator).saxreader).version as u32 >= MSXML4 as u32 {
        (*locator).column -= 1;
    }

    if saxreader_has_handler(locator, SAXLexicalHandler) {
        if (*locator).vbInterface {
            hr = IVBSAXLexicalHandler_startCDATA((*lexical).vbhandler);
        } else {
            hr = ISAXLexicalHandler_startCDATA((*lexical).handler);
        }
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_end_cdata(
    locator: *mut saxlocator,
    position: *const text_position,
) {
    let lexical: *mut saxlexicalhandler_iface =
        saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;

    if (*locator).status != S_OK {
        return;
    }

    if (*(*locator).saxreader).version as u32 >= MSXML4 as u32 {
        (*locator).line = (*locator).buffer.position.line;
        (*locator).column = (*locator).buffer.position.column - 1;
    } else {
        (*locator).line = (*position).line;
        (*locator).column = (*position).column;
    }

    if saxreader_has_handler(locator, SAXLexicalHandler) {
        if (*locator).vbInterface != false {
            hr = IVBSAXLexicalHandler_endCDATA((*lexical).vbhandler);
        } else {
            hr = ISAXLexicalHandler_endCDATA((*lexical).handler);
        }
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_characters(
    mut locator: *mut saxlocator,
    mut position: *const text_position,
    mut chars: BSTR,
) {
    let mut content: *mut saxcontenthandler_iface =
        saxreader_get_contenthandler((*locator).saxreader);
    let mut hr: HRESULT = 0;

    if (*locator).status != S_OK || *chars == 0 {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;

    if !saxreader_has_handler(locator, SAXContentHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXContentHandler_characters((*content).vbhandler, &raw mut chars);
    } else {
        hr = ISAXContentHandler_characters(
            (*content).handler,
            chars as *const WCHAR,
            SysStringLen(chars) as ::core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_comment(
    locator: *mut saxlocator,
    position: *const text_position,
    chars: BSTR,
) {
    let lexical: *mut saxlexicalhandler_iface = saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT;
    let mut chars = chars;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;

    if !saxreader_has_handler(locator, SAXLexicalHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXLexicalHandler_comment((*lexical).vbhandler, &raw mut chars);
    } else {
        hr = ISAXLexicalHandler_comment(
            (*lexical).handler,
            chars as *const WCHAR,
            SysStringLen(chars) as ::core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_pi(
    locator: *mut saxlocator,
    position: *const text_position,
    mut target: BSTR,
    mut data: BSTR,
) {
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    /* Point to the closing '>' */
    if (*(*locator).saxreader).version >= MSXML4 {
        (*locator).line = (*locator).buffer.position.line;
        (*locator).column = (*locator).buffer.position.column - 1;
    } else {
        (*locator).line = (*position).line;
        (*locator).column = (*position).column;
    }

    if !saxreader_has_handler(locator, SAXContentHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXContentHandler_processingInstruction((*handler).vbhandler, &raw mut target, &raw mut data);
    } else {
        hr = ISAXContentHandler_processingInstruction(
            (*handler).handler,
            target as *const WCHAR,
            SysStringLen(target) as core::ffi::c_int,
            data as *const WCHAR,
            SysStringLen(data) as core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_skipped_entity(
    locator: *mut saxlocator,
    position: *const text_position,
    name: BSTR,
) {
    let handler: *mut saxcontenthandler_iface =
        saxreader_get_contenthandler((*locator).saxreader);
    let mut name = name;
    let hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;

    if !saxreader_has_handler(locator, SAXContentHandler) {
        return;
    }

    if (*locator).vbInterface != false {
        hr = IVBSAXContentHandler_skippedEntity((*handler).vbhandler, &mut name as *mut BSTR);
    } else {
        hr = ISAXContentHandler_skippedEntity(
            (*handler).handler,
            name as *const WCHAR,
            SysStringLen(name) as ::core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_notationdecl(
    locator: *mut saxlocator,
    position: *const text_position,
    name: BSTR,
    pubid: BSTR,
    sysid: BSTR,
) {
    let handler: *mut saxdtdhandler_iface = saxreader_get_dtdhandler((*locator).saxreader);
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;

    if !saxreader_has_handler(locator, SAXDTDHandler) {
        return;
    }

    if (*locator).vbInterface != false {
        let mut name_v = name;
        let mut pubid_v = pubid;
        let mut sysid_v = sysid;
        hr = IVBSAXDTDHandler_notationDecl((*handler).vbhandler, &mut name_v, &mut pubid_v, &mut sysid_v);
    } else {
        hr = ISAXDTDHandler_notationDecl(
            (*handler).handler,
            name as *const WCHAR,
            SysStringLen(name) as core::ffi::c_int,
            pubid as *const WCHAR,
            SysStringLen(pubid) as core::ffi::c_int,
            sysid as *const WCHAR,
            SysStringLen(sysid) as core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_unparsed_entitydecl(
    locator: *mut saxlocator,
    name: BSTR,
    pubid: BSTR,
    sysid: BSTR,
    notation: BSTR,
) {
    let handler: *mut saxdtdhandler_iface = saxreader_get_dtdhandler((*locator).saxreader);
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXDTDHandler) {
        return;
    }

    if (*locator).vbInterface != false {
        let mut name = name;
        let mut pubid = pubid;
        let mut sysid = sysid;
        let mut notation = notation;
        hr = IVBSAXDTDHandler_unparsedEntityDecl(
            (*handler).vbhandler,
            &mut name,
            &mut pubid,
            &mut sysid,
            &mut notation,
        );
    } else {
        hr = ISAXDTDHandler_unparsedEntityDecl(
            (*handler).handler,
            name as *const u16,
            SysStringLen(name) as core::ffi::c_int,
            pubid as *const u16,
            SysStringLen(pubid) as core::ffi::c_int,
            sysid as *const u16,
            SysStringLen(sysid) as core::ffi::c_int,
            notation as *const u16,
            SysStringLen(notation) as core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_external_entitydecl(
    locator: *mut saxlocator,
    name: BSTR,
    pubid: BSTR,
    sysid: BSTR,
) {
    let handler: *mut saxdeclhandler_iface = saxreader_get_declhandler((*locator).saxreader);
    let mut hr: HRESULT;
    let mut name = name;
    let mut pubid = pubid;
    let mut sysid = sysid;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXDeclHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXDeclHandler_externalEntityDecl(
            (*handler).vbhandler,
            &mut name as *mut BSTR,
            &mut pubid as *mut BSTR,
            &mut sysid as *mut BSTR,
        );
    } else {
        hr = ISAXDeclHandler_externalEntityDecl(
            (*handler).handler,
            name as *const WCHAR,
            SysStringLen(name) as core::ffi::c_int,
            pubid as *const WCHAR,
            SysStringLen(pubid) as core::ffi::c_int,
            sysid as *const WCHAR,
            SysStringLen(sysid) as core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxreader_element_decl_occurence_stringify(
    locator: *mut saxlocator,
    buffer: *mut string_buffer,
    c: *mut element_content,
) {
    if (*c).occurrence as u32 == ELEMENT_CONTENT_OPT as u32 {
        saxreader_string_append(locator, buffer, RUSTCONV_WSTR_1B9E0FE7B740.as_ptr(), 1 as UINT);
    } else if (*c).occurrence as u32 == ELEMENT_CONTENT_MULT as u32 {
        saxreader_string_append(locator, buffer, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr(), 1 as UINT);
    } else if (*c).occurrence as u32 == ELEMENT_CONTENT_PLUS as u32 {
        saxreader_string_append(locator, buffer, RUSTCONV_WSTR_7C9BF6A88AED.as_ptr(), 1 as UINT);
    }
}

unsafe extern "C" fn saxreader_element_decl_content_stringify(
    locator: *mut saxlocator,
    buffer: *mut string_buffer,
    decl: *mut element_decl,
) {
    let mut cur: *mut element_content;
    let mut content: *mut element_content;

    saxreader_string_append(locator, buffer, RUSTCONV_WSTR_1A00F51F3029.as_ptr(), 1);
    content = (*decl).content;
    cur = content;

    'outer: loop {
        if cur.is_null() {
            return;
        }

        let mut descend = false;
        match (*cur).type_ {
            t if t == ELEMENT_CONTENT_PCDATA => {
                saxreader_string_append(locator, buffer, RUSTCONV_WSTR_05618546A330.as_ptr(), 7);
            }
            t if t == ELEMENT_CONTENT_ELEMENT => {
                saxreader_string_append(locator, buffer, (*cur).name, SysStringLen((*cur).name));
            }
            t if t == ELEMENT_CONTENT_SEQ || t == ELEMENT_CONTENT_OR => {
                if (cur != (*decl).content)
                    && !(*cur).parent.is_null()
                    && (((*cur).type_ != (*(*cur).parent).type_)
                        || ((*cur).occurrence != ELEMENT_CONTENT_ONCE))
                {
                    saxreader_string_append(locator, buffer, RUSTCONV_WSTR_1A00F51F3029.as_ptr(), 1);
                }
                cur = (*cur).left;
                descend = true;
            }
            _ => {}
        }
        if descend {
            continue 'outer;
        }

        while cur != content {
            let parent: *mut element_content = (*cur).parent;

            if parent.is_null() {
                return;
            }

            if (((*cur).type_ == ELEMENT_CONTENT_OR) || ((*cur).type_ == ELEMENT_CONTENT_SEQ))
                && (((*cur).type_ != (*parent).type_) || ((*cur).occurrence != ELEMENT_CONTENT_ONCE))
            {
                saxreader_string_append(locator, buffer, RUSTCONV_WSTR_4F2D892D6AF4.as_ptr(), 1);
            }
            saxreader_element_decl_occurence_stringify(locator, buffer, cur);

            if cur == (*parent).left {
                if (*parent).type_ == ELEMENT_CONTENT_SEQ {
                    saxreader_string_append(locator, buffer, RUSTCONV_WSTR_32434DC5B0F7.as_ptr(), 1);
                } else if (*parent).type_ == ELEMENT_CONTENT_OR {
                    saxreader_string_append(locator, buffer, RUSTCONV_WSTR_041F8C928EFC.as_ptr(), 1);
                }

                cur = (*parent).right;
                break;
            }

            cur = parent;
        }

        if cur == content {
            break 'outer;
        }
    }

    saxreader_string_append(locator, buffer, RUSTCONV_WSTR_4F2D892D6AF4.as_ptr(), 1);
    saxreader_element_decl_occurence_stringify(locator, buffer, content);
}

unsafe extern "C" fn saxreader_element_decl_model_stringify(locator: *mut saxlocator, decl: *mut element_decl) -> BSTR {
    let mut buffer: string_buffer = string_buffer { data: core::ptr::null_mut(), count: 0, capacity: 0 };

    if (*decl).type_ == ELEMENT_TYPE_EMPTY {
        saxreader_string_append(locator, &mut buffer, RUSTCONV_WSTR_55347A6E16B1.as_ptr(), 5);
    } else if (*decl).type_ == ELEMENT_TYPE_ANY {
        saxreader_string_append(locator, &mut buffer, RUSTCONV_WSTR_5E1D9BFF4231.as_ptr(), 3);
    } else {
        saxreader_element_decl_content_stringify(locator, &mut buffer, decl);
    }

    return saxreader_string_to_bstr(locator, &mut buffer);
}

unsafe extern "C" fn saxlocator_elementdecl(locator: *mut saxlocator, decl: *mut element_decl) {
    let handler: *mut saxdeclhandler_iface = saxreader_get_declhandler((*locator).saxreader);
    let mut hr: HRESULT;
    let mut model: BSTR;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXDeclHandler) {
        return;
    }

    model = saxreader_element_decl_model_stringify(locator, decl);

    if (*locator).vbInterface {
        hr = IVBSAXDeclHandler_elementDecl((*handler).vbhandler, &raw mut (*decl).name, &raw mut model);
    } else {
        hr = ISAXDeclHandler_elementDecl(
            (*handler).handler,
            (*decl).name as *const WCHAR,
            SysStringLen((*decl).name) as ::core::ffi::c_int,
            model as *const WCHAR,
            SysStringLen(model) as ::core::ffi::c_int,
        );
    }

    SysFreeString(model);

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_internal_entitydecl(locator: *mut saxlocator, name: BSTR, value: BSTR) {
    let handler: *mut saxdeclhandler_iface = saxreader_get_declhandler((*locator).saxreader);
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXDeclHandler) {
        return;
    }

    if (*locator).vbInterface != false {
        let mut name_v: BSTR = name;
        let mut value_v: BSTR = value;
        hr = IVBSAXDeclHandler_internalEntityDecl((*handler).vbhandler, &mut name_v, &mut value_v);
    } else {
        hr = ISAXDeclHandler_internalEntityDecl(
            (*handler).handler,
            name as *const WCHAR,
            SysStringLen(name) as ::core::ffi::c_int,
            value as *const WCHAR,
            SysStringLen(value) as ::core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxreader_attribute_type_stringify(
    mut locator: *mut saxlocator,
    mut attr: *mut attlist_attr,
) -> BSTR {
    let mut buffer: string_buffer = string_buffer {
        data: ::core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut separate: bool = false;

    if (*attr).type_ as ::core::ffi::c_uint == ATTR_TYPE_NOTATION as ::core::ffi::c_uint {
        saxreader_string_append(
            locator,
            &raw mut buffer,
            RUSTCONV_WSTR_35DCCE0CEFEF.as_ptr(),
            9,
        );
    }

    saxreader_string_append(
        locator,
        &raw mut buffer,
        RUSTCONV_WSTR_1A00F51F3029.as_ptr(),
        1,
    );
    let mut i: size_t = 0 as size_t;
    while i < (*attr).valuelist.count {
        if separate {
            saxreader_string_append(
                locator,
                &raw mut buffer,
                RUSTCONV_WSTR_041F8C928EFC.as_ptr(),
                1,
            );
        }
        saxreader_string_append(
            locator,
            &raw mut buffer,
            *(*attr).valuelist.values.offset(i as isize) as *const WCHAR,
            SysStringLen(*(*attr).valuelist.values.offset(i as isize)),
        );
        separate = true;
        i = i.wrapping_add(1);
    }
    saxreader_string_append(
        locator,
        &raw mut buffer,
        RUSTCONV_WSTR_4F2D892D6AF4.as_ptr(),
        1,
    );

    return saxreader_string_to_bstr(locator, &raw mut buffer);
}

unsafe extern "C" fn saxlocator_attribute_decl(locator: *mut saxlocator, decl: *mut attlist_decl) {
    let handler: *mut saxdeclhandler_iface = saxreader_get_declhandler((*locator).saxreader);
    let mut typename: BSTR;
    let mut tofree: BSTR;
    let mut valuetype: BSTR;
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXDeclHandler) {
        return;
    }

    saxreader_ensure_dtd_typenames(locator);
    if (*locator).status != S_OK {
        return;
    }

    let mut i: usize = 0;
    while i < (*decl).count && (*locator).status == S_OK {
        tofree = core::ptr::null_mut();

        if (*(*decl).attributes.offset(i as isize)).type_ as u32 == ATTR_TYPE_NOTATION as u32
            || (*(*decl).attributes.offset(i as isize)).type_ as u32 == ATTR_TYPE_ENUMERATION as u32
        {
            tofree = saxreader_attribute_type_stringify(locator, (*decl).attributes.offset(i as isize) as *mut attlist_attr);
            typename = tofree;
        } else {
            typename = (*locator).strings.typenames[(*(*decl).attributes.offset(i as isize)).type_ as usize];
        }
        valuetype = (*locator).strings.valuenames[(*(*decl).attributes.offset(i as isize)).valuetype as usize];

        if (*locator).vbInterface {
            hr = IVBSAXDeclHandler_attributeDecl(
                (*handler).vbhandler,
                &raw mut (*decl).name,
                &raw mut (*(*decl).attributes.offset(i as isize)).name.qname,
                &raw mut typename,
                &raw mut valuetype,
                &raw mut (*(*decl).attributes.offset(i as isize)).value,
            );
        } else {
            hr = ISAXDeclHandler_attributeDecl(
                (*handler).handler,
                (*decl).name as *const WCHAR,
                SysStringLen((*decl).name) as i32,
                (*(*decl).attributes.offset(i as isize)).name.qname as *const WCHAR,
                SysStringLen((*(*decl).attributes.offset(i as isize)).name.qname) as i32,
                typename as *const WCHAR,
                SysStringLen(typename) as i32,
                valuetype as *const WCHAR,
                SysStringLen(valuetype) as i32,
                (*(*decl).attributes.offset(i as isize)).value as *const WCHAR,
                SysStringLen((*(*decl).attributes.offset(i as isize)).value) as i32,
            );
        }

        SysFreeString(tofree);
        (*locator).status = saxlocator_callback_result(locator, hr);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn saxlocator_startdtd(
    locator: *mut saxlocator,
    name: BSTR,
    pubid: BSTR,
    sysid: BSTR,
) {
    let lexical: *mut saxlexicalhandler_iface = saxreader_get_lexicalhandler((*locator).saxreader);
    let mut name = name;
    let mut pubid = pubid;
    let mut sysid = sysid;
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXLexicalHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXLexicalHandler_startDTD((*lexical).vbhandler, &mut name, &mut pubid, &mut sysid);
    } else {
        hr = ISAXLexicalHandler_startDTD(
            (*lexical).handler,
            name as *const WCHAR,
            SysStringLen(name) as core::ffi::c_int,
            pubid as *const WCHAR,
            SysStringLen(pubid) as core::ffi::c_int,
            sysid as *const WCHAR,
            SysStringLen(sysid) as core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_enddtd(locator: *mut saxlocator) {
    let lexical: *mut saxlexicalhandler_iface = saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*locator).buffer.position.line;
    (*locator).column = (*locator).buffer.position.column;

    if !saxreader_has_handler(locator, SAXLexicalHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXLexicalHandler_endDTD((*lexical).vbhandler);
    } else {
        hr = ISAXLexicalHandler_endDTD((*lexical).handler);
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_extension_dtd(mut locator: *mut saxlocator) {
    let mut handler: *mut saxextensionhandler_iface =
        saxreader_get_extensionhandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    if (*locator).status != S_OK {
        return;
    }
    str = saxreader_string_to_bstr(locator, &raw mut (*locator).scratch);
    if saxreader_has_handler(locator, SAXExtensionHandler) {
        if !(*locator).vbInterface {
            hr = ISAXExtensionHandler_dtd((*handler).handler, str, (*locator).dtd);
        }
    }
    SysFreeString(str);
    (*locator).collect = false;
    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_start_entity(
    locator: *mut saxlocator,
    position: *const text_position,
    mut name: BSTR,
) {
    let lexical: *mut saxlexicalhandler_iface =
        saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;

    if !saxreader_has_handler(locator, SAXLexicalHandler) {
        return;
    }

    if (*locator).vbInterface != false {
        hr = IVBSAXLexicalHandler_startEntity((*lexical).vbhandler, &raw mut name);
    } else {
        hr = ISAXLexicalHandler_startEntity(
            (*lexical).handler,
            name as *const WCHAR,
            SysStringLen(name) as ::core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxlocator_end_entity(
    locator: *mut saxlocator,
    position: *const text_position,
    name: BSTR,
) {
    let lexical: *mut saxlexicalhandler_iface =
        saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT;
    let mut name = name;

    if (*locator).status != S_OK {
        return;
    }

    (*locator).line = (*position).line;
    (*locator).column = (*position).column;

    if !saxreader_has_handler(locator, SAXLexicalHandler) {
        return;
    }

    if (*locator).vbInterface {
        hr = IVBSAXLexicalHandler_endEntity((*lexical).vbhandler, &raw mut name);
    } else {
        hr = ISAXLexicalHandler_endEntity(
            (*lexical).handler,
            name as *const WCHAR,
            SysStringLen(name) as ::core::ffi::c_int,
        );
    }

    (*locator).status = saxlocator_callback_result(locator, hr);
}

unsafe extern "C" fn saxreader_string_append_bstr(locator: *mut saxlocator, buffer: *mut string_buffer, str: *mut BSTR) {
    saxreader_string_append(locator, buffer, *str as *const WCHAR, SysStringLen(*str));
    SysFreeString(*str);
    *str = core::ptr::null_mut();
}

unsafe extern "C" fn saxreader_is_space(ch: WCHAR) -> bool {
    xml_is_space(ch)
}

unsafe extern "C" fn saxreader_skipspaces(locator: *mut saxlocator) -> bool {
    let mut length: size_t = 0;
    let mut ptr: *const WCHAR;

    if (*locator).status != S_OK {
        return false;
    }

    ptr = saxreader_get_ptr(locator);
    while saxreader_is_space(*ptr) {
        saxreader_skip(locator, 1);
        ptr = saxreader_get_ptr(locator);
        length = length.wrapping_add(1);
    }

    return length != 0;
}

unsafe extern "C" fn saxreader_skip_required_spaces(locator: *mut saxlocator) -> bool {
    let mut ret: bool;

    ret = saxreader_skipspaces(locator);
    if !ret {
        saxreader_set_error(locator, (E_SAX_MISSINGWHITESPACE) as HRESULT);
    }

    return ret;
}

unsafe extern "C" fn saxreader_is_quote(locator: *mut saxlocator) -> WCHAR {
    let mut ptr: *const WCHAR;

    if (*locator).status != S_OK {
        return 0;
    }

    ptr = saxreader_get_ptr(locator);
    if *ptr == '\'' as WCHAR || *ptr == '"' as WCHAR {
        return *ptr;
    }
    return 0;
}

unsafe extern "C" fn saxreader_parse_versioninfo(
    locator: *mut saxlocator,
    name: *const parsed_name,
    value: BSTR,
) {
    if wcscmp((*name).qname as *const wchar_t, RUSTCONV_WSTR_7C60158E705C.as_ptr()) != 0 {
        return saxreader_set_error(locator, (E_SAX_UNEXPECTED_ATTRIBUTE) as HRESULT);
    }

    if wcscmp(value as *const wchar_t, RUSTCONV_WSTR_D698E77C4A4C.as_ptr()) != 0 {
        return saxreader_set_error(locator, (E_SAX_INVALID_VERSION) as HRESULT);
    }

    SysFreeString((*(*locator).saxreader).xmldecl_version);
    (*(*locator).saxreader).xmldecl_version =
        saxreader_alloc_string(locator, RUSTCONV_WSTR_D698E77C4A4C.as_ptr());
}

unsafe extern "C" fn saxreader_switch_encoding(locator: *mut saxlocator, codepage: UINT) {
    (*locator).buffer.code_page = codepage;

    (*locator).buffer.utf16.written = 0;
    (*locator).buffer.switched_encoding = true;
    saxreader_convert_input(locator, true);
}

unsafe extern "C" fn saxreader_parse_encdecl(locator: *mut saxlocator, name: *const parsed_name, value: BSTR) {
    let mut codepage: UINT = 0;

    if wcscmp((*name).qname, RUSTCONV_WSTR_0015D8943C43.as_ptr()) != 0 {
        return saxreader_set_error(locator, (E_SAX_UNEXPECTED_ATTRIBUTE) as HRESULT);
    }

    SysFreeString((*(*locator).saxreader).xmldecl_encoding);
    (*(*locator).saxreader).xmldecl_encoding = saxreader_alloc_string(locator, value);

    /* Switch encoding only in UTF-8 -> mbtowc-able direction. */

    if (*locator).buffer.encoding == XML_ENCODING_UTF8 {
        if saxreader_get_encoding_codepage((*(*locator).saxreader).xmldecl_encoding, &mut codepage) {
            saxreader_switch_encoding(locator, codepage);
        } else if !saxreader_can_ignore_encoding((*(*locator).saxreader).xmldecl_encoding) {
            saxreader_set_error(locator, (E_SAX_INVALIDENCODING) as HRESULT);
        }
    }
}

unsafe extern "C" fn saxreader_parse_sddecl(locator: *mut saxlocator, name: *const parsed_name, value: BSTR) {
    if wcscmp((*name).qname as *const u16, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr()) != 0 {
        return saxreader_set_error(locator, (E_SAX_UNEXPECTED_ATTRIBUTE) as HRESULT);
    }

    SysFreeString((*(*locator).saxreader).xmldecl_standalone);
    (*(*locator).saxreader).xmldecl_standalone = core::ptr::null_mut();
    if wcscmp(value as *const u16, RUSTCONV_WSTR_6D1618CC9381.as_ptr()) == 0 || wcscmp(value as *const u16, RUSTCONV_WSTR_833AD7EF6992.as_ptr()) == 0 {
        (*(*locator).saxreader).xmldecl_standalone = saxreader_alloc_string(locator, value as *const u16);
    } else {
        saxreader_set_error(locator, (E_SAX_INVALID_STANDALONE) as HRESULT);
    }
}

unsafe extern "C" fn saxreader_is_basechar(mut ch: WCHAR) -> bool {
    return (ch as ::core::ffi::c_int >= 0x41 && ch as ::core::ffi::c_int <= 0x5a)
        || (ch as ::core::ffi::c_int >= 0x61 && ch as ::core::ffi::c_int <= 0x7a)
        || (ch as ::core::ffi::c_int >= 0xc0 && ch as ::core::ffi::c_int <= 0xd6)
        || (ch as ::core::ffi::c_int >= 0xd8 && ch as ::core::ffi::c_int <= 0xf6)
        || (ch as ::core::ffi::c_int >= 0xf8 && ch as ::core::ffi::c_int <= 0x131)
        || (ch as ::core::ffi::c_int >= 0x134 && ch as ::core::ffi::c_int <= 0x13e)
        || (ch as ::core::ffi::c_int >= 0x141 && ch as ::core::ffi::c_int <= 0x148)
        || (ch as ::core::ffi::c_int >= 0x14a && ch as ::core::ffi::c_int <= 0x17e)
        || (ch as ::core::ffi::c_int >= 0x180 && ch as ::core::ffi::c_int <= 0x1c3)
        || (ch as ::core::ffi::c_int >= 0x1cd && ch as ::core::ffi::c_int <= 0x1f0)
        || (ch as ::core::ffi::c_int >= 0x1f4 && ch as ::core::ffi::c_int <= 0x1f5)
        || (ch as ::core::ffi::c_int >= 0x1fa && ch as ::core::ffi::c_int <= 0x217)
        || (ch as ::core::ffi::c_int >= 0x250 && ch as ::core::ffi::c_int <= 0x2a8)
        || (ch as ::core::ffi::c_int >= 0x2bb && ch as ::core::ffi::c_int <= 0x2c1)
        || ch as ::core::ffi::c_int == 0x386
        || (ch as ::core::ffi::c_int >= 0x388 && ch as ::core::ffi::c_int <= 0x38a)
        || ch as ::core::ffi::c_int == 0x38c
        || (ch as ::core::ffi::c_int >= 0x38e && ch as ::core::ffi::c_int <= 0x3a1)
        || (ch as ::core::ffi::c_int >= 0x3a3 && ch as ::core::ffi::c_int <= 0x3ce)
        || (ch as ::core::ffi::c_int >= 0x3d0 && ch as ::core::ffi::c_int <= 0x3d6)
        || ch as ::core::ffi::c_int == 0x3da
        || ch as ::core::ffi::c_int == 0x3dc
        || ch as ::core::ffi::c_int == 0x3de
        || ch as ::core::ffi::c_int == 0x3e0
        || (ch as ::core::ffi::c_int >= 0x3e2 && ch as ::core::ffi::c_int <= 0x3f3)
        || (ch as ::core::ffi::c_int >= 0x401 && ch as ::core::ffi::c_int <= 0x40c)
        || (ch as ::core::ffi::c_int >= 0x40e && ch as ::core::ffi::c_int <= 0x44f)
        || (ch as ::core::ffi::c_int >= 0x451 && ch as ::core::ffi::c_int <= 0x45c)
        || (ch as ::core::ffi::c_int >= 0x45e && ch as ::core::ffi::c_int <= 0x481)
        || (ch as ::core::ffi::c_int >= 0x490 && ch as ::core::ffi::c_int <= 0x4c4)
        || (ch as ::core::ffi::c_int >= 0x4c7 && ch as ::core::ffi::c_int <= 0x4c8)
        || (ch as ::core::ffi::c_int >= 0x4cb && ch as ::core::ffi::c_int <= 0x4cc)
        || (ch as ::core::ffi::c_int >= 0x4d0 && ch as ::core::ffi::c_int <= 0x4eb)
        || (ch as ::core::ffi::c_int >= 0x4ee && ch as ::core::ffi::c_int <= 0x4f5)
        || (ch as ::core::ffi::c_int >= 0x4f8 && ch as ::core::ffi::c_int <= 0x4f9)
        || (ch as ::core::ffi::c_int >= 0x531 && ch as ::core::ffi::c_int <= 0x556)
        || ch as ::core::ffi::c_int == 0x559
        || (ch as ::core::ffi::c_int >= 0x561 && ch as ::core::ffi::c_int <= 0x586)
        || (ch as ::core::ffi::c_int >= 0x5d0 && ch as ::core::ffi::c_int <= 0x5ea)
        || (ch as ::core::ffi::c_int >= 0x5f0 && ch as ::core::ffi::c_int <= 0x5f2)
        || (ch as ::core::ffi::c_int >= 0x621 && ch as ::core::ffi::c_int <= 0x63a)
        || (ch as ::core::ffi::c_int >= 0x641 && ch as ::core::ffi::c_int <= 0x64a)
        || (ch as ::core::ffi::c_int >= 0x671 && ch as ::core::ffi::c_int <= 0x6b7)
        || (ch as ::core::ffi::c_int >= 0x6ba && ch as ::core::ffi::c_int <= 0x6be)
        || (ch as ::core::ffi::c_int >= 0x6c0 && ch as ::core::ffi::c_int <= 0x6ce)
        || (ch as ::core::ffi::c_int >= 0x6d0 && ch as ::core::ffi::c_int <= 0x6d3)
        || ch as ::core::ffi::c_int == 0x6d5
        || (ch as ::core::ffi::c_int >= 0x6e5 && ch as ::core::ffi::c_int <= 0x6e6)
        || (ch as ::core::ffi::c_int >= 0x905 && ch as ::core::ffi::c_int <= 0x939)
        || ch as ::core::ffi::c_int == 0x93d
        || (ch as ::core::ffi::c_int >= 0x958 && ch as ::core::ffi::c_int <= 0x961)
        || (ch as ::core::ffi::c_int >= 0x985 && ch as ::core::ffi::c_int <= 0x98c)
        || (ch as ::core::ffi::c_int >= 0x98f && ch as ::core::ffi::c_int <= 0x990)
        || (ch as ::core::ffi::c_int >= 0x993 && ch as ::core::ffi::c_int <= 0x9a8)
        || (ch as ::core::ffi::c_int >= 0x9aa && ch as ::core::ffi::c_int <= 0x9b0)
        || ch as ::core::ffi::c_int == 0x9b2
        || (ch as ::core::ffi::c_int >= 0x9b6 && ch as ::core::ffi::c_int <= 0x9b9)
        || (ch as ::core::ffi::c_int >= 0x9dc && ch as ::core::ffi::c_int <= 0x9dd)
        || (ch as ::core::ffi::c_int >= 0x9df && ch as ::core::ffi::c_int <= 0x9e1)
        || (ch as ::core::ffi::c_int >= 0x9f0 && ch as ::core::ffi::c_int <= 0x9f1)
        || (ch as ::core::ffi::c_int >= 0xa05 && ch as ::core::ffi::c_int <= 0xa0a)
        || (ch as ::core::ffi::c_int >= 0xa0f && ch as ::core::ffi::c_int <= 0xa10)
        || (ch as ::core::ffi::c_int >= 0xa13 && ch as ::core::ffi::c_int <= 0xa28)
        || (ch as ::core::ffi::c_int >= 0xa2a && ch as ::core::ffi::c_int <= 0xa30)
        || (ch as ::core::ffi::c_int >= 0xa32 && ch as ::core::ffi::c_int <= 0xa33)
        || (ch as ::core::ffi::c_int >= 0xa35 && ch as ::core::ffi::c_int <= 0xa36)
        || (ch as ::core::ffi::c_int >= 0xa38 && ch as ::core::ffi::c_int <= 0xa39)
        || (ch as ::core::ffi::c_int >= 0xa59 && ch as ::core::ffi::c_int <= 0xa5c)
        || ch as ::core::ffi::c_int == 0xa5e
        || (ch as ::core::ffi::c_int >= 0xa72 && ch as ::core::ffi::c_int <= 0xa74)
        || (ch as ::core::ffi::c_int >= 0xa85 && ch as ::core::ffi::c_int <= 0xa8b)
        || ch as ::core::ffi::c_int == 0xa8d
        || (ch as ::core::ffi::c_int >= 0xa8f && ch as ::core::ffi::c_int <= 0xa91)
        || (ch as ::core::ffi::c_int >= 0xa93 && ch as ::core::ffi::c_int <= 0xaa8)
        || (ch as ::core::ffi::c_int >= 0xaaa && ch as ::core::ffi::c_int <= 0xab0)
        || (ch as ::core::ffi::c_int >= 0xab2 && ch as ::core::ffi::c_int <= 0xab3)
        || (ch as ::core::ffi::c_int >= 0xab5 && ch as ::core::ffi::c_int <= 0xab9)
        || ch as ::core::ffi::c_int == 0xabd
        || ch as ::core::ffi::c_int == 0xae0
        || (ch as ::core::ffi::c_int >= 0xb05 && ch as ::core::ffi::c_int <= 0xb0c)
        || (ch as ::core::ffi::c_int >= 0xb0f && ch as ::core::ffi::c_int <= 0xb10)
        || (ch as ::core::ffi::c_int >= 0xb13 && ch as ::core::ffi::c_int <= 0xb28)
        || (ch as ::core::ffi::c_int >= 0xb2a && ch as ::core::ffi::c_int <= 0xb30)
        || (ch as ::core::ffi::c_int >= 0xb32 && ch as ::core::ffi::c_int <= 0xb33)
        || (ch as ::core::ffi::c_int >= 0xb36 && ch as ::core::ffi::c_int <= 0xb39)
        || ch as ::core::ffi::c_int == 0xb3d
        || (ch as ::core::ffi::c_int >= 0xb5c && ch as ::core::ffi::c_int <= 0xb5d)
        || (ch as ::core::ffi::c_int >= 0xb5f && ch as ::core::ffi::c_int <= 0xb61)
        || (ch as ::core::ffi::c_int >= 0xb85 && ch as ::core::ffi::c_int <= 0xb8a)
        || (ch as ::core::ffi::c_int >= 0xb8e && ch as ::core::ffi::c_int <= 0xb90)
        || (ch as ::core::ffi::c_int >= 0xb92 && ch as ::core::ffi::c_int <= 0xb95)
        || (ch as ::core::ffi::c_int >= 0xb99 && ch as ::core::ffi::c_int <= 0xb9a)
        || ch as ::core::ffi::c_int == 0xb9c
        || (ch as ::core::ffi::c_int >= 0xb9e && ch as ::core::ffi::c_int <= 0xb9f)
        || (ch as ::core::ffi::c_int >= 0xba3 && ch as ::core::ffi::c_int <= 0xba4)
        || (ch as ::core::ffi::c_int >= 0xba8 && ch as ::core::ffi::c_int <= 0xbaa)
        || (ch as ::core::ffi::c_int >= 0xbae && ch as ::core::ffi::c_int <= 0xbb5)
        || (ch as ::core::ffi::c_int >= 0xbb7 && ch as ::core::ffi::c_int <= 0xbb9)
        || (ch as ::core::ffi::c_int >= 0xc05 && ch as ::core::ffi::c_int <= 0xc0c)
        || (ch as ::core::ffi::c_int >= 0xc0e && ch as ::core::ffi::c_int <= 0xc10)
        || (ch as ::core::ffi::c_int >= 0xc12 && ch as ::core::ffi::c_int <= 0xc28)
        || (ch as ::core::ffi::c_int >= 0xc2a && ch as ::core::ffi::c_int <= 0xc33)
        || (ch as ::core::ffi::c_int >= 0xc35 && ch as ::core::ffi::c_int <= 0xc39)
        || (ch as ::core::ffi::c_int >= 0xc60 && ch as ::core::ffi::c_int <= 0xc61)
        || (ch as ::core::ffi::c_int >= 0xc85 && ch as ::core::ffi::c_int <= 0xc8c)
        || (ch as ::core::ffi::c_int >= 0xc8e && ch as ::core::ffi::c_int <= 0xc90)
        || (ch as ::core::ffi::c_int >= 0xc92 && ch as ::core::ffi::c_int <= 0xca8)
        || (ch as ::core::ffi::c_int >= 0xcaa && ch as ::core::ffi::c_int <= 0xcb3)
        || (ch as ::core::ffi::c_int >= 0xcb5 && ch as ::core::ffi::c_int <= 0xcb9)
        || ch as ::core::ffi::c_int == 0xcde
        || (ch as ::core::ffi::c_int >= 0xce0 && ch as ::core::ffi::c_int <= 0xce1)
        || (ch as ::core::ffi::c_int >= 0xd05 && ch as ::core::ffi::c_int <= 0xd0c)
        || (ch as ::core::ffi::c_int >= 0xd0e && ch as ::core::ffi::c_int <= 0xd10)
        || (ch as ::core::ffi::c_int >= 0xd12 && ch as ::core::ffi::c_int <= 0xd28)
        || (ch as ::core::ffi::c_int >= 0xd2a && ch as ::core::ffi::c_int <= 0xd39)
        || (ch as ::core::ffi::c_int >= 0xd60 && ch as ::core::ffi::c_int <= 0xd61)
        || (ch as ::core::ffi::c_int >= 0xe01 && ch as ::core::ffi::c_int <= 0xe2e)
        || ch as ::core::ffi::c_int == 0xe30
        || (ch as ::core::ffi::c_int >= 0xe32 && ch as ::core::ffi::c_int <= 0xe33)
        || (ch as ::core::ffi::c_int >= 0xe40 && ch as ::core::ffi::c_int <= 0xe45)
        || (ch as ::core::ffi::c_int >= 0xe81 && ch as ::core::ffi::c_int <= 0xe82)
        || ch as ::core::ffi::c_int == 0xe84
        || (ch as ::core::ffi::c_int >= 0xe87 && ch as ::core::ffi::c_int <= 0xe88)
        || ch as ::core::ffi::c_int == 0xe8a
        || ch as ::core::ffi::c_int == 0xe8d
        || (ch as ::core::ffi::c_int >= 0xe94 && ch as ::core::ffi::c_int <= 0xe97)
        || (ch as ::core::ffi::c_int >= 0xe99 && ch as ::core::ffi::c_int <= 0xe9f)
        || (ch as ::core::ffi::c_int >= 0xea1 && ch as ::core::ffi::c_int <= 0xea3)
        || ch as ::core::ffi::c_int == 0xea5
        || ch as ::core::ffi::c_int == 0xea7
        || (ch as ::core::ffi::c_int >= 0xeaa && ch as ::core::ffi::c_int <= 0xeab)
        || (ch as ::core::ffi::c_int >= 0xead && ch as ::core::ffi::c_int <= 0xeae)
        || ch as ::core::ffi::c_int == 0xeb0
        || (ch as ::core::ffi::c_int >= 0xeb2 && ch as ::core::ffi::c_int <= 0xeb3)
        || ch as ::core::ffi::c_int == 0xebd
        || (ch as ::core::ffi::c_int >= 0xec0 && ch as ::core::ffi::c_int <= 0xec4)
        || (ch as ::core::ffi::c_int >= 0xf40 && ch as ::core::ffi::c_int <= 0xf47)
        || (ch as ::core::ffi::c_int >= 0xf49 && ch as ::core::ffi::c_int <= 0xf69)
        || (ch as ::core::ffi::c_int >= 0x10a0 && ch as ::core::ffi::c_int <= 0x10c5)
        || (ch as ::core::ffi::c_int >= 0x10d0 && ch as ::core::ffi::c_int <= 0x10f6)
        || ch as ::core::ffi::c_int == 0x1100
        || (ch as ::core::ffi::c_int >= 0x1102 && ch as ::core::ffi::c_int <= 0x1103)
        || (ch as ::core::ffi::c_int >= 0x1105 && ch as ::core::ffi::c_int <= 0x1107)
        || ch as ::core::ffi::c_int == 0x1109
        || (ch as ::core::ffi::c_int >= 0x110b && ch as ::core::ffi::c_int <= 0x110c)
        || (ch as ::core::ffi::c_int >= 0x110e && ch as ::core::ffi::c_int <= 0x1112)
        || ch as ::core::ffi::c_int == 0x113c
        || ch as ::core::ffi::c_int == 0x113e
        || ch as ::core::ffi::c_int == 0x1140
        || ch as ::core::ffi::c_int == 0x114c
        || ch as ::core::ffi::c_int == 0x114e
        || ch as ::core::ffi::c_int == 0x1150
        || (ch as ::core::ffi::c_int >= 0x1154 && ch as ::core::ffi::c_int <= 0x1155)
        || ch as ::core::ffi::c_int == 0x1159
        || (ch as ::core::ffi::c_int >= 0x115f && ch as ::core::ffi::c_int <= 0x1161)
        || ch as ::core::ffi::c_int == 0x1163
        || ch as ::core::ffi::c_int == 0x1165
        || ch as ::core::ffi::c_int == 0x1167
        || ch as ::core::ffi::c_int == 0x1169
        || (ch as ::core::ffi::c_int >= 0x116d && ch as ::core::ffi::c_int <= 0x116e)
        || (ch as ::core::ffi::c_int >= 0x1172 && ch as ::core::ffi::c_int <= 0x1173)
        || ch as ::core::ffi::c_int == 0x1175
        || ch as ::core::ffi::c_int == 0x119e
        || ch as ::core::ffi::c_int == 0x11a8
        || ch as ::core::ffi::c_int == 0x11ab
        || (ch as ::core::ffi::c_int >= 0x11ae && ch as ::core::ffi::c_int <= 0x11af)
        || (ch as ::core::ffi::c_int >= 0x11b7 && ch as ::core::ffi::c_int <= 0x11b8)
        || ch as ::core::ffi::c_int == 0x11ba
        || (ch as ::core::ffi::c_int >= 0x11bc && ch as ::core::ffi::c_int <= 0x11c2)
        || ch as ::core::ffi::c_int == 0x11eb
        || ch as ::core::ffi::c_int == 0x11f0
        || ch as ::core::ffi::c_int == 0x11f9
        || (ch as ::core::ffi::c_int >= 0x1e00 && ch as ::core::ffi::c_int <= 0x1e9b)
        || (ch as ::core::ffi::c_int >= 0x1ea0 && ch as ::core::ffi::c_int <= 0x1ef9)
        || (ch as ::core::ffi::c_int >= 0x1f00 && ch as ::core::ffi::c_int <= 0x1f15)
        || (ch as ::core::ffi::c_int >= 0x1f18 && ch as ::core::ffi::c_int <= 0x1f1d)
        || (ch as ::core::ffi::c_int >= 0x1f20 && ch as ::core::ffi::c_int <= 0x1f45)
        || (ch as ::core::ffi::c_int >= 0x1f48 && ch as ::core::ffi::c_int <= 0x1f4d)
        || (ch as ::core::ffi::c_int >= 0x1f50 && ch as ::core::ffi::c_int <= 0x1f57)
        || ch as ::core::ffi::c_int == 0x1f59
        || ch as ::core::ffi::c_int == 0x1f5b
        || ch as ::core::ffi::c_int == 0x1f5d
        || (ch as ::core::ffi::c_int >= 0x1f5f && ch as ::core::ffi::c_int <= 0x1f7d)
        || (ch as ::core::ffi::c_int >= 0x1f80 && ch as ::core::ffi::c_int <= 0x1fb4)
        || (ch as ::core::ffi::c_int >= 0x1fb6 && ch as ::core::ffi::c_int <= 0x1fbc)
        || ch as ::core::ffi::c_int == 0x1fbe
        || (ch as ::core::ffi::c_int >= 0x1fc2 && ch as ::core::ffi::c_int <= 0x1fc4)
        || (ch as ::core::ffi::c_int >= 0x1fc6 && ch as ::core::ffi::c_int <= 0x1fcc)
        || (ch as ::core::ffi::c_int >= 0x1fd0 && ch as ::core::ffi::c_int <= 0x1fd3)
        || (ch as ::core::ffi::c_int >= 0x1fd6 && ch as ::core::ffi::c_int <= 0x1fdb)
        || (ch as ::core::ffi::c_int >= 0x1fe0 && ch as ::core::ffi::c_int <= 0x1fec)
        || (ch as ::core::ffi::c_int >= 0x1ff2 && ch as ::core::ffi::c_int <= 0x1ff4)
        || (ch as ::core::ffi::c_int >= 0x1ff6 && ch as ::core::ffi::c_int <= 0x1ffc)
        || ch as ::core::ffi::c_int == 0x2126
        || (ch as ::core::ffi::c_int >= 0x212a && ch as ::core::ffi::c_int <= 0x212b)
        || ch as ::core::ffi::c_int == 0x212e
        || (ch as ::core::ffi::c_int >= 0x2180 && ch as ::core::ffi::c_int <= 0x2182)
        || (ch as ::core::ffi::c_int >= 0x3041 && ch as ::core::ffi::c_int <= 0x3094)
        || (ch as ::core::ffi::c_int >= 0x30a1 && ch as ::core::ffi::c_int <= 0x30fa)
        || (ch as ::core::ffi::c_int >= 0x3105 && ch as ::core::ffi::c_int <= 0x312c)
        || (ch as ::core::ffi::c_int >= 0xac00 && ch as ::core::ffi::c_int <= 0xd7a3);
}

unsafe extern "C" fn saxreader_is_ideographic(ch: WCHAR) -> bool {
    return (ch >= 0x4e00 && ch <= 0x9fa5) || ch == 0x3007
        || (ch >= 0x3021 && ch <= 0x3029);
}

unsafe extern "C" fn saxreader_is_letter(ch: WCHAR) -> bool {
    return saxreader_is_basechar(ch) || saxreader_is_ideographic(ch);
}

unsafe extern "C" fn saxreader_is_combiningchar(ch: WCHAR) -> bool {
    return (ch >= 0x300 && ch <= 0x345) || (ch >= 0x360 && ch <= 0x361)
            || (ch >= 0x483 && ch <= 0x486) || (ch >= 0x591 && ch <= 0x5a1) || ch == 0x670
            || (ch >= 0x6d6 && ch <= 0x6e4) || (ch >= 0x6e7 && ch <= 0x6e8)
            || (ch >= 0x6ea && ch <= 0x6ed) || (ch >= 0x901 && ch <= 0x903) || ch == 0x93c
            || (ch >= 0x93e && ch <= 0x94d) || (ch >= 0x951 && ch <= 0x954)
            || (ch >= 0x962 && ch <= 0x963) || (ch >= 0x981 && ch <= 0x983) || ch == 0x9bc
            || (ch >= 0x9be && ch <= 0x9bf) || (ch >= 0x9c0 && ch <= 0x9c4)
            || (ch >= 0x9c7 && ch <= 0x9c8) || (ch >= 0x9cb && ch <= 0x9cd) || ch == 0x9d7
            || (ch >= 0x9e2 && ch <= 0x9e3) || ch == 0xa02
            || ch == 0xa3c || (ch >= 0xa3e && ch <= 0xa42)
            || (ch >= 0xa47 && ch <= 0xa48) || (ch >= 0xa4b && ch <= 0xa4d)
            || (ch >= 0xa70 && ch <= 0xa71) || (ch >= 0xa81 && ch <= 0xa83)
            || ch == 0xabc || (ch >= 0xabe && ch <= 0xac5)
            || (ch >= 0xac7 && ch <= 0xac9) || (ch >= 0xacb && ch <= 0xacd)
            || (ch >= 0xb01 && ch <= 0xb03) || ch == 0xb3c || (ch >= 0xb3e && ch <= 0xb43)
            || (ch >= 0xb47 && ch <= 0xb48) || (ch >= 0xb4b && ch <= 0xb4d)
            || (ch >= 0xb56 && ch <= 0xb57) || (ch >= 0xb82 && ch <= 0xb83)
            || (ch >= 0xbbe && ch <= 0xbc2) || (ch >= 0xbc6 && ch <= 0xbc8)
            || (ch >= 0xbca && ch <= 0xbcd)
            || ch == 0xbd7 || (ch >= 0xc01 && ch <= 0xc03)
            || (ch >= 0xc3e && ch <= 0xc44) || (ch >= 0xc46 && ch <= 0xc48)
            || (ch >= 0xc4a && ch <= 0xc4d) || (ch >= 0xc55 && ch <= 0xc56)
            || (ch >= 0xc82 && ch <= 0xc83) || (ch >= 0xcbe && ch <= 0xcc4)
            || (ch >= 0xcc6 && ch <= 0xcc8) || (ch >= 0xcca && ch <= 0xccd)
            || (ch >= 0xcd5 && ch <= 0xcd6) || (ch >= 0xd02 && ch <= 0xd03)
            || (ch >= 0xd3e && ch <= 0xd43) || (ch >= 0xd46 && ch <= 0xd48)
            || (ch >= 0xd4a && ch <= 0xd4d) || ch == 0xd57 || ch == 0xe31
            || (ch >= 0xe34 && ch <= 0xe3a) || (ch >= 0xe47 && ch <= 0xe4e)
            || ch == 0xeb1 || (ch >= 0xeb4 && ch <= 0xeb9)
            || (ch >= 0xebb && ch <= 0xebc) || (ch >= 0xec8 && ch <= 0xecd)
            || (ch >= 0xf18 && ch <= 0xf19) || ch == 0xf35 || ch == 0xf37 || ch == 0xf39
            || (ch >= 0xf3e && ch <= 0xf3f) || (ch >= 0xf71 && ch <= 0xf84)
            || (ch >= 0xf86 && ch <= 0xf8b) || (ch >= 0xf90 && ch <= 0xf95)
            || ch == 0xf97 || (ch >= 0xf99 && ch <= 0xfad)
            || (ch >= 0xfb1 && ch <= 0xfb7) || ch == 0xfb9 || (ch >= 0x20d0 && ch <= 0x20dc)
            || ch == 0x20e1 || (ch >= 0x302a && ch <= 0x302f)
            || ch == 0x3099 || ch == 0x309a;
}

unsafe extern "C" fn saxreader_is_digit(ch: WCHAR) -> bool {
    return (ch >= 0x30 && ch <= 0x39) || (ch >= 0x660 && ch <= 0x669)
            || (ch >= 0x6f0 && ch <= 0x6f9) || (ch >= 0x966 && ch <= 0x96f)
            || (ch >= 0x9e6 && ch <= 0x9ef) || (ch >= 0xa66 && ch <= 0xa6f)
            || (ch >= 0xae6 && ch <= 0xaef) || (ch >= 0xb66 && ch <= 0xb6f)
            || (ch >= 0xbe7 && ch <= 0xbef) || (ch >= 0xc66 && ch <= 0xc6f)
            || (ch >= 0xce6 && ch <= 0xcef) || (ch >= 0xd66 && ch <= 0xd6f)
            || (ch >= 0xe50 && ch <= 0xe59) || (ch >= 0xed0 && ch <= 0xed9)
            || (ch >= 0xf20 && ch <= 0xf29);
}

unsafe extern "C" fn saxreader_is_extender(ch: WCHAR) -> bool {
    return ch == 0xb7 || ch == 0x2d0 || ch == 0x2d1 || ch == 0x387 || ch == 0x640 || ch == 0xe46
        || ch == 0xec6 || ch == 0x3005 || (ch >= 0x3031 && ch <= 0x3035)
        || (ch >= 0x309d && ch <= 0x309e) || (ch >= 0x30fc && ch <= 0x30fe);
}

unsafe extern "C" fn saxreader_is_namechar(ch: WCHAR) -> bool {
    return saxreader_is_letter(ch)
        || saxreader_is_digit(ch)
        || ch == '.' as WCHAR
        || ch == '-' as WCHAR
        || ch == '_' as WCHAR
        || ch == ':' as WCHAR
        || saxreader_is_combiningchar(ch)
        || saxreader_is_extender(ch);
}
#[no_mangle]
pub unsafe extern "C" fn xml_is_ncnamechar(ch: WCHAR) -> bool {
    return saxreader_is_namechar(ch) && ch != ':' as WCHAR;
}

unsafe extern "C" fn saxreader_is_ncnamechar(ch: WCHAR) -> bool {
    xml_is_ncnamechar(ch)
}
#[no_mangle]
pub unsafe extern "C" fn xml_is_ncname_startchar(ch: WCHAR) -> bool {
    return saxreader_is_letter(ch) || ch == '_' as WCHAR;
}

unsafe extern "C" fn saxreader_is_ncname_startchar(c: WCHAR) -> bool {
    xml_is_ncname_startchar(c)
}

unsafe extern "C" fn saxreader_calloc(
    locator: *mut saxlocator,
    count: size_t,
    size: size_t,
) -> *mut core::ffi::c_void {
    let mut ret: *mut core::ffi::c_void = core::ptr::null_mut();

    if {
        ret = calloc((count) as _, (size) as _);
        ret.is_null()
    } {
        saxreader_set_error(locator, E_OUTOFMEMORY);
    }

    ret
}

unsafe extern "C" fn saxreader_parse_nmtoken(locator: *mut saxlocator, token: *mut BSTR) {
    let mut ch: WCHAR = *saxreader_get_ptr(locator);
    let mut ptr: *mut WCHAR;
    let mut len: UINT = 0;

    *token = core::ptr::null_mut();

    while saxreader_is_namechar(ch) {
        saxreader_skip(locator, 1);
        ch = *saxreader_get_ptr(locator);
        len += 1;
    }

    if len != 0 {
        ptr = saxreader_get_ptr(locator);
        *token = saxreader_alloc_stringlen(locator, ptr.offset(-(len as isize)), len);
    } else {
        saxreader_set_error(locator, (E_SAX_BADNAMECHAR) as HRESULT);
    }
}

unsafe extern "C" fn saxreader_parse_name_opt(locator: *mut saxlocator, no_colons: bool, name: *mut BSTR) {
    let mut ch: WCHAR = *saxreader_get_ptr(locator);
    let mut ptr: *mut WCHAR;
    let mut len: UINT;
    let mut col_count: UINT = 0;

    *name = core::ptr::null_mut();

    if !saxreader_is_letter(ch) && ch != '_' as WCHAR {
        saxreader_set_error(locator, (E_SAX_BADSTARTNAMECHAR) as HRESULT);
        return;
    }

    len = 0;
    while saxreader_is_namechar(ch) {
        if ch == ':' as WCHAR {
            col_count += 1;
        }
        saxreader_skip(locator, 1);
        ch = *saxreader_get_ptr(locator);
        len += 1;
    }

    if no_colons && col_count != 0 {
        saxreader_set_error(locator, (E_SAX_CONTAINSCOLON) as HRESULT);
    } else if col_count > 1 {
        saxreader_set_error(locator, (E_SAX_MULTIPLE_COLONS) as HRESULT);
    } else if len != 0 {
        ptr = saxreader_get_ptr(locator);
        *name = saxreader_alloc_stringlen(locator, ptr.offset(-(len as isize)), len);
    } else {
        saxreader_set_error(locator, (E_SAX_BADNAMECHAR) as HRESULT);
    }
}

unsafe extern "C" fn saxreader_parse_name(locator: *mut saxlocator, name: *mut BSTR) {
    saxreader_parse_name_opt(locator, false, name);
}

unsafe extern "C" fn saxreader_parse_name_strict(locator: *mut saxlocator, name: *mut BSTR) {
    saxreader_parse_name_opt(locator, true, name);
}

unsafe extern "C" fn saxreader_parse_ncname(locator: *mut saxlocator) -> BSTR {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut ch: WCHAR = 0;

    if (*locator).status != S_OK {
        return core::ptr::null_mut::<OLECHAR>();
    }

    ch = *saxreader_get_ptr(locator);
    if !saxreader_is_ncname_startchar(ch) {
        saxreader_set_error(locator, (E_SAX_BADSTARTNAMECHAR) as HRESULT);
        return core::ptr::null_mut::<OLECHAR>();
    }

    loop {
        saxreader_string_append(locator, &raw mut buffer, &raw mut ch, 1);
        saxreader_skip(locator, 1);
        ch = *saxreader_get_ptr(locator);
        if !(saxreader_is_ncnamechar(ch) && (*locator).status == S_OK) {
            break;
        }
    }

    saxreader_shrink(locator);

    return saxreader_string_to_bstr(locator, &raw mut buffer);
}

unsafe extern "C" fn saxreader_parse_qname(locator: *mut saxlocator, name: *mut parsed_name) {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut ncname: BSTR;

    memset(name as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<parsed_name>());

    ncname = saxreader_parse_ncname(locator);

    if saxreader_cmp(locator, RUSTCONV_WSTR_4D70F4A881C7.as_ptr()) {
        (*name).prefix = ncname;
        (*name).local = saxreader_parse_ncname(locator);
        if *saxreader_get_ptr(locator) as core::ffi::c_int == ':' as core::ffi::c_int {
            saxreader_set_error(locator, (E_SAX_MULTIPLE_COLONS) as HRESULT);
        }
    } else {
        (*name).local = ncname;
    }

    if !(*name).prefix.is_null() {
        saxreader_string_append(
            locator,
            &raw mut buffer,
            (*name).prefix as *const WCHAR,
            SysStringLen((*name).prefix) as UINT,
        );
        saxreader_string_append(
            locator,
            &raw mut buffer,
            RUSTCONV_WSTR_4D70F4A881C7.as_ptr(),
            1 as UINT,
        );
    }
    saxreader_string_append(
        locator,
        &raw mut buffer,
        (*name).local as *const WCHAR,
        SysStringLen((*name).local) as UINT,
    );
    (*name).qname = saxreader_string_to_bstr(locator, &raw mut buffer);
}

unsafe extern "C" fn validate_ncname(name: *const WCHAR) -> *const WCHAR {
    let mut p: *const WCHAR = name;
    let fresh16 = p;
    p = p.offset(1);
    if !saxreader_is_ncname_startchar(*fresh16) {
        return core::ptr::null::<WCHAR>();
    }
    while *p != 0 && *p != ':' as WCHAR {
        if !saxreader_is_ncnamechar(*p) {
            return core::ptr::null::<WCHAR>();
        }
        p = p.offset(1);
    }
    p
}
#[no_mangle]
pub unsafe extern "C" fn parser_is_valid_qualified_name(name: *const WCHAR) -> bool {
    let mut p: *const WCHAR;

    p = validate_ncname(name);
    if p.is_null() {
        return false;
    }

    if *p == ':' as WCHAR {
        p = p.add(1);
        p = validate_ncname(p);
    }

    !p.is_null() && *p == 0
}

unsafe extern "C" fn saxreader_new_element(
    locator: *mut saxlocator,
    name: *mut parsed_name,
) -> *mut element {
    let mut element: *mut element = core::ptr::null_mut();

    element = saxreader_calloc(
        locator,
        1 as usize,
        core::mem::size_of::<element>(),
    ) as *mut element;
    if element.is_null() {
        return core::ptr::null_mut();
    }
    list_add_head(
        core::ptr::addr_of_mut!((*locator).elements),
        core::ptr::addr_of_mut!((*element).entry),
    );

    (*element).name = *name;
    saxreader_clear_attributes(locator);

    element
}

unsafe extern "C" fn bstr_startswith(s: BSTR, prefix: *const WCHAR, length: UINT) -> bool {
    if SysStringLen(s) < length {
        return false;
    }
    return !(memcmp(
        s as *const core::ffi::c_void,
        prefix as *const core::ffi::c_void,
        (length as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) != 0);
}

unsafe extern "C" fn saxreader_get_namespace(locator: *mut saxlocator, prefix: BSTR) -> *const ns {
    let mut element: *mut element = ::core::ptr::null_mut::<element>();
    element = ((*locator).elements.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(element, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut element;
    while &raw mut (*element).entry != &raw mut (*locator).elements {
        let mut i: size_t = 0 as size_t;
        while i < (*element).ns.count {
            if bstr_equal((*(*element).ns.entries.offset(i as isize)).prefix, prefix) != false {
                return (*element).ns.entries.offset(i as isize) as *mut ns;
            }
            i = i.wrapping_add(1);
        }
        element = ((*element).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(element, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut element;
    }
    return ::core::ptr::null::<ns>();
}

unsafe extern "C" fn saxreader_add_namespace(
    locator: *mut saxlocator,
    element: *mut element,
    prefix: BSTR,
    uri: BSTR,
) {
    let mut ns: *mut ns = core::ptr::null_mut::<ns>();

    if bstr_startswith(prefix, RUSTCONV_WSTR_415A7A584334.as_ptr(), 3) != false {
        return saxreader_set_error(locator, (E_SAX_RESERVEDNAMESPACE) as HRESULT);
    }

    if saxreader_array_reserve(
        locator,
        core::ptr::addr_of_mut!((*element).ns.entries) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*element).ns.capacity),
        (*element).ns.count + 1,
        core::mem::size_of::<ns>(),
    ) == false
    {
        return;
    }

    let idx = (*element).ns.count;
    (*element).ns.count += 1;
    ns = (*element).ns.entries.add(idx);
    (*ns).prefix = saxreader_alloc_string(locator, prefix);
    (*ns).uri = saxreader_alloc_string(locator, uri);
}

unsafe extern "C" fn saxreader_has_attribute(locator: *mut saxlocator, name: BSTR) -> bool {
    let mut i: size_t = 0;
    while i < (*locator).attributes.count {
        if bstr_equal((*(*locator).attributes.entries.offset(i as isize)).qname, name) {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

unsafe extern "C" fn saxreader_add_attribute(locator: *mut saxlocator, name: *const parsed_name, value: BSTR, nsdef: bool) {
    let mut attr: *mut attribute = core::ptr::null_mut::<attribute>();
    if nsdef && ((*(*locator).saxreader).features as u32 & NamespacePrefixes as u32) == 0 {
        return;
    }
    if saxreader_has_attribute(locator, (*name).qname) {
        return saxreader_set_error(locator, (E_SAX_DUPLICATEATTRIBUTE) as HRESULT);
    }
    if !saxreader_array_reserve(
        locator,
        &raw mut (*locator).attributes.entries as *mut *mut core::ffi::c_void,
        &raw mut (*locator).attributes.capacity,
        (*locator).attributes.count.wrapping_add(1 as size_t),
        core::mem::size_of::<attribute>() as size_t,
    ) {
        return;
    }
    let idx = (*locator).attributes.count;
    (*locator).attributes.count = (*locator).attributes.count.wrapping_add(1);
    attr = (*locator).attributes.entries.offset(idx as isize);
    (*attr).prefix = if !(*name).prefix.is_null() {
        saxreader_alloc_string(locator, (*name).prefix)
    } else {
        core::ptr::null_mut()
    };
    (*attr).local = saxreader_alloc_string(
        locator,
        if nsdef { RUSTCONV_WSTR_96A296D224F2.as_ptr() } else { (*name).local },
    );
    (*attr).qname = saxreader_alloc_string(locator, (*name).qname);
    (*attr).value = saxreader_alloc_string(locator, value);
    (*attr).nsdef = nsdef;
}

unsafe extern "C" fn saxreader_add_default_attributes(
    locator: *mut saxlocator,
    element: *mut element,
) {
    let mut decl: *mut attlist_decl;

    if (*locator).dtd.is_null() {
        return;
    }

    decl = ((*(*locator).dtd).attr_decls.next as *mut u8)
        .offset(-(core::mem::offset_of!(attlist_decl, entry) as isize))
        as *mut attlist_decl;
    while &raw mut (*decl).entry != &raw mut (*(*locator).dtd).attr_decls {
        if bstr_equal((*decl).name, (*element).name.qname) != false {
            let mut i: size_t = 0;
            while i < (*decl).count {
                let attr: *const attlist_attr = (*decl).attributes.add(i) as *const attlist_attr;

                if (*attr).value.is_null() {
                    i += 1;
                    continue;
                }

                if saxreader_has_attribute(locator, (*attr).name.qname) == false {
                    saxreader_add_attribute(
                        locator,
                        &raw const (*attr).name,
                        (*attr).value,
                        false,
                    );
                }
                i += 1;
            }
        }
        decl = ((*decl).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(attlist_decl, entry) as isize))
            as *mut attlist_decl;
    }
}

unsafe extern "C" fn saxreader_set_element_uri(locator: *mut saxlocator, element: *mut element) {
    let mut attr: *mut attribute;
    let mut ns: *const ns;

    if !(*element).name.prefix.is_null() {
        ns = saxreader_get_namespace(locator, (*element).name.prefix);
        if ns.is_null() {
            return saxreader_set_error(locator, (E_SAX_UNDECLAREDPREFIX) as HRESULT);
        }
        (*element).uri = (*ns).uri;
    } else {
        ns = saxreader_get_namespace(locator, (*(*locator).saxreader).empty_bstr);
        if !ns.is_null() {
            (*element).uri = (*ns).uri;
        }
    }

    let mut i: size_t = 0;
    while i < (*locator).attributes.count {
        attr = (*locator).attributes.entries.add(i) as *mut attribute;

        if (*attr).nsdef {
            (*attr).uri = (*locator).strings.xmlns_uri;
        } else if (*attr).prefix.is_null() {
            (*attr).uri = (*locator).strings.null_uri;
        } else if wcscmp((*attr).prefix as *const u16, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0 {
            (*attr).uri = (*locator).strings.xml_uri;
        } else {
            ns = saxreader_get_namespace(locator, (*attr).prefix);
            if ns.is_null() {
                return saxreader_set_error(locator, (E_SAX_UNDECLAREDPREFIX) as HRESULT);
            } else {
                (*attr).uri = (*ns).uri;
            }
        }
        saxreader_free_bstr(core::ptr::addr_of_mut!((*attr).prefix));
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn saxreader_is_char(mut ch: UINT32) -> bool {
    return ch == 0x9
        || ch == 0xa
        || ch == 0xd
        || ch >= 0x20 && ch <= 0xd7ff
        || ch >= 0xe000 && ch <= 0xfffd
        || ch >= 0x10000 && ch <= 0x10ffff;
}

unsafe extern "C" fn saxreader_parse_charref(
    locator: *mut saxlocator,
    buffer: *mut string_buffer,
    position: *mut text_position,
) {
    let mut u16: [WCHAR; 3] = [0; 3];
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len: u32;
    let mut ch: UINT32 = 0 as UINT32;

    /* Skip &# */
    saxreader_skip(locator, 2);
    *position = (*locator).buffer.position;

    ptr = saxreader_get_ptr(locator);

    /* hex char or decimal */
    if *ptr as i32 == 'x' as i32 {
        saxreader_skip(locator, 1);
        ptr = saxreader_get_ptr(locator);

        while *ptr as i32 != ';' as i32 {
            if *ptr as i32 >= '0' as i32 && *ptr as i32 <= '9' as i32 {
                ch = ch
                    .wrapping_mul(16 as UINT32)
                    .wrapping_add(*ptr as UINT32)
                    .wrapping_sub('0' as UINT32);
            } else if *ptr as i32 >= 'a' as i32 && *ptr as i32 <= 'f' as i32 {
                ch = ch
                    .wrapping_mul(16 as UINT32)
                    .wrapping_add(*ptr as UINT32)
                    .wrapping_sub('a' as UINT32)
                    .wrapping_add(10 as UINT32);
            } else if *ptr as i32 >= 'A' as i32 && *ptr as i32 <= 'F' as i32 {
                ch = ch
                    .wrapping_mul(16 as UINT32)
                    .wrapping_add(*ptr as UINT32)
                    .wrapping_sub('A' as UINT32)
                    .wrapping_add(10 as UINT32);
            } else {
                return saxreader_set_error(locator, (E_SAX_BADCHARINENTREF) as HRESULT);
            }

            if ch > 0x10ffff as UINT32 {
                return saxreader_set_error(locator, (E_SAX_INVALID_UNICODE) as HRESULT);
            }

            saxreader_skip(locator, 1);
            ptr = saxreader_get_ptr(locator);
        }
    } else {
        while *ptr as i32 != ';' as i32 {
            if !(*ptr as i32 >= '0' as i32 && *ptr as i32 <= '9' as i32) {
                return saxreader_set_error(locator, (E_SAX_BADCHARINENTREF) as HRESULT);
            }

            ch = ch
                .wrapping_mul(10 as UINT32)
                .wrapping_add(*ptr as UINT32)
                .wrapping_sub('0' as UINT32);
            saxreader_skip(locator, 1);
            ptr = saxreader_get_ptr(locator);

            if ch > 0x10ffff as UINT32 {
                return saxreader_set_error(locator, (E_SAX_INVALID_UNICODE) as HRESULT);
            }
        }
    }
    /* For the closing ';' */
    saxreader_skip(locator, 1);

    if !saxreader_is_char(ch) {
        return saxreader_set_error(locator, (E_SAX_INVALID_UNICODE) as HRESULT);
    }

    len = saxreader_convert_u32_to_u16(ch, u16.as_mut_ptr());
    saxreader_string_append(locator, buffer, u16.as_mut_ptr(), len as UINT);
}

unsafe extern "C" fn saxreader_get_entity(locator: *mut saxlocator, name: BSTR) -> *mut entity_decl {
    let mut entity: *mut entity_decl;

    if name.is_null() {
        return core::ptr::null_mut();
    }

    if !(*locator).dtd.is_null() {
        // LIST_FOR_EACH_ENTRY(entity, &locator->dtd->entities, struct entity_decl, entry)
        let head: *mut list = core::ptr::addr_of_mut!((*(*locator).dtd).entities);
        entity = CONTAINING_RECORD!((*head).next, entity_decl, entry);
        while core::ptr::addr_of_mut!((*entity).entry) != head {
            if bstr_equal((*entity).name, name) != false {
                return entity;
            }
            entity = CONTAINING_RECORD!((*entity).entry.next, entity_decl, entry);
        }
    }

    core::ptr::null_mut()
}

unsafe extern "C" fn saxreader_get_predefined_entity(mut name: BSTR) -> *const WCHAR {
    if wcscmp(name as *const wchar_t, RUSTCONV_WSTR_B37E30E838DA.as_ptr() as *const wchar_t) == 0 {
        return RUSTCONV_WSTR_01AE8BCA3FED.as_ptr();
    }
    if wcscmp(name as *const wchar_t, RUSTCONV_WSTR_5A51EC5BB943.as_ptr() as *const wchar_t) == 0 {
        return RUSTCONV_WSTR_621293836CAF.as_ptr();
    }
    if wcscmp(name as *const wchar_t, RUSTCONV_WSTR_F57DA2F3C856.as_ptr() as *const wchar_t) == 0 {
        return RUSTCONV_WSTR_FA802ED35611.as_ptr();
    }
    if wcscmp(name as *const wchar_t, RUSTCONV_WSTR_4B0AFDDF86F4.as_ptr() as *const wchar_t) == 0 {
        return RUSTCONV_WSTR_977D1A863CF9.as_ptr();
    }
    if wcscmp(name as *const wchar_t, RUSTCONV_WSTR_61DB000D4293.as_ptr() as *const wchar_t) == 0 {
        return RUSTCONV_WSTR_1B9334FEECE6.as_ptr();
    }
    return core::ptr::null::<WCHAR>();
}

unsafe extern "C" fn saxreader_stringify_entity(locator: *mut saxlocator, buffer: *mut string_buffer, name: BSTR) {
    let mut entity: *mut entity_decl = core::ptr::null_mut::<entity_decl>();
    let mut value: *const WCHAR = core::ptr::null::<WCHAR>();
    value = saxreader_get_predefined_entity(name);
    if !value.is_null() {
        return saxreader_string_append(locator, buffer, value, 1 as UINT);
    }
    entity = saxreader_get_entity(locator, name);
    if entity.is_null() {
        return saxreader_set_error(locator, E_SAX_UNDEFINEDREF as HRESULT);
    }
    if (*entity).visited {
        return saxreader_set_error(locator, E_SAX_INFINITEREFLOOP as HRESULT);
    }
    let mut i: size_t = 0 as size_t;
    while i < (*entity).content.count && (*locator).status == S_OK as HRESULT {
        let part: *const entity_part = (*entity).content.parts.offset(i as isize) as *mut entity_part;
        if (*part).reference {
            (*entity).visited = true;
            saxreader_stringify_entity(locator, buffer, (*part).value);
            (*entity).visited = false;
        } else {
            saxreader_string_append(
                locator,
                buffer,
                (*part).value as *const WCHAR,
                SysStringLen((*part).value) as UINT,
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn saxreader_parse_attvalue(locator: *mut saxlocator) -> BSTR {
    let mut buffer: string_buffer = string_buffer {
        data: ::core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut quote: [WCHAR; 2] = [0; 2];
    let mut ch: WCHAR = 0;
    let mut normalized: bool;
    let mut name: BSTR = core::mem::zeroed();

    quote[0] = saxreader_is_quote(locator);
    if quote[0] == 0 {
        saxreader_set_error(locator, (E_SAX_MISSINGQUOTE) as HRESULT);
        return core::ptr::null_mut();
    }
    saxreader_skip(locator, 1);

    /* All references are resolved */

    while (*locator).status == S_OK {
        if saxreader_cmp(locator, quote.as_mut_ptr()) {
            break;
        }

        if saxreader_cmp(locator, RUSTCONV_WSTR_621293836CAF.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_BADCHARINSTRING) as HRESULT);
            break;
        }

        if saxreader_peek(locator, RUSTCONV_WSTR_C0E7FA9CFB06.as_ptr(), 2) {
            saxreader_parse_charref(locator, &mut buffer, &mut position);
        } else if saxreader_peek(locator, RUSTCONV_WSTR_01AE8BCA3FED.as_ptr(), 1) {
            /* Skip '&' */
            saxreader_skip(locator, 1);

            saxreader_parse_name(locator, &mut name);
            if saxreader_cmp(locator, RUSTCONV_WSTR_C53F1704ADF8.as_ptr()) {
                saxreader_stringify_entity(locator, &mut buffer, name);
            } else {
                saxreader_set_error(locator, (E_SAX_INVALID_UNICODE) as HRESULT);
            }
            SysFreeString(name);
        } else {
            normalized = false;
            if (*(*locator).saxreader).features & NormalizeAttributeValues != 0 {
                if saxreader_cmp(locator, RUSTCONV_WSTR_80E09B2F645F.as_ptr())
                    || saxreader_cmp(locator, RUSTCONV_WSTR_43C66C260828.as_ptr())
                    || saxreader_cmp(locator, RUSTCONV_WSTR_075DE2B906DB.as_ptr())
                    || saxreader_cmp(locator, RUSTCONV_WSTR_9F076B7EB7FD.as_ptr())
                {
                    saxreader_string_append(locator, &mut buffer, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(), 1);
                    normalized = true;
                }
            } else {
                /* Potentially could happen on read */
                if saxreader_cmp(locator, RUSTCONV_WSTR_80E09B2F645F.as_ptr()) {
                    saxreader_string_append(locator, &mut buffer, RUSTCONV_WSTR_075DE2B906DB.as_ptr(), 1);
                    normalized = true;
                }
            }

            if !normalized {
                ch = *saxreader_get_ptr_noread(locator);
                if ch == 0 {
                    saxreader_set_error(locator, (E_SAX_BADCHARINSTRING) as HRESULT);
                    break;
                }
                saxreader_string_append(locator, &mut buffer, &mut ch, 1);
                saxreader_skip(locator, 1);
            }
        }
    }

    if (*locator).status != S_OK {
        return core::ptr::null_mut();
    }

    saxreader_string_to_bstr(locator, &mut buffer)
}

unsafe extern "C" fn saxreader_add_namespace_attribute(
    locator: *mut saxlocator,
    element: *mut element,
    name: *mut parsed_name,
    value: BSTR,
) -> bool {
    if !(*name).prefix.is_null()
        && wcscmp((*name).prefix as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0
    {
        saxreader_add_namespace(locator, element, (*name).local, value);
    } else if (*name).prefix.is_null()
        && !(*name).local.is_null()
        && wcscmp((*name).local as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0
    {
        saxreader_add_namespace(locator, element, (*(*locator).saxreader).empty_bstr, value);
    } else {
        return false;
    }

    true
}

unsafe extern "C" fn saxreader_parse_attribute(locator: *mut saxlocator, element: *mut element) {
    let mut name: parsed_name = parsed_name {
        prefix: core::ptr::null_mut::<OLECHAR>(),
        local: core::ptr::null_mut::<OLECHAR>(),
        qname: core::ptr::null_mut::<OLECHAR>(),
    };
    let mut value: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ns: bool;

    saxreader_parse_qname(locator, &mut name);
    saxreader_skipspaces(locator);
    if !(saxreader_cmp(locator, RUSTCONV_WSTR_4B4C91EDBEEC.as_ptr()) != false) {
        saxreader_set_error(locator, (E_SAX_MISSINGEQUALS) as HRESULT);
    }
    saxreader_skipspaces(locator);
    value = saxreader_parse_attvalue(locator);

    ns = saxreader_add_namespace_attribute(locator, element, &mut name, value);
    saxreader_add_attribute(locator, &mut name, value, ns);

    saxreader_free_name(&mut name);
    SysFreeString(value);
}

unsafe extern "C" fn saxreader_parse_xmldecl_attribute(
    locator: *mut saxlocator,
    name: *mut parsed_name,
) -> BSTR {
    let mut value: BSTR;

    saxreader_parse_qname(locator, name);
    saxreader_skipspaces(locator);
    if !saxreader_cmp(locator, RUSTCONV_WSTR_4B4C91EDBEEC.as_ptr()) {
        saxreader_set_error(locator, (E_SAX_MISSINGEQUALS) as HRESULT);
    }
    saxreader_skipspaces(locator);
    value = saxreader_parse_attvalue(locator);

    return value;
}

unsafe extern "C" fn saxreader_parse_xmldecl(locator: *mut saxlocator) {
    let mut name: parsed_name = parsed_name {
        prefix: core::ptr::null_mut::<OLECHAR>(),
        local: core::ptr::null_mut::<OLECHAR>(),
        qname: core::ptr::null_mut::<OLECHAR>(),
    };
    let mut done: bool = false;
    let mut value: BSTR;
    let mut ch: WCHAR;

    saxreader_more(locator);

    ch = saxreader_get_char(locator, 5);
    if !saxreader_peek(locator, RUSTCONV_WSTR_4B05070FDA90.as_ptr(), 5) || !saxreader_is_space(ch) {
        return;
    }
    saxreader_skip(locator, 5);
    saxreader_skipspaces(locator);

    value = saxreader_parse_xmldecl_attribute(locator, &raw mut name);
    saxreader_parse_versioninfo(locator, &raw mut name, value);
    saxreader_free_name(&raw mut name);
    SysFreeString(value);

    saxreader_skipspaces(locator);
    if saxreader_cmp(locator, RUSTCONV_WSTR_79F036CF0D9B.as_ptr()) {
        return;
    }

    while !done && (*locator).status == S_OK {
        value = saxreader_parse_xmldecl_attribute(locator, &raw mut name);

        if wcscmp(name.qname as *const wchar_t, RUSTCONV_WSTR_0015D8943C43.as_ptr() as *const wchar_t) == 0 {
            saxreader_parse_encdecl(locator, &raw mut name, value);
        } else if wcscmp(name.qname as *const wchar_t, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr() as *const wchar_t) == 0 {
            saxreader_parse_sddecl(locator, &raw mut name, value);
            done = true;
        } else {
            saxreader_set_error(locator, (E_SAX_UNEXPECTED_ATTRIBUTE) as HRESULT);
            continue;
        }

        saxreader_free_name(&raw mut name);
        SysFreeString(value);

        saxreader_skipspaces(locator);
        if saxreader_cmp(locator, RUSTCONV_WSTR_79F036CF0D9B.as_ptr()) {
            return;
        }
    }

    saxreader_skipspaces(locator);
    if !saxreader_cmp(locator, RUSTCONV_WSTR_79F036CF0D9B.as_ptr()) {
        saxreader_set_error(locator, (E_SAX_BAD_XMLDECL) as HRESULT);
    }
}

unsafe extern "C" fn saxreader_reorder_attributes(locator: *mut saxlocator) {
    let mut count: size_t;
    let mut i: size_t;
    let mut idx: size_t;

    if (*(*locator).saxreader).version < MSXML4 {
        return;
    }
    if (*(*locator).saxreader).features & Namespaces == 0 {
        return;
    }

    count = (*locator).attributes.count;
    (*locator).attributes.map =
        saxreader_calloc(locator, count, core::mem::size_of::<size_t>()) as *mut size_t;
    if (*locator).attributes.map.is_null() {
        return;
    }

    /* Regular attributes first, then namespace definitions. */

    i = 0;
    idx = 0;
    while i < count {
        if (*(*locator).attributes.entries.offset(i as isize)).nsdef {
            i += 1;
            continue;
        }
        *(*locator).attributes.map.offset(idx as isize) = i;
        idx += 1;
        i += 1;
    }

    i = 0;
    while i < count {
        if !(*(*locator).attributes.entries.offset(i as isize)).nsdef {
            i += 1;
            continue;
        }
        *(*locator).attributes.map.offset(idx as isize) = i;
        idx += 1;
        i += 1;
    }
}

unsafe extern "C" fn saxreader_parse_starttag(locator: *mut saxlocator) {
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut empty_element: bool = false;
    let mut element: *mut element = core::ptr::null_mut();
    let mut name: parsed_name = parsed_name {
        prefix: core::ptr::null_mut(),
        local: core::ptr::null_mut(),
        qname: core::ptr::null_mut(),
    };

    if !saxreader_cmp(locator, RUSTCONV_WSTR_621293836CAF.as_ptr()) {
        return saxreader_set_error(locator, (E_SAX_INVALIDATROOTLEVEL) as HRESULT);
    }

    saxreader_parse_qname(locator, &mut name);

    if bstr_startswith(name.prefix, RUSTCONV_WSTR_415A7A584334.as_ptr(), 3) {
        saxreader_free_name(&mut name);
        return saxreader_set_error(locator, (E_SAX_RESERVEDNAMESPACE) as HRESULT);
    }

    element = saxreader_new_element(locator, &mut name);
    if element.is_null() {
        saxreader_free_name(&mut name);
        return;
    }

    while (*locator).status == S_OK {
        saxreader_skipspaces(locator);

        if saxreader_cmp(locator, RUSTCONV_WSTR_71FD03B0C186.as_ptr()) {
            empty_element = true;
            position = (*locator).buffer.position;
            break;
        }

        if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
            position = (*locator).buffer.position;
            break;
        }

        saxreader_parse_attribute(locator, element);
    }

    /* Append default attributes from DTD. */
    saxreader_add_default_attributes(locator, element);

    saxreader_reorder_attributes(locator);

    /* The 0x00757269 /* 'uri' */ string pointers are reused from the namespace stacks.
       Namespace definitions can appear after attributes that are using them,
       so we have to reiterate after all attributes were parsed. */
    saxreader_set_element_uri(locator, element);

    saxlocator_start_element(locator, &mut position, element, empty_element);
    if empty_element {
        saxlocator_end_element(locator, &mut position, element, true);
        list_remove(&mut (*element).entry);
        saxreader_free_element(element);
    }
}

unsafe extern "C" fn saxreader_parse_endtag(locator: *mut saxlocator) {
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut element: *mut element = core::ptr::null_mut::<element>();
    let mut name: parsed_name = parsed_name {
        prefix: core::ptr::null_mut::<OLECHAR>(),
        local: core::ptr::null_mut::<OLECHAR>(),
        qname: core::ptr::null_mut::<OLECHAR>(),
    };
    let mut hr: HRESULT = S_OK;

    /* Skip '</' */
    saxreader_skip(locator, 2);
    position = (*locator).buffer.position;

    saxreader_parse_qname(locator, &mut name);
    saxreader_skipspaces(locator);

    if !saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
        hr = (E_SAX_UNCLOSEDENDTAG) as HRESULT;
    } else if list_empty(&mut (*locator).elements) != 0 {
        hr = (E_SAX_UNEXPECTEDENDTAG) as HRESULT;
    }

    if hr >= 0 {
        element = (list_head(&mut (*locator).elements) as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(element, entry) as isize))
            as *mut element;

        if wcscmp((*element).name.qname, name.qname) == 0 {
            saxlocator_end_element(locator, &mut position, element, false);
        } else {
            hr = (E_SAX_ENDTAGMISMATCH) as HRESULT;
        }

        list_remove(&mut (*element).entry);
        saxreader_free_element(element);
    }

    saxreader_free_name(&mut name);
    saxreader_set_error(locator, hr);
}

unsafe extern "C" fn saxreader_is_xml_pi(name: BSTR) -> bool {
    if SysStringLen(name) != 3 as UINT {
        return false;
    }
    (*name.offset(0 as isize) == 'x' as WCHAR
        || *name.offset(0 as isize) == 'X' as WCHAR)
        && (*name.offset(1 as isize) == 'm' as WCHAR
            || *name.offset(1 as isize) == 'M' as WCHAR)
        && (*name.offset(2 as isize) == 'l' as WCHAR
            || *name.offset(2 as isize) == 'L' as WCHAR)
}

unsafe extern "C" fn saxreader_parse_pi(mut locator: *mut saxlocator) {
    let mut buffer: string_buffer = string_buffer {
        data: ::core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut target: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut chars: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut ch: WCHAR = 0;

    saxreader_skip(locator, 2);
    saxreader_parse_name_strict(locator, &raw mut target);

    if saxreader_is_xml_pi(target) {
        SysFreeString(target);
        return saxreader_set_error(locator, (E_SAX_PIDECLSYNTAX) as HRESULT);
    }

    saxreader_skipspaces(locator);
    position = (*locator).buffer.position;

    ch = *saxreader_get_ptr_noread(locator);
    while ch as ::core::ffi::c_int != 0 && (*locator).status == S_OK {
        if saxreader_cmp(
            locator,
            RUSTCONV_WSTR_79F036CF0D9B.as_ptr(),
        ) {
            chars = saxreader_string_to_bstr(locator, &raw mut buffer);

            saxlocator_pi(locator, &raw mut position, target, chars);

            SysFreeString(target);
            SysFreeString(chars);

            return;
        }

        if (*(*locator).saxreader).features as ::core::ffi::c_uint
            & NormalizeLineBreaks as ::core::ffi::c_int as ::core::ffi::c_uint
            != 0
            && (saxreader_cmp(locator, RUSTCONV_WSTR_80E09B2F645F.as_ptr()) as ::core::ffi::c_int != 0
                || saxreader_cmp(locator, RUSTCONV_WSTR_43C66C260828.as_ptr()) as ::core::ffi::c_int != 0)
        {
            saxreader_string_append(
                locator,
                &raw mut buffer,
                RUSTCONV_WSTR_075DE2B906DB.as_ptr(),
                1,
            );
        } else {
            saxreader_string_append(locator, &raw mut buffer, &raw mut ch, 1);
            saxreader_skip(locator, 1);
        }
        ch = *saxreader_get_ptr_noread(locator);
    }

    free(buffer.data as *mut ::core::ffi::c_void);
    SysFreeString(target);
    saxreader_set_error(locator, (E_SAX_UNCLOSEDPI) as HRESULT);
}

unsafe extern "C" fn saxreader_parse_comment(locator: *mut saxlocator) {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut chars: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ch: WCHAR = 0;

    /* Skip <!-- */
    saxreader_skip(locator, 4);
    position = (*locator).buffer.position;

    ch = *saxreader_get_ptr_noread(locator);
    while ch as core::ffi::c_int != 0 && (*locator).status == S_OK {
        if saxreader_cmp(locator, RUSTCONV_WSTR_4A633A0962CC.as_ptr()) {
            chars = saxreader_string_to_bstr(locator, &raw mut buffer);
            saxlocator_comment(locator, &raw mut position, chars);
            SysFreeString(chars);
            return;
        } else if saxreader_cmp(locator, RUSTCONV_WSTR_61CB68DF8E13.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_COMMENTSYNTAX) as HRESULT);
            break;
        } else {
            if (*(*locator).saxreader).features as core::ffi::c_uint
                & 1 as core::ffi::c_uint
                != 0
                && (saxreader_cmp(locator, RUSTCONV_WSTR_80E09B2F645F.as_ptr()) as core::ffi::c_int != 0
                    || saxreader_cmp(locator, RUSTCONV_WSTR_43C66C260828.as_ptr()) as core::ffi::c_int != 0)
            {
                saxreader_string_append(locator, &raw mut buffer, RUSTCONV_WSTR_075DE2B906DB.as_ptr(), 1);
            } else {
                saxreader_string_append(locator, &raw mut buffer, &raw mut ch, 1);
                saxreader_skip(locator, 1);
            }
        }

        ch = *saxreader_get_ptr_noread(locator);
    }

    free(buffer.data as *mut core::ffi::c_void);
    saxreader_set_error(locator, (E_SAX_UNEXPECTED_EOF) as HRESULT);
}

unsafe extern "C" fn saxreader_predefined_entity(
    locator: *mut saxlocator,
    position: *const text_position,
    name: BSTR,
) -> bool {
    let mut value: *const WCHAR;
    let mut str: BSTR;

    if (*locator).status != S_OK {
        return false;
    }

    value = saxreader_get_predefined_entity(name);
    if value.is_null() {
        return false;
    }

    str = SysAllocString(value);
    saxlocator_characters(locator, position, str);
    SysFreeString(str);

    true
}

unsafe extern "C" fn saxreader_push_entity(
    locator: *mut saxlocator,
    position: *const text_position,
    entity: *mut entity_decl,
) {
    let buffer: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let needed: ULONG = SysStringLen((*entity).value) as ULONG;
    let mut dst: *mut ::core::ffi::c_void;
    let mut src: *mut ::core::ffi::c_void;
    let mut size: size_t;

    if (*entity).visited {
        return saxreader_set_error(locator, (E_SAX_INFINITEREFLOOP) as HRESULT);
    }

    /* Squeeze entity value at current input position. Empty entities are valid. */
    if needed != 0 {
        if !saxreader_array_reserve(
            locator,
            &raw mut (*buffer).data as *mut *mut ::core::ffi::c_void,
            &raw mut (*buffer).allocated,
            (*buffer).written + (needed as size_t) * ::core::mem::size_of::<WCHAR>(),
            ::core::mem::size_of::<::core::ffi::c_char>(), /* C: sizeof(*buffer->data) */
        ) {
            return saxreader_set_error(locator, E_OUTOFMEMORY);
        }

        if (*buffer).written > (*buffer).cur * ::core::mem::size_of::<WCHAR>() {
            dst = ((*buffer).data as *mut WCHAR)
                .add((*buffer).cur + needed as usize) as *mut ::core::ffi::c_void;
            src = ((*buffer).data as *mut WCHAR).add((*buffer).cur) as *mut ::core::ffi::c_void;
            size = (*buffer).written - (*buffer).cur * ::core::mem::size_of::<WCHAR>();
            memmove(dst, src, size);
        }

        dst = ((*buffer).data as *mut WCHAR).add((*buffer).cur) as *mut ::core::ffi::c_void;
        src = (*entity).value as *mut ::core::ffi::c_void;
        size = (needed as size_t) * ::core::mem::size_of::<WCHAR>();
        memcpy(dst, src, size);

        (*buffer).written += (needed as size_t) * ::core::mem::size_of::<WCHAR>();
    }

    (*entity).visited = true;
    (*entity).remaining = needed as size_t;
    (*entity).position = *position;

    /* Recursive referencing is explicitly detected, making sure that entities could only be linked once. */
    list_add_head(&raw mut (*locator).buffer.entities, &raw mut (*entity).input_entry);

    saxlocator_start_entity(locator, &raw mut (*entity).position, (*entity).name);
}

unsafe extern "C" fn saxreader_parse_reference(mut locator: *mut saxlocator) {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut entity: *mut entity_decl = core::ptr::null_mut::<entity_decl>();
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();

    if saxreader_peek(
        locator,
        RUSTCONV_WSTR_C0E7FA9CFB06.as_ptr(),
        2,
    ) != false
    {
        saxreader_parse_charref(locator, &raw mut buffer, &raw mut position);
        str = saxreader_string_to_bstr(locator, &raw mut buffer);
        saxlocator_characters(locator, &raw mut position, str);
    } else {
        /* Skip '&' */
        saxreader_skip(locator, 1);
        position = (*locator).buffer.position;

        saxreader_parse_name(locator, &raw mut str);
        if saxreader_cmp(locator, RUSTCONV_WSTR_C53F1704ADF8.as_ptr()) == false {
            saxreader_set_error(locator, (E_SAX_MISSINGSEMICOLON) as HRESULT);
        }

        if saxreader_predefined_entity(locator, &raw mut position, str) == false {
            entity = saxreader_get_entity(locator, str);
            if !entity.is_null() {
                if (*entity).unparsed {
                    saxreader_set_error(locator, (E_SAX_UNPARSEDENTITYREF) as HRESULT);
                } else if *(*entity).value != 0 {
                    saxreader_push_entity(locator, &raw mut position, entity);
                } else {
                    saxlocator_skipped_entity(locator, &raw mut position, (*entity).name);
                }
            } else {
                saxlocator_skipped_entity(locator, &raw mut position, str);
            }
        }
    }
    SysFreeString(str);
}

unsafe extern "C" fn saxreader_parse_characters(locator: *mut saxlocator, ctxt: *mut chardata_context) {
    let mut chars: BSTR;

    /* Normalize line breaks */
    if (*ctxt).ch as i32 == '\r' as i32 {
        let mut move_position: bool = false;

        saxreader_skip(locator, 1);
        (*ctxt).ch = *saxreader_get_ptr_noread(locator);
        if (*ctxt).ch as i32 == '\n' as i32 {
            saxreader_skip(locator, 1);
        } else if (*ctxt).ch as i32 != '\r' as i32 {
            move_position = true;
        }

        saxreader_string_append(locator, &raw mut (*ctxt).buffer, RUSTCONV_WSTR_075DE2B906DB.as_ptr(), 1);
        chars = saxreader_string_to_bstr(locator, &raw mut (*ctxt).buffer);

        saxlocator_characters(locator, &raw mut (*ctxt).position, chars);
        SysFreeString(chars);

        saxreader_shrink(locator);

        if move_position {
            (*ctxt).position = (*locator).buffer.position;
        } else {
            (*ctxt).position.column += ((*locator).buffer.consumed.wrapping_sub((*ctxt).count)) as i32;
        }

        (*ctxt).count = (*locator).buffer.consumed;
    } else {
        saxreader_string_append(locator, &raw mut (*ctxt).buffer, &raw mut (*ctxt).ch, 1);
        saxreader_skip(locator, 1);
    }

    (*ctxt).ch = *saxreader_get_ptr(locator);
}

unsafe extern "C" fn saxreader_parse_characters_newparser(locator: *mut saxlocator, ctxt: *mut chardata_context) {
    let mut chars: BSTR;

    /* Normalize line breaks */
    if (*ctxt).ch as i32 == '\r' as i32 {
        let mut move_position: bool = false;

        saxreader_skip(locator, 1);
        (*ctxt).ch = *saxreader_get_ptr_noread(locator);
        if (*ctxt).ch as i32 == '\n' as i32 {
            saxreader_skip(locator, 1);
        } else if (*ctxt).ch as i32 != '\r' as i32 {
            move_position = true;
        }

        /* Flush current block first, then new line separately */
        chars = saxreader_string_to_bstr(locator, &raw mut (*ctxt).buffer);
        saxlocator_characters(locator, &raw mut (*ctxt).position, chars);
        SysFreeString(chars);

        saxreader_shrink(locator);

        (*ctxt).position = (*locator).buffer.position;
        (*ctxt).position.column = 0;
        saxreader_string_append(locator, &raw mut (*ctxt).buffer, RUSTCONV_WSTR_075DE2B906DB.as_ptr(), 1);
        chars = saxreader_string_to_bstr(locator, &raw mut (*ctxt).buffer);
        saxlocator_characters(locator, &raw mut (*ctxt).position, chars);
        SysFreeString(chars);

        if move_position {
            (*ctxt).position = (*locator).buffer.position;
        } else {
            (*ctxt).position.column += ((*locator).buffer.consumed - (*ctxt).count) as i32;
        }

        (*ctxt).count = (*locator).buffer.consumed;
    } else {
        saxreader_string_append(locator, &raw mut (*ctxt).buffer, &raw mut (*ctxt).ch, 1);
        saxreader_skip(locator, 1);
    }

    (*ctxt).ch = *saxreader_get_ptr(locator);
}

unsafe extern "C" fn saxreader_parse_chardata(locator: *mut saxlocator) {
    let mut context: chardata_context = chardata_context {
        buffer: string_buffer {
            data: core::ptr::null_mut::<WCHAR>(),
            count: 0,
            capacity: 0,
        },
        position: text_position { line: 0, column: 0 },
        count: 0,
        ch: 0,
    };
    let mut chars: BSTR;

    context.position = (*locator).buffer.position;
    context.count = (*locator).buffer.consumed;
    context.ch = *saxreader_get_ptr(locator);

    while context.ch != 0 {
        if saxreader_cmp(locator, RUSTCONV_WSTR_F5411BD97DAA.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_INVALID_CDATACLOSINGTAG) as HRESULT);
            break;
        }

        if context.ch as core::ffi::c_int == '&' as i32
            || context.ch as core::ffi::c_int == '<' as i32
        {
            if context.buffer.count != 0 {
                if (*(*locator).saxreader).version as core::ffi::c_uint
                    >= MSXML4 as core::ffi::c_uint
                {
                    context.position.line = (*locator).buffer.position.line;
                    context.position.column = (*locator).buffer.position.column;
                }

                chars = saxreader_string_to_bstr(locator, &raw mut context.buffer);
                saxlocator_characters(locator, &raw mut context.position, chars);
                SysFreeString(chars);
            } else {
                free(context.buffer.data as *mut core::ffi::c_void);
            }
            return;
        }

        if (*(*locator).saxreader).features as core::ffi::c_uint
            & NormalizeLineBreaks as core::ffi::c_uint
            != 0
        {
            if (*(*locator).saxreader).version as core::ffi::c_uint
                >= MSXML4 as core::ffi::c_uint
            {
                saxreader_parse_characters_newparser(locator, &raw mut context);
            } else {
                saxreader_parse_characters(locator, &raw mut context);
            }
        } else {
            saxreader_string_append(
                locator,
                &raw mut context.buffer,
                &raw mut context.ch,
                1 as UINT,
            );
            saxreader_skip(locator, 1 as core::ffi::c_int);
            context.ch = *saxreader_get_ptr(locator);
        }
    }

    free(context.buffer.data as *mut core::ffi::c_void);
    saxreader_set_error(locator, E_SAX_UNEXPECTED_EOF as HRESULT);
}
unsafe extern "C" fn saxreader_parse_cdata(locator: *mut saxlocator) {
    let mut context: chardata_context = chardata_context {
        buffer: string_buffer {
            data: core::ptr::null_mut::<WCHAR>(),
            count: 0,
            capacity: 0,
        },
        position: text_position { line: 0, column: 0 },
        count: 0,
        ch: 0,
    };
    let mut chars: BSTR = core::ptr::null_mut::<OLECHAR>();

    /* Skip <![CDATA[ */
    saxreader_skip(locator, 9);

    context.position = (*locator).buffer.position;
    context.count = (*locator).buffer.consumed;
    context.ch = *saxreader_get_ptr(locator);

    saxlocator_start_cdata(locator, &mut context.position);

    while context.ch != 0 && (*locator).status == S_OK {
        if saxreader_cmp(locator, RUSTCONV_WSTR_F5411BD97DAA.as_ptr()) {
            /* Point to closing '>' */
            if (*(*locator).saxreader).version >= MSXML4 {
                context.position.line = (*locator).buffer.position.line;
                context.position.column = (*locator).buffer.position.column - 1;
            }

            chars = saxreader_string_to_bstr(locator, &mut context.buffer);
            saxlocator_characters(locator, &mut context.position, chars);
            SysFreeString(chars);

            return saxlocator_end_cdata(locator, &mut context.position);
        }

        if (*(*locator).saxreader).features & NormalizeLineBreaks != 0 {
            if (*(*locator).saxreader).version >= MSXML4 {
                saxreader_parse_characters_newparser(locator, &mut context);
            } else {
                saxreader_parse_characters(locator, &mut context);
            }
        } else {
            saxreader_string_append(locator, &mut context.buffer, &mut context.ch, 1);
            saxreader_skip(locator, 1);
            context.ch = *saxreader_get_ptr(locator);
        }
    }

    free(context.buffer.data as *mut core::ffi::c_void);
    saxreader_set_error(locator, (E_SAX_UNCLOSEDCDATA) as HRESULT);
}

unsafe extern "C" fn saxreader_new_element_content(
    locator: *mut saxlocator,
    name: *mut BSTR,
    type_: element_content_type,
) -> *mut element_content {
    let mut ret: *mut element_content;

    if (*locator).status != S_OK {
        saxreader_free_bstr(name);
        return core::ptr::null_mut();
    }

    ret = calloc(1, (core::mem::size_of::<element_content>()) as _) as *mut element_content;
    if ret.is_null() {
        saxreader_free_bstr(name);
        saxreader_set_error(locator, E_OUTOFMEMORY);
        return core::ptr::null_mut();
    }

    if !name.is_null() {
        (*ret).name = *name;
        *name = core::ptr::null_mut();
    }
    (*ret).type_ = type_;
    (*ret).occurrence = ELEMENT_CONTENT_ONCE;

    ret
}

unsafe extern "C" fn saxreader_link_element_content_part(
    parent: *mut element_content,
    child: *mut element_content,
    left: bool,
) {
    if left {
        (*parent).left = child;
    } else {
        (*parent).right = child;
    }

    if !child.is_null() {
        (*child).parent = parent;
    }
}

unsafe extern "C" fn saxreader_parse_mixed_contentspec(locator: *mut saxlocator, decl: *mut element_decl) {
    let mut ret: *mut element_content = core::ptr::null_mut::<element_content>();
    let mut cur: *mut element_content = core::ptr::null_mut::<element_content>();
    let mut n: *mut element_content = core::ptr::null_mut::<element_content>();
    let mut left: *mut element_content = core::ptr::null_mut::<element_content>();
    let mut name: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ch: WCHAR = 0;

    saxreader_skipspaces(locator);
    if saxreader_cmp(locator, RUSTCONV_WSTR_4F2D892D6AF4.as_ptr()) {
        ret = saxreader_new_element_content(locator, core::ptr::null_mut::<BSTR>(), ELEMENT_CONTENT_PCDATA);
        if saxreader_cmp(locator, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) {
            (*ret).occurrence = ELEMENT_CONTENT_MULT;
        }
    } else {
        ch = *saxreader_get_ptr_noread(locator);
        if ch as core::ffi::c_int == '(' as i32 || ch as core::ffi::c_int == '|' as i32 {
            cur = saxreader_new_element_content(locator, core::ptr::null_mut::<BSTR>(), ELEMENT_CONTENT_PCDATA);
            ret = cur;
        }
        while ch as core::ffi::c_int == '|' as i32 && (*locator).status == S_OK {
            saxreader_skip(locator, 1);
            if !name.is_null() {
                n = saxreader_new_element_content(locator, core::ptr::null_mut::<BSTR>(), ELEMENT_CONTENT_OR);
                left = saxreader_new_element_content(locator, &raw mut name, ELEMENT_CONTENT_ELEMENT);
                saxreader_link_element_content_part(n, left, true);

                saxreader_link_element_content_part(cur, n, false);
                cur = n;
            } else {
                ret = saxreader_new_element_content(locator, core::ptr::null_mut::<BSTR>(), ELEMENT_CONTENT_OR);
                saxreader_link_element_content_part(ret, cur, true);
                cur = ret;
            }
            saxreader_skipspaces(locator);
            saxreader_parse_name(locator, &raw mut name);
            saxreader_skipspaces(locator);
            ch = *saxreader_get_ptr_noread(locator);
        }

        if !saxreader_cmp(locator, RUSTCONV_WSTR_4F2D892D6AF4.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_BADCHARINMIXEDMODEL) as HRESULT);
        } else if !saxreader_cmp(locator, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_MISSING_STAR) as HRESULT);
        }
        if !name.is_null() {
            (*cur).right = saxreader_new_element_content(locator, &raw mut name, ELEMENT_CONTENT_ELEMENT);
            if !(*cur).right.is_null() {
                (*(*cur).right).parent = cur;
            }
        }
        if !ret.is_null() {
            (*ret).occurrence = ELEMENT_CONTENT_MULT;
        }
    }

    if (*locator).status == S_OK {
        (*decl).content = ret;
        (*decl).type_ = ELEMENT_TYPE_MIXED;
    } else {
        if !ret.is_null() {
            saxreader_free_element_content(ret);
        }
        (*decl).type_ = ELEMENT_TYPE_UNDEFINED;
    }
}

unsafe extern "C" fn saxreader_parse_child_contentspec(locator: *mut saxlocator) -> *mut element_content {
    let mut ret: *mut element_content = core::ptr::null_mut::<element_content>();
    let mut name: BSTR = core::ptr::null_mut::<OLECHAR>();
    saxreader_skipspaces(locator);
    if saxreader_cmp(locator, RUSTCONV_WSTR_1A00F51F3029.as_ptr()) != false {
        ret = saxreader_parse_children_contentspec(locator);
        saxreader_skipspaces(locator);
    } else {
        saxreader_parse_name(locator, &raw mut name);
        ret = saxreader_new_element_content(locator, &raw mut name, ELEMENT_CONTENT_ELEMENT);
        if ret.is_null() {
            return core::ptr::null_mut::<element_content>();
        }
        if saxreader_cmp(locator, RUSTCONV_WSTR_1B9E0FE7B740.as_ptr()) != false {
            (*ret).occurrence = ELEMENT_CONTENT_OPT;
        } else if saxreader_cmp(locator, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) != false {
            (*ret).occurrence = ELEMENT_CONTENT_MULT;
        } else if saxreader_cmp(locator, RUSTCONV_WSTR_7C9BF6A88AED.as_ptr()) != false {
            (*ret).occurrence = ELEMENT_CONTENT_PLUS;
        } else {
            (*ret).occurrence = ELEMENT_CONTENT_ONCE;
        }
    }
    saxreader_skipspaces(locator);
    return ret;
}

unsafe extern "C" fn saxreader_free_element_content_pair(
    c1: *mut element_content,
    c2: *mut element_content,
) -> *mut element_content {
    if !c1.is_null() && c1 != c2 {
        saxreader_free_element_content(c1);
    }
    if !c2.is_null() {
        saxreader_free_element_content(c2);
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn saxreader_parse_children_contentspec(locator: *mut saxlocator) -> *mut element_content {
    let mut ret: *mut element_content = core::ptr::null_mut();
    let mut cur: *mut element_content = core::ptr::null_mut();
    let mut last: *mut element_content = core::ptr::null_mut();
    let mut op: *mut element_content = core::ptr::null_mut();
    let mut ch: WCHAR;
    let mut sep: WCHAR = 0;

    if (*locator).status != S_OK {
        return core::ptr::null_mut();
    }

    cur = { ret = saxreader_parse_child_contentspec(locator); ret };
    if cur.is_null() {
        return core::ptr::null_mut();
    }

    ch = *saxreader_get_ptr(locator);
    while ch != ')' as WCHAR && (*locator).status == S_OK {
        if ch == ',' as WCHAR {
            if sep == 0 {
                sep = ch;
            } else if sep != ch {
                ret = saxreader_free_element_content_pair(last, ret);
                saxreader_set_error(locator, (E_SAX_INVALID_MODEL) as HRESULT);
                break;
            }

            saxreader_skip(locator, 1);
            op = saxreader_new_element_content(locator, core::ptr::null_mut(), ELEMENT_CONTENT_SEQ);
            if op.is_null() {
                ret = saxreader_free_element_content_pair(last, ret);
                break;
            }
            if last.is_null() {
                saxreader_link_element_content_part(op, ret, true);
                ret = op;
                cur = op;
            } else {
                saxreader_link_element_content_part(cur, op, false);
                saxreader_link_element_content_part(op, last, true);
                cur = op;
                last = core::ptr::null_mut();
            }
        } else if ch == '|' as WCHAR {
            if sep == 0 {
                sep = ch;
            } else if sep != ch {
                ret = saxreader_free_element_content_pair(last, ret);
                saxreader_set_error(locator, (E_SAX_INVALID_MODEL) as HRESULT);
                break;
            }
            saxreader_skip(locator, 1);

            op = saxreader_new_element_content(locator, core::ptr::null_mut(), ELEMENT_CONTENT_OR);
            if op.is_null() {
                ret = saxreader_free_element_content_pair(last, ret);
                break;
            }
            if last.is_null() {
                saxreader_link_element_content_part(op, ret, true);
                ret = op;
                cur = op;
            } else {
                saxreader_link_element_content_part(cur, op, false);
                saxreader_link_element_content_part(op, last, true);
                cur = op;
                last = core::ptr::null_mut();
            }
        } else {
            ret = saxreader_free_element_content_pair(last, ret);
            saxreader_set_error(locator, (E_SAX_INVALID_MODEL) as HRESULT);
            break;
        }

        last = saxreader_parse_child_contentspec(locator);
        if last.is_null() {
            ret = saxreader_free_element_content(ret);
            break;
        }

        ch = *saxreader_get_ptr(locator);
    }

    if ret.is_null() {
        return core::ptr::null_mut();
    }

    /* Closing ')' */
    saxreader_skip(locator, 1);

    if !cur.is_null() && !last.is_null() {
        saxreader_link_element_content_part(cur, last, false);
    }

    if saxreader_cmp(locator, RUSTCONV_WSTR_1B9E0FE7B740.as_ptr()) {
        if (*ret).occurrence == ELEMENT_CONTENT_PLUS
            || (*ret).occurrence == ELEMENT_CONTENT_MULT
        {
            (*ret).occurrence = ELEMENT_CONTENT_MULT;
        } else {
            (*ret).occurrence = ELEMENT_CONTENT_OPT;
        }
    } else if saxreader_cmp(locator, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) {
        (*ret).occurrence = ELEMENT_CONTENT_MULT;
    } else if saxreader_cmp(locator, RUSTCONV_WSTR_7C9BF6A88AED.as_ptr()) {
        if (*ret).occurrence == ELEMENT_CONTENT_PLUS
            || (*ret).occurrence == ELEMENT_CONTENT_MULT
        {
            (*ret).occurrence = ELEMENT_CONTENT_MULT;
        } else {
            (*ret).occurrence = ELEMENT_CONTENT_PLUS;
        }
    }

    ret
}

unsafe extern "C" fn saxreader_parse_contentspec(locator: *mut saxlocator, decl: *mut element_decl) {
    (*decl).content = core::ptr::null_mut();

    if saxreader_cmp(locator, RUSTCONV_WSTR_55347A6E16B1.as_ptr()) {
        (*decl).type_ = ELEMENT_TYPE_EMPTY;
    } else if saxreader_cmp(locator, RUSTCONV_WSTR_5E1D9BFF4231.as_ptr()) {
        (*decl).type_ = ELEMENT_TYPE_ANY;
    } else if saxreader_cmp(locator, RUSTCONV_WSTR_1A00F51F3029.as_ptr()) {
        saxreader_skipspaces(locator);

        if saxreader_cmp(locator, RUSTCONV_WSTR_05618546A330.as_ptr()) {
            return saxreader_parse_mixed_contentspec(locator, decl);
        } else {
            (*decl).content = saxreader_parse_children_contentspec(locator);
            (*decl).type_ = ELEMENT_TYPE_ELEMENT;
        }
    } else {
        saxreader_set_error(locator, (E_SAX_INVALID_MODEL) as HRESULT);
        (*decl).type_ = ELEMENT_TYPE_UNDEFINED;
    }
}

unsafe extern "C" fn saxreader_parse_elementdecl(locator: *mut saxlocator) {
    let mut decl: *mut element_decl = core::ptr::null_mut::<element_decl>();

    decl = saxreader_calloc(
        locator,
        1 as size_t,
        core::mem::size_of::<element_decl>() as size_t,
    ) as *mut element_decl;
    if decl.is_null() {
        return;
    }
    list_add_tail(
        core::ptr::addr_of_mut!((*(*locator).dtd).elements),
        core::ptr::addr_of_mut!((*decl).entry),
    );

    /* Skip <!ELEMENT */
    saxreader_skip(locator, 9 as i32);
    saxreader_skip_required_spaces(locator);
    saxreader_parse_name(locator, core::ptr::addr_of_mut!((*decl).name));
    saxreader_skip_required_spaces(locator);
    saxreader_parse_contentspec(locator, decl);
    saxreader_skipspaces(locator);
    if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
        saxlocator_elementdecl(locator, decl);
    } else {
        saxreader_set_error(locator, E_SAX_EXPECTINGTAGEND as u32 as HRESULT);
    }
}

unsafe extern "C" fn saxreader_is_pubidchar(ch: WCHAR) -> bool {
    return (ch == 0x20) || (ch == 0xd) || (ch == 0xa) ||
           (ch >= 'a' as WCHAR && ch <= 'z' as WCHAR) ||
           (ch >= 'A' as WCHAR && ch <= 'Z' as WCHAR) ||
           (ch >= '0' as WCHAR && ch <= '9' as WCHAR) ||
           (ch >= '-' as WCHAR && ch <= ';' as WCHAR) ||
           (ch == '=' as WCHAR) || (ch == '?' as WCHAR) ||
           (ch == '@' as WCHAR) || (ch == '!' as WCHAR) ||
           (ch == '#' as WCHAR) || (ch == '$' as WCHAR) || (ch == '%' as WCHAR) ||
           (ch == '_' as WCHAR);
}

unsafe extern "C" fn saxreader_parse_pubidliteral(mut locator: *mut saxlocator) -> BSTR {
    let mut buffer: string_buffer = string_buffer {
        data: ::core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut quote: WCHAR = 0;
    let mut ch: WCHAR = 0;
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();

    quote = saxreader_is_quote(locator);
    if quote == 0 {
        saxreader_set_error(locator, (E_SAX_MISSINGQUOTE) as HRESULT);
        return ::core::ptr::null_mut::<OLECHAR>();
    }

    saxreader_skip(locator, 1);
    saxreader_more(locator);

    ch = *saxreader_get_ptr_noread(locator);
    while saxreader_is_pubidchar(ch) as ::core::ffi::c_int != 0
        && ch as ::core::ffi::c_int != quote as ::core::ffi::c_int
    {
        saxreader_string_append(locator, &raw mut buffer, &raw mut ch, 1);
        saxreader_skip(locator, 1);
        ch = *saxreader_get_ptr_noread(locator);
    }

    if ch as ::core::ffi::c_int == quote as ::core::ffi::c_int {
        str = saxreader_string_to_bstr(locator, &raw mut buffer);
        /* Skip closing quote */
        saxreader_skip(locator, 1);
        return str;
    }

    free(buffer.data as *mut ::core::ffi::c_void);
    saxreader_set_error(locator, (E_SAX_EXPECTINGCLOSEQUOTE) as HRESULT);
    return ::core::ptr::null_mut::<OLECHAR>();
}

unsafe extern "C" fn saxreader_parse_systemliteral(locator: *mut saxlocator) -> BSTR {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut quote: WCHAR;
    let mut ch: WCHAR;

    quote = saxreader_is_quote(locator);
    if quote == 0 {
        saxreader_set_error(locator, (E_SAX_MISSINGQUOTE) as HRESULT);
        return core::ptr::null_mut();
    }

    saxreader_skip(locator, 1);
    saxreader_more(locator);

    ch = *saxreader_get_ptr_noread(locator);
    while ch != 0 {
        if ch == quote {
            saxreader_skip(locator, 1);
            return saxreader_string_to_bstr(locator, &mut buffer);
        }
        saxreader_string_append(locator, &mut buffer, &mut ch, 1);
        saxreader_skip(locator, 1);
        ch = *saxreader_get_ptr_noread(locator);
    }

    free(buffer.data as *mut core::ffi::c_void);
    saxreader_set_error(locator, (E_SAX_EXPECTINGCLOSEQUOTE) as HRESULT);
    core::ptr::null_mut()
}

unsafe extern "C" fn saxreader_parse_externalid(
    locator: *mut saxlocator,
    systemid: *mut BSTR,
    publicid: *mut BSTR,
    is_notation: bool,
) {
    *publicid = core::ptr::null_mut::<OLECHAR>();
    *systemid = *publicid;

    if saxreader_cmp(locator, RUSTCONV_WSTR_F9F36001AF87.as_ptr()) {
        if !saxreader_skip_required_spaces(locator) {
            return;
        }
        *systemid = saxreader_parse_systemliteral(locator);
    } else if saxreader_cmp(locator, RUSTCONV_WSTR_72C9C2A1E5D3.as_ptr()) {
        if !saxreader_skip_required_spaces(locator) {
            return;
        }
        *publicid = saxreader_parse_pubidliteral(locator);

        if is_notation {
            if !saxreader_skipspaces(locator) {
                return;
            }
            if ((saxreader_is_quote(locator)) == 0) {
                return;
            }
        } else if !saxreader_skip_required_spaces(locator) {
            SysFreeString(*publicid);
            *publicid = core::ptr::null_mut::<OLECHAR>();
            return;
        }

        *systemid = saxreader_parse_systemliteral(locator);
    }
}
unsafe extern "C" fn saxreader_parse_entityvalue_entityref(locator: *mut saxlocator, buffer: *mut string_buffer) {
    let mut ch: WCHAR;

    saxreader_string_append(locator, buffer, RUSTCONV_WSTR_01AE8BCA3FED.as_ptr() as *const WCHAR, 1);
    saxreader_skip(locator, 1);

    /* Check for empty name */
    ch = *saxreader_get_ptr_noread(locator);
    if !saxreader_is_namechar(ch) {
        saxreader_set_error(locator, (E_SAX_BADCHARINENTREF) as HRESULT);
    }

    while saxreader_is_namechar(ch) {
        saxreader_string_append(locator, buffer, &raw mut ch, 1);
        saxreader_skip(locator, 1);
        ch = *saxreader_get_ptr_noread(locator);
    }

    if saxreader_cmp(locator, RUSTCONV_WSTR_C53F1704ADF8.as_ptr() as *const WCHAR) {
        saxreader_string_append(locator, buffer, RUSTCONV_WSTR_C53F1704ADF8.as_ptr() as *const WCHAR, 1);
    } else {
        saxreader_set_error(locator, (E_SAX_BADCHARINENTREF) as HRESULT);
    }
}

unsafe extern "C" fn saxreader_entity_add_part(
    locator: *mut saxlocator,
    decl: *mut entity_decl,
    buffer: *mut string_buffer,
    reference: bool,
) {
    let mut part: *mut entity_part;

    if (*buffer).count == 0 {
        return;
    }

    if !saxreader_array_reserve(
        locator,
        &raw mut (*decl).content.parts as *mut *mut core::ffi::c_void,
        &raw mut (*decl).content.capacity,
        (*decl).content.count + 1,
        core::mem::size_of::<entity_part>(),
    ) {
        return;
    }
    let fresh = (*decl).content.count;
    (*decl).content.count += 1;
    part = (*decl).content.parts.add(fresh);

    (*part).value = saxreader_string_to_bstr(locator, buffer);
    (*part).reference = reference;
}

unsafe extern "C" fn saxreader_parse_entityvalue(locator: *mut saxlocator, decl: *mut entity_decl) {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut part: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut quote: WCHAR = 0;
    let mut ch: WCHAR = 0;
    let mut count: size_t = 0;

    quote = saxreader_is_quote(locator);
    if quote == 0 {
        saxreader_set_error(locator, (E_SAX_MISSINGQUOTE) as HRESULT);
        return;
    }

    saxreader_skip(locator, 1);

    saxreader_more(locator);
    ch = *saxreader_get_ptr_noread(locator);
    while ch as ::core::ffi::c_int != quote as ::core::ffi::c_int {
        if saxreader_peek(
            locator,
            RUSTCONV_WSTR_C0E7FA9CFB06.as_ptr(),
            2,
        ) {
            count = buffer.count;
            saxreader_parse_charref(locator, &raw mut buffer, &raw mut position);
            saxreader_string_append(
                locator,
                &raw mut part,
                buffer.data.offset(count as isize),
                buffer.count.wrapping_sub(count) as UINT,
            );
        } else if saxreader_peek(
            locator,
            RUSTCONV_WSTR_01AE8BCA3FED.as_ptr(),
            1,
        ) {
            saxreader_entity_add_part(locator, decl, &raw mut part, false);

            count = buffer.count;
            saxreader_parse_entityvalue_entityref(locator, &raw mut buffer);
            if buffer.count.wrapping_sub(count) > 2 {
                saxreader_string_append(
                    locator,
                    &raw mut part,
                    buffer
                        .data
                        .offset(count as isize)
                        .offset(1 as isize),
                    buffer
                        .count
                        .wrapping_sub(count)
                        .wrapping_sub(2) as UINT,
                );
            }

            saxreader_entity_add_part(locator, decl, &raw mut part, true);
        } else {
            saxreader_string_append(locator, &raw mut buffer, &raw mut ch, 1);
            saxreader_string_append(locator, &raw mut part, &raw mut ch, 1);
            saxreader_skip(locator, 1);
        }
        ch = *saxreader_get_ptr_noread(locator);
    }

    if ch as ::core::ffi::c_int == quote as ::core::ffi::c_int {
        saxreader_entity_add_part(locator, decl, &raw mut part, false);
        (*decl).value = saxreader_string_to_bstr(locator, &raw mut buffer);

        saxreader_skip(locator, 1);
        return;
    }

    free(part.data as *mut ::core::ffi::c_void);
    free(buffer.data as *mut ::core::ffi::c_void);
    saxreader_set_error(locator, (E_SAX_EXPECTINGCLOSEQUOTE) as HRESULT);
}

unsafe extern "C" fn saxreader_parse_entitydecl(mut locator: *mut saxlocator) {
    let mut notation: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut pubid: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut buffer: string_buffer = string_buffer {
        data: ::core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut decl: *mut entity_decl = ::core::ptr::null_mut::<entity_decl>();
    let mut pe: bool = false;
    let mut undeclared: bool = false;

    /* Skip <!ENTITY */
    saxreader_skip(locator, 8);
    saxreader_skip_required_spaces(locator);

    pe = saxreader_cmp(locator, RUSTCONV_WSTR_DCD1430B981B.as_ptr());
    if pe {
        saxreader_skip_required_spaces(locator);
    }

    decl = saxreader_calloc(locator, 1 as size_t, ::core::mem::size_of::<entity_decl>() as size_t)
        as *mut entity_decl;
    if decl.is_null() {
        return;
    }

    saxreader_parse_name_strict(locator, &raw mut (*decl).name);
    saxreader_skip_required_spaces(locator);

    if pe {
        saxreader_string_append(locator, &raw mut buffer, RUSTCONV_WSTR_DCD1430B981B.as_ptr(), 1);
        saxreader_string_append_bstr(locator, &raw mut buffer, &raw mut (*decl).name);
        (*decl).name = saxreader_string_to_bstr(locator, &raw mut buffer);
        undeclared = saxreader_get_entity(locator, (*decl).name).is_null();

        if saxreader_is_quote(locator) != 0 {
            saxreader_parse_entityvalue(locator, decl);
            saxreader_skipspaces(locator);
            if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
                if undeclared {
                    saxlocator_internal_entitydecl(locator, (*decl).name, (*decl).value);
                }
            } else {
                saxreader_set_error(locator, E_SAX_EXPECTINGTAGEND as ::core::ffi::c_uint as HRESULT);
            }
        } else {
            saxreader_parse_externalid(locator, &raw mut (*decl).sysid, &raw mut pubid, false);
            saxreader_skipspaces(locator);
            if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
                if undeclared {
                    saxlocator_external_entitydecl(locator, (*decl).name, pubid, (*decl).sysid);
                }
            } else {
                saxreader_set_error(locator, E_SAX_EXPECTINGTAGEND as ::core::ffi::c_uint as HRESULT);
            }
        }
    } else {
        undeclared = saxreader_get_entity(locator, (*decl).name).is_null();

        if saxreader_is_quote(locator) != 0 {
            saxreader_parse_entityvalue(locator, decl);
            saxreader_skipspaces(locator);
            if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
                if undeclared {
                    saxlocator_internal_entitydecl(locator, (*decl).name, (*decl).value);
                }
            } else {
                saxreader_set_error(locator, E_SAX_EXPECTINGTAGEND as ::core::ffi::c_uint as HRESULT);
            }
        } else {
            saxreader_parse_externalid(locator, &raw mut (*decl).sysid, &raw mut pubid, false);

            saxreader_more(locator);
            if !saxreader_peek(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr(), 1) {
                saxreader_skip_required_spaces(locator);
            }

            if saxreader_cmp(locator, RUSTCONV_WSTR_48077B3A03B9.as_ptr()) {
                (*decl).unparsed = true;
                saxreader_skip_required_spaces(locator);
                saxreader_parse_name(locator, &raw mut notation);
                saxreader_skipspaces(locator);
                if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
                    if undeclared {
                        saxlocator_unparsed_entitydecl(locator, (*decl).name, pubid, (*decl).sysid, notation);
                    }
                } else {
                    saxreader_set_error(locator, E_SAX_EXPECTINGTAGEND as ::core::ffi::c_uint as HRESULT);
                }
            } else {
                saxreader_skipspaces(locator);
                if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
                    if undeclared {
                        saxlocator_external_entitydecl(locator, (*decl).name, pubid, (*decl).sysid);
                    }
                } else {
                    saxreader_set_error(locator, E_SAX_EXPECTINGTAGEND as ::core::ffi::c_uint as HRESULT);
                }
            }
        }
    }

    if undeclared {
        list_add_tail(&raw mut (*(*locator).dtd).entities, &raw mut (*decl).entry);
    } else {
        saxreader_free_entity(decl);
    }

    SysFreeString(pubid);
    SysFreeString(notation);
}

unsafe extern "C" fn saxreader_discard_string(str: *mut BSTR) {
    SysFreeString(*str);
    *str = core::ptr::null_mut();
}

unsafe extern "C" fn saxreader_append_enum_item(
    locator: *mut saxlocator,
    list: *mut enumeration,
    value: *mut BSTR,
) {
    if (*locator).status != S_OK {
        return saxreader_discard_string(value);
    }

    if !saxreader_array_reserve(
        locator,
        &raw mut (*list).values as *mut *mut ::core::ffi::c_void,
        &raw mut (*list).capacity,
        (*list).count + 1,
        ::core::mem::size_of::<BSTR>() as size_t /* C: sizeof(*list->values) */,
    ) {
        return;
    }

    *(*list).values.add((*list).count) = *value;
    (*list).count += 1;
    *value = ::core::ptr::null_mut();
}

unsafe extern "C" fn saxreader_parse_notation_type(
    locator: *mut saxlocator,
    list: *mut enumeration,
) -> attribute_type {
    let mut done: bool = false;
    let mut name: BSTR = core::ptr::null_mut();

    /* Skip NOTATION */
    saxreader_skip(locator, 8);
    saxreader_skip_required_spaces(locator);
    if !saxreader_cmp(locator, RUSTCONV_WSTR_1A00F51F3029.as_ptr()) {
        saxreader_set_error(locator, (E_SAX_MISSING_PAREN) as HRESULT);
        return ATTR_TYPE_INVALID;
    }

    while (*locator).status == S_OK && !done {
        saxreader_skipspaces(locator);
        saxreader_parse_name_strict(locator, &raw mut name);
        saxreader_append_enum_item(locator, list, &raw mut name);
        saxreader_skipspaces(locator);

        if saxreader_cmp(locator, RUSTCONV_WSTR_4F2D892D6AF4.as_ptr()) {
            done = true;
        } else if !saxreader_cmp(locator, RUSTCONV_WSTR_041F8C928EFC.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_BADCHARINENUMERATION) as HRESULT);
        }
    }

    if (*locator).status == S_OK {
        return ATTR_TYPE_NOTATION;
    }

    saxreader_clear_enumeration(list);
    return ATTR_TYPE_INVALID;
}

unsafe extern "C" fn saxreader_parse_enumeration_type(
    locator: *mut saxlocator,
    list: *mut enumeration,
) -> attribute_type {
    let mut done: bool = false;
    let mut token: BSTR = core::ptr::null_mut();

    /* Skip '(' */
    saxreader_skip(locator, 1);

    while (*locator).status == S_OK && !done {
        saxreader_skipspaces(locator);
        saxreader_parse_nmtoken(locator, &mut token);
        saxreader_append_enum_item(locator, list, &mut token);
        saxreader_skipspaces(locator);

        if saxreader_cmp(locator, RUSTCONV_WSTR_4F2D892D6AF4.as_ptr()) != false {
            done = true;
        } else if saxreader_cmp(locator, RUSTCONV_WSTR_041F8C928EFC.as_ptr()) == false {
            saxreader_set_error(locator, (E_SAX_BADCHARINENUMERATION) as HRESULT);
        }
    }

    if (*locator).status == S_OK {
        return ATTR_TYPE_ENUMERATION;
    }

    saxreader_clear_enumeration(list);
    return ATTR_TYPE_INVALID;
}

unsafe extern "C" fn saxreader_parse_atttype(
    locator: *mut saxlocator,
    list: *mut enumeration,
) -> attribute_type {
    if saxreader_cmp(locator, RUSTCONV_WSTR_D3C3D793ACFA.as_ptr()) {
        return ATTR_TYPE_CDATA;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_5FCBEDD9E5AA.as_ptr()) {
        return ATTR_TYPE_IDREFS;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_94D0BB929DB3.as_ptr()) {
        return ATTR_TYPE_IDREF;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_578E89C9480F.as_ptr()) {
        return ATTR_TYPE_ID;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_252DEF02229B.as_ptr()) {
        return ATTR_TYPE_ENTITY;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_2B77F75131E8.as_ptr()) {
        return ATTR_TYPE_ENTITIES;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_84064C43B6B9.as_ptr()) {
        return ATTR_TYPE_NMTOKENS;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_881144EBE177.as_ptr()) {
        return ATTR_TYPE_NMTOKEN;
    }

    if saxreader_peek(locator, RUSTCONV_WSTR_74A49434A849.as_ptr(), 8) {
        return saxreader_parse_notation_type(locator, list);
    } else if saxreader_peek(locator, RUSTCONV_WSTR_1A00F51F3029.as_ptr(), 1) {
        return saxreader_parse_enumeration_type(locator, list);
    }

    saxreader_set_error(locator, (E_SAX_INVALID_TYPE) as HRESULT);
    ATTR_TYPE_INVALID
}

unsafe extern "C" fn saxreader_parse_defaultdecl(
    locator: *mut saxlocator,
    value: *mut BSTR,
) -> attribute_default_type {
    let mut ret: attribute_default_type = ATTR_DEF_TYPE_NONE;

    *value = core::ptr::null_mut();

    if saxreader_cmp(locator, RUSTCONV_WSTR_9A4FB88A8638.as_ptr()) {
        return ATTR_DEF_TYPE_REQUIRED;
    }
    if saxreader_cmp(locator, RUSTCONV_WSTR_EF35E773779F.as_ptr()) {
        return ATTR_DEF_TYPE_IMPLIED;
    }

    if saxreader_cmp(locator, RUSTCONV_WSTR_531ACAE5B0E4.as_ptr()) {
        ret = ATTR_DEF_TYPE_FIXED;
        saxreader_skip_required_spaces(locator);
    }
    *value = saxreader_parse_attvalue(locator);

    ret
}

unsafe extern "C" fn saxreader_parse_attlistdecl(locator: *mut saxlocator) {
    let mut decl: *mut attlist_decl = core::ptr::null_mut::<attlist_decl>();

    decl = saxreader_calloc(
        locator,
        1,
        core::mem::size_of::<attlist_decl>() as size_t,
    ) as *mut attlist_decl;
    if decl.is_null() {
        return;
    }
    list_add_tail(
        core::ptr::addr_of_mut!((*(*locator).dtd).attr_decls),
        core::ptr::addr_of_mut!((*decl).entry),
    );

    /* Skip <!ATTLIST */
    saxreader_skip(locator, 9);
    saxreader_skip_required_spaces(locator);
    saxreader_parse_name(locator, core::ptr::addr_of_mut!((*decl).name));
    saxreader_skipspaces(locator);

    while (*locator).status == S_OK {
        let mut attr: *mut attlist_attr = core::ptr::null_mut::<attlist_attr>();

        if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) != false {
            break;
        }

        if saxreader_array_reserve(
            locator,
            core::ptr::addr_of_mut!((*decl).attributes) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*decl).capacity),
            (*decl).count + 1,
            core::mem::size_of::<attlist_attr>() as size_t,
        ) == false
        {
            break;
        }
        let fresh21 = (*decl).count;
        (*decl).count = (*decl).count.wrapping_add(1);
        attr = (*decl).attributes.offset(fresh21 as isize);
        memset(
            attr as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<attlist_attr>() as size_t,
        );

        saxreader_parse_qname(locator, core::ptr::addr_of_mut!((*attr).name));
        saxreader_skip_required_spaces(locator);
        (*attr).type_ = saxreader_parse_atttype(locator, core::ptr::addr_of_mut!((*attr).valuelist));
        saxreader_skip_required_spaces(locator);
        (*attr).valuetype = saxreader_parse_defaultdecl(locator, core::ptr::addr_of_mut!((*attr).value));

        if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) != false {
            break;
        }

        saxreader_skip_required_spaces(locator);
    }

    saxlocator_attribute_decl(locator, decl);
}

unsafe extern "C" fn saxreader_parse_notationdecl(locator: *mut saxlocator) {
    let mut name: BSTR = core::ptr::null_mut();
    let mut sysid: BSTR = core::ptr::null_mut();
    let mut pubid: BSTR = core::ptr::null_mut();

    /* Skip <!NOTATION */
    saxreader_skip(locator, 10);
    saxreader_skip_required_spaces(locator);
    saxreader_parse_name_strict(locator, &raw mut name);
    saxreader_shrink(locator);

    saxreader_skip_required_spaces(locator);
    saxreader_parse_externalid(locator, &raw mut sysid, &raw mut pubid, true);
    saxreader_skipspaces(locator);

    if !saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
        saxreader_set_error(locator, (E_SAX_EXPECTINGTAGEND) as HRESULT);
    }

    saxlocator_notationdecl(
        locator,
        &raw mut (*locator).buffer.position,
        name,
        pubid,
        sysid,
    );

    SysFreeString(name);
    SysFreeString(sysid);
    SysFreeString(pubid);
}

unsafe extern "C" fn saxreader_parse_markupdecl(locator: *mut saxlocator) {
    saxreader_more(locator);
    if saxreader_peek(locator, RUSTCONV_WSTR_EEA078F18CE7.as_ptr(), 4) {
        saxreader_parse_comment(locator);
    } else if saxreader_peek(locator, RUSTCONV_WSTR_A8D4D2D587BF.as_ptr(), 2) {
        if saxreader_peek(locator, RUSTCONV_WSTR_63EA970388DB.as_ptr(), 9) {
            saxreader_parse_elementdecl(locator);
        } else if saxreader_peek(locator, RUSTCONV_WSTR_F3C3213C1E13.as_ptr(), 8) {
            saxreader_parse_entitydecl(locator);
        } else if saxreader_peek(locator, RUSTCONV_WSTR_7B33C69ABB61.as_ptr(), 9) {
            saxreader_parse_attlistdecl(locator);
        } else if saxreader_peek(locator, RUSTCONV_WSTR_787E7D09E33C.as_ptr(), 10) {
            saxreader_parse_notationdecl(locator);
        } else {
            saxreader_set_error(locator, (E_SAX_BADDECLNAME) as HRESULT);
        }
    } else if saxreader_peek(locator, RUSTCONV_WSTR_2A9A62982560.as_ptr(), 2) {
        saxreader_parse_pi(locator);
    } else {
        saxreader_set_error(locator, (E_SAX_BADCHARINDTD) as HRESULT);
    }
}

unsafe extern "C" fn saxreader_parse_pe_reference(locator: *mut saxlocator) {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
    };
    let mut position: text_position = text_position { line: 0, column: 0 };
    let mut entity: *mut entity_decl = core::ptr::null_mut::<entity_decl>();
    let mut name: BSTR = core::ptr::null_mut::<OLECHAR>();

    /* Skip '%' */
    saxreader_skip(locator, 1);
    position = (*locator).buffer.position;

    saxreader_parse_name(locator, &raw mut name);
    if !saxreader_cmp(locator, RUSTCONV_WSTR_C53F1704ADF8.as_ptr()) {
        saxreader_set_error(locator, (E_SAX_MISSINGSEMICOLON) as HRESULT);
    }

    saxreader_string_append(locator, &raw mut buffer, RUSTCONV_WSTR_DCD1430B981B.as_ptr(), 1);
    saxreader_string_append_bstr(locator, &raw mut buffer, &raw mut name);
    name = saxreader_string_to_bstr(locator, &raw mut buffer);

    entity = saxreader_get_entity(locator, name);
    if !entity.is_null() {
        saxreader_push_entity(locator, &raw mut (*locator).buffer.position, entity);
    } else {
        saxlocator_skipped_entity(locator, &raw mut position, name);
    }
}

unsafe extern "C" fn saxreader_parse_intsubset(locator: *mut saxlocator) {
    let mut ptr: *mut WCHAR;

    /* Opening '[' bracket already skipped */
    saxreader_skipspaces(locator);

    while (*locator).status == S_OK {
        if saxreader_cmp(locator, RUSTCONV_WSTR_F16013A12CB2.as_ptr()) {
            return;
        }

        // TODO: conditional blocks should be supported too

        if saxreader_peek(locator, RUSTCONV_WSTR_A8D4D2D587BF.as_ptr(), 2) || saxreader_peek(locator, RUSTCONV_WSTR_2A9A62982560.as_ptr(), 2) {
            saxreader_parse_markupdecl(locator);
        } else if saxreader_peek(locator, RUSTCONV_WSTR_DCD1430B981B.as_ptr(), 1) {
            saxreader_parse_pe_reference(locator);
        } else {
            saxreader_set_error(locator, (E_SAX_BADCHARINDTD) as HRESULT);
        }

        saxreader_skipspaces(locator);
        saxreader_shrink(locator);
        ptr = saxreader_get_ptr(locator);
        if *ptr == 0 {
            saxreader_set_error(locator, (E_SAX_UNEXPECTED_EOF) as HRESULT);
        }
    }
}

unsafe extern "C" fn saxreader_parse_doctype(mut locator: *mut saxlocator) {
    let mut name: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut sysid: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut pubid: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    if (*(*locator).saxreader).features as ::core::ffi::c_uint
        & ProhibitDTD as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
        return saxreader_set_error(locator, (E_SAX_INVALIDATROOTLEVEL) as HRESULT);
    }
    (*locator).dtd = saxreader_new_dtd(locator);
    if (*locator).dtd.is_null() {
        return;
    }
    if saxreader_has_handler(locator, SAXExtensionHandler) {
        (*locator).collect = true;
    }
    saxreader_skip(locator, 9);
    saxreader_skip_required_spaces(locator);
    saxreader_parse_name(locator, &raw mut name);
    saxreader_skipspaces(locator);
    saxreader_parse_externalid(locator, &raw mut sysid, &raw mut pubid, false);
    saxreader_skipspaces(locator);
    saxreader_shrink(locator);
    if saxreader_cmp(locator, RUSTCONV_WSTR_2EA111B9F81F.as_ptr()) {
        saxlocator_startdtd(locator, name, pubid, sysid);
        saxreader_parse_intsubset(locator);
        saxreader_skipspaces(locator);
        if !saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
            saxreader_set_error(locator, (E_SAX_EXPECTINGTAGEND) as HRESULT);
        }
    } else if saxreader_cmp(locator, RUSTCONV_WSTR_FA802ED35611.as_ptr()) {
        saxlocator_startdtd(locator, name, pubid, sysid);
    }
    if !sysid.is_null() {
        WINE_FIXME!("External subset is not supported.\n");
    }
    saxlocator_extension_dtd(locator);
    saxlocator_enddtd(locator);
    SysFreeString(name);
    SysFreeString(sysid);
    SysFreeString(pubid);
}

unsafe extern "C" fn saxreader_match_encoding(data: *const i8, size: size_t, bom: *mut size_t) -> xmlencoding {
    let b: *const BYTE = data as *const BYTE;

    *bom = 0;

    if size < 4 {
        return XML_ENCODING_UNKNOWN;
    }

    if *b.offset(0 as isize) == 0 && *b.offset(1 as isize) == 0 && *b.offset(2 as isize) == 0 && *b.offset(3 as isize) == '<' as BYTE {
        return XML_ENCODING_UCS4BE;
    }
    if *b.offset(0 as isize) == '<' as BYTE && *b.offset(1 as isize) == 0 && *b.offset(2 as isize) == 0 && *b.offset(3 as isize) == 0 {
        return XML_ENCODING_UCS4LE;
    }
    if *b.offset(0 as isize) == '<' as BYTE && *b.offset(1 as isize) == 0 && *b.offset(2 as isize) == '?' as BYTE && *b.offset(3 as isize) == 0 {
        return XML_ENCODING_UTF16LE;
    }
    if *b.offset(0 as isize) == '<' as BYTE && *b.offset(1 as isize) == 0 && *b.offset(2 as isize) != 0 && *b.offset(2 as isize) != '?' as BYTE {
        return XML_ENCODING_UTF16LE;
    }
    if *b.offset(0 as isize) == 0 && *b.offset(1 as isize) == '<' as BYTE && *b.offset(2 as isize) == 0 && *b.offset(3 as isize) == '?' as BYTE {
        return XML_ENCODING_UTF16BE;
    }

    if *b.offset(0 as isize) == 0xef && *b.offset(1 as isize) == 0xbb && *b.offset(2 as isize) == 0xbf {
        *bom = 3;
        return XML_ENCODING_UTF8;
    }

    if *b.offset(0 as isize) == 0xfe && *b.offset(1 as isize) == 0xff {
        *bom = 2;
        return XML_ENCODING_UTF16BE;
    }

    if *b.offset(0 as isize) == 0xff && *b.offset(1 as isize) == 0xfe {
        *bom = 2;
        return XML_ENCODING_UTF16LE;
    }

    return XML_ENCODING_UTF8;
}

unsafe extern "C" fn saxreader_detect_encoding(locator: *mut saxlocator, force_utf16: bool) {
    let utf16: *mut encoded_buffer = &raw mut (*locator).buffer.utf16;
    let raw: *mut encoded_buffer = &raw mut (*locator).buffer.raw;
    let mut encoding: xmlencoding = XML_ENCODING_UNKNOWN;
    let mut bom: size_t = 0;
    let size: size_t;
    let mut read: ULONG = 0;
    let hr: HRESULT;

    /* In principle there is no need to read as much to detect encoding,
       but experiments show that application never gets smaller input buffer. */

    if !saxreader_reserve_buffer(locator, raw, ((*locator).buffer.chunk_size) as size_t) {
        return;
    }

    hr = ISequentialStream_Read((*locator).stream, ((*raw).data).cast(), (*locator).buffer.chunk_size, &raw mut read);
    if hr < 0 {
        return saxreader_set_error(locator, hr);
    }

    if !saxreader_limit_xml_size(locator, read) {
        return;
    }

    if read == 0 {
        return saxreader_set_error(locator, (E_SAX_MISSINGROOT) as HRESULT);
    }

    (*raw).written = read as size_t;

    encoding = if force_utf16 {
        XML_ENCODING_UTF16LE
    } else {
        saxreader_match_encoding((*raw).data, read as size_t, &raw mut bom)
    };

    if encoding == XML_ENCODING_UNKNOWN {
        WARN!("Failed to detect document encoding.\n");
        return saxreader_set_error(locator, (E_SAX_INVALIDENCODING) as HRESULT);
    }

    (*locator).buffer.encoding = encoding;
    (*locator).buffer.converter = convert_get_converter(encoding);
    (*locator).buffer.code_page = convert_get_codepage(encoding);

    size = (read as size_t).wrapping_sub(bom);

    if encoding == XML_ENCODING_UTF16LE {
        if !saxreader_reserve_buffer(locator, utf16, size.wrapping_add(core::mem::size_of::<WCHAR>() as size_t)) {
            return;
        }

        memcpy(
            ((*utf16).data.add((*utf16).written as usize)).cast(),
            ((*raw).data.add(bom as usize)).cast_const().cast(),
            size,
        );
        (*utf16).written = (*utf16).written.wrapping_add(size);
        *((*utf16).data.add((*utf16).written as usize) as *mut WCHAR) = 0;

        encoded_buffer_cleanup(raw);
    } else if bom != 0 {
        memmove(
            ((*raw).data).cast(),
            ((*raw).data.add(bom as usize)).cast_const().cast(),
            size,
        );
        (*raw).written = (*raw).written.wrapping_sub(bom);
    }
}

unsafe extern "C" fn saxreader_parse_stream(
    reader: *mut saxreader,
    stream: *mut ISequentialStream,
    force_utf16: bool,
    vbInterface: bool,
) -> HRESULT {
    let mut locator: *mut saxlocator = core::ptr::null_mut::<saxlocator>();
    let mut hr: HRESULT = 0;

    if { hr = saxlocator_create(reader, stream, vbInterface, &mut locator); hr } < 0 {
        return hr;
    }

    while (*locator).state != SAX_PARSER_EOF {
        if (*locator).status != S_OK {
            saxreader_fatal_error(locator);
            break;
        }

        match (*locator).state {
            SAX_PARSER_START => {
                saxreader_detect_encoding(locator, force_utf16);
                (*locator).state = SAX_PARSER_XML_DECL;
            }
            SAX_PARSER_XML_DECL => {
                saxreader_parse_xmldecl(locator);
                (*locator).buffer.switched_encoding = true;
                saxlocator_put_document_locator(locator);
                saxlocator_xmldecl(locator);
                saxlocator_start_document(locator);
                (*locator).state = SAX_PARSER_MISC;
            }
            SAX_PARSER_MISC | SAX_PARSER_EPILOG => {
                // `continue`, not the C's `break`: that leaves its switch, but here it would
                // leave the loop and end the parse at the first comment, PI or DOCTYPE.
                saxreader_skipspaces(locator);
                saxreader_more(locator);

                if saxreader_peek(locator, RUSTCONV_WSTR_621293836CAF.as_ptr(), 1) {
                    if saxreader_peek(locator, RUSTCONV_WSTR_2A9A62982560.as_ptr(), 2) {
                        saxreader_parse_pi(locator);
                        continue;
                    } else if saxreader_peek(locator, RUSTCONV_WSTR_EEA078F18CE7.as_ptr(), 4) {
                        saxreader_parse_comment(locator);
                        continue;
                    } else if (*locator).state == SAX_PARSER_MISC {
                        if saxreader_peek(locator, RUSTCONV_WSTR_D7B4A448BD37.as_ptr(), 9) {
                            saxreader_parse_doctype(locator);
                            continue;
                        }
                    }
                }

                if (*locator).state == SAX_PARSER_EPILOG {
                    (*locator).state = SAX_PARSER_EOF;
                    saxlocator_end_document(locator);
                } else {
                    (*locator).state = SAX_PARSER_START_TAG;
                }
            }
            SAX_PARSER_START_TAG => {
                saxreader_parse_starttag(locator);
                if list_empty(&mut (*locator).elements) != 0 {
                    (*locator).state = SAX_PARSER_EPILOG;
                } else {
                    (*locator).state = SAX_PARSER_CONTENT;
                }
            }
            SAX_PARSER_END_TAG => {
                saxreader_parse_endtag(locator);
                if list_empty(&mut (*locator).elements) != 0 {
                    (*locator).state = SAX_PARSER_EPILOG;
                } else {
                    (*locator).state = SAX_PARSER_CONTENT;
                }
            }
            SAX_PARSER_CONTENT => {
                saxreader_more(locator);

                if saxreader_peek(locator, RUSTCONV_WSTR_621293836CAF.as_ptr(), 1) {
                    if saxreader_peek(locator, RUSTCONV_WSTR_1F5E3113EC92.as_ptr(), 2) {
                        (*locator).state = SAX_PARSER_END_TAG;
                    } else if saxreader_peek(locator, RUSTCONV_WSTR_2A9A62982560.as_ptr(), 2) {
                        saxreader_parse_pi(locator);
                        (*locator).state = SAX_PARSER_CONTENT;
                    } else if saxreader_peek(locator, RUSTCONV_WSTR_EEA078F18CE7.as_ptr(), 4) {
                        saxreader_parse_comment(locator);
                        (*locator).state = SAX_PARSER_CONTENT;
                    } else if saxreader_peek(locator, RUSTCONV_WSTR_3ABFFC2BA08F.as_ptr(), 9) {
                        (*locator).state = SAX_PARSER_CDATA;
                    } else {
                        (*locator).state = SAX_PARSER_START_TAG;
                    }
                } else if saxreader_peek(locator, RUSTCONV_WSTR_01AE8BCA3FED.as_ptr(), 1) {
                    saxreader_parse_reference(locator);
                } else {
                    saxreader_parse_chardata(locator);
                }
            }
            SAX_PARSER_CDATA => {
                saxreader_parse_cdata(locator);
                (*locator).state = SAX_PARSER_CONTENT;
            }
            _ => {
                (*locator).state = SAX_PARSER_EOF;
            }
        }
    }

    hr = (*locator).status;
    ISAXLocator_Release(&mut (*locator).ISAXLocator_iface);

    hr
}

unsafe extern "C" fn saxreader_parse(
    reader: *mut saxreader,
    input: VARIANT,
    vbInterface: bool,
) -> HRESULT {
    let mut stream: *mut ISequentialStream = core::ptr::null_mut();
    let mut hr: HRESULT;

    match (V_VT!(&input)) as i32 {
        x if (x) as i32 == VT_BSTR || (x) as i32 == (VT_BSTR | VT_BYREF) => {
            let str_: BSTR = if ((V_ISBYREF!(&input)) != 0) { *V_BSTRREF!(&input) } else { V_BSTR!(&input) };

            hr = stream_wrapper_create(
                str_ as *const core::ffi::c_void,
                SysStringByteLen(str_),
                &mut stream,
            );
            if hr < 0 {
                return hr;
            }
            hr = saxreader_parse_stream(reader, stream, true, vbInterface);
            ISequentialStream_Release(stream);
        }
        x if (x) as i32 == (VT_ARRAY | VT_UI1) => {
            let mut lBound: LONG = 0;
            let mut uBound: LONG = 0;
            let mut size: ULONG;
            let mut data: *mut core::ffi::c_void = core::ptr::null_mut();

            hr = SafeArrayGetLBound(V_ARRAY!(&input), 1, &mut lBound);
            if hr < 0 {
                return hr;
            }
            hr = SafeArrayGetUBound(V_ARRAY!(&input), 1, &mut uBound);
            if hr < 0 {
                return hr;
            }
            hr = SafeArrayAccessData(V_ARRAY!(&input), &mut data);
            if hr < 0 {
                return hr;
            }

            size = ((uBound - lBound + 1) as UINT)
                .wrapping_mul(SafeArrayGetElemsize(V_ARRAY!(&input))) as ULONG;
            hr = stream_wrapper_create(data, size as DWORD, &mut stream);
            if hr >= 0 {
                hr = saxreader_parse_stream(reader, stream, false, vbInterface);
                ISequentialStream_Release(stream);
            }
            SafeArrayUnaccessData(V_ARRAY!(&input));
        }
        x if (x) as i32 == VT_UNKNOWN || (x) as i32 == VT_DISPATCH => {
            let mut stream_0: *mut ISequentialStream = core::ptr::null_mut();
            let mut xmlDoc: *mut IXMLDOMDocument = core::ptr::null_mut();

            if V_UNKNOWN!(&input).is_null() {
                return E_INVALIDARG;
            }

            if IUnknown_QueryInterface(
                V_UNKNOWN!(&input),
                &IID_IXMLDOMDocument,
                &mut xmlDoc as *mut _ as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                let mut bstrData: BSTR = core::ptr::null_mut();

                IXMLDOMDocument_get_xml(xmlDoc, &mut bstrData);
                stream_wrapper_create((bstrData).cast_const().cast(), SysStringByteLen(bstrData), &mut stream_0);
                hr = saxreader_parse_stream(reader, stream_0, false, vbInterface);
                ISequentialStream_Release(stream_0);
                IXMLDOMDocument_Release(xmlDoc);
                SysFreeString(bstrData);
                return hr;
            }

            /* try base interface first */
            IUnknown_QueryInterface(
                V_UNKNOWN!(&input),
                &IID_ISequentialStream,
                &mut stream_0 as *mut _ as *mut *mut core::ffi::c_void,
            );
            if stream_0.is_null() {
                /* this should never happen if IStream is implemented properly, but just in case */
                IUnknown_QueryInterface(
                    V_UNKNOWN!(&input),
                    &IID_IStream,
                    &mut stream_0 as *mut _ as *mut *mut core::ffi::c_void,
                );
            }

            if !stream_0.is_null() {
                hr = saxreader_parse_stream(reader, stream_0, false, vbInterface);
                ISequentialStream_Release(stream_0);
            } else {
                WARN!("IUnknown* input doesn't support any of expected interfaces\n");
                hr = E_INVALIDARG;
            }
        }
        _ => {
            WARN!("input type %d is not supported\n", V_VT!(&input));
            hr = E_INVALIDARG;
        }
    }

    hr
}

unsafe extern "C" fn internal_vbonDataAvailable(obj: *mut core::ffi::c_void, ptr: *mut core::ffi::c_char, len: DWORD) -> HRESULT {
    let reader: *mut saxreader = obj as *mut saxreader;
    let mut stream: *mut ISequentialStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if {
        hr = stream_wrapper_create(ptr as *const core::ffi::c_void, len, core::ptr::addr_of_mut!(stream));
        hr >= 0
    } {
        hr = saxreader_parse_stream(reader, stream, false, true);
        ISequentialStream_Release(stream);
    }
    hr
}

unsafe extern "C" fn internal_onDataAvailable(obj: *mut core::ffi::c_void, ptr: *mut core::ffi::c_char, len: DWORD) -> HRESULT {
    let reader: *mut saxreader = obj as *mut saxreader;
    let mut stream: *mut ISequentialStream = core::ptr::null_mut::<ISequentialStream>();
    let mut hr: HRESULT = 0;

    hr = stream_wrapper_create(ptr as *const core::ffi::c_void, len, &raw mut stream);
    if hr >= 0 {
        hr = saxreader_parse_stream(reader, stream, false, false);
        ISequentialStream_Release(stream);
    }
    hr
}

unsafe extern "C" fn saxreader_parse_url(
    reader: *mut saxreader,
    url: *const WCHAR,
    vbInterface: bool,
) -> HRESULT {
    let mut mon: *mut IMoniker = core::ptr::null_mut::<IMoniker>();
    let mut bsc: *mut bsc_t = core::ptr::null_mut::<bsc_t>();
    let mut hr: HRESULT = 0;

    if url.is_null() && (*reader).version < MSXML4 {
        return E_INVALIDARG;
    }

    hr = create_moniker_from_url(url, &raw mut mon);
    if hr < 0 {
        return hr;
    }

    if vbInterface {
        hr = bind_url(mon, Some(internal_vbonDataAvailable), (reader).cast(), &raw mut bsc);
    } else {
        hr = bind_url(mon, Some(internal_onDataAvailable), (reader).cast(), &raw mut bsc);
    }
    IMoniker_Release(mon);

    if hr < 0 {
        return hr;
    }

    detach_bsc(bsc)
}

unsafe extern "C" fn saxreader_put_handler_from_variant(
    reader: *mut saxreader,
    type_: saxhandler_type,
    v: *const VARIANT,
    vb: bool,
) -> HRESULT {
    let riid: *const IID;

    if V_VT!(v) == (VT_EMPTY as u16) {
        return saxreader_put_handler(reader, type_, core::ptr::null_mut(), vb);
    }

    match type_ as u32 {
        x if x == SAXDeclHandler as u32 => {
            riid = if vb { &raw const IID_IVBSAXDeclHandler } else { &raw const IID_ISAXDeclHandler };
        }
        x if x == SAXLexicalHandler as u32 => {
            riid = if vb { &raw const IID_IVBSAXLexicalHandler } else { &raw const IID_ISAXLexicalHandler };
        }
        x if x == SAXExtensionHandler as u32 => {
            riid = &raw const IID_ISAXExtensionHandler;
            if vb {
                return E_UNEXPECTED;
            }
        }
        _ => {
            ERR!("wrong handler type %d\n", type_ as i32);
            return E_FAIL;
        }
    }

    match (V_VT!(v)) as i32 {
        VT_DISPATCH | VT_UNKNOWN => {
            let mut handler: *mut IUnknown = core::ptr::null_mut();

            if !V_UNKNOWN!(v).is_null() {
                let hr: HRESULT = IUnknown_QueryInterface(
                    V_UNKNOWN!(v),
                    riid,
                    &raw mut handler as *mut *mut core::ffi::c_void,
                );
                if hr < 0 {
                    return hr;
                }
            }

            saxreader_put_handler(reader, type_, handler as *mut core::ffi::c_void, vb);
            if !handler.is_null() {
                IUnknown_Release(handler);
            }
        }
        _ => {
            ERR!("value type %d not supported\n", V_VT!(v) as i32);
            return E_INVALIDARG;
        }
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn variant_get_int_property(v: *const VARIANT, ret: *mut i32) -> HRESULT {
    let mut dest: VARIANT = core::mem::zeroed();
    VariantInit(&mut dest);
    if VariantChangeType(&mut dest, v, 0, (VT_I4 as u16)) < 0 {
        return E_FAIL;
    }
    *ret = V_I4!(&dest);
    S_OK
}

unsafe extern "C" fn saxreader_put_property(reader: *mut saxreader, prop: *const WCHAR, value: VARIANT, vbInterface: bool) -> HRESULT {
    let mut v: *mut VARIANT;

    if (*reader).isParsing != 0 {
        return E_FAIL;
    }

    v = if V_VT!(&value as *const VARIANT as *mut VARIANT) as i32 == (VT_VARIANT as i32 | VT_BYREF as i32) {
        V_VARIANTREF!(&value as *const VARIANT as *mut VARIANT)
    } else {
        &value as *const _ as *mut VARIANT
    };

    if wcscmp(prop, RUSTCONV_WSTR_F5DE841BA3F9.as_ptr()) == 0 {
        return saxreader_put_handler_from_variant(reader, SAXDeclHandler, v, vbInterface);
    }

    if wcscmp(prop, RUSTCONV_WSTR_C9A96A98ED9B.as_ptr()) == 0 {
        return saxreader_put_handler_from_variant(reader, SAXLexicalHandler, v, vbInterface);
    }

    if wcscmp(prop, RUSTCONV_WSTR_80CA3E003AE9.as_ptr()) == 0 {
        return saxreader_put_handler_from_variant(reader, SAXExtensionHandler, v, vbInterface);
    }

    if wcscmp(prop, RUSTCONV_WSTR_9C6F01D37E6F.as_ptr()) == 0 {
        let mut size: i32 = 0;

        if variant_get_int_property(&value as *const _ as *mut _, &mut size as *mut i32) < 0 {
            return E_FAIL;
        }

        if size < 0 {
            return E_INVALIDARG;
        }

        if (*reader).version >= MSXML4 && size > 4194304 {
            return E_INVALIDARG;
        }
        if (*reader).version < MSXML4 && size >= 4194304 {
            return E_INVALIDARG;
        }

        (*reader).max_xml_size = size;
        return S_OK;
    }

    if wcscmp(prop, RUSTCONV_WSTR_C46FF937C94F.as_ptr()) == 0 {
        let mut depth: i32 = 0;

        if variant_get_int_property(&value as *const _ as *mut _, &mut depth as *mut i32) < 0 {
            return E_FAIL;
        }

        if depth < 0 {
            return E_INVALIDARG;
        }

        (*reader).max_element_depth = depth;
        return S_OK;
    }

    if wcscmp(prop, RUSTCONV_WSTR_166D3265D22D.as_ptr()) == 0 {
        return E_NOTIMPL;
    }

    if wcscmp(prop, RUSTCONV_WSTR_740642A5B98D.as_ptr()) == 0 {
        return E_FAIL;
    }

    if wcscmp(prop, RUSTCONV_WSTR_E21B8A22AFA7.as_ptr()) == 0 {
        return E_NOTIMPL;
    }

    if wcscmp(prop, RUSTCONV_WSTR_54DC1EE42EAA.as_ptr()) == 0 {
        return E_NOTIMPL;
    }

    if wcscmp(prop, RUSTCONV_WSTR_246E5E0BC849.as_ptr()) == 0 {
        return E_FAIL;
    }

    if wcscmp(prop, RUSTCONV_WSTR_2B3CF796D394.as_ptr()) == 0 {
        return E_FAIL;
    }

    if wcscmp(RUSTCONV_WSTR_CD7E000E0CAD.as_ptr(), prop) == 0 {
        return E_FAIL;
    }

    return E_INVALIDARG;
}

unsafe extern "C" fn saxreader_get_property(
    reader: *const saxreader,
    prop: *const WCHAR,
    value: *mut VARIANT,
    vb: bool,
) -> HRESULT {
    if value.is_null() {
        return E_POINTER;
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_C9A96A98ED9B.as_ptr())) == 0) {
        (*value).n1.n2.vt = if vb { (VT_DISPATCH as u16) } else { (VT_UNKNOWN as u16) };
        saxreader_get_handler(reader, SAXLexicalHandler, vb, &raw mut (*value).n1.n2.n3.punkVal as *mut *mut core::ffi::c_void);
        return S_OK;
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_F5DE841BA3F9.as_ptr())) == 0) {
        (*value).n1.n2.vt = if vb { (VT_DISPATCH as u16) } else { (VT_UNKNOWN as u16) };
        saxreader_get_handler(reader, SAXDeclHandler, vb, &raw mut (*value).n1.n2.n3.punkVal as *mut *mut core::ffi::c_void);
        return S_OK;
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_CD7E000E0CAD.as_ptr())) == 0) {
        (*value).n1.n2.vt = (VT_BSTR as u16);
        return return_bstr((*reader).xmldecl_version, &raw mut (*value).n1.n2.n3.bstrVal);
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_246E5E0BC849.as_ptr())) == 0) {
        (*value).n1.n2.vt = (VT_BSTR as u16);
        return return_bstr((*reader).xmldecl_encoding, &raw mut (*value).n1.n2.n3.bstrVal);
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_2B3CF796D394.as_ptr())) == 0) {
        (*value).n1.n2.vt = (VT_BSTR as u16);
        return return_bstr((*reader).xmldecl_standalone, &raw mut (*value).n1.n2.n3.bstrVal);
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_9C6F01D37E6F.as_ptr())) == 0) {
        (*value).n1.n2.vt = (VT_I4 as u16);
        (*value).n1.n2.n3.lVal = (*reader).max_xml_size;
        return S_OK;
    }

    if ((wcscmp(prop, RUSTCONV_WSTR_C46FF937C94F.as_ptr())) == 0) {
        (*value).n1.n2.vt = (VT_I4 as u16);
        (*value).n1.n2.n3.lVal = (*reader).max_element_depth;
        return S_OK;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn saxxmlreader_QueryInterface(iface: *mut IVBSAXXMLReader, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, &IID_IUnknown)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IVBSAXXMLReader)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &IID_ISAXXMLReader) {
        *obj = core::ptr::addr_of_mut!((*reader).ISAXXMLReader_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &IID_ISAXXMLReaderExtension) {
        *obj = core::ptr::addr_of_mut!((*reader).ISAXXMLReaderExtension_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*reader).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        return E_NOINTERFACE;
    }

    IVBSAXXMLReader_AddRef(iface);

    S_OK
}

unsafe extern "system" fn saxxmlreader_AddRef(iface: *mut IVBSAXXMLReader) -> ULONG {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    let refcount: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*reader).refcount));

    return refcount as ULONG;
}

unsafe extern "system" fn saxxmlreader_Release(iface: *mut IVBSAXXMLReader) -> ULONG {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    let refcount: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*reader).refcount));

    if refcount == 0 {
        let mut i: i32 = 0;
        while (i as usize) < ARRAYSIZE!((*reader).saxhandlers) as usize {
            let saxiface: *mut saxanyhandler_iface =
                core::ptr::addr_of_mut!((*reader).saxhandlers[i as usize].u.anyhandler);

            if !(*saxiface).handler.is_null() {
                IUnknown_Release((*saxiface).handler);
            }

            if !(*saxiface).vbhandler.is_null() {
                IUnknown_Release((*saxiface).vbhandler);
            }
            i += 1;
        }

        SysFreeString((*reader).xmldecl_version);
        SysFreeString((*reader).xmldecl_standalone);
        SysFreeString((*reader).xmldecl_encoding);
        SysFreeString((*reader).empty_bstr);

        free(reader as *mut core::ffi::c_void);
    }

    refcount as ULONG
}

unsafe extern "system" fn saxxmlreader_GetTypeInfoCount(
    iface: *mut IVBSAXXMLReader,
    count: *mut UINT,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*reader).dispex.IDispatchEx_iface), count);
}

unsafe extern "system" fn saxxmlreader_GetTypeInfo(iface: *mut IVBSAXXMLReader, index: UINT, lcid: LCID, ti: *mut *mut ITypeInfo) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*reader).dispex.IDispatchEx_iface, index, lcid, ti);
}
unsafe extern "system" fn saxxmlreader_GetIDsOfNames(
    iface: *mut IVBSAXXMLReader,
    riid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*reader).dispex.IDispatchEx_iface),
        riid,
        names,
        count,
        lcid,
        dispid,
    );
}

unsafe extern "system" fn saxxmlreader_Invoke(iface: *mut IVBSAXXMLReader, dispid: DISPID, riid: *const IID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, result: *mut VARIANT, ei: *mut EXCEPINFO, argerr: *mut UINT) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_Invoke(&raw mut (*reader).dispex.IDispatchEx_iface, dispid, riid, lcid, flags, params, result, ei, argerr);
}
unsafe extern "system" fn saxxmlreader_getFeature(
    iface: *mut IVBSAXXMLReader,
    name: BSTR,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_getFeature(&raw mut (*reader).ISAXXMLReader_iface, name, value);
}

unsafe extern "system" fn saxxmlreader_putFeature(
    iface: *mut IVBSAXXMLReader,
    name: BSTR,
    value: VARIANT_BOOL,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_putFeature(&raw mut (*reader).ISAXXMLReader_iface, name, value);
}

unsafe extern "system" fn saxxmlreader_getProperty(
    iface: *mut IVBSAXXMLReader,
    name: BSTR,
    value: *mut VARIANT,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);

    return saxreader_get_property(reader, name as *const WCHAR, value, true);
}
unsafe extern "system" fn saxxmlreader_putProperty(iface: *mut IVBSAXXMLReader, name: BSTR, value: VARIANT) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);

    return saxreader_put_property(reader, name, value, true);
}
unsafe extern "system" fn saxxmlreader_get_entityResolver(
    iface: *mut IVBSAXXMLReader,
    resolver: *mut *mut IVBSAXEntityResolver,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(
        reader,
        SAXEntityResolver,
        true,
        resolver as *mut *mut ::core::ffi::c_void,
    );
}

unsafe extern "system" fn saxxmlreader_putref_entityResolver(
    iface: *mut IVBSAXXMLReader,
    resolver: *mut IVBSAXEntityResolver,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXEntityResolver, resolver as *mut ::core::ffi::c_void, true);
}

unsafe extern "system" fn saxxmlreader_get_contentHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut *mut IVBSAXContentHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(
        reader,
        SAXContentHandler,
        true,
        handler as *mut *mut ::core::ffi::c_void,
    );
}
unsafe extern "system" fn saxxmlreader_putref_contentHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut IVBSAXContentHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXContentHandler, handler as *mut core::ffi::c_void, true);
}

unsafe extern "system" fn saxxmlreader_get_dtdHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut *mut IVBSAXDTDHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(
        reader,
        SAXDTDHandler,
        true,
        handler as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn saxxmlreader_putref_dtdHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut IVBSAXDTDHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXDTDHandler, handler as *mut core::ffi::c_void, true);
}

unsafe extern "system" fn saxxmlreader_get_errorHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut *mut IVBSAXErrorHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(reader, SAXErrorHandler, true, handler as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn saxxmlreader_putref_errorHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut IVBSAXErrorHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXErrorHandler, handler as *mut ::core::ffi::c_void, true);
}
unsafe extern "system" fn saxxmlreader_get_baseURL(
    iface: *mut IVBSAXXMLReader,
    url: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, url);
    E_NOTIMPL
}

unsafe extern "system" fn saxxmlreader_put_baseURL(iface: *mut IVBSAXXMLReader, url: BSTR) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_putBaseURL(&raw mut (*reader).ISAXXMLReader_iface, url);
}
unsafe extern "system" fn saxxmlreader_get_secureBaseURL(
    iface: *mut IVBSAXXMLReader,
    url: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, url);
    E_NOTIMPL
}

unsafe extern "system" fn saxxmlreader_put_secureBaseURL(iface: *mut IVBSAXXMLReader, url: BSTR) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_putSecureBaseURL(&raw mut (*reader).ISAXXMLReader_iface, url);
}

unsafe extern "system" fn saxxmlreader_parse(iface: *mut IVBSAXXMLReader, input: VARIANT) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_parse(reader, input, true);
}
unsafe extern "system" fn saxxmlreader_parseURL(iface: *mut IVBSAXXMLReader, url: BSTR) -> HRESULT {
    let reader: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_parse_url(reader, url as *const WCHAR, true);
}
unsafe extern "system" fn isaxxmlreader_QueryInterface(iface: *mut ISAXXMLReader, riid: *const IID, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return IVBSAXXMLReader_QueryInterface(&raw mut (*reader).IVBSAXXMLReader_iface, riid, obj);
}

unsafe extern "system" fn isaxxmlreader_AddRef(iface: *mut ISAXXMLReader) -> ULONG {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return IVBSAXXMLReader_AddRef(&raw mut (*reader).IVBSAXXMLReader_iface);
}

unsafe extern "system" fn isaxxmlreader_Release(iface: *mut ISAXXMLReader) -> ULONG {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return IVBSAXXMLReader_Release(core::ptr::addr_of_mut!((*reader).IVBSAXXMLReader_iface));
}

unsafe extern "system" fn isaxxmlreader_getFeature(iface: *mut ISAXXMLReader, name: *const WCHAR, value: *mut VARIANT_BOOL) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    let mut feature: saxreader_feature;

    feature = get_saxreader_feature(name);

    if ((*reader).version as u32) < MSXML4 as u32 && (feature as u32 == ExhaustiveErrors as u32 || feature as u32 == SchemaValidation as u32) {
        return E_INVALIDARG;
    }
    if feature as u32 == NormalizeLineBreaks as u32 && (*reader).version as u32 >= MSXML4 as u32 {
        return E_INVALIDARG;
    }

    if feature as u32 == Namespaces as u32 ||
            feature as u32 == NamespacePrefixes as u32 ||
            feature as u32 == ExhaustiveErrors as u32 ||
            feature as u32 == SchemaValidation as u32 ||
            feature as u32 == NormalizeLineBreaks as u32 {
        return get_feature_value(reader, feature, value);
    }

    E_NOTIMPL
}

unsafe extern "system" fn isaxxmlreader_putFeature(iface: *mut ISAXXMLReader, name: *const WCHAR, value: VARIANT_BOOL) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    let mut feature: saxreader_feature;

    feature = get_saxreader_feature(name);

    if feature == NormalizeLineBreaks && (*reader).version >= MSXML4 {
        return E_INVALIDARG;
    }

    /* accepted cases */
    if (feature == ExhaustiveErrors && value == VARIANT_FALSE) ||
        (feature == SchemaValidation && value == VARIANT_FALSE) ||
         feature == Namespaces ||
         feature == NamespacePrefixes ||
         feature == NormalizeLineBreaks ||
         feature == NormalizeAttributeValues ||
         feature == ProhibitDTD
    {
        return set_feature_value(reader, feature, value);
    }

    if feature == LexicalHandlerParEntities ||
            feature == ExternalGeneralEntities ||
            feature == ExternalParameterEntities
    {
        return set_feature_value(reader, feature, value);
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn isaxxmlreader_getProperty(
    iface: *mut ISAXXMLReader,
    name: *const WCHAR,
    value: *mut VARIANT,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);

    return saxreader_get_property(reader, name, value, false);
}

unsafe extern "system" fn isaxxmlreader_putProperty(iface: *mut ISAXXMLReader, name: *const WCHAR, value: VARIANT) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);

    return saxreader_put_property(reader, name, value, false);
}
unsafe extern "system" fn isaxxmlreader_getEntityResolver(
    iface: *mut ISAXXMLReader,
    resolver: *mut *mut ISAXEntityResolver,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(reader, SAXEntityResolver, false, resolver as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn isaxxmlreader_putEntityResolver(
    iface: *mut ISAXXMLReader,
    resolver: *mut ISAXEntityResolver,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(
        reader,
        SAXEntityResolver,
        resolver as *mut core::ffi::c_void,
        false,
    );
}

unsafe extern "system" fn isaxxmlreader_getContentHandler(iface: *mut ISAXXMLReader, handler: *mut *mut ISAXContentHandler) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(reader, SAXContentHandler, false, handler as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn isaxxmlreader_putContentHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut ISAXContentHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXContentHandler, handler as *mut core::ffi::c_void, false);
}

unsafe extern "system" fn isaxxmlreader_getDTDHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut *mut ISAXDTDHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(reader, SAXDTDHandler, false, handler as *mut *mut ::core::ffi::c_void);
}

unsafe extern "system" fn isaxxmlreader_putDTDHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut ISAXDTDHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXDTDHandler, handler as *mut core::ffi::c_void, false);
}

unsafe extern "system" fn isaxxmlreader_getErrorHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut *mut ISAXErrorHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(reader, SAXErrorHandler, false, handler as *mut *mut ::core::ffi::c_void);
}

unsafe extern "system" fn isaxxmlreader_putErrorHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut ISAXErrorHandler,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(reader, SAXErrorHandler, handler as *mut core::ffi::c_void, false);
}
unsafe extern "system" fn isaxxmlreader_getBaseURL(
    iface: *mut ISAXXMLReader,
    url: *mut *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, url);
    E_NOTIMPL
}
unsafe extern "system" fn isaxxmlreader_putBaseURL(
    iface: *mut ISAXXMLReader,
    url: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub\n", iface, debugstr_w(url));
    E_NOTIMPL
}
unsafe extern "system" fn isaxxmlreader_getSecureBaseURL(
    iface: *mut ISAXXMLReader,
    url: *mut *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, url);
    E_NOTIMPL
}
unsafe extern "system" fn isaxxmlreader_putSecureBaseURL(
    iface: *mut ISAXXMLReader,
    url: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub\n", iface, debugstr_w(url));
    E_NOTIMPL
}

unsafe extern "system" fn isaxxmlreader_parse(iface: *mut ISAXXMLReader, input: VARIANT) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_parse(reader, input, false);
}
unsafe extern "system" fn isaxxmlreader_parseURL(
    iface: *mut ISAXXMLReader,
    url: *const WCHAR,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_parse_url(reader, url, false);
}
unsafe extern "system" fn saxxmlreader_extension_QueryInterface(
    iface: *mut ISAXXMLReaderExtension,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReaderExtension(iface);
    return IVBSAXXMLReader_QueryInterface(core::ptr::addr_of_mut!((*reader).IVBSAXXMLReader_iface), riid, obj);
}
unsafe extern "system" fn saxxmlreader_extension_AddRef(iface: *mut ISAXXMLReaderExtension) -> ULONG {
    let reader: *mut saxreader = impl_from_ISAXXMLReaderExtension(iface);
    return IVBSAXXMLReader_AddRef(core::ptr::addr_of_mut!((*reader).IVBSAXXMLReader_iface));
}

unsafe extern "system" fn saxxmlreader_extension_Release(iface: *mut ISAXXMLReaderExtension) -> ULONG {
    let reader: *mut saxreader = impl_from_ISAXXMLReaderExtension(iface);
    return IVBSAXXMLReader_Release(core::ptr::addr_of_mut!((*reader).IVBSAXXMLReader_iface));
}

unsafe extern "system" fn saxxmlreader_extension_parseUTF16(
    iface: *mut ISAXXMLReaderExtension,
    stream: *mut ISequentialStream,
) -> HRESULT {
    let reader: *mut saxreader = impl_from_ISAXXMLReaderExtension(iface);
    return saxreader_parse_stream(reader, stream, true, false);
}

unsafe extern "C" fn saxreader_create(version: MSXML_VERSION, reader: *mut *mut saxreader) -> HRESULT {
    let mut object: *mut saxreader = core::ptr::null_mut::<saxreader>();

    *reader = core::ptr::null_mut::<saxreader>();

    object = calloc(1, (core::mem::size_of::<saxreader>()) as _) as *mut saxreader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IVBSAXXMLReader_iface.lpVtbl = core::ptr::addr_of!(vbsaxxmlreadervtbl) as *const IVBSAXXMLReaderVtbl;
    (*object).ISAXXMLReader_iface.lpVtbl = core::ptr::addr_of!(saxxmlreadervtbl) as *const ISAXXMLReaderVtbl;
    (*object).ISAXXMLReaderExtension_iface.lpVtbl = core::ptr::addr_of!(saxxmlreaderextensionvtbl) as *const ISAXXMLReaderExtensionVtbl;
    (*object).refcount = 1;
    (*object).features = (Namespaces as i32
        | NamespacePrefixes as i32
        | NormalizeLineBreaks as i32
        | NormalizeAttributeValues as i32) as saxreader_feature;
    (*object).version = version;
    (*object).empty_bstr = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
    (*object).max_element_depth = if version as u32 > MSXML3 as u32 {
        256
    } else {
        5000
    };

    init_dispex(
        core::ptr::addr_of_mut!((*object).dispex),
        core::ptr::addr_of_mut!((*object).IVBSAXXMLReader_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(saxreader_dispex),
    );

    *reader = object;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn SAXXMLReader_create(version: MSXML_VERSION, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut reader: *mut saxreader = core::ptr::null_mut();
    let mut hr: HRESULT;

    *obj = core::ptr::null_mut();

    hr = saxreader_create(version, &mut reader);
    if hr >= 0 {
        *obj = core::ptr::addr_of_mut!((*reader).IVBSAXXMLReader_iface) as *mut core::ffi::c_void;
    }

    return hr;
}

unsafe extern "C" fn saxreader_parse_xmldecl_body(locator: *mut saxlocator) {
    let mut name: parsed_name = parsed_name {
        prefix: core::ptr::null_mut::<OLECHAR>(),
        local: core::ptr::null_mut::<OLECHAR>(),
        qname: core::ptr::null_mut::<OLECHAR>(),
    };
    let mut done: bool = false;
    let mut value: BSTR;

    saxreader_skipspaces(locator);

    value = saxreader_parse_xmldecl_attribute(locator, &mut name);
    saxreader_parse_versioninfo(locator, &mut name, value);
    saxreader_free_name(&mut name);
    SysFreeString(value);

    saxreader_skipspaces(locator);
    if (*locator).eos {
        return;
    }

    while !done && (*locator).status == S_OK {
        value = saxreader_parse_xmldecl_attribute(locator, &mut name);

        if wcscmp(name.qname as *const u16, RUSTCONV_WSTR_0015D8943C43.as_ptr() as *const u16) == 0 {
            saxreader_parse_encdecl(locator, &mut name, value);
        } else if wcscmp(name.qname as *const u16, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr() as *const u16) == 0 {
            saxreader_parse_sddecl(locator, &mut name, value);
            done = true;
        } else {
            saxreader_set_error(locator, (E_SAX_UNEXPECTED_ATTRIBUTE) as HRESULT);
        }

        saxreader_free_name(&mut name);
        SysFreeString(value);

        if (*locator).status != S_OK {
            continue;
        }

        saxreader_skipspaces(locator);
        if (*locator).eos {
            return;
        }
    }

    saxreader_skipspaces(locator);
    if !(*locator).eos {
        saxreader_set_error(locator, (E_SAX_BAD_XMLDECL) as HRESULT);
    }
}
#[no_mangle]
pub unsafe extern "C" fn parse_xml_decl_body(text: *const WCHAR, version: *mut BSTR, encoding: *mut BSTR, standalone: *mut BSTR) -> HRESULT {
    let mut locator: *mut saxlocator = core::ptr::null_mut::<saxlocator>();
    let mut stream: *mut ISequentialStream = core::ptr::null_mut::<ISequentialStream>();
    let mut reader: *mut saxreader = core::ptr::null_mut::<saxreader>();
    let mut hr: HRESULT = 0;

    *standalone = core::ptr::null_mut();
    *encoding = *standalone;
    *version = *encoding;

    if text.is_null() {
        return (E_SAX_XMLDECLSYNTAX) as HRESULT;
    }

    hr = stream_wrapper_create(text as *const core::ffi::c_void, (wcslen(text) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD, &raw mut stream);
    if hr < 0 {
        return hr;
    }

    hr = saxreader_create(MSXML3, &raw mut reader);
    if hr >= 0 {
        hr = saxlocator_create(reader, stream, false, &raw mut locator);
        ISAXXMLReader_Release(&raw mut (*reader).ISAXXMLReader_iface);
    }

    if hr >= 0 {
        saxreader_detect_encoding(locator, true);

        saxreader_parse_xmldecl_body(locator);

        *version = saxreader_alloc_string(locator, (*(*locator).saxreader).xmldecl_version as *const WCHAR);
        *encoding = saxreader_alloc_string(locator, (*(*locator).saxreader).xmldecl_encoding as *const WCHAR);
        *standalone = saxreader_alloc_string(locator, (*(*locator).saxreader).xmldecl_standalone as *const WCHAR);

        hr = (*locator).status;

        ISAXLocator_Release(&raw mut (*locator).ISAXLocator_iface);
    }

    ISequentialStream_Release(stream);

    return hr;
}

unsafe extern "C" fn saxlocator_standalone_init(
    mut locator: *mut saxlocator,
    mut stream: *mut ISequentialStream,
) {
    (*locator).stream = stream;
    (*locator).buffer.encoding = XML_ENCODING_UTF16LE;
    (*locator).buffer.code_page = convert_get_codepage(XML_ENCODING_UTF16LE);
    (*locator).buffer.chunk_size = 4096;
    list_init(&raw mut (*locator).buffer.entities);
    saxreader_more(locator);
}
#[no_mangle]
pub unsafe extern "C" fn parse_qualified_name(src: *const WCHAR, name: *mut parsed_name) -> HRESULT {
    let mut locator: saxlocator = core::mem::zeroed();
    let mut stream: *mut ISequentialStream = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = stream_wrapper_create(src as *const core::ffi::c_void, (wcslen(src as *const u16) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD, &raw mut stream);
    if hr < 0 {
        return hr;
    }
    saxlocator_standalone_init(&raw mut locator, stream);

    saxreader_parse_qname(&raw mut locator, name);

    encoded_buffer_cleanup(&raw mut locator.buffer.utf16);
    ISequentialStream_Release(stream);

    return locator.status;
}

#[no_mangle]
pub unsafe extern "C" fn parsed_name_cleanup(name: *mut parsed_name) {
    saxreader_free_name(name);
}

// COM vtable tables — generated from saxreader.c by vtbl_gen.py
/// saxreader.c:143 `static const ISequentialStreamVtbl stream_wrapper_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static stream_wrapper_vtbl: ISequentialStreamVtbl = ISequentialStreamVtbl {
    QueryInterface: Some(stream_wrapper_QueryInterface),
    AddRef: Some(stream_wrapper_AddRef),
    Release: Some(stream_wrapper_Release),
    Read: Some(stream_wrapper_Read),
    Write: Some(stream_wrapper_Write),
};

/// saxreader.c:2077 `static const IVBSAXAttributesVtbl ivbsaxattributes_vtbl`  (slot order: rust:types_amd64.rs)
pub static ivbsaxattributes_vtbl: IVBSAXAttributesVtbl = IVBSAXAttributesVtbl {
    QueryInterface: Some(ivbsaxattributes_QueryInterface),
    AddRef: Some(ivbsaxattributes_AddRef),
    Release: Some(ivbsaxattributes_Release),
    GetTypeInfoCount: Some(ivbsaxattributes_GetTypeInfoCount),
    GetTypeInfo: Some(ivbsaxattributes_GetTypeInfo),
    GetIDsOfNames: Some(ivbsaxattributes_GetIDsOfNames),
    Invoke: Some(ivbsaxattributes_Invoke),
    get_length: Some(ivbsaxattributes_get_length),
    getURI: Some(ivbsaxattributes_getURI),
    getLocalName: Some(ivbsaxattributes_getLocalName),
    getQName: Some(ivbsaxattributes_getQName),
    getIndexFromName: Some(ivbsaxattributes_getIndexFromName),
    getIndexFromQName: Some(ivbsaxattributes_getIndexFromQName),
    getType: Some(ivbsaxattributes_getType),
    getTypeFromName: Some(ivbsaxattributes_getTypeFromName),
    getTypeFromQName: Some(ivbsaxattributes_getTypeFromQName),
    getValue: Some(ivbsaxattributes_getValue),
    getValueFromName: Some(ivbsaxattributes_getValueFromName),
    getValueFromQName: Some(ivbsaxattributes_getValueFromQName),
};

/// saxreader.c:2306 `static const ISAXAttributesVtbl isaxattributes_vtbl`  (slot order: rust:types_amd64.rs)
pub static isaxattributes_vtbl: ISAXAttributesVtbl = ISAXAttributesVtbl {
    QueryInterface: Some(isaxattributes_QueryInterface),
    AddRef: Some(isaxattributes_AddRef),
    Release: Some(isaxattributes_Release),
    getLength: Some(isaxattributes_getLength),
    getURI: Some(isaxattributes_getURI),
    getLocalName: Some(isaxattributes_getLocalName),
    getQName: Some(isaxattributes_getQName),
    getName: Some(isaxattributes_getName),
    getIndexFromName: Some(isaxattributes_getIndexFromName),
    getIndexFromQName: Some(isaxattributes_getIndexFromQName),
    getType: Some(isaxattributes_getType),
    getTypeFromName: Some(isaxattributes_getTypeFromName),
    getTypeFromQName: Some(isaxattributes_getTypeFromQName),
    getValue: Some(isaxattributes_getValue),
    getValueFromName: Some(isaxattributes_getValueFromName),
    getValueFromQName: Some(isaxattributes_getValueFromQName),
};

/// saxreader.c:2485 `static const IVBSAXLocatorVtbl VBSAXLocatorVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXLocatorVtbl: IVBSAXLocatorVtbl = IVBSAXLocatorVtbl {
    QueryInterface: Some(ivbsaxlocator_QueryInterface),
    AddRef: Some(ivbsaxlocator_AddRef),
    Release: Some(ivbsaxlocator_Release),
    GetTypeInfoCount: Some(ivbsaxlocator_GetTypeInfoCount),
    GetTypeInfo: Some(ivbsaxlocator_GetTypeInfo),
    GetIDsOfNames: Some(ivbsaxlocator_GetIDsOfNames),
    Invoke: Some(ivbsaxlocator_Invoke),
    get_columnNumber: Some(ivbsaxlocator_get_columnNumber),
    get_lineNumber: Some(ivbsaxlocator_get_lineNumber),
    get_publicId: Some(ivbsaxlocator_get_publicId),
    get_systemId: Some(ivbsaxlocator_get_systemId),
};

/// saxreader.c:2619 `static const ISAXLocatorVtbl SAXLocatorVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXLocatorVtbl: ISAXLocatorVtbl = ISAXLocatorVtbl {
    QueryInterface: Some(isaxlocator_QueryInterface),
    AddRef: Some(isaxlocator_AddRef),
    Release: Some(isaxlocator_Release),
    getColumnNumber: Some(isaxlocator_getColumnNumber),
    getLineNumber: Some(isaxlocator_getLineNumber),
    getPublicId: Some(isaxlocator_getPublicId),
    getSystemId: Some(isaxlocator_getSystemId),
};

/// saxreader.c:7212 `static const IVBSAXXMLReaderVtbl vbsaxxmlreadervtbl`  (slot order: rust:types_amd64.rs)
pub static vbsaxxmlreadervtbl: IVBSAXXMLReaderVtbl = IVBSAXXMLReaderVtbl {
    QueryInterface: Some(saxxmlreader_QueryInterface),
    AddRef: Some(saxxmlreader_AddRef),
    Release: Some(saxxmlreader_Release),
    GetTypeInfoCount: Some(saxxmlreader_GetTypeInfoCount),
    GetTypeInfo: Some(saxxmlreader_GetTypeInfo),
    GetIDsOfNames: Some(saxxmlreader_GetIDsOfNames),
    Invoke: Some(saxxmlreader_Invoke),
    getFeature: Some(saxxmlreader_getFeature),
    putFeature: Some(saxxmlreader_putFeature),
    getProperty: Some(saxxmlreader_getProperty),
    putProperty: Some(saxxmlreader_putProperty),
    get_entityResolver: Some(saxxmlreader_get_entityResolver),
    putref_entityResolver: Some(saxxmlreader_putref_entityResolver),
    get_contentHandler: Some(saxxmlreader_get_contentHandler),
    putref_contentHandler: Some(saxxmlreader_putref_contentHandler),
    get_dtdHandler: Some(saxxmlreader_get_dtdHandler),
    putref_dtdHandler: Some(saxxmlreader_putref_dtdHandler),
    get_errorHandler: Some(saxxmlreader_get_errorHandler),
    putref_errorHandler: Some(saxxmlreader_putref_errorHandler),
    get_baseURL: Some(saxxmlreader_get_baseURL),
    put_baseURL: Some(saxxmlreader_put_baseURL),
    get_secureBaseURL: Some(saxxmlreader_get_secureBaseURL),
    put_secureBaseURL: Some(saxxmlreader_put_secureBaseURL),
    parse: Some(saxxmlreader_parse),
    parseURL: Some(saxxmlreader_parseURL),
};

/// saxreader.c:7426 `static const ISAXXMLReaderVtbl saxxmlreadervtbl`  (slot order: rust:types_amd64.rs)
pub static saxxmlreadervtbl: ISAXXMLReaderVtbl = ISAXXMLReaderVtbl {
    QueryInterface: Some(isaxxmlreader_QueryInterface),
    AddRef: Some(isaxxmlreader_AddRef),
    Release: Some(isaxxmlreader_Release),
    getFeature: Some(isaxxmlreader_getFeature),
    putFeature: Some(isaxxmlreader_putFeature),
    getProperty: Some(isaxxmlreader_getProperty),
    putProperty: Some(isaxxmlreader_putProperty),
    getEntityResolver: Some(isaxxmlreader_getEntityResolver),
    putEntityResolver: Some(isaxxmlreader_putEntityResolver),
    getContentHandler: Some(isaxxmlreader_getContentHandler),
    putContentHandler: Some(isaxxmlreader_putContentHandler),
    getDTDHandler: Some(isaxxmlreader_getDTDHandler),
    putDTDHandler: Some(isaxxmlreader_putDTDHandler),
    getErrorHandler: Some(isaxxmlreader_getErrorHandler),
    putErrorHandler: Some(isaxxmlreader_putErrorHandler),
    getBaseURL: Some(isaxxmlreader_getBaseURL),
    putBaseURL: Some(isaxxmlreader_putBaseURL),
    getSecureBaseURL: Some(isaxxmlreader_getSecureBaseURL),
    putSecureBaseURL: Some(isaxxmlreader_putSecureBaseURL),
    parse: Some(isaxxmlreader_parse),
    parseURL: Some(isaxxmlreader_parseURL),
};

/// saxreader.c:7475 `static const ISAXXMLReaderExtensionVtbl saxxmlreaderextensionvtbl`  (slot order: rust:types_amd64.rs)
pub static saxxmlreaderextensionvtbl: ISAXXMLReaderExtensionVtbl = ISAXXMLReaderExtensionVtbl {
    QueryInterface: Some(saxxmlreader_extension_QueryInterface),
    AddRef: Some(saxxmlreader_extension_AddRef),
    Release: Some(saxxmlreader_extension_Release),
    parseUTF16: Some(saxxmlreader_extension_parseUTF16),
};
