use crate::avifil32::api::AVIStreamGetFrame;
use crate::avifil32::api::AVIStreamGetFrameClose;
use crate::avifil32::api::AVIStreamGetFrameOpen;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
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
    pub lpCur: LPVOID,
    pub lpbiPrev: LPBITMAPINFOHEADER,
    pub lpPrev: LPVOID,
    pub lpbiOutput: LPBITMAPINFOHEADER,
    pub cbOutput: LONG,
    pub lpbiInput: LPBITMAPINFOHEADER,
    pub cbInput: LONG,
}

pub type IAVIStreamImpl = _IAVIStreamImpl;
pub type PIAVIStreamImpl = *mut _IAVIStreamImpl;
unsafe extern "C" fn impl_from_IAVIStream(iface: *mut IAVIStream) -> *mut IAVIStreamImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(IAVIStreamImpl, IAVIStream_iface)) as *mut IAVIStreamImpl
}
unsafe extern "C" fn AVIFILE_Reset(This: *mut IAVIStreamImpl) {
    (*This).lCurrent = -1 as LONG;
    (*This).lLastKey = 0 as LONG;
    (*This).dwLastQuality = ICQUALITY_HIGH as DWORD;
    (*This).dwUnusedBytes = 0 as DWORD;
}

unsafe extern "system" fn ICMStream_fnQueryInterface(iface: *mut IAVIStream, refiid: *const IID, obj: *mut LPVOID) -> HRESULT {
    let This = impl_from_IAVIStream(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, refiid) != false ||
        IsEqualGUID!(&raw const IID_IAVIStream, refiid) != false {
        *obj = &raw mut (*This).IAVIStream_iface as LPVOID;
        IAVIStream_AddRef(iface);

        return S_OK;
    }

    return OLE_E_ENUM_NOMORE;
}
unsafe extern "system" fn ICMStream_fnAddRef(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    if !(*This).pStream.is_null() {
        IAVIStream_AddRef((*This).pStream);
    }

    return ref_0;
}
unsafe extern "system" fn ICMStream_fnRelease(iface: *mut IAVIStream) -> ULONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        if !(*This).pg.is_null() {
            AVIStreamGetFrameClose((*This).pg);
            (*This).pg = core::ptr::null_mut();
        }
        if !(*This).pStream.is_null() {
            IAVIStream_Release((*This).pStream);
            (*This).pStream = core::ptr::null_mut();
        }
        if !(*This).hic.is_null() {
            if !(*This).lpbiPrev.is_null() {
                ICDecompressEnd((*This).hic);
                free((*This).lpbiPrev as *mut core::ffi::c_void);
                (*This).lpbiPrev = core::ptr::null_mut();
                (*This).lpPrev = core::ptr::null_mut();
            }
            ICCompressEnd((*This).hic);
            (*This).hic = core::ptr::null_mut();
        }
        if !(*This).lpbiCur.is_null() {
            free((*This).lpbiCur as *mut core::ffi::c_void);
            (*This).lpbiCur = core::ptr::null_mut();
            (*This).lpCur = core::ptr::null_mut();
        }
        if !(*This).lpbiOutput.is_null() {
            free((*This).lpbiOutput as *mut core::ffi::c_void);
            (*This).lpbiOutput = core::ptr::null_mut();
            (*This).cbOutput = 0;
        }
        if !(*This).lpbiInput.is_null() {
            free((*This).lpbiInput as *mut core::ffi::c_void);
            (*This).lpbiInput = core::ptr::null_mut();
            (*This).cbInput = 0;
        }

        free(This as *mut core::ffi::c_void);

        return 0;
    }

    if !(*This).pStream.is_null() {
        IAVIStream_Release((*This).pStream);
    }

    ref_
}

