// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_4673EE32E58F: [u16; 41] = [
    0x003Au16, 0x003A, 0x0044, 0x0061, 0x0074, 0x0061, 0x0053, 0x0070, 0x0061, 0x0063,
    0x0065, 0x002F, 0x0053, 0x0074, 0x006F, 0x0072, 0x0061, 0x0067, 0x0065, 0x002F,
    0x004D, 0x0053, 0x0043, 0x006F, 0x006D, 0x0070, 0x0072, 0x0065, 0x0073, 0x0073,
    0x0065, 0x0064, 0x002F, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_97DA71DD6088: [u16; 45] = [
    0x003Au16, 0x003A, 0x0044, 0x0061, 0x0074, 0x0061, 0x0053, 0x0070, 0x0061, 0x0063,
    0x0065, 0x002F, 0x0053, 0x0074, 0x006F, 0x0072, 0x0061, 0x0067, 0x0065, 0x002F,
    0x004D, 0x0053, 0x0043, 0x006F, 0x006D, 0x0070, 0x0072, 0x0065, 0x0073, 0x0073,
    0x0065, 0x0064, 0x002F, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C,
    0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
pub static RUSTCONV_WSTR_E92DEE4BF53C: [u16; 106] = [
    0x003Au16, 0x003A, 0x0044, 0x0061, 0x0074, 0x0061, 0x0053, 0x0070, 0x0061, 0x0063,
    0x0065, 0x002F, 0x0053, 0x0074, 0x006F, 0x0072, 0x0061, 0x0067, 0x0065, 0x002F,
    0x004D, 0x0053, 0x0043, 0x006F, 0x006D, 0x0070, 0x0072, 0x0065, 0x0073, 0x0073,
    0x0065, 0x0064, 0x002F, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x0066, 0x006F,
    0x0072, 0x006D, 0x002F, 0x007B, 0x0037, 0x0046, 0x0043, 0x0032, 0x0038, 0x0039,
    0x0034, 0x0030, 0x002D, 0x0039, 0x0044, 0x0033, 0x0031, 0x002D, 0x0031, 0x0031,
    0x0044, 0x0030, 0x002D, 0x0039, 0x0042, 0x0032, 0x0037, 0x002D, 0x0030, 0x0030,
    0x0041, 0x0030, 0x0043, 0x0039, 0x0031, 0x0045, 0x0039, 0x0043, 0x0037, 0x0043,
    0x007D, 0x002F, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065,
    0x0044, 0x0061, 0x0074, 0x0061, 0x002F, 0x0052, 0x0065, 0x0073, 0x0065, 0x0074,
    0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut _chm_pmgl_marker: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"PMGL") };

static mut _chm_pmgi_marker: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"PMGI") };

pub const CHM_NULL_FD: HANDLE = (-1isize) as HANDLE;
pub const CHM_MAX_BLOCKS_CACHED: i32 = 5;
pub const CHM_PARAM_MAX_BLOCKS_CACHED: i32 = 0;

pub type UChar = u8;
pub type Int16 = i16;
pub type UInt16 = u16;
pub type Int32 = i32;
pub type UInt32 = u32;
pub type Int64 = i64;
pub type UInt64 = u64;

pub const _CHM_ITSF_V2_LEN: usize = 0x58;
pub const _CHM_ITSF_V3_LEN: usize = 0x60;

#[repr(C)]
pub struct chmItsfHeader {
    pub signature: [i8; 4],
    pub version: Int32,
    pub header_len: Int32,
    pub unknown_000c: Int32,
    pub last_modified: UInt32,
    pub lang_id: UInt32,
    pub dir_uuid: [UChar; 16],
    pub stream_uuid: [UChar; 16],
    pub unknown_offset: UInt64,
    pub unknown_len: UInt64,
    pub dir_offset: UInt64,
    pub dir_len: UInt64,
    pub data_offset: UInt64,
}

pub const _CHM_ITSP_V1_LEN: usize = 0x54;

#[repr(C)]
pub struct chmItspHeader {
    pub signature: [i8; 4],
    pub version: Int32,
    pub header_len: Int32,
    pub unknown_000c: Int32,
    pub block_len: UInt32,
    pub blockidx_intvl: Int32,
    pub index_depth: Int32,
    pub index_root: Int32,
    pub index_head: Int32,
    pub unknown_0024: Int32,
    pub num_blocks: UInt32,
    pub unknown_002c: Int32,
    pub lang_id: UInt32,
    pub system_uuid: [UChar; 16],
    pub unknown_0044: [UChar; 16],
}

pub const _CHM_PMGL_LEN: usize = 0x14;

#[repr(C)]
pub struct chmPmglHeader {
    pub signature: [i8; 4],
    pub free_space: UInt32,
    pub unknown_0008: UInt32,
    pub block_prev: Int32,
    pub block_next: Int32,
}

pub const _CHM_PMGI_LEN: usize = 0x08;

#[repr(C)]
pub struct chmPmgiHeader {
    pub signature: [i8; 4],
    pub free_space: UInt32,
}

pub const _CHM_LZXC_RESETTABLE_V1_LEN: usize = 0x28;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct chmLzxcResetTable {
    pub version: UInt32,
    pub block_count: UInt32,
    pub unknown: UInt32,
    pub table_offset: UInt32,
    pub uncompressed_len: UInt64,
    pub compressed_len: UInt64,
    pub block_len: UInt64,
}

pub const _CHM_LZXC_MIN_LEN: usize = 0x18;
pub const _CHM_LZXC_V2_LEN: usize = 0x1c;

#[repr(C)]
pub struct chmLzxcControlData {
    pub size: UInt32,
    pub signature: [i8; 4],
    pub version: UInt32,
    pub resetInterval: UInt32,
    pub windowSize: UInt32,
    pub windowsPerReset: UInt32,
    pub unknown_18: UInt32,
}


