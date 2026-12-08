use crate::avifil32::factory::AVIFILE_BasenameW;
use crate::avifil32::extrachunk::FindChunkAndKeepExtras;
use crate::avifil32::extrachunk::ReadExtraChunk;
use crate::avifil32::extrachunk::WriteExtraChunk;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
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
unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut IAVIFileImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IAVIFileImpl, IUnknown_inner)) as *mut IAVIFileImpl
}

unsafe extern "system" fn IUnknown_fnQueryInterface(iface: *mut IUnknown, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IUnknown(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ret_iface = &raw mut (*This).IUnknown_inner as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IAVIFile, riid) != false {
        *ret_iface = &raw mut (*This).IAVIFile_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IAVIStream, riid) != false {
        *ret_iface = &raw mut (*This).IAVIStream_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersistFile, riid) != false {
        *ret_iface = &raw mut (*This).IPersistFile_iface as *mut core::ffi::c_void;
    } else {
        WARN!(
            b"(%p)->(%s %p)\n\0".as_ptr() as PCHAR,
            This,
            debugstr_guid(riid),
            ret_iface,
        );
        *ret_iface = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(&raw mut (*This).IUnknown_inner);
    return S_OK;
}

unsafe extern "system" fn IUnknown_fnAddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IUnknown(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    ref_
}
unsafe extern "system" fn IUnknown_fnRelease(iface: *mut IUnknown) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IUnknown(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        if (*This).fDirty != 0 {
            AVIFILE_SaveFile(This);
        }
        free((*This).lpFormat as *mut ::core::ffi::c_void);
        (*This).lpFormat = core::ptr::null_mut();
        (*This).cbFormat = 0 as LONG;
        free((*This).extra.lp as *mut ::core::ffi::c_void);
        (*This).extra.lp = core::ptr::null_mut() as LPVOID;
        (*This).extra.cb = 0 as DWORD;
        free((*This).szFileName as *mut ::core::ffi::c_void);
        (*This).szFileName = core::ptr::null_mut();
        if !(*This).hmmio.is_null() {
            mmioClose((*This).hmmio, 0 as UINT);
            (*This).hmmio = core::ptr::null_mut();
        }
        free(This as *mut ::core::ffi::c_void);
    }

    ref_0
}
unsafe extern "C" fn impl_from_IAVIFile(iface: *mut IAVIFile) -> *mut IAVIFileImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IAVIFileImpl, IAVIFile_iface)) as *mut IAVIFileImpl
}

unsafe extern "system" fn IAVIFile_fnQueryInterface(iface: *mut IAVIFile, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    return IUnknown_QueryInterface((*This).outer_unk, riid, ret_iface);
}