unsafe extern "system" fn ICMStream_fnCreate(iface: *mut IAVIStream, lParam1: LPARAM, lParam2: LPARAM) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    let mut icinfo: ICINFO = core::mem::zeroed();
    let mut icFrames: ICCOMPRESSFRAMES = core::mem::zeroed();
    let pco: LPAVICOMPRESSOPTIONS = lParam2 as LPAVICOMPRESSOPTIONS;

    if (lParam1 as LPVOID).is_null() {
        return AVIERR_BADPARAM;
    }

    IAVIStream_Info(
        lParam1 as PAVISTREAM,
        &raw mut (*This).sInfo,
        ::core::mem::size_of::<AVISTREAMINFOW>() as LONG,
    );
    if (*This).sInfo.fccType != streamtypeVIDEO {
        return AVIERR_ERROR;
    }

    (*This).pStream = lParam1 as PAVISTREAM;
    IAVIStream_AddRef((*This).pStream);

    AVIFILE_Reset(This);

    if !pco.is_null() && (*pco).fccHandler != comptypeDIB {
        (*This).sInfo.fccHandler = (*pco).fccHandler;

        (*This).hic = ICOpen(
            ICTYPE_VIDEO,
            (*pco).fccHandler,
            ICMODE_COMPRESS as UINT,
        );
        if (*This).hic.is_null() {
            return AVIERR_NOCOMPRESSOR;
        }

        if (*pco).cbParms > 0 && !(*pco).lpParms.is_null() {
            ICSetState((*This).hic, (*pco).lpParms, (*pco).cbParms);
        }

        (*This).sInfo.dwQuality = (*pco).dwQuality;
        if (*pco).dwQuality == (ICQUALITY_DEFAULT) as u32 {
            (*This).sInfo.dwQuality = ICGetDefaultQuality((*This).hic);
        }

        ICGetInfo(
            (*This).hic,
            &raw mut icinfo,
            ::core::mem::size_of::<ICINFO>() as DWORD,
        );
        (*This).dwICMFlags = icinfo.dwFlags;

        if ((*pco).dwFlags & AVICOMPRESSF_KEYFRAMES) != 0
            && (icinfo.dwFlags & (VIDCF_TEMPORAL | VIDCF_FASTTEMPORALC)) != 0
        {
            (*This).lKeyFrameEvery = (*pco).dwKeyFrameEvery as LONG;
        } else {
            (*This).lKeyFrameEvery = 1;
        }

        if ((*pco).dwFlags & AVICOMPRESSF_DATARATE) != 0 {
            if (icinfo.dwFlags & (VIDCF_CRUNCH | VIDCF_QUALITY))
                == 0
            {
                return AVIERR_NOCOMPRESSOR;
            }

            assert!((*This).sInfo.dwRate != 0);

            (*This).dwBytesPerFrame = MulDiv(
                (*pco).dwBytesPerSecond as ::core::ffi::c_int,
                (*This).sInfo.dwScale as ::core::ffi::c_int,
                (*This).sInfo.dwRate as ::core::ffi::c_int,
            ) as DWORD;
        } else {
            (*pco).dwBytesPerSecond = 0;
            (*This).dwBytesPerFrame = 0;
        }

        if (icinfo.dwFlags & VIDCF_COMPRESSFRAMES) != 0 {
            memset(
                &raw mut icFrames as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ICCOMPRESSFRAMES>() as size_t,
            );
            icFrames.lpbiOutput = (*This).lpbiOutput;
            icFrames.lpbiInput = (*This).lpbiInput;
            icFrames.lFrameCount = (*This).sInfo.dwLength as LONG;
            icFrames.lQuality = (*This).sInfo.dwQuality as LONG;
            icFrames.lDataRate = (*pco).dwBytesPerSecond as LONG;
            icFrames.lKeyRate = (*This).lKeyFrameEvery;
            icFrames.dwRate = (*This).sInfo.dwRate;
            icFrames.dwScale = (*This).sInfo.dwScale;
            ICSendMessage(
                (*This).hic,
                ICM_COMPRESS_FRAMES_INFO as UINT,
                &raw mut icFrames as LPARAM as DWORD_PTR,
                ::core::mem::size_of::<ICCOMPRESSFRAMES>() as LPARAM as DWORD_PTR,
            );
        }
    } else {
        (*This).sInfo.fccHandler = comptypeDIB;
    }

    return (AVIERR_OK as LONG);
}

unsafe extern "system" fn ICMStream_fnInfo(iface: *mut IAVIStream, psi: LPAVISTREAMINFOW, size: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if psi.is_null() {
        return AVIERR_BADPARAM;
    }
    if size < 0 {
        return AVIERR_BADSIZE;
    }

    memcpy(
        psi as *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).sInfo) as *const ::core::ffi::c_void,
        min(size as DWORD as usize, ::core::mem::size_of::<AVISTREAMINFOW>() as usize),
    );

    if (size as DWORD as usize) < ::core::mem::size_of::<AVISTREAMINFOW>() as usize {
        return AVIERR_BUFFERTOOSMALL;
    }
    (AVIERR_OK as LONG)
}

