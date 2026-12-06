use crate::msi::dialog::font;
use crate::msi::files::msi_create_file;
use crate::msi::action::msi_get_component_action;
use crate::msi::action::msi_get_loaded_component;
use crate::msi::action::msi_get_loaded_file;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_28292B77A7B1: [u16; 21] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0046, 0x006F, 0x006E, 0x0074, 0x0060,
    0x0000,
];
pub static RUSTCONV_WSTR_3DF34EC512A0: [u16; 10] = [0x0025u16, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0030, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_4D30AD06B3F9: [u16; 16] = [
    0x0055u16, 0x006E, 0x0072, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072,
    0x0046, 0x006F, 0x006E, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_4F1D28ADF665: [u16; 14] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0046, 0x006F,
    0x006E, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_614592BB8969: [u16; 51] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0046, 0x006F, 0x006E, 0x0074, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_DC9CDB743A5F: [u16; 48] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0046, 0x006F, 0x006E, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_ED33FC35514E: [u16; 12] = [
    0x0020u16, 0x0028, 0x0054, 0x0072, 0x0075, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065,
    0x0029, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct offset_table {
    pub uMajorVersion: USHORT,
    pub uMinorVersion: USHORT,
    pub uNumOfTables: USHORT,
    pub uSearchRange: USHORT,
    pub uEntrySelector: USHORT,
    pub uRangeShift: USHORT,
}
pub type Poffset_table = *mut offset_table;

#[repr(C)]
pub struct table_directory {
    pub szTag: [c_char; 4],
    pub uCheckSum: ULONG,
    pub uOffset: ULONG,
    pub uLength: ULONG,
}
pub type Ptable_directory = *mut table_directory;

#[repr(C)]
pub struct name_table_header {
    pub uFSelector: USHORT,
    pub uNRCount: USHORT,
    pub uStorageOffset: USHORT,
}
pub type Pname_table_header = *mut name_table_header;

pub const NAME_ID_FULL_FONT_NAME: u32 = 4;

pub const NAME_ID_VERSION: u32 = 5;

#[repr(C)]
pub struct name_record {
    pub uPlatformID: USHORT,
    pub uEncodingID: USHORT,
    pub uLanguageID: USHORT,
    pub uNameID: USHORT,
    pub uStringLength: USHORT,
    pub uStringOffset: USHORT,
}
pub type Pname_record = *mut name_record;

// SWAPWORD(x) and SWAPLONG(x) are function-like macros; they are inlined by the functions that use them.

unsafe extern "C" fn load_ttf_name_id(
    package: *mut MSIPACKAGE,
    filename: *const WCHAR,
    id: DWORD,
) -> *mut WCHAR {
    let mut tblDir: table_directory = core::mem::zeroed();
    let mut bFound: BOOL = (FALSE) as BOOL;
    let mut ttOffsetTable: offset_table = core::mem::zeroed();
    let mut ttNTHeader: name_table_header = core::mem::zeroed();
    let mut ttRecord: name_record = core::mem::zeroed();
    let mut dwRead: DWORD = 0;
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut ret: LPWSTR = core::ptr::null_mut();
    let mut i: core::ffi::c_int = 0;

    if !package.is_null() {
        handle = msi_create_file(
            package,
            filename,
            GENERIC_READ,
            0,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
        );
    } else {
        handle = CreateFileW(
            filename as LPCWSTR,
            GENERIC_READ,
            0,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            core::ptr::null_mut(),
        );
    }
    if handle == INVALID_HANDLE_VALUE {
        ERR!(
            "Unable to open font file %s\n",
            debugstr_w(filename)
        );
        return core::ptr::null_mut();
    }

    'end: {
        if ReadFile(
            handle,
            core::ptr::addr_of_mut!(ttOffsetTable) as PVOID,
            core::mem::size_of::<offset_table>() as DWORD,
            core::ptr::addr_of_mut!(dwRead),
            core::ptr::null_mut(),
        ) == 0
        {
            break 'end;
        }

        ttOffsetTable.uNumOfTables = SWAPWORD!(ttOffsetTable.uNumOfTables);
        ttOffsetTable.uMajorVersion = SWAPWORD!(ttOffsetTable.uMajorVersion);
        ttOffsetTable.uMinorVersion = SWAPWORD!(ttOffsetTable.uMinorVersion);

        if (ttOffsetTable.uMajorVersion as core::ffi::c_int != 1
            || ttOffsetTable.uMinorVersion as core::ffi::c_int != 0)
            && (ttOffsetTable.uMajorVersion as core::ffi::c_int != 0x4f54
                || ttOffsetTable.uMinorVersion as core::ffi::c_int != 0x544f)
        {
            break 'end;
        }

        i = 0 as core::ffi::c_int;
        while i < ttOffsetTable.uNumOfTables as core::ffi::c_int {
            if ReadFile(
                handle,
                core::ptr::addr_of_mut!(tblDir) as PVOID,
                core::mem::size_of::<table_directory>() as DWORD,
                core::ptr::addr_of_mut!(dwRead),
                core::ptr::null_mut(),
            ) == 0
            {
                break;
            }
            if memcmp(
                core::ptr::addr_of_mut!(tblDir.szTag) as *const core::ffi::c_void,
                b"name\0".as_ptr() as *const core::ffi::c_void,
                4 as size_t,
            ) == 0
            {
                bFound = TRUE as BOOL;
                tblDir.uLength = (SWAPLONG!(tblDir.uLength)) as u32;
                tblDir.uOffset = (SWAPLONG!(tblDir.uOffset)) as u32;
                break;
            }
            i += 1;
        }

        if bFound == 0 {
            break 'end;
        }

        SetFilePointer(
            handle,
            tblDir.uOffset as LONG,
            core::ptr::null_mut(),
            FILE_BEGIN as DWORD,
        );
        if ReadFile(
            handle,
            core::ptr::addr_of_mut!(ttNTHeader) as PVOID,
            core::mem::size_of::<name_table_header>() as DWORD,
            core::ptr::addr_of_mut!(dwRead),
            core::ptr::null_mut(),
        ) == 0
        {
            break 'end;
        }

        ttNTHeader.uNRCount = SWAPWORD!(ttNTHeader.uNRCount);
        ttNTHeader.uStorageOffset = SWAPWORD!(ttNTHeader.uStorageOffset);
        i = 0 as core::ffi::c_int;
        while i < ttNTHeader.uNRCount as core::ffi::c_int {
            if ReadFile(
                handle,
                core::ptr::addr_of_mut!(ttRecord) as PVOID,
                core::mem::size_of::<name_record>() as DWORD,
                core::ptr::addr_of_mut!(dwRead),
                core::ptr::null_mut(),
            ) == 0
            {
                break;
            }

            ttRecord.uNameID = SWAPWORD!(ttRecord.uNameID);
            ttRecord.uPlatformID = SWAPWORD!(ttRecord.uPlatformID);
            ttRecord.uEncodingID = SWAPWORD!(ttRecord.uEncodingID);
            if ttRecord.uNameID as DWORD == id
                && ttRecord.uPlatformID as core::ffi::c_int == 3
                && (ttRecord.uEncodingID as core::ffi::c_int == 0
                    || ttRecord.uEncodingID as core::ffi::c_int == 1)
            {
                let mut buf: *mut WCHAR = core::ptr::null_mut();
                let mut i: core::ffi::c_uint = 0;

                ttRecord.uStringLength = SWAPWORD!(ttRecord.uStringLength);
                ttRecord.uStringOffset = SWAPWORD!(ttRecord.uStringOffset);
                SetFilePointer(
                    handle,
                    tblDir
                        .uOffset
                        .wrapping_add(ttRecord.uStringOffset as ULONG)
                        .wrapping_add(ttNTHeader.uStorageOffset as ULONG) as LONG,
                    core::ptr::null_mut(),
                    FILE_BEGIN as DWORD,
                );
                buf = calloc(
                    (ttRecord.uStringLength as size_t) as _,
                    (core::mem::size_of::<WCHAR>() as size_t) as _,
                ) as *mut WCHAR;
                if buf.is_null() {
                    break 'end;
                }
                dwRead = 0 as DWORD;
                ReadFile(
                    handle,
                    buf as PVOID,
                    ttRecord.uStringLength as DWORD,
                    core::ptr::addr_of_mut!(dwRead),
                    core::ptr::null_mut(),
                );
                if (dwRead as usize) % core::mem::size_of::<WCHAR>() != 0 {
                    free(buf as *mut core::ffi::c_void);
                    break 'end;
                }
                i = 0 as core::ffi::c_uint;
                while (i as usize) < (dwRead as usize) / core::mem::size_of::<WCHAR>() {
                    *buf.offset(i as isize) = SWAPWORD!(*buf.offset(i as isize)) as WCHAR;
                    i += 1;
                }
                ret = wcsdup(buf) as LPWSTR;
                free(buf as *mut core::ffi::c_void);
                break;
            }
            i += 1;
        }
    }

    // end:
    CloseHandle(handle);
    return ret as *mut WCHAR;
}

unsafe extern "C" fn font_name_from_file(package: *mut MSIPACKAGE, filename: *const WCHAR) -> *mut WCHAR {
    let mut name: *mut WCHAR;
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    name = load_ttf_name_id(package, filename, NAME_ID_FULL_FONT_NAME as DWORD);
    if !name.is_null() {
        if *name.offset(0 as isize) == 0 {
            WARN!("empty font name\n");
            free(name as *mut ::core::ffi::c_void);
            return core::ptr::null_mut();
        }
        ret = malloc(
            (wcslen(name) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>())
                .wrapping_add(core::mem::size_of_val(&[
    0x0020u16, 0x0028, 0x0054, 0x0072, 0x0075, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065,
    0x0029, 0x0000,
])),
        ) as *mut WCHAR;
        lstrcpyW(ret as LPWSTR, name as LPCWSTR);
        lstrcatW(ret as LPWSTR, RUSTCONV_WSTR_ED33FC35514E.as_ptr());
        free(name as *mut ::core::ffi::c_void);
    }
    ret
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_font_file_version(mut package: *mut MSIPACKAGE, mut filename: *const WCHAR) -> *mut WCHAR {
    let mut version: *mut WCHAR;
    let mut p: *mut WCHAR;
    let mut q: *mut WCHAR;
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    version = load_ttf_name_id(package, filename, NAME_ID_VERSION as DWORD) as *mut WCHAR;
    if !version.is_null() {
        let mut len: ::core::ffi::c_int;
        let mut major: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut minor: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        p = wcschr(version, (';' as WCHAR as ::core::ffi::c_int) as wchar_t) as *mut WCHAR;
        if !p.is_null() {
            *p = 0 as WCHAR;
        }
        p = version;
        while *p != 0 && iswdigit(*p as wint_t) == 0 {
            p = p.offset(1);
        }
        q = wcschr(p, ('.' as WCHAR as ::core::ffi::c_int) as wchar_t) as *mut WCHAR;
        if !q.is_null() {
            major = wcstol(p, core::ptr::null_mut(), 10 as ::core::ffi::c_int) as ::core::ffi::c_int;
            q = q.offset(1);
            p = q;
            while *q != 0 && iswdigit(*q as wint_t) != 0 {
                q = q.offset(1);
            }
            if *q == 0 || *q == ' ' as WCHAR {
                minor = wcstol(p, core::ptr::null_mut(), 10 as ::core::ffi::c_int) as ::core::ffi::c_int;
            } else {
                major = 0 as ::core::ffi::c_int;
            }
        }
        len = lstrlenW(RUSTCONV_WSTR_3DF34EC512A0.as_ptr()) as ::core::ffi::c_int + 20 as ::core::ffi::c_int;
        ret = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        swprintf(ret, len as size_t, RUSTCONV_WSTR_3DF34EC512A0.as_ptr(), major, minor);
        free((version).cast());
    }
    return ret;
}

unsafe extern "C" fn ITERATE_RegisterFonts(row: *mut MSIRECORD, param: LPVOID) -> UINT {
    let mut package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut name: LPWSTR = core::ptr::null_mut();
    let mut filename: LPCWSTR = core::ptr::null();
    let mut file: *mut MSIFILE = core::ptr::null_mut();
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    let mut hkey1: HKEY = core::ptr::null_mut();
    let mut hkey2: HKEY = core::ptr::null_mut();
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut uipath: LPWSTR = core::ptr::null_mut();
    let mut p: LPWSTR = core::ptr::null_mut();

    filename = MSI_RecordGetString(row, 1) as LPCWSTR;
    file = msi_get_loaded_file(package, filename as *const WCHAR);
    if file.is_null() {
        WARN!("unable to find file %s\n", debugstr_w(filename as *const WCHAR));
        return ERROR_SUCCESS;
    }
    comp = msi_get_loaded_component(package, (*(*file).Component).Component as *const WCHAR);
    if comp.is_null() {
        WARN!("unable to find component %s\n", debugstr_w((*(*file).Component).Component as *const WCHAR));
        return ERROR_SUCCESS;
    }
    (*comp).Action = msi_get_component_action(package, comp);
    if (*comp).Action != INSTALLSTATE_LOCAL {
        return ERROR_SUCCESS;
    }

    RegCreateKeyW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_614592BB8969.as_ptr(), &raw mut hkey1);
    RegCreateKeyW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_DC9CDB743A5F.as_ptr(), &raw mut hkey2);

    if MSI_RecordIsNull(row, 2) != 0 {
        name = font_name_from_file(package, (*file).TargetPath as *const WCHAR) as LPWSTR;
    } else {
        name = msi_dup_record_field(row, 2) as LPWSTR;
    }

    if !name.is_null() {
        msi_reg_set_val_str(hkey1, name as LPCWSTR, (*file).TargetPath as LPCWSTR);
        msi_reg_set_val_str(hkey2, name as LPCWSTR, (*file).TargetPath as LPCWSTR);
    }

    free(name as *mut core::ffi::c_void);
    RegCloseKey(hkey1);
    RegCloseKey(hkey2);

    /* the UI chunk */
    uirow = MSI_CreateRecord(1);
    uipath = wcsdup((*file).TargetPath as *const WCHAR) as LPWSTR;
    p = wcsrchr(uipath as *const WCHAR, '\\' as u16) as LPWSTR;
    if !p.is_null() {
        p = p.add(1);
    } else {
        p = uipath;
    }
    MSI_RecordSetStringW(uirow, 1, p as LPCWSTR);
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(&raw mut (*uirow).hdr);
    free(uipath as *mut core::ffi::c_void);
    /* FIXME: call msi_ui_progress? */

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RegisterFonts(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT = 0;

    if (*package).script as i32 == SCRIPT_NONE {
        return msi_schedule_action(package, SCRIPT_INSTALL as UINT, RUSTCONV_WSTR_4F1D28ADF665.as_ptr());
    }

    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_28292B77A7B1.as_ptr(), core::ptr::addr_of_mut!(view));
    if rc != ERROR_SUCCESS as UINT {
        return ERROR_SUCCESS as UINT;
    }

    rc = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(ITERATE_RegisterFonts as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rc;
}

unsafe extern "C" fn ITERATE_UnregisterFonts(row: *mut MSIRECORD, param: LPVOID) -> UINT {
    let package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut name: LPWSTR = core::ptr::null_mut();
    let mut filename: LPCWSTR;
    let mut file: *mut MSIFILE;
    let mut comp: *mut MSICOMPONENT;
    let mut hkey1: HKEY = core::ptr::null_mut();
    let mut hkey2: HKEY = core::ptr::null_mut();
    let mut uirow: *mut MSIRECORD;
    let mut uipath: LPWSTR;
    let mut p: LPWSTR;

    filename = MSI_RecordGetString(row, 1) as LPCWSTR;
    file = msi_get_loaded_file(package, filename as *const WCHAR) as *mut MSIFILE;
    if file.is_null() {
        WARN!("unable to find file %s\n", debugstr_w(filename));
        return ERROR_SUCCESS;
    }
    comp = msi_get_loaded_component(package, (*(*file).Component).Component as *const WCHAR) as *mut MSICOMPONENT;
    if comp.is_null() {
        WARN!("unable to find component %s\n", debugstr_w((*(*file).Component).Component));
        return ERROR_SUCCESS;
    }
    (*comp).Action = msi_get_component_action(package, comp);
    if (*comp).Action != INSTALLSTATE_ABSENT {
        return ERROR_SUCCESS;
    }

    RegCreateKeyW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_614592BB8969.as_ptr(), core::ptr::addr_of_mut!(hkey1));
    RegCreateKeyW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_DC9CDB743A5F.as_ptr(), core::ptr::addr_of_mut!(hkey2));

    if MSI_RecordIsNull(row, 2) != 0 {
        name = font_name_from_file(package, (*file).TargetPath as *const WCHAR) as LPWSTR;
    } else {
        name = msi_dup_record_field(row, 2) as LPWSTR;
    }

    if !name.is_null() {
        RegDeleteValueW(hkey1, name as LPCWSTR);
        RegDeleteValueW(hkey2, name as LPCWSTR);
    }

    free(name as *mut core::ffi::c_void);
    RegCloseKey(hkey1);
    RegCloseKey(hkey2);

    /* the UI chunk */
    uirow = MSI_CreateRecord(1) as *mut MSIRECORD;
    uipath = wcsdup((*file).TargetPath as *const WCHAR) as LPWSTR;
    p = wcsrchr(uipath as *const WCHAR, '\\' as u16) as LPWSTR;
    if !p.is_null() {
        p = p.add(1);
    } else {
        p = uipath;
    }
    MSI_RecordSetStringW(uirow, 1, p as LPCWSTR);
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
    free(uipath as *mut core::ffi::c_void);
    /* FIXME: call msi_ui_progress? */

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_UnregisterFonts(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut r: UINT;

    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_4D30AD06B3F9.as_ptr());
    }

    r = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_28292B77A7B1.as_ptr(), core::ptr::addr_of_mut!(view));
    if r != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    r = MSI_IterateRecords(
        view,
        core::ptr::null_mut::<DWORD>(),
        Some(ITERATE_UnregisterFonts as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return r;
}
