use crate::msi::action::msi_compare_file_versions;
use crate::msi::action::msi_compare_font_versions;
use crate::msi::assembly::msi_create_assembly_enum;
use crate::msi::assembly::msi_get_assembly_path;
use crate::msi::action::msi_get_component_action;
use crate::msi::action::msi_get_loaded_component;
use crate::msi::action::msi_get_loaded_file;
use crate::msi::action::msi_get_loaded_folder;
use crate::msi::action::msi_is_global_assembly;
use crate::msi::action::msi_set_sourcedir_props;
use crate::msi::action::msi_ui_progress;
use crate::msi::assembly::msi_uninstall_assembly;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_2833F7F0D6B8: [u16; 4] = [0x006Du16, 0x0073, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_2A664B426247: [u16; 21] = [
    0x0052u16, 0x0065, 0x006D, 0x006F, 0x0076, 0x0065, 0x0044, 0x0075, 0x0070, 0x006C,
    0x0069, 0x0063, 0x0061, 0x0074, 0x0065, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_2F47E0E1E1DB: [u16; 12] = [
    0x0052u16, 0x0065, 0x006D, 0x006F, 0x0076, 0x0065, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_303DDCCB1738: [u16; 13] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_449555824CC0: [u16; 25] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x006F, 0x0076, 0x0065, 0x0046,
    0x0069, 0x006C, 0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_7F917AB6F8E5: [u16; 11] = [
    0x0050u16, 0x0061, 0x0074, 0x0063, 0x0068, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_A9D924020C7F: [u16; 10] = [0x004Du16, 0x006F, 0x0076, 0x0065, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_AB06815ADA2F: [u16; 15] = [
    0x0044u16, 0x0075, 0x0070, 0x006C, 0x0069, 0x0063, 0x0061, 0x0074, 0x0065, 0x0046,
    0x0069, 0x006C, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_EBE8BCDF4C31: [u16; 27] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0052, 0x0065, 0x006D, 0x006F, 0x0076,
    0x0065, 0x0046, 0x0069, 0x006C, 0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_F6FB2E66D843: [u16; 10] = [0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F9E99BBF939A: [u16; 30] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0044, 0x0075, 0x0070, 0x006C, 0x0069,
    0x0063, 0x0061, 0x0074, 0x0065, 0x0046, 0x0069, 0x006C, 0x0065, 0x0060, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: preprocessor flag with no value, nothing to emit.
// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug-channel registration macro, handled by the DPRINT/TRACE macros.
// is_dot_dir(x): function-like macro, inlined at use sites.

#[repr(C)]
pub struct file_list {
    pub entry: list,
    pub sourcename: LPWSTR,
    pub destname: LPWSTR,
    pub source: LPWSTR,
    pub dest: LPWSTR,
}

#[allow(non_upper_case_globals)]
pub const msidbComponentAttributesPermanent: u32 = 0x10;
#[no_mangle]
pub unsafe extern "C" fn msi_get_temp_file_name(mut package: *mut MSIPACKAGE, mut tmp_path: *const WCHAR, mut prefix: *const WCHAR, mut tmp_filename: *mut WCHAR) -> BOOL {
    let mut ret: BOOL = 0;
    msi_disable_fs_redirection(package);
    ret = GetTempFileNameW(
        tmp_path as LPCWSTR,
        prefix as LPCWSTR,
        0 as UINT,
        tmp_filename as LPWSTR,
    ) as BOOL;
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_file(package: *mut MSIPACKAGE, filename: *const WCHAR, access: DWORD, sharing: DWORD, creation: DWORD, flags: DWORD) -> HANDLE {
    let mut handle: HANDLE;
    msi_disable_fs_redirection(package);
    handle = CreateFileW(filename as LPCWSTR, access, sharing, core::ptr::null_mut(), creation, flags, core::ptr::null_mut());
    msi_revert_fs_redirection(package);
    return handle;
}

#[no_mangle]
pub unsafe extern "C" fn msi_copy_file(
    package: *mut MSIPACKAGE,
    src: *const WCHAR,
    dst: *const WCHAR,
    fail_if_exists: BOOL,
) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = CopyFileW(src as LPCWSTR, dst as LPCWSTR, fail_if_exists);
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_delete_file(package: *mut MSIPACKAGE, filename: *const WCHAR) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = DeleteFileW(filename as LPCWSTR);
    msi_revert_fs_redirection(package);
    return ret;
}

unsafe extern "C" fn create_directory(
    package: *mut MSIPACKAGE,
    path: *const WCHAR,
) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = CreateDirectoryW(path as LPCWSTR, core::ptr::null_mut());
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_remove_directory(
    package: *mut MSIPACKAGE,
    path: *const WCHAR,
) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = RemoveDirectoryW(path as LPCWSTR);
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_set_file_attributes(package: *mut MSIPACKAGE, filename: *const WCHAR, attrs: DWORD) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = SetFileAttributesW(filename as LPCWSTR, attrs);
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_file_attributes(package: *mut MSIPACKAGE, path: *const WCHAR) -> DWORD {
    let mut attrs: DWORD;
    msi_disable_fs_redirection(package);
    attrs = GetFileAttributesW(path as LPCWSTR);
    msi_revert_fs_redirection(package);
    return attrs;
}
#[no_mangle]
pub unsafe extern "C" fn msi_find_first_file(
    mut package: *mut MSIPACKAGE,
    mut filename: *const WCHAR,
    mut data: *mut WIN32_FIND_DATAW,
) -> HANDLE {
    let mut handle: HANDLE;
    msi_disable_fs_redirection(package);
    handle = FindFirstFileW(filename as LPCWSTR, data);
    msi_revert_fs_redirection(package);
    return handle;
}
#[no_mangle]
pub unsafe extern "C" fn msi_find_next_file(
    package: *mut MSIPACKAGE,
    handle: HANDLE,
    data: *mut WIN32_FIND_DATAW,
) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = FindNextFileW(handle, data);
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_move_file(package: *mut MSIPACKAGE, from: *const WCHAR, to: *const WCHAR, flags: DWORD) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = MoveFileExW(from as LPCWSTR, to as LPCWSTR, flags);
    msi_revert_fs_redirection(package);
    return ret;
}

unsafe extern "C" fn apply_filepatch(package: *mut MSIPACKAGE, patch: *const WCHAR, old: *const WCHAR, new: *const WCHAR) -> BOOL {
    let mut ret: BOOL;
    msi_disable_fs_redirection(package);
    ret = ApplyPatchToFileW(patch as LPCWSTR, old as LPCWSTR, new as LPCWSTR, 0);
    msi_revert_fs_redirection(package);
    return ret;
}
#[no_mangle]
/// The file's version resource in a malloc'd block the caller frees, or NULL (Wine
/// 1cdf256e: one call instead of a size call and a fill call, which raced a file
/// changing in between).
pub unsafe extern "C" fn msi_get_file_version_info(package: *mut MSIPACKAGE, mut path: *const WCHAR) -> *mut BYTE {
    let mut temppath: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut sysdir: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut buffer: *mut BYTE = core::ptr::null_mut();

    msi_disable_fs_redirection(package);
    // GetFileVersionInfo maps the file through the loader, which redirects system32 to
    // syswow64 under WoW64 whatever the FS redirection state: a 64-bit package's
    // system32 file is read through sysnative instead (Wine e389ceb7).
    if is_wow64 != 0 && is_platform_64bit((*package).platform) {
        let sysdir_len = GetSystemDirectoryW(sysdir.as_mut_ptr(), MAX_PATH) as usize;
        if sysdir_len != 0
            && sysdir_len < sysdir.len()
            && wcsnicmp(path, sysdir.as_ptr(), sysdir_len) == 0
            && *path.add(sysdir_len) == '\\' as WCHAR
        {
            // the Windows directory: sysdir up to its last backslash
            let windir_len = sysdir[..sysdir_len].iter().rposition(|&c| c == '\\' as WCHAR).unwrap_or(0);
            const SYSNATIVE: [WCHAR; 10] = [0x5C, 0x73, 0x79, 0x73, 0x6E, 0x61, 0x74, 0x69, 0x76, 0x65];
            let rest = path.add(sysdir_len);
            let rest_len = wcslen(rest) as usize;
            // Wine's swprintf truncated an over-long result: read the original path then
            if windir_len + SYSNATIVE.len() + rest_len < temppath.len() {
                temppath[..windir_len].copy_from_slice(&sysdir[..windir_len]);
                temppath[windir_len..windir_len + SYSNATIVE.len()].copy_from_slice(&SYSNATIVE);
                core::ptr::copy_nonoverlapping(
                    rest,
                    temppath.as_mut_ptr().add(windir_len + SYSNATIVE.len()),
                    rest_len + 1,
                );
                path = temppath.as_ptr();
            }
        }
    }
    'done: {
        let size = GetFileVersionInfoSizeW(path as LPCWSTR, core::ptr::null_mut());
        if size == 0 {
            break 'done;
        }
        buffer = malloc(size as usize) as *mut BYTE;
        if buffer.is_null() {
            break 'done;
        }
        if GetFileVersionInfoW(path as LPCWSTR, 0, size, buffer as LPVOID) == 0 {
            free(buffer as *mut core::ffi::c_void);
            buffer = core::ptr::null_mut();
        }
    }
    msi_revert_fs_redirection(package);
    buffer
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_disk_file_version(mut package: *mut MSIPACKAGE, mut filename: *const WCHAR) -> *mut VS_FIXEDFILEINFO {
    let mut ptr: *mut VS_FIXEDFILEINFO = ::core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    let mut ret: *mut VS_FIXEDFILEINFO = ::core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    let mut size: UINT = 0;
    let mut version: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    version = msi_get_file_version_info(package, filename) as *mut ::core::ffi::c_void;
    if version.is_null() {
        return ::core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    }

    if VerQueryValueW(version as LPCVOID, RUSTCONV_WSTR_B7FC02907B1F.as_ptr() as LPCWSTR, &raw mut ptr as *mut LPVOID, &raw mut size) == 0
    {
        free(version);
        return ::core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    }

    ret = malloc(size as size_t) as *mut VS_FIXEDFILEINFO;
    if ret.is_null() {
        free(version);
        return ::core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    }

    memcpy(ret as *mut ::core::ffi::c_void, ptr as *const ::core::ffi::c_void, size as size_t);
    free(version);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_disk_file_size(mut package: *mut MSIPACKAGE, mut filename: *const WCHAR) -> DWORD {
    let mut size: DWORD;
    let mut file: HANDLE;
    file = msi_create_file(package, filename, GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING, 0);
    if file == INVALID_HANDLE_VALUE {
        return INVALID_FILE_SIZE;
    }
    size = GetFileSize(file, core::ptr::null_mut());
    CloseHandle(file);
    return size;
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_full_path(
    mut package: *mut MSIPACKAGE,
    mut path: *const WCHAR,
) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut new_path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0;

    new_path = malloc(
        (wcslen(path as *const wchar_t) as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if new_path.is_null() {
        return (FALSE) as BOOL;
    }
    lstrcpyW(new_path as LPWSTR, path as LPCWSTR);

    loop {
        len = lstrlenW(new_path as LPCWSTR);
        if !(len != 0
            && *new_path.offset((len - 1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int
                == '\\' as i32)
        {
            break;
        }
        *new_path.offset((len - 1 as ::core::ffi::c_int) as isize) =
            0 as WCHAR;
    }

    while create_directory(package, new_path) == 0 {
        let mut slash: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        let mut last_error: DWORD = GetLastError();
        if last_error == ERROR_ALREADY_EXISTS as DWORD {
            break;
        }
        if last_error != ERROR_PATH_NOT_FOUND as DWORD {
            ret = FALSE as BOOL;
            break;
        } else {
            slash = wcsrchr(new_path, '\\' as i32 as wchar_t) as *mut WCHAR;
            if slash.is_null() {
                ret = FALSE as BOOL;
                break;
            } else {
                len = slash.offset_from(new_path) as ::core::ffi::c_longlong as ::core::ffi::c_int;
                *new_path.offset(len as isize) = 0 as WCHAR;
                if msi_create_full_path(package, new_path) == 0 {
                    ret = FALSE as BOOL;
                    break;
                } else {
                    *new_path.offset(len as isize) = '\\' as i32 as WCHAR;
                }
            }
        }
    }
    free(new_path as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn file_update_ui(
    mut package: *mut MSIPACKAGE,
    mut f: *mut MSIFILE,
    mut action: *const WCHAR,
) {
    let mut uirow: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    uirow = MSI_CreateRecord(9 as UINT);
    MSI_RecordSetStringW(uirow, 1 as UINT, (*f).FileName as LPCWSTR);
    MSI_RecordSetStringW(uirow, 9 as UINT, (*(*f).Component).Directory as LPCWSTR);
    MSI_RecordSetInteger(uirow, 6 as UINT, (*f).FileSize as ::core::ffi::c_int);
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
    msi_ui_progress(
        package,
        2 as ::core::ffi::c_int,
        (*f).FileSize as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn is_registered_patch_media(
    package: *mut MSIPACKAGE,
    disk_id: UINT,
) -> BOOL {
    let mut patch: *mut MSIPATCHINFO = ((*package).patches.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIPATCHINFO, entry) as isize),
    ) as *mut MSIPATCHINFO;
    while &raw mut (*patch).entry != &raw mut (*package).patches {
        if (*patch).disk_id == disk_id && (*patch).registered != 0 {
            return (TRUE) as BOOL;
        }
        patch = ((*patch).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIPATCHINFO, entry) as isize),
        ) as *mut MSIPATCHINFO;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_obsoleted_by_patch(
    package: *mut MSIPACKAGE,
    file: *mut MSIFILE,
) -> BOOL {
    if list_empty(core::ptr::addr_of_mut!((*package).patches)) == 0
        && (*file).disk_id < MSI_INITIAL_MEDIA_TRANSFORM_DISKID
    {
        if msi_get_property_int(
            (*package).db,
            RUSTCONV_WSTR_F6FB2E66D843.as_ptr(),
            0,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        return (TRUE) as BOOL;
    }
    if is_registered_patch_media(package, (*file).disk_id) != 0 {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn file_hash_matches(mut package: *mut MSIPACKAGE, mut file: *mut MSIFILE) -> BOOL {
    let mut r: UINT = 0;
    let mut hash: MSIFILEHASHINFO = core::mem::zeroed();
    hash.dwFileHashInfoSize = core::mem::size_of::<MSIFILEHASHINFO>() as ULONG;
    r = msi_get_filehash(package, (*file).TargetPath as *const WCHAR, core::ptr::addr_of_mut!(hash));
    if r != ERROR_SUCCESS as UINT {
        return (FALSE) as BOOL;
    }

    return (memcmp(
        core::ptr::addr_of!(hash) as *const core::ffi::c_void,
        core::ptr::addr_of!((*file).hash) as *const core::ffi::c_void,
        core::mem::size_of::<MSIFILEHASHINFO>() as usize,
    ) == 0) as BOOL;
}

unsafe extern "C" fn calculate_install_state(
    mut package: *mut MSIPACKAGE,
    mut file: *mut MSIFILE,
) -> msi_file_state {
    let mut comp: *mut MSICOMPONENT = (*file).Component;
    let mut file_version: *mut VS_FIXEDFILEINFO = core::ptr::null_mut::<VS_FIXEDFILEINFO>();
    let mut font_version: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut state: msi_file_state = msifs_invalid;
    let mut size: DWORD = 0;

    (*comp).Action = msi_get_component_action(package, comp);
    if (*comp).Enabled == 0 || (*comp).Action as ::core::ffi::c_int != INSTALLSTATE_LOCAL as ::core::ffi::c_int
    {
        return msifs_skipped;
    }
    if is_obsoleted_by_patch(package, file) != 0 {
        return msifs_skipped;
    }
    if msi_get_file_attributes(package, (*file).TargetPath as *const WCHAR) == INVALID_FILE_ATTRIBUTES {
        return msifs_missing;
    }
    if !(*file).Version.is_null() {
        file_version = msi_get_disk_file_version(package, (*file).TargetPath as *const WCHAR);
        if !file_version.is_null() {
            if msi_compare_file_versions(file_version, (*file).Version as *const WCHAR) < 0 {
                state = msifs_overwrite;
            } else {
                state = msifs_present;
            }
            free(file_version as *mut ::core::ffi::c_void);
            return state;
        } else {
            font_version = msi_get_font_file_version(package, (*file).TargetPath as *const WCHAR);
            if !font_version.is_null() {
                if msi_compare_font_versions(font_version, (*file).Version as *const WCHAR) < 0 {
                    state = msifs_overwrite;
                } else {
                    state = msifs_present;
                }
                free(font_version as *mut ::core::ffi::c_void);
                return state;
            }
        }
    }
    size = msi_get_disk_file_size(package, (*file).TargetPath as *const WCHAR);
    if size != (*file).FileSize as DWORD {
        return msifs_overwrite;
    }
    if (*file).hash.dwFileHashInfoSize != 0 {
        if file_hash_matches(package, file) != 0 {
            return msifs_hashmatch;
        } else {
            return msifs_overwrite;
        }
    }
    /* assume present */
    return msifs_present;
}

unsafe extern "C" fn schedule_install_files(package: *mut MSIPACKAGE) {
    let mut file: *mut MSIFILE;
    file = ((*package).files.next as *mut u8).sub(core::mem::offset_of!(MSIFILE, entry))
        as *mut MSIFILE;
    while &raw mut (*file).entry != &raw mut (*package).files {
        let comp: *mut MSICOMPONENT = (*file).Component;

        (*file).state = calculate_install_state(package, file);
        if (*file).state == msifs_overwrite
            && (((*comp).Attributes as u32) & msidbComponentAttributesNeverOverwrite) != 0
        {
            (*file).state = msifs_skipped;
        }

        file = ((*file).entry.next as *mut u8).sub(core::mem::offset_of!(MSIFILE, entry))
            as *mut MSIFILE;
    }
}

unsafe extern "C" fn copy_file_attributes(
    mut package: *mut MSIPACKAGE,
    mut file: *mut MSIFILE,
    mut source: *mut WCHAR,
) -> UINT {
    let mut ret: BOOL = 0;
    ret = msi_copy_file(
        package,
        source,
        (*file).TargetPath as *const WCHAR,
        (FALSE) as BOOL,
    );
    if ret == 0 {
        return GetLastError() as UINT;
    }
    msi_set_file_attributes(
        package,
        (*file).TargetPath as *const WCHAR,
        FILE_ATTRIBUTE_NORMAL as DWORD,
    );
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn copy_install_file(package: *mut MSIPACKAGE, file: *mut MSIFILE, source: LPWSTR) -> UINT {
    let mut gle: UINT;

    gle = copy_file_attributes(package, file, source) as UINT;
    if gle == ERROR_SUCCESS as UINT {
        return gle;
    }

    if gle == ERROR_ALREADY_EXISTS as UINT && (*file).state == msifs_overwrite {
        return ERROR_SUCCESS as UINT;
    } else if gle == ERROR_ACCESS_DENIED as UINT {
        msi_set_file_attributes(package, (*file).TargetPath as *const WCHAR, FILE_ATTRIBUTE_NORMAL as DWORD);

        gle = copy_file_attributes(package, file, source) as UINT;
    }
    if gle == ERROR_SHARING_VIOLATION as UINT || gle == ERROR_USER_MAPPED_FILE as UINT {
        let mut tmpfileW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut pathW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut len: DWORD = 0;

        pathW = wcsdup((*file).TargetPath as *const WCHAR) as *mut WCHAR;
        if pathW.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        p = wcsrchr(pathW as *const WCHAR, '\\' as u16) as *mut WCHAR;
        if !p.is_null() {
            *p = 0 as WCHAR;
        }
        len = (lstrlenW(pathW as LPCWSTR) + 16) as DWORD;
        tmpfileW = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if tmpfileW.is_null() {
            free(pathW as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY as UINT;
        }
        if GetTempFileNameW(
            pathW as LPCWSTR,
            RUSTCONV_WSTR_2833F7F0D6B8.as_ptr(),
            0 as UINT,
            tmpfileW as LPWSTR,
        ) == 0
        {
            *tmpfileW.offset(0 as isize) = 0 as WCHAR;
        }
        free(pathW as *mut core::ffi::c_void);

        if msi_copy_file(package, source as *const WCHAR, tmpfileW as *const WCHAR, FALSE as BOOL) != 0
            && msi_move_file(
                package,
                (*file).TargetPath as *const WCHAR,
                core::ptr::null::<WCHAR>(),
                MOVEFILE_DELAY_UNTIL_REBOOT as DWORD,
            ) != 0
            && msi_move_file(
                package,
                tmpfileW as *const WCHAR,
                (*file).TargetPath as *const WCHAR,
                MOVEFILE_DELAY_UNTIL_REBOOT as DWORD,
            ) != 0
        {
            (*package).set_need_reboot_at_end((1) as _);
            gle = ERROR_SUCCESS as UINT;
        } else {
            gle = GetLastError() as UINT;
            WARN!("failed to schedule rename operation: %d)\n", gle);
            DeleteFileW(tmpfileW as LPCWSTR);
        }
        free(tmpfileW as *mut core::ffi::c_void);
    }

    return gle;
}

unsafe extern "C" fn create_folder(mut package: *mut MSIPACKAGE, mut dir: *const WCHAR) -> UINT {
    let mut folder: *mut MSIFOLDER = ::core::ptr::null_mut::<MSIFOLDER>();
    let mut install_path: *const WCHAR = ::core::ptr::null::<WCHAR>();
    install_path = msi_get_target_folder(package, dir);
    if install_path.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    folder = msi_get_loaded_folder(package, dir);
    if (*folder).State as ::core::ffi::c_uint
        == FOLDER_STATE_UNINITIALIZED as ::core::ffi::c_uint
    {
        msi_create_full_path(package, install_path);
        (*folder).State = FOLDER_STATE_CREATED as _;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn find_file(
    package: *mut MSIPACKAGE,
    disk_id: UINT,
    filename: *const WCHAR,
) -> *mut MSIFILE {
    let mut file: *mut MSIFILE = core::ptr::null_mut();
    file = ((*package).files.next as *mut u8)
        .sub(core::mem::offset_of!(MSIFILE, entry)) as *mut MSIFILE;
    while core::ptr::addr_of_mut!((*file).entry) != core::ptr::addr_of_mut!((*package).files) {
        if (*file).disk_id == disk_id
            && (*file).state as u32 != msifs_installed as u32
            && wcsicmp(filename, (*file).File as *const WCHAR) == 0
        {
            return file;
        }
        file = ((*file).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIFILE, entry)) as *mut MSIFILE;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn installfiles_cb(
    mut package: *mut MSIPACKAGE,
    mut filename: LPCWSTR,
    mut action: DWORD,
    mut path: *mut LPWSTR,
    mut attrs: *mut DWORD,
    mut user: PVOID,
) -> BOOL {
    let mut file: *mut MSIFILE = *(user as *mut *mut MSIFILE);
    if action == MSICABEXTRACT_BEGINEXTRACT {
        file = find_file(package, (*file).disk_id, filename as *const WCHAR);
        if file.is_null() {
            TRACE!(
                "unknown file in cabinet (%s)\n",
                debugstr_w(filename as *const WCHAR)
            );
            return (FALSE) as BOOL;
        }
        if (*file).state as u32 != msifs_missing as u32
            && (*file).state as u32 != msifs_overwrite as u32
        {
            return (FALSE) as BOOL;
        }
        if msi_is_global_assembly((*file).Component) == 0 {
            create_folder(package, (*(*file).Component).Directory as *const WCHAR);
        }
        *path = wcsdup((*file).TargetPath as *const WCHAR) as LPWSTR;
        *attrs = (*file).Attributes as DWORD;
        *(user as *mut *mut MSIFILE) = file;
    } else if action == MSICABEXTRACT_FILEEXTRACTED {
        if msi_is_global_assembly((*file).Component) == 0 {
            (*file).state = msifs_installed;
        }
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn msi_resolve_file_source(
    mut package: *mut MSIPACKAGE,
    mut file: *mut MSIFILE,
) -> *mut WCHAR {
    let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("Working to resolve source of file %s\n", debugstr_w((*file).File as *const WCHAR));
    if (*file).IsCompressed != 0 {
        return core::ptr::null_mut::<WCHAR>();
    }
    p = msi_resolve_source_folder(
        package,
        (*(*file).Component).Directory as *const WCHAR,
        core::ptr::null_mut::<*mut MSIFOLDER>(),
    );
    path = msi_build_directory_name(2, p, (*file).ShortName);
    if !(*file).LongName.is_null()
        && msi_get_file_attributes(package, path) == INVALID_FILE_ATTRIBUTES
    {
        free(path as *mut core::ffi::c_void);
        path = msi_build_directory_name(2, p, (*file).LongName);
    }
    free(p as *mut core::ffi::c_void);
    WINE_TRACE!("file %s source resolves to %s\n", debugstr_w((*file).File as *const WCHAR), debugstr_w(path));
    return path;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_InstallFiles(mut package: *mut MSIPACKAGE) -> UINT {
    let mut mi: *mut MSIMEDIAINFO = core::ptr::null_mut::<MSIMEDIAINFO>();
    let mut rc: UINT = ERROR_SUCCESS as UINT;
    let mut file: *mut MSIFILE = core::ptr::null_mut::<MSIFILE>();

    msi_set_sourcedir_props(package, FALSE as BOOL);

    if (*package).script as ::core::ffi::c_int == SCRIPT_NONE as ::core::ffi::c_int {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as UINT,
            RUSTCONV_WSTR_303DDCCB1738.as_ptr(),
        );
    }

    schedule_install_files(package);
    mi = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<MSIMEDIAINFO>() as size_t) as _,
    ) as *mut MSIMEDIAINFO;

    file = ((*package).files.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIFILE, entry) as isize),
    ) as *mut MSIFILE;

    'files: while core::ptr::addr_of_mut!((*file).entry)
        != core::ptr::addr_of_mut!((*package).files)
    {
        'body: {
            let is_global_assembly: BOOL = msi_is_global_assembly((*file).Component);

            file_update_ui(package, file, RUSTCONV_WSTR_303DDCCB1738.as_ptr());

            rc = msi_load_media_info(package, (*file).Sequence as UINT, mi);
            if rc != ERROR_SUCCESS as UINT {
                ERR!(
                    "Unable to load media info for %s (%u)\n",
                    debugstr_w((*file).File as *const WCHAR),
                    rc
                );
                rc = ERROR_FUNCTION_FAILED as UINT;
                break 'files;
            }

            if (*file).state as ::core::ffi::c_uint
                != msifs_hashmatch as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*file).state as ::core::ffi::c_uint
                    != msifs_skipped as ::core::ffi::c_int as ::core::ffi::c_uint
                && ((*file).state as ::core::ffi::c_uint
                    != msifs_present as ::core::ffi::c_int as ::core::ffi::c_uint
                    || msi_get_property_int(
                        (*package).db,
                        RUSTCONV_WSTR_F6FB2E66D843.as_ptr(),
                        0 as ::core::ffi::c_int,
                    ) == 0)
                && {
                    rc = ready_media(package, (*file).IsCompressed, mi);
                    rc != 0
                }
            {
                ERR!(
                    "Failed to ready media for %s\n",
                    debugstr_w((*file).File as *const WCHAR)
                );
                break 'files;
            }

            if (*file).state as ::core::ffi::c_uint
                != msifs_missing as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*mi).is_continuous == 0
                && (*file).state as ::core::ffi::c_uint
                    != msifs_overwrite as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                break 'body;
            }

            if (*file).Sequence as UINT > (*mi).last_sequence
                || (*mi).is_continuous != 0
                || (*file).IsCompressed != 0 && (*mi).is_extracted == 0
            {
                let mut data: MSICABDATA = MSICABDATA {
                    package: core::ptr::null_mut::<MSIPACKAGE>(),
                    mi: core::ptr::null_mut::<MSIMEDIAINFO>(),
                    cb: None,
                    curfile: core::ptr::null_mut::<WCHAR>(),
                    user: core::ptr::null_mut::<::core::ffi::c_void>(),
                };
                let mut cursor: *mut MSIFILE = file;

                data.mi = mi;
                data.package = package;
                data.cb = Some(
                    installfiles_cb
                        as unsafe extern "C" fn(
                            *mut MSIPACKAGE,
                            LPCWSTR,
                            DWORD,
                            *mut LPWSTR,
                            *mut DWORD,
                            PVOID,
                        ) -> BOOL,
                ) as PMSICABEXTRACTCB;
                data.user = core::ptr::addr_of_mut!(cursor) as PVOID;

                if (*file).IsCompressed != 0
                    && msi_cabextract(
                        package,
                        mi,
                        core::ptr::addr_of_mut!(data) as LPVOID,
                    ) == 0
                {
                    ERR!(
                        "Failed to extract cabinet: %s\n",
                        debugstr_w((*mi).cabinet as *const WCHAR)
                    );
                    rc = ERROR_INSTALL_FAILURE as UINT;
                    break 'files;
                }
            }

            if (*file).IsCompressed == 0 {
                let source: *mut WCHAR = msi_resolve_file_source(package, file);

                TRACE!(
                    "copying %s to %s\n",
                    debugstr_w(source as *const WCHAR),
                    debugstr_w((*file).TargetPath as *const WCHAR)
                );

                if is_global_assembly == 0 {
                    create_folder(package, (*(*file).Component).Directory);
                }
                rc = copy_install_file(package, file, source as LPWSTR);
                if rc != ERROR_SUCCESS as UINT {
                    ERR!(
                        "Failed to copy %s to %s (%u)\n",
                        debugstr_w(source as *const WCHAR),
                        debugstr_w((*file).TargetPath as *const WCHAR),
                        rc
                    );
                    rc = ERROR_INSTALL_FAILURE as UINT;
                    free(source as *mut ::core::ffi::c_void);
                    break 'files;
                } else {
                    if is_global_assembly == 0 {
                        (*file).state = msifs_installed;
                    }
                    free(source as *mut ::core::ffi::c_void);
                }
            } else if is_global_assembly == 0
                && (*file).state as ::core::ffi::c_uint
                    != msifs_installed as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*file).Attributes as ::core::ffi::c_int
                    & msidbFileAttributesPatchAdded as ::core::ffi::c_int
                    == 0
            {
                ERR!(
                    "compressed file wasn't installed (%s)\n",
                    debugstr_w((*file).File as *const WCHAR)
                );
                rc = ERROR_INSTALL_FAILURE as UINT;
                break 'files;
            }
        }

        file = ((*file).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIFILE, entry) as isize),
        ) as *mut MSIFILE;
    }

    msi_free_media_info(mi);
    return rc;
}

unsafe extern "C" fn find_filepatch(
    package: *mut MSIPACKAGE,
    disk_id: UINT,
    key: *const WCHAR,
) -> *mut MSIFILEPATCH {
    let mut patch: *mut MSIFILEPATCH = core::ptr::null_mut();
    patch = ((*package).filepatches.next as *mut u8)
        .sub(core::mem::offset_of!(MSIFILEPATCH, entry)) as *mut MSIFILEPATCH;
    while core::ptr::addr_of_mut!((*patch).entry) != core::ptr::addr_of_mut!((*package).filepatches) {
        if (*patch).extracted == 0
            && (*patch).disk_id == disk_id
            && wcscmp(key, (*(*patch).File).File as *const WCHAR) == 0
        {
            return patch;
        }
        patch = ((*patch).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIFILEPATCH, entry)) as *mut MSIFILEPATCH;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn patchfiles_cb(
    package: *mut MSIPACKAGE,
    file: LPCWSTR,
    action: DWORD,
    path: *mut LPWSTR,
    attrs: *mut DWORD,
    user: PVOID,
) -> BOOL {
    let mut patch: *mut MSIFILEPATCH = *(user as *mut *mut MSIFILEPATCH);

    if action == MSICABEXTRACT_BEGINEXTRACT {
        let mut comp: *mut MSICOMPONENT = core::ptr::null_mut::<MSICOMPONENT>();

        if is_registered_patch_media(package, (*patch).disk_id) != 0 || {
            patch = find_filepatch(package, (*patch).disk_id, file as *const WCHAR);
            patch.is_null()
        } {
            return (FALSE) as BOOL;
        }

        comp = (*(*patch).File).Component;
        (*comp).Action = msi_get_component_action(package, comp);
        if (*comp).Enabled == 0 || (*comp).Action as DWORD != (INSTALLSTATE_LOCAL) as u32 {
            TRACE!(
                "file %s component %s not installed or disabled\n",
                debugstr_w((*(*patch).File).File as *const WCHAR),
                debugstr_w((*comp).Component as *const WCHAR)
            );
            return (FALSE) as BOOL;
        }

        (*patch).path = msi_create_temp_file((*package).db);
        *path = wcsdup((*patch).path) as LPWSTR;
        *attrs = (*(*patch).File).Attributes as DWORD;
        *(user as *mut *mut MSIFILEPATCH) = patch;
    } else if action == MSICABEXTRACT_FILEEXTRACTED {
        (*patch).extracted = (TRUE as i32);
    }

    (TRUE as i32)
}

unsafe extern "C" fn patch_file(package: *mut MSIPACKAGE, patch: *mut MSIFILEPATCH) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;
    let mut tmpfile: *mut WCHAR = msi_create_temp_file((*package).db);

    if tmpfile.is_null() {
        return ERROR_INSTALL_FAILURE as UINT;
    }
    if apply_filepatch(
        package,
        (*patch).path,
        (*(*patch).File).TargetPath as *const WCHAR,
        tmpfile,
    ) != 0
    {
        msi_delete_file(package, (*(*patch).File).TargetPath as *const WCHAR);
        msi_move_file(
            package,
            tmpfile,
            (*(*patch).File).TargetPath as *const WCHAR,
            0 as DWORD,
        );
    } else {
        WARN!(
            "failed to patch %s: %#lx\n",
            debugstr_w((*(*patch).File).TargetPath as *const WCHAR),
            GetLastError()
        );
        r = ERROR_INSTALL_FAILURE as UINT;
    }
    DeleteFileW((*patch).path as LPCWSTR);
    DeleteFileW(tmpfile as LPCWSTR);
    free(tmpfile as *mut core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_patch_assembly(
    package: *mut MSIPACKAGE,
    assembly: *mut MSIASSEMBLY,
    patch: *mut MSIFILEPATCH,
) -> UINT {
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut name: *mut IAssemblyName = core::ptr::null_mut();
    let mut iter: *mut IAssemblyEnum = core::ptr::null_mut();

    iter = msi_create_assembly_enum((*assembly).display_name as *const WCHAR);
    if iter.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    while IAssemblyEnum_GetNextAssembly(
        iter,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(name),
        0,
    ) == S_OK
    {
        let mut displayname: *mut WCHAR = core::ptr::null_mut();
        let mut path: *mut WCHAR = core::ptr::null_mut();
        let mut len: DWORD = 0 as DWORD;
        let mut hr: HRESULT;

        hr = IAssemblyName_GetDisplayName(
            name,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(len),
            0 as DWORD,
        );
        if hr != E_NOT_SUFFICIENT_BUFFER
            || {
                displayname = malloc(
                    (len as usize * core::mem::size_of::<WCHAR>()) as size_t,
                ) as *mut WCHAR;
                displayname.is_null()
            }
        {
            break;
        }

        hr = IAssemblyName_GetDisplayName(
            name,
            displayname,
            core::ptr::addr_of_mut!(len),
            0 as DWORD,
        );
        if hr < 0 {
            free(displayname as *mut core::ffi::c_void);
            break;
        }

        path = msi_get_assembly_path(displayname);
        if !path.is_null() {
            if msi_copy_file(
                package,
                path,
                (*(*patch).File).TargetPath as *const WCHAR,
                (FALSE) as BOOL,
            ) == 0
            {
                ERR!(
                    "failed to copy file %s -> %s (%lu)\n",
                    debugstr_w(path),
                    debugstr_w((*(*patch).File).TargetPath as *const WCHAR),
                    GetLastError()
                );
                free(path as *mut core::ffi::c_void);
                free(displayname as *mut core::ffi::c_void);
                IAssemblyName_Release(name);
                break;
            }
            r = patch_file(package, patch);
            free(path as *mut core::ffi::c_void);
        }

        free(displayname as *mut core::ffi::c_void);
        IAssemblyName_Release(name);
        if r == ERROR_SUCCESS as UINT {
            break;
        }
    }

    IAssemblyEnum_Release(iter);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_PatchFiles(mut package: *mut MSIPACKAGE) -> UINT {
    let mut patch: *mut MSIFILEPATCH = core::ptr::null_mut::<MSIFILEPATCH>();
    let mut mi: *mut MSIMEDIAINFO = core::ptr::null_mut::<MSIMEDIAINFO>();
    let mut rc: UINT = ERROR_SUCCESS;

    TRACE!("%p\n", package);
    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_7F917AB6F8E5.as_ptr());
    }

    mi = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<MSIMEDIAINFO>() as size_t) as _,
    ) as *mut MSIMEDIAINFO;

    TRACE!("extracting files\n");

    'done: {
        patch = ((*package).filepatches.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIFILEPATCH, entry) as isize),
        ) as *mut MSIFILEPATCH;

        while &raw mut (*patch).entry != &raw mut (*package).filepatches {
            let file: *mut MSIFILE = (*patch).File;
            let comp: *mut MSICOMPONENT = (*file).Component;

            rc = msi_load_media_info(package, (*patch).Sequence as UINT, mi);
            if rc != ERROR_SUCCESS {
                ERR!(
                    "Unable to load media info for %s (%u)\n",
                    debugstr_w((*file).File as *const WCHAR),
                    rc
                );
                rc = ERROR_FUNCTION_FAILED;
                break 'done;
            }

            (*comp).Action = msi_get_component_action(package, comp);
            if !((*comp).Enabled == 0 || (*comp).Action != INSTALLSTATE_LOCAL) {
                if (*patch).extracted == 0 {
                    let mut data: MSICABDATA = MSICABDATA {
                        package: core::ptr::null_mut::<MSIPACKAGE>(),
                        mi: core::ptr::null_mut::<MSIMEDIAINFO>(),
                        cb: None,
                        curfile: core::ptr::null_mut::<WCHAR>(),
                        user: core::ptr::null_mut::<core::ffi::c_void>(),
                    };
                    let mut cursor: *mut MSIFILEPATCH = patch;

                    rc = ready_media(package, (TRUE) as BOOL, mi);
                    if rc != ERROR_SUCCESS {
                        ERR!(
                            "Failed to ready media for %s\n",
                            debugstr_w((*file).File as *const WCHAR)
                        );
                        break 'done;
                    }

                    data.mi = mi;
                    data.package = package;
                    data.cb = Some(
                        patchfiles_cb
                            as unsafe extern "C" fn(
                                *mut MSIPACKAGE,
                                LPCWSTR,
                                DWORD,
                                *mut LPWSTR,
                                *mut DWORD,
                                PVOID,
                            ) -> BOOL,
                    ) as PMSICABEXTRACTCB;
                    data.user = &raw mut cursor as PVOID;

                    if msi_cabextract(package, mi, &raw mut data as LPVOID) == 0 {
                        ERR!(
                            "Failed to extract cabinet: %s\n",
                            debugstr_w((*mi).cabinet as *const WCHAR)
                        );
                        rc = ERROR_INSTALL_FAILURE;
                        break 'done;
                    }
                }
            }

            patch = ((*patch).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(MSIFILEPATCH, entry) as isize),
            ) as *mut MSIFILEPATCH;
        }

        TRACE!("applying patches\n");

        patch = ((*package).filepatches.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIFILEPATCH, entry) as isize),
        ) as *mut MSIFILEPATCH;

        while &raw mut (*patch).entry != &raw mut (*package).filepatches {
            let comp_0: *mut MSICOMPONENT = (*(*patch).File).Component;

            if !(msi_is_global_assembly(comp_0) != 0 || (*patch).path.is_null()) {
                rc = patch_file(package, patch);
                if rc != 0
                    && ((*patch).Attributes as i32 & msidbPatchAttributesNonVital as i32) == 0
                {
                    ERR!(
                        "Failed to apply patch to file: %s\n",
                        debugstr_w((*(*patch).File).File as *const WCHAR)
                    );
                    break;
                }
            }

            patch = ((*patch).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(MSIFILEPATCH, entry) as isize),
            ) as *mut MSIFILEPATCH;
        }
    }

    msi_free_media_info(mi);
    return rc;
}

unsafe extern "C" fn move_file(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    dest: *const WCHAR,
    options: ::core::ffi::c_int,
) -> BOOL {
    let mut ret: BOOL;

    if msi_get_file_attributes(package, source) == FILE_ATTRIBUTE_DIRECTORY
        || msi_get_file_attributes(package, dest) == FILE_ATTRIBUTE_DIRECTORY
    {
        WARN!("Source or dest is directory, not moving\n");
        return (FALSE) as BOOL;
    }

    if options == 1 /* msidbMoveFileOptionsMove */ {
        ret = msi_move_file(package, source, dest, MOVEFILE_REPLACE_EXISTING);
        if ret == 0 {
            WARN!("msi_move_file failed: %lu\n", GetLastError());
            return (FALSE) as BOOL;
        }
    } else {
        ret = msi_copy_file(package, source, dest, (FALSE) as BOOL);
        if ret == 0 {
            WARN!("copy_file failed: %lu\n", GetLastError());
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn wildcard_to_file(wildcard: *const WCHAR, filename: *const WCHAR) -> *mut WCHAR {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut dirlen: DWORD = 0;
    let mut pathlen: DWORD = 0;

    ptr = wcsrchr(wildcard as *const WCHAR, '\\' as WCHAR);
    dirlen = (ptr.offset_from(wildcard) as DWORD).wrapping_add(1);

    pathlen = dirlen
        .wrapping_add(lstrlenW(filename as LPCWSTR) as DWORD)
        .wrapping_add(1);
    path = malloc(
        (pathlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if path.is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }

    lstrcpynW(
        path as LPWSTR,
        wildcard as LPCWSTR,
        dirlen.wrapping_add(1) as i32,
    );
    lstrcatW(path as LPWSTR, filename as LPCWSTR);

    return path;
}

unsafe extern "C" fn free_file_entry(file: *mut file_list) {
    free((*file).source as *mut ::core::ffi::c_void);
    free((*file).dest as *mut ::core::ffi::c_void);
    free(file as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn free_list(mut list: *mut file_list) {
    while list_empty(&raw mut (*list).entry) == 0 {
        let mut file: *mut file_list = (list_head(&raw mut (*list).entry) as *mut u8)
            .offset(-(core::mem::offset_of!(file_list, entry) as isize))
            as *mut file_list;
        list_remove(&raw mut (*file).entry);
        free_file_entry(file);
    }
}

unsafe extern "C" fn add_wildcard(
    files: *mut file_list,
    source: *const WCHAR,
    dest: *mut WCHAR,
) -> BOOL {
    let mut new: *mut file_list;
    let mut file: *mut file_list;
    let mut ptr: *mut WCHAR;
    let mut filename: *mut WCHAR;
    let mut size: DWORD;

    new = calloc((1 as usize) as _, (core::mem::size_of::<file_list>() as usize) as _) as *mut file_list;
    if new.is_null() {
        return (FALSE) as BOOL;
    }

    (*new).source = wcsdup(source as *const WCHAR) as LPWSTR;
    ptr = wcsrchr(dest, '\\' as WCHAR).offset(1 as isize) as *mut WCHAR;
    filename = wcsrchr((*new).source as *const WCHAR, '\\' as WCHAR).offset(1 as isize) as *mut WCHAR;

    (*new).sourcename = filename as LPWSTR;

    if *ptr != 0 {
        (*new).destname = ptr as LPWSTR;
    } else {
        (*new).destname = (*new).sourcename;
    }

    size = (ptr.offset_from(dest) as i64
        + lstrlenW(filename as LPCWSTR) as i64
        + 1 as i64) as DWORD;
    (*new).dest = malloc((size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    if (*new).dest.is_null() {
        free_file_entry(new);
        return (FALSE) as BOOL;
    }

    lstrcpynW(
        (*new).dest,
        dest as LPCWSTR,
        (ptr.offset_from(dest) as i32 + 1),
    );
    lstrcatW((*new).dest, filename as LPCWSTR);

    if list_empty(core::ptr::addr_of_mut!((*files).entry)) != 0 {
        list_add_head(
            core::ptr::addr_of_mut!((*files).entry),
            core::ptr::addr_of_mut!((*new).entry),
        );
        return (TRUE) as BOOL;
    }

    file = ((*files).entry.next as *mut i8)
        .offset(-(core::mem::offset_of!(file_list, entry) as isize)) as *mut file_list;
    while core::ptr::addr_of_mut!((*file).entry) != core::ptr::addr_of_mut!((*files).entry) {
        if wcscmp(source as *const WCHAR, (*file).source as *const WCHAR) < 0 {
            list_add_before(
                core::ptr::addr_of_mut!((*file).entry),
                core::ptr::addr_of_mut!((*new).entry),
            );
            return (TRUE) as BOOL;
        }
        file = ((*file).entry.next as *mut i8)
            .offset(-(core::mem::offset_of!(file_list, entry) as isize)) as *mut file_list;
    }

    list_add_after(
        core::ptr::addr_of_mut!((*file).entry),
        core::ptr::addr_of_mut!((*new).entry),
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn move_files_wildcard(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    dest: *mut WCHAR,
    options: ::core::ffi::c_int,
) -> BOOL {
    let mut wfd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut hfile: HANDLE = core::ptr::null_mut::<::core::ffi::c_void>();
    let mut path: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut res: BOOL = 0;
    let mut files: file_list = core::mem::zeroed();
    let mut file: *mut file_list = core::ptr::null_mut::<file_list>();
    let mut size: DWORD = 0;

    hfile = msi_find_first_file(package, source, core::ptr::addr_of_mut!(wfd));
    if hfile == INVALID_HANDLE_VALUE {
        return (FALSE) as BOOL;
    }

    list_init(core::ptr::addr_of_mut!(files.entry));

    res = (TRUE) as BOOL;
    'done: {
        while res != 0 {
            'cont: {
                // is_dot_dir(wfd.cFileName)
                if (wfd.cFileName[0] as WCHAR == '.' as WCHAR)
                    && ((wfd.cFileName[1] as WCHAR == 0)
                        || (wfd.cFileName[1] as WCHAR == '.' as WCHAR
                            && wfd.cFileName[2] as WCHAR == 0))
                {
                    break 'cont;
                }

                path = wildcard_to_file(
                    source,
                    core::ptr::addr_of_mut!(wfd.cFileName) as *mut WCHAR,
                ) as LPWSTR;
                if path.is_null() {
                    res = (FALSE) as BOOL;
                    break 'done;
                }

                add_wildcard(core::ptr::addr_of_mut!(files), path, dest);
                free(path as *mut ::core::ffi::c_void);
            }
            res = msi_find_next_file(package, hfile, core::ptr::addr_of_mut!(wfd));
        }

        /* no files match the wildcard */
        if list_empty(core::ptr::addr_of_mut!(files.entry)) != 0 {
            break 'done;
        }

        /* only the first wildcard match gets renamed to dest */
        // LIST_ENTRY!(list_head(&files.entry), struct file_list, entry)
        file = (list_head(core::ptr::addr_of_mut!(files.entry))
            as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(file_list, entry) as isize))
            as *mut file_list;
        size = (wcsrchr((*file).dest as *const WCHAR, '\\' as WCHAR)
            .offset_from((*file).dest) as ::core::ffi::c_longlong
            + lstrlenW((*file).destname as LPCWSTR) as ::core::ffi::c_longlong
            + (2) as ::core::ffi::c_longlong) as DWORD;
        (*file).dest = realloc(
            (*file).dest as *mut ::core::ffi::c_void,
            (size as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as LPWSTR;
        if (*file).dest.is_null() {
            res = (FALSE) as BOOL;
            break 'done;
        }

        /* file->dest may be shorter after the reallocation, so add a NULL
         * terminator.  This is needed for the call to wcsrchr, as there will no
         * longer be a NULL terminator within the bounds of the allocation in this case.
         */
        *(*file)
            .dest
            .offset(size.wrapping_sub((1) as DWORD) as isize) = '\0' as WCHAR;
        lstrcpyW(
            wcsrchr((*file).dest as *const WCHAR, '\\' as WCHAR)
                .offset((1) as isize),
            (*file).destname as LPCWSTR,
        );

        while list_empty(core::ptr::addr_of_mut!(files.entry)) == 0 {
            // LIST_ENTRY!(list_head(&files.entry), struct file_list, entry)
            file = (list_head(core::ptr::addr_of_mut!(files.entry))
                as *mut ::core::ffi::c_char)
                .offset(-(core::mem::offset_of!(file_list, entry) as isize))
                as *mut file_list;

            move_file(
                package,
                (*file).source as *const WCHAR,
                (*file).dest as *const WCHAR,
                options,
            );

            list_remove(core::ptr::addr_of_mut!((*file).entry));
            free_file_entry(file);
        }

        res = (TRUE) as BOOL;
    }

    free_list(core::ptr::addr_of_mut!(files));
    FindClose(hfile);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn msi_reduce_to_long_filename(mut filename: *mut WCHAR) {
    let mut p: *mut WCHAR = wcschr(filename, '|' as WCHAR) as *mut WCHAR;
    if !p.is_null() {
        memmove(
            filename as *mut ::core::ffi::c_void,
            p.add(1) as *const ::core::ffi::c_void,
            ((lstrlenW(p.add(1) as LPCWSTR)
                + 1) as usize)
                * ::core::mem::size_of::<WCHAR>(),
        );
    }
}

unsafe extern "C" fn ITERATE_MoveFiles(rec: *mut MSIRECORD, param: LPVOID) -> UINT {
    let package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    let mut sourcename: LPCWSTR = core::ptr::null();
    let mut component: LPCWSTR = core::ptr::null();
    let mut sourcedir: LPWSTR = core::ptr::null_mut();
    let mut destname: LPWSTR = core::ptr::null_mut();
    let mut destdir: LPWSTR = core::ptr::null_mut();
    let mut source: LPWSTR = core::ptr::null_mut();
    let mut dest: LPWSTR = core::ptr::null_mut();
    let mut options: i32 = 0;
    let mut size: DWORD = 0;
    let mut wildcards: BOOL = 0;

    component = MSI_RecordGetString(rec, 2) as LPCWSTR;
    comp = msi_get_loaded_component(package, component);
    if comp.is_null() {
        return ERROR_SUCCESS;
    }

    (*comp).Action = msi_get_component_action(package, comp);
    if (*comp).Action != INSTALLSTATE_LOCAL {
        return ERROR_SUCCESS;
    }

    'done: {
        sourcename = MSI_RecordGetString(rec, 3) as LPCWSTR;
        options = MSI_RecordGetInteger(rec, 7);

        sourcedir = msi_dup_property(
            (*package).db,
            MSI_RecordGetString(rec, 5),
        ) as LPWSTR;
        if sourcedir.is_null() {
            break 'done;
        }

        destdir = msi_dup_property(
            (*package).db,
            MSI_RecordGetString(rec, 6),
        ) as LPWSTR;
        if destdir.is_null() {
            break 'done;
        }

        if sourcename.is_null() {
            if msi_get_file_attributes(package, sourcedir as *const WCHAR) == INVALID_FILE_ATTRIBUTES {
                break 'done;
            }

            source = wcsdup(sourcedir as *const WCHAR) as LPWSTR;
            if source.is_null() {
                break 'done;
            }
        } else {
            size = (lstrlenW(sourcedir as LPCWSTR)
                + lstrlenW(sourcename)
                + 2) as DWORD;
            source = malloc((size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
            if source.is_null() {
                break 'done;
            }

            lstrcpyW(source, sourcedir as LPCWSTR);
            if *source.offset((lstrlenW(source as LPCWSTR) - 1) as isize)
                != '\\' as WCHAR
            {
                lstrcatW(source, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
            }
            lstrcatW(source, sourcename);
        }

        wildcards = (!wcschr(source as *const WCHAR, '*' as WCHAR).is_null()
            || !wcschr(source as *const WCHAR, '?' as WCHAR).is_null()) as BOOL;

        if MSI_RecordIsNull(rec, 4) != 0 {
            if wildcards == 0 {
                let mut p: *mut WCHAR = core::ptr::null_mut();
                if !sourcename.is_null() {
                    destname = wcsdup(sourcename) as LPWSTR;
                } else {
                    p = wcsrchr(sourcedir as *const WCHAR, '\\' as WCHAR) as *mut WCHAR;
                    if !p.is_null() {
                        destname = wcsdup(p.offset(1 as isize)) as LPWSTR;
                    } else {
                        destname = wcsdup(sourcedir as *const WCHAR) as LPWSTR;
                    }
                }
                if destname.is_null() {
                    break 'done;
                }
            }
        } else {
            destname = wcsdup(MSI_RecordGetString(rec, 4) as *const WCHAR) as LPWSTR;
            if !destname.is_null() {
                msi_reduce_to_long_filename(destname);
            }
        }

        size = 0;
        if !destname.is_null() {
            size = lstrlenW(destname as LPCWSTR) as DWORD;
        }

        size = size.wrapping_add((lstrlenW(destdir as LPCWSTR) + 2) as DWORD);
        dest = malloc((size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if dest.is_null() {
            break 'done;
        }

        lstrcpyW(dest, destdir as LPCWSTR);
        if *dest.offset((lstrlenW(dest as LPCWSTR) - 1) as isize)
            != '\\' as WCHAR
        {
            lstrcatW(dest, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
        }

        if !destname.is_null() {
            lstrcatW(dest, destname as LPCWSTR);
        }

        if msi_get_file_attributes(package, destdir as *const WCHAR) == INVALID_FILE_ATTRIBUTES {
            if msi_create_full_path(package, destdir as *const WCHAR) == 0 {
                WARN!("failed to create directory %lu\n", GetLastError());
                break 'done;
            }
        }

        if wildcards == 0 {
            move_file(package, source as *const WCHAR, dest as *const WCHAR, options);
        } else {
            move_files_wildcard(package, source as *const WCHAR, dest as *mut WCHAR, options);
        }
    }

    uirow = MSI_CreateRecord(9);
    MSI_RecordSetStringW(
        uirow,
        1,
        MSI_RecordGetString(rec, 1) as LPCWSTR,
    );
    MSI_RecordSetInteger(uirow, 6, 1); /* FIXME */
    MSI_RecordSetStringW(uirow, 9, destdir as LPCWSTR);
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));

    free(sourcedir as *mut core::ffi::c_void);
    free(destdir as *mut core::ffi::c_void);
    free(destname as *mut core::ffi::c_void);
    free(source as *mut core::ffi::c_void);
    free(dest as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_MoveFiles(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT = 0;

    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_A9D924020C7F.as_ptr());
    }

    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_449555824CC0.as_ptr(), core::ptr::addr_of_mut!(view));
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(ITERATE_MoveFiles as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rc;
}

unsafe extern "C" fn get_duplicate_filename(
    package: *mut MSIPACKAGE,
    row: *mut MSIRECORD,
    file_key: *const WCHAR,
    src: *const WCHAR,
) -> *mut WCHAR {
    let mut len: DWORD = 0;
    let mut dst_name: *mut WCHAR = core::ptr::null_mut();
    let mut dst_path: *mut WCHAR = core::ptr::null_mut();
    let mut dst: *mut WCHAR = core::ptr::null_mut();

    if MSI_RecordIsNull(row, 4 as UINT) != 0 {
        len = (lstrlenW(src as LPCWSTR) + 1 as ::core::ffi::c_int) as DWORD;
        dst_name = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if dst_name.is_null() {
            return core::ptr::null_mut();
        }
        lstrcpyW(
            dst_name as LPWSTR,
            (wcsrchr(src as *const WCHAR, '\\' as WCHAR) as *const WCHAR)
                .add(1 as usize) as LPCWSTR,
        );
    } else {
        MSI_RecordGetStringW(
            row,
            4 as UINT,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(len),
        );
        len = len.wrapping_add(1);
        dst_name = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if dst_name.is_null() {
            return core::ptr::null_mut();
        }
        MSI_RecordGetStringW(
            row,
            4 as UINT,
            dst_name as LPWSTR,
            core::ptr::addr_of_mut!(len),
        );
        msi_reduce_to_long_filename(dst_name);
    }

    if MSI_RecordIsNull(row, 5 as UINT) != 0 {
        let mut p: *mut WCHAR = core::ptr::null_mut();
        dst_path = wcsdup(src as *const WCHAR) as *mut WCHAR;
        p = wcsrchr(dst_path as *const WCHAR, '\\' as WCHAR) as *mut WCHAR;
        if !p.is_null() {
            *p = 0 as WCHAR;
        }
    } else {
        let dst_key: *const WCHAR = MSI_RecordGetString(row, 5 as UINT);

        dst_path = wcsdup(
            msi_get_target_folder(package, dst_key) as *const WCHAR,
        ) as *mut WCHAR;
        if dst_path.is_null() {
            /* try a property */
            dst_path = msi_dup_property((*package).db, dst_key);
            if dst_path.is_null() {
                FIXME!("Unable to get destination folder, try AppSearch properties\n");
                free(dst_name as *mut ::core::ffi::c_void);
                return core::ptr::null_mut();
            }
        }
    }

    dst = msi_build_directory_name(2 as DWORD, dst_path, dst_name);
    msi_create_full_path(package, dst_path);

    free(dst_name as *mut ::core::ffi::c_void);
    free(dst_path as *mut ::core::ffi::c_void);
    return dst;
}

unsafe extern "C" fn ITERATE_DuplicateFiles(row: *mut MSIRECORD, param: LPVOID) -> UINT {
    let package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut dest: LPWSTR = core::ptr::null_mut();
    let mut file_key: LPCWSTR = core::ptr::null();
    let mut component: LPCWSTR = core::ptr::null();
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
    let mut file: *mut MSIFILE = core::ptr::null_mut();

    component = MSI_RecordGetString(row, 2) as LPCWSTR;
    comp = msi_get_loaded_component(package, component);
    if comp.is_null() {
        return ERROR_SUCCESS;
    }

    (*comp).Action = msi_get_component_action(package, comp);
    if (*comp).Action != INSTALLSTATE_LOCAL {
        TRACE!(
            "component not scheduled for installation %s\n",
            debugstr_w(component as *const WCHAR)
        );
        return ERROR_SUCCESS;
    }

    file_key = MSI_RecordGetString(row, 3) as LPCWSTR;
    if file_key.is_null() {
        ERR!("Unable to get file key\n");
        return ERROR_FUNCTION_FAILED;
    }

    file = msi_get_loaded_file(package, file_key as *const WCHAR);
    if file.is_null() {
        ERR!(
            "Original file unknown %s\n",
            debugstr_w(file_key as *const WCHAR)
        );
        return ERROR_SUCCESS;
    }

    dest = get_duplicate_filename(
        package,
        row,
        file_key as *const WCHAR,
        (*file).TargetPath as *const WCHAR,
    ) as LPWSTR;
    if dest.is_null() {
        WARN!("Unable to get duplicate filename\n");
        return ERROR_SUCCESS;
    }

    TRACE!(
        "Duplicating file %s to %s\n",
        debugstr_w((*file).TargetPath as *const WCHAR),
        debugstr_w(dest as *const WCHAR)
    );
    if msi_copy_file(
        package,
        (*file).TargetPath as *const WCHAR,
        dest as *const WCHAR,
        (TRUE) as BOOL,
    ) == 0
    {
        WARN!(
            "failed to copy file %s -> %s (%lu)\n",
            debugstr_w((*file).TargetPath as *const WCHAR),
            debugstr_w(dest as *const WCHAR),
            GetLastError()
        );
    }

    FIXME!("We should track these duplicate files as well\n");

    uirow = MSI_CreateRecord(9);
    MSI_RecordSetStringW(
        uirow,
        1,
        MSI_RecordGetString(row, 1) as LPCWSTR,
    );
    MSI_RecordSetInteger(
        uirow,
        6,
        (*file).FileSize as core::ffi::c_int,
    );
    MSI_RecordSetStringW(
        uirow,
        9,
        MSI_RecordGetString(row, 5) as LPCWSTR,
    );
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));

    free(dest as *mut core::ffi::c_void);
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_DuplicateFiles(mut package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = ::core::ptr::null_mut::<MSIQUERY>();
    let mut rc: UINT = 0;
    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as UINT,
            RUSTCONV_WSTR_AB06815ADA2F.as_ptr(),
        );
    }
    rc = MSI_DatabaseOpenViewW(
        (*package).db,
        RUSTCONV_WSTR_F9E99BBF939A.as_ptr(),
        &raw mut view,
    );
    if rc != ERROR_SUCCESS as UINT {
        return ERROR_SUCCESS as UINT;
    }
    rc = MSI_IterateRecords(
        view,
        ::core::ptr::null_mut::<DWORD>(),
        Some(ITERATE_DuplicateFiles as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(&raw mut (*view).hdr);
    return rc;
}

unsafe extern "C" fn ITERATE_RemoveDuplicateFiles(row: *mut MSIRECORD, param: LPVOID) -> UINT {
    let package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut dest: LPWSTR;
    let mut file_key: LPCWSTR;
    let mut component: LPCWSTR;
    let mut comp: *mut MSICOMPONENT;
    let mut uirow: *mut MSIRECORD;
    let mut file: *mut MSIFILE;

    component = MSI_RecordGetString(row, 2);
    comp = msi_get_loaded_component(package, component);
    if comp.is_null() {
        return ERROR_SUCCESS;
    }

    (*comp).Action = msi_get_component_action(package, comp);
    if (*comp).Action != INSTALLSTATE_ABSENT {
        return ERROR_SUCCESS;
    }

    file_key = MSI_RecordGetString(row, 3);
    if file_key.is_null() {
        ERR!("Unable to get file key\n");
        return ERROR_FUNCTION_FAILED;
    }

    file = msi_get_loaded_file(package, file_key);
    if file.is_null() {
        ERR!("Original file unknown %s\n", debugstr_w(file_key));
        return ERROR_SUCCESS;
    }

    dest = get_duplicate_filename(package, row, file_key, (*file).TargetPath);
    if dest.is_null() {
        WARN!("Unable to get duplicate filename\n");
        return ERROR_SUCCESS;
    }

    if msi_delete_file(package, dest) == 0 {
        WARN!(
            "failed to delete duplicate file %s (%lu)\n",
            debugstr_w(dest),
            GetLastError()
        );
    }

    uirow = MSI_CreateRecord(9);
    MSI_RecordSetStringW(
        uirow,
        1,
        MSI_RecordGetString(row, 1),
    );
    MSI_RecordSetStringW(
        uirow,
        9,
        MSI_RecordGetString(row, 5),
    );
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));

    free(dest as *mut core::ffi::c_void);
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RemoveDuplicateFiles(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT = 0;

    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_2A664B426247.as_ptr());
    }

    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_F9E99BBF939A.as_ptr(), core::ptr::addr_of_mut!(view));
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(
        view,
        core::ptr::null_mut(),
        Some(ITERATE_RemoveDuplicateFiles as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rc;
}

unsafe extern "C" fn verify_comp_for_removal(
    mut comp: *mut MSICOMPONENT,
    mut install_mode: UINT,
) -> BOOL {
    /* special case */
    if (*comp).Action as ::core::ffi::c_int != INSTALLSTATE_SOURCE as ::core::ffi::c_int
        && (*comp).Attributes as ::core::ffi::c_int
            & msidbComponentAttributesSourceOnly as ::core::ffi::c_int
            != 0
        && (install_mode == msidbRemoveFileInstallModeOnRemove as ::core::ffi::c_int as UINT
            || install_mode == msidbRemoveFileInstallModeOnBoth as ::core::ffi::c_int as UINT)
    {
        return (TRUE) as BOOL;
    }
    if (*comp).Action as ::core::ffi::c_int == INSTALLSTATE_LOCAL as ::core::ffi::c_int
        || (*comp).Action as ::core::ffi::c_int == INSTALLSTATE_SOURCE as ::core::ffi::c_int
    {
        if install_mode == msidbRemoveFileInstallModeOnInstall as ::core::ffi::c_int as UINT
            || install_mode == msidbRemoveFileInstallModeOnBoth as ::core::ffi::c_int as UINT
        {
            return (TRUE) as BOOL;
        }
    } else if (*comp).Action as ::core::ffi::c_int == INSTALLSTATE_ABSENT as ::core::ffi::c_int
    {
        if install_mode == msidbRemoveFileInstallModeOnRemove as ::core::ffi::c_int as UINT
            || install_mode == msidbRemoveFileInstallModeOnBoth as ::core::ffi::c_int as UINT
        {
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn ITERATE_RemoveFiles(mut row: *mut MSIRECORD, mut param: LPVOID) -> UINT {
    let mut package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut::<MSICOMPONENT>();
    let mut uirow: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut component: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut dirprop: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut install_mode: UINT = 0;
    let mut dir: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut path: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut filename: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut size: DWORD = 0;
    let mut ret: UINT = ERROR_SUCCESS as UINT;

    component = MSI_RecordGetString(row, 2 as UINT) as LPCWSTR;
    dirprop = MSI_RecordGetString(row, 4 as UINT) as LPCWSTR;
    install_mode = MSI_RecordGetInteger(row, 5 as UINT) as UINT;

    comp = msi_get_loaded_component(package, component as *const WCHAR);
    if comp.is_null() {
        return ERROR_SUCCESS as UINT;
    }

    (*comp).Action = msi_get_component_action(package, comp);
    if verify_comp_for_removal(comp, install_mode) == 0 {
        WINE_TRACE!("Skipping removal due to install mode\n");
        return ERROR_SUCCESS as UINT;
    }

    if !(*comp).assembly.is_null() && (*(*comp).assembly).application.is_null() {
        return ERROR_SUCCESS as UINT;
    }

    if (*comp).Attributes as ::core::ffi::c_int
        & msidbComponentAttributesPermanent as ::core::ffi::c_int
        != 0
    {
        WINE_TRACE!("permanent component, not removing file\n");
        return ERROR_SUCCESS as UINT;
    }

    dir = msi_dup_property((*package).db, dirprop as *const WCHAR) as LPWSTR;
    if dir.is_null() {
        WARN!("directory property has no value\n");
        return ERROR_SUCCESS as UINT;
    }
    size = 0 as DWORD;
    filename = wcsdup(
        MSI_RecordGetString(row, 3 as UINT) as *const wchar_t,
    ) as LPWSTR;
    if !filename.is_null() {
        msi_reduce_to_long_filename(filename as *mut WCHAR);
        size = lstrlenW(filename as LPCWSTR) as DWORD;
    }
    size = size.wrapping_add(
        (lstrlenW(dir as LPCWSTR) + 2 as ::core::ffi::c_int)
            as DWORD,
    );
    path = malloc(
        (size as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;

    'done: {
        if path.is_null() {
            ret = ERROR_OUTOFMEMORY as UINT;
            break 'done;
        }

        if !filename.is_null() {
            lstrcpyW(path, dir as LPCWSTR);
            PathAddBackslashW(path);
            lstrcatW(path, filename as LPCWSTR);

            WINE_TRACE!("Deleting misc file: %s\n", debugstr_w(path as *const WCHAR));
            msi_delete_file(package, path as *const WCHAR);
        } else {
            WINE_TRACE!("Removing misc directory: %s\n", debugstr_w(dir as *const WCHAR));
            msi_remove_directory(package, dir as *const WCHAR);
        }
    }

    uirow = MSI_CreateRecord(9 as UINT);
    MSI_RecordSetStringW(
        uirow,
        1 as UINT,
        MSI_RecordGetString(row, 1 as UINT) as LPCWSTR,
    );
    MSI_RecordSetStringW(uirow, 9 as UINT, dir as LPCWSTR);
    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));

    free(filename as *mut ::core::ffi::c_void);
    free(path as *mut ::core::ffi::c_void);
    free(dir as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn remove_folder(folder: *mut MSIFOLDER) {
    let mut fl: *mut FolderList = ::core::ptr::null_mut::<FolderList>();
    fl = ((*folder).children.next as *mut u8)
        .sub(core::mem::offset_of!(FolderList, entry)) as *mut FolderList;
    while core::ptr::addr_of_mut!((*fl).entry) != core::ptr::addr_of_mut!((*folder).children) {
        remove_folder((*fl).folder);
        fl = ((*fl).entry.next as *mut u8)
            .sub(core::mem::offset_of!(FolderList, entry)) as *mut FolderList;
    }
    if (*folder).persistent == 0 && (*folder).State != FOLDER_STATE_REMOVED {
        if RemoveDirectoryW((*folder).ResolvedTarget as LPCWSTR) != 0 {
            (*folder).State = FOLDER_STATE_REMOVED;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_RemoveFiles(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    let mut file: *mut MSIFILE = core::ptr::null_mut();
    let mut r: UINT;

    if (*package).script as i32 == SCRIPT_NONE {
        return msi_schedule_action(
            package,
            SCRIPT_INSTALL as UINT,
            RUSTCONV_WSTR_2F47E0E1E1DB.as_ptr(),
        );
    }

    r = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_EBE8BCDF4C31.as_ptr(), core::ptr::addr_of_mut!(view));
    if r == ERROR_SUCCESS as UINT {
        r = MSI_IterateRecords(
            view,
            core::ptr::null_mut(),
            Some(ITERATE_RemoveFiles as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
            package as LPVOID,
        );
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        if r != ERROR_SUCCESS as UINT {
            return r;
        }
    }

    file = ((*package).files.next as *mut u8)
        .sub(core::mem::offset_of!(MSIFILE, entry)) as *mut MSIFILE;
    while core::ptr::addr_of_mut!((*file).entry) != core::ptr::addr_of_mut!((*package).files) {
        let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
        let mut ver: *mut VS_FIXEDFILEINFO = core::ptr::null_mut();
        'cont: {
            comp = (*file).Component;
            file_update_ui(package, file, RUSTCONV_WSTR_2F47E0E1E1DB.as_ptr());

            (*comp).Action = msi_get_component_action(package, comp);
            if (*comp).Action as i32 != INSTALLSTATE_ABSENT as i32
                || (*comp).Installed as i32 == INSTALLSTATE_SOURCE as i32
            {
                break 'cont;
            }

            if !(*comp).assembly.is_null() && (*(*comp).assembly).application.is_null() {
                break 'cont;
            }

            if ((*comp).Attributes as u32 & msidbComponentAttributesPermanent) != 0 {
                break 'cont;
            }

            if !(*file).Version.is_null() {
                ver = msi_get_disk_file_version(package, (*file).TargetPath as *const WCHAR);
                if !ver.is_null()
                    && msi_compare_file_versions(ver, (*file).Version as *const WCHAR)
                        > 0
                {
                    free(ver as *mut core::ffi::c_void);
                    break 'cont;
                }
                free(ver as *mut core::ffi::c_void);
            }

            if (*file).state as u32 == msifs_installed as u32 {
                WARN!(
                    "removing installed file %s\n",
                    debugstr_w((*file).TargetPath as *const WCHAR)
                );
            }

            msi_set_file_attributes(
                package,
                (*file).TargetPath as *const WCHAR,
                FILE_ATTRIBUTE_NORMAL as DWORD,
            );
            if msi_delete_file(package, (*file).TargetPath as *const WCHAR) == 0 {
                WARN!(
                    "failed to delete %s (%lu)\n",
                    debugstr_w((*file).TargetPath as *const WCHAR),
                    GetLastError()
                );
            }
            (*file).state = msifs_missing;

            uirow = MSI_CreateRecord(9 as UINT);
            MSI_RecordSetStringW(uirow, 1 as UINT, (*file).FileName as LPCWSTR);
            MSI_RecordSetStringW(uirow, 9 as UINT, (*comp).Directory as LPCWSTR);
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA as UINT, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }
        file = ((*file).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIFILE, entry)) as *mut MSIFILE;
    }

    comp = ((*package).components.next as *mut u8)
        .sub(core::mem::offset_of!(MSICOMPONENT, entry)) as *mut MSICOMPONENT;
    while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*package).components) {
        'cont: {
            (*comp).Action = msi_get_component_action(package, comp);
            if (*comp).Action as i32 != INSTALLSTATE_ABSENT as i32 {
                break 'cont;
            }

            if ((*comp).Attributes as u32 & msidbComponentAttributesPermanent) != 0 {
                break 'cont;
            }

            if !(*comp).assembly.is_null() && (*(*comp).assembly).application.is_null() {
                msi_uninstall_assembly(package, comp);
            } else {
                let mut folder: *mut MSIFOLDER =
                    msi_get_loaded_folder(package, (*comp).Directory as *const WCHAR);
                if !folder.is_null() {
                    remove_folder(folder);
                }
            }
        }
        comp = ((*comp).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSICOMPONENT, entry)) as *mut MSICOMPONENT;
    }

    return ERROR_SUCCESS as UINT;
}
