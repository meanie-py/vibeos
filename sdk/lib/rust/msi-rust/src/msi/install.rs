use crate::msi::action::ACTION_PerformAction;
use crate::msi::action::MSI_Sequence;
use crate::msi::action::MSI_SetFeatureStates;
use crate::msi::files::msi_get_file_attributes;
use crate::msi::action::msi_get_loaded_component;
use crate::msi::action::msi_get_loaded_feature;
use crate::msi::action::msi_get_loaded_folder;
use crate::msi::handle::msi_get_remote;
use crate::msi::action::msi_is_global_assembly;
use crate::msi::action::msi_load_all_components;
use crate::msi::action::msi_load_all_features;
use crate::msi::action::msi_normalize_path;
use crate::msi::action::msi_resolve_target_folder;
use crate::msi::action::msi_set_sourcedir_props;
use crate::msi::handle::msihandle2msiinfo;
use crate::msi::handle::msiobj_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0C07B6F0AB21: [u16; 16] = [
    0x0043u16, 0x006F, 0x0073, 0x0074, 0x0069, 0x006E, 0x0067, 0x0043, 0x006F, 0x006D,
    0x0070, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_0DF720EF4A76: [u16; 10] = [0x0054u16, 0x0041, 0x0052, 0x0047, 0x0045, 0x0054, 0x0044, 0x0049, 0x0052, 0x0000];
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_1F771405A2EF: [u16; 16] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x004C, 0x0061, 0x006E,
    0x0067, 0x0075, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_4C8724C5A010: [u16; 13] = [
    0x0049u16, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x004C, 0x0045, 0x0056,
    0x0045, 0x004C, 0x0000,
];
pub static RUSTCONV_WSTR_60864AAE2645: [u16; 2] = [0x0031u16, 0x0000];
pub static RUSTCONV_WSTR_739C61E37D9E: [u16; 17] = [
    0x0052u16, 0x006F, 0x006C, 0x006C, 0x0062, 0x0061, 0x0063, 0x006B, 0x0044, 0x0069,
    0x0073, 0x0061, 0x0062, 0x006C, 0x0065, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F6FB2E66D843: [u16; 10] = [0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0064, 0x0000];

use core::ffi::c_void;

// Bound to the island (msidefs.h), not a literal: the translation declared these with invented values
// (feature attributes shifted one bit, VBScript/JScript swapped), which no constant seal sees.
const msidbFeatureAttributesFavorLocal: u32 = crate::types::msidbFeatureAttributes_msidbFeatureAttributesFavorLocal as u32;
pub const msidbFeatureAttributesFavorSource: u32 = crate::types::msidbFeatureAttributes_msidbFeatureAttributesFavorSource as u32;
pub const msidbFeatureAttributesFollowParent: u32 = crate::types::msidbFeatureAttributes_msidbFeatureAttributesFollowParent as u32;
pub const msidbFeatureAttributesFavorAdvertise: u32 = crate::types::msidbFeatureAttributes_msidbFeatureAttributesFavorAdvertise as u32;
const msidbFeatureAttributesDisallowAdvertise: u32 = crate::types::msidbFeatureAttributes_msidbFeatureAttributesDisallowAdvertise as u32;
const msidbFeatureAttributesNoUnsupportedAdvertise: u32 = crate::types::msidbFeatureAttributes_msidbFeatureAttributesNoUnsupportedAdvertise as u32;

#[no_mangle]
pub unsafe extern "system" fn MsiDoActionA(hInstall: MSIHANDLE, szAction: LPCSTR) -> UINT {
    let mut szwAction: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%s\n", debugstr_a(szAction as *const core::ffi::c_char));
    szwAction = strdupAtoW(szAction);
    if !szAction.is_null() && szwAction.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    ret = MsiDoActionW(hInstall, szwAction as LPCWSTR);
    free(szwAction as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDoActionW(mut hInstall: MSIHANDLE, mut szAction: LPCWSTR) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut::<MSIPACKAGE>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%s\n", debugstr_w(szAction as *const WCHAR));
    if szAction.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_DoAction_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            core::ptr::addr_of_mut!(ret),
            remote,
            szAction,
        ) == 0
        {
            ret = code as UINT;
        }
        return ret;
    }
    ret = ACTION_PerformAction(package, szAction as *const WCHAR);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSequenceA(
    mut hInstall: MSIHANDLE,
    mut szTable: LPCSTR,
    mut iSequenceMode: INT,
) -> UINT {
    let mut szwTable: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%s, %d\n", debugstr_a(szTable as *const core::ffi::c_char), iSequenceMode);
    szwTable = strdupAtoW(szTable);
    if !szTable.is_null() && szwTable.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    ret = MsiSequenceW(hInstall, szwTable as LPCWSTR, iSequenceMode);
    free(szwTable as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSequenceW(
    hInstall: MSIHANDLE,
    szTable: LPCWSTR,
    iSequenceMode: INT,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut ret: UINT = 0;

    TRACE!("%s, %d\n", debugstr_w(szTable as *const WCHAR), iSequenceMode);

    if szTable.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_Sequence_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut ret,
                remote,
                szTable,
                iSequenceMode as INT,
            ) == 0
            {
                ret = code as UINT;
            }
        }

        return ret;
    }
    ret = MSI_Sequence(package, szTable);
    msiobj_release(&raw mut (*package).hdr);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_strcpy_to_awstring(mut str: *const WCHAR, mut len: ::core::ffi::c_int, mut awbuf: *mut awstring, mut sz: *mut DWORD) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;
    if !(*awbuf).str_.w.is_null() && sz.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if sz.is_null() {
        return ERROR_SUCCESS as UINT;
    }
    if len < 0 as ::core::ffi::c_int {
        len = lstrlenW(str as LPCWSTR);
    }
    if (*awbuf).unicode != 0 && !(*awbuf).str_.w.is_null() {
        memcpy(
            (*awbuf).str_.w as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            (min!(
                (len + 1 as ::core::ffi::c_int) as DWORD,
                *sz,
            ) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        if *sz != 0 && len as DWORD >= *sz {
            *(*awbuf)
                .str_
                .w
                .offset((*sz).wrapping_sub(1 as DWORD) as isize) =
                0 as WCHAR;
        }
    } else {
        let mut lenA: ::core::ffi::c_int = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCWSTR,
            len + 1 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        if lenA != 0 {
            lenA -= 1;
        }
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCWSTR,
            len + 1 as ::core::ffi::c_int,
            (*awbuf).str_.a,
            *sz as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        if !(*awbuf).str_.a.is_null() && *sz != 0 && lenA as DWORD >= *sz {
            *(*awbuf)
                .str_
                .a
                .offset((*sz).wrapping_sub(1 as DWORD) as isize) =
                0 as CHAR;
        }
        len = lenA;
    }
    if !(*awbuf).str_.w.is_null() && len as DWORD >= *sz {
        r = ERROR_MORE_DATA as UINT;
    }
    *sz = len as DWORD;
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_strncpyWtoA(str: *const WCHAR, mut lenW: ::core::ffi::c_int, buf: *mut ::core::ffi::c_char, sz: *mut DWORD, remote: BOOL) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;
    let mut lenA: DWORD;

    if sz.is_null() {
        return (if !buf.is_null() { ERROR_INVALID_PARAMETER } else { ERROR_SUCCESS }) as UINT;
    }

    if lenW < 0 as ::core::ffi::c_int {
        lenW = lstrlenW(str as LPCWSTR);
    }
    lenA = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        str as LPCWSTR,
        lenW + 1 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        str as LPCWSTR,
        lenW + 1 as ::core::ffi::c_int,
        buf as LPSTR,
        *sz as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    lenA = lenA.wrapping_sub(1);
    if !buf.is_null() && lenA >= *sz {
        if *sz != 0 {
            *buf.offset((*sz).wrapping_sub(1 as DWORD) as isize) = 0 as ::core::ffi::c_char;
        }
        r = ERROR_MORE_DATA as UINT;
    }
    if remote != 0 && lenA >= *sz {
        lenA = lenA.wrapping_mul(2 as DWORD);
    }
    *sz = lenA;
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_strncpyW(str: *const WCHAR, mut len: ::core::ffi::c_int, buf: *mut WCHAR, sz: *mut DWORD) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;

    if sz.is_null() {
        return (if !buf.is_null() { ERROR_INVALID_PARAMETER } else { ERROR_SUCCESS }) as UINT;
    }

    if len < 0 as i32 {
        len = lstrlenW(str as LPCWSTR);
    }
    if !buf.is_null() {
        memcpy(
            buf as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            (min!((len + 1 as i32) as DWORD, *sz) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>()),
        );
    }
    if !buf.is_null() && len as DWORD >= *sz {
        if *sz != 0 {
            *buf.offset((*sz).wrapping_sub(1 as DWORD) as isize) = 0 as WCHAR;
        }
        r = ERROR_MORE_DATA as UINT;
    }
    *sz = len as DWORD;
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_target_folder(package: *mut MSIPACKAGE, name: *const WCHAR) -> *const WCHAR {
    let mut folder: *mut MSIFOLDER = msi_get_loaded_folder(package, name);

    if folder.is_null() {
        return core::ptr::null::<WCHAR>();
    }
    if (*folder).ResolvedTarget.is_null() {
        let mut parent: *mut MSIFOLDER = folder;
        while !(*parent).Parent.is_null()
            && wcscmp(
                (*parent).Parent as *const WCHAR,
                (*parent).Directory as *const WCHAR,
            ) != 0
        {
            parent = msi_get_loaded_folder(package, (*parent).Parent as *const WCHAR);
        }
        msi_resolve_target_folder(package, (*parent).Directory as *const WCHAR, (TRUE) as BOOL);
    }
    return (*folder).ResolvedTarget as *const WCHAR;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetTargetPathA(
    hinst: MSIHANDLE,
    folder: *const core::ffi::c_char,
    buf: *mut core::ffi::c_char,
    sz: *mut DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut::<MSIPACKAGE>();
    let mut path: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut folderW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut r: UINT = 0;
    WINE_TRACE!("%s %p %p\n", debugstr_a(folder), buf, sz);
    if folder.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    folderW = strdupAtoW(folder as LPCSTR) as *mut WCHAR;
    if folderW.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut path_0: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hinst);
        if remote == 0 {
            free(folderW as *mut core::ffi::c_void);
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_GetTargetPath_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut r,
            remote,
            folderW as LPCWSTR,
            &raw mut path_0,
        ) == 0
        {
            r = code as UINT;
        }
        if r == 0 {
            r = msi_strncpyWtoA(
                path_0,
                -1 as core::ffi::c_int,
                buf,
                sz,
                TRUE as BOOL,
            );
        }
        midl_user_free(path_0 as *mut core::ffi::c_void);
        free(folderW as *mut core::ffi::c_void);
        return r;
    }
    path = msi_get_target_folder(package, folderW);
    if !path.is_null() {
        r = msi_strncpyWtoA(
            path,
            -1 as core::ffi::c_int,
            buf,
            sz,
            FALSE as BOOL,
        );
    } else {
        r = ERROR_DIRECTORY as UINT;
    }
    free(folderW as *mut core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetTargetPathW(
    hinst: MSIHANDLE,
    folder: *const WCHAR,
    buf: *mut WCHAR,
    sz: *mut DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut path: *const WCHAR = core::ptr::null();
    let mut r: UINT = 0;

    TRACE!("%s %p %p\n", debugstr_w(folder), buf, sz);

    if folder.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut path: *mut WCHAR = core::ptr::null_mut();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hinst);
        if remote == 0 {
            return ERROR_INVALID_HANDLE;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetTargetPath_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(r),
                remote,
                folder as LPCWSTR,
                core::ptr::addr_of_mut!(path),
            ) == 0
            {
                r = code;
            }
        }

        if r == 0 {
            r = msi_strncpyW(path, -1, buf, sz);
        }

        midl_user_free(path as *mut core::ffi::c_void);
        return r;
    }

    path = msi_get_target_folder(package, folder);
    if !path.is_null() {
        r = msi_strncpyW(path, -1, buf, sz);
    } else {
        r = ERROR_DIRECTORY;
    }

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

unsafe extern "C" fn get_source_root(package: *mut MSIPACKAGE) -> *mut WCHAR {
    msi_set_sourcedir_props(package, (FALSE) as BOOL);
    return msi_dup_property((*package).db, RUSTCONV_WSTR_1645A6D77C8B.as_ptr() as *const WCHAR) as *mut WCHAR;
}
#[no_mangle]
pub unsafe extern "C" fn msi_resolve_source_folder(
    mut package: *mut MSIPACKAGE,
    mut name: *const WCHAR,
    mut folder: *mut *mut MSIFOLDER,
) -> *mut WCHAR {
    let mut f: *mut MSIFOLDER = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut parent: *mut WCHAR = core::ptr::null_mut();

    TRACE!("working to resolve %s\n", debugstr_w(name));
    if wcscmp(name, RUSTCONV_WSTR_1645A6D77C8B.as_ptr()) == 0 {
        name = RUSTCONV_WSTR_0DF720EF4A76.as_ptr();
    }
    f = msi_get_loaded_folder(package, name);
    if f.is_null() {
        return core::ptr::null_mut();
    }

    /* special resolving for root dir */
    if wcscmp(name, RUSTCONV_WSTR_0DF720EF4A76.as_ptr()) == 0 && (*f).ResolvedSource.is_null() {
        (*f).ResolvedSource = get_source_root(package);
    }
    if !folder.is_null() {
        *folder = f;
    }
    if !(*f).ResolvedSource.is_null() {
        path = wcsdup((*f).ResolvedSource);
        TRACE!("   already resolved to %s\n", debugstr_w(path));
        return path;
    }
    if (*f).Parent.is_null() {
        return path;
    }
    parent = (*f).Parent;

    TRACE!(" ! parent is %s\n", debugstr_w(parent));

    p = msi_resolve_source_folder(package, parent, core::ptr::null_mut());

    if (*package).WordCount & msidbSumInfoSourceTypeCompressed as UINT != 0 {
        path = get_source_root(package);
    } else if (*package).WordCount & msidbSumInfoSourceTypeSFN as UINT != 0 {
        path = msi_build_directory_name(3, p, (*f).SourceShortPath, core::ptr::null_mut::<WCHAR>());
    } else {
        path = msi_build_directory_name(3, p, (*f).SourceLongPath, core::ptr::null_mut::<WCHAR>());
    }

    TRACE!("-> %s\n", debugstr_w(path));

    (*f).ResolvedSource = wcsdup(path);
    free(p as *mut core::ffi::c_void);

    return path;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetSourcePathA(
    hinst: MSIHANDLE,
    folder: *const ::core::ffi::c_char,
    buf: *mut ::core::ffi::c_char,
    sz: *mut DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = ::core::ptr::null_mut::<MSIPACKAGE>();
    let mut path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut folderW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut r: UINT = 0;
    WINE_TRACE!("%s %p %p\n", debugstr_a(folder), buf, sz);

    if folder.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    folderW = strdupAtoW(folder as LPCSTR) as *mut WCHAR;
    if folderW.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut path_0: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hinst);
        if remote == 0 {
            free(folderW as *mut ::core::ffi::c_void);
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetSourcePath_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut r,
                remote,
                folderW as LPCWSTR,
                &raw mut path_0,
            ) == 0
            {
                r = code as UINT;
            }
        }

        if r == 0 {
            r = msi_strncpyWtoA(
                path_0,
                -(1 as ::core::ffi::c_int),
                buf,
                sz,
                TRUE as BOOL,
            );
        }

        midl_user_free(path_0 as *mut ::core::ffi::c_void);
        free(folderW as *mut ::core::ffi::c_void);
        return r;
    }

    path = msi_resolve_source_folder(package, folderW, ::core::ptr::null_mut::<*mut MSIFOLDER>());
    if !path.is_null() {
        r = msi_strncpyWtoA(
            path,
            -(1 as ::core::ffi::c_int),
            buf,
            sz,
            FALSE as BOOL,
        );
    } else {
        r = ERROR_DIRECTORY as UINT;
    }

    free(path as *mut ::core::ffi::c_void);
    free(folderW as *mut ::core::ffi::c_void);
    msiobj_release(&raw mut (*package).hdr);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetSourcePathW(
    hinst: MSIHANDLE,
    folder: *const WCHAR,
    buf: *mut WCHAR,
    sz: *mut DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT = 0;

    TRACE!("%s %p %p\n", debugstr_w(folder), buf, sz);

    if folder.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut path: *mut WCHAR = core::ptr::null_mut();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hinst);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetSourcePath_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(r),
                remote,
                folder as LPCWSTR,
                core::ptr::addr_of_mut!(path),
            ) == 0
            {
                r = code as UINT;
            }
        }

        if r == 0 {
            r = msi_strncpyW(
                path,
                -(1 as ::core::ffi::c_int),
                buf,
                sz,
            );
        }

        midl_user_free(path as *mut ::core::ffi::c_void);
        return r;
    }

    path = msi_resolve_source_folder(package, folder, core::ptr::null_mut());
    if !path.is_null() {
        r = msi_strncpyW(
            path,
            -(1 as ::core::ffi::c_int),
            buf,
            sz,
        );
    } else {
        r = ERROR_DIRECTORY as UINT;
    }

    free(path as *mut ::core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetTargetPathA(
    hInstall: MSIHANDLE,
    szFolder: LPCSTR,
    szFolderPath: LPCSTR,
) -> UINT {
    let mut szwFolder: LPWSTR = core::ptr::null_mut();
    let mut szwFolderPath: LPWSTR = core::ptr::null_mut();
    let mut rc: UINT = ERROR_OUTOFMEMORY as UINT;

    if szFolder.is_null() || szFolderPath.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    szwFolder = strdupAtoW(szFolder);
    szwFolderPath = strdupAtoW(szFolderPath);
    'end: {
        if szwFolder.is_null() || szwFolderPath.is_null() {
            break 'end;
        }

        rc = MsiSetTargetPathW(hInstall, szwFolder as LPCWSTR, szwFolderPath as LPCWSTR);
    }

    free(szwFolder as *mut core::ffi::c_void);
    free(szwFolderPath as *mut core::ffi::c_void);

    return rc;
}

