use crate::avifil32::api::AVIStreamAddRef;
use crate::avifil32::api::AVIStreamInfoW;
use crate::avifil32::api::AVIStreamRelease;
use crate::avifil32::api::AVIStreamSampleToTime;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct _ITmpFileImpl {
    pub IAVIFile_iface: IAVIFile,
    pub ref_: LONG,
    pub fInfo: AVIFILEINFOW,
    pub ppStreams: *mut PAVISTREAM,
}

pub type ITmpFileImpl = _ITmpFileImpl;
unsafe extern "C" fn impl_from_IAVIFile(iface: *mut IAVIFile) -> *mut ITmpFileImpl {
    (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(ITmpFileImpl, IAVIFile_iface) as ULONG_PTR,
    ) as *mut ITmpFileImpl
}

unsafe extern "system" fn ITmpFile_fnQueryInterface(iface: *mut IAVIFile, refiid: REFIID, obj: *mut LPVOID) -> HRESULT {
    let This: *mut ITmpFileImpl = impl_from_IAVIFile(iface);

    if IsEqualGUID!(&IID_IUnknown, refiid) != false ||
        IsEqualGUID!(&IID_IAVIFile, refiid) != false {
        *obj = iface as LPVOID;
        IAVIFile_AddRef(iface);

        return S_OK;
    }

    return OLE_E_ENUM_NOMORE;
}