unsafe extern "C" fn _unmarshal_char_array(
    pData: *mut *mut ::core::ffi::c_uchar,
    pLenRemain: *mut ::core::ffi::c_uint,
    dest: *mut ::core::ffi::c_char,
    count: ::core::ffi::c_int,
) -> BOOL {
    if count <= 0 || count as ::core::ffi::c_uint > *pLenRemain {
        return (FALSE) as BOOL;
    }
    memcpy(
        dest as *mut ::core::ffi::c_void,
        *pData as *const ::core::ffi::c_void,
        count as usize,
    );
    *pData = (*pData).offset(count as isize);
    *pLenRemain = (*pLenRemain).wrapping_sub(count as ::core::ffi::c_uint);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_uchar_array(pData: *mut *mut u8, pLenRemain: *mut u32, dest: *mut u8, count: i32) -> BOOL {
    if count <= 0 || (count as u32) > *pLenRemain {
        return (FALSE) as BOOL;
    }
    memcpy(dest as *mut core::ffi::c_void, *pData as *const core::ffi::c_void, count as usize);
    *pData = (*pData).offset(count as isize);
    *pLenRemain = (*pLenRemain).wrapping_sub(count as u32);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_int32(
    pData: *mut *mut u8,
    pLenRemain: *mut u32,
    dest: *mut Int32,
) -> BOOL {
    if 4 > *pLenRemain {
        return (FALSE) as BOOL;
    }
    *dest = ((*(*pData).offset(0 as isize) as Int32)
        | ((*(*pData).offset(1 as isize) as Int32) << 8)
        | ((*(*pData).offset(2 as isize) as Int32) << 16)
        | ((*(*pData).offset(3 as isize) as Int32) << 24))
        as Int32;
    *pData = (*pData).offset(4 as isize);
    *pLenRemain = (*pLenRemain).wrapping_sub(4);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_uint32(
    pData: *mut *mut UChar,
    pLenRemain: *mut ::core::ffi::c_uint,
    dest: *mut UInt32,
) -> BOOL {
    if 4 > *pLenRemain {
        return (FALSE) as BOOL;
    }
    *dest = ((*(*pData).offset(0 as isize) as UInt32)
        | ((*(*pData).offset(1 as isize) as UInt32) << 8)
        | ((*(*pData).offset(2 as isize) as UInt32) << 16)
        | ((*(*pData).offset(3 as isize) as UInt32) << 24))
        as UInt32;
    *pData = (*pData).offset(4 as isize);
    *pLenRemain = (*pLenRemain).wrapping_sub(4);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_int64(
    pData: *mut *mut UChar,
    pLenRemain: *mut UInt32,
    dest: *mut Int64,
) -> BOOL {
    let mut temp: Int64;
    let mut i: i32;
    if 8 > *pLenRemain {
        return (FALSE) as BOOL;
    }
    temp = 0 as Int64;
    i = 8 as i32;
    while i > 0 as i32 {
        temp <<= 8 as i32;
        temp |= *(*pData).offset((i - 1 as i32) as isize) as Int64;
        i -= 1;
    }
    *dest = temp;
    *pData = (*pData).offset(8 as isize);
    *pLenRemain = (*pLenRemain).wrapping_sub(8 as UInt32);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_uint64(
    pData: *mut *mut UChar,
    pLenRemain: *mut UInt32,
    dest: *mut UInt64,
) -> BOOL {
    let mut temp: UInt64 = 0;
    let mut i: Int32 = 8;
    if 8 > *pLenRemain {
        return (FALSE) as BOOL;
    }
    temp = 0;
    i = 8;
    while i > 0 {
        temp <<= 8;
        temp |= *(*pData).offset((i - 1) as isize) as UInt64;
        i -= 1;
    }
    *dest = temp;
    *pData = (*pData).offset(8 as isize);
    *pLenRemain = (*pLenRemain).wrapping_sub(8);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_uuid(
    mut pData: *mut *mut u8,
    mut pDataLen: *mut u32,
    mut dest: *mut u8,
) -> BOOL {
    return _unmarshal_uchar_array(pData, pDataLen, dest, 16);
}

unsafe extern "C" fn _unmarshal_itsf_header(pData: *mut *mut UChar, pDataLen: *mut UInt32, dest: *mut chmItsfHeader) -> BOOL {
    /* we only know how to deal with the 0x58 and 0x60 byte structures */
    if *pDataLen != (_CHM_ITSF_V2_LEN as u32) && *pDataLen != (_CHM_ITSF_V3_LEN as u32) {
        return (FALSE) as BOOL;
    }

    /* unmarshal common fields */
    _unmarshal_char_array(pData, pDataLen, core::ptr::addr_of_mut!((*dest).signature) as *mut ::core::ffi::c_char, 4);
    _unmarshal_int32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).version));
    _unmarshal_int32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).header_len));
    _unmarshal_int32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).unknown_000c));
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).last_modified));
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).lang_id));
    _unmarshal_uuid(pData, pDataLen, core::ptr::addr_of_mut!((*dest).dir_uuid) as *mut UChar);
    _unmarshal_uuid(pData, pDataLen, core::ptr::addr_of_mut!((*dest).stream_uuid) as *mut UChar);
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).unknown_offset));
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).unknown_len));
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).dir_offset));
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).dir_len));

    /* error check the data */
    /* XXX: should also check UUIDs, probably, though with a version 3 file,
     * current MS tools do not seem to use them.
     */
    if memcmp(
        core::ptr::addr_of_mut!((*dest).signature) as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        b"ITSF\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4,
    ) != 0
    {
        return (FALSE) as BOOL;
    }
    if (*dest).version == 2 {
        if (*dest).header_len < (_CHM_ITSF_V2_LEN as Int32) {
            return (FALSE) as BOOL;
        }
    } else if (*dest).version == 3 {
        if (*dest).header_len < (_CHM_ITSF_V3_LEN as Int32) {
            return (FALSE) as BOOL;
        }
    } else {
        return (FALSE) as BOOL;
    }

    /* now, if we have a V3 structure, unmarshal the rest.
     * otherwise, compute it
     */
    if (*dest).version == 3 {
        if *pDataLen != 0 {
            _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).data_offset));
        } else {
            return (FALSE) as BOOL;
        }
    } else {
        (*dest).data_offset = (*dest).dir_offset.wrapping_add((*dest).dir_len);
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn _unmarshal_itsp_header(
    pData: *mut *mut ::core::ffi::c_uchar,
    pDataLen: *mut ::core::ffi::c_uint,
    dest: *mut chmItspHeader,
) -> BOOL {
    /* we only know how to deal with a 0x54 byte structures */
    if *pDataLen != (_CHM_ITSP_V1_LEN as u32) {
        return (FALSE) as BOOL;
    }

    /* unmarshal fields */
    _unmarshal_char_array(pData, pDataLen, &raw mut (*dest).signature as *mut ::core::ffi::c_char, 4);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).version);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).header_len);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).unknown_000c);
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).block_len);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).blockidx_intvl);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).index_depth);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).index_root);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).index_head);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).unknown_0024);
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).num_blocks);
    _unmarshal_int32(pData, pDataLen, &raw mut (*dest).unknown_002c);
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).lang_id);
    _unmarshal_uuid(pData, pDataLen, &raw mut (*dest).system_uuid as *mut ::core::ffi::c_uchar);
    _unmarshal_uchar_array(pData, pDataLen, &raw mut (*dest).unknown_0044 as *mut ::core::ffi::c_uchar, 16);

    /* error check the data */
    if memcmp(
        &raw mut (*dest).signature as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        b"ITSP\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4,
    ) != 0
    {
        return (FALSE) as BOOL;
    }
    if (*dest).version != 1 {
        return (FALSE) as BOOL;
    }
    if (*dest).header_len != (_CHM_ITSP_V1_LEN as Int32) {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_pmgl_header(
    pData: *mut *mut ::core::ffi::c_uchar,
    pDataLen: *mut ::core::ffi::c_uint,
    dest: *mut chmPmglHeader,
) -> BOOL {
    /* we only know how to deal with a 0x14 byte structures */
    if *pDataLen != (_CHM_PMGL_LEN as u32) {
        return (FALSE) as BOOL;
    }

    /* unmarshal fields */
    _unmarshal_char_array(
        pData,
        pDataLen,
        core::ptr::addr_of_mut!((*dest).signature) as *mut ::core::ffi::c_char,
        4,
    );
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).free_space));
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).unknown_0008));
    _unmarshal_int32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).block_prev));
    _unmarshal_int32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).block_next));

    /* check structure */
    if memcmp(
        core::ptr::addr_of_mut!((*dest).signature) as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        core::ptr::addr_of!(_chm_pmgl_marker) as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as usize,
    ) != 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_pmgi_header(
    mut pData: *mut *mut ::core::ffi::c_uchar,
    mut pDataLen: *mut ::core::ffi::c_uint,
    mut dest: *mut chmPmgiHeader,
) -> BOOL {
    /* we only know how to deal with a 0x8 byte structures */
    if *pDataLen != _CHM_PMGI_LEN as ::core::ffi::c_uint {
        return (FALSE) as BOOL;
    }

    /* unmarshal fields */
    _unmarshal_char_array(
        pData,
        pDataLen,
        &raw mut (*dest).signature as *mut ::core::ffi::c_char,
        4 as ::core::ffi::c_int,
    );
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).free_space);

    /* check structure */
    if memcmp(
        &raw mut (*dest).signature as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        &raw const _chm_pmgi_marker as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as usize,
    ) != 0 as ::core::ffi::c_int
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_lzxc_reset_table(
    mut pData: *mut *mut ::core::ffi::c_uchar,
    mut pDataLen: *mut ::core::ffi::c_uint,
    mut dest: *mut chmLzxcResetTable,
) -> BOOL {
    /* we only know how to deal with a 0x28 byte structures */
    if *pDataLen != (_CHM_LZXC_RESETTABLE_V1_LEN as u32) {
        return (FALSE) as BOOL;
    }

    /* unmarshal fields */
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).version));
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).block_count));
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).unknown));
    _unmarshal_uint32(pData, pDataLen, core::ptr::addr_of_mut!((*dest).table_offset));
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).uncompressed_len));
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).compressed_len));
    _unmarshal_uint64(pData, pDataLen, core::ptr::addr_of_mut!((*dest).block_len));

    /* check structure */
    if (*dest).version != 2 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _unmarshal_lzxc_control_data(
    pData: *mut *mut ::core::ffi::c_uchar,
    pDataLen: *mut ::core::ffi::c_uint,
    dest: *mut chmLzxcControlData,
) -> BOOL {
    /* we want at least 0x18 bytes */
    if *pDataLen < (_CHM_LZXC_MIN_LEN as u32) {
        return (FALSE) as BOOL;
    }

    /* unmarshal fields */
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).size);
    _unmarshal_char_array(
        pData,
        pDataLen,
        &raw mut (*dest).signature as *mut ::core::ffi::c_char,
        4,
    );
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).version);
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).resetInterval);
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).windowSize);
    _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).windowsPerReset);

    if *pDataLen >= (_CHM_LZXC_V2_LEN as u32) {
        _unmarshal_uint32(pData, pDataLen, &raw mut (*dest).unknown_18);
    } else {
        (*dest).unknown_18 = 0;
    }

    if (*dest).version == 2 {
        (*dest).resetInterval = (*dest).resetInterval.wrapping_mul(0x8000);
        (*dest).windowSize = (*dest).windowSize.wrapping_mul(0x8000);
    }
    if (*dest).windowSize == 0 || (*dest).resetInterval == 0 {
        return (FALSE) as BOOL;
    }

    /* for now, only support resetInterval a multiple of windowSize/2 */
    if (*dest).windowSize == 1 {
        return (FALSE) as BOOL;
    }
    if (*dest)
        .resetInterval
        .wrapping_rem((*dest).windowSize.wrapping_div(2))
        != 0
    {
        return (FALSE) as BOOL;
    }

    /* check structure */
    if memcmp(
        &raw mut (*dest).signature as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        b"LZXC\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4,
    ) != 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _chm_fetch_bytes(
    h: *mut chmFile,
    buf: *mut UChar,
    os: UInt64,
    len: Int64,
) -> Int64 {
    let mut readLen: Int64 = 0;
    if (*h).fd == CHM_NULL_FD {
        return readLen;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*h).mutex));
    /* NOTE: this might be better done with CreateFileMapping, et cetera... */
    {
        let mut old_pos: LARGE_INTEGER = core::mem::zeroed();
        let mut new_pos: LARGE_INTEGER = core::mem::zeroed();
        let mut actualLen: DWORD = 0;

        /* awkward Win32 Seek/Tell */
        new_pos.QuadPart = 0;
        SetFilePointerEx(
            (*h).fd,
            new_pos,
            core::ptr::addr_of_mut!(old_pos),
            FILE_CURRENT,
        );
        new_pos.QuadPart = os as LONGLONG;
        SetFilePointerEx(
            (*h).fd,
            new_pos,
            core::ptr::null_mut(),
            FILE_BEGIN,
        );

        /* read the data */
        if ReadFile(
            (*h).fd,
            buf as PVOID,
            len as DWORD,
            core::ptr::addr_of_mut!(actualLen),
            core::ptr::null_mut(),
        ) != 0
        {
            readLen = actualLen as Int64;
        } else {
            readLen = 0;
        }

        /* restore original position */
        SetFilePointerEx(
            (*h).fd,
            old_pos,
            core::ptr::null_mut(),
            FILE_BEGIN,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*h).mutex));
    return readLen;
}

