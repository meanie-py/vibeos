use crate::dwrite::main::add_localizedstring;
use crate::dwrite::main::create_localizedstrings;
use crate::dwrite::font::fontface_get_shaping_cache;
use crate::dwrite::font::get_filestream_from_file;
use crate::dwrite::font::get_fontface_table;
use crate::dwrite::main::get_localizedstrings_count;
use crate::dwrite::main::sort_localizedstrings;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_262E92180B1E: [u16; 6] = [0x0065u16, 0x006E, 0x002D, 0x0075, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_6FD0330EB8EC: [u16; 6] = [0x0065u16, 0x006E, 0x002D, 0x0055, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_82294FD79A0D: [u16; 3] = [0x002Cu16, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

extern "C" {
    static wine_mirror_map: [WCHAR; 0];
}
// RtlUlongByteSwap: the prelude's inline byte swap (a local import shadowed it: LINK_FAIL).

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut name_mac_langid_to_locale: [[::core::ffi::c_char; 10]; 151] = unsafe {
    [
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"en-US\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"fr-FR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"de-DE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"it-IT\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"nl-NL\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sv-SE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"es-ES\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"da-DA\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"pt-PT\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"no-NO\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"he-IL\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ja-JP\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ar-AR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"fi-FI\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"el-GR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"is-IS\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"mt-MT\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"tr-TR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"hr-HR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"zh-HK\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ur-PK\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"hi-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"th-TH\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ko-KR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"lt-LT\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"pl-PL\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"hu-HU\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"et-EE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"lv-LV\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"se-NO\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"fo-FO\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"fa-IR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ru-RU\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"zh-CN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"nl-BE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"gd-GB\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sq-AL\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ro-RO\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"cs-CZ\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sk-SK\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sl-SI\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sr-Latn\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"mk-MK\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"bg-BG\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"uk-UA\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"be-BY\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"uz-Latn\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"kk-KZ\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"az-Cyrl-AZ"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"az-AZ\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"hy-AM\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ka-GE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"tg-TJ\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"tk-TM\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"mn-Mong\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"mn-MN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ps-AF\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ku-Arab\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sd-Arab\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"bo-CN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ne-NP\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sa-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"mr-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"bn-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"as-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"gu-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"pa-Arab\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"or-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ml-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"kn-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ta-LK\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"te-IN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"si-LK\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"km-KH\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"lo-LA\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"vi-VN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"id-ID\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ms-MY\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ms-Arab\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"am-ET\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ti-ET\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"sw-KE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"rw-RW\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"cy-GB\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"eu-ES\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ca-ES\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"tt-RU\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ug-CN\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"gl-ES\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"af-ZA\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"br-FR\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"iu-Latn-CA"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"gd-GB\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ga-IE\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"kl-GL\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"az-Latn\0\0\0"),
    ]
};

static mut dwriteid_to_opentypeid: [UINT16; 20] = [
    -(1 as ::core::ffi::c_int) as UINT16,
    OPENTYPE_STRING_COPYRIGHT_NOTICE as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_VERSION_STRING as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_TRADEMARK as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_MANUFACTURER as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_DESIGNER as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_DESIGNER_URL as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_DESCRIPTION as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_VENDOR_URL as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_LICENSE_DESCRIPTION as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_LICENSE_INFO_URL as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_FAMILY_NAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_SUBFAMILY_NAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_TYPOGRAPHIC_FAMILY_NAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_TYPOGRAPHIC_SUBFAMILY_NAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_SAMPLE_TEXT as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_FULL_FONTNAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_POSTSCRIPT_FONTNAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_POSTSCRIPT_CID_NAME as ::core::ffi::c_int as UINT16,
    OPENTYPE_STRING_WWS_FAMILY_NAME as ::core::ffi::c_int as UINT16,
];

// WINE_DEFAULT_DEBUG_CHANNEL(dwrite): debug channel handled by the crate's debug macros.

// #define COBJMACROS: flag only, no value.

// DWRITE_MAKE_OPENTYPE_TAG(a,b,c,d) is `d<<24 | c<<16 | b<<8 | a` (dwrite.idl): the bytes
// in file order read as a LITTLE-endian u32. The translation had from_be_bytes, so every
// table lookup here asked for the byte-swapped tag (font.c's numeric copies disagreed).
pub const MS_HEAD_TAG: u32 = u32::from_le_bytes(*b"head");
pub const MS_HHEA_TAG: u32 = u32::from_le_bytes(*b"hhea");
pub const MS_OTTO_TAG: u32 = u32::from_le_bytes(*b"OTTO");
pub const MS_OS2_TAG: u32 = u32::from_le_bytes(*b"OS/2");
pub const MS_POST_TAG: u32 = u32::from_le_bytes(*b"post");
pub const MS_TTCF_TAG: u32 = u32::from_le_bytes(*b"ttcf");
pub const MS_GDEF_TAG: u32 = u32::from_le_bytes(*b"GDEF");
pub const MS_NAME_TAG: u32 = u32::from_le_bytes(*b"name");
pub const MS_GLYF_TAG: u32 = u32::from_le_bytes(*b"glyf");
pub const MS_CFF__TAG: u32 = u32::from_le_bytes(*b"CFF ");
pub const MS_CFF2_TAG: u32 = u32::from_le_bytes(*b"CFF2");
pub const MS_CPAL_TAG: u32 = u32::from_le_bytes(*b"CPAL");
pub const MS_COLR_TAG: u32 = u32::from_le_bytes(*b"COLR");
pub const MS_SVG__TAG: u32 = u32::from_le_bytes(*b"SVG ");
pub const MS_SBIX_TAG: u32 = u32::from_le_bytes(*b"sbix");
pub const MS_MAXP_TAG: u32 = u32::from_le_bytes(*b"maxp");
pub const MS_CBLC_TAG: u32 = u32::from_le_bytes(*b"CBLC");
pub const MS_CMAP_TAG: u32 = u32::from_le_bytes(*b"cmap");
pub const MS_META_TAG: u32 = u32::from_le_bytes(*b"meta");
pub const MS_KERN_TAG: u32 = u32::from_le_bytes(*b"kern");
pub const MS_FVAR_TAG: u32 = u32::from_le_bytes(*b"fvar");
pub const MS_PNG__TAG: u32 = u32::from_le_bytes(*b"png ");
pub const MS_JPG__TAG: u32 = u32::from_le_bytes(*b"jpg ");
pub const MS_TIFF_TAG: u32 = u32::from_le_bytes(*b"tiff");
pub const MS_WOFF_TAG: u32 = u32::from_le_bytes(*b"wOFF");
pub const MS_WOF2_TAG: u32 = u32::from_le_bytes(*b"wOF2");
pub const MS_DLNG_TAG: u32 = u32::from_le_bytes(*b"dlng");
pub const MS_SLNG_TAG: u32 = u32::from_le_bytes(*b"slng");

// GET_BE_WORD / GET_BE_DWORD / GET_BE_FIXED: function-like macros, inlined by functions.

pub const GLYPH_CONTEXT_MAX_LENGTH: u32 = 64;
pub const SHAPE_MAX_NESTING_LEVEL: u32 = 6;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ttc_header {
    pub tag: u32,
    pub major_version: u16,
    pub minor_version: u16,
    pub num_fonts: u32,
    pub offsets: [u32; 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ot_table_dir {
    pub version: u32,
    pub numTables: u16,
    pub searchRange: u16,
    pub entrySelector: u16,
    pub rangeShift: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ot_table_record {
    pub tag: u32,
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cmap_encoding_record {
    pub platformID: u16,
    pub encodingID: u16,
    pub offset: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cmap_header {
    pub version: u16,
    pub num_tables: u16,
    pub tables: [cmap_encoding_record; 1],
}

pub const OPENTYPE_CMAP_TABLE_SEGMENT_MAPPING: i32 = 4;
pub const OPENTYPE_CMAP_TABLE_SEGMENTED_COVERAGE: i32 = 12;

pub const OPENTYPE_CMAP_TABLE_PLATFORM_WIN: i32 = 3;

pub const OPENTYPE_CMAP_TABLE_ENCODING_SYMBOL: i32 = 0;
pub const OPENTYPE_CMAP_TABLE_ENCODING_UNICODE_BMP: i32 = 1;
pub const OPENTYPE_CMAP_TABLE_ENCODING_UNICODE_FULL: i32 = 10;

// #pragma pack(push,2) region begins: the following structs are packed(2).

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct tt_head {
    pub majorVersion: USHORT,
    pub minorVersion: USHORT,
    pub revision: ULONG,
    pub checksumadj: ULONG,
    pub magic: ULONG,
    pub flags: USHORT,
    pub unitsPerEm: USHORT,
    pub created: ULONGLONG,
    pub modified: ULONGLONG,
    pub xMin: SHORT,
    pub yMin: SHORT,
    pub xMax: SHORT,
    pub yMax: SHORT,
    pub macStyle: USHORT,
    pub lowestRecPPEM: USHORT,
    pub direction_hint: SHORT,
    pub index_format: SHORT,
    pub glyphdata_format: SHORT,
}

pub const TT_HEAD_MACSTYLE_BOLD: u32 = 1 << 0;
pub const TT_HEAD_MACSTYLE_ITALIC: u32 = 1 << 1;
pub const TT_HEAD_MACSTYLE_UNDERLINE: u32 = 1 << 2;
pub const TT_HEAD_MACSTYLE_OUTLINE: u32 = 1 << 3;
pub const TT_HEAD_MACSTYLE_SHADOW: u32 = 1 << 4;
pub const TT_HEAD_MACSTYLE_CONDENSED: u32 = 1 << 5;
pub const TT_HEAD_MACSTYLE_EXTENDED: u32 = 1 << 6;

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct tt_post {
    pub Version: u32,
    pub italicAngle: i32,
    pub underlinePosition: i16,
    pub underlineThickness: i16,
    pub fixed_pitch: u32,
    pub minmemType42: u32,
    pub maxmemType42: u32,
    pub minmemType1: u32,
    pub maxmemType1: u32,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct tt_os2 {
    pub version: USHORT,
    pub xAvgCharWidth: SHORT,
    pub usWeightClass: USHORT,
    pub usWidthClass: USHORT,
    pub fsType: SHORT,
    pub ySubscriptXSize: SHORT,
    pub ySubscriptYSize: SHORT,
    pub ySubscriptXOffset: SHORT,
    pub ySubscriptYOffset: SHORT,
    pub ySuperscriptXSize: SHORT,
    pub ySuperscriptYSize: SHORT,
    pub ySuperscriptXOffset: SHORT,
    pub ySuperscriptYOffset: SHORT,
    pub yStrikeoutSize: SHORT,
    pub yStrikeoutPosition: SHORT,
    pub sFamilyClass: SHORT,
    pub panose: PANOSE,
    pub ulUnicodeRange1: ULONG,
    pub ulUnicodeRange2: ULONG,
    pub ulUnicodeRange3: ULONG,
    pub ulUnicodeRange4: ULONG,
    pub achVendID: [CHAR; 4],
    pub fsSelection: USHORT,
    pub usFirstCharIndex: USHORT,
    pub usLastCharIndex: USHORT,
    // version 0 (TrueType 1.5)
    pub sTypoAscender: USHORT,
    pub sTypoDescender: USHORT,
    pub sTypoLineGap: USHORT,
    pub usWinAscent: USHORT,
    pub usWinDescent: USHORT,
    // version 1 (TrueType 1.66)
    pub ulCodePageRange1: ULONG,
    pub ulCodePageRange2: ULONG,
    // version 2 (OpenType 1.2)
    pub sxHeight: SHORT,
    pub sCapHeight: SHORT,
    pub usDefaultChar: USHORT,
    pub usBreakChar: USHORT,
    pub usMaxContext: USHORT,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct tt_hhea {
    pub majorVersion: u16,
    pub minorVersion: u16,
    pub ascender: i16,
    pub descender: i16,
    pub linegap: i16,
    pub advanceWidthMax: u16,
    pub minLeftSideBearing: i16,
    pub minRightSideBearing: i16,
    pub xMaxExtent: i16,
    pub caretSlopeRise: i16,
    pub caretSlopeRun: i16,
    pub caretOffset: i16,
    pub reserved: [i16; 4],
    pub metricDataFormat: i16,
    pub numberOfHMetrics: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct sbix_header {
    pub version: u16,
    pub flags: u16,
    pub num_strikes: u32,
    pub strike_offset: [u32; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct sbix_strike {
    pub ppem: u16,
    pub ppi: u16,
    pub glyphdata_offsets: [u32; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct sbix_glyph_data {
    pub originOffsetX: i16,
    pub originOffsetY: i16,
    pub graphic_type: u32,
    pub data: [u8; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct maxp {
    pub version: DWORD,
    pub num_glyphs: WORD,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct cblc_header {
    pub major_version: u16,
    pub minor_version: u16,
    pub num_sizes: u32,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct sbit_line_metrics {
    pub ascender: i8,
    pub descender: i8,
    pub widthMax: u8,
    pub caretSlopeNumerator: i8,
    pub caretSlopeDenominator: i8,
    pub caretOffset: i8,
    pub minOriginSB: i8,
    pub minAdvanceSB: i8,
    pub maxBeforeBL: i8,
    pub minAfterBL: i8,
    pub pad1: i8,
    pub pad2: i8,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct cblc_bitmapsize_table {
    pub indexSubTableArrayOffset: u32,
    pub indexTablesSize: u32,
    pub numberofIndexSubTables: u32,
    pub colorRef: u32,
    pub hori: sbit_line_metrics,
    pub vert: sbit_line_metrics,
    pub startGlyphIndex: u16,
    pub endGlyphIndex: u16,
    pub ppemX: u8,
    pub ppemY: u8,
    pub bit_depth: u8,
    pub flags: i8,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct gasp_range {
    pub max_ppem: WORD,
    pub flags: WORD,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct gasp_header {
    pub version: WORD,
    pub num_ranges: WORD,
    pub ranges: [gasp_range; 1],
}

pub const OS2_FSSELECTION_ITALIC: u32 = 1 << 0;
pub const OS2_FSSELECTION_UNDERSCORE: u32 = 1 << 1;
pub const OS2_FSSELECTION_NEGATIVE: u32 = 1 << 2;
pub const OS2_FSSELECTION_OUTLINED: u32 = 1 << 3;
pub const OS2_FSSELECTION_STRIKEOUT: u32 = 1 << 4;
pub const OS2_FSSELECTION_BOLD: u32 = 1 << 5;
pub const OS2_FSSELECTION_REGULAR: u32 = 1 << 6;
pub const OS2_FSSELECTION_USE_TYPO_METRICS: u32 = 1 << 7;
pub const OS2_FSSELECTION_WWS: u32 = 1 << 8;
pub const OS2_FSSELECTION_OBLIQUE: u32 = 1 << 9;

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct name_record {
    pub platformID: u16,
    pub encodingID: u16,
    pub languageID: u16,
    pub nameID: u16,
    pub length: u16,
    pub offset: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct name_header {
    pub format: u16,
    pub count: u16,
    pub stringOffset: u16,
    pub records: [name_record; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct vdmx_header {
    pub version: u16,
    pub num_recs: u16,
    pub num_ratios: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct vdmx_ratio {
    pub bCharSet: u8,
    pub xRatio: u8,
    pub yStartRatio: u8,
    pub yEndRatio: u8,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct vdmx_vtable {
    pub yPelHeight: u16,
    pub yMax: i16,
    pub yMin: i16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct vdmx_group {
    pub recs: u16,
    pub startsz: u8,
    pub endsz: u8,
    pub entries: [vdmx_vtable; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_feature_record {
    pub tag: u32,
    pub offset: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_feature_list {
    pub feature_count: u16,
    pub features: [ot_feature_record; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_langsys {
    pub lookup_order: u16,
    pub required_feature_index: u16,
    pub feature_count: u16,
    pub feature_index: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_langsys_record {
    pub tag: u32,
    pub langsys: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_script {
    pub default_langsys: u16,
    pub langsys_count: u16,
    pub langsys: [ot_langsys_record; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_script_record {
    pub tag: u32,
    pub script: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_script_list {
    pub script_count: u16,
    pub scripts: [ot_script_record; 1],
}

pub const GDEF_CLASS_UNCLASSIFIED: i32 = 0;
pub const GDEF_CLASS_BASE: i32 = 1;
pub const GDEF_CLASS_LIGATURE: i32 = 2;
pub const GDEF_CLASS_MARK: i32 = 3;
pub const GDEF_CLASS_COMPONENT: i32 = 4;
pub const GDEF_CLASS_MAX: i32 = GDEF_CLASS_COMPONENT;

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct gdef_header {
    pub major_version: u16,
    pub minor_version: u16,
    pub classdef: u16,
    pub attach_list: u16,
    pub ligcaret_list: u16,
    pub markattach_classdef: u16,
    pub markglyphsetdef: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gdef_classdef_format1 {
    pub format: u16,
    pub start_glyph: u16,
    pub glyph_count: u16,
    pub classes: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gdef_class_range {
    pub start_glyph: u16,
    pub end_glyph: u16,
    pub glyph_class: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gdef_classdef_format2 {
    pub format: u16,
    pub range_count: u16,
    pub ranges: [ot_gdef_class_range; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gdef_markglyphsets {
    pub format: u16,
    pub count: u16,
    pub offsets: [u32; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct gpos_gsub_header {
    pub major_version: u16,
    pub minor_version: u16,
    pub script_list: u16,
    pub feature_list: u16,
    pub lookup_list: u16,
}

pub const LOOKUP_FLAG_RTL: u32 = 0x1;
pub const LOOKUP_FLAG_IGNORE_BASE: u32 = 0x2;
pub const LOOKUP_FLAG_IGNORE_LIGATURES: u32 = 0x4;
pub const LOOKUP_FLAG_IGNORE_MARKS: u32 = 0x8;
pub const LOOKUP_FLAG_IGNORE_MASK: u32 = 0xe;
pub const LOOKUP_FLAG_USE_MARK_FILTERING_SET: u32 = 0x10;
pub const LOOKUP_FLAG_MARK_ATTACHMENT_TYPE: u32 = 0xff00;

pub const GLYPH_ATTACH_NONE: i32 = 0;
pub const GLYPH_ATTACH_MARK: i32 = 1;
pub const GLYPH_ATTACH_CURSIVE: i32 = 2;

pub const GLYPH_PROP_BASE: u32 = LOOKUP_FLAG_IGNORE_BASE;
pub const GLYPH_PROP_LIGATURE: u32 = LOOKUP_FLAG_IGNORE_LIGATURES;
pub const GLYPH_PROP_MARK: u32 = LOOKUP_FLAG_IGNORE_MARKS;
pub const GLYPH_PROP_ZWNJ: u32 = 0x10;
pub const GLYPH_PROP_ZWJ: u32 = 0x20;
pub const GLYPH_PROP_IGNORABLE: u32 = 0x40;
pub const GLYPH_PROP_HIDDEN: u32 = 0x80;
pub const GLYPH_PROP_MARK_ATTACH_CLASS_MASK: u32 = 0xff00;
pub const GLYPH_PROP_ATTACH_TYPE_MASK: u32 = 0xff0000;

pub const GPOS_LOOKUP_SINGLE_ADJUSTMENT: i32 = 1;
pub const GPOS_LOOKUP_PAIR_ADJUSTMENT: i32 = 2;
pub const GPOS_LOOKUP_CURSIVE_ATTACHMENT: i32 = 3;
pub const GPOS_LOOKUP_MARK_TO_BASE_ATTACHMENT: i32 = 4;
pub const GPOS_LOOKUP_MARK_TO_LIGATURE_ATTACHMENT: i32 = 5;
pub const GPOS_LOOKUP_MARK_TO_MARK_ATTACHMENT: i32 = 6;
pub const GPOS_LOOKUP_CONTEXTUAL_POSITION: i32 = 7;
pub const GPOS_LOOKUP_CONTEXTUAL_CHAINING_POSITION: i32 = 8;
pub const GPOS_LOOKUP_EXTENSION_POSITION: i32 = 9;

pub const GSUB_LOOKUP_SINGLE_SUBST: i32 = 1;
pub const GSUB_LOOKUP_MULTIPLE_SUBST: i32 = 2;
pub const GSUB_LOOKUP_ALTERNATE_SUBST: i32 = 3;
pub const GSUB_LOOKUP_LIGATURE_SUBST: i32 = 4;
pub const GSUB_LOOKUP_CONTEXTUAL_SUBST: i32 = 5;
pub const GSUB_LOOKUP_CHAINING_CONTEXTUAL_SUBST: i32 = 6;
pub const GSUB_LOOKUP_EXTENSION_SUBST: i32 = 7;
pub const GSUB_LOOKUP_REVERSE_CHAINING_CONTEXTUAL_SUBST: i32 = 8;

pub const GPOS_VALUE_X_PLACEMENT: u32 = 0x1;
pub const GPOS_VALUE_Y_PLACEMENT: u32 = 0x2;
pub const GPOS_VALUE_X_ADVANCE: u32 = 0x4;
pub const GPOS_VALUE_Y_ADVANCE: u32 = 0x8;
pub const GPOS_VALUE_X_PLACEMENT_DEVICE: u32 = 0x10;
pub const GPOS_VALUE_Y_PLACEMENT_DEVICE: u32 = 0x20;
pub const GPOS_VALUE_X_ADVANCE_DEVICE: u32 = 0x40;
pub const GPOS_VALUE_Y_ADVANCE_DEVICE: u32 = 0x80;

pub const OPENTYPE_PLATFORM_UNICODE: i32 = 0;
pub const OPENTYPE_PLATFORM_MAC: i32 = 1;
pub const OPENTYPE_PLATFORM_ISO: i32 = 2;
pub const OPENTYPE_PLATFORM_WIN: i32 = 3;
pub const OPENTYPE_PLATFORM_CUSTOM: i32 = 4;

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsubgpos_extension_format1 {
    pub format: u16,
    pub lookup_type: u16,
    pub extension_offset: u32,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_singlesubst_format1 {
    pub format: u16,
    pub coverage: u16,
    pub delta: i16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_singlesubst_format2 {
    pub format: u16,
    pub coverage: u16,
    pub count: u16,
    pub substitutes: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_multsubst_format1 {
    pub format: u16,
    pub coverage: u16,
    pub seq_count: u16,
    pub seq: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_altsubst_format1 {
    pub format: u16,
    pub coverage: u16,
    pub count: u16,
    pub sets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_ligsubst_format1 {
    pub format: u16,
    pub coverage: u16,
    pub lig_set_count: u16,
    pub lig_sets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_ligset {
    pub count: u16,
    pub offsets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsub_lig {
    pub lig_glyph: u16,
    pub comp_count: u16,
    pub components: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsubgpos_context_format1 {
    pub format: u16,
    pub coverage: u16,
    pub ruleset_count: u16,
    pub rulesets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gsubgpos_ruleset {
    pub count: u16,
    pub offsets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_feature {
    pub feature_params: u16,
    pub lookup_count: u16,
    pub lookuplist_index: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_lookup_list {
    pub lookup_count: u16,
    pub lookup: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_lookup_table {
    pub lookup_type: u16,
    pub flags: u16,
    pub subtable_count: u16,
    pub subtable: [u16; 1],
}

pub const GLYPH_NOT_COVERED: u32 = !0u32;

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_coverage_format1 {
    pub format: u16,
    pub glyph_count: u16,
    pub glyphs: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_coverage_range {
    pub start_glyph: u16,
    pub end_glyph: u16,
    pub startcoverage_index: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_coverage_format2 {
    pub format: u16,
    pub range_count: u16,
    pub ranges: [ot_coverage_range; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_device_table {
    pub start_size: u16,
    pub end_size: u16,
    pub format: u16,
    pub values: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_singlepos_format1 {
    pub format: u16,
    pub coverage: u16,
    pub value_format: u16,
    pub value: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_singlepos_format2 {
    pub format: u16,
    pub coverage: u16,
    pub value_format: u16,
    pub value_count: u16,
    pub values: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_pairvalue {
    pub second_glyph: u16,
    pub data: [u8; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_pairset {
    pub pairvalue_count: u16,
    pub pairvalues: [ot_gpos_pairvalue; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_pairpos_format1 {
    pub format: u16,
    pub coverage: u16,
    pub value_format1: u16,
    pub value_format2: u16,
    pub pairset_count: u16,
    pub pairsets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_pairpos_format2 {
    pub format: u16,
    pub coverage: u16,
    pub value_format1: u16,
    pub value_format2: u16,
    pub class_def1: u16,
    pub class_def2: u16,
    pub class1_count: u16,
    pub class2_count: u16,
    pub values: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_anchor_format1 {
    pub format: u16,
    pub x_coord: i16,
    pub y_coord: i16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_anchor_format2 {
    pub format: u16,
    pub x_coord: i16,
    pub y_coord: i16,
    pub anchor_point: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_anchor_format3 {
    pub format: u16,
    pub x_coord: i16,
    pub y_coord: i16,
    pub x_dev_offset: u16,
    pub y_dev_offset: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_cursive_format1 {
    pub format: u16,
    pub coverage: u16,
    pub count: u16,
    pub anchors: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_mark_record {
    pub mark_class: u16,
    pub mark_anchor: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_mark_array {
    pub count: u16,
    pub records: [ot_gpos_mark_record; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_base_array {
    pub count: u16,
    pub offsets: [u16; 1],
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_mark_to_base_format1 {
    pub format: u16,
    pub mark_coverage: u16,
    pub base_coverage: u16,
    pub mark_class_count: u16,
    pub mark_array: u16,
    pub base_array: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_mark_to_lig_format1 {
    pub format: u16,
    pub mark_coverage: u16,
    pub lig_coverage: u16,
    pub mark_class_count: u16,
    pub mark_array: u16,
    pub lig_array: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct ot_gpos_mark_to_mark_format1 {
    pub format: u16,
    pub mark1_coverage: u16,
    pub mark2_coverage: u16,
    pub mark_class_count: u16,
    pub mark1_array: u16,
    pub mark2_array: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct kern_header {
    pub version: u16,
    pub table_count: u16,
}

#[repr(C, packed(2))]
#[derive(Copy, Clone)]
pub struct kern_subtable_header {
    pub version: u16,
    pub length: u16,
    pub coverage: u16,
}

// #pragma pack(pop) region ends.

pub const TT_NAME_WINDOWS_ENCODING_SYMBOL: i32 = 0;
pub const TT_NAME_WINDOWS_ENCODING_UNICODE_BMP: i32 = 1;
pub const TT_NAME_WINDOWS_ENCODING_SJIS: i32 = 2;
pub const TT_NAME_WINDOWS_ENCODING_PRC: i32 = 3;
pub const TT_NAME_WINDOWS_ENCODING_BIG5: i32 = 4;
pub const TT_NAME_WINDOWS_ENCODING_WANSUNG: i32 = 5;
pub const TT_NAME_WINDOWS_ENCODING_JOHAB: i32 = 6;
pub const TT_NAME_WINDOWS_ENCODING_RESERVED1: i32 = 7;
pub const TT_NAME_WINDOWS_ENCODING_RESERVED2: i32 = 8;
pub const TT_NAME_WINDOWS_ENCODING_RESERVED3: i32 = 9;
pub const TT_NAME_WINDOWS_ENCODING_UNICODE_FULL: i32 = 10;

pub const TT_NAME_MAC_ENCODING_ROMAN: i32 = 0;
pub const TT_NAME_MAC_ENCODING_JAPANESE: i32 = 1;
pub const TT_NAME_MAC_ENCODING_TRAD_CHINESE: i32 = 2;
pub const TT_NAME_MAC_ENCODING_KOREAN: i32 = 3;
pub const TT_NAME_MAC_ENCODING_ARABIC: i32 = 4;
pub const TT_NAME_MAC_ENCODING_HEBREW: i32 = 5;
pub const TT_NAME_MAC_ENCODING_GREEK: i32 = 6;
pub const TT_NAME_MAC_ENCODING_RUSSIAN: i32 = 7;
pub const TT_NAME_MAC_ENCODING_RSYMBOL: i32 = 8;
pub const TT_NAME_MAC_ENCODING_DEVANAGARI: i32 = 9;
pub const TT_NAME_MAC_ENCODING_GURMUKHI: i32 = 10;
pub const TT_NAME_MAC_ENCODING_GUJARATI: i32 = 11;
pub const TT_NAME_MAC_ENCODING_ORIYA: i32 = 12;
pub const TT_NAME_MAC_ENCODING_BENGALI: i32 = 13;
pub const TT_NAME_MAC_ENCODING_TAMIL: i32 = 14;
pub const TT_NAME_MAC_ENCODING_TELUGU: i32 = 15;
pub const TT_NAME_MAC_ENCODING_KANNADA: i32 = 16;
pub const TT_NAME_MAC_ENCODING_MALAYALAM: i32 = 17;
pub const TT_NAME_MAC_ENCODING_SINHALESE: i32 = 18;
pub const TT_NAME_MAC_ENCODING_BURMESE: i32 = 19;
pub const TT_NAME_MAC_ENCODING_KHMER: i32 = 20;
pub const TT_NAME_MAC_ENCODING_THAI: i32 = 21;
pub const TT_NAME_MAC_ENCODING_LAOTIAN: i32 = 22;
pub const TT_NAME_MAC_ENCODING_GEORGIAN: i32 = 23;
pub const TT_NAME_MAC_ENCODING_ARMENIAN: i32 = 24;
pub const TT_NAME_MAC_ENCODING_SIMPL_CHINESE: i32 = 25;
pub const TT_NAME_MAC_ENCODING_TIBETAN: i32 = 26;
pub const TT_NAME_MAC_ENCODING_MONGOLIAN: i32 = 27;
pub const TT_NAME_MAC_ENCODING_GEEZ: i32 = 28;
pub const TT_NAME_MAC_ENCODING_SLAVIC: i32 = 29;
pub const TT_NAME_MAC_ENCODING_VIETNAMESE: i32 = 30;
pub const TT_NAME_MAC_ENCODING_SINDHI: i32 = 31;
pub const TT_NAME_MAC_ENCODING_UNINTERPRETED: i32 = 32;

pub const TT_NAME_MAC_LANGID_ENGLISH: i32 = 0;
pub const TT_NAME_MAC_LANGID_FRENCH: i32 = 1;
pub const TT_NAME_MAC_LANGID_GERMAN: i32 = 2;
pub const TT_NAME_MAC_LANGID_ITALIAN: i32 = 3;
pub const TT_NAME_MAC_LANGID_DUTCH: i32 = 4;
pub const TT_NAME_MAC_LANGID_SWEDISH: i32 = 5;
pub const TT_NAME_MAC_LANGID_SPANISH: i32 = 6;
pub const TT_NAME_MAC_LANGID_DANISH: i32 = 7;
pub const TT_NAME_MAC_LANGID_PORTUGUESE: i32 = 8;
pub const TT_NAME_MAC_LANGID_NORWEGIAN: i32 = 9;
pub const TT_NAME_MAC_LANGID_HEBREW: i32 = 10;
pub const TT_NAME_MAC_LANGID_JAPANESE: i32 = 11;
pub const TT_NAME_MAC_LANGID_ARABIC: i32 = 12;
pub const TT_NAME_MAC_LANGID_FINNISH: i32 = 13;
pub const TT_NAME_MAC_LANGID_GREEK: i32 = 14;
pub const TT_NAME_MAC_LANGID_ICELANDIC: i32 = 15;
pub const TT_NAME_MAC_LANGID_MALTESE: i32 = 16;
pub const TT_NAME_MAC_LANGID_TURKISH: i32 = 17;
pub const TT_NAME_MAC_LANGID_CROATIAN: i32 = 18;
pub const TT_NAME_MAC_LANGID_TRAD_CHINESE: i32 = 19;
pub const TT_NAME_MAC_LANGID_URDU: i32 = 20;
pub const TT_NAME_MAC_LANGID_HINDI: i32 = 21;
pub const TT_NAME_MAC_LANGID_THAI: i32 = 22;
pub const TT_NAME_MAC_LANGID_KOREAN: i32 = 23;
pub const TT_NAME_MAC_LANGID_LITHUANIAN: i32 = 24;
pub const TT_NAME_MAC_LANGID_POLISH: i32 = 25;
pub const TT_NAME_MAC_LANGID_HUNGARIAN: i32 = 26;
pub const TT_NAME_MAC_LANGID_ESTONIAN: i32 = 27;
pub const TT_NAME_MAC_LANGID_LATVIAN: i32 = 28;
pub const TT_NAME_MAC_LANGID_SAMI: i32 = 29;
pub const TT_NAME_MAC_LANGID_FAROESE: i32 = 30;
pub const TT_NAME_MAC_LANGID_FARSI: i32 = 31;
pub const TT_NAME_MAC_LANGID_RUSSIAN: i32 = 32;
pub const TT_NAME_MAC_LANGID_SIMPL_CHINESE: i32 = 33;
pub const TT_NAME_MAC_LANGID_FLEMISH: i32 = 34;
pub const TT_NAME_MAC_LANGID_GAELIC: i32 = 35;
pub const TT_NAME_MAC_LANGID_ALBANIAN: i32 = 36;
pub const TT_NAME_MAC_LANGID_ROMANIAN: i32 = 37;
pub const TT_NAME_MAC_LANGID_CZECH: i32 = 38;
pub const TT_NAME_MAC_LANGID_SLOVAK: i32 = 39;
pub const TT_NAME_MAC_LANGID_SLOVENIAN: i32 = 40;
pub const TT_NAME_MAC_LANGID_YIDDISH: i32 = 41;
pub const TT_NAME_MAC_LANGID_SERBIAN: i32 = 42;
pub const TT_NAME_MAC_LANGID_MACEDONIAN: i32 = 43;
pub const TT_NAME_MAC_LANGID_BULGARIAN: i32 = 44;
pub const TT_NAME_MAC_LANGID_UKRAINIAN: i32 = 45;
pub const TT_NAME_MAC_LANGID_BYELORUSSIAN: i32 = 46;
pub const TT_NAME_MAC_LANGID_UZBEK: i32 = 47;
pub const TT_NAME_MAC_LANGID_KAZAKH: i32 = 48;
pub const TT_NAME_MAC_LANGID_AZERB_CYR: i32 = 49;
pub const TT_NAME_MAC_LANGID_AZERB_ARABIC: i32 = 50;
pub const TT_NAME_MAC_LANGID_ARMENIAN: i32 = 51;
pub const TT_NAME_MAC_LANGID_GEORGIAN: i32 = 52;
pub const TT_NAME_MAC_LANGID_MOLDAVIAN: i32 = 53;
pub const TT_NAME_MAC_LANGID_KIRGHIZ: i32 = 54;
pub const TT_NAME_MAC_LANGID_TAJIKI: i32 = 55;
pub const TT_NAME_MAC_LANGID_TURKMEN: i32 = 56;
pub const TT_NAME_MAC_LANGID_MONGOLIAN: i32 = 57;
pub const TT_NAME_MAC_LANGID_MONGOLIAN_CYR: i32 = 58;
pub const TT_NAME_MAC_LANGID_PASHTO: i32 = 59;
pub const TT_NAME_MAC_LANGID_KURDISH: i32 = 60;
pub const TT_NAME_MAC_LANGID_KASHMIRI: i32 = 61;
pub const TT_NAME_MAC_LANGID_SINDHI: i32 = 62;
pub const TT_NAME_MAC_LANGID_TIBETAN: i32 = 63;
pub const TT_NAME_MAC_LANGID_NEPALI: i32 = 64;
pub const TT_NAME_MAC_LANGID_SANSKRIT: i32 = 65;
pub const TT_NAME_MAC_LANGID_MARATHI: i32 = 66;
pub const TT_NAME_MAC_LANGID_BENGALI: i32 = 67;
pub const TT_NAME_MAC_LANGID_ASSAMESE: i32 = 68;
pub const TT_NAME_MAC_LANGID_GUJARATI: i32 = 69;
pub const TT_NAME_MAC_LANGID_PUNJABI: i32 = 70;
pub const TT_NAME_MAC_LANGID_ORIYA: i32 = 71;
pub const TT_NAME_MAC_LANGID_MALAYALAM: i32 = 72;
pub const TT_NAME_MAC_LANGID_KANNADA: i32 = 73;
pub const TT_NAME_MAC_LANGID_TAMIL: i32 = 74;
pub const TT_NAME_MAC_LANGID_TELUGU: i32 = 75;
pub const TT_NAME_MAC_LANGID_SINHALESE: i32 = 76;
pub const TT_NAME_MAC_LANGID_BURMESE: i32 = 77;
pub const TT_NAME_MAC_LANGID_KHMER: i32 = 78;
pub const TT_NAME_MAC_LANGID_LAO: i32 = 79;
pub const TT_NAME_MAC_LANGID_VIETNAMESE: i32 = 80;
pub const TT_NAME_MAC_LANGID_INDONESIAN: i32 = 81;
pub const TT_NAME_MAC_LANGID_TAGALOG: i32 = 82;
pub const TT_NAME_MAC_LANGID_MALAY_ROMAN: i32 = 83;
pub const TT_NAME_MAC_LANGID_MALAY_ARABIC: i32 = 84;
pub const TT_NAME_MAC_LANGID_AMHARIC: i32 = 85;
pub const TT_NAME_MAC_LANGID_TIGRINYA: i32 = 86;
pub const TT_NAME_MAC_LANGID_GALLA: i32 = 87;
pub const TT_NAME_MAC_LANGID_SOMALI: i32 = 88;
pub const TT_NAME_MAC_LANGID_SWAHILI: i32 = 89;
pub const TT_NAME_MAC_LANGID_KINYARWANDA: i32 = 90;
pub const TT_NAME_MAC_LANGID_RUNDI: i32 = 91;
pub const TT_NAME_MAC_LANGID_NYANJA: i32 = 92;
pub const TT_NAME_MAC_LANGID_MALAGASY: i32 = 93;
pub const TT_NAME_MAC_LANGID_ESPERANTO: i32 = 94;
pub const TT_NAME_MAC_LANGID_WELSH: i32 = 128;
pub const TT_NAME_MAC_LANGID_BASQUE: i32 = 129;
pub const TT_NAME_MAC_LANGID_CATALAN: i32 = 130;
pub const TT_NAME_MAC_LANGID_LATIN: i32 = 131;
pub const TT_NAME_MAC_LANGID_QUECHUA: i32 = 132;
pub const TT_NAME_MAC_LANGID_GUARANI: i32 = 133;
pub const TT_NAME_MAC_LANGID_AYMARA: i32 = 134;
pub const TT_NAME_MAC_LANGID_TATAR: i32 = 135;
pub const TT_NAME_MAC_LANGID_UIGHUR: i32 = 136;
pub const TT_NAME_MAC_LANGID_DZONGKHA: i32 = 137;
pub const TT_NAME_MAC_LANGID_JAVANESE: i32 = 138;
pub const TT_NAME_MAC_LANGID_SUNDANESE: i32 = 139;
pub const TT_NAME_MAC_LANGID_GALICIAN: i32 = 140;
pub const TT_NAME_MAC_LANGID_AFRIKAANS: i32 = 141;
pub const TT_NAME_MAC_LANGID_BRETON: i32 = 142;
pub const TT_NAME_MAC_LANGID_INUKTITUT: i32 = 143;
pub const TT_NAME_MAC_LANGID_SCOTTISH_GAELIC: i32 = 144;
pub const TT_NAME_MAC_LANGID_MANX_GAELIC: i32 = 145;
pub const TT_NAME_MAC_LANGID_IRISH_GAELIC: i32 = 146;
pub const TT_NAME_MAC_LANGID_TONGAN: i32 = 147;
pub const TT_NAME_MAC_LANGID_GREEK_POLYTONIC: i32 = 148;
pub const TT_NAME_MAC_LANGID_GREENLANDIC: i32 = 149;
pub const TT_NAME_MAC_LANGID_AZER_ROMAN: i32 = 150;

// name_mac_langid_to_locale: defined exactly by c2rust's file-scope data -- do not emit it

pub const OPENTYPE_STRING_COPYRIGHT_NOTICE: i32 = 0;
pub const OPENTYPE_STRING_FAMILY_NAME: i32 = 1;
pub const OPENTYPE_STRING_SUBFAMILY_NAME: i32 = 2;
pub const OPENTYPE_STRING_UNIQUE_IDENTIFIER: i32 = 3;
pub const OPENTYPE_STRING_FULL_FONTNAME: i32 = 4;
pub const OPENTYPE_STRING_VERSION_STRING: i32 = 5;
pub const OPENTYPE_STRING_POSTSCRIPT_FONTNAME: i32 = 6;
pub const OPENTYPE_STRING_TRADEMARK: i32 = 7;
pub const OPENTYPE_STRING_MANUFACTURER: i32 = 8;
pub const OPENTYPE_STRING_DESIGNER: i32 = 9;
pub const OPENTYPE_STRING_DESCRIPTION: i32 = 10;
pub const OPENTYPE_STRING_VENDOR_URL: i32 = 11;
pub const OPENTYPE_STRING_DESIGNER_URL: i32 = 12;
pub const OPENTYPE_STRING_LICENSE_DESCRIPTION: i32 = 13;
pub const OPENTYPE_STRING_LICENSE_INFO_URL: i32 = 14;
pub const OPENTYPE_STRING_RESERVED_ID15: i32 = 15;
pub const OPENTYPE_STRING_TYPOGRAPHIC_FAMILY_NAME: i32 = 16;
pub const OPENTYPE_STRING_TYPOGRAPHIC_SUBFAMILY_NAME: i32 = 17;
pub const OPENTYPE_STRING_COMPATIBLE_FULLNAME: i32 = 18;
pub const OPENTYPE_STRING_SAMPLE_TEXT: i32 = 19;
pub const OPENTYPE_STRING_POSTSCRIPT_CID_NAME: i32 = 20;
pub const OPENTYPE_STRING_WWS_FAMILY_NAME: i32 = 21;
pub const OPENTYPE_STRING_WWS_SUBFAMILY_NAME: i32 = 22;

// dwriteid_to_opentypeid: defined exactly by c2rust's file-scope data -- do not emit it

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpal_header_0 {
    pub version: u16,
    pub num_palette_entries: u16,
    pub num_palettes: u16,
    pub num_color_records: u16,
    pub offset_first_color_record: u32,
    pub color_record_indices: [u16; 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpal_color_record {
    pub blue: u8,
    pub green: u8,
    pub red: u8,
    pub alpha: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct colr_header {
    pub version: u16,
    pub num_baseglyph_records: u16,
    pub offset_baseglyph_records: u32,
    pub offset_layer_records: u32,
    pub num_layer_records: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct colr_baseglyph_record {
    pub glyph: u16,
    pub first_layer_index: u16,
    pub num_layers: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct colr_layer_record {
    pub glyph: u16,
    pub palette_index: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct meta_data_map {
    pub tag: u32,
    pub offset: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct meta_header {
    pub version: u32,
    pub flags: u32,
    pub reserved: u32,
    pub data_maps_count: u32,
    pub maps: [meta_data_map; 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fvar_header {
    pub major_version: u16,
    pub minor_version: u16,
    pub axes_array_offset: u16,
    pub reserved: u16,
    pub axis_count: u16,
    pub axis_size: u16,
    pub instance_count: u16,
    pub instance_size: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct var_axis_record {
    pub tag: u32,
    pub min_value: i32,
    pub default_value: i32,
    pub max_value: i32,
    pub flags: u16,
    pub nameid: u16,
}

pub type dwrite_fontfile_analyzer = Option<unsafe extern "C" fn(
    *mut IDWriteFontFileStream,
    *mut UINT32,
    *mut DWRITE_FONT_FILE_TYPE,
    *mut DWRITE_FONT_FACE_TYPE,
) -> HRESULT>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cmap_format4_compare_context {
    pub cmap: *const dwrite_cmap,
    pub ch: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct coverage_compare_format1_context {
    pub glyph: UINT16,
    pub table_base: *const UINT16,
    pub coverage_index: *mut u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct lookup {
    pub index: u16,
    pub type_: u16,
    pub subtable_count: u16,
    pub mask: u32,
    pub flags: u32,
    pub offset: u32,
    // C bitfields: `unsigned int auto_zwnj : 1;` (bit 0) and `unsigned int auto_zwj : 1;` (bit 1)
    pub _bitfield_1: u32,
}
impl lookup {
    #[inline]
    pub fn auto_zwnj(&self) -> u32 {
        (self._bitfield_1 >> 0) & 0x1
    }
    #[inline]
    pub fn set_auto_zwnj(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x1 << 0)) | (((val as u32) & 0x1) << 0);
    }
    #[inline]
    pub fn auto_zwj(&self) -> u32 {
        (self._bitfield_1 >> 1) & 0x1
    }
    #[inline]
    pub fn set_auto_zwj(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x1 << 1)) | (((val as u32) & 0x1) << 1);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ot_lookup {
    pub offset: u32,
    pub subtable_count: u32,
    pub flags: u32,
}

pub const ITER_NO: i32 = 0;
pub const ITER_YES: i32 = 1;
pub const ITER_MAYBE: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct match_data {
    pub mc: *const match_context,
    pub subtable_offset: u32,
}

pub type p_match_func = Option<unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct match_context {
    pub context: *mut scriptshaping_context,
    pub backtrack_offset: u32,
    pub input_offset: u32,
    pub lookahead_offset: u32,
    pub match_func: p_match_func,
    pub lookup: *const lookup,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct glyph_iterator {
    pub context: *mut scriptshaping_context,
    pub flags: u32,
    pub pos: u32,
    pub len: u32,
    pub mask: u32,
    pub match_func: p_match_func,
    pub glyph_data: *const UINT16,
    pub match_data: *const match_data,
    pub ignore_zwnj: u32,
    pub ignore_zwj: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ot_gdef_mark_glyph_sets {
    pub format: UINT16,
    pub count: UINT16,
    pub offsets: [DWORD; 1],
}

// static BOOL opentype_layout_apply_context(...) and opentype_layout_apply_chain_context(...):
// forward prototypes only, not emitted here.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct lookups {
    pub lookups: *mut lookup,
    pub capacity: usize,
    pub count: usize,
}

pub type p_lookup_is_glyph_covered_func =
    Option<unsafe extern "C" fn(*mut scriptshaping_context, UINT16, *const lookup) -> BOOL>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct kern_format0_compare_key {
    pub left: UINT16,
    pub right: UINT16,
}

unsafe extern "C" fn table_read_ensure(
    table: *const dwrite_fonttable,
    offset: core::ffi::c_uint,
    size: core::ffi::c_uint,
) -> *const core::ffi::c_void {
    if size > (*table).size || offset > ((*table).size as core::ffi::c_uint).wrapping_sub(size) {
        return core::ptr::null::<core::ffi::c_void>();
    }
    return (*table).data.offset(offset as isize) as *const core::ffi::c_void;
}

unsafe extern "C" fn table_read_be_word(table: *const dwrite_fonttable, offset: UINT32) -> WORD {
    let ptr: *const WORD = table_read_ensure(table, offset, core::mem::size_of::<WORD>() as UINT32) as *const WORD;
    return if !ptr.is_null() {
        GET_BE_WORD!(*ptr)
    } else {
        0
    };
}

unsafe extern "C" fn table_read_be_dword(table: *const dwrite_fonttable, offset: ::core::ffi::c_uint) -> DWORD {
    let ptr: *const DWORD = table_read_ensure(table, offset, ::core::mem::size_of::<DWORD>() as ::core::ffi::c_uint) as *const DWORD;
    return if !ptr.is_null() { GET_BE_DWORD!(*ptr) } else { 0 };
}

unsafe extern "C" fn table_read_be_fixed(table: *const dwrite_fonttable, offset: u32) -> f32 {
    return ((table_read_be_dword(table, offset) as i32) as f64 / 65536.0) as f32;
}

unsafe extern "C" fn table_read_dword(table: *const dwrite_fonttable, offset: ::core::ffi::c_uint) -> DWORD {
    let ptr: *const DWORD = table_read_ensure(
        table,
        offset,
        core::mem::size_of::<DWORD>() as ::core::ffi::c_uint,
    ) as *const DWORD;
    if !ptr.is_null() { *ptr } else { 0 }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_try_get_font_table(
    stream_desc: *const file_stream_desc,
    tag: UINT32,
    table_data: *mut *const ::core::ffi::c_void,
    table_context: *mut *mut ::core::ffi::c_void,
    table_size: *mut UINT32,
    found: *mut BOOL,
) -> HRESULT {
    let mut table_directory_context: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut sfnt_context: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut table_record: *const ot_table_record = ::core::ptr::null();
    let mut table_dir: *const ot_table_dir = ::core::ptr::null();
    let mut table_offset: UINT32 = 0;
    let mut table_count: UINT16 = 0;
    let mut hr: HRESULT = 0;

    if !found.is_null() {
        *found = (FALSE as i32);
    }
    if !table_size.is_null() {
        *table_size = 0;
    }

    *table_data = ::core::ptr::null();
    *table_context = ::core::ptr::null_mut();

    if (*stream_desc).face_type as ::core::ffi::c_uint
        == DWRITE_FONT_FACE_TYPE_OPENTYPE_COLLECTION as ::core::ffi::c_uint
    {
        let mut ttc_header: *const ttc_header = ::core::ptr::null();
        let mut ttc_context: *mut ::core::ffi::c_void = ::core::ptr::null_mut();

        hr = IDWriteFontFileStream_ReadFileFragment(
            (*stream_desc).stream,
            &raw mut ttc_header as *mut *const ::core::ffi::c_void,
            0 as UINT64,
            ::core::mem::size_of::<ttc_header>() as UINT64,
            &raw mut ttc_context,
        );
        if hr >= 0 {
            if ((*stream_desc).face_index as UINT32) >= GET_BE_DWORD!((*ttc_header).num_fonts) {
                hr = E_INVALIDARG;
            } else {
                table_offset = GET_BE_DWORD!(
                    *(&raw const (*ttc_header).offsets as *const UINT32)
                        .offset((*stream_desc).face_index as isize),
                );
                hr = IDWriteFontFileStream_ReadFileFragment(
                    (*stream_desc).stream,
                    &raw mut table_dir as *mut *const ::core::ffi::c_void,
                    table_offset as UINT64,
                    ::core::mem::size_of::<ot_table_dir>() as UINT64,
                    &raw mut sfnt_context,
                );
            }
            IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, ttc_context);
        }
    } else {
        hr = IDWriteFontFileStream_ReadFileFragment(
            (*stream_desc).stream,
            &raw mut table_dir as *mut *const ::core::ffi::c_void,
            0 as UINT64,
            ::core::mem::size_of::<ot_table_dir>() as UINT64,
            &raw mut sfnt_context,
        );
    }

    if hr < 0 {
        return hr;
    }

    table_count = GET_BE_WORD!((*table_dir).numTables) as UINT16;
    table_offset = table_offset.wrapping_add(::core::mem::size_of::<ot_table_dir>() as UINT32);

    IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, sfnt_context);

    hr = IDWriteFontFileStream_ReadFileFragment(
        (*stream_desc).stream,
        &raw mut table_record as *mut *const ::core::ffi::c_void,
        table_offset as UINT64,
        (table_count as UINT64).wrapping_mul(::core::mem::size_of::<ot_table_record>() as UINT64),
        &raw mut table_directory_context,
    );
    if hr == S_OK {
        let mut i: UINT16 = 0;

        i = 0 as UINT16;
        while (i as ::core::ffi::c_int) < (table_count as ::core::ffi::c_int) {
            if (*table_record).tag == tag {
                let offset: UINT32 = GET_BE_DWORD!((*table_record).offset);
                let length: UINT32 = GET_BE_DWORD!((*table_record).length);

                if !found.is_null() {
                    *found = (TRUE as i32);
                }
                if !table_size.is_null() {
                    *table_size = length;
                }
                hr = IDWriteFontFileStream_ReadFileFragment(
                    (*stream_desc).stream,
                    table_data,
                    offset as UINT64,
                    length as UINT64,
                    table_context,
                );
                break;
            }
            table_record = table_record.offset(1);
            i = i.wrapping_add(1);
        }

        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, table_directory_context);
    }

    return hr;
}

unsafe extern "C" fn opentype_get_font_table(
    stream_desc: *const file_stream_desc,
    tag: UINT32,
    table: *mut dwrite_fonttable,
) -> HRESULT {
    return opentype_try_get_font_table(
        stream_desc,
        tag,
        core::ptr::addr_of_mut!((*table).data) as *mut *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*table).context),
        core::ptr::addr_of_mut!((*table).size),
        core::ptr::addr_of_mut!((*table).exists),
    );
}
#[no_mangle]
pub unsafe extern "C" fn is_face_type_supported(type_: DWRITE_FONT_FACE_TYPE) -> BOOL {
    return ((type_ == DWRITE_FONT_FACE_TYPE_CFF)
        || (type_ == DWRITE_FONT_FACE_TYPE_TRUETYPE)
        || (type_ == DWRITE_FONT_FACE_TYPE_OPENTYPE_COLLECTION)
        || (type_ == DWRITE_FONT_FACE_TYPE_RAW_CFF)) as BOOL;
}

unsafe extern "C" fn opentype_ttc_analyzer(
    stream: *mut IDWriteFontFileStream,
    font_count: *mut UINT32,
    file_type: *mut DWRITE_FONT_FILE_TYPE,
    face_type: *mut DWRITE_FONT_FACE_TYPE,
) -> HRESULT {
    let mut header: *const ttc_header = core::ptr::null::<ttc_header>();
    let mut context: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hr: HRESULT;

    hr = IDWriteFontFileStream_ReadFileFragment(
        stream,
        core::ptr::addr_of_mut!(header) as *mut *const core::ffi::c_void,
        0 as UINT64,
        core::mem::size_of::<ttc_header>() as UINT64,
        core::ptr::addr_of_mut!(context),
    );
    if hr < 0 {
        return hr;
    }

    if (*header).tag == MS_TTCF_TAG as UINT32 {
        *font_count = GET_BE_DWORD!((*header).num_fonts);
        *file_type = DWRITE_FONT_FILE_TYPE_OPENTYPE_COLLECTION;
        *face_type = DWRITE_FONT_FACE_TYPE_OPENTYPE_COLLECTION;
    }

    IDWriteFontFileStream_ReleaseFileFragment(stream, context);

    return if *file_type != DWRITE_FONT_FILE_TYPE_UNKNOWN {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "C" fn opentype_ttf_analyzer(mut stream: *mut IDWriteFontFileStream, mut font_count: *mut UINT32, mut file_type: *mut DWRITE_FONT_FILE_TYPE, mut face_type: *mut DWRITE_FONT_FACE_TYPE) -> HRESULT {
    let mut stream_desc: file_stream_desc = file_stream_desc {
        stream: stream,
        face_type: DWRITE_FONT_FACE_TYPE_CFF,
        face_index: 0,
    };
    let mut colr_header: *const colr_header = core::ptr::null::<colr_header>();
    let mut colr: dwrite_fonttable = dwrite_fonttable {
        data: core::ptr::null::<BYTE>(),
        context: core::ptr::null_mut::<core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut header: *const DWORD = core::ptr::null::<DWORD>();
    let mut context: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hr: HRESULT = 0;

    hr = IDWriteFontFileStream_ReadFileFragment(
        stream,
        core::ptr::addr_of_mut!(header) as *mut *const core::ffi::c_void,
        0 as UINT64,
        core::mem::size_of::<DWORD>() as UINT64,
        core::ptr::addr_of_mut!(context),
    );
    if hr < 0 {
        return hr;
    }

    if GET_BE_DWORD!(*header) == 0x10000 {
        stream_desc.face_type = DWRITE_FONT_FACE_TYPE_TRUETYPE;
    }

    IDWriteFontFileStream_ReleaseFileFragment(stream, context);

    if stream_desc.face_type != DWRITE_FONT_FACE_TYPE_TRUETYPE {
        return S_FALSE;
    }

    opentype_get_font_table(core::ptr::addr_of_mut!(stream_desc), MS_COLR_TAG, core::ptr::addr_of_mut!(colr));
    if !colr.data.is_null()
        && {
            colr_header = table_read_ensure(
                core::ptr::addr_of_mut!(colr),
                0 as UINT32,
                core::mem::size_of::<DWORD>() as UINT32,
            ) as *const colr_header;
            !colr_header.is_null()
        }
        && (*colr_header).version != 0
        && (*colr_header).num_baseglyph_records == 0
    {
        WINE_FIXME!("COLR version %d, skipping font.\n", RtlUshortByteSwap((*colr_header).version as USHORT) as core::ffi::c_int);
        return S_FALSE;
    }

    *font_count = 1;
    *file_type = DWRITE_FONT_FILE_TYPE_TRUETYPE;
    *face_type = DWRITE_FONT_FACE_TYPE_TRUETYPE;
    return S_OK;
}

unsafe extern "C" fn opentype_otf_analyzer(
    stream: *mut IDWriteFontFileStream,
    font_count: *mut UINT32,
    file_type: *mut DWRITE_FONT_FILE_TYPE,
    face_type: *mut DWRITE_FONT_FACE_TYPE,
) -> HRESULT {
    let mut header: *const DWORD = core::ptr::null();
    let mut context: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IDWriteFontFileStream_ReadFileFragment(
        stream,
        core::ptr::addr_of_mut!(header) as *mut *const core::ffi::c_void,
        0 as UINT64,
        core::mem::size_of::<DWORD>() as UINT64,
        core::ptr::addr_of_mut!(context),
    );
    if hr < 0 {
        return hr;
    }

    if RtlUlongByteSwap(*header) == MS_OTTO_TAG as ULONG {
        *font_count = 1 as UINT32;
        *file_type = DWRITE_FONT_FILE_TYPE_CFF;
        *face_type = DWRITE_FONT_FACE_TYPE_CFF;
    }

    IDWriteFontFileStream_ReleaseFileFragment(stream, context);

    return if *file_type != DWRITE_FONT_FILE_TYPE_UNKNOWN {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "C" fn opentype_type1_analyzer(
    stream: *mut IDWriteFontFileStream,
    font_count: *mut UINT32,
    file_type: *mut DWRITE_FONT_FILE_TYPE,
    face_type: *mut DWRITE_FONT_FACE_TYPE,
) -> HRESULT {
    // Specified in Adobe TechNote #5178
    #[repr(C, packed)]
    struct pfm_header {
        dfVersion: u16,
        dfSize: u32,
        data0: [i8; 95],
        dfDevice: u32,
        data1: [i8; 12],
    }
    #[repr(C, packed)]
    struct type1_header {
        tag: u16,
        data: [i8; 14],
    }

    let mut header: *const type1_header = core::ptr::null();
    let mut context: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IDWriteFontFileStream_ReadFileFragment(
        stream,
        core::ptr::addr_of_mut!(header) as *mut *const core::ffi::c_void,
        0 as UINT64,
        core::mem::size_of::<type1_header>() as UINT64,
        core::ptr::addr_of_mut!(context),
    );
    if hr < 0 {
        return hr;
    }

    // tag is followed by plain text section
    if (*header).tag == 0x8001
        && (memcmp(
            core::ptr::addr_of!((*header).data) as *const core::ffi::c_void,
            b"%!PS-AdobeFont\0".as_ptr() as *const core::ffi::c_void,
            14 as usize,
        ) == 0
            || memcmp(
                core::ptr::addr_of!((*header).data) as *const core::ffi::c_void,
                b"%!FontType\0".as_ptr() as *const core::ffi::c_void,
                10 as usize,
            ) == 0)
    {
        *font_count = 1;
        *file_type = DWRITE_FONT_FILE_TYPE_TYPE1_PFB;
        *face_type = DWRITE_FONT_FACE_TYPE_TYPE1;
    }

    IDWriteFontFileStream_ReleaseFileFragment(stream, context);

    // let's see if it's a .pfm metrics file
    if *file_type == DWRITE_FONT_FILE_TYPE_UNKNOWN {
        let mut pfm_header_p: *const pfm_header = core::ptr::null();
        let mut filesize: UINT64 = 0;
        let mut offset: u32 = 0;
        let mut header_checked: BOOL = 0;

        hr = IDWriteFontFileStream_GetFileSize(stream, core::ptr::addr_of_mut!(filesize));
        if hr < 0 {
            return hr;
        }

        hr = IDWriteFontFileStream_ReadFileFragment(
            stream,
            core::ptr::addr_of_mut!(pfm_header_p) as *mut *const core::ffi::c_void,
            0 as UINT64,
            core::mem::size_of::<pfm_header>() as UINT64,
            core::ptr::addr_of_mut!(context),
        );
        if hr < 0 {
            return hr;
        }

        offset = (*pfm_header_p).dfDevice;
        header_checked = ((*pfm_header_p).dfVersion == 0x100
            && (*pfm_header_p).dfSize as UINT64 == filesize) as BOOL;
        IDWriteFontFileStream_ReleaseFileFragment(stream, context);

        // as a last test check static string in PostScript information section
        if header_checked != 0 {
            static postscript: [u8; 11] = *b"PostScript\0";
            let mut devtype_name: *mut core::ffi::c_char = core::ptr::null_mut();

            hr = IDWriteFontFileStream_ReadFileFragment(
                stream,
                core::ptr::addr_of_mut!(devtype_name) as *mut *const core::ffi::c_void,
                offset as UINT64,
                core::mem::size_of::<[u8; 11]>() as UINT64,
                core::ptr::addr_of_mut!(context),
            );
            if hr < 0 {
                return hr;
            }

            if memcmp(
                devtype_name as *const core::ffi::c_void,
                core::ptr::addr_of!(postscript) as *const core::ffi::c_void,
                core::mem::size_of::<[u8; 11]>() as usize,
            ) != 0
            {
                // not matched: no change
            } else {
                *font_count = 1;
                *file_type = DWRITE_FONT_FILE_TYPE_TYPE1_PFM;
                *face_type = DWRITE_FONT_FACE_TYPE_TYPE1;
            }

            IDWriteFontFileStream_ReleaseFileFragment(stream, context);
        }
    }

    return if *file_type != DWRITE_FONT_FILE_TYPE_UNKNOWN {
        S_OK
    } else {
        S_FALSE
    };
}
#[no_mangle]
pub unsafe extern "C" fn opentype_analyze_font(
    mut stream: *mut IDWriteFontFileStream,
    mut supported: *mut BOOL,
    mut file_type: *mut DWRITE_FONT_FILE_TYPE,
    mut face_type: *mut DWRITE_FONT_FACE_TYPE,
    mut face_count: *mut UINT32,
) -> HRESULT {
    static mut fontfile_analyzers: [dwrite_fontfile_analyzer; 5] = [
        Some(opentype_ttf_analyzer),
        Some(opentype_otf_analyzer),
        Some(opentype_ttc_analyzer),
        Some(opentype_type1_analyzer),
        None,
    ];
    let mut analyzer: *mut dwrite_fontfile_analyzer =
        core::ptr::addr_of_mut!(fontfile_analyzers) as *mut dwrite_fontfile_analyzer;
    let mut face: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_CFF;
    let mut hr: HRESULT = 0;

    if face_type.is_null() {
        face_type = core::ptr::addr_of_mut!(face);
    }

    *file_type = DWRITE_FONT_FILE_TYPE_UNKNOWN;
    *face_type = DWRITE_FONT_FACE_TYPE_UNKNOWN;
    *face_count = 0;

    while (*analyzer).is_some() {
        hr = (*analyzer).unwrap_unchecked()(
            stream, face_count, file_type, face_type,
        );
        if hr < 0 {
            return hr;
        }

        if hr == S_OK {
            break;
        }

        analyzer = analyzer.offset(1);
    }

    *supported = is_face_type_supported(*face_type);
    return S_OK;
}

unsafe extern "C" fn opentype_cmap_format0_get_glyph(cmap: *const dwrite_cmap, ch: ::core::ffi::c_uint) -> UINT16 {
    let glyphs: *const UINT8 = (*cmap).data as *const UINT8;
    return (if ch < 0xff {
        *glyphs.offset(ch as isize) as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as UINT16;
}

unsafe extern "C" fn opentype_cmap_format0_get_ranges(cmap: *const dwrite_cmap, count: u32, ranges: *mut DWRITE_UNICODE_RANGE) -> u32 {
    let _ = cmap;
    if count > 0 {
        (*ranges).first = 0;
        (*ranges).last = 255;
    }

    return 1;
}

unsafe extern "C" fn cmap_format4_compare_range(mut a: *const ::core::ffi::c_void, mut b: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut key: *const cmap_format4_compare_context = a as *const cmap_format4_compare_context;
    let mut end: *const UINT16 = b as *const UINT16;
    let mut idx: ::core::ffi::c_uint = 0;
    if (*key).ch > GET_BE_WORD!(*end) as ::core::ffi::c_uint {
        return 1;
    }
    idx = end.offset_from((*(*key).cmap).u.format4.ends) as ::core::ffi::c_uint;
    if (*key).ch < GET_BE_WORD!(*(*(*key).cmap).u.format4.starts.offset(idx as isize)) as ::core::ffi::c_uint {
        return -1;
    }
    return 0;
}

unsafe extern "C" fn opentype_cmap_format4_get_glyph(cmap: *const dwrite_cmap, ch: ::core::ffi::c_uint) -> UINT16 {
    let mut key: cmap_format4_compare_context = cmap_format4_compare_context { cmap: cmap, ch: ch };
    let mut glyph: ::core::ffi::c_uint = 0;
    let mut idx: ::core::ffi::c_uint = 0;
    let mut range_offset: ::core::ffi::c_uint = 0;
    let mut end_found: *const UINT16 = ::core::ptr::null::<UINT16>();
    end_found = bsearch(
        core::ptr::addr_of_mut!(key) as *const ::core::ffi::c_void,
        (*cmap).u.format4.ends as *const ::core::ffi::c_void,
        (*cmap).u.format4.seg_count as size_t,
        ::core::mem::size_of::<UINT16>() as size_t,
        Some(
            cmap_format4_compare_range
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) as *const UINT16;
    if end_found.is_null() {
        return 0 as UINT16;
    }
    idx = end_found.offset_from((*cmap).u.format4.ends) as ::core::ffi::c_longlong
        as ::core::ffi::c_uint;
    range_offset = GET_BE_WORD!(*(*cmap).u.format4.id_range_offset.offset(idx as isize) as UINT16)
        as ::core::ffi::c_uint;
    if range_offset == 0 {
        glyph = ch.wrapping_add(
            GET_BE_WORD!(*(*cmap).u.format4.id_delta.offset(idx as isize) as UINT16)
                as ::core::ffi::c_uint,
        );
    } else {
        let mut index: ::core::ffi::c_uint = range_offset
            .wrapping_div(2 as ::core::ffi::c_uint)
            .wrapping_add(ch.wrapping_sub(
                GET_BE_WORD!(*(*cmap).u.format4.starts.offset(idx as isize) as UINT16)
                    as ::core::ffi::c_uint,
            ))
            .wrapping_add(idx)
            .wrapping_sub((*cmap).u.format4.seg_count);
        if index >= (*cmap).u.format4.glyph_id_array_len {
            return 0 as UINT16;
        }
        glyph = GET_BE_WORD!(*(*cmap).u.format4.glyph_id_array.offset(index as isize) as UINT16)
            as ::core::ffi::c_uint;
        if glyph == 0 {
            return 0 as UINT16;
        }
        glyph = glyph.wrapping_add(
            GET_BE_WORD!(*(*cmap).u.format4.id_delta.offset(idx as isize) as UINT16)
                as ::core::ffi::c_uint,
        );
    }
    return (glyph & 0xffff as ::core::ffi::c_uint) as UINT16;
}

unsafe extern "C" fn opentype_cmap_format4_get_ranges(
    cmap: *const dwrite_cmap,
    mut count: ::core::ffi::c_uint,
    ranges: *mut DWRITE_UNICODE_RANGE,
) -> ::core::ffi::c_uint {
    let mut i: ::core::ffi::c_uint = 0;

    count = min!(count, (*cmap).u.format4.seg_count);

    i = 0;
    while i < count {
        (*ranges.offset(i as isize)).first =
            GET_BE_WORD!(*(*cmap).u.format4.starts.offset(i as isize)) as UINT32;
        (*ranges.offset(i as isize)).last =
            GET_BE_WORD!(*(*cmap).u.format4.ends.offset(i as isize)) as UINT32;
        i = i.wrapping_add(1);
    }

    return (*cmap).u.format4.seg_count;
}

unsafe extern "C" fn opentype_cmap_format6_10_get_glyph(cmap: *const dwrite_cmap, ch: ::core::ffi::c_uint) -> UINT16 {
    let glyphs: *const UINT16 = (*cmap).data as *const UINT16;
    if ch < (*cmap).u.format6_10.first || ch > (*cmap).u.format6_10.last {
        return 0;
    }
    return *glyphs.offset(ch.wrapping_sub((*cmap).u.format6_10.first) as isize);
}

unsafe extern "C" fn opentype_cmap_format6_10_get_ranges(
    mut cmap: *const dwrite_cmap,
    mut count: ::core::ffi::c_uint,
    mut ranges: *mut DWRITE_UNICODE_RANGE,
) -> ::core::ffi::c_uint {
    if count > 0 {
        (*ranges).first = (*cmap).u.format6_10.first as UINT32;
        (*ranges).last = (*cmap).u.format6_10.last as UINT32;
    }

    return 1;
}

unsafe extern "C" fn cmap_format12_13_compare_group(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let ch: *const ::core::ffi::c_uint = a as *const ::core::ffi::c_uint;
    let group: *const UINT32 = b as *const UINT32;

    if *ch > GET_BE_DWORD!(*group.offset(1 as isize)) {
        return 1;
    }

    if *ch < GET_BE_DWORD!(*group.offset(0 as isize)) {
        return -1;
    }

    return 0;
}

unsafe extern "C" fn opentype_cmap_format12_get_glyph(cmap: *const dwrite_cmap, mut ch: ::core::ffi::c_uint) -> UINT16 {
    let groups: *const UINT32 = (*cmap).data as *const UINT32;
    let mut group_found: *const UINT32 = ::core::ptr::null::<UINT32>();
    group_found = bsearch(
        core::ptr::addr_of_mut!(ch) as *const ::core::ffi::c_void,
        groups as *const ::core::ffi::c_void,
        (*cmap).u.format12_13.group_count as usize,
        3 * ::core::mem::size_of::<UINT32>(),
        Some(
            cmap_format12_13_compare_group
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) as *const UINT32;
    if group_found.is_null() {
        return 0 as UINT16;
    }
    return (if GET_BE_DWORD!(*group_found.offset(0 as isize))
        <= GET_BE_DWORD!(*group_found.offset(1 as isize))
    {
        GET_BE_DWORD!(*group_found.offset(2 as isize)).wrapping_add(
            (ch as ULONG).wrapping_sub(GET_BE_DWORD!(
                *group_found.offset(0 as isize),
            )),
        )
    } else {
        0 as ULONG
    }) as UINT16;
}

unsafe extern "C" fn opentype_cmap_format12_13_get_ranges(cmap: *const dwrite_cmap, mut count: core::ffi::c_uint, ranges: *mut DWRITE_UNICODE_RANGE) -> core::ffi::c_uint {
    let mut i: core::ffi::c_uint = 0;
    let mut group_count: core::ffi::c_uint = (*cmap).u.format12_13.group_count;
    let groups: *const UINT32 = (*cmap).data as *const UINT32;

    count = min!(count, group_count);

    while i < count {
        (*ranges.offset(i as isize)).first = GET_BE_DWORD!(
            *groups.offset((3 as core::ffi::c_uint).wrapping_mul(i) as isize),
        );
        (*ranges.offset(i as isize)).last = GET_BE_DWORD!(
            *groups.offset(
                (3 as core::ffi::c_uint)
                    .wrapping_mul(i)
                    .wrapping_add(1 as core::ffi::c_uint) as isize,
            ),
        );
        i = i.wrapping_add(1);
    }

    return group_count;
}

unsafe extern "C" fn opentype_cmap_format13_get_glyph(cmap: *const dwrite_cmap, mut ch: ::core::ffi::c_uint) -> UINT16 {
    let groups: *const UINT32 = (*cmap).data as *const UINT32;
    let mut group_found: *const UINT32;

    group_found = bsearch(
        core::ptr::addr_of_mut!(ch) as *const ::core::ffi::c_void,
        groups as *const ::core::ffi::c_void,
        (*cmap).u.format12_13.group_count as usize,
        (3 as usize) * core::mem::size_of::<UINT32>(),
        Some(cmap_format12_13_compare_group as unsafe extern "C" fn(*const ::core::ffi::c_void, *const ::core::ffi::c_void) -> ::core::ffi::c_int),
    ) as *const UINT32;
    if group_found.is_null() {
        return 0;
    }

    return GET_BE_DWORD!(*group_found.offset(2 as isize)) as UINT16;
}

unsafe extern "C" fn opentype_cmap_dummy_get_glyph(
    cmap: *const dwrite_cmap,
    ch: u32,
) -> UINT16 {
    0
}

unsafe extern "C" fn opentype_cmap_dummy_get_ranges(
    cmap: *const dwrite_cmap,
    count: u32,
    ranges: *mut DWRITE_UNICODE_RANGE,
) -> u32 {
    0
}
#[no_mangle]
pub unsafe extern "C" fn opentype_cmap_get_glyph(cmap: *const dwrite_cmap, ch: ::core::ffi::c_uint) -> UINT16 {
    let mut glyph: UINT16;

    if (*cmap).get_glyph.is_none() {
        return 0 as UINT16;
    }
    glyph = (*cmap).get_glyph.unwrap_unchecked()(cmap, ch);
    if glyph == 0 && (*cmap).symbol() != 0 && ch <= 0xff {
        glyph = (*cmap).get_glyph.unwrap_unchecked()(
            cmap,
            ch.wrapping_add(0xf000),
        );
    }
    return glyph;
}

unsafe extern "C" fn cmap_header_compare(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let key: *const UINT16 = a as *const UINT16;
    let record: *const UINT16 = b as *const UINT16;

    /* Platform. */
    if (*key.offset(0 as isize) as ::core::ffi::c_int) < GET_BE_WORD!(*record.offset(0 as isize) as USHORT) as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    if (*key.offset(0 as isize) as ::core::ffi::c_int) > GET_BE_WORD!(*record.offset(0 as isize) as USHORT) as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    /* Encoding. */
    if (*key.offset(1 as isize) as ::core::ffi::c_int) < GET_BE_WORD!(*record.offset(1 as isize) as USHORT) as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    if (*key.offset(1 as isize) as ::core::ffi::c_int) > GET_BE_WORD!(*record.offset(1 as isize) as USHORT) as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }

    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn dwrite_cmap_init(
    cmap: *mut dwrite_cmap,
    file: *mut IDWriteFontFile,
    face_index: core::ffi::c_uint,
    face_type: DWRITE_FONT_FACE_TYPE,
) {
    static encodings: [[UINT16; 2]; 9] = [
        [3 as UINT16, 0 as UINT16],
        [3 as UINT16, 10 as UINT16],
        [0 as UINT16, 6 as UINT16],
        [0 as UINT16, 4 as UINT16],
        [3 as UINT16, 1 as UINT16],
        [0 as UINT16, 3 as UINT16],
        [0 as UINT16, 2 as UINT16],
        [0 as UINT16, 1 as UINT16],
        [0 as UINT16, 0 as UINT16],
    ];
    let mut records: *const cmap_encoding_record = core::ptr::null::<cmap_encoding_record>();
    let mut found_record: *const cmap_encoding_record = core::ptr::null::<cmap_encoding_record>();
    let mut length: core::ffi::c_uint = 0;
    let mut offset: core::ffi::c_uint = 0;
    let mut format: core::ffi::c_uint = 0;
    let mut count: core::ffi::c_uint = 0;
    let mut f: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut num_records: core::ffi::c_uint = 0;
    let mut stream_desc: file_stream_desc = core::mem::zeroed();
    let mut table: dwrite_fonttable = core::mem::zeroed();
    let mut pair: *const UINT16 = core::ptr::null::<UINT16>();
    let mut hr: HRESULT = 0;

    if !(*cmap).data.is_null() {
        return;
    }

    'failed: {
        /* For fontface stream is already available and preset. */
        if (*cmap).stream.is_null() && {
            hr = get_filestream_from_file(file, core::ptr::addr_of_mut!((*cmap).stream));
            hr < 0 as HRESULT
        } {
            WARN!("Failed to get file stream, hr %#lx.\n", hr);
            break 'failed;
        }

        stream_desc.stream = (*cmap).stream;
        stream_desc.face_type = face_type;
        stream_desc.face_index = face_index as UINT32;

        opentype_get_font_table(
            core::ptr::addr_of_mut!(stream_desc),
            MS_CMAP_TAG,
            core::ptr::addr_of_mut!(table),
        );
        if table.exists == 0 {
            break 'failed;
        }
        (*cmap).table_context = table.context;

        num_records = table_read_be_word(
            core::ptr::addr_of_mut!(table),
            2 as core::ffi::c_uint,
        ) as core::ffi::c_uint;
        records = table_read_ensure(
            core::ptr::addr_of_mut!(table),
            4 as core::ffi::c_uint,
            (core::mem::size_of::<cmap_encoding_record>() * num_records as usize) as core::ffi::c_uint,
        ) as *const cmap_encoding_record;

        i = 0 as core::ffi::c_uint;
        while i < ARRAY_SIZE!(encodings) as core::ffi::c_uint {
            pair = (core::ptr::addr_of!(encodings) as *const [UINT16; 2])
                .offset(i as isize) as *const UINT16;
            found_record = bsearch(
                pair as *const core::ffi::c_void,
                records as *const core::ffi::c_void,
                num_records as size_t,
                core::mem::size_of::<cmap_encoding_record>() as size_t,
                Some(
                    cmap_header_compare
                        as unsafe extern "C" fn(
                            *const core::ffi::c_void,
                            *const core::ffi::c_void,
                        ) -> core::ffi::c_int,
                ),
            ) as *const cmap_encoding_record;
            if !found_record.is_null() {
                break;
            }
            i = i.wrapping_add(1);
        }

        if found_record.is_null() {
            WARN!("No suitable cmap table were found.\n");
            break 'failed;
        }

        /* Symbol encoding. */
        (*cmap).set_symbol(
            (*pair.offset(0 as isize) as core::ffi::c_int
                == 3 as core::ffi::c_int
                && *pair.offset(1 as isize) as core::ffi::c_int
                    == 0 as core::ffi::c_int) as core::ffi::c_ushort,
        );
        offset = GET_BE_DWORD!((*found_record).offset) as core::ffi::c_uint;

        format = table_read_be_word(core::ptr::addr_of_mut!(table), offset) as core::ffi::c_uint;

        match format {
            0 => {
                (*cmap).data = table_read_ensure(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(6 as core::ffi::c_uint),
                    256 as core::ffi::c_uint,
                );
                (*cmap).get_glyph = Some(
                    opentype_cmap_format0_get_glyph
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                        ) -> UINT16,
                ) as p_cmap_get_glyph_func;
                (*cmap).get_ranges = Some(
                    opentype_cmap_format0_get_ranges
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                            *mut DWRITE_UNICODE_RANGE,
                        ) -> core::ffi::c_uint,
                ) as p_cmap_get_ranges_func;
            }
            4 => {
                length = table_read_be_word(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(2 as core::ffi::c_uint),
                ) as core::ffi::c_uint;
                count = (table_read_be_word(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(6 as core::ffi::c_uint),
                ) as core::ffi::c_int
                    / 2 as core::ffi::c_int) as core::ffi::c_uint;
                (*cmap).u.format4.seg_count = count;
                (*cmap).u.format4.ends = table_read_ensure(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(14 as core::ffi::c_uint),
                    count.wrapping_mul(2 as core::ffi::c_uint),
                ) as *const UINT16;
                (*cmap).u.format4.starts = (*cmap)
                    .u
                    .format4
                    .ends
                    .offset(count as isize)
                    .offset(1 as isize);
                (*cmap).u.format4.id_delta =
                    (*cmap).u.format4.starts.offset(count as isize);
                (*cmap).u.format4.id_range_offset =
                    (*cmap).u.format4.id_delta.offset(count as isize);
                (*cmap).data = (*cmap).u.format4.id_range_offset.offset(count as isize)
                    as *const core::ffi::c_void;
                (*cmap).u.format4.glyph_id_array = (*cmap).data as *const UINT16;
                (*cmap).u.format4.glyph_id_array_len = length
                    .wrapping_sub(16 as core::ffi::c_uint)
                    .wrapping_sub((8 as core::ffi::c_uint).wrapping_mul(count))
                    .wrapping_div(2 as core::ffi::c_uint);
                (*cmap).get_glyph = Some(
                    opentype_cmap_format4_get_glyph
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                        ) -> UINT16,
                ) as p_cmap_get_glyph_func;
                (*cmap).get_ranges = Some(
                    opentype_cmap_format4_get_ranges
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                            *mut DWRITE_UNICODE_RANGE,
                        ) -> core::ffi::c_uint,
                ) as p_cmap_get_ranges_func;
            }
            6 | 10 => {
                /* Format 10 uses 4 byte fields. */
                f = (if format == 6 as core::ffi::c_uint {
                    1 as core::ffi::c_uint
                } else {
                    2 as core::ffi::c_uint
                }) as core::ffi::c_uint;
                (*cmap).u.format6_10.first = table_read_be_word(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(f.wrapping_mul(6 as core::ffi::c_uint)),
                ) as core::ffi::c_uint;
                count = table_read_be_word(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(f.wrapping_mul(8 as core::ffi::c_uint)),
                ) as core::ffi::c_uint;
                (*cmap).u.format6_10.last = (*cmap).u.format6_10.first.wrapping_add(count);
                (*cmap).data = table_read_ensure(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(f.wrapping_mul(10 as core::ffi::c_uint)),
                    count.wrapping_mul(2 as core::ffi::c_uint),
                );
                (*cmap).get_glyph = Some(
                    opentype_cmap_format6_10_get_glyph
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                        ) -> UINT16,
                ) as p_cmap_get_glyph_func;
                (*cmap).get_ranges = Some(
                    opentype_cmap_format6_10_get_ranges
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                            *mut DWRITE_UNICODE_RANGE,
                        ) -> core::ffi::c_uint,
                ) as p_cmap_get_ranges_func;
            }
            12 | 13 => {
                count = table_read_be_dword(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(12 as core::ffi::c_uint),
                ) as core::ffi::c_uint;
                (*cmap).u.format12_13.group_count = count;
                (*cmap).data = table_read_ensure(
                    core::ptr::addr_of_mut!(table),
                    offset.wrapping_add(16 as core::ffi::c_uint),
                    count
                        .wrapping_mul(3 as core::ffi::c_uint)
                        .wrapping_mul(4 as core::ffi::c_uint),
                );
                (*cmap).get_glyph = (if format == 12 as core::ffi::c_uint {
                    Some(
                        opentype_cmap_format12_get_glyph
                            as unsafe extern "C" fn(
                                *const dwrite_cmap,
                                core::ffi::c_uint,
                            ) -> UINT16,
                    )
                } else {
                    Some(
                        opentype_cmap_format13_get_glyph
                            as unsafe extern "C" fn(
                                *const dwrite_cmap,
                                core::ffi::c_uint,
                            ) -> UINT16,
                    )
                }) as p_cmap_get_glyph_func;
                (*cmap).get_ranges = Some(
                    opentype_cmap_format12_13_get_ranges
                        as unsafe extern "C" fn(
                            *const dwrite_cmap,
                            core::ffi::c_uint,
                            *mut DWRITE_UNICODE_RANGE,
                        ) -> core::ffi::c_uint,
                ) as p_cmap_get_ranges_func;
            }
            _ => {
                WARN!("Unhandled subtable format %u.\n", format);
            }
        }
    }

    // failed:
    if (*cmap).data.is_null() {
        /* Dummy implementation, returns 0 unconditionally. */
        (*cmap).data = cmap as *const core::ffi::c_void;
        (*cmap).get_glyph = Some(
            opentype_cmap_dummy_get_glyph
                as unsafe extern "C" fn(*const dwrite_cmap, core::ffi::c_uint) -> UINT16,
        ) as p_cmap_get_glyph_func;
        (*cmap).get_ranges = Some(
            opentype_cmap_dummy_get_ranges
                as unsafe extern "C" fn(
                    *const dwrite_cmap,
                    core::ffi::c_uint,
                    *mut DWRITE_UNICODE_RANGE,
                ) -> core::ffi::c_uint,
        ) as p_cmap_get_ranges_func;
    }
}
#[no_mangle]
pub unsafe extern "C" fn dwrite_cmap_release(cmap: *mut dwrite_cmap) {
    if !(*cmap).stream.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*cmap).stream, (*cmap).table_context);
        IDWriteFontFileStream_Release((*cmap).stream);
    }
    (*cmap).data = core::ptr::null_mut();
    (*cmap).stream = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn opentype_cmap_get_unicode_ranges(
    cmap: *const dwrite_cmap,
    max_count: ::core::ffi::c_uint,
    ranges: *mut DWRITE_UNICODE_RANGE,
    count: *mut ::core::ffi::c_uint,
) -> HRESULT {
    if (*cmap).data.is_null() {
        return E_FAIL;
    }
    {
        let mut n: ::core::ffi::c_uint = (*cmap).get_ranges.unwrap_unchecked()(
            cmap,
            0 as ::core::ffi::c_uint,
            ::core::ptr::null_mut::<DWRITE_UNICODE_RANGE>(),
        );
        let mut i: ::core::ffi::c_uint = 0;
        let mut j: ::core::ffi::c_uint = 0;
        let mut all: *mut DWRITE_UNICODE_RANGE = ::core::ptr::null_mut::<DWRITE_UNICODE_RANGE>();

        if n == 0 {
            *count = 0 as ::core::ffi::c_uint;
            return S_OK;
        }
        all = malloc(
            (n as usize).wrapping_mul(::core::mem::size_of::<DWRITE_UNICODE_RANGE>() as usize),
        ) as *mut DWRITE_UNICODE_RANGE;
        if all.is_null() {
            return E_OUTOFMEMORY;
        }
        (*cmap).get_ranges.unwrap_unchecked()(cmap, n, all);
        if (*cmap).get_ranges
            == Some(
                opentype_cmap_format4_get_ranges
                    as unsafe extern "C" fn(
                        *const dwrite_cmap,
                        ::core::ffi::c_uint,
                        *mut DWRITE_UNICODE_RANGE,
                    ) -> ::core::ffi::c_uint,
            )
            && (*all.offset((n - 1) as isize)).last == 0xffff as UINT32
        {
            n = n - 1;
        }
        i = 0 as ::core::ffi::c_uint;
        j = 0 as ::core::ffi::c_uint;
        while i < n {
            if j != 0
                && (*all.offset(i as isize)).first
                    == (*all.offset((j - 1) as isize)).last
                        + 1 as UINT32
            {
                (*all.offset((j - 1) as isize)).last =
                    (*all.offset(i as isize)).last;
                i = i.wrapping_add(1);
                continue;
            }
            let fresh47 = j;
            j = j.wrapping_add(1);
            *all.offset(fresh47 as isize) = *all.offset(i as isize);
            i = i.wrapping_add(1);
        }
        *count = j;
        if !ranges.is_null() {
            memcpy(
                ranges as *mut ::core::ffi::c_void,
                all as *const ::core::ffi::c_void,
                ((if j < max_count { j } else { max_count }) as usize)
                    .wrapping_mul(::core::mem::size_of::<DWRITE_UNICODE_RANGE>() as usize),
            );
        }
        free(all as *mut ::core::ffi::c_void);
        return if j > max_count {
            E_NOT_SUFFICIENT_BUFFER
        } else {
            S_OK
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_typo_metrics(
    stream_desc: *mut file_stream_desc,
    ascent: *mut ::core::ffi::c_uint,
    descent: *mut ::core::ffi::c_uint,
) {
    let mut os2: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };

    opentype_get_font_table(stream_desc, MS_OS2_TAG, core::ptr::addr_of_mut!(os2));

    *descent = 0 as ::core::ffi::c_uint;
    *ascent = *descent;

    if os2.size >= core::mem::offset_of!(tt_os2, sTypoLineGap) as u32 {
        let mut value: SHORT = table_read_be_word(
            core::ptr::addr_of_mut!(os2),
            core::mem::offset_of!(tt_os2, sTypoDescender) as ::core::ffi::c_uint,
        ) as SHORT;
        *ascent = table_read_be_word(
            core::ptr::addr_of_mut!(os2),
            core::mem::offset_of!(tt_os2, sTypoAscender) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uint;
        *descent = (if (value as ::core::ffi::c_int) < (0 as ::core::ffi::c_int) {
            -(value as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint;
    }

    if !os2.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, os2.context);
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_metrics(
    mut stream_desc: *mut file_stream_desc,
    mut metrics: *mut DWRITE_FONT_METRICS1,
    mut caret: *mut DWRITE_CARET_METRICS,
) {
    let mut os2: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut head: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut post: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut hhea: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    memset(
        metrics as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<DWRITE_FONT_METRICS1>() as size_t,
    );
    opentype_get_font_table(stream_desc, MS_OS2_TAG as UINT32, &raw mut os2);
    opentype_get_font_table(stream_desc, MS_HEAD_TAG as UINT32, &raw mut head);
    opentype_get_font_table(stream_desc, MS_POST_TAG as UINT32, &raw mut post);
    opentype_get_font_table(stream_desc, MS_HHEA_TAG as UINT32, &raw mut hhea);
    if !head.data.is_null() {
        (*metrics).designUnitsPerEm = table_read_be_word(
            &raw mut head,
            core::mem::offset_of!(tt_head, unitsPerEm) as ::core::ffi::c_uint,
        ) as UINT16;
        (*metrics).glyphBoxLeft = table_read_be_word(
            &raw mut head,
            core::mem::offset_of!(tt_head, xMin) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).glyphBoxTop = table_read_be_word(
            &raw mut head,
            core::mem::offset_of!(tt_head, yMax) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).glyphBoxRight = table_read_be_word(
            &raw mut head,
            core::mem::offset_of!(tt_head, xMax) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).glyphBoxBottom = table_read_be_word(
            &raw mut head,
            core::mem::offset_of!(tt_head, yMin) as ::core::ffi::c_uint,
        ) as INT16;
    }
    if !caret.is_null() {
        if !hhea.data.is_null() {
            (*caret).slopeRise = table_read_be_word(
                &raw mut hhea,
                core::mem::offset_of!(tt_hhea, caretSlopeRise) as ::core::ffi::c_uint,
            ) as INT16;
            (*caret).slopeRun = table_read_be_word(
                &raw mut hhea,
                core::mem::offset_of!(tt_hhea, caretSlopeRun) as ::core::ffi::c_uint,
            ) as INT16;
            (*caret).offset = table_read_be_word(
                &raw mut hhea,
                core::mem::offset_of!(tt_hhea, caretOffset) as ::core::ffi::c_uint,
            ) as INT16;
        } else {
            memset(
                caret as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<DWRITE_CARET_METRICS>() as size_t,
            );
        }
    }
    if !os2.data.is_null() {
        let mut version: USHORT = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, version) as ::core::ffi::c_uint,
        ) as USHORT;

        (*metrics).ascent = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, usWinAscent) as ::core::ffi::c_uint,
        ) as UINT16;
        /* Some fonts have usWinDescent value stored as signed short, which could be wrongly
           interpreted as large unsigned value. */
        (*metrics).descent = abs(
            table_read_be_word(
                &raw mut os2,
                core::mem::offset_of!(tt_os2, usWinDescent) as ::core::ffi::c_uint,
            ) as SHORT as ::core::ffi::c_int,
        ) as UINT16;

        /* Line gap is estimated using two sets of ascender/descender values and 'hhea' line gap. */
        if !hhea.data.is_null() {
            let mut descender: SHORT = table_read_be_word(
                &raw mut hhea,
                core::mem::offset_of!(tt_hhea, descender) as ::core::ffi::c_uint,
            ) as SHORT;
            let mut linegap: INT32 = 0;

            linegap = (table_read_be_word(
                &raw mut hhea,
                core::mem::offset_of!(tt_hhea, ascender) as ::core::ffi::c_uint,
            ) as ::core::ffi::c_int
                + abs(descender as ::core::ffi::c_int)
                + table_read_be_word(
                    &raw mut hhea,
                    core::mem::offset_of!(tt_hhea, linegap) as ::core::ffi::c_uint,
                ) as ::core::ffi::c_int
                - (*metrics).ascent as ::core::ffi::c_int
                - (*metrics).descent as ::core::ffi::c_int) as INT32;
            (*metrics).lineGap = (if linegap > 0 as ::core::ffi::c_int {
                linegap as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as INT16;
        }

        (*metrics).strikethroughPosition = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, yStrikeoutPosition) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).strikethroughThickness = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, yStrikeoutSize) as ::core::ffi::c_uint,
        ) as UINT16;
        (*metrics).subscriptPositionX = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySubscriptXOffset) as ::core::ffi::c_uint,
        ) as INT16;
        /* Y offset is stored as positive offset below baseline */
        (*metrics).subscriptPositionY = -(table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySubscriptYOffset) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_int) as INT16;
        (*metrics).subscriptSizeX = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySubscriptXSize) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).subscriptSizeY = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySubscriptYSize) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).superscriptPositionX = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySuperscriptXOffset) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).superscriptPositionY = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySuperscriptYOffset) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).superscriptSizeX = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySuperscriptXSize) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).superscriptSizeY = table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, ySuperscriptYSize) as ::core::ffi::c_uint,
        ) as INT16;

        /* version 2 fields */
        if version as ::core::ffi::c_int >= 2 as ::core::ffi::c_int {
            (*metrics).capHeight = table_read_be_word(
                &raw mut os2,
                core::mem::offset_of!(tt_os2, sCapHeight) as ::core::ffi::c_uint,
            ) as UINT16;
            (*metrics).xHeight = table_read_be_word(
                &raw mut os2,
                core::mem::offset_of!(tt_os2, sxHeight) as ::core::ffi::c_uint,
            ) as UINT16;
        }

        if table_read_be_word(
            &raw mut os2,
            core::mem::offset_of!(tt_os2, fsSelection) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_int
            & OS2_FSSELECTION_USE_TYPO_METRICS as ::core::ffi::c_int
            != 0
        {
            let mut descent: SHORT = table_read_be_word(
                &raw mut os2,
                core::mem::offset_of!(tt_os2, sTypoDescender) as ::core::ffi::c_uint,
            ) as SHORT;
            (*metrics).ascent = table_read_be_word(
                &raw mut os2,
                core::mem::offset_of!(tt_os2, sTypoAscender) as ::core::ffi::c_uint,
            ) as UINT16;
            (*metrics).descent = (if (descent as ::core::ffi::c_int)
                < 0 as ::core::ffi::c_int
            {
                -(descent as ::core::ffi::c_int)
            } else {
                0 as ::core::ffi::c_int
            }) as UINT16;
            (*metrics).lineGap = table_read_be_word(
                &raw mut os2,
                core::mem::offset_of!(tt_os2, sTypoLineGap) as ::core::ffi::c_uint,
            ) as INT16;
            (*metrics).hasTypographicMetrics = TRUE as BOOL;
        }
    } else {
        (*metrics).strikethroughPosition = ((*metrics).designUnitsPerEm as ::core::ffi::c_int
            / 3 as ::core::ffi::c_int) as INT16;
        if !hhea.data.is_null() {
            (*metrics).ascent = table_read_be_word(
                &raw mut hhea,
                core::mem::offset_of!(tt_hhea, ascender) as ::core::ffi::c_uint,
            ) as UINT16;
            (*metrics).descent = abs(
                table_read_be_word(
                    &raw mut hhea,
                    core::mem::offset_of!(tt_hhea, descender) as ::core::ffi::c_uint,
                ) as SHORT as ::core::ffi::c_int,
            ) as UINT16;
        }
    }

    if !post.data.is_null() {
        (*metrics).underlinePosition = table_read_be_word(
            &raw mut post,
            core::mem::offset_of!(tt_post, underlinePosition) as ::core::ffi::c_uint,
        ) as INT16;
        (*metrics).underlineThickness = table_read_be_word(
            &raw mut post,
            core::mem::offset_of!(tt_post, underlineThickness) as ::core::ffi::c_uint,
        ) as UINT16;
    }

    if (*metrics).underlineThickness as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        (*metrics).underlineThickness = (((*metrics).designUnitsPerEm as ::core::ffi::c_int
            + 7 as ::core::ffi::c_int)
            / 14 as ::core::ffi::c_int) as UINT16;
    }
    if (*metrics).strikethroughThickness as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        (*metrics).strikethroughThickness = (*metrics).underlineThickness;
    }

    /* estimate missing metrics */
    if (*metrics).xHeight as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (*metrics).xHeight = ((*metrics).designUnitsPerEm as ::core::ffi::c_int
            / 2 as ::core::ffi::c_int) as UINT16;
    }
    if (*metrics).capHeight as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (*metrics).capHeight = ((*metrics).designUnitsPerEm as ::core::ffi::c_int
            * 7 as ::core::ffi::c_int
            / 10 as ::core::ffi::c_int) as UINT16;
    }

    if !os2.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, os2.context);
    }
    if !head.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, head.context);
    }
    if !post.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, post.context);
    }
    if !hhea.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, hhea.context);
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_properties(stream_desc: *const file_stream_desc, props: *mut dwrite_font_props) {
    let mut os2: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut head: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut post: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut colr: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut cpal: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut is_symbol: BOOL = 0;
    let mut is_monospaced: BOOL = 0;

    opentype_get_font_table(stream_desc, MS_OS2_TAG, &raw mut os2);
    opentype_get_font_table(stream_desc, MS_HEAD_TAG, &raw mut head);

    memset(props as *mut ::core::ffi::c_void, 0, core::mem::size_of_val(&*props) as size_t);

    /* Default stretch, weight and style to normal */
    (*props).stretch = DWRITE_FONT_STRETCH_NORMAL;
    (*props).weight = DWRITE_FONT_WEIGHT_NORMAL;
    (*props).style = DWRITE_FONT_STYLE_NORMAL;

    /* DWRITE_FONT_STRETCH enumeration values directly match font data values */
    if !os2.data.is_null() {
        let mut version: USHORT = table_read_be_word(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, version) as ::core::ffi::c_uint,
        ) as USHORT;
        let mut fsSelection: USHORT = table_read_be_word(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, fsSelection) as ::core::ffi::c_uint,
        ) as USHORT;
        let mut usWeightClass: USHORT = table_read_be_word(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, usWeightClass) as ::core::ffi::c_uint,
        ) as USHORT;
        let mut usWidthClass: USHORT = table_read_be_word(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, usWidthClass) as ::core::ffi::c_uint,
        ) as USHORT;
        let mut panose: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();

        if ((usWidthClass as i32)) as u32 > DWRITE_FONT_STRETCH_UNDEFINED && (((usWidthClass as i32)) as u32) <= DWRITE_FONT_STRETCH_ULTRA_EXPANDED {
            (*props).stretch = usWidthClass as DWRITE_FONT_STRETCH;
        }

        if (usWeightClass as i32) >= 1 && (usWeightClass as i32) <= 9 {
            usWeightClass = ((usWeightClass as i32) * 100) as USHORT;
        }

        if ((usWeightClass as i32)) as u32 > DWRITE_FONT_WEIGHT_ULTRA_BLACK {
            (*props).weight = DWRITE_FONT_WEIGHT_ULTRA_BLACK;
        } else if (usWeightClass as i32) > 0 {
            (*props).weight = usWeightClass as DWRITE_FONT_WEIGHT;
        }

        if (version as i32) >= 4 && ((fsSelection as u32) & OS2_FSSELECTION_OBLIQUE) != 0 {
            (*props).style = DWRITE_FONT_STYLE_OBLIQUE;
        } else if ((fsSelection as u32) & OS2_FSSELECTION_ITALIC) != 0 {
            (*props).style = DWRITE_FONT_STYLE_ITALIC;
        }
        (*props).lf.lfItalic = (((fsSelection as u32) & OS2_FSSELECTION_ITALIC) != 0) as i32 as BYTE;

        panose = table_read_ensure(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, panose) as ::core::ffi::c_uint,
            ::core::mem::size_of::<DWRITE_PANOSE>() as ::core::ffi::c_uint,
        );
        if !panose.is_null() {
            memcpy(
                &raw mut (*props).panose as *mut ::core::ffi::c_void,
                panose,
                ::core::mem::size_of::<DWRITE_PANOSE>() as size_t,
            );
        }

        /* FONTSIGNATURE */
        (*props).fontsig.fsUsb[0 as usize] = table_read_be_dword(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, ulUnicodeRange1) as ::core::ffi::c_uint,
        );
        (*props).fontsig.fsUsb[1 as usize] = table_read_be_dword(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, ulUnicodeRange2) as ::core::ffi::c_uint,
        );
        (*props).fontsig.fsUsb[2 as usize] = table_read_be_dword(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, ulUnicodeRange3) as ::core::ffi::c_uint,
        );
        (*props).fontsig.fsUsb[3 as usize] = table_read_be_dword(
            &raw mut os2,
            ::core::mem::offset_of!(tt_os2, ulUnicodeRange4) as ::core::ffi::c_uint,
        );

        if version != 0 {
            (*props).fontsig.fsCsb[0 as usize] = table_read_be_dword(
                &raw mut os2,
                ::core::mem::offset_of!(tt_os2, ulCodePageRange1) as ::core::ffi::c_uint,
            );
            (*props).fontsig.fsCsb[1 as usize] = table_read_be_dword(
                &raw mut os2,
                ::core::mem::offset_of!(tt_os2, ulCodePageRange2) as ::core::ffi::c_uint,
            );
        }
    } else if !head.data.is_null() {
        let mut macStyle: USHORT = table_read_be_word(
            &raw mut head,
            ::core::mem::offset_of!(tt_head, macStyle) as ::core::ffi::c_uint,
        ) as USHORT;

        if ((macStyle as u32) & TT_HEAD_MACSTYLE_CONDENSED) != 0 {
            (*props).stretch = DWRITE_FONT_STRETCH_CONDENSED;
        } else if ((macStyle as u32) & TT_HEAD_MACSTYLE_EXTENDED) != 0 {
            (*props).stretch = DWRITE_FONT_STRETCH_EXPANDED;
        }

        if ((macStyle as u32) & TT_HEAD_MACSTYLE_BOLD) != 0 {
            (*props).weight = DWRITE_FONT_WEIGHT_BOLD;
        }

        if ((macStyle as u32) & TT_HEAD_MACSTYLE_ITALIC) != 0 {
            (*props).style = DWRITE_FONT_STYLE_ITALIC;
            (*props).lf.lfItalic = 1 as BYTE;
        }
    }

    (*props).lf.lfWeight = (*props).weight as LONG;

    /* FONT_IS_SYMBOL */
    is_symbol = (((*props).panose.familyKind as i32) as u32 == DWRITE_PANOSE_FAMILY_SYMBOL) as i32 as BOOL;
    if is_symbol == 0 {
        let mut cmap: dwrite_fonttable = dwrite_fonttable {
            data: ::core::ptr::null::<BYTE>(),
            context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            size: 0,
            exists: 0,
        };
        let mut i: i32 = 0;
        let mut offset: i32 = 0;
        let mut num_tables: i32 = 0;

        opentype_get_font_table(stream_desc, MS_CMAP_TAG, &raw mut cmap);

        if !cmap.data.is_null() {
            num_tables = table_read_be_word(
                &raw mut cmap,
                ::core::mem::offset_of!(cmap_header, num_tables) as ::core::ffi::c_uint,
            ) as i32;
            offset = ::core::mem::offset_of!(cmap_header, tables) as i32;

            i = 0;
            while is_symbol == 0 && i < num_tables {
                let mut platform: WORD = 0;
                let mut encoding: WORD = 0;

                platform = table_read_be_word(
                    &raw mut cmap,
                    (offset + i * ::core::mem::size_of::<cmap_encoding_record>() as i32
                        + ::core::mem::offset_of!(cmap_encoding_record, platformID) as i32)
                        as ::core::ffi::c_uint,
                );
                encoding = table_read_be_word(
                    &raw mut cmap,
                    (offset + i * ::core::mem::size_of::<cmap_encoding_record>() as i32
                        + ::core::mem::offset_of!(cmap_encoding_record, encodingID) as i32)
                        as ::core::ffi::c_uint,
                );

                is_symbol = ((platform as i32) == OPENTYPE_CMAP_TABLE_PLATFORM_WIN
                    && (encoding as i32) == OPENTYPE_CMAP_TABLE_ENCODING_SYMBOL) as i32 as BOOL;
                i += 1;
            }

            IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, cmap.context);
        }
    }
    if is_symbol != 0 {
        (*props).flags |= FONT_IS_SYMBOL as UINT32;
    }

    /* FONT_IS_MONOSPACED, slant angle */
    opentype_get_font_table(stream_desc, MS_POST_TAG, &raw mut post);
    is_monospaced = (((*props).panose.text.proportion as i32) as u32 == DWRITE_PANOSE_PROPORTION_MONOSPACED) as i32 as BOOL;
    if !post.data.is_null() {
        if is_monospaced == 0 {
            is_monospaced = (table_read_dword(
                &raw mut post,
                ::core::mem::offset_of!(tt_post, fixed_pitch) as ::core::ffi::c_uint,
            ) != 0) as i32 as BOOL;
        }
        (*props).slant_angle = table_read_be_fixed(
            &raw mut post,
            ::core::mem::offset_of!(tt_post, italicAngle) as ::core::ffi::c_uint,
        );
    }
    if !post.context.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, post.context);
    }

    if is_monospaced != 0 {
        (*props).flags |= FONT_IS_MONOSPACED as UINT32;
    }

    /* FONT_IS_COLORED */
    opentype_get_font_table(stream_desc, MS_COLR_TAG, &raw mut colr);
    if !colr.data.is_null() {
        opentype_get_font_table(stream_desc, MS_CPAL_TAG, &raw mut cpal);
        if !cpal.data.is_null() {
            (*props).flags |= FONT_IS_COLORED as UINT32;
            IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, cpal.context);
        }

        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, colr.context);
    }

    WINE_TRACE!("stretch %d, weight %d, style %d\n", (*props).stretch as ::core::ffi::c_uint, (*props).weight as ::core::ffi::c_uint, (*props).style as ::core::ffi::c_uint);

    if !os2.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, os2.context);
    }
    if !head.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, head.context);
    }
}

unsafe extern "C" fn get_name_record_codepage(platform: OPENTYPE_PLATFORM_ID, encoding: USHORT) -> UINT {
    let mut codepage: UINT = 0;
    match (platform as ::core::ffi::c_uint) as i32 {
        OPENTYPE_PLATFORM_UNICODE => {}
        OPENTYPE_PLATFORM_MAC => match encoding as ::core::ffi::c_int {
            TT_NAME_MAC_ENCODING_ROMAN => {
                codepage = 10000 as UINT;
            }
            TT_NAME_MAC_ENCODING_JAPANESE => {
                codepage = 10001 as UINT;
            }
            TT_NAME_MAC_ENCODING_TRAD_CHINESE => {
                codepage = 10002 as UINT;
            }
            TT_NAME_MAC_ENCODING_KOREAN => {
                codepage = 10003 as UINT;
            }
            TT_NAME_MAC_ENCODING_ARABIC => {
                codepage = 10004 as UINT;
            }
            TT_NAME_MAC_ENCODING_HEBREW => {
                codepage = 10005 as UINT;
            }
            TT_NAME_MAC_ENCODING_GREEK => {
                codepage = 10006 as UINT;
            }
            TT_NAME_MAC_ENCODING_RUSSIAN => {
                codepage = 10007 as UINT;
            }
            TT_NAME_MAC_ENCODING_SIMPL_CHINESE => {
                codepage = 10008 as UINT;
            }
            TT_NAME_MAC_ENCODING_THAI => {
                codepage = 10021 as UINT;
            }
            _ => {
                FIXME!("encoding %u not handled, platform %d.\n", encoding as core::ffi::c_uint, platform);
            }
        },
        OPENTYPE_PLATFORM_WIN => match encoding as ::core::ffi::c_int {
            TT_NAME_WINDOWS_ENCODING_SYMBOL | TT_NAME_WINDOWS_ENCODING_UNICODE_BMP | TT_NAME_WINDOWS_ENCODING_UNICODE_FULL => {}
            TT_NAME_WINDOWS_ENCODING_SJIS => {
                codepage = 932 as UINT;
            }
            TT_NAME_WINDOWS_ENCODING_PRC => {
                codepage = 936 as UINT;
            }
            TT_NAME_WINDOWS_ENCODING_BIG5 => {
                codepage = 950 as UINT;
            }
            TT_NAME_WINDOWS_ENCODING_WANSUNG => {
                codepage = 20949 as UINT;
            }
            TT_NAME_WINDOWS_ENCODING_JOHAB => {
                codepage = 1361 as UINT;
            }
            _ => {
                FIXME!("encoding %u not handled, platform %d.\n", encoding as core::ffi::c_uint, platform);
            }
        },
        _ => {
            FIXME!("unknown platform %d\n", platform);
        }
    }
    return codepage;
}

unsafe extern "C" fn get_name_record_locale(
    mut platform: OPENTYPE_PLATFORM_ID,
    mut lang_id: USHORT,
    mut locale: *mut WCHAR,
    mut locale_len: USHORT,
) {
    match (platform as ::core::ffi::c_uint) as i32 {
        OPENTYPE_PLATFORM_MAC => {
            let mut locale_name: *const ::core::ffi::c_char =
                core::ptr::null::<::core::ffi::c_char>();
            if lang_id as ::core::ffi::c_int > TT_NAME_MAC_LANGID_AZER_ROMAN as ::core::ffi::c_int {
                WARN!("invalid mac lang id %d\n", lang_id as ::core::ffi::c_int);
            } else if name_mac_langid_to_locale[lang_id as usize][0 as usize]
                == 0
            {
                FIXME!("failed to map mac lang id %d to locale name\n", lang_id as ::core::ffi::c_int);
            } else {
                locale_name = (core::ptr::addr_of!(name_mac_langid_to_locale)
                    as *const [::core::ffi::c_char; 10])
                    .offset(lang_id as isize) as *const ::core::ffi::c_char;
            }

            if !locale_name.is_null() {
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (core::ptr::addr_of!(name_mac_langid_to_locale)
                        as *const [::core::ffi::c_char; 10])
                        .offset(lang_id as isize) as LPCSTR,
                    -(1 as ::core::ffi::c_int),
                    locale as LPWSTR,
                    locale_len as ::core::ffi::c_int,
                );
            } else {
                wcscpy(locale, RUSTCONV_WSTR_6FD0330EB8EC.as_ptr());
            }
        }
        OPENTYPE_PLATFORM_WIN => {
            if LCIDToLocaleName(
                MAKELCID!(lang_id as DWORD, SORT_DEFAULT as DWORD),
                locale as LPWSTR,
                locale_len as ::core::ffi::c_int,
                0 as DWORD,
            ) == 0
            {
                FIXME!(
                    "failed to get locale name for lcid=0x%08lx\n",
                    MAKELCID!(lang_id as DWORD, SORT_DEFAULT as DWORD)
                );
                wcscpy(locale, RUSTCONV_WSTR_6FD0330EB8EC.as_ptr());
            }
        }
        OPENTYPE_PLATFORM_UNICODE => {
            wcscpy(locale, RUSTCONV_WSTR_6FD0330EB8EC.as_ptr());
        }
        _ => {
            FIXME!("unknown platform %d\n", platform as ::core::ffi::c_uint);
        }
    }
}

unsafe extern "C" fn opentype_is_english_namerecord(table: *const dwrite_fonttable, idx: core::ffi::c_uint) -> BOOL {
    let header: *const name_header = (*table).data as *const name_header;
    let record: *const name_record;

    record = (core::ptr::addr_of!((*header).records) as *const name_record).offset(idx as isize);

    return (GET_BE_WORD!((*record).platformID) as core::ffi::c_int == OPENTYPE_PLATFORM_MAC as core::ffi::c_int
        && GET_BE_WORD!((*record).languageID) as core::ffi::c_int == TT_NAME_MAC_LANGID_ENGLISH as core::ffi::c_int) as BOOL;
}

unsafe extern "C" fn opentype_decode_namerecord(
    table: *const dwrite_fonttable,
    idx: ::core::ffi::c_uint,
    strings: *mut IDWriteLocalizedStrings,
) -> BOOL {
    let mut lang_id: USHORT = 0;
    let mut length: USHORT = 0;
    let mut offset: USHORT = 0;
    let mut encoding: USHORT = 0;
    let mut platform: USHORT = 0;
    let header: *const name_header = (*table).data as *const name_header;
    let mut record: *const name_record = core::ptr::null();
    let mut i: ::core::ffi::c_uint = 0;
    let mut string_offset: ::core::ffi::c_uint = 0;
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut name: *const ::core::ffi::c_void = core::ptr::null();

    string_offset = table_read_be_word(
        table,
        core::mem::offset_of!(name_header, stringOffset) as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uint;

    record = (core::ptr::addr_of!((*header).records) as *const name_record)
        .offset(idx as isize);

    platform = GET_BE_WORD!((*record).platformID);
    lang_id = GET_BE_WORD!((*record).languageID);
    length = GET_BE_WORD!((*record).length);
    offset = GET_BE_WORD!((*record).offset);
    encoding = GET_BE_WORD!((*record).encodingID);

    name = table_read_ensure(
        table,
        string_offset.wrapping_add(offset as ::core::ffi::c_uint),
        length as ::core::ffi::c_uint,
    );
    if name.is_null() {
        return (FALSE) as BOOL;
    }

    if (lang_id as ::core::ffi::c_int) < 0x8000 {
        let mut locale: [WCHAR; (LOCALE_NAME_MAX_LENGTH as _)] = [0; (LOCALE_NAME_MAX_LENGTH as _)];
        let mut name_string: *mut WCHAR = core::ptr::null_mut();
        let mut codepage: UINT = 0;

        codepage = get_name_record_codepage(platform as OPENTYPE_PLATFORM_ID, encoding);
        get_name_record_locale(
            platform as OPENTYPE_PLATFORM_ID,
            lang_id,
            core::ptr::addr_of_mut!(locale) as *mut WCHAR,
            ARRAY_SIZE!(locale) as USHORT,
        );

        if length != 0 {
            if codepage != 0 {
                let mut len: DWORD = MultiByteToWideChar(
                    codepage,
                    0,
                    name as LPCSTR,
                    length as ::core::ffi::c_int,
                    core::ptr::null_mut::<WCHAR>(),
                    0,
                ) as DWORD;
                name_string = malloc(
                    (core::mem::size_of::<WCHAR>() as size_t)
                        .wrapping_mul(len.wrapping_add(1 as DWORD) as size_t),
                ) as *mut WCHAR;
                MultiByteToWideChar(
                    codepage,
                    0,
                    name as LPCSTR,
                    length as ::core::ffi::c_int,
                    name_string as LPWSTR,
                    len as ::core::ffi::c_int,
                );
                *name_string.offset(len as isize) = 0;
            } else {
                length = (length as usize / core::mem::size_of::<WCHAR>()) as USHORT;
                name_string = heap_strdupnW(
                    name as *const WCHAR,
                    length as UINT32,
                ) as *mut WCHAR;
                i = 0;
                while i < length as ::core::ffi::c_uint {
                    *name_string.offset(i as isize) =
                        GET_BE_WORD!(*name_string.offset(i as isize)) as WCHAR;
                    i = i.wrapping_add(1);
                }
            }
        } else {
            name_string = calloc(
                1,
                core::mem::size_of::<WCHAR>() as size_t,
            ) as *mut WCHAR;
        }

        add_localizedstring(
            strings,
            core::ptr::addr_of_mut!(locale) as *mut WCHAR,
            name_string,
        );
        free(name_string as *mut ::core::ffi::c_void);

        ret = (wcscmp(
            core::ptr::addr_of_mut!(locale) as *mut WCHAR,
            RUSTCONV_WSTR_6FD0330EB8EC.as_ptr(),
        ) == 0) as ::core::ffi::c_int as BOOL;
    } else {
        FIXME!("handle NAME format 1\n");
    }

    return ret;
}

unsafe extern "C" fn opentype_get_font_strings_from_id(table: *const dwrite_fonttable, id: OPENTYPE_STRING_ID, strings: *mut *mut IDWriteLocalizedStrings) -> HRESULT {
    let mut i: ::core::ffi::c_int;
    let mut count: ::core::ffi::c_int;
    let mut candidate_mac: ::core::ffi::c_int;
    let mut candidate_mac_en: ::core::ffi::c_int;
    let mut candidate_unicode: ::core::ffi::c_int;
    let mut records: *const name_record;
    let mut has_english: BOOL;
    let mut format: WORD;
    let mut hr: HRESULT;

    if (*table).data.is_null() {
        return E_FAIL;
    }

    hr = create_localizedstrings(strings);
    if hr < 0 {
        return hr;
    }

    format = table_read_be_word(table, core::mem::offset_of!(name_header, format) as ::core::ffi::c_uint);

    if format as ::core::ffi::c_int != 0 && format as ::core::ffi::c_int != 1 {
        FIXME!("unsupported NAME format %d\n", format as ::core::ffi::c_int);
    }

    count = table_read_be_word(table, core::mem::offset_of!(name_header, count) as ::core::ffi::c_uint) as ::core::ffi::c_int;

    records = table_read_ensure(
        table,
        core::mem::offset_of!(name_header, records) as ::core::ffi::c_uint,
        (count as usize).wrapping_mul(core::mem::size_of::<name_record>()) as ::core::ffi::c_uint,
    ) as *const name_record;
    if records.is_null() {
        count = 0;
    }

    has_english = (FALSE) as BOOL;
    candidate_unicode = -1;
    candidate_mac = candidate_unicode;
    candidate_mac_en = candidate_unicode;

    i = 0;
    while i < count {
        let mut platform: ::core::ffi::c_ushort;

        if GET_BE_WORD!((*records.offset(i as isize)).nameID) as ::core::ffi::c_uint != id as ::core::ffi::c_uint {
            i += 1;
            continue;
        }

        platform = GET_BE_WORD!((*records.offset(i as isize)).platformID) as ::core::ffi::c_ushort;
        match platform as ::core::ffi::c_int {
            OPENTYPE_PLATFORM_UNICODE => {
                if candidate_unicode == -1 {
                    candidate_unicode = i;
                }
            }
            OPENTYPE_PLATFORM_MAC => {
                if candidate_mac == -1 {
                    candidate_mac = i;
                }
                if candidate_mac_en == -1 && opentype_is_english_namerecord(table, i as ::core::ffi::c_uint) != 0 {
                    candidate_mac_en = i;
                }
            }
            OPENTYPE_PLATFORM_WIN => {
                has_english |= opentype_decode_namerecord(table, i as ::core::ffi::c_uint, *strings);
            }
            _ => {
                FIXME!("platform %i not supported\n", platform as ::core::ffi::c_int);
            }
        }
        i += 1;
    }

    if get_localizedstrings_count(*strings) == 0 && candidate_mac != -1 {
        has_english |= opentype_decode_namerecord(table, candidate_mac as ::core::ffi::c_uint, *strings);
    }
    if get_localizedstrings_count(*strings) == 0 && candidate_unicode != -1 {
        has_english |= opentype_decode_namerecord(table, candidate_unicode as ::core::ffi::c_uint, *strings);
    }
    if has_english == 0 && candidate_mac_en != -1 {
        opentype_decode_namerecord(table, candidate_mac_en as ::core::ffi::c_uint, *strings);
    }

    if get_localizedstrings_count(*strings) == 0 {
        IDWriteLocalizedStrings_Release(*strings);
        *strings = core::ptr::null_mut();
    }

    if !(*strings).is_null() {
        sort_localizedstrings(*strings);
    }

    return if !(*strings).is_null() { S_OK } else { E_FAIL };
}

unsafe extern "C" fn meta_get_lng_name(mut str: *mut WCHAR, mut ctx: *mut *mut WCHAR) -> *mut WCHAR {
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    if str.is_null() {
        str = *ctx;
    }
    while *str != 0 && !wcschr(RUSTCONV_WSTR_82294FD79A0D.as_ptr(), *str).is_null() {
        str = str.offset(1);
    }
    if *str == 0 {
        return core::ptr::null_mut();
    }
    ret = str;
    str = str.offset(1);
    while *str != 0 && wcschr(RUSTCONV_WSTR_82294FD79A0D.as_ptr(), *str).is_null() {
        str = str.offset(1);
    }
    if *str != 0 {
        let fresh49 = str;
        str = str.offset(1);
        *fresh49 = 0 as WCHAR;
    }
    *ctx = str;
    return ret;
}

unsafe extern "C" fn opentype_get_font_strings_from_meta(
    stream_desc: *const file_stream_desc,
    id: DWRITE_INFORMATIONAL_STRING_ID,
    ret: *mut *mut IDWriteLocalizedStrings,
) -> HRESULT {
    let mut maps: *const meta_data_map = core::ptr::null();
    let mut strings: *mut IDWriteLocalizedStrings = core::ptr::null_mut();
    let mut meta: dwrite_fonttable = core::mem::zeroed();
    let mut version: DWORD = 0;
    let mut i: DWORD = 0;
    let mut count: DWORD = 0;
    let mut tag: DWORD = 0;
    let mut hr: HRESULT = 0;

    *ret = core::ptr::null_mut();

    match id {
        DWRITE_INFORMATIONAL_STRING_DESIGN_SCRIPT_LANGUAGE_TAG => {
            tag = MS_DLNG_TAG as DWORD;
        }
        DWRITE_INFORMATIONAL_STRING_SUPPORTED_SCRIPT_LANGUAGE_TAG => {
            tag = MS_SLNG_TAG as DWORD;
        }
        _ => {
            WARN!("Unexpected id %d.\n", id);
            return S_OK;
        }
    }

    hr = create_localizedstrings(core::ptr::addr_of_mut!(strings));
    if hr < 0 {
        return hr;
    }

    opentype_get_font_table(stream_desc, MS_META_TAG, core::ptr::addr_of_mut!(meta));

    if !meta.data.is_null() {
        'end: {
            version = table_read_be_dword(core::ptr::addr_of_mut!(meta), 0);
            if version != 1 {
                WARN!("Unexpected meta table version %ld.\n", version);
                break 'end;
            } else {
                count = table_read_be_dword(
                    core::ptr::addr_of_mut!(meta),
                    core::mem::offset_of!(meta_header, data_maps_count) as u32,
                );
                maps = table_read_ensure(
                    core::ptr::addr_of_mut!(meta),
                    core::mem::offset_of!(meta_header, maps) as u32,
                    count.wrapping_mul(core::mem::size_of::<meta_data_map>() as DWORD),
                ) as *const meta_data_map;
                if maps.is_null() {
                    break 'end;
                }

                i = 0;
                while i < count {
                    let mut data: *const core::ffi::c_char = core::ptr::null();
                    if (*maps.offset(i as isize)).tag == tag
                        && (*maps.offset(i as isize)).length != 0
                    {
                        let mut length: DWORD = GET_BE_DWORD!((*maps.offset(i as isize)).length);
                        let mut j: DWORD = 0;

                        data = table_read_ensure(
                            core::ptr::addr_of_mut!(meta),
                            GET_BE_DWORD!((*maps.offset(i as isize)).offset),
                            length,
                        ) as *const core::ffi::c_char;
                        if !data.is_null() {
                            let mut ptrW: *mut WCHAR = core::ptr::null_mut();
                            let mut ctx: *mut WCHAR = core::ptr::null_mut();
                            let mut token: *mut WCHAR = core::ptr::null_mut();

                            ptrW = malloc(
                                (length.wrapping_add(1) as size_t)
                                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                            ) as *mut WCHAR;
                            if ptrW.is_null() {
                                hr = E_OUTOFMEMORY;
                                break 'end;
                            } else {
                                /* Data is stored in comma separated list, ASCII range only. */
                                j = 0;
                                while j < length {
                                    *ptrW.offset(j as isize) = *data.offset(j as isize) as WCHAR;
                                    j = j.wrapping_add(1);
                                }
                                *ptrW.offset(length as isize) = 0 as WCHAR;

                                token = meta_get_lng_name(ptrW, core::ptr::addr_of_mut!(ctx));

                                while !token.is_null() {
                                    add_localizedstring(strings, RUSTCONV_WSTR_96A296D224F2.as_ptr(), token);
                                    token = meta_get_lng_name(
                                        core::ptr::null_mut(),
                                        core::ptr::addr_of_mut!(ctx),
                                    );
                                }

                                free(ptrW as *mut core::ffi::c_void);
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, meta.context);
    }

    if IDWriteLocalizedStrings_GetCount(strings) != 0 {
        *ret = strings;
    } else {
        IDWriteLocalizedStrings_Release(strings);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_info_strings(
    stream_desc: *const file_stream_desc,
    id: DWRITE_INFORMATIONAL_STRING_ID,
    strings: *mut *mut IDWriteLocalizedStrings,
) -> HRESULT {
    let mut name: dwrite_fonttable = dwrite_fonttable {
        data: ::core::ptr::null::<BYTE>(),
        context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    match id {
        DWRITE_INFORMATIONAL_STRING_DESIGN_SCRIPT_LANGUAGE_TAG | DWRITE_INFORMATIONAL_STRING_SUPPORTED_SCRIPT_LANGUAGE_TAG => {
            opentype_get_font_strings_from_meta(stream_desc, id, strings);
        }
        _ => {
            opentype_get_font_table(stream_desc, MS_NAME_TAG, &raw mut name);
            opentype_get_font_strings_from_id(
                &raw mut name,
                dwriteid_to_opentypeid[id as usize] as OPENTYPE_STRING_ID,
                strings,
            );
            if !name.context.is_null() {
                IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, name.context);
            }
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_familyname(
    stream_desc: *const file_stream_desc,
    family_model: DWRITE_FONT_FAMILY_MODEL,
    names: *mut *mut IDWriteLocalizedStrings,
) -> HRESULT {
    static mut wws_candidates: [u32; 4] = [
        OPENTYPE_STRING_WWS_FAMILY_NAME as u32,
        OPENTYPE_STRING_TYPOGRAPHIC_FAMILY_NAME as u32,
        OPENTYPE_STRING_FAMILY_NAME as u32,
        !(0 as u32),
    ];
    static mut typographic_candidates: [u32; 4] = [
        OPENTYPE_STRING_TYPOGRAPHIC_FAMILY_NAME as u32,
        OPENTYPE_STRING_WWS_FAMILY_NAME as u32,
        OPENTYPE_STRING_FAMILY_NAME as u32,
        !(0 as u32),
    ];
    let mut os2: dwrite_fonttable = dwrite_fonttable {
        data: core::ptr::null::<BYTE>(),
        context: core::ptr::null_mut::<core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut name: dwrite_fonttable = dwrite_fonttable {
        data: core::ptr::null::<BYTE>(),
        context: core::ptr::null_mut::<core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };
    let mut id: *const u32 = core::ptr::null::<u32>();
    let mut try_wws_name: BOOL = 0;
    let mut hr: HRESULT = 0;

    opentype_get_font_table(stream_desc, MS_OS2_TAG, core::ptr::addr_of_mut!(os2));
    opentype_get_font_table(stream_desc, MS_NAME_TAG, core::ptr::addr_of_mut!(name));

    *names = core::ptr::null_mut::<IDWriteLocalizedStrings>();

    if family_model as u32 == DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC as u32 {
        id = core::ptr::addr_of!(typographic_candidates) as *const u32;
    } else {
        opentype_get_font_table(stream_desc, MS_OS2_TAG, core::ptr::addr_of_mut!(os2));
        try_wws_name = (!os2.data.is_null()
            && (table_read_be_word(
                core::ptr::addr_of_mut!(os2),
                core::mem::offset_of!(tt_os2, fsSelection) as u32,
            ) as u32
                & OS2_FSSELECTION_WWS as u32)
                == 0) as BOOL;
        if !os2.context.is_null() {
            IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, os2.context);
        }

        id = core::ptr::addr_of!(wws_candidates) as *const u32;
        if try_wws_name == 0 {
            id = id.offset(1);
        }
    }

    while *id != !(0 as u32) {
        hr = opentype_get_font_strings_from_id(
            core::ptr::addr_of_mut!(name),
            *id as OPENTYPE_STRING_ID,
            names,
        );
        if hr >= 0 {
            break;
        }
        id = id.offset(1);
    }

    if !name.context.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, name.context);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_facename(
    stream_desc: *mut file_stream_desc,
    lfname: *mut WCHAR,
    names: *mut *mut IDWriteLocalizedStrings,
) -> HRESULT {
    let mut os2: dwrite_fonttable = core::mem::zeroed();
    let mut name: dwrite_fonttable = core::mem::zeroed();
    let mut lfnames: *mut IDWriteLocalizedStrings = core::ptr::null_mut();
    let mut fsselection: UINT16 = 0;
    let mut hr: HRESULT = 0;

    opentype_get_font_table(stream_desc, MS_OS2_TAG, core::ptr::addr_of_mut!(os2));
    opentype_get_font_table(stream_desc, MS_NAME_TAG, core::ptr::addr_of_mut!(name));

    *names = core::ptr::null_mut();

    /* if Preferred Family doesn't conform to WWS model try WWS name */
    fsselection = (if !os2.data.is_null() {
        table_read_be_word(
            core::ptr::addr_of_mut!(os2),
            FIELD_OFFSET!(tt_os2, fsSelection) as core::ffi::c_uint,
        ) as core::ffi::c_int
    } else {
        0 as core::ffi::c_int
    }) as UINT16;
    if !os2.data.is_null() && ((fsselection as UINT32 & OS2_FSSELECTION_WWS) == 0) {
        hr = opentype_get_font_strings_from_id(
            core::ptr::addr_of_mut!(name),
            (OPENTYPE_STRING_WWS_SUBFAMILY_NAME) as OPENTYPE_STRING_ID,
            names,
        );
    } else {
        hr = E_FAIL;
    }

    if hr < 0 {
        hr = opentype_get_font_strings_from_id(
            core::ptr::addr_of_mut!(name),
            (OPENTYPE_STRING_TYPOGRAPHIC_SUBFAMILY_NAME) as OPENTYPE_STRING_ID,
            names,
        );
    }
    if hr < 0 {
        hr = opentype_get_font_strings_from_id(
            core::ptr::addr_of_mut!(name),
            (OPENTYPE_STRING_SUBFAMILY_NAME) as OPENTYPE_STRING_ID,
            names,
        );
    }

    /* User locale is preferred, with fallback to en-us. */
    *lfname = 0 as WCHAR;
    if opentype_get_font_strings_from_id(
        core::ptr::addr_of_mut!(name),
        (OPENTYPE_STRING_FAMILY_NAME) as OPENTYPE_STRING_ID,
        core::ptr::addr_of_mut!(lfnames),
    ) >= 0
    {
        let mut localeW: [WCHAR; (LOCALE_NAME_MAX_LENGTH as _)] = [0; (LOCALE_NAME_MAX_LENGTH as _)];
        let mut index: UINT32 = 0;
        let mut exists: BOOL = 0;

        exists = FALSE as BOOL;
        if GetSystemDefaultLocaleName(
            core::ptr::addr_of_mut!(localeW) as *mut WCHAR,
            ARRAY_SIZE!(localeW) as core::ffi::c_int,
        ) != 0
        {
            IDWriteLocalizedStrings_FindLocaleName(
                lfnames,
                core::ptr::addr_of_mut!(localeW) as *mut WCHAR,
                core::ptr::addr_of_mut!(index),
                core::ptr::addr_of_mut!(exists),
            );
        }

        if exists == 0 {
            IDWriteLocalizedStrings_FindLocaleName(
                lfnames,
                RUSTCONV_WSTR_262E92180B1E.as_ptr(),
                core::ptr::addr_of_mut!(index),
                core::ptr::addr_of_mut!(exists),
            );
        }

        if exists != 0 {
            let mut length: UINT32 = 0 as UINT32;
            let mut nameW: *mut WCHAR = core::ptr::null_mut();

            IDWriteLocalizedStrings_GetStringLength(lfnames, index, core::ptr::addr_of_mut!(length));
            nameW = malloc(
                (length.wrapping_add(1 as UINT32) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;
            if !nameW.is_null() {
                *nameW = 0 as WCHAR;
                IDWriteLocalizedStrings_GetString(
                    lfnames,
                    index,
                    nameW,
                    length.wrapping_add(1 as UINT32),
                );
                lstrcpynW(
                    lfname as LPWSTR,
                    nameW as LPCWSTR,
                    LF_FACESIZE as core::ffi::c_int,
                );
                free(nameW as *mut core::ffi::c_void);
            }
        }

        IDWriteLocalizedStrings_Release(lfnames);
    }

    if !os2.context.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, os2.context);
    }
    if !name.context.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, name.context);
    }

    return hr;
}

unsafe extern "C" fn opentype_get_langsys(table: *const ot_gsubgpos_table, script_index: ::core::ffi::c_uint, language_index: ::core::ffi::c_uint, feature_count: *mut ::core::ffi::c_uint) -> *const ot_langsys {
    let mut table_offset: ::core::ffi::c_uint;
    let mut langsys_offset: ::core::ffi::c_uint;
    let mut langsys: *const ot_langsys = core::ptr::null::<ot_langsys>();

    *feature_count = 0 as ::core::ffi::c_uint;

    if (*table).table.data.is_null() || script_index == !(0 as ::core::ffi::c_uint) {
        return core::ptr::null::<ot_langsys>();
    }

    /* ScriptTable offset. */
    table_offset = table_read_be_word(
        core::ptr::addr_of!((*table).table),
        ((*table).script_list as ::core::ffi::c_uint)
            .wrapping_add(core::mem::offset_of!(ot_script_list, scripts) as ::core::ffi::c_uint)
            .wrapping_add(script_index.wrapping_mul(core::mem::size_of::<ot_script_record>() as ::core::ffi::c_uint))
            .wrapping_add(core::mem::offset_of!(ot_script_record, script) as ::core::ffi::c_uint),
    ) as ::core::ffi::c_uint;
    if table_offset == 0 {
        return core::ptr::null::<ot_langsys>();
    }

    if language_index == !(0 as ::core::ffi::c_uint) {
        langsys_offset = table_read_be_word(
            core::ptr::addr_of!((*table).table),
            (*table).script_list.wrapping_add(table_offset),
        ) as ::core::ffi::c_uint;
    } else {
        langsys_offset = table_read_be_word(
            core::ptr::addr_of!((*table).table),
            ((*table).script_list as ::core::ffi::c_uint)
                .wrapping_add(table_offset)
                .wrapping_add(core::mem::offset_of!(ot_script, langsys) as ::core::ffi::c_uint)
                .wrapping_add(language_index.wrapping_mul(core::mem::size_of::<ot_langsys_record>() as ::core::ffi::c_uint))
                .wrapping_add(core::mem::offset_of!(ot_langsys_record, langsys) as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
    }
    langsys_offset = langsys_offset.wrapping_add((*table).script_list.wrapping_add(table_offset));

    *feature_count = table_read_be_word(
        core::ptr::addr_of!((*table).table),
        langsys_offset.wrapping_add(core::mem::offset_of!(ot_langsys, feature_count) as ::core::ffi::c_uint),
    ) as ::core::ffi::c_uint;
    if *feature_count != 0 {
        langsys = table_read_ensure(
            core::ptr::addr_of!((*table).table),
            langsys_offset,
            (core::mem::offset_of!(ot_langsys, feature_index) as ::core::ffi::c_uint)
                .wrapping_add((*feature_count).wrapping_mul(core::mem::size_of::<u16>() as ::core::ffi::c_uint)),
        ) as *const ot_langsys;
    }
    if langsys.is_null() {
        *feature_count = 0 as ::core::ffi::c_uint;
    }

    return langsys;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_typographic_features(mut table: *mut ot_gsubgpos_table, mut script_index: ::core::ffi::c_uint, mut language_index: ::core::ffi::c_uint, mut t: *mut tag_array) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut total_feature_count: ::core::ffi::c_uint = 0;
    let mut script_feature_count: ::core::ffi::c_uint = 0;
    let mut feature_list: *const ot_feature_list = ::core::ptr::null::<ot_feature_list>();
    let mut langsys: *const ot_langsys = ::core::ptr::null::<ot_langsys>();
    langsys = opentype_get_langsys(
        table,
        script_index,
        language_index,
        &raw mut script_feature_count,
    );
    total_feature_count = table_read_be_word(
        &raw mut (*table).table,
        (*table).feature_list,
    ) as ::core::ffi::c_uint;
    if total_feature_count == 0 {
        return;
    }
    feature_list = table_read_ensure(
        &raw mut (*table).table,
        (*table).feature_list,
        (FIELD_OFFSET!(ot_feature_list, features) as ::core::ffi::c_uint).wrapping_add(
            (total_feature_count as usize * ::core::mem::size_of::<ot_feature_record>())
                as ::core::ffi::c_uint,
        ),
    ) as *const ot_feature_list;
    if feature_list.is_null() {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < script_feature_count {
        let mut feature_index: ::core::ffi::c_uint = GET_BE_WORD!(
            *(&raw const (*langsys).feature_index as *const u16).offset(i as isize),
        ) as ::core::ffi::c_uint;
        if !(feature_index >= total_feature_count) {
            if dwrite_array_reserve(
                &raw mut (*t).tags as *mut *mut ::core::ffi::c_void,
                &raw mut (*t).capacity,
                (*t).count.wrapping_add(1 as size_t),
                ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
            ) == 0
            {
                return;
            }
            let fresh50 = (*t).count;
            (*t).count = (*t).count.wrapping_add(1);
            *(*t).tags.offset(fresh50 as isize) = (*(&raw const (*feature_list).features
                as *const ot_feature_record)
                .offset(feature_index as isize))
            .tag as ::core::ffi::c_uint;
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn find_vdmx_group(mut hdr: *const vdmx_header) -> ::core::ffi::c_uint {
    let mut num_ratios: WORD = 0;
    let mut i: WORD = 0;
    let mut ratios: *const vdmx_ratio =
        hdr.offset(1 as ::core::ffi::c_int as isize) as *mut vdmx_ratio;
    let mut dev_x_ratio: BYTE = 1 as BYTE;
    let mut dev_y_ratio: BYTE = 1 as BYTE;
    let mut group_offset: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    num_ratios = GET_BE_WORD!((*hdr).num_ratios as USHORT) as WORD;
    i = 0 as WORD;
    while (i as ::core::ffi::c_int) < num_ratios as ::core::ffi::c_int {
        if !((*ratios.offset(i as isize)).bCharSet == 0) {
            if (*ratios.offset(i as isize)).xRatio as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
                && (*ratios.offset(i as isize)).yStartRatio as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                && (*ratios.offset(i as isize)).yEndRatio as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                || (*ratios.offset(i as isize)).xRatio as ::core::ffi::c_int
                    == dev_x_ratio as ::core::ffi::c_int
                    && (*ratios.offset(i as isize)).yStartRatio as ::core::ffi::c_int
                        <= dev_y_ratio as ::core::ffi::c_int
                    && (*ratios.offset(i as isize)).yEndRatio as ::core::ffi::c_int
                        >= dev_y_ratio as ::core::ffi::c_int
            {
                group_offset = GET_BE_WORD!(
                    *(ratios.offset(num_ratios as ::core::ffi::c_int as isize) as *const WORD)
                        .offset(i as ::core::ffi::c_int as isize),
                ) as ::core::ffi::c_uint;
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    return group_offset;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_vdmx_size(vdmx: *const dwrite_fonttable, emsize: INT, ascent: *mut UINT16, descent: *mut UINT16) -> BOOL {
    let mut num_ratios: u32;
    let mut num_recs: u32;
    let mut group_offset: u32;
    let mut i: u32;
    let mut header: *const vdmx_header;
    let mut group: *const vdmx_group;

    if (*vdmx).exists == 0 {
        return (FALSE) as BOOL;
    }

    num_ratios = table_read_be_word(vdmx, (FIELD_OFFSET!(vdmx_header, num_ratios)) as UINT32) as u32;
    num_recs = table_read_be_word(vdmx, (FIELD_OFFSET!(vdmx_header, num_recs)) as UINT32) as u32;

    header = table_read_ensure(
        vdmx,
        0,
        (core::mem::size_of::<vdmx_header>() as u32)
            .wrapping_add(num_ratios.wrapping_mul(core::mem::size_of::<vdmx_ratio>() as u32))
            .wrapping_add(num_recs.wrapping_mul(core::mem::size_of::<vdmx_group>() as u32)),
    ) as *const vdmx_header;

    if header.is_null() {
        return (FALSE) as BOOL;
    }

    group_offset = find_vdmx_group(header) as u32;
    if group_offset == 0 {
        return (FALSE) as BOOL;
    }

    num_recs = table_read_be_word(vdmx, group_offset) as u32;
    group = table_read_ensure(
        vdmx,
        group_offset,
        FIELD_OFFSET!(vdmx_group, entries[num_recs as usize]) as u32,
    ) as *const vdmx_group;

    if group.is_null() {
        return (FALSE) as BOOL;
    }

    if emsize < (*group).startsz as INT || emsize >= (*group).endsz as INT {
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < num_recs {
        let mut ppem: WORD = GET_BE_WORD!(
            (*(core::ptr::addr_of!((*group).entries) as *const vdmx_vtable).offset(i as isize)).yPelHeight as USHORT,
        ) as WORD;
        if ppem as INT > emsize {
            FIXME!("interpolate %d\n", emsize);
            return (FALSE) as BOOL;
        }

        if ppem as INT == emsize {
            *ascent = GET_BE_WORD!(
                (*(core::ptr::addr_of!((*group).entries) as *const vdmx_vtable).offset(i as isize)).yMax as USHORT,
            ) as SHORT as UINT16;
            *descent = (-(GET_BE_WORD!(
                (*(core::ptr::addr_of!((*group).entries) as *const vdmx_vtable).offset(i as isize)).yMin as USHORT,
            ) as SHORT as INT)) as UINT16;
            return (TRUE) as BOOL;
        }

        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_gasp_flags(gasp: *const dwrite_fonttable, emsize: f32) -> u32 {
    let mut version: u32 = 0;
    let mut num_ranges: u32 = 0;
    let mut i: u32 = 0;
    let mut table: *const gasp_header = core::ptr::null();
    let mut flags: WORD = 0;

    if (*gasp).exists == 0 {
        return 0;
    }

    num_ranges = table_read_be_word(gasp, FIELD_OFFSET!(gasp_header, num_ranges) as u32) as u32;

    table = table_read_ensure(
        gasp,
        0,
        FIELD_OFFSET!(gasp_header, ranges[num_ranges as usize]) as u32,
    ) as *const gasp_header;
    if table.is_null() {
        return 0;
    }

    version = GET_BE_WORD!((*table).version) as u32;
    'done: {
        if version > 1 {
            ERR!("Unsupported gasp table format version %u.\n", version);
            break 'done;
        }

        i = 0;
        while i < num_ranges {
            flags = GET_BE_WORD!(
                (*(core::ptr::addr_of!((*table).ranges) as *const gasp_range).offset(i as isize)).flags,
            );
            if emsize
                <= GET_BE_WORD!(
                    (*(core::ptr::addr_of!((*table).ranges) as *const gasp_range).offset(i as isize))
                        .max_ppem,
                ) as f32
            {
                break;
            }
            i = i.wrapping_add(1);
        }
    }

    flags as u32
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_cpal_palettecount(cpal: *const dwrite_fonttable) -> ::core::ffi::c_uint {
    return table_read_be_word(cpal, core::mem::offset_of!(cpal_header_0, num_palettes) as ::core::ffi::c_uint) as ::core::ffi::c_uint;
}

#[no_mangle]
pub unsafe extern "C" fn opentype_get_cpal_paletteentrycount(
    cpal: *const dwrite_fonttable,
) -> ::core::ffi::c_uint {
    return table_read_be_word(
        cpal,
        core::mem::offset_of!(cpal_header_0, num_palette_entries) as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_cpal_entries(
    cpal: *const dwrite_fonttable,
    palette: ::core::ffi::c_uint,
    mut first_entry_index: ::core::ffi::c_uint,
    entry_count: ::core::ffi::c_uint,
    entries: *mut DWRITE_COLOR_F,
) -> HRESULT {
    #[repr(C)]
    struct d3d_color {
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    }

    let mut num_palettes: ::core::ffi::c_uint;
    let mut num_palette_entries: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut records: *const cpal_color_record;
    let mut header: *const cpal_header_0;
    let colors: *mut d3d_color = entries as *mut ::core::ffi::c_void as *mut d3d_color;

    header = table_read_ensure(
        cpal,
        0,
        core::mem::size_of::<cpal_header_0>() as ::core::ffi::c_uint,
    ) as *const cpal_header_0;

    if (*cpal).exists == 0 || header.is_null() {
        return DWRITE_E_NOCOLOR;
    }

    num_palettes = GET_BE_WORD!((*header).num_palettes) as ::core::ffi::c_uint;
    if palette >= num_palettes {
        return DWRITE_E_NOCOLOR;
    }

    header = table_read_ensure(
        cpal,
        0,
        FIELD_OFFSET!(cpal_header_0, color_record_indices[palette as usize]) as ::core::ffi::c_uint,
    ) as *const cpal_header_0;
    if header.is_null() {
        return DWRITE_E_NOCOLOR;
    }

    num_palette_entries = GET_BE_WORD!((*header).num_palette_entries) as ::core::ffi::c_uint;
    if first_entry_index.wrapping_add(entry_count) > num_palette_entries {
        return E_INVALIDARG;
    }

    records = table_read_ensure(
        cpal,
        GET_BE_DWORD!((*header).offset_first_color_record) as ::core::ffi::c_uint,
        (core::mem::size_of::<cpal_color_record>() as ::core::ffi::c_uint)
            .wrapping_mul(GET_BE_WORD!((*header).num_color_records) as ::core::ffi::c_uint),
    ) as *const cpal_color_record;
    if records.is_null() {
        return DWRITE_E_NOCOLOR;
    }

    first_entry_index = first_entry_index.wrapping_add(GET_BE_WORD!(
        *(core::ptr::addr_of!((*header).color_record_indices) as *const UINT16)
            .offset(palette as isize),
    ) as ::core::ffi::c_uint);

    i = 0;
    while i < entry_count {
        (*colors.offset(i as isize)).r = (*records
            .offset(first_entry_index.wrapping_add(i) as isize))
        .red as ::core::ffi::c_int as ::core::ffi::c_float
            / 255.0f32;
        (*colors.offset(i as isize)).g =
            (*records.offset(first_entry_index.wrapping_add(i) as isize)).green
                as ::core::ffi::c_int as ::core::ffi::c_float
                / 255.0f32;
        (*colors.offset(i as isize)).b = (*records
            .offset(first_entry_index.wrapping_add(i) as isize))
        .blue as ::core::ffi::c_int
            as ::core::ffi::c_float
            / 255.0f32;
        (*colors.offset(i as isize)).a =
            (*records.offset(first_entry_index.wrapping_add(i) as isize)).alpha
                as ::core::ffi::c_int as ::core::ffi::c_float
                / 255.0f32;
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn colr_compare_gid(g: *const core::ffi::c_void, r: *const core::ffi::c_void) -> core::ffi::c_int {
    let record: *const colr_baseglyph_record = r as *const colr_baseglyph_record;
    let glyph: UINT16 = *(g as *const UINT16);
    let GID: UINT16 = GET_BE_WORD!((*record).glyph);
    let mut ret: core::ffi::c_int = 0;

    if glyph > GID {
        ret = 1;
    } else if glyph < GID {
        ret = -1;
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_colr_glyph(
    colr: *const dwrite_fonttable,
    mut glyph: UINT16,
    ret: *mut dwrite_colorglyph,
) -> HRESULT {
    let mut num_baseglyph_records: ::core::ffi::c_uint = 0;
    let mut offset_baseglyph_records: ::core::ffi::c_uint = 0;
    let mut record: *const colr_baseglyph_record = ::core::ptr::null::<colr_baseglyph_record>();
    let mut layer: *const colr_layer_record = ::core::ptr::null::<colr_layer_record>();
    let mut header: *const colr_header = ::core::ptr::null::<colr_header>();

    memset(
        ret as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<dwrite_colorglyph>() as size_t,
    );
    (*ret).glyph = glyph;
    (*ret).palette_index = 0xffff;

    header = table_read_ensure(
        colr,
        0,
        ::core::mem::size_of::<colr_header>() as ::core::ffi::c_uint,
    ) as *const colr_header;
    if header.is_null() {
        return S_FALSE;
    }

    num_baseglyph_records = GET_BE_WORD!((*header).num_baseglyph_records) as ::core::ffi::c_uint;
    offset_baseglyph_records = GET_BE_DWORD!((*header).offset_baseglyph_records) as ::core::ffi::c_uint;
    if table_read_ensure(
        colr,
        offset_baseglyph_records,
        (num_baseglyph_records as usize)
            .wrapping_mul(::core::mem::size_of::<colr_baseglyph_record>() as usize)
            as ::core::ffi::c_uint,
    )
    .is_null()
    {
        return S_FALSE;
    }

    record = bsearch(
        core::ptr::addr_of_mut!(glyph) as *const ::core::ffi::c_void,
        (*colr).data.offset(offset_baseglyph_records as isize) as *const ::core::ffi::c_void,
        num_baseglyph_records as size_t,
        ::core::mem::size_of::<colr_baseglyph_record>() as size_t,
        Some(
            colr_compare_gid
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) as *const colr_baseglyph_record;
    if record.is_null() {
        return S_FALSE;
    }

    (*ret).first_layer = GET_BE_WORD!((*record).first_layer_index);
    (*ret).num_layers = GET_BE_WORD!((*record).num_layers);

    layer = table_read_ensure(
        colr,
        GET_BE_DWORD!((*header).offset_layer_records) as ::core::ffi::c_uint,
        (((*ret).first_layer as ::core::ffi::c_int + (*ret).layer as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<colr_layer_record>() as usize)
            as ::core::ffi::c_uint,
    ) as *const colr_layer_record;
    if !layer.is_null() {
        layer = layer.offset(
            ((*ret).first_layer as ::core::ffi::c_int + (*ret).layer as ::core::ffi::c_int)
                as isize,
        );
        (*ret).glyph = GET_BE_WORD!((*layer).glyph);
        (*ret).palette_index = GET_BE_WORD!((*layer).palette_index);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_colr_next_glyph(
    colr: *const dwrite_fonttable,
    glyph: *mut dwrite_colorglyph,
) {
    let mut layer: *const colr_layer_record = ::core::ptr::null::<colr_layer_record>();
    let mut header: *const colr_header = ::core::ptr::null::<colr_header>();

    /* iterated all the way through */
    if (*glyph).layer as ::core::ffi::c_int == (*glyph).num_layers as ::core::ffi::c_int {
        return;
    }

    header = table_read_ensure(
        colr,
        0,
        ::core::mem::size_of::<colr_header>() as ::core::ffi::c_uint,
    ) as *const colr_header;
    if header.is_null() {
        return;
    }

    (*glyph).layer = (*glyph).layer.wrapping_add(1);

    layer = table_read_ensure(
        colr,
        GET_BE_DWORD!((*header).offset_layer_records) as ::core::ffi::c_uint,
        (((*glyph).first_layer as ::core::ffi::c_int + (*glyph).layer as ::core::ffi::c_int)
            as usize)
            .wrapping_mul(::core::mem::size_of::<colr_layer_record>() as usize)
            as ::core::ffi::c_uint,
    ) as *const colr_layer_record;
    if !layer.is_null() {
        layer = layer.offset(
            ((*glyph).first_layer as ::core::ffi::c_int + (*glyph).layer as ::core::ffi::c_int)
                as isize,
        );
        (*glyph).glyph = GET_BE_WORD!((*layer).glyph) as UINT16;
        (*glyph).palette_index = GET_BE_WORD!((*layer).palette_index) as UINT16;
    }
}

unsafe extern "C" fn opentype_has_font_table(fontface: *mut IDWriteFontFace5, tag: UINT32) -> BOOL {
    let mut exists: BOOL = (FALSE) as BOOL;
    let mut data: *const core::ffi::c_void = core::ptr::null();
    let mut context: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: UINT32 = 0;
    let mut hr: HRESULT;

    hr = IDWriteFontFace5_TryGetFontTable(
        fontface,
        tag,
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!(size),
        core::ptr::addr_of_mut!(context),
        core::ptr::addr_of_mut!(exists),
    );
    if hr < 0 {
        return (FALSE) as BOOL;
    }

    if exists != 0 {
        IDWriteFontFace5_ReleaseFontTable(fontface, context);
    }

    return exists;
}

unsafe extern "C" fn opentype_get_sbix_formats(mut fontface: *mut IDWriteFontFace5) -> core::ffi::c_uint {
    let mut num_strikes: core::ffi::c_uint = 0;
    let mut num_glyphs: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut j: core::ffi::c_uint = 0;
    let mut ret: core::ffi::c_uint = 0;
    let mut sbix_header: *const sbix_header = core::ptr::null::<sbix_header>();
    let mut table: dwrite_fonttable = dwrite_fonttable {
        data: core::ptr::null::<BYTE>(),
        context: core::ptr::null_mut::<core::ffi::c_void>(),
        size: 0,
        exists: 0,
    };

    memset(
        core::ptr::addr_of_mut!(table) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<dwrite_fonttable>() as size_t,
    );
    table.exists = (TRUE as i32);

    if get_fontface_table(fontface, MS_MAXP_TAG, core::ptr::addr_of_mut!(table)).is_null() {
        return 0;
    }

    num_glyphs = table_read_be_word(
        core::ptr::addr_of_mut!(table),
        core::mem::offset_of!(maxp, num_glyphs) as core::ffi::c_uint,
    ) as core::ffi::c_uint;

    IDWriteFontFace5_ReleaseFontTable(fontface, table.context);

    memset(
        core::ptr::addr_of_mut!(table) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<dwrite_fonttable>() as size_t,
    );
    table.exists = (TRUE as i32);

    if get_fontface_table(fontface, MS_SBIX_TAG, core::ptr::addr_of_mut!(table)).is_null() {
        return 0;
    }

    num_strikes = table_read_be_dword(
        core::ptr::addr_of_mut!(table),
        core::mem::offset_of!(sbix_header, num_strikes) as core::ffi::c_uint,
    ) as core::ffi::c_uint;
    sbix_header = table_read_ensure(
        core::ptr::addr_of_mut!(table),
        0,
        (core::mem::offset_of!(sbix_header, strike_offset)
            + (num_strikes as usize) * core::mem::size_of::<u32>()) as core::ffi::c_uint,
    ) as *const sbix_header;

    if !sbix_header.is_null() {
        i = 0;
        while i < num_strikes {
            let strike_offset: core::ffi::c_uint = GET_BE_DWORD!(
                *(core::ptr::addr_of!((*sbix_header).strike_offset) as *const u32).offset(i as isize),
            ) as core::ffi::c_uint;
            let strike: *const sbix_strike = table_read_ensure(
                core::ptr::addr_of_mut!(table),
                strike_offset,
                (core::mem::offset_of!(sbix_strike, glyphdata_offsets)
                    + (num_glyphs.wrapping_add(1) as usize)
                        * core::mem::size_of::<u32>()) as core::ffi::c_uint,
            ) as *const sbix_strike;

            if !strike.is_null() {
                j = 0;
                while j < num_glyphs {
                    let offset: core::ffi::c_uint = GET_BE_DWORD!(
                        *(core::ptr::addr_of!((*strike).glyphdata_offsets) as *const u32)
                            .offset(j as isize),
                    ) as core::ffi::c_uint;
                    let next_offset: core::ffi::c_uint = GET_BE_DWORD!(
                        *(core::ptr::addr_of!((*strike).glyphdata_offsets) as *const u32)
                            .offset(j.wrapping_add(1) as isize),
                    ) as core::ffi::c_uint;
                    let mut glyph_data: *const sbix_glyph_data = core::ptr::null::<sbix_glyph_data>();

                    if !(offset == next_offset) {
                        glyph_data = table_read_ensure(
                            core::ptr::addr_of_mut!(table),
                            strike_offset.wrapping_add(offset),
                            core::mem::size_of::<sbix_glyph_data>() as core::ffi::c_uint,
                        ) as *const sbix_glyph_data;

                        if !glyph_data.is_null() {
                            match (*glyph_data).graphic_type {
                                MS_PNG__TAG => {
                                    ret |= DWRITE_GLYPH_IMAGE_FORMATS_PNG;
                                }
                                MS_JPG__TAG => {
                                    ret |= DWRITE_GLYPH_IMAGE_FORMATS_JPEG;
                                }
                                MS_TIFF_TAG => {
                                    ret |= DWRITE_GLYPH_IMAGE_FORMATS_TIFF;
                                }
                                _ => {
                                    FIXME!(
                                        "unexpected bitmap format %s\n",
                                        debugstr_fourcc(GET_BE_DWORD!((*glyph_data).graphic_type))
                                    );
                                }
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    IDWriteFontFace5_ReleaseFontTable(fontface, table.context);

    return ret;
}

unsafe extern "C" fn opentype_get_cblc_formats(mut fontface: *mut IDWriteFontFace5) -> u32 {
    let format_mask: u32 = (DWRITE_GLYPH_IMAGE_FORMATS_PNG as u32) | (DWRITE_GLYPH_IMAGE_FORMATS_PREMULTIPLIED_B8G8R8A8 as u32);
    let mut sizes: *const cblc_bitmapsize_table = core::ptr::null();
    let mut cblc: dwrite_fonttable = dwrite_fonttable {
        data: core::ptr::null(),
        context: core::ptr::null_mut(),
        size: 0,
        exists: 0,
    };
    let mut num_sizes: u32 = 0;
    let mut i: u32 = 0;
    let mut ret: u32 = 0 as u32;
    let mut header: *const cblc_header = core::ptr::null();

    cblc.exists = TRUE as BOOL;
    if get_fontface_table(fontface, MS_CBLC_TAG, core::ptr::addr_of_mut!(cblc)).is_null() {
        return 0 as u32;
    }

    num_sizes = table_read_be_dword(core::ptr::addr_of_mut!(cblc), FIELD_OFFSET!(cblc_header, num_sizes) as u32) as u32;
    sizes = table_read_ensure(
        core::ptr::addr_of_mut!(cblc),
        core::mem::size_of::<cblc_header>() as u32,
        (num_sizes as usize).wrapping_mul(core::mem::size_of::<cblc_bitmapsize_table>()) as u32,
    ) as *const cblc_bitmapsize_table;

    if !sizes.is_null() {
        i = 0 as u32;
        while i < num_sizes {
            let bpp: u8 = (*sizes.offset(i as isize)).bit_depth;

            if (ret & format_mask) == format_mask {
                break;
            }

            if bpp as i32 == 1 as i32
                || bpp as i32 == 2 as i32
                || bpp as i32 == 4 as i32
                || bpp as i32 == 8 as i32
            {
                ret |= DWRITE_GLYPH_IMAGE_FORMATS_PNG as u32;
            } else if bpp as i32 == 32 as i32 {
                ret |= DWRITE_GLYPH_IMAGE_FORMATS_PREMULTIPLIED_B8G8R8A8 as u32;
            }
            i = i.wrapping_add(1);
        }
    }

    IDWriteFontFace5_ReleaseFontTable(fontface, cblc.context);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_glyph_image_formats(mut fontface: *mut IDWriteFontFace5) -> UINT32 {
    let mut ret: UINT32 = DWRITE_GLYPH_IMAGE_FORMATS_NONE as UINT32;

    if opentype_has_font_table(fontface, MS_GLYF_TAG) != 0 {
        ret |= DWRITE_GLYPH_IMAGE_FORMATS_TRUETYPE as UINT32;
    }

    if opentype_has_font_table(fontface, MS_CFF__TAG) != 0
        || opentype_has_font_table(fontface, MS_CFF2_TAG) != 0
    {
        ret |= DWRITE_GLYPH_IMAGE_FORMATS_CFF as UINT32;
    }

    if opentype_has_font_table(fontface, MS_COLR_TAG) != 0 {
        ret |= DWRITE_GLYPH_IMAGE_FORMATS_COLR as UINT32;
    }

    if opentype_has_font_table(fontface, MS_SVG__TAG) != 0 {
        ret |= DWRITE_GLYPH_IMAGE_FORMATS_SVG as UINT32;
    }

    if opentype_has_font_table(fontface, MS_SBIX_TAG) != 0 {
        ret |= opentype_get_sbix_formats(fontface);
    }

    if opentype_has_font_table(fontface, MS_CBLC_TAG) != 0 {
        ret |= opentype_get_cblc_formats(fontface);
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_analyze_container_type(data: *const core::ffi::c_void, data_size: UINT32) -> DWRITE_CONTAINER_TYPE {
    let mut signature: DWORD = 0;

    if (data_size as usize) < core::mem::size_of::<DWORD>() {
        return DWRITE_CONTAINER_TYPE_UNKNOWN;
    }

    /* Both WOFF and WOFF2 start with 4 bytes signature. */
    signature = *(data as *const DWORD);

    match signature {
        MS_WOFF_TAG => {
            return DWRITE_CONTAINER_TYPE_WOFF;
        }
        MS_WOF2_TAG => {
            return DWRITE_CONTAINER_TYPE_WOFF2;
        }
        _ => {
            return DWRITE_CONTAINER_TYPE_UNKNOWN;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_scriptshaping_cache_init(cache: *mut scriptshaping_cache) {
    (((*(*cache).font).grab_font_table).unwrap_unchecked())(
        (*cache).context,
        MS_GSUB_TAG,
        core::ptr::addr_of_mut!((*cache).gsub.table.data),
        core::ptr::addr_of_mut!((*cache).gsub.table.size),
        core::ptr::addr_of_mut!((*cache).gsub.table.context),
    );

    if !(*cache).gsub.table.data.is_null() {
        (*cache).gsub.script_list = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gsub.table),
            core::mem::offset_of!(gpos_gsub_header, script_list) as u32,
        ) as u32;
        (*cache).gsub.feature_list = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gsub.table),
            core::mem::offset_of!(gpos_gsub_header, feature_list) as u32,
        ) as u32;
        (*cache).gsub.lookup_list = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gsub.table),
            core::mem::offset_of!(gpos_gsub_header, lookup_list) as u32,
        ) as u32;
    }

    (((*(*cache).font).grab_font_table).unwrap_unchecked())(
        (*cache).context,
        MS_GPOS_TAG,
        core::ptr::addr_of_mut!((*cache).gpos.table.data),
        core::ptr::addr_of_mut!((*cache).gpos.table.size),
        core::ptr::addr_of_mut!((*cache).gpos.table.context),
    );

    if !(*cache).gpos.table.data.is_null() {
        (*cache).gpos.script_list = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gpos.table),
            core::mem::offset_of!(gpos_gsub_header, script_list) as u32,
        ) as u32;
        (*cache).gpos.feature_list = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gpos.table),
            core::mem::offset_of!(gpos_gsub_header, feature_list) as u32,
        ) as u32;
        (*cache).gpos.lookup_list = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gpos.table),
            core::mem::offset_of!(gpos_gsub_header, lookup_list) as u32,
        ) as u32;
    }

    (((*(*cache).font).grab_font_table).unwrap_unchecked())(
        (*cache).context,
        MS_GDEF_TAG,
        core::ptr::addr_of_mut!((*cache).gdef.table.data),
        core::ptr::addr_of_mut!((*cache).gdef.table.size),
        core::ptr::addr_of_mut!((*cache).gdef.table.context),
    );

    if !(*cache).gdef.table.data.is_null() {
        let version: u32 = table_read_be_dword(
            core::ptr::addr_of_mut!((*cache).gdef.table),
            0,
        ) as u32;

        (*cache).gdef.classdef = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gdef.table),
            core::mem::offset_of!(gdef_header, classdef) as u32,
        ) as u32;
        (*cache).gdef.markattachclassdef = table_read_be_word(
            core::ptr::addr_of_mut!((*cache).gdef.table),
            core::mem::offset_of!(gdef_header, markattach_classdef) as u32,
        ) as u32;
        if version >= 0x00010002 {
            (*cache).gdef.markglyphsetdef = table_read_be_word(
                core::ptr::addr_of_mut!((*cache).gdef.table),
                core::mem::offset_of!(gdef_header, markglyphsetdef) as u32,
            ) as u32;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_find_script(cache: *const scriptshaping_cache, kind: ::core::ffi::c_uint, script: DWORD, script_index: *mut ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let table: *const ot_gsubgpos_table = if kind == MS_GSUB_TAG {
        core::ptr::addr_of!((*cache).gsub)
    } else {
        core::ptr::addr_of!((*cache).gpos)
    };
    let mut script_count: UINT16;
    let mut i: ::core::ffi::c_uint;

    *script_index = !0;

    script_count = table_read_be_word(
        core::ptr::addr_of!((*table).table),
        (*table).script_list,
    ) as UINT16;
    if script_count == 0 {
        return 0;
    }

    i = 0;
    while i < script_count as ::core::ffi::c_uint {
        let tag: ::core::ffi::c_uint = table_read_dword(
            core::ptr::addr_of!((*table).table),
            ((*table).script_list as ::core::ffi::c_uint)
                .wrapping_add(core::mem::offset_of!(ot_script_list, scripts) as ::core::ffi::c_uint)
                .wrapping_add(i.wrapping_mul(core::mem::size_of::<ot_script_record>() as ::core::ffi::c_uint)),
        ) as ::core::ffi::c_uint;
        if !(tag == 0) {
            if tag as DWORD == script {
                *script_index = i;
                return script as ::core::ffi::c_uint;
            }
        }
        i = i.wrapping_add(1);
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_find_language(cache: *const scriptshaping_cache, kind: ::core::ffi::c_uint, language: DWORD, script_index: ::core::ffi::c_uint, language_index: *mut ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let table: *const ot_gsubgpos_table = if kind == (MS_GSUB_TAG as ::core::ffi::c_uint) {
        core::ptr::addr_of!((*cache).gsub)
    } else {
        core::ptr::addr_of!((*cache).gpos)
    };
    let mut table_offset: UINT16;
    let mut lang_count: UINT16;
    let mut i: ::core::ffi::c_uint;

    *language_index = !(0 as ::core::ffi::c_uint);

    table_offset = table_read_be_word(
        core::ptr::addr_of!((*table).table),
        ((*table).script_list as ::core::ffi::c_uint)
            .wrapping_add(FIELD_OFFSET!(ot_script_list, scripts) as ::core::ffi::c_uint)
            .wrapping_add(script_index.wrapping_mul(core::mem::size_of::<ot_script_record>() as ::core::ffi::c_uint))
            .wrapping_add(FIELD_OFFSET!(ot_script_record, script) as ::core::ffi::c_uint),
    ) as UINT16;
    if table_offset == 0 {
        return 0 as ::core::ffi::c_uint;
    }

    lang_count = table_read_be_word(
        core::ptr::addr_of!((*table).table),
        ((*table).script_list as ::core::ffi::c_uint)
            .wrapping_add(table_offset as ::core::ffi::c_uint)
            .wrapping_add(FIELD_OFFSET!(ot_script, langsys_count) as ::core::ffi::c_uint),
    ) as UINT16;

    i = 0 as ::core::ffi::c_uint;
    while i < lang_count as ::core::ffi::c_uint {
        let tag: ::core::ffi::c_uint = table_read_dword(
            core::ptr::addr_of!((*table).table),
            ((*table).script_list as ::core::ffi::c_uint)
                .wrapping_add(table_offset as ::core::ffi::c_uint)
                .wrapping_add(FIELD_OFFSET!(ot_script, langsys) as ::core::ffi::c_uint)
                .wrapping_add(i.wrapping_mul(core::mem::size_of::<ot_langsys_record>() as ::core::ffi::c_uint)),
        ) as ::core::ffi::c_uint;

        if tag == language {
            *language_index = i;
            return language as ::core::ffi::c_uint;
        }
        i = i.wrapping_add(1);
    }

    /* Try 'defaultLangSys' if it's set. */
    if table_read_be_word(
        core::ptr::addr_of!((*table).table),
        ((*table).script_list as ::core::ffi::c_uint)
            .wrapping_add(table_offset as ::core::ffi::c_uint),
    ) != 0
    {
        return !(0 as ::core::ffi::c_uint);
    }

    return 0 as ::core::ffi::c_uint;
}

unsafe extern "C" fn gdef_class_compare_format2(g: *const core::ffi::c_void, r: *const core::ffi::c_void) -> core::ffi::c_int {
    let range: *const ot_gdef_class_range = r as *const ot_gdef_class_range;
    let glyph: UINT16 = *(g as *const UINT16);

    if (glyph as core::ffi::c_int) < (GET_BE_WORD!((*range).start_glyph) as core::ffi::c_int) {
        return -1;
    } else if (glyph as core::ffi::c_int) > (GET_BE_WORD!((*range).end_glyph) as core::ffi::c_int) {
        return 1;
    } else {
        return 0;
    }
}

unsafe extern "C" fn opentype_layout_get_glyph_class(
    table: *const dwrite_fonttable,
    offset: ::core::ffi::c_uint,
    mut glyph: UINT16,
) -> ::core::ffi::c_uint {
    let mut format: WORD = table_read_be_word(table, offset);
    let mut count: WORD = 0;
    let mut glyph_class: ::core::ffi::c_uint = (GDEF_CLASS_UNCLASSIFIED as u32);
    if format == 1 {
        let mut format1: *const ot_gdef_classdef_format1 =
            ::core::ptr::null::<ot_gdef_classdef_format1>();
        count = table_read_be_word(
            table,
            offset + FIELD_OFFSET!(ot_gdef_classdef_format1, glyph_count) as ::core::ffi::c_uint,
        );
        format1 = table_read_ensure(
            table,
            offset,
            FIELD_OFFSET!(ot_gdef_classdef_format1, classes) as ::core::ffi::c_uint
                + count as ::core::ffi::c_uint * 2,
        ) as *const ot_gdef_classdef_format1;
        if !format1.is_null() {
            let mut start_glyph: WORD = GET_BE_WORD!((*format1).start_glyph) as WORD;
            if glyph as ::core::ffi::c_int >= start_glyph as ::core::ffi::c_int
                && (glyph as ::core::ffi::c_int - start_glyph as ::core::ffi::c_int)
                    < count as ::core::ffi::c_int
            {
                glyph_class = GET_BE_WORD!(
                    *(&raw const (*format1).classes as *const UINT16).offset(
                        (glyph as ::core::ffi::c_int - start_glyph as ::core::ffi::c_int)
                            as isize,
                    ),
                ) as ::core::ffi::c_uint;
                if glyph_class > (GDEF_CLASS_MAX) as u32 {
                    glyph_class = (GDEF_CLASS_UNCLASSIFIED as u32);
                }
            }
        }
    } else if format == 2 {
        let mut format2: *const ot_gdef_classdef_format2 =
            ::core::ptr::null::<ot_gdef_classdef_format2>();
        count = table_read_be_word(
            table,
            offset + FIELD_OFFSET!(ot_gdef_classdef_format2, range_count) as ::core::ffi::c_uint,
        );
        format2 = table_read_ensure(
            table,
            offset,
            FIELD_OFFSET!(ot_gdef_classdef_format2, ranges) as ::core::ffi::c_uint
                + count as ::core::ffi::c_uint
                    * ::core::mem::size_of::<ot_gdef_class_range>() as ::core::ffi::c_uint,
        ) as *const ot_gdef_classdef_format2;
        if !format2.is_null() {
            let mut range: *const ot_gdef_class_range = bsearch(
                &raw mut glyph as *const ::core::ffi::c_void,
                &raw const (*format2).ranges as *const ot_gdef_class_range
                    as *const ::core::ffi::c_void,
                count as size_t,
                ::core::mem::size_of::<ot_gdef_class_range>() as size_t,
                Some(
                    gdef_class_compare_format2
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            ) as *const ot_gdef_class_range;
            glyph_class = if !range.is_null()
                && glyph as ::core::ffi::c_int
                    <= GET_BE_WORD!((*range).end_glyph) as ::core::ffi::c_int
            {
                GET_BE_WORD!((*range).glyph_class) as ::core::ffi::c_uint
            } else {
                (GDEF_CLASS_UNCLASSIFIED as u32)
            };
            if glyph_class > (GDEF_CLASS_MAX) as u32 {
                glyph_class = (GDEF_CLASS_UNCLASSIFIED as u32);
            }
        }
    } else {
        WARN!("Unknown GDEF format %u.\n", format as core::ffi::c_uint);
    }
    return glyph_class;
}

unsafe extern "C" fn opentype_set_glyph_props(context: *mut scriptshaping_context, idx: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let cache: *mut scriptshaping_cache = (*context).cache;
    let mut glyph_class: ::core::ffi::c_uint = 0;
    let mut props: ::core::ffi::c_uint;

    if (*cache).gdef.classdef != 0 {
        glyph_class = opentype_layout_get_glyph_class(
            &raw mut (*cache).gdef.table,
            (*cache).gdef.classdef,
            *(*context).u.buffer.glyphs.offset(idx as isize),
        );
    }

    match (glyph_class) as i32 {
        GDEF_CLASS_BASE => {
            props = GLYPH_PROP_BASE as ::core::ffi::c_uint;
        }
        GDEF_CLASS_LIGATURE => {
            props = GLYPH_PROP_LIGATURE as ::core::ffi::c_uint;
        }
        GDEF_CLASS_MARK => {
            props = GLYPH_PROP_MARK as ::core::ffi::c_uint;
            if (*cache).gdef.markattachclassdef != 0 {
                glyph_class = opentype_layout_get_glyph_class(
                    &raw mut (*cache).gdef.table,
                    (*cache).gdef.markattachclassdef,
                    *(*context).u.buffer.glyphs.offset(idx as isize),
                );
                props |= glyph_class << 8;
            }
        }
        _ => {
            props = 0 as ::core::ffi::c_uint;
        }
    }

    (*(*context).glyph_infos.offset(idx as isize)).props = props;

    return props;
}

unsafe extern "C" fn opentype_set_subst_glyph_props(context: *mut scriptshaping_context, idx: u32) {
    let glyph_props: u32 = opentype_set_glyph_props(context, idx) & LOOKUP_FLAG_IGNORE_MASK;
    (*(*context).u.subst.glyph_props.add(idx as usize))
        .set_isDiacritic((glyph_props == GLYPH_PROP_MARK) as i32 as UINT16);
    (*(*context).u.subst.glyph_props.add(idx as usize))
        .set_isZeroWidthSpace((glyph_props == GLYPH_PROP_MARK) as i32 as UINT16);
}

unsafe extern "C" fn coverage_compare_format1(
    left: *const ::core::ffi::c_void,
    right: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let context: *const coverage_compare_format1_context =
        left as *const coverage_compare_format1_context;
    let glyph: UINT16 = GET_BE_WORD!(*(right as *const UINT16));
    let mut ret: ::core::ffi::c_int;

    ret = (*context).glyph as ::core::ffi::c_int - glyph as ::core::ffi::c_int;
    if ret == 0 {
        *(*context).coverage_index = (right as *const UINT16).offset_from((*context).table_base)
            as ::core::ffi::c_longlong as ::core::ffi::c_uint;
    }

    return ret;
}

unsafe extern "C" fn coverage_compare_format2(g: *const core::ffi::c_void, r: *const core::ffi::c_void) -> core::ffi::c_int {
    let range: *const ot_coverage_range = r as *const ot_coverage_range;
    let glyph: UINT16 = *(g as *const UINT16);

    if (glyph as core::ffi::c_int) < GET_BE_WORD!((*range).start_glyph) as core::ffi::c_int {
        return -1;
    } else if (glyph as core::ffi::c_int) > GET_BE_WORD!((*range).end_glyph) as core::ffi::c_int {
        return 1;
    } else {
        return 0;
    }
}

unsafe extern "C" fn opentype_layout_is_glyph_covered(table: *const dwrite_fonttable, coverage: ::core::ffi::c_uint, mut glyph: UINT16) -> ::core::ffi::c_uint {
    let mut format: WORD = table_read_be_word(table, coverage);
    let mut count: WORD;

    count = table_read_be_word(table, coverage.wrapping_add(2));

    if format == 1 {
        let format1: *const ot_coverage_format1 = table_read_ensure(table, coverage,
                FIELD_OFFSET!(ot_coverage_format1, glyphs[count as usize]) as ::core::ffi::c_uint) as *const ot_coverage_format1;
        let mut context: coverage_compare_format1_context = coverage_compare_format1_context {
            glyph: 0,
            table_base: ::core::ptr::null::<UINT16>(),
            coverage_index: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        };
        let mut coverage_index: ::core::ffi::c_uint = GLYPH_NOT_COVERED;

        if !format1.is_null() {
            context.glyph = glyph;
            context.table_base = ::core::ptr::addr_of!((*format1).glyphs) as *const UINT16;
            context.coverage_index = ::core::ptr::addr_of_mut!(coverage_index);

            bsearch(
                ::core::ptr::addr_of!(context) as *const ::core::ffi::c_void,
                ::core::ptr::addr_of!((*format1).glyphs) as *const ::core::ffi::c_void,
                count as usize,
                ::core::mem::size_of::<UINT16>(),
                Some(coverage_compare_format1 as unsafe extern "C" fn(*const ::core::ffi::c_void, *const ::core::ffi::c_void) -> ::core::ffi::c_int),
            );
        }

        return coverage_index;
    } else if format == 2 {
        let format2: *const ot_coverage_format2 = table_read_ensure(table, coverage,
                FIELD_OFFSET!(ot_coverage_format2, ranges[count as usize]) as ::core::ffi::c_uint) as *const ot_coverage_format2;
        if !format2.is_null() {
            let range: *const ot_coverage_range = bsearch(
                ::core::ptr::addr_of_mut!(glyph) as *const ::core::ffi::c_void,
                ::core::ptr::addr_of!((*format2).ranges) as *const ot_coverage_range as *const ::core::ffi::c_void,
                count as usize,
                ::core::mem::size_of::<ot_coverage_range>(),
                Some(coverage_compare_format2 as unsafe extern "C" fn(*const ::core::ffi::c_void, *const ::core::ffi::c_void) -> ::core::ffi::c_int),
            ) as *const ot_coverage_range;
            return if !range.is_null()
                && (glyph as ::core::ffi::c_int) <= GET_BE_WORD!((*range).end_glyph) as ::core::ffi::c_int
            {
                (GET_BE_WORD!((*range).startcoverage_index) as ::core::ffi::c_int
                    + glyph as ::core::ffi::c_int
                    - GET_BE_WORD!((*range).start_glyph) as ::core::ffi::c_int) as ::core::ffi::c_uint
            } else {
                GLYPH_NOT_COVERED
            };
        }
    } else {
        WARN!("Unknown coverage format %u.\n", format as core::ffi::c_uint);
    }

    return (-(1 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
}

unsafe extern "C" fn opentype_scale_gpos_be_value(value: WORD, emsize: f32, upem: UINT16) -> f32 {
    return GET_BE_WORD!(value) as i16 as f32 * emsize / upem as f32;
}

unsafe extern "C" fn opentype_layout_gpos_get_dev_value(context: *const scriptshaping_context, offset: u32) -> i32 {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut start_size: u32 = 0;
    let mut end_size: u32 = 0;
    let mut format: u32 = 0;
    let mut value_word: u32 = 0;
    let mut index: u32 = 0;
    let mut ppem: u32 = 0;
    let mut mask: u32 = 0;
    let mut value: i32 = 0;

    if offset == 0 {
        return 0;
    }

    start_size = table_read_be_word(table, offset) as u32;
    end_size = table_read_be_word(
        table,
        offset.wrapping_add(core::mem::offset_of!(ot_gpos_device_table, end_size) as u32),
    ) as u32;

    ppem = (*context).emsize as u32;
    if ppem < start_size || ppem > end_size {
        return 0;
    }

    format = table_read_be_word(
        table,
        offset.wrapping_add(core::mem::offset_of!(ot_gpos_device_table, format) as u32),
    ) as u32;

    if format < 1 || format > 3 {
        return 0;
    }

    index = ppem.wrapping_sub(start_size);

    value_word = table_read_be_word(
        table,
        offset.wrapping_add(
            (core::mem::offset_of!(ot_gpos_device_table, values) as u32)
                .wrapping_add((index >> (4 - format)).wrapping_mul(2)),
        ),
    ) as u32;

    mask = ((0xffff as i32)
        >> (16 as i32 - ((1 as i32) << format)))
        as u32;

    value = (((value_word
        >> ((index % (4 - format)).wrapping_mul(1 << format)))
        & mask) as i32);

    if (value as u32) >= (mask.wrapping_add(1) >> 1) {
        value = (value as u32).wrapping_sub(mask.wrapping_add(1)) as i32;
    }

    return value;
}

unsafe extern "C" fn opentype_layout_apply_gpos_value(
    mut context: *mut scriptshaping_context,
    mut table_offset: u32,
    mut value_format: WORD,
    mut values: *const WORD,
    mut glyph: u32,
) {
    let mut cache: *const scriptshaping_cache = (*context).cache;
    let mut offset: *mut DWRITE_GLYPH_OFFSET =
        (*context).offsets.offset(glyph as isize) as *mut DWRITE_GLYPH_OFFSET;
    let mut advance: *mut f32 = (*context).advances.offset(glyph as isize) as *mut f32;
    if value_format == 0 {
        return;
    }
    if ((value_format as i32) & (GPOS_VALUE_X_PLACEMENT as i32)) != 0 {
        (*offset).advanceOffset +=
            opentype_scale_gpos_be_value(*values, (*context).emsize, (*cache).upem);
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_Y_PLACEMENT as i32)) != 0 {
        (*offset).ascenderOffset +=
            opentype_scale_gpos_be_value(*values, (*context).emsize, (*cache).upem);
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_X_ADVANCE as i32)) != 0 {
        *advance += opentype_scale_gpos_be_value(*values, (*context).emsize, (*cache).upem);
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_Y_ADVANCE as i32)) != 0 {
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_X_PLACEMENT_DEVICE as i32)) != 0 {
        (*offset).advanceOffset += opentype_layout_gpos_get_dev_value(
            context,
            table_offset.wrapping_add(GET_BE_WORD!(*values) as u32),
        ) as f32;
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_Y_PLACEMENT_DEVICE as i32)) != 0 {
        (*offset).ascenderOffset += opentype_layout_gpos_get_dev_value(
            context,
            table_offset.wrapping_add(GET_BE_WORD!(*values) as u32),
        ) as f32;
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_X_ADVANCE_DEVICE as i32)) != 0 {
        *advance += opentype_layout_gpos_get_dev_value(
            context,
            table_offset.wrapping_add(GET_BE_WORD!(*values) as u32),
        ) as f32;
        values = values.offset(1);
    }
    if ((value_format as i32) & (GPOS_VALUE_Y_ADVANCE_DEVICE as i32)) != 0 {
        values = values.offset(1);
    }
}

unsafe extern "C" fn opentype_layout_is_subst_context(
    context: *const scriptshaping_context,
) -> core::ffi::c_uint {
    return ((*context).table == core::ptr::addr_of!((*(*context).cache).gsub) as *const ot_gsubgpos_table)
        as core::ffi::c_int as core::ffi::c_uint;
}

unsafe extern "C" fn opentype_layout_is_pos_context(context: *const scriptshaping_context) -> ::core::ffi::c_uint {
    return ((*context).table == core::ptr::addr_of_mut!((*(*context).cache).gpos) as *const ot_gsubgpos_table) as ::core::ffi::c_uint;
}

unsafe extern "C" fn opentype_layout_get_gsubgpos_subtable(
    context: *const scriptshaping_context,
    lookup: *const lookup,
    subtable: core::ffi::c_uint,
    lookup_type: *mut core::ffi::c_uint,
) -> core::ffi::c_uint {
    let mut subtable_offset: core::ffi::c_uint = table_read_be_word(
        core::ptr::addr_of!((*(*context).table).table),
        (*lookup).offset.wrapping_add(
            FIELD_OFFSET!(ot_lookup_table, subtable[subtable as usize]) as core::ffi::c_uint
        ),
    ) as core::ffi::c_uint;
    let mut format1: *const ot_gsubgpos_extension_format1 = core::ptr::null();

    subtable_offset = subtable_offset.wrapping_add((*lookup).offset);

    if (opentype_layout_is_subst_context(context) != 0
        && (*lookup).type_ as core::ffi::c_int != GSUB_LOOKUP_EXTENSION_SUBST as core::ffi::c_int)
        || (opentype_layout_is_pos_context(context) != 0
            && (*lookup).type_ as core::ffi::c_int != GPOS_LOOKUP_EXTENSION_POSITION as core::ffi::c_int)
    {
        *lookup_type = (*lookup).type_ as core::ffi::c_uint;
        return subtable_offset;
    }

    *lookup_type = 0 as core::ffi::c_uint;

    format1 = table_read_ensure(
        core::ptr::addr_of!((*(*context).table).table),
        subtable_offset,
        core::mem::size_of::<ot_gsubgpos_extension_format1>() as core::ffi::c_uint,
    ) as *const ot_gsubgpos_extension_format1;
    if format1.is_null() {
        return 0;
    }

    if GET_BE_WORD!((*format1).format) as core::ffi::c_int != 1 as core::ffi::c_int
    {
        WARN!(
            "Unexpected extension table format %#x.\n",
            (*format1).format as core::ffi::c_int
        );
        return 0;
    }

    *lookup_type = GET_BE_WORD!((*format1).lookup_type) as core::ffi::c_uint;
    return subtable_offset.wrapping_add(GET_BE_DWORD!((*format1).extension_offset) as core::ffi::c_uint);
}

unsafe extern "C" fn glyph_iterator_init(
    mut context: *mut scriptshaping_context,
    mut flags: ::core::ffi::c_uint,
    mut pos: ::core::ffi::c_uint,
    mut len: ::core::ffi::c_uint,
    mut iter: *mut glyph_iterator,
) {
    (*iter).context = context;
    (*iter).flags = flags;
    (*iter).pos = pos;
    (*iter).len = len;
    (*iter).mask = !(0 as ::core::ffi::c_uint);
    (*iter).match_func = None;
    (*iter).match_data = ::core::ptr::null::<match_data>();
    (*iter).glyph_data = ::core::ptr::null::<UINT16>();
    (*iter).ignore_zwnj =
        (opentype_layout_is_pos_context(context) != 0) as ::core::ffi::c_int as ::core::ffi::c_uint;
    (*iter).ignore_zwj = (*context).auto_zwj;
}

unsafe extern "C" fn opentype_match_glyph_func(glyph: UINT16, glyph_data: UINT16, data: *const match_data) -> BOOL {
    return (glyph as i32 == glyph_data as i32) as BOOL;
}

unsafe extern "C" fn opentype_match_class_func(glyph: UINT16, glyph_data: UINT16, data: *const match_data) -> BOOL {
    let mc: *const match_context = (*data).mc;
    let glyph_class: UINT16 = opentype_layout_get_glyph_class(
        core::ptr::addr_of!((*(*(*mc).context).table).table),
        (*data).subtable_offset,
        glyph,
    ) as UINT16;
    return (glyph_class as core::ffi::c_int == glyph_data as core::ffi::c_int) as BOOL;
}

unsafe extern "C" fn opentype_match_coverage_func(glyph: UINT16, glyph_data: UINT16, data: *const match_data) -> BOOL {
    let mc: *const match_context = (*data).mc;
    return (opentype_layout_is_glyph_covered(
        core::ptr::addr_of!((*(*(*mc).context).table).table),
        (*data).subtable_offset.wrapping_add(glyph_data as core::ffi::c_uint),
        glyph,
    ) != GLYPH_NOT_COVERED) as BOOL;
}

unsafe extern "C" fn opentype_layout_mark_set_covers(
    cache: *const scriptshaping_cache,
    set_index: ::core::ffi::c_uint,
    glyph: UINT16,
) -> BOOL {
    let mut format: ::core::ffi::c_uint;
    let mut offset: ::core::ffi::c_uint = (*cache).gdef.markglyphsetdef;
    let mut coverage_offset: ::core::ffi::c_uint;
    let mut count: ::core::ffi::c_uint;

    if offset == 0 {
        return (FALSE) as BOOL;
    }

    format = table_read_be_word(&raw const (*cache).gdef.table, offset) as ::core::ffi::c_uint;

    if format == 1 {
        count = table_read_be_word(
            &raw const (*cache).gdef.table,
            offset.wrapping_add(core::mem::offset_of!(ot_gdef_markglyphsets, count) as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
        if count == 0 || set_index >= count {
            return (FALSE) as BOOL;
        }

        coverage_offset = table_read_be_dword(
            &raw const (*cache).gdef.table,
            offset.wrapping_add(
                (FIELD_OFFSET!(ot_gdef_markglyphsets, offsets[set_index as usize]) as usize) as ::core::ffi::c_uint,
            ),
        ) as ::core::ffi::c_uint;
        return (opentype_layout_is_glyph_covered(
            &raw const (*cache).gdef.table,
            offset.wrapping_add(coverage_offset),
            glyph,
        ) != GLYPH_NOT_COVERED) as BOOL;
    } else {
        WARN!("Unexpected MarkGlyphSets format %#x.\n", format);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn lookup_is_glyph_match(
    context: *const scriptshaping_context,
    idx: ::core::ffi::c_uint,
    match_props: ::core::ffi::c_uint,
) -> BOOL {
    let glyph_props: ::core::ffi::c_uint = (*(*context).glyph_infos.offset(idx as isize)).props;
    let glyph: UINT16 = *(*context).u.buffer.glyphs.offset(idx as isize);

    if glyph_props & match_props & LOOKUP_FLAG_IGNORE_MASK as ::core::ffi::c_uint != 0 {
        return (FALSE) as BOOL;
    }

    if glyph_props & GLYPH_PROP_MARK as ::core::ffi::c_uint == 0 {
        return (TRUE) as BOOL;
    }

    if match_props & LOOKUP_FLAG_USE_MARK_FILTERING_SET as ::core::ffi::c_uint != 0 {
        return opentype_layout_mark_set_covers(
            (*context).cache,
            match_props >> 16,
            glyph,
        );
    }

    if match_props & LOOKUP_FLAG_MARK_ATTACHMENT_TYPE as ::core::ffi::c_uint != 0 {
        return ((match_props & LOOKUP_FLAG_MARK_ATTACHMENT_TYPE as ::core::ffi::c_uint)
            == (glyph_props & LOOKUP_FLAG_MARK_ATTACHMENT_TYPE as ::core::ffi::c_uint))
            as ::core::ffi::c_int;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn glyph_iterator_may_skip(iter: *const glyph_iterator) -> iterator_match {
    let glyph_props: ::core::ffi::c_uint =
        (*(*(*iter).context).glyph_infos.offset((*iter).pos as isize)).props
            & (GLYPH_PROP_IGNORABLE as ::core::ffi::c_int | GLYPH_PROP_HIDDEN as ::core::ffi::c_int)
                as ::core::ffi::c_uint;
    if lookup_is_glyph_match((*iter).context, (*iter).pos, (*iter).flags) == 0 {
        return (ITER_YES) as iterator_match;
    }
    if glyph_props == GLYPH_PROP_IGNORABLE as ::core::ffi::c_uint
        && (*(*(*iter).context)
            .u
            .buffer
            .glyph_props
            .offset((*iter).pos as isize))
        .components()
            == 0
        && ((*iter).ignore_zwnj != 0
            || (*(*(*iter).context).glyph_infos.offset((*iter).pos as isize)).props
                & GLYPH_PROP_ZWNJ as ::core::ffi::c_uint
                == 0)
        && ((*iter).ignore_zwj != 0
            || (*(*(*iter).context).glyph_infos.offset((*iter).pos as isize)).props
                & GLYPH_PROP_ZWJ as ::core::ffi::c_uint
                == 0)
    {
        return (ITER_MAYBE) as iterator_match;
    }
    return (ITER_NO) as iterator_match;
}

unsafe extern "C" fn glyph_iterator_may_match(iter: *const glyph_iterator) -> iterator_match {
    if ((*iter).mask & (*(*(*iter).context).glyph_infos.offset((*iter).pos as isize)).mask) == 0 {
        return (ITER_NO) as iterator_match;
    }

    /* Glyph data is used for input, backtrack, and lookahead arrays, swap it here instead of doing that
       in all matching functions. */
    if (*iter).match_func.is_some() {
        return ((((*iter).match_func.unwrap_unchecked())(
            *(*(*iter).context).u.buffer.glyphs.offset((*iter).pos as isize),
            GET_BE_WORD!(*(*iter).glyph_data) as UINT16,
            (*iter).match_data,
        ) != 0) as core::ffi::c_int) as iterator_match;
    }

    return (ITER_MAYBE) as iterator_match;
}

unsafe extern "C" fn glyph_iterator_next(iter: *mut glyph_iterator) -> BOOL {
    let mut skip: iterator_match = (ITER_NO) as iterator_match;
    let mut match_0: iterator_match = (ITER_NO) as iterator_match;
    while (*iter).pos.wrapping_add((*iter).len) < (*(*iter).context).glyph_count {
        (*iter).pos = (*iter).pos.wrapping_add(1);

        skip = glyph_iterator_may_skip(iter);
        if skip == (ITER_YES as iterator_match) {
            continue;
        }

        match_0 = glyph_iterator_may_match(iter);
        if match_0 == (ITER_YES as iterator_match)
            || (match_0 == (ITER_MAYBE as iterator_match) && skip == (ITER_NO as iterator_match))
        {
            (*iter).len = (*iter).len.wrapping_sub(1);
            if !(*iter).glyph_data.is_null() {
                (*iter).glyph_data = (*iter).glyph_data.offset(1);
            }
            return (TRUE) as BOOL;
        }

        if skip == (ITER_NO as iterator_match) {
            return (FALSE) as BOOL;
        }
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn glyph_iterator_prev(mut iter: *mut glyph_iterator) -> BOOL {
    let mut skip: iterator_match = (ITER_NO) as iterator_match;
    let mut match_0: iterator_match = (ITER_NO) as iterator_match;
    while (*iter).pos > (*iter).len.wrapping_sub(1 as ::core::ffi::c_uint) {
        (*iter).pos = (*iter).pos.wrapping_sub(1);
        skip = glyph_iterator_may_skip(iter);
        if skip as ::core::ffi::c_uint == ITER_YES as ::core::ffi::c_uint {
            continue;
        }
        match_0 = glyph_iterator_may_match(iter);
        if match_0 as ::core::ffi::c_uint == ITER_YES as ::core::ffi::c_uint
            || match_0 as ::core::ffi::c_uint == ITER_MAYBE as ::core::ffi::c_uint
                && skip as ::core::ffi::c_uint == ITER_NO as ::core::ffi::c_uint
        {
            (*iter).len = (*iter).len.wrapping_sub(1);
            if !(*iter).glyph_data.is_null() {
                (*iter).glyph_data = (*iter).glyph_data.offset(1);
            }
            return (TRUE) as BOOL;
        }
        if skip as ::core::ffi::c_uint == ITER_NO as ::core::ffi::c_uint {
            return (FALSE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gpos_single_adjustment(
    context: *mut scriptshaping_context,
    lookup: *const lookup,
    subtable_offset: u32,
) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: UINT16 = 0;
    let mut value_format: UINT16 = 0;
    let mut value_len: UINT16 = 0;
    let mut coverage: UINT16 = 0;
    let mut glyph: UINT16 = 0;
    let mut coverage_index: u32 = 0;

    format = table_read_be_word(table, subtable_offset);

    coverage = table_read_be_word(
        table,
        subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_singlepos_format1, coverage) as u32),
    );
    value_format = table_read_be_word(
        table,
        subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_singlepos_format1, value_format) as u32),
    );
    value_len = __popcnt(value_format as u32) as UINT16;

    glyph = *(*context).u.pos.glyphs.offset((*context).cur as isize);

    if format == 1 {
        let format1: *const ot_gpos_singlepos_format1 = table_read_ensure(
            table,
            subtable_offset,
            (core::mem::offset_of!(ot_gpos_singlepos_format1, value) as u32)
                .wrapping_add((value_len as u32).wrapping_mul(core::mem::size_of::<WORD>() as u32)),
        ) as *const ot_gpos_singlepos_format1;

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        opentype_layout_apply_gpos_value(
            context,
            subtable_offset,
            value_format,
            core::ptr::addr_of!((*format1).value) as *const WORD,
            (*context).cur,
        );
    } else if format == 2 {
        let value_count: WORD = table_read_be_word(
            table,
            subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_singlepos_format2, value_count) as u32),
        );
        let format2: *const ot_gpos_singlepos_format2 = table_read_ensure(
            table,
            subtable_offset,
            (core::mem::offset_of!(ot_gpos_singlepos_format2, values) as usize
                + (value_count as usize) * (value_len as usize) * (core::mem::size_of::<WORD>() as usize))
                as u32,
        ) as *const ot_gpos_singlepos_format2;

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED || coverage_index >= value_count as u32 {
            return (FALSE) as BOOL;
        }

        opentype_layout_apply_gpos_value(
            context,
            subtable_offset,
            value_format,
            (core::ptr::addr_of!((*format2).values) as *const WORD)
                .add(coverage_index.wrapping_mul(value_len as u32) as usize),
            (*context).cur,
        );
    } else {
        WARN!("Unknown single adjustment format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    (*context).cur = (*context).cur.wrapping_add(1);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn gpos_pair_adjustment_compare_format1(g: *const core::ffi::c_void, r: *const core::ffi::c_void) -> core::ffi::c_int {
    let pairvalue: *const ot_gpos_pairvalue = r as *const ot_gpos_pairvalue;
    let mut second_glyph: UINT16 = RtlUshortByteSwap((*pairvalue).second_glyph as USHORT) as UINT16;
    return *(g as *mut UINT16) as core::ffi::c_int - second_glyph as core::ffi::c_int;
}

unsafe extern "C" fn opentype_layout_apply_gpos_pair_adjustment(
    context: *mut scriptshaping_context,
    lookup: *const lookup,
    subtable_offset: u32,
) -> BOOL {
    let table: *const dwrite_fonttable = &raw const (*(*context).table).table;
    let mut first_glyph: u32 = 0;
    let mut second_glyph: u32 = 0;
    let mut iter_pair: glyph_iterator = core::mem::zeroed::<glyph_iterator>();

    let mut format: WORD = 0;
    let mut coverage: WORD = 0;
    let mut value_format1: WORD = 0;
    let mut value_format2: WORD = 0;
    let mut value_len1: WORD = 0;
    let mut value_len2: WORD = 0;
    let mut coverage_index: u32 = 0;

    glyph_iterator_init(
        context,
        (*lookup).flags,
        (*context).cur,
        1,
        &raw mut iter_pair,
    );
    if glyph_iterator_next(&raw mut iter_pair) == 0 {
        return (FALSE) as BOOL;
    }

    if (*context).is_rtl != 0 {
        first_glyph = iter_pair.pos;
        second_glyph = (*context).cur;
    } else {
        first_glyph = (*context).cur;
        second_glyph = iter_pair.pos;
    }

    format = table_read_be_word(table, subtable_offset);

    coverage = table_read_be_word(
        table,
        subtable_offset.wrapping_add(
            core::mem::offset_of!(ot_gpos_pairpos_format1, coverage) as u32,
        ),
    );
    if coverage == 0 {
        return (FALSE) as BOOL;
    }

    coverage_index = opentype_layout_is_glyph_covered(
        table,
        subtable_offset.wrapping_add(coverage as u32),
        *(&raw const (*context).u.pos.glyphs as *const WORD).add(first_glyph as usize),
    );
    if coverage_index == GLYPH_NOT_COVERED {
        return (FALSE) as BOOL;
    }

    if format == 1 {
        let mut format1: *const ot_gpos_pairpos_format1 =
            core::ptr::null::<ot_gpos_pairpos_format1>();
        let mut pairset_count: WORD = table_read_be_word(
            table,
            subtable_offset.wrapping_add(
                core::mem::offset_of!(ot_gpos_pairpos_format1, pairset_count) as u32,
            ),
        );
        let mut pairvalue_len: u32 = 0;
        let mut pairset_offset: u32 = 0;
        let mut pairset: *const ot_gpos_pairset = core::ptr::null::<ot_gpos_pairset>();
        let mut pairvalue: *const WORD = core::ptr::null::<WORD>();
        let mut pairvalue_count: WORD = 0;

        if pairset_count == 0 || coverage_index >= pairset_count as u32 {
            return (FALSE) as BOOL;
        }

        format1 = table_read_ensure(
            table,
            subtable_offset,
            (core::mem::offset_of!(ot_gpos_pairpos_format1, pairsets) as u32).wrapping_add(
                (pairset_count as u32).wrapping_mul(core::mem::size_of::<WORD>() as u32),
            ),
        ) as *const ot_gpos_pairpos_format1;
        if format1.is_null() {
            return (FALSE) as BOOL;
        }

        /* Ordered paired values. */
        pairvalue_count = table_read_be_word(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!(
                *(&raw const (*format1).pairsets as *const WORD).add(coverage_index as usize),
            ) as u32),
        );
        if pairvalue_count == 0 {
            return (FALSE) as BOOL;
        }

        /* Structure length is variable, but does not change across the subtable. */
        value_format1 = GET_BE_WORD!((*format1).value_format1) & 0xff;
        value_format2 = GET_BE_WORD!((*format1).value_format2) & 0xff;

        value_len1 = __popcnt(value_format1 as u32) as WORD;
        value_len2 = __popcnt(value_format2 as u32) as WORD;
        pairvalue_len = (core::mem::offset_of!(ot_gpos_pairvalue, data) as u32)
            .wrapping_add((value_len1 as u32).wrapping_mul(core::mem::size_of::<WORD>() as u32))
            .wrapping_add((value_len2 as u32).wrapping_mul(core::mem::size_of::<WORD>() as u32));

        pairset_offset = subtable_offset.wrapping_add(GET_BE_WORD!(
            *(&raw const (*format1).pairsets as *const WORD).add(coverage_index as usize),
        ) as u32);
        pairset = table_read_ensure(
            table,
            pairset_offset,
            pairvalue_len.wrapping_mul(pairvalue_count as u32),
        ) as *const ot_gpos_pairset;
        if pairset.is_null() {
            return (FALSE) as BOOL;
        }

        pairvalue = bsearch(
            (&raw mut (*context).u.pos.glyphs)
                .cast::<WORD>()
                .add(second_glyph as usize) as *const core::ffi::c_void,
            &raw const (*pairset).pairvalues as *const core::ffi::c_void,
            pairvalue_count as usize,
            pairvalue_len as usize,
            Some(
                gpos_pair_adjustment_compare_format1
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *const core::ffi::c_void,
                    ) -> i32,
            ),
        ) as *const WORD;
        if pairvalue.is_null() {
            return (FALSE) as BOOL;
        }

        pairvalue = pairvalue.offset(1 as isize); /* Skip SecondGlyph. */
        opentype_layout_apply_gpos_value(context, pairset_offset, value_format1, pairvalue, first_glyph);
        opentype_layout_apply_gpos_value(
            context,
            pairset_offset,
            value_format2,
            pairvalue.offset(value_len1 as isize),
            second_glyph,
        );

        (*context).cur = iter_pair.pos;
        if value_len2 != 0 {
            (*context).cur = (*context).cur.wrapping_add(1);
        }
    } else if format == 2 {
        let mut format2: *const ot_gpos_pairpos_format2 =
            core::ptr::null::<ot_gpos_pairpos_format2>();
        let mut class1_count: WORD = 0;
        let mut class2_count: WORD = 0;
        let mut class1: u32 = 0;
        let mut class2: u32 = 0;
        let mut values: *const WCHAR = core::ptr::null::<WCHAR>();

        value_format1 = table_read_be_word(
            table,
            subtable_offset.wrapping_add(
                core::mem::offset_of!(ot_gpos_pairpos_format2, value_format1) as u32,
            ),
        ) & 0xff;
        value_format2 = table_read_be_word(
            table,
            subtable_offset.wrapping_add(
                core::mem::offset_of!(ot_gpos_pairpos_format2, value_format2) as u32,
            ),
        ) & 0xff;

        class1_count = table_read_be_word(
            table,
            subtable_offset
                .wrapping_add(core::mem::offset_of!(ot_gpos_pairpos_format2, class1_count) as u32),
        );
        class2_count = table_read_be_word(
            table,
            subtable_offset
                .wrapping_add(core::mem::offset_of!(ot_gpos_pairpos_format2, class2_count) as u32),
        );

        value_len1 = __popcnt(value_format1 as u32) as WORD;
        value_len2 = __popcnt(value_format2 as u32) as WORD;

        format2 = table_read_ensure(
            table,
            subtable_offset,
            (core::mem::offset_of!(ot_gpos_pairpos_format2, values) as u32).wrapping_add(
                (class1_count as u32)
                    .wrapping_mul(class2_count as u32)
                    .wrapping_mul(value_len1 as u32 + value_len2 as u32)
                    .wrapping_mul(core::mem::size_of::<WORD>() as u32),
            ),
        ) as *const ot_gpos_pairpos_format2;
        if format2.is_null() {
            return (FALSE) as BOOL;
        }

        class1 = opentype_layout_get_glyph_class(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format2).class_def1) as u32),
            *(&raw const (*context).u.pos.glyphs as *const WORD).add(first_glyph as usize),
        );
        class2 = opentype_layout_get_glyph_class(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format2).class_def2) as u32),
            *(&raw const (*context).u.pos.glyphs as *const WORD).add(second_glyph as usize),
        );

        if !(class1 < class1_count as u32 && class2 < class2_count as u32) {
            return (FALSE) as BOOL;
        }

        values = (&raw const (*format2).values as *const WORD).add(
            (class1
                .wrapping_mul(class2_count as u32)
                .wrapping_add(class2)
                .wrapping_mul(value_len1 as u32 + value_len2 as u32)) as usize,
        ) as *const WCHAR;
        opentype_layout_apply_gpos_value(
            context,
            subtable_offset,
            value_format1,
            values as *const WORD,
            first_glyph,
        );
        opentype_layout_apply_gpos_value(
            context,
            subtable_offset,
            value_format2,
            (values as *const WORD).offset(value_len1 as isize),
            second_glyph,
        );

        (*context).cur = iter_pair.pos;
        if value_len2 != 0 {
            (*context).cur = (*context).cur.wrapping_add(1);
        }
    } else {
        WARN!("Unknown pair adjustment format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_gpos_get_anchor(
    context: *const scriptshaping_context,
    anchor_offset: ::core::ffi::c_uint,
    glyph_index: ::core::ffi::c_uint,
    x: *mut ::core::ffi::c_float,
    y: *mut ::core::ffi::c_float,
) {
    let cache: *const scriptshaping_cache = (*context).cache;
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);

    let format: WORD = table_read_be_word(table, anchor_offset);

    *y = 0.0f32;
    *x = *y;

    if format == 1 {
        let format1: *const ot_gpos_anchor_format1 = table_read_ensure(
            table,
            anchor_offset,
            core::mem::size_of::<ot_gpos_anchor_format1>() as ::core::ffi::c_uint,
        ) as *const ot_gpos_anchor_format1;

        if !format1.is_null() {
            *x = opentype_scale_gpos_be_value(
                (*format1).x_coord as WORD,
                (*context).emsize,
                (*cache).upem,
            );
            *y = opentype_scale_gpos_be_value(
                (*format1).y_coord as WORD,
                (*context).emsize,
                (*cache).upem,
            );
        }
    } else if format == 2 {
        let format2: *const ot_gpos_anchor_format2 = table_read_ensure(
            table,
            anchor_offset,
            core::mem::size_of::<ot_gpos_anchor_format2>() as ::core::ffi::c_uint,
        ) as *const ot_gpos_anchor_format2;

        if !format2.is_null() {
            if (*context).measuring_mode as ::core::ffi::c_uint
                != DWRITE_MEASURING_MODE_NATURAL as ::core::ffi::c_uint
            {
                FIXME!(
                    "Use outline anchor point for glyph %u.\n",
                    *(*context).u.pos.glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint
                );
            }

            *x = opentype_scale_gpos_be_value(
                (*format2).x_coord as WORD,
                (*context).emsize,
                (*cache).upem,
            );
            *y = opentype_scale_gpos_be_value(
                (*format2).y_coord as WORD,
                (*context).emsize,
                (*cache).upem,
            );
        }
    } else if format == 3 {
        let format3: *const ot_gpos_anchor_format3 = table_read_ensure(
            table,
            anchor_offset,
            core::mem::size_of::<ot_gpos_anchor_format3>() as ::core::ffi::c_uint,
        ) as *const ot_gpos_anchor_format3;

        if !format3.is_null() {
            *x = opentype_scale_gpos_be_value(
                (*format3).x_coord as WORD,
                (*context).emsize,
                (*cache).upem,
            );
            *y = opentype_scale_gpos_be_value(
                (*format3).y_coord as WORD,
                (*context).emsize,
                (*cache).upem,
            );

            if (*context).measuring_mode as ::core::ffi::c_uint
                != DWRITE_MEASURING_MODE_NATURAL as ::core::ffi::c_uint
            {
                if (*format3).x_dev_offset != 0 {
                    *x += opentype_layout_gpos_get_dev_value(
                        context,
                        anchor_offset.wrapping_add(GET_BE_WORD!((*format3).x_dev_offset) as ::core::ffi::c_uint),
                    ) as ::core::ffi::c_float;
                }
                if (*format3).y_dev_offset != 0 {
                    *y += opentype_layout_gpos_get_dev_value(
                        context,
                        anchor_offset.wrapping_add(GET_BE_WORD!((*format3).y_dev_offset) as ::core::ffi::c_uint),
                    ) as ::core::ffi::c_float;
                }
            }
        }
    } else {
        WARN!("Unknown anchor format %u.\n", format as ::core::ffi::c_uint);
    }
}

unsafe extern "C" fn opentype_set_glyph_attach_type(
    context: *mut scriptshaping_context,
    idx: ::core::ffi::c_uint,
    attach_type: attach_type,
) {
    (*(*context).glyph_infos.offset(idx as isize)).props &=
        !(GLYPH_PROP_ATTACH_TYPE_MASK as ::core::ffi::c_uint);
    (*(*context).glyph_infos.offset(idx as isize)).props |=
        (attach_type as ::core::ffi::c_uint) << 16;
}

unsafe extern "C" fn opentype_get_glyph_attach_type(context: *const scriptshaping_context, idx: ::core::ffi::c_uint) -> attach_type {
    return (((*(*context).glyph_infos.offset(idx as isize)).props >> 16) & 0xff) as attach_type;
}

unsafe extern "C" fn opentype_reverse_cursive_offset(
    context: *mut scriptshaping_context,
    i: ::core::ffi::c_uint,
    new_parent: ::core::ffi::c_uint,
) {
    let type_0: attach_type = opentype_get_glyph_attach_type(context, i);
    let chain: ::core::ffi::c_int = (*(*context).glyph_infos.offset(i as isize)).attach_chain;
    let mut j: ::core::ffi::c_uint = 0;
    if chain == 0 || type_0 as ::core::ffi::c_uint != GLYPH_ATTACH_CURSIVE as ::core::ffi::c_uint {
        return;
    }
    (*(*context).glyph_infos.offset(i as isize)).attach_chain = 0 as ::core::ffi::c_int;
    j = (i as ::core::ffi::c_int + chain) as ::core::ffi::c_uint;
    if j == new_parent {
        return;
    }
    opentype_reverse_cursive_offset(context, j, new_parent);
    /* FIXME: handle vertical flow direction */
    (*(*context).offsets.offset(j as isize)).ascenderOffset =
        -(*(*context).offsets.offset(i as isize)).ascenderOffset;
    (*(*context).glyph_infos.offset(j as isize)).attach_chain = -chain;
    opentype_set_glyph_attach_type(context, j, type_0);
}

unsafe extern "C" fn opentype_layout_apply_gpos_cursive_attachment(context: *mut scriptshaping_context, lookup: *const lookup, subtable_offset: u32) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: UINT16 = 0;
    let mut glyph: UINT16 = 0;

    format = table_read_be_word(table, subtable_offset);
    glyph = *(*context).u.pos.glyphs.offset((*context).cur as isize);

    if format as u32 == 1 {
        let coverage_offset: WORD = table_read_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_cursive_format1, coverage) as u32));
        let mut glyph_index: u32;
        let mut entry_count: u32;
        let mut entry_anchor: u32;
        let mut exit_anchor: u32;
        let mut child: u32;
        let mut parent: u32;
        let mut entry_x: f32 = 0.0;
        let mut entry_y: f32 = 0.0;
        let mut exit_x: f32 = 0.0;
        let mut exit_y: f32 = 0.0;
        let mut delta: f32;
        let mut prev_iter: glyph_iterator = core::mem::zeroed();
        let mut y_offset: f32;

        if coverage_offset == 0 {
            return (FALSE) as BOOL;
        }

        entry_count = table_read_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_cursive_format1, count) as u32)) as u32;

        glyph_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage_offset as u32), glyph);
        if glyph_index == GLYPH_NOT_COVERED || glyph_index >= entry_count {
            return (FALSE) as BOOL;
        }

        entry_anchor = table_read_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_cursive_format1, anchors) as u32).wrapping_add(glyph_index.wrapping_mul(2).wrapping_mul(2))) as u32;
        if entry_anchor == 0 {
            return (FALSE) as BOOL;
        }

        glyph_iterator_init(context, (*lookup).flags, (*context).cur, 1, core::ptr::addr_of_mut!(prev_iter));
        if glyph_iterator_prev(core::ptr::addr_of_mut!(prev_iter)) == 0 {
            return (FALSE) as BOOL;
        }

        glyph_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage_offset as u32), *(*context).u.pos.glyphs.offset(prev_iter.pos as isize));
        if glyph_index == GLYPH_NOT_COVERED || glyph_index >= entry_count {
            return (FALSE) as BOOL;
        }

        exit_anchor = table_read_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gpos_cursive_format1, anchors) as u32).wrapping_add(glyph_index.wrapping_mul(2).wrapping_add(1).wrapping_mul(2))) as u32;
        if exit_anchor == 0 {
            return (FALSE) as BOOL;
        }

        opentype_layout_gpos_get_anchor(context, subtable_offset.wrapping_add(exit_anchor), prev_iter.pos, core::ptr::addr_of_mut!(exit_x), core::ptr::addr_of_mut!(exit_y));
        opentype_layout_gpos_get_anchor(context, subtable_offset.wrapping_add(entry_anchor), (*context).cur, core::ptr::addr_of_mut!(entry_x), core::ptr::addr_of_mut!(entry_y));

        if (*context).is_rtl != 0 {
            delta = exit_x + (*(*context).offsets.offset(prev_iter.pos as isize)).advanceOffset;
            *(*context).advances.offset(prev_iter.pos as isize) -= delta;
            *(*context).advances.offset((*context).cur as isize) = entry_x + (*(*context).offsets.offset((*context).cur as isize)).advanceOffset;
            (*(*context).offsets.offset(prev_iter.pos as isize)).advanceOffset -= delta;
        } else {
            delta = entry_x + (*(*context).offsets.offset((*context).cur as isize)).advanceOffset;
            *(*context).advances.offset(prev_iter.pos as isize) = exit_x + (*(*context).offsets.offset(prev_iter.pos as isize)).advanceOffset;
            *(*context).advances.offset((*context).cur as isize) -= delta;
            (*(*context).offsets.offset((*context).cur as isize)).advanceOffset -= delta;
        }

        if (*lookup).flags & LOOKUP_FLAG_RTL != 0 {
            y_offset = entry_y - exit_y;
            child = prev_iter.pos;
            parent = (*context).cur;
        } else {
            y_offset = exit_y - entry_y;
            child = (*context).cur;
            parent = prev_iter.pos;
        }

        opentype_reverse_cursive_offset(context, child, parent);

        (*(*context).offsets.offset(child as isize)).ascenderOffset = y_offset;

        opentype_set_glyph_attach_type(context, child, (GLYPH_ATTACH_CURSIVE) as attach_type);
        (*(*context).glyph_infos.offset(child as isize)).attach_chain = parent as i32 - child as i32;
        (*context).set_has_gpos_attachment((1) as _);

        if (*(*context).glyph_infos.offset(parent as isize)).attach_chain == -(*(*context).glyph_infos.offset(child as isize)).attach_chain {
            (*(*context).glyph_infos.offset(parent as isize)).attach_chain = 0;
        }

        (*context).cur = (*context).cur.wrapping_add(1);
    } else {
        WARN!("Unknown cursive attachment format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_mark_array(context: *mut scriptshaping_context, subtable_offset: c_uint, mark_array: c_uint, mark_index: c_uint, glyph_index: c_uint, anchors_matrix: c_uint, class_count: c_uint, glyph_pos: c_uint) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut mark_class: c_uint = 0;
    let mut mark_count: c_uint = 0;
    let mut glyph_count: c_uint = 0;
    let mut record: *const ot_gpos_mark_record = core::ptr::null();
    let mut mark_x: FLOAT = 0.0;
    let mut mark_y: FLOAT = 0.0;
    let mut base_x: FLOAT = 0.0;
    let mut base_y: FLOAT = 0.0;
    let mut anchors: *const UINT16 = core::ptr::null();

    mark_count = table_read_be_word(table, subtable_offset.wrapping_add(mark_array)) as c_uint;
    if mark_index >= mark_count { return (FALSE) as BOOL; }

    record = table_read_ensure(table, subtable_offset.wrapping_add(mark_array).wrapping_add(FIELD_OFFSET!(ot_gpos_mark_array, records[mark_index as usize]) as c_uint), core::mem::size_of::<ot_gpos_mark_record>() as c_uint) as *const ot_gpos_mark_record;
    if record.is_null() {
        return (FALSE) as BOOL;
    }

    mark_class = GET_BE_WORD!((*record).mark_class) as c_uint;
    if mark_class >= class_count { return (FALSE) as BOOL; }

    glyph_count = table_read_be_word(table, subtable_offset.wrapping_add(anchors_matrix)) as c_uint;
    if glyph_index >= glyph_count { return (FALSE) as BOOL; }

    /* Anchors data is stored as two dimensional array [glyph_count][class_count], starting with row count field. */
    anchors = table_read_ensure(table, subtable_offset.wrapping_add(anchors_matrix).wrapping_add(2), (glyph_count.wrapping_mul(class_count) as usize).wrapping_mul(core::mem::size_of::<UINT16>()) as c_uint) as *const UINT16;
    if anchors.is_null() { return (FALSE) as BOOL; }

    opentype_layout_gpos_get_anchor(context, subtable_offset.wrapping_add(mark_array).wrapping_add(GET_BE_WORD!((*record).mark_anchor) as c_uint), (*context).cur, core::ptr::addr_of_mut!(mark_x), core::ptr::addr_of_mut!(mark_y));
    opentype_layout_gpos_get_anchor(context, subtable_offset.wrapping_add(anchors_matrix).wrapping_add(GET_BE_WORD!(*anchors.offset(glyph_index.wrapping_mul(class_count).wrapping_add(mark_class) as isize)) as c_uint), glyph_pos, core::ptr::addr_of_mut!(base_x), core::ptr::addr_of_mut!(base_y));

    if (*context).is_rtl != 0 {
        (*(*context).offsets.offset((*context).cur as isize)).advanceOffset = (mark_x - base_x) as FLOAT;
    } else {
        (*(*context).offsets.offset((*context).cur as isize)).advanceOffset = (base_x - mark_x) as FLOAT;
    }
    (*(*context).offsets.offset((*context).cur as isize)).ascenderOffset = (base_y - mark_y) as FLOAT;
    opentype_set_glyph_attach_type(context, (*context).cur, (GLYPH_ATTACH_MARK) as attach_type);
    (*(*context).glyph_infos.offset((*context).cur as isize)).attach_chain = glyph_pos as c_int - (*context).cur as c_int;
    (*context).set_has_gpos_attachment((1) as _);

    (*context).cur = (*context).cur.wrapping_add(1);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gpos_mark_to_base_attachment(
    mut context: *mut scriptshaping_context,
    mut lookup: *const lookup,
    mut subtable_offset: ::core::ffi::c_uint,
) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: WORD;

    format = table_read_be_word(table, subtable_offset);

    if format == 1 {
        let mut format1: *const ot_gpos_mark_to_base_format1;
        let mut base_index: ::core::ffi::c_uint;
        let mut mark_index: ::core::ffi::c_uint;
        let mut base_iter: glyph_iterator = core::mem::zeroed::<glyph_iterator>();

        format1 = table_read_ensure(
            table,
            subtable_offset,
            core::mem::size_of::<ot_gpos_mark_to_base_format1>() as ::core::ffi::c_uint,
        ) as *const ot_gpos_mark_to_base_format1;
        if format1.is_null() {
            return (FALSE) as BOOL;
        }

        mark_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format1).mark_coverage) as ::core::ffi::c_uint),
            *(*context).u.pos.glyphs.offset((*context).cur as isize),
        );
        if mark_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        /* Look back for first base glyph. */
        glyph_iterator_init(
            context,
            LOOKUP_FLAG_IGNORE_MARKS,
            (*context).cur,
            1,
            core::ptr::addr_of_mut!(base_iter),
        );
        if glyph_iterator_prev(core::ptr::addr_of_mut!(base_iter)) == 0 {
            return (FALSE) as BOOL;
        }

        base_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format1).base_coverage) as ::core::ffi::c_uint),
            *(*context).u.pos.glyphs.offset(base_iter.pos as isize),
        );
        if base_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        return opentype_layout_apply_mark_array(
            context,
            subtable_offset,
            GET_BE_WORD!((*format1).mark_array) as ::core::ffi::c_uint,
            mark_index,
            base_index,
            GET_BE_WORD!((*format1).base_array) as ::core::ffi::c_uint,
            GET_BE_WORD!((*format1).mark_class_count) as ::core::ffi::c_uint,
            base_iter.pos,
        );
    } else {
        WARN!("Unknown mark-to-base format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    #[allow(unreachable_code)]
    return (TRUE) as BOOL;
}

unsafe extern "C" fn table_read_array_be_word(
    table: *const dwrite_fonttable,
    offset: ::core::ffi::c_uint,
    index: ::core::ffi::c_uint,
    data: *mut UINT16,
) -> *const UINT16 {
    let count: ::core::ffi::c_uint = table_read_be_word(table, offset) as ::core::ffi::c_uint;
    let mut array: *const UINT16;

    if index != !(0 as ::core::ffi::c_uint) && index >= count {
        return ::core::ptr::null::<UINT16>();
    }
    array = table_read_ensure(
        table,
        offset.wrapping_add(2 as ::core::ffi::c_uint),
        (count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
    ) as *const UINT16;
    if array.is_null() {
        return core::ptr::null();
    }
    *data = (if index == !(0 as ::core::ffi::c_uint) {
        count
    } else {
        GET_BE_WORD!(*array.offset(index as isize) as UINT16) as ::core::ffi::c_uint
    }) as UINT16;
    return array;
}

unsafe extern "C" fn opentype_layout_apply_gpos_mark_to_lig_attachment(
    mut context: *mut scriptshaping_context,
    mut lookup: *const lookup,
    mut subtable_offset: ::core::ffi::c_uint,
) -> BOOL {
    let mut table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: WORD = 0;

    format = table_read_be_word(table, subtable_offset);

    if format == 1 {
        let mut mark_index: ::core::ffi::c_uint = 0;
        let mut lig_index: ::core::ffi::c_uint = 0;
        let mut comp_index: ::core::ffi::c_uint = 0;
        let mut class_count: ::core::ffi::c_uint = 0;
        let mut comp_count: ::core::ffi::c_uint = 0;
        let mut format1: *const ot_gpos_mark_to_lig_format1 =
            ::core::ptr::null::<ot_gpos_mark_to_lig_format1>();
        let mut lig_iter: glyph_iterator = glyph_iterator {
            context: ::core::ptr::null_mut::<scriptshaping_context>(),
            flags: 0,
            pos: 0,
            len: 0,
            mask: 0,
            match_func: None,
            glyph_data: ::core::ptr::null::<UINT16>(),
            match_data: ::core::ptr::null::<match_data>(),
            ignore_zwnj: 0,
            ignore_zwj: 0,
        };
        let mut lig_array: ::core::ffi::c_uint = 0;
        let mut lig_attach: UINT16 = 0;

        format1 = table_read_ensure(
            table,
            subtable_offset,
            ::core::mem::size_of::<ot_gpos_mark_to_lig_format1>() as ::core::ffi::c_uint,
        ) as *const ot_gpos_mark_to_lig_format1;
        if format1.is_null() {
            return (FALSE) as BOOL;
        }

        mark_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format1).mark_coverage) as ::core::ffi::c_uint),
            *(*context).u.pos.glyphs.offset((*context).cur as isize),
        );
        if mark_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        glyph_iterator_init(
            context,
            LOOKUP_FLAG_IGNORE_MARKS,
            (*context).cur,
            1,
            core::ptr::addr_of_mut!(lig_iter),
        );
        if glyph_iterator_prev(core::ptr::addr_of_mut!(lig_iter)) == 0 {
            return (FALSE) as BOOL;
        }

        lig_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format1).lig_coverage) as ::core::ffi::c_uint),
            *(*context).u.pos.glyphs.offset(lig_iter.pos as isize),
        );
        if lig_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        class_count = GET_BE_WORD!((*format1).mark_class_count) as ::core::ffi::c_uint;

        lig_array = GET_BE_WORD!((*format1).lig_array) as ::core::ffi::c_uint;

        if table_read_array_be_word(
            table,
            subtable_offset.wrapping_add(lig_array),
            lig_index,
            core::ptr::addr_of_mut!(lig_attach),
        )
        .is_null()
        {
            return (FALSE) as BOOL;
        }

        comp_count = table_read_be_word(
            table,
            subtable_offset
                .wrapping_add(lig_array)
                .wrapping_add(lig_attach as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
        if comp_count == 0 {
            return (FALSE) as BOOL;
        }

        comp_index = ((*(*context)
            .u
            .buffer
            .glyph_props
            .offset(lig_iter.pos as isize))
        .components() as ::core::ffi::c_int
            - (*(*context)
                .u
                .buffer
                .glyph_props
                .offset((*context).cur as isize))
            .lig_component() as ::core::ffi::c_int
            - 1) as ::core::ffi::c_uint;
        if comp_index >= comp_count {
            return (FALSE) as BOOL;
        }

        return opentype_layout_apply_mark_array(
            context,
            subtable_offset,
            GET_BE_WORD!((*format1).mark_array) as ::core::ffi::c_uint,
            mark_index,
            comp_index,
            lig_array.wrapping_add(lig_attach as ::core::ffi::c_uint),
            class_count,
            lig_iter.pos,
        );
    } else {
        WARN!("Unknown mark-to-ligature format %u.\n", format as core::ffi::c_uint);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gpos_mark_to_mark_attachment(
    mut context: *mut scriptshaping_context,
    mut lookup: *const lookup,
    mut subtable_offset: u32,
) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: WORD;

    format = table_read_be_word(table, subtable_offset);

    if format == 1 {
        let mut format1: *const ot_gpos_mark_to_mark_format1 = core::ptr::null();
        let mut mark1_index: u32;
        let mut mark2_index: u32;
        let mut mark_iter: glyph_iterator = glyph_iterator {
            context: core::ptr::null_mut::<scriptshaping_context>(),
            flags: 0,
            pos: 0,
            len: 0,
            mask: 0,
            match_func: None,
            glyph_data: core::ptr::null::<UINT16>(),
            match_data: core::ptr::null::<match_data>(),
            ignore_zwnj: 0,
            ignore_zwj: 0,
        };

        format1 = table_read_ensure(
            table,
            subtable_offset,
            core::mem::size_of::<ot_gpos_mark_to_mark_format1>() as u32,
        ) as *const ot_gpos_mark_to_mark_format1;
        if format1.is_null() {
            return (FALSE) as BOOL;
        }

        mark1_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format1).mark1_coverage) as u32),
            *(*context).u.pos.glyphs.offset((*context).cur as isize),
        );
        if mark1_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        glyph_iterator_init(
            context,
            (*lookup).flags & !(LOOKUP_FLAG_IGNORE_MASK as u32),
            (*context).cur,
            1,
            core::ptr::addr_of_mut!(mark_iter),
        );
        if glyph_iterator_prev(core::ptr::addr_of_mut!(mark_iter)) == 0 {
            return (FALSE) as BOOL;
        }

        if (*(*context).u.pos.glyph_props.offset(mark_iter.pos as isize)).isDiacritic() == 0 {
            return (FALSE) as BOOL;
        }

        mark2_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!((*format1).mark2_coverage) as u32),
            *(*context).u.pos.glyphs.offset(mark_iter.pos as isize),
        );
        if mark2_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        return opentype_layout_apply_mark_array(
            context,
            subtable_offset,
            GET_BE_WORD!((*format1).mark1_array) as u32,
            mark1_index,
            mark2_index,
            GET_BE_WORD!((*format1).mark2_array) as u32,
            GET_BE_WORD!((*format1).mark_class_count) as u32,
            mark_iter.pos,
        );
    } else {
        WARN!("Unknown mark-to-mark format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gpos_lookup(context: *mut scriptshaping_context, lookup: *const lookup) -> BOOL {
    let mut i: ::core::ffi::c_uint;
    let mut lookup_type: ::core::ffi::c_uint = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    i = 0;
    while i < (*lookup).subtable_count as ::core::ffi::c_uint {
        let subtable_offset: ::core::ffi::c_uint = opentype_layout_get_gsubgpos_subtable(context, lookup, i, &raw mut lookup_type);

        match (lookup_type) as i32 {
            GPOS_LOOKUP_SINGLE_ADJUSTMENT => {
                ret = opentype_layout_apply_gpos_single_adjustment(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_PAIR_ADJUSTMENT => {
                ret = opentype_layout_apply_gpos_pair_adjustment(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_CURSIVE_ATTACHMENT => {
                ret = opentype_layout_apply_gpos_cursive_attachment(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_MARK_TO_BASE_ATTACHMENT => {
                ret = opentype_layout_apply_gpos_mark_to_base_attachment(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_MARK_TO_LIGATURE_ATTACHMENT => {
                ret = opentype_layout_apply_gpos_mark_to_lig_attachment(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_MARK_TO_MARK_ATTACHMENT => {
                ret = opentype_layout_apply_gpos_mark_to_mark_attachment(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_CONTEXTUAL_POSITION => {
                ret = opentype_layout_apply_context(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_CONTEXTUAL_CHAINING_POSITION => {
                ret = opentype_layout_apply_chain_context(context, lookup, subtable_offset);
            }
            GPOS_LOOKUP_EXTENSION_POSITION => {
                WARN!("Recursive extension lookup.\n");
            }
            _ => {
                WARN!("Unknown lookup type %u.\n", lookup_type);
            }
        }

        if ret != 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    return ret;
}

unsafe extern "C" fn lookups_sorting_compare(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let left: *const lookup = a as *const lookup;
    let right: *const lookup = b as *const lookup;
    return if ((*left).index as core::ffi::c_int) < (*right).index as core::ffi::c_int {
        -1
    } else if (*left).index as core::ffi::c_int > (*right).index as core::ffi::c_int {
        1
    } else {
        0
    };
}

unsafe extern "C" fn opentype_layout_init_lookup(
    mut table: *const ot_gsubgpos_table,
    mut lookup_index: ::core::ffi::c_ushort,
    mut feature: *const shaping_feature,
    mut lookup: *mut lookup,
) -> BOOL {
    let mut subtable_count: ::core::ffi::c_ushort = 0;
    let mut lookup_type: ::core::ffi::c_ushort = 0;
    let mut mark_filtering_set: ::core::ffi::c_ushort = 0;
    let mut lookup_table: *const ot_lookup_table = ::core::ptr::null::<ot_lookup_table>();
    let mut offset: ::core::ffi::c_uint = 0;
    let mut flags: ::core::ffi::c_uint = 0;
    offset = table_read_be_word(
        &raw const (*table).table,
        ((*table).lookup_list as ::core::ffi::c_ulong).wrapping_add((FIELD_OFFSET!(ot_lookup_list, lookup[lookup_index as usize]) as usize)
            as ::core::ffi::c_ulonglong
            as LONG
            as ::core::ffi::c_ulong) as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uint;
    if offset == 0 {
        return (FALSE) as BOOL;
    }
    offset = offset.wrapping_add((*table).lookup_list);
    lookup_table = table_read_ensure(
        &raw const (*table).table,
        offset,
        ::core::mem::size_of::<ot_lookup_table>() as ::core::ffi::c_uint,
    ) as *const ot_lookup_table;
    if lookup_table.is_null() {
        return (FALSE) as BOOL;
    }
    subtable_count =
        RtlUshortByteSwap((*lookup_table).subtable_count as USHORT) as ::core::ffi::c_ushort;
    if subtable_count == 0 {
        return (FALSE) as BOOL;
    }
    lookup_type = RtlUshortByteSwap((*lookup_table).lookup_type as USHORT) as ::core::ffi::c_ushort;
    flags = RtlUshortByteSwap((*lookup_table).flags as USHORT) as ::core::ffi::c_uint;
    if flags & (LOOKUP_FLAG_USE_MARK_FILTERING_SET as ::core::ffi::c_uint) != 0 {
        mark_filtering_set = table_read_be_word(
            &raw const (*table).table,
            (offset as ::core::ffi::c_ulong).wrapping_add((FIELD_OFFSET!(ot_lookup_table, subtable[subtable_count as usize]) as usize) as ::core::ffi::c_ulonglong
                as LONG
                as ::core::ffi::c_ulong) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_ushort;
        flags |= ((mark_filtering_set as ::core::ffi::c_int)
            << (16 as ::core::ffi::c_int))
            as ::core::ffi::c_uint;
    }
    (*lookup).index = lookup_index;
    (*lookup).type_ = lookup_type;
    (*lookup).flags = flags;
    (*lookup).subtable_count = subtable_count;
    (*lookup).offset = offset;
    if !feature.is_null() {
        (*lookup).mask = (*feature).mask;
        (*lookup).set_auto_zwnj(
            ((*feature).flags & (FEATURE_MANUAL_ZWNJ as ::core::ffi::c_uint) == 0)
                as ::core::ffi::c_int as ::core::ffi::c_uint,
        );
        (*lookup).set_auto_zwj(
            ((*feature).flags & (FEATURE_MANUAL_ZWJ as ::core::ffi::c_uint) == 0)
                as ::core::ffi::c_int as ::core::ffi::c_uint,
        );
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_add_lookups(
    feature_list: *const ot_feature_list,
    total_lookup_count: UINT16,
    table: *const ot_gsubgpos_table,
    feature: *mut shaping_feature,
    lookups: *mut lookups,
) {
    let mut feature_offset: UINT16 = 0;
    let mut lookup_count: UINT16 = 0;
    let mut i: ::core::ffi::c_uint = 0;

    /* Feature wasn't found */
    if (*feature).index == 0xffff {
        return;
    }

    feature_offset = GET_BE_WORD!(
        (*(core::ptr::addr_of!((*feature_list).features) as *const ot_feature_record)
            .offset((*feature).index as isize))
        .offset,
    ) as UINT16;

    lookup_count = table_read_be_word(
        core::ptr::addr_of!((*table).table),
        (*table)
            .feature_list
            .wrapping_add(feature_offset as ::core::ffi::c_uint)
            .wrapping_add(FIELD_OFFSET!(ot_feature, lookup_count) as ::core::ffi::c_uint),
    ) as UINT16;
    if lookup_count == 0 {
        return;
    }

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*lookups).lookups) as *mut *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*lookups).capacity),
        (*lookups).count.wrapping_add(lookup_count as size_t),
        ::core::mem::size_of::<lookup>() as size_t,
    ) == 0
    {
        return;
    }

    while i < lookup_count as ::core::ffi::c_uint {
        let mut lookup_index: UINT16 = table_read_be_word(
            core::ptr::addr_of!((*table).table),
            (*table)
                .feature_list
                .wrapping_add(feature_offset as ::core::ffi::c_uint)
                .wrapping_add(
                    (FIELD_OFFSET!(ot_feature, lookuplist_index) as ::core::ffi::c_uint)
                        .wrapping_add((i as usize * ::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint),
                ),
        ) as UINT16;

        if !(lookup_index as ::core::ffi::c_int >= total_lookup_count as ::core::ffi::c_int) {
            if opentype_layout_init_lookup(
                table,
                lookup_index as ::core::ffi::c_ushort,
                feature,
                (*lookups).lookups.offset((*lookups).count as isize) as *mut lookup,
            ) != 0
            {
                (*lookups).count = (*lookups).count.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn opentype_layout_collect_lookups(
    context: *mut scriptshaping_context,
    script_index: ::core::ffi::c_uint,
    language_index: ::core::ffi::c_uint,
    features: *mut shaping_features,
    table: *const ot_gsubgpos_table,
    lookups: *mut lookups,
) {
    let mut last_num_lookups: ::core::ffi::c_uint = 0;
    let mut stage: ::core::ffi::c_uint = 0;
    let mut script_feature_count: ::core::ffi::c_uint = 0;
    let mut total_feature_count: UINT16;
    let mut total_lookup_count: UINT16;
    let mut required_feature: shaping_feature = ::core::mem::zeroed::<shaping_feature>();
    let mut feature_list: *const ot_feature_list = ::core::ptr::null::<ot_feature_list>();
    let mut langsys: *const ot_langsys = ::core::ptr::null::<ot_langsys>();
    let mut feature: *mut shaping_feature = ::core::ptr::null_mut::<shaping_feature>();
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut next_bit: ::core::ffi::c_uint;
    let mut global_bit_shift: ::core::ffi::c_uint = 1;
    let mut global_bit_mask: ::core::ffi::c_uint = 2;
    let mut feature_index: UINT16 = 0;

    if (*table).table.data.is_null() {
        return;
    }

    if script_index != !(0 as ::core::ffi::c_uint) {
        let mut table_offset: ::core::ffi::c_uint;
        let mut langsys_offset: ::core::ffi::c_uint;

        /* ScriptTable offset. */
        table_offset = table_read_be_word(
            &raw const (*table).table,
            ((*table).script_list as ::core::ffi::c_uint)
                .wrapping_add(FIELD_OFFSET!(ot_script_list, scripts) as ::core::ffi::c_uint)
                .wrapping_add(
                    script_index.wrapping_mul(core::mem::size_of::<ot_script_record>() as ::core::ffi::c_uint),
                )
                .wrapping_add(FIELD_OFFSET!(ot_script_record, script) as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
        if table_offset == 0 {
            return;
        }

        if language_index == !(0 as ::core::ffi::c_uint) {
            langsys_offset = table_read_be_word(
                &raw const (*table).table,
                ((*table).script_list as ::core::ffi::c_uint).wrapping_add(table_offset),
            ) as ::core::ffi::c_uint;
        } else {
            langsys_offset = table_read_be_word(
                &raw const (*table).table,
                ((*table).script_list as ::core::ffi::c_uint)
                    .wrapping_add(table_offset)
                    .wrapping_add(FIELD_OFFSET!(ot_script, langsys) as ::core::ffi::c_uint)
                    .wrapping_add(
                        language_index
                            .wrapping_mul(core::mem::size_of::<ot_langsys_record>() as ::core::ffi::c_uint),
                    )
                    .wrapping_add(FIELD_OFFSET!(ot_langsys_record, langsys) as ::core::ffi::c_uint),
            ) as ::core::ffi::c_uint;
        }
        langsys_offset = langsys_offset
            .wrapping_add((*table).script_list as ::core::ffi::c_uint)
            .wrapping_add(table_offset);

        script_feature_count = table_read_be_word(
            &raw const (*table).table,
            langsys_offset.wrapping_add(FIELD_OFFSET!(ot_langsys, feature_count) as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
        if script_feature_count != 0 {
            langsys = table_read_ensure(
                &raw const (*table).table,
                langsys_offset,
                FIELD_OFFSET!(ot_langsys, feature_index[script_feature_count as usize]) as ::core::ffi::c_uint,
            ) as *const ot_langsys;
        }
        if langsys.is_null() {
            script_feature_count = 0;
        }
    }

    total_feature_count = table_read_be_word(
        &raw const (*table).table,
        (*table).feature_list as ::core::ffi::c_uint,
    ) as UINT16;
    if total_feature_count == 0 {
        return;
    }

    total_lookup_count = table_read_be_word(
        &raw const (*table).table,
        (*table).lookup_list as ::core::ffi::c_uint,
    ) as UINT16;
    if total_lookup_count == 0 {
        return;
    }

    feature_list = table_read_ensure(
        &raw const (*table).table,
        (*table).feature_list as ::core::ffi::c_uint,
        FIELD_OFFSET!(ot_feature_list, features[total_feature_count as usize]) as ::core::ffi::c_uint,
    ) as *const ot_feature_list;
    if feature_list.is_null() {
        return;
    }

    /* Required feature. */
    required_feature.index = (if !langsys.is_null() {
        GET_BE_WORD!((*langsys).required_feature_index) as ::core::ffi::c_uint
    } else {
        0xffff as ::core::ffi::c_uint
    }) as _;
    if (required_feature.index as ::core::ffi::c_uint) < total_feature_count as ::core::ffi::c_uint {
        required_feature.tag = (*(&raw const (*feature_list).features as *const ot_feature_record)
            .offset(required_feature.index as isize))
        .tag as _;
    }
    required_feature.mask = global_bit_mask as _;

    (*context).global_mask = global_bit_mask as _;
    next_bit = global_bit_shift.wrapping_add(1 as ::core::ffi::c_uint);
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*features).count {
        let mut found: BOOL = (FALSE) as BOOL;
        let mut bits_needed: DWORD = 0;

        feature = (*features).features.offset(i as isize) as *mut shaping_feature;

        (*feature).index = 0xffff as _;

        if ((*feature).flags & FEATURE_GLOBAL) != 0
            && (*feature).max_value == 1 as _
        {
            bits_needed = 0 as DWORD;
        } else {
            BitScanReverse(
                &raw mut bits_needed,
                min!((*feature).max_value as ::core::ffi::c_uint, 256 as ::core::ffi::c_uint)
                    as ::core::ffi::c_ulong,
            );
            bits_needed = bits_needed.wrapping_add(1);
        }

        if !((*feature).max_value == 0
            || (next_bit as DWORD).wrapping_add(bits_needed) as usize
                > (8 as usize)
                    .wrapping_mul(core::mem::size_of::<::core::ffi::c_uint>() as usize))
        {
            if required_feature.tag == (*feature).tag {
                required_feature.stage = (*feature).stage;
            }

            j = 0 as ::core::ffi::c_uint;
            while j < script_feature_count {
                feature_index = GET_BE_WORD!(
                    *(&raw const (*langsys).feature_index as *const uint16_t).offset(j as isize),
                ) as UINT16;
                if !(feature_index as ::core::ffi::c_int >= total_feature_count as ::core::ffi::c_int) {
                    found = ((*(&raw const (*feature_list).features as *const ot_feature_record)
                        .offset(feature_index as isize))
                    .tag
                        == (*feature).tag as uint32_t) as ::core::ffi::c_int as BOOL;
                    if found != 0 {
                        (*feature).index = feature_index as ::core::ffi::c_uint as _;
                        break;
                    }
                }
                j = j.wrapping_add(1);
            }

            if found == 0
                && ((*(*features).features.offset(i as isize)).flags
                    & FEATURE_GLOBAL_SEARCH)
                    != 0
            {
                j = 0 as ::core::ffi::c_uint;
                while j < total_feature_count as ::core::ffi::c_uint {
                    found = ((*(&raw const (*feature_list).features as *const ot_feature_record)
                        .offset(j as isize))
                    .tag
                        == (*feature).tag as uint32_t) as ::core::ffi::c_int as BOOL;
                    if found != 0 {
                        (*feature).index = j as _;
                        break;
                    } else {
                        j = j.wrapping_add(1);
                    }
                }
            }

            if !(found == 0
                && ((((*(*features).features.offset(i as isize)).flags)
                    & FEATURE_HAS_FALLBACK)
                    == 0))
            {
                if ((*feature).flags & FEATURE_GLOBAL) != 0
                    && (*feature).max_value == 1 as _
                {
                    (*feature).shift = global_bit_shift as _;
                    (*feature).mask = global_bit_mask as _;
                } else {
                    (*feature).shift = next_bit as _;
                    (*feature).mask = ((1 as ::core::ffi::c_uint)
                        << (next_bit as DWORD).wrapping_add(bits_needed))
                        .wrapping_sub(
                            (1 as ::core::ffi::c_uint) << next_bit,
                        ) as _;
                    next_bit = (next_bit as DWORD).wrapping_add(bits_needed) as ::core::ffi::c_uint;
                    (*context).global_mask |=
                        (((*feature).default_value << (*feature).shift) & (*feature).mask) as ::core::ffi::c_uint;
                }
                if found == 0 {
                    (*feature).flags |= FEATURE_NEEDS_FALLBACK as ::core::ffi::c_uint;
                }
            }
        }
        i = i.wrapping_add(1);
    }

    stage = 0 as ::core::ffi::c_uint;
    while stage <= (*features).stage {
        if required_feature.index as ::core::ffi::c_uint != 0xffff as ::core::ffi::c_uint
            && required_feature.stage == stage as _
        {
            opentype_layout_add_lookups(
                feature_list,
                total_lookup_count,
                table,
                &raw mut required_feature,
                lookups,
            );
        }

        i = 0 as ::core::ffi::c_uint;
        while (i as size_t) < (*features).count {
            if (*(*features).features.offset(i as isize)).stage == stage as _ {
                opentype_layout_add_lookups(
                    feature_list,
                    total_lookup_count,
                    table,
                    (*features).features.offset(i as isize) as *mut shaping_feature,
                    lookups,
                );
            }
            i = i.wrapping_add(1);
        }

        /* Sort and merge lookups for current stage. */
        if (last_num_lookups as size_t) < (*lookups).count {
            qsort(
                (*lookups).lookups.offset(last_num_lookups as isize) as *mut ::core::ffi::c_void,
                (*lookups).count.wrapping_sub(last_num_lookups as size_t),
                core::mem::size_of::<lookup>() as size_t,
                Some(
                    lookups_sorting_compare
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );

            j = last_num_lookups;
            i = j.wrapping_add(1 as ::core::ffi::c_uint);
            while (i as size_t) < (*lookups).count {
                if (*(*lookups).lookups.offset(i as isize)).index as ::core::ffi::c_int
                    != (*(*lookups).lookups.offset(j as isize)).index as ::core::ffi::c_int
                {
                    j = j.wrapping_add(1);
                    *(*lookups).lookups.offset(j as isize) = *(*lookups).lookups.offset(i as isize);
                } else {
                    (*(*lookups).lookups.offset(j as isize)).mask |=
                        (*(*lookups).lookups.offset(i as isize)).mask;
                    let fresh68 = (*lookups).lookups.offset(j as isize);
                    (*fresh68).set_auto_zwnj(
                        (*fresh68).auto_zwnj()
                            & (*(*lookups).lookups.offset(i as isize)).auto_zwnj()
                                as ::core::ffi::c_int as ::core::ffi::c_uint,
                    );
                    let fresh69 = (*lookups).lookups.offset(j as isize);
                    (*fresh69).set_auto_zwj(
                        (*fresh69).auto_zwj()
                            & (*(*lookups).lookups.offset(i as isize)).auto_zwj()
                                as ::core::ffi::c_int as ::core::ffi::c_uint,
                    );
                }
                i = i.wrapping_add(1);
            }
            (*lookups).count = j.wrapping_add(1 as ::core::ffi::c_uint) as size_t;
        }

        last_num_lookups = (*lookups).count as ::core::ffi::c_uint;
        (*features).stages[stage as usize].last_lookup = last_num_lookups as _;
        stage = stage.wrapping_add(1);
    }
}

unsafe extern "C" fn feature_search_compare(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut tag: ::core::ffi::c_uint = *(a as *mut ::core::ffi::c_uint);
    let mut feature: *const shaping_feature = b as *const shaping_feature;
    return if tag < (*feature).tag {
        -1
    } else if tag > (*feature).tag {
        1
    } else {
        0
    };
}

unsafe extern "C" fn shaping_features_get_mask(features: *const shaping_features, mut tag: ::core::ffi::c_uint, shift: *mut ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut feature: *mut shaping_feature;

    feature = bsearch(
        core::ptr::addr_of_mut!(tag) as *const ::core::ffi::c_void,
        (*features).features as *const ::core::ffi::c_void,
        (*features).count,
        core::mem::size_of::<shaping_feature>(),
        Some(feature_search_compare),
    ) as *mut shaping_feature;

    if feature.is_null() || (*feature).index == 0xffff {
        return 0;
    }

    if !shift.is_null() {
        *shift = (*feature).shift;
    }
    return (*feature).mask;
}
#[no_mangle]
pub unsafe extern "C" fn shape_get_feature_1_mask(features: *const shaping_features, tag: u32) -> u32 {
    let mut shift: u32 = 0;
    let mut mask: u32 = shaping_features_get_mask(features, tag, core::ptr::addr_of_mut!(shift));
    return if mask != 0 {
        ((1 << shift) & mask)
    } else {
        0
    };
}

unsafe extern "C" fn opentype_layout_get_glyph_range_for_text(
    mut context: *mut scriptshaping_context,
    mut start_char: ::core::ffi::c_uint,
    mut end_char: ::core::ffi::c_uint,
    mut start_glyph: *mut ::core::ffi::c_uint,
    mut end_glyph: *mut ::core::ffi::c_uint,
) {
    *start_glyph =
        *(*context).u.buffer.clustermap.offset(start_char as isize) as ::core::ffi::c_uint;
    if end_char >= (*context).length.wrapping_sub(1) {
        *end_glyph = (*context)
            .glyph_count
            .wrapping_sub(1);
    } else {
        *end_glyph = (*(*context).u.buffer.clustermap.offset(end_char as isize)
            as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    };
}

unsafe extern "C" fn opentype_layout_set_glyph_masks(
    mut context: *mut scriptshaping_context,
    mut features: *const shaping_features,
) {
    let mut user_features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES =
        (*context).user_features.features;
    let mut f: ::core::ffi::c_uint = 0;
    let mut r: ::core::ffi::c_uint = 0;
    let mut g: ::core::ffi::c_uint = 0;
    let mut start_char: ::core::ffi::c_uint = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    let mut shift: ::core::ffi::c_uint = 0;
    let mut value: ::core::ffi::c_uint = 0;
    g = 0 as ::core::ffi::c_uint;
    while g < (*context).glyph_count {
        (*(*context).glyph_infos.offset(g as isize)).mask = (*context).global_mask;
        g = g.wrapping_add(1);
    }
    if opentype_layout_is_subst_context(context) != 0 && (*(*context).shaper).setup_masks.is_some()
    {
        (*(*context).shaper)
            .setup_masks
            .unwrap_unchecked()(context, features);
    }
    r = 0 as ::core::ffi::c_uint;
    start_char = 0 as ::core::ffi::c_uint;
    while r < (*context).user_features.range_count {
        let mut start_glyph: ::core::ffi::c_uint = 0;
        let mut end_glyph: ::core::ffi::c_uint = 0;
        if start_char >= (*context).length {
            break;
        }
        if !(*(*context).user_features.range_lengths.offset(r as isize) == 0) {
            opentype_layout_get_glyph_range_for_text(
                context,
                start_char,
                start_char.wrapping_add(*(*context).user_features.range_lengths.offset(r as isize)),
                &raw mut start_glyph,
                &raw mut end_glyph,
            );
            start_char =
                start_char.wrapping_add(*(*context).user_features.range_lengths.offset(r as isize));
            if !(start_glyph > end_glyph || end_glyph >= (*context).glyph_count) {
                f = 0 as ::core::ffi::c_uint;
                while f < (**user_features.offset(r as isize)).featureCount {
                    mask = shaping_features_get_mask(
                        features,
                        (*(**user_features.offset(r as isize))
                            .features
                            .offset(f as isize))
                        .nameTag as ::core::ffi::c_uint,
                        &raw mut shift,
                    );
                    if !(mask == 0) {
                        value = (((*(**user_features.offset(r as isize))
                            .features
                            .offset(f as isize))
                        .parameter as ::core::ffi::c_uint)
                            << shift)
                            & mask;
                        g = start_glyph;
                        while g <= end_glyph {
                            (*(*context).glyph_infos.offset(g as isize)).mask =
                                ((*(*context).glyph_infos.offset(g as isize)).mask & !mask) | value;
                            g = g.wrapping_add(1);
                        }
                    }
                    f = f.wrapping_add(1);
                }
            }
        }
        r = r.wrapping_add(1);
    }
}

unsafe extern "C" fn opentype_layout_apply_gpos_context_lookup(context: *mut scriptshaping_context, lookup_index: ::core::ffi::c_uint) {
    let mut lookup: lookup = core::mem::zeroed();
    if opentype_layout_init_lookup((*context).table, lookup_index as ::core::ffi::c_ushort, core::ptr::null::<shaping_feature>(), &raw mut lookup) != 0 {
        opentype_layout_apply_gpos_lookup(context, &raw mut lookup);
    }
}

unsafe extern "C" fn opentype_propagate_attachment_offsets(
    context: *mut scriptshaping_context,
    i: ::core::ffi::c_uint,
) {
    let type_0: attach_type = opentype_get_glyph_attach_type(context, i);
    let chain: ::core::ffi::c_int = (*(*context).glyph_infos.offset(i as isize)).attach_chain;
    let mut j: ::core::ffi::c_uint = 0;
    let mut k: ::core::ffi::c_uint = 0;

    if chain == 0 {
        return;
    }

    (*(*context).glyph_infos.offset(i as isize)).attach_chain = 0;

    j = (i as ::core::ffi::c_int + chain) as ::core::ffi::c_uint;
    if j >= (*context).glyph_count {
        return;
    }

    opentype_propagate_attachment_offsets(context, j);

    if type_0 as ::core::ffi::c_uint == GLYPH_ATTACH_CURSIVE as ::core::ffi::c_uint {
        /* FIXME: handle vertical direction. */
        (*(*context).offsets.offset(i as isize)).ascenderOffset +=
            (*(*context).offsets.offset(j as isize)).ascenderOffset;
    } else if type_0 as ::core::ffi::c_uint == GLYPH_ATTACH_MARK as ::core::ffi::c_uint {
        (*(*context).offsets.offset(i as isize)).advanceOffset +=
            (*(*context).offsets.offset(j as isize)).advanceOffset;
        (*(*context).offsets.offset(i as isize)).ascenderOffset +=
            (*(*context).offsets.offset(j as isize)).ascenderOffset;

        /* FIXME: handle vertical adjustment. */
        if (*context).is_rtl != 0 {
            k = j.wrapping_add(1);
            while k < i.wrapping_add(1) {
                let fresh70 = &mut (*(*context).offsets.offset(i as isize)).advanceOffset;
                *fresh70 += *(*context).advances.offset(k as isize);
                k = k.wrapping_add(1);
            }
        } else {
            k = j;
            while k < i {
                let fresh71 = &mut (*(*context).offsets.offset(i as isize)).advanceOffset;
                *fresh71 -= *(*context).advances.offset(k as isize);
                k = k.wrapping_add(1);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_apply_gpos_features(context: *mut scriptshaping_context, script_index: ::core::ffi::c_uint, language_index: ::core::ffi::c_uint, features: *mut shaping_features) {
    let mut lookups: lookups = lookups {
        lookups: ::core::ptr::null_mut::<lookup>(),
        capacity: 0,
        count: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: BOOL = 0;
    (*context).nesting_level_left = SHAPE_MAX_NESTING_LEVEL as ::core::ffi::c_uint;
    (*context).u.buffer.apply_context_lookup = Some(
        opentype_layout_apply_gpos_context_lookup
            as unsafe extern "C" fn(*mut scriptshaping_context, ::core::ffi::c_uint) -> (),
    ) as p_apply_context_lookup;
    opentype_layout_collect_lookups(
        context,
        script_index,
        language_index,
        features,
        core::ptr::addr_of_mut!((*(*context).cache).gpos),
        core::ptr::addr_of_mut!(lookups),
    );

    i = 0 as ::core::ffi::c_uint;
    while i < (*context).glyph_count {
        opentype_set_glyph_props(context, i);
        i = i.wrapping_add(1);
    }
    opentype_layout_set_glyph_masks(context, features);

    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < lookups.count {
        let lookup: *const lookup = lookups.lookups.offset(i as isize) as *mut lookup;

        (*context).cur = 0 as ::core::ffi::c_uint;
        (*context).lookup_mask = (*lookup).mask;
        (*context).auto_zwnj = (*lookup).auto_zwnj();
        (*context).auto_zwj = (*lookup).auto_zwj();

        while (*context).cur < (*context).glyph_count {
            ret = FALSE as BOOL;

            if (*(*context).glyph_infos.offset((*context).cur as isize)).mask & (*lookup).mask != 0
                && lookup_is_glyph_match(context, (*context).cur, (*lookup).flags) != 0
            {
                ret = opentype_layout_apply_gpos_lookup(context, lookup);
            }

            if ret == 0 {
                (*context).cur = (*context).cur.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }

    free(lookups.lookups as *mut ::core::ffi::c_void);

    if (*context).has_gpos_attachment() != 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < (*context).glyph_count {
            opentype_propagate_attachment_offsets(context, i);
            i = i.wrapping_add(1);
        }
    }
}

unsafe extern "C" fn opentype_layout_replace_glyph(context: *mut scriptshaping_context, glyph: UINT16) {
    let mut orig_glyph: UINT16 = *(*context).u.subst.glyphs.offset((*context).cur as isize);
    if glyph as ::core::ffi::c_int != orig_glyph as ::core::ffi::c_int {
        *(*context).u.subst.glyphs.offset((*context).cur as isize) = glyph;
        opentype_set_subst_glyph_props(context, (*context).cur);
    }
}

unsafe extern "C" fn opentype_layout_apply_gsub_single_substitution(context: *mut scriptshaping_context, lookup: *const lookup, subtable_offset: u32) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: UINT16;
    let mut coverage: UINT16;
    let orig_glyph: UINT16;
    let mut glyph: UINT16;
    let mut coverage_index: u32;

    orig_glyph = *(*context).u.subst.glyphs.offset((*context).cur as isize);
    glyph = orig_glyph;

    format = table_read_be_word(table, subtable_offset) as UINT16;

    coverage = table_read_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gsub_singlesubst_format1, coverage) as u32)) as UINT16;

    if format as i32 == 1 {
        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        glyph = (orig_glyph as i32 + table_read_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gsub_singlesubst_format1, delta) as u32)) as i32) as UINT16;
    } else if format as i32 == 2 {
        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        if table_read_array_be_word(table, subtable_offset.wrapping_add(core::mem::offset_of!(ot_gsub_singlesubst_format2, count) as u32),
                coverage_index, core::ptr::addr_of_mut!(glyph)).is_null()
        {
            return (FALSE) as BOOL;
        }
    } else {
        WARN!("Unknown single substitution format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    opentype_layout_replace_glyph(context, glyph);
    (*context).cur = (*context).cur.wrapping_add(1);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_gsub_ensure_buffer(
    mut context: *mut scriptshaping_context,
    mut count: ::core::ffi::c_uint,
) -> BOOL {
    let mut glyph_props: *mut DWRITE_SHAPING_GLYPH_PROPERTIES =
        ::core::ptr::null_mut::<DWRITE_SHAPING_GLYPH_PROPERTIES>();
    let mut glyph_infos: *mut shaping_glyph_info = ::core::ptr::null_mut::<shaping_glyph_info>();
    let mut new_capacity: ::core::ffi::c_uint = 0;
    let mut glyphs: *mut UINT16 = ::core::ptr::null_mut::<UINT16>();
    let mut ret: BOOL = 0;
    if (*context).u.subst.capacity >= count {
        return (TRUE) as BOOL;
    }
    new_capacity = (*context)
        .u
        .subst
        .capacity
        .wrapping_mul(2);
    glyphs = realloc(
        (*context).u.subst.glyphs as *mut ::core::ffi::c_void,
        (new_capacity as size_t).wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
    ) as *mut UINT16;
    if !glyphs.is_null() {
        (*context).u.subst.glyphs = glyphs;
    }
    glyph_props = realloc(
        (*context).u.subst.glyph_props as *mut ::core::ffi::c_void,
        (new_capacity as size_t)
            .wrapping_mul(::core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>() as size_t),
    ) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES;
    if !glyph_props.is_null() {
        (*context).u.subst.glyph_props = glyph_props;
    }
    glyph_infos = realloc(
        (*context).glyph_infos as *mut ::core::ffi::c_void,
        (new_capacity as size_t)
            .wrapping_mul(::core::mem::size_of::<shaping_glyph_info>() as size_t),
    ) as *mut shaping_glyph_info;
    if !glyph_infos.is_null() {
        (*context).glyph_infos = glyph_infos;
    }
    ret = (!glyphs.is_null() && !glyph_props.is_null() && !glyph_infos.is_null())
        as ::core::ffi::c_int as BOOL;
    if ret != 0 {
        (*context).u.subst.capacity = new_capacity;
    }
    return ret;
}

unsafe extern "C" fn opentype_layout_apply_gsub_mult_substitution(context: *mut scriptshaping_context, lookup: *const lookup, subtable_offset: ::core::ffi::c_uint) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: UINT16 = 0;
    let mut coverage: UINT16 = 0;
    let mut glyph: UINT16 = 0;
    let mut glyph_count: UINT16 = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut idx: ::core::ffi::c_uint = 0;
    let mut coverage_index: ::core::ffi::c_uint = 0;
    let mut glyphs: *const UINT16 = core::ptr::null::<UINT16>();

    idx = (*context).cur;
    glyph = *(*context).u.subst.glyphs.offset(idx as isize);

    format = table_read_be_word(table, subtable_offset) as UINT16;

    coverage = table_read_be_word(
        table,
        subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsub_multsubst_format1, coverage) as ::core::ffi::c_uint),
    ) as UINT16;

    if format as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        let mut seq_offset: UINT16 = 0;

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as ::core::ffi::c_uint), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        if table_read_array_be_word(
            table,
            subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsub_multsubst_format1, seq_count) as ::core::ffi::c_uint),
            coverage_index,
            &raw mut seq_offset,
        )
        .is_null()
        {
            return (FALSE) as BOOL;
        }

        glyphs = table_read_array_be_word(
            table,
            subtable_offset.wrapping_add(seq_offset as ::core::ffi::c_uint),
            !(0 as ::core::ffi::c_uint),
            &raw mut glyph_count,
        );
        if glyphs.is_null() {
            return (FALSE) as BOOL;
        }

        if glyph_count as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            /* Equivalent of single substitution. */
            opentype_layout_replace_glyph(context, GET_BE_WORD!(*glyphs.offset(0 as isize)) as UINT16);
            (*context).cur = (*context).cur.wrapping_add(1);
        } else if glyph_count as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (*context).cur = (*context).cur.wrapping_add(1);
        } else {
            let mut shift_len: ::core::ffi::c_uint = 0;
            let mut src_idx: ::core::ffi::c_uint = 0;
            let mut dest_idx: ::core::ffi::c_uint = 0;
            let mut mask: ::core::ffi::c_uint = 0;

            /* Current glyph is also replaced. */
            glyph_count = glyph_count.wrapping_sub(1);

            if opentype_layout_gsub_ensure_buffer(
                context,
                (*context).glyph_count.wrapping_add(glyph_count as ::core::ffi::c_uint),
            ) == 0
            {
                return (FALSE) as BOOL;
            }

            shift_len = if (*context).cur.wrapping_add(1) < (*context).glyph_count {
                (*context)
                    .glyph_count
                    .wrapping_sub((*context).cur)
                    .wrapping_sub(1)
            } else {
                0
            };

            if shift_len != 0 {
                src_idx = (*context).cur.wrapping_add(1);
                dest_idx = src_idx.wrapping_add(glyph_count as ::core::ffi::c_uint);

                memmove(
                    (*context).u.subst.glyphs.offset(dest_idx as isize) as *mut UINT16 as *mut ::core::ffi::c_void,
                    (*context).u.subst.glyphs.offset(src_idx as isize) as *mut UINT16 as *const ::core::ffi::c_void,
                    (shift_len as usize).wrapping_mul(core::mem::size_of::<UINT16>()),
                );
                memmove(
                    (*context).u.subst.glyph_props.offset(dest_idx as isize) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES
                        as *mut ::core::ffi::c_void,
                    (*context).u.subst.glyph_props.offset(src_idx as isize) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES
                        as *const ::core::ffi::c_void,
                    (shift_len as usize).wrapping_mul(core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>()),
                );
                memmove(
                    (*context).glyph_infos.offset(dest_idx as isize) as *mut shaping_glyph_info as *mut ::core::ffi::c_void,
                    (*context).glyph_infos.offset(src_idx as isize) as *mut shaping_glyph_info as *const ::core::ffi::c_void,
                    (shift_len as usize).wrapping_mul(core::mem::size_of::<shaping_glyph_info>()),
                );
            }

            mask = (*(*context).glyph_infos.offset((*context).cur as isize)).mask;
            i = 0;
            idx = (*context).cur;
            while i <= glyph_count as ::core::ffi::c_uint {
                glyph = GET_BE_WORD!(*glyphs.offset(i as isize)) as UINT16;
                *(*context).u.subst.glyphs.offset(idx.wrapping_add(i) as isize) = glyph;
                if i != 0 {
                    let fresh60 = (*context).u.subst.glyph_props.offset(idx.wrapping_add(i) as isize);
                    (*fresh60).set_isClusterStart(0 as UINT16);
                    let fresh61 = (*context).u.buffer.glyph_props.offset(idx.wrapping_add(i) as isize);
                    (*fresh61).set_components(0 as UINT16);
                    (*(*context).glyph_infos.offset(idx.wrapping_add(i) as isize)).start_text_idx =
                        0 as ::core::ffi::c_uint;
                }
                opentype_set_subst_glyph_props(context, idx.wrapping_add(i));
                /* Inherit feature mask from original matched glyph. */
                (*(*context).glyph_infos.offset(idx.wrapping_add(i) as isize)).mask = mask;
                i = i.wrapping_add(1);
            }

            (*context).cur = (*context)
                .cur
                .wrapping_add((glyph_count as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint);
            (*context).glyph_count = (*context).glyph_count.wrapping_add(glyph_count as ::core::ffi::c_uint);
        }
    } else {
        WARN!("Unknown multiple substitution format %u.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gsub_alt_substitution(context: *mut scriptshaping_context, lookup: *const lookup, subtable_offset: u32) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut idx: u32 = 0;
    let mut coverage_index: u32 = 0;
    let mut format: UINT16 = 0;
    let mut coverage: UINT16 = 0;
    let mut glyph: UINT16 = 0;

    idx = (*context).cur;
    glyph = *(*context).u.subst.glyphs.offset(idx as isize);

    format = table_read_be_word(table, subtable_offset);

    if format == 1 {
        let format1: *const ot_gsub_altsubst_format1 = table_read_ensure(table, subtable_offset, core::mem::size_of::<ot_gsub_altsubst_format1>() as u32) as *const ot_gsub_altsubst_format1;
        let mut shift: DWORD = 0;
        let mut alt_index: u32 = 0;
        let mut set_offset: UINT16 = 0;

        coverage = table_read_be_word(table, subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsub_altsubst_format1, coverage) as u32));

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        if table_read_array_be_word(table, subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsub_altsubst_format1, count) as u32),
                coverage_index, core::ptr::addr_of_mut!(set_offset)).is_null()
        {
            return (FALSE) as BOOL;
        }

        /* Argument is 1-based. */
        BitScanForward(core::ptr::addr_of_mut!(shift), (*context).lookup_mask);
        alt_index = ((*context).lookup_mask & (*(*context).glyph_infos.offset(idx as isize)).mask) >> shift;
        if alt_index == 0 {
            return (FALSE) as BOOL;
        }

        if table_read_array_be_word(table, subtable_offset.wrapping_add(set_offset as u32), alt_index.wrapping_sub(1), core::ptr::addr_of_mut!(glyph)).is_null() {
            return (FALSE) as BOOL;
        }
    } else {
        WARN!("Unexpected alternate substitution format %d.\n", format as core::ffi::c_uint);
        return (FALSE) as BOOL;
    }

    opentype_layout_replace_glyph(context, glyph);
    (*context).cur = (*context).cur.wrapping_add(1);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_context_match_input(
    mut mc: *const match_context,
    mut count: ::core::ffi::c_uint,
    mut input: *const UINT16,
    mut end_offset: *mut ::core::ffi::c_uint,
    mut match_positions: *mut ::core::ffi::c_uint,
) -> BOOL {
    let mut match_data: match_data = match_data {
        mc: mc,
        subtable_offset: (*mc).input_offset,
    };
    let mut context: *mut scriptshaping_context = (*mc).context;
    let mut iter: glyph_iterator = glyph_iterator {
        context: ::core::ptr::null_mut::<scriptshaping_context>(),
        flags: 0,
        pos: 0,
        len: 0,
        mask: 0,
        match_func: None,
        glyph_data: ::core::ptr::null::<UINT16>(),
        match_data: ::core::ptr::null::<match_data>(),
        ignore_zwnj: 0,
        ignore_zwj: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    if count > GLYPH_CONTEXT_MAX_LENGTH as ::core::ffi::c_uint {
        return (FALSE) as BOOL;
    }
    *match_positions.offset(0 as ::core::ffi::c_int as isize) = (*context).cur;
    glyph_iterator_init(
        context,
        (*(*mc).lookup).flags,
        (*context).cur,
        count.wrapping_sub(1 as ::core::ffi::c_uint),
        &raw mut iter,
    );
    iter.mask = (*context).lookup_mask;
    iter.match_func = (*mc).match_func;
    iter.match_data = &raw mut match_data;
    iter.glyph_data = input;
    i = 1 as ::core::ffi::c_uint;
    while i < count {
        if glyph_iterator_next(&raw mut iter) == 0 {
            return (FALSE) as BOOL;
        }
        *match_positions.offset(i as isize) = iter.pos;
        i = i.wrapping_add(1);
    }
    *end_offset = iter
        .pos
        .wrapping_sub((*context).cur)
        .wrapping_add(1 as ::core::ffi::c_uint);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_unsafe_to_break(
    context: *mut scriptshaping_context,
    mut start: ::core::ffi::c_uint,
    mut end: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    while start != 0
        && (*(*context).u.buffer.glyph_props.offset(start as isize)).isClusterStart() == 0
    {
        start = start.wrapping_sub(1);
    }
    loop {
        end = end.wrapping_sub(1);
        if !(end != 0
            && (*(*context).u.buffer.glyph_props.offset(end as isize)).isClusterStart() == 0)
        {
            break;
        }
    }
    if start == end {
        let p58 = (*context)
            .u
            .buffer
            .text_props
            .offset((*(*context).glyph_infos.offset(start as isize)).start_text_idx as isize);
        (*p58).set_canBreakShapingAfter(0 as UINT16 as UINT16);
        return;
    }
    i = (*(*context).glyph_infos.offset(start as isize)).start_text_idx;
    while i < (*(*context).glyph_infos.offset(end as isize)).start_text_idx {
        let p59 = (*context).u.buffer.text_props.offset(i as isize);
        (*p59).set_canBreakShapingAfter(0 as UINT16 as UINT16);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn opentype_layout_delete_glyph(
    mut context: *mut scriptshaping_context,
    mut idx: ::core::ffi::c_uint,
) {
    let mut shift_len: ::core::ffi::c_uint = 0;
    shift_len = (*context)
        .glyph_count
        .wrapping_sub((*context).cur)
        .wrapping_sub(1 as ::core::ffi::c_uint);
    if shift_len != 0 {
        memmove(
            (*context).u.buffer.glyphs.offset(idx as isize) as *mut UINT16
                as *mut ::core::ffi::c_void,
            (*context)
                .u
                .buffer
                .glyphs
                .offset(idx.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                as *mut UINT16 as *const ::core::ffi::c_void,
            (shift_len as size_t).wrapping_mul(::core::mem::size_of::<UINT16>() as size_t),
        );
        memmove(
            (*context).u.buffer.glyph_props.offset(idx as isize) as *mut shaping_glyph_properties
                as *mut ::core::ffi::c_void,
            (*context)
                .u
                .buffer
                .glyph_props
                .offset(idx.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                as *mut shaping_glyph_properties as *const ::core::ffi::c_void,
            (shift_len as size_t)
                .wrapping_mul(::core::mem::size_of::<shaping_glyph_properties>() as size_t),
        );
        memmove(
            (*context).glyph_infos.offset(idx as isize) as *mut shaping_glyph_info
                as *mut ::core::ffi::c_void,
            (*context)
                .glyph_infos
                .offset(idx.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                as *mut shaping_glyph_info as *const ::core::ffi::c_void,
            (shift_len as size_t)
                .wrapping_mul(::core::mem::size_of::<shaping_glyph_info>() as size_t),
        );
    }
    (*context).glyph_count = (*context).glyph_count.wrapping_sub(1);
}

unsafe extern "C" fn opentype_layout_apply_ligature(
    context: *mut scriptshaping_context,
    offset: ::core::ffi::c_uint,
    lookup: *const lookup,
) -> BOOL {
    let mut mc: match_context = match_context {
        context: context,
        backtrack_offset: 0,
        input_offset: 0,
        lookahead_offset: 0,
        match_func: Some(
            opentype_match_glyph_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ),
        lookup: lookup,
    };
    let gsub: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut match_positions: [::core::ffi::c_uint; (GLYPH_CONTEXT_MAX_LENGTH as _)] =
        [0; (GLYPH_CONTEXT_MAX_LENGTH as _)];
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut comp_count: ::core::ffi::c_uint;
    let mut match_length: ::core::ffi::c_uint = 0;
    let mut lig: *const ot_gsub_lig = core::ptr::null();
    let mut lig_glyph: UINT16;

    comp_count = table_read_be_word(
        gsub,
        offset + (core::mem::offset_of!(ot_gsub_lig, comp_count) as ::core::ffi::c_uint),
    ) as ::core::ffi::c_uint;

    if comp_count == 0 {
        return (FALSE) as BOOL;
    }

    lig = table_read_ensure(
        gsub,
        offset,
        ((core::mem::offset_of!(ot_gsub_lig, components)
            + ((comp_count - 1) as usize)
                * core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint),
    ) as *const ot_gsub_lig;
    if lig.is_null() {
        return (FALSE) as BOOL;
    }

    lig_glyph = GET_BE_WORD!((*lig).lig_glyph);

    if comp_count == 1 {
        opentype_layout_replace_glyph(context, lig_glyph);
        (*context).cur = (*context).cur.wrapping_add(1);
        return (TRUE) as BOOL;
    }

    if opentype_layout_context_match_input(
        core::ptr::addr_of_mut!(mc),
        comp_count,
        core::ptr::addr_of!((*lig).components) as *const UINT16,
        core::ptr::addr_of_mut!(match_length),
        core::ptr::addr_of_mut!(match_positions) as *mut ::core::ffi::c_uint,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    opentype_layout_replace_glyph(context, lig_glyph);
    (*(*context)
        .u
        .buffer
        .glyph_props
        .offset((*context).cur as isize))
    .set_components(comp_count as UINT16);

    /* Positioning against a ligature implies keeping track of ligature component
       glyph should be attached to. Update per-glyph property for interleaving glyphs,
       0 means attaching to last component, n - attaching to n-th glyph before last. */
    i = 1;
    while i < comp_count {
        j = match_positions[(i.wrapping_sub(1)) as usize]
            .wrapping_add(1);
        while j < match_positions[i as usize] {
            let jj = j;
            j = j.wrapping_add(1);
            (*(*context).u.buffer.glyph_props.offset(jj as isize))
                .set_lig_component(comp_count.wrapping_sub(i) as UINT16);
        }
        i = i.wrapping_add(1);
    }

    opentype_layout_unsafe_to_break(
        context,
        match_positions[0 as usize],
        match_positions[(comp_count - 1) as usize]
            .wrapping_add(1),
    );

    /* Delete ligated glyphs, backwards to preserve index. */
    i = 1;
    while i < comp_count {
        opentype_layout_delete_glyph(context, match_positions[comp_count.wrapping_sub(i) as usize]);
        i = i.wrapping_add(1);
    }

    /* Skip whole matched sequence, accounting for deleted glyphs. */
    (*context).cur = (*context).cur.wrapping_add(
        match_length.wrapping_sub(comp_count.wrapping_sub(1)),
    );

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gsub_lig_substitution(
    context: *mut scriptshaping_context,
    lookup: *const lookup,
    subtable_offset: ::core::ffi::c_uint,
) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut format: UINT16 = 0;
    let mut coverage: UINT16 = 0;
    let mut glyph: UINT16 = 0;
    let mut lig_set_offset: UINT16 = 0;
    let mut coverage_index: ::core::ffi::c_uint = 0;

    glyph = *(*context).u.subst.glyphs.offset((*context).cur as isize);

    format = table_read_be_word(table, subtable_offset);

    if format == 1 {
        let format1: *const ot_gsub_ligsubst_format1 = table_read_ensure(
            table,
            subtable_offset,
            ::core::mem::size_of::<ot_gsub_ligsubst_format1>() as ::core::ffi::c_uint,
        ) as *const ot_gsub_ligsubst_format1;
        let mut i: ::core::ffi::c_uint = 0;
        let mut offsets: *const UINT16 = ::core::ptr::null::<UINT16>();
        let mut lig_count: UINT16 = 0;

        coverage = table_read_be_word(
            table,
            subtable_offset.wrapping_add(
                core::mem::offset_of!(ot_gsub_ligsubst_format1, coverage) as ::core::ffi::c_uint,
            ),
        );

        coverage_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(coverage as ::core::ffi::c_uint),
            glyph,
        );
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        if table_read_array_be_word(
            table,
            subtable_offset.wrapping_add(
                core::mem::offset_of!(ot_gsub_ligsubst_format1, lig_set_count) as ::core::ffi::c_uint,
            ),
            coverage_index,
            core::ptr::addr_of_mut!(lig_set_offset),
        )
        .is_null()
        {
            return (FALSE) as BOOL;
        }

        offsets = table_read_array_be_word(
            table,
            subtable_offset.wrapping_add(lig_set_offset as ::core::ffi::c_uint),
            !0,
            core::ptr::addr_of_mut!(lig_count),
        );
        if offsets.is_null() {
            return (FALSE) as BOOL;
        }

        /* First applicable ligature is used. */
        i = 0;
        while i < lig_count as ::core::ffi::c_uint {
            if opentype_layout_apply_ligature(
                context,
                subtable_offset
                    .wrapping_add(lig_set_offset as ::core::ffi::c_uint)
                    .wrapping_add(GET_BE_WORD!(*offsets.offset(i as isize)) as ::core::ffi::c_uint),
                lookup,
            ) != 0
            {
                return (TRUE) as BOOL;
            }
            i = i.wrapping_add(1);
        }
        let _ = format1;
    } else {
        WARN!("Unexpected ligature substitution format %d.\n", format as core::ffi::c_uint);
    }

    (FALSE as i32)
}

unsafe extern "C" fn opentype_layout_context_match_backtrack(mc: *const match_context, count: ::core::ffi::c_uint, backtrack: *const UINT16, match_start: *mut ::core::ffi::c_uint) -> BOOL {
    let mut match_data: match_data = match_data {
        mc: mc,
        subtable_offset: (*mc).backtrack_offset,
    };
    let mut context: *mut scriptshaping_context = (*mc).context;
    let mut iter: glyph_iterator = glyph_iterator {
        context: ::core::ptr::null_mut::<scriptshaping_context>(),
        flags: 0,
        pos: 0,
        len: 0,
        mask: 0,
        match_func: None,
        glyph_data: ::core::ptr::null::<UINT16>(),
        match_data: ::core::ptr::null::<match_data>(),
        ignore_zwnj: 0,
        ignore_zwj: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    glyph_iterator_init(
        context,
        (*(*mc).lookup).flags,
        (*context).cur,
        count,
        core::ptr::addr_of_mut!(iter),
    );
    iter.match_func = (*mc).match_func;
    iter.match_data = core::ptr::addr_of_mut!(match_data);
    iter.glyph_data = backtrack;
    iter.ignore_zwnj |= (*context).auto_zwnj;
    iter.ignore_zwj = 1;
    i = 0;
    while i < count {
        if glyph_iterator_prev(core::ptr::addr_of_mut!(iter)) == 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    *match_start = iter.pos;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_context_match_lookahead(
    mut mc: *const match_context,
    mut count: ::core::ffi::c_uint,
    mut lookahead: *const UINT16,
    mut offset: ::core::ffi::c_uint,
    mut end_index: *mut ::core::ffi::c_uint,
) -> BOOL {
    let mut match_data: match_data = match_data {
        mc: mc,
        subtable_offset: (*mc).lookahead_offset,
    };
    let mut context: *mut scriptshaping_context = (*mc).context;
    let mut iter: glyph_iterator = glyph_iterator {
        context: ::core::ptr::null_mut::<scriptshaping_context>(),
        flags: 0,
        pos: 0,
        len: 0,
        mask: 0,
        match_func: None,
        glyph_data: ::core::ptr::null::<UINT16>(),
        match_data: ::core::ptr::null::<match_data>(),
        ignore_zwnj: 0,
        ignore_zwj: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    glyph_iterator_init(
        context,
        (*(*mc).lookup).flags,
        (*context)
            .cur
            .wrapping_add(offset)
            .wrapping_sub(1),
        count,
        &raw mut iter,
    );
    iter.match_func = (*mc).match_func;
    iter.match_data = &raw mut match_data;
    iter.glyph_data = lookahead;
    iter.ignore_zwnj |= (*context).auto_zwnj;
    iter.ignore_zwj = 1;
    i = 0;
    while i < count {
        if glyph_iterator_next(&raw mut iter) == 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    *end_index = iter.pos;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_context_apply_lookup(
    context: *mut scriptshaping_context,
    mut count: ::core::ffi::c_uint,
    match_positions: *mut ::core::ffi::c_uint,
    lookup_count: ::core::ffi::c_uint,
    lookup_records: *const UINT16,
    match_length: ::core::ffi::c_uint,
) -> BOOL {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut delta: ::core::ffi::c_int = 0;

    if (*context).nesting_level_left == 0 {
        return (TRUE) as BOOL;
    }

    end = (*context).cur.wrapping_add(match_length) as ::core::ffi::c_int;

    i = 0;
    'lp: while i < lookup_count {
        'body: {
            let idx: ::core::ffi::c_uint =
                GET_BE_WORD!(*lookup_records.offset(i as isize)) as ::core::ffi::c_uint;
            let mut orig_len: ::core::ffi::c_uint = 0;
            let mut lookup_index: ::core::ffi::c_uint = 0;
            let mut next: ::core::ffi::c_uint = 0;

            if idx >= count {
                break 'body;
            }

            (*context).cur = *match_positions.offset(idx as isize);

            orig_len = (*context).glyph_count;

            lookup_index = GET_BE_WORD!(
                *lookup_records.offset(i.wrapping_add(1) as isize),
            ) as ::core::ffi::c_uint;

            (*context).nesting_level_left = (*context).nesting_level_left.wrapping_sub(1);
            (*context)
                .u
                .buffer
                .apply_context_lookup
                .unwrap_unchecked()(context, lookup_index);
            (*context).nesting_level_left = (*context).nesting_level_left.wrapping_add(1);

            delta = (*context).glyph_count.wrapping_sub(orig_len) as ::core::ffi::c_int;
            if delta == 0 {
                break 'body;
            }

            end += delta;
            if end <= *match_positions.offset(idx as isize) as ::core::ffi::c_int {
                end = *match_positions.offset(idx as isize) as ::core::ffi::c_int;
                break 'lp;
            }

            next = idx.wrapping_add(1);

            if delta > 0 {
                if (delta as ::core::ffi::c_uint).wrapping_add(count)
                    > GLYPH_CONTEXT_MAX_LENGTH
                {
                    break 'lp;
                }
            } else {
                delta = max!(
                    delta,
                    (next as ::core::ffi::c_int).wrapping_sub(count as ::core::ffi::c_int),
                );
                next = next.wrapping_sub(delta as ::core::ffi::c_uint);
            }

            memmove(
                match_positions.offset(next as isize).offset(delta as isize)
                    as *mut ::core::ffi::c_void,
                match_positions.offset(next as isize) as *const ::core::ffi::c_void,
                (count.wrapping_sub(next) as size_t).wrapping_mul(
                    ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
                ),
            );
            next = next.wrapping_add(delta as ::core::ffi::c_uint);
            count = count.wrapping_add(delta as ::core::ffi::c_uint);

            j = idx.wrapping_add(1);
            while j < next {
                *match_positions.offset(j as isize) = (*match_positions
                    .offset(j.wrapping_sub(1) as isize))
                .wrapping_add(1);
                j = j.wrapping_add(1);
            }

            while next < count {
                let p: *mut ::core::ffi::c_uint = match_positions.offset(next as isize);
                *p = (*p).wrapping_add(delta as ::core::ffi::c_uint);
                next = next.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }

    (*context).cur = end as ::core::ffi::c_uint;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_chain_context_match(backtrack_count: core::ffi::c_uint, backtrack: *const UINT16, input_count: core::ffi::c_uint, input: *const UINT16, lookahead_count: core::ffi::c_uint, lookahead: *const UINT16, lookup_count: core::ffi::c_uint, lookup_records: *const UINT16, mc: *const match_context) -> BOOL {
    let mut start_index: core::ffi::c_uint = 0;
    let mut match_length: core::ffi::c_uint = 0;
    let mut end_index: core::ffi::c_uint = 0;
    let mut match_positions: [core::ffi::c_uint; (GLYPH_CONTEXT_MAX_LENGTH as _)] = [0; (GLYPH_CONTEXT_MAX_LENGTH as _)];

    return (opentype_layout_context_match_input(
        mc,
        input_count,
        input,
        core::ptr::addr_of_mut!(match_length),
        core::ptr::addr_of_mut!(match_positions) as *mut core::ffi::c_uint,
    ) != 0
        && opentype_layout_context_match_backtrack(
            mc,
            backtrack_count,
            backtrack,
            core::ptr::addr_of_mut!(start_index),
        ) != 0
        && opentype_layout_context_match_lookahead(
            mc,
            lookahead_count,
            lookahead,
            input_count,
            core::ptr::addr_of_mut!(end_index),
        ) != 0
        && opentype_layout_context_apply_lookup(
            (*mc).context,
            input_count,
            core::ptr::addr_of_mut!(match_positions) as *mut core::ffi::c_uint,
            lookup_count,
            lookup_records,
            match_length,
        ) != 0) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_chain_rule_set(mc: *const match_context, offset: ::core::ffi::c_uint) -> BOOL {
    let mut backtrack_count: ::core::ffi::c_uint = 0;
    let mut input_count: ::core::ffi::c_uint = 0;
    let mut lookahead_count: ::core::ffi::c_uint = 0;
    let mut lookup_count: ::core::ffi::c_uint = 0;
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*(*mc).context).table).table);
    let mut backtrack: *const UINT16 = core::ptr::null::<UINT16>();
    let mut lookahead: *const UINT16 = core::ptr::null::<UINT16>();
    let mut input: *const UINT16 = core::ptr::null::<UINT16>();
    let mut lookup_records: *const UINT16 = core::ptr::null::<UINT16>();
    let mut ruleset: *const ot_gsubgpos_ruleset = core::ptr::null::<ot_gsubgpos_ruleset>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;

    count = table_read_be_word(table, offset) as ::core::ffi::c_uint;
    ruleset = table_read_ensure(
        table,
        offset,
        (count as usize).wrapping_mul(::core::mem::size_of::<[UINT16; 1]>()) as ::core::ffi::c_uint,
    ) as *const ot_gsubgpos_ruleset;

    i = 0;
    while i < count {
        'rule: {
            let mut rule_offset: ::core::ffi::c_uint = offset.wrapping_add(GET_BE_WORD!(
                *(core::ptr::addr_of!((*ruleset).offsets) as *const UINT16).add(i as usize),
            ) as ::core::ffi::c_uint);

            backtrack_count = table_read_be_word(table, rule_offset) as ::core::ffi::c_uint;
            rule_offset = rule_offset.wrapping_add(2);
            backtrack = table_read_ensure(
                table,
                rule_offset,
                (backtrack_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
            ) as *const UINT16;
            rule_offset = (rule_offset as u64)
                .wrapping_add((backtrack_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as u64)
                as ::core::ffi::c_uint;

            input_count = table_read_be_word(table, rule_offset) as ::core::ffi::c_uint;
            if input_count == 0 {
                break 'rule;
            }

            rule_offset = rule_offset.wrapping_add(2);
            input = table_read_ensure(
                table,
                rule_offset,
                (input_count.wrapping_sub(1) as usize)
                    .wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
            ) as *const UINT16;
            rule_offset = (rule_offset as u64).wrapping_add(
                (input_count.wrapping_sub(1) as usize)
                    .wrapping_mul(::core::mem::size_of::<UINT16>()) as u64,
            ) as ::core::ffi::c_uint;

            lookahead_count = table_read_be_word(table, rule_offset) as ::core::ffi::c_uint;
            rule_offset = rule_offset.wrapping_add(2);
            lookahead = table_read_ensure(
                table,
                rule_offset,
                (lookahead_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
            ) as *const UINT16;
            rule_offset = (rule_offset as u64)
                .wrapping_add((lookahead_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as u64)
                as ::core::ffi::c_uint;

            lookup_count = table_read_be_word(table, rule_offset) as ::core::ffi::c_uint;
            rule_offset = rule_offset.wrapping_add(2);
            lookup_records = table_read_ensure(
                table,
                rule_offset,
                (lookup_count.wrapping_mul(2) as usize)
                    .wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
            ) as *const UINT16;

            /* First applicable rule is used. */
            if opentype_layout_apply_chain_context_match(
                backtrack_count,
                backtrack,
                input_count,
                input,
                lookahead_count,
                lookahead,
                lookup_count,
                lookup_records,
                mc,
            ) != 0
            {
                return (TRUE) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_context_match(input_count: ::core::ffi::c_uint, input: *const UINT16, lookup_count: ::core::ffi::c_uint, lookup_records: *const UINT16, mc: *const match_context) -> BOOL {
    let mut match_positions: [::core::ffi::c_uint; (GLYPH_CONTEXT_MAX_LENGTH as _)] = [0; (GLYPH_CONTEXT_MAX_LENGTH as _)];
    let mut match_length: ::core::ffi::c_uint = 0;

    return (opentype_layout_context_match_input(mc, input_count, input, core::ptr::addr_of_mut!(match_length), match_positions.as_mut_ptr() as *mut ::core::ffi::c_uint) != 0
        && opentype_layout_context_apply_lookup((*mc).context, input_count, match_positions.as_mut_ptr() as *mut ::core::ffi::c_uint, lookup_count, lookup_records, match_length) != 0) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_rule_set(mc: *const match_context, offset: core::ffi::c_uint) -> BOOL {
    let mut input_count: core::ffi::c_uint = 0;
    let mut lookup_count: core::ffi::c_uint = 0;
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*(*mc).context).table).table);
    let mut input: *const UINT16 = core::ptr::null();
    let mut lookup_records: *const UINT16 = core::ptr::null();
    let mut ruleset: *const ot_gsubgpos_ruleset = core::ptr::null();
    let mut i: core::ffi::c_uint = 0;
    let mut count: core::ffi::c_uint = 0;

    count = table_read_be_word(table, offset) as core::ffi::c_uint;
    ruleset = table_read_ensure(
        table,
        offset,
        (count as usize).wrapping_mul(core::mem::size_of::<[UINT16; 1]>()) as core::ffi::c_uint,
    ) as *const ot_gsubgpos_ruleset;

    i = 0;
    while i < count {
        'next: {
            let mut rule_offset: core::ffi::c_uint = offset.wrapping_add(
                GET_BE_WORD!(
                    *(core::ptr::addr_of!((*ruleset).offsets) as *const UINT16).add(i as usize),
                ) as core::ffi::c_uint,
            );

            input_count = table_read_be_word(table, rule_offset) as core::ffi::c_uint;
            if input_count == 0 {
                break 'next;
            }
            rule_offset = rule_offset.wrapping_add(2);

            lookup_count = table_read_be_word(table, rule_offset) as core::ffi::c_uint;
            if lookup_count == 0 {
                break 'next;
            }
            rule_offset = rule_offset.wrapping_add(2);

            input = table_read_ensure(
                table,
                rule_offset,
                ((input_count.wrapping_sub(1) as usize)
                    .wrapping_mul(core::mem::size_of::<UINT16>())) as core::ffi::c_uint,
            ) as *const UINT16;
            if input.is_null() {
                break 'next;
            }
            rule_offset = rule_offset.wrapping_add(
                ((input_count.wrapping_sub(1) as usize)
                    .wrapping_mul(core::mem::size_of::<UINT16>())) as core::ffi::c_uint,
            );

            lookup_records = table_read_ensure(
                table,
                rule_offset,
                ((lookup_count.wrapping_mul(2) as usize)
                    .wrapping_mul(core::mem::size_of::<UINT16>())) as core::ffi::c_uint,
            ) as *const UINT16;
            if lookup_records.is_null() {
                break 'next;
            }

            /* First applicable rule is used. */
            if opentype_layout_apply_context_match(input_count, input, lookup_count, lookup_records, mc) != 0 {
                return (TRUE) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_context(
    context: *mut scriptshaping_context,
    lookup: *const lookup,
    subtable_offset: u32,
) -> BOOL {
    let mut mc: match_context = match_context {
        context: context,
        backtrack_offset: 0,
        input_offset: 0,
        lookahead_offset: 0,
        match_func: None,
        lookup: lookup,
    };
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut coverage_index: u32 = GLYPH_NOT_COVERED;
    let mut count: u32 = 0;
    let mut offset: u32 = 0;
    let mut glyph: UINT16 = 0;
    let mut format: UINT16 = 0;
    let mut coverage: UINT16 = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    glyph = *(*context).u.subst.glyphs.offset((*context).cur as isize);

    format = table_read_be_word(table, subtable_offset) as UINT16;

    if format as i32 == 1 {
        coverage = table_read_be_word(
            table,
            subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsubgpos_context_format1, coverage) as u32),
        ) as UINT16;

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        count = table_read_be_word(
            table,
            subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsubgpos_context_format1, ruleset_count) as u32),
        ) as u32;
        if coverage_index >= count {
            return (FALSE) as BOOL;
        }

        offset = table_read_be_word(
            table,
            subtable_offset.wrapping_add(
                FIELD_OFFSET!(ot_gsubgpos_context_format1, rulesets[coverage_index as usize]) as u32,
            ),
        ) as u32;
        offset = offset.wrapping_add(subtable_offset);

        mc.match_func = Some(
            opentype_match_glyph_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;

        ret = opentype_layout_apply_rule_set(core::ptr::addr_of_mut!(mc), offset);
    } else if format as i32 == 2 {
        let mut input_classdef: u32 = 0;
        let mut rule_set_idx: u32 = 0;

        offset = subtable_offset.wrapping_add(2 /* format */);

        coverage = table_read_be_word(table, offset) as UINT16;
        offset = offset.wrapping_add(2);

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as u32), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        input_classdef = (table_read_be_word(table, offset) as u32).wrapping_add(subtable_offset);
        offset = offset.wrapping_add(2);

        count = table_read_be_word(table, offset) as u32;
        offset = offset.wrapping_add(2);

        rule_set_idx = opentype_layout_get_glyph_class(table, input_classdef, glyph);
        if rule_set_idx >= count {
            return (FALSE) as BOOL;
        }

        offset = table_read_be_word(
            table,
            offset.wrapping_add(rule_set_idx.wrapping_mul(2)),
        ) as u32;
        offset = offset.wrapping_add(subtable_offset);

        mc.input_offset = input_classdef;
        mc.match_func = Some(
            opentype_match_class_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;

        ret = opentype_layout_apply_rule_set(core::ptr::addr_of_mut!(mc), offset);
    } else if format as i32 == 3 {
        let mut input_count: u32 = 0;
        let mut lookup_count: u32 = 0;
        let mut input: *const UINT16 = core::ptr::null();
        let mut lookup_records: *const UINT16 = core::ptr::null();

        offset = subtable_offset.wrapping_add(2 /* format */);

        input_count = table_read_be_word(table, offset) as u32;
        offset = offset.wrapping_add(2);

        if input_count == 0 {
            return (FALSE) as BOOL;
        }

        lookup_count = table_read_be_word(table, offset) as u32;
        offset = offset.wrapping_add(2);

        input = table_read_ensure(
            table,
            offset,
            (core::mem::size_of::<UINT16>() as usize).wrapping_mul(input_count as usize) as u32,
        ) as *const UINT16;
        if input.is_null() {
            return (FALSE) as BOOL;
        }
        offset = offset.wrapping_add(
            (core::mem::size_of::<UINT16>() as usize).wrapping_mul(input_count as usize) as u32,
        );

        coverage_index = opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(
                GET_BE_WORD!(*input.offset(0 as isize)) as u32,
            ),
            glyph,
        );
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        lookup_records = table_read_ensure(
            table,
            offset,
            (lookup_count.wrapping_mul(2) as usize)
                .wrapping_mul(core::mem::size_of::<UINT16>() as usize) as u32,
        ) as *const UINT16;

        mc.input_offset = subtable_offset;
        mc.match_func = Some(
            opentype_match_coverage_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;

        ret = opentype_layout_apply_context_match(
            input_count,
            input.offset(1 as isize),
            lookup_count,
            lookup_records,
            core::ptr::addr_of_mut!(mc),
        );
    } else {
        WARN!("Unknown contextual substitution format %u.\n", format as core::ffi::c_uint);
    }

    return ret;
}

unsafe extern "C" fn opentype_layout_apply_chain_context(context: *mut scriptshaping_context, lookup: *const lookup, subtable_offset: ::core::ffi::c_uint) -> BOOL {
    let mut mc: match_context = match_context {
        context: context,
        backtrack_offset: 0,
        input_offset: 0,
        lookahead_offset: 0,
        match_func: None,
        lookup: lookup,
    };
    let table: *const dwrite_fonttable = &raw const (*(*context).table).table;
    let mut coverage_index: ::core::ffi::c_uint = GLYPH_NOT_COVERED;
    let mut count: ::core::ffi::c_uint = 0;
    let mut offset: ::core::ffi::c_uint = 0;
    let mut glyph: UINT16 = 0;
    let mut format: UINT16 = 0;
    let mut coverage: UINT16 = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    glyph = *(*context).u.subst.glyphs.offset((*context).cur as isize);

    format = table_read_be_word(table, subtable_offset) as UINT16;

    if format == 1 {
        coverage = table_read_be_word(
            table,
            subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsubgpos_context_format1, coverage) as ::core::ffi::c_uint),
        ) as UINT16;

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as ::core::ffi::c_uint), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        count = table_read_be_word(
            table,
            subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsubgpos_context_format1, ruleset_count) as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
        if coverage_index >= count {
            return (FALSE) as BOOL;
        }

        offset = table_read_be_word(
            table,
            subtable_offset.wrapping_add(FIELD_OFFSET!(ot_gsubgpos_context_format1, rulesets[coverage_index as usize]) as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(subtable_offset);

        mc.match_func = Some(
            opentype_match_glyph_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;

        ret = opentype_layout_apply_chain_rule_set(&raw mut mc, offset);
    } else if format == 2 {
        let mut backtrack_classdef: ::core::ffi::c_uint = 0;
        let mut input_classdef: ::core::ffi::c_uint = 0;
        let mut lookahead_classdef: ::core::ffi::c_uint = 0;
        let mut rule_set_idx: ::core::ffi::c_uint = 0;

        offset = subtable_offset.wrapping_add(2 /* format */);

        coverage = table_read_be_word(table, offset) as UINT16;
        offset = offset.wrapping_add(2);

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage as ::core::ffi::c_uint), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        backtrack_classdef = (table_read_be_word(table, offset) as ::core::ffi::c_uint).wrapping_add(subtable_offset);
        offset = offset.wrapping_add(2);

        input_classdef = (table_read_be_word(table, offset) as ::core::ffi::c_uint).wrapping_add(subtable_offset);
        offset = offset.wrapping_add(2);

        lookahead_classdef = (table_read_be_word(table, offset) as ::core::ffi::c_uint).wrapping_add(subtable_offset);
        offset = offset.wrapping_add(2);

        count = table_read_be_word(table, offset) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(2);

        rule_set_idx = opentype_layout_get_glyph_class(table, input_classdef, glyph);
        if rule_set_idx >= count {
            return (FALSE) as BOOL;
        }

        offset = table_read_be_word(
            table,
            offset.wrapping_add(rule_set_idx.wrapping_mul(2)),
        ) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(subtable_offset);

        mc.backtrack_offset = backtrack_classdef;
        mc.input_offset = input_classdef;
        mc.lookahead_offset = lookahead_classdef;
        mc.match_func = Some(
            opentype_match_class_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;

        ret = opentype_layout_apply_chain_rule_set(&raw mut mc, offset);
    } else if format == 3 {
        let mut backtrack_count: ::core::ffi::c_uint = 0;
        let mut input_count: ::core::ffi::c_uint = 0;
        let mut lookahead_count: ::core::ffi::c_uint = 0;
        let mut lookup_count: ::core::ffi::c_uint = 0;
        let mut backtrack: *const UINT16 = ::core::ptr::null::<UINT16>();
        let mut lookahead: *const UINT16 = ::core::ptr::null::<UINT16>();
        let mut input: *const UINT16 = ::core::ptr::null::<UINT16>();
        let mut lookup_records: *const UINT16 = ::core::ptr::null::<UINT16>();

        offset = subtable_offset.wrapping_add(2 /* format */);

        backtrack_count = table_read_be_word(table, offset) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(2);
        backtrack = table_read_ensure(
            table,
            offset,
            (backtrack_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
        ) as *const UINT16;
        offset = offset.wrapping_add(
            (backtrack_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
        );

        input_count = table_read_be_word(table, offset) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(2);
        input = table_read_ensure(
            table,
            offset,
            (input_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
        ) as *const UINT16;
        offset = offset.wrapping_add(
            (input_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
        );

        lookahead_count = table_read_be_word(table, offset) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(2);
        lookahead = table_read_ensure(
            table,
            offset,
            (lookahead_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
        ) as *const UINT16;
        offset = offset.wrapping_add(
            (lookahead_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()) as ::core::ffi::c_uint,
        );

        lookup_count = table_read_be_word(table, offset) as ::core::ffi::c_uint;
        offset = offset.wrapping_add(2);
        lookup_records = table_read_ensure(
            table,
            offset,
            ((lookup_count.wrapping_mul(2) as usize)
                .wrapping_mul(::core::mem::size_of::<UINT16>())) as ::core::ffi::c_uint,
        ) as *const UINT16;

        if !input.is_null() {
            coverage_index = opentype_layout_is_glyph_covered(
                table,
                subtable_offset.wrapping_add(GET_BE_WORD!(*input.offset(0 as isize)) as ::core::ffi::c_uint),
                glyph,
            );
        }

        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        mc.backtrack_offset = subtable_offset;
        mc.input_offset = subtable_offset;
        mc.lookahead_offset = subtable_offset;
        mc.match_func = Some(
            opentype_match_coverage_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;

        ret = opentype_layout_apply_chain_context_match(
            backtrack_count,
            backtrack,
            input_count,
            input.offset(1 as isize),
            lookahead_count,
            lookahead,
            lookup_count,
            lookup_records,
            &raw mut mc,
        );
    } else {
        WARN!("Unknown chaining contextual substitution format %u.\n", format as core::ffi::c_uint);
    }

    return ret;
}

unsafe extern "C" fn opentype_layout_apply_gsub_reverse_chain_context_substitution(
    mut context: *mut scriptshaping_context,
    mut lookup: *const lookup,
    mut subtable_offset: u32,
) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut offset: u32 = subtable_offset;
    let mut glyph: UINT16 = 0;
    let mut format: UINT16 = 0;

    if (*context).nesting_level_left != SHAPE_MAX_NESTING_LEVEL {
        return (FALSE) as BOOL;
    }

    glyph = *(*context).u.subst.glyphs.offset((*context).cur as isize);

    format = table_read_be_word(table, offset) as UINT16;
    offset = offset.wrapping_add(2);

    if format as i32 == 1 {
        let mut mc: match_context = match_context {
            context: context,
            backtrack_offset: 0,
            input_offset: 0,
            lookahead_offset: 0,
            match_func: None,
            lookup: lookup,
        };
        let mut start_index: u32 = 0;
        let mut end_index: u32 = 0;
        let mut backtrack_count: u32;
        let mut lookahead_count: u32;
        let mut coverage: u32;
        let mut coverage_index: u32;
        let mut backtrack: *const UINT16;
        let mut lookahead: *const UINT16;

        coverage = table_read_be_word(table, offset) as u32;
        offset = offset.wrapping_add(2);

        coverage_index = opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage), glyph);
        if coverage_index == GLYPH_NOT_COVERED {
            return (FALSE) as BOOL;
        }

        backtrack_count = table_read_be_word(table, offset) as u32;
        offset = offset.wrapping_add(2);

        backtrack = table_read_ensure(
            table,
            offset,
            (core::mem::size_of::<UINT16>() as u32).wrapping_mul(backtrack_count),
        ) as *const UINT16;
        offset = offset.wrapping_add((core::mem::size_of::<UINT16>() as u32).wrapping_mul(backtrack_count));

        lookahead_count = table_read_be_word(table, offset) as u32;
        offset = offset.wrapping_add(2);

        lookahead = table_read_ensure(
            table,
            offset,
            (core::mem::size_of::<UINT16>() as u32).wrapping_mul(lookahead_count),
        ) as *const UINT16;
        offset = offset.wrapping_add((core::mem::size_of::<UINT16>() as u32).wrapping_mul(lookahead_count));

        mc.match_func = Some(
            opentype_match_coverage_func
                as unsafe extern "C" fn(UINT16, UINT16, *const match_data) -> BOOL,
        ) as p_match_func;
        mc.backtrack_offset = subtable_offset;
        mc.lookahead_offset = subtable_offset;

        if opentype_layout_context_match_backtrack(
            core::ptr::addr_of_mut!(mc),
            backtrack_count,
            backtrack,
            core::ptr::addr_of_mut!(start_index),
        ) != 0
            && opentype_layout_context_match_lookahead(
                core::ptr::addr_of_mut!(mc),
                lookahead_count,
                lookahead,
                1,
                core::ptr::addr_of_mut!(end_index),
            ) != 0
        {
            let glyph_count: u32 = table_read_be_word(table, offset) as u32;
            if coverage_index >= glyph_count {
                return (FALSE) as BOOL;
            }
            offset = offset.wrapping_add(2);

            glyph = table_read_be_word(
                table,
                (offset as usize).wrapping_add(
                    (coverage_index as usize).wrapping_mul(core::mem::size_of::<UINT16>()),
                ) as u32,
            ) as UINT16;
            opentype_layout_replace_glyph(context, glyph);

            return (TRUE) as BOOL;
        }
    } else {
        WARN!(
            "Unknown reverse chaining contextual substitution format %u.\n",
            format as u32
        );
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gsub_lookup(
    context: *mut scriptshaping_context,
    lookup: *const lookup,
) -> BOOL {
    let mut i: u32;
    let mut lookup_type: u32 = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    i = 0;
    while i < (*lookup).subtable_count as u32 {
        let subtable_offset: u32 = opentype_layout_get_gsubgpos_subtable(
            context,
            lookup,
            i,
            core::ptr::addr_of_mut!(lookup_type),
        );

        match (lookup_type) as i32 {
            GSUB_LOOKUP_SINGLE_SUBST => {
                ret = opentype_layout_apply_gsub_single_substitution(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_MULTIPLE_SUBST => {
                ret = opentype_layout_apply_gsub_mult_substitution(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_ALTERNATE_SUBST => {
                ret = opentype_layout_apply_gsub_alt_substitution(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_LIGATURE_SUBST => {
                ret = opentype_layout_apply_gsub_lig_substitution(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_CONTEXTUAL_SUBST => {
                ret = opentype_layout_apply_context(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_CHAINING_CONTEXTUAL_SUBST => {
                ret = opentype_layout_apply_chain_context(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_REVERSE_CHAINING_CONTEXTUAL_SUBST => {
                ret = opentype_layout_apply_gsub_reverse_chain_context_substitution(context, lookup, subtable_offset);
            }
            GSUB_LOOKUP_EXTENSION_SUBST => {
                WARN!("Invalid lookup type for extension substitution %#x.\n", lookup_type);
            }
            _ => {
                WARN!("Unknown lookup type %u.\n", lookup_type);
            }
        }

        if ret != 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    return ret;
}

unsafe extern "C" fn unicode_get_mirrored_char(mut codepoint: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut mirror: WCHAR = 0;
    if codepoint > 0xffff {
        return codepoint;
    }
    mirror = get_table_entry_16(
        core::ptr::addr_of!(wine_mirror_map) as *const WCHAR,
        codepoint as WCHAR,
    ) as WCHAR;
    return if mirror != 0 {
        mirror as ::core::ffi::c_uint
    } else {
        codepoint
    };
}

unsafe extern "C" fn opentype_is_zero_width(codepoint: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (codepoint == 0x34f as ::core::ffi::c_uint
        || codepoint == 0x61c as ::core::ffi::c_uint
        || codepoint == 0xfeff as ::core::ffi::c_uint
        || (codepoint >= 0x180b as ::core::ffi::c_uint && codepoint <= 0x180e as ::core::ffi::c_uint)
        || (codepoint >= 0x200b as ::core::ffi::c_uint && codepoint <= 0x200f as ::core::ffi::c_uint))
        as ::core::ffi::c_int as ::core::ffi::c_uint;
}

unsafe extern "C" fn opentype_is_default_ignorable(mut codepoint: u32) -> u32 {
    if codepoint < 0x80 {
        return 0;
    }
    return (codepoint == 0xad
        || codepoint == 0x34f
        || codepoint == 0x61c
        || (codepoint >= 0x17b4 && codepoint <= 0x17b5)
        || (codepoint >= 0x180b && codepoint <= 0x180e)
        || (codepoint >= 0x200b && codepoint <= 0x200f)
        || (codepoint >= 0x202a && codepoint <= 0x202e)
        || (codepoint >= 0x2060 && codepoint <= 0x206f)
        || (codepoint >= 0xfe00 && codepoint <= 0xfe0f)
        || codepoint == 0xfeff
        || (codepoint >= 0xfff0 && codepoint <= 0xfff8)
        || (codepoint >= 0x1d173 && codepoint <= 0x1d17a)
        || (codepoint >= 0xe0000 && codepoint <= 0xe0fff)) as u32;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_is_whitespace(codepoint: ::core::ffi::c_uint) -> bool {
    return (codepoint >= 0x9 && codepoint <= 0xd) ||
            codepoint == 0x20 || codepoint == 0x85 || codepoint == 0xa0 ||
            codepoint == 0x1680 || (codepoint >= 0x2000 && codepoint <= 0x200a) ||
            codepoint == 0x2028 || codepoint == 0x2029 || codepoint == 0x202f ||
            codepoint == 0x205f || codepoint == 0x3000;
}

unsafe extern "C" fn opentype_is_diacritic(mut codepoint: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut ch: WCHAR = codepoint as WCHAR;
    let mut type_0: WORD = 0;
    /* Ignore higher planes for now. */
    if codepoint > 0xffff {
        return 0;
    }
    GetStringTypeW(
        CT_CTYPE3 as DWORD,
        core::ptr::addr_of_mut!(ch) as LPCWSTR,
        1,
        core::ptr::addr_of_mut!(type_0),
    );
    return ((type_0 & (C3_DIACRITIC as WORD)) != 0) as ::core::ffi::c_uint;
}

unsafe extern "C" fn opentype_get_nominal_glyphs(
    mut context: *mut scriptshaping_context,
    mut features: *const shaping_features,
) {
    let mut rtlm_mask: ::core::ffi::c_uint = shaping_features_get_mask(
        features,
        DWRITE_MAKE_OPENTYPE_TAG!('r' as u32, 't' as u32, 'l' as u32, 'm' as u32),
        core::ptr::null_mut::<::core::ffi::c_uint>(),
    );
    let mut font: *const shaping_font_ops = (*(*context).cache).font as *const shaping_font_ops;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut g: ::core::ffi::c_uint = 0;
    let mut c: ::core::ffi::c_uint = 0;
    let mut codepoint: ::core::ffi::c_uint = 0;
    let mut cluster_start_idx: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut clustermap: *mut UINT16 = (*context).u.subst.clustermap;
    let mut text: *const WCHAR = (*context).text;
    let mut bmp: BOOL = 0;
    memset(
        (*context).u.subst.glyph_props as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((*context).u.subst.max_glyph_count as usize)
            .wrapping_mul(core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>() as usize),
    );
    memset(
        (*context).u.buffer.text_props as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((*context).length as usize)
            .wrapping_mul(core::mem::size_of::<DWRITE_SHAPING_TEXT_PROPERTIES>() as usize),
    );

    while i < (*context).length {
        g = (*context).glyph_count;

        let cond: bool = IS_HIGH_SURROGATE!(*text.offset(i as isize)) != 0
            && i < (*context).length.wrapping_sub(1 as ::core::ffi::c_uint)
            && IS_LOW_SURROGATE!(
                *text.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize),
            ) != 0;
        bmp = (!cond) as ::core::ffi::c_int as BOOL;
        if bmp != 0 {
            codepoint = *text.offset(i as isize) as ::core::ffi::c_uint;
        } else {
            codepoint = (0x10000 as ::core::ffi::c_int
                + ((*text.offset(i as isize) as ::core::ffi::c_int
                    - 0xd800 as ::core::ffi::c_int)
                    << 10 as ::core::ffi::c_int)
                + (*text.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                    as ::core::ffi::c_int
                    - 0xdc00 as ::core::ffi::c_int))
                as ::core::ffi::c_uint;
        }

        if (*context).is_rtl != 0 {
            c = unicode_get_mirrored_char(codepoint);
            if c != codepoint
                && (*font).has_glyph.unwrap_unchecked()(
                    (*(*context).cache).context,
                    c,
                ) != 0
            {
                codepoint = c;
            } else {
                (*(*context).glyph_infos.offset(i as isize)).mask |= rtlm_mask;
            }
        }

        /* Glyph availability is not tested for a replacement digit. */
        if *(*context).u.subst.digits as ::core::ffi::c_int != 0
            && codepoint >= '0' as u32
            && codepoint <= '9' as u32
        {
            codepoint = *(*context)
                .u
                .subst
                .digits
                .offset(codepoint.wrapping_sub('0' as u32) as isize)
                as ::core::ffi::c_uint;
        }

        (*(*context).glyph_infos.offset(g as isize)).codepoint = codepoint;
        *(*context).u.buffer.glyphs.offset(g as isize) = (*font)
            .get_glyph
            .unwrap_unchecked()(
            (*(*context).cache).context,
            codepoint,
        );
        (*(*context).u.buffer.glyph_props.offset(g as isize))
            .set_justification(SCRIPT_JUSTIFY_CHARACTER as UINT16);
        opentype_set_subst_glyph_props(context, g);
        if opentype_is_default_ignorable(codepoint) != 0 {
            (*(*context).glyph_infos.offset(g as isize)).props |=
                GLYPH_PROP_IGNORABLE as ::core::ffi::c_uint;
            if codepoint == 0x200d as ::core::ffi::c_uint {
                (*(*context).glyph_infos.offset(g as isize)).props |=
                    GLYPH_PROP_ZWJ as ::core::ffi::c_uint;
            } else if codepoint == 0x200c as ::core::ffi::c_uint {
                (*(*context).glyph_infos.offset(g as isize)).props |=
                    GLYPH_PROP_ZWNJ as ::core::ffi::c_uint;
            } else if (codepoint >= 0x180b as ::core::ffi::c_uint
                && codepoint <= 0x180d as ::core::ffi::c_uint)
                || (codepoint >= 0xe0020 as ::core::ffi::c_uint
                    && codepoint <= 0xe007f as ::core::ffi::c_uint)
                || codepoint == 0x34f as ::core::ffi::c_uint
            {
                (*(*context).glyph_infos.offset(g as isize)).props |=
                    GLYPH_PROP_HIDDEN as ::core::ffi::c_uint;
            }
        }

        /* Group diacritics with preceding base. Glyph class is ignored here. */
        if g == 0 || opentype_is_diacritic(codepoint) == 0 {
            (*(*context).u.buffer.glyph_props.offset(g as isize))
                .set_isClusterStart(1 as UINT16);
            (*(*context).glyph_infos.offset(g as isize)).start_text_idx = i;
            cluster_start_idx = g;
        }
        if opentype_is_zero_width(codepoint) != 0 {
            (*(*context).u.buffer.glyph_props.offset(g as isize))
                .set_isZeroWidthSpace(1 as UINT16);
        }

        (*(*context).u.buffer.glyph_props.offset(g as isize))
            .set_components(1 as UINT16);
        (*context).glyph_count = (*context).glyph_count.wrapping_add(1);

        /* Set initial cluster map here, it's used for setting user features masks. */
        *clustermap.offset(i as isize) = cluster_start_idx as UINT16;
        if bmp != 0 {
            (*(*context).u.buffer.text_props.offset(i as isize))
                .set_canBreakShapingAfter(1 as UINT16);
        } else {
            *clustermap.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
                cluster_start_idx as UINT16;
            (*(*context)
                .u
                .buffer
                .text_props
                .offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
            .set_canBreakShapingAfter(1 as UINT16);
            i = i.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn opentype_is_gsub_lookup_reversed(context: *const scriptshaping_context, lookup: *const lookup) -> BOOL {
    let mut lookup_type: ::core::ffi::c_uint = 0;
    opentype_layout_get_gsubgpos_subtable(context, lookup, 0, core::ptr::addr_of_mut!(lookup_type));
    return (lookup_type == (GSUB_LOOKUP_REVERSE_CHAINING_CONTEXTUAL_SUBST as u32)) as BOOL;
}

unsafe extern "C" fn opentype_layout_apply_gsub_context_lookup(context: *mut scriptshaping_context, lookup_index: ::core::ffi::c_uint) {
    let mut lookup: lookup = core::mem::zeroed();
    if opentype_layout_init_lookup((*context).table, lookup_index as u16, core::ptr::null(), core::ptr::addr_of_mut!(lookup)) != 0 {
        opentype_layout_apply_gsub_lookup(context, core::ptr::addr_of_mut!(lookup));
    }
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_apply_gsub_features(mut context: *mut scriptshaping_context, mut script_index: ::core::ffi::c_uint, mut language_index: ::core::ffi::c_uint, mut features: *mut shaping_features) {
    let mut lookups: lookups = lookups {
        lookups: ::core::ptr::null_mut::<lookup>(),
        capacity: 0,
        count: 0,
    };
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint = 0;
    let mut start_idx: ::core::ffi::c_uint = 0;
    let mut ret: BOOL = 0;
    (*context).nesting_level_left = SHAPE_MAX_NESTING_LEVEL as ::core::ffi::c_uint;
    (*context).u.buffer.apply_context_lookup = Some(
        opentype_layout_apply_gsub_context_lookup
            as unsafe extern "C" fn(*mut scriptshaping_context, ::core::ffi::c_uint) -> (),
    ) as p_apply_context_lookup;
    opentype_layout_collect_lookups(
        context,
        script_index,
        language_index,
        features,
        (*context).table,
        &raw mut lookups,
    );

    opentype_get_nominal_glyphs(context, features);
    opentype_layout_set_glyph_masks(context, features);

    j = 0 as ::core::ffi::c_uint;
    while j <= (*features).stage {
        while i < (*features).stages[j as usize].last_lookup {
            let mut lookup: *const lookup = lookups.lookups.offset(i as isize) as *mut lookup;
            (*context).lookup_mask = (*lookup).mask;
            (*context).auto_zwnj = (*lookup).auto_zwnj();
            (*context).auto_zwj = (*lookup).auto_zwj();
            if opentype_is_gsub_lookup_reversed(context, lookup) == 0 {
                (*context).cur = 0 as ::core::ffi::c_uint;
                while (*context).cur < (*context).glyph_count {
                    ret = FALSE as BOOL;
                    if (*(*context).glyph_infos.offset((*context).cur as isize)).mask
                        & (*lookup).mask
                        != 0
                        && lookup_is_glyph_match(context, (*context).cur, (*lookup).flags) != 0
                    {
                        ret = opentype_layout_apply_gsub_lookup(context, lookup);
                    }
                    if ret == 0 {
                        (*context).cur = (*context).cur.wrapping_add(1);
                    }
                }
            } else {
                (*context).cur = (*context)
                    .glyph_count
                    .wrapping_sub(1 as ::core::ffi::c_uint);
                loop {
                    if (*(*context).glyph_infos.offset((*context).cur as isize)).mask
                        & (*lookup).mask
                        != 0
                        && lookup_is_glyph_match(context, (*context).cur, (*lookup).flags) != 0
                    {
                        opentype_layout_apply_gsub_lookup(context, lookup);
                    }
                    if (*context).cur == 0 as ::core::ffi::c_uint {
                        break;
                    }
                    (*context).cur = (*context).cur.wrapping_sub(1);
                }
            }
            i = i.wrapping_add(1);
        }
        if (*features).stages[j as usize].func.is_some() {
            (*features).stages[j as usize]
                .func
                .unwrap_unchecked()(context, features);
        }
        j = j.wrapping_add(1);
    }

    start_idx = 0 as ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i < (*context).glyph_count {
        if (*(*context).u.buffer.glyph_props.offset(i as isize)).isClusterStart() != 0 {
            let mut start_text: ::core::ffi::c_uint = 0;
            let mut end_text: ::core::ffi::c_uint = 0;
            start_text = (*(*context).glyph_infos.offset(start_idx as isize)).start_text_idx;
            end_text = (*(*context).glyph_infos.offset(i as isize)).start_text_idx;
            j = start_text;
            while j < end_text {
                *(*context).u.buffer.clustermap.offset(j as isize) = start_idx as UINT16;
                j = j.wrapping_add(1);
            }
            start_idx = i;
        }
        i = i.wrapping_add(1);
    }

    j = (*(*context).glyph_infos.offset(start_idx as isize)).start_text_idx;
    while j < (*context).length {
        *(*context).u.buffer.clustermap.offset(j as isize) = start_idx as UINT16;
        j = j.wrapping_add(1);
    }

    free(lookups.lookups as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn opentype_layout_contextual_lookup_is_glyph_covered(context: *mut scriptshaping_context, glyph: UINT16, subtable_offset: ::core::ffi::c_uint, coverage: ::core::ffi::c_uint, format: ::core::ffi::c_uint) -> BOOL {
    let table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut offsets: *const UINT16 = core::ptr::null::<UINT16>();
    let mut count: ::core::ffi::c_uint = 0;

    if format == 1 || format == 2 {
        if opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage), glyph) != GLYPH_NOT_COVERED {
            return (TRUE) as BOOL;
        }
    } else if format == 3 {
        count = table_read_be_word(table, subtable_offset.wrapping_add(2)) as ::core::ffi::c_uint;
        if count == 0 || {
            offsets = table_read_ensure(
                table,
                subtable_offset.wrapping_add(6),
                count.wrapping_mul(core::mem::size_of::<UINT16>() as ::core::ffi::c_uint),
            ) as *const UINT16;
            offsets.is_null()
        } {
            return (FALSE) as BOOL;
        }

        if opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(GET_BE_WORD!(*offsets.offset(0 as isize)) as ::core::ffi::c_uint),
            glyph,
        ) != GLYPH_NOT_COVERED {
            return (TRUE) as BOOL;
        }
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_chain_contextual_lookup_is_glyph_covered(
    mut context: *mut scriptshaping_context,
    mut glyph: UINT16,
    mut subtable_offset: ::core::ffi::c_uint,
    mut coverage: ::core::ffi::c_uint,
    mut format: ::core::ffi::c_uint,
) -> BOOL {
    let mut table: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    let mut count: ::core::ffi::c_uint = 0;
    let mut backtrack_count: ::core::ffi::c_uint = 0;
    let mut offsets: *const UINT16 = core::ptr::null::<UINT16>();

    if format == 1 || format == 2 {
        if opentype_layout_is_glyph_covered(table, subtable_offset.wrapping_add(coverage), glyph)
            != GLYPH_NOT_COVERED
        {
            return (TRUE) as BOOL;
        }
    } else if format == 3 {
        backtrack_count = table_read_be_word(
            table,
            subtable_offset.wrapping_add(2),
        ) as ::core::ffi::c_uint;

        count = table_read_be_word(
            table,
            (subtable_offset.wrapping_add(4) as usize).wrapping_add(
                (backtrack_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>() as usize),
            ) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uint;

        if count == 0
            || {
                offsets = table_read_ensure(
                    table,
                    (subtable_offset.wrapping_add(6) as usize).wrapping_add(
                        (backtrack_count as usize)
                            .wrapping_mul(::core::mem::size_of::<UINT16>() as usize),
                    ) as ::core::ffi::c_uint,
                    (count as usize).wrapping_mul(::core::mem::size_of::<UINT16>() as usize)
                        as ::core::ffi::c_uint,
                ) as *const UINT16;
                offsets.is_null()
            }
        {
            return (FALSE) as BOOL;
        }

        if opentype_layout_is_glyph_covered(
            table,
            subtable_offset.wrapping_add(
                GET_BE_WORD!(*offsets.offset(0 as isize)) as ::core::ffi::c_uint,
            ),
            glyph,
        ) != GLYPH_NOT_COVERED
        {
            return (TRUE) as BOOL;
        }
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_gsub_lookup_is_glyph_covered(
    context: *mut scriptshaping_context,
    glyph: UINT16,
    lookup: *const lookup,
) -> BOOL {
    let gsub: *const dwrite_fonttable = core::ptr::addr_of!((*(*context).table).table);
    static gsub_formats: [u16; 9] = [
        0,
        1,
        1,
        1,
        1,
        3,
        3,
        0,
        1,
    ];
    let mut i: u32;
    let mut coverage: u32;
    let mut lookup_type: u32 = 0;
    let mut format: u32;

    i = 0;
    while i < (*lookup).subtable_count as u32 {
        let subtable_offset: u32 =
            opentype_layout_get_gsubgpos_subtable(context, lookup, i, core::ptr::addr_of_mut!(lookup_type));

        format = table_read_be_word(gsub, subtable_offset) as u32;

        if format == 0
            || format > ARRAY_SIZE!(gsub_formats) as u32
            || format > gsub_formats[lookup_type as usize] as u32
        {
            break;
        }

        coverage = table_read_be_word(gsub, subtable_offset.wrapping_add(2))
            as u32;

        match (lookup_type) as i32 {
            GSUB_LOOKUP_SINGLE_SUBST
            | GSUB_LOOKUP_MULTIPLE_SUBST
            | GSUB_LOOKUP_ALTERNATE_SUBST
            | GSUB_LOOKUP_LIGATURE_SUBST
            | GSUB_LOOKUP_REVERSE_CHAINING_CONTEXTUAL_SUBST => {
                if opentype_layout_is_glyph_covered(gsub, subtable_offset.wrapping_add(coverage), glyph)
                    != GLYPH_NOT_COVERED
                {
                    return (TRUE) as BOOL;
                }
            }
            GSUB_LOOKUP_CONTEXTUAL_SUBST => {
                if opentype_layout_contextual_lookup_is_glyph_covered(context, glyph, subtable_offset, coverage, format) != 0 {
                    return (TRUE) as BOOL;
                }
            }
            GSUB_LOOKUP_CHAINING_CONTEXTUAL_SUBST => {
                if opentype_layout_chain_contextual_lookup_is_glyph_covered(context, glyph, subtable_offset, coverage, format) != 0 {
                    return (TRUE) as BOOL;
                }
            }
            _ => {
                WARN!("Unknown lookup type %u.\n", lookup_type);
            }
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn opentype_layout_gpos_lookup_is_glyph_covered(
    context: *mut scriptshaping_context,
    glyph: UINT16,
    lookup: *const lookup,
) -> BOOL {
    let gpos: *const dwrite_fonttable = &raw const (*(*context).table).table;
    static gpos_formats: [::core::ffi::c_ushort; 10] = [
        0 as ::core::ffi::c_ushort, /* Unused  */
        2 as ::core::ffi::c_ushort, /* SinglePos */
        2 as ::core::ffi::c_ushort, /* PairPos */
        1 as ::core::ffi::c_ushort, /* CursivePos */
        1 as ::core::ffi::c_ushort, /* MarkBasePos */
        1 as ::core::ffi::c_ushort, /* MarkLigPos */
        1 as ::core::ffi::c_ushort, /* MarkMarkPos */
        3 as ::core::ffi::c_ushort, /* ContextPos */
        3 as ::core::ffi::c_ushort, /* ChainContextPos */
        0 as ::core::ffi::c_ushort, /* Extension, unused */
    ];
    let mut i: ::core::ffi::c_uint = 0;
    let mut coverage: ::core::ffi::c_uint = 0;
    let mut lookup_type: ::core::ffi::c_uint = 0;
    let mut format: ::core::ffi::c_uint = 0;

    i = 0 as ::core::ffi::c_uint;
    while i < (*lookup).subtable_count as ::core::ffi::c_uint {
        let subtable_offset: ::core::ffi::c_uint =
            opentype_layout_get_gsubgpos_subtable(context, lookup, i, &raw mut lookup_type);

        format = table_read_be_word(gpos, subtable_offset) as ::core::ffi::c_uint;

        if format == 0
            || format > ARRAY_SIZE!(gpos_formats) as ::core::ffi::c_uint
            || format > gpos_formats[lookup_type as usize] as ::core::ffi::c_uint
        {
            break;
        }

        coverage = table_read_be_word(
            gpos,
            subtable_offset.wrapping_add(2 as ::core::ffi::c_uint),
        ) as ::core::ffi::c_uint;

        match (lookup_type) as i32 {
            GPOS_LOOKUP_SINGLE_ADJUSTMENT
            | GPOS_LOOKUP_PAIR_ADJUSTMENT
            | GPOS_LOOKUP_CURSIVE_ATTACHMENT
            | GPOS_LOOKUP_MARK_TO_BASE_ATTACHMENT
            | GPOS_LOOKUP_MARK_TO_LIGATURE_ATTACHMENT
            | GPOS_LOOKUP_MARK_TO_MARK_ATTACHMENT => {
                if opentype_layout_is_glyph_covered(gpos, subtable_offset.wrapping_add(coverage), glyph)
                    != GLYPH_NOT_COVERED
                {
                    return (TRUE) as BOOL;
                }
            }
            GPOS_LOOKUP_CONTEXTUAL_POSITION => {
                if opentype_layout_contextual_lookup_is_glyph_covered(context, glyph, subtable_offset, coverage, format) != 0 {
                    return (TRUE) as BOOL;
                }
            }
            GPOS_LOOKUP_CONTEXTUAL_CHAINING_POSITION => {
                if opentype_layout_chain_contextual_lookup_is_glyph_covered(context, glyph, subtable_offset, coverage, format) != 0 {
                    return (TRUE) as BOOL;
                }
            }
            _ => {
                WARN!("Unknown lookup type %u.\n", lookup_type);
            }
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_layout_check_feature(context: *mut scriptshaping_context, script_index: ::core::ffi::c_uint, language_index: ::core::ffi::c_uint, feature: *mut shaping_feature, glyph_count: ::core::ffi::c_uint, glyphs: *const UINT16, feature_applies: *mut UINT8) -> BOOL {
    let mut func_is_covered: p_lookup_is_glyph_covered_func;
    let mut features: shaping_features = core::mem::zeroed();
    let mut lookups: lookups = core::mem::zeroed();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut is_covered: BOOL;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut applies: ::core::ffi::c_uint;

    features.features = feature;
    features.count = 1 as size_t;

    i = 0 as ::core::ffi::c_uint;
    while i < (*context).glyph_count {
        opentype_set_glyph_props(context, i);
        i = i.wrapping_add(1);
    }

    opentype_layout_collect_lookups(
        context,
        script_index,
        language_index,
        &raw mut features,
        (*context).table,
        &raw mut lookups,
    );

    func_is_covered = (if opentype_layout_is_subst_context(context) != 0 {
        Some(
            opentype_layout_gsub_lookup_is_glyph_covered
                as unsafe extern "C" fn(*mut scriptshaping_context, UINT16, *const lookup) -> BOOL,
        )
    } else {
        Some(
            opentype_layout_gpos_lookup_is_glyph_covered
                as unsafe extern "C" fn(*mut scriptshaping_context, UINT16, *const lookup) -> BOOL,
        )
    }) as p_lookup_is_glyph_covered_func;

    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < lookups.count {
        let mut lookup: *mut lookup = lookups.lookups.offset(i as isize) as *mut lookup;

        applies = 0 as ::core::ffi::c_uint;
        j = 0 as ::core::ffi::c_uint;
        while j < (*context).glyph_count {
            if lookup_is_glyph_match(context, j, (*lookup).flags) != 0 {
                is_covered = func_is_covered
                    .unwrap_unchecked()(
                    context,
                    *glyphs.offset(i as isize),
                    lookup,
                );
                if is_covered != 0 {
                    applies = applies.wrapping_add(1);
                }
                let fresh74 = &mut *feature_applies.offset(j as isize);
                *fresh74 =
                    (*fresh74 as ::core::ffi::c_int | is_covered as ::core::ffi::c_int) as UINT8;
            }
            j = j.wrapping_add(1);
        }

        ret = (applies == (*context).glyph_count) as ::core::ffi::c_int as BOOL;
        if ret != 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    free(lookups.lookups as *mut ::core::ffi::c_void);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_has_vertical_variants(
    fontface: *mut dwrite_fontface,
) -> BOOL {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut lookup_type: ::core::ffi::c_uint = 0;
    let mut subtable_offset: ::core::ffi::c_uint = 0;
    let mut features: shaping_features = core::mem::zeroed();
    let mut vert_feature: shaping_feature = core::mem::zeroed();
    let mut context: scriptshaping_context = core::mem::zeroed();
    let mut lookups: lookups = core::mem::zeroed();
    let mut format: UINT16 = 0;

    if (*fontface).flags & (FONTFACE_VERTICAL_VARIANTS | FONTFACE_NO_VERTICAL_VARIANTS) as ::core::ffi::c_uint != 0 {
        return ((*fontface).flags & FONTFACE_VERTICAL_VARIANTS as ::core::ffi::c_uint != 0) as ::core::ffi::c_int;
    }

    context.cache = fontface_get_shaping_cache(fontface);
    context.table = core::ptr::addr_of_mut!((*context.cache).gsub);

    vert_feature.tag = (('t' as u8 as UINT32) << 24
        | ('r' as u8 as UINT32) << 16
        | ('e' as u8 as UINT32) << 8
        | ('v' as u8 as UINT32)) as ::core::ffi::c_uint;
    vert_feature.flags = (FEATURE_GLOBAL | FEATURE_GLOBAL_SEARCH) as ::core::ffi::c_uint;
    vert_feature.max_value = 1 as ::core::ffi::c_uint;
    vert_feature.default_value = 1 as ::core::ffi::c_uint;

    features.features = core::ptr::addr_of_mut!(vert_feature);
    features.capacity = 1 as size_t;
    features.count = features.capacity;

    opentype_layout_collect_lookups(
        core::ptr::addr_of_mut!(context),
        !(0),
        !(0),
        core::ptr::addr_of_mut!(features),
        context.table,
        core::ptr::addr_of_mut!(lookups),
    );

    i = 0;
    while (i as size_t) < lookups.count && count == 0 {
        let table: *const dwrite_fonttable = core::ptr::addr_of!((*context.table).table);
        let lookup: *const lookup = lookups.lookups.add(i as usize) as *mut lookup;

        j = 0;
        while j < (*lookup).subtable_count as ::core::ffi::c_uint && count == 0 {
            subtable_offset = opentype_layout_get_gsubgpos_subtable(
                core::ptr::addr_of_mut!(context),
                lookup,
                j,
                core::ptr::addr_of_mut!(lookup_type),
            );

            if !(lookup_type != GSUB_LOOKUP_SINGLE_SUBST as ::core::ffi::c_uint) {
                format = table_read_be_word(table, subtable_offset) as UINT16;

                if format == 1 as UINT16 {
                    count = 1 as ::core::ffi::c_uint;
                } else if format == 2 as UINT16 {
                    count = table_read_be_word(
                        table,
                        subtable_offset.wrapping_add(
                            core::mem::offset_of!(ot_gsub_singlesubst_format2, count) as ::core::ffi::c_uint,
                        ),
                    ) as ::core::ffi::c_uint;
                } else {
                    WARN!("Unrecognized single substitution format %u.\n", format as core::ffi::c_uint);
                }
            }

            j = j.wrapping_add(1);
        }

        i = i.wrapping_add(1);
    }

    free(lookups.lookups as *mut ::core::ffi::c_void);

    if count != 0 {
        (*fontface).flags |= FONTFACE_VERTICAL_VARIANTS as ::core::ffi::c_uint;
    } else {
        (*fontface).flags |= FONTFACE_NO_VERTICAL_VARIANTS as ::core::ffi::c_uint;
    }

    return ((*fontface).flags & FONTFACE_VERTICAL_VARIANTS as ::core::ffi::c_uint != 0) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_vertical_glyph_variants(
    mut fontface: *mut dwrite_fontface,
    mut glyph_count: ::core::ffi::c_uint,
    mut nominal_glyphs: *const UINT16,
    mut glyphs: *mut UINT16,
) -> HRESULT {
    let mut features: shaping_features = core::mem::zeroed();
    let mut vert_feature: shaping_feature = core::mem::zeroed();
    let mut context: scriptshaping_context = core::mem::zeroed();
    let mut lookups: lookups = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;

    memcpy(
        glyphs as *mut ::core::ffi::c_void,
        nominal_glyphs as *const ::core::ffi::c_void,
        (glyph_count as usize).wrapping_mul(::core::mem::size_of::<UINT16>()),
    );

    if opentype_has_vertical_variants(fontface) == 0 {
        return S_OK;
    }

    context.cache = fontface_get_shaping_cache(fontface);
    context.u.subst.glyphs = glyphs;
    context.u.subst.glyph_props = calloc(
        glyph_count as usize,
        ::core::mem::size_of::<DWRITE_SHAPING_GLYPH_PROPERTIES>(),
    ) as *mut DWRITE_SHAPING_GLYPH_PROPERTIES;
    context.u.subst.max_glyph_count = glyph_count;
    context.u.subst.capacity = glyph_count;
    context.glyph_infos = calloc(
        glyph_count as usize,
        ::core::mem::size_of::<shaping_glyph_info>(),
    ) as *mut shaping_glyph_info;
    context.table = core::ptr::addr_of_mut!((*context.cache).gsub);

    vert_feature.tag = DWRITE_MAKE_OPENTYPE_TAG!(
        'v' as UINT8,
        'e' as UINT8,
        'r' as UINT8,
        't' as UINT8,
    );
    vert_feature.flags = (FEATURE_GLOBAL | FEATURE_GLOBAL_SEARCH) as ::core::ffi::c_uint;
    vert_feature.max_value = 1;
    vert_feature.default_value = 1;

    features.features = core::ptr::addr_of_mut!(vert_feature);
    features.capacity = 1 as usize;
    features.count = features.capacity;

    opentype_layout_collect_lookups(
        core::ptr::addr_of_mut!(context),
        !(0),
        !(0),
        core::ptr::addr_of_mut!(features),
        context.table,
        core::ptr::addr_of_mut!(lookups),
    );
    opentype_layout_set_glyph_masks(
        core::ptr::addr_of_mut!(context),
        core::ptr::addr_of_mut!(features),
    );

    i = 0;
    while (i as usize) < lookups.count {
        let mut lookup: *const lookup = lookups.lookups.offset(i as isize);
        context.cur = 0;
        while context.cur < context.glyph_count {
            let mut ret: BOOL = (FALSE) as BOOL;
            if lookup_is_glyph_match(
                core::ptr::addr_of_mut!(context),
                context.cur,
                (*lookup).flags,
            ) != 0
            {
                ret = opentype_layout_apply_gsub_lookup(core::ptr::addr_of_mut!(context), lookup);
            }
            if ret == 0 {
                context.cur = context.cur.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }

    free(context.u.subst.glyph_props as *mut ::core::ffi::c_void);
    free(context.glyph_infos as *mut ::core::ffi::c_void);
    free(lookups.lookups as *mut ::core::ffi::c_void);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_has_kerning_pairs(fontface: *mut dwrite_fontface) -> BOOL {
    let mut subtable: *const kern_subtable_header = core::ptr::null::<kern_subtable_header>();
    let mut stream_desc: file_stream_desc = core::mem::zeroed::<file_stream_desc>();
    let mut header: *const kern_header = core::ptr::null::<kern_header>();
    let mut offset: ::core::ffi::c_uint;
    let mut count: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;

    if (*fontface).flags & (FONTFACE_KERNING_PAIRS | FONTFACE_NO_KERNING_PAIRS) != 0 {
        return (((*fontface).flags & FONTFACE_KERNING_PAIRS) != 0) as BOOL;
    }

    (*fontface).flags |= FONTFACE_NO_KERNING_PAIRS;

    stream_desc.stream = (*fontface).stream;
    stream_desc.face_type = (*fontface).type_;
    stream_desc.face_index = (*fontface).index;

    opentype_get_font_table(&raw mut stream_desc, MS_KERN_TAG, &raw mut (*fontface).kern);
    if (*fontface).kern.exists != 0 {
        header = table_read_ensure(
            &raw mut (*fontface).kern,
            0,
            core::mem::size_of::<kern_header>() as ::core::ffi::c_uint,
        ) as *const kern_header;
        if !header.is_null() {
            count = GET_BE_WORD!((*header).table_count) as ::core::ffi::c_uint;
            offset = core::mem::size_of::<kern_header>() as ::core::ffi::c_uint;

            /* FreeType limits table count this way. */
            count = min!(count, 32);

            /* Check for presence of format 0 subtable with horizontal coverage. */
            i = 0;
            while i < count {
                subtable = table_read_ensure(
                    &raw mut (*fontface).kern,
                    offset,
                    core::mem::size_of::<kern_subtable_header>() as ::core::ffi::c_uint,
                ) as *const kern_subtable_header;
                if subtable.is_null() {
                    break;
                }

                if (*subtable).version as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    && GET_BE_WORD!((*subtable).coverage) as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
                {
                    (*fontface).flags &= !(FONTFACE_NO_KERNING_PAIRS as ::core::ffi::c_uint);
                    (*fontface).flags |= FONTFACE_KERNING_PAIRS as ::core::ffi::c_uint;
                    break;
                }

                offset = offset.wrapping_add(GET_BE_WORD!((*subtable).length) as ::core::ffi::c_uint);
                i = i.wrapping_add(1);
            }
        }
    }

    if (*fontface).flags & FONTFACE_NO_KERNING_PAIRS as ::core::ffi::c_uint != 0 && !(*fontface).kern.data.is_null() {
        IDWriteFontFileStream_ReleaseFileFragment(stream_desc.stream, (*fontface).kern.context);
    }

    return (((*fontface).flags & FONTFACE_KERNING_PAIRS as ::core::ffi::c_uint) != 0) as BOOL;
}

unsafe extern "C" fn kern_format0_compare(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut key: *const kern_format0_compare_key = a as *const kern_format0_compare_key;
    let mut data: *const WORD = b as *const WORD;
    let mut left: UINT16 = GET_BE_WORD!(*data.offset(0 as isize) as UINT16) as UINT16;
    let mut right: UINT16 = GET_BE_WORD!(*data.offset(1 as isize) as UINT16) as UINT16;
    let mut ret: ::core::ffi::c_int = 0;
    ret = (*key).left as ::core::ffi::c_int - left as ::core::ffi::c_int;
    if ret != 0 {
        return ret;
    }
    ret = (*key).right as ::core::ffi::c_int - right as ::core::ffi::c_int;
    if ret != 0 {
        return ret;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_kerning_pairs(
    mut fontface: *mut dwrite_fontface,
    mut count: ::core::ffi::c_uint,
    mut glyphs: *const UINT16,
    mut values: *mut INT32,
) -> HRESULT {
    let mut subtable: *const kern_subtable_header = core::ptr::null::<kern_subtable_header>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut s: ::core::ffi::c_uint = 0;
    let mut offset: ::core::ffi::c_uint = 0;
    let mut pair_count: ::core::ffi::c_uint = 0;
    let mut subtable_count: ::core::ffi::c_uint = 0;
    let mut key: kern_format0_compare_key = kern_format0_compare_key { left: 0, right: 0 };
    let mut header: *const kern_header = core::ptr::null::<kern_header>();
    let mut data: *const WORD = core::ptr::null::<WORD>();

    if opentype_has_kerning_pairs(fontface) == 0 {
        memset(
            values as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (count as usize).wrapping_mul(core::mem::size_of::<INT32>()),
        );
        return S_OK;
    }

    subtable_count = table_read_be_word(
        core::ptr::addr_of_mut!((*fontface).kern),
        2 as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uint;
    subtable_count = min!(subtable_count, 32 as ::core::ffi::c_uint);

    i = 0 as ::core::ffi::c_uint;
    while i < count.wrapping_sub(1 as ::core::ffi::c_uint) {
        offset = core::mem::size_of::<kern_header>() as ::core::ffi::c_uint;

        key.left = *glyphs.offset(i as isize);
        key.right = *glyphs.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        *values.offset(i as isize) = 0 as INT32;

        s = 0 as ::core::ffi::c_uint;
        while s < subtable_count {
            subtable = table_read_ensure(
                core::ptr::addr_of_mut!((*fontface).kern),
                offset,
                core::mem::size_of::<kern_subtable_header>() as ::core::ffi::c_uint,
            ) as *const kern_subtable_header;
            if subtable.is_null() {
                break;
            }

            if ((*subtable).version as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                && ((GET_BE_WORD!((*subtable).coverage) as ::core::ffi::c_int
                    & 1 as ::core::ffi::c_int)
                    != 0)
            {
                data = table_read_ensure(
                    core::ptr::addr_of_mut!((*fontface).kern),
                    offset,
                    GET_BE_WORD!((*subtable).length) as ::core::ffi::c_uint,
                ) as *const WORD;
                if !data.is_null() {
                    /* Skip subtable header */
                    data = data.offset(3 as isize);
                    pair_count = GET_BE_WORD!(*data) as ::core::ffi::c_uint;
                    data = data.offset(4 as isize);
                    /* Move to pair data */
                    data = table_read_ensure(
                        core::ptr::addr_of_mut!((*fontface).kern),
                        offset.wrapping_add(
                            (7 as ::core::ffi::c_uint)
                                .wrapping_mul(core::mem::size_of::<WORD>() as ::core::ffi::c_uint),
                        ),
                        pair_count
                            .wrapping_mul(3 as ::core::ffi::c_uint)
                            .wrapping_mul(core::mem::size_of::<WORD>() as ::core::ffi::c_uint),
                    ) as *const WORD;
                    if !data.is_null() {
                        data = bsearch(
                            core::ptr::addr_of_mut!(key) as *const ::core::ffi::c_void,
                            data as *const ::core::ffi::c_void,
                            pair_count as usize,
                            (3 as usize).wrapping_mul(core::mem::size_of::<WORD>()),
                            Some(kern_format0_compare),
                        ) as *const WORD;
                        if !data.is_null() {
                            *values.offset(i as isize) = GET_BE_WORD!(
                                *data.offset(2 as isize),
                            ) as ::core::ffi::c_short as INT32;
                            break;
                        }
                    }
                }
            }

            offset = offset.wrapping_add(GET_BE_WORD!((*subtable).length) as ::core::ffi::c_uint);
            s = s.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    *values.offset(count.wrapping_sub(1 as ::core::ffi::c_uint) as isize) =
        0 as INT32;

    return S_OK;
}

unsafe extern "C" fn opentype_font_var_add_static_axis(axis: *mut *mut dwrite_var_axis, axis_count: *mut ::core::ffi::c_uint, tag: ::core::ffi::c_uint, value: ::core::ffi::c_float) {
    let fresh51 = *axis_count;
    *axis_count = (*axis_count).wrapping_add(1);
    let entry: *mut dwrite_var_axis = (*axis).offset(fresh51 as isize) as *mut dwrite_var_axis;
    (*entry).tag = tag as DWRITE_FONT_AXIS_TAG;
    (*entry).min_value = value;
    (*entry).max_value = value;
    (*entry).default_value = value;
    (*entry).attributes = 0;
}
#[no_mangle]
pub unsafe extern "C" fn opentype_get_font_var_axis(stream_desc: *const file_stream_desc, axis: *mut *mut dwrite_var_axis, axis_count: *mut u32) -> HRESULT {
    static width_axis_values: [f32; 10] = [
        0.0f32, 50.0f32, 62.5f32, 75.0f32, 87.5f32, 100.0f32, 112.5f32, 125.0f32, 150.0f32,
        200.0f32,
    ];
    let mut has_wght: BOOL = (FALSE) as BOOL;
    let mut has_wdth: BOOL = (FALSE) as BOOL;
    let mut has_slnt: BOOL = (FALSE) as BOOL;
    let mut has_ital: BOOL = (FALSE) as BOOL;
    let mut records: *const var_axis_record = core::ptr::null();
    let mut header: *const fvar_header = core::ptr::null();
    let mut i: u32;
    let mut count: u32;
    let mut tag: u32;
    let mut size: u32;
    let mut props: dwrite_font_props = core::mem::zeroed();
    let mut fvar: dwrite_fonttable = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    *axis = core::ptr::null_mut();
    *axis_count = 0;

    opentype_get_font_table(stream_desc, MS_FVAR_TAG, core::ptr::addr_of_mut!(fvar));

    'done: {
        header = table_read_ensure(core::ptr::addr_of_mut!(fvar), 0, core::mem::size_of::<fvar_header>() as u32) as *const fvar_header;
        if header.is_null() { break 'done; }
        if !(GET_BE_WORD!((*header).major_version) == 1 && GET_BE_WORD!((*header).minor_version) == 0)
        {
            WARN!("Unexpected fvar version.\n");
            break 'done;
        }

        count = GET_BE_WORD!((*header).axis_count) as u32;
        size = GET_BE_WORD!((*header).axis_size) as u32;

        if count == 0 || size as usize != core::mem::size_of::<var_axis_record>() { break 'done; }
        records = table_read_ensure(core::ptr::addr_of_mut!(fvar), GET_BE_WORD!((*header).axes_array_offset) as u32, size.wrapping_mul(count)) as *const var_axis_record;
        if records.is_null() { break 'done; }

        *axis = calloc(count.wrapping_add(4) as usize, core::mem::size_of::<dwrite_var_axis>()) as *mut dwrite_var_axis;
        if (*axis).is_null()
        {
            hr = E_OUTOFMEMORY;
            break 'done;
        }

        i = 0;
        while i < count {
            tag = (*records.offset(i as isize)).tag;
            (*(*axis).offset(i as isize)).tag = tag;
            (*(*axis).offset(i as isize)).default_value = GET_BE_FIXED!((*records.offset(i as isize)).default_value);
            (*(*axis).offset(i as isize)).min_value = GET_BE_FIXED!((*records.offset(i as isize)).min_value);
            (*(*axis).offset(i as isize)).max_value = GET_BE_FIXED!((*records.offset(i as isize)).max_value);
            if GET_BE_WORD!((*records.offset(i as isize)).flags & 0x1) != 0
            {
                (*(*axis).offset(i as isize)).attributes |= DWRITE_FONT_AXIS_ATTRIBUTES_HIDDEN;
            }
            /* FIXME: set DWRITE_FONT_AXIS_ATTRIBUTES_VARIABLE */

            if tag == DWRITE_FONT_AXIS_TAG_WEIGHT { has_wght = (TRUE) as BOOL; }
            if tag == DWRITE_FONT_AXIS_TAG_WIDTH { has_wdth = (TRUE) as BOOL; }
            if tag == DWRITE_FONT_AXIS_TAG_SLANT { has_slnt = (TRUE) as BOOL; }
            if tag == DWRITE_FONT_AXIS_TAG_ITALIC { has_ital = (TRUE) as BOOL; }
            i = i.wrapping_add(1);
        }

        if has_wght == 0 || has_wdth == 0 || has_slnt == 0 || has_ital == 0
        {
            opentype_get_font_properties(stream_desc, core::ptr::addr_of_mut!(props));
            if has_wght == 0 { opentype_font_var_add_static_axis(axis, core::ptr::addr_of_mut!(count), DWRITE_FONT_AXIS_TAG_WEIGHT, props.weight as f32); }
            if has_ital == 0 { opentype_font_var_add_static_axis(axis, core::ptr::addr_of_mut!(count), DWRITE_FONT_AXIS_TAG_ITALIC,
                    if props.style == DWRITE_FONT_STYLE_ITALIC { 1.0f32 } else { 0.0f32 }); }
            if has_wdth == 0 { opentype_font_var_add_static_axis(axis, core::ptr::addr_of_mut!(count), DWRITE_FONT_AXIS_TAG_WIDTH,
                    width_axis_values[props.stretch as usize]); }
            if has_slnt == 0 { opentype_font_var_add_static_axis(axis, core::ptr::addr_of_mut!(count), DWRITE_FONT_AXIS_TAG_SLANT, props.slant_angle); }
        }

        *axis_count = count;
    }

    if !fvar.context.is_null()
    {
        IDWriteFontFileStream_ReleaseFileFragment((*stream_desc).stream, fvar.context);
    }

    return hr;
}
