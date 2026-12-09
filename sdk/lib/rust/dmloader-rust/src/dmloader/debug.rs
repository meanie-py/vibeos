use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn IS_VALID_DMFORM(chunkID: FOURCC) -> BOOL {
    if (chunkID == DMUS_FOURCC_AUDIOPATH_FORM) || (chunkID == DMUS_FOURCC_BAND_FORM) || (chunkID == DMUS_FOURCC_CHORDMAP_FORM)
        || (chunkID == DMUS_FOURCC_CONTAINER_FORM) || (chunkID == FOURCC_DLS) || (chunkID == DMUS_FOURCC_SCRIPT_FORM)
        || (chunkID == DMUS_FOURCC_SEGMENT_FORM) || (chunkID == DMUS_FOURCC_STYLE_FORM) || (chunkID == DMUS_FOURCC_TOOLGRAPH_FORM)
        || (chunkID == DMUS_FOURCC_TRACK_FORM) || (chunkID == mmioFOURCC!('W' as i32, 'A' as i32, 'V' as i32, 'E' as i32)) {
        return (TRUE) as BOOL;
    } else {
        return (FALSE) as BOOL;
    }
}
#[no_mangle]
pub unsafe extern "C" fn resolve_STREAM_SEEK(flag: DWORD) -> *const ::core::ffi::c_char {
    match flag {
        STREAM_SEEK_SET => {
            return wine_dbg_sprintf(b"STREAM_SEEK_SET\0".as_ptr() as *const i8);
        }
        STREAM_SEEK_CUR => {
            return wine_dbg_sprintf(b"STREAM_SEEK_CUR\0".as_ptr() as *const i8);
        }
        STREAM_SEEK_END => {
            return wine_dbg_sprintf(b"STREAM_SEEK_END\0".as_ptr() as *const i8);
        }
        _ => {
            return wine_dbg_sprintf(b"()\0".as_ptr() as *const i8);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_DMUS_IO_CONTAINER_HEADER(
    mut pHeader: LPDMUS_IO_CONTAINER_HEADER,
) -> *const ::core::ffi::c_char {
    if !pHeader.is_null() {
        let mut buffer: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut ptr: *mut ::core::ffi::c_char = &raw mut buffer as *mut ::core::ffi::c_char;
        ptr = ptr.offset(sprintf(
            ptr,
            b"DMUS_IO_CONTAINER_HEADER (%p):\0" as *const u8 as *const ::core::ffi::c_char,
            pHeader,
        ) as isize);
        ptr = ptr.offset(sprintf(
            ptr,
            b"\n - dwFlags = %#lx%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*pHeader).dwFlags,
            if (*pHeader).dwFlags & DMUS_CONTAINER_NOLOADS as DWORD != 0 {
                b" (DMUS_CONTAINER_NOLOADS)\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        ) as isize);
        return wine_dbg_sprintf(
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut buffer as *mut ::core::ffi::c_char,
        );
    } else {
        return wine_dbg_sprintf(b"(NULL)\0" as *const u8 as *const ::core::ffi::c_char);
    };
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_DMUS_IO_CONTAINED_OBJECT_HEADER(pHeader: LPDMUS_IO_CONTAINED_OBJECT_HEADER) -> *const core::ffi::c_char {
    if !pHeader.is_null() {
        let mut buffer: [core::ffi::c_char; 1024] = [0 as core::ffi::c_char; 1024];
        let mut ptr: *mut core::ffi::c_char = core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char;

        ptr = ptr.offset(sprintf(ptr, b"DMUS_IO_CONTAINED_OBJECT_HEADER (%p):\0".as_ptr() as *const core::ffi::c_char, pHeader) as isize);
        ptr = ptr.offset(sprintf(ptr, b"\n - guidClassID = %s\0".as_ptr() as *const core::ffi::c_char,
            debugstr_dmguid(core::ptr::addr_of_mut!((*pHeader).guidClassID))) as isize);
        ptr = ptr.offset(sprintf(ptr, b"\n - dwFlags = %#lx%s\0".as_ptr() as *const core::ffi::c_char,
            (*pHeader).dwFlags,
            if ((*pHeader).dwFlags & DMUS_CONTAINED_OBJF_KEEP as DWORD) != 0 {
                b" (DMUS_CONTAINED_OBJF_KEEP)\0".as_ptr() as *const core::ffi::c_char
            } else {
                b"\0".as_ptr() as *const core::ffi::c_char
            }) as isize);
        ptr = ptr.offset(sprintf(ptr, b"\n - ckid = %s\0".as_ptr() as *const core::ffi::c_char,
            debugstr_fourcc((*pHeader).ckid as core::ffi::c_uint)) as isize);
        ptr = ptr.offset(sprintf(ptr, b"\n - fccType = %s\0".as_ptr() as *const core::ffi::c_char,
            debugstr_fourcc((*pHeader).fccType as core::ffi::c_uint)) as isize);

        return wine_dbg_sprintf(b"%s\0".as_ptr() as *const core::ffi::c_char,
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char);
    } else {
        return wine_dbg_sprintf(b"(NULL)\0".as_ptr() as *const core::ffi::c_char);
    }
}