unsafe extern "system" fn ICMStream_fnFindSample(iface: *mut IAVIStream, mut pos: LONG, mut flags: LONG) -> LONG {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    if flags & (FIND_FROM_START as LONG) != 0 {
        pos = (*This).sInfo.dwStart as LONG;
        flags &= (!(FIND_FROM_START | FIND_PREV)) as i32;
        flags |= (FIND_NEXT as LONG);
    }

    if flags & (FIND_RET as LONG) != 0 {
        WARN!(b": FIND_RET flags will be ignored!\n\0".as_ptr() as PCHAR);
    }

    if flags & (FIND_KEY as LONG) != 0 {
        if (*This).hic.is_null() {
            return pos;
        }

        if flags & (FIND_PREV as LONG) != 0 {
            if (*This).lLastKey <= pos || pos < (*This).lCurrent {
                IAVIStream_Read(
                    iface,
                    pos,
                    1,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }

            return (*This).lLastKey;
        }
    } else if flags & (FIND_ANY as LONG) != 0 {
        return pos;
    } else if flags & (FIND_FORMAT as LONG) != 0 {
        if flags & (FIND_PREV as LONG) != 0 {
            return 0;
        }
    }

    return -1;
}
unsafe extern "system" fn ICMStream_fnReadFormat(iface: *mut IAVIStream, pos: LONG, format: LPVOID, formatsize: *mut LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    let mut lpbi: LPBITMAPINFOHEADER;
    let mut hr: HRESULT;

    if formatsize.is_null() {
        return AVIERR_BADPARAM;
    }

    if (*This).pg.is_null() {
        hr = AVIFILE_OpenGetFrame(This);

        if hr < 0 {
            return hr;
        }
    }

    lpbi = AVIStreamGetFrame((*This).pg, pos) as LPBITMAPINFOHEADER;
    if lpbi.is_null() {
        return AVIERR_MEMORY;
    }

    if (*This).hic.is_null() {
        let mut size: LONG = ((*lpbi).biSize as usize).wrapping_add(
            ((*lpbi).biClrUsed as usize).wrapping_mul(::core::mem::size_of::<RGBQUAD>()),
        ) as LONG;

        if size > 0 {
            if (*This).sInfo.dwSuggestedBufferSize < (*lpbi).biSizeImage {
                (*This).sInfo.dwSuggestedBufferSize = (*lpbi).biSizeImage;
            }

            (*This).cbOutput = size;
            if !format.is_null() {
                if !(*This).lpbiOutput.is_null() {
                    memcpy(
                        format as *mut core::ffi::c_void,
                        (*This).lpbiOutput as *const core::ffi::c_void,
                        min(*formatsize, (*This).cbOutput) as usize,
                    );
                } else {
                    memcpy(
                        format as *mut core::ffi::c_void,
                        lpbi as *const core::ffi::c_void,
                        min(*formatsize, size) as usize,
                    );
                }
            }
        }
    } else if !format.is_null() {
        memcpy(
            format as *mut core::ffi::c_void,
            (*This).lpbiOutput as *const core::ffi::c_void,
            min(*formatsize, (*This).cbOutput) as usize,
        );
    }

    if *formatsize < (*This).cbOutput {
        hr = AVIERR_BUFFERTOOSMALL;
    } else {
        hr = (AVIERR_OK) as HRESULT;
    }

    *formatsize = (*This).cbOutput;
    return hr;
}

unsafe extern "system" fn ICMStream_fnSetFormat(iface: *mut IAVIStream, pos: LONG, format: LPVOID, formatsize: LONG) -> HRESULT {
  let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

  if format.is_null() || formatsize <= 0 {
    return AVIERR_BADPARAM;
  }

  if (*(format as LPBITMAPINFOHEADER)).biCompression != BI_RGB {
    WARN!(b": need RGB data as input\n\0".as_ptr() as PCHAR);
    return AVIERR_UNSUPPORTED;
  }

  if !(*This).lpbiInput.is_null() {
    if (*This).cbInput != formatsize {
      return AVIERR_UNSUPPORTED;
    }

    if memcmp(format as *const core::ffi::c_void, (*This).lpbiInput as *const core::ffi::c_void, formatsize as usize) == 0 {
      return (AVIERR_OK as LONG);
    }
  }

  if ((*This).sInfo.dwCaps & AVIFILECAPS_CANWRITE) == 0 {
    return AVIERR_READONLY;
  }

  if (*This).sInfo.dwLength.wrapping_add((*This).sInfo.dwStart) > pos as DWORD {
    return AVIERR_UNSUPPORTED;
  }

  if (*This).sInfo.fccHandler == 0
    || (*This).sInfo.fccHandler == mmioFOURCC(b'N', b'O', b'N', b'E') as DWORD
  {
    (*This).sInfo.fccHandler = comptypeDIB;
  }

  if (*This).sInfo.fccHandler == comptypeDIB {
    return IAVIStream_SetFormat((*This).pStream, pos, format, formatsize);
  }

  if (*This).lpbiInput.is_null() {
    let mut size: ULONG;

    assert!((*This).hic != core::ptr::null_mut());

    (*This).lpbiInput = malloc(formatsize as usize) as LPBITMAPINFOHEADER;
    if (*This).lpbiInput.is_null() {
      return AVIERR_MEMORY;
    }
    (*This).cbInput = formatsize;
    memcpy((*This).lpbiInput as *mut core::ffi::c_void, format as *const core::ffi::c_void, formatsize as usize);

    size = ICCompressGetFormatSize((*This).hic, (*This).lpbiInput) as ULONG;
    if (size as usize) < ::core::mem::size_of::<BITMAPINFOHEADER>() {
      return AVIERR_COMPRESSOR;
    }
    (*This).lpbiOutput = malloc(size as usize) as LPBITMAPINFOHEADER;
    if (*This).lpbiOutput.is_null() {
      return AVIERR_MEMORY;
    }
    (*This).cbOutput = size as LONG;
    if ICCompressGetFormat((*This).hic, (*This).lpbiInput, (*This).lpbiOutput) < S_OK {
      return AVIERR_COMPRESSOR;
    }

    (*This).sInfo.rcFrame.right = (*This).sInfo.rcFrame.left + (*(*This).lpbiOutput).biWidth;
    (*This).sInfo.rcFrame.bottom = (*This).sInfo.rcFrame.top + (*(*This).lpbiOutput).biHeight;

    if ICCompressBegin((*This).hic, (*This).lpbiInput, (*This).lpbiOutput) != S_OK {
      return AVIERR_COMPRESSOR;
    }

    size = ICCompressGetSize((*This).hic, (*This).lpbiInput, (*This).lpbiOutput) as ULONG;
    (*This).lpbiCur = malloc(((*This).cbOutput as ULONG).wrapping_add(size) as usize) as LPBITMAPINFOHEADER;
    if (*This).lpbiCur.is_null() {
      return AVIERR_MEMORY;
    }
    memcpy((*This).lpbiCur as *mut core::ffi::c_void, (*This).lpbiOutput as *const core::ffi::c_void, (*This).cbOutput as usize);
    (*This).lpCur = DIBPTR((*This).lpbiCur);

    if (*This).lKeyFrameEvery != 1
      && ((*This).dwICMFlags & VIDCF_FASTTEMPORALC) == 0
    {
      size = ICDecompressGetFormatSize((*This).hic, (*This).lpbiOutput) as ULONG;
      (*This).lpbiPrev = malloc(size as usize) as LPBITMAPINFOHEADER;
      if (*This).lpbiPrev.is_null() {
        return AVIERR_MEMORY;
      }
      if ICDecompressGetFormat((*This).hic, (*This).lpbiOutput, (*This).lpbiPrev) < S_OK {
        return AVIERR_COMPRESSOR;
      }

      if (*(*This).lpbiPrev).biSizeImage == 0 {
        (*(*This).lpbiPrev).biSizeImage = DIBWIDTHBYTES(*(*This).lpbiPrev) * (*(*This).lpbiPrev).biHeight;
      }

      size = size.wrapping_add((*(*This).lpbiPrev).biSizeImage);
      (*This).lpbiPrev = realloc((*This).lpbiPrev as *mut core::ffi::c_void, size as usize) as LPBITMAPINFOHEADER;
      if (*This).lpbiPrev.is_null() {
        return AVIERR_MEMORY;
      }
      (*This).lpPrev = DIBPTR((*This).lpbiPrev);

      if ICDecompressBegin((*This).hic, (*This).lpbiOutput, (*This).lpbiPrev) != S_OK {
        return AVIERR_COMPRESSOR;
      }
    }
  } else {
    let lpbi: LPBITMAPINFOHEADER = format as LPBITMAPINFOHEADER;

    if (*lpbi).biSize != (*(*This).lpbiInput).biSize
      || (*lpbi).biWidth != (*(*This).lpbiInput).biWidth
      || (*lpbi).biHeight != (*(*This).lpbiInput).biHeight
      || (*lpbi).biBitCount != (*(*This).lpbiInput).biBitCount
      || (*lpbi).biPlanes != (*(*This).lpbiInput).biPlanes
      || (*lpbi).biCompression != (*(*This).lpbiInput).biCompression
      || (*lpbi).biClrUsed != (*(*This).lpbiInput).biClrUsed
    {
      return AVIERR_UNSUPPORTED;
    }

    if ICCompressGetFormat((*This).hic, lpbi, (*This).lpbiOutput) < S_OK {
      return AVIERR_BADFORMAT;
    }

    ICCompressEnd((*This).hic);
    if ICCompressBegin((*This).hic, lpbi, (*This).lpbiOutput) != S_OK {
      return AVIERR_COMPRESSOR;
    }

    if (*This).lKeyFrameEvery != 1
      && ((*This).dwICMFlags & VIDCF_FASTTEMPORALC) == 0
    {
      ICDecompressEnd((*This).hic);
      if ICDecompressGetFormat((*This).hic, (*This).lpbiOutput, (*This).lpbiPrev) < S_OK {
        return AVIERR_COMPRESSOR;
      }
      if ICDecompressBegin((*This).hic, (*This).lpbiOutput, (*This).lpbiPrev) != S_OK {
        return AVIERR_COMPRESSOR;
      }
    }
  }

  return IAVIStream_SetFormat((*This).pStream, pos, (*This).lpbiOutput as LPVOID, (*This).cbOutput);
}

unsafe extern "system" fn ICMStream_fnRead(iface: *mut IAVIStream, start: LONG, mut samples: LONG, buffer: LPVOID, buffersize: LONG, bytesread: LPLONG, samplesread: LPLONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);
    let mut lpbi: LPBITMAPINFOHEADER;

    if !bytesread.is_null() {
        *bytesread = 0;
    }
    if !samplesread.is_null() {
        *samplesread = 0;
    }

    if samples == 0 {
        return (AVIERR_OK) as HRESULT;
    }

    if samples != 1 && (bytesread.is_null() && samplesread.is_null()) {
        return AVIERR_BADPARAM;
    }
    if samples == -1 {
        samples = 1;
    }

    if (*This).pg.is_null() {
        let hr: HRESULT = AVIFILE_OpenGetFrame(This);

        if hr < 0 {
            return hr;
        }
    }

    if (*This).hic.is_null() {
        lpbi = AVIStreamGetFrame((*This).pg, start) as LPBITMAPINFOHEADER;
        if lpbi.is_null() {
            return AVIERR_MEMORY;
        }

        if !buffer.is_null() && buffersize > 0 {
            if (buffersize as DWORD) < (*lpbi).biSizeImage {
                return AVIERR_BUFFERTOOSMALL;
            }

            memcpy(buffer as *mut core::ffi::c_void, DIBPTR(lpbi) as *const core::ffi::c_void, (*lpbi).biSizeImage as size_t);
        }

        if !bytesread.is_null() {
            *bytesread = (*lpbi).biSizeImage as LONG;
        }
    } else {
        if (*This).lCurrent > start {
            AVIFILE_Reset(This);
        }

        while start > (*This).lCurrent {
            let mut hr: HRESULT;
            (*This).lCurrent += 1;
            lpbi = AVIStreamGetFrame((*This).pg, (*This).lCurrent) as LPBITMAPINFOHEADER;
            if lpbi.is_null() {
                AVIFILE_Reset(This);
                return AVIERR_MEMORY;
            }

            hr = AVIFILE_EncodeFrame(This, lpbi, DIBPTR(lpbi));
            if hr < 0 {
                AVIFILE_Reset(This);
                return hr;
            }
        }

        if !buffer.is_null() && buffersize > 0 {
            if (*(*This).lpbiCur).biSizeImage > buffersize as DWORD {
                return AVIERR_BUFFERTOOSMALL;
            }

            memcpy(buffer as *mut core::ffi::c_void, (*This).lpCur as *const core::ffi::c_void, (*(*This).lpbiCur).biSizeImage as size_t);
        }

        if !bytesread.is_null() {
            *bytesread = (*(*This).lpbiCur).biSizeImage as LONG;
        }
    }

    if !samplesread.is_null() {
        *samplesread = 1;
    }

    return (AVIERR_OK as LONG);
}
unsafe extern "system" fn ICMStream_fnWrite(
    iface: *mut IAVIStream,
    start: LONG,
    samples: LONG,
    buffer: LPVOID,
    buffersize: LONG,
    mut flags: DWORD,
    sampwritten: LPLONG,
    byteswritten: LPLONG,
) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    let mut hr: HRESULT;

    if !sampwritten.is_null() {
        *sampwritten = 0;
    }
    if !byteswritten.is_null() {
        *byteswritten = 0;
    }

    if buffer.is_null() && (buffersize > 0 || samples > 0) {
        return AVIERR_BADPARAM;
    }

    if (*This).sInfo.fccHandler == comptypeDIB {
        flags |= AVIIF_KEYFRAME;

        return IAVIStream_Write(
            (*This).pStream,
            start,
            samples,
            buffer,
            buffersize,
            flags,
            sampwritten,
            byteswritten,
        );
    } else {
        if samples != 1 && (sampwritten.is_null() && byteswritten.is_null()) {
            return AVIERR_UNSUPPORTED;
        }

        (*This).lCurrent = start;
        hr = AVIFILE_EncodeFrame(This, (*This).lpbiInput, buffer);
        if hr < 0 {
            return hr;
        }

        if (*This).lLastKey == start {
            flags |= AVIIF_KEYFRAME;
        }

        return IAVIStream_Write(
            (*This).pStream,
            start,
            samples,
            (*This).lpCur,
            (*(*This).lpbiCur).biSizeImage,
            flags,
            byteswritten,
            sampwritten,
        );
    }
}

