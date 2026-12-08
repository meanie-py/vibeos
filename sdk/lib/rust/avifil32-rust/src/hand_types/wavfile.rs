// crate-owned file-scope items of avifil32/wavfile (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

pub const formtypeWAVE: u32 = 0x45564157;

pub const ckidWAVEFORMAT: u32 = 0x20746d66;

pub const ckidWAVEFACT: u32 = 0x74636166;

pub const ckidWAVEDATA: u32 = 0x61746164;

#[repr(C)]
pub struct SUNAUDIOHEADER {
    pub fccType: FOURCC,
    pub offset: DWORD,
    pub size: DWORD,
    pub encoding: INT,
    pub sampleRate: DWORD,
    pub channels: DWORD,
}

pub const AU_ENCODING_ULAW_8: i32 = 1;

pub const AU_ENCODING_PCM_8: i32 = 2;

pub const AU_ENCODING_PCM_16: i32 = 3;

pub const AU_ENCODING_PCM_24: i32 = 4;

pub const AU_ENCODING_PCM_32: i32 = 5;

pub const AU_ENCODING_FLOAT: i32 = 6;

pub const AU_ENCODING_DOUBLE: i32 = 7;

pub const AU_ENCODING_ADPCM_G721_32: i32 = 23;

pub const AU_ENCODING_ADPCM_G722: i32 = 24;

pub const AU_ENCODING_ADPCM_G723_24: i32 = 25;

pub const AU_ENCODING_ADPCM_G723_5: i32 = 26;

pub const AU_ENCODING_ALAW_8: i32 = 27;

#[repr(C)]
pub struct _IAVIFileImpl {
    pub IUnknown_inner: IUnknown,
    pub IAVIFile_iface: IAVIFile,
    pub IPersistFile_iface: IPersistFile,
    pub IAVIStream_iface: IAVIStream,
    pub outer_unk: *mut IUnknown,
    pub ref_: LONG,
    pub fInfo: AVIFILEINFOW,
    pub sInfo: AVISTREAMINFOW,
    pub lpFormat: LPWAVEFORMATEX,
    pub cbFormat: LONG,
    pub ckData: MMCKINFO,
    pub extra: EXTRACHUNKS,
    pub hmmio: HMMIO,
    pub szFileName: LPWSTR,
    pub uMode: UINT,
    pub fDirty: BOOL,
}

pub type IAVIFileImpl = _IAVIFileImpl;