unsafe extern "C" fn set_target_path(
    package: *mut MSIPACKAGE,
    folder: *mut MSIFOLDER,
    path: *const WCHAR,
) {
    let mut fl: *mut FolderList;
    let mut child: *mut MSIFOLDER;
    let mut target_path: *mut WCHAR;

    target_path = msi_normalize_path(path);
    if target_path.is_null() {
        return;
    }
    if (*folder).ResolvedTarget.is_null()
        || wcscmp(target_path, (*folder).ResolvedTarget as *const WCHAR) != 0
    {
        free((*folder).ResolvedTarget as *mut core::ffi::c_void);
        (*folder).ResolvedTarget = target_path as LPWSTR;
        msi_set_property(
            (*package).db,
            (*folder).Directory as *const WCHAR,
            (*folder).ResolvedTarget as *const WCHAR,
            -1,
        );

        fl = ((*folder).children.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(FolderList, entry) as isize)) as *mut FolderList;
        while &raw mut (*fl).entry != &raw mut (*folder).children {
            child = (*fl).folder;
            msi_resolve_target_folder(
                package,
                (*child).Directory as *const WCHAR,
                (FALSE) as BOOL,
            );
            fl = ((*fl).entry.next as *mut core::ffi::c_char)
                .offset(-(core::mem::offset_of!(FolderList, entry) as isize)) as *mut FolderList;
        }
    } else {
        free(target_path as *mut core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSI_SetTargetPathW(mut package: *mut MSIPACKAGE, mut szFolder: LPCWSTR, mut szFolderPath: LPCWSTR) -> UINT {
    let mut attrib: DWORD = 0;
    let mut folder: *mut MSIFOLDER = core::ptr::null_mut::<MSIFOLDER>();
    let mut file: *mut MSIFILE = core::ptr::null_mut::<MSIFILE>();
    WINE_TRACE!("%p %s %s\n", package, debugstr_w(szFolder as *const WCHAR), debugstr_w(szFolderPath as *const WCHAR));
    attrib = msi_get_file_attributes(package, szFolderPath as *const WCHAR);
    /* native MSI tests writeability by making temporary files at each drive */
    if attrib != INVALID_FILE_ATTRIBUTES as DWORD
        && (attrib & (FILE_ATTRIBUTE_OFFLINE) as DWORD != 0
            || attrib & (FILE_ATTRIBUTE_READONLY) as DWORD != 0)
    {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    folder = msi_get_loaded_folder(package, szFolder as *const WCHAR);
    if folder.is_null() {
        return ERROR_DIRECTORY as UINT;
    }
    set_target_path(package, folder, szFolderPath as *const WCHAR);
    file = ((*package).files.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSIFILE, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut MSIFILE;
    while &raw mut (*file).entry != &raw mut (*package).files {
        let mut dir: *const WCHAR = core::ptr::null::<WCHAR>();
        let mut comp: *mut MSICOMPONENT = (*file).Component;
        if !((*comp).Enabled == 0 || msi_is_global_assembly(comp) != 0) {
            dir = msi_get_target_folder(package, (*comp).Directory as *const WCHAR);
            free((*file).TargetPath as *mut ::core::ffi::c_void);
            (*file).TargetPath = msi_build_directory_name(
                2 as DWORD,
                dir,
                (*file).FileName,
            ) as LPWSTR;
        }
        file = ((*file).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSIFILE, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut MSIFILE;
    }
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetTargetPathW(
    mut hInstall: MSIHANDLE,
    mut szFolder: LPCWSTR,
    mut szFolderPath: LPCWSTR,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut::<MSIPACKAGE>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%s %s\n", debugstr_w(szFolder as *const WCHAR), debugstr_w(szFolderPath as *const WCHAR));
    if szFolder.is_null() || szFolderPath.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_SetTargetPath_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            core::ptr::addr_of_mut!(ret),
            remote,
            szFolder,
            szFolderPath,
        ) == 0
        {
            ret = code as UINT;
        }
        return ret;
    }
    ret = MSI_SetTargetPathW(package, szFolder, szFolderPath);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetMode(hInstall: MSIHANDLE, iRunMode: MSIRUNMODE) -> BOOL {
    let mut package: *mut MSIPACKAGE;
    let mut r: BOOL = (FALSE) as BOOL;

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return (FALSE) as BOOL;
        }

        if remote_GetMode_guarded(
            Some(rpc_filter),
            core::ptr::null_mut::<DWORD>(),
            &raw mut r,
            remote,
            iRunMode,
        ) == 0
        {
            r = (FALSE) as BOOL;
        }

        return r;
    }

    match iRunMode {
        MSIRUNMODE_ADMIN => {
            FIXME!("no support for administrative installs\n");
        }

        MSIRUNMODE_ADVERTISE => {
            FIXME!("no support for advertised installs\n");
        }

        MSIRUNMODE_WINDOWS9X => {
            if GetVersion() & 0x80000000 != 0 {
                r = (TRUE) as BOOL;
            }
        }

        MSIRUNMODE_OPERATIONS | MSIRUNMODE_RESERVED11 | MSIRUNMODE_RESERVED14 | MSIRUNMODE_RESERVED15 => {
        }

        MSIRUNMODE_SCHEDULED => {
            r = (*package).scheduled_action_running() as BOOL;
        }

        MSIRUNMODE_ROLLBACK => {
            r = (*package).rollback_action_running() as BOOL;
        }

        MSIRUNMODE_COMMIT => {
            r = (*package).commit_action_running() as BOOL;
        }

        MSIRUNMODE_MAINTENANCE => {
            r = (msi_get_property_int(
                (*package).db,
                RUSTCONV_WSTR_F6FB2E66D843.as_ptr(),
                0,
            ) != 0) as BOOL;
        }

        MSIRUNMODE_ROLLBACKENABLED => {
            r = (msi_get_property_int(
                (*package).db,
                RUSTCONV_WSTR_739C61E37D9E.as_ptr(),
                0,
            ) == 0) as BOOL;
        }

        MSIRUNMODE_REBOOTATEND => {
            r = (*package).need_reboot_at_end() as BOOL;
        }

        MSIRUNMODE_REBOOTNOW => {
            r = (*package).need_reboot_now() as BOOL;
        }

        MSIRUNMODE_LOGENABLED => {
            r = ((*package).log_file != INVALID_HANDLE_VALUE) as BOOL;
        }

        _ => {
            FIXME!("unimplemented run mode: %d\n", iRunMode);
            r = (TRUE) as BOOL;
        }
    }

    msiobj_release(&raw mut (*package).hdr);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetMode(hInstall: MSIHANDLE, iRunMode: MSIRUNMODE, fState: BOOL) -> UINT {
    let mut package: *mut MSIPACKAGE;
    let mut r: UINT = 0;

    TRACE!("%lu, %d, %d\n", hInstall, iRunMode, fState);

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            // MsiSetMode returns a UINT error code, not a BOOL (Wine acce3b0c)
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_SetMode_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(r),
                remote,
                iRunMode,
                fState,
            ) == 0
            {
                r = code as UINT;
            }
        }

        return r;
    }

    match iRunMode as u32 {
        MSIRUNMODE_REBOOTATEND => {
            (*package).set_need_reboot_at_end(((fState != 0) as u8) as _);
            r = ERROR_SUCCESS;
        }
        MSIRUNMODE_REBOOTNOW => {
            (*package).set_need_reboot_now(((fState != 0) as u8) as _);
            r = ERROR_SUCCESS;
        }
        _ => {
            r = ERROR_ACCESS_DENIED;
        }
    }

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetFeatureStateA(hInstall: MSIHANDLE, szFeature: LPCSTR, iState: INSTALLSTATE) -> UINT {
    let mut szwFeature: LPWSTR = core::ptr::null_mut();
    let mut rc: UINT = 0;

    szwFeature = strdupAtoW(szFeature);

    rc = MsiSetFeatureStateW(hInstall, szwFeature as LPCWSTR, iState);

    free(szwFeature as *mut core::ffi::c_void);

    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_UpdateComponentStates(package: *mut MSIPACKAGE, feature: *mut MSIFEATURE) {
    let mut newstate: INSTALLSTATE;
    let mut cl: *mut ComponentList;

    newstate = (*feature).ActionRequest;
    if newstate == INSTALLSTATE_ABSENT {
        newstate = INSTALLSTATE_UNKNOWN;
    }

    cl = ((*feature).Components.next as *mut u8)
        .offset(-(core::mem::offset_of!(ComponentList, entry) as isize)) as *mut ComponentList;
    while core::ptr::addr_of_mut!((*cl).entry) != core::ptr::addr_of_mut!((*feature).Components) {
        let component: *mut MSICOMPONENT = (*cl).component;

        if !((*component).Enabled == 0) {
            TRACE!(
                "Modifying (%d): Component %s (Installed %d, Action %d, Request %d)\n",
                newstate as i32,
                debugstr_w((*component).Component as *const WCHAR),
                (*component).Installed as i32,
                (*component).Action as i32,
                (*component).ActionRequest as i32
            );

            if newstate == INSTALLSTATE_LOCAL {
                (*component).Action = INSTALLSTATE_LOCAL;
                (*component).ActionRequest = INSTALLSTATE_LOCAL;
            } else {
                let mut clist: *mut ComponentList = core::ptr::null_mut::<ComponentList>();
                let mut f: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();

                (*component).set_hasLocalFeature(FALSE as ::core::ffi::c_uint);

                (*component).Action = newstate;
                (*component).ActionRequest = newstate;

                /* if any other feature wants it local we need to set it local */
                f = ((*package).features.next as *mut u8).offset(
                    -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
                ) as *mut MSIFEATURE;
                while core::ptr::addr_of_mut!((*f).entry)
                    != core::ptr::addr_of_mut!((*package).features)
                {
                    if !((*f).ActionRequest != INSTALLSTATE_LOCAL
                        && (*f).ActionRequest != INSTALLSTATE_SOURCE)
                    {
                        clist = ((*f).Components.next as *mut u8)
                            .offset(-(core::mem::offset_of!(ComponentList, entry) as isize))
                            as *mut ComponentList;
                        while core::ptr::addr_of_mut!((*clist).entry)
                            != core::ptr::addr_of_mut!((*f).Components)
                        {
                            if (*clist).component == component
                                && ((*f).ActionRequest == INSTALLSTATE_LOCAL
                                    || (*f).ActionRequest == INSTALLSTATE_SOURCE)
                            {
                                TRACE!(
                                    "Saved by %s\n",
                                    debugstr_w((*f).Feature as *const WCHAR)
                                );

                                (*component).set_hasLocalFeature(TRUE as ::core::ffi::c_uint);

                                if ((*component).Attributes as i32
                                    & (msidbComponentAttributesOptional as i32))
                                    != 0
                                {
                                    if ((*f).Attributes as i32
                                        & (msidbFeatureAttributesFavorSource as i32))
                                        != 0
                                    {
                                        (*component).Action = INSTALLSTATE_SOURCE;
                                        (*component).ActionRequest = INSTALLSTATE_SOURCE;
                                    } else {
                                        (*component).Action = INSTALLSTATE_LOCAL;
                                        (*component).ActionRequest = INSTALLSTATE_LOCAL;
                                    }
                                } else if ((*component).Attributes as i32
                                    & (msidbComponentAttributesSourceOnly as i32))
                                    != 0
                                {
                                    (*component).Action = INSTALLSTATE_SOURCE;
                                    (*component).ActionRequest = INSTALLSTATE_SOURCE;
                                } else {
                                    (*component).Action = INSTALLSTATE_LOCAL;
                                    (*component).ActionRequest = INSTALLSTATE_LOCAL;
                                }
                            }
                            clist = ((*clist).entry.next as *mut u8)
                                .offset(-(core::mem::offset_of!(ComponentList, entry) as isize))
                                as *mut ComponentList;
                        }
                    }
                    f = ((*f).entry.next as *mut u8)
                        .offset(-(core::mem::offset_of!(MSIFEATURE, entry) as isize))
                        as *mut MSIFEATURE;
                }
            }

            TRACE!(
                "Result (%d): Component %s (Installed %d, Action %d, Request %d)\n",
                newstate as i32,
                debugstr_w((*component).Component as *const WCHAR),
                (*component).Installed as i32,
                (*component).Action as i32,
                (*component).ActionRequest as i32
            );
        }

        cl = ((*cl).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(ComponentList, entry) as isize)) as *mut ComponentList;
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSI_SetFeatureStateW(package: *mut MSIPACKAGE, szFeature: LPCWSTR, mut iState: INSTALLSTATE) -> UINT {
    let mut rc: UINT = ERROR_SUCCESS as UINT;
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();
    let mut child: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();

    TRACE!("%s %i\n", debugstr_w(szFeature as *const WCHAR), iState as ::core::ffi::c_int);

    feature = msi_get_loaded_feature(package, szFeature as *const WCHAR);
    if feature.is_null() {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    if iState as ::core::ffi::c_int == INSTALLSTATE_ADVERTISED as ::core::ffi::c_int
        && (*feature).Attributes as ::core::ffi::c_int
            & msidbFeatureAttributesDisallowAdvertise as ::core::ffi::c_int
            != 0
    {
        TRACE!("Advertising is disallowed; making feature absent\n");
        iState = INSTALLSTATE_ABSENT as INSTALLSTATE;
    }

    (*feature).ActionRequest = iState;

    ACTION_UpdateComponentStates(package, feature);

    /* update all the features that are children of this feature */
    child = ((*package).features.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
    ) as *mut MSIFEATURE;
    while &raw mut (*child).entry != &raw mut (*package).features {
        if !(*child).Feature_Parent.is_null()
            && wcscmp(
                szFeature as *const wchar_t,
                (*child).Feature_Parent as *const wchar_t,
            ) == 0
        {
            MSI_SetFeatureStateW(package, (*child).Feature as LPCWSTR, iState);
        }
        child = ((*child).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
        ) as *mut MSIFEATURE;
    }

    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetFeatureStateW(
    hInstall: MSIHANDLE,
    szFeature: LPCWSTR,
    iState: INSTALLSTATE,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut rc: UINT = ERROR_SUCCESS as UINT;

    TRACE!("%s %i\n", debugstr_w(szFeature as *const WCHAR), iState as i32);

    if szFeature.is_null() {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_SetFeatureState_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut rc,
                remote,
                szFeature,
                iState,
            ) == 0
            {
                rc = code as UINT;
            }
        }

        return rc;
    }

    rc = MSI_SetFeatureStateW(package, szFeature, iState);

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetFeatureAttributesA(handle: MSIHANDLE, feature: LPCSTR, attrs: DWORD) -> UINT {
    let mut r: UINT;
    let mut featureW: *mut WCHAR = core::ptr::null_mut();

    if !feature.is_null() {
        featureW = strdupAtoW(feature) as *mut WCHAR;
        if featureW.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }

    r = MsiSetFeatureAttributesW(handle, featureW as LPCWSTR, attrs);
    free(featureW as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn unmap_feature_attributes(mut attrs: DWORD) -> DWORD {
    let mut ret: DWORD = 0 as DWORD;

    if attrs & INSTALLFEATUREATTRIBUTE_FAVORLOCAL as DWORD != 0 {
        ret = msidbFeatureAttributesFavorLocal as DWORD;
    }
    if attrs & INSTALLFEATUREATTRIBUTE_FAVORSOURCE as DWORD != 0 {
        ret |= msidbFeatureAttributesFavorSource as DWORD;
    }
    if attrs & INSTALLFEATUREATTRIBUTE_FOLLOWPARENT as DWORD != 0 {
        ret |= msidbFeatureAttributesFollowParent as DWORD;
    }
    if attrs & INSTALLFEATUREATTRIBUTE_FAVORADVERTISE as DWORD != 0 {
        ret |= msidbFeatureAttributesFavorAdvertise as DWORD;
    }
    if attrs & INSTALLFEATUREATTRIBUTE_DISALLOWADVERTISE as DWORD != 0 {
        ret |= msidbFeatureAttributesDisallowAdvertise as DWORD;
    }
    if attrs & INSTALLFEATUREATTRIBUTE_NOUNSUPPORTEDADVERTISE as DWORD != 0 {
        ret |= msidbFeatureAttributesNoUnsupportedAdvertise as DWORD;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetFeatureAttributesW(
    handle: MSIHANDLE,
    name: LPCWSTR,
    attrs: DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut();
    let mut costing: *mut WCHAR = core::ptr::null_mut();

    TRACE!(
        "%lu, %s, %#lx\n",
        handle,
        debugstr_w(name),
        attrs
    );

    if name.is_null() || *name.add(0 as usize) == 0 {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    package = msihandle2msiinfo(handle, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    costing = msi_dup_property((*package).db, RUSTCONV_WSTR_0C07B6F0AB21.as_ptr());
    if costing.is_null() || wcscmp(costing, RUSTCONV_WSTR_60864AAE2645.as_ptr()) == 0 {
        free(costing as *mut core::ffi::c_void);
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return ERROR_FUNCTION_FAILED as UINT;
    }
    free(costing as *mut core::ffi::c_void);

    feature = msi_get_loaded_feature(package, name);
    if feature.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    (*feature).Attributes = unmap_feature_attributes(attrs) as INT;
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureStateA(hInstall: MSIHANDLE, szFeature: LPCSTR, piInstalled: *mut INSTALLSTATE, piAction: *mut INSTALLSTATE) -> UINT {
    let mut szwFeature: LPWSTR = core::ptr::null_mut();
    let mut rc: UINT = 0;

    if !szFeature.is_null() {
        szwFeature = strdupAtoW(szFeature);
        if szwFeature.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }

    rc = MsiGetFeatureStateW(hInstall, szwFeature as *const WCHAR, piInstalled, piAction);
    free(szwFeature as *mut core::ffi::c_void);
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_GetFeatureStateW(
    package: *mut MSIPACKAGE,
    szFeature: LPCWSTR,
    piInstalled: *mut INSTALLSTATE,
    piAction: *mut INSTALLSTATE,
) -> UINT {
    let mut feature: *mut MSIFEATURE;

    feature = msi_get_loaded_feature(package, szFeature);
    if feature.is_null() {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    if !piInstalled.is_null() {
        *piInstalled = (*feature).Installed;
    }

    if !piAction.is_null() {
        *piAction = (*feature).ActionRequest;
    }

    TRACE!(
        "returning %i %i\n",
        (*feature).Installed as i32,
        (*feature).ActionRequest as i32
    );

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureStateW(
    hInstall: MSIHANDLE,
    szFeature: *const WCHAR,
    piInstalled: *mut INSTALLSTATE,
    piAction: *mut INSTALLSTATE,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut ret: UINT = 0;

    WINE_TRACE!("%lu, %s, %p, %p\n", hInstall, debugstr_w(szFeature), piInstalled, piAction);

    if szFeature.is_null() {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        let mut code: DWORD = 0;
        if remote_GetFeatureState_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut ret,
            remote,
            szFeature as LPCWSTR,
            piInstalled,
            piAction,
        ) == 0
        {
            ret = code as UINT;
        }

        return ret;
    }

    ret = MSI_GetFeatureStateW(package, szFeature as LPCWSTR, piInstalled, piAction);
    msiobj_release(&raw mut (*package).hdr);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureCostA(hInstall: MSIHANDLE, szFeature: LPCSTR, iCostTree: MSICOSTTREE, iState: INSTALLSTATE, piCost: LPINT) -> UINT {
    let mut szwFeature: LPWSTR = core::ptr::null_mut();
    let mut rc: UINT;

    szwFeature = strdupAtoW(szFeature);

    rc = MsiGetFeatureCostW(hInstall, szwFeature, iCostTree, iState, piCost);

    free(szwFeature as *mut core::ffi::c_void);

    return rc;
}

unsafe extern "C" fn feature_cost(feature: *mut MSIFEATURE) -> INT {
    let mut cost: INT = 0;
    let mut cl: *mut ComponentList = ((*feature).Components.next as *mut u8)
        .sub(core::mem::offset_of!(ComponentList, entry)) as *mut ComponentList;
    while &raw mut (*cl).entry != &raw mut (*feature).Components {
        cost += (*(*cl).component).cost;
        cl = ((*cl).entry.next as *mut u8)
            .sub(core::mem::offset_of!(ComponentList, entry)) as *mut ComponentList;
    }
    return cost;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_GetFeatureCost(
    package: *mut MSIPACKAGE,
    feature: *mut MSIFEATURE,
    tree: MSICOSTTREE,
    state: INSTALLSTATE,
    cost: LPINT,
) -> UINT {
    *cost = 0;
    match tree as UINT {
        MSICOSTTREE_CHILDREN => {
            let mut child: *mut MSIFEATURE = core::ptr::null_mut();
            child = ((*feature).Children.next as *mut u8).offset(
                -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
            ) as *mut MSIFEATURE;
            while core::ptr::addr_of_mut!((*child).entry)
                != core::ptr::addr_of_mut!((*feature).Children)
            {
                if (*child).ActionRequest as i32 == state as i32 {
                    *cost += feature_cost(child) as i32;
                }
                child = ((*child).entry.next as *mut u8).offset(
                    -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
                ) as *mut MSIFEATURE;
            }
        }
        MSICOSTTREE_PARENTS => {
            let mut feature_parent: *const WCHAR = (*feature).Feature_Parent as *const WCHAR;
            loop {
                let parent: *mut MSIFEATURE =
                    msi_get_loaded_feature(package, feature_parent);
                if parent.is_null() {
                    break;
                }
                if (*parent).ActionRequest as i32 == state as i32 {
                    *cost += feature_cost(parent) as i32;
                }
                feature_parent = (*parent).Feature_Parent as *const WCHAR;
            }
        }
        MSICOSTTREE_SELFONLY => {
            if (*feature).ActionRequest as i32 == state as i32 {
                *cost = feature_cost(feature) as i32;
            }
        }
        _ => {
            WARN!("unhandled cost tree %u\n", tree);
        }
    }
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureCostW(
    hInstall: MSIHANDLE,
    szFeature: *const WCHAR,
    iCostTree: MSICOSTTREE,
    iState: INSTALLSTATE,
    piCost: *mut INT,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut();
    let mut ret: UINT = 0;
    WINE_TRACE!("%lu, %s, %d, %d, %p\n", hInstall, debugstr_w(szFeature), iCostTree as ::core::ffi::c_uint, iState as ::core::ffi::c_int, piCost);

    if szFeature.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetFeatureCost_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(ret),
                remote,
                szFeature as LPCWSTR,
                iCostTree,
                iState,
                piCost,
            ) == 0
            {
                ret = code as UINT;
            }
        }

        return ret;
    }

    if piCost.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return ERROR_INVALID_PARAMETER as UINT;
    }

    feature = msi_get_loaded_feature(package, szFeature);

    if !feature.is_null() {
        ret = MSI_GetFeatureCost(package, feature, iCostTree, iState, piCost as LPINT);
    } else {
        ret = ERROR_UNKNOWN_FEATURE as UINT;
    }

    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureInfoA(
    handle: MSIHANDLE,
    feature: *const ::core::ffi::c_char,
    attrs: *mut DWORD,
    title: *mut ::core::ffi::c_char,
    title_len: *mut DWORD,
    help: *mut ::core::ffi::c_char,
    help_len: *mut DWORD,
) -> UINT {
    let mut r: UINT;
    let mut titleW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut helpW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut featureW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("%lu, %s, %p, %p, %p, %p, %p\n", handle, debugstr_a(feature), attrs, title, title_len, help, help_len);

    if !feature.is_null() && {
        featureW = strdupAtoW(feature as LPCSTR) as *mut WCHAR;
        featureW.is_null()
    } {
        return ERROR_OUTOFMEMORY as UINT;
    }

    if !title.is_null() && !title_len.is_null() && {
        titleW = malloc(
            (*title_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        titleW.is_null()
    } {
        free(featureW as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    if !help.is_null() && !help_len.is_null() && {
        helpW = malloc(
            (*help_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        helpW.is_null()
    } {
        free(featureW as *mut ::core::ffi::c_void);
        free(titleW as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }

    r = MsiGetFeatureInfoW(
        handle,
        featureW as *const WCHAR,
        attrs,
        titleW,
        title_len,
        helpW,
        help_len,
    );
    if r == ERROR_SUCCESS as UINT {
        if !titleW.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                titleW as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                title as LPSTR,
                (*title_len).wrapping_add(1 as DWORD) as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        if !helpW.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                helpW as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                help as LPSTR,
                (*help_len).wrapping_add(1 as DWORD) as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
    }
    free(titleW as *mut ::core::ffi::c_void);
    free(helpW as *mut ::core::ffi::c_void);
    free(featureW as *mut ::core::ffi::c_void);
    return r;
}

unsafe extern "C" fn map_feature_attributes(mut attrs: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    if attrs == 0 as DWORD /* msidbFeatureAttributesFavorLocal */ {
        ret |= INSTALLFEATUREATTRIBUTE_FAVORLOCAL;
    }
    if attrs & (1 as DWORD) /* msidbFeatureAttributesFavorSource */ != 0 {
        ret |= INSTALLFEATUREATTRIBUTE_FAVORSOURCE;
    }
    if attrs & (2 as DWORD) /* msidbFeatureAttributesFollowParent */ != 0 {
        ret |= INSTALLFEATUREATTRIBUTE_FOLLOWPARENT;
    }
    if attrs & (4 as DWORD) /* msidbFeatureAttributesFavorAdvertise */ != 0 {
        ret |= INSTALLFEATUREATTRIBUTE_FAVORADVERTISE;
    }
    if attrs & (8 as DWORD) /* msidbFeatureAttributesDisallowAdvertise */ != 0 {
        ret |= INSTALLFEATUREATTRIBUTE_DISALLOWADVERTISE;
    }
    if attrs & (16 as DWORD) /* msidbFeatureAttributesNoUnsupportedAdvertise */ != 0 {
        ret |= INSTALLFEATUREATTRIBUTE_NOUNSUPPORTEDADVERTISE;
    }
    return ret;
}

unsafe extern "C" fn MSI_GetFeatureInfo(
    package: *mut MSIPACKAGE,
    name: LPCWSTR,
    attrs: LPDWORD,
    title: LPWSTR,
    title_len: LPDWORD,
    help: LPWSTR,
    help_len: LPDWORD,
) -> UINT {
    let mut r: UINT = ERROR_SUCCESS as UINT;
    let feature: *mut MSIFEATURE = msi_get_loaded_feature(package, name as *const WCHAR);
    let mut len: ::core::ffi::c_int = 0;

    if feature.is_null() {
        return ERROR_UNKNOWN_FEATURE as UINT;
    }
    if !attrs.is_null() {
        *attrs = map_feature_attributes((*feature).Attributes as DWORD);
    }
    if !title_len.is_null() {
        if !(*feature).Title.is_null() {
            len = lstrlenW((*feature).Title as LPCWSTR) as ::core::ffi::c_int;
        } else {
            len = 0 as ::core::ffi::c_int;
        }
        if *title_len <= len as DWORD {
            *title_len = len as DWORD;
            if !title.is_null() {
                r = ERROR_MORE_DATA as UINT;
            }
        } else if !title.is_null() {
            if !(*feature).Title.is_null() {
                lstrcpyW(title, (*feature).Title as LPCWSTR);
            } else {
                *title = 0 as WCHAR;
            }
            *title_len = len as DWORD;
        }
    }
    if !help_len.is_null() {
        if !(*feature).Description.is_null() {
            len = lstrlenW((*feature).Description as LPCWSTR) as ::core::ffi::c_int;
        } else {
            len = 0 as ::core::ffi::c_int;
        }
        if *help_len <= len as DWORD {
            *help_len = len as DWORD;
            if !help.is_null() {
                r = ERROR_MORE_DATA as UINT;
            }
        } else if !help.is_null() {
            if !(*feature).Description.is_null() {
                lstrcpyW(help, (*feature).Description as LPCWSTR);
            } else {
                *help = 0 as WCHAR;
            }
            *help_len = len as DWORD;
        }
    }
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureInfoW(
    handle: MSIHANDLE,
    feature: *const WCHAR,
    attrs: *mut DWORD,
    title: *mut WCHAR,
    title_len: *mut DWORD,
    help: *mut WCHAR,
    help_len: *mut DWORD,
) -> UINT {
    let mut r: UINT = 0;
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();

    TRACE!(
        "%lu, %s, %p, %p, %p, %p, %p\n",
        handle,
        debugstr_w(feature),
        attrs,
        title,
        title_len,
        help,
        help_len
    );

    if feature.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    package = msihandle2msiinfo(handle, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        return ERROR_INVALID_HANDLE;
    }

    /* features may not have been loaded yet */
    msi_load_all_components(package);
    msi_load_all_features(package);

    r = MSI_GetFeatureInfo(
        package,
        feature as LPCWSTR,
        attrs as LPDWORD,
        title as LPWSTR,
        title_len as LPDWORD,
        help as LPWSTR,
        help_len as LPDWORD,
    );
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetComponentStateA(
    hInstall: MSIHANDLE,
    szComponent: LPCSTR,
    iState: INSTALLSTATE,
) -> UINT {
    let mut rc: UINT = 0;
    let mut szwComponent: LPWSTR = strdupAtoW(szComponent);

    rc = MsiSetComponentStateW(hInstall, szwComponent as LPCWSTR, iState);

    free(szwComponent as *mut ::core::ffi::c_void);

    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetComponentStateA(hInstall: MSIHANDLE, szComponent: LPCSTR, piInstalled: *mut INSTALLSTATE, piAction: *mut INSTALLSTATE) -> UINT {
    let mut szwComponent: LPWSTR = core::ptr::null_mut();
    let mut rc: UINT;

    szwComponent = strdupAtoW(szComponent);

    rc = MsiGetComponentStateW(hInstall, szwComponent, piInstalled, piAction);

    free(szwComponent as *mut core::ffi::c_void);

    return rc;
}

unsafe extern "C" fn MSI_SetComponentStateW(
    mut package: *mut MSIPACKAGE,
    mut szComponent: LPCWSTR,
    mut iState: INSTALLSTATE,
) -> UINT {
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut::<MSICOMPONENT>();
    comp = msi_get_loaded_component(package, szComponent as *const WCHAR);
    if comp.is_null() {
        return ERROR_UNKNOWN_COMPONENT as UINT;
    }
    if (*comp).Enabled != 0 {
        (*comp).Action = iState;
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_GetComponentStateW(package: *mut MSIPACKAGE, szComponent: LPCWSTR, piInstalled: *mut INSTALLSTATE, piAction: *mut INSTALLSTATE) -> UINT {
    let mut comp: *mut MSICOMPONENT;

    comp = msi_get_loaded_component(package, szComponent);
    if comp.is_null() {
        return ERROR_UNKNOWN_COMPONENT as UINT;
    }

    if !piInstalled.is_null() {
        let installed_state: INSTALLSTATE = if (*comp).Enabled != 0 {
            (*comp).Installed
        } else {
            INSTALLSTATE_UNKNOWN as INSTALLSTATE
        };
        unsafe { piInstalled.write(installed_state) };
    }

    if !piAction.is_null() {
        let action_state: INSTALLSTATE = if (*comp).Enabled != 0 {
            (*comp).Action
        } else {
            INSTALLSTATE_UNKNOWN as INSTALLSTATE
        };
        unsafe { piAction.write(action_state) };
    }

    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetComponentStateW(
    hInstall: MSIHANDLE,
    szComponent: LPCWSTR,
    iState: INSTALLSTATE,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut ret: UINT = 0;

    if szComponent.is_null() {
        return ERROR_UNKNOWN_COMPONENT as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_SetComponentState_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut ret,
                remote,
                szComponent,
                iState,
            ) == 0
            {
                ret = code as UINT;
            }
        }

        return ret;
    }

    ret = MSI_SetComponentStateW(package, szComponent, iState);
    msiobj_release(&raw mut (*package).hdr);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetComponentStateW(
    hInstall: MSIHANDLE,
    szComponent: *const WCHAR,
    piInstalled: *mut INSTALLSTATE,
    piAction: *mut INSTALLSTATE,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut ret: UINT = 0;

    TRACE!(
        "%lu, %s, %p, %p\n",
        hInstall,
        debugstr_w(szComponent),
        piInstalled,
        piAction
    );

    if szComponent.is_null() {
        return ERROR_UNKNOWN_COMPONENT as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetComponentState_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(ret),
                remote,
                szComponent as LPCWSTR,
                piInstalled,
                piAction,
            ) == 0
            {
                ret = code as UINT;
            }
        }

        return ret;
    }

    ret = MSI_GetComponentStateW(package, szComponent as LPCWSTR, piInstalled, piAction);
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetLanguage(hInstall: MSIHANDLE) -> LANGID {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut langid: LANGID = 0;
    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as LANGID;
        }
        if remote_GetLanguage_guarded(
            Some(rpc_filter),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(langid),
            remote,
        ) == 0
        {
            langid = 0 as LANGID;
        }
        return langid;
    }
    langid = msi_get_property_int(
        (*package).db,
        RUSTCONV_WSTR_1F771405A2EF.as_ptr(),
        0,
    ) as LANGID;
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return langid;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_SetInstallLevel(package: *mut MSIPACKAGE, iInstallLevel: c_int) -> UINT {
    let mut level: [WCHAR; 6 as usize] = [0; 6 as usize];
    let mut len: c_int = 0;
    let mut r: UINT = 0;

    if iInstallLevel > (32767 as c_int) {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if iInstallLevel < (1 as c_int) {
        return MSI_SetFeatureStates(package);
    }

    len = swprintf(
        core::ptr::addr_of_mut!(level) as *mut WCHAR,
        (ARRAY_SIZE!(level)) as _,
        RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
        iInstallLevel,
    );
    r = msi_set_property(
        (*package).db,
        RUSTCONV_WSTR_4C8724C5A010.as_ptr(),
        core::ptr::addr_of_mut!(level) as *mut WCHAR,
        len,
    );
    if r == (ERROR_SUCCESS as UINT) {
        r = MSI_SetFeatureStates(package);
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetInstallLevel(
    hInstall: MSIHANDLE,
    iInstallLevel: ::core::ffi::c_int,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut r: UINT = 0;

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_SetInstallLevel_guarded(
                Some(rpc_filter),
                &raw mut code,
                &raw mut r,
                remote,
                iInstallLevel,
            ) == 0
            {
                r = code as UINT;
            }
        }

        return r;
    }

    r = MSI_SetInstallLevel(package, iInstallLevel);

    msiobj_release(&raw mut (*package).hdr);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureValidStatesW(
    hInstall: MSIHANDLE,
    szFeature: *const WCHAR,
    pInstallState: *mut DWORD,
) -> UINT {
    if !pInstallState.is_null() {
        *pInstallState = ((1 as DWORD) << (INSTALLSTATE_LOCAL as DWORD)) as DWORD;
    }
    FIXME!(
        "%lu, %s, %p stub returning %lu\n",
        hInstall,
        debugstr_w(szFeature),
        pInstallState,
        if !pInstallState.is_null() {
            *pInstallState
        } else {
            0 as DWORD
        }
    );
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetFeatureValidStatesA(hInstall: MSIHANDLE, szFeature: *const core::ffi::c_char, pInstallState: *mut DWORD) -> UINT {
    let mut ret: UINT;
    let mut szwFeature: *mut WCHAR = strdupAtoW(szFeature as LPCSTR) as *mut WCHAR;
    ret = MsiGetFeatureValidStatesW(hInstall, szwFeature as *const WCHAR, pInstallState);
    free(szwFeature as *mut core::ffi::c_void);
    return ret;
}
