// crate-owned file-scope items of avifil32/tmpfile (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

#[repr(C)]
pub struct _ITmpFileImpl {
    pub IAVIFile_iface: IAVIFile,
    pub ref_: LONG,
    pub fInfo: AVIFILEINFOW,
    pub ppStreams: *mut PAVISTREAM,
}

pub type ITmpFileImpl = _ITmpFileImpl;
