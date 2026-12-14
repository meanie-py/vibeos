// crate-owned file-scope items of avifil32/api (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub uFlags: UINT,
    pub nStreams: INT,
    pub ppavis: *mut PAVISTREAM,
    pub ppOptions: *mut LPAVICOMPRESSOPTIONS,
    pub nCurrent: INT,
}

pub const MAX_FILTERS: usize = 30; /* 30 => 7kB */

#[repr(C)]
pub struct AVIFilter {
    pub szClsid: [WCHAR; 40],
    pub szExtensions: [WCHAR; MAX_FILTERS * 7],
}

#[repr(C)]
pub struct _SaveOpts {
    pub uFlags: UINT,
    pub nStreams: INT,
    pub ppavis: *mut PAVISTREAM,
    pub ppOptions: *mut LPAVICOMPRESSOPTIONS,
    pub nCurrent: INT,
}
