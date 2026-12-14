// crate-owned file-scope items of avifil32/editstream (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

#[repr(C)]
pub struct _EditStreamTable {
    pub pStream: PAVISTREAM,
    pub dwStart: DWORD,
    pub dwLength: DWORD,
}

pub type EditStreamTable = _EditStreamTable;

#[repr(C)]
pub struct _IAVIEditStreamImpl {
    pub IAVIEditStream_iface: IAVIEditStream,
    pub IAVIStream_iface: IAVIStream,
    pub ref_: LONG,
    pub sInfo: AVISTREAMINFOW,
    pub pStreams: *mut EditStreamTable,
    pub nStreams: DWORD,
    pub nTableSize: DWORD,
    pub bDecompress: BOOL,
    pub pCurStream: PAVISTREAM,
    pub pg: PGETFRAME,
    pub lpFrame: LPBITMAPINFOHEADER,
}

pub type IAVIEditStreamImpl = _IAVIEditStreamImpl;

pub type PIAVIEditStreamImpl = *mut IAVIEditStreamImpl;
