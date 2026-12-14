// crate-owned file-scope items of avifil32/getframe (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

#[repr(C)]
pub struct IGetFrameImpl {
    pub IGetFrame_iface: IGetFrame,
    pub ref_: LONG,

    pub bFixedStream: BOOL,
    pub pStream: PAVISTREAM,

    pub lpInBuffer: LPVOID,
    pub cbInBuffer: LONG,
    pub lpInFormat: LPBITMAPINFOHEADER,
    pub cbInFormat: LONG,

    pub lCurrentFrame: LONG,
    pub lpOutFormat: LPBITMAPINFOHEADER,
    pub lpOutBuffer: LPVOID,

    pub hic: HIC,
    pub bResize: BOOL,
    pub x: DWORD,
    pub y: DWORD,
    pub dx: DWORD,
    pub dy: DWORD,

    pub bFormatChanges: BOOL,
    pub dwFormatChangeCount: DWORD,
    pub dwEditCount: DWORD,
}