unsafe extern "system" fn IAVIFile_fnAddRef(iface: *mut IAVIFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    IUnknown_AddRef((*This).outer_unk)
}
unsafe extern "system" fn IAVIFile_fnRelease(iface: *mut IAVIFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn IAVIFile_fnInfo(iface: *mut IAVIFile, afi: *mut AVIFILEINFOW, size: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    if afi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    (*This).fInfo.dwFlags = 0;
    (*This).fInfo.dwCaps = (AVIFILECAPS_CANREAD | AVIFILECAPS_CANWRITE) as DWORD;
    if !(*This).lpFormat.is_null() {
        assert!((*This).sInfo.dwScale != 0);

        (*This).fInfo.dwStreams = 1;
        (*This).fInfo.dwScale = (*This).sInfo.dwScale;
        (*This).fInfo.dwRate = (*This).sInfo.dwRate;
        (*This).fInfo.dwLength = (*This).sInfo.dwLength;
        (*This).fInfo.dwSuggestedBufferSize = (*This).ckData.cksize;
        (*This).fInfo.dwMaxBytesPerSec = MulDiv(
            (*This).sInfo.dwSampleSize as i32,
            (*This).sInfo.dwRate as i32,
            (*This).sInfo.dwScale as i32,
        ) as DWORD;
    }

    memcpy(
        afi as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).fInfo) as *const core::ffi::c_void,
        min(size as DWORD as usize, core::mem::size_of::<AVIFILEINFOW>()),
    );

    if (size as DWORD as usize) < core::mem::size_of::<AVIFILEINFOW>() {
        return AVIERR_BUFFERTOOSMALL;
    }
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IAVIFile_fnGetStream(iface: *mut IAVIFile, avis: *mut *mut IAVIStream, fccType: DWORD, lParam: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    if avis.is_null() {
        return AVIERR_BADPARAM;
    }

    *avis = core::ptr::null_mut();

    if lParam != 0 || (*This).fInfo.dwStreams == 0 {
        return AVIERR_NODATA;
    }
    if fccType != 0 && fccType != streamtypeAUDIO {
        return AVIERR_NODATA;
    }

    *avis = core::ptr::addr_of_mut!((*This).IAVIStream_iface);
    IAVIStream_AddRef(*avis);

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIFile_fnCreateStream(iface: *mut IAVIFile, avis: *mut *mut IAVIStream, asi: *mut AVISTREAMINFOW) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    if avis.is_null() || asi.is_null() {
        return AVIERR_BADPARAM;
    }

    *avis = core::ptr::null_mut();

    if (*This).fInfo.dwStreams != 0 || !(*This).lpFormat.is_null() {
        return AVIERR_UNSUPPORTED;
    }
    if (*asi).fccType != streamtypeAUDIO {
        return AVIERR_UNSUPPORTED;
    }

    if ((*This).uMode & MMIO_RWMODE) == 0 {
        return AVIERR_READONLY;
    }

    (*This).cbFormat = 0;
    (*This).lpFormat = core::ptr::null_mut();

    memcpy(
        core::ptr::addr_of_mut!((*This).sInfo) as *mut core::ffi::c_void,
        asi as *const core::ffi::c_void,
        core::mem::size_of::<AVISTREAMINFOW>() as size_t,
    );

    (*This).sInfo.fccHandler = 0;
    (*This).sInfo.dwFlags = 0;
    (*This).sInfo.dwCaps = AVIFILECAPS_CANREAD | AVIFILECAPS_CANWRITE;
    (*This).sInfo.dwStart = 0;
    (*This).sInfo.dwInitialFrames = 0;
    (*This).sInfo.dwFormatChangeCount = 0;
    SetRectEmpty(core::ptr::addr_of_mut!((*This).sInfo.rcFrame));

    (*This).fInfo.dwStreams = 1;
    (*This).fInfo.dwScale = (*This).sInfo.dwScale;
    (*This).fInfo.dwRate = (*This).sInfo.dwRate;
    (*This).fInfo.dwLength = (*This).sInfo.dwLength;

    (*This).ckData.dwDataOffset = 0;
    (*This).ckData.cksize = 0;

    *avis = core::ptr::addr_of_mut!((*This).IAVIStream_iface);
    IAVIStream_AddRef(*avis);

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIFile_fnWriteData(iface: *mut IAVIFile, ckid: DWORD, lpData: *mut core::ffi::c_void, size: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    if lpData.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    if ((*This).uMode & MMIO_RWMODE as UINT) == 0 as UINT {
        return AVIERR_READONLY;
    }

    (*This).fDirty = TRUE as BOOL;

    return WriteExtraChunk(
        core::ptr::addr_of_mut!((*This).extra),
        ckid as FOURCC,
        lpData as LPCVOID,
        size,
    );
}

unsafe extern "system" fn IAVIFile_fnReadData(iface: *mut IAVIFile, ckid: DWORD, lpData: *mut core::ffi::c_void, size: *mut LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    return ReadExtraChunk(core::ptr::addr_of_mut!((*This).extra), ckid as FOURCC, lpData as LPVOID, size as LPLONG);
}
unsafe extern "system" fn IAVIFile_fnEndRecord(iface: *mut IAVIFile) -> HRESULT {
    // TRACE("(%p)\n",iface);
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IAVIFile_fnDeleteStream(iface: *mut IAVIFile, fccType: DWORD, lParam: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    if lParam < 0 as LONG {
        return AVIERR_BADPARAM as HRESULT;
    }

    if lParam != 0 as LONG
        || (*This).fInfo.dwStreams == 0 as DWORD
        || (fccType != 0 as DWORD && fccType != streamtypeAUDIO)
    {
        return AVIERR_NODATA as HRESULT;
    }

    if (*This).uMode & MMIO_RWMODE as UINT == 0 as UINT {
        return AVIERR_READONLY as HRESULT;
    }

    free((*This).lpFormat as *mut core::ffi::c_void);
    (*This).lpFormat = core::ptr::null_mut();
    (*This).cbFormat = 0 as LONG;

    (*This).ckData.dwDataOffset = 0 as DWORD;
    (*This).ckData.cksize = 0 as DWORD;

    (*This).sInfo.dwScale = 0 as DWORD;
    (*This).sInfo.dwRate = 0 as DWORD;
    (*This).sInfo.dwLength = 0 as DWORD;
    (*This).sInfo.dwSuggestedBufferSize = 0 as DWORD;

    (*This).fInfo.dwStreams = 0 as DWORD;
    (*This).fInfo.dwEditCount = (*This).fInfo.dwEditCount.wrapping_add(1);

    (*This).fDirty = TRUE as BOOL;

    return AVIERR_OK as HRESULT;
}
unsafe extern "C" fn impl_from_IPersistFile(iface: *mut IPersistFile) -> *mut IAVIFileImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(IAVIFileImpl, IPersistFile_iface)) as *mut IAVIFileImpl
}

unsafe extern "system" fn IPersistFile_fnQueryInterface(iface: *mut IPersistFile, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);

    IUnknown_QueryInterface((*This).outer_unk, riid, ret_iface)
}
unsafe extern "system" fn IPersistFile_fnAddRef(iface: *mut IPersistFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);

    return IUnknown_AddRef((*This).outer_unk);
}
unsafe extern "system" fn IPersistFile_fnRelease(iface: *mut IPersistFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);

    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn IPersistFile_fnGetClassID(iface: *mut IPersistFile, pClassID: LPCLSID) -> HRESULT {
    if pClassID.is_null() {
        return AVIERR_BADPARAM;
    }
    *pClassID = CLSID_WAVFile;
    return AVIERR_OK as HRESULT;
}