unsafe extern "C" fn chm_set_param(
    h: *mut chmFile,
    paramType: ::core::ffi::c_int,
    paramVal: ::core::ffi::c_int,
) {
    match paramType {
        CHM_PARAM_MAX_BLOCKS_CACHED => {
            EnterCriticalSection(core::ptr::addr_of_mut!((*h).cache_mutex));
            if paramVal as Int32 != (*h).cache_num_blocks {
                let mut newBlocks: *mut *mut UChar = core::ptr::null_mut();
                let mut newIndices: *mut Int64 = core::ptr::null_mut();
                let mut i: ::core::ffi::c_int = 0;

                /* allocate new cached blocks */
                newBlocks = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    (paramVal as SIZE_T).wrapping_mul(::core::mem::size_of::<*mut UChar>() as SIZE_T),
                ) as *mut *mut UChar;
                newIndices = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    (paramVal as SIZE_T).wrapping_mul(::core::mem::size_of::<UInt64>() as SIZE_T),
                ) as *mut Int64;
                i = 0;
                while i < paramVal {
                    *newBlocks.offset(i as isize) = core::ptr::null_mut();
                    *newIndices.offset(i as isize) = 0;
                    i += 1;
                }

                /* re-distribute old cached blocks */
                if !(*h).cache_blocks.is_null() {
                    i = 0;
                    while (i as Int32) < (*h).cache_num_blocks {
                        let mut newSlot: ::core::ffi::c_int =
                            (*(*h).cache_block_indices.offset(i as isize) % paramVal as Int64)
                                as ::core::ffi::c_int;

                        if !(*(*h).cache_blocks.offset(i as isize)).is_null() {
                            /* in case of collision, destroy newcomer */
                            if !(*newBlocks.offset(newSlot as isize)).is_null() {
                                HeapFree(
                                    GetProcessHeap(),
                                    0,
                                    *(*h).cache_blocks.offset(i as isize) as PVOID,
                                );
                                *(*h).cache_blocks.offset(i as isize) = core::ptr::null_mut();
                            } else {
                                *newBlocks.offset(newSlot as isize) =
                                    *(*h).cache_blocks.offset(i as isize);
                                *newIndices.offset(newSlot as isize) =
                                    *(*h).cache_block_indices.offset(i as isize);
                            }
                        }
                        i += 1;
                    }

                    HeapFree(
                        GetProcessHeap(),
                        0,
                        (*h).cache_blocks as PVOID,
                    );
                    HeapFree(
                        GetProcessHeap(),
                        0,
                        (*h).cache_block_indices as PVOID,
                    );
                }

                /* now, set new values */
                (*h).cache_blocks = newBlocks;
                (*h).cache_block_indices = newIndices;
                (*h).cache_num_blocks = paramVal as Int32;
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!((*h).cache_mutex));
        }

        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn chm_openW(filename: *const WCHAR) -> *mut chmFile {
    let mut sbuffer: [UChar; 256 as usize] = [0; 256 as usize];
    let mut sremain: UInt32;
    let mut sbufpos: *mut UChar;
    let mut newHandle: *mut chmFile = core::ptr::null_mut();
    let mut itsfHeader: chmItsfHeader = core::mem::zeroed();
    let mut itspHeader: chmItspHeader = core::mem::zeroed();
    let mut uiLzxc: chmUnitInfo = core::mem::zeroed();
    let mut ctlData: chmLzxcControlData = core::mem::zeroed();

    /* allocate handle */
    newHandle = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<chmFile>()) as SIZE_T,
    ) as *mut chmFile;
    (*newHandle).fd = CHM_NULL_FD;
    (*newHandle).lzx_state = core::ptr::null_mut();
    (*newHandle).cache_blocks = core::ptr::null_mut();
    (*newHandle).cache_block_indices = core::ptr::null_mut();
    (*newHandle).cache_num_blocks = 0;

    /* open file */
    (*newHandle).fd = CreateFileW(
        filename,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if (*newHandle).fd == CHM_NULL_FD {
        HeapFree(GetProcessHeap(), 0, newHandle as PVOID);
        return core::ptr::null_mut();
    }

    /* initialize mutexes, if needed */
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*newHandle).mutex),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*newHandle).mutex.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*newHandle).lzx_mutex),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*newHandle).lzx_mutex.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*newHandle).cache_mutex),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*newHandle).cache_mutex.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);

    /* read and verify header */
    sremain = _CHM_ITSF_V3_LEN as UInt32;
    sbufpos = core::ptr::addr_of_mut!(sbuffer) as *mut UChar;
    if _chm_fetch_bytes(
        newHandle,
        core::ptr::addr_of_mut!(sbuffer) as *mut UChar,
        0,
        sremain as Int64,
    ) != sremain as Int64
        || _unmarshal_itsf_header(
            core::ptr::addr_of_mut!(sbufpos),
            core::ptr::addr_of_mut!(sremain),
            core::ptr::addr_of_mut!(itsfHeader),
        ) == 0
    {
        chm_close(newHandle);
        return core::ptr::null_mut();
    }

    /* stash important values from header */
    (*newHandle).dir_offset = itsfHeader.dir_offset;
    (*newHandle).dir_len = itsfHeader.dir_len;
    (*newHandle).data_offset = itsfHeader.data_offset;

    /* now, read and verify the directory header chunk */
    sremain = _CHM_ITSP_V1_LEN as UInt32;
    sbufpos = core::ptr::addr_of_mut!(sbuffer) as *mut UChar;
    if _chm_fetch_bytes(
        newHandle,
        core::ptr::addr_of_mut!(sbuffer) as *mut UChar,
        itsfHeader.dir_offset,
        sremain as Int64,
    ) != sremain as Int64
        || _unmarshal_itsp_header(
            core::ptr::addr_of_mut!(sbufpos),
            core::ptr::addr_of_mut!(sremain),
            core::ptr::addr_of_mut!(itspHeader),
        ) == 0
    {
        chm_close(newHandle);
        return core::ptr::null_mut();
    }

    /* grab essential information from ITSP header */
    (*newHandle).dir_offset = (*newHandle).dir_offset.wrapping_add(itspHeader.header_len as UInt64);
    (*newHandle).dir_len = (*newHandle).dir_len.wrapping_sub(itspHeader.header_len as UInt64);
    (*newHandle).index_root = itspHeader.index_root;
    (*newHandle).index_head = itspHeader.index_head;
    (*newHandle).block_len = itspHeader.block_len;

    /* if the index root is -1, this means we don't have any PMGI blocks.
     * as a result, we must use the sole PMGL block as the index root
     */
    if (*newHandle).index_root == -(1 as Int32) {
        (*newHandle).index_root = (*newHandle).index_head;
    }

    /* initialize cache */
    chm_set_param(
        newHandle,
        CHM_PARAM_MAX_BLOCKS_CACHED,
        CHM_MAX_BLOCKS_CACHED,
    );

    /* By default, compression is enabled. */
    (*newHandle).compression_enabled = 1;

    /* prefetch most commonly needed unit infos */
    if CHM_RESOLVE_SUCCESS
        != (chm_resolve_object(
            newHandle,
            RUSTCONV_WSTR_E92DEE4BF53C.as_ptr(),
            core::ptr::addr_of_mut!((*newHandle).rt_unit),
        )) as u32
        || (*newHandle).rt_unit.space == (CHM_COMPRESSED as i32)
        || CHM_RESOLVE_SUCCESS
            != (chm_resolve_object(
                newHandle,
                RUSTCONV_WSTR_4673EE32E58F.as_ptr(),
                core::ptr::addr_of_mut!((*newHandle).cn_unit),
            )) as u32
        || (*newHandle).cn_unit.space == (CHM_COMPRESSED as i32)
        || CHM_RESOLVE_SUCCESS
            != (chm_resolve_object(
                newHandle,
                RUSTCONV_WSTR_97DA71DD6088.as_ptr(),
                core::ptr::addr_of_mut!(uiLzxc),
            )) as u32
        || uiLzxc.space == (CHM_COMPRESSED as i32)
    {
        (*newHandle).compression_enabled = 0;
    }

    /* read reset table info */
    if (*newHandle).compression_enabled != 0 {
        sremain = _CHM_LZXC_RESETTABLE_V1_LEN as UInt32;
        sbufpos = core::ptr::addr_of_mut!(sbuffer) as *mut UChar;
        if chm_retrieve_object(
            newHandle,
            core::ptr::addr_of_mut!((*newHandle).rt_unit),
            core::ptr::addr_of_mut!(sbuffer) as *mut UChar,
            0,
            sremain as LONGINT64,
        ) != sremain as LONGINT64
            || _unmarshal_lzxc_reset_table(
                core::ptr::addr_of_mut!(sbufpos),
                core::ptr::addr_of_mut!(sremain),
                core::ptr::addr_of_mut!((*newHandle).reset_table),
            ) == 0
        {
            (*newHandle).compression_enabled = 0;
        }
    }

    /* read control data */
    if (*newHandle).compression_enabled != 0 {
        sremain = uiLzxc.length as core::ffi::c_ulong as UInt32;
        sbufpos = core::ptr::addr_of_mut!(sbuffer) as *mut UChar;
        if chm_retrieve_object(
            newHandle,
            core::ptr::addr_of_mut!(uiLzxc),
            core::ptr::addr_of_mut!(sbuffer) as *mut UChar,
            0,
            sremain as LONGINT64,
        ) != sremain as LONGINT64
            || _unmarshal_lzxc_control_data(
                core::ptr::addr_of_mut!(sbufpos),
                core::ptr::addr_of_mut!(sremain),
                core::ptr::addr_of_mut!(ctlData),
            ) == 0
        {
            (*newHandle).compression_enabled = 0;
        } else {
            (*newHandle).window_size = ctlData.windowSize;
            (*newHandle).reset_interval = ctlData.resetInterval;
            /* Jed, Mon Jun 28: Experimentally, it appears that the reset block count */
            /*       must be multiplied by this formerly unknown ctrl data field in   */
            /*       order to decompress some files.                                  */
            (*newHandle).reset_blkcount = (*newHandle)
                .reset_interval
                .wrapping_div((*newHandle).window_size.wrapping_div(2 as UInt32))
                .wrapping_mul(ctlData.windowsPerReset);
        }
    }

    return newHandle;
}
#[no_mangle]
pub unsafe extern "C" fn chm_dup(oldHandle: *mut chmFile) -> *mut chmFile {
    let mut newHandle: *mut chmFile = core::ptr::null_mut::<chmFile>();

    newHandle = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<chmFile>() as SIZE_T,
    ) as *mut chmFile;
    *newHandle = *oldHandle;

    /* duplicate fd handle */
    DuplicateHandle(
        GetCurrentProcess(),
        (*oldHandle).fd,
        GetCurrentProcess(),
        core::ptr::addr_of_mut!((*newHandle).fd),
        0 as DWORD,
        FALSE as BOOL,
        DUPLICATE_SAME_ACCESS as DWORD,
    );
    (*newHandle).lzx_state = core::ptr::null_mut::<LZXstate>();
    (*newHandle).cache_blocks = core::ptr::null_mut::<*mut UChar>();
    (*newHandle).cache_block_indices = core::ptr::null_mut::<Int64>();
    (*newHandle).cache_num_blocks = 0 as Int32;

    /* initialize mutexes, if needed */
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*newHandle).mutex),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*newHandle).mutex.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": chmFile.mutex\0").as_ptr() as DWORD_PTR;
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*newHandle).lzx_mutex),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*newHandle).lzx_mutex.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": chmFile.lzx_mutex\0").as_ptr() as DWORD_PTR;
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*newHandle).cache_mutex),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*newHandle).cache_mutex.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": chmFile.cache_mutex\0").as_ptr() as DWORD_PTR;

    /* initialize cache */
    chm_set_param(
        newHandle,
        CHM_PARAM_MAX_BLOCKS_CACHED as ::core::ffi::c_int,
        CHM_MAX_BLOCKS_CACHED as ::core::ffi::c_int,
    );

    return newHandle;
}
#[no_mangle]
pub unsafe extern "C" fn chm_close(h: *mut chmFile) {
    if !h.is_null() {
        if (*h).fd != CHM_NULL_FD {
            CHM_CLOSE_FILE!((*h).fd);
        }
        (*h).fd = CHM_NULL_FD;

        (*(*h).mutex.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*h).mutex));
        (*(*h).lzx_mutex.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*h).lzx_mutex));
        (*(*h).cache_mutex.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*h).cache_mutex));

        if !(*h).lzx_state.is_null() {
            LZXteardown((*h).lzx_state);
        }
        (*h).lzx_state = core::ptr::null_mut();

        if !(*h).cache_blocks.is_null() {
            let mut i: core::ffi::c_int = 0;
            i = 0 as core::ffi::c_int;
            while (i as Int32) < (*h).cache_num_blocks {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    *(*h).cache_blocks.offset(i as isize) as PVOID,
                );
                i += 1;
            }
            HeapFree(
                GetProcessHeap(),
                0,
                (*h).cache_blocks as PVOID,
            );
            (*h).cache_blocks = core::ptr::null_mut();
        }

        HeapFree(
            GetProcessHeap(),
            0,
            (*h).cache_block_indices as PVOID,
        );
        (*h).cache_block_indices = core::ptr::null_mut();

        HeapFree(GetProcessHeap(), 0, h as PVOID);
    }
}

