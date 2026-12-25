use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// No file-scope declarations to translate. `WINE_DEFAULT_DEBUG_CHANNEL(mscms)` is a debug-channel macro with no Rust counterpart, and the two functions are fn definitions that belong to the per-function pass.

#[no_mangle]
pub unsafe extern "system" fn CreateColorTransformA(
    space: LPLOGCOLORSPACEA,
    dest: HPROFILE,
    target: HPROFILE,
    flags: DWORD,
) -> HTRANSFORM {
    let mut spaceW: LOGCOLORSPACEW = core::mem::zeroed();
    let mut len: DWORD = 0;

    TRACE!("( %p, %p, %p, 0x%08x )\n", space, dest, target, flags);

    if space.is_null() || dest.is_null() {
        return core::ptr::null_mut();
    }

    memcpy(
        core::ptr::addr_of_mut!(spaceW) as *mut core::ffi::c_void,
        space as *const core::ffi::c_void,
        FIELD_OFFSET!(LOGCOLORSPACEA, lcsFilename) as usize,
    );
    spaceW.lcsSize = core::mem::size_of::<LOGCOLORSPACEW>() as DWORD;

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of!((*space).lcsFilename) as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    ) as DWORD;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of!((*space).lcsFilename) as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!(spaceW.lcsFilename) as LPWSTR,
        len as core::ffi::c_int,
    );

    return CreateColorTransformW(core::ptr::addr_of_mut!(spaceW), dest, target, flags);
}

#[no_mangle]
pub unsafe extern "system" fn CreateColorTransformW(
    space: LPLOGCOLORSPACEW,
    dest: HPROFILE,
    target: HPROFILE,
    flags: DWORD,
) -> HTRANSFORM {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn CreateMultiProfileTransform(
    profiles: PHPROFILE,
    nprofiles: DWORD,
    intents: PDWORD,
    nintents: DWORD,
    flags: DWORD,
    cmm: DWORD,
) -> HTRANSFORM {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn DeleteColorTransform(handle: HTRANSFORM) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TranslateBitmapBits(
    handle: HTRANSFORM,
    srcbits: PVOID,
    input: BMFORMAT,
    width: DWORD,
    height: DWORD,
    inputstride: DWORD,
    destbits: PVOID,
    output: BMFORMAT,
    outputstride: DWORD,
    callback: PBMCALLBACKFN,
    data: ULONG,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn TranslateColors(
    handle: HTRANSFORM,
    in_: PCOLOR,
    count: DWORD,
    input_type: COLORTYPE,
    out: PCOLOR,
    output_type: COLORTYPE,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    (FALSE as i32)
}