unsafe extern "system" fn IPersistFile_fnIsDirty(iface: *mut IPersistFile) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    return if (*This).fDirty != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn IPersistFile_fnLoad(iface: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    let mut wszStreamFmt: [WCHAR; 50] = [0; 50];
    let mut len: INT;

    if pszFileName.is_null() {
        return AVIERR_BADPARAM as HRESULT;
    }

    if !(*This).hmmio.is_null() {
        return AVIERR_ERROR as HRESULT;
    }

    (*This).uMode = dwMode as UINT;

    len = (lstrlenW(pszFileName as LPCWSTR) + 1 as INT) as INT;
    (*This).szFileName = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    if (*This).szFileName.is_null() {
        return AVIERR_MEMORY as HRESULT;
    }
    lstrcpyW((*This).szFileName, pszFileName as LPCWSTR);

    (*This).hmmio = mmioOpenW(
        (*This).szFileName,
        core::ptr::null_mut(),
        MMIO_ALLOCBUF as DWORD | dwMode,
    );
    if (*This).hmmio.is_null() {
        let mut szFileName: LPSTR = core::ptr::null_mut();
        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*This).szFileName as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::null_mut(),
            0 as ::core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as INT;
        szFileName = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<CHAR>() as usize),
        ) as LPSTR;
        if szFileName.is_null() {
            return AVIERR_MEMORY as HRESULT;
        }

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*This).szFileName as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            szFileName,
            len as ::core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        );

        (*This).hmmio = mmioOpenA(
            szFileName,
            core::ptr::null_mut(),
            MMIO_ALLOCBUF as DWORD | dwMode,
        );
        free(szFileName as *mut ::core::ffi::c_void);
        if (*This).hmmio.is_null() {
            return AVIERR_FILEOPEN as HRESULT;
        }
    }

    memset(
        &raw mut (*This).fInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<AVIFILEINFOW>(),
    );
    memset(
        &raw mut (*This).sInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<AVISTREAMINFOW>(),
    );

    LoadStringW(
        AVIFILE_hModule as HINSTANCE,
        IDS_WAVEFILETYPE as UINT,
        (&raw mut (*This).fInfo.szFileType) as LPWSTR,
        ARRAY_SIZE!((*This).fInfo.szFileType) as ::core::ffi::c_int,
    );
    if LoadStringW(
        AVIFILE_hModule as HINSTANCE,
        IDS_WAVESTREAMFORMAT as UINT,
        wszStreamFmt.as_mut_ptr(),
        ARRAY_SIZE!(wszStreamFmt) as ::core::ffi::c_int,
    ) > 0 as ::core::ffi::c_int
    {
        wsprintfW(
            &raw mut (*This).sInfo.szName as LPWSTR,
            wszStreamFmt.as_mut_ptr() as LPCWSTR,
            AVIFILE_BasenameW((*This).szFileName as LPCWSTR),
        );
    }

    if dwMode & OF_CREATE as DWORD != 0 {
        return AVIERR_OK as HRESULT;
    } else {
        return AVIFILE_LoadFile(This);
    }
}
unsafe extern "system" fn IPersistFile_fnSave(
    iface: *mut IPersistFile,
    pszFileName: LPCOLESTR,
    fRemember: BOOL,
) -> HRESULT {
    // TRACE("(%p,%s,%d)\n", iface, debugstr_w(pszFileName), fRemember);
    (AVIERR_OK as LONG)
}
unsafe extern "system" fn IPersistFile_fnSaveCompleted(
    iface: *mut IPersistFile,
    pszFileName: LPCOLESTR,
) -> HRESULT {
    // TRACE("(%p,%s)\n", iface, debugstr_w(pszFileName));
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IPersistFile_fnGetCurFile(iface: *mut IPersistFile, ppszFileName: *mut LPOLESTR) -> HRESULT {
    let mut This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);

    if ppszFileName.is_null() {
        return AVIERR_BADPARAM;
    }

    *ppszFileName = core::ptr::null_mut();

    if !(*This).szFileName.is_null() {
        let mut len: core::ffi::c_int = lstrlenW((*This).szFileName as LPCWSTR) + 1;

        *ppszFileName = CoTaskMemAlloc((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPOLESTR;
        if (*ppszFileName).is_null() {
            return AVIERR_MEMORY;
        }

        lstrcpyW(*ppszFileName, (*This).szFileName as LPCWSTR);
    }

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn impl_from_IAVIStream(iface: *mut IAVIStream) -> *mut IAVIFileImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IAVIFileImpl, IAVIStream_iface)) as *mut IAVIFileImpl
}

unsafe extern "system" fn IAVIStream_fnQueryInterface(iface: *mut IAVIStream, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    return IUnknown_QueryInterface((*This).outer_unk, riid, ret_iface);
}
unsafe extern "system" fn IAVIStream_fnAddRef(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    IUnknown_AddRef((*This).outer_unk)
}
unsafe extern "system" fn IAVIStream_fnRelease(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    return IUnknown_Release((*This).outer_unk);
}
unsafe extern "system" fn IAVIStream_fnCreate(
    iface: *mut IAVIStream,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> HRESULT {
    // TRACE("(%p,0x%08IX,0x%08IX)\n", iface, lParam1, lParam2);
    AVIERR_UNSUPPORTED
}

unsafe extern "system" fn IAVIStream_fnInfo(iface: *mut IAVIStream, psi: *mut AVISTREAMINFOW, size: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if psi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    memcpy(
        psi as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).sInfo) as *const core::ffi::c_void,
        min(size as DWORD, core::mem::size_of::<AVISTREAMINFOW>() as DWORD) as usize,
    );

    if (size as DWORD) < core::mem::size_of::<AVISTREAMINFOW>() as DWORD {
        return AVIERR_BUFFERTOOSMALL;
    }
    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIStream_fnFindSample(iface: *mut IAVIStream, mut pos: LONG, mut flags: LONG) -> LONG {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if (*This).lpFormat.is_null() {
        return -(1) as LONG;
    }

    if flags & (FIND_INDEX as LONG) != 0 {
        return -(1) as LONG;
    }

    if flags & (FIND_FROM_START as LONG) != 0 {
        pos = (*This).sInfo.dwStart as LONG;
        flags &= (!(FIND_FROM_START | FIND_PREV)) as i32;
        flags |= (FIND_NEXT as LONG);
    }

    if flags & (FIND_FORMAT as LONG) != 0 {
        if (flags & (FIND_NEXT as LONG) != 0) && pos > 0 {
            pos = -(1) as LONG;
        } else {
            pos = 0 as LONG;
        }
    }

    if (flags & (FIND_RET as LONG)) == (FIND_LENGTH as LONG)
        || (flags & (FIND_RET as LONG)) == (FIND_SIZE as LONG)
    {
        return (*This).sInfo.dwSampleSize as LONG;
    }
    if (flags & (FIND_RET as LONG)) == (FIND_OFFSET as LONG) {
        return (*This)
            .ckData
            .dwDataOffset
            .wrapping_add((pos as DWORD).wrapping_mul((*This).sInfo.dwSampleSize))
            as LONG;
    }

    pos
}

unsafe extern "system" fn IAVIStream_fnReadFormat(iface: *mut IAVIStream, pos: LONG, format: *mut core::ffi::c_void, formatsize: *mut LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if formatsize.is_null() {
        return AVIERR_BADPARAM;
    }

    if format.is_null() || *formatsize <= 0 {
        *formatsize = (*This).cbFormat;

        return (AVIERR_OK as LONG);
    }

    memcpy(format, (*This).lpFormat as *const core::ffi::c_void, min(*formatsize, (*This).cbFormat) as size_t);
    if *formatsize < (*This).cbFormat {
        *formatsize = (*This).cbFormat;
        return AVIERR_BUFFERTOOSMALL;
    }

    *formatsize = (*This).cbFormat;
    return AVIERR_OK;
}