unsafe extern "C" fn _chm_skip_cword(pEntry: *mut *mut UChar) {
    loop {
        let fresh18 = *pEntry;
        *pEntry = (*pEntry).offset(1);
        if !(*(*pEntry).offset(-1) as core::ffi::c_int >= 0x80 as core::ffi::c_int) {
            break;
        }
    }
}

unsafe extern "C" fn _chm_skip_PMGL_entry_data(pEntry: *mut *mut UChar) {
    _chm_skip_cword(pEntry);
    _chm_skip_cword(pEntry);
    _chm_skip_cword(pEntry);
}

unsafe extern "C" fn _chm_parse_cword(pEntry: *mut *mut UChar) -> UInt64 {
    let mut accum: UInt64 = 0 as UInt64;
    let mut temp: UChar = 0;
    loop {
        let fresh17 = *pEntry;
        *pEntry = (*pEntry).offset(1);
        temp = *fresh17;
        if !(temp as core::ffi::c_int >= 0x80 as core::ffi::c_int) {
            break;
        }
        accum <<= 7;
        accum = accum.wrapping_add((temp as core::ffi::c_int & 0x7f as core::ffi::c_int) as UInt64);
    }
    return (accum << 7).wrapping_add(temp as UInt64);
}

unsafe extern "C" fn _chm_parse_UTF8(pEntry: *mut *mut UChar, count: UInt64, path: *mut WCHAR) -> BOOL {
    let length: DWORD = MultiByteToWideChar(
        CP_UTF8 as UINT,
        0 as DWORD,
        *pEntry as *mut ::core::ffi::c_char as LPCSTR,
        count as ::core::ffi::c_int,
        path as LPWSTR,
        (CHM_MAX_PATHLEN as i32),
    ) as DWORD;
    *path.offset(length as isize) = '\0' as WCHAR;
    *pEntry = (*pEntry).offset(count as isize);
    return (length != 0) as BOOL;
}

