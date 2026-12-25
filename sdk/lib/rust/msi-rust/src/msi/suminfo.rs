use crate::msi::database::MSI_OpenDatabaseW;
use crate::msi::handle::alloc_msi_remote_handle;
use crate::msi::handle::alloc_msihandle;
use crate::msi::handle::alloc_msiobject;
use crate::msi::handle::msi_get_remote;
use crate::msi::streams::msi_get_stream;
use crate::msi::package::msi_set_property;
use crate::msi::install::msi_strncpyW;
use crate::msi::install::msi_strncpyWtoA;
use crate::msi::handle::msihandle2msiinfo;
use crate::msi::handle::msiobj_release;
use crate::msi::custom::rpc_filter;
use crate::msi::storages::storage;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_C24F3C21003A: [u16; 20] = [
    0x0005u16, 0x0053, 0x0075, 0x006D, 0x006D, 0x0061, 0x0072, 0x0079, 0x0049, 0x006E,
    0x0066, 0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_F783454A6E49: [u16; 12] = [
    0x0050u16, 0x0061, 0x0063, 0x006B, 0x0061, 0x0067, 0x0065, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
// WINAPI in the C: `extern "system"` (the translation's `extern "C"` is wrong on i386).
static mut pPropVariantChangeType: Option<
    unsafe extern "system" fn(
        *mut PROPVARIANT,
        *const PROPVARIANT,
        PROPVAR_CHANGE_FLAGS,
        VARTYPE,
    ) -> HRESULT,
> = None;

// #define COBJMACROS: no Rust counterpart, omitted.
// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug-channel registration, omitted.

// suminfo.c declares all of these inside pshpack1.h/poppack.h: they overlay a raw stream
// buffer at arbitrary byte offsets, so a plain repr(C) field read there is a misaligned
// (undefined) load. The sizes are identical either way; the alignment is the difference.
#[repr(C, packed)]
pub struct property_set_header {
    pub wByteOrder: WORD,
    pub wFormat: WORD,
    pub dwOSVer: DWORD,
    pub clsID: CLSID,
    pub reserved: DWORD,
}

#[repr(C, packed)]
pub struct format_id_offset {
    pub fmtid: FMTID,
    pub dwOffset: DWORD,
}

#[repr(C, packed)]
pub struct property_section_header {
    pub cbSection: DWORD,
    pub cProperties: DWORD,
}

#[repr(C, packed)]
pub struct property_id_offset {
    pub propid: DWORD,
    pub dwOffset: DWORD,
}

#[repr(C, packed)]
pub struct property_data_u_str {
    pub len: DWORD,
    pub str: [BYTE; 1],
}

#[repr(C, packed)]
pub union property_data_u {
    pub i4: INT,
    pub i2: SHORT,
    pub ft: FILETIME,
    pub str: core::mem::ManuallyDrop<property_data_u_str>,
}

#[repr(C, packed)]
pub struct property_data {
    pub type_: DWORD,
    pub u: property_data_u,
}

pub const SECT_HDR_SIZE: usize = core::mem::size_of::<property_section_header>();
const _: () = {
    core::assert!(core::mem::size_of::<property_set_header>() == 28);
    core::assert!(core::mem::size_of::<format_id_offset>() == 20);
    core::assert!(core::mem::size_of::<property_data>() == 12);
};

pub const PID_DICTIONARY_MSI: u32 = 0;
pub const PID_CODEPAGE_MSI: u32 = 1;
pub const PID_SECURITY_MSI: u32 = 19;

unsafe extern "C" fn free_prop(mut prop: *mut PROPVARIANT) {
    if (*prop).vt as ::core::ffi::c_int == VT_LPSTR as ::core::ffi::c_int {
        free((*prop).__bindgen_anon_1.pszVal as *mut core::ffi::c_void);
    }
    (*prop).vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
}

unsafe extern "C" fn MSI_CloseSummaryInfo(arg: *mut MSIOBJECTHDR) {
    let si: *mut MSISUMMARYINFO = arg as *mut MSISUMMARYINFO;
    let mut i: DWORD = 0;
    while i < MSI_MAX_PROPS {
        free_prop(core::ptr::addr_of_mut!((*si).property[i as usize]));
        i = i.wrapping_add(1);
    }
    IStorage_Release((*si).storage);
}

unsafe extern "C" fn get_type(uiProperty: UINT) -> UINT {
    match uiProperty {
        x if x == ({ PID_CODEPAGE_MSI }) => {
            return VT_I2;
        }
        PID_SUBJECT | PID_AUTHOR | PID_KEYWORDS | PID_COMMENTS | PID_TEMPLATE | PID_LASTAUTHOR | PID_REVNUMBER | PID_APPNAME | PID_TITLE => {
            return VT_LPSTR;
        }
        PID_LASTPRINTED | PID_CREATE_DTM | PID_LASTSAVE_DTM | PID_EDITTIME => {
            return VT_FILETIME;
        }
        PID_WORDCOUNT | PID_CHARCOUNT | PID_PAGECOUNT => {
            return VT_I4;
        }
        x if x == ({ PID_SECURITY_MSI }) => {
            return VT_I4;
        }
        _ => {}
    }
    return VT_EMPTY;
}

unsafe extern "C" fn get_property_count(property: *const PROPVARIANT) -> UINT {
    let mut i: UINT;
    let mut n: UINT = 0 as UINT;
    if property.is_null() {
        return n;
    }
    i = 0 as UINT;
    while i < MSI_MAX_PROPS as UINT {
        if (*property.offset(i as isize)).vt as ::core::ffi::c_int
            != VT_EMPTY as ::core::ffi::c_int
        {
            n = n.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return n;
}

unsafe extern "C" fn propvar_changetype(
    changed: *mut PROPVARIANT,
    property: *mut PROPVARIANT,
    vt: VARTYPE,
) -> UINT {
    let mut hr: HRESULT = 0;
    let propsys: HMODULE = LoadLibraryA(b"propsys.dll\0" as *const u8 as LPCSTR) as HMODULE;
    pPropVariantChangeType = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<
            unsafe extern "system" fn(
                *mut PROPVARIANT,
                *const PROPVARIANT,
                PROPVAR_CHANGE_FLAGS,
                VARTYPE,
            ) -> HRESULT,
        >,
    >(::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
        GetProcAddress(
            propsys as HINSTANCE,
            b"PropVariantChangeType\0" as *const u8 as LPCSTR,
        ),
    ));

    if pPropVariantChangeType.is_none() {
        ERR!("PropVariantChangeType function missing!\n");
        return ERROR_FUNCTION_FAILED as UINT;
    }

    hr = (pPropVariantChangeType.unwrap_unchecked())(
        changed,
        property,
        0 as PROPVAR_CHANGE_FLAGS,
        vt,
    );
    return (if hr == S_OK {
        ERROR_SUCCESS
    } else {
        ERROR_FUNCTION_FAILED
    }) as UINT;
}

unsafe extern "C" fn read_properties_from_data(
    mut prop: *mut PROPVARIANT,
    mut data: LPBYTE,
    mut sz: DWORD,
) {
    let mut type_0: UINT = 0;
    let mut i: DWORD = 0;
    let mut size: DWORD = 0;
    let mut propdata: *mut property_data = ::core::ptr::null_mut::<property_data>();
    let mut property: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    let mut ptr: *mut PROPVARIANT = ::core::ptr::null_mut::<PROPVARIANT>();
    let mut changed: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    let mut idofs: *mut property_id_offset = ::core::ptr::null_mut::<property_id_offset>();
    let mut section_hdr: *mut property_section_header =
        ::core::ptr::null_mut::<property_section_header>();

    section_hdr = data.offset(0 as isize) as *mut BYTE as *mut property_section_header;
    idofs = data.offset(SECT_HDR_SIZE as isize) as *mut BYTE as *mut property_id_offset;

    /* now set all the properties */
    i = 0;
    while i < (*section_hdr).cProperties {
        if (*idofs.offset(i as isize)).propid >= MSI_MAX_PROPS {
            ERR!("unknown property ID %lu\n", (*idofs.offset(i as isize)).propid);
            break;
        }

        type_0 = get_type((*idofs.offset(i as isize)).propid);
        if type_0 == VT_EMPTY {
            ERR!("propid %lu has unknown type\n", (*idofs.offset(i as isize)).propid);
            break;
        }

        propdata = data.offset((*idofs.offset(i as isize)).dwOffset as isize) as *mut BYTE
            as *mut property_data;

        /* check we don't run off the end of the data */
        // `sz - dwOffset - 4` below underflowed for an offset past the end (Wine 4e576414).
        if ((*idofs.offset(i as isize)).dwOffset as u64) + (::core::mem::size_of::<DWORD>() as u64) > sz as u64 {
            ERR!("not enough data\n");
            break;
        }
        size = (sz.wrapping_sub((*idofs.offset(i as isize)).dwOffset) as usize)
            .wrapping_sub(::core::mem::size_of::<DWORD>() as usize) as DWORD;
        if ::core::mem::size_of::<DWORD>() as usize > size as usize
            || ((*propdata).type_ == VT_FILETIME
                && ::core::mem::size_of::<FILETIME>() as usize > size as usize)
            || ((*propdata).type_ == VT_LPSTR
                && ((*(&raw mut (*propdata).u.str as *mut property_data_u_str)).len as usize)
                    .wrapping_add(::core::mem::size_of::<DWORD>() as usize)
                    > size as usize)
        {
            ERR!("not enough data\n");
            break;
        }

        property.vt = (*propdata).type_ as VARTYPE;
        if (*propdata).type_ == VT_LPSTR {
            // a zero length made `str[len - 1] = 0` write before the block (Wine e6eac2d1)
            if (*(&raw mut (*propdata).u.str as *mut property_data_u_str)).len == 0 {
                WARN!("zero length string\n");
                break;
            }
            let mut str: *mut ::core::ffi::c_char =
                malloc((*(&raw mut (*propdata).u.str as *mut property_data_u_str)).len as size_t) as *mut ::core::ffi::c_char;
            memcpy(
                str as *mut ::core::ffi::c_void,
                &raw mut (*(&raw mut (*propdata).u.str as *mut property_data_u_str)).str as *mut BYTE as *const ::core::ffi::c_void,
                (*(&raw mut (*propdata).u.str as *mut property_data_u_str)).len as size_t,
            );
            *str.offset(((*(&raw mut (*propdata).u.str as *mut property_data_u_str)).len - 1) as isize) =
                0;
            property.__bindgen_anon_1.pszVal = str as LPSTR;
        } else if (*propdata).type_ == VT_FILETIME {
            property.__bindgen_anon_1.filetime = (*propdata).u.ft;
        } else if (*propdata).type_ == VT_I2 {
            property.__bindgen_anon_1.iVal = (*propdata).u.i2 as ::core::ffi::c_short;
        } else if (*propdata).type_ == VT_I4 {
            property.__bindgen_anon_1.lVal = (*propdata).u.i4 as LONG;
        }

        /* check the type is the same as we expect */
        if type_0 as DWORD != (*propdata).type_ {
            propvar_changetype(&raw mut changed, &raw mut property, type_0 as VARTYPE);
            ptr = &raw mut changed;
        } else {
            ptr = &raw mut property;
        }

        *prop.offset((*idofs.offset(i as isize)).propid as isize) = *ptr;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn load_summary_info(mut si: *mut MSISUMMARYINFO, mut stm: *mut IStream) -> UINT {
    let mut set_hdr: property_set_header = core::mem::zeroed();
    let mut format_hdr: format_id_offset = core::mem::zeroed();
    let mut section_hdr: property_section_header = core::mem::zeroed();
    let mut data: LPBYTE = core::ptr::null_mut();
    let mut ofs: LARGE_INTEGER = core::mem::zeroed();
    let mut count: ULONG = 0;
    let mut sz: ULONG = 0;
    let mut r: HRESULT = 0;

    /* read the header */
    sz = core::mem::size_of::<property_set_header>() as ULONG;
    r = IStream_Read(
        stm,
        core::ptr::addr_of_mut!(set_hdr) as *mut core::ffi::c_void,
        sz,
        core::ptr::addr_of_mut!(count),
    );
    if r < 0 as HRESULT || count != sz {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if set_hdr.wByteOrder != 0xfffe as WORD {
        ERR!("property set not big-endian %04X\n", set_hdr.wByteOrder as core::ffi::c_uint);
        return ERROR_FUNCTION_FAILED as UINT;
    }

    sz = core::mem::size_of::<format_id_offset>() as ULONG;
    r = IStream_Read(
        stm,
        core::ptr::addr_of_mut!(format_hdr) as *mut core::ffi::c_void,
        sz,
        core::ptr::addr_of_mut!(count),
    );
    if r < 0 as HRESULT || count != sz {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* check the format id is correct */
    if IsEqualGUID!(
        core::ptr::addr_of!(FMTID_SummaryInformation),
        core::ptr::addr_of!(format_hdr.fmtid),
    ) == false
    {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* seek to the location of the section */
    ofs.QuadPart = format_hdr.dwOffset as LONGLONG;
    r = IStream_Seek(
        stm,
        ofs,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if r < 0 as HRESULT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* read the section itself */
    sz = SECT_HDR_SIZE as ULONG;
    r = IStream_Read(
        stm,
        core::ptr::addr_of_mut!(section_hdr) as *mut core::ffi::c_void,
        sz,
        core::ptr::addr_of_mut!(count),
    );
    if r < 0 as HRESULT || count != sz {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if section_hdr.cProperties > MSI_MAX_PROPS as DWORD {
        ERR!("too many properties %lu\n", section_hdr.cProperties);
        return ERROR_FUNCTION_FAILED as UINT;
    }

    data = malloc(section_hdr.cbSection as usize) as LPBYTE;
    if data.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    memcpy(
        data as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(section_hdr) as *const core::ffi::c_void,
        SECT_HDR_SIZE as usize,
    );

    /* read all the data in one go */
    sz = section_hdr.cbSection.wrapping_sub(SECT_HDR_SIZE as DWORD) as ULONG;
    r = IStream_Read(
        stm,
        data.offset(SECT_HDR_SIZE as isize) as *mut core::ffi::c_void,
        sz,
        core::ptr::addr_of_mut!(count),
    );
    if r >= 0 as HRESULT && count == sz {
        read_properties_from_data(
            core::ptr::addr_of_mut!((*si).property) as *mut PROPVARIANT,
            data,
            sz.wrapping_add(SECT_HDR_SIZE as DWORD),
        );
    } else {
        ERR!("failed to read properties %lu %lu\n", count, sz);
    }

    free(data as *mut core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn write_dword(mut data: LPBYTE, mut ofs: DWORD, mut val: DWORD) -> DWORD {
    if !data.is_null() {
        let fresh15 = ofs;
        ofs = ofs.wrapping_add(1);
        *data.offset(fresh15 as isize) = (val & 0xff) as BYTE;
        let fresh16 = ofs;
        ofs = ofs.wrapping_add(1);
        *data.offset(fresh16 as isize) = ((val >> 8) & 0xff) as BYTE;
        let fresh17 = ofs;
        ofs = ofs.wrapping_add(1);
        *data.offset(fresh17 as isize) = ((val >> 16) & 0xff) as BYTE;
        let fresh18 = ofs;
        ofs = ofs.wrapping_add(1);
        *data.offset(fresh18 as isize) = ((val >> 24) & 0xff) as BYTE;
    }
    return 4;
}

unsafe extern "C" fn write_filetime(data: LPBYTE, ofs: DWORD, ft: *const FILETIME) -> DWORD {
    write_dword(data, ofs, (*ft).dwLowDateTime);
    write_dword(data, ofs.wrapping_add(4), (*ft).dwHighDateTime);
    return 8;
}

unsafe extern "C" fn write_string(mut data: LPBYTE, mut ofs: DWORD, mut str: LPCSTR) -> DWORD {
    let mut len: DWORD = (lstrlenA(str) + 1) as DWORD;
    write_dword(data, ofs, len);
    if !data.is_null() {
        memcpy(
            data.add((ofs + 4) as usize) as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            len as usize,
        );
    }
    return (7 + len) & !(3);
}

unsafe extern "C" fn write_property_to_data(prop: *const PROPVARIANT, data: LPBYTE) -> UINT {
    let mut sz: DWORD = 0 as DWORD;

    if (*prop).vt as ::core::ffi::c_int == VT_EMPTY as ::core::ffi::c_int {
        return sz as UINT;
    }

    /* add the type */
    sz = sz.wrapping_add(write_dword(data, sz, (*prop).vt as DWORD));
    match (*prop).vt as ::core::ffi::c_int {
        v if v == VT_I2 as ::core::ffi::c_int => {
            sz = sz.wrapping_add(write_dword(data, sz, (*prop).__bindgen_anon_1.iVal as DWORD));
        }
        v if v == VT_I4 as ::core::ffi::c_int => {
            sz = sz.wrapping_add(write_dword(data, sz, (*prop).__bindgen_anon_1.lVal as DWORD));
        }
        v if v == VT_FILETIME as ::core::ffi::c_int => {
            sz = sz.wrapping_add(write_filetime(
                data,
                sz,
                core::ptr::addr_of!((*prop).__bindgen_anon_1.filetime),
            ));
        }
        v if v == VT_LPSTR as ::core::ffi::c_int => {
            sz = sz.wrapping_add(write_string(
                data,
                sz,
                (*prop).__bindgen_anon_1.pszVal as LPCSTR,
            ));
        }
        _ => {}
    }
    return sz as UINT;
}

unsafe extern "C" fn save_summary_info(si: *const MSISUMMARYINFO, stm: *mut IStream) -> UINT {
    let mut ret: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut set_hdr: property_set_header = property_set_header {
        wByteOrder: 0,
        wFormat: 0,
        dwOSVer: 0,
        clsID: _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
        reserved: 0,
    };
    let mut format_hdr: format_id_offset = format_id_offset {
        fmtid: _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
        dwOffset: 0,
    };
    let mut section_hdr: property_section_header = property_section_header {
        cbSection: 0,
        cProperties: 0,
    };
    let mut idofs: [property_id_offset; (MSI_MAX_PROPS as _)] =
        [const {
            property_id_offset {
                propid: 0,
                dwOffset: 0,
            }
        }; (MSI_MAX_PROPS as _)];
    let mut data: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut count: ULONG = 0;
    let mut sz: ULONG = 0;
    let mut r: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;

    /* write the header */
    sz = ::core::mem::size_of::<property_set_header>() as ULONG;
    memset(
        &raw mut set_hdr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        sz as size_t,
    );
    set_hdr.wByteOrder = 0xfffe as WORD;
    set_hdr.wFormat = 0 as WORD;
    set_hdr.dwOSVer = 0x00020005 as DWORD; /* build 5, platform id 2 */
    /* set_hdr.clsID is {00000000-0000-0000-0000-000000000000} */
    set_hdr.reserved = 1 as DWORD;
    r = IStream_Write(
        stm,
        &raw mut set_hdr as *const ::core::ffi::c_void,
        sz,
        &raw mut count,
    );
    if r < 0 as HRESULT || count != sz {
        return ret;
    }

    /* write the format header */
    sz = ::core::mem::size_of::<format_id_offset>() as ULONG;
    format_hdr.fmtid = FMTID_SummaryInformation;
    format_hdr.dwOffset = (::core::mem::size_of::<format_id_offset>() as usize)
        .wrapping_add(::core::mem::size_of::<property_set_header>() as usize)
        as DWORD;
    r = IStream_Write(
        stm,
        &raw mut format_hdr as *const ::core::ffi::c_void,
        sz,
        &raw mut count,
    );
    if r < 0 as HRESULT || count != sz {
        return ret;
    }

    /* add up how much space the data will take and calculate the offsets */
    section_hdr.cbSection = ::core::mem::size_of::<property_section_header>() as DWORD;
    section_hdr.cbSection = (section_hdr.cbSection as ::core::ffi::c_ulonglong).wrapping_add(
        (get_property_count(&raw const (*si).property as *const PROPVARIANT) as usize)
            .wrapping_mul(core::mem::size_of_val(&idofs[0]))
            as ::core::ffi::c_ulonglong,
    ) as DWORD as DWORD;
    section_hdr.cProperties = 0 as DWORD;
    i = 0 as ::core::ffi::c_int;
    while i < MSI_MAX_PROPS as ::core::ffi::c_int {
        sz = write_property_to_data(
            (&raw const (*si).property as *const PROPVARIANT).offset(i as isize)
                as *const PROPVARIANT,
            ::core::ptr::null_mut::<BYTE>(),
        ) as ULONG;
        if !(sz == 0) {
            idofs[section_hdr.cProperties as usize].propid = i as DWORD;
            idofs[section_hdr.cProperties as usize].dwOffset = section_hdr.cbSection;
            section_hdr.cProperties = section_hdr.cProperties.wrapping_add(1);
            section_hdr.cbSection = (section_hdr.cbSection as ::core::ffi::c_ulong)
                .wrapping_add(sz as ::core::ffi::c_ulong)
                as DWORD as DWORD;
        }
        i += 1;
    }

    data = calloc(
        (1 as size_t) as _,
        (section_hdr.cbSection as size_t) as _,
    ) as LPBYTE;

    sz = 0 as ULONG;
    memcpy(
        data.offset(sz as isize) as *mut BYTE as *mut ::core::ffi::c_void,
        &raw mut section_hdr as *const ::core::ffi::c_void,
        ::core::mem::size_of::<property_section_header>() as size_t,
    );
    sz = (sz as ::core::ffi::c_ulonglong).wrapping_add(
        ::core::mem::size_of::<property_section_header>() as usize as ::core::ffi::c_ulonglong,
    ) as ULONG as ULONG;

    memcpy(
        data.offset(sz as isize) as *mut BYTE as *mut ::core::ffi::c_void,
        &raw mut idofs as *mut property_id_offset as *const ::core::ffi::c_void,
        (section_hdr.cProperties as size_t)
            .wrapping_mul(core::mem::size_of_val(&idofs[0]) as size_t),
    );
    sz = (sz as ::core::ffi::c_ulonglong).wrapping_add(
        (section_hdr.cProperties as usize)
            .wrapping_mul(core::mem::size_of_val(&idofs[0]) as usize)
            as ::core::ffi::c_ulonglong,
    ) as ULONG as ULONG;

    /* write out the data */
    i = 0 as ::core::ffi::c_int;
    while i < MSI_MAX_PROPS as ::core::ffi::c_int {
        sz = sz.wrapping_add(write_property_to_data(
            (&raw const (*si).property as *const PROPVARIANT).offset(i as isize)
                as *const PROPVARIANT,
            data.offset(sz as isize) as LPBYTE,
        ) as ULONG);
        i += 1;
    }

    r = IStream_Write(stm, data as *const ::core::ffi::c_void, sz, &raw mut count);
    free(data as *mut ::core::ffi::c_void);
    if r < 0 as HRESULT || count != sz {
        return ret;
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn create_suminfo(stg: *mut IStorage, update_count: UINT) -> *mut MSISUMMARYINFO {
    let mut si: *mut MSISUMMARYINFO;

    si = alloc_msiobject(
        MSIHANDLETYPE_SUMMARYINFO as UINT,
        core::mem::size_of::<MSISUMMARYINFO>() as UINT,
        Some(MSI_CloseSummaryInfo as unsafe extern "C" fn(*mut MSIOBJECTHDR) -> ()),
    ) as *mut MSISUMMARYINFO;
    if si.is_null() {
        return core::ptr::null_mut();
    }

    (*si).update_count = update_count;
    IStorage_AddRef(stg);
    (*si).storage = stg;

    return si;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_suminfo(
    stg: *mut IStorage,
    uiUpdateCount: UINT,
    ret: *mut *mut MSISUMMARYINFO,
) -> UINT {
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut r: UINT = 0;

    si = create_suminfo(stg, uiUpdateCount);
    if si.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    hr = IStorage_OpenStream(
        (*si).storage,
        RUSTCONV_WSTR_C24F3C21003A.as_ptr(),
        core::ptr::null_mut(),
        STGM_READ | STGM_SHARE_EXCLUSIVE,
        0,
        core::ptr::addr_of_mut!(stm),
    );
    if hr < 0 {
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED;
    }

    r = load_summary_info(si, stm);
    IStream_Release(stm);
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return r;
    }

    *ret = si;
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_db_suminfo(
    mut db: *mut MSIDATABASE,
    mut uiUpdateCount: UINT,
    mut ret: *mut *mut MSISUMMARYINFO,
) -> UINT {
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut r: UINT;

    si = create_suminfo((*db).storage, uiUpdateCount);
    if si.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    r = msi_get_stream(db, RUSTCONV_WSTR_C24F3C21003A.as_ptr(), core::ptr::addr_of_mut!(stm));
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return r;
    }

    r = load_summary_info(si, stm);
    IStream_Release(stm);
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return r;
    }

    *ret = si;
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetSummaryInformationW(
    hDatabase: MSIHANDLE,
    szDatabase: *const WCHAR,
    uiUpdateCount: UINT,
    pHandle: *mut MSIHANDLE,
) -> UINT {
    let mut si: *mut MSISUMMARYINFO = ::core::ptr::null_mut::<MSISUMMARYINFO>();
    let mut db: *mut MSIDATABASE = ::core::ptr::null_mut::<MSIDATABASE>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%lu, %s, %u, %p\n", hDatabase, debugstr_w(szDatabase), uiUpdateCount, pHandle);
    if pHandle.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if !szDatabase.is_null()
        && *szDatabase.offset(0 as isize) as ::core::ffi::c_int != 0
    {
        let mut persist: LPCWSTR = if uiUpdateCount != 0 {
            MSIDBOPEN_DIRECT
        } else {
            MSIDBOPEN_READONLY
        };
        ret = MSI_OpenDatabaseW(szDatabase as LPCWSTR, persist, &raw mut db);
        if ret != ERROR_SUCCESS as UINT {
            return ret;
        }
    } else {
        db = msihandle2msiinfo(hDatabase, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
        if db.is_null() {
            let mut remote: MSIHANDLE = 0;
            let mut remote_suminfo: MSIHANDLE = 0;
            remote = msi_get_remote(hDatabase);
            if remote == 0 {
                return ERROR_INVALID_HANDLE as UINT;
            }
            let mut code: DWORD = 0;
            if remote_DatabaseGetSummaryInformation_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut ret,
                remote,
                uiUpdateCount,
                &raw mut remote_suminfo,
            ) == 0
            {
                ret = code as UINT;
            }
            if ret == 0 {
                *pHandle = alloc_msi_remote_handle(remote_suminfo);
            }
            return ret;
        }
    }
    ret = msi_get_suminfo((*db).storage, uiUpdateCount, &raw mut si);
    if ret != ERROR_SUCCESS as UINT {
        ret = msi_get_db_suminfo(db, uiUpdateCount, &raw mut si);
    }
    if ret != ERROR_SUCCESS as UINT {
        si = create_suminfo((*db).storage, uiUpdateCount);
        if !si.is_null() {
            ret = ERROR_SUCCESS as UINT;
        }
    }
    if ret == ERROR_SUCCESS as UINT {
        *pHandle = alloc_msihandle(&raw mut (*si).hdr);
        if *pHandle != 0 {
            ret = ERROR_SUCCESS as UINT;
        } else {
            ret = ERROR_NOT_ENOUGH_MEMORY as UINT;
        }
        msiobj_release(&raw mut (*si).hdr);
    }
    msiobj_release(&raw mut (*db).hdr);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetSummaryInformationA(
    hDatabase: MSIHANDLE,
    szDatabase: *const core::ffi::c_char,
    uiUpdateCount: UINT,
    pHandle: *mut MSIHANDLE,
) -> UINT {
    let mut szwDatabase: *mut WCHAR = core::ptr::null_mut();
    let mut ret: UINT = 0;

    if !szDatabase.is_null() {
        szwDatabase = strdupAtoW(szDatabase as LPCSTR) as *mut WCHAR;
        if szwDatabase.is_null() {
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }

    ret = MsiGetSummaryInformationW(
        hDatabase,
        szwDatabase as *const WCHAR,
        uiUpdateCount,
        pHandle,
    );

    free(szwDatabase as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSummaryInfoGetPropertyCount(
    hSummaryInfo: MSIHANDLE,
    pCount: *mut UINT,
) -> UINT {
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();

    si = msihandle2msiinfo(hSummaryInfo, MSIHANDLETYPE_SUMMARYINFO) as *mut MSISUMMARYINFO;
    if si.is_null() {
        let mut remote: MSIHANDLE = 0;
        let mut ret: UINT = 0;

        remote = msi_get_remote(hSummaryInfo);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_SummaryInfoGetPropertyCount_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut ret,
                remote,
                pCount,
            ) == 0
            {
                ret = code as UINT;
            }
        }

        return ret;
    }

    if !pCount.is_null() {
        *pCount = get_property_count(&raw mut (*si).property as *mut PROPVARIANT);
    }
    msiobj_release(&raw mut (*si).hdr);

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_suminfo_get_prop(
    si: *mut MSISUMMARYINFO,
    uiProperty: UINT,
    puiDataType: *mut UINT,
    piValue: *mut INT,
    pftValue: *mut FILETIME,
    str: *mut awstring,
    pcchValueBuf: *mut DWORD,
) -> UINT {
    let mut prop: *mut PROPVARIANT = ::core::ptr::null_mut::<PROPVARIANT>();
    let mut ret: UINT = ERROR_SUCCESS as UINT;
    prop = (&raw mut (*si).property as *mut PROPVARIANT).offset(uiProperty as isize)
        as *mut PROPVARIANT;
    if !puiDataType.is_null() {
        *puiDataType = (*prop).vt as UINT;
    }
    match ((*prop).vt as ::core::ffi::c_int) as u32 {
        VT_I2 => {
            if !piValue.is_null() {
                *piValue = (*prop).__bindgen_anon_1.iVal as INT;
            }
        }
        VT_I4 => {
            if !piValue.is_null() {
                *piValue = (*prop).__bindgen_anon_1.lVal as INT;
            }
        }
        VT_LPSTR => {
            if !pcchValueBuf.is_null() {
                let mut len: DWORD = 0 as DWORD;
                if (*str).unicode != 0 {
                    len = (MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*prop).__bindgen_anon_1.pszVal as LPCSTR,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<WCHAR>(),
                        0 as ::core::ffi::c_int,
                    ) - 1 as ::core::ffi::c_int) as DWORD;
                    MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*prop).__bindgen_anon_1.pszVal as LPCSTR,
                        -(1 as ::core::ffi::c_int),
                        (*str).str_.w,
                        *pcchValueBuf as ::core::ffi::c_int,
                    );
                } else {
                    len = lstrlenA((*prop).__bindgen_anon_1.pszVal as LPCSTR) as DWORD;
                    if !(*str).str_.a.is_null() {
                        lstrcpynA(
                            (*str).str_.a,
                            (*prop).__bindgen_anon_1.pszVal as LPCSTR,
                            *pcchValueBuf as ::core::ffi::c_int,
                        );
                    }
                }
                if len >= *pcchValueBuf {
                    ret = ERROR_MORE_DATA as UINT;
                }
                *pcchValueBuf = len;
            }
        }
        VT_FILETIME => {
            if !pftValue.is_null() {
                *pftValue = (*prop).__bindgen_anon_1.filetime;
            }
        }
        VT_EMPTY => {}
        _ => {
            WINE_FIXME!("Unknown property variant type\n");
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_suminfo_dup_string(si: *mut MSISUMMARYINFO, uiProperty: UINT) -> LPWSTR {
    let mut prop: *mut PROPVARIANT = core::ptr::null_mut();

    if uiProperty >= MSI_MAX_PROPS {
        return core::ptr::null_mut();
    }
    prop = (core::ptr::addr_of_mut!((*si).property) as *mut PROPVARIANT).add(uiProperty as usize);
    if ((*prop).vt as i32) as u32 != VT_LPSTR {
        return core::ptr::null_mut();
    }
    return strdupAtoW((*prop).__bindgen_anon_1.pszVal as LPCSTR) as LPWSTR;
}

#[no_mangle]
pub unsafe extern "C" fn msi_suminfo_get_int32(si: *mut MSISUMMARYINFO, uiProperty: UINT) -> INT {
    let mut prop: *mut PROPVARIANT = core::ptr::null_mut();

    if uiProperty >= MSI_MAX_PROPS as UINT {
        return -(1 as INT);
    }
    prop = (core::ptr::addr_of_mut!((*si).property) as *mut PROPVARIANT).offset(uiProperty as isize)
        as *mut PROPVARIANT;
    if (*prop).vt as i32 != VT_I4 as i32 {
        return -(1 as INT);
    }
    return (*prop).__bindgen_anon_1.lVal as INT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_suminfo_product(stg: *mut IStorage) -> LPWSTR {
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut prod: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = 0;

    r = msi_get_suminfo(stg, 0, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS {
        ERR!("no summary information!\n");
        return core::ptr::null_mut();
    }
    prod = msi_suminfo_dup_string(si, PID_REVNUMBER);
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return prod;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSummaryInfoGetPropertyA(
    handle: MSIHANDLE,
    uiProperty: UINT,
    puiDataType: *mut UINT,
    piValue: *mut INT,
    pftValue: *mut FILETIME,
    szValueBuf: *mut CHAR,
    pcchValueBuf: *mut DWORD,
) -> UINT {
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut str: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut(),
        },
    };
    let mut r: UINT = 0;

    WINE_TRACE!("%lu, %u, %p, %p, %p, %p, %p\n", handle, uiProperty, puiDataType, piValue, pftValue, szValueBuf, pcchValueBuf);

    if uiProperty >= MSI_MAX_PROPS as UINT {
        if !puiDataType.is_null() {
            *puiDataType = VT_EMPTY as UINT;
        }
        return ERROR_UNKNOWN_PROPERTY as UINT;
    }

    si = msihandle2msiinfo(handle, MSIHANDLETYPE_SUMMARYINFO as UINT) as *mut MSISUMMARYINFO;
    if si.is_null() {
        let mut remote: MSIHANDLE = 0;
        let mut buf: *mut WCHAR = core::ptr::null_mut();

        remote = msi_get_remote(handle);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        let mut code: DWORD = 0;
        if remote_SummaryInfoGetProperty_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            core::ptr::addr_of_mut!(r),
            remote,
            uiProperty,
            puiDataType,
            piValue,
            pftValue,
            core::ptr::addr_of_mut!(buf),
        ) == 0
        {
            r = code as UINT;
        }

        if r == 0 && !buf.is_null() {
            r = msi_strncpyWtoA(
                buf,
                -(1 as core::ffi::c_int),
                szValueBuf,
                pcchValueBuf,
                TRUE as BOOL,
            );
        }

        midl_user_free(buf as *mut core::ffi::c_void);
        return r;
    }

    str.unicode = FALSE as BOOL;
    str.str_.a = szValueBuf as LPSTR;

    r = msi_suminfo_get_prop(
        si,
        uiProperty,
        puiDataType,
        piValue,
        pftValue,
        core::ptr::addr_of_mut!(str),
        pcchValueBuf,
    );
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSummaryInfoGetPropertyW(
    handle: MSIHANDLE,
    uiProperty: UINT,
    puiDataType: *mut UINT,
    piValue: *mut INT,
    pftValue: *mut FILETIME,
    szValueBuf: *mut WCHAR,
    pcchValueBuf: *mut DWORD,
) -> UINT {
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut::<MSISUMMARYINFO>();
    let mut str: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut r: UINT = 0;
    WINE_TRACE!("%lu, %u, %p, %p, %p, %p, %p\n", handle, uiProperty, puiDataType, piValue, pftValue, szValueBuf, pcchValueBuf);
    if uiProperty >= MSI_MAX_PROPS {
        if !puiDataType.is_null() {
            *puiDataType = VT_EMPTY as UINT;
        }
        return ERROR_UNKNOWN_PROPERTY as UINT;
    }
    si = msihandle2msiinfo(handle, MSIHANDLETYPE_SUMMARYINFO as UINT) as *mut MSISUMMARYINFO;
    if si.is_null() {
        let mut remote: MSIHANDLE = 0;
        let mut buf: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        remote = msi_get_remote(handle);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_SummaryInfoGetProperty_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            core::ptr::addr_of_mut!(r),
            remote,
            uiProperty,
            puiDataType,
            piValue,
            pftValue,
            core::ptr::addr_of_mut!(buf),
        ) == 0
        {
            r = code as UINT;
        }
        if r == 0 && !buf.is_null() {
            r = msi_strncpyW(buf, -(1 as ::core::ffi::c_int), szValueBuf, pcchValueBuf);
        }
        midl_user_free(buf as *mut ::core::ffi::c_void);
        return r;
    }
    str.unicode = TRUE as BOOL;
    str.str_.w = szValueBuf as LPWSTR;
    r = msi_suminfo_get_prop(
        si,
        uiProperty,
        puiDataType,
        piValue,
        pftValue,
        core::ptr::addr_of_mut!(str),
        pcchValueBuf,
    );
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return r;
}

unsafe extern "C" fn set_prop(
    si: *mut MSISUMMARYINFO,
    uiProperty: UINT,
    type_0: UINT,
    iValue: INT,
    pftValue: *mut FILETIME,
    str: *mut awcstring,
) -> UINT {
    let mut prop: *mut PROPVARIANT = ::core::ptr::null_mut::<PROPVARIANT>();
    let mut len: UINT = 0;

    prop = (core::ptr::addr_of_mut!((*si).property) as *mut PROPVARIANT).add(uiProperty as usize);

    if (*prop).vt as UINT == VT_EMPTY {
        if (*si).update_count == 0 {
            return ERROR_FUNCTION_FAILED;
        }
        (*si).update_count = (*si).update_count.wrapping_sub(1);
    } else if (*prop).vt as UINT != type_0 {
        return ERROR_SUCCESS;
    }

    free_prop(prop);
    (*prop).vt = type_0 as VARTYPE;

    if type_0 == VT_I4 {
        (*prop).__bindgen_anon_1.lVal = iValue as LONG;
    } else if type_0 == VT_I2 {
        (*prop).__bindgen_anon_1.iVal = iValue as SHORT;
    } else if type_0 == VT_FILETIME {
        (*prop).__bindgen_anon_1.filetime = *pftValue;
    } else if type_0 == VT_LPSTR {
        if (*str).unicode != 0 {
            len = WideCharToMultiByte(
                CP_ACP,
                0,
                (*str).str_.w,
                -1,
                ::core::ptr::null_mut::<CHAR>(),
                0,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as UINT;
            (*prop).__bindgen_anon_1.pszVal = malloc(len as size_t) as LPSTR;
            WideCharToMultiByte(
                CP_ACP,
                0,
                (*str).str_.w,
                -1,
                (*prop).__bindgen_anon_1.pszVal,
                len as INT,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            len = (lstrlenA((*str).str_.a) + 1) as UINT;
            (*prop).__bindgen_anon_1.pszVal = malloc(len as size_t) as LPSTR;
            lstrcpyA((*prop).__bindgen_anon_1.pszVal, (*str).str_.a);
        }
    }

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_suminfo_set_prop(
    si: *mut MSISUMMARYINFO,
    uiProperty: UINT,
    uiDataType: UINT,
    iValue: INT,
    pftValue: *mut FILETIME,
    str: *mut awcstring,
) -> UINT {
    let type_0: UINT = get_type(uiProperty);
    if type_0 == VT_EMPTY as UINT || type_0 != uiDataType {
        return ERROR_DATATYPE_MISMATCH as UINT;
    }

    if uiDataType == VT_LPSTR as UINT && (*str).str_.a.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if uiDataType == VT_FILETIME as UINT && pftValue.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    return set_prop(si, uiProperty, type_0, iValue, pftValue, str);
}

#[no_mangle]
pub unsafe extern "system" fn MsiSummaryInfoSetPropertyW(
    handle: MSIHANDLE,
    uiProperty: UINT,
    uiDataType: UINT,
    iValue: INT,
    pftValue: *mut FILETIME,
    szValue: *const WCHAR,
) -> UINT {
    let mut str: awcstring = core::mem::zeroed();
    let mut si: *mut MSISUMMARYINFO;
    let mut ret: UINT;

    si = msihandle2msiinfo(handle, MSIHANDLETYPE_SUMMARYINFO) as *mut MSISUMMARYINFO;
    if si.is_null() {
        let mut remote: MSIHANDLE;

        remote = msi_get_remote(handle);
        if remote != 0 {
            WARN!("MsiSummaryInfoSetProperty not allowed during a custom action!\n");
            return ERROR_FUNCTION_FAILED;
        }

        return ERROR_INVALID_HANDLE;
    }

    str.unicode = (TRUE as i32);
    str.str_.w = szValue;

    ret = msi_suminfo_set_prop(
        si,
        uiProperty,
        uiDataType,
        iValue,
        pftValue,
        core::ptr::addr_of_mut!(str),
    );
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSummaryInfoSetPropertyA(
    handle: MSIHANDLE,
    uiProperty: UINT,
    uiDataType: UINT,
    iValue: INT,
    pftValue: *mut FILETIME,
    szValue: *const core::ffi::c_char,
) -> UINT {
    let mut str: awcstring = awcstring {
        unicode: 0,
        str_: awcstring__bindgen_ty_1 {
            a: core::ptr::null::<CHAR>(),
        },
    };
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut ret: UINT = 0;

    TRACE!(
        "%lu, %u, %u, %d, %p, %s\n",
        handle,
        uiProperty,
        uiDataType,
        iValue,
        pftValue,
        debugstr_a(szValue)
    );

    si = msihandle2msiinfo(handle, MSIHANDLETYPE_SUMMARYINFO as UINT) as *mut MSISUMMARYINFO;
    if si.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(handle);
        if remote != 0 {
            WARN!("MsiSummaryInfoSetProperty not allowed during a custom action!\n");
            return ERROR_FUNCTION_FAILED;
        }

        return ERROR_INVALID_HANDLE;
    }

    str.unicode = FALSE as BOOL;
    str.str_.a = szValue as LPCSTR;

    ret = msi_suminfo_set_prop(
        si,
        uiProperty,
        uiDataType,
        iValue,
        pftValue,
        core::ptr::addr_of_mut!(str),
    );
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_suminfo_persist(si: *mut MSISUMMARYINFO) -> UINT {
    let mut ret: UINT = ERROR_FUNCTION_FAILED;
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut grfMode: DWORD;
    let mut r: HRESULT;

    grfMode = (STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE) as DWORD;
    r = IStorage_CreateStream(
        (*si).storage,
        RUSTCONV_WSTR_C24F3C21003A.as_ptr(),
        grfMode,
        0,
        0,
        core::ptr::addr_of_mut!(stm),
    );
    if (r >= 0) {
        ret = save_summary_info(si, stm);
        IStream_Release(stm);
    }
    return ret;
}

unsafe extern "C" fn parse_filetime(str: LPCWSTR, ft: *mut FILETIME) {
    let mut lt: SYSTEMTIME = core::mem::zeroed();
    let mut utc: SYSTEMTIME = core::mem::zeroed();
    let mut p: *const WCHAR = str as *const WCHAR;
    let mut end: *mut WCHAR = core::ptr::null_mut();

    memset(
        core::ptr::addr_of_mut!(lt) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<SYSTEMTIME>(),
    );

    /* YYYY/MM/DD hh:mm:ss */

    while iswspace((*p as u32) as u16) != 0 {
        p = p.add(1);
    }

    lt.wYear = wcstol(p, core::ptr::addr_of_mut!(end), 10 as core::ffi::c_int) as WORD;
    if *end as core::ffi::c_int != '/' as i32 {
        return;
    }
    p = end.add(1 as usize) as *const WCHAR;

    lt.wMonth = wcstol(p, core::ptr::addr_of_mut!(end), 10 as core::ffi::c_int) as WORD;
    if *end as core::ffi::c_int != '/' as i32 {
        return;
    }
    p = end.add(1 as usize) as *const WCHAR;

    lt.wDay = wcstol(p, core::ptr::addr_of_mut!(end), 10 as core::ffi::c_int) as WORD;
    if *end as core::ffi::c_int != ' ' as i32 {
        return;
    }
    p = end.add(1 as usize) as *const WCHAR;

    while iswspace((*p as u32) as u16) != 0 {
        p = p.add(1);
    }

    lt.wHour = wcstol(p, core::ptr::addr_of_mut!(end), 10 as core::ffi::c_int) as WORD;
    if *end as core::ffi::c_int != ':' as i32 {
        return;
    }
    p = end.add(1 as usize) as *const WCHAR;

    lt.wMinute = wcstol(p, core::ptr::addr_of_mut!(end), 10 as core::ffi::c_int) as WORD;
    if *end as core::ffi::c_int != ':' as i32 {
        return;
    }
    p = end.add(1 as usize) as *const WCHAR;

    lt.wSecond = wcstol(p, core::ptr::addr_of_mut!(end), 10 as core::ffi::c_int) as WORD;

    TzSpecificLocalTimeToSystemTime(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(lt),
        core::ptr::addr_of_mut!(utc),
    );
    SystemTimeToFileTime(core::ptr::addr_of_mut!(utc), ft);
}

unsafe extern "C" fn parse_prop(
    mut prop: LPCWSTR,
    mut value: LPCWSTR,
    mut pid: *mut UINT,
    mut int_value: *mut INT,
    mut ft_value: *mut FILETIME,
    mut str_value: *mut awcstring,
) -> UINT {
    *pid = wcstol(
        prop as *const wchar_t,
        ::core::ptr::null_mut::<*mut wchar_t>(),
        10 as ::core::ffi::c_int,
    ) as UINT;
    match *pid {
        // The C's `#ifdef __REACTOS__` arms (PID_CODEPAGE_MSI / PID_SECURITY_MSI); the
        // `#else` PID_CODEPAGE / PID_SECURITY have the same values (1, 19).
        PID_CODEPAGE_MSI
        | PID_WORDCOUNT
        | PID_CHARCOUNT
        | PID_SECURITY_MSI
        | PID_PAGECOUNT => {
            *int_value = wcstol(
                value as *const wchar_t,
                ::core::ptr::null_mut::<*mut wchar_t>(),
                10 as ::core::ffi::c_int,
            ) as INT;
        }
        PID_LASTPRINTED | PID_CREATE_DTM | PID_LASTSAVE_DTM => {
            parse_filetime(value, ft_value);
        }
        PID_SUBJECT
        | PID_AUTHOR
        | PID_KEYWORDS
        | PID_COMMENTS
        | PID_TEMPLATE
        | PID_LASTAUTHOR
        | PID_REVNUMBER
        | PID_APPNAME
        | PID_TITLE => {
            (*str_value).str_.w = value;
            (*str_value).unicode = TRUE as BOOL;
        }
        _ => {
            WARN!("unhandled prop id %u\n", *pid);
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_add_suminfo(
    db: *mut MSIDATABASE,
    records: *mut *mut LPWSTR,
    num_records: ::core::ffi::c_int,
    num_columns: ::core::ffi::c_int,
) -> UINT {
    let mut r: UINT = 0;
    let mut i: ::core::ffi::c_int;
    let mut j: ::core::ffi::c_int;
    let mut si: *mut MSISUMMARYINFO = ::core::ptr::null_mut::<MSISUMMARYINFO>();

    r = msi_get_suminfo(
        (*db).storage,
        (num_records * (num_columns / 2)) as UINT,
        ::core::ptr::addr_of_mut!(si),
    );
    if r != ERROR_SUCCESS {
        si = create_suminfo(
            (*db).storage,
            (num_records * (num_columns / 2)) as UINT,
        );
        if si.is_null() {
            return ERROR_OUTOFMEMORY;
        }
        r = ERROR_SUCCESS;
    }

    'end: {
        i = 0;
        while i < num_records {
            j = 0;
            while j < num_columns {
                let mut pid: UINT = 0;
                let mut int_value: INT = 0 as INT;
                let mut ft_value: FILETIME = _FILETIME {
                    dwLowDateTime: 0,
                    dwHighDateTime: 0,
                };
                let mut str_value: awcstring = awcstring {
                    unicode: 0,
                    str_: awcstring__bindgen_ty_1 {
                        a: ::core::ptr::null::<CHAR>(),
                    },
                };

                r = parse_prop(
                    *(*records.offset(i as isize)).offset(j as isize) as LPCWSTR,
                    *(*records.offset(i as isize)).offset((j + 1) as isize)
                        as LPCWSTR,
                    ::core::ptr::addr_of_mut!(pid),
                    ::core::ptr::addr_of_mut!(int_value),
                    ::core::ptr::addr_of_mut!(ft_value),
                    ::core::ptr::addr_of_mut!(str_value),
                );
                if r != ERROR_SUCCESS {
                    break 'end;
                }

                r = set_prop(
                    si,
                    pid,
                    get_type(pid),
                    int_value,
                    ::core::ptr::addr_of_mut!(ft_value),
                    ::core::ptr::addr_of_mut!(str_value),
                );
                if r != ERROR_SUCCESS {
                    break 'end;
                }

                j += 2;
            }
            i += 1;
        }
    }

    if r == ERROR_SUCCESS {
        r = msi_suminfo_persist(si);
    }

    msiobj_release(::core::ptr::addr_of_mut!((*si).hdr));
    return r;
}

unsafe extern "C" fn save_prop(
    mut si: *mut MSISUMMARYINFO,
    mut handle: HANDLE,
    mut row: UINT,
) -> UINT {
    static fmt_systemtime: &[u8] = b"%04u/%02u/%02u %02u:%02u:%02u\0";
    let mut data: [core::ffi::c_char; 36] = [0; 36];
    static fmt_begin: &[u8] = b"%u\t\0";
    static data_end: &[u8] = b"\r\n\0";
    static fmt_int: &[u8] = b"%u\0";
    let mut r: UINT = 0;
    let mut data_type: UINT = 0;
    let mut system_time: SYSTEMTIME = core::mem::zeroed();
    let mut file_time: FILETIME = core::mem::zeroed();
    let mut int_value: INT = 0;
    let mut str: awstring = core::mem::zeroed();
    let mut len: DWORD = 0;
    let mut sz: DWORD = 0;

    str.unicode = FALSE as BOOL;
    str.str_.a = core::ptr::null_mut::<CHAR>();
    len = 0 as DWORD;
    r = msi_suminfo_get_prop(
        si,
        row,
        core::ptr::addr_of_mut!(data_type),
        core::ptr::addr_of_mut!(int_value),
        core::ptr::addr_of_mut!(file_time),
        core::ptr::addr_of_mut!(str),
        core::ptr::addr_of_mut!(len),
    );
    if r != ERROR_SUCCESS as UINT && r != ERROR_MORE_DATA as UINT {
        return r;
    }
    if data_type == VT_EMPTY as UINT {
        return ERROR_SUCCESS as UINT; /* property not set */
    }
    sz = sprintf(
        data.as_mut_ptr(),
        fmt_begin.as_ptr() as *const core::ffi::c_char,
        row,
    ) as DWORD;
    if WriteFile(
        handle,
        data.as_mut_ptr() as LPCVOID,
        sz,
        core::ptr::addr_of_mut!(sz),
        core::ptr::null_mut(),
    ) == 0
    {
        return ERROR_WRITE_FAULT as UINT;
    }

    match data_type {
        VT_I2 | VT_I4 => {
            sz = sprintf(
                data.as_mut_ptr(),
                fmt_int.as_ptr() as *const core::ffi::c_char,
                int_value,
            ) as DWORD;
            if WriteFile(
                handle,
                data.as_mut_ptr() as LPCVOID,
                sz,
                core::ptr::addr_of_mut!(sz),
                core::ptr::null_mut(),
            ) == 0
            {
                return ERROR_WRITE_FAULT as UINT;
            }
        }
        VT_LPSTR => {
            len = len.wrapping_add(1);
            str.str_.a = malloc(len as size_t) as LPSTR;
            if str.str_.a.is_null() {
                return ERROR_OUTOFMEMORY as UINT;
            }
            r = msi_suminfo_get_prop(
                si,
                row,
                core::ptr::null_mut::<UINT>(),
                core::ptr::null_mut::<INT>(),
                core::ptr::null_mut::<FILETIME>(),
                core::ptr::addr_of_mut!(str),
                core::ptr::addr_of_mut!(len),
            );
            if r != ERROR_SUCCESS as UINT {
                free(str.str_.a as *mut core::ffi::c_void);
                return r;
            }
            sz = len;
            if WriteFile(
                handle,
                str.str_.a as LPCVOID,
                sz,
                core::ptr::addr_of_mut!(sz),
                core::ptr::null_mut(),
            ) == 0
            {
                free(str.str_.a as *mut core::ffi::c_void);
                return ERROR_WRITE_FAULT as UINT;
            }
            free(str.str_.a as *mut core::ffi::c_void);
        }
        VT_FILETIME => {
            if FileTimeToSystemTime(
                core::ptr::addr_of!(file_time),
                core::ptr::addr_of_mut!(system_time),
            ) == 0
            {
                return ERROR_FUNCTION_FAILED as UINT;
            }
            sz = sprintf(
                data.as_mut_ptr(),
                fmt_systemtime.as_ptr() as *const core::ffi::c_char,
                system_time.wYear as core::ffi::c_int,
                system_time.wMonth as core::ffi::c_int,
                system_time.wDay as core::ffi::c_int,
                system_time.wHour as core::ffi::c_int,
                system_time.wMinute as core::ffi::c_int,
                system_time.wSecond as core::ffi::c_int,
            ) as DWORD;
            if WriteFile(
                handle,
                data.as_mut_ptr() as LPCVOID,
                sz,
                core::ptr::addr_of_mut!(sz),
                core::ptr::null_mut(),
            ) == 0
            {
                return ERROR_WRITE_FAULT as UINT;
            }
        }
        VT_EMPTY => {
            /* cannot reach here, property not set */
        }
        _ => {
            FIXME!("Unknown property variant type\n");
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }

    sz = (ARRAY_SIZE!(data_end) - 1) as DWORD;
    if WriteFile(
        handle,
        data_end.as_ptr() as *const core::ffi::c_char as LPCVOID,
        sz,
        core::ptr::addr_of_mut!(sz),
        core::ptr::null_mut(),
    ) == 0
    {
        return ERROR_WRITE_FAULT as UINT;
    }

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_export_suminfo(db: *mut MSIDATABASE, handle: HANDLE) -> UINT {
    let mut i: UINT;
    let mut r: UINT;
    let mut num_rows: UINT;
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();

    r = msi_get_suminfo((*db).storage, 0, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS {
        r = msi_get_db_suminfo(db, 0, core::ptr::addr_of_mut!(si));
    }
    if r != ERROR_SUCCESS {
        return r;
    }

    num_rows = get_property_count(core::ptr::addr_of_mut!((*si).property) as *mut PROPVARIANT);
    if num_rows == 0 {
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED;
    }

    i = 0;
    while i < num_rows {
        r = save_prop(si, handle, i);
        if r != ERROR_SUCCESS {
            msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
            return r;
        }
        i += 1;
    }

    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSummaryInfoPersist(handle: MSIHANDLE) -> UINT {
    let mut si: *mut MSISUMMARYINFO;
    let mut ret: UINT;

    si = msihandle2msiinfo(handle, MSIHANDLETYPE_SUMMARYINFO as UINT) as *mut MSISUMMARYINFO;
    if si.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    ret = msi_suminfo_persist(si);

    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCreateTransformSummaryInfoA(
    db: MSIHANDLE,
    db_ref: MSIHANDLE,
    transform: *const core::ffi::c_char,
    error: i32,
    validation: i32,
) -> UINT {
    let mut r: UINT = 0;
    let mut transformW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("%lu, %lu, %s, %d, %d\n", db, db_ref, debugstr_a(transform), error, validation);
    if !transform.is_null() {
        transformW = strdupAtoW(transform as LPCSTR) as *mut WCHAR;
        if transformW.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }
    r = MsiCreateTransformSummaryInfoW(db, db_ref, transformW as *const WCHAR, error, validation);
    free(transformW as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCreateTransformSummaryInfoW(
    db: MSIHANDLE,
    db_ref: MSIHANDLE,
    transform: *const WCHAR,
    error: i32,
    validation: i32,
) -> UINT {
    // FIXME( "%lu, %lu, %s, %d, %d\n", db, db_ref, debugstr_w(transform), error, validation );
    ERROR_FUNCTION_FAILED
}
#[no_mangle]
pub unsafe extern "C" fn msi_load_suminfo_properties(mut package: *mut MSIPACKAGE) -> UINT {
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut::<MSISUMMARYINFO>();
    let mut package_code: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut r: UINT = 0;
    let mut len: DWORD = 0;
    let mut str: awstring = awstring {
        unicode: 0,
        str_: awstring__bindgen_ty_1 {
            a: core::ptr::null_mut::<CHAR>(),
        },
    };
    let mut count: INT = 0;

    r = msi_get_suminfo((*(*package).db).storage, 0, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS {
        r = msi_get_db_suminfo((*package).db, 0, core::ptr::addr_of_mut!(si));
        if r != ERROR_SUCCESS {
            ERR!("Unable to open summary information stream %u\n", r);
            return r;
        }
    }

    str.unicode = (TRUE as i32);
    str.str_.w = core::ptr::null_mut::<WCHAR>();
    len = 0;
    r = msi_suminfo_get_prop(
        si,
        PID_REVNUMBER,
        core::ptr::null_mut::<UINT>(),
        core::ptr::null_mut::<INT>(),
        core::ptr::null_mut::<FILETIME>(),
        core::ptr::addr_of_mut!(str),
        core::ptr::addr_of_mut!(len),
    );
    if r != ERROR_MORE_DATA {
        WARN!("Unable to query revision number %u\n", r);
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return ERROR_FUNCTION_FAILED;
    }

    len = len.wrapping_add(1);
    package_code = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if package_code.is_null() {
        return ERROR_OUTOFMEMORY;
    }
    str.str_.w = package_code as LPWSTR;

    r = msi_suminfo_get_prop(
        si,
        PID_REVNUMBER,
        core::ptr::null_mut::<UINT>(),
        core::ptr::null_mut::<INT>(),
        core::ptr::null_mut::<FILETIME>(),
        core::ptr::addr_of_mut!(str),
        core::ptr::addr_of_mut!(len),
    );
    if r != ERROR_SUCCESS {
        free(package_code as *mut core::ffi::c_void);
        msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
        return r;
    }

    r = msi_set_property(
        (*package).db,
        RUSTCONV_WSTR_F783454A6E49.as_ptr(),
        package_code,
        len as INT,
    );
    free(package_code as *mut core::ffi::c_void);

    count = 0;
    msi_suminfo_get_prop(
        si,
        PID_WORDCOUNT,
        core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(count),
        core::ptr::null_mut::<FILETIME>(),
        core::ptr::null_mut::<awstring>(),
        core::ptr::null_mut::<DWORD>(),
    );
    (*package).WordCount = count as UINT;

    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SummaryInfoGetPropertyCount(
    suminfo: MSIHANDLE,
    count: *mut UINT,
) -> UINT {
    MsiSummaryInfoGetPropertyCount(suminfo, count)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SummaryInfoGetProperty(
    suminfo: MSIHANDLE,
    property: UINT,
    type_: *mut UINT,
    value: *mut INT,
    ft: *mut FILETIME,
    buf: *mut LPWSTR,
) -> UINT {
    let mut empty: [WCHAR; 1 as usize] = [0; 1 as usize];
    let mut size: DWORD = 0 as DWORD;
    let mut r: UINT;

    r = MsiSummaryInfoGetPropertyW(
        suminfo,
        property,
        type_,
        value,
        ft,
        core::ptr::addr_of_mut!(empty) as *mut WCHAR,
        core::ptr::addr_of_mut!(size),
    );
    if r == ERROR_MORE_DATA as UINT {
        size = size.wrapping_add(1);
        *buf = midl_user_allocate(
            (size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*buf).is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        r = MsiSummaryInfoGetPropertyW(
            suminfo,
            property,
            type_,
            value,
            ft,
            *buf,
            core::ptr::addr_of_mut!(size),
        );
    }
    return r;
}