unsafe extern "system" fn IAVIStream_fnSetFormat(iface: *mut IAVIStream, pos: LONG, format: *mut ::core::ffi::c_void, formatsize: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if format.is_null() || (formatsize as usize) <= ::core::mem::size_of::<PCMWAVEFORMAT>() {
        return AVIERR_BADPARAM;
    }

    if !(*This).lpFormat.is_null() {
        if formatsize != (*This).cbFormat
            || memcmp(format as *const ::core::ffi::c_void, (*This).lpFormat as *const ::core::ffi::c_void, formatsize as usize) != 0
        {
            return AVIERR_UNSUPPORTED;
        }
        return (AVIERR_OK as LONG);
    }

    if pos != 0 {
        return AVIERR_UNSUPPORTED;
    }

    if ((*This).uMode & MMIO_RWMODE) == 0 {
        return AVIERR_READONLY;
    }

    (*This).lpFormat = malloc(formatsize as usize) as LPWAVEFORMATEX;
    if (*This).lpFormat.is_null() {
        return AVIERR_MEMORY;
    }

    (*This).cbFormat = formatsize;
    memcpy((*This).lpFormat as *mut ::core::ffi::c_void, format as *const ::core::ffi::c_void, formatsize as usize);

    (*This).ckData.dwDataOffset = ((formatsize as usize).wrapping_add(
        (7 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()),
    )) as DWORD;
    (*This).ckData.cksize = 0 as DWORD;

    if (*(*This).lpFormat).wFormatTag as ::core::ffi::c_int != WAVE_FORMAT_PCM as ::core::ffi::c_int {
        (*This).ckData.dwDataOffset = ((*This).ckData.dwDataOffset as usize).wrapping_add(
            (3 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()),
        ) as DWORD;
    }

    (*This).sInfo.dwSampleSize = (*(*This).lpFormat).nBlockAlign as DWORD;
    (*This).sInfo.dwScale = (*(*This).lpFormat).nBlockAlign as DWORD;
    (*This).sInfo.dwRate = (*(*This).lpFormat).nAvgBytesPerSec;
    (*This).sInfo.dwLength = 0 as DWORD;
    (*This).sInfo.dwSuggestedBufferSize = 0 as DWORD;

    return AVIERR_OK;
}

unsafe extern "system" fn IAVIStream_fnRead(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG, buffer: *mut core::ffi::c_void, mut buffersize: LONG, bytesread: *mut LONG, samplesread: *mut LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if !bytesread.is_null() {
        *bytesread = 0;
    }
    if !samplesread.is_null() {
        *samplesread = 0;
    }

    if start < 0 || (start as DWORD) > (*This).sInfo.dwLength {
        return (AVIERR_OK) as HRESULT;
    }

    if samples < 0 {
        samples = 0;
    }
    if buffersize > 0 {
        if samples > 0 {
            samples = min(
                samples as DWORD,
                (buffersize as DWORD).wrapping_div((*This).sInfo.dwSampleSize),
            ) as LONG;
        } else {
            samples = (buffersize as DWORD).wrapping_div((*This).sInfo.dwSampleSize) as LONG;
        }
    }

    if (start.wrapping_add(samples) as DWORD) > (*This).sInfo.dwLength {
        samples = (*This).sInfo.dwLength.wrapping_sub(start as DWORD) as LONG;
    }

    if buffer.is_null() || buffersize <= 0 {
        if bytesread.is_null() && samplesread.is_null() {
            return AVIERR_BADPARAM;
        }
        if !bytesread.is_null() {
            *bytesread = (samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) as LONG;
        }
        if !samplesread.is_null() {
            *samplesread = samples;
        }
        return (AVIERR_OK as LONG);
    }

    if samples == 0 {
        return AVIERR_OK;
    }

    if (buffersize as DWORD) < (*This).sInfo.dwSampleSize {
        return AVIERR_BUFFERTOOSMALL;
    }

    buffersize = (samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) as LONG;

    if mmioSeek(
        (*This).hmmio,
        (*This).ckData.dwDataOffset.wrapping_add((start as DWORD).wrapping_mul((*This).sInfo.dwSampleSize)) as LONG,
        (SEEK_SET as LONG),
    ) == -1
    {
        return AVIERR_FILEREAD;
    }
    if mmioRead((*This).hmmio, buffer as HPSTR, buffersize) != buffersize {
        return AVIERR_FILEREAD;
    }

    if !bytesread.is_null() {
        *bytesread = buffersize;
    }
    if !samplesread.is_null() {
        *samplesread = samples;
    }

    return AVIERR_OK;
}

