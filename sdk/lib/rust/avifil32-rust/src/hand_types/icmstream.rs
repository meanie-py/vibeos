// crate-owned file-scope items of avifil32/icmstream (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

pub const MAX_FRAMESIZE: i32 = 16 * 1024 * 1024;

pub const MAX_FRAMESIZE_DIFF: i32 = 512;

#[repr(C)]
pub struct _IAVIStreamImpl {
    pub IAVIStream_iface: IAVIStream,
    pub ref_: LONG,
    pub pStream: PAVISTREAM,
    pub sInfo: AVISTREAMINFOW,
    pub pg: PGETFRAME,
    pub hic: HIC,
    pub dwICMFlags: DWORD,
    pub lCurrent: LONG,
    pub lLastKey: LONG,
    pub lKeyFrameEvery: LONG,
    pub dwLastQuality: DWORD,
    pub dwBytesPerFrame: DWORD,
    pub dwUnusedBytes: DWORD,
    pub lpbiCur: LPBITMAPINFOHEADER,
    pub lpCur: LPBYTE,
    pub lpbiPrev: LPBITMAPINFOHEADER,
    pub lpPrev: LPBYTE,
    pub lpbiOutput: LPBITMAPINFOHEADER,
    pub cbOutput: LONG,
    pub lpbiInput: LPBITMAPINFOHEADER,
    pub cbInput: LONG,
}

pub type IAVIStreamImpl = _IAVIStreamImpl;

pub type PIAVIStreamImpl = *mut _IAVIStreamImpl;
