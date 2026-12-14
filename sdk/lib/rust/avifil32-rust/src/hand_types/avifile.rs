// crate-owned file-scope items of avifil32/avifile (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

pub const COBJMACROS: () = ();

pub const IDX_PER_BLOCK: i32 = 2730;

pub type IAVIFileImpl = _IAVIFileImpl;

pub type PIAVIFileImpl = *mut _IAVIFileImpl;

#[repr(C)]
pub struct _IAVIStreamImpl {
    pub IAVIStream_iface: IAVIStream,
    pub ref_: LONG,
    pub paf: *mut IAVIFileImpl,
    pub nStream: DWORD,
    pub sInfo: AVISTREAMINFOW,
    pub lpFormat: LPVOID,
    pub cbFormat: DWORD,
    pub lpHandlerData: LPVOID,
    pub cbHandlerData: DWORD,
    pub extra: EXTRACHUNKS,
    pub lpBuffer: LPDWORD,
    pub cbBuffer: DWORD,
    pub dwCurrentFrame: DWORD,
    pub lLastFrame: LONG,
    pub idxFrames: *mut AVIINDEXENTRY,
    pub nIdxFrames: DWORD,
    pub idxFmtChanges: *mut AVIINDEXENTRY,
    pub nIdxFmtChanges: DWORD,
}

pub type IAVIStreamImpl = _IAVIStreamImpl;

pub type PIAVIStreamImpl = *mut _IAVIStreamImpl;

#[repr(C)]
pub struct _IAVIFileImpl {
    pub IUnknown_inner: IUnknown,
    pub IAVIFile_iface: IAVIFile,
    pub IPersistFile_iface: IPersistFile,
    pub outer_unk: *mut IUnknown,
    pub ref_: LONG,
    pub fInfo: AVIFILEINFOW,
    pub ppStreams: [*mut IAVIStreamImpl; MAX_AVISTREAMS as usize],
    pub fileextra: EXTRACHUNKS,
    pub dwMoviChunkPos: DWORD,
    pub dwIdxChunkPos: DWORD,
    pub dwNextFramePos: DWORD,
    pub dwInitialFrames: DWORD,
    pub ckLastRecord: MMCKINFO,
    pub idxRecords: *mut AVIINDEXENTRY,
    pub nIdxRecords: DWORD,
    pub cbIdxRecords: DWORD,
    pub hmmio: HMMIO,
    pub szFileName: LPWSTR,
    pub uMode: UINT,
    pub fDirty: BOOL,
}
