use crate::mciavi32::mciavi::MCIAVI_mciGetOpenDev;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(mciavi); -- function-like macro, skipped (debug channel is handled by the crate's DPRINT macros)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct AviListBuild {
    pub numVideoFrames: DWORD,
    pub numAudioAllocated: DWORD,
    pub numAudioBlocks: DWORD,
    pub inVideoSize: DWORD,
    pub inAudioSize: DWORD,
}

unsafe extern "C" fn MCIAVI_GetInfoAudio(
    mut wma: *mut WINE_MCIAVI,
    mut mmckList: *const MMCKINFO,
    mut mmckStream: *mut MMCKINFO,
) -> BOOL {
    let mut mmckInfo: MMCKINFO = core::mem::zeroed();

    if (*wma).ash_audio.fccHandler != 0 {
        TRACE!("ash.fccHandler=%s\n", debugstr_fourcc((*wma).ash_audio.fccHandler));
    } else {
        TRACE!("ash.fccHandler=0, no handler specified\n");
    }

    /* rewind to the start of the stream */
    mmioAscend((*wma).hFile, mmckStream as LPMMCKINFO, 0 as UINT);

    mmckInfo.ckid = 0x66727473 as FOURCC; // ckidSTREAMFORMAT
    if mmioDescend(
        (*wma).hFile,
        &raw mut mmckInfo,
        mmckList,
        MMIO_FINDCHUNK as UINT,
    ) != 0 {
        WARN!("Can't find 'strf' chunk\n");
        return (FALSE) as BOOL;
    }
    if (mmckInfo.cksize as usize) < core::mem::size_of::<WAVEFORMAT>() {
        WARN!("Size of strf chunk (%ld) < audio format struct\n", mmckInfo.cksize);
        return (FALSE) as BOOL;
    }
    (*wma).lpWaveFormat = malloc(mmckInfo.cksize as usize) as LPWAVEFORMATEX;
    if (*wma).lpWaveFormat.is_null() {
        WARN!("Can't alloc WaveFormat\n");
        return (FALSE) as BOOL;
    }

    mmioRead(
        (*wma).hFile,
        (*wma).lpWaveFormat as LPSTR,
        mmckInfo.cksize as LONG,
    );

    TRACE!("waveFormat.wFormatTag=%d\n", (*(*wma).lpWaveFormat).wFormatTag as ::core::ffi::c_int);
    TRACE!("waveFormat.nChannels=%d\n", (*(*wma).lpWaveFormat).nChannels as ::core::ffi::c_int);
    TRACE!("waveFormat.nSamplesPerSec=%ld\n", (*(*wma).lpWaveFormat).nSamplesPerSec);
    TRACE!("waveFormat.nAvgBytesPerSec=%ld\n", (*(*wma).lpWaveFormat).nAvgBytesPerSec);
    TRACE!("waveFormat.nBlockAlign=%d\n", (*(*wma).lpWaveFormat).nBlockAlign as ::core::ffi::c_int);
    TRACE!("waveFormat.wBitsPerSample=%d\n", (*(*wma).lpWaveFormat).wBitsPerSample as ::core::ffi::c_int);
    if (mmckInfo.cksize as usize) >= core::mem::size_of::<WAVEFORMATEX>() {
        TRACE!("waveFormat.cbSize=%d\n", (*(*wma).lpWaveFormat).cbSize as ::core::ffi::c_int);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn MCIAVI_GetInfoVideo(
    wma: *mut WINE_MCIAVI,
    mmckList: *const MMCKINFO,
    mmckStream: *mut MMCKINFO,
) -> BOOL {
    let mut mmckInfo: MMCKINFO = core::mem::zeroed();

    TRACE!("ash.fccType=%s\n", debugstr_fourcc((*wma).ash_video.fccType as u32));
    TRACE!("ash.fccHandler=%s\n", debugstr_fourcc((*wma).ash_video.fccHandler as u32));
    TRACE!("ash.dwFlags=%ld\n", (*wma).ash_video.dwFlags);
    TRACE!("ash.wPriority=%d\n", (*wma).ash_video.wPriority as i32);
    TRACE!("ash.wLanguage=%d\n", (*wma).ash_video.wLanguage as i32);
    TRACE!("ash.dwInitialFrames=%ld\n", (*wma).ash_video.dwInitialFrames);
    TRACE!("ash.dwScale=%ld\n", (*wma).ash_video.dwScale);
    TRACE!("ash.dwRate=%ld\n", (*wma).ash_video.dwRate);
    TRACE!("ash.dwStart=%ld\n", (*wma).ash_video.dwStart);
    TRACE!("ash.dwLength=%ld\n", (*wma).ash_video.dwLength);
    TRACE!("ash.dwSuggestedBufferSize=%ld\n", (*wma).ash_video.dwSuggestedBufferSize);
    TRACE!("ash.dwQuality=%ld\n", (*wma).ash_video.dwQuality);
    TRACE!("ash.dwSampleSize=%ld\n", (*wma).ash_video.dwSampleSize);
    TRACE!(
        "ash.rcFrame=(%d,%d,%d,%d)\n",
        (*wma).ash_video.rcFrame.top as i32,
        (*wma).ash_video.rcFrame.left as i32,
        (*wma).ash_video.rcFrame.bottom as i32,
        (*wma).ash_video.rcFrame.right as i32,
    );

    /* rewind to the start of the stream */
    mmioAscend((*wma).hFile, mmckStream, 0);

    mmckInfo.ckid = 0x66727473 as FOURCC; /* ckidSTREAMFORMAT 'strf' */
    if mmioDescend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckInfo),
        mmckList,
        MMIO_FINDCHUNK,
    ) != 0
    {
        WARN!("Can't find 'strf' chunk\n");
        return (FALSE) as BOOL;
    }

    (*wma).inbih = malloc(mmckInfo.cksize as usize) as LPBITMAPINFOHEADER;
    if (*wma).inbih.is_null() {
        WARN!("Can't alloc input BIH\n");
        return (FALSE) as BOOL;
    }

    mmioRead((*wma).hFile, (*wma).inbih as LPSTR, mmckInfo.cksize as LONG);

    TRACE!("bih.biSize=%ld\n", (*(*wma).inbih).biSize);
    TRACE!("bih.biWidth=%ld\n", (*(*wma).inbih).biWidth);
    TRACE!("bih.biHeight=%ld\n", (*(*wma).inbih).biHeight);
    TRACE!("bih.biPlanes=%d\n", (*(*wma).inbih).biPlanes as i32);
    TRACE!("bih.biBitCount=%d\n", (*(*wma).inbih).biBitCount as i32);
    TRACE!("bih.biCompression=%lx\n", (*(*wma).inbih).biCompression);
    TRACE!("bih.biSizeImage=%ld\n", (*(*wma).inbih).biSizeImage);
    TRACE!("bih.biXPelsPerMeter=%ld\n", (*(*wma).inbih).biXPelsPerMeter);
    TRACE!("bih.biYPelsPerMeter=%ld\n", (*(*wma).inbih).biYPelsPerMeter);
    TRACE!("bih.biClrUsed=%ld\n", (*(*wma).inbih).biClrUsed);
    TRACE!("bih.biClrImportant=%ld\n", (*(*wma).inbih).biClrImportant);

    SetRect(
        core::ptr::addr_of_mut!((*wma).source),
        0,
        0,
        (*(*wma).inbih).biWidth as i32,
        (*(*wma).inbih).biHeight as i32,
    );
    (*wma).dest = (*wma).source;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn MCIAVI_AddFrame(
    wma: *mut WINE_MCIAVI,
    mmck: LPMMCKINFO,
    alb: *mut AviListBuild,
) -> BOOL {
    let mut p: *const BYTE;
    let mut stream_n: DWORD;
    let mut twocc: DWORD;

    if (*mmck).ckid == ckidAVIPADDING {
        return (TRUE) as BOOL;
    }

    p = &raw mut (*mmck).ckid as *const BYTE;

    if isxdigit(*p.offset(0 as isize) as ::core::ffi::c_int) == 0
        || isxdigit(*p.offset(1 as isize) as ::core::ffi::c_int) == 0
    {
        WARN!("wrongly encoded stream #\n");
        return (FALSE) as BOOL;
    }

    stream_n = (if (*p.offset(0 as isize) as ::core::ffi::c_int) <= '9' as i32 {
        (*p.offset(0 as isize) as ::core::ffi::c_int) - '0' as i32
    } else {
        tolower(*p.offset(0 as isize) as ::core::ffi::c_int)
            - 'a' as i32
            + 10
    }) as DWORD;
    stream_n <<= 4;
    stream_n |= (if (*p.offset(1 as isize) as ::core::ffi::c_int) <= '9' as i32 {
        (*p.offset(1 as isize) as ::core::ffi::c_int) - '0' as i32
    } else {
        tolower(*p.offset(1 as isize) as ::core::ffi::c_int)
            - 'a' as i32
            + 10
    }) as DWORD;

    /* Some (rare?) AVI files have video streams name XXYY where XX = stream number and YY = TWOCC
     * of the last 2 characters of the biCompression member of the BITMAPINFOHEADER structure.
     * Ex: fccHandler = IV32 & biCompression = IV32 => stream name = XX32
     *     fccHandler = MSVC & biCompression = CRAM => stream name = XXAM
     * Another possibility is that these TWOCC are simply ignored.
     * Default to cktypeDIBcompressed when this case happens.
     */
    twocc = (TWOCCFromFOURCC!((*mmck).ckid)) as u32;
    if twocc == TWOCCFromFOURCC!((*(*wma).inbih).biCompression) as DWORD {
        twocc = cktypeDIBcompressed as DWORD;
    }
    /* Also detect some chunks that seem to be used by Indeo videos where the chunk is named
     * after the codec. */
    else if twocc == LOWORD!((*wma).ash_video.fccHandler) as DWORD {
        twocc = cktypeDIBcompressed as DWORD;
    }

    match twocc {
        // cktypeDIBbits, cktypeDIBcompressed, cktypePALchange
        25188 | 25444 | 25456 => {
            if stream_n != (*wma).video_stream_n {
                return (FALSE) as BOOL;
            }

            if (*alb).numVideoFrames < (*wma).dwPlayableVideoFrames {
                (*(*wma).lpVideoIndex.offset((*alb).numVideoFrames as isize)).dwOffset =
                    (*mmck).dwDataOffset;
                (*(*wma).lpVideoIndex.offset((*alb).numVideoFrames as isize)).dwSize =
                    (*mmck).cksize;
                if (*alb).inVideoSize < (*mmck).cksize {
                    (*alb).inVideoSize = (*mmck).cksize;
                }
                (*alb).numVideoFrames = (*alb).numVideoFrames.wrapping_add(1);
            } else {
                WARN!("Too many video frames\n");
            }
        }
        // cktypeWAVEbytes
        25207 => {
            if stream_n != (*wma).audio_stream_n {
                return (FALSE) as BOOL;
            }

            if !(*wma).lpWaveFormat.is_null() {
                if (*alb).numAudioBlocks >= (*alb).numAudioAllocated {
                    let newsize: DWORD = (*alb).numAudioAllocated.wrapping_add(32);
                    let mut newindex: *mut MMIOPos;

                    newindex = realloc(
                        (*wma).lpAudioIndex as *mut ::core::ffi::c_void,
                        (newsize as size_t).wrapping_mul(core::mem::size_of::<MMIOPos>() as size_t),
                    ) as *mut MMIOPos;
                    if newindex.is_null() {
                        return (FALSE) as BOOL;
                    }
                    (*alb).numAudioAllocated = newsize;
                    (*wma).lpAudioIndex = newindex;
                }
                (*(*wma).lpAudioIndex.offset((*alb).numAudioBlocks as isize)).dwOffset =
                    (*mmck).dwDataOffset;
                (*(*wma).lpAudioIndex.offset((*alb).numAudioBlocks as isize)).dwSize =
                    (*mmck).cksize;
                if (*alb).inAudioSize < (*mmck).cksize {
                    (*alb).inAudioSize = (*mmck).cksize;
                }
                (*alb).numAudioBlocks = (*alb).numAudioBlocks.wrapping_add(1);
            } else {
                WARN!("Wave chunk without wave format... discarding\n");
            }
        }
        _ => {
            WARN!("Unknown frame type %4.4s\n", &raw mut (*mmck).ckid as LPSTR);
        }
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_GetInfo(wma: *mut WINE_MCIAVI) -> BOOL {
    let mut ckMainRIFF: MMCKINFO = core::mem::zeroed();
    let mut mmckHead: MMCKINFO = core::mem::zeroed();
    let mut mmckList: MMCKINFO = core::mem::zeroed();
    let mut mmckInfo: MMCKINFO = core::mem::zeroed();
    let mut strh: AVIStreamHeader = core::mem::zeroed();
    let mut alb: AviListBuild = core::mem::zeroed();
    let mut stream_n: DWORD;

    if mmioDescend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(ckMainRIFF),
        core::ptr::null_mut(),
        0 as UINT,
    ) != 0 as MMRESULT
    {
        WARN!("Can't find 'RIFF' chunk\n");
        return (FALSE) as BOOL;
    }

    if ckMainRIFF.ckid != FOURCC_RIFF as FOURCC || ckMainRIFF.fccType != formtypeAVI {
        WARN!("Can't find 'AVI ' chunk\n");
        return (FALSE) as BOOL;
    }

    mmckHead.fccType = listtypeAVIHEADER as FOURCC;
    if mmioDescend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckHead),
        core::ptr::addr_of_mut!(ckMainRIFF),
        MMIO_FINDLIST as UINT,
    ) != 0 as MMRESULT
    {
        WARN!("Can't find 'hdrl' list\n");
        return (FALSE) as BOOL;
    }

    mmckInfo.ckid = ckidAVIMAINHDR as FOURCC;
    if mmioDescend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckInfo),
        core::ptr::addr_of_mut!(mmckHead),
        MMIO_FINDCHUNK as UINT,
    ) != 0 as MMRESULT
    {
        WARN!("Can't find 'avih' chunk\n");
        return (FALSE) as BOOL;
    }

    mmioRead(
        (*wma).hFile,
        core::ptr::addr_of_mut!((*wma).mah) as LPSTR,
        core::mem::size_of::<MainAVIHeader>() as LONG,
    );

    TRACE!("mah.dwMicroSecPerFrame=%ld\n", (*wma).mah.dwMicroSecPerFrame);
    TRACE!("mah.dwMaxBytesPerSec=%ld\n", (*wma).mah.dwMaxBytesPerSec);
    TRACE!("mah.dwPaddingGranularity=%ld\n", (*wma).mah.dwPaddingGranularity);
    TRACE!("mah.dwFlags=%ld\n", (*wma).mah.dwFlags);
    TRACE!("mah.dwTotalFrames=%ld\n", (*wma).mah.dwTotalFrames);
    TRACE!("mah.dwInitialFrames=%ld\n", (*wma).mah.dwInitialFrames);
    TRACE!("mah.dwStreams=%ld\n", (*wma).mah.dwStreams);
    TRACE!("mah.dwSuggestedBufferSize=%ld\n", (*wma).mah.dwSuggestedBufferSize);
    TRACE!("mah.dwWidth=%ld\n", (*wma).mah.dwWidth);
    TRACE!("mah.dwHeight=%ld\n", (*wma).mah.dwHeight);

    mmioAscend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckInfo),
        0 as UINT,
    );

    TRACE!("Start of streams\n");
    (*wma).video_stream_n = 0 as DWORD;
    (*wma).audio_stream_n = 0 as DWORD;

    stream_n = 0 as DWORD;
    while stream_n < (*wma).mah.dwStreams {
        let mut mmckStream: MMCKINFO = core::mem::zeroed();

        mmckList.fccType = listtypeSTREAMHEADER as FOURCC;
        if mmioDescend(
            (*wma).hFile,
            core::ptr::addr_of_mut!(mmckList),
            core::ptr::addr_of_mut!(mmckHead),
            MMIO_FINDLIST as UINT,
        ) != 0 as MMRESULT
        {
            break;
        }

        mmckStream.ckid = ckidSTREAMHEADER as FOURCC;
        if mmioDescend(
            (*wma).hFile,
            core::ptr::addr_of_mut!(mmckStream),
            core::ptr::addr_of_mut!(mmckList),
            MMIO_FINDCHUNK as UINT,
        ) != 0 as MMRESULT
        {
            WARN!("Can't find 'strh' chunk\n");
        } else {
            mmioRead(
                (*wma).hFile,
                core::ptr::addr_of_mut!(strh) as LPSTR,
                core::mem::size_of::<AVIStreamHeader>() as LONG,
            );

            TRACE!("Stream #%ld fccType %4.4s\n", stream_n, core::ptr::addr_of_mut!(strh.fccType) as LPSTR);

            if strh.fccType == streamtypeVIDEO {
                TRACE!("found video stream\n");
                if !(*wma).inbih.is_null() {
                    WARN!("ignoring another video stream\n");
                } else {
                    (*wma).ash_video = strh;

                    if MCIAVI_GetInfoVideo(
                        wma,
                        core::ptr::addr_of_mut!(mmckList),
                        core::ptr::addr_of_mut!(mmckStream),
                    ) == 0
                    {
                        return (FALSE) as BOOL;
                    }
                    (*wma).video_stream_n = stream_n;
                    (*wma).dwSet |= 4 as DWORD;
                }
            } else if strh.fccType == streamtypeAUDIO {
                TRACE!("found audio stream\n");
                if !(*wma).lpWaveFormat.is_null() {
                    WARN!("ignoring another audio stream\n");
                } else {
                    (*wma).ash_audio = strh;

                    if MCIAVI_GetInfoAudio(
                        wma,
                        core::ptr::addr_of_mut!(mmckList),
                        core::ptr::addr_of_mut!(mmckStream),
                    ) == 0
                    {
                        return (FALSE) as BOOL;
                    }
                    (*wma).audio_stream_n = stream_n;
                    (*wma).dwSet |= 3 as DWORD;
                }
            } else {
                TRACE!("Unsupported stream type %4.4s\n", core::ptr::addr_of_mut!(strh.fccType) as LPSTR);
            }

            mmioAscend(
                (*wma).hFile,
                core::ptr::addr_of_mut!(mmckList),
                0 as UINT,
            );
        }
        stream_n = stream_n.wrapping_add(1);
    }

    TRACE!("End of streams\n");

    mmioAscend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckHead),
        0 as UINT,
    );

    /* no need to read optional JUNK chunk */

    mmckList.fccType = listtypeAVIMOVIE as FOURCC;
    if mmioDescend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckList),
        core::ptr::addr_of_mut!(ckMainRIFF),
        MMIO_FINDLIST as UINT,
    ) != 0 as MMRESULT
    {
        WARN!("Can't find 'movi' list\n");
        return (FALSE) as BOOL;
    }

    (*wma).dwPlayableVideoFrames = (*wma).mah.dwTotalFrames;
    (*wma).lpVideoIndex = calloc(
        (*wma).dwPlayableVideoFrames as usize,
        core::mem::size_of::<MMIOPos>() as usize,
    ) as *mut MMIOPos;
    if (*wma).lpVideoIndex.is_null() {
        WARN!("Can't alloc video index array\n");
        return (FALSE) as BOOL;
    }
    (*wma).dwPlayableAudioBlocks = 0 as DWORD;
    (*wma).lpAudioIndex = core::ptr::null_mut::<MMIOPos>();

    alb.numVideoFrames = 0 as DWORD;
    alb.numAudioBlocks = alb.numVideoFrames;
    alb.inAudioSize = 0 as DWORD;
    alb.inVideoSize = alb.inAudioSize;
    alb.numAudioAllocated = 0 as DWORD;

    while mmioDescend(
        (*wma).hFile,
        core::ptr::addr_of_mut!(mmckInfo),
        core::ptr::addr_of_mut!(mmckList),
        0 as UINT,
    ) == 0 as MMRESULT
    {
        if mmckInfo.fccType == listtypeAVIRECORD {
            let mut tmp: MMCKINFO = core::mem::zeroed();

            while mmioDescend(
                (*wma).hFile,
                core::ptr::addr_of_mut!(tmp),
                core::ptr::addr_of_mut!(mmckInfo),
                0 as UINT,
            ) == 0 as MMRESULT
            {
                MCIAVI_AddFrame(wma, core::ptr::addr_of_mut!(tmp), core::ptr::addr_of_mut!(alb));
                mmioAscend(
                    (*wma).hFile,
                    core::ptr::addr_of_mut!(tmp),
                    0 as UINT,
                );
            }
        } else {
            MCIAVI_AddFrame(wma, core::ptr::addr_of_mut!(mmckInfo), core::ptr::addr_of_mut!(alb));
        }

        mmioAscend(
            (*wma).hFile,
            core::ptr::addr_of_mut!(mmckInfo),
            0 as UINT,
        );
    }

    {
        /* Empty file */
        if alb.numVideoFrames == 0 as DWORD {
            WARN!("NumVideoFrames: %u, Empty or possibly corrupt video file");
            return (FALSE) as BOOL;
        }
    }

    if alb.numVideoFrames != (*wma).dwPlayableVideoFrames {
        WARN!(
            "AVI header says %ld frames, we found %ld video frames, reducing playable frames\n",
            (*wma).dwPlayableVideoFrames,
            alb.numVideoFrames
        );
        (*wma).dwPlayableVideoFrames = alb.numVideoFrames;
    }
    (*wma).dwPlayableAudioBlocks = alb.numAudioBlocks;

    if alb.inVideoSize > (*wma).ash_video.dwSuggestedBufferSize {
        WARN!(
            "inVideoSize=%ld suggestedSize=%ld\n",
            alb.inVideoSize,
            (*wma).ash_video.dwSuggestedBufferSize
        );
        (*wma).ash_video.dwSuggestedBufferSize = alb.inVideoSize;
    }
    if alb.inAudioSize > (*wma).ash_audio.dwSuggestedBufferSize {
        WARN!(
            "inAudioSize=%ld suggestedSize=%ld\n",
            alb.inAudioSize,
            (*wma).ash_audio.dwSuggestedBufferSize
        );
        (*wma).ash_audio.dwSuggestedBufferSize = alb.inAudioSize;
    }

    (*wma).indata = malloc((*wma).ash_video.dwSuggestedBufferSize as usize) as LPVOID;
    if (*wma).indata.is_null() {
        WARN!("Can't alloc input buffer\n");
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_OpenVideo(wma: *mut WINE_MCIAVI) -> BOOL {
    let mut hDC: HDC = core::ptr::null_mut();
    let mut outSize: DWORD = 0;
    let mut fcc: FOURCC = (*wma).ash_video.fccHandler;

    (*wma).dwCachedFrame = (-(1 as i32)) as DWORD;

    /* get the right handle */
    if fcc == mmioFOURCC!('C' as u8, 'R' as u8, 'A' as u8, 'M' as u8) {
        fcc = mmioFOURCC!('M' as u8, 'S' as u8, 'V' as u8, 'C' as u8);
    }

    /* try to get a decompressor for that type */
    (*wma).hic = ICLocate(
        ICTYPE_VIDEO,
        fcc,
        (*wma).inbih,
        core::ptr::null_mut(),
        (ICMODE_DECOMPRESS) as WORD,
    );
    'paint_frame: {
        if (*wma).hic.is_null() {
            /* check for builtin DIB compressions */
            fcc = (*(*wma).inbih).biCompression;
            if (fcc == mmioFOURCC!('D' as u8, 'I' as u8, 'B' as u8, ' ' as u8))
                || (fcc == mmioFOURCC!('R' as u8, 'L' as u8, 'E' as u8, ' ' as u8))
                || (fcc == BI_RGB)
                || (fcc == BI_RLE8)
                || (fcc == BI_RLE4)
                || (fcc == BI_BITFIELDS)
            {
                break 'paint_frame;
            }

            WARN!(b"Can't locate codec for the file\n\0".as_ptr() as *const i8);
            return (FALSE) as BOOL;
        }

        outSize = (core::mem::size_of::<BITMAPINFOHEADER>() as usize)
            .wrapping_add(
                (256 as usize)
                    .wrapping_mul(core::mem::size_of::<RGBQUAD>() as usize),
            ) as DWORD;

        (*wma).outbih = malloc(outSize as size_t) as LPBITMAPINFOHEADER;
        if (*wma).outbih.is_null() {
            WARN!(b"Can't alloc output BIH\n\0".as_ptr() as *const i8);
            return (FALSE) as BOOL;
        }
        if ICGetDisplayFormat(
            (*wma).hic,
            (*wma).inbih,
            (*wma).outbih,
            0,
            0,
            0,
        )
        .is_null()
        {
            WARN!(b"Can't open decompressor\n\0".as_ptr() as *const i8);
            return (FALSE) as BOOL;
        }

        (*wma).outdata = malloc((*(*wma).outbih).biSizeImage as size_t) as LPVOID;
        if (*wma).outdata.is_null() {
            WARN!(b"Can't alloc output buffer\n\0".as_ptr() as *const i8);
            return (FALSE) as BOOL;
        }

        if ICSendMessage(
            (*wma).hic,
            ICM_DECOMPRESS_BEGIN as UINT,
            (*wma).inbih as DWORD_PTR,
            (*wma).outbih as DWORD_PTR,
        ) != ICERR_OK as LRESULT
        {
            WARN!(b"Can't begin decompression\n\0".as_ptr() as *const i8);
            return (FALSE) as BOOL;
        }
    }

    // paint_frame:
    (*wma).hdd = DrawDibOpen();
    if (*wma).hdd.is_null() {
        ERR!(b"DrawDibOpen() failed.\n\0".as_ptr() as *const i8);
        free((*wma).outdata as *mut core::ffi::c_void);
        (*wma).outdata = core::ptr::null_mut();
        return (FALSE) as BOOL;
    }

    hDC = if !(*wma).hWndPaint.is_null() {
        GetDC((*wma).hWndPaint)
    } else {
        core::ptr::null_mut()
    };
    if !hDC.is_null() {
        MCIAVI_PaintFrame(wma, hDC);
        ReleaseDC((*wma).hWndPaint, hDC);
    }
    return (TRUE) as BOOL;
}

