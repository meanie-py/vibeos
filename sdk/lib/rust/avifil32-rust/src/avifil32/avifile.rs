use crate::avifil32::factory::AVIFILE_BasenameW;
use crate::avifil32::api::AVIStreamTimeToSample;
use crate::avifil32::extrachunk::FindChunkAndKeepExtras;
use crate::avifil32::extrachunk::ReadChunkIntoExtra;
use crate::avifil32::extrachunk::ReadExtraChunk;
use crate::avifil32::extrachunk::WriteExtraChunk;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_09B047D3C8B8: [u16; 10] = [0x0025u16, 0x0073, 0x0020, 0x0025, 0x0073, 0x0020, 0x0023, 0x0025, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_7ACD95412A8E: [u16; 7] = [0x0025u16, 0x0034, 0x002E, 0x0034, 0x0068, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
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
unsafe extern "C" fn impl_from_IAVIStream(iface: *mut IAVIStream) -> *mut IAVIStreamImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IAVIStreamImpl, IAVIStream_iface)) as *mut IAVIStreamImpl
}
unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut IAVIFileImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(IAVIFileImpl, IUnknown_inner)) as *mut IAVIFileImpl
}
unsafe extern "C" fn impl_from_IAVIFile(iface: *mut IAVIFile) -> *mut IAVIFileImpl {
    let offset = core::mem::offset_of!(IAVIFileImpl, IAVIFile_iface) as usize;
    (iface as usize).wrapping_sub(offset) as *mut IAVIFileImpl
}
unsafe extern "C" fn impl_from_IPersistFile(iface: *mut IPersistFile) -> *mut IAVIFileImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IAVIFileImpl, IPersistFile_iface)) as *mut IAVIFileImpl
}

unsafe extern "system" fn IUnknown_fnQueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
  let This: *mut IAVIFileImpl = impl_from_IUnknown(iface);

  if ppv.is_null() {
    WARN!("invalid parameter\n");
    return E_INVALIDARG;
  }
  *ppv = core::ptr::null_mut();

  if IsEqualIID(riid, &IID_IUnknown) {
    *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
  } else if IsEqualIID(riid, &IID_IAVIFile) {
    *ppv = core::ptr::addr_of_mut!((*This).IAVIFile_iface) as *mut core::ffi::c_void;
  } else if IsEqualGUID!(riid, &IID_IPersistFile) {
    *ppv = core::ptr::addr_of_mut!((*This).IPersistFile_iface) as *mut core::ffi::c_void;
  } else {
    WARN!("unknown IID %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
  }

  IUnknown_AddRef(core::ptr::addr_of_mut!((*This).IUnknown_inner));
  return S_OK;
}

unsafe extern "system" fn IUnknown_fnAddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IUnknown(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    ref_0
}

unsafe extern "system" fn IUnknown_fnRelease(iface: *mut IUnknown) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IUnknown(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
    let mut i: UINT;

    if ref_0 == 0 {
        if (*This).fDirty != 0 {
            AVIFILE_SaveFile(This);
        }

        i = 0 as UINT;
        while (i as DWORD) < (*This).fInfo.dwStreams {
            if !(*This).ppStreams[i as usize].is_null() {
                if (*(*This).ppStreams[i as usize]).ref_ != 0 as LONG {
                    ERR!(
                        b": someone has still %lu reference to stream %u (%p)!\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*(*This).ppStreams[i as usize]).ref_,
                        i,
                        (*This).ppStreams[i as usize],
                    );
                }
                AVIFILE_DestructAVIStream((*This).ppStreams[i as usize]);
                free((*This).ppStreams[i as usize] as *mut ::core::ffi::c_void);
                (*This).ppStreams[i as usize] = ::core::ptr::null_mut::<IAVIStreamImpl>();
            }
            i = i.wrapping_add(1);
        }

        if !(*This).idxRecords.is_null() {
            free((*This).idxRecords as *mut ::core::ffi::c_void);
            (*This).idxRecords = ::core::ptr::null_mut::<AVIINDEXENTRY>();
            (*This).nIdxRecords = 0 as DWORD;
        }

        if !(*This).fileextra.lp.is_null() {
            free((*This).fileextra.lp as *mut ::core::ffi::c_void);
            (*This).fileextra.lp = ::core::ptr::null_mut::<::core::ffi::c_void>() as LPVOID;
            (*This).fileextra.cb = 0 as DWORD;
        }

        free((*This).szFileName as *mut ::core::ffi::c_void);
        (*This).szFileName = ::core::ptr::null_mut::<WCHAR>();

        if !(*This).hmmio.is_null() {
            mmioClose((*This).hmmio, 0 as UINT);
            (*This).hmmio = ::core::ptr::null_mut::<HMMIO__>();
        }

        free(This as *mut ::core::ffi::c_void);
    }
    ref_0
}

unsafe extern "system" fn IAVIFile_fnQueryInterface(iface: *mut IAVIFile, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);

    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn IAVIFile_fnAddRef(iface: *mut IAVIFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    return IUnknown_AddRef((*This).outer_unk);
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

    AVIFILE_UpdateInfo(This);

    memcpy(
        afi as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).fInfo) as *const core::ffi::c_void,
        min(size as DWORD as usize, core::mem::size_of::<AVIFILEINFOW>()),
    );

    if (size as DWORD as usize) < core::mem::size_of::<AVIFILEINFOW>() {
        return AVIERR_BUFFERTOOSMALL;
    }
    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IAVIFile_fnGetStream(iface: *mut IAVIFile, avis: *mut *mut IAVIStream, fccType: DWORD, lParam: LONG) -> HRESULT {
    let mut This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    let mut nStream: ULONG;

    if avis.is_null() || lParam < 0 {
        return AVIERR_BADPARAM;
    }

    nStream = AVIFILE_SearchStream(This, fccType, lParam);

    if nStream < (*This).fInfo.dwStreams && !(*This).ppStreams[nStream as usize].is_null() {
        *avis = core::ptr::addr_of_mut!((*(*This).ppStreams[nStream as usize]).IAVIStream_iface);
        IAVIStream_AddRef(*avis);

        return (AVIERR_OK as LONG);
    }

    *avis = core::ptr::null_mut();
    return AVIERR_NODATA;
}

unsafe extern "system" fn IAVIFile_fnCreateStream(iface: *mut IAVIFile, avis: *mut *mut IAVIStream, asi: *mut AVISTREAMINFOW) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    let mut n: DWORD;

    if avis.is_null() || asi.is_null() {
        return AVIERR_BADPARAM;
    }

    *avis = core::ptr::null_mut();

    if ((*This).uMode & MMIO_RWMODE) == 0 {
        return AVIERR_READONLY;
    }

    n = (*This).fInfo.dwStreams;
    if n >= MAX_AVISTREAMS || (*This).dwMoviChunkPos != 0 {
        return AVIERR_UNSUPPORTED;
    }

    if (*asi).fccType == 0 || (*asi).dwScale == 0 || (*asi).dwRate == 0 {
        return AVIERR_BADFORMAT;
    }

    assert!((*This).ppStreams[n as usize].is_null());
    (*This).ppStreams[n as usize] = calloc((1 as size_t) as _, (core::mem::size_of::<IAVIStreamImpl>() as size_t) as _) as *mut IAVIStreamImpl;
    if (*This).ppStreams[n as usize].is_null() {
        return AVIERR_MEMORY;
    }

    AVIFILE_ConstructAVIStream(This, n, asi);

    (*This).fInfo.dwStreams = (*This).fInfo.dwStreams.wrapping_add(1);
    (*This).fDirty = (TRUE as i32);

    AVIFILE_UpdateInfo(This);

    *avis = core::ptr::addr_of_mut!((*(*This).ppStreams[n as usize]).IAVIStream_iface);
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

    if ((*This).uMode & (MMIO_RWMODE as UINT)) == (0 as UINT) {
        return AVIERR_READONLY;
    }

    (*This).fDirty = TRUE as BOOL;

    return WriteExtraChunk(&raw mut (*This).fileextra, ckid as FOURCC, lpData as LPCVOID, size);
}

unsafe extern "system" fn IAVIFile_fnReadData(iface: *mut IAVIFile, ckid: DWORD, lpData: *mut core::ffi::c_void, size: *mut LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    return ReadExtraChunk(core::ptr::addr_of_mut!((*This).fileextra), ckid as FOURCC, lpData as LPVOID, size as LPLONG);
}

unsafe extern "system" fn IAVIFile_fnEndRecord(iface: *mut IAVIFile) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    if (*This).uMode & MMIO_RWMODE as UINT == 0 as UINT {
        return AVIERR_READONLY as HRESULT;
    }
    (*This).fDirty = TRUE as BOOL;
    if (*This).dwMoviChunkPos == 0 as DWORD {
        AVIFILE_ComputeMoviStart(This);
    }
    (*This).fInfo.dwFlags |= AVIFILEINFO_ISINTERLEAVED as DWORD;
    if (*This).ckLastRecord.dwFlags & MMIO_DIRTY as DWORD != 0 {
        if mmioAscend(
            (*This).hmmio,
            core::ptr::addr_of_mut!((*This).ckLastRecord),
            0 as UINT,
        ) != 0 as MMRESULT
        {
            return AVIERR_FILEWRITE as HRESULT;
        }
        AVIFILE_AddRecord(This);
        if (*This).fInfo.dwSuggestedBufferSize
            < (*This).ckLastRecord.cksize.wrapping_add(
                (3 as DWORD).wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
            )
        {
            (*This).fInfo.dwSuggestedBufferSize = (*This).ckLastRecord.cksize.wrapping_add(
                (3 as DWORD).wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
            );
        }
    }
    (*This).ckLastRecord.cksize = 0 as DWORD;
    (*This).ckLastRecord.fccType = listtypeAVIRECORD as FOURCC;
    if mmioSeek(
        (*This).hmmio,
        (*This).dwNextFramePos as LONG,
        SEEK_SET as core::ffi::c_int,
    ) == -(1 as LONG)
    {
        return AVIERR_FILEWRITE as HRESULT;
    }
    if mmioCreateChunk(
        (*This).hmmio,
        core::ptr::addr_of_mut!((*This).ckLastRecord),
        MMIO_CREATELIST as UINT,
    ) != 0 as MMRESULT
    {
        return AVIERR_FILEWRITE as HRESULT;
    }
    (*This).dwNextFramePos = (*This).dwNextFramePos.wrapping_add(
        (3 as DWORD).wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
    );
    return AVIERR_OK as HRESULT;
}

unsafe extern "system" fn IAVIFile_fnDeleteStream(iface: *mut IAVIFile, fccType: DWORD, lParam: LONG) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IAVIFile(iface);
    let mut nStream: ULONG;

    if lParam < 0 as LONG {
        return AVIERR_BADPARAM as HRESULT;
    }

    if ((*This).uMode & MMIO_RWMODE as UINT) == 0 as UINT {
        return AVIERR_READONLY as HRESULT;
    }

    nStream = AVIFILE_SearchStream(This, fccType, lParam);

    if nStream < (*This).fInfo.dwStreams && !(*This).ppStreams[nStream as usize].is_null() {
        free((*This).ppStreams[nStream as usize] as *mut core::ffi::c_void);
        (*This).fInfo.dwStreams = (*This).fInfo.dwStreams.wrapping_sub(1);
        if nStream < (*This).fInfo.dwStreams {
            memmove(
                core::ptr::addr_of_mut!((*This).ppStreams[nStream as usize]) as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!((*This).ppStreams[(nStream + 1 as ULONG) as usize]) as *const core::ffi::c_void,
                (((*This).fInfo.dwStreams as ULONG).wrapping_sub(nStream) as usize)
                    .wrapping_mul(core::mem::size_of_val(&(*This).ppStreams[0 as usize])),
            );
        }
        (*This).ppStreams[(*This).fInfo.dwStreams as usize] = core::ptr::null_mut::<IAVIStreamImpl>();
        (*This).fDirty = TRUE as BOOL;
        return AVIERR_OK as HRESULT;
    } else {
        return AVIERR_NODATA as HRESULT;
    }
}

unsafe extern "system" fn IPersistFile_fnQueryInterface(iface: *mut IPersistFile, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);

    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}
unsafe extern "system" fn IPersistFile_fnAddRef(iface: *mut IPersistFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    return IUnknown_AddRef((*This).outer_unk);
}
unsafe extern "system" fn IPersistFile_fnRelease(iface: *mut IPersistFile) -> ULONG {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    IUnknown_Release((*This).outer_unk)
}

