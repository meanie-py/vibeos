use crate::msi::handle::alloc_msihandle;
use crate::msi::handle::alloc_msiobject;
use crate::msi::handle::msihandle2msiinfo;
use crate::msi::handle::msiobj_lock;
use crate::msi::handle::msiobj_release;
use crate::msi::handle::msiobj_unlock;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const MSIFIELD_NULL: i32 = 0;
pub const MSIFIELD_INT: i32 = 1;
pub const MSIFIELD_WSTR: i32 = 3;
pub const MSIFIELD_STREAM: i32 = 4;

unsafe extern "C" fn MSI_FreeField(field: *mut MSIFIELD) {
    match ((*field).type_) as i32 {
        MSIFIELD_NULL | MSIFIELD_INT => {}
        MSIFIELD_WSTR => {
            free((*field).u.szwVal as *mut core::ffi::c_void);
        }
        MSIFIELD_STREAM => {
            IStream_Release((*field).u.stream);
        }
        _ => {
            ERR!("Invalid field type %d\n", (*field).type_);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSI_CloseRecord(arg: *mut MSIOBJECTHDR) {
    let rec: *mut MSIRECORD = arg as *mut MSIRECORD;
    let mut i: UINT = 0;
    while i <= (*rec).count {
        MSI_FreeField(core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*rec).fields[0]).add(i as usize))) as *mut MSIFIELD);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSI_CreateRecord(cParams: UINT) -> *mut MSIRECORD {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();

    if cParams > 65535 {
        return core::ptr::null_mut();
    }

    rec = alloc_msiobject(
        MSIHANDLETYPE_RECORD as UINT,
        FIELD_OFFSET!(MSIRECORD, fields[cParams.wrapping_add(1) as usize]) as UINT,
        Some(MSI_CloseRecord as unsafe extern "C" fn(*mut MSIOBJECTHDR) -> ()),
    ) as *mut MSIRECORD;

    if !rec.is_null() {
        (*rec).count = cParams;
    }
    return rec;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCreateRecord(cParams: UINT) -> MSIHANDLE {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: MSIHANDLE = 0;

    rec = MSI_CreateRecord(cParams);
    if !rec.is_null() {
        ret = alloc_msihandle(core::ptr::addr_of_mut!((*rec).hdr));
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn MSI_RecordGetFieldCount(rec: *const MSIRECORD) -> UINT {
    (*rec).count
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordGetFieldCount(handle: MSIHANDLE) -> UINT {
    let mut rec: *mut MSIRECORD;
    let mut ret: UINT;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return (-(1 as i32)) as UINT;
    }

    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordGetFieldCount(rec);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));

    return ret;
}

unsafe extern "C" fn string2intW(str: LPCWSTR, out: *mut ::core::ffi::c_int) -> BOOL {
    let mut x: ::core::ffi::c_int = 0;
    let mut p: LPCWSTR = str;

    if *p == '-' as u16 { /* skip the minus sign */
        p = p.offset(1);
    }
    while *p != 0 {
        if (*p < '0' as u16) || (*p > '9' as u16) {
            return (FALSE) as BOOL;
        }
        x *= 10;
        x += (*p as ::core::ffi::c_int) - ('0' as ::core::ffi::c_int);
        p = p.offset(1);
    }

    if *str.offset(0 as isize) == '-' as u16 { /* check if it's negative */
        x = -x;
    }
    *out = x;

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn msi_strdupW(value: *const WCHAR, len: ::core::ffi::c_int) -> *mut WCHAR {
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if value.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    ret = malloc(
        ((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    memcpy(
        ret as *mut ::core::ffi::c_void,
        value as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    *ret.offset(len as isize) = 0 as WCHAR;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordCopyField(mut in_rec: *mut MSIRECORD, mut in_n: UINT, mut out_rec: *mut MSIRECORD, mut out_n: UINT) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;

    msiobj_lock(core::ptr::addr_of_mut!((*in_rec).hdr));

    if in_n > (*in_rec).count || out_n > (*out_rec).count {
        r = ERROR_FUNCTION_FAILED as UINT;
    } else if in_rec != out_rec || in_n != out_n {
        let mut str: LPWSTR = core::ptr::null_mut::<WCHAR>();
        let mut in_0: *mut MSIFIELD = core::ptr::null_mut::<MSIFIELD>();
        let mut out: *mut MSIFIELD = core::ptr::null_mut::<MSIFIELD>();

        in_0 = (core::ptr::addr_of_mut!((*in_rec).fields) as *mut MSIFIELD).offset(in_n as isize)
            as *mut MSIFIELD;
        out = (core::ptr::addr_of_mut!((*out_rec).fields) as *mut MSIFIELD).offset(out_n as isize)
            as *mut MSIFIELD;

        match ((*in_0).type_) as i32 {
            MSIFIELD_NULL => {}
            MSIFIELD_INT => {
                (*out).u.iVal = (*in_0).u.iVal;
            }
            MSIFIELD_WSTR => {
                str = msi_strdupW((*in_0).u.szwVal as *const WCHAR, (*in_0).len) as LPWSTR;
                if !str.is_null() {
                    (*out).u.szwVal = str;
                    (*out).len = (*in_0).len;
                } else {
                    r = ERROR_OUTOFMEMORY as UINT;
                }
            }
            MSIFIELD_STREAM => {
                IStream_AddRef((*in_0).u.stream);
                (*out).u.stream = (*in_0).u.stream;
            }
            _ => {
                ERR!("invalid field type %d\n", (*in_0).type_);
            }
        }

        if r == ERROR_SUCCESS as UINT {
            (*out).type_ = (*in_0).type_;
        }
    }

    msiobj_unlock(core::ptr::addr_of_mut!((*in_rec).hdr));
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordGetInteger(mut rec: *mut MSIRECORD, mut iField: UINT) -> ::core::ffi::c_int {
    let mut ret: i32 = 0;

    TRACE!("%p %d\n", rec, iField);

    if iField > (*rec).count {
        return (MSI_NULL_INTEGER) as i32;
    }

    match ((*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_) as i32 {
        MSIFIELD_INT => {
            return (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize))
                .u
                .iVal as i32;
        }
        MSIFIELD_WSTR => {
            if string2intW(
                (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize))
                    .u
                    .szwVal as LPCWSTR,
                core::ptr::addr_of_mut!(ret),
            ) != 0
            {
                return ret;
            }
            return (MSI_NULL_INTEGER) as i32;
        }
        _ => {}
    }

    return (MSI_NULL_INTEGER) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordGetInteger(handle: MSIHANDLE, iField: UINT) -> i32 {
    let mut rec: *mut MSIRECORD;
    let mut ret: UINT;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return (MSI_NULL_INTEGER) as i32;
    }

    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordGetInteger(rec, iField) as UINT;
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));

    return ret as i32;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordClearData(mut handle: MSIHANDLE) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut i: UINT = 0;
    WINE_TRACE!("%lu\n", handle);
    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }
    msiobj_lock(&raw mut (*rec).hdr);
    i = 0 as UINT;
    while i <= (*rec).count {
        MSI_FreeField(
            (&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize) as *mut MSIFIELD,
        );
        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).type_ =
            MSIFIELD_NULL as UINT;
        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
            .u
            .iVal = 0 as core::ffi::c_int as INT;
        i = i.wrapping_add(1);
    }
    msiobj_unlock(&raw mut (*rec).hdr);
    msiobj_release(&raw mut (*rec).hdr);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordSetInteger(rec: *mut MSIRECORD, iField: UINT, iVal: ::core::ffi::c_int) -> UINT {
    if iField > (*rec).count {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    MSI_FreeField(
        (core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize),
    );

    if iVal as u32 == MSI_NULL_INTEGER as u32 {
        (*(core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize)).type_ =
            MSIFIELD_NULL as UINT;
        (*(core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize))
            .u
            .szwVal = core::ptr::null_mut::<WCHAR>();
    } else {
        (*(core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize)).type_ =
            MSIFIELD_INT as UINT;
        (*(core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize))
            .u
            .iVal = iVal as INT;
    }

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordSetInteger(handle: MSIHANDLE, iField: UINT, iVal: i32) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: UINT = 0;
    TRACE!("%lu, %u, %d\n", handle, iField, iVal);
    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE;
    }
    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordSetInteger(rec, iField, iVal);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordIsNull(rec: *mut MSIRECORD, iField: UINT) -> BOOL {
    let mut r: BOOL = (TRUE) as BOOL;

    r = (iField > (*rec).count
        || (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_
            == MSIFIELD_NULL as UINT) as ::core::ffi::c_int as BOOL;

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordIsNull(handle: MSIHANDLE, iField: UINT) -> BOOL {
    let mut rec: *mut MSIRECORD;
    let mut ret: UINT;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return (FALSE) as BOOL;
    }
    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordIsNull(rec, iField) as UINT;
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordGetStringA(
    rec: *mut MSIRECORD,
    iField: UINT,
    szValue: LPSTR,
    pcchValue: LPDWORD,
) -> UINT {
    let mut len: UINT = 0;
    let mut ret: UINT = ERROR_SUCCESS;
    let mut buffer: [CHAR; 16] = [0; 16];

    if iField > (*rec).count {
        if !szValue.is_null() && *pcchValue > 0 {
            *szValue.offset(0 as isize) = 0 as CHAR;
        }
        *pcchValue = 0;
        return ERROR_SUCCESS;
    }

    let field: *mut MSIFIELD =
        (&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize);

    if (*field).type_ == (MSIFIELD_INT as u32) {
        wsprintfA(
            &raw mut buffer as LPSTR,
            b"%d\0" as *const u8 as LPCSTR,
            (*field).u.iVal,
        );
        len = lstrlenA(&raw mut buffer as *mut CHAR as LPCSTR) as UINT;
        if !szValue.is_null() {
            lstrcpynA(
                szValue,
                &raw mut buffer as *mut CHAR as LPCSTR,
                *pcchValue as i32,
            );
        }
    } else if (*field).type_ == (MSIFIELD_WSTR as u32) {
        len = WideCharToMultiByte(
            CP_ACP,
            0,
            (*field).u.szwVal as LPCWSTR,
            (*field).len + 1,
            ::core::ptr::null_mut::<CHAR>(),
            0,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        ) as UINT;
        if !szValue.is_null() {
            WideCharToMultiByte(
                CP_ACP,
                0,
                (*field).u.szwVal as LPCWSTR,
                (*field).len + 1,
                szValue,
                *pcchValue as i32,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        if !szValue.is_null() && *pcchValue != 0 && len as DWORD > *pcchValue {
            *szValue.offset((*pcchValue).wrapping_sub(1 as DWORD) as isize) =
                0 as CHAR;
        }
        if len != 0 {
            len = len.wrapping_sub(1);
        }
    } else if (*field).type_ == (MSIFIELD_NULL as u32) {
        if !szValue.is_null() && *pcchValue > 0 {
            *szValue.offset(0 as isize) = 0 as CHAR;
        }
    } else {
        ret = ERROR_INVALID_PARAMETER;
    }

    if !szValue.is_null() && *pcchValue <= len as DWORD {
        ret = ERROR_MORE_DATA;
    }
    *pcchValue = len;

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordGetStringA(
    handle: MSIHANDLE,
    iField: UINT,
    szValue: *mut core::ffi::c_char,
    pcchValue: *mut DWORD,
) -> UINT {
    let mut rec: *mut MSIRECORD;
    let mut ret: UINT;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE;
    }
    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordGetStringA(rec, iField, szValue as LPSTR, pcchValue as LPDWORD);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_record_get_string(rec: *const MSIRECORD, field: UINT, len: *mut ::core::ffi::c_int) -> *const WCHAR {
    if field > (*rec).count {
        return ::core::ptr::null::<WCHAR>();
    }
    if (*(core::ptr::addr_of!((*rec).fields) as *const MSIFIELD).offset(field as isize)).type_
        != MSIFIELD_WSTR as UINT
    {
        return ::core::ptr::null::<WCHAR>();
    }
    if !len.is_null() {
        *len = (*(core::ptr::addr_of!((*rec).fields) as *const MSIFIELD).offset(field as isize)).len;
    }
    return (*(core::ptr::addr_of!((*rec).fields) as *const MSIFIELD).offset(field as isize))
        .u
        .szwVal as *const WCHAR;
}

#[no_mangle]
pub unsafe extern "C" fn MSI_RecordGetString(rec: *const MSIRECORD, iField: UINT) -> *const WCHAR {
    msi_record_get_string(rec, iField, core::ptr::null_mut())
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordGetStringW(rec: *mut MSIRECORD, iField: UINT, szValue: LPWSTR, pcchValue: LPDWORD) -> UINT {
    let mut len: UINT = 0 as UINT;
    let mut ret: UINT = ERROR_SUCCESS as UINT;
    let mut buffer: [WCHAR; 16] = [0 as WCHAR; 16];

    if iField > (*rec).count {
        if !szValue.is_null() && *pcchValue > 0 as DWORD {
            *szValue.offset(0 as isize) = 0 as WCHAR;
        }
        *pcchValue = 0 as DWORD;
        return ERROR_SUCCESS as UINT;
    }

    match ((*core::ptr::addr_of!((*rec).fields[0]).add(iField as usize)).type_) as i32 {
        MSIFIELD_INT => {
            wsprintfW(
                &raw mut buffer as *mut WCHAR as LPWSTR,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr() as LPCWSTR,
                (*core::ptr::addr_of!((*rec).fields[0]).add(iField as usize)).u.iVal,
            );
            len = lstrlenW(&raw mut buffer as *mut WCHAR as LPCWSTR) as UINT;
            if !szValue.is_null() {
                lstrcpynW(
                    szValue as LPWSTR,
                    &raw mut buffer as *mut WCHAR as LPCWSTR,
                    *pcchValue as i32,
                );
            }
        }
        MSIFIELD_WSTR => {
            len = (*core::ptr::addr_of!((*rec).fields[0]).add(iField as usize)).len as UINT;
            if !szValue.is_null() {
                memcpy(
                    szValue as *mut core::ffi::c_void,
                    (*core::ptr::addr_of!((*rec).fields[0]).add(iField as usize)).u.szwVal as *const core::ffi::c_void,
                    (min!(len.wrapping_add(1 as UINT), *pcchValue) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
            }
        }
        MSIFIELD_NULL => {
            if !szValue.is_null() && *pcchValue > 0 as DWORD {
                *szValue.offset(0 as isize) = 0 as WCHAR;
            }
        }
        _ => {}
    }

    if !szValue.is_null() && *pcchValue <= len as DWORD {
        ret = ERROR_MORE_DATA as UINT;
    }
    *pcchValue = len as DWORD;

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordGetStringW(handle: MSIHANDLE, iField: UINT, szValue: *mut WCHAR, pcchValue: *mut DWORD) -> UINT {
    let mut rec: *mut MSIRECORD;
    let mut ret: UINT;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordGetStringW(rec, iField, szValue, pcchValue);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}

unsafe extern "C" fn get_stream_size(stm: *mut IStream) -> UINT {
    let mut stat: STATSTG = core::mem::zeroed();
    let mut r: HRESULT;

    r = IStream_Stat(stm, core::ptr::addr_of_mut!(stat), STATFLAG_NONAME);
    if r < 0 {
        return 0;
    }
    return stat.cbSize.QuadPart as UINT;
}

unsafe extern "C" fn MSI_RecordDataSize(rec: *mut MSIRECORD, iField: UINT) -> UINT {
    if iField > (*rec).count {
        return 0;
    }
    match ((*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_) as i32 {
        MSIFIELD_INT => return ::core::mem::size_of::<INT>() as UINT,
        MSIFIELD_WSTR => {
            return (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).len
                as UINT;
        }
        MSIFIELD_NULL => {}
        MSIFIELD_STREAM => {
            return get_stream_size(
                (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize))
                    .u
                    .stream,
            );
        }
        _ => {}
    }
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordDataSize(handle: MSIHANDLE, iField: UINT) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%lu, %u\n", handle, iField);
    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return 0;
    }
    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordDataSize(rec, iField);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordSetStringA(
    handle: MSIHANDLE,
    iField: UINT,
    szValue: *const i8,
) -> UINT {
    let mut valueW: *mut WCHAR = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD;
    let mut ret: UINT;

    if !szValue.is_null() && {
        valueW = strdupAtoW(szValue) as *mut WCHAR;
        valueW.is_null()
    } {
        return ERROR_OUTOFMEMORY as UINT;
    }

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        free(valueW as *mut core::ffi::c_void);
        return ERROR_INVALID_HANDLE as UINT;
    }
    msiobj_lock(&raw mut (*rec).hdr);
    ret = MSI_RecordSetStringW(rec, iField, valueW as LPCWSTR);
    msiobj_unlock(&raw mut (*rec).hdr);
    msiobj_release(&raw mut (*rec).hdr);
    free(valueW as *mut core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_record_set_string(mut rec: *mut MSIRECORD, mut field: UINT, mut value: *const WCHAR, mut len: ::core::ffi::c_int) -> UINT {
    if field > (*rec).count {
        return ERROR_INVALID_FIELD as UINT;
    }
    MSI_FreeField(
        (&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize) as *mut MSIFIELD,
    );
    if !value.is_null() && len < 0 as ::core::ffi::c_int {
        len = lstrlenW(value as LPCWSTR) as ::core::ffi::c_int;
    }
    if !value.is_null() && len != 0 {
        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize)).type_ =
            MSIFIELD_WSTR as UINT;
        let ref mut fresh16 = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize))
            .u
            .szwVal;
        *fresh16 = msi_strdupW(value, len) as LPWSTR;
        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize)).len = len;
    } else {
        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize)).type_ =
            MSIFIELD_NULL as UINT;
        let ref mut fresh17 = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize))
            .u
            .szwVal;
        *fresh17 = ::core::ptr::null_mut::<WCHAR>();
        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(field as isize)).len =
            0 as ::core::ffi::c_int;
    }
    return 0 as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordSetStringW(rec: *mut MSIRECORD, iField: UINT, szValue: LPCWSTR) -> UINT {
    return msi_record_set_string(rec, iField, szValue, -1);
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordSetStringW(
    handle: MSIHANDLE,
    iField: UINT,
    szValue: *const WCHAR,
) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%lu, %u, %s\n", handle, iField, debugstr_w(szValue));
    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordSetStringW(rec, iField, szValue as LPCWSTR);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}

unsafe extern "C" fn RECORD_StreamFromFile(szFile: LPCWSTR, pstm: *mut *mut IStream) -> UINT {
    let mut sz: DWORD = 0;
    let mut szHighWord: DWORD = 0;
    let mut read: DWORD = 0;
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut hGlob: HGLOBAL = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut ulSize: ULARGE_INTEGER = core::mem::zeroed();
    WINE_TRACE!("reading %s\n", debugstr_w(szFile as *const WCHAR));
    /* read the file into memory */
    handle = CreateFileW(
        szFile,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    if handle == INVALID_HANDLE_VALUE {
        return GetLastError() as UINT;
    }
    sz = GetFileSize(handle, core::ptr::addr_of_mut!(szHighWord));
    if sz != INVALID_FILE_SIZE && szHighWord == 0 {
        hGlob = GlobalAlloc(GMEM_FIXED, sz as SIZE_T);
        if !hGlob.is_null() {
            let r: BOOL = (ReadFile(
                handle,
                hGlob as PVOID,
                sz,
                core::ptr::addr_of_mut!(read),
                core::ptr::null_mut(),
            ) != 0
                && read == sz) as core::ffi::c_int;
            if r == 0 {
                GlobalFree(hGlob);
                hGlob = core::ptr::null_mut();
            }
        }
    }
    CloseHandle(handle);
    if hGlob.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* make a stream out of it, and set the correct file size */
    hr = CreateStreamOnHGlobal(hGlob, (TRUE) as BOOL, pstm as *mut LPSTREAM);
    if hr < 0 {
        GlobalFree(hGlob);
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* set the correct size - CreateStreamOnHGlobal screws it up */
    ulSize.QuadPart = sz as u64;
    IStream_SetSize(*pstm, ulSize);
    WINE_TRACE!("read %s, %lu bytes into IStream %p\n", debugstr_w(szFile as *const WCHAR), sz, *pstm);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordSetStream(rec: *mut MSIRECORD, iField: UINT, stream: *mut IStream) -> UINT {
    if iField == 0 as UINT || iField > (*rec).count {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    MSI_FreeField((&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize) as *mut MSIFIELD);
    (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_ = MSIFIELD_STREAM as UINT;
    (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).u.stream = stream;

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordSetStreamFromFileW(rec: *mut MSIRECORD, iField: UINT, szFilename: LPCWSTR) -> UINT {
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut ret: UINT = 0;

    if iField == 0 || iField > (*rec).count {
        return ERROR_INVALID_PARAMETER;
    }

    /* no filename means we should seek back to the start of the stream */
    if szFilename.is_null() {
        let mut ofs: LARGE_INTEGER = core::mem::zeroed();
        let mut cur: ULARGE_INTEGER = core::mem::zeroed();

        if (*(core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize)).type_ != (MSIFIELD_STREAM as u32) {
            return ERROR_INVALID_FIELD;
        }

        stm = (*(core::ptr::addr_of_mut!((*rec).fields) as *mut MSIFIELD).offset(iField as isize)).u.stream;
        if stm.is_null() {
            return ERROR_INVALID_FIELD;
        }

        ofs.QuadPart = 0;
        hr = IStream_Seek(stm, ofs, STREAM_SEEK_SET, core::ptr::addr_of_mut!(cur));
        if hr < 0 {
            return ERROR_FUNCTION_FAILED;
        }
    } else {
        /* read the file into a stream and save the stream in the record */
        ret = RECORD_StreamFromFile(szFilename, core::ptr::addr_of_mut!(stm));
        if ret != ERROR_SUCCESS {
            return ret;
        }

        /* if all's good, store it in the record */
        MSI_RecordSetStream(rec, iField, stm);
    }

    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordSetStreamA(hRecord: MSIHANDLE, iField: UINT, szFilename: *const core::ffi::c_char) -> UINT {
    let mut wstr: *mut WCHAR = core::ptr::null_mut();
    let mut ret: UINT = 0;
    if !szFilename.is_null() {
        wstr = strdupAtoW(szFilename as LPCSTR) as *mut WCHAR;
        if wstr.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }
    ret = MsiRecordSetStreamW(hRecord, iField, wstr as *const WCHAR);
    free(wstr as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordSetStreamW(handle: MSIHANDLE, iField: UINT, szFilename: *const WCHAR) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%lu, %u, %s\n", handle, iField, debugstr_w(szFilename));
    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }
    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordSetStreamFromFileW(rec, iField, szFilename as LPCWSTR);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordReadStream(mut rec: *mut MSIRECORD, mut iField: UINT, mut buf: *mut ::core::ffi::c_char, mut sz: LPDWORD) -> UINT {
    let mut count: ULONG = 0;
    let mut r: HRESULT = 0;
    let mut stm: *mut IStream = ::core::ptr::null_mut::<IStream>();
    WINE_TRACE!("%p %d %p %p\n", rec, iField, buf, sz);
    if sz.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if iField > (*rec).count {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_
        == MSIFIELD_NULL as UINT
    {
        *sz = 0 as DWORD;
        return ERROR_INVALID_DATA as UINT;
    }
    if (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_
        != MSIFIELD_STREAM as UINT
    {
        return ERROR_INVALID_DATATYPE as UINT;
    }
    stm = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize))
        .u
        .stream;
    if stm.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if buf.is_null() {
        let mut ofs: LARGE_INTEGER = _LARGE_INTEGER {
            __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        };
        let mut end: ULARGE_INTEGER = _ULARGE_INTEGER {
            __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        };
        let mut cur: ULARGE_INTEGER = _ULARGE_INTEGER {
            __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        };
        cur.QuadPart = 0 as ULONGLONG;
        ofs.QuadPart = cur.QuadPart as LONGLONG;
        end.QuadPart = 0 as ULONGLONG;
        IStream_Seek(
            stm,
            ofs,
            STREAM_SEEK_SET as DWORD,
            &raw mut cur,
        );
        IStream_Seek(
            stm,
            ofs,
            STREAM_SEEK_END as DWORD,
            &raw mut end,
        );
        ofs.QuadPart = cur.QuadPart as LONGLONG;
        IStream_Seek(
            stm,
            ofs,
            STREAM_SEEK_SET as DWORD,
            &raw mut cur,
        );
        *sz = end.QuadPart.wrapping_sub(cur.QuadPart) as DWORD;
        return ERROR_SUCCESS as UINT;
    }
    count = 0 as ULONG;
    r = IStream_Read(stm, buf as *mut ::core::ffi::c_void, *sz, &raw mut count);
    if r < 0 as HRESULT {
        *sz = 0 as DWORD;
        return ERROR_FUNCTION_FAILED as UINT;
    }
    *sz = count as DWORD;
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiRecordReadStream(
    handle: MSIHANDLE,
    iField: UINT,
    buf: *mut ::core::ffi::c_char,
    sz: *mut DWORD,
) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: UINT;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE;
    }
    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_RecordReadStream(rec, iField, buf, sz as LPDWORD);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordSetIStream(rec: *mut MSIRECORD, iField: UINT, stm: *mut IStream) -> UINT {
    if iField > (*rec).count {
        return ERROR_INVALID_FIELD as UINT;
    }
    MSI_FreeField((&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize) as *mut MSIFIELD);
    (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_ = MSIFIELD_STREAM as UINT;
    (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).u.stream = stm;
    IStream_AddRef(stm);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordGetIStream(mut rec: *mut MSIRECORD, mut iField: UINT, mut pstm: *mut *mut IStream) -> UINT {
    WINE_TRACE!("%p %d %p\n", rec, iField, pstm);
    if iField > (*rec).count {
        return ERROR_INVALID_FIELD as UINT;
    }
    if (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize)).type_
        != MSIFIELD_STREAM as UINT
    {
        return ERROR_INVALID_FIELD as UINT;
    }
    *pstm = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(iField as isize))
        .u
        .stream;
    IStream_AddRef(*pstm);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn dump_stream_to_file(stm: *mut IStream, name: *const WCHAR) -> UINT {
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut out: *mut IStream = core::ptr::null_mut();
    let mut stgm: DWORD = 0;
    let mut r: HRESULT = 0;

    stgm = (STGM_READWRITE | STGM_SHARE_EXCLUSIVE | STGM_FAILIFTHERE) as DWORD;
    r = SHCreateStreamOnFileW(name as LPCWSTR, stgm, core::ptr::addr_of_mut!(out));
    if r < 0 as HRESULT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    pos.QuadPart = 0 as LONGLONG;
    r = IStream_Seek(
        stm,
        pos,
        STREAM_SEEK_END as DWORD,
        core::ptr::addr_of_mut!(size),
    );
    'end: {
        if r < 0 as HRESULT {
            break 'end;
        }

        pos.QuadPart = 0 as LONGLONG;
        r = IStream_Seek(
            stm,
            pos,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if r < 0 as HRESULT {
            break 'end;
        }

        r = IStream_CopyTo(
            stm,
            out,
            size,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
    }

    IStream_Release(out);
    if r < 0 as HRESULT {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordStreamToFile(rec: *mut MSIRECORD, iField: UINT, name: LPCWSTR) -> UINT {
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut r: UINT;

    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));

    r = MSI_RecordGetIStream(rec, iField, core::ptr::addr_of_mut!(stm));
    if r == ERROR_SUCCESS as UINT {
        r = dump_stream_to_file(stm, name);
        IStream_Release(stm);
    }

    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));

    return r;
}

#[no_mangle]
pub unsafe extern "C" fn MSI_CloneRecord(rec: *mut MSIRECORD) -> *mut MSIRECORD {
    let mut clone: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut count: UINT = 0;
    count = MSI_RecordGetFieldCount(rec);
    clone = MSI_CreateRecord(count);
    if clone.is_null() {
        return core::ptr::null_mut::<MSIRECORD>();
    }
    i = 0;
    while i <= count {
        if (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).type_
            == (MSIFIELD_STREAM as u32)
        {
            if IStream_Clone(
                (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                    .u
                    .stream,
                &raw mut (*(&raw mut (*clone).fields as *mut MSIFIELD).offset(i as isize))
                    .u
                    .stream,
            ) < 0
            {
                msiobj_release(&raw mut (*clone).hdr);
                return core::ptr::null_mut::<MSIRECORD>();
            }
            (*(&raw mut (*clone).fields as *mut MSIFIELD).offset(i as isize)).type_ =
                (MSIFIELD_STREAM as u32);
        } else {
            r = MSI_RecordCopyField(rec, i, clone, i);
            if r != ERROR_SUCCESS {
                msiobj_release(&raw mut (*clone).hdr);
                return core::ptr::null_mut::<MSIRECORD>();
            }
        }
        i = i.wrapping_add(1);
    }
    return clone;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordsAreFieldsEqual(a: *mut MSIRECORD, b: *mut MSIRECORD, field: UINT) -> BOOL {
    if (*(&raw mut (*a).fields as *mut MSIFIELD).offset(field as isize)).type_
        != (*(&raw mut (*b).fields as *mut MSIFIELD).offset(field as isize)).type_
    {
        return (FALSE) as BOOL;
    }

    match ((*(&raw mut (*a).fields as *mut MSIFIELD).offset(field as isize)).type_) as i32 {
        MSIFIELD_NULL => {}

        MSIFIELD_INT => {
            if (*(&raw mut (*a).fields as *mut MSIFIELD).offset(field as isize)).u.iVal
                != (*(&raw mut (*b).fields as *mut MSIFIELD).offset(field as isize)).u.iVal
            {
                return (FALSE) as BOOL;
            }
        }

        MSIFIELD_WSTR => {
            if (*(&raw mut (*a).fields as *mut MSIFIELD).offset(field as isize)).len
                != (*(&raw mut (*b).fields as *mut MSIFIELD).offset(field as isize)).len
            {
                return (FALSE) as BOOL;
            }
            if memcmp(
                (*(&raw mut (*a).fields as *mut MSIFIELD).offset(field as isize)).u.szwVal
                    as *const ::core::ffi::c_void,
                (*(&raw mut (*b).fields as *mut MSIFIELD).offset(field as isize)).u.szwVal
                    as *const ::core::ffi::c_void,
                ((*(&raw mut (*a).fields as *mut MSIFIELD).offset(field as isize)).len as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>()),
            ) != 0
            {
                return (FALSE) as BOOL;
            }
        }

        MSIFIELD_STREAM | _ => return (FALSE as i32),
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_RecordsAreEqual(a: *mut MSIRECORD, b: *mut MSIRECORD) -> BOOL {
    let mut i: UINT;

    if (*a).count != (*b).count {
        return (FALSE) as BOOL;
    }

    i = 0;
    while i <= (*a).count {
        if MSI_RecordsAreFieldsEqual(a, b, i) == 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn msi_dup_record_field(rec: *mut MSIRECORD, field: INT) -> *mut WCHAR {
    let mut sz: DWORD = 0;
    let mut str: *mut WCHAR;
    let mut r: UINT;

    if MSI_RecordIsNull(rec, field as UINT) != 0 {
        return core::ptr::null_mut();
    }

    r = MSI_RecordGetStringW(rec, field as UINT, core::ptr::null_mut(), core::ptr::addr_of_mut!(sz));
    if r != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    sz = sz.wrapping_add(1);
    str = malloc((sz as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if str.is_null() {
        return core::ptr::null_mut();
    }
    *str.offset(0 as isize) = 0;
    r = MSI_RecordGetStringW(rec, field as UINT, str, core::ptr::addr_of_mut!(sz));
    if r != ERROR_SUCCESS {
        ERR!("failed to get string!\n");
        free(str as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn dump_record(mut rec: *mut MSIRECORD) {
    let mut i: ::core::ffi::c_int = 0;
    if rec.is_null() {
        TRACE!("(null)\n");
        return;
    }
    TRACE!("[");
    i = 0;
    while i as UINT <= (*rec).count {
        match ((*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).type_) as i32 {
            MSIFIELD_NULL => {
                TRACE!("(null)");
            }
            MSIFIELD_INT => {
                TRACE!(
                    "%d",
                    (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).u.iVal
                );
            }
            MSIFIELD_WSTR => {
                TRACE!(
                    "%s",
                    debugstr_w(
                        (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                            .u
                            .szwVal as *const WCHAR,
                    )
                );
            }
            MSIFIELD_STREAM => {
                TRACE!(
                    "%p",
                    (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                        .u
                        .stream
                );
            }
            _ => {}
        }
        if (i as UINT) < (*rec).count {
            TRACE!(", ");
        }
        i += 1;
    }
    TRACE!("]\n");
}
#[no_mangle]
pub unsafe extern "C" fn copy_remote_record(in_0: *const wire_record, out: MSIHANDLE) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;
    let mut r: UINT = ERROR_SUCCESS as UINT;

    rec = msihandle2msiinfo(out, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    (*rec).cookie = (*in_0).cookie;
    i = 0 as core::ffi::c_uint;
    while i <= (*in_0).count {
        match ((*core::ptr::addr_of!((*in_0).fields[0]).add(i as usize)).type_) as i32 {
            MSIFIELD_NULL => {
                MSI_FreeField(core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*rec).fields[0]).add(i as usize))));
                (*core::ptr::addr_of_mut!((*rec).fields[0]).add(i as usize)).type_ = MSIFIELD_NULL as UINT;
            }
            MSIFIELD_INT => {
                r = MSI_RecordSetInteger(rec, i as UINT, (*core::ptr::addr_of!((*in_0).fields[0]).add(i as usize)).u.iVal);
            }
            MSIFIELD_WSTR => {
                r = MSI_RecordSetStringW(
                    rec,
                    i as UINT,
                    (*core::ptr::addr_of!((*in_0).fields[0]).add(i as usize)).u.szwVal as LPCWSTR,
                );
            }
            MSIFIELD_STREAM => {
                r = MSI_RecordSetIStream(rec, i as UINT, (*core::ptr::addr_of!((*in_0).fields[0]).add(i as usize)).u.stream);
            }
            _ => {
                ERR!("invalid field type %d\n", (*core::ptr::addr_of!((*in_0).fields[0]).add(i as usize)).type_);
            }
        }

        if r != 0 {
            msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
            return r;
        }
        i = i.wrapping_add(1);
    }

    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn unmarshal_record(in_: *const wire_record, out: *mut MSIHANDLE) -> UINT {
    if in_.is_null() {
        *out = 0 as MSIHANDLE;
        return ERROR_SUCCESS as UINT;
    }

    *out = MsiCreateRecord((*in_).count as UINT);
    if *out == 0 {
        return ERROR_OUTOFMEMORY as UINT;
    }

    return copy_remote_record(in_, *out);
}
#[no_mangle]
pub unsafe extern "C" fn marshal_record(handle: MSIHANDLE) -> *mut wire_record {
    let mut ret: *mut wire_record;
    let mut i: ::core::ffi::c_uint;
    let mut rec: *mut MSIRECORD;

    rec = msihandle2msiinfo(handle, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return core::ptr::null_mut();
    }

    let _field_index = 0;
    ret = midl_user_allocate(
        (core::mem::size_of::<wire_record>() as SIZE_T).wrapping_add(
            ((*rec).count as SIZE_T).wrapping_mul(core::mem::size_of::<wire_field>() as SIZE_T),
        ),
    ) as *mut wire_record;
    if ret.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        return core::ptr::null_mut();
    }
    (*ret).count = (*rec).count as ::core::ffi::c_uint;
    (*ret).cookie = (*rec).cookie;

    i = 0 as ::core::ffi::c_uint;
    while i <= (*rec).count {
        let fty = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).type_;
        if fty == (MSIFIELD_NULL as u32) {
            // break
        } else if fty == (MSIFIELD_INT as u32) {
            (*(&raw mut (*ret).fields as *mut wire_field).offset(i as isize))
                .u
                .iVal = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                .u
                .iVal as ::core::ffi::c_int;
        } else if fty == (MSIFIELD_WSTR as u32) {
            let ref mut fresh20 = (*(&raw mut (*ret).fields as *mut wire_field)
                .offset(i as isize))
            .u
            .szwVal;
            *fresh20 = wcsdup(
                (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                    .u
                    .szwVal as *const wchar_t,
            ) as LPWSTR;
        } else if fty == (MSIFIELD_STREAM as u32) {
            IStream_AddRef(
                (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                    .u
                    .stream,
            );
            let ref mut fresh21 = (*(&raw mut (*ret).fields as *mut wire_field)
                .offset(i as isize))
            .u
            .stream;
            *fresh21 = (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize))
                .u
                .stream;
        } else {
            ERR!(
                "invalid field type %d\n",
                (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).type_
            );
        }
        (*(&raw mut (*ret).fields as *mut wire_field).offset(i as isize)).type_ =
            (*(&raw mut (*rec).fields as *mut MSIFIELD).offset(i as isize)).type_
                as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }

    msiobj_release(&raw mut (*rec).hdr);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn free_remote_record(rec: *mut wire_record) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i as ::core::ffi::c_uint <= (*rec).count {
        if (*(core::ptr::addr_of_mut!((*rec).fields) as *mut wire_field).offset(i as isize)).type_
            == MSIFIELD_WSTR as ::core::ffi::c_uint
        {
            midl_user_free(
                (*(core::ptr::addr_of_mut!((*rec).fields) as *mut wire_field).offset(i as isize))
                    .u
                    .szwVal as *mut ::core::ffi::c_void,
            );
        } else if (*(core::ptr::addr_of_mut!((*rec).fields) as *mut wire_field).offset(i as isize)).type_
            == MSIFIELD_STREAM as ::core::ffi::c_uint
        {
            IStream_Release(
                (*(core::ptr::addr_of_mut!((*rec).fields) as *mut wire_field).offset(i as isize))
                    .u
                    .stream,
            );
        }
        i += 1;
    }
    midl_user_free(rec as *mut ::core::ffi::c_void);
}