unsafe extern "system" fn ICMStream_fnDelete(iface: *mut IAVIStream, start: LONG, samples: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    IAVIStream_Delete((*This).pStream, start, samples)
}

unsafe extern "system" fn ICMStream_fnReadData(iface: *mut IAVIStream, fcc: DWORD, lp: LPVOID, lpread: LPLONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    assert!((*This).pStream != core::ptr::null_mut());

    return IAVIStream_ReadData((*This).pStream, fcc, lp, lpread);
}
unsafe extern "system" fn ICMStream_fnWriteData(iface: *mut IAVIStream, fcc: DWORD, lp: LPVOID, size: LONG) -> HRESULT {
    let This: *mut IAVIStreamImpl = impl_from_IAVIStream(iface);

    assert!((*This).pStream != core::ptr::null_mut());

    return IAVIStream_WriteData((*This).pStream, fcc, lp, size);
}
unsafe extern "system" fn ICMStream_fnSetInfo(
    iface: *mut IAVIStream,
    info: LPAVISTREAMINFOW,
    infolen: LONG,
) -> HRESULT {
    // FIXME("(%p,%p,%ld): stub\n", iface, info, infolen);
    E_FAIL
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_CreateICMStream(riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut pstream: *mut IAVIStreamImpl;
    let mut hr: HRESULT;

    assert!(!riid.is_null() && !ppv.is_null());

    *ppv = core::ptr::null_mut();

    pstream = calloc(1, (core::mem::size_of::<IAVIStreamImpl>()) as _) as *mut IAVIStreamImpl;
    if pstream.is_null() {
        return AVIERR_MEMORY;
    }

    (*pstream).IAVIStream_iface.lpVtbl = &raw const iicmst as *const IAVIStreamVtbl;
    AVIFILE_Reset(pstream);

    hr = IAVIStream_QueryInterface(&raw mut (*pstream).IAVIStream_iface, riid, ppv as *mut *mut core::ffi::c_void);
    if hr < 0 {
        free(pstream as *mut core::ffi::c_void);
    }

    hr
}
unsafe extern "C" fn AVIFILE_EncodeFrame(
    This: *mut IAVIStreamImpl,
    lpbi: LPBITMAPINFOHEADER,
    lpBits: LPVOID,
) -> HRESULT {
    let mut dwMinQual: DWORD;
    let mut dwMaxQual: DWORD;
    let mut dwCurQual: DWORD;
    let mut dwRequest: DWORD;
    let mut icmFlags: DWORD = 0;
    let mut idxFlags: DWORD = 0;
    let mut bDecreasedQual: BOOL = (FALSE) as BOOL;
    let doSizeCheck: BOOL;
    let noPrev: BOOL;

    if ((*This).lKeyFrameEvery != 0
        && (*This).lCurrent.wrapping_sub((*This).lLastKey) >= (*This).lKeyFrameEvery)
        || (*This).lCurrent as DWORD == (*This).sInfo.dwStart
    {
        idxFlags = AVIIF_KEYFRAME;
        icmFlags = ICCOMPRESS_KEYFRAME;
    }

    if (*This).lKeyFrameEvery != 0 {
        if (*This).lCurrent as DWORD == (*This).sInfo.dwStart {
            if idxFlags & AVIIF_KEYFRAME != 0 {
                dwRequest = (*This).dwBytesPerFrame.wrapping_add((*This).dwUnusedBytes);
                (*This).dwUnusedBytes = 0;
            } else {
                let mut tmp1: DWORD = 0;
                let tmp2: DWORD;

                if (*This).dwBytesPerFrame >= (*This).dwUnusedBytes {
                    tmp1 = (*This).dwBytesPerFrame.wrapping_div((*This).lKeyFrameEvery as DWORD);
                }
                tmp2 = (*This)
                    .dwUnusedBytes
                    .wrapping_add(tmp1)
                    .wrapping_div((*This).lKeyFrameEvery as DWORD);

                dwRequest = (*This)
                    .dwBytesPerFrame
                    .wrapping_sub(tmp1)
                    .wrapping_add(tmp2);
                (*This).dwUnusedBytes = (*This).dwUnusedBytes.wrapping_sub(tmp2);
            }
        } else {
            dwRequest = (MAX_FRAMESIZE) as DWORD;
        }
    } else {
        if (*This).lCurrent as DWORD == (*This).sInfo.dwStart {
            dwRequest = (*This).dwBytesPerFrame.wrapping_add((*This).dwUnusedBytes);
            (*This).dwUnusedBytes = 0;
        } else {
            dwRequest = (MAX_FRAMESIZE) as DWORD;
        }
    }

    doSizeCheck = (dwRequest != 0
        && ((*This).dwICMFlags & (VIDCF_CRUNCH | VIDCF_QUALITY)
            == 0)) as BOOL;

    dwMaxQual = (*This).sInfo.dwQuality;
    dwCurQual = dwMaxQual;
    dwMinQual = ICQUALITY_LOW;

    noPrev = (TRUE) as BOOL;
    if (icmFlags & ICCOMPRESS_KEYFRAME) == 0
        && ((*This).dwICMFlags & VIDCF_FASTTEMPORALC) == 0
    {
        noPrev = (FALSE) as BOOL;
    }

    'dowhile: loop {
        'body: {
            let mut idxCkid: DWORD = 0;
            let res: DWORD;

            res = ICCompress(
                (*This).hic,
                icmFlags,
                (*This).lpbiCur,
                (*This).lpCur,
                lpbi,
                lpBits,
                &raw mut idxCkid,
                &raw mut idxFlags,
                (*This).lCurrent,
                dwRequest,
                dwCurQual,
                if noPrev != 0 {
                    core::ptr::null_mut()
                } else {
                    (*This).lpbiPrev
                },
                if noPrev != 0 {
                    core::ptr::null_mut()
                } else {
                    (*This).lpPrev
                },
            );
            if res == ICERR_NEWPALETTE {
                WINE_FIXME!(": codec has changed palette -- unhandled!\n");
            } else if res != ICERR_OK {
                return AVIERR_COMPRESSOR;
            }

            if doSizeCheck == 0 {
                break 'dowhile;
            }

            if dwRequest >= (*(*This).lpbiCur).biSizeImage {
                if dwMaxQual.wrapping_sub(dwCurQual) > 10 {
                    let mut tmp: DWORD = dwRequest.wrapping_div(8);

                    if tmp < (MAX_FRAMESIZE_DIFF as DWORD) {
                        tmp = (MAX_FRAMESIZE_DIFF) as DWORD;
                    }

                    if tmp < dwRequest.wrapping_sub((*(*This).lpbiCur).biSizeImage)
                        && bDecreasedQual != 0
                    {
                        tmp = dwCurQual;
                        dwCurQual = dwMinQual
                            .wrapping_add(dwMaxQual)
                            .wrapping_div(2);
                        dwMinQual = tmp;
                        break 'body;
                    }
                } else {
                    break 'dowhile;
                }
            } else if dwMaxQual.wrapping_sub(dwMinQual) <= 1 {
                break 'dowhile;
            } else {
                dwMaxQual = dwCurQual;

                if bDecreasedQual != 0 || dwCurQual == (*This).dwLastQuality {
                    dwCurQual = dwMinQual
                        .wrapping_add(dwMaxQual)
                        .wrapping_div(2);
                } else { WINE_FIXME!(": no new quality computed min=%lu cur=%lu max=%lu last=%lu\n", dwMinQual, dwCurQual, dwMaxQual, (*This).dwLastQuality); }

                bDecreasedQual = (TRUE) as BOOL;
            }
        }
        if (((TRUE)) == 0) {
            break 'dowhile;
        }
    }

    (*This).dwLastQuality = dwCurQual;
    (*This).dwUnusedBytes = dwRequest.wrapping_sub((*(*This).lpbiCur).biSizeImage);
    if icmFlags & ICCOMPRESS_KEYFRAME != 0 {
        (*This).lLastKey = (*This).lCurrent;
    }

    if !(*This).lpPrev.is_null() && (*This).lKeyFrameEvery != 1 {
        ICDecompress(
            (*This).hic,
            0,
            (*This).lpbiCur,
            (*This).lpCur,
            (*This).lpbiPrev,
            (*This).lpPrev,
        );
    }

    return (AVIERR_OK as LONG);
}
unsafe extern "C" fn AVIFILE_OpenGetFrame(This: *mut IAVIStreamImpl) -> HRESULT {
    let mut lpbi: LPBITMAPINFOHEADER;
    let mut size: DWORD;

    assert!(!This.is_null());
    assert!(!(*This).pStream.is_null());
    assert!((*This).pg.is_null());

    (*This).pg = AVIStreamGetFrameOpen((*This).pStream, core::ptr::null_mut());
    if (*This).pg.is_null() {
        return AVIERR_ERROR;
    }

    if (*This).sInfo.fccHandler == comptypeDIB {
        return (AVIERR_OK as LONG);
    }

    assert!(!(*This).hic.is_null());
    assert!((*This).lpbiOutput.is_null());

    lpbi = AVIStreamGetFrame((*This).pg, (*This).sInfo.dwStart as LONG) as LPBITMAPINFOHEADER;
    if lpbi.is_null() {
        return AVIERR_MEMORY;
    }

    size = ICCompressGetFormatSize((*This).hic, lpbi);
    if (size as LONG) < (::core::mem::size_of::<BITMAPINFOHEADER>() as LONG) {
        return AVIERR_COMPRESSOR;
    }
    (*This).lpbiOutput = malloc(size as size_t) as LPBITMAPINFOHEADER;
    if (*This).lpbiOutput.is_null() {
        return AVIERR_MEMORY;
    }
    (*This).cbOutput = size as LONG;

    if ICCompressGetFormat((*This).hic, lpbi, (*This).lpbiOutput) < S_OK {
        return AVIERR_BADFORMAT;
    }

    (*This).sInfo.rcFrame.right = (*This).sInfo.rcFrame.left + (*(*This).lpbiOutput).biWidth;
    (*This).sInfo.rcFrame.bottom = (*This).sInfo.rcFrame.top + (*(*This).lpbiOutput).biHeight;
    (*This).sInfo.dwSuggestedBufferSize = ICCompressGetSize((*This).hic, lpbi, (*This).lpbiOutput);

    if ICCompressBegin((*This).hic, lpbi, (*This).lpbiOutput) != S_OK {
        return AVIERR_COMPRESSOR;
    }

    size = size.wrapping_add((*This).sInfo.dwSuggestedBufferSize);
    (*This).lpbiCur = malloc(size as size_t) as LPBITMAPINFOHEADER;
    if (*This).lpbiCur.is_null() {
        return AVIERR_MEMORY;
    }
    memcpy(
        (*This).lpbiCur as *mut core::ffi::c_void,
        (*This).lpbiOutput as *const core::ffi::c_void,
        (*This).cbOutput as size_t,
    );
    (*This).lpCur = DIBPTR((*This).lpbiCur);

    if (*This).lKeyFrameEvery != 1
        && ((*This).dwICMFlags & VIDCF_FASTTEMPORALC) == 0
    {
        size = ICDecompressGetFormatSize((*This).hic, (*This).lpbiOutput);
        (*This).lpbiPrev = malloc(size as size_t) as LPBITMAPINFOHEADER;
        if (*This).lpbiPrev.is_null() {
            return AVIERR_MEMORY;
        }
        if ICDecompressGetFormat((*This).hic, (*This).lpbiOutput, (*This).lpbiPrev) < S_OK {
            return AVIERR_COMPRESSOR;
        }

        if (*(*This).lpbiPrev).biSizeImage == 0 {
            (*(*This).lpbiPrev).biSizeImage =
                DIBWIDTHBYTES(*(*This).lpbiPrev) * (*(*This).lpbiPrev).biHeight;
        }

        size = size.wrapping_add((*(*This).lpbiPrev).biSizeImage);
        (*This).lpbiPrev = realloc((*This).lpbiPrev as *mut core::ffi::c_void, size as size_t)
            as LPBITMAPINFOHEADER;
        if (*This).lpbiPrev.is_null() {
            return AVIERR_MEMORY;
        }
        (*This).lpPrev = DIBPTR((*This).lpbiPrev);

        if ICDecompressBegin((*This).hic, (*This).lpbiOutput, (*This).lpbiPrev) != S_OK {
            return AVIERR_COMPRESSOR;
        }
    }

    return AVIERR_OK;
}

// COM vtable tables — generated from icmstream.c by vtbl_gen.py
/// icmstream.c:710 `static const IAVIStreamVtbl iicmst`  (slot order: rust:types_amd64.rs)
pub static iicmst: IAVIStreamVtbl = IAVIStreamVtbl {
    QueryInterface: Some(ICMStream_fnQueryInterface),
    AddRef: Some(ICMStream_fnAddRef),
    Release: Some(ICMStream_fnRelease),
    Create: Some(ICMStream_fnCreate),
    Info: Some(ICMStream_fnInfo),
    FindSample: Some(ICMStream_fnFindSample),
    ReadFormat: Some(ICMStream_fnReadFormat),
    SetFormat: Some(ICMStream_fnSetFormat),
    Read: Some(ICMStream_fnRead),
    Write: Some(ICMStream_fnWrite),
    Delete: Some(ICMStream_fnDelete),
    ReadData: Some(ICMStream_fnReadData),
    WriteData: Some(ICMStream_fnWriteData),
    SetInfo: Some(ICMStream_fnSetInfo),
};