unsafe extern "system" fn IPersistFile_fnGetClassID(iface: *mut IPersistFile, pClassID: LPCLSID) -> HRESULT {
    if pClassID.is_null() {
        return AVIERR_BADPARAM;
    }

    *pClassID = CLSID_AVIFile;

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn IPersistFile_fnIsDirty(iface: *mut IPersistFile) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    return if (*This).fDirty != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn IPersistFile_fnLoad(iface: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT {
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    let mut len: ::core::ffi::c_int;

    if pszFileName.is_null() {
        return AVIERR_BADPARAM as HRESULT;
    }
    if !(*This).hmmio.is_null() {
        return AVIERR_ERROR as HRESULT;
    }

    (*This).uMode = dwMode as UINT;

    len = lstrlenW(pszFileName as LPCWSTR) + 1 as ::core::ffi::c_int;
    (*This).szFileName = malloc((len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>())) as LPWSTR;
    if (*This).szFileName.is_null() {
        return AVIERR_MEMORY as HRESULT;
    }
    lstrcpyW((*This).szFileName, pszFileName as LPCWSTR);

    (*This).hmmio = mmioOpenW(
        (*This).szFileName,
        ::core::ptr::null_mut::<_MMIOINFO>(),
        MMIO_ALLOCBUF as DWORD | dwMode,
    );
    if (*This).hmmio.is_null() {
        let mut szFileName: LPSTR = ::core::ptr::null_mut::<CHAR>();

        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*This).szFileName as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        szFileName = malloc((len as usize).wrapping_mul(::core::mem::size_of::<CHAR>())) as LPSTR;
        if szFileName.is_null() {
            return AVIERR_MEMORY as HRESULT;
        }

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*This).szFileName as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            szFileName,
            len,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );

        (*This).hmmio = mmioOpenA(
            szFileName,
            ::core::ptr::null_mut::<_MMIOINFO>(),
            MMIO_ALLOCBUF as DWORD | dwMode,
        );
        free(szFileName as *mut ::core::ffi::c_void);
        if (*This).hmmio.is_null() {
            return AVIERR_FILEOPEN as HRESULT;
        }
    }

    if (dwMode & OF_CREATE as DWORD) != 0 {
        memset(
            core::ptr::addr_of_mut!((*This).fInfo) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<AVIFILEINFOW>() as usize,
        );
        (*This).fInfo.dwFlags = (AVIFILEINFO_HASINDEX | AVIFILEINFO_TRUSTCKTYPE) as DWORD;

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
    let This: *mut IAVIFileImpl = impl_from_IPersistFile(iface);
    if ppszFileName.is_null() {
        return AVIERR_BADPARAM;
    }
    *ppszFileName = core::ptr::null_mut();
    if !(*This).szFileName.is_null() {
        let len: core::ffi::c_int = lstrlenW((*This).szFileName as LPCWSTR) + 1;
        *ppszFileName = CoTaskMemAlloc((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPOLESTR;
        if (*ppszFileName).is_null() {
            return AVIERR_MEMORY;
        }
        lstrcpyW(*ppszFileName, (*This).szFileName as LPCWSTR);
    }
    return (AVIERR_OK as LONG);
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_CreateAVIFile(pUnkOuter: *mut IUnknown, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut obj: *mut IAVIFileImpl = core::ptr::null_mut::<IAVIFileImpl>();
    let mut hr: HRESULT;
    *ppv = core::ptr::null_mut();
    obj = calloc((1 as size_t) as _, (core::mem::size_of::<IAVIFileImpl>() as size_t) as _) as *mut IAVIFileImpl;
    if obj.is_null() {
        return AVIERR_MEMORY;
    }
    (*obj).IUnknown_inner.lpVtbl = &raw const unk_vtbl;
    (*obj).IAVIFile_iface.lpVtbl = &raw const avif_vt as *const IAVIFileVtbl;
    (*obj).IPersistFile_iface.lpVtbl = &raw const pf_vt as *const IPersistFileVtbl;
    (*obj).ref_ = 1 as LONG;
    if !pUnkOuter.is_null() {
        (*obj).outer_unk = pUnkOuter;
    } else {
        (*obj).outer_unk = &raw mut (*obj).IUnknown_inner;
    }
    hr = IUnknown_QueryInterface(&raw mut (*obj).IUnknown_inner, riid, ppv);
    IUnknown_Release(&raw mut (*obj).IUnknown_inner);
    return hr;
}

unsafe extern "system" fn IAVIStream_fnQueryInterface(iface: *mut IAVIStream, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if ppv.is_null() {
        WARN!("invalid parameter\n");
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&IID_IUnknown, riid) != false || IsEqualGUID!(&IID_IAVIStream, riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
        IAVIStream_AddRef(iface);

        return S_OK;
    }

    E_NOINTERFACE
}

unsafe extern "system" fn IAVIStream_fnAddRef(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    if !(*This).paf.is_null() && ref_0 == 1 {
        IAVIFile_AddRef(core::ptr::addr_of_mut!((*(*This).paf).IAVIFile_iface));
    }
    ref_0
}
unsafe extern "system" fn IAVIStream_fnRelease(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;

    if !(*This).paf.is_null() && ref_ == 0 {
        IAVIFile_Release(&raw mut (*(*This).paf).IAVIFile_iface);
    }

    return ref_;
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
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if psi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    memcpy(
        psi as *mut core::ffi::c_void,
        core::ptr::addr_of!((*This).sInfo) as *const core::ffi::c_void,
        min(size as DWORD as usize, ::core::mem::size_of::<AVISTREAMINFOW>()),
    );

    if (size as DWORD as usize) < ::core::mem::size_of::<AVISTREAMINFOW>() {
        return AVIERR_BUFFERTOOSMALL;
    }
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn IAVIStream_fnFindSample(iface: *mut IAVIStream, mut pos: LONG, mut flags: LONG) -> LONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut offset: LONG = 0;
    WINE_TRACE!("(%p,%ld,0x%08lX)\n", iface, pos, flags);

    if (flags & (FIND_FROM_START as LONG)) != 0 {
        pos = (*This).sInfo.dwStart as LONG;
        flags &= (!(FIND_FROM_START | FIND_PREV)) as i32;
        flags |= (FIND_NEXT as LONG);
    }

    if (*This).sInfo.dwSampleSize != 0 {
        AVIFILE_SamplesToBlock(This, &mut pos, &mut offset);
    }

    'RETURN_FOUND: {
        if (flags & (FIND_TYPE as LONG)) != 0 {
            if (flags & (FIND_KEY as LONG)) != 0 {
                'RETURN_FOUND: loop {
                    if !(0 <= pos && pos <= (*This).lLastFrame) {
                        return -1;
                    }
                    if ((*(*This).idxFrames.offset(pos as isize)).dwFlags & AVIIF_KEYFRAME) != 0 {
                        break 'RETURN_FOUND;
                    }
                    if (flags & (FIND_NEXT as LONG)) != 0 {
                        pos += 1;
                    } else {
                        pos -= 1;
                    }
                }
                break 'RETURN_FOUND;
            } else if (flags & (FIND_ANY as LONG)) != 0 {
                'RETURN_FOUND: loop {
                    if !(0 <= pos && pos <= (*This).lLastFrame) {
                        return -1;
                    }
                    if (*(*This).idxFrames.offset(pos as isize)).dwChunkLength > 0 {
                        break 'RETURN_FOUND;
                    }
                    if (flags & (FIND_NEXT as LONG)) != 0 {
                        pos += 1;
                    } else {
                        pos -= 1;
                    }
                }
                break 'RETURN_FOUND;
            } else if (flags & (FIND_FORMAT as LONG)) != 0
                && !(*This).idxFmtChanges.is_null()
                && (*This).sInfo.fccType == streamtypeVIDEO
            {
                if (flags & (FIND_NEXT as LONG)) != 0 {
                    let mut n: ULONG = 0;
                    n = 0 as ULONG;
                    'RETURN_FOUND: loop {
                        if !(n < (*This).sInfo.dwFormatChangeCount) {
                            return -1;
                        }
                        if (*(*This).idxFmtChanges.offset(n as isize)).ckid >= pos as DWORD {
                            pos = (*(*This).idxFmtChanges.offset(n as isize)).ckid as LONG;
                            break 'RETURN_FOUND;
                        }
                        n = n.wrapping_add(1);
                    }
                    break 'RETURN_FOUND;
                } else {
                    let mut n_0: LONG = (*This).sInfo.dwFormatChangeCount as LONG;
                    'RETURN_FOUND: {
                        loop {
                            if !(n_0 >= 0) {
                                break;
                            }
                            if (*(*This).idxFmtChanges.offset(n_0 as isize)).ckid <= pos as DWORD {
                                pos = (*(*This).idxFmtChanges.offset(n_0 as isize)).ckid as LONG;
                                break 'RETURN_FOUND;
                            }
                            n_0 -= 1;
                        }
                        if pos > (*This).sInfo.dwStart as LONG {
                            return 0;
                        }
                        return -1;
                    }
                    break 'RETURN_FOUND;
                }
            }
            return -1;
        }
    }

    if pos < (*This).sInfo.dwStart as LONG {
        return -1;
    }

    let ret: LONG = flags & (FIND_RET as LONG);
    if ret == (FIND_LENGTH as LONG) {
        pos = (*(*This).idxFrames.offset(pos as isize)).dwChunkLength as LONG;
    } else if ret == (FIND_OFFSET as LONG) {
        pos = ((*(*This).idxFrames.offset(pos as isize)).dwChunkOffset as usize)
            .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
            .wrapping_add((offset as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) as usize)
            as LONG;
    } else if ret == (FIND_SIZE as LONG) {
        if (*This).sInfo.dwSampleSize != 0 {
            pos = (*This).sInfo.dwSampleSize as LONG;
        } else {
            pos = 1 as LONG;
        }
    } else if ret == (FIND_INDEX as LONG) {
        WINE_FIXME!(": FIND_INDEX flag is not supported!\n");
    }

    return pos;
}

unsafe extern "system" fn IAVIStream_fnReadFormat(iface: *mut IAVIStream, pos: LONG, format: *mut core::ffi::c_void, formatsize: *mut LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if formatsize.is_null() {
        return AVIERR_BADPARAM;
    }

    if format.is_null() || *formatsize <= 0 {
        *formatsize = (*This).cbFormat as LONG;
        return (AVIERR_OK as LONG);
    }

    memcpy(
        format,
        (*This).lpFormat as *const core::ffi::c_void,
        min(*(formatsize as *mut DWORD), (*This).cbFormat) as size_t,
    );
    if *(formatsize as *mut DWORD) < (*This).cbFormat {
        *formatsize = (*This).cbFormat as LONG;
        return AVIERR_BUFFERTOOSMALL;
    }

    if (*This).sInfo.dwFlags & AVISTREAMINFO_FORMATCHANGES != 0
        && pos as DWORD > (*This).sInfo.dwStart
    {
        let mut lLastFmt: LONG = 0;
        lLastFmt = IAVIStream_fnFindSample(iface, pos, (FIND_FORMAT | FIND_PREV) as LONG);
        if lLastFmt > 0 {
        }
    }

    *formatsize = (*This).cbFormat as LONG;
    return AVIERR_OK;
}

unsafe extern "system" fn IAVIStream_fnSetFormat(
    iface: *mut IAVIStream,
    pos: LONG,
    format: *mut core::ffi::c_void,
    formatsize: LONG,
) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let lpbiNew: *mut BITMAPINFOHEADER = format as *mut BITMAPINFOHEADER;
    if format.is_null() || formatsize <= 0 as LONG {
        return AVIERR_BADPARAM as HRESULT;
    }
    if (*(*This).paf).uMode & MMIO_RWMODE as UINT == 0 as UINT {
        return AVIERR_READONLY as HRESULT;
    }
    if (*This).lLastFrame > pos {
        return AVIERR_UNSUPPORTED as HRESULT;
    }
    if (*This).lpFormat.is_null() {
        if (*(*This).paf).dwMoviChunkPos != 0 as DWORD {
            return AVIERR_ERROR as HRESULT;
        }
        (*This).lpFormat = malloc(formatsize as size_t) as LPVOID;
        if (*This).lpFormat.is_null() {
            return AVIERR_MEMORY as HRESULT;
        }
        (*This).cbFormat = formatsize as DWORD;
        memcpy(
            (*This).lpFormat as *mut core::ffi::c_void,
            format,
            formatsize as size_t,
        );
        if (*This).sInfo.fccType == streamtypeVIDEO {
            let mut lDim: LONG = 0;
            lDim = (*This).sInfo.rcFrame.right - (*This).sInfo.rcFrame.left;
            if lDim < (*lpbiNew).biWidth {
                (*This).sInfo.rcFrame.right = (*This).sInfo.rcFrame.left + (*lpbiNew).biWidth;
            }
            lDim = (*This).sInfo.rcFrame.bottom - (*This).sInfo.rcFrame.top;
            if lDim < (*lpbiNew).biHeight {
                (*This).sInfo.rcFrame.bottom = (*This).sInfo.rcFrame.top + (*lpbiNew).biHeight;
            }
        } else if (*This).sInfo.fccType == streamtypeAUDIO {
            (*This).sInfo.dwSampleSize =
                (*((*This).lpFormat as LPWAVEFORMATEX)).nBlockAlign as DWORD;
        }
        return AVIERR_OK as HRESULT;
    } else {
        let mut ck: MMCKINFO = core::mem::zeroed();
        let lpbiOld: LPBITMAPINFOHEADER = (*This).lpFormat as LPBITMAPINFOHEADER;
        let rgbNew: *mut RGBQUAD =
            (lpbiNew as LPBYTE).offset((*lpbiNew).biSize as isize) as *mut RGBQUAD;
        let mut lppc: *mut AVIPALCHANGE = core::ptr::null_mut::<AVIPALCHANGE>();
        let mut n: UINT = 0;
        if (*This).cbFormat != formatsize as DWORD {
            return AVIERR_UNSUPPORTED as HRESULT;
        }
        if memcmp(
            (*This).lpFormat as *const core::ffi::c_void,
            format,
            formatsize as size_t,
        ) == 0 as core::ffi::c_int
        {
            return AVIERR_OK as HRESULT;
        }
        if (*lpbiOld).biSize != (*lpbiNew).biSize
            || (*lpbiOld).biWidth != (*lpbiNew).biWidth
            || (*lpbiOld).biHeight != (*lpbiNew).biHeight
            || (*lpbiOld).biPlanes != (*lpbiNew).biPlanes
            || (*lpbiOld).biBitCount != (*lpbiNew).biBitCount
            || (*lpbiOld).biCompression != (*lpbiNew).biCompression
            || (*lpbiOld).biClrUsed != (*lpbiNew).biClrUsed
        {
            return AVIERR_UNSUPPORTED as HRESULT;
        }
        (*This).sInfo.dwFlags |= AVISTREAMINFO_FORMATCHANGES as DWORD;
        ck.ckid = MAKEAVICKID(cktypePALchange as DWORD, (*This).nStream);
        ck.cksize = (2 as usize)
            .wrapping_mul(core::mem::size_of::<WORD>() as usize)
            .wrapping_add(
                ((*lpbiOld).biClrUsed as usize)
                    .wrapping_mul(core::mem::size_of::<PALETTEENTRY>() as usize),
            ) as DWORD;
        lppc = malloc(ck.cksize as size_t) as *mut AVIPALCHANGE;
        if lppc.is_null() {
            return AVIERR_MEMORY as HRESULT;
        }
        (*lppc).bFirstEntry = 0 as BYTE;
        (*lppc).bNumEntries = (if (*lpbiOld).biClrUsed < 256 as DWORD {
            (*lpbiOld).biClrUsed
        } else {
            0 as DWORD
        }) as BYTE;
        (*lppc).wFlags = 0 as WORD;
        n = 0 as UINT;
        while (n as DWORD) < (*lpbiOld).biClrUsed {
            (*(&raw mut (*lppc).peNew as *mut PALETTEENTRY).offset(n as isize)).peRed =
                (*rgbNew.offset(n as isize)).rgbRed;
            (*(&raw mut (*lppc).peNew as *mut PALETTEENTRY).offset(n as isize)).peGreen =
                (*rgbNew.offset(n as isize)).rgbGreen;
            (*(&raw mut (*lppc).peNew as *mut PALETTEENTRY).offset(n as isize)).peBlue =
                (*rgbNew.offset(n as isize)).rgbBlue;
            (*(&raw mut (*lppc).peNew as *mut PALETTEENTRY).offset(n as isize)).peFlags =
                0 as BYTE;
            n = n.wrapping_add(1);
        }
        if mmioSeek(
            (*(*This).paf).hmmio,
            (*(*This).paf).dwNextFramePos as LONG,
            SEEK_SET as core::ffi::c_int,
        ) == -(1 as LONG)
            || mmioCreateChunk(
                (*(*This).paf).hmmio,
                &raw mut ck,
                0 as UINT,
            ) as core::ffi::c_ulong
                != S_OK as core::ffi::c_ulong
            || mmioWrite(
                (*(*This).paf).hmmio,
                lppc as HPSTR as *const core::ffi::c_char,
                ck.cksize as LONG,
            ) as DWORD
                != ck.cksize
            || mmioAscend(
                (*(*This).paf).hmmio,
                &raw mut ck,
                0 as UINT,
            ) as core::ffi::c_ulong
                != S_OK as core::ffi::c_ulong
        {
            free(lppc as *mut core::ffi::c_void);
            return AVIERR_FILEWRITE as HRESULT;
        }
        (*(*This).paf).dwNextFramePos = ((*(*This).paf).dwNextFramePos as core::ffi::c_ulonglong)
            .wrapping_add(
                (ck.cksize as usize).wrapping_add(
                    (2 as usize)
                        .wrapping_mul(core::mem::size_of::<DWORD>() as usize),
                ) as core::ffi::c_ulonglong,
            ) as DWORD;
        free(lppc as *mut core::ffi::c_void);
        return AVIFILE_AddFrame(
            This,
            cktypePALchange as DWORD,
            n as DWORD,
            ck.dwDataOffset,
            0 as DWORD,
        );
    }
}