unsafe extern "C" fn _chm_parse_PMGL_entry(pEntry: *mut *mut UChar, ui: *mut chmUnitInfo) -> BOOL {
    let mut strLen: UInt64;

    /* parse str len */
    strLen = _chm_parse_cword(pEntry);
    if strLen > (CHM_MAX_PATHLEN as UInt64) {
        return (FALSE) as BOOL;
    }

    /* parse path */
    if _chm_parse_UTF8(pEntry, strLen, core::ptr::addr_of_mut!((*ui).path) as *mut WCHAR) == 0 {
        return (FALSE) as BOOL;
    }

    /* parse info */
    (*ui).space = _chm_parse_cword(pEntry) as core::ffi::c_int;
    (*ui).start = _chm_parse_cword(pEntry) as LONGUINT64;
    (*ui).length = _chm_parse_cword(pEntry) as LONGUINT64;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _chm_find_in_PMGL(
    mut page_buf: *mut UChar,
    mut block_len: UInt32,
    mut objPath: *const WCHAR,
) -> *mut UChar {
    let mut header: chmPmglHeader = core::mem::zeroed();
    let mut hremain: core::ffi::c_uint = 0;
    let mut end: *mut UChar = core::ptr::null_mut();
    let mut cur: *mut UChar = core::ptr::null_mut();
    let mut temp: *mut UChar = core::ptr::null_mut();
    let mut strLen: UInt64 = 0;
    let mut buffer: [WCHAR; (CHM_MAX_PATHLEN + 1) as _] =
        [0; (CHM_MAX_PATHLEN + 1) as _];

    /* figure out where to start and end */
    cur = page_buf;
    hremain = _CHM_PMGL_LEN as core::ffi::c_uint;
    if _unmarshal_pmgl_header(
        core::ptr::addr_of_mut!(cur),
        core::ptr::addr_of_mut!(hremain),
        core::ptr::addr_of_mut!(header),
    ) == 0
    {
        return core::ptr::null_mut();
    }
    end = page_buf
        .offset(block_len as isize)
        .offset(-(header.free_space as isize));

    /* now, scan progressively */
    while cur < end {
        /* grab the name */
        temp = cur;
        strLen = _chm_parse_cword(core::ptr::addr_of_mut!(cur));
        if _chm_parse_UTF8(
            core::ptr::addr_of_mut!(cur),
            strLen,
            buffer.as_mut_ptr(),
        ) == 0
        {
            return core::ptr::null_mut();
        }

        /* check if it is the right name */
        if wcsicmp(buffer.as_mut_ptr(), objPath) == 0 {
            return temp;
        }

        _chm_skip_PMGL_entry_data(core::ptr::addr_of_mut!(cur));
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn _chm_find_in_PMGI(
    mut page_buf: *mut UChar,
    mut block_len: UInt32,
    mut objPath: *const WCHAR,
) -> Int32 {
    let mut header: chmPmgiHeader = chmPmgiHeader {
        signature: [0; 4],
        free_space: 0,
    };
    let mut hremain: ::core::ffi::c_uint = 0;
    let mut page: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut end: *mut UChar = ::core::ptr::null_mut::<UChar>();
    let mut cur: *mut UChar = ::core::ptr::null_mut::<UChar>();
    let mut strLen: UInt64 = 0;
    let mut buffer: [WCHAR; (CHM_MAX_PATHLEN + 1) as usize] =
        [0; (CHM_MAX_PATHLEN + 1) as usize];

    /* figure out where to start and end */
    cur = page_buf;
    hremain = _CHM_PMGI_LEN as ::core::ffi::c_uint;
    if _unmarshal_pmgi_header(
        ::core::ptr::addr_of_mut!(cur),
        ::core::ptr::addr_of_mut!(hremain),
        ::core::ptr::addr_of_mut!(header),
    ) == 0
    {
        return -(1 as Int32);
    }
    end = page_buf
        .offset(block_len as isize)
        .offset(-(header.free_space as isize));

    /* now, scan progressively */
    while cur < end {
        /* grab the name */
        strLen = _chm_parse_cword(::core::ptr::addr_of_mut!(cur));
        if _chm_parse_UTF8(
            ::core::ptr::addr_of_mut!(cur),
            strLen,
            buffer.as_mut_ptr(),
        ) == 0
        {
            return -(1 as Int32);
        }

        /* check if it is the right name */
        if wcsicmp(buffer.as_mut_ptr(), objPath as *const WCHAR)
            > 0 as ::core::ffi::c_int
        {
            return page as Int32;
        }

        /* load next value for path */
        page = _chm_parse_cword(::core::ptr::addr_of_mut!(cur)) as ::core::ffi::c_int;
    }

    return page as Int32;
}

#[no_mangle]
pub unsafe extern "C" fn chm_resolve_object(h: *mut chmFile, objPath: *const WCHAR, ui: *mut chmUnitInfo) -> ::core::ffi::c_int {
    /*
     * XXX: implement caching scheme for dir pages
     */

    let mut curPage: Int32;

    /* buffer to hold whatever page we're looking at */
    let mut page_buf: *mut UChar = HeapAlloc(
        GetProcessHeap(),
        0,
        ((*h).block_len) as SIZE_T,
    ) as *mut UChar;

    /* starting page */
    curPage = (*h).index_root;

    /* until we have either returned or given up */
    while curPage != -1 {
        /* try to fetch the index page */
        if _chm_fetch_bytes(
            h,
            page_buf,
            (*h).dir_offset.wrapping_add((curPage as UInt64).wrapping_mul((*h).block_len as UInt64)),
            (*h).block_len as Int64,
        ) != (*h).block_len as Int64
        {
            HeapFree(
                GetProcessHeap(),
                0,
                page_buf as *mut core::ffi::c_void,
            );
            return (CHM_RESOLVE_FAILURE as i32);
        }

        /* now, if it is a leaf node: */
        if memcmp(
            page_buf as *const core::ffi::c_void,
            core::ptr::addr_of!(_chm_pmgl_marker) as *const core::ffi::c_void,
            4 as usize,
        ) == 0
        {
            /* scan block */
            let mut pEntry: *mut UChar = _chm_find_in_PMGL(page_buf, (*h).block_len, objPath);
            if pEntry.is_null() {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    page_buf as *mut core::ffi::c_void,
                );
                return (CHM_RESOLVE_FAILURE as i32);
            }

            /* parse entry and return */
            _chm_parse_PMGL_entry(core::ptr::addr_of_mut!(pEntry), ui);
            HeapFree(
                GetProcessHeap(),
                0,
                page_buf as *mut core::ffi::c_void,
            );
            return (CHM_RESOLVE_SUCCESS as i32);
        }
        /* else, if it is a branch node: */
        else if memcmp(
            page_buf as *const core::ffi::c_void,
            core::ptr::addr_of!(_chm_pmgi_marker) as *const core::ffi::c_void,
            4 as usize,
        ) == 0
        {
            curPage = _chm_find_in_PMGI(page_buf, (*h).block_len, objPath);
        }
        /* else, we are confused.  give up. */
        else {
            HeapFree(
                GetProcessHeap(),
                0,
                page_buf as *mut core::ffi::c_void,
            );
            return (CHM_RESOLVE_FAILURE as i32);
        }
    }

    /* didn't find anything.  fail. */
    HeapFree(
        GetProcessHeap(),
        0,
        page_buf as *mut core::ffi::c_void,
    );
    return (CHM_RESOLVE_FAILURE as i32);
}

unsafe extern "C" fn _chm_get_cmpblock_bounds(
    mut h: *mut chmFile,
    mut block: UInt64,
    mut start: *mut UInt64,
    mut len: *mut Int64,
) -> BOOL {
    let mut buffer: [UChar; 8] = [0; 8];
    let mut dummy: *mut UChar = core::ptr::null_mut::<UChar>();
    let mut remain: core::ffi::c_uint = 0;

    /* for all but the last block, use the reset table */
    if block < (*h).reset_table.block_count.wrapping_sub(1) as UInt64 {
        /* unpack the start address */
        dummy = core::ptr::addr_of_mut!(buffer) as *mut UChar;
        remain = 8;
        if _chm_fetch_bytes(
            h,
            core::ptr::addr_of_mut!(buffer) as *mut UChar,
            (*h).data_offset
                .wrapping_add((*h).rt_unit.start as UInt64)
                .wrapping_add((*h).reset_table.table_offset as UInt64)
                .wrapping_add(block.wrapping_mul(8)),
            remain as Int64,
        ) != remain as Int64
            || _unmarshal_uint64(core::ptr::addr_of_mut!(dummy), core::ptr::addr_of_mut!(remain), start) == 0
        {
            return (FALSE) as BOOL;
        }

        /* unpack the end address */
        dummy = core::ptr::addr_of_mut!(buffer) as *mut UChar;
        remain = 8;
        if _chm_fetch_bytes(
            h,
            core::ptr::addr_of_mut!(buffer) as *mut UChar,
            (*h).data_offset
                .wrapping_add((*h).rt_unit.start as UInt64)
                .wrapping_add((*h).reset_table.table_offset as UInt64)
                .wrapping_add(block.wrapping_mul(8))
                .wrapping_add(8),
            remain as Int64,
        ) != remain as Int64
            || _unmarshal_int64(core::ptr::addr_of_mut!(dummy), core::ptr::addr_of_mut!(remain), len) == 0
        {
            return (FALSE) as BOOL;
        }
    }

    /* for the last block, use the span in addition to the reset table */
    else {
        /* unpack the start address */
        dummy = core::ptr::addr_of_mut!(buffer) as *mut UChar;
        remain = 8;
        if _chm_fetch_bytes(
            h,
            core::ptr::addr_of_mut!(buffer) as *mut UChar,
            (*h).data_offset
                .wrapping_add((*h).rt_unit.start as UInt64)
                .wrapping_add((*h).reset_table.table_offset as UInt64)
                .wrapping_add(block.wrapping_mul(8)),
            remain as Int64,
        ) != remain as Int64
            || _unmarshal_uint64(core::ptr::addr_of_mut!(dummy), core::ptr::addr_of_mut!(remain), start) == 0
        {
            return (FALSE) as BOOL;
        }

        *len = (*h).reset_table.compressed_len as Int64;
    }

    /* compute the length and absolute start address */
    *len = (*len as UInt64).wrapping_sub(*start) as Int64;
    *start = (*start).wrapping_add((*h).data_offset.wrapping_add((*h).cn_unit.start as UInt64));

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _chm_decompress_block(h: *mut chmFile, block: UInt64, ubuffer: *mut *mut UChar) -> Int64 {
    let mut cbuffer: *mut UChar = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ((*h).reset_table.block_len as ::core::ffi::c_uint)
            .wrapping_add(6144 as ::core::ffi::c_uint) as SIZE_T,
    ) as *mut UChar;
    let mut cmpStart: UInt64 = 0;
    let mut cmpLen: Int64 = 0;
    let mut indexSlot: ::core::ffi::c_int = 0;
    let mut lbuffer: *mut UChar = ::core::ptr::null_mut::<UChar>();
    let mut blockAlign: UInt32 = block.wrapping_rem((*h).reset_blkcount as UInt64) as UInt32;
    let mut i: UInt32 = 0;

    /* let the caching system pull its weight! */
    if block.wrapping_sub(blockAlign as UInt64) <= (*h).lzx_last_block as UInt64
        && block >= (*h).lzx_last_block as UInt64
    {
        blockAlign = block.wrapping_sub((*h).lzx_last_block as UInt64) as UInt32;
    }

    /* check if we need previous blocks */
    if blockAlign != 0 as UInt32 {
        /* fetch all required previous blocks since last reset */
        i = blockAlign;
        while i > 0 as UInt32 {
            let mut curBlockIdx: UInt32 = block.wrapping_sub(i as UInt64) as UInt32;

            /* check if we most recently decompressed the previous block */
            if (*h).lzx_last_block as UInt32 != curBlockIdx {
                if curBlockIdx.wrapping_rem((*h).reset_blkcount) == 0 as UInt32 {
                    if false {
                        fprintf((core::ptr::null_mut::<::core::ffi::c_void>()).cast(), b"***RESET (1)***\n\0".as_ptr() as *const i8);
                    }
                    LZXreset((*h).lzx_state);
                }

                indexSlot = curBlockIdx.wrapping_rem((*h).cache_num_blocks as UInt32) as ::core::ffi::c_int;
                *(*h).cache_block_indices.offset(indexSlot as isize) = curBlockIdx as Int64;
                if (*(*h).cache_blocks.offset(indexSlot as isize)).is_null() {
                    *(*h).cache_blocks.offset(indexSlot as isize) = HeapAlloc(
                        GetProcessHeap(),
                        0 as DWORD,
                        (*h).reset_table.block_len as ::core::ffi::c_uint as SIZE_T,
                    ) as *mut UChar;
                }
                lbuffer = *(*h).cache_blocks.offset(indexSlot as isize);

                /* decompress the previous block */
                if false {
                    fprintf((core::ptr::null_mut::<::core::ffi::c_void>()).cast(), b"Decompressing block #%4d (EXTRA)\n\0".as_ptr() as *const i8, curBlockIdx);
                }
                if _chm_get_cmpblock_bounds(h, curBlockIdx as UInt64, &raw mut cmpStart, &raw mut cmpLen) == 0
                    || _chm_fetch_bytes(h, cbuffer, cmpStart, cmpLen) != cmpLen
                    || LZXdecompress(
                        (*h).lzx_state,
                        cbuffer as *mut ::core::ffi::c_uchar,
                        lbuffer as *mut ::core::ffi::c_uchar,
                        cmpLen as ::core::ffi::c_int,
                        (*h).reset_table.block_len as ::core::ffi::c_int,
                    ) != DECR_OK as ::core::ffi::c_int
                {
                    if false {
                        fprintf((core::ptr::null_mut::<::core::ffi::c_void>()).cast(), b"   (DECOMPRESS FAILED!)\n\0".as_ptr() as *const i8);
                    }
                    HeapFree(GetProcessHeap(), 0 as DWORD, cbuffer as PVOID);
                    return 0 as Int64;
                }

                (*h).lzx_last_block = curBlockIdx as ::core::ffi::c_int;
            }
            i = i.wrapping_sub(1);
        }
    } else {
        if block.wrapping_rem((*h).reset_blkcount as UInt64) == 0 as UInt64 {
            if false {
                fprintf((core::ptr::null_mut::<::core::ffi::c_void>()).cast(), b"***RESET (2)***\n\0".as_ptr() as *const i8);
            }
            LZXreset((*h).lzx_state);
        }
    }

    /* allocate slot in cache */
    indexSlot = block.wrapping_rem((*h).cache_num_blocks as UInt64) as ::core::ffi::c_int;
    *(*h).cache_block_indices.offset(indexSlot as isize) = block as Int64;
    if (*(*h).cache_blocks.offset(indexSlot as isize)).is_null() {
        *(*h).cache_blocks.offset(indexSlot as isize) = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (*h).reset_table.block_len as ::core::ffi::c_uint as SIZE_T,
        ) as *mut UChar;
    }
    lbuffer = *(*h).cache_blocks.offset(indexSlot as isize);
    *ubuffer = lbuffer;

    /* decompress the block we actually want */
    if false {
        fprintf((core::ptr::null_mut::<::core::ffi::c_void>()).cast(), b"Decompressing block #%4d (REAL )\n\0".as_ptr() as *const i8, block);
    }
    if _chm_get_cmpblock_bounds(h, block, &raw mut cmpStart, &raw mut cmpLen) == 0
        || _chm_fetch_bytes(h, cbuffer, cmpStart, cmpLen) != cmpLen
        || LZXdecompress(
            (*h).lzx_state,
            cbuffer as *mut ::core::ffi::c_uchar,
            lbuffer as *mut ::core::ffi::c_uchar,
            cmpLen as ::core::ffi::c_int,
            (*h).reset_table.block_len as ::core::ffi::c_int,
        ) != DECR_OK as ::core::ffi::c_int
    {
        if false {
            fprintf((core::ptr::null_mut::<::core::ffi::c_void>()).cast(), b"   (DECOMPRESS FAILED!)\n\0".as_ptr() as *const i8);
        }
        HeapFree(GetProcessHeap(), 0 as DWORD, cbuffer as PVOID);
        return 0 as Int64;
    }
    (*h).lzx_last_block = block as ::core::ffi::c_int;

    /* XXX: modify LZX routines to return the length of the data they
     * decompressed and return that instead, for an extra sanity check.
     */
    HeapFree(GetProcessHeap(), 0 as DWORD, cbuffer as PVOID);
    return (*h).reset_table.block_len as Int64;
}

unsafe extern "C" fn _chm_decompress_region(
    mut h: *mut chmFile,
    mut buf: *mut UChar,
    mut start: UInt64,
    mut len: Int64,
) -> Int64 {
    let mut nBlock: UInt64 = 0;
    let mut nOffset: UInt64 = 0;
    let mut nLen: UInt64 = 0;
    let mut gotLen: UInt64 = 0;
    let mut ubuffer: *mut UChar = core::ptr::null_mut();

    if len <= 0 {
        return 0;
    }

    /* figure out what we need to read */
    nBlock = start.wrapping_div((*h).reset_table.block_len);
    nOffset = start.wrapping_rem((*h).reset_table.block_len);
    nLen = len as UInt64;
    if nLen > (*h).reset_table.block_len.wrapping_sub(nOffset) {
        nLen = (*h).reset_table.block_len.wrapping_sub(nOffset);
    }

    /* if block is cached, return data from it. */
    CHM_ACQUIRE_LOCK!((*h).lzx_mutex);
    CHM_ACQUIRE_LOCK!((*h).cache_mutex);
    if *(*h)
        .cache_block_indices
        .offset(nBlock.wrapping_rem((*h).cache_num_blocks as UInt64) as isize) as UInt64
        == nBlock
        && !(*(*h)
            .cache_blocks
            .offset(nBlock.wrapping_rem((*h).cache_num_blocks as UInt64) as isize))
        .is_null()
    {
        memcpy(
            buf as *mut core::ffi::c_void,
            (*(*h)
                .cache_blocks
                .offset(nBlock.wrapping_rem((*h).cache_num_blocks as UInt64) as isize))
            .offset(nOffset as isize) as *const core::ffi::c_void,
            nLen as u32 as usize,
        );
        CHM_RELEASE_LOCK!((*h).cache_mutex);
        CHM_RELEASE_LOCK!((*h).lzx_mutex);
        return nLen as Int64;
    }
    CHM_RELEASE_LOCK!((*h).cache_mutex);

    /* data request not satisfied, so... start up the decompressor machine */
    if (*h).lzx_state.is_null() {
        (*h).lzx_last_block = -1;
        (*h).lzx_state = LZXinit(((*h).window_size) as i32);
    }

    /* decompress some data */
    gotLen = _chm_decompress_block(h, nBlock, &raw mut ubuffer) as UInt64;
    if gotLen < nLen {
        nLen = gotLen;
    }
    memcpy(
        buf as *mut core::ffi::c_void,
        ubuffer.offset(nOffset as isize) as *const core::ffi::c_void,
        nLen as u32 as usize,
    );
    CHM_RELEASE_LOCK!((*h).lzx_mutex);
    return nLen as Int64;
}
#[no_mangle]
pub unsafe extern "C" fn chm_retrieve_object(mut h: *mut chmFile, mut ui: *mut chmUnitInfo, mut buf: *mut ::core::ffi::c_uchar, mut addr: LONGUINT64, mut len: LONGINT64) -> LONGINT64 {
    /* must be valid file handle */
    if h.is_null() {
        return 0 as LONGINT64;
    }

    /* starting address must be in correct range */
    if addr >= (*ui).length {
        return 0 as LONGINT64;
    }

    /* clip length */
    if addr.wrapping_add(len as LONGUINT64) > (*ui).length {
        len = (*ui).length.wrapping_sub(addr) as LONGINT64;
    }

    /* if the file is uncompressed, it's simple */
    if (*ui).space == (CHM_UNCOMPRESSED as i32) {
        /* read data */
        return _chm_fetch_bytes(
            h,
            buf as *mut UChar,
            (*h).data_offset
                .wrapping_add((*ui).start as UInt64)
                .wrapping_add(addr as UInt64),
            len as Int64,
        ) as LONGINT64;
    } else {
        /* else if the file is compressed, it's a little trickier */
        let mut swath: Int64 = 0 as Int64;
        let mut total: Int64 = 0 as Int64;

        /* if compression is not enabled for this file... */
        if (*h).compression_enabled == 0 {
            return total as LONGINT64;
        }

        loop {
            /* swill another mouthful */
            swath = _chm_decompress_region(
                h,
                buf as *mut UChar,
                ((*ui).start as UInt64).wrapping_add(addr as UInt64),
                len as Int64,
            );

            /* if we didn't get any... */
            if swath == 0 as Int64 {
                return total as LONGINT64;
            }

            /* update stats */
            total += swath;
            len -= swath as LONGLONG;
            addr = addr.wrapping_add(swath as LONGUINT64);
            buf = buf.offset(swath as isize);

            if !(len != 0 as LONGINT64) {
                break;
            }
        }

        return total as LONGINT64;
    }
}
#[no_mangle]
pub unsafe extern "C" fn chm_enumerate_dir(h: *mut chmFile, prefix: *const WCHAR, what: ::core::ffi::c_int, e: CHM_ENUMERATOR, context: *mut ::core::ffi::c_void) -> BOOL {
    let mut curPage: Int32 = 0;

    let mut page_buf: *mut UChar = HeapAlloc(GetProcessHeap(), 0, (*h).block_len as SIZE_T) as *mut UChar;
    let mut header: chmPmglHeader = core::mem::zeroed();
    let mut end: *mut UChar = core::ptr::null_mut::<UChar>();
    let mut cur: *mut UChar = core::ptr::null_mut::<UChar>();
    let mut lenRemain: ::core::ffi::c_uint = 0;

    let mut it_has_begun: BOOL = (FALSE) as BOOL;

    let mut ui: chmUnitInfo = core::mem::zeroed();
    let mut flag: ::core::ffi::c_int = 0;
    let mut ui_path_len: UInt64 = 0;

    let mut prefixRectified: [WCHAR; (CHM_MAX_PATHLEN + 1) as _] = [0; (CHM_MAX_PATHLEN + 1) as _];
    let mut prefixLen: ::core::ffi::c_int = 0;
    let mut lastPath: [WCHAR; (CHM_MAX_PATHLEN) as _] = [0; (CHM_MAX_PATHLEN) as _];
    let mut lastPathLen: ::core::ffi::c_int = 0;

    curPage = (*h).index_head;

    lstrcpynW(core::ptr::addr_of_mut!(prefixRectified) as *mut WCHAR, prefix, CHM_MAX_PATHLEN as ::core::ffi::c_int);
    prefixLen = lstrlenW(core::ptr::addr_of_mut!(prefixRectified) as *mut WCHAR as LPCWSTR);
    if prefixLen != 0 {
        if prefixRectified[(prefixLen - 1) as usize] != '/' as WCHAR {
            prefixRectified[prefixLen as usize] = '/' as WCHAR;
            prefixRectified[(prefixLen + 1) as usize] = '\0' as WCHAR;
            prefixLen += 1;
        }
    }
    lastPath[0 as usize] = '\0' as WCHAR;
    lastPathLen = -1;

    while curPage != -(1) {
        if _chm_fetch_bytes(
            h,
            page_buf,
            (*h).dir_offset.wrapping_add((curPage as UInt64).wrapping_mul((*h).block_len as UInt64)),
            (*h).block_len as Int64,
        ) != (*h).block_len as Int64
        {
            HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
            return (FALSE) as BOOL;
        }

        cur = page_buf;
        lenRemain = _CHM_PMGL_LEN as ::core::ffi::c_uint;
        if _unmarshal_pmgl_header(
            core::ptr::addr_of_mut!(cur),
            core::ptr::addr_of_mut!(lenRemain),
            core::ptr::addr_of_mut!(header),
        ) == 0
        {
            HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
            return (FALSE) as BOOL;
        }
        end = page_buf
            .offset((*h).block_len as isize)
            .offset(-(header.free_space as isize));

        while cur < end {
            if _chm_parse_PMGL_entry(core::ptr::addr_of_mut!(cur), core::ptr::addr_of_mut!(ui)) == 0 {
                HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
                return (FALSE) as BOOL;
            }

            if it_has_begun == 0 {
                if ui.length == 0
                    && wcsnicmp(
                        core::ptr::addr_of_mut!(ui.path) as *mut WCHAR,
                        core::ptr::addr_of_mut!(prefixRectified) as *mut WCHAR,
                        prefixLen as size_t,
                    ) == 0
                {
                    it_has_begun = (TRUE) as BOOL;
                } else {
                    continue;
                }

                if ui.path[prefixLen as usize] == '\0' as WCHAR {
                    continue;
                }
            } else {
                if wcsnicmp(
                    core::ptr::addr_of_mut!(ui.path) as *mut WCHAR,
                    core::ptr::addr_of_mut!(prefixRectified) as *mut WCHAR,
                    prefixLen as size_t,
                ) != 0
                {
                    HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
                    return (TRUE) as BOOL;
                }
            }

            if lastPathLen != -1 {
                if wcsnicmp(
                    core::ptr::addr_of_mut!(ui.path) as *mut WCHAR,
                    core::ptr::addr_of_mut!(lastPath) as *mut WCHAR,
                    lastPathLen as size_t,
                ) == 0
                {
                    continue;
                }
            }
            lstrcpyW(
                core::ptr::addr_of_mut!(lastPath) as *mut WCHAR as LPWSTR,
                core::ptr::addr_of_mut!(ui.path) as *mut WCHAR as LPCWSTR,
            );
            lastPathLen = lstrlenW(core::ptr::addr_of_mut!(lastPath) as *mut WCHAR as LPCWSTR);

            ui_path_len = (lstrlenW(core::ptr::addr_of_mut!(ui.path) as *mut WCHAR as LPCWSTR)
                - 1) as UInt64;

            if ui.path[ui_path_len as usize] == '/' as WCHAR
                && (what & (CHM_ENUMERATE_DIRS as i32)) == 0
            {
                continue;
            }

            if ui.path[ui_path_len as usize] != '/' as WCHAR
                && (what & (CHM_ENUMERATE_FILES as i32)) == 0
            {
                continue;
            }

            if ui.path[0 as usize] == '/' as WCHAR {
                if ui.path[1 as usize] == '#' as WCHAR
                    || ui.path[1 as usize] == '$' as WCHAR
                {
                    flag = (CHM_ENUMERATE_SPECIAL as i32);
                } else {
                    flag = (CHM_ENUMERATE_NORMAL as i32);
                }
            } else {
                flag = (CHM_ENUMERATE_META as i32);
            }
            if (what & flag) == 0 {
                continue;
            }

            {
                let status: ::core::ffi::c_int = e.unwrap_unchecked()(
                    h,
                    core::ptr::addr_of_mut!(ui),
                    context,
                );
                match (status) as u32 {
                    CHM_ENUMERATOR_FAILURE => {
                        HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
                        return (FALSE) as BOOL;
                    }
                    CHM_ENUMERATOR_CONTINUE => {}
                    CHM_ENUMERATOR_SUCCESS => {
                        HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
                        return (TRUE) as BOOL;
                    }
                    _ => {}
                }
            }
        }

        curPage = header.block_next;
    }

    HeapFree(GetProcessHeap(), 0, page_buf as PVOID);
    return TRUE as BOOL;
}
