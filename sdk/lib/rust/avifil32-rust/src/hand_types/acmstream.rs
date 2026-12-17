// crate-owned file-scope items of avifil32/acmstream (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

#[repr(C)]
pub struct IAVIStreamImpl {
    pub IAVIStream_iface: IAVIStream,
    pub ref_: LONG,
    pub pStream: PAVISTREAM,
    pub sInfo: AVISTREAMINFOW,
    pub has: HACMSTREAM,
    pub lpInFormat: LPWAVEFORMATEX,
    pub cbInFormat: LONG,
    pub lpOutFormat: LPWAVEFORMATEX,
    pub cbOutFormat: LONG,
    pub acmStreamHdr: ACMSTREAMHEADER,
}
