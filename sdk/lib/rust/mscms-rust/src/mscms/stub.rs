use crate::mscms::profile::dbgstr_tag;
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn CheckBitmapBits(
    transform: HTRANSFORM,
    srcbits: PVOID,
    format: BMFORMAT,
    width: DWORD,
    height: DWORD,
    stride: DWORD,
    result: PBYTE,
    callback: PBMCALLBACKFN,
    data: LPARAM,
) -> BOOL {
    // FIXME( "( %p, %p, 0x%08x, 0x%08x, 0x%08x, 0x%08x, %p, %p, 0x%08lx ) stub\n", transform, srcbits, format, width, height, stride, result, callback, data );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CheckColors(
    transform: HTRANSFORM,
    colors: PCOLOR,
    number: DWORD,
    r#type: COLORTYPE,
    result: PBYTE,
) -> BOOL {
    // FIXME( "( %p, %p, 0x%08x, 0x%08x, %p ) stub\n", transform, colors, number, type, result );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn ConvertColorNameToIndex(
    profile: HPROFILE,
    name: PCOLOR_NAME,
    index: PDWORD,
    count: DWORD,
) -> BOOL {
    // FIXME( "( %p, %p, %p, 0x%08x ) stub\n", profile, name, index, count );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn ConvertIndexToColorName(
    profile: HPROFILE,
    index: PDWORD,
    name: PCOLOR_NAME,
    count: DWORD,
) -> BOOL {
    // FIXME( "( %p, %p, %p, 0x%08x ) stub\n", profile, index, name, count );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateDeviceLinkProfile(
    profiles: PHPROFILE,
    nprofiles: DWORD,
    intents: PDWORD,
    nintents: DWORD,
    flags: DWORD,
    data: *mut PBYTE,
    index: DWORD,
) -> BOOL {
    // FIXME( "( %p, 0x%08x, %p, 0x%08x, 0x%08x, %p, 0x%08x ) stub\n", profiles, nprofiles, intents, nintents, flags, data, index );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateProfileFromLogColorSpaceA(
    space: LPLOGCOLORSPACEA,
    buffer: *mut PBYTE,
) -> BOOL {
    // FIXME( "( %p, %p ) stub\n", space, buffer );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateProfileFromLogColorSpaceW(
    space: LPLOGCOLORSPACEW,
    buffer: *mut PBYTE,
) -> BOOL {
    // FIXME( "( %p, %p ) stub\n", space, buffer );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GenerateCopyFilePaths(
    printer: LPCWSTR,
    directory: LPCWSTR,
    clientinfo: LPBYTE,
    level: DWORD,
    sourcedir: LPWSTR,
    sourcedirsize: LPDWORD,
    targetdir: LPWSTR,
    targetdirsize: LPDWORD,
    flags: DWORD,
) -> DWORD {
    // FIXME( "( %s, %s, %p, 0x%08x, %p, %p, %p, %p, 0x%08x ) stub\n", debugstr_w(printer), debugstr_w(directory), clientinfo, level, sourcedir, sourcedirsize, targetdir, targetdirsize, flags );
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn GetCMMInfo(transform: HTRANSFORM, info: DWORD) -> DWORD {
    // FIXME( "( %p, 0x%08x ) stub\n", transform, info );
    0
}

#[no_mangle]
pub unsafe extern "system" fn GetNamedProfileInfo(
    profile: HPROFILE,
    info: PNAMED_PROFILE_INFO,
) -> BOOL {
    // FIXME( "( %p, %p ) stub\n", profile, info );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GetPS2ColorRenderingDictionary(
    profile: HPROFILE,
    intent: DWORD,
    buffer: PBYTE,
    size: PDWORD,
    binary: PBOOL,
) -> BOOL {
    // FIXME( "( %p, 0x%08x, %p, %p, %p ) stub\n", profile, intent, buffer, size, binary );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GetPS2ColorRenderingIntent(
    profile: HPROFILE,
    intent: DWORD,
    buffer: PBYTE,
    size: PDWORD,
) -> BOOL {
    // FIXME( "( %p, 0x%08x, %p, %p ) stub\n", profile, intent, buffer, size );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GetPS2ColorSpaceArray(
    profile: HPROFILE,
    intent: DWORD,
    r#type: DWORD,
    buffer: PBYTE,
    size: PDWORD,
    binary: PBOOL,
) -> BOOL {
    // FIXME( "( %p, 0x%08x, 0x%08x, %p, %p, %p ) stub\n", profile, intent, type, buffer, size, binary );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RegisterCMMA(machine: PCSTR, id: DWORD, dll: PCSTR) -> BOOL {
    WINE_FIXME!("( %p, %s, %p ) stub\n", machine, dbgstr_tag(id), dll);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RegisterCMMW(machine: PCWSTR, id: DWORD, dll: PCWSTR) -> BOOL {
    FIXME!("( %p, %s, %p ) stub\n", machine, dbgstr_tag(id), dll);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SelectCMM(mut id: DWORD) -> BOOL {
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        FIXME!("(%s) stub\n", dbgstr_tag(id));
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetColorProfileElementReference(
    profile: HPROFILE,
    r#type: TAGTYPE,
    r#ref: TAGTYPE,
) -> BOOL {
    // FIXME( "( %p, 0x%08x, 0x%08x ) stub\n", profile, type, ref );
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetColorProfileElementSize(
    profile: HPROFILE,
    r#type: TAGTYPE,
    size: DWORD,
) -> BOOL {
    // FIXME( "( %p, 0x%08x, 0x%08x ) stub\n", profile, type, size );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetStandardColorSpaceProfileA(
    machine: PCSTR,
    id: DWORD,
    profile: PSTR,
) -> BOOL {
    // FIXME( "( 0x%08x, %p ) stub\n", id, profile );
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetStandardColorSpaceProfileW(
    machine: PCWSTR,
    id: DWORD,
    profile: PWSTR,
) -> BOOL {
    // FIXME( "( 0x%08x, %p ) stub\n", id, profile );
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SpoolerCopyFileEvent(
    printer: LPWSTR,
    key: LPWSTR,
    event: DWORD,
) -> BOOL {
    // FIXME( "( %s, %s, 0x%08x ) stub\n", debugstr_w(printer), debugstr_w(key), event );
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn UnregisterCMMA(machine: PCSTR, id: DWORD) -> BOOL {
    WINE_FIXME!("( %p, %s ) stub\n", machine, dbgstr_tag(id));
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn UnregisterCMMW(machine: PCWSTR, id: DWORD) -> BOOL {
    WINE_FIXME!("( %p, %s ) stub\n", machine, dbgstr_tag(id));
    return (TRUE) as BOOL;
}