unsafe extern "system" fn IAVIStream_fnRead(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG, buffer: *mut ::core::ffi::c_void, mut buffersize: LONG, bytesread: *mut LONG, samplesread: *mut LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut size: DWORD;
    let mut hr: HRESULT = 0;
    let mut buffer = buffer;

    if !bytesread.is_null() {
        *bytesread = 0;
    }
    if !samplesread.is_null() {
        *samplesread = 0;
    }

    if ((*This).sInfo.dwStart as LONG) > start {
        return AVIERR_NODATA;
    }
    if (*This).sInfo.dwStart.wrapping_add((*This).sInfo.dwLength) < (start as DWORD) {
        return AVIERR_NODATA;
    }

    if samples == -1 {
        if bytesread.is_null() && samplesread.is_null() {
            return AVIERR_BADPARAM;
        }

        if (*This).sInfo.dwSampleSize != 0 {
            samples = ((buffersize as DWORD).wrapping_div((*This).sInfo.dwSampleSize)) as LONG;
        } else {
            samples = 1;
        }
    }

    if ((*This).sInfo.dwLength as LONG) < samples {
        samples = (*This).sInfo.dwLength as LONG;
    }
    if (start as DWORD).wrapping_sub((*This).sInfo.dwStart)
        > (*This).sInfo.dwLength.wrapping_sub(samples as DWORD)
    {
        samples = (*This)
            .sInfo
            .dwLength
            .wrapping_sub((start as DWORD).wrapping_sub((*This).sInfo.dwStart)) as LONG;
    }

    if samples == 0 {
        return (AVIERR_OK as LONG);
    }

    if (*This).sInfo.dwSampleSize != 0 {
        let mut block: LONG = start;
        let mut offset: LONG = 0;

        if buffer.is_null() {
            if !bytesread.is_null() {
                *bytesread = (samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) as LONG;
            }
            if !samplesread.is_null() {
                *samplesread = samples;
            }
            return AVIERR_OK;
        }

        AVIFILE_SamplesToBlock(This, &raw mut block, &raw mut offset);

        samples = (samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) as LONG;

        while samples > 0 && buffersize > 0 {
            let mut blocksize: LONG = 0;
            if (block as DWORD) != (*This).dwCurrentFrame {
                hr = AVIFILE_ReadBlock(This, block as DWORD, core::ptr::null_mut(), 0);
                if hr < 0 {
                    return hr;
                }
            }

            size = min(samples as DWORD, buffersize as DWORD);
            blocksize = *(*This).lpBuffer.offset(1 as isize) as LONG;

            size = min(size, (blocksize - offset) as DWORD);
            memcpy(
                buffer,
                ((*This).lpBuffer.offset(2 as isize) as *mut BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                size as usize,
            );

            block += 1;
            offset = 0;
            buffer = (buffer as LPBYTE).offset(size as isize) as *mut ::core::ffi::c_void;
            samples = (samples as DWORD).wrapping_sub(size) as LONG;
            buffersize = (buffersize as DWORD).wrapping_sub(size) as LONG;

            if !bytesread.is_null() {
                *bytesread = (*bytesread as DWORD).wrapping_add(size) as LONG;
            }
            if !samplesread.is_null() {
                *samplesread = (*samplesread as DWORD)
                    .wrapping_add(size.wrapping_div((*This).sInfo.dwSampleSize)) as LONG;
            }
        }

        if samples == 0 {
            return AVIERR_OK;
        } else {
            return AVIERR_BUFFERTOOSMALL;
        }
    } else {
        if samples > 1 {
            samples = 1;
        }

        assert!(start <= (*This).lLastFrame);
        size = (*(*This).idxFrames.offset(start as isize)).dwChunkLength;
        if !buffer.is_null() && (buffersize as DWORD) >= size {
            hr = AVIFILE_ReadBlock(This, start as DWORD, buffer as LPVOID, size);
            if hr < 0 {
                return hr;
            }
        } else if !buffer.is_null() {
            return AVIERR_BUFFERTOOSMALL;
        }

        if !bytesread.is_null() {
            *bytesread = size as LONG;
        }
        if !samplesread.is_null() {
            *samplesread = samples;
        }

        return AVIERR_OK;
    }
}

unsafe extern "system" fn IAVIStream_fnWrite(iface: *mut IAVIStream, mut start: LONG, mut samples: LONG, buffer: *mut core::ffi::c_void, mut buffersize: LONG, mut flags: DWORD, sampwritten: *mut LONG, byteswritten: *mut LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut ckid: FOURCC = 0;
    let mut hr: HRESULT = 0;

    if !sampwritten.is_null() {
        *sampwritten = 0 as LONG;
    }
    if !byteswritten.is_null() {
        *byteswritten = 0 as LONG;
    }

    if buffer.is_null() && (buffersize > 0 as LONG || samples > 0 as LONG) {
        return AVIERR_BADPARAM;
    }

    if ((*(*This).paf).uMode & (MMIO_RWMODE as UINT)) == (0 as UINT) {
        return AVIERR_READONLY;
    }

    match (*This).sInfo.fccType {
        streamtypeAUDIO => {
            ckid = MAKEAVICKID((cktypeWAVEbytes as DWORD), (*This).nStream);
        }
        _ => {
            if (flags & AVIIF_KEYFRAME) != 0 && buffersize != (0 as LONG) {
                ckid = MAKEAVICKID((cktypeDIBbits as DWORD), (*This).nStream);
            } else {
                ckid = MAKEAVICKID((cktypeDIBcompressed as DWORD), (*This).nStream);
            }
        }
    };

    if start == -(1 as LONG) {
        if (*This).lLastFrame == -(1 as LONG) {
            start = (*This).sInfo.dwStart as LONG;
        } else {
            start = (*This).sInfo.dwLength as LONG;
        }
    } else if (*This).lLastFrame == -(1 as LONG) {
        (*This).sInfo.dwStart = start as DWORD;
    }

    if (*This).sInfo.dwSampleSize != (0 as DWORD) {
        if (samples as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) != buffersize as DWORD {
            return AVIERR_BADPARAM;
        }

        if (*This).sInfo.dwLength != start as DWORD {
            return AVIERR_UNSUPPORTED;
        }

        start = (*This).lLastFrame + (1 as LONG);

        if ((*(*This).paf).fInfo.dwFlags & AVIFILEINFO_ISINTERLEAVED) == (0 as DWORD) {
        }
    } else {
        if samples > 1 as LONG {
            return AVIERR_UNSUPPORTED;
        }

        if (*This).lLastFrame != -(1 as LONG) {
            let mut ckid2: FOURCC = MAKEAVICKID((cktypeDIBcompressed as DWORD), (*This).nStream);

            while start > (*This).lLastFrame + (1 as LONG) {
                hr = AVIFILE_WriteBlock(
                    This,
                    ((*This).lLastFrame + (1 as LONG)) as DWORD,
                    ckid2,
                    0 as DWORD,
                    core::ptr::null_mut(),
                    0 as LONG,
                );
                if hr < 0 as HRESULT {
                    return hr;
                }
            }
        }
    }

    hr = AVIFILE_WriteBlock(This, start as DWORD, ckid, flags, buffer as LPCVOID, buffersize);
    if hr >= 0 as HRESULT {
        if !sampwritten.is_null() {
            *sampwritten = samples;
        }
        if !byteswritten.is_null() {
            *byteswritten = buffersize;
        }
    }

    return hr;
}

unsafe extern "system" fn IAVIStream_fnDelete(iface: *mut IAVIStream, start: LONG, samples: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    /* check parameters */
    if start < 0 || samples < 0 {
        return AVIERR_BADPARAM;
    }

    /* Delete before start of stream? */
    if ((start + samples) as DWORD) < (*This).sInfo.dwStart {
        return (AVIERR_OK as LONG);
    }

    /* Delete after end of stream? */
    if (start as DWORD) > (*This).sInfo.dwLength {
        return AVIERR_OK;
    }

    /* For the rest we need write permissions */
    if ((*(*This).paf).uMode & (MMIO_RWMODE as UINT)) == (0 as UINT) {
        return AVIERR_READONLY;
    }

    /* 1. overwrite the data with JUNK
     *
     * if ISINTERLEAVED {
     *   2. concat all neighboured JUNK-blocks in this record to one
     *   3. if this record only contains JUNK and is at end set dwNextFramePos
     *      to start of this record, repeat this.
     * } else {
     *   2. concat all neighboured JUNK-blocks.
     *   3. if the JUNK block is at the end, then set dwNextFramePos to
     *      start of this block.
     * }
     */

    return AVIERR_UNSUPPORTED;
}

unsafe extern "system" fn IAVIStream_fnReadData(iface: *mut IAVIStream, fcc: DWORD, lp: *mut core::ffi::c_void, lpread: *mut LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    if fcc == ckidSTREAMHANDLERDATA {
        if !(*This).lpHandlerData.is_null() && (*This).cbHandlerData > 0 {
            if lp.is_null() || *lpread <= 0 {
                *lpread = (*This).cbHandlerData as LONG;
                return (AVIERR_OK) as HRESULT;
            }
            memcpy(
                lp,
                (*This).lpHandlerData as *const core::ffi::c_void,
                min((*This).cbHandlerData as usize, *lpread as usize),
            );
            if (*lpread as DWORD) < (*This).cbHandlerData {
                return AVIERR_BUFFERTOOSMALL;
            }
            return (AVIERR_OK as LONG);
        } else {
            return AVIERR_NODATA;
        }
    } else {
        return ReadExtraChunk(
            core::ptr::addr_of_mut!((*This).extra),
            fcc as FOURCC,
            lp as LPVOID,
            lpread as LPLONG,
        );
    }
}

unsafe extern "system" fn IAVIStream_fnWriteData(iface: *mut IAVIStream, fcc: DWORD, lp: *mut core::ffi::c_void, size: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if lp.is_null() {
        return AVIERR_BADPARAM;
    }
    if size <= 0 {
        return AVIERR_BADSIZE;
    }

    if ((*(*This).paf).uMode & (MMIO_RWMODE as UINT)) == (0 as UINT) {
        return AVIERR_READONLY;
    }

    if (*(*This).paf).dwMoviChunkPos != (0 as DWORD) {
        let mut dwPos: DWORD = AVIFILE_ComputeMoviStart((*This).paf);

        dwPos = dwPos.wrapping_add(
            ((2 as usize) * core::mem::size_of::<DWORD>() + size as usize) as DWORD,
        );
        if dwPos
            >= (*(*This).paf)
                .dwMoviChunkPos
                .wrapping_sub((2 as DWORD) * (core::mem::size_of::<DWORD>() as DWORD))
        {
            return AVIERR_UNSUPPORTED;
        }
    }

    (*(*This).paf).fDirty = TRUE as BOOL;

    if fcc == ckidSTREAMHANDLERDATA {
        if !(*This).lpHandlerData.is_null() {
            return AVIERR_UNSUPPORTED;
        }

        (*This).lpHandlerData = malloc(size as usize) as LPVOID;
        if (*This).lpHandlerData.is_null() {
            return AVIERR_MEMORY;
        }
        (*This).cbHandlerData = size as DWORD;
        memcpy(
            (*This).lpHandlerData as *mut core::ffi::c_void,
            lp,
            size as usize,
        );

        return AVIERR_OK as HRESULT;
    } else {
        return WriteExtraChunk(
            core::ptr::addr_of_mut!((*This).extra),
            fcc as FOURCC,
            lp as LPCVOID,
            size,
        );
    }
}
unsafe extern "system" fn IAVIStream_fnSetInfo(
    iface: *mut IAVIStream,
    info: *mut AVISTREAMINFOW,
    infolen: LONG,
) -> HRESULT {
    // FIXME("(%p,%p,%ld): stub\n", iface, info, infolen);
    E_FAIL
}
unsafe extern "C" fn AVIFILE_AddFrame(This: *mut IAVIStreamImpl, ckid: DWORD, size: DWORD, offset: DWORD, mut flags: DWORD) -> HRESULT {
    let mut n: UINT = 0;

    assert!(!This.is_null());

    match TWOCCFromFOURCC(ckid) {
        cktypeDIBbits => {
            if (*(*This).paf).fInfo.dwFlags & AVIFILEINFO_TRUSTCKTYPE != 0 {
                flags |= AVIIF_KEYFRAME;
            }
        }
        cktypeDIBcompressed => {
            if (*(*This).paf).fInfo.dwFlags & AVIFILEINFO_TRUSTCKTYPE != 0 {
                flags &= !AVIIF_KEYFRAME;
            }
        }
        cktypePALchange => {
            if (*This).sInfo.fccType != streamtypeVIDEO {
                ERR!(b": found palette change in non-video stream!\n\0".as_ptr() as PCHAR);
                return AVIERR_BADFORMAT;
            }

            if (*This).idxFmtChanges.is_null() || (*This).nIdxFmtChanges <= (*This).sInfo.dwFormatChangeCount {
                let new_count: DWORD = (*This).nIdxFmtChanges + 16;
                let new_buffer: *mut core::ffi::c_void = _recalloc(
                    (*This).idxFmtChanges as *mut core::ffi::c_void,
                    new_count as size_t,
                    core::mem::size_of::<AVIINDEXENTRY>() as size_t,
                );
                if new_buffer.is_null() {
                    return AVIERR_MEMORY;
                }
                (*This).idxFmtChanges = new_buffer as *mut AVIINDEXENTRY;
                (*This).nIdxFmtChanges = new_count;
            }

            (*This).sInfo.dwFlags |= AVISTREAMINFO_FORMATCHANGES;
            (*This).sInfo.dwFormatChangeCount = (*This).sInfo.dwFormatChangeCount.wrapping_add(1);
            n = (*This).sInfo.dwFormatChangeCount as UINT;
            (*(*This).idxFmtChanges.offset(n as isize)).ckid = (*This).lLastFrame as DWORD;
            (*(*This).idxFmtChanges.offset(n as isize)).dwFlags = 0;
            (*(*This).idxFmtChanges.offset(n as isize)).dwChunkOffset = offset;
            (*(*This).idxFmtChanges.offset(n as isize)).dwChunkLength = size;

            return (AVIERR_OK as LONG);
        }
        cktypeWAVEbytes => {
            if (*(*This).paf).fInfo.dwFlags & AVIFILEINFO_TRUSTCKTYPE != 0 {
                flags |= AVIIF_KEYFRAME;
            }
        }
        _ => {
            WARN!(
                b": unknown TWOCC 0x%04X found\n\0".as_ptr() as PCHAR,
                TWOCCFromFOURCC(ckid),
            );
        }
    }

    if (*This).lLastFrame == -1 {
        flags |= AVIIF_KEYFRAME;
    }

    if (*This).sInfo.dwSuggestedBufferSize < size {
        (*This).sInfo.dwSuggestedBufferSize = size;
    }

    if (*This).idxFrames.is_null() || (((*This).lLastFrame + 1) as DWORD) >= (*This).nIdxFrames {
        (*This).nIdxFrames += 512;
        (*This).idxFrames = _recalloc(
            (*This).idxFrames as *mut core::ffi::c_void,
            (*This).nIdxFrames as size_t,
            core::mem::size_of::<AVIINDEXENTRY>() as size_t,
        ) as *mut AVIINDEXENTRY;
        if (*This).idxFrames.is_null() {
            return AVIERR_MEMORY;
        }
    }

    (*This).lLastFrame += 1;
    (*(*This).idxFrames.offset((*This).lLastFrame as isize)).ckid = ckid;
    (*(*This).idxFrames.offset((*This).lLastFrame as isize)).dwFlags = flags;
    (*(*This).idxFrames.offset((*This).lLastFrame as isize)).dwChunkOffset = offset;
    (*(*This).idxFrames.offset((*This).lLastFrame as isize)).dwChunkLength = size;

    if (*This).sInfo.dwLength <= (*This).lLastFrame as DWORD {
        (*This).sInfo.dwLength = ((*This).lLastFrame + 1) as DWORD;
    }

    return AVIERR_OK;
}
unsafe extern "C" fn AVIFILE_AddRecord(This: *mut IAVIFileImpl) -> HRESULT {
    assert!(!This.is_null() && !(*This).ppStreams[0 as usize].is_null());

    if (*This).idxRecords.is_null()
        || ((*This).cbIdxRecords as usize).wrapping_div(core::mem::size_of::<AVIINDEXENTRY>())
            <= (*This).nIdxRecords as usize
    {
        let new_count: DWORD = ((*This).cbIdxRecords as usize).wrapping_add(
            (1024 as usize)
                .wrapping_mul(core::mem::size_of::<AVIINDEXENTRY>()),
        ) as DWORD;
        let mem: *mut core::ffi::c_void = _recalloc(
            (*This).idxRecords as *mut core::ffi::c_void,
            1 as usize,
            new_count as usize,
        );
        if !mem.is_null() {
            (*This).cbIdxRecords = new_count;
            (*This).idxRecords = mem as *mut AVIINDEXENTRY;
        } else {
            free((*This).idxRecords as *mut core::ffi::c_void);
            (*This).idxRecords = core::ptr::null_mut();
            return AVIERR_MEMORY;
        }
    }

    assert!(
        ((*This).nIdxRecords as usize)
            < ((*This).cbIdxRecords as usize)
                .wrapping_div(core::mem::size_of::<AVIINDEXENTRY>()),
    );

    let entry = (*This).idxRecords.add((*This).nIdxRecords as usize);
    (*entry).ckid = listtypeAVIRECORD;
    (*entry).dwFlags = AVIIF_LIST as DWORD;
    (*entry).dwChunkOffset = ((*This).ckLastRecord.dwDataOffset as usize).wrapping_sub(
        (2 as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
    ) as DWORD;
    (*entry).dwChunkLength = (*This).ckLastRecord.cksize;
    (*This).nIdxRecords = (*This).nIdxRecords.wrapping_add(1);

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_ComputeMoviStart(This: *mut IAVIFileImpl) -> DWORD {
    let mut dwPos: DWORD;
    let mut nStream: DWORD;

    dwPos = (11 as DWORD)
        .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD)
        .wrapping_add(core::mem::size_of::<MainAVIHeader>() as DWORD);

    nStream = 0;
    while nStream < (*This).fInfo.dwStreams {
        let pStream: *mut IAVIStreamImpl = (*This).ppStreams[nStream as usize];

        dwPos = dwPos.wrapping_add(
            (7 as DWORD)
                .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD)
                .wrapping_add(core::mem::size_of::<AVIStreamHeader>() as DWORD),
        );
        dwPos = dwPos.wrapping_add(
            ((*pStream).cbFormat.wrapping_add(1 as DWORD))
                & !(1 as DWORD),
        );
        if !(*pStream).lpHandlerData.is_null()
            && (*pStream).cbHandlerData > (0 as DWORD)
        {
            dwPos = dwPos.wrapping_add(
                (2 as DWORD)
                    .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD)
                    .wrapping_add(
                        ((*pStream).cbHandlerData.wrapping_add(1 as DWORD))
                            & !(1 as DWORD),
                    ),
            );
        }
        if (*pStream).sInfo.szName[0 as usize] != 0 {
            let len: DWORD = (lstrlenW(
                core::ptr::addr_of_mut!((*pStream).sInfo.szName) as LPCWSTR,
            ) + 1) as DWORD;
            dwPos = dwPos.wrapping_add(
                (2 as DWORD)
                    .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD)
                    .wrapping_add(len & !(1 as DWORD)),
            );
        }
        nStream = nStream.wrapping_add(1);
    }

    if (*This).dwMoviChunkPos == (0 as DWORD) {
        (*This).dwNextFramePos = dwPos;

        if (((dwPos.wrapping_addAVI_HEADERSIZE)
            & !(AVI_HEADERSIZE.wrapping_sub(1 as DWORD)))
            .wrapping_sub(dwPos))
            > (2 as DWORD).wrapping_mul(core::mem::size_of::<DWORD>() as DWORD)
        {
            (*This).dwNextFramePos = (dwPos.wrapping_addAVI_HEADERSIZE)
                & !(AVI_HEADERSIZE.wrapping_sub(1 as DWORD));
        }

        (*This).dwMoviChunkPos =
            (*This).dwNextFramePos.wrapping_sub(core::mem::size_of::<DWORD>() as DWORD);
    }

    dwPos
}
unsafe extern "C" fn AVIFILE_ConstructAVIStream(paf: *mut IAVIFileImpl, nr: DWORD, asi: *const AVISTREAMINFOW) {
    let mut pstream: *mut IAVIStreamImpl = core::ptr::null_mut();

    assert!(!paf.is_null());
    assert!(nr < MAX_AVISTREAMS);
    assert!(!(*paf).ppStreams[nr as usize].is_null());

    pstream = (*paf).ppStreams[nr as usize];

    (*pstream).IAVIStream_iface.lpVtbl = core::ptr::addr_of!(avist_vt) as *const IAVIStreamVtbl;
    (*pstream).ref_ = 0 as LONG;
    (*pstream).paf = paf;
    (*pstream).nStream = nr;
    (*pstream).dwCurrentFrame = (-(1 as i32)) as DWORD;
    (*pstream).lLastFrame = (-(1 as i32)) as LONG;

    if !asi.is_null() {
        memcpy(
            core::ptr::addr_of_mut!((*pstream).sInfo) as *mut core::ffi::c_void,
            asi as *const core::ffi::c_void,
            core::mem::size_of::<AVISTREAMINFOW>() as usize,
        );

        if (*asi).dwLength > 0 {
            (*pstream).idxFrames = calloc(
                ((*asi).dwLength as usize) as _,
                (core::mem::size_of::<AVIINDEXENTRY>() as usize) as _,
            ) as *mut AVIINDEXENTRY;
            if !(*pstream).idxFrames.is_null() {
                (*pstream).nIdxFrames = (*asi).dwLength;
            }
        }
        if (*asi).dwFormatChangeCount > 0 {
            (*pstream).idxFmtChanges = calloc(
                ((*asi).dwFormatChangeCount as usize) as _,
                (core::mem::size_of::<AVIINDEXENTRY>() as usize) as _,
            ) as *mut AVIINDEXENTRY;
            if !(*pstream).idxFmtChanges.is_null() {
                (*pstream).nIdxFmtChanges = (*asi).dwFormatChangeCount;
            }
        }

        (*pstream).sInfo.dwLength = 0 as DWORD;
        (*pstream).sInfo.dwSuggestedBufferSize = 0 as DWORD;
        (*pstream).sInfo.dwFormatChangeCount = 0 as DWORD;
        (*pstream).sInfo.dwEditCount = 1 as DWORD;
        if (*pstream).sInfo.dwSampleSize > 0 {
            SetRectEmpty(core::ptr::addr_of_mut!((*pstream).sInfo.rcFrame));
        }
    }

    (*pstream).sInfo.dwCaps = (AVIFILECAPS_CANREAD | AVIFILECAPS_CANWRITE) as DWORD;
}
unsafe extern "C" fn AVIFILE_DestructAVIStream(This: *mut IAVIStreamImpl) {
    assert!(!This.is_null());

    (*This).dwCurrentFrame = (1 as u32).wrapping_neg() as DWORD;
    (*This).lLastFrame = -(1);
    (*This).paf = core::ptr::null_mut();
    if !(*This).idxFrames.is_null() {
        free((*This).idxFrames as *mut core::ffi::c_void);
        (*This).idxFrames = core::ptr::null_mut();
        (*This).nIdxFrames = 0;
    }
    free((*This).idxFmtChanges as *mut core::ffi::c_void);
    (*This).idxFmtChanges = core::ptr::null_mut();
    if !(*This).lpBuffer.is_null() {
        free((*This).lpBuffer as *mut core::ffi::c_void);
        (*This).lpBuffer = core::ptr::null_mut();
        (*This).cbBuffer = 0;
    }
    if !(*This).lpHandlerData.is_null() {
        free((*This).lpHandlerData as *mut core::ffi::c_void);
        (*This).lpHandlerData = core::ptr::null_mut();
        (*This).cbHandlerData = 0;
    }
    if !(*This).extra.lp.is_null() {
        free((*This).extra.lp as *mut core::ffi::c_void);
        (*This).extra.lp = core::ptr::null_mut();
        (*This).extra.cb = 0;
    }
    if !(*This).lpFormat.is_null() {
        free((*This).lpFormat as *mut core::ffi::c_void);
        (*This).lpFormat = core::ptr::null_mut();
        (*This).cbFormat = 0;
    }
}
unsafe extern "C" fn AVIFILE_LoadFile(This: *mut IAVIFileImpl) -> HRESULT {
    let mut MainAVIHdr: MainAVIHeader = core::mem::zeroed();
    let mut ckRIFF: MMCKINFO = core::mem::zeroed();
    let mut ckLIST1: MMCKINFO = core::mem::zeroed();
    let mut ckLIST2: MMCKINFO = core::mem::zeroed();
    let mut ck: MMCKINFO = core::mem::zeroed();
    let mut pStream: *mut IAVIStreamImpl = core::ptr::null_mut();
    let mut nStream: DWORD = 0;
    let mut hr: HRESULT = 0;

    if (*This).hmmio.is_null() {
        return AVIERR_FILEOPEN;
    }

    memset(
        (*This).ppStreams.as_mut_ptr() as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of_val(&(*This).ppStreams),
    );

    ckRIFF.fccType = formtypeAVI as FOURCC;
    if mmioDescend(
        (*This).hmmio,
        &raw mut ckRIFF,
        core::ptr::null_mut(),
        MMIO_FINDRIFF as UINT,
    ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
    {
        ERR!(b": not an AVI!\n\0".as_ptr() as PCHAR);
        return AVIERR_FILEREAD;
    }

    ckLIST1.fccType = listtypeAVIHEADER as FOURCC;
    hr = FindChunkAndKeepExtras(
        &raw mut (*This).fileextra,
        (*This).hmmio,
        &raw mut ckLIST1,
        &raw mut ckRIFF,
        MMIO_FINDLIST as UINT,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    ck.ckid = ckidAVIMAINHDR as FOURCC;
    hr = FindChunkAndKeepExtras(
        &raw mut (*This).fileextra,
        (*This).hmmio,
        &raw mut ck,
        &raw mut ckLIST1,
        MMIO_FINDCHUNK as UINT,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    if ck.cksize as usize != core::mem::size_of::<MainAVIHeader>() {
        ERR!(
            b": invalid size of %ld for MainAVIHeader!\n\0".as_ptr() as PCHAR,
            ck.cksize,
        );
        return AVIERR_BADFORMAT;
    }
    if mmioRead(
        (*This).hmmio,
        &raw mut MainAVIHdr as HPSTR,
        ck.cksize as LONG,
    ) as DWORD != ck.cksize
    {
        return AVIERR_FILEREAD;
    }

    if MainAVIHdr.dwStreams > MAX_AVISTREAMS as DWORD {
        WARN!(
            b"file contains %lu streams, but only supports %d -- change MAX_AVISTREAMS!\n\0"
                .as_ptr() as PCHAR,
            MainAVIHdr.dwStreams,
            MAX_AVISTREAMS as core::ffi::c_int,
        );
        return AVIERR_UNSUPPORTED;
    }

    if (MainAVIHdr.dwFlags & AVIFILEINFO_COPYRIGHTED) != 0 {
        (*This).uMode &= !(MMIO_RWMODE as UINT);
        (*This).uMode |= MMIO_READ as UINT;
    }

    memset(
        &raw mut (*This).fInfo as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<AVIFILEINFOW>(),
    );
    (*This).fInfo.dwRate = MainAVIHdr.dwMicroSecPerFrame;
    (*This).fInfo.dwScale = 1000000 as DWORD;
    (*This).fInfo.dwMaxBytesPerSec = MainAVIHdr.dwMaxBytesPerSec;
    (*This).fInfo.dwFlags = MainAVIHdr.dwFlags;
    (*This).fInfo.dwCaps = (AVIFILECAPS_CANREAD | AVIFILECAPS_CANWRITE) as DWORD;
    (*This).fInfo.dwLength = MainAVIHdr.dwTotalFrames;
    (*This).fInfo.dwStreams = MainAVIHdr.dwStreams;
    (*This).fInfo.dwSuggestedBufferSize = 0 as DWORD;
    (*This).fInfo.dwWidth = MainAVIHdr.dwWidth;
    (*This).fInfo.dwHeight = MainAVIHdr.dwHeight;
    LoadStringW(
        AVIFILE_hModule as HINSTANCE,
        IDS_AVIFILETYPE as UINT,
        (*This).fInfo.szFileType.as_mut_ptr(),
        ARRAY_SIZE!((*This).fInfo.szFileType) as core::ffi::c_int,
    );

    if mmioAscend(
        (*This).hmmio,
        &raw mut ck,
        0 as UINT,
    ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
    {
        return AVIERR_FILEREAD;
    }

    nStream = 0 as DWORD;
    while nStream < (*This).fInfo.dwStreams {
        if mmioDescend(
            (*This).hmmio,
            &raw mut ckLIST2,
            &raw mut ckLIST1,
            0 as UINT,
        ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
        {
            return AVIERR_FILEREAD;
        }

        if ckLIST2.ckid == FOURCC_LIST as FOURCC
            && ckLIST2.fccType == listtypeSTREAMHEADER as FOURCC
        {
            (*This).ppStreams[nStream as usize] = calloc(
                (1 as core::ffi::c_ulong as size_t) as _,
                (core::mem::size_of::<IAVIStreamImpl>() as size_t) as _,
            ) as *mut IAVIStreamImpl;
            pStream = (*This).ppStreams[nStream as usize];
            if pStream.is_null() {
                return AVIERR_MEMORY;
            }
            AVIFILE_ConstructAVIStream(This, nStream, core::ptr::null());

            ck.ckid = 0 as FOURCC;
            while mmioDescend(
                (*This).hmmio,
                &raw mut ck,
                &raw mut ckLIST2,
                0 as UINT,
            ) as core::ffi::c_ulong == S_OK as core::ffi::c_ulong
            {
                'sw: {
                    if ck.ckid == ckidSTREAMHANDLERDATA {
                        if !(*pStream).lpHandlerData.is_null() {
                            return AVIERR_BADFORMAT;
                        }
                        (*pStream).lpHandlerData =
                            malloc(ck.cksize as size_t) as LPVOID;
                        if (*pStream).lpHandlerData.is_null() {
                            return AVIERR_MEMORY;
                        }
                        (*pStream).cbHandlerData = ck.cksize;

                        if mmioRead(
                            (*This).hmmio,
                            (*pStream).lpHandlerData as HPSTR,
                            ck.cksize as LONG,
                        ) as DWORD != ck.cksize
                        {
                            return AVIERR_FILEREAD;
                        }
                    } else if ck.ckid == ckidSTREAMFORMAT {
                        if !(*pStream).lpFormat.is_null() {
                            return AVIERR_BADFORMAT;
                        }
                        if ck.cksize == 0 as DWORD {
                            break 'sw;
                        }

                        (*pStream).lpFormat =
                            malloc(ck.cksize as size_t) as LPVOID;
                        if (*pStream).lpFormat.is_null() {
                            return AVIERR_MEMORY;
                        }
                        (*pStream).cbFormat = ck.cksize;

                        if mmioRead(
                            (*This).hmmio,
                            (*pStream).lpFormat as HPSTR,
                            ck.cksize as LONG,
                        ) as DWORD != ck.cksize
                        {
                            return AVIERR_FILEREAD;
                        }

                        if (*pStream).sInfo.fccType == streamtypeVIDEO as DWORD {
                            let mut lpbi: LPBITMAPINFOHEADER =
                                (*pStream).lpFormat as LPBITMAPINFOHEADER;

                            if (*lpbi).biClrUsed == 0 as DWORD
                                && ((*lpbi).biBitCount as core::ffi::c_int)
                                    <= 8 as core::ffi::c_int
                            {
                                (*lpbi).biClrUsed = ((1 as DWORD)
                                    << ((*lpbi).biBitCount as u32))
                                    as DWORD;
                            }
                            if (*lpbi).biCompression == BI_RGB as DWORD
                                && (*lpbi).biSizeImage == 0 as DWORD
                            {
                                (*lpbi).biSizeImage =
                                    DIBWIDTHBYTES(*lpbi) * ((*lpbi).biHeight as DWORD);
                            }
                            if (*lpbi).biCompression != BI_RGB as DWORD
                                && ((*lpbi).biBitCount as core::ffi::c_int)
                                    == 8 as core::ffi::c_int
                            {
                                if (*pStream).sInfo.fccHandler == mmioFOURCC('R', 'L', 'E', '0')
                                    || (*pStream).sInfo.fccHandler
                                        == mmioFOURCC('R', 'L', 'E', ' ')
                                {
                                    (*lpbi).biCompression = BI_RLE8 as DWORD;
                                }
                            }
                            if (*lpbi).biCompression == BI_RGB as DWORD
                                && ((*pStream).sInfo.fccHandler
                                    == 0 as DWORD
                                    || (*pStream).sInfo.fccHandler
                                        == mmioFOURCC('N', 'O', 'N', 'E'))
                            {
                                (*pStream).sInfo.fccHandler = comptypeDIB as DWORD;
                            }

                            if IsRectEmpty(
                                core::ptr::addr_of_mut!((*pStream).sInfo.rcFrame) as LPCRECT,
                            ) != 0
                            {
                                SetRect(
                                    core::ptr::addr_of_mut!((*pStream).sInfo.rcFrame),
                                    0 as core::ffi::c_int,
                                    0 as core::ffi::c_int,
                                    (*lpbi).biWidth as core::ffi::c_int,
                                    (*lpbi).biHeight as core::ffi::c_int,
                                );
                            }
                        }
                    } else if ck.ckid == ckidSTREAMHEADER {
                        let mut streamHdr: AVIStreamHeader = core::mem::zeroed();
                        let mut szType: [WCHAR; 25] = core::mem::zeroed();
                        let mut count: UINT = 0;
                        let mut n: LONG = ck.cksize as LONG;

                        if ck.cksize as usize > core::mem::size_of::<AVIStreamHeader>() {
                            n = core::mem::size_of::<AVIStreamHeader>() as LONG;
                        }

                        if mmioRead(
                            (*This).hmmio,
                            &raw mut streamHdr as HPSTR,
                            n,
                        ) != n
                        {
                            return AVIERR_FILEREAD;
                        }

                        (*pStream).sInfo.fccType = streamHdr.fccType as DWORD;
                        (*pStream).sInfo.fccHandler = streamHdr.fccHandler as DWORD;
                        (*pStream).sInfo.dwFlags = streamHdr.dwFlags;
                        (*pStream).sInfo.wPriority = streamHdr.wPriority;
                        (*pStream).sInfo.wLanguage = streamHdr.wLanguage;
                        (*pStream).sInfo.dwInitialFrames = streamHdr.dwInitialFrames;
                        (*pStream).sInfo.dwScale = streamHdr.dwScale;
                        (*pStream).sInfo.dwRate = streamHdr.dwRate;
                        (*pStream).sInfo.dwStart = streamHdr.dwStart;
                        (*pStream).sInfo.dwLength = streamHdr.dwLength;
                        (*pStream).sInfo.dwSuggestedBufferSize =
                            0 as DWORD;
                        (*pStream).sInfo.dwQuality = streamHdr.dwQuality;
                        (*pStream).sInfo.dwSampleSize = streamHdr.dwSampleSize;
                        (*pStream).sInfo.rcFrame.left = streamHdr.rcFrame.left as LONG;
                        (*pStream).sInfo.rcFrame.top = streamHdr.rcFrame.top as LONG;
                        (*pStream).sInfo.rcFrame.right = streamHdr.rcFrame.right as LONG;
                        (*pStream).sInfo.rcFrame.bottom = streamHdr.rcFrame.bottom as LONG;
                        (*pStream).sInfo.dwEditCount = 0 as DWORD;
                        (*pStream).sInfo.dwFormatChangeCount =
                            0 as DWORD;

                        if streamHdr.fccType == streamtypeVIDEO as DWORD {
                            LoadStringW(
                                AVIFILE_hModule as HINSTANCE,
                                IDS_VIDEO as UINT,
                                szType.as_mut_ptr(),
                                ARRAY_SIZE!(szType) as core::ffi::c_int,
                            );
                        } else if streamHdr.fccType == streamtypeAUDIO as DWORD {
                            LoadStringW(
                                AVIFILE_hModule as HINSTANCE,
                                IDS_AUDIO as UINT,
                                szType.as_mut_ptr(),
                                ARRAY_SIZE!(szType) as core::ffi::c_int,
                            );
                        } else {
                            wsprintfW(
                                szType.as_mut_ptr(),
                                RUSTCONV_WSTR_7ACD95412A8E.as_ptr(),
                                &raw mut streamHdr.fccType as *mut core::ffi::c_char,
                            );
                        }

                        count = 0 as UINT;
                        n = nStream as LONG;
                        while (0 as LONG) <= n {
                            if (*(*This).ppStreams[n as usize]).sInfo.fccHandler
                                == streamHdr.fccType as DWORD
                            {
                                count += 1;
                            }
                            n -= 1;
                        }

                        memset(
                            (*pStream).sInfo.szName.as_mut_ptr() as *mut core::ffi::c_void,
                            0 as core::ffi::c_int,
                            core::mem::size_of_val(&(*pStream).sInfo.szName),
                        );

                        wsprintfW(
                            (*pStream).sInfo.szName.as_mut_ptr(),
                            RUSTCONV_WSTR_09B047D3C8B8.as_ptr(),
                            AVIFILE_BasenameW((*This).szFileName as LPCWSTR),
                            szType.as_mut_ptr(),
                            count,
                        );
                    } else if ck.ckid == ckidSTREAMNAME {
                        let mut str: *mut core::ffi::c_char =
                            malloc(ck.cksize as size_t) as *mut core::ffi::c_char;
                        if str.is_null() {
                            return AVIERR_MEMORY;
                        }

                        if mmioRead(
                            (*This).hmmio,
                            str as HPSTR,
                            ck.cksize as LONG,
                        ) as DWORD != ck.cksize
                        {
                            free(str as *mut core::ffi::c_void);
                            return AVIERR_FILEREAD;
                        }

                        MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            str as LPCSTR,
                            -(1 as core::ffi::c_int),
                            (*pStream).sInfo.szName.as_mut_ptr(),
                            ARRAY_SIZE!((*pStream).sInfo.szName) as core::ffi::c_int,
                        );

                        free(str as *mut core::ffi::c_void);
                    } else if ck.ckid == ckidAVIPADDING
                        || ck.ckid == mmioFOURCC('p', 'a', 'd', 'd')
                    {
                    } else {
                        WARN!(
                            b": found extra chunk 0x%08lX\n\0".as_ptr() as PCHAR,
                            ck.ckid,
                        );
                        hr = ReadChunkIntoExtra(
                            &raw mut (*pStream).extra,
                            (*This).hmmio,
                            &raw mut ck,
                        );
                        if hr < 0 as HRESULT {
                            return hr;
                        }
                    }
                }

                if !(*pStream).lpFormat.is_null()
                    && (*pStream).sInfo.fccType == streamtypeAUDIO as DWORD
                {
                    let mut wfx: *mut WAVEFORMATEX = (*pStream).lpFormat as *mut WAVEFORMATEX;
                    (*pStream).sInfo.dwSampleSize = (*wfx).nBlockAlign as DWORD;
                    (*pStream).sInfo.dwScale = 1 as DWORD;
                    (*pStream).sInfo.dwRate = (*wfx).nSamplesPerSec;
                }

                if mmioAscend(
                    (*This).hmmio,
                    &raw mut ck,
                    0 as UINT,
                ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
                {
                    return AVIERR_FILEREAD;
                }
            }
        } else {
            hr = ReadChunkIntoExtra(
                &raw mut (*This).fileextra,
                (*This).hmmio,
                &raw mut ckLIST2,
            );
            if hr < 0 as HRESULT {
                return hr;
            }
        }

        if mmioAscend(
            (*This).hmmio,
            &raw mut ckLIST2,
            0 as UINT,
        ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
        {
            return AVIERR_FILEREAD;
        }

        nStream += 1;
    }

    FindChunkAndKeepExtras(
        &raw mut (*This).fileextra,
        (*This).hmmio,
        &raw mut ck,
        &raw mut ckLIST1,
        0 as UINT,
    );
    if mmioAscend(
        (*This).hmmio,
        &raw mut ckLIST1,
        0 as UINT,
    ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
    {
        return AVIERR_FILEREAD;
    }

    ckLIST1.fccType = listtypeAVIMOVIE as FOURCC;
    hr = FindChunkAndKeepExtras(
        &raw mut (*This).fileextra,
        (*This).hmmio,
        &raw mut ckLIST1,
        &raw mut ckRIFF,
        MMIO_FINDLIST as UINT,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    (*This).dwMoviChunkPos = ckLIST1.dwDataOffset;
    (*This).dwIdxChunkPos = ckLIST1.cksize.wrapping_add(ckLIST1.dwDataOffset);
    if mmioAscend(
        (*This).hmmio,
        &raw mut ckLIST1,
        0 as UINT,
    ) as core::ffi::c_ulong != S_OK as core::ffi::c_ulong
    {
        return AVIERR_FILEREAD;
    }

    ck.ckid = ckidAVINEWINDEX as FOURCC;
    hr = FindChunkAndKeepExtras(
        &raw mut (*This).fileextra,
        (*This).hmmio,
        &raw mut ck,
        &raw mut ckRIFF,
        MMIO_FINDCHUNK as UINT,
    );
    if hr >= 0 as HRESULT && ck.cksize > 0 as DWORD {
        if (AVIFILE_LoadIndex(This, ck.cksize, ckLIST1.dwDataOffset))
            < 0 as HRESULT
        {
            (*This).fInfo.dwFlags &= !AVIFILEINFO_HASINDEX;
        }
    }

    if ((*This).fInfo.dwFlags & AVIFILEINFO_HASINDEX)
        == 0 as DWORD
    {
        nStream = 0 as DWORD;
        while nStream < (*This).fInfo.dwStreams {
            (*(*This).ppStreams[nStream as usize]).lLastFrame =
                -(1 as LONG);
            nStream += 1;
        }

        if mmioSeek(
            (*This).hmmio,
            ((ckLIST1.dwDataOffset as usize)
                .wrapping_add(core::mem::size_of::<DWORD>())) as LONG,
            SEEK_SET as core::ffi::c_int,
        ) == -(1 as LONG)
        {
            ERR!(b": Oops, can't seek back to 'movi' chunk!\n\0".as_ptr() as PCHAR);
            return AVIERR_FILEREAD;
        }

        while mmioDescend(
            (*This).hmmio,
            &raw mut ck,
            &raw mut ckLIST1,
            0 as UINT,
        ) as core::ffi::c_ulong == S_OK as core::ffi::c_ulong
        {
            if ck.ckid != FOURCC_LIST as FOURCC {
                if mmioAscend(
                    (*This).hmmio,
                    &raw mut ck,
                    0 as UINT,
                ) as core::ffi::c_ulong == S_OK as core::ffi::c_ulong
                {
                    nStream = StreamFromFOURCC(ck.ckid) as DWORD;

                    if nStream > (*This).fInfo.dwStreams {
                        return AVIERR_BADFORMAT;
                    }

                    AVIFILE_AddFrame(
                        (*This).ppStreams[nStream as usize],
                        ck.ckid as DWORD,
                        ck.cksize,
                        ck.dwDataOffset.wrapping_sub(
                            (2 as DWORD)
                                .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
                        ),
                        0 as DWORD,
                    );
                } else {
                    nStream = StreamFromFOURCC(ck.ckid) as DWORD;
                    WARN!(b": file seems to be truncated!\n\0".as_ptr() as PCHAR);
                    if nStream <= (*This).fInfo.dwStreams
                        && (*(*This).ppStreams[nStream as usize]).sInfo.dwSampleSize
                            > 0 as DWORD
                    {
                        ck.cksize = mmioSeek(
                            (*This).hmmio,
                            0 as LONG,
                            SEEK_END as core::ffi::c_int,
                        ) as DWORD;
                        if ck.cksize != (-(1 as core::ffi::c_int)) as DWORD {
                            ck.cksize = ck.cksize.wrapping_sub(ck.dwDataOffset);
                            ck.cksize &= !((*(*This).ppStreams[nStream as usize])
                                .sInfo
                                .dwSampleSize
                                .wrapping_sub(1 as DWORD));

                            AVIFILE_AddFrame(
                                (*This).ppStreams[nStream as usize],
                                ck.ckid as DWORD,
                                ck.cksize,
                                ck.dwDataOffset.wrapping_sub(
                                    (2 as DWORD)
                                        .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
                                ),
                                0 as DWORD,
                            );
                        }
                    }
                }
            }
        }
    }

    nStream = 0 as DWORD;
    while nStream < (*This).fInfo.dwStreams {
        let mut sugbuf: DWORD =
            (*(*This).ppStreams[nStream as usize]).sInfo.dwSuggestedBufferSize;
        if (*This).fInfo.dwSuggestedBufferSize < sugbuf {
            (*This).fInfo.dwSuggestedBufferSize = sugbuf;
        }
        nStream += 1;
    }

    FindChunkAndKeepExtras(
        &raw mut (*This).fileextra,
        (*This).hmmio,
        &raw mut ck,
        &raw mut ckRIFF,
        0 as UINT,
    );

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_LoadIndex(This: *const IAVIFileImpl, mut size: DWORD, mut offset: DWORD) -> HRESULT {
    let mut lp: *mut AVIINDEXENTRY;
    let mut pos: DWORD;
    let mut n: DWORD;
    let mut hr: HRESULT = AVIERR_OK as HRESULT;
    let mut bAbsolute: BOOL = TRUE as BOOL;

    lp = malloc(
        (IDX_PER_BLOCK as usize).wrapping_mul(core::mem::size_of::<AVIINDEXENTRY>()),
    ) as *mut AVIINDEXENTRY;
    if lp.is_null() {
        return AVIERR_MEMORY as HRESULT;
    }

    n = 0 as DWORD;
    while n < (*This).fInfo.dwStreams {
        let pStream: *mut IAVIStreamImpl = (*This).ppStreams[n as usize];

        (*pStream).lLastFrame = -(1 as LONG);

        if !(*pStream).idxFrames.is_null() {
            free((*pStream).idxFrames as *mut core::ffi::c_void);
            (*pStream).idxFrames = core::ptr::null_mut();
            (*pStream).nIdxFrames = 0 as DWORD;
        }

        if (*pStream).sInfo.dwSampleSize != 0 as DWORD {
            if n > 0 as DWORD
                && ((*This).fInfo.dwFlags & AVIFILEINFO_ISINTERLEAVED) != 0
            {
                (*pStream).nIdxFrames =
                    (*(*This).ppStreams[0 as usize]).nIdxFrames;
            } else if (*pStream).sInfo.dwSuggestedBufferSize != 0 {
                (*pStream).nIdxFrames =
                    (*pStream).sInfo.dwLength / (*pStream).sInfo.dwSuggestedBufferSize;
            }
        } else {
            (*pStream).nIdxFrames = (*pStream).sInfo.dwLength;
        }

        (*pStream).idxFrames = calloc(
            ((*pStream).nIdxFrames as usize) as _,
            (core::mem::size_of::<AVIINDEXENTRY>()) as _,
        ) as *mut AVIINDEXENTRY;
        if (*pStream).idxFrames.is_null() && (*pStream).nIdxFrames > 0 as DWORD {
            (*pStream).nIdxFrames = 0 as DWORD;
            free(lp as *mut core::ffi::c_void);
            return AVIERR_MEMORY as HRESULT;
        }
    }

    pos = (-(1 as LONG)) as DWORD;
    while size != 0 as DWORD {
        let read: LONG = min(
            (IDX_PER_BLOCK as usize).wrapping_mul(core::mem::size_of::<AVIINDEXENTRY>()),
            size as usize,
        ) as LONG;

        if mmioRead((*This).hmmio, lp as HPSTR, read) != read {
            hr = AVIERR_FILEREAD as HRESULT;
            break;
        }
        size = size.wrapping_sub(read as DWORD);

        if pos == (-(1 as LONG)) as DWORD {
            pos = offset
                .wrapping_sub((*lp).dwChunkOffset)
                .wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
        }

        AVIFILE_ParseIndex(
            This,
            lp,
            read / (core::mem::size_of::<AVIINDEXENTRY>() as LONG),
            pos,
            &mut bAbsolute,
        );
    }

    free(lp as *mut core::ffi::c_void);

    n = 0 as DWORD;
    while n < (*This).fInfo.dwStreams {
        let pStream: *mut IAVIStreamImpl = (*This).ppStreams[n as usize];

        if (*pStream).sInfo.dwSampleSize == 0 as DWORD
            && (*pStream).sInfo.dwLength
                != ((*pStream).lLastFrame + 1 as LONG) as DWORD
        {
            ERR!(
                b"stream %lu length mismatch: dwLength=%lu found=%ld\n\0".as_ptr() as PCHAR,
                n,
                (*pStream).sInfo.dwLength,
                (*pStream).lLastFrame,
            );
        }
        n = n.wrapping_add(1);
    }

    hr
}
unsafe extern "C" fn AVIFILE_ParseIndex(This: *const IAVIFileImpl, mut lp: *mut AVIINDEXENTRY, mut count: LONG, pos: DWORD, bAbsolute: *mut BOOL) -> HRESULT {
    if lp.is_null() {
        return AVIERR_BADPARAM;
    }
    while count > 0 {
        'body: {
            let nStream: WORD = StreamFromFOURCC((*lp).ckid);

            if (*lp).ckid == listtypeAVIRECORD || nStream as i32 == 0x7F {
                break 'body;
            }

            if nStream as DWORD > (*This).fInfo.dwStreams {
                return AVIERR_BADFORMAT;
            }

            if *bAbsolute != 0 && (*lp).dwChunkOffset < (*This).dwMoviChunkPos {
                *bAbsolute = FALSE;
            }

            if *bAbsolute == 0 {
                (*lp).dwChunkOffset = (*lp).dwChunkOffset.wrapping_add(pos);
            }

            if (AVIFILE_AddFrame((*This).ppStreams[nStream as usize], (*lp).ckid, (*lp).dwChunkLength, (*lp).dwChunkOffset, (*lp).dwFlags)) < 0 {
                return AVIERR_MEMORY;
            }
        }
        count -= 1;
        lp = lp.add(1);
    }

    (AVIERR_OK as LONG)
}
unsafe extern "C" fn AVIFILE_ReadBlock(This: *mut IAVIStreamImpl, pos: DWORD, buffer: LPVOID, mut size: DWORD) -> HRESULT {
    assert!(!This.is_null());
    assert!(!(*This).paf.is_null());
    assert!(!(*(*This).paf).hmmio.is_null());
    assert!((*This).sInfo.dwStart <= pos && pos < (*This).sInfo.dwLength);
    assert!(pos <= (*This).lLastFrame as DWORD);

    if size == 0 || size > (*(*This).idxFrames.offset(pos as isize)).dwChunkLength {
        size = (*(*This).idxFrames.offset(pos as isize)).dwChunkLength;
    }

    if buffer.is_null() {
        size += 2 * (core::mem::size_of::<DWORD>() as DWORD);

        if (*This).lpBuffer.is_null() || (*This).cbBuffer < size {
            let maxSize: DWORD = max(size, (*This).sInfo.dwSuggestedBufferSize);
            let new_buffer: *mut ::core::ffi::c_void =
                realloc((*This).lpBuffer as *mut ::core::ffi::c_void, maxSize as usize);
            if new_buffer.is_null() {
                return AVIERR_MEMORY;
            }
            (*This).lpBuffer = new_buffer as LPDWORD;
            (*This).cbBuffer = maxSize;
        }

        if mmioSeek(
            (*(*This).paf).hmmio,
            (*(*This).idxFrames.offset(pos as isize)).dwChunkOffset as LONG,
            (SEEK_SET as LONG),
        ) == -(1 as LONG)
        {
            return AVIERR_FILEREAD;
        }
        if mmioRead((*(*This).paf).hmmio, (*This).lpBuffer as HPSTR, size as LONG) as DWORD != size {
            return AVIERR_FILEREAD;
        }

        if *(*This).lpBuffer.offset(0 as isize)
            != (*(*This).idxFrames.offset(pos as isize)).ckid
            || *(*This).lpBuffer.offset(1 as isize)
                != (*(*This).idxFrames.offset(pos as isize)).dwChunkLength
        {
            ERR!(
                b": block %ld not found at 0x%08lX\n\0".as_ptr() as PCHAR,
                pos,
                (*(*This).idxFrames.offset(pos as isize)).dwChunkOffset,
            );
            ERR!(
                b": Index says: '%4.4s'(0x%08lX) size 0x%08lX\n\0".as_ptr() as PCHAR,
                &raw mut (*(*This).idxFrames.offset(pos as isize)).ckid as *mut ::core::ffi::c_char,
                (*(*This).idxFrames.offset(pos as isize)).ckid,
                (*(*This).idxFrames.offset(pos as isize)).dwChunkLength,
            );
            ERR!(
                b": Data  says: '%4.4s'(0x%08lX) size 0x%08lX\n\0".as_ptr() as PCHAR,
                (*This).lpBuffer.offset(0 as isize) as *mut ::core::ffi::c_char,
                *(*This).lpBuffer.offset(0 as isize),
                *(*This).lpBuffer.offset(1 as isize),
            );
            return AVIERR_FILEREAD;
        }
    } else {
        if mmioSeek(
            (*(*This).paf).hmmio,
            ((*(*This).idxFrames.offset(pos as isize)).dwChunkOffset
                + 2 * (core::mem::size_of::<DWORD>() as DWORD)) as LONG,
            (SEEK_SET as LONG),
        ) == -(1 as LONG)
        {
            return AVIERR_FILEREAD;
        }
        if mmioRead((*(*This).paf).hmmio, buffer as HPSTR, size as LONG) as DWORD != size {
            return AVIERR_FILEREAD;
        }
    }

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_SamplesToBlock(This: *const IAVIStreamImpl, pos: LPLONG, offset: LPLONG) {
    let mut block: LONG;
    assert!(((!This.is_null() as ::core::ffi::c_int) != 0));
    assert!(((!pos.is_null() as ::core::ffi::c_int) != 0));
    assert!(((!offset.is_null() as ::core::ffi::c_int) != 0));
    assert!(((((*This).sInfo.dwSampleSize != 0 as DWORD) as ::core::ffi::c_int) != 0));
    assert!(((((*pos as DWORD) >= (*This).sInfo.dwStart) as ::core::ffi::c_int) != 0));

    *offset = (*pos as DWORD).wrapping_sub((*This).sInfo.dwStart) as LONG;
    *offset = (*offset as DWORD).wrapping_mul((*This).sInfo.dwSampleSize) as LONG;

    block = 0 as LONG;
    while block <= (*This).lLastFrame {
        let chunk = (*(*This).idxFrames.offset(block as isize)).dwChunkLength;
        if chunk <= *offset as DWORD {
            *offset = (*offset as DWORD).wrapping_sub(chunk) as LONG;
        } else {
            break;
        }
        block += 1;
    }

    *pos = block;
}
unsafe extern "C" fn AVIFILE_SaveFile(This: *mut IAVIFileImpl) -> HRESULT {
    let mut MainAVIHdr: MainAVIHeader = _MainAVIHeader {
        dwMicroSecPerFrame: 0,
        dwMaxBytesPerSec: 0,
        dwPaddingGranularity: 0,
        dwFlags: 0,
        dwTotalFrames: 0,
        dwInitialFrames: 0,
        dwStreams: 0,
        dwSuggestedBufferSize: 0,
        dwWidth: 0,
        dwHeight: 0,
        dwReserved: [0; 4],
    };
    let mut pStream: *mut IAVIStreamImpl = core::ptr::null_mut::<IAVIStreamImpl>();
    let mut ckRIFF: MMCKINFO = _MMCKINFO {
        ckid: 0,
        cksize: 0,
        fccType: 0,
        dwDataOffset: 0,
        dwFlags: 0,
    };
    let mut ckLIST1: MMCKINFO = _MMCKINFO {
        ckid: 0,
        cksize: 0,
        fccType: 0,
        dwDataOffset: 0,
        dwFlags: 0,
    };
    let mut ckLIST2: MMCKINFO = _MMCKINFO {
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
    let mut nStream: DWORD = 0;
    let mut dwPos: DWORD = 0;
    let mut hr: HRESULT = 0;

    if (*This).dwMoviChunkPos == 0 as DWORD {
        AVIFILE_ComputeMoviStart(This);
    }

    if (*This).ckLastRecord.dwFlags & MMIO_DIRTY as DWORD != 0 {
        (*This).dwNextFramePos = ((*This).dwNextFramePos as ::core::ffi::c_ulonglong).wrapping_sub(
            (3 as usize).wrapping_mul(core::mem::size_of::<DWORD>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as DWORD;
        if (*This).nIdxRecords > 0 as DWORD {
            (*This).nIdxRecords = (*This).nIdxRecords.wrapping_sub(1);
        }
    }

    AVIFILE_UpdateInfo(This);

    assert!((*This).fInfo.dwScale != 0 as DWORD);

    memset(
        &raw mut MainAVIHdr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<MainAVIHeader>() as size_t,
    );
    MainAVIHdr.dwMicroSecPerFrame = MulDiv(
        (*This).fInfo.dwRate as ::core::ffi::c_int,
        1000000 as ::core::ffi::c_int,
        (*This).fInfo.dwScale as ::core::ffi::c_int,
    ) as DWORD;
    MainAVIHdr.dwMaxBytesPerSec = (*This).fInfo.dwMaxBytesPerSec;
    MainAVIHdr.dwPaddingGranularity = AVI_HEADERSIZE as DWORD;
    MainAVIHdr.dwFlags = (*This).fInfo.dwFlags;
    MainAVIHdr.dwTotalFrames = (*This).fInfo.dwLength;
    MainAVIHdr.dwInitialFrames = 0 as DWORD;
    MainAVIHdr.dwStreams = (*This).fInfo.dwStreams;
    MainAVIHdr.dwSuggestedBufferSize = (*This).fInfo.dwSuggestedBufferSize;
    MainAVIHdr.dwWidth = (*This).fInfo.dwWidth;
    MainAVIHdr.dwHeight = (*This).fInfo.dwHeight;
    MainAVIHdr.dwInitialFrames = (*This).dwInitialFrames;

    mmioSeek(
        (*This).hmmio,
        0 as LONG,
        SEEK_SET as ::core::ffi::c_int,
    );

    ckRIFF.cksize = 0 as DWORD;
    ckRIFF.fccType = formtypeAVI as FOURCC;
    if mmioCreateChunk((*This).hmmio, &raw mut ckRIFF, MMIO_CREATERIFF as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    ckLIST1.cksize = 0 as DWORD;
    ckLIST1.fccType = listtypeAVIHEADER as FOURCC;
    if mmioCreateChunk((*This).hmmio, &raw mut ckLIST1, MMIO_CREATELIST as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    ck.ckid = ckidAVIMAINHDR as FOURCC;
    ck.cksize = core::mem::size_of::<MainAVIHeader>() as DWORD;
    ck.fccType = 0 as FOURCC;
    if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }
    if mmioWrite(
        (*This).hmmio,
        &raw mut MainAVIHdr as HPSTR as *const ::core::ffi::c_char,
        ck.cksize as LONG,
    ) as DWORD
        != ck.cksize
    {
        return AVIERR_FILEWRITE;
    }
    if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    nStream = 0 as DWORD;
    while nStream < (*This).fInfo.dwStreams {
        let mut strHdr: AVIStreamHeader = AVIStreamHeader {
            fccType: 0,
            fccHandler: 0,
            dwFlags: 0,
            wPriority: 0,
            wLanguage: 0,
            dwInitialFrames: 0,
            dwScale: 0,
            dwRate: 0,
            dwStart: 0,
            dwLength: 0,
            dwSuggestedBufferSize: 0,
            dwQuality: 0,
            dwSampleSize: 0,
            rcFrame: AVIStreamHeader__bindgen_ty_1 { left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
        };

        pStream = (*This).ppStreams[nStream as usize];

        ckLIST2.cksize = 0 as DWORD;
        ckLIST2.fccType = listtypeSTREAMHEADER as FOURCC;
        if mmioCreateChunk((*This).hmmio, &raw mut ckLIST2, MMIO_CREATELIST as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }

        strHdr.fccType = (*pStream).sInfo.fccType as FOURCC;
        strHdr.fccHandler = (*pStream).sInfo.fccHandler as FOURCC;
        strHdr.dwFlags = (*pStream).sInfo.dwFlags;
        strHdr.wPriority = (*pStream).sInfo.wPriority;
        strHdr.wLanguage = (*pStream).sInfo.wLanguage;
        strHdr.dwInitialFrames = (*pStream).sInfo.dwInitialFrames;
        strHdr.dwScale = (*pStream).sInfo.dwScale;
        strHdr.dwRate = (*pStream).sInfo.dwRate;
        strHdr.dwStart = (*pStream).sInfo.dwStart;
        strHdr.dwLength = (*pStream).sInfo.dwLength;
        strHdr.dwSuggestedBufferSize = (*pStream).sInfo.dwSuggestedBufferSize;
        strHdr.dwQuality = (*pStream).sInfo.dwQuality;
        strHdr.dwSampleSize = (*pStream).sInfo.dwSampleSize;
        strHdr.rcFrame.left = (*pStream).sInfo.rcFrame.left as SHORT;
        strHdr.rcFrame.top = (*pStream).sInfo.rcFrame.top as SHORT;
        strHdr.rcFrame.right = (*pStream).sInfo.rcFrame.right as SHORT;
        strHdr.rcFrame.bottom = (*pStream).sInfo.rcFrame.bottom as SHORT;

        ck.ckid = ckidSTREAMHEADER as FOURCC;
        ck.cksize = core::mem::size_of::<AVIStreamHeader>() as DWORD;
        if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }
        if mmioWrite(
            (*This).hmmio,
            &raw mut strHdr as HPSTR as *const ::core::ffi::c_char,
            ck.cksize as LONG,
        ) as DWORD
            != ck.cksize
        {
            return AVIERR_FILEWRITE;
        }
        if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }

        ck.ckid = ckidSTREAMFORMAT as FOURCC;
        ck.cksize = (*pStream).cbFormat;
        if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }
        if !(*pStream).lpFormat.is_null() && ck.cksize > 0 as DWORD {
            if mmioWrite(
                (*This).hmmio,
                (*pStream).lpFormat as *const ::core::ffi::c_char,
                ck.cksize as LONG,
            ) as DWORD
                != ck.cksize
            {
                return AVIERR_FILEWRITE;
            }
        }
        if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }

        if !(*pStream).lpHandlerData.is_null()
            && (*pStream).cbHandlerData > 0 as DWORD
        {
            ck.ckid = ckidSTREAMHANDLERDATA as FOURCC;
            ck.cksize = (*pStream).cbHandlerData;
            if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT)
                as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_FILEWRITE;
            }
            if mmioWrite(
                (*This).hmmio,
                (*pStream).lpHandlerData as *const ::core::ffi::c_char,
                ck.cksize as LONG,
            ) as DWORD
                != ck.cksize
            {
                return AVIERR_FILEWRITE;
            }
            if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT)
                as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_FILEWRITE;
            }
        }

        if !(*pStream).extra.lp.is_null() && (*pStream).extra.cb > 0 as DWORD {
            if mmioWrite(
                (*This).hmmio,
                (*pStream).extra.lp as *const ::core::ffi::c_char,
                (*pStream).extra.cb as LONG,
            ) as DWORD
                != (*pStream).extra.cb
            {
                return AVIERR_FILEWRITE;
            }
        }

        if (*pStream).sInfo.szName[0 as usize] != 0 {
            let mut str: LPSTR = core::ptr::null_mut::<CHAR>();

            ck.ckid = ckidSTREAMNAME as FOURCC;
            ck.cksize = (lstrlenW(&raw mut (*pStream).sInfo.szName as *mut WCHAR as LPCWSTR)
                + 1 as ::core::ffi::c_int) as DWORD;
            if ck.cksize & 1 as DWORD != 0 {
                ck.cksize = ck.cksize.wrapping_add(1);
            }
            if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT)
                as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_FILEWRITE;
            }

            str = malloc(ck.cksize as size_t) as LPSTR;
            if str.is_null() {
                return AVIERR_MEMORY;
            }
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut (*pStream).sInfo.szName as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                str,
                ck.cksize as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
            if mmioWrite(
                (*This).hmmio,
                str as *const ::core::ffi::c_char,
                ck.cksize as LONG,
            ) as DWORD
                != ck.cksize
            {
                free(str as *mut ::core::ffi::c_void);
                return AVIERR_FILEWRITE;
            }
            free(str as *mut ::core::ffi::c_void);
            if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT)
                as ::core::ffi::c_ulong
                != S_OK as ::core::ffi::c_ulong
            {
                return AVIERR_FILEWRITE;
            }
        }

        if mmioAscend((*This).hmmio, &raw mut ckLIST2, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }

        nStream = nStream.wrapping_add(1);
    }

    if mmioAscend((*This).hmmio, &raw mut ckLIST1, 0 as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    dwPos = ckLIST1.dwDataOffset.wrapping_add(ckLIST1.cksize);
    if ((*This).dwMoviChunkPos as usize).wrapping_sub(
        (2 as usize).wrapping_mul(core::mem::size_of::<DWORD>() as usize),
    ) > dwPos as usize
    {
        ck.ckid = ckidAVIPADDING as FOURCC;
        ck.cksize = (((*This).dwMoviChunkPos.wrapping_sub(dwPos)) as usize).wrapping_sub(
            (4 as usize).wrapping_mul(core::mem::size_of::<DWORD>() as usize),
        ) as DWORD;
        assert!(ck.cksize as LONG >= 0 as LONG);

        if mmioCreateChunk((*This).hmmio, &raw mut ck, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }
        if mmioSeek(
            (*This).hmmio,
            ck.cksize as LONG,
            SEEK_CUR as ::core::ffi::c_int,
        ) == -(1 as LONG)
        {
            return AVIERR_FILEWRITE;
        }
        if mmioAscend((*This).hmmio, &raw mut ck, 0 as UINT)
            as ::core::ffi::c_ulong
            != S_OK as ::core::ffi::c_ulong
        {
            return AVIERR_FILEWRITE;
        }
    }

    mmioSeek(
        (*This).hmmio,
        ((*This).dwMoviChunkPos as usize).wrapping_sub(
            (2 as usize).wrapping_mul(core::mem::size_of::<DWORD>() as usize),
        ) as LONG,
        SEEK_SET as ::core::ffi::c_int,
    );
    ckLIST1.cksize = 0 as DWORD;
    ckLIST1.fccType = listtypeAVIMOVIE as FOURCC;
    if mmioCreateChunk((*This).hmmio, &raw mut ckLIST1, MMIO_CREATELIST as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }
    if mmioSeek(
        (*This).hmmio,
        (*This).dwNextFramePos as LONG,
        SEEK_SET as ::core::ffi::c_int,
    ) == -(1 as LONG)
    {
        return AVIERR_FILEWRITE;
    }
    if mmioAscend((*This).hmmio, &raw mut ckLIST1, 0 as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    hr = AVIFILE_SaveIndex(This);
    if hr < 0 as HRESULT {
        return hr;
    }

    if !(*This).fileextra.lp.is_null() && (*This).fileextra.cb > 0 as DWORD {
        if mmioWrite(
            (*This).hmmio,
            (*This).fileextra.lp as *const ::core::ffi::c_char,
            (*This).fileextra.cb as LONG,
        ) as DWORD
            != (*This).fileextra.cb
        {
            return AVIERR_FILEWRITE;
        }
    }

    if mmioAscend((*This).hmmio, &raw mut ckRIFF, 0 as UINT)
        as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    memset(
        &raw mut ckRIFF as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<MMCKINFO>() as size_t,
    );
    mmioWrite(
        (*This).hmmio,
        &raw mut ckRIFF as HPSTR as *const ::core::ffi::c_char,
        core::mem::size_of::<MMCKINFO>() as LONG,
    );
    mmioFlush((*This).hmmio, 0 as UINT);

    (AVIERR_OK as LONG)
}
unsafe extern "C" fn AVIFILE_SaveIndex(This: *const IAVIFileImpl) -> HRESULT {
    let mut pStream: *mut IAVIStreamImpl = core::ptr::null_mut::<IAVIStreamImpl>();
    let mut idx: AVIINDEXENTRY = _AVIINDEXENTRY {
        ckid: 0,
        dwFlags: 0,
        dwChunkOffset: 0,
        dwChunkLength: 0,
    };
    let mut ck: MMCKINFO = _MMCKINFO {
        ckid: 0,
        cksize: 0,
        fccType: 0,
        dwDataOffset: 0,
        dwFlags: 0,
    };
    let mut nStream: DWORD = 0;
    let mut n: LONG = 0;

    ck.ckid = ckidAVINEWINDEX as FOURCC;
    ck.cksize = 0 as DWORD;
    if mmioCreateChunk((*This).hmmio, core::ptr::addr_of_mut!(ck), 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    if ((*This).fInfo.dwFlags & AVIFILEINFO_ISINTERLEAVED) != 0 {
        let mut lInitialFrames: LONG = 0 as LONG;
        let mut stepsize: LONG = 0;
        let mut i: LONG = 0;

        if (*(*This).ppStreams[0 as usize]).sInfo.dwSampleSize == 0 as DWORD {
            stepsize = 1 as LONG;
        } else {
            stepsize = AVIStreamTimeToSample(
                core::ptr::addr_of_mut!((*(*This).ppStreams[0 as usize]).IAVIStream_iface),
                1000000 as LONG,
            );
        }

        assert!(stepsize > 0 as LONG);

        nStream = 0 as DWORD;
        while nStream < (*This).fInfo.dwStreams {
            if (lInitialFrames as DWORD) < (*(*This).ppStreams[nStream as usize]).sInfo.dwInitialFrames {
                lInitialFrames = (*(*This).ppStreams[nStream as usize]).sInfo.dwInitialFrames as LONG;
            }
            nStream = nStream.wrapping_add(1);
        }

        i = -lInitialFrames;
        while i < ((*This).fInfo.dwLength as LONG) - lInitialFrames {
            let mut nFrame: DWORD = (lInitialFrames + i) as DWORD;

            assert!(nFrame < (*This).nIdxRecords);

            idx.ckid = listtypeAVIRECORD;
            idx.dwFlags = AVIIF_LIST as DWORD;
            idx.dwChunkLength = (*(*This).idxRecords.offset(nFrame as isize)).dwChunkLength;
            idx.dwChunkOffset = (*(*This).idxRecords.offset(nFrame as isize))
                .dwChunkOffset
                .wrapping_sub((*This).dwMoviChunkPos);
            if mmioWrite(
                (*This).hmmio,
                core::ptr::addr_of_mut!(idx) as HPSTR as *const ::core::ffi::c_char,
                ::core::mem::size_of::<AVIINDEXENTRY>() as LONG,
            ) as usize
                != ::core::mem::size_of::<AVIINDEXENTRY>() as usize
            {
                return AVIERR_FILEWRITE;
            }

            nStream = 0 as DWORD;
            while nStream < (*This).fInfo.dwStreams {
                pStream = (*This).ppStreams[nStream as usize];

                if !(-((*pStream).sInfo.dwInitialFrames as LONG) > i) {
                    if (*pStream).sInfo.dwInitialFrames < lInitialFrames as DWORD {
                        nFrame = nFrame.wrapping_sub(
                            (lInitialFrames as DWORD).wrapping_sub((*pStream).sInfo.dwInitialFrames),
                        );
                    }

                    if !((*pStream).lLastFrame as DWORD <= nFrame) {
                        if ((*pStream).sInfo.dwFlags & AVISTREAMINFO_FORMATCHANGES) != 0
                            && (*pStream).sInfo.dwFormatChangeCount != 0 as DWORD
                            && !(*pStream).idxFmtChanges.is_null()
                        {
                            let mut pos: DWORD = 0;
                            pos = 0 as DWORD;
                            while pos < (*pStream).sInfo.dwFormatChangeCount {
                                if (*(*pStream).idxFmtChanges.offset(pos as isize)).ckid == nFrame {
                                    idx.dwFlags = AVIIF_NOTIME as DWORD;
                                    idx.ckid = MAKEAVICKID((cktypePALchange as DWORD), (*pStream).nStream);
                                    idx.dwChunkLength = (*(*pStream).idxFmtChanges.offset(pos as isize)).dwChunkLength;
                                    idx.dwChunkOffset = (*(*pStream).idxFmtChanges.offset(pos as isize))
                                        .dwChunkOffset
                                        .wrapping_sub((*This).dwMoviChunkPos);

                                    if mmioWrite(
                                        (*This).hmmio,
                                        core::ptr::addr_of_mut!(idx) as HPSTR as *const ::core::ffi::c_char,
                                        ::core::mem::size_of::<AVIINDEXENTRY>() as LONG,
                                    ) as usize
                                        != ::core::mem::size_of::<AVIINDEXENTRY>() as usize
                                    {
                                        return AVIERR_FILEWRITE;
                                    }
                                    break;
                                } else {
                                    pos = pos.wrapping_add(1);
                                }
                            }
                        }

                        idx.ckid = (*(*pStream).idxFrames.offset(nFrame as isize)).ckid;
                        idx.dwFlags = (*(*pStream).idxFrames.offset(nFrame as isize)).dwFlags;
                        idx.dwChunkLength = (*(*pStream).idxFrames.offset(nFrame as isize)).dwChunkLength;
                        idx.dwChunkOffset = (*(*pStream).idxFrames.offset(nFrame as isize))
                            .dwChunkOffset
                            .wrapping_sub((*This).dwMoviChunkPos);
                        if mmioWrite(
                            (*This).hmmio,
                            core::ptr::addr_of_mut!(idx) as HPSTR as *const ::core::ffi::c_char,
                            ::core::mem::size_of::<AVIINDEXENTRY>() as LONG,
                        ) as usize
                            != ::core::mem::size_of::<AVIINDEXENTRY>() as usize
                        {
                            return AVIERR_FILEWRITE;
                        }
                    }
                }
                nStream = nStream.wrapping_add(1);
            }
            i += stepsize;
        }
    } else {
        nStream = 0 as DWORD;
        while nStream < (*This).fInfo.dwStreams {
            pStream = (*This).ppStreams[nStream as usize];

            n = 0 as LONG;
            while n <= (*pStream).lLastFrame {
                if ((*pStream).sInfo.dwFlags & AVISTREAMINFO_FORMATCHANGES) != 0
                    && ((*pStream).sInfo.dwFormatChangeCount != 0 as DWORD)
                {
                    let mut pos_0: DWORD = 0;
                    pos_0 = 0 as DWORD;
                    while pos_0 < (*pStream).sInfo.dwFormatChangeCount {
                        if (*(*pStream).idxFmtChanges.offset(pos_0 as isize)).ckid == n as DWORD {
                            idx.dwFlags = AVIIF_NOTIME as DWORD;
                            idx.ckid = MAKEAVICKID((cktypePALchange as DWORD), (*pStream).nStream);
                            idx.dwChunkLength = (*(*pStream).idxFmtChanges.offset(pos_0 as isize)).dwChunkLength;
                            idx.dwChunkOffset = (*(*pStream).idxFmtChanges.offset(pos_0 as isize))
                                .dwChunkOffset
                                .wrapping_sub((*This).dwMoviChunkPos);
                            if mmioWrite(
                                (*This).hmmio,
                                core::ptr::addr_of_mut!(idx) as HPSTR as *const ::core::ffi::c_char,
                                ::core::mem::size_of::<AVIINDEXENTRY>() as LONG,
                            ) as usize
                                != ::core::mem::size_of::<AVIINDEXENTRY>() as usize
                            {
                                return AVIERR_FILEWRITE;
                            }
                            break;
                        } else {
                            pos_0 = pos_0.wrapping_add(1);
                        }
                    }
                }

                idx.ckid = (*(*pStream).idxFrames.offset(n as isize)).ckid;
                idx.dwFlags = (*(*pStream).idxFrames.offset(n as isize)).dwFlags;
                idx.dwChunkLength = (*(*pStream).idxFrames.offset(n as isize)).dwChunkLength;
                idx.dwChunkOffset = (*(*pStream).idxFrames.offset(n as isize))
                    .dwChunkOffset
                    .wrapping_sub((*This).dwMoviChunkPos);

                if mmioWrite(
                    (*This).hmmio,
                    core::ptr::addr_of_mut!(idx) as HPSTR as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<AVIINDEXENTRY>() as LONG,
                ) as usize
                    != ::core::mem::size_of::<AVIINDEXENTRY>() as usize
                {
                    return AVIERR_FILEWRITE;
                }
                n += 1;
            }
            nStream = nStream.wrapping_add(1);
        }
    }

    if mmioAscend((*This).hmmio, core::ptr::addr_of_mut!(ck), 0 as UINT) as ::core::ffi::c_ulong
        != S_OK as ::core::ffi::c_ulong
    {
        return AVIERR_FILEWRITE;
    }

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_SearchStream(This: *const IAVIFileImpl, fcc: DWORD, mut lSkip: LONG) -> ULONG {
    let mut i: UINT;
    let mut nStream: UINT;
    assert!(lSkip >= 0);
    if fcc != 0 {
        nStream = (1 as ULONG).wrapping_neg() as UINT;
        i = 0;
        while (i as DWORD) < (*This).fInfo.dwStreams {
            assert!((*This).ppStreams[i as usize] != core::ptr::null_mut());
            if (*(*This).ppStreams[i as usize]).sInfo.fccType == fcc {
                if lSkip == 0 {
                    nStream = i;
                    break;
                } else {
                    lSkip = lSkip.wrapping_sub(1);
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        nStream = lSkip as UINT;
    }
    nStream as ULONG
}
unsafe extern "C" fn AVIFILE_UpdateInfo(This: *mut IAVIFileImpl) {
    let mut i: UINT = 0;

    assert!((((!This.is_null()) as ::core::ffi::c_int) != 0));

    (*This).fInfo.dwMaxBytesPerSec = 0;
    (*This).fInfo.dwCaps = (AVIFILECAPS_CANREAD | AVIFILECAPS_CANWRITE) as DWORD;
    (*This).fInfo.dwSuggestedBufferSize = 0;
    (*This).fInfo.dwWidth = 0;
    (*This).fInfo.dwHeight = 0;
    (*This).fInfo.dwScale = 0;
    (*This).fInfo.dwRate = 0;
    (*This).fInfo.dwLength = 0;
    (*This).dwInitialFrames = 0;

    i = 0;
    while (i as DWORD) < (*This).fInfo.dwStreams {
        let psi: *mut AVISTREAMINFOW = core::ptr::addr_of_mut!((*(*This).ppStreams[i as usize]).sInfo);
        let mut n: DWORD;

        assert!(((((!(*This).ppStreams[i as usize].is_null())) as ::core::ffi::c_int) != 0));

        assert!(((((*psi).dwScale != 0) as ::core::ffi::c_int) != 0));
        assert!(((((*psi).dwRate != 0) as ::core::ffi::c_int) != 0));

        if i == 0 {
            (*This).fInfo.dwScale = (*psi).dwScale;
            (*This).fInfo.dwRate = (*psi).dwRate;
            (*This).fInfo.dwLength = (*psi).dwLength;
        } else {
            n = AVIStreamSampleToSample(
                core::ptr::addr_of_mut!((*(*This).ppStreams[0]).IAVIStream_iface),
                core::ptr::addr_of_mut!((*(*This).ppStreams[i as usize]).IAVIStream_iface),
                (*psi).dwLength as LONG,
            ) as DWORD;
            if (*This).fInfo.dwLength < n {
                (*This).fInfo.dwLength = n;
            }
        }

        if (*This).dwInitialFrames < (*psi).dwInitialFrames {
            (*This).dwInitialFrames = (*psi).dwInitialFrames;
        }

        if (*This).fInfo.dwSuggestedBufferSize < (*psi).dwSuggestedBufferSize {
            (*This).fInfo.dwSuggestedBufferSize = (*psi).dwSuggestedBufferSize;
        }

        if (*psi).dwSampleSize != 0 {
            (*This).fInfo.dwMaxBytesPerSec = (*This).fInfo.dwMaxBytesPerSec.wrapping_add(
                MulDiv(
                    (*psi).dwSampleSize as ::core::ffi::c_int,
                    (*psi).dwRate as ::core::ffi::c_int,
                    (*psi).dwScale as ::core::ffi::c_int,
                ) as DWORD,
            );
        } else {
            (*This).fInfo.dwMaxBytesPerSec = (*This).fInfo.dwMaxBytesPerSec.wrapping_add(
                MulDiv(
                    (*psi).dwSuggestedBufferSize as ::core::ffi::c_int,
                    (*psi).dwRate as ::core::ffi::c_int,
                    (*psi).dwScale as ::core::ffi::c_int,
                ) as DWORD,
            );

            n = ((*psi).rcFrame.right - (*psi).rcFrame.left) as DWORD;
            if (*This).fInfo.dwWidth < n {
                (*This).fInfo.dwWidth = n;
            }
            n = ((*psi).rcFrame.bottom - (*psi).rcFrame.top) as DWORD;
            if (*This).fInfo.dwHeight < n {
                (*This).fInfo.dwHeight = n;
            }
        }

        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn AVIFILE_WriteBlock(This: *mut IAVIStreamImpl, block: DWORD, ckid: FOURCC, flags: DWORD, buffer: LPCVOID, size: LONG) -> HRESULT {
    let mut ck: MMCKINFO = core::mem::zeroed();

    ck.ckid = ckid;
    ck.cksize = size as DWORD;
    ck.fccType = 0;

    if (*(*This).paf).dwMoviChunkPos == 0 {
        AVIFILE_ComputeMoviStart((*This).paf);
    }

    if mmioSeek((*(*This).paf).hmmio, (*(*This).paf).dwNextFramePos as LONG, (SEEK_SET as LONG)) == -1 {
        return AVIERR_FILEWRITE;
    }

    if mmioCreateChunk((*(*This).paf).hmmio, &raw mut ck, 0) as ::core::ffi::c_ulong != S_OK as ::core::ffi::c_ulong {
        return AVIERR_FILEWRITE;
    }
    if !buffer.is_null() && size > 0 {
        if mmioWrite((*(*This).paf).hmmio, buffer as *const ::core::ffi::c_char, size) != size {
            return AVIERR_FILEWRITE;
        }
    }
    if mmioAscend((*(*This).paf).hmmio, &raw mut ck, 0) as ::core::ffi::c_ulong != S_OK as ::core::ffi::c_ulong {
        return AVIERR_FILEWRITE;
    }

    (*(*This).paf).fDirty = (TRUE as i32);
    (*(*This).paf).dwNextFramePos = mmioSeek((*(*This).paf).hmmio, 0, (SEEK_CUR as LONG)) as DWORD;

    return AVIFILE_AddFrame(
        This,
        ckid,
        size as DWORD,
        ck.dwDataOffset.wrapping_sub(2 * (::core::mem::size_of::<DWORD>() as DWORD)),
        flags,
    );
}

// COM vtable tables — generated from avifile.c by vtbl_gen.py
/// avifile.c:247 `static const IUnknownVtbl unk_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static unk_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(IUnknown_fnQueryInterface),
    AddRef: Some(IUnknown_fnAddRef),
    Release: Some(IUnknown_fnRelease),
};

/// avifile.c:481 `static const IAVIFileVtbl avif_vt`  (slot order: rust:types_amd64.rs)
pub static avif_vt: IAVIFileVtbl = IAVIFileVtbl {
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

/// avifile.c:632 `static const IPersistFileVtbl pf_vt`  (slot order: com-sys/bindgen_i386.rs)
pub static pf_vt: IPersistFileVtbl = IPersistFileVtbl {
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

/// avifile.c:1315 `static const IAVIStreamVtbl avist_vt`  (slot order: rust:types_amd64.rs)
pub static avist_vt: IAVIStreamVtbl = IAVIStreamVtbl {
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
