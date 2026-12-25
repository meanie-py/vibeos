use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type Pchunk_entry = *mut chunk_entry;

pub unsafe extern "C" fn stream_reset_chunk_data(stream: *mut IStream, chunk: *const chunk_entry) -> HRESULT {
    let mut offset: LARGE_INTEGER = core::mem::zeroed();
    offset.QuadPart = ((*chunk).offset.QuadPart
        + (core::mem::size_of::<FOURCC>() as LONGLONG) as u64
        + (core::mem::size_of::<DWORD>() as LONGLONG) as u64) as i64;
    if (*chunk).id == FOURCC_RIFF || (*chunk).id == FOURCC_LIST {
        offset.QuadPart += core::mem::size_of::<FOURCC>() as LONGLONG;
    }

    IStream_Seek(stream, offset, STREAM_SEEK_SET, core::ptr::null_mut())
}

pub unsafe extern "C" fn stream_reset_chunk_start(
    stream: *mut IStream,
    chunk: *const chunk_entry,
) -> HRESULT {
    let mut offset: LARGE_INTEGER = core::mem::zeroed();
    offset.QuadPart = (*chunk).offset.QuadPart as i64;

    IStream_Seek(stream, offset, STREAM_SEEK_SET, core::ptr::null_mut())
}
