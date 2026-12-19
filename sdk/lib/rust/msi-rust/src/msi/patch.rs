use crate::msi::msiquery::MSI_DatabaseApplyTransformW;
use crate::msi::msiquery::MSI_DatabaseOpenViewW;
use crate::msi::database::MSI_OpenDatabaseW;
use crate::msi::msiquery::MSI_ViewExecute;
use crate::msi::msiquery::MSI_ViewFetch;
use crate::msi::msiquery::MSI_ViewModify;
use crate::msi::msi::MsiGetPatchInfoExW;
use crate::msi::delete::delete_view;
use crate::msi::insert::insert_view;
use crate::msi::media::msi_add_cabinet_stream;
use crate::msi::package::msi_create_empty_local_file;
use crate::msi::package::msi_dup_property;
use crate::msi::appsearch::msi_parse_version_string;
use crate::msi::package::msi_set_property;
use crate::msi::action::msi_split_string;
use crate::msi::handle::msiobj_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_15F217C975D3: [u16; 5] = [0x002Eu16, 0x006D, 0x0073, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_1FE8012D58A6: [u16; 56] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0053, 0x006F,
    0x0075, 0x0072, 0x0063, 0x0065, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F, 0x004D,
    0x0020, 0x0060, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x0060, 0x0020, 0x0057,
    0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0053, 0x006F, 0x0075, 0x0072,
    0x0063, 0x0065, 0x0060, 0x0020, 0x0049, 0x0053, 0x0020, 0x004E, 0x004F, 0x0054,
    0x0020, 0x004E, 0x0055, 0x004C, 0x004C, 0x0000,
];
pub static RUSTCONV_WSTR_21B51C2F69D8: [u16; 11] = [
    0x0054u16, 0x0052, 0x0041, 0x004E, 0x0053, 0x0046, 0x004F, 0x0052, 0x004D, 0x0053,
    0x0000,
];
pub static RUSTCONV_WSTR_2C4D3EB0D6A4: [u16; 83] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0046, 0x0052,
    0x004F, 0x004D, 0x0020, 0x0060, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068, 0x0060,
    0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0053, 0x0065,
    0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x0020, 0x003E, 0x003D,
    0x0020, 0x003F, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0053, 0x0065,
    0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x0020, 0x003C, 0x003D,
    0x0020, 0x003F, 0x0020, 0x004F, 0x0052, 0x0044, 0x0045, 0x0052, 0x0020, 0x0042,
    0x0059, 0x0020, 0x0060, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063,
    0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_4586D0FBF6E8: [u16; 93] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0056, 0x0061,
    0x006C, 0x0075, 0x0065, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F, 0x004D, 0x0020,
    0x0060, 0x004D, 0x0073, 0x0069, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068, 0x004D,
    0x0065, 0x0074, 0x0061, 0x0064, 0x0061, 0x0074, 0x0061, 0x0060, 0x0020, 0x0057,
    0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043, 0x006F, 0x006D, 0x0070,
    0x0061, 0x006E, 0x0079, 0x0060, 0x0020, 0x0049, 0x0053, 0x0020, 0x004E, 0x0055,
    0x004C, 0x004C, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0050, 0x0072,
    0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x003D, 0x0027, 0x0041,
    0x006C, 0x006C, 0x006F, 0x0077, 0x0052, 0x0065, 0x006D, 0x006F, 0x0076, 0x0061,
    0x006C, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_4DB1C561E20F: [u16; 57] = [
    0x0044u16, 0x0045, 0x004C, 0x0045, 0x0054, 0x0045, 0x0020, 0x0046, 0x0052, 0x004F,
    0x004D, 0x0020, 0x0060, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068, 0x0060, 0x0020,
    0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0046, 0x0069, 0x006C,
    0x0065, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x003F, 0x0020, 0x0041, 0x004E,
    0x0044, 0x0020, 0x0060, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063,
    0x0065, 0x0060, 0x0020, 0x003D, 0x0020, 0x003F, 0x0000,
];
pub static RUSTCONV_WSTR_5CB7F830ECF9: [u16; 113] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x0060, 0x0020,
    0x0028, 0x0060, 0x0044, 0x0069, 0x0073, 0x006B, 0x0049, 0x0064, 0x0060, 0x002C,
    0x0060, 0x004C, 0x0061, 0x0073, 0x0074, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065,
    0x006E, 0x0063, 0x0065, 0x0060, 0x002C, 0x0060, 0x0044, 0x0069, 0x0073, 0x006B,
    0x0050, 0x0072, 0x006F, 0x006D, 0x0070, 0x0074, 0x0060, 0x002C, 0x0060, 0x0043,
    0x0061, 0x0062, 0x0069, 0x006E, 0x0065, 0x0074, 0x0060, 0x002C, 0x0060, 0x0056,
    0x006F, 0x006C, 0x0075, 0x006D, 0x0065, 0x004C, 0x0061, 0x0062, 0x0065, 0x006C,
    0x0060, 0x002C, 0x0060, 0x0053, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0060,
    0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055, 0x0045, 0x0053, 0x0020, 0x0028,
    0x003F, 0x002C, 0x003F, 0x002C, 0x003F, 0x002C, 0x003F, 0x002C, 0x003F, 0x002C,
    0x003F, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_6D1579B9C364: [u16; 15] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_7C445E840EBC: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_7E97F921B117: [u16; 83] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0046, 0x0069, 0x006C, 0x0065, 0x0060,
    0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0053, 0x0065,
    0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x0020, 0x003E, 0x003D,
    0x0020, 0x003F, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0053, 0x0065,
    0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x0020, 0x003C, 0x003D,
    0x0020, 0x003F, 0x0020, 0x004F, 0x0052, 0x0044, 0x0045, 0x0052, 0x0020, 0x0042,
    0x0059, 0x0020, 0x0060, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063,
    0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_879DAA402051: [u16; 6] = [0x0050u16, 0x0041, 0x0054, 0x0043, 0x0048, 0x0000];
