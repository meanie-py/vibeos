use crate::msi::record::MSI_CloseRecord;
use crate::msi::record::MSI_CreateRecord;
use crate::msi::msiquery::MSI_DatabaseOpenViewW;
use crate::msi::record::MSI_RecordCopyField;
use crate::msi::record::MSI_RecordGetFieldCount;
use crate::msi::record::MSI_RecordGetIStream;
use crate::msi::record::MSI_RecordGetInteger;
use crate::msi::record::MSI_RecordGetStringW;
use crate::msi::record::MSI_RecordIsNull;
use crate::msi::record::MSI_RecordSetIStream;
use crate::msi::record::MSI_RecordSetInteger;
use crate::msi::record::MSI_RecordSetStream;
use crate::msi::record::MSI_RecordSetStringW;
use crate::msi::msiquery::MSI_ViewClose;
use crate::msi::msiquery::MSI_ViewExecute;
use crate::msi::msiquery::MSI_ViewFetch;
use crate::msi::storages::STORAGES_CreateView;
use crate::msi::streams::STREAMS_CreateView;
use crate::msi::database::append_storage_to_db;
use crate::msi::record::dump_record;
use crate::msi::string::msi_add_string;
use crate::msi::package::msi_clone_properties;
use crate::msi::string::msi_destroy_stringtable;
use crate::msi::streams::msi_get_stream;
use crate::msi::string::msi_load_string_table;
use crate::msi::record::msi_record_get_string;
use crate::msi::record::msi_record_set_string;
use crate::msi::string::msi_save_string_table;
use crate::msi::string::msi_string2id;
use crate::msi::string::msi_string_lookup;
use crate::msi::msiquery::msi_view_get_row;
use crate::msi::handle::msiobj_release;
use crate::msi::storages::storage;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1F2D26CC766D: [u16; 9] = [0x005Fu16, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_2AE68E0DF85B: [u16; 8] = [0x005Fu16, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_2F514F7E67C5: [u16; 50] = [
    0x0055u16, 0x0050, 0x0044, 0x0041, 0x0054, 0x0045, 0x0020, 0x0060, 0x005F, 0x0053,
    0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0073, 0x0060, 0x0020, 0x0053, 0x0045,
    0x0054, 0x0020, 0x0060, 0x0044, 0x0061, 0x0074, 0x0061, 0x0060, 0x0020, 0x003D,
    0x0020, 0x003F, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x004E, 0x0061, 0x006D, 0x0065, 0x0060, 0x0020, 0x003D, 0x0020, 0x003F, 0x0000,
];
pub static RUSTCONV_WSTR_3480530067B8: [u16; 12] = [
    0x005Fu16, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0050, 0x006F, 0x006F,
    0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_3AD33953A668: [u16; 4] = [0x006Eu16, 0x0065, 0x0077, 0x0000];
pub static RUSTCONV_WSTR_4C801428768E: [u16; 12] = [
    0x005Fu16, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0044, 0x0061, 0x0074,
    0x0061, 0x0000,
];
pub static RUSTCONV_WSTR_A614D98E5298: [u16; 9] = [0x005Fu16, 0x0043, 0x006F, 0x006C, 0x0075, 0x006D, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_B2891911E7DC: [u16; 15] = [
    0x005Fu16, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066, 0x006F, 0x0072, 0x006D,
    0x0056, 0x0069, 0x0065, 0x0077, 0x0000,
];
pub static RUSTCONV_WSTR_B2DF6F452679: [u16; 52] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061, 0x006D,
    0x0073, 0x0060, 0x0020, 0x0028, 0x0060, 0x004E, 0x0061, 0x006D, 0x0065, 0x0060,
    0x002C, 0x0060, 0x0044, 0x0061, 0x0074, 0x0061, 0x0060, 0x0029, 0x0020, 0x0056,
    0x0041, 0x004C, 0x0055, 0x0045, 0x0053, 0x0020, 0x0028, 0x003F, 0x002C, 0x003F,
    0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];
pub static RUSTCONV_WSTR_E8ECEDB861EA: [u16; 9] = [0x0050u16, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_EB6D012B590E: [u16; 10] = [0x005Fu16, 0x0053, 0x0074, 0x006F, 0x0072, 0x0061, 0x0067, 0x0065, 0x0073, 0x0000];

use core::ffi::c_void;

extern "C" {
    fn wine_dbg_printf(fmt: *const core::ffi::c_char, ...) -> core::ffi::c_int;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_2AE68E0DF85B: [u16; 8] = [0x005Fu16, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_2EC0561DCE5B: [u16; 7] = [0x004Eu16, 0x0075, 0x006D, 0x0062, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_76E480513E2C: [u16; 5] = [0x004Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_A1B1D874EAFB: [u16; 6] = [0x0054u16, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_A614D98E5298: [u16; 9] = [0x005Fu16, 0x0043, 0x006F, 0x006C, 0x0075, 0x006D, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_D47D43486FD2: [u16; 5] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0000];

// table.c's own `struct column_info` -- a different struct from msipriv.h's
// `typedef struct _column_info column_info` (the parser's column list), which
// msi_create_table takes. C keeps tags and typedefs in separate namespaces; Rust
// does not, so the island's typedef won every type position here (E0609 on
// tablename/number/offset/hash_table). The tag is spelled column_info_tag.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct column_info_tag {
    pub tablename: LPCWSTR,
    pub number: UINT,
    pub colname: LPCWSTR,
    pub type_: UINT,
    pub offset: UINT,
    pub hash_table: *mut *mut column_hash_entry,
}

static mut _Columns_cols: [column_info_tag; 4] =
    [
        column_info_tag {
            tablename: RUSTCONV_C2R_WSTR_A614D98E5298.as_ptr() as LPCWSTR,
            number: 1 as UINT,
            colname: RUSTCONV_C2R_WSTR_A1B1D874EAFB.as_ptr() as LPCWSTR,
            type_: ((MSITYPE_VALID | MSITYPE_STRING | MSITYPE_KEY | (64 as ::core::ffi::c_int) as u32)
                as UINT),
            offset: 0 as UINT,
            hash_table: ::core::ptr::null::<*mut column_hash_entry>()
                as *mut *mut column_hash_entry,
        },
        column_info_tag {
            tablename: RUSTCONV_C2R_WSTR_A614D98E5298.as_ptr() as LPCWSTR,
            number: 2 as UINT,
            colname: RUSTCONV_C2R_WSTR_2EC0561DCE5B.as_ptr() as LPCWSTR,
            type_: ((MSITYPE_VALID | MSITYPE_KEY | (2 as ::core::ffi::c_int) as u32) as UINT),
            offset: 2 as UINT,
            hash_table: ::core::ptr::null::<*mut column_hash_entry>()
                as *mut *mut column_hash_entry,
        },
        column_info_tag {
            tablename: RUSTCONV_C2R_WSTR_A614D98E5298.as_ptr() as LPCWSTR,
            number: 3 as UINT,
            colname: RUSTCONV_C2R_WSTR_76E480513E2C.as_ptr() as LPCWSTR,
            type_: ((MSITYPE_VALID | MSITYPE_STRING | (64 as ::core::ffi::c_int) as u32) as UINT),
            offset: 4 as UINT,
            hash_table: ::core::ptr::null::<*mut column_hash_entry>()
                as *mut *mut column_hash_entry,
        },
        column_info_tag {
            tablename: RUSTCONV_C2R_WSTR_A614D98E5298.as_ptr() as LPCWSTR,
            number: 4 as UINT,
            colname: RUSTCONV_C2R_WSTR_D47D43486FD2.as_ptr() as LPCWSTR,
            type_: ((MSITYPE_VALID | (2 as ::core::ffi::c_int) as u32) as UINT),
            offset: 6 as UINT,
            hash_table: ::core::ptr::null::<*mut column_hash_entry>()
                as *mut *mut column_hash_entry,
        },
    ];

static mut _Tables_cols: [column_info_tag; 1] =
    [column_info_tag {
        tablename: RUSTCONV_C2R_WSTR_2AE68E0DF85B.as_ptr() as LPCWSTR,
        number: 1 as UINT,
        colname: RUSTCONV_C2R_WSTR_76E480513E2C.as_ptr() as LPCWSTR,
        type_: ((MSITYPE_VALID | MSITYPE_STRING | MSITYPE_KEY | (64 as ::core::ffi::c_int) as u32) as UINT),
        offset: 0 as UINT,
        hash_table: ::core::ptr::null::<*mut column_hash_entry>() as *mut *mut column_hash_entry,
    }];

static mut table_ops: MSIVIEWOPS =
    tagMSIVIEWOPS {
        fetch_int: Some(
            TABLE_fetch_int as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            TABLE_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: Some(
            TABLE_set_int
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, ::core::ffi::c_int) -> UINT,
        ),
        set_string: Some(
            TABLE_set_string
                as unsafe extern "C" fn(
                    *mut MSIVIEW,
                    UINT,
                    UINT,
                    *const WCHAR,
                    ::core::ffi::c_int,
                ) -> UINT,
        ),
        set_stream: Some(
            TABLE_set_stream
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, *mut IStream) -> UINT,
        ),
        set_row: Some(
            TABLE_set_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, *mut MSIRECORD, UINT) -> UINT,
        ),
        insert_row: Some(
            TABLE_insert_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD, UINT, BOOL) -> UINT,
        ),
        delete_row: Some(TABLE_delete_row as unsafe extern "C" fn(*mut tagMSIVIEW, UINT) -> UINT),
        execute: Some(
            TABLE_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(TABLE_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            TABLE_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            TABLE_get_column_info
                as unsafe extern "C" fn(
                    *mut tagMSIVIEW,
                    UINT,
                    *mut LPCWSTR,
                    *mut UINT,
                    *mut BOOL,
                    *mut LPCWSTR,
                ) -> UINT,
        ),
        modify: Some(
            TABLE_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(TABLE_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: Some(TABLE_add_ref as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        release: Some(TABLE_release as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_column: Some(
            TABLE_add_column as unsafe extern "C" fn(*mut tagMSIVIEW, LPCWSTR, INT, BOOL) -> UINT,
        ),
        sort: None,
        drop: Some(TABLE_drop as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
    };

static mut transform_view_ops: MSIVIEWOPS =
    tagMSIVIEWOPS {
        fetch_int: Some(
            TransformView_fetch_int
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            TransformView_fetch_stream
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: None,
        set_string: None,
        set_stream: None,
        set_row: Some(
            TransformView_set_row
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, *mut MSIRECORD, UINT) -> UINT,
        ),
        insert_row: Some(
            TransformView_insert_row
                as unsafe extern "C" fn(*mut MSIVIEW, *mut MSIRECORD, UINT, BOOL) -> UINT,
        ),
        delete_row: Some(
            TransformView_delete_row as unsafe extern "C" fn(*mut MSIVIEW, UINT) -> UINT,
        ),
        execute: Some(
            TransformView_execute as unsafe extern "C" fn(*mut MSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(TransformView_close as unsafe extern "C" fn(*mut MSIVIEW) -> UINT),
        get_dimensions: Some(
            TransformView_get_dimensions
                as unsafe extern "C" fn(*mut MSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            TransformView_get_column_info
                as unsafe extern "C" fn(
                    *mut MSIVIEW,
                    UINT,
                    *mut LPCWSTR,
                    *mut UINT,
                    *mut BOOL,
                    *mut LPCWSTR,
                ) -> UINT,
        ),
        modify: None,
        delete: Some(TransformView_delete as unsafe extern "C" fn(*mut MSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    };

pub const MSITABLE_HASH_TABLE_SIZE: u32 = 37;

pub const MAX_STREAM_NAME: usize = 0x1f;

#[repr(C)]
pub struct column_hash_entry {
    pub next: *mut column_hash_entry,
    pub value: UINT,
    pub row: UINT,
}

pub type PMSITABLE = *mut MSITABLE;

#[repr(C)]
pub struct table_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub table: *mut MSITABLE,
    pub columns: *mut column_info_tag,
    pub num_cols: UINT,
    pub row_size: UINT,
    pub name: [WCHAR; 1],
}

#[repr(C)]
pub struct transform_data {
    pub entry: list,
    pub name: LPWSTR,
}

unsafe extern "C" fn bytes_per_column(
    db: *mut MSIDATABASE,
    col: *const column_info_tag,
    bytes_per_strref: UINT,
) -> UINT {
    if MSITYPE_IS_BINARY!((*col).type_) != false {
        return 2;
    }

    if (*col).type_ & (MSITYPE_STRING as u32) != 0 {
        return bytes_per_strref;
    }

    if ((*col).type_ & 0xff) <= 2 {
        return 2;
    }

    if ((*col).type_ & 0xff) != 4 {
        ERR!("Invalid column size %u\n", (*col).type_ & 0xff);
    }

    return 4;
}

unsafe extern "C" fn utf2mime(mut x: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if x >= '0' as i32 && x <= '9' as i32 {
        return x - '0' as i32;
    }
    if x >= 'A' as i32 && x <= 'Z' as i32 {
        return x - 'A' as i32 + 10;
    }
    if x >= 'a' as i32 && x <= 'z' as i32 {
        return x - 'a' as i32 + 10 + 26;
    }
    if x == '.' as i32 {
        return 10 + 26 + 26;
    }
    if x == '_' as i32 {
        return 10 + 26 + 26 + 1;
    }
    return -(1);
}
#[no_mangle]
pub unsafe extern "C" fn encode_streamname(mut bTable: BOOL, mut in_0: LPCWSTR) -> LPWSTR {
    let mut count: DWORD = MAX_STREAM_NAME as DWORD;
    let mut ch: DWORD = 0;
    let mut next: DWORD = 0;
    let mut out: LPWSTR = core::ptr::null_mut();
    let mut p: LPWSTR = core::ptr::null_mut();

    if bTable == 0 {
        count = (lstrlenW(in_0) + 2) as DWORD;
    }
    out = malloc((count as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
    if out.is_null() {
        return core::ptr::null_mut();
    }
    p = out;

    if bTable != 0 {
        *p = 0x4840 as WCHAR;
        p = p.offset(1);
        count = count.wrapping_sub(1);
    }
    loop {
        let fresh16 = count;
        count = count.wrapping_sub(1);
        if fresh16 == 0 {
            break;
        }
        ch = *in_0 as DWORD;
        in_0 = in_0.offset(1);
        if ch == 0 {
            *p = ch as WCHAR;
            return out;
        }
        if (ch < 0x80 as DWORD)
            && (utf2mime(ch as ::core::ffi::c_int) >= 0 as ::core::ffi::c_int)
        {
            ch = (utf2mime(ch as ::core::ffi::c_int) + 0x4800 as ::core::ffi::c_int) as DWORD;
            next = *in_0 as DWORD;
            if next != 0 && next < 0x80 as DWORD {
                next = utf2mime(next as ::core::ffi::c_int) as DWORD;
                if next != (-(1 as ::core::ffi::c_int)) as DWORD {
                    next = next.wrapping_add(0x3ffffc0 as DWORD);
                    ch = ch.wrapping_add(next << 6);
                    in_0 = in_0.offset(1);
                }
            }
        }
        *p = ch as WCHAR;
        p = p.offset(1);
    }
    ERR!("Failed to encode stream name (%s)\n", debugstr_w(in_0));
    free(out as *mut ::core::ffi::c_void);
    core::ptr::null_mut()
}

unsafe extern "C" fn mime2utf(mut x: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if x < 10 {
        return x + '0' as i32;
    }
    if x < (10 + 26) {
        return x - 10 + 'A' as i32;
    }
    if x < (10 + 26 + 26) {
        return x - 10 - 26 + 'a' as i32;
    }
    if x == (10 + 26 + 26) {
        return '.' as i32;
    }
    return '_' as i32;
}
#[no_mangle]
pub unsafe extern "C" fn decode_streamname(mut in_: LPCWSTR, mut out: LPWSTR) -> BOOL {
    let mut ch: WCHAR = 0;
    let mut count: DWORD = 0;
    loop {
        let fresh54 = in_;
        in_ = in_.offset(1);
        ch = *fresh54;
        if !(ch != 0) {
            break;
        }
        if (ch as core::ffi::c_int) >= 0x3800
            && (ch as core::ffi::c_int) < 0x4840
        {
            if (ch as core::ffi::c_int) >= 0x4800 {
                ch = mime2utf(ch as core::ffi::c_int - 0x4800) as WCHAR;
            } else {
                ch = ((ch as core::ffi::c_int) - 0x3800) as WCHAR;
                let fresh55 = out;
                out = out.offset(1);
                *fresh55 = mime2utf(
                    (ch as core::ffi::c_int) & 0x3f,
                ) as WCHAR;
                count = count.wrapping_add(1);
                ch = mime2utf(
                    (((ch as core::ffi::c_int) >> 6) & 0x3f),
                ) as WCHAR;
            }
        }
        let fresh56 = out;
        out = out.offset(1);
        *fresh56 = ch;
        count = count.wrapping_add(1);
    }
    *out = 0;
    return count as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn enum_stream_names(stg: *mut IStorage) {
    let mut stgenum: *mut IEnumSTATSTG = core::ptr::null_mut();
    let mut r: HRESULT;
    let mut stat: STATSTG = core::mem::zeroed();
    let mut n: ULONG;
    let mut count: ULONG;
    let mut name: [WCHAR; 0x40] = [0; 0x40];

    r = IStorage_EnumElements(stg, 0, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(stgenum));
    if r < 0 {
        return;
    }

    n = 0;
    while (1) as i32 != 0 {
        count = 0;
        r = IEnumSTATSTG_Next(stgenum, 1, core::ptr::addr_of_mut!(stat), core::ptr::addr_of_mut!(count));
        if r < 0 || count == 0 {
            break;
        }
        decode_streamname(stat.pwcsName as LPCWSTR, core::ptr::addr_of_mut!(name) as LPWSTR);

        TRACE!(
            "stream %2lu -> %s %s\n",
            n,
            debugstr_w(stat.pwcsName as *const WCHAR),
            debugstr_w(core::ptr::addr_of_mut!(name) as *mut WCHAR)
        );
        CoTaskMemFree(stat.pwcsName as LPVOID);
        n += 1;
    }

    IEnumSTATSTG_Release(stgenum);
}
#[no_mangle]
pub unsafe extern "C" fn read_stream_data(
    stg: *mut IStorage,
    stname: LPCWSTR,
    table: BOOL,
    pdata: *mut *mut BYTE,
    psz: *mut UINT,
) -> UINT {
    let mut r: HRESULT = 0;
    let mut ret: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut sz: ULONG = 0;
    let mut count: ULONG = 0;
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut encname: LPWSTR = core::ptr::null_mut();

    encname = encode_streamname(table, stname);

    r = IStorage_OpenStream(
        stg,
        encname as LPCOLESTR,
        core::ptr::null_mut(),
        (STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(stm),
    );
    free(encname as *mut core::ffi::c_void);
    if r < 0 {
        WARN!("open stream failed r = %#lx - empty table?\n", r);
        return ret;
    }

    'end: {
        r = IStream_Stat(
            stm,
            core::ptr::addr_of_mut!(stat),
            STATFLAG_NONAME as DWORD,
        );
        if r < 0 {
            WARN!("open stream failed r = %#lx!\n", r);
            break 'end;
        }

        if (stat.cbSize.QuadPart >> 32) != 0 {
            WARN!("Too big!\n");
            break 'end;
        }

        sz = stat.cbSize.QuadPart as ULONG;
        data = malloc(sz as usize);
        if data.is_null() {
            WARN!("couldn't allocate memory r = %#lx!\n", r);
            ret = ERROR_NOT_ENOUGH_MEMORY as UINT;
            break 'end;
        }

        r = IStream_Read(stm, data, sz, core::ptr::addr_of_mut!(count));
        if (r < 0) || (count != sz) {
            free(data);
            WARN!("read stream failed r = %#lx!\n", r);
            break 'end;
        }

        *pdata = data as *mut BYTE;
        *psz = sz as UINT;
        ret = ERROR_SUCCESS as UINT;
    }

    IStream_Release(stm);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn write_stream_data(
    stg: *mut IStorage,
    stname: LPCWSTR,
    data: LPCVOID,
    sz: UINT,
    bTable: BOOL,
) -> UINT {
    let mut r: HRESULT = 0;
    let mut ret: UINT = ERROR_FUNCTION_FAILED;
    let mut count: ULONG = 0;
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut encname: LPWSTR;

    encname = encode_streamname(bTable, stname);
    r = IStorage_OpenStream(
        stg,
        encname as LPCOLESTR,
        core::ptr::null_mut(),
        (STGM_WRITE | STGM_SHARE_EXCLUSIVE) as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(stm),
    );
    if r < 0 {
        r = IStorage_CreateStream(
            stg,
            encname as LPCOLESTR,
            (STGM_WRITE | STGM_SHARE_EXCLUSIVE) as DWORD,
            0 as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(stm),
        );
    }
    free(encname as *mut core::ffi::c_void);
    if r < 0 {
        WARN!("open stream failed r = %#lx\n", r);
        return ret;
    }

    size.QuadPart = sz as ULONGLONG;
    r = IStream_SetSize(stm, size);
    'end: {
        if r < 0 {
            WARN!("Failed to SetSize\n");
            break 'end;
        }

        pos.QuadPart = 0 as LONGLONG;
        r = IStream_Seek(
            stm,
            pos,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut(),
        );
        if r < 0 {
            WARN!("Failed to Seek\n");
            break 'end;
        }

        if sz != 0 {
            r = IStream_Write(
                stm,
                data as *const core::ffi::c_void,
                sz as ULONG,
                core::ptr::addr_of_mut!(count),
            );
            if r < 0 || count != sz as ULONG {
                WARN!("Failed to Write\n");
                break 'end;
            }
        }

        ret = ERROR_SUCCESS;
    }

    IStream_Release(stm);

    return ret;
}

unsafe extern "C" fn free_colinfo(colinfo: *mut column_info_tag, count: UINT) {
    let mut i: UINT = 0;
    while i < count {
        free((*colinfo.offset(i as isize)).hash_table as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn free_table(table: *mut MSITABLE) {
    let mut i: UINT = 0;
    while i < (*table).row_count {
        free(*(*table).data.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*table).data as *mut ::core::ffi::c_void);
    free((*table).data_persistent as *mut ::core::ffi::c_void);
    free_colinfo((*table).colinfo, (*table).col_count);
    free((*table).colinfo as *mut ::core::ffi::c_void);
    free(table as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn table_get_row_size(db: *mut MSIDATABASE, cols: *const column_info_tag, count: UINT, bytes_per_strref: UINT) -> UINT {
    let mut last_col: *const column_info_tag;

    if count == 0 {
        return 0;
    }

    if bytes_per_strref != LONG_STR_BYTES {
        let mut i: UINT;
        let mut size: UINT = 0;
        i = 0;
        while i < count {
            size = size.wrapping_add(bytes_per_column(db, cols.offset(i as isize), bytes_per_strref));
            i = i.wrapping_add(1);
        }
        return size;
    }
    last_col = cols.offset(count.wrapping_sub(1) as isize);
    return (*last_col).offset.wrapping_add(bytes_per_column(db, last_col, bytes_per_strref));
}

unsafe extern "C" fn read_table_from_storage(
    db: *mut MSIDATABASE,
    t: *mut MSITABLE,
    stg: *mut IStorage,
) -> UINT {
    let mut rawdata: *mut BYTE = core::ptr::null_mut();
    let mut rawsize: UINT = 0;
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut row_size: UINT = 0;
    let mut row_size_mem: UINT = 0;
    let mut bytes_per_strref: UINT = (*db).bytes_per_strref;

    row_size = table_get_row_size(db, (*t).colinfo, (*t).col_count, bytes_per_strref);
    row_size_mem = table_get_row_size(db, (*t).colinfo, (*t).col_count, LONG_STR_BYTES);

    /* if we can't read the table, just assume that it's empty */
    read_stream_data(
        stg,
        core::ptr::addr_of_mut!((*t).name) as *mut WCHAR as LPCWSTR,
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!(rawdata),
        core::ptr::addr_of_mut!(rawsize),
    );
    if rawdata.is_null() {
        return ERROR_SUCCESS;
    }

    'err: {
        // A transform can change the string pool's ref width without re-encoding every
        // table stream: data that only divides evenly at 2-byte refs was written with them
        // (Wine e0130972).
        if rawsize.wrapping_rem(row_size) != 0 && bytes_per_strref == LONG_STR_BYTES {
            let alt_row_size: UINT = table_get_row_size(
                db,
                (*t).colinfo,
                (*t).col_count,
                ::core::mem::size_of::<USHORT>() as UINT,
            );
            if alt_row_size != row_size && rawsize.wrapping_rem(alt_row_size) == 0 {
                WARN!("Table %s: data uses %u-byte string refs, not %u\n",
                    debugstr_w(core::ptr::addr_of_mut!((*t).name) as *mut WCHAR as LPCWSTR),
                    ::core::mem::size_of::<USHORT>() as UINT, bytes_per_strref);
                bytes_per_strref = ::core::mem::size_of::<USHORT>() as UINT;
                row_size = alt_row_size;
            }
        }
        if rawsize.wrapping_rem(row_size) != 0 {
            // up to 3 trailing pad bytes are tolerated, as native does (Wine 24bbf46c)
            let padding: UINT = rawsize.wrapping_rem(row_size);
            if padding < 4 {
                rawsize = rawsize.wrapping_sub(padding);
            } else {
                WARN!("Table size is invalid %d/%d\n", rawsize, row_size);
                break 'err;
            }
        }

        (*t).row_count = rawsize.wrapping_div(row_size);
        if (*t).row_count != 0 {
            (*t).data = calloc((*t).row_count, (core::mem::size_of::<*mut BYTE>()) as _)
                as *mut *mut BYTE;
            if (*t).data.is_null() {
                break 'err;
            }
            (*t).data_persistent = calloc((*t).row_count, (core::mem::size_of::<BOOL>()) as _)
                as *mut BOOL;
            if (*t).data_persistent.is_null() {
                break 'err;
            }
        }

        /* transpose all the data */
        i = 0;
        while i < (*t).row_count {
            let mut ofs: UINT = 0;
            let mut ofs_mem: UINT = 0;

            *(*t).data.offset(i as isize) = malloc(row_size_mem as usize) as *mut BYTE;
            if (*(*t).data.offset(i as isize)).is_null() {
                break 'err;
            }
            *(*t).data_persistent.offset(i as isize) = TRUE as BOOL;

            j = 0;
            while j < (*t).col_count {
                let m: UINT = bytes_per_column(
                    db,
                    (*t).colinfo.offset(j as isize),
                    LONG_STR_BYTES,
                );
                let n: UINT = bytes_per_column(
                    db,
                    (*t).colinfo.offset(j as isize),
                    bytes_per_strref,
                );
                let mut k: UINT;

                if n != 2 && n != 3 && n != 4 {
                    ERR!("oops - unknown column width %d\n", n);
                    break 'err;
                }
                if ((*(*t).colinfo.offset(j as isize)).type_ & MSITYPE_STRING) != 0 && n < m {
                    k = 0;
                    while k < m {
                        if k < n {
                            *(*(*t).data.offset(i as isize)).offset(ofs_mem.wrapping_add(k) as isize) =
                                *rawdata.offset(
                                    ofs.wrapping_mul((*t).row_count)
                                        .wrapping_add(i.wrapping_mul(n))
                                        .wrapping_add(k) as isize,
                                );
                        } else {
                            *(*(*t).data.offset(i as isize)).offset(ofs_mem.wrapping_add(k) as isize) =
                                0;
                        }
                        k = k.wrapping_add(1);
                    }
                } else {
                    k = 0;
                    while k < n {
                        *(*(*t).data.offset(i as isize)).offset(ofs_mem.wrapping_add(k) as isize) =
                            *rawdata.offset(
                                ofs.wrapping_mul((*t).row_count)
                                    .wrapping_add(i.wrapping_mul(n))
                                    .wrapping_add(k) as isize,
                            );
                        k = k.wrapping_add(1);
                    }
                }
                ofs_mem = ofs_mem.wrapping_add(m);
                ofs = ofs.wrapping_add(n);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        free(rawdata as *mut core::ffi::c_void);
        return ERROR_SUCCESS;
    }

    free(rawdata as *mut core::ffi::c_void);
    return ERROR_FUNCTION_FAILED;
}
#[no_mangle]
pub unsafe extern "C" fn free_cached_tables(db: *mut MSIDATABASE) {
    while list_empty(core::ptr::addr_of_mut!((*db).tables)) == 0 {
        let t: *mut MSITABLE = LIST_ENTRY!(list_head(core::ptr::addr_of_mut!((*db).tables)), MSITABLE, entry);

        list_remove(core::ptr::addr_of_mut!((*t).entry));
        free_table(t);
    }
}

unsafe extern "C" fn find_cached_table(db: *mut MSIDATABASE, name: LPCWSTR) -> *mut MSITABLE {
    let mut t: *mut MSITABLE = core::ptr::null_mut();
    t = ((*db).tables.next as *mut u8).offset(
        -(core::mem::offset_of!(MSITABLE, entry) as isize),
    ) as *mut MSITABLE;
    while core::ptr::addr_of_mut!((*t).entry) != core::ptr::addr_of_mut!((*db).tables) {
        if wcscmp(name, core::ptr::addr_of_mut!((*t).name) as *mut WCHAR) == 0 {
            return t;
        }
        t = ((*t).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSITABLE, entry) as isize),
        ) as *mut MSITABLE;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn table_calc_column_offsets(db: *mut MSIDATABASE, colinfo: *mut column_info_tag, count: DWORD) {
    let mut i: DWORD;
    i = 0;
    while !colinfo.is_null() && i < count {
        assert!(i.wrapping_add(1) == (*colinfo.add(i as usize)).number);
        if i != 0 {
            (*colinfo.add(i as usize)).offset = (*colinfo.add((i - 1) as usize)).offset.wrapping_add(
                bytes_per_column(db, colinfo.add((i - 1) as usize), LONG_STR_BYTES),
            );
        } else {
            (*colinfo.add(i as usize)).offset = 0;
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn get_defaulttablecolumns(
    db: *mut MSIDATABASE,
    name: *const WCHAR,
    colinfo: *mut column_info_tag,
    sz: *mut UINT,
) -> UINT {
    let mut p: *const column_info_tag = core::ptr::null();
    let mut i: DWORD = 0;
    let mut n: DWORD = 0;

    if wcscmp(name, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr()) == 0 {
        p = &raw const _Tables_cols as *const column_info_tag;
        n = 1;
    } else if wcscmp(name, RUSTCONV_WSTR_A614D98E5298.as_ptr()) == 0 {
        p = &raw const _Columns_cols as *const column_info_tag;
        n = 4;
    } else {
        return ERROR_FUNCTION_FAILED;
    }

    i = 0;
    while i < n {
        if !colinfo.is_null() && i < *sz {
            *colinfo.offset(i as isize) = *p.offset(i as isize);
        }
        if !colinfo.is_null() && i >= *sz {
            break;
        }
        i = i.wrapping_add(1);
    }
    table_calc_column_offsets(db, colinfo, n);
    *sz = n;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn table_get_column_info(
    db: *mut MSIDATABASE,
    name: *const WCHAR,
    pcols: *mut *mut column_info_tag,
    pcount: *mut UINT,
) -> UINT {
    let mut r: UINT = 0;
    let mut column_count: UINT = 0 as UINT;
    let mut columns: *mut column_info_tag;

    /* get the number of columns in this table */
    column_count = 0 as UINT;
    r = get_tablecolumns(
        db,
        name,
        ::core::ptr::null_mut::<column_info_tag>(),
        &raw mut column_count,
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    *pcount = column_count;

    /* if there are no columns, there's no table */
    if column_count == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    WINE_TRACE!("table %s found\n", debugstr_w(name));

    columns = malloc(
        (column_count as size_t).wrapping_mul(::core::mem::size_of::<column_info_tag>() as size_t),
    ) as *mut column_info_tag;
    if columns.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = get_tablecolumns(db, name, columns, &raw mut column_count);
    if r != ERROR_SUCCESS as UINT {
        free(columns as *mut ::core::ffi::c_void);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    *pcols = columns;
    return r;
}

unsafe extern "C" fn get_table(
    mut db: *mut MSIDATABASE,
    mut name: LPCWSTR,
    mut table_ret: *mut *mut MSITABLE,
) -> UINT {
    let mut table: *mut MSITABLE = core::ptr::null_mut::<MSITABLE>();
    let mut r: UINT = 0;

    /* first, see if the table is cached */
    table = find_cached_table(db, name);
    if !table.is_null() {
        *table_ret = table;
        return ERROR_SUCCESS;
    }

    /* nonexistent tables should be interpreted as empty tables */
    table = malloc(
        (core::mem::size_of::<MSITABLE>() as size_t).wrapping_add(
            (wcslen(name as *const wchar_t) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ),
    ) as *mut MSITABLE;
    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    (*table).row_count = 0;
    (*table).data = core::ptr::null_mut::<*mut BYTE>();
    (*table).data_persistent = core::ptr::null_mut::<BOOL>();
    (*table).colinfo = core::ptr::null_mut::<column_info_tag>();
    (*table).col_count = 0;
    (*table).persistent = MSICONDITION_TRUE;
    lstrcpyW(
        core::ptr::addr_of_mut!((*table).name) as LPWSTR,
        name,
    );

    if wcscmp(name as *const wchar_t, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr() as *const wchar_t) == 0
        || wcscmp(name as *const wchar_t, RUSTCONV_WSTR_A614D98E5298.as_ptr() as *const wchar_t) == 0
    {
        (*table).persistent = MSICONDITION_NONE;
    }

    r = table_get_column_info(
        db,
        name as *const WCHAR,
        core::ptr::addr_of_mut!((*table).colinfo),
        core::ptr::addr_of_mut!((*table).col_count),
    );
    if r != ERROR_SUCCESS {
        free_table(table);
        return r;
    }

    r = read_table_from_storage(db, table, (*db).storage);
    if r != ERROR_SUCCESS {
        free_table(table);
        return r;
    }

    list_add_head(
        core::ptr::addr_of_mut!((*db).tables),
        core::ptr::addr_of_mut!((*table).entry),
    );
    *table_ret = table;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn read_table_int(data: *const *mut BYTE, row: UINT, col: UINT, bytes: UINT) -> UINT {
    let mut ret: UINT = 0;
    let mut i: UINT;
    i = 0;
    while i < bytes {
        ret = ret.wrapping_add(
            ((*(*data.offset(row as isize)).offset(col.wrapping_add(i) as isize)
                as ::core::ffi::c_int)
                << i.wrapping_mul(8)) as UINT,
        );
        i = i.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn get_tablecolumns(
    db: *mut MSIDATABASE,
    szTableName: *const WCHAR,
    colinfo: *mut column_info_tag,
    sz: *mut UINT,
) -> UINT {
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut n: UINT = 0;
    let mut table_id: UINT = 0;
    let mut count: UINT = 0;
    let mut maxcount: UINT = *sz;
    let mut table: *mut MSITABLE = core::ptr::null_mut();

    /* first check if there is a default table with that name */
    r = get_defaulttablecolumns(db, szTableName, colinfo, sz);
    if r == ERROR_SUCCESS && *sz != 0 {
        return r;
    }

    r = get_table(db, RUSTCONV_WSTR_A614D98E5298.as_ptr(), core::ptr::addr_of_mut!(table));
    if r != ERROR_SUCCESS {
        ERR!("couldn't load _Columns table\n");
        return ERROR_FUNCTION_FAILED;
    }

    /* convert table and column names to IDs from the string table */
    r = msi_string2id(
        (*db).strings as *const _,
        szTableName,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(table_id),
    );
    if r != ERROR_SUCCESS {
        WARN!("Couldn't find id for %s\n", debugstr_w(szTableName));
        return r;
    }

    /* Note: _Columns table doesn't have non-persistent data */

    /* if maxcount is non-zero, assume it's exactly right for this table */
    if !colinfo.is_null() {
        memset(
            colinfo as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (maxcount as usize).wrapping_mul(core::mem::size_of::<column_info_tag>()),
        );
    }
    count = (*table).row_count;
    i = 0;
    while i < count {
        'next: {
            if read_table_int(
                (*table).data,
                i,
                0 as UINT,
                LONG_STR_BYTES as UINT,
            ) != table_id
            {
                break 'next;
            }
            if !colinfo.is_null() {
                let mut id: UINT = read_table_int(
                    (*table).data,
                    i,
                    (*(*table).colinfo.offset(2 as isize)).offset,
                    LONG_STR_BYTES as UINT,
                );
                let mut col: UINT = read_table_int(
                    (*table).data,
                    i,
                    (*(*table).colinfo.offset(1 as isize)).offset,
                    core::mem::size_of::<USHORT>() as UINT,
                )
                .wrapping_sub(
                    ((1 as ::core::ffi::c_int)
                        << 15 as ::core::ffi::c_int) as UINT,
                );

                /* check the column number is in range */
                if col < 1 as UINT || col > maxcount {
                    ERR!("column %d out of range (maxcount: %d)\n", col, maxcount);
                    break 'next;
                }
                /* check if this column was already set */
                if (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).number != 0 {
                    ERR!("duplicate column %d\n", col);
                    break 'next;
                }
                (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).tablename =
                    msi_string_lookup(
                        (*db).strings as *const _,
                        table_id,
                        core::ptr::null_mut(),
                    ) as LPCWSTR;
                (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).number = col;
                (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).colname =
                    msi_string_lookup(
                        (*db).strings as *const _,
                        id,
                        core::ptr::null_mut(),
                    ) as LPCWSTR;
                (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).type_ =
                    read_table_int(
                        (*table).data,
                        i,
                        (*(*table).colinfo.offset(3 as isize)).offset,
                        core::mem::size_of::<USHORT>() as UINT,
                    )
                    .wrapping_sub(
                        ((1 as ::core::ffi::c_int)
                            << 15 as ::core::ffi::c_int) as UINT,
                    );
                (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).offset =
                    0 as UINT;
                (*colinfo.offset(col.wrapping_sub(1 as UINT) as isize)).hash_table =
                    core::ptr::null_mut();
            }
            n = n.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if !colinfo.is_null() && n != maxcount {
        ERR!("missing column in table %s\n", debugstr_w(szTableName));
        free_colinfo(colinfo, maxcount);
        return ERROR_FUNCTION_FAILED;
    }
    table_calc_column_offsets(db, colinfo, n as DWORD);
    *sz = n;
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_table(
    db: *mut MSIDATABASE,
    name: LPCWSTR,
    col_info: *mut column_info,
    persistent: MSICONDITION,
    hold: BOOL,
) -> UINT {
    let mut r: UINT = 0;
    let mut nField: UINT = 0;
    let mut tv: *mut MSIVIEW = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut col: *mut column_info = core::ptr::null_mut();
    let mut table: *mut MSITABLE = core::ptr::null_mut();
    let mut i: UINT = 0;

    /* only add tables that don't exist already */
    if TABLE_Exists(db, name) != 0 {
        WARN!("table %s exists\n", debugstr_w(name));
        return ERROR_BAD_QUERY_SYNTAX;
    }

    table = malloc(
        core::mem::size_of::<MSITABLE>() + wcslen(name) * core::mem::size_of::<WCHAR>(),
    ) as *mut MSITABLE;
    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    (*table).ref_count = 0;
    (*table).row_count = 0;
    (*table).data = core::ptr::null_mut();
    (*table).data_persistent = core::ptr::null_mut();
    (*table).colinfo = core::ptr::null_mut();
    (*table).col_count = 0;
    (*table).persistent = persistent;
    lstrcpyW(core::ptr::addr_of_mut!((*table).name) as LPWSTR, name);

    if hold != 0 {
        (*table).ref_count += 1;
    }

    col = col_info;
    while !col.is_null() {
        (*table).col_count += 1;
        col = (*col).next;
    }

    (*table).colinfo = malloc((*table).col_count as usize * core::mem::size_of::<column_info_tag>())
        as *mut column_info_tag;
    if (*table).colinfo.is_null() {
        free_table(table);
        return ERROR_FUNCTION_FAILED;
    }

    i = 0;
    col = col_info;
    while !col.is_null() {
        let table_id: UINT = (msi_add_string(
            ((*db).strings).cast(),
            (*col).table,
            -1,
            (persistent) as BOOL,
        )) as UINT;
        let col_id: UINT = (msi_add_string(
            ((*db).strings).cast(),
            (*col).column,
            -1,
            (persistent) as BOOL,
        )) as UINT;

        (*(*table).colinfo.offset(i as isize)).tablename =
            msi_string_lookup(((*db).strings).cast(), table_id, core::ptr::null_mut());
        (*(*table).colinfo.offset(i as isize)).number = i + 1;
        (*(*table).colinfo.offset(i as isize)).colname =
            msi_string_lookup(((*db).strings).cast(), col_id, core::ptr::null_mut());
        (*(*table).colinfo.offset(i as isize)).type_ = (*col).type_ as UINT;
        (*(*table).colinfo.offset(i as isize)).offset = 0;
        (*(*table).colinfo.offset(i as isize)).hash_table = core::ptr::null_mut();

        i += 1;
        col = (*col).next;
    }
    table_calc_column_offsets(db, (*table).colinfo, (*table).col_count);

    r = TABLE_CreateView(db, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr(), core::ptr::addr_of_mut!(tv));
    TRACE!("CreateView returned %x\n", r);
    if r != 0 {
        free_table(table);
        return r;
    }

    r = (*(*tv).ops).execute.unwrap_unchecked()(tv, core::ptr::null_mut());
    TRACE!("tv execute returned %x\n", r);
    'err: {
        if r != 0 {
            break 'err;
        }

        rec = MSI_CreateRecord(1);
        if rec.is_null() {
            break 'err;
        }

        r = MSI_RecordSetStringW(rec, 1, name);
        if r != 0 {
            break 'err;
        }

        r = (*(*tv).ops).insert_row.unwrap_unchecked()(
            tv,
            rec,
            (1 as u32).wrapping_neg() as UINT,
            (persistent == MSICONDITION_FALSE) as BOOL,
        );
        TRACE!("insert_row returned %x\n", r);
        if r != 0 {
            break 'err;
        }

        (*(*tv).ops).delete.unwrap_unchecked()(tv);
        tv = core::ptr::null_mut();

        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        rec = core::ptr::null_mut();

        if persistent != MSICONDITION_FALSE {
            /* add each column to the _Columns table */
            r = TABLE_CreateView(db, RUSTCONV_WSTR_A614D98E5298.as_ptr(), core::ptr::addr_of_mut!(tv));
            if r != 0 {
                break 'err;
            }

            r = (*(*tv).ops).execute.unwrap_unchecked()(tv, core::ptr::null_mut());
            TRACE!("tv execute returned %x\n", r);
            if r != 0 {
                break 'err;
            }

            rec = MSI_CreateRecord(4);
            if rec.is_null() {
                break 'err;
            }

            r = MSI_RecordSetStringW(rec, 1, name);
            if r != 0 {
                break 'err;
            }

            /*
             * need to set the table, column number, col name and type
             * for each column we enter in the table
             */
            nField = 1;
            col = col_info;
            while !col.is_null() {
                r = MSI_RecordSetInteger(rec, 2, (nField) as i32);
                if r != 0 {
                    break 'err;
                }

                r = MSI_RecordSetStringW(rec, 3, (*col).column);
                if r != 0 {
                    break 'err;
                }

                r = MSI_RecordSetInteger(rec, 4, (*col).type_);
                if r != 0 {
                    break 'err;
                }

                r = (*(*tv).ops).insert_row.unwrap_unchecked()(
                    tv,
                    rec,
                    (1 as u32).wrapping_neg() as UINT,
                    (FALSE as i32),
                );
                if r != 0 {
                    break 'err;
                }

                nField += 1;
                col = (*col).next;
            }
            if col.is_null() {
                r = ERROR_SUCCESS;
            }
        }
    }

    // err:
    if !rec.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    /* FIXME: remove values from the string table on error */
    if !tv.is_null() {
        (*(*tv).ops).delete.unwrap_unchecked()(tv);
    }

    if r == ERROR_SUCCESS {
        list_add_head(core::ptr::addr_of_mut!((*db).tables), core::ptr::addr_of_mut!((*table).entry));
    } else {
        free_table(table);
    }

    return r;
}

unsafe extern "C" fn save_table(
    db: *mut MSIDATABASE,
    t: *const MSITABLE,
    bytes_per_strref: UINT,
) -> UINT {
    let mut rawdata: *mut BYTE = core::ptr::null_mut();
    let mut rawsize: UINT = 0;
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut row_size: UINT = 0;
    let mut row_count: UINT = 0;
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;

    /* Nothing to do for non-persistent tables */
    if (*t).persistent == MSICONDITION_FALSE as MSICONDITION {
        return ERROR_SUCCESS as UINT;
    }

    'err: {
        row_size = table_get_row_size(db, (*t).colinfo, (*t).col_count, bytes_per_strref);
        row_count = (*t).row_count;
        i = 0 as UINT;
        while i < (*t).row_count {
            if *(*t).data_persistent.offset(i as isize) == 0 {
                row_count = 1 as UINT; /* yes, this is bizarre */
                break;
            }
            i = i.wrapping_add(1);
        }
        rawsize = row_count.wrapping_mul(row_size);
        rawdata = calloc(
            (1 as size_t) as _,
            (rawsize as size_t) as _,
        ) as *mut BYTE;
        if rawdata.is_null() {
            r = ERROR_NOT_ENOUGH_MEMORY as UINT;
            break 'err;
        }

        rawsize = 0 as UINT;
        i = 0 as UINT;
        while i < row_count {
            let mut ofs: UINT = 0 as UINT;
            let mut ofs_mem: UINT = 0 as UINT;

            if *(*t).data_persistent.offset(i as isize) == 0 {
                break;
            }

            j = 0 as UINT;
            while j < (*t).col_count {
                let m: UINT = bytes_per_column(
                    db,
                    (*t).colinfo.offset(j as isize) as *mut column_info_tag,
                    LONG_STR_BYTES as UINT,
                );
                let n: UINT = bytes_per_column(
                    db,
                    (*t).colinfo.offset(j as isize) as *mut column_info_tag,
                    bytes_per_strref,
                );
                let mut k: UINT;

                if n != 2 as UINT
                    && n != 3 as UINT
                    && n != 4 as UINT
                {
                    ERR!("oops - unknown column width %d\n", n);
                    break 'err;
                }
                if ((*(*t).colinfo.offset(j as isize)).type_ & MSITYPE_STRING as UINT) != 0
                    && n < m
                {
                    let id: UINT = read_table_int(
                        (*t).data,
                        i,
                        ofs_mem,
                        LONG_STR_BYTES as UINT,
                    );
                    if id
                        > (1 as UINT)
                            << (bytes_per_strref.wrapping_mul(8 as UINT))
                    {
                        ERR!("string id %u out of range\n", id);
                        break 'err;
                    }
                }
                k = 0 as UINT;
                while k < n {
                    *rawdata.offset(
                        ofs.wrapping_mul(row_count)
                            .wrapping_add(i.wrapping_mul(n))
                            .wrapping_add(k) as isize,
                    ) = *(*(*t).data.offset(i as isize)).offset(ofs_mem.wrapping_add(k) as isize);
                    k = k.wrapping_add(1);
                }
                ofs_mem = ofs_mem.wrapping_add(m);
                ofs = ofs.wrapping_add(n);
                j = j.wrapping_add(1);
            }
            rawsize = rawsize.wrapping_add(row_size);
            i = i.wrapping_add(1);
        }

        r = write_stream_data(
            (*db).storage,
            core::ptr::addr_of!((*t).name) as LPCWSTR,
            rawdata as LPCVOID,
            rawsize,
            TRUE as BOOL,
        );
    }

    free(rawdata as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn update_table_columns(db: *mut MSIDATABASE, name: *const WCHAR) {
    let mut table: *mut MSITABLE = core::ptr::null_mut();
    let mut size: UINT = 0;
    let mut offset: UINT = 0;
    let mut old_count: UINT = 0;
    let mut n: UINT = 0;

    table = find_cached_table(db, name);
    if table.is_null() {
        return;
    }
    old_count = (*table).col_count;
    free_colinfo((*table).colinfo, (*table).col_count);
    free((*table).colinfo as *mut core::ffi::c_void);
    (*table).colinfo = core::ptr::null_mut();

    table_get_column_info(
        db,
        name,
        core::ptr::addr_of_mut!((*table).colinfo),
        core::ptr::addr_of_mut!((*table).col_count),
    );
    if (*table).col_count == 0 {
        return;
    }

    size = table_get_row_size(
        db,
        (*table).colinfo,
        (*table).col_count,
        LONG_STR_BYTES,
    );
    offset = (*(*table)
        .colinfo
        .add(((*table).col_count - 1) as usize))
    .offset;

    n = 0;
    while n < (*table).row_count {
        let p: *mut *mut BYTE = (*table).data.add(n as usize);
        *p = realloc(*p as *mut core::ffi::c_void, size as usize) as *mut BYTE;
        if old_count < (*table).col_count {
            memset(
                (*(*table).data.add(n as usize)).add(offset as usize) as *mut core::ffi::c_void,
                0,
                (size - offset) as usize,
            );
        }
        n = n.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn TABLE_Exists(mut db: *mut MSIDATABASE, mut name: LPCWSTR) -> BOOL {
    let mut r: UINT;
    let mut table_id: UINT;
    let mut i: UINT;
    let mut table: *mut MSITABLE = core::ptr::null_mut();

    if wcscmp(name, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr()) == 0
        || wcscmp(name, RUSTCONV_WSTR_A614D98E5298.as_ptr()) == 0
        || wcscmp(name, RUSTCONV_WSTR_1F2D26CC766D.as_ptr()) == 0
        || wcscmp(name, RUSTCONV_WSTR_EB6D012B590E.as_ptr()) == 0
    {
        return (TRUE) as BOOL;
    }

    table_id = 0;
    r = msi_string2id(
        (*db).strings as *const _,
        name,
        -1,
        core::ptr::addr_of_mut!(table_id),
    );
    if r != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }

    r = get_table(db, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr(), core::ptr::addr_of_mut!(table));
    if r != ERROR_SUCCESS {
        ERR!("table _Tables not available\n");
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < (*table).row_count {
        if read_table_int((*table).data, i, 0, LONG_STR_BYTES) == table_id {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn TABLE_fetch_int(view: *mut tagMSIVIEW, row: UINT, col: UINT, val: *mut UINT) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut offset: UINT = 0;
    let mut n: UINT = 0;

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if col == 0 || col > (*tv).num_cols {
        return ERROR_INVALID_PARAMETER;
    }

    /* how many rows are there ? */
    if row >= (*(*tv).table).row_count {
        return ERROR_NO_MORE_ITEMS;
    }

    if (*(*tv).columns.add((col - 1) as usize)).offset >= (*tv).row_size {
        ERR!("Stuffed up %d >= %d\n", (*(*tv).columns.add((col - 1) as usize)).offset, (*tv).row_size);
        ERR!("%p %p\n", tv, (*tv).columns);
        return ERROR_FUNCTION_FAILED;
    }

    n = bytes_per_column((*tv).db, (*tv).columns.add((col - 1) as usize), LONG_STR_BYTES);
    if n != 2 && n != 3 && n != 4 {
        ERR!("oops! what is %d bytes per column?\n", n);
        return ERROR_FUNCTION_FAILED;
    }

    offset = (*(*tv).columns.add((col - 1) as usize)).offset;
    *val = read_table_int((*(*tv).table).data, row, offset, n);

    /* TRACE("Data [%d][%d] = %d\n", row, col, *val ); */

    return ERROR_SUCCESS;
}

unsafe extern "C" fn get_stream_name(
    tv: *const table_view,
    row: UINT,
    pstname: *mut *mut WCHAR,
) -> UINT {
    let mut p: LPWSTR = core::ptr::null_mut();
    let mut stname: LPWSTR = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut type_0: UINT = 0;
    let mut ival: UINT = 0;
    let mut len: DWORD = 0;
    let mut sval: LPCWSTR = core::ptr::null();
    let mut view: *mut MSIVIEW = tv as *mut MSIVIEW;

    'err: {
        len = (lstrlenW(core::ptr::addr_of!((*tv).name) as LPCWSTR)
            + 1) as DWORD;
        stname = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if stname.is_null() {
            r = ERROR_OUTOFMEMORY;
            break 'err;
        }

        lstrcpyW(stname, core::ptr::addr_of!((*tv).name) as LPCWSTR);

        i = 0;
        while i < (*tv).num_cols {
            type_0 = ((*(*tv).columns.offset(i as isize)).type_) as UINT;
            if type_0 & MSITYPE_KEY != 0 {
                let mut number: [WCHAR; 0x20] = [0; 0x20];

                r = TABLE_fetch_int(
                    view,
                    row,
                    i.wrapping_add(1),
                    core::ptr::addr_of_mut!(ival),
                );
                if r != ERROR_SUCCESS {
                    break 'err;
                }

                if (*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_STRING as UINT) != 0 {
                    sval = msi_string_lookup(
                        (*(*tv).db).strings as *const _,
                        ival,
                        core::ptr::null_mut(),
                    ) as LPCWSTR;
                    if sval.is_null() {
                        r = ERROR_INVALID_PARAMETER;
                        break 'err;
                    }
                } else {
                    let n: UINT = bytes_per_column(
                        (*tv).db,
                        (*tv).columns.offset(i as isize) as *mut column_info_tag,
                        LONG_STR_BYTES,
                    );

                    match n {
                        2 => {
                            swprintf(
                                core::ptr::addr_of_mut!(number) as *mut WCHAR,
                                (ARRAY_SIZE!(number)) as _,
                                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                                ival.wrapping_sub(0x8000),
                            );
                        }
                        4 => {
                            swprintf(
                                core::ptr::addr_of_mut!(number) as *mut WCHAR,
                                (ARRAY_SIZE!(number)) as _,
                                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                                ival ^ 0x80000000,
                            );
                        }
                        _ => {
                            ERR!("oops - unknown column width %d\n", n);
                            r = ERROR_FUNCTION_FAILED;
                            break 'err;
                        }
                    }
                    sval = core::ptr::addr_of_mut!(number) as *mut WCHAR as LPCWSTR;
                }

                len = len.wrapping_add(
                    (lstrlenW(RUSTCONV_WSTR_C245AFF91259.as_ptr())
                        + lstrlenW(sval)) as DWORD,
                );
                p = realloc(
                    stname as *mut core::ffi::c_void,
                    (len as usize) * core::mem::size_of::<WCHAR>(),
                ) as LPWSTR;
                if p.is_null() {
                    r = ERROR_OUTOFMEMORY;
                    break 'err;
                }
                stname = p;

                lstrcatW(stname, RUSTCONV_WSTR_C245AFF91259.as_ptr());
                lstrcatW(stname, sval);

                i = i.wrapping_add(1);
            } else {
                i = i.wrapping_add(1);
                continue;
            }
        }

        *pstname = stname as *mut WCHAR;
        return ERROR_SUCCESS;
    }

    // err:
    free(stname as *mut core::ffi::c_void);
    *pstname = core::ptr::null_mut();
    return r;
}

unsafe extern "C" fn TABLE_fetch_stream(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut stm: *mut *mut IStream,
) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    let mut r: UINT = 0;
    let mut name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    if (*(*view).ops).fetch_int.is_none() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    r = get_stream_name(tv, row, core::ptr::addr_of_mut!(name));
    if r != ERROR_SUCCESS as UINT {
        ERR!("fetching stream, error = %u\n", r);
        return r;
    }

    r = msi_get_stream((*tv).db, name, stm);
    if r != ERROR_SUCCESS as UINT {
        ERR!(
            "fetching stream %s, error = %u\n",
            debugstr_w(name),
            r
        );
    }

    free(name as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn table_set_bytes(tv: *mut table_view, row: UINT, col: UINT, val: UINT) -> UINT {
    let mut offset: UINT = 0;
    let mut n: UINT = 0;
    let mut i: UINT = 0;

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if (col == 0) || (col > (*tv).num_cols) {
        return ERROR_INVALID_PARAMETER;
    }

    if row >= (*(*tv).table).row_count {
        return ERROR_INVALID_PARAMETER;
    }

    if (*(*tv).columns.add((col - 1) as usize)).offset >= (*tv).row_size {
        ERR!("Stuffed up %d >= %d\n", (*(*tv).columns.add((col - 1) as usize)).offset, (*tv).row_size);
        ERR!("%p %p\n", tv, (*tv).columns);
        return ERROR_FUNCTION_FAILED;
    }

    free((*(*tv).columns.add((col - 1) as usize)).hash_table as *mut core::ffi::c_void);
    (*(*tv).columns.add((col - 1) as usize)).hash_table = core::ptr::null_mut();

    n = bytes_per_column((*tv).db, (*tv).columns.add((col - 1) as usize), LONG_STR_BYTES);
    if n != 2 && n != 3 && n != 4 {
        ERR!("oops! what is %d bytes per column?\n", n);
        return ERROR_FUNCTION_FAILED;
    }

    offset = (*(*tv).columns.add((col - 1) as usize)).offset;
    i = 0;
    while i < n {
        *(*(*(*tv).table).data.add(row as usize)).add(offset.wrapping_add(i) as usize) =
            ((val >> i.wrapping_mul(8)) & 0xff) as BYTE;
        i = i.wrapping_add(1);
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn int_to_table_storage(
    tv: *const table_view,
    col: UINT,
    val: ::core::ffi::c_int,
    ret: *mut UINT,
) -> UINT {
    if (((*(*tv).columns.offset(col.wrapping_sub(1 as UINT) as isize)).type_
        & MSI_DATASIZEMASK as UINT)) as u32
        == 2 as UINT
    {
        if val as ::core::ffi::c_uint == MSI_NULL_INTEGER as ::core::ffi::c_uint {
            *ret = 0 as UINT;
        } else if ((val + 0x8000 as ::core::ffi::c_int) as ::core::ffi::c_uint
            & 0xffff0000 as ::core::ffi::c_uint)
            != 0
        {
            ERR!("value %d out of range\n", val);
            return ERROR_FUNCTION_FAILED as UINT;
        } else {
            *ret = (val + 0x8000 as ::core::ffi::c_int) as UINT;
        }
    } else {
        *ret = (val as ::core::ffi::c_uint ^ 0x80000000 as ::core::ffi::c_uint) as UINT;
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_set_int(view: *mut MSIVIEW, row: UINT, col: UINT, val: i32) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut r: UINT = 0;
    let mut table_int: UINT = 0;

    r = int_to_table_storage(tv, col, val, core::ptr::addr_of_mut!(table_int));
    if r != 0 {
        return r;
    }

    if ((*(*tv).columns.offset(col.wrapping_sub(1) as isize)).type_
        & (MSITYPE_KEY as UINT))
        != 0
    {
        let mut key: UINT = 0;

        r = TABLE_fetch_int(view as *mut tagMSIVIEW, row, col, core::ptr::addr_of_mut!(key));
        if r != 0 {
            return r;
        }
        if key != table_int {
            ERR!(
                "Cannot modify primary key %s.%s.\n",
                debugstr_w(core::ptr::addr_of_mut!((*(*tv).table).name) as *mut WCHAR),
                debugstr_w(
                    (*(*tv).columns.offset(col.wrapping_sub(1) as isize)).colname
                        as *const WCHAR
                )
            );
            return ERROR_FUNCTION_FAILED;
        }
    }

    return table_set_bytes(tv, row, col, table_int);
}

unsafe extern "C" fn TABLE_set_string(
    view: *mut MSIVIEW,
    row: UINT,
    col: UINT,
    val: *const WCHAR,
    len: ::core::ffi::c_int,
) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut persistent: BOOL = 0;
    let mut id: UINT = 0;
    let mut r: UINT = 0;

    TRACE!(
        "row %u, col %u, val %s.\n",
        row,
        col,
        debugstr_wn(val, len)
    );

    persistent = ((*(*tv).table).persistent != MSICONDITION_FALSE
        && *(*(*tv).table).data_persistent.add(row as usize) != 0) as BOOL;

    if !val.is_null() {
        r = msi_string2id(
            (*(*tv).db).strings as *const _,
            val,
            len,
            core::ptr::addr_of_mut!(id),
        );
        if r != ERROR_SUCCESS {
            id = msi_add_string(((*(*tv).db).strings).cast(), val, len, persistent) as UINT;
        }
    } else {
        id = 0;
    }

    if (*(*tv).columns.add(col.wrapping_sub(1) as usize)).type_
        & MSITYPE_KEY as UINT
        != 0
    {
        let mut key: UINT = 0;

        r = TABLE_fetch_int(view, row, col, core::ptr::addr_of_mut!(key));
        if r != 0 {
            return r;
        }
        if key != id {
            ERR!(
                "Cannot modify primary key %s.%s.\n",
                debugstr_w(core::ptr::addr_of_mut!((*(*tv).table).name) as *mut WCHAR),
                debugstr_w(
                    (*(*tv).columns.add(col.wrapping_sub(1) as usize)).colname
                        as *const WCHAR
                )
            );
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }

    return table_set_bytes(tv, row, col, id);
}

unsafe extern "C" fn TABLE_get_row(view: *mut tagMSIVIEW, row: UINT, rec: *mut *mut MSIRECORD) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    return msi_view_get_row((*tv).db, view, row, rec);
}

unsafe extern "C" fn add_stream(db: *mut MSIDATABASE, name: *const WCHAR, data: *mut IStream) -> UINT {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT = 0;

    'done: {
        rec = MSI_CreateRecord(2);
        if rec.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        r = MSI_RecordSetStringW(rec, 1, name);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = MSI_RecordSetIStream(rec, 2, data);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_B2DF6F452679.as_ptr(), core::ptr::addr_of_mut!(query));
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = MSI_ViewExecute(query, rec);
        msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
        if r == ERROR_SUCCESS {
            break 'done;
        }

        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        rec = MSI_CreateRecord(2);
        if rec.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        r = MSI_RecordSetIStream(rec, 1, data);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = MSI_RecordSetStringW(rec, 2, name);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_2F514F7E67C5.as_ptr(), core::ptr::addr_of_mut!(query));
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = MSI_ViewExecute(query, rec);
        msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
    }

    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return r;
}

unsafe extern "C" fn TABLE_set_stream(view: *mut MSIVIEW, row: UINT, col: UINT, stream: *mut IStream) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT;
    let _ = col;

    r = get_stream_name(tv, row.wrapping_sub(1), core::ptr::addr_of_mut!(name));
    if r != 0 {
        return r;
    }

    r = add_stream((*tv).db, name, stream);
    free(name as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn get_table_value_from_record(
    tv: *mut table_view,
    rec: *mut MSIRECORD,
    iField: UINT,
    pvalue: *mut UINT,
) -> UINT {
    let mut columninfo: column_info_tag = core::mem::zeroed();
    let mut r: UINT = 0;

    if iField == 0 || iField > (*tv).num_cols || MSI_RecordIsNull(rec, iField) != 0 {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    columninfo = *(*tv).columns.offset(iField.wrapping_sub(1 as UINT) as isize);

    if MSITYPE_IS_BINARY!(columninfo.type_) != false {
        *pvalue = 1 as UINT; /* refers to the first key column */
    } else if columninfo.type_ & MSITYPE_STRING as UINT != 0 {
        let mut len: core::ffi::c_int = 0;
        let sval: *const WCHAR =
            msi_record_get_string(rec, iField, core::ptr::addr_of_mut!(len));
        if !sval.is_null() {
            r = msi_string2id((*(*tv).db).strings as *const string_table, sval, len, pvalue);
            if r != ERROR_SUCCESS as UINT {
                return ERROR_NOT_FOUND as UINT;
            }
        } else {
            *pvalue = 0 as UINT;
        }
    } else {
        return int_to_table_storage(
            tv,
            iField,
            MSI_RecordGetInteger(rec, iField),
            pvalue,
        );
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_set_row(
    view: *mut tagMSIVIEW,
    row: UINT,
    rec: *mut MSIRECORD,
    mask: UINT,
) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut i: UINT = 0 as UINT;
    let mut r: UINT = ERROR_SUCCESS as UINT;

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    /* test if any of the mask bits are invalid */
    if mask >= ((1 as ::core::ffi::c_int) << (*tv).num_cols) as UINT {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    while i < (*tv).num_cols {
        let mut persistent: BOOL = 0;
        let mut val: UINT = 0;

        /* only update the fields specified in the mask */
        if (mask & (((1 as ::core::ffi::c_int) << i) as UINT)) != 0 {
            let mut skip: bool = false;

            persistent = (((*(*tv).table).persistent as ::core::ffi::c_uint
                != MSICONDITION_FALSE as ::core::ffi::c_uint)
                && (*(*(*tv).table).data_persistent.offset(row as isize) != 0))
                as ::core::ffi::c_int as BOOL;
            /* FIXME: should we allow updating keys? */

            val = 0 as UINT;
            if MSI_RecordIsNull(rec, i.wrapping_add(1 as UINT)) == 0 {
                r = get_table_value_from_record(
                    tv,
                    rec,
                    i.wrapping_add(1 as UINT),
                    core::ptr::addr_of_mut!(val),
                );
                if MSITYPE_IS_BINARY!((*(*tv).columns.offset(i as isize)).type_) != false {
                    let mut stm: *mut IStream = core::ptr::null_mut::<IStream>();
                    let mut stname: LPWSTR = core::ptr::null_mut::<WCHAR>();

                    if r != ERROR_SUCCESS as UINT {
                        return ERROR_FUNCTION_FAILED as UINT;
                    }

                    r = MSI_RecordGetIStream(
                        rec,
                        i.wrapping_add(1 as UINT),
                        core::ptr::addr_of_mut!(stm),
                    );
                    if r != ERROR_SUCCESS as UINT {
                        return r;
                    }

                    r = get_stream_name(tv, row, core::ptr::addr_of_mut!(stname));
                    if r != ERROR_SUCCESS as UINT {
                        IStream_Release(stm);
                        return r;
                    }

                    r = add_stream((*tv).db, stname as *const WCHAR, stm);
                    IStream_Release(stm);
                    free(stname as *mut ::core::ffi::c_void);

                    if r != ERROR_SUCCESS as UINT {
                        return r;
                    }
                } else if (*(*tv).columns.offset(i as isize)).type_
                    & MSITYPE_STRING as UINT
                    != 0
                {
                    let mut x: UINT = 0;

                    if r != ERROR_SUCCESS as UINT {
                        let mut len: ::core::ffi::c_int = 0;
                        let sval: *const WCHAR = msi_record_get_string(
                            rec,
                            i.wrapping_add(1 as UINT),
                            core::ptr::addr_of_mut!(len),
                        );
                        val = msi_add_string(
                            ((*(*tv).db).strings).cast(),
                            sval,
                            len,
                            persistent,
                        ) as UINT;
                    } else {
                        TABLE_fetch_int(
                            core::ptr::addr_of_mut!((*tv).view),
                            row,
                            i.wrapping_add(1 as UINT),
                            core::ptr::addr_of_mut!(x),
                        );
                        if val == x {
                            skip = true;
                        }
                    }
                } else {
                    if r != ERROR_SUCCESS as UINT {
                        return ERROR_FUNCTION_FAILED as UINT;
                    }
                }
            }

            if !skip {
                r = table_set_bytes(
                    tv,
                    row,
                    i.wrapping_add(1 as UINT),
                    val,
                );
                if r != ERROR_SUCCESS as UINT {
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return r;
}

unsafe extern "C" fn table_create_new_row(view: *mut tagMSIVIEW, num: *mut UINT, temporary: BOOL) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut p: *mut *mut BYTE = core::ptr::null_mut();
    let mut row: *mut BYTE = core::ptr::null_mut();
    let mut b: *mut BOOL = core::ptr::null_mut();
    let mut sz: UINT = 0;
    let mut data_ptr: *mut *mut *mut BYTE = core::ptr::null_mut();
    let mut data_persist_ptr: *mut *mut BOOL = core::ptr::null_mut();
    let mut row_count: *mut UINT = core::ptr::null_mut();

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    row = calloc((1 as usize) as _, ((*tv).row_size as usize) as _) as *mut BYTE;
    if row.is_null() {
        return ERROR_NOT_ENOUGH_MEMORY as UINT;
    }

    row_count = core::ptr::addr_of_mut!((*(*tv).table).row_count);
    data_ptr = core::ptr::addr_of_mut!((*(*tv).table).data);
    data_persist_ptr = core::ptr::addr_of_mut!((*(*tv).table).data_persistent);
    if *num == (-(1 as i32)) as UINT {
        *num = (*(*tv).table).row_count;
    }

    sz = ((*row_count).wrapping_add(1 as UINT) as usize)
        .wrapping_mul(core::mem::size_of::<*mut BYTE>()) as UINT;
    if !(*data_ptr).is_null() {
        p = realloc(*data_ptr as *mut core::ffi::c_void, sz as usize) as *mut *mut BYTE;
    } else {
        p = malloc(sz as usize) as *mut *mut BYTE;
    }
    if p.is_null() {
        free(row as *mut core::ffi::c_void);
        return ERROR_NOT_ENOUGH_MEMORY as UINT;
    }

    sz = ((*row_count).wrapping_add(1 as UINT) as usize)
        .wrapping_mul(core::mem::size_of::<BOOL>()) as UINT;
    if !(*data_persist_ptr).is_null() {
        b = realloc(*data_persist_ptr as *mut core::ffi::c_void, sz as usize) as *mut BOOL;
    } else {
        b = malloc(sz as usize) as *mut BOOL;
    }
    if b.is_null() {
        free(row as *mut core::ffi::c_void);
        free(p as *mut core::ffi::c_void);
        return ERROR_NOT_ENOUGH_MEMORY as UINT;
    }

    *data_ptr = p;
    *(*data_ptr).add(*row_count as usize) = row;

    *data_persist_ptr = b;
    *(*data_persist_ptr).add(*row_count as usize) = (temporary == 0) as BOOL;

    *row_count = (*row_count).wrapping_add(1);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_execute(view: *mut MSIVIEW, record: *mut MSIRECORD) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    DPRINT1!("TABLE_execute %p %p\n", tv, record);
    TRACE!("There are %d columns\n", (*tv).num_cols);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_close(view: *mut tagMSIVIEW) -> UINT {
    // TRACE("%p\n", view );
    ERROR_SUCCESS
}

unsafe extern "C" fn TABLE_get_dimensions(
    view: *mut tagMSIVIEW,
    rows: *mut UINT,
    cols: *mut UINT,
) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    WINE_TRACE!("%p %p %p\n", view, rows, cols);
    if !cols.is_null() {
        *cols = (*tv).num_cols;
    }
    if !rows.is_null() {
        if (*tv).table.is_null() {
            return ERROR_INVALID_PARAMETER as UINT;
        }
        *rows = (*(*tv).table).row_count;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_get_column_info(
    mut view: *mut tagMSIVIEW,
    mut n: UINT,
    mut name: *mut LPCWSTR,
    mut type_0: *mut UINT,
    mut temporary: *mut BOOL,
    mut table_name: *mut LPCWSTR,
) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    WINE_TRACE!("%p %d %p %p\n", tv, n, name, type_0);
    if n == 0 as UINT || n > (*tv).num_cols {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if !name.is_null() {
        *name = (*(*tv).columns.offset(n.wrapping_sub(1 as UINT) as isize)).colname;
        if (*name).is_null() {
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }
    if !table_name.is_null() {
        *table_name = (*(*tv).columns.offset(n.wrapping_sub(1 as UINT) as isize)).tablename;
        if (*table_name).is_null() {
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }
    if !type_0.is_null() {
        *type_0 = ((*(*tv).columns.offset(n.wrapping_sub(1 as UINT) as isize)).type_) as u32;
    }
    if !temporary.is_null() {
        *temporary = (((*(*tv).columns.offset(n.wrapping_sub(1 as UINT) as isize)).type_
            & MSITYPE_TEMPORARY as UINT) as u32
            != 0 as UINT) as ::core::ffi::c_int as BOOL;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn table_validate_new(tv: *mut table_view, rec: *mut MSIRECORD, column: *mut UINT) -> UINT {
    let mut r: UINT = 0;
    let mut row: UINT = 0;
    let mut i: UINT;

    /* check there are no null values where they're not allowed */
    i = 0;
    while i < (*tv).num_cols {
        'body: {
            if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_NULLABLE as u32)) != 0 {
                break 'body;
            }

            if MSITYPE_IS_BINARY!((*(*tv).columns.offset(i as isize)).type_) != false {
                TRACE!("skipping binary column\n");
            } else if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_STRING as u32)) != 0 {
                let mut len: core::ffi::c_int = 0;
                let str: *const WCHAR = msi_record_get_string(
                    rec,
                    i.wrapping_add(1),
                    core::ptr::addr_of_mut!(len),
                );

                if str.is_null() || (*str.offset(0 as isize) == 0 && len == 0) {
                    if !column.is_null() {
                        *column = i;
                    }
                    return ERROR_INVALID_DATA;
                }
            } else {
                let mut n: UINT = 0;

                n = MSI_RecordGetInteger(rec, i.wrapping_add(1)) as UINT;
                if n == MSI_NULL_INTEGER {
                    if !column.is_null() {
                        *column = i;
                    }
                    return ERROR_INVALID_DATA;
                }
            }
        }
        i = i.wrapping_add(1);
    }

    /* check there are no duplicate keys */
    r = table_find_row(tv, rec, core::ptr::addr_of_mut!(row), column);
    if r == ERROR_SUCCESS {
        return ERROR_FUNCTION_FAILED;
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn compare_record(
    tv: *mut table_view,
    row: UINT,
    rec: *mut MSIRECORD,
) -> ::core::ffi::c_int {
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut ivalue: UINT = 0;
    let mut x: UINT = 0;
    i = 0 as UINT;
    while i < (*tv).num_cols {
        if !((*(*tv).columns.add(i as usize)).type_ & MSITYPE_KEY as UINT == 0) {
            r = get_table_value_from_record(
                tv,
                rec,
                i.wrapping_add(1 as UINT),
                core::ptr::addr_of_mut!(ivalue),
            );
            if r != ERROR_SUCCESS as UINT {
                return 1 as ::core::ffi::c_int;
            }
            r = TABLE_fetch_int(
                core::ptr::addr_of_mut!((*tv).view),
                row,
                i.wrapping_add(1 as UINT),
                core::ptr::addr_of_mut!(x),
            );
            if r != ERROR_SUCCESS as UINT {
                WARN!("TABLE_fetch_int should not fail here %u\n", r);
                return -(1 as ::core::ffi::c_int);
            }
            if ivalue > x {
                return 1 as ::core::ffi::c_int;
            } else if ivalue == x {
                if !(i < (*tv).num_cols.wrapping_sub(1 as UINT)) {
                    return 0 as ::core::ffi::c_int;
                }
            } else {
                return -(1 as ::core::ffi::c_int);
            }
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}

unsafe extern "C" fn find_insert_index(
    tv: *mut table_view,
    rec: *mut MSIRECORD,
    temporary: BOOL,
) -> ::core::ffi::c_int {
    let mut idx: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut low: ::core::ffi::c_int = 0;
    let mut high: ::core::ffi::c_int =
        (*(*tv).table).row_count.wrapping_sub(1 as UINT) as ::core::ffi::c_int;

    c = 0;
    while (c as UINT) < (*tv).num_cols {
        let mut ival: UINT = 0;

        if ((*(*tv).columns.offset(c as isize)).type_ & (MSITYPE_KEY as UINT)) == 0 {
            c += 1;
            continue;
        }

        /* Add primary key string - its index affects row index. */
        if ((*(*tv).columns.offset(c as isize)).type_ & (MSITYPE_STRING as UINT)) != 0
            && (get_table_value_from_record(
                tv,
                rec,
                (c + 1) as UINT,
                core::ptr::addr_of_mut!(ival),
            ) == ERROR_NOT_FOUND as UINT)
        {
            let mut len: ::core::ffi::c_int = 0;
            let sval: *const WCHAR = msi_record_get_string(
                rec,
                (c + 1) as UINT,
                core::ptr::addr_of_mut!(len),
            );
            msi_add_string(
                ((*(*tv).db).strings).cast(),
                sval,
                len,
                (temporary == 0) as ::core::ffi::c_int,
            );
        }
        break;
    }

    while low <= high {
        idx = (low + high) / 2;
        c = compare_record(tv, idx as UINT, rec);

        if c < 0 {
            high = idx - 1;
        } else if c > 0 {
            low = idx + 1;
        } else {
            return idx;
        }
    }

    return high + 1;
}

unsafe extern "C" fn TABLE_insert_row(
    view: *mut tagMSIVIEW,
    rec: *mut MSIRECORD,
    mut row: UINT,
    temporary: BOOL,
) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut i: UINT = 0;
    let mut r: UINT = 0;

    /* check that the key is unique - can we find a matching row? */
    r = table_validate_new(tv, rec, core::ptr::null_mut());
    if r != ERROR_SUCCESS as UINT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if row == (1 as UINT).wrapping_neg() {
        row = find_insert_index(tv, rec, temporary) as UINT;
    }

    r = table_create_new_row(view, core::ptr::addr_of_mut!(row), temporary);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    /* shift the rows to make room for the new row */
    i = (*(*tv).table).row_count.wrapping_sub(1 as UINT);
    while i > row {
        memmove(
            (*(*tv).table).data.offset(i as isize).read().offset(0 as isize)
                as *mut BYTE as *mut ::core::ffi::c_void,
            (*(*tv).table)
                .data
                .offset(i.wrapping_sub(1 as UINT) as isize)
                .read()
                .offset(0 as isize) as *mut BYTE
                as *const ::core::ffi::c_void,
            (*tv).row_size as usize,
        );
        *(*(*tv).table).data_persistent.offset(i as isize) = *(*(*tv).table)
            .data_persistent
            .offset(i.wrapping_sub(1 as UINT) as isize);
        i = i.wrapping_sub(1);
    }

    /* Re-set the persistence flag */
    *(*(*tv).table).data_persistent.offset(row as isize) = (temporary == 0) as ::core::ffi::c_int as BOOL;
    return TABLE_set_row(
        view,
        row,
        rec,
        (((1 as ::core::ffi::c_int) << (*tv).num_cols)
            - 1 as ::core::ffi::c_int) as UINT,
    );
}

unsafe extern "C" fn TABLE_delete_row(view: *mut tagMSIVIEW, row: UINT) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut r: UINT = 0;
    let mut num_rows: UINT = 0;
    let mut num_cols: UINT = 0;
    let mut i: UINT = 0;

    TRACE!("%p %d\n", tv, row);

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    r = TABLE_get_dimensions(view, core::ptr::addr_of_mut!(num_rows), core::ptr::addr_of_mut!(num_cols));
    if r != ERROR_SUCCESS {
        return r;
    }

    if row >= num_rows {
        return ERROR_FUNCTION_FAILED;
    }

    num_rows = (*(*tv).table).row_count;
    (*(*tv).table).row_count = (*(*tv).table).row_count.wrapping_sub(1);

    /* reset the hash tables */
    i = 0;
    while i < (*tv).num_cols {
        free((*(*tv).columns.offset(i as isize)).hash_table as *mut core::ffi::c_void);
        (*(*tv).columns.offset(i as isize)).hash_table = core::ptr::null_mut::<*mut column_hash_entry>();
        i = i.wrapping_add(1);
    }

    i = row.wrapping_add(1);
    while i < num_rows {
        memcpy(
            *(*(*tv).table).data.offset(i.wrapping_sub(1) as isize) as *mut core::ffi::c_void,
            *(*(*tv).table).data.offset(i as isize) as *const core::ffi::c_void,
            (*tv).row_size as usize,
        );
        *(*(*tv).table).data_persistent.offset(i.wrapping_sub(1) as isize) =
            *(*(*tv).table).data_persistent.offset(i as isize);
        i = i.wrapping_add(1);
    }

    free(
        *(*(*tv).table).data.offset(num_rows.wrapping_sub(1) as isize) as *mut core::ffi::c_void,
    );

    return ERROR_SUCCESS;
}

unsafe extern "C" fn table_update(view: *mut tagMSIVIEW, rec: *mut MSIRECORD, row: UINT) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut r: UINT;
    let mut new_row: UINT = 0;

    /* FIXME: MsiViewFetch should set rec index 0 to some ID that
     * sets the fetched record apart from other records
     */

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    r = table_find_row(tv, rec, core::ptr::addr_of_mut!(new_row), core::ptr::null_mut());
    if r != ERROR_SUCCESS {
        ERR!("can't find row to modify\n");
        return ERROR_FUNCTION_FAILED;
    }

    /* the row cannot be changed */
    if row != new_row {
        return ERROR_FUNCTION_FAILED;
    }

    return TABLE_set_row(view, new_row, rec, (1 << (*tv).num_cols) - 1);
}

unsafe extern "C" fn table_assign(view: *mut tagMSIVIEW, rec: *mut MSIRECORD) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut r: UINT = 0;
    let mut row: UINT = 0;

    if (*tv).table.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    r = table_find_row(tv, rec, core::ptr::addr_of_mut!(row), core::ptr::null_mut::<UINT>());
    if r == ERROR_SUCCESS as UINT {
        return TABLE_set_row(
            view,
            row,
            rec,
            ((1 as UINT) << (*tv).num_cols) - (1 as UINT),
        );
    } else {
        return TABLE_insert_row(
            view,
            rec,
            (-(1 as ::core::ffi::c_int)) as UINT,
            FALSE as i32,
        );
    }
}

unsafe extern "C" fn refresh_record(view: *mut tagMSIVIEW, rec: *mut MSIRECORD, row: UINT) -> UINT {
    let mut curr: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT;
    let mut i: UINT;
    let mut count: UINT;

    r = TABLE_get_row(view, row, core::ptr::addr_of_mut!(curr));
    if r != (ERROR_SUCCESS as UINT) {
        return r;
    }

    /* Close the original record */
    MSI_CloseRecord(core::ptr::addr_of_mut!((*rec).hdr));

    count = MSI_RecordGetFieldCount(rec);
    i = 0 as UINT;
    while i < count {
        MSI_RecordCopyField(
            curr,
            i.wrapping_add(1 as UINT),
            rec,
            i.wrapping_add(1 as UINT),
        );
        i = i.wrapping_add(1);
    }

    msiobj_release(core::ptr::addr_of_mut!((*curr).hdr));
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_modify(
    mut view: *mut tagMSIVIEW,
    mut eModifyMode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    let mut r: UINT = 0;
    let mut frow: UINT = 0;
    let mut column: UINT = 0;
    WINE_TRACE!("%p %d %p\n", view, eModifyMode as ::core::ffi::c_int, rec);
    match eModifyMode as ::core::ffi::c_int {
        MSIMODIFY_DELETE => {
            r = TABLE_delete_row(view, row);
        }
        MSIMODIFY_VALIDATE_NEW => {
            r = table_validate_new(tv, rec, &raw mut column);
            if r != ERROR_SUCCESS {
                (*tv).view.error = MSIDBERROR_DUPLICATEKEY;
                (*tv).view.error_column =
                    (*(*tv).columns.offset(column as isize)).colname as *const WCHAR;
                r = ERROR_INVALID_DATA;
            }
        }
        MSIMODIFY_INSERT => {
            r = table_validate_new(tv, rec, ::core::ptr::null_mut::<UINT>());
            if r != ERROR_SUCCESS {
                // break
            } else {
                r = TABLE_insert_row(
                    view,
                    rec,
                    -(1 as ::core::ffi::c_int) as UINT,
                    (FALSE) as BOOL,
                );
            }
        }
        MSIMODIFY_INSERT_TEMPORARY => {
            r = table_validate_new(tv, rec, ::core::ptr::null_mut::<UINT>());
            if r != ERROR_SUCCESS {
                // break
            } else {
                r = TABLE_insert_row(
                    view,
                    rec,
                    -(1 as ::core::ffi::c_int) as UINT,
                    (TRUE) as BOOL,
                );
            }
        }
        MSIMODIFY_REFRESH => {
            r = refresh_record(view, rec, row);
        }
        MSIMODIFY_UPDATE => {
            r = table_update(view, rec, row);
        }
        MSIMODIFY_ASSIGN => {
            r = table_assign(view, rec);
        }
        MSIMODIFY_MERGE => {
            // check row that matches this record
            r = table_find_row(tv, rec, &raw mut frow, &raw mut column);
            if r != ERROR_SUCCESS {
                r = table_validate_new(tv, rec, ::core::ptr::null_mut::<UINT>());
                if r == ERROR_SUCCESS {
                    r = TABLE_insert_row(
                        view,
                        rec,
                        -(1 as ::core::ffi::c_int) as UINT,
                        (FALSE) as BOOL,
                    );
                }
            }
        }
        MSIMODIFY_REPLACE | MSIMODIFY_VALIDATE | MSIMODIFY_VALIDATE_FIELD | MSIMODIFY_VALIDATE_DELETE => {
            WINE_FIXME!("%p %d %p - mode not implemented\n", view, eModifyMode as ::core::ffi::c_int, rec);
            r = ERROR_CALL_NOT_IMPLEMENTED;
        }
        _ => {
            r = ERROR_INVALID_DATA;
        }
    }
    return r;
}

unsafe extern "C" fn TABLE_delete(view: *mut tagMSIVIEW) -> UINT {
    let tv: *mut table_view = view as *mut table_view;

    (*tv).table = core::ptr::null_mut();
    (*tv).columns = core::ptr::null_mut();

    free(tv as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn TABLE_add_ref(view: *mut tagMSIVIEW) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    return InterlockedIncrement(core::ptr::addr_of_mut!((*(*tv).table).ref_count) as *mut LONG) as UINT;
}

unsafe extern "C" fn TABLE_remove_column(mut view: *mut tagMSIVIEW, mut number: UINT) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    let mut rec: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut columns: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    let mut row: UINT = 0;
    let mut r: UINT = 0;
    if (*(*tv).table).col_count != number {
        return ERROR_BAD_QUERY_SYNTAX as UINT;
    }
    if (*(*(*tv).table)
        .colinfo
        .offset(number.wrapping_sub(1) as isize))
    .type_
        & MSITYPE_TEMPORARY as UINT
        != 0
    {
        let mut size: UINT = (*(*(*tv).table)
            .colinfo
            .offset(number.wrapping_sub(1) as isize))
        .offset;
        (*(*tv).table).col_count = (*(*tv).table).col_count.wrapping_sub(1);
        (*(*tv).table).colinfo = realloc(
            (*(*tv).table).colinfo as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<column_info_tag>() as size_t)
                .wrapping_mul((*(*tv).table).col_count as size_t),
        ) as *mut column_info_tag;
        row = 0 as UINT;
        while row < (*(*tv).table).row_count {
            let ref mut fresh23 = *(*(*tv).table).data.offset(row as isize);
            *fresh23 = realloc(
                *(*(*tv).table).data.offset(row as isize) as *mut ::core::ffi::c_void,
                size as size_t,
            ) as *mut BYTE;
            row = row.wrapping_add(1);
        }
        return ERROR_SUCCESS as UINT;
    }
    rec = MSI_CreateRecord(2 as UINT);
    if rec.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    MSI_RecordSetStringW(rec, 1 as UINT, &raw mut (*tv).name as *mut WCHAR as LPCWSTR);
    MSI_RecordSetInteger(rec, 2 as UINT, number as ::core::ffi::c_int);
    r = TABLE_CreateView(
        (*tv).db,
        RUSTCONV_WSTR_A614D98E5298.as_ptr(),
        &raw mut columns,
    );
    if r != ERROR_SUCCESS as UINT {
        msiobj_release(&raw mut (*rec).hdr);
        return r;
    }
    'done: {
        r = table_find_row(
            columns as *mut table_view,
            rec,
            &raw mut row,
            ::core::ptr::null_mut::<UINT>(),
        );
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }
        r = TABLE_delete_row(columns as *mut tagMSIVIEW, row);
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }
        update_table_columns((*tv).db, &raw mut (*tv).name as *mut WCHAR);
    }
    msiobj_release(&raw mut (*rec).hdr);
    (*(*columns).ops).delete.unwrap_unchecked()(columns as *mut tagMSIVIEW);
    return r;
}

unsafe extern "C" fn TABLE_release(view: *mut tagMSIVIEW) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    let mut ref_0: INT = (*(*tv).table).ref_count as INT;
    let mut r: UINT = 0;
    let mut i: INT = 0;

    ref_0 = InterlockedDecrement(core::ptr::addr_of_mut!((*(*tv).table).ref_count)) as INT;
    if ref_0 == (0 as INT) {
        i = (*(*tv).table).col_count.wrapping_sub(1 as UINT) as INT;
        while i >= (0 as INT) {
            if ((*(*(*tv).table).colinfo.offset(i as isize)).type_
                & (MSITYPE_TEMPORARY as UINT))
                != 0
            {
                r = TABLE_remove_column(view, (*(*(*tv).table).colinfo.offset(i as isize)).number);
                if r != (ERROR_SUCCESS as UINT) {
                    break;
                }
            } else {
                break;
            }
            i -= 1;
        }

        if (*(*tv).table).col_count == 0 {
            list_remove(core::ptr::addr_of_mut!((*(*tv).table).entry));
            free_table((*tv).table);
            TABLE_delete(view);
        }
    }

    return ref_0 as UINT;
}

unsafe extern "C" fn TABLE_add_column(
    view: *mut tagMSIVIEW,
    column: LPCWSTR,
    type_0: INT,
    hold: BOOL,
) -> UINT {
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut table_id: UINT = 0;
    let mut col_id: UINT = 0;
    let mut size: UINT = 0;
    let mut offset: UINT = 0;
    let mut temporary: BOOL = type_0 as BOOL & (MSITYPE_TEMPORARY as BOOL);
    let mut tv: *mut table_view = view as *mut table_view;
    let mut colinfo: *mut column_info_tag = core::ptr::null_mut::<column_info_tag>();

    if temporary != 0 && hold == 0 && (*(*tv).table).ref_count == 0 {
        return ERROR_SUCCESS as UINT;
    }

    if temporary == 0
        && (*(*tv).table).col_count != 0
        && (*(*(*tv).table)
            .colinfo
            .offset((*(*tv).table).col_count.wrapping_sub(1 as UINT) as isize))
        .type_
            & MSITYPE_TEMPORARY as UINT
            != 0
    {
        return ERROR_BAD_QUERY_SYNTAX as UINT;
    }

    i = 0 as UINT;
    while i < (*(*tv).table).col_count {
        if wcscmp(
            (*(*(*tv).table).colinfo.offset(i as isize)).colname as *const wchar_t,
            column as *const wchar_t,
        ) == 0
        {
            return ERROR_BAD_QUERY_SYNTAX as UINT;
        }
        i = i.wrapping_add(1);
    }

    colinfo = realloc(
        (*(*tv).table).colinfo as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<column_info_tag>() as size_t).wrapping_mul(
            (*(*tv).table)
                .col_count
                .wrapping_add(1 as UINT) as size_t,
        ),
    ) as *mut column_info_tag;
    if colinfo.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    (*(*tv).table).colinfo = colinfo;

    r = msi_string2id(
        (*(*tv).db).strings.cast_const().cast(),
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(table_id),
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    col_id = msi_add_string(
        ((*(*tv).db).strings).cast(),
        column as *const WCHAR,
        -(1 as ::core::ffi::c_int),
        (temporary == 0) as ::core::ffi::c_int,
    ) as UINT;

    let ref mut fresh26 = (*colinfo.offset((*(*tv).table).col_count as isize)).tablename;
    *fresh26 = msi_string_lookup(
        (*(*tv).db).strings.cast_const().cast(),
        table_id,
        core::ptr::null_mut::<::core::ffi::c_int>(),
    ) as LPCWSTR;
    (*colinfo.offset((*(*tv).table).col_count as isize)).number =
        (*(*tv).table).col_count.wrapping_add(1 as UINT);
    let ref mut fresh27 = (*colinfo.offset((*(*tv).table).col_count as isize)).colname;
    *fresh27 = msi_string_lookup(
        (*(*tv).db).strings.cast_const().cast(),
        col_id,
        core::ptr::null_mut::<::core::ffi::c_int>(),
    ) as LPCWSTR;
    (*colinfo.offset((*(*tv).table).col_count as isize)).type_ = type_0 as UINT;
    (*colinfo.offset((*(*tv).table).col_count as isize)).offset =
        0 as UINT;
    let ref mut fresh28 = (*colinfo.offset((*(*tv).table).col_count as isize)).hash_table;
    *fresh28 = core::ptr::null_mut::<*mut column_hash_entry>();
    (*(*tv).table).col_count = (*(*tv).table).col_count.wrapping_add(1);

    table_calc_column_offsets(
        (*tv).db,
        (*(*tv).table).colinfo,
        (*(*tv).table).col_count as DWORD,
    );

    size = table_get_row_size(
        (*tv).db,
        (*(*tv).table).colinfo,
        (*(*tv).table).col_count,
        LONG_STR_BYTES as UINT,
    );
    offset = (*(*(*tv).table)
        .colinfo
        .offset((*(*tv).table).col_count.wrapping_sub(1 as UINT) as isize))
    .offset;
    i = 0 as UINT;
    while i < (*(*tv).table).row_count {
        let mut data: *mut BYTE = realloc(
            *(*(*tv).table).data.offset(i as isize) as *mut ::core::ffi::c_void,
            size as size_t,
        ) as *mut BYTE;
        if data.is_null() {
            (*(*tv).table).col_count = (*(*tv).table).col_count.wrapping_sub(1);
            return ERROR_OUTOFMEMORY as UINT;
        }
        let ref mut fresh29 = *(*(*tv).table).data.offset(i as isize);
        *fresh29 = data;
        memset(
            data.offset(offset as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            size.wrapping_sub(offset) as size_t,
        );
        i = i.wrapping_add(1);
    }

    if temporary == 0 {
        let mut columns: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
        let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();

        rec = MSI_CreateRecord(4 as UINT);
        if rec.is_null() {
            (*(*tv).table).col_count = (*(*tv).table).col_count.wrapping_sub(1);
            return ERROR_OUTOFMEMORY as UINT;
        }

        MSI_RecordSetStringW(
            rec,
            1 as UINT,
            core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR as LPCWSTR,
        );
        MSI_RecordSetInteger(
            rec,
            2 as UINT,
            (*(*tv).table).col_count as ::core::ffi::c_int,
        );
        MSI_RecordSetStringW(rec, 3 as UINT, column);
        MSI_RecordSetInteger(rec, 4 as UINT, type_0 as ::core::ffi::c_int);

        r = TABLE_CreateView(
            (*tv).db,
            RUSTCONV_WSTR_A614D98E5298.as_ptr(),
            core::ptr::addr_of_mut!(columns),
        );
        if r != ERROR_SUCCESS as UINT {
            (*(*tv).table).col_count = (*(*tv).table).col_count.wrapping_sub(1);
            msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
            return r;
        }

        r = TABLE_insert_row(
            columns as *mut tagMSIVIEW,
            rec,
            -(1 as ::core::ffi::c_int) as UINT,
            (FALSE) as BOOL,
        );
        (*(*columns).ops).delete.unwrap_unchecked()(columns as *mut tagMSIVIEW);
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        if r != ERROR_SUCCESS as UINT {
            (*(*tv).table).col_count = (*(*tv).table).col_count.wrapping_sub(1);
            return r;
        }
    }
    if hold != 0 {
        TABLE_add_ref(view);
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TABLE_drop(mut view: *mut tagMSIVIEW) -> UINT {
    let mut tv: *mut table_view = view as *mut table_view;
    let mut tables: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut r: UINT = 0;
    let mut row: UINT = 0;
    let mut i: INT = 0;
    WINE_TRACE!("dropping table %s\n", debugstr_w(core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR));

    i = (*(*tv).table).col_count.wrapping_sub(1 as UINT) as INT;
    while i >= 0 {
        r = TABLE_remove_column(view, (*(*(*tv).table).colinfo.offset(i as isize)).number);
        if r != ERROR_SUCCESS {
            return r;
        }
        i -= 1;
    }

    rec = MSI_CreateRecord(1);
    if rec.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    MSI_RecordSetStringW(rec, 1, core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR as LPCWSTR);

    r = TABLE_CreateView((*tv).db, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr(), core::ptr::addr_of_mut!(tables));
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        return r;
    }

    'done: {
        r = table_find_row(tables as *mut table_view, rec, core::ptr::addr_of_mut!(row), core::ptr::null_mut::<UINT>());
        if r != ERROR_SUCCESS {
            break 'done;
        }

        r = TABLE_delete_row(tables, row);
        if r != ERROR_SUCCESS {
            break 'done;
        }

        list_remove(core::ptr::addr_of_mut!((*(*tv).table).entry));
        free_table((*tv).table);
    }

    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    (*(*tables).ops).delete.unwrap_unchecked()(tables);

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn TABLE_CreateView(db: *mut MSIDATABASE, name: LPCWSTR, view: *mut *mut MSIVIEW) -> UINT {
    let mut tv: *mut table_view = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut sz: UINT = 0;

    if wcscmp(name, RUSTCONV_WSTR_1F2D26CC766D.as_ptr()) == 0 {
        return STREAMS_CreateView(db, view);
    } else if wcscmp(name, RUSTCONV_WSTR_EB6D012B590E.as_ptr()) == 0 {
        return STORAGES_CreateView(db, view);
    }

    sz = (core::mem::offset_of!(table_view, name)
        + core::mem::size_of::<WCHAR>() * ((lstrlenW(name) + 1) as usize)) as UINT;
    tv = calloc(1, (sz as usize) as _) as *mut table_view;
    if tv.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    r = get_table(db, name, &raw mut (*tv).table);
    if r != ERROR_SUCCESS {
        free(tv as *mut core::ffi::c_void);
        WARN!("table not found\n");
        return r;
    }

    /* fill the structure */
    (*tv).view.ops = &raw const table_ops;
    (*tv).db = db;
    (*tv).columns = (*(*tv).table).colinfo;
    (*tv).num_cols = (*(*tv).table).col_count;
    (*tv).row_size = table_get_row_size(
        db,
        (*(*tv).table).colinfo,
        (*(*tv).table).col_count,
        LONG_STR_BYTES,
    );

    *view = tv as *mut MSIVIEW;
    lstrcpyW(&raw mut (*tv).name as LPWSTR, name);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn create_key_string(tv: *mut table_view, rec: *mut MSIRECORD) -> *mut WCHAR {
    let mut i: DWORD = 0;
    let mut p: DWORD = 0;
    let mut len: DWORD = 0;
    let mut key_len: DWORD = 0;
    let mut key: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    i = 0;
    while i < (*tv).num_cols as DWORD {
        if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_KEY as u32)) != 0 {
            if MSI_RecordGetStringW(
                rec,
                i.wrapping_add(1) as UINT,
                core::ptr::null_mut::<WCHAR>(),
                core::ptr::addr_of_mut!(len),
            ) == ERROR_SUCCESS
            {
                key_len = key_len.wrapping_add(len);
            }
            key_len = key_len.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    key = malloc(
        (key_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if key.is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }

    p = 0;
    i = 0;
    while i < (*tv).num_cols as DWORD {
        if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_KEY as u32)) != 0 {
            if p != 0 {
                let fresh33 = p;
                p = p.wrapping_add(1);
                *key.offset(fresh33 as isize) = '\t' as i32 as WCHAR;
            }
            len = key_len.wrapping_sub(p);
            if MSI_RecordGetStringW(
                rec,
                i.wrapping_add(1) as UINT,
                key.offset(p as isize),
                core::ptr::addr_of_mut!(len),
            ) == ERROR_SUCCESS
            {
                p = p.wrapping_add(len);
            }
        }
        i = i.wrapping_add(1);
    }
    return key;
}

unsafe extern "C" fn record_stream_name(
    tv: *const table_view,
    rec: *mut MSIRECORD,
    name: *mut WCHAR,
    len: *mut DWORD,
) -> UINT {
    let mut p: UINT = 0;
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut l: DWORD = 0;

    l = wcslen(&raw const (*tv).name as *const WCHAR) as DWORD;
    if !name.is_null() && *len > l {
        memcpy(
            name as *mut ::core::ffi::c_void,
            &raw const (*tv).name as *const WCHAR as *const ::core::ffi::c_void,
            (l as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        );
    }
    p = (p as DWORD).wrapping_add(l) as UINT;

    i = 0;
    while i < (*tv).num_cols {
        if !(((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_KEY as u32)) == 0) {
            // C: if (!(type & MSITYPE_KEY)) continue;  -- handled by the guard above
        } else {
            i = i.wrapping_add(1);
            continue;
        }
        if !name.is_null() && *len > p.wrapping_add(1) as DWORD {
            *name.offset(p as isize) = '.' as WCHAR;
        }
        p = p.wrapping_add(1);

        l = if *len > p as DWORD {
            (*len).wrapping_sub(p as DWORD)
        } else {
            0 as DWORD
        };
        r = MSI_RecordGetStringW(
            rec,
            i.wrapping_add(1),
            if !name.is_null() {
                name.offset(p as isize)
            } else {
                ::core::ptr::null_mut::<WCHAR>()
            },
            &raw mut l,
        );
        if r != ERROR_SUCCESS as UINT {
            return r;
        }
        p = (p as DWORD).wrapping_add(l) as UINT;

        i = i.wrapping_add(1);
    }

    if !name.is_null() && *len > p as DWORD {
        *name.offset(p as isize) = 0 as WCHAR;
    }

    *len = p as DWORD;
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn TransformView_fetch_int(view: *mut MSIVIEW, row: UINT, col: UINT, val: *mut UINT) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    if (*tv).table.is_null() || col > (*(*tv).table).col_count {
        *val = 0;
        return ERROR_SUCCESS;
    }
    return TABLE_fetch_int(view as *mut tagMSIVIEW, row, col, val);
}

unsafe extern "C" fn TransformView_fetch_stream(view: *mut MSIVIEW, row: UINT, col: UINT, stm: *mut *mut IStream) -> UINT {
    let tv: *mut table_view = view as *mut table_view;

    if (*tv).table.is_null() || col > (*(*tv).table).col_count {
        *stm = core::ptr::null_mut();
        return ERROR_SUCCESS;
    }
    return TABLE_fetch_stream(view, row, col, stm);
}

unsafe extern "C" fn TransformView_set_row(view: *mut MSIVIEW, row: UINT, rec: *mut MSIRECORD, mask: UINT) -> UINT {
    static query_pfx: [u16; 95] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066,
    0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0028,
    0x0060, 0x006E, 0x0065, 0x0077, 0x0060, 0x002C, 0x0020, 0x0060, 0x0054, 0x0061,
    0x0062, 0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x006F, 0x006C,
    0x0075, 0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060, 0x0052, 0x006F, 0x0077,
    0x0060, 0x002C, 0x0020, 0x0060, 0x0044, 0x0061, 0x0074, 0x0061, 0x0060, 0x002C,
    0x0020, 0x0060, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0060,
    0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055, 0x0045, 0x0053, 0x0020, 0x0028,
    0x0031, 0x002C, 0x0020, 0x0027, 0x0000,
];

    let tv: *mut table_view = view as *mut table_view;
    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = core::ptr::null_mut();
    let mut old_rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut q: *mut MSIQUERY = core::ptr::null_mut();
    let mut key: *mut WCHAR = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut p: UINT = 0;
    let mut r: UINT = 0;
    let mut qlen: UINT = 0;
    let mut len: DWORD = 0;

    if wcscmp(addr_of_mut!((*tv).name) as *mut WCHAR, RUSTCONV_WSTR_A614D98E5298.as_ptr()) == 0 {
        ERR!("trying to modify existing column\n");
        return ERROR_INSTALL_TRANSFORM_FAILURE;
    }

    if wcscmp(addr_of_mut!((*tv).name) as *mut WCHAR, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr()) == 0 {
        ERR!("trying to modify existing table\n");
        return ERROR_INSTALL_TRANSFORM_FAILURE;
    }

    key = create_key_string(tv, rec);
    if key.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    r = msi_view_get_row((*tv).db, view, row, addr_of_mut!(old_rec));
    if r != ERROR_SUCCESS {
        old_rec = core::ptr::null_mut();
    }

    i = 0;
    while i < (*tv).num_cols {
        'body: {
            if (mask & (1 << i)) == 0 {
                break 'body;
            }
            if ((*(*tv).columns.add(i as usize)).type_ & (MSITYPE_KEY as u32)) != 0 {
                break 'body;
            }

            p = (ARRAY_SIZE!(query_pfx) as UINT) - 1;
            qlen = p;
            qlen = qlen.wrapping_add(
                (wcslen(addr_of_mut!((*tv).name) as *mut WCHAR) as UINT)
                    .wrapping_add(3),
            );
            qlen = qlen.wrapping_add(
                (wcslen((*(*tv).columns.add(i as usize)).colname) as UINT)
                    .wrapping_add(3),
            );
            qlen = qlen.wrapping_add(
                (wcslen(key) as UINT).wrapping_add(3),
            );
            if MSITYPE_IS_BINARY!((*(*tv).columns.add(i as usize)).type_) {
                r = record_stream_name(tv, rec, core::ptr::null_mut(), addr_of_mut!(len));
            } else {
                r = MSI_RecordGetStringW(
                    rec,
                    i.wrapping_add(1),
                    core::ptr::null_mut(),
                    addr_of_mut!(len),
                );
            }
            if r != ERROR_SUCCESS {
                if !old_rec.is_null() {
                    msiobj_release(addr_of_mut!((*old_rec).hdr));
                }
                free(key as *mut core::ffi::c_void);
                return r;
            }
            qlen = qlen.wrapping_add(len.wrapping_add(3));

            if !old_rec.is_null() {
                r = MSI_RecordGetStringW(
                    old_rec,
                    i.wrapping_add(1),
                    core::ptr::null_mut(),
                    addr_of_mut!(len),
                );
                if r != 0 {
                    msiobj_release(addr_of_mut!((*old_rec).hdr));
                    free(key as *mut core::ffi::c_void);
                    return r;
                }
            }
            qlen = qlen.wrapping_add(len.wrapping_add(3));

            if (qlen as usize) > (ARRAY_SIZE!(buf) as usize) {
                query = malloc(
                    (qlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                ) as *mut WCHAR;
                if query.is_null() {
                    if !old_rec.is_null() {
                        msiobj_release(addr_of_mut!((*old_rec).hdr));
                    }
                    free(key as *mut core::ffi::c_void);
                    return ERROR_OUTOFMEMORY;
                }
            } else {
                query = addr_of_mut!(buf) as *mut WCHAR;
            }

            memcpy(
                query as *mut core::ffi::c_void,
                addr_of!(query_pfx) as *const WCHAR as *const core::ffi::c_void,
                (p as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            len = wcslen(addr_of_mut!((*tv).name) as *mut WCHAR) as DWORD;
            memcpy(
                query.add(p as usize) as *mut core::ffi::c_void,
                addr_of_mut!((*tv).name) as *mut WCHAR as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            p = p.wrapping_add(len);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = ',' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);

            len = wcslen((*(*tv).columns.add(i as usize)).colname) as DWORD;
            memcpy(
                query.add(p as usize) as *mut core::ffi::c_void,
                (*(*tv).columns.add(i as usize)).colname as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            p = p.wrapping_add(len);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = ',' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);

            len = wcslen(key) as DWORD;
            memcpy(
                query.add(p as usize) as *mut core::ffi::c_void,
                key as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            p = p.wrapping_add(len);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = ',' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);

            len = qlen.wrapping_sub(p);
            if MSITYPE_IS_BINARY!((*(*tv).columns.add(i as usize)).type_) {
                record_stream_name(tv, rec, query.add(p as usize), addr_of_mut!(len));
            } else {
                MSI_RecordGetStringW(
                    rec,
                    i.wrapping_add(1),
                    query.add(p as usize),
                    addr_of_mut!(len),
                );
            }
            p = p.wrapping_add(len);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = ',' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);

            if !old_rec.is_null() {
                len = qlen.wrapping_sub(p);
                MSI_RecordGetStringW(
                    old_rec,
                    i.wrapping_add(1),
                    query.add(p as usize),
                    addr_of_mut!(len),
                );
                p = p.wrapping_add(len);
            }
            *query.add(p as usize) = '\'' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = ')' as WCHAR;
            p = p.wrapping_add(1);
            *query.add(p as usize) = 0 as WCHAR;
            p = p.wrapping_add(1);

            r = MSI_DatabaseOpenViewW((*tv).db, query as LPCWSTR, addr_of_mut!(q));
            if query != addr_of_mut!(buf) as *mut WCHAR {
                free(query as *mut core::ffi::c_void);
            }
            if r != ERROR_SUCCESS {
                if !old_rec.is_null() {
                    msiobj_release(addr_of_mut!((*old_rec).hdr));
                }
                free(key as *mut core::ffi::c_void);
                return r;
            }

            r = MSI_ViewExecute(q, core::ptr::null_mut());
            msiobj_release(addr_of_mut!((*q).hdr));
            if r != ERROR_SUCCESS {
                if !old_rec.is_null() {
                    msiobj_release(addr_of_mut!((*old_rec).hdr));
                }
                free(key as *mut core::ffi::c_void);
                return r;
            }
        }
        i = i.wrapping_add(1);
    }

    if !old_rec.is_null() {
        msiobj_release(addr_of_mut!((*old_rec).hdr));
    }
    free(key as *mut core::ffi::c_void);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn TransformView_create_table(tv: *mut table_view, rec: *mut MSIRECORD) -> UINT {
    static query_fmt: [WCHAR; 83] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066,
    0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0028,
    0x0060, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060,
    0x0043, 0x006F, 0x006C, 0x0075, 0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060,
    0x006E, 0x0065, 0x0077, 0x0060, 0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055,
    0x0045, 0x0053, 0x0020, 0x0028, 0x0027, 0x0025, 0x0073, 0x0027, 0x002C, 0x0020,
    0x0027, 0x0043, 0x0052, 0x0045, 0x0041, 0x0054, 0x0045, 0x0027, 0x002C, 0x0020,
    0x0031, 0x0029, 0x0000,
];

    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
    let mut name: *const WCHAR;
    let mut q: *mut MSIQUERY = core::mem::zeroed();
    let mut len: ::core::ffi::c_int = core::mem::zeroed();
    let mut r: UINT;

    name = msi_record_get_string(rec, 1, &raw mut len);
    if name.is_null() {
        return ERROR_INSTALL_TRANSFORM_FAILURE;
    }

    len = _snwprintf(
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of!(query_fmt) as *const WCHAR,
        name,
    ) + 1;
    if len as usize > ARRAY_SIZE!(buf) as usize {
        query = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if query.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }
    swprintf(
        query,
        len as usize,
        core::ptr::addr_of!(query_fmt) as *const WCHAR,
        name,
    );

    r = MSI_DatabaseOpenViewW((*tv).db, query as LPCWSTR, &raw mut q);
    if query != core::ptr::addr_of_mut!(buf) as *mut WCHAR {
        free(query as *mut ::core::ffi::c_void);
    }
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSI_ViewExecute(q, core::ptr::null_mut());
    msiobj_release(&raw mut (*q).hdr);
    return r;
}

unsafe extern "C" fn TransformView_add_column(tv: *mut table_view, rec: *mut MSIRECORD) -> UINT {
    static query_pfx: [WCHAR; 88] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066,
    0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0028,
    0x0060, 0x006E, 0x0065, 0x0077, 0x0060, 0x002C, 0x0020, 0x0060, 0x0054, 0x0061,
    0x0062, 0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x006F,
    0x006C, 0x0075, 0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060, 0x0044, 0x0061,
    0x0074, 0x0061, 0x0060, 0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055, 0x0045,
    0x0053, 0x0020, 0x0028, 0x0031, 0x002C, 0x0020, 0x0027, 0x0000,
];

    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
    let mut i: UINT = 0;
    let mut p: UINT = 0;
    let mut r: UINT = 0;
    let mut qlen: UINT = 0;
    let mut len: DWORD = 0;
    let mut q: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();

    p = wcslen(core::ptr::addr_of!(query_pfx) as *const WCHAR) as UINT;
    qlen = p;
    i = 1;
    while i <= 4 {
        r = MSI_RecordGetStringW(rec, i, core::ptr::null_mut::<WCHAR>(), core::ptr::addr_of_mut!(len));
        if r != ERROR_SUCCESS {
            return r;
        }
        qlen = qlen.wrapping_add(len.wrapping_add(3) as UINT);
        i = i.wrapping_add(1);
    }

    if (qlen as usize) > ARRAY_SIZE!(buf) as usize {
        // size it from the TOTAL query length: `len` was only the last field's, so the
        // fields copied below overran the block (Wine 3eae4b79, heap overflow)
        query = malloc((qlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if query.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }

    memcpy(
        query as *mut ::core::ffi::c_void,
        core::ptr::addr_of!(query_pfx) as *const ::core::ffi::c_void,
        (p as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    i = 1;
    while i <= 4 {
        len = qlen.wrapping_sub(p) as DWORD;
        MSI_RecordGetStringW(rec, i, query.offset(p as isize), core::ptr::addr_of_mut!(len));
        p = p.wrapping_add(len as UINT);
        let idx0 = p;
        p = p.wrapping_add(1);
        *query.offset(idx0 as isize) = '\'' as u16;
        if i != 4 {
            let idx1 = p;
            p = p.wrapping_add(1);
            *query.offset(idx1 as isize) = ',' as u16;
            let idx2 = p;
            p = p.wrapping_add(1);
            *query.offset(idx2 as isize) = '\'' as u16;
        }
        i = i.wrapping_add(1);
    }
    let idx3 = p;
    p = p.wrapping_add(1);
    *query.offset(idx3 as isize) = ')' as u16;
    let idx4 = p;
    p = p.wrapping_add(1);
    *query.offset(idx4 as isize) = 0 as WCHAR;

    r = MSI_DatabaseOpenViewW((*tv).db, query as LPCWSTR, core::ptr::addr_of_mut!(q));
    if query != core::ptr::addr_of_mut!(buf) as *mut WCHAR {
        free(query as *mut ::core::ffi::c_void);
    }
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSI_ViewExecute(q, core::ptr::null_mut::<MSIRECORD>());
    msiobj_release(core::ptr::addr_of_mut!((*q).hdr));
    return r;
}

unsafe extern "C" fn TransformView_insert_row(
    view: *mut MSIVIEW,
    rec: *mut MSIRECORD,
    row: UINT,
    temporary: BOOL,
) -> UINT {
    static query_fmt: [u16; 96] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066,
    0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0028,
    0x0060, 0x006E, 0x0065, 0x0077, 0x0060, 0x002C, 0x0020, 0x0060, 0x0054, 0x0061,
    0x0062, 0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x006F, 0x006C,
    0x0075, 0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060, 0x0052, 0x006F, 0x0077,
    0x0060, 0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055, 0x0045, 0x0053, 0x0020,
    0x0028, 0x0031, 0x002C, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x002C, 0x0020,
    0x0027, 0x0049, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0027, 0x002C, 0x0020,
    0x0027, 0x0025, 0x0073, 0x0027, 0x0029, 0x0000,
];

    let tv: *mut table_view = view as *mut table_view;
    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
    let mut q: *mut MSIQUERY = core::ptr::null_mut();
    let mut key: *mut WCHAR;
    let mut len: i32;
    let mut r: UINT;

    // C `if (!wcscmp(...))`: in Rust `!` on the int is a bitwise NOT, so `!wcscmp(..) == 0`
    // held only for a -1 result and _Tables/_Columns rows leaked into _TransformView.
    if wcscmp(
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        RUSTCONV_WSTR_2AE68E0DF85B.as_ptr(),
    ) == 0
    {
        return TransformView_create_table(tv, rec);
    }

    // C `if (!wcscmp(...))`: in Rust `!` on the int is a bitwise NOT, so `!wcscmp(..) == 0`
    // held only for a -1 result and _Tables/_Columns rows leaked into _TransformView.
    if wcscmp(
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        RUSTCONV_WSTR_A614D98E5298.as_ptr(),
    ) == 0
    {
        return TransformView_add_column(tv, rec);
    }

    key = create_key_string(tv, rec);
    if key.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    len = _snwprintf(
        core::ptr::null_mut(),
        0 as usize,
        core::ptr::addr_of!(query_fmt) as *const WCHAR,
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        key,
    ) + 1;
    if (len as usize) > ARRAY_SIZE!(buf) as usize {
        query = malloc((len as usize) * core::mem::size_of::<WCHAR>())
            as *mut WCHAR;
        if query.is_null() {
            free(key as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY;
        }
    }
    swprintf(
        query,
        len as usize,
        core::ptr::addr_of!(query_fmt) as *const WCHAR,
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        key,
    );
    free(key as *mut core::ffi::c_void);

    r = MSI_DatabaseOpenViewW((*tv).db, query as LPCWSTR, core::ptr::addr_of_mut!(q));
    if query != core::ptr::addr_of_mut!(buf) as *mut WCHAR {
        free(query as *mut core::ffi::c_void);
    }
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSI_ViewExecute(q, core::ptr::null_mut());
    msiobj_release(core::ptr::addr_of_mut!((*q).hdr));
    if r != ERROR_SUCCESS {
        return r;
    }

    return TransformView_set_row(view, row, rec, !0);
}

unsafe extern "C" fn TransformView_drop_table(tv: *mut table_view, row: UINT) -> UINT {
    static query_pfx: [WCHAR; 72] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066,
    0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0028,
    0x0020, 0x0060, 0x006E, 0x0065, 0x0077, 0x0060, 0x002C, 0x0020, 0x0060, 0x0054,
    0x0061, 0x0062, 0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x006F,
    0x006C, 0x0075, 0x006D, 0x006E, 0x0060, 0x0020, 0x0029, 0x0020, 0x0056, 0x0041,
    0x004C, 0x0055, 0x0045, 0x0053, 0x0020, 0x0028, 0x0020, 0x0031, 0x002C, 0x0020,
    0x0027, 0x0000,
];
    static query_sfx: [WCHAR; 12] = [
    0x0027u16, 0x002C, 0x0020, 0x0027, 0x0044, 0x0052, 0x004F, 0x0050, 0x0027, 0x0020,
    0x0029, 0x0000,
];

    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
    let mut r: UINT;
    let mut table_id: UINT = 0;
    let mut len: UINT;
    let mut table: *const WCHAR;
    let mut table_len: core::ffi::c_int = 0;
    let mut q: *mut MSIQUERY = core::ptr::null_mut();

    r = TABLE_fetch_int(
        core::ptr::addr_of_mut!((*tv).view),
        row,
        1 as UINT,
        core::ptr::addr_of_mut!(table_id),
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    table = msi_string_lookup(
        (*(*tv).db).strings as *const _,
        table_id,
        core::ptr::addr_of_mut!(table_len),
    );
    if table.is_null() {
        return ERROR_INSTALL_TRANSFORM_FAILURE as UINT;
    }

    len = (ARRAY_SIZE!(query_pfx) as UINT)
        .wrapping_sub(1 as UINT)
        .wrapping_add(table_len as UINT)
        .wrapping_add(ARRAY_SIZE!(query_sfx) as UINT);
    if len > (ARRAY_SIZE!(buf) as UINT) {
        query = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if query.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }

    memcpy(
        query as *mut core::ffi::c_void,
        core::ptr::addr_of!(query_pfx) as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_pfx) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    len = (ARRAY_SIZE!(query_pfx) as UINT).wrapping_sub(1 as UINT);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        table as *const core::ffi::c_void,
        (table_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    len = len.wrapping_add(table_len as UINT);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        core::ptr::addr_of!(query_sfx) as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_sfx) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );

    r = MSI_DatabaseOpenViewW(
        (*tv).db,
        query as LPCWSTR,
        core::ptr::addr_of_mut!(q),
    );
    if query != core::ptr::addr_of_mut!(buf) as *mut WCHAR {
        free(query as *mut core::ffi::c_void);
    }
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    r = MSI_ViewExecute(q, core::ptr::null_mut::<MSIRECORD>());
    msiobj_release(core::ptr::addr_of_mut!((*q).hdr));
    return r;
}

unsafe extern "C" fn TransformView_delete_row(view: *mut MSIVIEW, row: UINT) -> UINT {
    static query_pfx: [WCHAR; 78] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066,
    0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0028,
    0x0020, 0x0060, 0x006E, 0x0065, 0x0077, 0x0060, 0x002C, 0x0020, 0x0060, 0x0054,
    0x0061, 0x0062, 0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x006F,
    0x006C, 0x0075, 0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060, 0x0052, 0x006F,
    0x0077, 0x0060, 0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055, 0x0045, 0x0053,
    0x0020, 0x0028, 0x0020, 0x0031, 0x002C, 0x0020, 0x0027, 0x0000,
];
    static query_column: [WCHAR; 15] = [
    0x0027u16, 0x002C, 0x0020, 0x0027, 0x0044, 0x0045, 0x004C, 0x0045, 0x0054, 0x0045,
    0x0027, 0x002C, 0x0020, 0x0027, 0x0000,
];
    static query_sfx: [WCHAR; 3] = [0x0027u16, 0x0029, 0x0000];

    let tv: *mut table_view = view as *mut table_view;
    let mut key: *mut WCHAR = core::ptr::null_mut();
    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
    let mut r: UINT;
    let mut len: UINT;
    let mut name_len: UINT;
    let mut key_len: UINT;
    let mut rec: *mut MSIRECORD;
    let mut q: *mut MSIQUERY;

    if wcscmp(
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        RUSTCONV_WSTR_A614D98E5298.as_ptr(),
    ) == 0
    {
        ERR!("trying to remove column\n");
        return ERROR_INSTALL_TRANSFORM_FAILURE;
    }

    if wcscmp(
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR,
        RUSTCONV_WSTR_2AE68E0DF85B.as_ptr(),
    ) == 0
    {
        return TransformView_drop_table(tv, row);
    }

    rec = core::ptr::null_mut();
    r = msi_view_get_row((*tv).db, view, row, core::ptr::addr_of_mut!(rec));
    if r != ERROR_SUCCESS {
        return r;
    }

    key = create_key_string(tv, rec);
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    if key.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    name_len = wcslen(core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR) as UINT;
    key_len = wcslen(key) as UINT;
    len = (ARRAY_SIZE!(query_pfx) as UINT)
        .wrapping_add(name_len)
        .wrapping_add(ARRAY_SIZE!(query_column) as UINT)
        .wrapping_add(key_len)
        .wrapping_add(ARRAY_SIZE!(query_sfx) as UINT)
        .wrapping_sub(2);
    if len > (ARRAY_SIZE!(buf) as UINT) {
        query = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if query.is_null() {
            // `tv` is the view, owned by the caller: freeing it here was a use-after-free
            // for whoever releases the view next (Wine 21a62a10)
            free(key as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY;
        }
    }

    memcpy(
        query as *mut core::ffi::c_void,
        core::ptr::addr_of!(query_pfx) as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_pfx) as usize) * core::mem::size_of::<WCHAR>(),
    );
    len = (ARRAY_SIZE!(query_pfx) as UINT).wrapping_sub(1);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*tv).name) as *mut WCHAR as *const core::ffi::c_void,
        (name_len as usize) * core::mem::size_of::<WCHAR>(),
    );
    len = len.wrapping_add(name_len);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        core::ptr::addr_of!(query_column) as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_column) as usize) * core::mem::size_of::<WCHAR>(),
    );
    len = len.wrapping_add((ARRAY_SIZE!(query_column) as UINT).wrapping_sub(1));
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        key as *const core::ffi::c_void,
        (key_len as usize) * core::mem::size_of::<WCHAR>(),
    );
    len = len.wrapping_add(key_len);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        core::ptr::addr_of!(query_sfx) as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_sfx) as usize) * core::mem::size_of::<WCHAR>(),
    );
    free(key as *mut core::ffi::c_void);

    q = core::ptr::null_mut();
    r = MSI_DatabaseOpenViewW((*tv).db, query, core::ptr::addr_of_mut!(q));
    if query != core::ptr::addr_of_mut!(buf) as *mut WCHAR {
        free(query as *mut core::ffi::c_void);
    }
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSI_ViewExecute(q, core::ptr::null_mut());
    msiobj_release(core::ptr::addr_of_mut!((*q).hdr));
    return r;
}

unsafe extern "C" fn TransformView_execute(view: *mut MSIVIEW, record: *mut MSIRECORD) -> UINT {
    ERROR_SUCCESS
}

unsafe extern "C" fn TransformView_close(view: *mut MSIVIEW) -> UINT {
    ERROR_SUCCESS
}

unsafe extern "C" fn TransformView_get_dimensions(
    view: *mut MSIVIEW,
    rows: *mut UINT,
    cols: *mut UINT,
) -> UINT {
    TABLE_get_dimensions(view, rows, cols)
}

unsafe extern "C" fn TransformView_get_column_info(
    view: *mut MSIVIEW,
    n: UINT,
    name: *mut LPCWSTR,
    r#type: *mut UINT,
    temporary: *mut BOOL,
    table_name: *mut LPCWSTR,
) -> UINT {
    TABLE_get_column_info(view, n, name, r#type, temporary, table_name)
}

unsafe extern "C" fn TransformView_delete(view: *mut MSIVIEW) -> UINT {
    let tv: *mut table_view = view as *mut table_view;
    if (*tv).table.is_null() || (*tv).columns != (*(*tv).table).colinfo {
        free((*tv).columns as *mut ::core::ffi::c_void);
    }
    return TABLE_delete(view);
}

unsafe extern "C" fn TransformView_Create(
    db: *mut MSIDATABASE,
    st: *mut string_table,
    name: LPCWSTR,
    view: *mut *mut MSIVIEW,
) -> UINT {
    static query_pfx: [WCHAR; 73] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0043, 0x006F,
    0x006C, 0x0075, 0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060, 0x0044, 0x0061,
    0x0074, 0x0061, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x0075, 0x0072, 0x0072,
    0x0065, 0x006E, 0x0074, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F, 0x004D, 0x0020,
    0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066, 0x006F, 0x0072,
    0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045,
    0x0052, 0x0045, 0x0020, 0x0060, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0060,
    0x003D, 0x0027, 0x0000,
];
    static query_sfx: [WCHAR; 60] = [
    0x0027u16, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0052, 0x006F, 0x0077,
    0x0060, 0x0020, 0x0049, 0x0053, 0x0020, 0x004E, 0x0055, 0x004C, 0x004C, 0x0020,
    0x0041, 0x004E, 0x0044, 0x0020, 0x0060, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065,
    0x006E, 0x0074, 0x0060, 0x0020, 0x0049, 0x0053, 0x0020, 0x004E, 0x004F, 0x0054,
    0x0020, 0x004E, 0x0055, 0x004C, 0x004C, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020,
    0x0060, 0x006E, 0x0065, 0x0077, 0x0060, 0x0020, 0x003D, 0x0020, 0x0031, 0x0000,
];

    let mut buf: [WCHAR; 256] = [0; 256];
    let mut query: *mut WCHAR = &raw mut buf as *mut WCHAR;
    let mut r: UINT = 0;
    let mut len: UINT = 0;
    let mut name_len: UINT = 0;
    let mut size: UINT = 0;
    let mut add_col: UINT = 0;
    let mut colinfo: *mut column_info_tag = core::ptr::null_mut::<column_info_tag>();
    let mut tv: *mut table_view = core::ptr::null_mut::<table_view>();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut q: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();

    name_len = wcslen(name as *const WCHAR) as UINT;

    r = TABLE_CreateView(db, name, &raw mut tv as *mut *mut MSIVIEW);
    if r == ERROR_INVALID_PARAMETER {
        /* table does not exist */
        size = FIELD_OFFSET!(table_view, name[name_len.wrapping_add(1) as usize]) as UINT;
        tv = calloc(1, (size as size_t) as _) as *mut table_view;
        if tv.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }

        (*tv).db = db;
        memcpy(
            &raw mut (*tv).name as *mut WCHAR as *mut core::ffi::c_void,
            name as *const core::ffi::c_void,
            (name_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
    } else if r != ERROR_SUCCESS {
        return r;
    }

    (*tv).view.ops = &raw const transform_view_ops;

    len = (ARRAY_SIZE!(query_pfx) as UINT)
        .wrapping_add(name_len)
        .wrapping_add(ARRAY_SIZE!(query_sfx) as UINT)
        .wrapping_sub(1);
    if len as usize > ARRAY_SIZE!(buf) as usize {
        query = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
            as *mut WCHAR;
        if query.is_null() {
            free(tv as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY as UINT;
        }
    }
    memcpy(
        query as *mut core::ffi::c_void,
        &raw const query_pfx as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_pfx) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    len = (ARRAY_SIZE!(query_pfx) as UINT).wrapping_sub(1);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        name as *const core::ffi::c_void,
        (name_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    len = len.wrapping_add(name_len);
    memcpy(
        query.offset(len as isize) as *mut core::ffi::c_void,
        &raw const query_sfx as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(query_sfx) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );

    r = MSI_DatabaseOpenViewW((*tv).db, query as LPCWSTR, &raw mut q);
    if query != &raw mut buf as *mut WCHAR {
        free(query as *mut core::ffi::c_void);
    }
    if r != ERROR_SUCCESS {
        free(tv as *mut core::ffi::c_void);
        return r;
    }

    r = MSI_ViewExecute(q, core::ptr::null_mut::<MSIRECORD>());
    if r != ERROR_SUCCESS {
        free(tv as *mut core::ffi::c_void);
        return r;
    }

    r = (*(*(*q).view).ops).get_dimensions.unwrap_unchecked()(
        (*q).view as *mut tagMSIVIEW,
        &raw mut add_col,
        core::ptr::null_mut::<UINT>(),
    );
    if r != ERROR_SUCCESS {
        MSI_ViewClose(q);
        msiobj_release(&raw mut (*q).hdr);
        free(tv as *mut core::ffi::c_void);
        return r;
    }
    if add_col == 0 {
        MSI_ViewClose(q);
        msiobj_release(&raw mut (*q).hdr);
        *view = tv as *mut MSIVIEW;
        return ERROR_SUCCESS as UINT;
    }

    colinfo = calloc(
        (add_col.wrapping_add((*tv).num_cols) as size_t) as _,
        (core::mem::size_of::<column_info_tag>() as size_t) as _,
    ) as *mut column_info_tag;
    if colinfo.is_null() {
        MSI_ViewClose(q);
        msiobj_release(&raw mut (*q).hdr);
        free(tv as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }

    while MSI_ViewFetch(q, &raw mut rec) == ERROR_SUCCESS as UINT {
        let mut name_len_0: core::ffi::c_int = 0;
        let mut name_0: *const WCHAR =
            msi_record_get_string(rec, 1 as UINT, &raw mut name_len_0);
        let mut type_0: *const WCHAR = msi_record_get_string(
            rec,
            2 as UINT,
            core::ptr::null_mut::<core::ffi::c_int>(),
        );
        let mut name_id: UINT = 0;
        let mut idx: UINT = 0;

        idx = _wtoi(msi_record_get_string(
            rec,
            3 as UINT,
            core::ptr::null_mut::<core::ffi::c_int>(),
        )) as UINT;
        (*colinfo.offset(idx.wrapping_sub(1) as isize)).number = idx;
        (*colinfo.offset(idx.wrapping_sub(1) as isize)).type_ =
            (_wtoi(type_0) as UINT) as UINT;

        r = msi_string2id(st, name_0, name_len_0, &raw mut name_id);
        if r == ERROR_SUCCESS as UINT {
            (*colinfo.offset(idx.wrapping_sub(1) as isize)).colname =
                msi_string_lookup(st, name_id, core::ptr::null_mut::<core::ffi::c_int>())
                    as LPCWSTR;
        } else {
            ERR!(
                "column name %s is not defined in strings table\n",
                wine_dbgstr_w(name_0)
            );
        }
        msiobj_release(&raw mut (*rec).hdr);
    }
    MSI_ViewClose(q);
    msiobj_release(&raw mut (*q).hdr);

    memcpy(
        colinfo as *mut core::ffi::c_void,
        (*tv).columns as *const core::ffi::c_void,
        ((*tv).num_cols as size_t).wrapping_mul(core::mem::size_of::<column_info_tag>() as size_t),
    );
    (*tv).columns = colinfo;
    (*tv).num_cols = (*tv).num_cols.wrapping_add(add_col);
    *view = tv as *mut MSIVIEW;
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_CommitTables(db: *mut MSIDATABASE) -> UINT {
    let mut r: UINT = 0;
    let mut bytes_per_strref: UINT = 0;
    let mut hr: HRESULT;
    let mut table: *mut MSITABLE = core::ptr::null_mut();

    r = msi_save_string_table((*db).strings as *const string_table, (*db).storage, core::ptr::addr_of_mut!(bytes_per_strref));
    if r != ERROR_SUCCESS {
        WARN!("failed to save string table r=%08x\n", r);
        return r;
    }

    table = ((*db).tables.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSITABLE, entry) as isize))
        as *mut MSITABLE;
    while core::ptr::addr_of_mut!((*table).entry) != core::ptr::addr_of_mut!((*db).tables) {
        r = save_table(db, table as *mut MSITABLE, bytes_per_strref);
        if r != ERROR_SUCCESS {
            WARN!(
                "failed to save table %s (r=%08x)\n",
                debugstr_w(core::ptr::addr_of_mut!((*table).name) as *mut WCHAR),
                r
            );
            return r;
        }
        table = ((*table).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSITABLE, entry) as isize))
            as *mut MSITABLE;
    }

    hr = IStorage_Commit((*db).storage, 0);
    if hr < 0 {
        WARN!("failed to commit changes %#lx\n", hr);
        r = ERROR_FUNCTION_FAILED;
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_DatabaseIsTablePersistent(
    mut db: *mut MSIDATABASE,
    mut table: LPCWSTR,
) -> MSICONDITION {
    let mut t: *mut MSITABLE = core::ptr::null_mut::<MSITABLE>();
    let mut r: UINT = 0;
    WINE_TRACE!("%p %s\n", db, debugstr_w(table as *const WCHAR));
    if table.is_null() {
        return MSICONDITION_ERROR;
    }
    r = get_table(db, table, &raw mut t);
    if r != ERROR_SUCCESS {
        return MSICONDITION_NONE;
    }
    return (*t).persistent;
}

unsafe extern "C" fn read_raw_int(data: *const BYTE, col: UINT, bytes: UINT) -> UINT {
    let mut ret: UINT = 0;
    let mut i: UINT;

    i = 0;
    while i < bytes {
        ret = ret.wrapping_add(
            ((*data.offset(col.wrapping_add(i) as isize) as ::core::ffi::c_int)
                << i.wrapping_mul(8)) as UINT,
        );
        i = i.wrapping_add(1);
    }

    return ret;
}

unsafe extern "C" fn record_encoded_stream_name(
    tv: *const table_view,
    rec: *mut MSIRECORD,
    pstname: *mut *mut WCHAR,
) -> UINT {
    let mut r: UINT = 0;
    let mut len: DWORD = 0;
    let mut name: *mut WCHAR = core::ptr::null_mut();

    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        TRACE!("%p %p\n", tv, rec);
    }

    r = record_stream_name(tv, rec, core::ptr::null_mut(), core::ptr::addr_of_mut!(len));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    len = len.wrapping_add(1);

    name = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()))
        as *mut WCHAR;
    if name.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    r = record_stream_name(tv, rec, name, core::ptr::addr_of_mut!(len));
    if r != ERROR_SUCCESS as UINT {
        free(name as *mut core::ffi::c_void);
        return r;
    }

    *pstname = encode_streamname((FALSE) as BOOL, name);
    free(name as *mut core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_transform_record(
    tv: *const table_view,
    st: *const string_table,
    stg: *mut IStorage,
    mut rawdata: *const BYTE,
    bytes_per_strref: UINT,
) -> *mut MSIRECORD {
    let mut i: UINT = 0;
    let mut val: UINT = 0;
    let mut ofs: UINT = 0;
    let mut mask: USHORT = 0;
    let columns: *mut column_info_tag = (*tv).columns;
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();

    mask = ((*rawdata.add(0 as usize) as USHORT)
        | ((*rawdata.add(1 as usize) as USHORT) << 8))
        as USHORT;
    rawdata = rawdata.add(2 as usize);

    rec = MSI_CreateRecord((*tv).num_cols);
    if rec.is_null() {
        return rec;
    }

    i = 0;
    while i < (*tv).num_cols {
        if (mask as UINT) & 1 != 0
            && i >= ((mask as UINT) >> 8)
        {
            break;
        }
        /* all keys must be present */
        if (!(mask as UINT) & 1) != 0
            && (!(*columns.add(i as usize)).type_ & (MSITYPE_KEY as UINT)) != 0
            && ((1 << i) & !(mask as UINT)) != 0
        {
            // continue
        } else {
            if MSITYPE_IS_BINARY!((*(*tv).columns.add(i as usize)).type_) != false {
                let mut encname: LPWSTR = core::ptr::null_mut();
                let mut stm: *mut IStream = core::ptr::null_mut();
                let mut r: UINT = 0;

                ofs = ofs.wrapping_add(bytes_per_column(
                    (*tv).db,
                    columns.add(i as usize),
                    bytes_per_strref,
                ));

                r = record_encoded_stream_name(tv, rec, core::ptr::addr_of_mut!(encname));
                if r != ERROR_SUCCESS {
                    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
                    return core::ptr::null_mut();
                }
                r = IStorage_OpenStream(
                    stg,
                    encname as LPCWSTR,
                    core::ptr::null_mut(),
                    (STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(stm),
                ) as UINT;
                if r != ERROR_SUCCESS {
                    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
                    free(encname as *mut core::ffi::c_void);
                    return core::ptr::null_mut();
                }

                MSI_RecordSetStream(rec, i.wrapping_add(1), stm);

                free(encname as *mut core::ffi::c_void);
            } else if (*columns.add(i as usize)).type_ & (MSITYPE_STRING as UINT) != 0 {
                let mut len: core::ffi::c_int = 0;
                let mut sval: *const WCHAR = core::ptr::null();

                val = read_raw_int(rawdata, ofs, bytes_per_strref);
                sval = msi_string_lookup(st, val, core::ptr::addr_of_mut!(len));
                msi_record_set_string(rec, i.wrapping_add(1), sval, len);

                ofs = ofs.wrapping_add(bytes_per_strref);
            } else {
                let n: UINT = bytes_per_column(
                    (*tv).db,
                    columns.add(i as usize),
                    bytes_per_strref,
                );
                match n {
                    2 => {
                        val = read_raw_int(rawdata, ofs, n);
                        if val != 0 {
                            MSI_RecordSetInteger(
                                rec,
                                i.wrapping_add(1),
                                val.wrapping_sub(0x8000) as core::ffi::c_int,
                            );
                        }
                    }
                    4 => {
                        val = read_raw_int(rawdata, ofs, n);
                        if val != 0 {
                            MSI_RecordSetInteger(
                                rec,
                                i.wrapping_add(1),
                                (val ^ 0x80000000) as core::ffi::c_int,
                            );
                        }
                    }
                    _ => {
                        ERR!("oops - unknown column width %d\n", n);
                    }
                }
                ofs = ofs.wrapping_add(n);
            }
        }
        i = i.wrapping_add(1);
    }
    return rec;
}
unsafe extern "C" fn dump_table(st: *const string_table, rawdata: *const USHORT, rawsize: UINT) {
    let mut i: UINT;
    i = 0;
    while i < (rawsize / 2) {
        let mut len: core::ffi::c_int = 0;
        let sval: *const WCHAR = msi_string_lookup(
            st,
            *rawdata.add(i as usize) as UINT,
            core::ptr::addr_of_mut!(len),
        );
        wine_dbg_printf(
            b" %04x %s\n\0".as_ptr() as *const core::ffi::c_char,
            *rawdata.add(i as usize) as core::ffi::c_int,
            debugstr_wn(sval, len),
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn record_to_row(tv: *const table_view, rec: *mut MSIRECORD) -> *mut UINT {
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut data: *mut UINT;
    data = malloc(((*tv).num_cols as usize).wrapping_mul(core::mem::size_of::<UINT>())) as *mut UINT;
    i = 0;
    while i < (*tv).num_cols {
        'body: {
            *data.offset(i as isize) = 0;

            if (!(*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_KEY as u32)) != 0 {
                break 'body;
            }

            /* turn the transform column value into a row value */
            if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_STRING as u32)) != 0
                && (MSITYPE_IS_BINARY!((*(*tv).columns.offset(i as isize)).type_) == false)
            {
                let mut len: core::ffi::c_int = 0;
                let str: *const WCHAR = msi_record_get_string(rec, i.wrapping_add(1), core::ptr::addr_of_mut!(len));
                if !str.is_null() {
                    r = msi_string2id((*(*tv).db).strings as *const _, str, len, data.offset(i as isize) as *mut UINT);

                    /* if there's no matching string in the string table,
                       these keys can't match any record, so fail now. */
                    if r != ERROR_SUCCESS {
                        free(data as *mut core::ffi::c_void);
                        return core::ptr::null_mut();
                    }
                } else {
                    *data.offset(i as isize) = 0;
                }
            } else {
                if int_to_table_storage(
                    tv,
                    i.wrapping_add(1),
                    MSI_RecordGetInteger(rec, i.wrapping_add(1)),
                    data.offset(i as isize) as *mut UINT,
                ) != 0
                {
                    free(data as *mut core::ffi::c_void);
                    return core::ptr::null_mut();
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return data;
}

unsafe extern "C" fn row_matches(
    tv: *mut table_view,
    row: UINT,
    data: *const UINT,
    column: *mut UINT,
) -> UINT {
    let mut i: UINT = 0;
    let mut r: UINT;
    let mut x: UINT = 0;
    let mut ret: UINT = ERROR_FUNCTION_FAILED;

    i = 0;
    while i < (*tv).num_cols {
        if (!(*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_KEY as UINT)) == 0 {
            /* turn the transform column value into a row value */
            r = TABLE_fetch_int(
                core::ptr::addr_of_mut!((*tv).view),
                row,
                i.wrapping_add(1),
                core::ptr::addr_of_mut!(x),
            );
            if r != ERROR_SUCCESS {
                ERR!("TABLE_fetch_int shouldn't fail here\n");
                break;
            }

            /* if this key matches, move to the next column */
            if x != *data.offset(i as isize) {
                ret = ERROR_FUNCTION_FAILED;
                break;
            }
            if !column.is_null() {
                *column = i;
            }
            ret = ERROR_SUCCESS;
        }
        i = i.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn table_find_row(tv: *mut table_view, rec: *mut MSIRECORD, row: *mut UINT, column: *mut UINT) -> UINT {
    let mut i: UINT = 0;
    let mut r: UINT = ERROR_FUNCTION_FAILED;
    let mut data: *mut UINT = core::ptr::null_mut();

    data = record_to_row(tv, rec);
    if data.is_null() {
        return r;
    }
    i = 0;
    while i < (*(*tv).table).row_count {
        r = row_matches(tv, i, data, column);
        if r == ERROR_SUCCESS {
            *row = i;
            break;
        }
        i = i.wrapping_add(1);
    }
    free(data as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn table_load_transform(
    db: *mut MSIDATABASE,
    stg: *mut IStorage,
    st: *mut string_table,
    transform: *mut transform_data,
    bytes_per_strref: UINT,
    err_cond: ::core::ffi::c_int,
) -> UINT {
    let mut rawdata: *mut BYTE = core::ptr::null_mut();
    let mut tv: *mut table_view = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut n: UINT = 0;
    let mut sz: UINT = 0;
    let mut i: UINT = 0;
    let mut mask: UINT = 0;
    let mut num_cols: UINT = 0;
    let mut colcol: UINT = 0;
    let mut rawsize: UINT = 0;
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut coltable: [WCHAR; 32] = [0; 32];
    let mut name: *const WCHAR = core::ptr::null();

    if transform.is_null() {
        return ERROR_SUCCESS;
    }

    name = (*transform).name as *const WCHAR;

    coltable[0] = 0;

    /* read the transform data */
    read_stream_data(
        stg,
        name,
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!(rawdata),
        core::ptr::addr_of_mut!(rawsize),
    );
    if rawdata.is_null() {
        return ERROR_INVALID_TABLE;
    }

    'err: {
        /* create a table view */
        if (err_cond & (MSITRANSFORM_ERROR_VIEWTRANSFORM as ::core::ffi::c_int)) != 0 {
            r = TransformView_Create(
                db,
                st,
                name,
                core::ptr::addr_of_mut!(tv) as *mut *mut MSIVIEW,
            );
        } else {
            r = TABLE_CreateView(
                db,
                name,
                core::ptr::addr_of_mut!(tv) as *mut *mut MSIVIEW,
            );
        }
        if r != ERROR_SUCCESS {
            break 'err;
        }

        r = (*(*tv).view.ops)
            .execute
            .unwrap_unchecked()(
            core::ptr::addr_of_mut!((*tv).view),
            core::ptr::null_mut(),
        );
        if r != ERROR_SUCCESS {
            break 'err;
        }

        /* interpret the data */
        n = 0;
        while n < rawsize {
            mask = (*rawdata.offset(n as isize) as UINT)
                | ((*rawdata.offset(n.wrapping_add(1) as isize) as UINT)
                    << 8);
            if (mask & 1) != 0 {
                /*
                 * if the low bit is set, columns are continuous and
                 * the number of columns is specified in the high byte
                 */
                sz = 2;
                num_cols = mask >> 8;
                if num_cols > (*tv).num_cols {
                    ERR!(
                        "excess columns in transform: %u > %u\n",
                        num_cols,
                        (*tv).num_cols
                    );
                    break;
                }

                i = 0;
                while i < num_cols {
                    if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_STRING as UINT)) != 0
                        && MSITYPE_IS_BINARY!((*(*tv).columns.offset(i as isize)).type_) == false
                    {
                        sz = sz.wrapping_add(bytes_per_strref);
                    } else {
                        sz = sz.wrapping_add(bytes_per_column(
                            (*tv).db,
                            (*tv).columns.offset(i as isize) as *mut column_info_tag,
                            bytes_per_strref,
                        ));
                    }
                    i = i.wrapping_add(1);
                }
            } else {
                /*
                 * If the low bit is not set, mask is a bitmask.
                 * Excepting for key fields, which are always present,
                 *  each bit indicates that a field is present in the transform record.
                 *
                 * mask == 0 is a special case ... only the keys will be present
                 * and it means that this row should be deleted.
                 */
                sz = 2;
                num_cols = (*tv).num_cols;
                i = 0;
                while i < num_cols {
                    if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_KEY as UINT)) != 0
                        || ((1 << i) & mask) != 0
                    {
                        if ((*(*tv).columns.offset(i as isize)).type_ & (MSITYPE_STRING as UINT)) != 0
                            && MSITYPE_IS_BINARY!((*(*tv).columns.offset(i as isize)).type_) == false
                        {
                            sz = sz.wrapping_add(bytes_per_strref);
                        } else {
                            sz = sz.wrapping_add(bytes_per_column(
                                (*tv).db,
                                (*tv).columns.offset(i as isize) as *mut column_info_tag,
                                bytes_per_strref,
                            ));
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }

            /* check we didn't run of the end of the table */
            if n.wrapping_add(sz) > rawsize {
                ERR!("borked.\n");
                dump_table(st, rawdata as *mut USHORT, rawsize);
                break;
            }

            rec = get_transform_record(
                tv,
                st,
                stg,
                rawdata.offset(n as isize),
                bytes_per_strref,
            );
            if !rec.is_null() {
                let mut table: [WCHAR; 32] = [0; 32];
                let mut sz: DWORD = 32;
                let mut number: UINT = MSI_NULL_INTEGER;
                let mut row: UINT = 0;

                if wcscmp(name, RUSTCONV_WSTR_A614D98E5298.as_ptr()) == 0 {
                    MSI_RecordGetStringW(
                        rec,
                        1,
                        table.as_mut_ptr(),
                        core::ptr::addr_of_mut!(sz),
                    );
                    number = (MSI_RecordGetInteger(rec, 2)) as UINT;

                    /*
                     * Native msi seems writes nul into the Number (2nd) column of
                     * the _Columns table when there are new columns
                     */
                    if number == MSI_NULL_INTEGER {
                        /* reset the column number on a new table */
                        if wcscmp(coltable.as_mut_ptr(), table.as_mut_ptr()) != 0 {
                            colcol = 0;
                            lstrcpyW(coltable.as_mut_ptr(), table.as_mut_ptr());
                        }

                        /* fix nul column numbers */
                        colcol = colcol.wrapping_add(1);
                        MSI_RecordSetInteger(
                            rec,
                            2,
                            colcol as ::core::ffi::c_int,
                        );
                    }
                }

                if TRACE_ON!(__wine_dbch_msidb) != 0 {
                    dump_record(rec);
                }

                if !(*tv).table.is_null() {
                    r = table_find_row(
                        tv,
                        rec,
                        core::ptr::addr_of_mut!(row),
                        core::ptr::null_mut(),
                    );
                } else {
                    r = ERROR_FUNCTION_FAILED;
                }
                if r == ERROR_SUCCESS {
                    if mask == 0 {
                        r = (*(*tv).view.ops)
                            .delete_row
                            .unwrap_unchecked()(
                            core::ptr::addr_of_mut!((*tv).view),
                            row,
                        );
                        if r != ERROR_SUCCESS {
                            WARN!("failed to delete row %u\n", r);
                        }
                    } else if (mask & 1) != 0 {
                        r = (*(*tv).view.ops)
                            .set_row
                            .unwrap_unchecked()(
                            core::ptr::addr_of_mut!((*tv).view),
                            row,
                            rec,
                            (1 << (*tv).num_cols) - 1,
                        );
                        if r != ERROR_SUCCESS {
                            WARN!("failed to modify row %u\n", r);
                        }
                    } else {
                        r = (*(*tv).view.ops)
                            .set_row
                            .unwrap_unchecked()(
                            core::ptr::addr_of_mut!((*tv).view),
                            row,
                            rec,
                            mask,
                        );
                        if r != ERROR_SUCCESS {
                            WARN!("failed to modify row %u\n", r);
                        }
                    }
                } else {
                    r = (*(*tv).view.ops)
                        .insert_row
                        .unwrap_unchecked()(
                        core::ptr::addr_of_mut!((*tv).view),
                        rec,
                        -(1 as ::core::ffi::c_int) as UINT,
                        (FALSE as i32),
                    );
                    if r != ERROR_SUCCESS {
                        WARN!("failed to insert row %u\n", r);
                    }
                }

                if ((err_cond & (MSITRANSFORM_ERROR_VIEWTRANSFORM as ::core::ffi::c_int)) == 0)
                    && wcscmp(name, RUSTCONV_WSTR_A614D98E5298.as_ptr()) == 0
                {
                    update_table_columns(db, table.as_mut_ptr());
                }

                msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
            }

            n = n.wrapping_add(sz);
        }
    }

    /* no need to free the table, it's associated with the database */
    free(rawdata as *mut ::core::ffi::c_void);
    if !tv.is_null() {
        (*(*tv).view.ops).delete.unwrap_unchecked()(
            core::ptr::addr_of_mut!((*tv).view),
        );
    }

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_table_apply_transform(
    db: *mut MSIDATABASE,
    stg: *mut IStorage,
    err_cond: core::ffi::c_int,
) -> UINT {
    let mut transforms: list = core::mem::zeroed();
    let mut stgenum: *mut IEnumSTATSTG = core::ptr::null_mut();
    let mut transform: *mut transform_data = core::ptr::null_mut();
    let mut tables: *mut transform_data = core::ptr::null_mut();
    let mut columns: *mut transform_data = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut stat: STATSTG = core::mem::zeroed();
    let mut strings: *mut string_table = core::ptr::null_mut();
    let mut ret: UINT = ERROR_FUNCTION_FAILED;
    let mut bytes_per_strref: UINT = 0;
    let mut property_update: BOOL = (FALSE) as BOOL;
    let mut transform_view: *mut MSIVIEW = core::ptr::null_mut();

    'end: {
        strings = msi_load_string_table(stg, core::ptr::addr_of_mut!(bytes_per_strref));
        if strings.is_null() {
            break 'end;
        }

        hr = IStorage_EnumElements(
            stg,
            0,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(stgenum),
        );
        if hr < 0 {
            break 'end;
        }

        list_init(core::ptr::addr_of_mut!(transforms));

        while TRUE != 0 {
            let mut tv: *mut table_view = core::ptr::null_mut();
            let mut name: [WCHAR; 0x40] = [0; 0x40];
            let mut count: ULONG = 0;

            hr = IEnumSTATSTG_Next(
                stgenum,
                1,
                core::ptr::addr_of_mut!(stat),
                core::ptr::addr_of_mut!(count),
            );
            if hr < 0 || count == 0 {
                break;
            }

            decode_streamname(stat.pwcsName as LPCWSTR, name.as_mut_ptr() as LPWSTR);
            CoTaskMemFree(stat.pwcsName as LPVOID);
            if name[0] != 0x4840 {
                continue;
            }

            if wcscmp(
                name.as_mut_ptr().offset(1),
                RUSTCONV_WSTR_3480530067B8.as_ptr(),
            ) == 0
                || wcscmp(
                    name.as_mut_ptr().offset(1),
                    RUSTCONV_WSTR_4C801428768E.as_ptr(),
                ) == 0
            {
                continue;
            }

            transform = calloc(
                1,
                (core::mem::size_of::<transform_data>() as size_t) as _,
            ) as *mut transform_data;
            if transform.is_null() {
                break;
            }

            list_add_tail(
                core::ptr::addr_of_mut!(transforms),
                core::ptr::addr_of_mut!((*transform).entry),
            );

            (*transform).name = wcsdup(
                name.as_mut_ptr().offset(1),
            ) as LPWSTR;

            if wcscmp((*transform).name, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr()) == 0 {
                tables = transform;
            } else if wcscmp((*transform).name, RUSTCONV_WSTR_A614D98E5298.as_ptr()) == 0 {
                columns = transform;
            } else if wcscmp((*transform).name, RUSTCONV_WSTR_E8ECEDB861EA.as_ptr()) == 0 {
                property_update = (TRUE) as BOOL;
            }

            /* load the table */
            if TABLE_CreateView(
                db,
                (*transform).name,
                core::ptr::addr_of_mut!(tv) as *mut *mut MSIVIEW,
            ) != ERROR_SUCCESS
            {
                continue;
            }

            if (*(*tv).view.ops)
                .execute
                .unwrap_unchecked()(
                core::ptr::addr_of_mut!((*tv).view),
                core::ptr::null_mut(),
            ) != ERROR_SUCCESS
            {
                (*(*tv).view.ops).delete.unwrap_unchecked()(
                    core::ptr::addr_of_mut!((*tv).view),
                );
                continue;
            }

            (*(*tv).view.ops).delete.unwrap_unchecked()(
                core::ptr::addr_of_mut!((*tv).view),
            );
        }

        if (err_cond & (MSITRANSFORM_ERROR_VIEWTRANSFORM as core::ffi::c_int)) != 0 {
            let create_query: [WCHAR; 228] = [
    0x0043u16, 0x0052, 0x0045, 0x0041, 0x0054, 0x0045, 0x0020, 0x0054, 0x0041, 0x0042,
    0x004C, 0x0045, 0x0020, 0x0060, 0x005F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073,
    0x0066, 0x006F, 0x0072, 0x006D, 0x0056, 0x0069, 0x0065, 0x0077, 0x0060, 0x0020,
    0x0028, 0x0020, 0x0060, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0060, 0x0020,
    0x0043, 0x0048, 0x0041, 0x0052, 0x0028, 0x0030, 0x0029, 0x0020, 0x004E, 0x004F,
    0x0054, 0x0020, 0x004E, 0x0055, 0x004C, 0x004C, 0x0020, 0x0054, 0x0045, 0x004D,
    0x0050, 0x004F, 0x0052, 0x0041, 0x0052, 0x0059, 0x002C, 0x0020, 0x0060, 0x0043,
    0x006F, 0x006C, 0x0075, 0x006D, 0x006E, 0x0060, 0x0020, 0x0043, 0x0048, 0x0041,
    0x0052, 0x0028, 0x0030, 0x0029, 0x0020, 0x004E, 0x004F, 0x0054, 0x0020, 0x004E,
    0x0055, 0x004C, 0x004C, 0x0020, 0x0054, 0x0045, 0x004D, 0x0050, 0x004F, 0x0052,
    0x0041, 0x0052, 0x0059, 0x002C, 0x0020, 0x0060, 0x0052, 0x006F, 0x0077, 0x0060,
    0x0020, 0x0043, 0x0048, 0x0041, 0x0052, 0x0028, 0x0030, 0x0029, 0x0020, 0x0054,
    0x0045, 0x004D, 0x0050, 0x004F, 0x0052, 0x0041, 0x0052, 0x0059, 0x002C, 0x0020,
    0x0060, 0x0044, 0x0061, 0x0074, 0x0061, 0x0060, 0x0020, 0x0043, 0x0048, 0x0041,
    0x0052, 0x0028, 0x0030, 0x0029, 0x0020, 0x0054, 0x0045, 0x004D, 0x0050, 0x004F,
    0x0052, 0x0041, 0x0052, 0x0059, 0x002C, 0x0020, 0x0060, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0060, 0x0020, 0x0043, 0x0048, 0x0041, 0x0052,
    0x0028, 0x0030, 0x0029, 0x0020, 0x0054, 0x0045, 0x004D, 0x0050, 0x004F, 0x0052,
    0x0041, 0x0052, 0x0059, 0x0020, 0x0050, 0x0052, 0x0049, 0x004D, 0x0041, 0x0052,
    0x0059, 0x0020, 0x004B, 0x0045, 0x0059, 0x0020, 0x0060, 0x0054, 0x0061, 0x0062,
    0x006C, 0x0065, 0x0060, 0x002C, 0x0020, 0x0060, 0x0043, 0x006F, 0x006C, 0x0075,
    0x006D, 0x006E, 0x0060, 0x002C, 0x0020, 0x0060, 0x0052, 0x006F, 0x0077, 0x0060,
    0x0020, 0x0029, 0x0020, 0x0048, 0x004F, 0x004C, 0x0044, 0x0000,
];

            let mut query: *mut MSIQUERY = core::ptr::null_mut();
            let mut r: UINT = 0;

            r = MSI_DatabaseOpenViewW(
                db,
                create_query.as_ptr(),
                core::ptr::addr_of_mut!(query),
            );
            if r != ERROR_SUCCESS {
                break 'end;
            }

            r = MSI_ViewExecute(query, core::ptr::null_mut());
            if r == ERROR_SUCCESS {
                MSI_ViewClose(query);
            }
            msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
            if r != ERROR_BAD_QUERY_SYNTAX && r != ERROR_SUCCESS {
                break 'end;
            }

            if TABLE_CreateView(
                db,
                RUSTCONV_WSTR_B2891911E7DC.as_ptr(),
                core::ptr::addr_of_mut!(transform_view) as *mut *mut MSIVIEW,
            ) != ERROR_SUCCESS
            {
                break 'end;
            }

            if r == ERROR_BAD_QUERY_SYNTAX {
                (*(*transform_view).ops)
                    .add_ref
                    .unwrap_unchecked()(transform_view);
            }

            r = (*(*transform_view).ops)
                .add_column
                .unwrap_unchecked()(
                transform_view,
                RUSTCONV_WSTR_3AD33953A668.as_ptr(),
                (MSITYPE_TEMPORARY | MSITYPE_NULLABLE | 0x402) as i32,
                (FALSE as i32),
            );
            if r != ERROR_SUCCESS {
                break 'end;
            }
        }

        /*
         * Apply _Tables and _Columns transforms first so that
         * the table metadata is correct, and empty tables exist.
         */
        ret = table_load_transform(db, stg, strings, tables, bytes_per_strref, err_cond);
        if ret != ERROR_SUCCESS && ret != ERROR_INVALID_TABLE {
            break 'end;
        }

        ret = table_load_transform(db, stg, strings, columns, bytes_per_strref, err_cond);
        if ret != ERROR_SUCCESS && ret != ERROR_INVALID_TABLE {
            break 'end;
        }

        ret = ERROR_SUCCESS;

        while list_empty(core::ptr::addr_of_mut!(transforms)) == 0 {
            transform = (list_head(core::ptr::addr_of_mut!(transforms))
                as *mut u8)
                .sub(core::mem::offset_of!(transform_data, entry))
                as *mut transform_data;

            if wcscmp((*transform).name, RUSTCONV_WSTR_A614D98E5298.as_ptr()) != 0
                && wcscmp((*transform).name, RUSTCONV_WSTR_2AE68E0DF85B.as_ptr()) != 0
                && ret == ERROR_SUCCESS
            {
                ret = table_load_transform(
                    db,
                    stg,
                    strings,
                    transform,
                    bytes_per_strref,
                    err_cond,
                );
            }

            list_remove(core::ptr::addr_of_mut!((*transform).entry));
            free((*transform).name as *mut core::ffi::c_void);
            free(transform as *mut core::ffi::c_void);
        }

        if ret == ERROR_SUCCESS {
            append_storage_to_db(db, stg);
            if property_update != 0 {
                msi_clone_properties(db);
            }
        }
    }

    // end:
    if !stgenum.is_null() {
        IEnumSTATSTG_Release(stgenum);
    }
    if !strings.is_null() {
        msi_destroy_stringtable(strings);
    }
    if !transform_view.is_null() {
        let mut table: *mut tagMSITABLE =
            (*(transform_view as *mut table_view)).table as *mut tagMSITABLE;

        if ret != ERROR_SUCCESS {
            (*(*transform_view).ops)
                .release
                .unwrap_unchecked()(transform_view);
        }

        if wcscmp(
            (*(*table)
                .colinfo
                .offset((*table).col_count.wrapping_sub(1) as isize))
            .colname,
            RUSTCONV_WSTR_3AD33953A668.as_ptr(),
        ) == 0
        {
            TABLE_remove_column(
                transform_view,
                (*(*table)
                    .colinfo
                    .offset((*table).col_count.wrapping_sub(1) as isize))
                .number,
            );
        }

        (*(*transform_view).ops)
            .delete
            .unwrap_unchecked()(transform_view);
    }

    return ret;
}