unsafe extern "system" fn IAVIStream_fnWrite(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG, buffer: *mut ::core::ffi::c_void, mut buffersize: LONG, flags: DWORD, sampwritten: *mut LONG, byteswritten: *mut LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if !sampwritten.is_null() {
        *sampwritten = 0;
    }
    if !byteswritten.is_null() {
        *byteswritten = 0;
    }

    if buffer.is_null() && (buffersize > 0 || samples > 0) {
        return AVIERR_BADPARAM;
    }

    if ((*This).uMode & (MMIO_RWMODE as UINT)) == (0 as UINT) {
        return AVIERR_READONLY;
    }

    if start < 0 {
        start = (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) as LONG;
    }

    if ((buffersize as DWORD) & !((*This).sInfo.dwSampleSize.wrapping_sub(1 as DWORD))) != 0 {
        return AVIERR_BADSIZE;
    }

    if !buffer.is_null() && buffersize > 0 {
        (*This).fDirty = (TRUE as i32);

        if mmioSeek(
            (*This).hmmio,
            (*This).ckData.dwDataOffset.wrapping_add((start as DWORD).wrapping_mul((*This).sInfo.dwSampleSize)) as LONG,
            (SEEK_SET as LONG),
        ) == (-1 as LONG)
        {
            return AVIERR_FILEWRITE;
        }
        if mmioWrite(
            (*This).hmmio,
            buffer as *const ::core::ffi::c_char,
            buffersize,
        ) != buffersize
        {
            return AVIERR_FILEWRITE;
        }

        (*This).sInfo.dwLength = max(
            (*This).sInfo.dwLength,
            (start as DWORD).wrapping_add(samples as DWORD),
        );
        (*This).ckData.cksize = max(
            (*This).ckData.cksize,
            (start as DWORD)
                .wrapping_mul((*This).sInfo.dwSampleSize)
                .wrapping_add(buffersize as DWORD),
        );

        if !sampwritten.is_null() {
            *sampwritten = samples;
        }
        if !byteswritten.is_null() {
            *byteswritten = buffersize;
        }
    }

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIStream_fnDelete(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG) -> HRESULT {
    let mut This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    if start < 0 || samples < 0 {
        return AVIERR_BADPARAM;
    }

    if ((start.wrapping_add(samples)) as DWORD) < (*This).sInfo.dwStart {
        return AVIERR_OK as HRESULT;
    }

    if (start as DWORD) > (*This).sInfo.dwLength {
        return AVIERR_OK as HRESULT;
    }

    if ((*This).uMode & (MMIO_RWMODE as UINT)) == (0 as UINT) {
        return AVIERR_READONLY;
    }

    if ((start.wrapping_add(samples)) as DWORD) >= (*This).sInfo.dwLength {
        samples = (*This).sInfo.dwLength.wrapping_sub(start as DWORD) as LONG;
        (*This).sInfo.dwLength = (*This).sInfo.dwLength.wrapping_sub(samples as DWORD);
        (*This).ckData.cksize = (*This)
            .ckData
            .cksize
            .wrapping_sub((samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize));
    } else if (start as DWORD) <= (*This).sInfo.dwStart {
        samples = (*This).sInfo.dwStart.wrapping_sub(start as DWORD) as LONG;
        start = (*This).sInfo.dwStart as LONG;
        (*This).ckData.dwDataOffset = (*This)
            .ckData
            .dwDataOffset
            .wrapping_add((samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize));
        (*This).ckData.cksize = (*This)
            .ckData
            .cksize
            .wrapping_sub((samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize));
    } else {
        return AVIERR_UNSUPPORTED;
    }

    (*This).fDirty = TRUE as BOOL;

    return AVIERR_OK as HRESULT;
}

unsafe extern "system" fn IAVIStream_fnReadData(iface: *mut IAVIStream, fcc: DWORD, lp: *mut core::ffi::c_void, lpread: *mut LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    IAVIFile_ReadData(&raw mut (*This).IAVIFile_iface, fcc, lp, lpread)
}

unsafe extern "system" fn IAVIStream_fnWriteData(iface: *mut IAVIStream, fcc: DWORD, lp: *mut core::ffi::c_void, size: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIStream(iface);

    return IAVIFile_WriteData(core::ptr::addr_of_mut!((*This).IAVIFile_iface), fcc, lp, size);
}
unsafe extern "system" fn IAVIStream_fnSetInfo(
    iface: *mut IAVIStream,
    info: LPAVISTREAMINFOW,
    infolen: LONG,
) -> HRESULT {
    // FIXME("(%p,%p,%ld): stub\n", iface, info, infolen);
    E_FAIL
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_CreateWAVFile(outer_unk: *mut IUnknown, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut pfile: *mut IAVIFileImpl;
    let mut hr: HRESULT;

    *ret_iface = core::ptr::null_mut();

    pfile = calloc(1, (core::mem::size_of::<IAVIFileImpl>()) as _) as *mut IAVIFileImpl;
    if pfile.is_null() {
        return AVIERR_MEMORY;
    }

    (*pfile).IUnknown_inner.lpVtbl = &raw const unk_vtbl;
    (*pfile).IAVIFile_iface.lpVtbl = &raw const iwavft as *const IAVIFileVtbl;
    (*pfile).IPersistFile_iface.lpVtbl = &raw const iwavpft as *const IPersistFileVtbl;
    (*pfile).IAVIStream_iface.lpVtbl = &raw const iwavst as *const IAVIStreamVtbl;
    (*pfile).ref_ = 1;
    if !outer_unk.is_null() {
        (*pfile).outer_unk = outer_unk;
    } else {
        (*pfile).outer_unk = &raw mut (*pfile).IUnknown_inner;
    }

    hr = IUnknown_QueryInterface(&raw mut (*pfile).IUnknown_inner, riid, ret_iface);
    IUnknown_Release(&raw mut (*pfile).IUnknown_inner);

    return hr;
}
unsafe extern "C" fn AVIFILE_LoadFile(This: *mut IAVIFileImpl) -> HRESULT {
    let mut ckRIFF: MMCKINFO = _MMCKINFO {
        ckid: 0,
        cksize: 0,
        fccType: 0,
        dwDataOffset: 0,
        dwFlags: 0,
    };
    let mut ck: MMCKINFO = _MMCKINFO {
        ckid: 0,
        cksize: 0,
        fccType: 0,
        dwDataOffset: 0,
        dwFlags: 0,
    };
    (*This).sInfo.dwLength = 0;
    (*This).fDirty = FALSE;
    ckRIFF.fccType = 0;
    if mmioDescend(
        (*This).hmmio,
        &raw mut ckRIFF,
        core::ptr::null_mut(),
        MMIO_FINDRIFF,
    ) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIFILE_LoadSunFile(This);
    }
    if ckRIFF.fccType != formtypeWAVE {
        return AVIERR_BADFORMAT;
    }
    ck.ckid = ckidWAVEFORMAT as FOURCC;
    if FindChunkAndKeepExtras(
        &raw mut (*This).extra,
        (*This).hmmio,
        &raw mut ck,
        &raw mut ckRIFF,
        MMIO_FINDCHUNK,
    ) != S_OK
    {
        return AVIERR_FILEREAD;
    }
    (*This).lpFormat = malloc(ck.cksize as size_t) as LPWAVEFORMATEX;
    if (*This).lpFormat.is_null() {
        return AVIERR_FILEREAD;
    }
    (*This).cbFormat = ck.cksize as LONG;
    if mmioRead((*This).hmmio, (*This).lpFormat as HPSTR, ck.cksize as LONG) as DWORD
        != ck.cksize
    {
        return AVIERR_FILEREAD;
    }
    if mmioAscend((*This).hmmio, &raw mut ck, 0) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEREAD;
    }
    (*This).ckData.ckid = ckidWAVEDATA as FOURCC;
    if FindChunkAndKeepExtras(
        &raw mut (*This).extra,
        (*This).hmmio,
        &raw mut (*This).ckData,
        &raw mut ckRIFF,
        MMIO_FINDCHUNK,
    ) != S_OK
    {
        return AVIERR_FILEREAD;
    }
    memset(
        &raw mut (*This).sInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<AVISTREAMINFOW>() as size_t,
    );
    (*This).sInfo.fccType = streamtypeAUDIO;
    (*This).sInfo.dwRate = (*(*This).lpFormat).nAvgBytesPerSec;
    (*This).sInfo.dwScale = (*(*This).lpFormat).nBlockAlign as DWORD;
    (*This).sInfo.dwSampleSize = (*This).sInfo.dwScale;
    (*This).sInfo.dwLength = (*This)
        .ckData
        .cksize
        .wrapping_div((*(*This).lpFormat).nBlockAlign as DWORD);
    (*This).sInfo.dwSuggestedBufferSize = (*This).ckData.cksize;
    (*This).fInfo.dwStreams = 1;
    if mmioAscend((*This).hmmio, &raw mut (*This).ckData, 0)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        WARN!(b": file seems to be truncated!\n\0".as_ptr() as PCHAR);
        (*This).ckData.cksize = (mmioSeek(
            (*This).hmmio,
            0,
            (SEEK_END as LONG),
        ) as DWORD)
            .wrapping_sub((*This).ckData.dwDataOffset);
        (*This).sInfo.dwLength = (*This)
            .ckData
            .cksize
            .wrapping_div((*(*This).lpFormat).nBlockAlign as DWORD);
        (*This).sInfo.dwSuggestedBufferSize = (*This).ckData.cksize;
    }
    FindChunkAndKeepExtras(
        &raw mut (*This).extra,
        (*This).hmmio,
        &raw mut ck,
        &raw mut ckRIFF,
        0,
    );
    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_LoadSunFile(This: *mut IAVIFileImpl) -> HRESULT {
    let mut auhdr: SUNAUDIOHEADER = core::mem::zeroed();

    mmioSeek((*This).hmmio, 0, (SEEK_SET as LONG));
    if mmioRead(
        (*This).hmmio,
        &mut auhdr as *mut SUNAUDIOHEADER as HPSTR,
        core::mem::size_of::<SUNAUDIOHEADER>() as LONG,
    ) as usize != core::mem::size_of::<SUNAUDIOHEADER>() {
        return AVIERR_FILEREAD;
    }

    if auhdr.fccType == 0x0064732E {
        (*This).ckData.dwDataOffset = LE2H_DWORD(auhdr.offset);
        (*This).ckData.cksize = LE2H_DWORD(auhdr.size);

        auhdr.encoding = LE2H_DWORD(auhdr.encoding as DWORD) as INT;
        auhdr.sampleRate = LE2H_DWORD(auhdr.sampleRate);
        auhdr.channels = LE2H_DWORD(auhdr.channels);
    } else if auhdr.fccType == mmioFOURCC('.', 's', 'n', 'd') {
        (*This).ckData.dwDataOffset = BE2H_DWORD(auhdr.offset);
        (*This).ckData.cksize = BE2H_DWORD(auhdr.size);

        auhdr.encoding = BE2H_DWORD(auhdr.encoding as DWORD) as INT;
        auhdr.sampleRate = BE2H_DWORD(auhdr.sampleRate);
        auhdr.channels = BE2H_DWORD(auhdr.channels);
    } else {
        return AVIERR_FILEREAD;
    }

    if auhdr.channels < 1 {
        return AVIERR_BADFORMAT;
    }

    match auhdr.encoding {
        AU_ENCODING_ADPCM_G721_32 => {
            (*This).cbFormat = core::mem::size_of::<G721_ADPCMWAVEFORMAT>() as LONG;
        }
        AU_ENCODING_ADPCM_G723_24 => {
            (*This).cbFormat = core::mem::size_of::<G723_ADPCMWAVEFORMAT>() as LONG;
        }
        AU_ENCODING_ADPCM_G722 | AU_ENCODING_ADPCM_G723_5 => {
            WARN!("unsupported Sun audio format %d\n", auhdr.encoding);
            return AVIERR_UNSUPPORTED;
        }
        _ => {
            (*This).cbFormat = core::mem::size_of::<WAVEFORMATEX>() as LONG;
        }
    }

    (*This).lpFormat = malloc((*This).cbFormat as usize) as LPWAVEFORMATEX;
    if (*This).lpFormat.is_null() {
        return AVIERR_MEMORY;
    }

    (*(*This).lpFormat).nChannels = auhdr.channels as WORD;
    (*(*This).lpFormat).nSamplesPerSec = auhdr.sampleRate;
    match auhdr.encoding {
        AU_ENCODING_ULAW_8 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_MULAW as WORD;
            (*(*This).lpFormat).wBitsPerSample = 8 as WORD;
        }
        AU_ENCODING_PCM_8 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_PCM as WORD;
            (*(*This).lpFormat).wBitsPerSample = 8 as WORD;
        }
        AU_ENCODING_PCM_16 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_PCM as WORD;
            (*(*This).lpFormat).wBitsPerSample = 16 as WORD;
        }
        AU_ENCODING_PCM_24 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_PCM as WORD;
            (*(*This).lpFormat).wBitsPerSample = 24 as WORD;
        }
        AU_ENCODING_PCM_32 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_PCM as WORD;
            (*(*This).lpFormat).wBitsPerSample = 32 as WORD;
        }
        AU_ENCODING_ALAW_8 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_ALAW as WORD;
            (*(*This).lpFormat).wBitsPerSample = 8 as WORD;
        }
        AU_ENCODING_ADPCM_G721_32 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_G721_ADPCM as WORD;
            (*(*This).lpFormat).wBitsPerSample =
                (3 * 5 * 8) as WORD;
            (*(*This).lpFormat).nBlockAlign =
                (15 * 15 * 8) as WORD;
            (*(*This).lpFormat).cbSize = core::mem::size_of::<WORD>() as WORD;
            (*((*This).lpFormat as LPG721_ADPCMWAVEFORMAT)).nAuxBlockSize = 0 as WORD;
        }
        AU_ENCODING_ADPCM_G723_24 => {
            (*(*This).lpFormat).wFormatTag = WAVE_FORMAT_G723_ADPCM as WORD;
            (*(*This).lpFormat).wBitsPerSample =
                (3 * 5 * 8) as WORD;
            (*(*This).lpFormat).nBlockAlign =
                (15 * 15 * 8) as WORD;
            (*(*This).lpFormat).cbSize =
                (2 as usize).wrapping_mul(core::mem::size_of::<WORD>()) as WORD;
            (*((*This).lpFormat as LPG723_ADPCMWAVEFORMAT)).cbExtraSize = 0 as WORD;
            (*((*This).lpFormat as LPG723_ADPCMWAVEFORMAT)).nAuxBlockSize = 0 as WORD;
        }
        _ => {
            WARN!("unsupported Sun audio format %d\n", auhdr.encoding);
            return AVIERR_UNSUPPORTED;
        }
    }

    (*(*This).lpFormat).nBlockAlign =
        (((*(*This).lpFormat).nChannels as INT * (*(*This).lpFormat).wBitsPerSample as INT) / 8) as WORD;
    if (*(*This).lpFormat).nBlockAlign == 0 as WORD
        && (*(*This).lpFormat).wBitsPerSample < 8 as WORD
    {
        (*(*This).lpFormat).nBlockAlign = (*(*This).lpFormat).nBlockAlign.wrapping_add(1);
    }
    (*(*This).lpFormat).nAvgBytesPerSec =
        ((*(*This).lpFormat).nBlockAlign as DWORD).wrapping_mul((*(*This).lpFormat).nSamplesPerSec);

    (*This).fDirty = FALSE as BOOL;

    (*This).sInfo.fccType = streamtypeAUDIO;
    (*This).sInfo.fccHandler = 0;
    (*This).sInfo.dwFlags = 0;
    (*This).sInfo.wPriority = 0 as WORD;
    (*This).sInfo.wLanguage = 0 as WORD;
    (*This).sInfo.dwInitialFrames = 0;
    (*This).sInfo.dwScale = (*(*This).lpFormat).nBlockAlign as DWORD;
    (*This).sInfo.dwRate = (*(*This).lpFormat).nAvgBytesPerSec;
    (*This).sInfo.dwStart = 0;
    (*This).sInfo.dwLength = (*This).ckData.cksize / ((*(*This).lpFormat).nBlockAlign as DWORD);
    (*This).sInfo.dwSuggestedBufferSize = (*This).sInfo.dwLength;
    (*This).sInfo.dwSampleSize = (*(*This).lpFormat).nBlockAlign as DWORD;

    (*This).fInfo.dwStreams = 1;
    (*This).fInfo.dwScale = 1;
    (*This).fInfo.dwRate = (*(*This).lpFormat).nSamplesPerSec;
    (*This).fInfo.dwLength = MulDiv(
        (*This).ckData.cksize as ::core::ffi::c_int,
        (*(*This).lpFormat).nSamplesPerSec as ::core::ffi::c_int,
        (*(*This).lpFormat).nAvgBytesPerSec as ::core::ffi::c_int,
    ) as DWORD;

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_SaveFile(This: *const IAVIFileImpl) -> HRESULT {
    let mut ckRIFF: MMCKINFO = core::mem::zeroed();
    let mut ck: MMCKINFO = core::mem::zeroed();

    mmioSeek((*This).hmmio, 0 as LONG, (SEEK_SET as LONG));

    ckRIFF.fccType = formtypeWAVE as FOURCC;
    ckRIFF.cksize = 0 as DWORD;
    if mmioCreateChunk((*This).hmmio, &raw mut ckRIFF, MMIO_CREATERIFF as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }

    ck.ckid = ckidWAVEFORMAT as FOURCC;
    ck.cksize = (*This).cbFormat as DWORD;
    if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }
    if !(*This).lpFormat.is_null() && (*This).cbFormat > 0 as LONG {
        if mmioWrite(
            (*This).hmmio,
            (*This).lpFormat as HPSTR as *const ::core::ffi::c_char,
            ck.cksize as LONG,
        ) as DWORD
            != ck.cksize
        {
            return AVIERR_FILEWRITE as HRESULT;
        }
    }
    if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }

    if !(*This).lpFormat.is_null()
        && (*This).cbFormat as usize > ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        && (*(*This).lpFormat).wFormatTag as ::core::ffi::c_int != WAVE_FORMAT_PCM as ::core::ffi::c_int
    {
        let mut wfx: WAVEFORMATEX = core::mem::zeroed();
        let mut dwFactLength: DWORD = 0;
        let mut has: HACMSTREAM = core::ptr::null_mut();

        wfx.wFormatTag = WAVE_FORMAT_PCM as WORD;
        if acmFormatSuggest(
            core::ptr::null_mut(),
            (*This).lpFormat as PWAVEFORMATEX,
            &raw mut wfx,
            ::core::mem::size_of::<WAVEFORMATEX>() as DWORD,
            ACM_FORMATSUGGESTF_WFORMATTAG as DWORD,
        ) != 0
        {
            acmStreamOpen(
                &raw mut has,
                core::ptr::null_mut(),
                (*This).lpFormat as PWAVEFORMATEX,
                &raw mut wfx,
                core::ptr::null_mut(),
                0 as DWORD_PTR,
                0 as DWORD_PTR,
                ACM_STREAMOPENF_NONREALTIME as DWORD,
            );
            acmStreamSize(
                has,
                (*This).ckData.cksize,
                &raw mut dwFactLength,
                ACM_STREAMSIZEF_SOURCE as DWORD,
            );
            dwFactLength = dwFactLength.wrapping_div(wfx.nBlockAlign as DWORD);
            acmStreamClose(has, 0 as DWORD);

            ck.ckid = ckidWAVEFACT as FOURCC;
            ck.cksize = ::core::mem::size_of::<DWORD>() as DWORD;

            if mmioSeek((*This).hmmio, 0 as LONG, (SEEK_CUR as LONG)) as usize
                > ((*This).ckData.dwDataOffset.wrapping_sub(ck.cksize) as usize).wrapping_sub(
                    (4 as usize).wrapping_mul(::core::mem::size_of::<DWORD>() as usize),
                )
            {
                return AVIERR_FILEWRITE as HRESULT;
            }
            if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_FILEWRITE as HRESULT;
            }
            if mmioWrite(
                (*This).hmmio,
                &raw mut dwFactLength as HPSTR as *const ::core::ffi::c_char,
                ck.cksize as LONG,
            ) as DWORD
                != ck.cksize
            {
                return AVIERR_FILEWRITE as HRESULT;
            }
            if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_FILEWRITE as HRESULT;
            }
        } else {
            ERR!(b": fact chunk is needed for non-pcm files -- currently no codec found, so skipped!\n\0".as_ptr() as PCHAR);
        }
    }

    if (mmioSeek((*This).hmmio, 0 as LONG, (SEEK_CUR as LONG)) as usize)
        .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>() as usize))
        < (*This).ckData.dwDataOffset as usize
    {
        ck.ckid = ckidAVIPADDING as FOURCC;
        ck.cksize = 0 as DWORD;
        if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE as HRESULT;
        }

        if mmioSeek(
            (*This).hmmio,
            ((*This).ckData.dwDataOffset as usize)
                .wrapping_sub((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>() as usize))
                as LONG,
            (SEEK_SET as LONG),
        ) == -(1 as LONG)
        {
            return AVIERR_FILEWRITE as HRESULT;
        }
        if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE as HRESULT;
        }
    }

    ck.ckid = ckidWAVEDATA as FOURCC;
    ck.cksize = (*This).ckData.cksize;
    if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }
    if mmioSeek((*This).hmmio, (*This).ckData.cksize as LONG, (SEEK_CUR as LONG))
        == -(1 as LONG)
    {
        return AVIERR_FILEWRITE as HRESULT;
    }
    if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }

    if !(*This).extra.lp.is_null() && (*This).extra.cb > 0 as DWORD {
        if mmioWrite(
            (*This).hmmio,
            (*This).extra.lp as *const ::core::ffi::c_char,
            (*This).extra.cb as LONG,
        ) as DWORD
            != (*This).extra.cb
        {
            return AVIERR_FILEWRITE as HRESULT;
        }
    }

    if mmioAscend((*This).hmmio, &raw mut ckRIFF, 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }
    if mmioFlush((*This).hmmio, 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE as HRESULT;
    }

    return AVIERR_OK as HRESULT;
}