unsafe extern "system" fn MCIAVI_waveCallback(hwo: HWAVEOUT, uMsg: UINT, dwInstance: DWORD_PTR, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) {
    let mut wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(dwInstance as UINT);

    if wma.is_null() {
        return;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    match uMsg {
        WOM_OPEN | WOM_CLOSE => {}
        WOM_DONE => {
            InterlockedIncrement(core::ptr::addr_of_mut!((*wma).dwEventCount) as *mut ::core::ffi::c_long);

            TRACE!("Returning waveHdr=%Ix\n", dwParam1);
            SetEvent((*wma).hEvent);
        }
        _ => {
            ERR!("Unknown uMsg=%d\n", uMsg);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_OpenAudio(
    wma: *mut WINE_MCIAVI,
    nHdr: *mut ::core::ffi::c_uint,
    pWaveHdr: *mut LPWAVEHDR,
) -> DWORD {
    let mut dwRet: DWORD = 0;
    let mut waveHdr: LPWAVEHDR = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;

    'cleanUp: {
        dwRet = waveOutOpen(
            core::ptr::addr_of_mut!((*wma).hWave) as *mut HWAVEOUT,
            WAVE_MAPPER,
            (*wma).lpWaveFormat,
            MCIAVI_waveCallback as DWORD_PTR,
            (*wma).wDevID as DWORD_PTR,
            CALLBACK_FUNCTION,
        ) as DWORD;
        if dwRet != 0 {
            dwRet = MCIERR_DEVICE_OPEN;
            (*wma).hWave = 0 as _;
            break 'cleanUp;
        }

        /* FIXME: should set up a heuristic to compute the number of wave headers
         * to be used...
         */
        *nHdr = 7;
        waveHdr = calloc(
            *nHdr as usize,
            core::mem::size_of::<WAVEHDR>().wrapping_add((*wma).ash_audio.dwSuggestedBufferSize as usize),
        ) as LPWAVEHDR;
        if waveHdr.is_null() {
            dwRet = MCIERR_DEVICE_OPEN;
            break 'cleanUp;
        }

        i = 0;
        while i < *nHdr {
            /* other fields are zero:ed on allocation */
            (*waveHdr.add(i as usize)).lpData = (waveHdr as *mut ::core::ffi::c_char)
                .add(
                    (*nHdr as usize)
                        .wrapping_mul(core::mem::size_of::<WAVEHDR>())
                        .wrapping_add((i as usize).wrapping_mul((*wma).ash_audio.dwSuggestedBufferSize as usize)),
                ) as LPSTR;
            (*waveHdr.add(i as usize)).dwBufferLength = (*wma).ash_audio.dwSuggestedBufferSize;
            if waveOutPrepareHeader(
                ((*wma).hWave).cast(),
                waveHdr.add(i as usize) as LPWAVEHDR,
                core::mem::size_of::<WAVEHDR>() as UINT,
            ) != 0
            {
                dwRet = MCIERR_INTERNAL;
                break 'cleanUp;
            }
            i = i.wrapping_add(1);
        }

        if (*wma).dwCurrVideoFrame != 0 && !(*wma).lpWaveFormat.is_null() {
            /* FIXME: Should recompute dwCurrAudioBlock, except unsynchronized sound & video */
        }
        (*wma).dwCurrAudioBlock = 0;

        (*wma).hEvent = CreateEventW(
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null(),
        );
        (*wma).dwEventCount = (*nHdr).wrapping_sub(1) as LONG;
        *pWaveHdr = waveHdr;
    }
    return dwRet;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_PlayAudioBlocks(
    mut wma: *mut WINE_MCIAVI,
    mut nHdr: ::core::ffi::c_uint,
    mut waveHdr: LPWAVEHDR,
) {
    if (*wma).lpAudioIndex.is_null() {
        return;
    }
    WINE_TRACE!("%ld (ec=%lu)\n", (*(*wma).lpAudioIndex.offset((*wma).dwCurrAudioBlock as isize)).dwOffset, (*wma).dwEventCount);
    while (*wma).dwStatus != MCI_MODE_STOP
        && (*wma).dwStatus != MCI_MODE_NOT_READY
        && (*wma).dwCurrAudioBlock < (*wma).dwPlayableAudioBlocks
    {
        let mut whidx: ::core::ffi::c_uint =
            (*wma).dwCurrAudioBlock.wrapping_rem(nHdr as DWORD) as ::core::ffi::c_uint;
        ResetEvent((*wma).hEvent);
        if InterlockedDecrement(
            ::core::ptr::addr_of_mut!((*wma).dwEventCount) as *mut ::core::ffi::c_long,
        ) < 0 as ::core::ffi::c_long
            || (*(*wma).lpAudioIndex.offset((*wma).dwCurrAudioBlock as isize)).dwOffset == 0
        {
            InterlockedIncrement(
                ::core::ptr::addr_of_mut!((*wma).dwEventCount) as *mut ::core::ffi::c_long,
            );
            break;
        } else {
            mmioSeek(
                (*wma).hFile,
                (*(*wma).lpAudioIndex.offset((*wma).dwCurrAudioBlock as isize)).dwOffset as LONG,
                (SEEK_SET as i32),
            );
            mmioRead(
                (*wma).hFile,
                (*waveHdr.offset(whidx as isize)).lpData as HPSTR,
                (*(*wma).lpAudioIndex.offset((*wma).dwCurrAudioBlock as isize)).dwSize as LONG,
            );
            (*waveHdr.offset(whidx as isize)).dwFlags &= !WHDR_DONE as DWORD;
            (*waveHdr.offset(whidx as isize)).dwBufferLength =
                (*(*wma).lpAudioIndex.offset((*wma).dwCurrAudioBlock as isize)).dwSize;
            waveOutWrite(
                (*wma).hWave as HWAVEOUT,
                waveHdr.offset(whidx as isize) as LPWAVEHDR,
                ::core::mem::size_of::<WAVEHDR>() as UINT,
            );
            (*wma).dwCurrAudioBlock = (*wma).dwCurrAudioBlock.wrapping_add(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_PaintFrame(wma: *mut WINE_MCIAVI, hDC: HDC) -> ::core::ffi::c_double {
    let mut pBitmapData: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut pBitmapInfo: LPBITMAPINFO = core::ptr::null_mut();
    let mut frame: DWORD = 0;

    if hDC.is_null() || (*wma).inbih.is_null() {
        return 0.0;
    }

    if (*wma).dwCurrVideoFrame >= (*wma).dwPlayableVideoFrames {
        frame = (*wma).dwPlayableVideoFrames.wrapping_sub(1);
    } else {
        frame = (*wma).dwCurrVideoFrame;
    }

    TRACE!(
        "Painting frame %lu (cached %lu)\n",
        frame,
        (*wma).dwCachedFrame
    );

    if frame != (*wma).dwCachedFrame {
        {
            if (*wma).dwCurrVideoFrame >= (*wma).dwPlayableVideoFrames {
                ERR!(
                    "Invalid frame requested. Current : %u Total Playable %u\n",
                    (*wma).dwCurrVideoFrame,
                    (*wma).dwPlayableVideoFrames
                );
                return 0.0;
            }
        }
        if (*(*wma).lpVideoIndex.offset(frame as isize)).dwOffset == 0 {
            return 0.0;
        }

        if (*(*wma).lpVideoIndex.offset(frame as isize)).dwSize != 0 {
            mmioSeek(
                (*wma).hFile,
                (*(*wma).lpVideoIndex.offset(frame as isize)).dwOffset as LONG,
                (SEEK_SET as i32),
            );
            mmioRead(
                (*wma).hFile,
                (*wma).indata as HPSTR,
                (*(*wma).lpVideoIndex.offset(frame as isize)).dwSize as LONG,
            );

            (*(*wma).inbih).biSizeImage = (*(*wma).lpVideoIndex.offset(frame as isize)).dwSize;

            if !(*wma).hic.is_null()
                && ICDecompress(
                    (*wma).hic,
                    0,
                    (*wma).inbih,
                    (*wma).indata,
                    (*wma).outbih,
                    (*wma).outdata,
                ) != ICERR_OK
            {
                WARN!("Decompression error\n");
                return 0.0;
            }
        }

        (*wma).dwCachedFrame = frame;
    }

    if !(*wma).hic.is_null() {
        pBitmapData = (*wma).outdata as *mut ::core::ffi::c_void;
        pBitmapInfo = (*wma).outbih as LPBITMAPINFO;
    } else {
        pBitmapData = (*wma).indata as *mut ::core::ffi::c_void;
        pBitmapInfo = (*wma).inbih as LPBITMAPINFO;
    }

    DrawDibDraw(
        (*wma).hdd,
        hDC,
        (*wma).dest.left,
        (*wma).dest.top,
        (*wma).dest.right - (*wma).dest.left,
        (*wma).dest.bottom - (*wma).dest.top,
        core::ptr::addr_of_mut!((*pBitmapInfo).bmiHeader),
        pBitmapData,
        (*wma).source.left,
        (*wma).source.top,
        (*wma).source.right - (*wma).source.left,
        (*wma).source.bottom - (*wma).source.top,
        0,
    );

    return ((*wma).ash_video.dwScale as ::core::ffi::c_double
        / (*wma).ash_video.dwRate as ::core::ffi::c_double)
        * 1000000.0;
}
