use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn CreateFontPackage(
    src: *const u8,
    src_len: ULONG,
    dest: *mut *mut u8,
    dest_len: *mut ULONG,
    written: *mut ULONG,
    flags: u16,
    face_index: u16,
    format: u16,
    lang: u16,
    platform: u16,
    encoding: u16,
    keep_list: *const u16,
    keep_len: u16,
    allocproc: CFP_ALLOCPROC,
    reallocproc: CFP_REALLOCPROC,
    freeproc: CFP_FREEPROC,
    reserved: *mut core::ffi::c_void,
) -> ULONG {
    FIXME!("(%p %lu %p %p %p %#x %u %u %u %u %u %p %u %p %p %p %p): stub\n", src, src_len, dest, dest_len, written, flags, face_index, format, lang, platform, encoding, keep_list, keep_len, allocproc, reallocproc, freeproc, reserved);
    if format != (TTFCFP_SUBSET as u16) {
        return ERR_GENERIC;
    }

    *dest = (allocproc.unwrap_unchecked())(src_len as usize) as *mut u8;
    if (*dest).is_null() {
        return ERR_MEM;
    }

    memcpy(*dest as *mut core::ffi::c_void, src as *const core::ffi::c_void, src_len as usize);
    *dest_len = src_len;
    *written = src_len;

    return NO_ERROR;
}