pub static RUSTCONV_WSTR_96A70C78F870: [u16; 64] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0053,
    0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x0020, 0x003C,
    0x003D, 0x0020, 0x003F, 0x0020, 0x004F, 0x0052, 0x0044, 0x0045, 0x0052, 0x0020,
    0x0042, 0x0059, 0x0020, 0x0060, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E,
    0x0063, 0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_ACD79EBCCD39: [u16; 63] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0046, 0x0069, 0x006C, 0x0065, 0x0060,
    0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0053, 0x0065,
    0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x0020, 0x003C, 0x003D,
    0x0020, 0x003F, 0x0020, 0x004F, 0x0052, 0x0044, 0x0045, 0x0052, 0x0020, 0x0042,
    0x0059, 0x0020, 0x0060, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063,
    0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_C2B4883531BF: [u16; 109] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068, 0x0060, 0x0020,
    0x0028, 0x0060, 0x0046, 0x0069, 0x006C, 0x0065, 0x005F, 0x0060, 0x002C, 0x0060,
    0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065, 0x0060, 0x002C,
    0x0060, 0x0050, 0x0061, 0x0074, 0x0063, 0x0068, 0x0053, 0x0069, 0x007A, 0x0065,
    0x0060, 0x002C, 0x0060, 0x0041, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075,
    0x0074, 0x0065, 0x0073, 0x0060, 0x002C, 0x0060, 0x0048, 0x0065, 0x0061, 0x0064,
    0x0065, 0x0072, 0x0060, 0x002C, 0x0060, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061,
    0x006D, 0x0052, 0x0065, 0x0066, 0x005F, 0x0060, 0x0029, 0x0020, 0x0056, 0x0041,
    0x004C, 0x0055, 0x0045, 0x0053, 0x0020, 0x0028, 0x003F, 0x002C, 0x003F, 0x002C,
    0x003F, 0x002C, 0x003F, 0x002C, 0x003F, 0x002C, 0x003F, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_CC9DCACA1FC1: [u16; 37] = [
    0x0044u16, 0x0045, 0x004C, 0x0045, 0x0054, 0x0045, 0x0020, 0x0046, 0x0052, 0x004F,
    0x004D, 0x0020, 0x0060, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x0060, 0x0020,
    0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0044, 0x0069, 0x0073,
    0x006B, 0x0049, 0x0064, 0x0060, 0x003D, 0x003F, 0x0000,
];
pub static RUSTCONV_WSTR_E4487ABF3A9E: [u16; 12] = [
    0x0055u16, 0x0070, 0x0067, 0x0072, 0x0061, 0x0064, 0x0065, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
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

static mut patch_media_query: [WCHAR; 93] = unsafe {
    ::core::mem::transmute::<
        [u8; 186],
        [WCHAR; 93],
    >(
        *b"S\0E\0L\0E\0C\0T\0 \0*\0 \0F\0R\0O\0M\0 \0`\0M\0e\0d\0i\0a\0`\0 \0W\0H\0E\0R\0E\0 \0`\0S\0o\0u\0r\0c\0e\0`\0 \0I\0S\0 \0N\0O\0T\0 \0N\0U\0L\0L\0 \0A\0N\0D\0 \0`\0C\0a\0b\0i\0n\0e\0t\0`\0 \0I\0S\0 \0N\0O\0T\0 \0N\0U\0L\0L\0 \0O\0R\0D\0E\0R\0 \0B\0Y\0 \0`\0D\0i\0s\0k\0I\0d\0`\0\0\0",
    )
};

// #define COBJMACROS: no Rust equivalent, omitted.
// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug-channel declaration macro, omitted.

#[repr(C)]
pub struct transform_desc {
    pub product_code_from: *mut WCHAR,
    pub product_code_to: *mut WCHAR,
    pub version_from: *mut WCHAR,
    pub version_to: *mut WCHAR,
    pub upgrade_code: *mut WCHAR,
}

#[repr(C)]
pub struct patch_offset {
    pub entry: list,
    pub name: *mut WCHAR,
    pub sequence: UINT,
}

#[repr(C)]
pub struct patch_offset_list {
    pub files: list,
    pub patches: list,
    pub count: UINT,
    pub min: UINT,
    pub max: UINT,
    pub offset_to_apply: UINT,
}

#[repr(C)]
pub struct patch_media {
    pub entry: list,
    pub disk_id: UINT,
    pub last_sequence: UINT,
    pub prompt: *mut WCHAR,
    pub cabinet: *mut WCHAR,
    pub volume: *mut WCHAR,
    pub source: *mut WCHAR,
}

unsafe extern "C" fn match_language(mut package: *mut MSIPACKAGE, mut langid: LANGID) -> BOOL {
    let mut i: UINT;

    if (*package).num_langids == 0 || langid == 0 {
        return (TRUE) as BOOL;
    }
    i = 0;
    while i < (*package).num_langids {
        if *(*package).langids.offset(i as isize) == langid {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn free_transform_desc(desc: *mut transform_desc) {
    free((*desc).product_code_from as *mut ::core::ffi::c_void);
    free((*desc).product_code_to as *mut ::core::ffi::c_void);
    free((*desc).version_from as *mut ::core::ffi::c_void);
    free((*desc).version_to as *mut ::core::ffi::c_void);
    free((*desc).upgrade_code as *mut ::core::ffi::c_void);
    free(desc as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn parse_transform_desc(str: *const WCHAR) -> *mut transform_desc {
    let mut ret: *mut transform_desc = core::ptr::null_mut();
    let mut p: *const WCHAR = str;
    let mut q: *const WCHAR = core::ptr::null();
    let mut len: UINT = 0;
    'error: {
        ret = calloc((1 as size_t) as _, (core::mem::size_of::<transform_desc>() as size_t) as _) as *mut transform_desc;
        if ret.is_null() {
            return core::ptr::null_mut();
        }

        q = wcschr(p as *const wchar_t, '}' as i32 as wchar_t) as *const WCHAR;
        if *p as ::core::ffi::c_int != '{' as i32 || q.is_null() {
            break 'error;
        }

        len = (q.offset_from(p) as ::core::ffi::c_longlong + 1 as ::core::ffi::c_longlong) as UINT;
        (*ret).product_code_from = malloc((len.wrapping_add(1 as UINT) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        if (*ret).product_code_from.is_null() {
            break 'error;
        }
        memcpy((*ret).product_code_from as *mut ::core::ffi::c_void, p as *const ::core::ffi::c_void, (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
        *(*ret).product_code_from.offset(len as isize) = 0 as WCHAR;

        p = q.offset(1 as isize);
        q = wcschr(p as *const wchar_t, ';' as i32 as wchar_t) as *const WCHAR;
        if q.is_null() {
            break 'error;
        }
        len = q.offset_from(p) as ::core::ffi::c_longlong as UINT;
        (*ret).version_from = malloc((len.wrapping_add(1 as UINT) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        if (*ret).version_from.is_null() {
            break 'error;
        }
        memcpy((*ret).version_from as *mut ::core::ffi::c_void, p as *const ::core::ffi::c_void, (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
        *(*ret).version_from.offset(len as isize) = 0 as WCHAR;

        p = q.offset(1 as isize);
        q = wcschr(p as *const wchar_t, '}' as i32 as wchar_t) as *const WCHAR;
        if *p as ::core::ffi::c_int != '{' as i32 || q.is_null() {
            break 'error;
        }

        len = (q.offset_from(p) as ::core::ffi::c_longlong + 1 as ::core::ffi::c_longlong) as UINT;
        (*ret).product_code_to = malloc((len.wrapping_add(1 as UINT) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        if (*ret).product_code_to.is_null() {
            break 'error;
        }
        memcpy((*ret).product_code_to as *mut ::core::ffi::c_void, p as *const ::core::ffi::c_void, (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
        *(*ret).product_code_to.offset(len as isize) = 0 as WCHAR;

        p = q.offset(1 as isize);
        q = wcschr(p as *const wchar_t, ';' as i32 as wchar_t) as *const WCHAR;
        if q.is_null() {
            break 'error;
        }
        len = q.offset_from(p) as ::core::ffi::c_longlong as UINT;
        (*ret).version_to = malloc((len.wrapping_add(1 as UINT) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        if (*ret).version_to.is_null() {
            break 'error;
        }
        memcpy((*ret).version_to as *mut ::core::ffi::c_void, p as *const ::core::ffi::c_void, (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
        *(*ret).version_to.offset(len as isize) = 0 as WCHAR;

        p = q.offset(1 as isize);
        q = wcschr(p as *const wchar_t, '}' as i32 as wchar_t) as *const WCHAR;
        if *p as ::core::ffi::c_int != '{' as i32 || q.is_null() {
            break 'error;
        }

        len = (q.offset_from(p) as ::core::ffi::c_longlong + 1 as ::core::ffi::c_longlong) as UINT;
        (*ret).upgrade_code = malloc((len.wrapping_add(1 as UINT) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        if (*ret).upgrade_code.is_null() {
            break 'error;
        }
        memcpy((*ret).upgrade_code as *mut ::core::ffi::c_void, p as *const ::core::ffi::c_void, (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t));
        *(*ret).upgrade_code.offset(len as isize) = 0 as WCHAR;

        return ret;
    }

    free_transform_desc(ret);
    return core::ptr::null_mut();
}

unsafe extern "C" fn check_transform_applicable(
    mut package: *mut MSIPACKAGE,
    mut transform: *mut IStorage,
) -> UINT {
    // Wine 2d239a69: the version flags only say WHICH parts to compare; the comparison
    // itself is NEWEQUALBASEVERSION.
    const supported_flags_versions: UINT = (MSITRANSFORM_VALIDATE_MAJORVERSION
        | MSITRANSFORM_VALIDATE_MINORVERSION
        | MSITRANSFORM_VALIDATE_UPDATEVERSION) as UINT;
    const supported_flags_comparison: UINT = MSITRANSFORM_VALIDATE_NEWEQUALBASEVERSION as UINT;
    const supported_flags: UINT = (MSITRANSFORM_VALIDATE_PRODUCT
        | MSITRANSFORM_VALIDATE_LANGUAGE
        | MSITRANSFORM_VALIDATE_PLATFORM
        | MSITRANSFORM_VALIDATE_UPGRADECODE) as UINT
        | supported_flags_comparison
        | supported_flags_versions;
    let mut si: *mut MSISUMMARYINFO = ::core::ptr::null_mut::<MSISUMMARYINFO>();
    let mut r: UINT = 0;
    let mut valid_flags: UINT = 0 as UINT;
    let mut wanted_flags: UINT = 0 as UINT;
    let mut template: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut product: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut p: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut desc: *mut transform_desc = ::core::ptr::null_mut::<transform_desc>();

    r = msi_get_suminfo(transform, 0 as UINT, core::ptr::addr_of_mut!(si));
    if r != (ERROR_SUCCESS as UINT) {
        WARN!("no summary information!\n");
        return r;
    }
    wanted_flags = msi_suminfo_get_int32(si, PID_CHARCOUNT as UINT) as UINT;
    // The validation flags are the HIGH word of PID_CHARCOUNT; the low word is the error
    // conditions. Masking with 0xffff validated against the wrong half (Wine 2d239a69).
    wanted_flags >>= 16;

    TRACE!("validation flags 0x%04x\n", wanted_flags);

    /* native is not validating platform */
    wanted_flags &= !(MSITRANSFORM_VALIDATE_PLATFORM as UINT);

    if (wanted_flags & !supported_flags) != 0 {
        FIXME!("unsupported validation flags 0x%04x\n", wanted_flags);
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED as UINT;
    }
    template = msi_suminfo_dup_string(si, PID_TEMPLATE as UINT);
    if template.is_null() {
        WARN!("no template property!\n");
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED as UINT;
    }
    TRACE!("template property: %s\n", debugstr_w(template));
    product = msi_get_suminfo_product(transform);
    if product.is_null() {
        WARN!("no product property!\n");
        free(template as *mut ::core::ffi::c_void);
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED as UINT;
    }
    TRACE!("product property: %s\n", debugstr_w(product));
    desc = parse_transform_desc(product);
    if desc.is_null() {
        free(template as *mut ::core::ffi::c_void);
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED as UINT;
    }
    free(product as *mut ::core::ffi::c_void);

    if wanted_flags & (MSITRANSFORM_VALIDATE_LANGUAGE as UINT) != 0 {
        if *template.offset(0 as isize) == 0
            || {
                p = wcschr(template, ';' as u16) as *mut WCHAR;
                !p.is_null()
                    && match_language(
                        package,
                        wcstol(
                            p.offset(1 as isize),
                            ::core::ptr::null_mut::<*mut u16>(),
                            10 as ::core::ffi::c_int,
                        ) as LANGID,
                    ) != 0
            }
        {
            valid_flags |= MSITRANSFORM_VALIDATE_LANGUAGE as UINT;
        }
    }
    if wanted_flags & (MSITRANSFORM_VALIDATE_PRODUCT as UINT) != 0 {
        let mut product_code_installed: *mut WCHAR =
            msi_dup_property((*package).db, RUSTCONV_WSTR_7C445E840EBC.as_ptr());

        if product_code_installed.is_null() {
            free(template as *mut ::core::ffi::c_void);
            free_transform_desc(desc);
            msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
            return ERROR_INSTALL_PACKAGE_INVALID as UINT;
        }
        if wcscmp((*desc).product_code_from, product_code_installed) == 0 {
            valid_flags |= MSITRANSFORM_VALIDATE_PRODUCT as UINT;
        }
        free(product_code_installed as *mut ::core::ffi::c_void);
    }
    free(template as *mut ::core::ffi::c_void);
    valid_flags |= wanted_flags & supported_flags_versions;
    if (wanted_flags & supported_flags_comparison) != 0 && (wanted_flags & supported_flags_versions) != 0 {
        let product_version_installed: *mut WCHAR =
            msi_dup_property((*package).db, RUSTCONV_WSTR_6D1579B9C364.as_ptr());
        let mut major_installed: DWORD = 0;
        let mut minor_installed: DWORD = 0;
        let mut major: DWORD = 0;
        let mut minor: DWORD = 0;

        if product_version_installed.is_null() {
            free_transform_desc(desc);
            msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
            return ERROR_INSTALL_PACKAGE_INVALID as UINT;
        }
        msi_parse_version_string(
            product_version_installed as LPCWSTR,
            core::ptr::addr_of_mut!(major_installed),
            core::ptr::addr_of_mut!(minor_installed),
        );
        msi_parse_version_string(
            (*desc).version_from as LPCWSTR,
            core::ptr::addr_of_mut!(major),
            core::ptr::addr_of_mut!(minor),
        );

        let equal = if wanted_flags & (MSITRANSFORM_VALIDATE_UPDATEVERSION as UINT) != 0 {
            major_installed == major && (minor_installed >> 16) == (minor >> 16)
        } else if wanted_flags & (MSITRANSFORM_VALIDATE_MINORVERSION as UINT) != 0 {
            major_installed == major
        } else {
            (major_installed >> 16) == (major >> 16)
        };
        if equal {
            valid_flags |= supported_flags_comparison;
        }
        free(product_version_installed as *mut ::core::ffi::c_void);
    } else {
        /* No version validation required, so the version equality condition should be true. */
        valid_flags |= supported_flags_comparison;
    }
    if wanted_flags & (MSITRANSFORM_VALIDATE_UPGRADECODE as UINT) != 0 {
        let mut upgrade_code_installed: *mut WCHAR =
            msi_dup_property((*package).db, RUSTCONV_WSTR_E4487ABF3A9E.as_ptr());

        if upgrade_code_installed.is_null() {
            free_transform_desc(desc);
            msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
            return ERROR_INSTALL_PACKAGE_INVALID as UINT;
        }
        if wcscmp((*desc).upgrade_code, upgrade_code_installed) == 0 {
            valid_flags |= MSITRANSFORM_VALIDATE_UPGRADECODE as UINT;
        }
        free(upgrade_code_installed as *mut ::core::ffi::c_void);
    }

    free_transform_desc(desc);
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    if (valid_flags & wanted_flags) != wanted_flags {
        TRACE!("wanted_flags=0x%04x, but valid_flags=0x%04x\n", wanted_flags, valid_flags);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    TRACE!("applicable transform\n");
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn apply_substorage_transform(
    mut package: *mut MSIPACKAGE,
    mut patch_db: *mut MSIDATABASE,
    mut name: LPCWSTR,
) -> UINT {
    let mut ret: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut stg: *mut IStorage = core::ptr::null_mut();
    let mut r: HRESULT = 0;

    TRACE!(
        "%p %s\n",
        package,
        debugstr_w(name as *const WCHAR)
    );

    // check before stepping past it, so the message shows the whole name (Wine 689e35cb)
    if *name != ':' as u16 {
        ERR!(
            "expected a colon in %s\n",
            debugstr_w(name as *const WCHAR)
        );
        return ERROR_FUNCTION_FAILED as UINT;
    }
    name = name.offset(1);
    r = IStorage_OpenStorage(
        (*patch_db).storage,
        name as LPCOLESTR,
        core::ptr::null_mut(),
        STGM_SHARE_EXCLUSIVE as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        core::ptr::addr_of_mut!(stg),
    );
    if r >= 0 {
        ret = check_transform_applicable(package, stg) as UINT;
        if ret == ERROR_SUCCESS as UINT {
            msi_table_apply_transform(
                (*package).db,
                stg,
                MSITRANSFORM_ERROR_VIEWTRANSFORM as core::ffi::c_int,
            );
            msi_table_apply_transform(
                (*package).db,
                stg,
                0 as core::ffi::c_int,
            );
        } else {
            TRACE!(
                "substorage transform %s wasn't applicable\n",
                debugstr_w(name as *const WCHAR)
            );
        }
        IStorage_Release(stg);
    } else {
        ERR!(
            "failed to open substorage %s\n",
            debugstr_w(name as *const WCHAR)
        );
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_check_patch_applicable(package: *mut MSIPACKAGE, si: *mut MSISUMMARYINFO) -> UINT {
    let mut guid_list: LPWSTR = core::ptr::null_mut();
    let mut guids: *mut LPWSTR = core::ptr::null_mut();
    let mut product_code: LPWSTR = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut ret: UINT = ERROR_FUNCTION_FAILED as UINT;

    product_code = msi_dup_property((*package).db, RUSTCONV_WSTR_7C445E840EBC.as_ptr()) as LPWSTR;
    if product_code.is_null() {
        /* FIXME: the property ProductCode should be written into the DB somewhere */
        ERR!("no product code to check\n");
        return ERROR_SUCCESS as UINT;
    }
    guid_list = msi_suminfo_dup_string(si, PID_TEMPLATE as UINT) as LPWSTR;
    guids = msi_split_string(guid_list as *const WCHAR, ';' as WCHAR) as *mut LPWSTR;
    // no template string splits to NULL (Wine 73a0a806)
    if !guids.is_null() {
        i = 0 as UINT;
        while !(*guids.offset(i as isize)).is_null() && ret != ERROR_SUCCESS as UINT {
            if wcscmp(
                *guids.offset(i as isize) as *const WCHAR,
                product_code as *const WCHAR,
            ) == 0
            {
                ret = ERROR_SUCCESS as UINT;
            }
            i = i.wrapping_add(1);
        }
        free(guids as *mut core::ffi::c_void);
    }
    free(guid_list as *mut core::ffi::c_void);
    free(product_code as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn parse_patch_summary(
    mut si: *mut MSISUMMARYINFO,
    mut patch: *mut *mut MSIPATCHINFO,
) -> UINT {
    let mut pi: *mut MSIPATCHINFO = ::core::ptr::null_mut::<MSIPATCHINFO>();
    let mut r: UINT = ERROR_SUCCESS as UINT;
    let mut p: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    pi = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<MSIPATCHINFO>() as size_t) as _,
    ) as *mut MSIPATCHINFO;
    if pi.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    (*pi).patchcode = msi_suminfo_dup_string(si, PID_REVNUMBER as UINT) as LPWSTR;
    if (*pi).patchcode.is_null() {
        free(pi as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    p = (*pi).patchcode as *mut WCHAR;
    if *p as ::core::ffi::c_int != '{' as i32 {
        free((*pi).patchcode as *mut ::core::ffi::c_void);
        free(pi as *mut ::core::ffi::c_void);
        return ERROR_PATCH_PACKAGE_INVALID as UINT;
    }
    p = wcschr(
        p.offset(1 as isize),
        '}' as i32 as wchar_t,
    ) as *mut WCHAR;
    if p.is_null() {
        free((*pi).patchcode as *mut ::core::ffi::c_void);
        free(pi as *mut ::core::ffi::c_void);
        return ERROR_PATCH_PACKAGE_INVALID as UINT;
    }
    if *p.offset(1 as isize) != 0 {
        WINE_FIXME!("patch obsoletes %s\n", debugstr_w(p.offset(1 as ::core::ffi::c_int as isize)));
        *p.offset(1 as isize) = 0 as WCHAR;
    }
    WINE_TRACE!("patch code %s\n", debugstr_w((*pi).patchcode as *const WCHAR));
    if !(*pi).products.is_null() || {
        (*pi).products = msi_suminfo_dup_string(si, PID_TEMPLATE as UINT) as LPWSTR;
        (*pi).products.is_null()
    } {
        // placeholder branch removed below
    }
    if (*pi).products.is_null() {
        free((*pi).patchcode as *mut ::core::ffi::c_void);
        free(pi as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    (*pi).transforms = msi_suminfo_dup_string(si, PID_LASTAUTHOR as UINT) as LPWSTR;
    if (*pi).transforms.is_null() {
        free((*pi).patchcode as *mut ::core::ffi::c_void);
        free((*pi).products as *mut ::core::ffi::c_void);
        free(pi as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    *patch = pi;
    return r;
}

unsafe extern "C" fn patch_set_media_source_prop(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut property: *const WCHAR = core::ptr::null();
    let mut patch: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT;

    r = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_1FE8012D58A6.as_ptr(), &raw mut view);
    if r != ERROR_SUCCESS {
        return r;
    }

    'done: {
        r = MSI_ViewExecute(view, core::ptr::null_mut());
        if r != ERROR_SUCCESS {
            break 'done;
        }

        if MSI_ViewFetch(view, &raw mut rec) == ERROR_SUCCESS {
            property = MSI_RecordGetString(rec, 1);
            patch = msi_dup_property((*package).db, RUSTCONV_WSTR_879DAA402051.as_ptr());
            msi_set_property(
                (*package).db,
                property,
                patch,
                -(1 as ::core::ffi::c_int),
            );
            free(patch as *mut ::core::ffi::c_void);
            msiobj_release(&raw mut (*rec).hdr);
        }
    }

    msiobj_release(&raw mut (*view).hdr);
    return r;
}

unsafe extern "C" fn patch_offset_list_create() -> *mut patch_offset_list {
    let mut pos: *mut patch_offset_list =
        malloc(::core::mem::size_of::<patch_offset_list>() as size_t) as *mut patch_offset_list;
    list_init(core::ptr::addr_of_mut!((*pos).files));
    list_init(core::ptr::addr_of_mut!((*pos).patches));
    (*pos).max = 0 as UINT;
    (*pos).count = (*pos).max;
    (*pos).min = 999999 as UINT;
    return pos;
}

unsafe extern "C" fn patch_offset_list_free(pos: *mut patch_offset_list) {
    let mut po: *mut patch_offset = core::ptr::null_mut::<patch_offset>();
    let mut po2: *mut patch_offset = core::ptr::null_mut::<patch_offset>();
    po = ((*pos).files.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    po2 = ((*po).entry.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    while core::ptr::addr_of_mut!((*po).entry) != core::ptr::addr_of_mut!((*pos).files) {
        free((*po).name as *mut core::ffi::c_void);
        free(po as *mut core::ffi::c_void);
        po = po2;
        po2 = ((*po).entry.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    }
    po = ((*pos).patches.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    po2 = ((*po).entry.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    while core::ptr::addr_of_mut!((*po).entry) != core::ptr::addr_of_mut!((*pos).patches) {
        free((*po).name as *mut core::ffi::c_void);
        free(po as *mut core::ffi::c_void);
        po = po2;
        po2 = ((*po).entry.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    }
    free(pos as *mut core::ffi::c_void);
}

unsafe extern "C" fn patch_offset_get_filepatches(
    db: *mut MSIDATABASE,
    last_sequence: UINT,
    pos: *mut patch_offset_list,
) {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT;

    r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_96A70C78F870.as_ptr(), core::ptr::addr_of_mut!(view));
    if r != ERROR_SUCCESS {
        return;
    }

    rec = MSI_CreateRecord(1);
    MSI_RecordSetInteger(rec, 1, (last_sequence) as i32);

    r = MSI_ViewExecute(view, rec);
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    if r != ERROR_SUCCESS {
        return;
    }

    while MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec)) == ERROR_SUCCESS {
        let po: *mut patch_offset =
            malloc(core::mem::size_of::<patch_offset>() as size_t) as *mut patch_offset;

        (*po).name = msi_dup_record_field(rec, 1);
        (*po).sequence = (MSI_RecordGetInteger(rec, 2)) as u32;
        (*pos).min = min!((*pos).min, (*po).sequence);
        (*pos).max = max!((*pos).max, (*po).sequence);
        list_add_tail(
            core::ptr::addr_of_mut!((*pos).patches),
            core::ptr::addr_of_mut!((*po).entry),
        );
        (*pos).count += 1;

        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
}

unsafe extern "C" fn patch_offset_get_files(
    db: *mut MSIDATABASE,
    last_sequence: UINT,
    pos: *mut patch_offset_list,
) {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT;

    r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_ACD79EBCCD39.as_ptr(), core::ptr::addr_of_mut!(view));
    if r != ERROR_SUCCESS as UINT {
        return;
    }

    rec = MSI_CreateRecord(1 as UINT);
    MSI_RecordSetInteger(rec, 1 as UINT, last_sequence as core::ffi::c_int);

    r = MSI_ViewExecute(view, rec);
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    if r != ERROR_SUCCESS as UINT {
        return;
    }

    while MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec)) == ERROR_SUCCESS as UINT {
        let mut attributes: UINT = MSI_RecordGetInteger(rec, 7 as UINT) as UINT;
        if attributes & msidbFileAttributesPatchAdded as core::ffi::c_int as UINT != 0 {
            let mut po: *mut patch_offset =
                malloc(core::mem::size_of::<patch_offset>() as size_t) as *mut patch_offset;

            (*po).name = msi_dup_record_field(rec, 1 as INT);
            (*po).sequence = MSI_RecordGetInteger(rec, 8 as UINT) as UINT;
            (*pos).min = min!((*pos).min, (*po).sequence);
            (*pos).max = max!((*pos).max, (*po).sequence);
            list_add_tail(
                core::ptr::addr_of_mut!((*pos).files),
                core::ptr::addr_of_mut!((*po).entry),
            );
            (*pos).count = (*pos).count.wrapping_add(1);
        }
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
}

unsafe extern "C" fn patch_update_file_sequence(
    mut db: *mut MSIDATABASE,
    mut pos: *const patch_offset_list,
    mut view: *mut MSIQUERY,
    mut rec: *mut MSIRECORD,
) -> UINT {
    let mut po: *mut patch_offset = core::ptr::null_mut();
    let file: *const WCHAR = MSI_RecordGetString(rec, 1);
    let mut r: UINT = ERROR_SUCCESS;
    let mut seq: UINT = (MSI_RecordGetInteger(rec, 8)) as UINT;

    po = ((*pos).files.next as *mut u8)
        .offset(-(core::mem::offset_of!(patch_offset, entry) as isize)) as *mut patch_offset;
    while core::ptr::addr_of_mut!((*po).entry) != core::ptr::addr_of!((*pos).files) as *mut list {
        if wcsicmp(file, (*po).name) == 0 {
            MSI_RecordSetInteger(
                rec,
                8,
                seq.wrapping_add((*pos).offset_to_apply) as core::ffi::c_int,
            );
            r = MSI_ViewModify(view, MSIMODIFY_UPDATE, rec);
            if r != ERROR_SUCCESS {
                ERR!(
                    "Failed to update offset for file %s (%u)\n",
                    debugstr_w(file),
                    r
                );
            }
            break;
        } else {
            po = ((*po).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(patch_offset, entry) as isize))
                as *mut patch_offset;
        }
    }
    return r;
}
unsafe extern "C" fn patch_update_filepatch_sequence(db: *mut MSIDATABASE, pos: *const patch_offset_list, view: *mut MSIQUERY, rec: *mut MSIRECORD) -> UINT {
    let mut po: *mut patch_offset = core::ptr::null_mut();
    let file: *const WCHAR = MSI_RecordGetString(rec, 1);
    let mut r: UINT = ERROR_SUCCESS;
    let seq: UINT = (MSI_RecordGetInteger(rec, 2)) as UINT;

    po = ((*pos).patches.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
    while core::ptr::addr_of_mut!((*po).entry) != (core::ptr::addr_of!((*pos).patches) as *mut list) {
        if seq == (*po).sequence && wcsicmp(file, (*po).name) == 0 {
            let mut delete_view: *mut MSIQUERY = core::ptr::null_mut();
            let mut insert_view: *mut MSIQUERY = core::ptr::null_mut();
            let mut rec2: *mut MSIRECORD = core::ptr::null_mut();

            r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_4DB1C561E20F.as_ptr(), core::ptr::addr_of_mut!(delete_view));
            if r != ERROR_SUCCESS {
                return r;
            }

            rec2 = MSI_CreateRecord(2);
            MSI_RecordSetStringW(rec2, 1, (*po).name);
            MSI_RecordSetInteger(rec2, 2, ((*po).sequence) as i32);
            r = MSI_ViewExecute(delete_view, rec2);
            msiobj_release(core::ptr::addr_of_mut!((*delete_view).hdr));
            msiobj_release(core::ptr::addr_of_mut!((*rec2).hdr));
            if r != ERROR_SUCCESS {
                return r;
            }

            r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_C2B4883531BF.as_ptr(), core::ptr::addr_of_mut!(insert_view));
            if r != ERROR_SUCCESS {
                return r;
            }

            MSI_RecordSetInteger(rec, 2, ((*po).sequence.wrapping_add((*pos).offset_to_apply)) as i32);

            r = MSI_ViewExecute(insert_view, rec);
            msiobj_release(core::ptr::addr_of_mut!((*insert_view).hdr));
            if r != ERROR_SUCCESS {
                ERR!("Failed to update offset for filepatch %s (%u)\n", debugstr_w(file), r);
            }
            break;
        } else {
            po = ((*po).entry.next as *mut u8).sub(core::mem::offset_of!(patch_offset, entry)) as *mut patch_offset;
        }
    }
    return r;
}

unsafe extern "C" fn patch_offset_modify_db(db: *mut MSIDATABASE, pos: *mut patch_offset_list) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut min: UINT = (*pos).min;
    let mut max: UINT = (*pos).max;
    let mut r_fetch: UINT = 0;

    'done: {
        r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_7E97F921B117.as_ptr(), &raw mut view);
        if r != ERROR_SUCCESS {
            return ERROR_SUCCESS;
        }

        rec = MSI_CreateRecord(2);
        MSI_RecordSetInteger(rec, 1, (min) as i32);
        MSI_RecordSetInteger(rec, 2, (max) as i32);

        r = MSI_ViewExecute(view, rec);
        msiobj_release(&raw mut (*rec).hdr);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        loop {
            r_fetch = MSI_ViewFetch(view, &raw mut rec);
            if !(r_fetch == ERROR_SUCCESS) {
                break;
            }
            r = patch_update_file_sequence(db, pos, view, rec);
            msiobj_release(&raw mut (*rec).hdr);
            if r != ERROR_SUCCESS {
                break 'done;
            }
        }
        msiobj_release(&raw mut (*view).hdr);

        r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_2C4D3EB0D6A4.as_ptr(), &raw mut view);
        if r != ERROR_SUCCESS {
            return ERROR_SUCCESS;
        }

        rec = MSI_CreateRecord(2);
        MSI_RecordSetInteger(rec, 1, (min) as i32);
        MSI_RecordSetInteger(rec, 2, (max) as i32);

        r = MSI_ViewExecute(view, rec);
        msiobj_release(&raw mut (*rec).hdr);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        loop {
            r_fetch = MSI_ViewFetch(view, &raw mut rec);
            if !(r_fetch == ERROR_SUCCESS) {
                break;
            }
            r = patch_update_filepatch_sequence(db, pos, view, rec);
            msiobj_release(&raw mut (*rec).hdr);
            if r != ERROR_SUCCESS {
                break 'done;
            }
        }
    }

    msiobj_release(&raw mut (*view).hdr);
    return r;
}

unsafe extern "C" fn patch_add_media(
    mut package: *mut MSIPACKAGE,
    mut storage: *mut IStorage,
    mut patch: *mut MSIPATCHINFO,
) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT;
    let mut disk_id: UINT;
    let mut media_list: list = list {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
    };
    let mut media: *mut patch_media = core::ptr::null_mut();
    let mut next: *mut patch_media = core::ptr::null_mut();

    r = MSI_DatabaseOpenViewW(
        (*package).db,
        &raw const patch_media_query as LPCWSTR,
        &raw mut view,
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSI_ViewExecute(view, core::ptr::null_mut());
    if r != ERROR_SUCCESS {
        msiobj_release(&raw mut (*view).hdr);
        return r;
    }
    list_init(&raw mut media_list);

    'done: {
        while MSI_ViewFetch(view, &raw mut rec) == ERROR_SUCCESS {
            disk_id = MSI_RecordGetInteger(rec, 1) as UINT;

            if disk_id >= MSI_INITIAL_MEDIA_TRANSFORM_DISKID {
                msiobj_release(&raw mut (*rec).hdr);
                continue;
            }
            media = malloc(core::mem::size_of::<patch_media>() as size_t)
                as *mut patch_media;
            if media.is_null() {
                msiobj_release(&raw mut (*rec).hdr);
                break 'done;
            }
            (*media).disk_id = disk_id;
            (*media).last_sequence = MSI_RecordGetInteger(rec, 2) as UINT;
            (*media).prompt = msi_dup_record_field(rec, 3);
            (*media).cabinet = msi_dup_record_field(rec, 4);
            (*media).volume = msi_dup_record_field(rec, 5);
            (*media).source = msi_dup_record_field(rec, 6);

            list_add_tail(&raw mut media_list, &raw mut (*media).entry);
            msiobj_release(&raw mut (*rec).hdr);
        }

        // LIST_FOR_EACH_ENTRY( media, &media_list, struct patch_media, entry )
        media = (media_list.next as *mut u8).offset(
            -(core::mem::offset_of!(patch_media, entry) as isize),
        ) as *mut patch_media;
        while core::ptr::addr_of_mut!((*media).entry) != core::ptr::addr_of_mut!(media_list) {
            let mut delete_view: *mut MSIQUERY = core::ptr::null_mut();
            let mut insert_view: *mut MSIQUERY = core::ptr::null_mut();

            r = MSI_DatabaseOpenViewW(
                (*package).db,
                RUSTCONV_WSTR_CC9DCACA1FC1.as_ptr(),
                &raw mut delete_view,
            );
            if r != ERROR_SUCCESS {
                break 'done;
            }

            rec = MSI_CreateRecord(1);
            MSI_RecordSetInteger(rec, 1, (*media).disk_id as core::ffi::c_int);

            r = MSI_ViewExecute(delete_view, rec);
            msiobj_release(&raw mut (*delete_view).hdr);
            msiobj_release(&raw mut (*rec).hdr);
            if r != ERROR_SUCCESS {
                break 'done;
            }

            r = MSI_DatabaseOpenViewW(
                (*package).db,
                RUSTCONV_WSTR_5CB7F830ECF9.as_ptr(),
                &raw mut insert_view,
            );
            if r != ERROR_SUCCESS {
                break 'done;
            }

            disk_id = (*(*package).db).media_transform_disk_id;

            rec = MSI_CreateRecord(6);
            MSI_RecordSetInteger(rec, 1, disk_id as core::ffi::c_int);
            MSI_RecordSetInteger(
                rec,
                2,
                (*media).last_sequence as core::ffi::c_int,
            );
            MSI_RecordSetStringW(rec, 3, (*media).prompt as LPCWSTR);
            MSI_RecordSetStringW(rec, 4, (*media).cabinet as LPCWSTR);
            MSI_RecordSetStringW(rec, 5, (*media).volume as LPCWSTR);
            MSI_RecordSetStringW(rec, 6, (*media).source as LPCWSTR);

            r = MSI_ViewExecute(insert_view, rec);
            msiobj_release(&raw mut (*insert_view).hdr);
            msiobj_release(&raw mut (*rec).hdr);
            if r != ERROR_SUCCESS {
                break 'done;
            }

            r = msi_add_cabinet_stream(package, disk_id, storage, (*media).cabinet);
            if r != ERROR_SUCCESS {
                ERR!("failed to add cabinet stream %u\n", r);
            } else {
                (*patch).disk_id = disk_id;
                (*(*package).db).media_transform_disk_id =
                    (*(*package).db).media_transform_disk_id.wrapping_add(1);
            }

            media = ((*media).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(patch_media, entry) as isize),
            ) as *mut patch_media;
        }
    }

    // done:
    msiobj_release(&raw mut (*view).hdr);
    // LIST_FOR_EACH_ENTRY_SAFE( media, next, &media_list, struct patch_media, entry )
    media = (media_list.next as *mut u8).offset(
        -(core::mem::offset_of!(patch_media, entry) as isize),
    ) as *mut patch_media;
    next = ((*media).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(patch_media, entry) as isize),
    ) as *mut patch_media;
    while core::ptr::addr_of_mut!((*media).entry) != core::ptr::addr_of_mut!(media_list) {
        list_remove(&raw mut (*media).entry);
        free((*media).prompt as *mut core::ffi::c_void);
        free((*media).cabinet as *mut core::ffi::c_void);
        free((*media).volume as *mut core::ffi::c_void);
        free((*media).source as *mut core::ffi::c_void);
        free(media as *mut core::ffi::c_void);
        media = next;
        next = ((*media).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(patch_media, entry) as isize),
        ) as *mut patch_media;
    }
    return r;
}

unsafe extern "C" fn patch_set_offsets(mut db: *mut MSIDATABASE, mut patch: *mut MSIPATCHINFO) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut r: UINT = 0;

    r = MSI_DatabaseOpenViewW(db, core::ptr::addr_of!(patch_media_query) as LPCWSTR, core::ptr::addr_of_mut!(view));
    if r != ERROR_SUCCESS {
        return r;
    }

    'done: {
        r = MSI_ViewExecute(view, core::ptr::null_mut::<MSIRECORD>());
        if r != ERROR_SUCCESS {
            break 'done;
        }

        while MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec)) == ERROR_SUCCESS {
            let mut offset: UINT = 0;
            let mut last_sequence: UINT = MSI_RecordGetInteger(rec, 2) as UINT;
            let mut pos: *mut patch_offset_list = core::ptr::null_mut::<patch_offset_list>();

            /* FIXME: set/check Source field instead? */
            if last_sequence >= MSI_INITIAL_MEDIA_TRANSFORM_OFFSET as UINT {
                msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
                continue;
            }
            pos = patch_offset_list_create();
            patch_offset_get_files(db, last_sequence, pos);
            patch_offset_get_filepatches(db, last_sequence, pos);

            offset = (*db).media_transform_offset.wrapping_sub((*pos).min);
            last_sequence = offset.wrapping_add((*pos).max);

            last_sequence = last_sequence.wrapping_add((*pos).min);
            (*pos).offset_to_apply = offset;
            if (*pos).count != 0 {
                r = patch_offset_modify_db(db, pos);
                if r != ERROR_SUCCESS {
                    ERR!("Failed to set offsets, expect breakage (%u)\n", r);
                }
            }
            MSI_RecordSetInteger(rec, 2, (last_sequence) as i32);
            r = MSI_ViewModify(view, MSIMODIFY_UPDATE, rec);
            if r != ERROR_SUCCESS {
                ERR!("Failed to update Media table entry, expect breakage (%u)\n", r);
            }

            (*db).media_transform_offset = last_sequence.wrapping_add(1 as UINT);

            patch_offset_list_free(pos);
            msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        }
    }

    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return r;
}

unsafe extern "C" fn is_uninstallable(db: *mut MSIDATABASE) -> DWORD {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: DWORD = 0;

    if MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_4586D0FBF6E8.as_ptr(), core::ptr::addr_of_mut!(view)) != ERROR_SUCCESS {
        return 0;
    }
    if MSI_ViewExecute(view, core::ptr::null_mut()) != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return 0;
    }

    if MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec)) == ERROR_SUCCESS {
        let value: *const WCHAR = MSI_RecordGetString(rec, 1);
        if !value.is_null() {
            ret = wcstol(value, core::ptr::null_mut(), 10) as DWORD;
        }
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }

    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return ret;
}

unsafe extern "C" fn apply_patch_db(
    mut package: *mut MSIPACKAGE,
    mut patch_db: *mut MSIDATABASE,
    mut patch: *mut MSIPATCHINFO,
) -> UINT {
    let mut i: UINT = 0;
    let mut r: UINT = ERROR_SUCCESS;
    let mut substorage: *mut *mut WCHAR = core::ptr::null_mut::<*mut WCHAR>();
    substorage = msi_split_string((*patch).transforms as *const WCHAR, ';' as i32 as WCHAR);
    while !substorage.is_null()
        && !(*substorage.offset(i as isize)).is_null()
        && r == ERROR_SUCCESS
    {
        r = apply_substorage_transform(
            package,
            patch_db,
            *substorage.offset(i as isize) as LPCWSTR,
        );
        if r == ERROR_SUCCESS {
            r = patch_set_offsets((*package).db, patch);
            if r == ERROR_SUCCESS {
                r = patch_add_media(package, (*patch_db).storage, patch);
            }
        }
        i = i.wrapping_add(1);
    }
    free(substorage as *mut core::ffi::c_void);
    if r != ERROR_SUCCESS {
        return r;
    }

    r = patch_set_media_source_prop(package);
    if r != ERROR_SUCCESS {
        return r;
    }

    (*patch).uninstallable = is_uninstallable(patch_db);
    (*patch).state = MSIPATCHSTATE_APPLIED;
    list_add_tail(&raw mut (*package).patches, &raw mut (*patch).entry);
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_free_patchinfo(patch: *mut MSIPATCHINFO) {
    free((*patch).patchcode as *mut core::ffi::c_void);
    free((*patch).products as *mut core::ffi::c_void);
    free((*patch).transforms as *mut core::ffi::c_void);
    free((*patch).filename as *mut core::ffi::c_void);
    free((*patch).localfile as *mut core::ffi::c_void);
    free(patch as *mut core::ffi::c_void);
}

unsafe extern "C" fn apply_patch_package(package: *mut MSIPACKAGE, file: *const WCHAR) -> UINT {
    let mut patch_db: *mut MSIDATABASE = core::ptr::null_mut();
    let mut localfile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut patch: *mut MSIPATCHINFO = core::ptr::null_mut();
    let mut r: UINT = 0;

    r = MSI_OpenDatabaseW(file, (MSIDBOPEN_READONLY).wrapping_add((MSIDBOPEN_PATCHFILE) as usize), core::ptr::addr_of_mut!(patch_db));
    if r != ERROR_SUCCESS {
        ERR!("failed to open patch collection %s\n", debugstr_w(file));
        return r;
    }
    r = msi_get_suminfo((*patch_db).storage, 0, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*patch_db).hdr));
        return r;
    }
    r = msi_check_patch_applicable(package, si);
    'done: {
        if r != ERROR_SUCCESS {
            r = ERROR_SUCCESS;
            break 'done;
        }
        r = parse_patch_summary(si, core::ptr::addr_of_mut!(patch));
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = msi_create_empty_local_file(core::ptr::addr_of_mut!(localfile) as LPWSTR, RUSTCONV_WSTR_15F217C975D3.as_ptr());
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = ERROR_OUTOFMEMORY;
        (*patch).registered = (FALSE as i32);
        (*patch).filename = wcsdup(file) as LPWSTR;
        if (*patch).filename.is_null() {
            break 'done;
        }
        (*patch).localfile = wcsdup(core::ptr::addr_of_mut!(localfile) as *mut WCHAR) as LPWSTR;
        if (*patch).localfile.is_null() {
            break 'done;
        }

        r = apply_patch_db(package, patch_db, patch);
        if r != ERROR_SUCCESS {
            WARN!("patch failed to apply %u\n", r);
        }
    }
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*patch_db).hdr));
    if !patch.is_null() && r != ERROR_SUCCESS {
        DeleteFileW((*patch).localfile as LPCWSTR);
        msi_free_patchinfo(patch);
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_apply_patches(package: *mut MSIPACKAGE) -> UINT {
    let mut patch_list: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut patches: *mut LPWSTR = ::core::ptr::null_mut::<LPWSTR>();
    let mut i: UINT = 0;
    let mut r: UINT = ERROR_SUCCESS;

    patch_list = msi_dup_property((*package).db, RUSTCONV_WSTR_879DAA402051.as_ptr()) as LPWSTR;

    patches = msi_split_string(patch_list as *const WCHAR, ';' as WCHAR) as *mut LPWSTR;
    i = 0;
    while !patches.is_null()
        && !(*patches.offset(i as isize)).is_null()
        && r == ERROR_SUCCESS
    {
        r = apply_patch_package(package, *patches.offset(i as isize) as *const WCHAR);
        i = i.wrapping_add(1);
    }

    free(patches as *mut ::core::ffi::c_void);
    free(patch_list as *mut ::core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_apply_transforms(mut package: *mut MSIPACKAGE) -> UINT {
    let mut xform_list: LPWSTR = core::ptr::null_mut();
    let mut xforms: *mut LPWSTR = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut r: UINT = ERROR_SUCCESS as UINT;

    xform_list = msi_dup_property((*package).db, RUSTCONV_WSTR_21B51C2F69D8.as_ptr()) as LPWSTR;
    xforms = msi_split_string(xform_list as *const WCHAR, ';' as WCHAR) as *mut LPWSTR;

    i = 0 as UINT;
    while !xforms.is_null()
        && !(*xforms.offset(i as isize)).is_null()
        && r == ERROR_SUCCESS as UINT
    {
        if *(*xforms.offset(i as isize)).offset(0 as isize) as i32 == ':' as i32 {
            r = apply_substorage_transform(
                package,
                (*package).db,
                *xforms.offset(i as isize) as LPCWSTR,
            );
        } else {
            let mut transform: *mut WCHAR = core::ptr::null_mut();
            if PathIsRelativeW(*xforms.offset(i as isize) as LPCWSTR) == 0 {
                transform = *xforms.offset(i as isize) as *mut WCHAR;
            } else {
                let mut p: *mut WCHAR = wcsrchr(
                    (*package).PackagePath as *const WCHAR,
                    '\\' as WCHAR,
                ) as *mut WCHAR;
                let mut len: DWORD = (p.offset_from((*package).PackagePath) as isize
                    + 1 as isize) as DWORD;

                transform = malloc(
                    ((len as usize
                        + wcslen(*xforms.offset(i as isize) as *const WCHAR) as usize
                        + 1 as usize)
                        * core::mem::size_of::<WCHAR>()),
                ) as *mut WCHAR;
                if transform.is_null() {
                    free(xforms as *mut core::ffi::c_void);
                    free(xform_list as *mut core::ffi::c_void);
                    return ERROR_OUTOFMEMORY as UINT;
                }
                memcpy(
                    transform as *mut core::ffi::c_void,
                    (*package).PackagePath as *const core::ffi::c_void,
                    (len as usize) * core::mem::size_of::<WCHAR>(),
                );
                memcpy(
                    transform.offset(len as isize) as *mut core::ffi::c_void,
                    *xforms.offset(i as isize) as *const core::ffi::c_void,
                    (lstrlenW(*xforms.offset(i as isize) as LPCWSTR) as usize
                        + 1 as usize)
                        * core::mem::size_of::<WCHAR>(),
                );
            }
            r = MSI_DatabaseApplyTransformW(
                (*package).db,
                transform as LPCWSTR,
                0 as i32,
            );
            if transform != *xforms.offset(i as isize) as *mut WCHAR {
                free(transform as *mut core::ffi::c_void);
            }
        }
        i = i.wrapping_add(1);
    }
    free(xforms as *mut core::ffi::c_void);
    free(xform_list as *mut core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_apply_registered_patch(package: *mut MSIPACKAGE, patch_code: LPCWSTR) -> UINT {
    let mut r: UINT;
    let mut len: DWORD;
    let mut patch_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut patch_db: *mut MSIDATABASE = core::ptr::null_mut();
    let mut patch_info: *mut MSIPATCHINFO = core::ptr::null_mut();
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();

    len = ARRAY_SIZE!(patch_file) as DWORD;
    r = MsiGetPatchInfoExW(
        patch_code,
        (*package).ProductCode as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        (*package).Context,
        (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr() as LPCWSTR,
        patch_file.as_mut_ptr() as LPWSTR,
        &raw mut len,
    );
    if r != (ERROR_SUCCESS as UINT) {
        ERR!("failed to get patch filename %u\n", r);
        return r;
    }
    r = MSI_OpenDatabaseW(
        patch_file.as_mut_ptr() as LPCWSTR,
        (MSIDBOPEN_READONLY as LPCWSTR).offset(MSIDBOPEN_PATCHFILE as isize),
        &raw mut patch_db,
    );
    if r != (ERROR_SUCCESS as UINT) {
        ERR!(
            "failed to open patch database %s\n",
            debugstr_w(patch_file.as_mut_ptr() as *const WCHAR)
        );
        return r;
    }
    r = msi_get_suminfo((*patch_db).storage, 0 as UINT, &raw mut si);
    if r != (ERROR_SUCCESS as UINT) {
        msiobj_release(&raw mut (*patch_db).hdr);
        return r;
    }
    r = parse_patch_summary(si, &raw mut patch_info);
    msiobj_release(&raw mut (*si).hdr);
    if r != (ERROR_SUCCESS as UINT) {
        ERR!("failed to parse patch summary %u\n", r);
        msiobj_release(&raw mut (*patch_db).hdr);
        return r;
    }
    (*patch_info).registered = TRUE as BOOL;
    (*patch_info).localfile = wcsdup(patch_file.as_mut_ptr() as *mut WCHAR) as LPWSTR;
    if (*patch_info).localfile.is_null() {
        msiobj_release(&raw mut (*patch_db).hdr);
        msi_free_patchinfo(patch_info);
        return ERROR_OUTOFMEMORY as UINT;
    }
    r = apply_patch_db(package, patch_db, patch_info);
    msiobj_release(&raw mut (*patch_db).hdr);
    if r != (ERROR_SUCCESS as UINT) {
        ERR!("failed to apply patch %u\n", r);
        msi_free_patchinfo(patch_info);
    }
    return r;
}