// COM vtable tables — generated from wavfile.c by vtbl_gen.py
/// wavfile.c:190 `static const IUnknownVtbl unk_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static unk_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(IUnknown_fnQueryInterface),
    AddRef: Some(IUnknown_fnAddRef),
    Release: Some(IUnknown_fnRelease),
};

/// wavfile.c:412 `static const IAVIFileVtbl iwavft`  (slot order: rust:types_amd64.rs)
pub static iwavft: IAVIFileVtbl = IAVIFileVtbl {
    QueryInterface: Some(IAVIFile_fnQueryInterface),
    AddRef: Some(IAVIFile_fnAddRef),
    Release: Some(IAVIFile_fnRelease),
    Info: Some(IAVIFile_fnInfo),
    GetStream: Some(IAVIFile_fnGetStream),
    CreateStream: Some(IAVIFile_fnCreateStream),
    WriteData: Some(IAVIFile_fnWriteData),
    ReadData: Some(IAVIFile_fnReadData),
    EndRecord: Some(IAVIFile_fnEndRecord),
    DeleteStream: Some(IAVIFile_fnDeleteStream),
};

/// wavfile.c:583 `static const IPersistFileVtbl iwavpft`  (slot order: com-sys/bindgen_i386.rs)
pub static iwavpft: IPersistFileVtbl = IPersistFileVtbl {
    QueryInterface: Some(IPersistFile_fnQueryInterface),
    AddRef: Some(IPersistFile_fnAddRef),
    Release: Some(IPersistFile_fnRelease),
    GetClassID: Some(IPersistFile_fnGetClassID),
    IsDirty: Some(IPersistFile_fnIsDirty),
    Load: Some(IPersistFile_fnLoad),
    Save: Some(IPersistFile_fnSave),
    SaveCompleted: Some(IPersistFile_fnSaveCompleted),
    GetCurFile: Some(IPersistFile_fnGetCurFile),
};

/// wavfile.c:961 `static const IAVIStreamVtbl iwavst`  (slot order: rust:types_amd64.rs)
pub static iwavst: IAVIStreamVtbl = IAVIStreamVtbl {
    QueryInterface: Some(IAVIStream_fnQueryInterface),
    AddRef: Some(IAVIStream_fnAddRef),
    Release: Some(IAVIStream_fnRelease),
    Create: Some(IAVIStream_fnCreate),
    Info: Some(IAVIStream_fnInfo),
    FindSample: Some(IAVIStream_fnFindSample),
    ReadFormat: Some(IAVIStream_fnReadFormat),
    SetFormat: Some(IAVIStream_fnSetFormat),
    Read: Some(IAVIStream_fnRead),
    Write: Some(IAVIStream_fnWrite),
    Delete: Some(IAVIStream_fnDelete),
    ReadData: Some(IAVIStream_fnReadData),
    WriteData: Some(IAVIStream_fnWriteData),
    SetInfo: Some(IAVIStream_fnSetInfo),
};