unsafe extern "system" fn ITmpFile_fnAddRef(iface: *mut IAVIFile) -> ULONG {
    let This: *mut ITmpFileImpl = impl_from_IAVIFile(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    ref_0
}

unsafe extern "system" fn ITmpFile_fnRelease(iface: *mut IAVIFile) -> ULONG {
    let This: *mut ITmpFileImpl = impl_from_IAVIFile(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        let mut i: core::ffi::c_uint = 0;
        while i < (*This).fInfo.dwStreams {
            if !(*(*This).ppStreams.offset(i as isize)).is_null() {
                AVIStreamRelease(*(*This).ppStreams.offset(i as isize));
                *(*This).ppStreams.offset(i as isize) = core::ptr::null_mut();
            }
            i = i.wrapping_add(1);
        }
        free(This as *mut core::ffi::c_void);
    }
    ref_
}
unsafe extern "system" fn ITmpFile_fnInfo(
    iface: *mut IAVIFile,
    afi: *mut AVIFILEINFOW,
    size: LONG,
) -> HRESULT {
    let This: *mut ITmpFileImpl = impl_from_IAVIFile(iface);

    if afi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    memcpy(
        afi as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).fInfo) as *const core::ffi::c_void,
        min(
            (size as DWORD) as usize,
            core::mem::size_of::<AVIFILEINFOW>(),
        ),
    );

    if ((size as DWORD) as usize) < core::mem::size_of::<AVIFILEINFOW>() {
        return AVIERR_BUFFERTOOSMALL;
    }
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn ITmpFile_fnGetStream(
    iface: *mut IAVIFile,
    avis: *mut PAVISTREAM,
    fccType: DWORD,
    mut lParam: LONG,
) -> HRESULT {
    let This: *mut ITmpFileImpl = impl_from_IAVIFile(iface);

    let mut nStream: ULONG = (1 as u32).wrapping_neg() as ULONG;

    if avis.is_null() || lParam < 0 {
        return AVIERR_BADPARAM;
    }

    if fccType != streamtypeANY {
        let mut i: ULONG = 0 as ULONG;

        while i < (*This).fInfo.dwStreams {
            let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();
            let mut hr: HRESULT;

            hr = AVIStreamInfoW(
                *(*This).ppStreams.offset(i as isize),
                core::ptr::addr_of_mut!(sInfo),
                core::mem::size_of::<AVISTREAMINFOW>() as LONG,
            );
            if hr < 0 {
                return hr;
            }

            if sInfo.fccType == fccType {
                if lParam == 0 {
                    nStream = i;
                    break;
                } else {
                    lParam -= 1;
                }
            }

            i = i.wrapping_add(1);
        }
    } else {
        nStream = lParam as ULONG;
    }

    if nStream < (*This).fInfo.dwStreams && !(*(*This).ppStreams.offset(nStream as isize)).is_null() {
        *avis = *(*This).ppStreams.offset(nStream as isize);
        AVIStreamAddRef(*avis);

        return (AVIERR_OK as LONG);
    }

    AVIERR_NODATA
}
unsafe extern "system" fn ITmpFile_fnCreateStream(
    iface: *mut IAVIFile,
    avis: *mut PAVISTREAM,
    asi: *mut AVISTREAMINFOW,
) -> HRESULT {
    // TRACE("(%p,%p,%p)\n",iface,avis,asi);
    AVIERR_UNSUPPORTED
}
unsafe extern "system" fn ITmpFile_fnWriteData(
    iface: *mut IAVIFile,
    ckid: DWORD,
    lpData: LPVOID,
    size: LONG,
) -> HRESULT {
    // TRACE("(%p,0x%08lX,%p,%ld)\n", iface, ckid, lpData, size);
    AVIERR_UNSUPPORTED
}
unsafe extern "system" fn ITmpFile_fnReadData(
    iface: *mut IAVIFile,
    ckid: DWORD,
    lpData: LPVOID,
    size: *mut LONG,
) -> HRESULT {
    // TRACE("(%p,0x%08lX,%p,%p)\n", iface, ckid, lpData, size);
    AVIERR_UNSUPPORTED
}
unsafe extern "system" fn ITmpFile_fnEndRecord(iface: *mut IAVIFile) -> HRESULT {
    // TRACE("(%p)\n",iface);
    (AVIERR_OK as LONG)
}
unsafe extern "system" fn ITmpFile_fnDeleteStream(
    iface: *mut IAVIFile,
    fccType: DWORD,
    lParam: LONG,
) -> HRESULT {
    // TRACE("(%p,0x%08lX,%ld)\n", iface, fccType, lParam);
    AVIERR_UNSUPPORTED
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_CreateAVITempFile(mut nStreams: ::core::ffi::c_int, mut ppStreams: *const PAVISTREAM) -> PAVIFILE {
    let mut tmpFile: *mut ITmpFileImpl = core::ptr::null_mut();
    let mut i: ::core::ffi::c_int;

    tmpFile = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<ITmpFileImpl>() as size_t) as _,
    ) as *mut ITmpFileImpl;
    if tmpFile.is_null() {
        return core::ptr::null_mut();
    }

    (*tmpFile).IAVIFile_iface.lpVtbl = &raw const itmpft as *const IAVIFileVtbl;
    (*tmpFile).ref_ = 1 as LONG;
    memset(
        &raw mut (*tmpFile).fInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<AVIFILEINFOW>() as size_t,
    );

    (*tmpFile).fInfo.dwStreams = nStreams as DWORD;
    (*tmpFile).ppStreams = malloc(
        (nStreams as size_t).wrapping_mul(core::mem::size_of::<PAVISTREAM>() as size_t),
    ) as *mut PAVISTREAM;
    if (*tmpFile).ppStreams.is_null() {
        free(tmpFile as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    }

    i = 0 as ::core::ffi::c_int;
    while i < nStreams {
        let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();

        (*(*tmpFile).ppStreams.offset(i as isize)) = *ppStreams.offset(i as isize);

        AVIStreamAddRef(*ppStreams.offset(i as isize));
        AVIStreamInfoW(
            *ppStreams.offset(i as isize),
            &raw mut sInfo,
            ::core::mem::size_of::<AVISTREAMINFOW>() as LONG,
        );
        if i == 0 as ::core::ffi::c_int {
            (*tmpFile).fInfo.dwScale = sInfo.dwScale;
            (*tmpFile).fInfo.dwRate = sInfo.dwRate;
            if sInfo.dwScale == 0 || sInfo.dwRate == 0 {
                (*tmpFile).fInfo.dwScale = 1 as DWORD;
                (*tmpFile).fInfo.dwRate = 100 as DWORD;
            }
        }

        if (*tmpFile).fInfo.dwSuggestedBufferSize < sInfo.dwSuggestedBufferSize {
            (*tmpFile).fInfo.dwSuggestedBufferSize = sInfo.dwSuggestedBufferSize;
        }

        {
            let mut tmp: DWORD;

            tmp = MulDiv(
                AVIStreamSampleToTime(*ppStreams.offset(i as isize), sInfo.dwLength as LONG)
                    as ::core::ffi::c_int,
                (*tmpFile).fInfo.dwScale as ::core::ffi::c_int,
                (*tmpFile).fInfo.dwRate.wrapping_mul(1000 as DWORD)
                    as ::core::ffi::c_int,
            ) as DWORD;
            if (*tmpFile).fInfo.dwLength < tmp {
                (*tmpFile).fInfo.dwLength = tmp;
            }

            tmp = (sInfo.rcFrame.right - sInfo.rcFrame.left) as DWORD;
            if (*tmpFile).fInfo.dwWidth < tmp {
                (*tmpFile).fInfo.dwWidth = tmp;
            }
            tmp = (sInfo.rcFrame.bottom - sInfo.rcFrame.top) as DWORD;
            if (*tmpFile).fInfo.dwHeight < tmp {
                (*tmpFile).fInfo.dwHeight = tmp;
            }
        }
        i += 1;
    }

    &raw mut (*tmpFile).IAVIFile_iface
}

// COM vtable tables — generated from tmpfile.c by vtbl_gen.py
/// tmpfile.c:207 `static const IAVIFileVtbl itmpft`  (slot order: rust:types_amd64.rs)
pub static itmpft: IAVIFileVtbl = IAVIFileVtbl {
    QueryInterface: Some(ITmpFile_fnQueryInterface),
    AddRef: Some(ITmpFile_fnAddRef),
    Release: Some(ITmpFile_fnRelease),
    Info: Some(ITmpFile_fnInfo),
    GetStream: Some(ITmpFile_fnGetStream),
    CreateStream: Some(ITmpFile_fnCreateStream),
    WriteData: Some(ITmpFile_fnWriteData),
    ReadData: Some(ITmpFile_fnReadData),
    EndRecord: Some(ITmpFile_fnEndRecord),
    DeleteStream: Some(ITmpFile_fnDeleteStream),
};
