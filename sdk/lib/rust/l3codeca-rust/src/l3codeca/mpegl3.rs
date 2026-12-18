use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut PCM_Formats: [Format; 36] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 12000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 12000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 12000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 12000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 16000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 16000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 16000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 16000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 24000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 24000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 24000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 24000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 32000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 32000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 32000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 32000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
];

static mut MPEG3_Formats: [Format; 18] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 12000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 12000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 16000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 16000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 24000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 24000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 32000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 32000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 0 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Format {
    pub nChannels: i32,
    pub nBits: i32,
    pub rate: i32,
}

pub type PFormat = *mut Format;

unsafe extern "C" fn MPEG3_GetFormatIndex(mut wfx: LPWAVEFORMATEX) -> DWORD {
    let mut i: ::core::ffi::c_int = 0;
    let mut hi: ::core::ffi::c_int = 0;
    let mut fmts: *const Format = ::core::ptr::null::<Format>();
    match ((*wfx).wFormatTag as ::core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            hi = ARRAY_SIZE!(PCM_Formats) as ::core::ffi::c_int;
            fmts = &raw const PCM_Formats as *const Format;
        }
        WAVE_FORMAT_MPEG | WAVE_FORMAT_MPEGLAYER3 => {
            hi = ARRAY_SIZE!(MPEG3_Formats) as ::core::ffi::c_int;
            fmts = &raw const MPEG3_Formats as *const Format;
        }
        _ => return 0xFFFFFFFF,
    }
    i = 0;
    while i < hi {
        if (*wfx).nChannels as ::core::ffi::c_int == (*fmts.offset(i as isize)).nChannels
            && (*wfx).nSamplesPerSec == (*fmts.offset(i as isize)).rate as DWORD
            && ((*wfx).wBitsPerSample as ::core::ffi::c_int == (*fmts.offset(i as isize)).nBits
                || (*fmts.offset(i as isize)).nBits == 0)
        {
            return i as DWORD;
        }
        i += 1;
    }
    return 0xFFFFFFFF;
}
unsafe extern "C" fn MPEG3_drvOpen(str: LPCSTR) -> LRESULT {
    mpg123_init();
    return 1;
}

unsafe extern "C" fn MPEG3_drvClose(dwDevID: DWORD_PTR) -> LRESULT {
    mpg123_exit();
    return 1;
}

unsafe extern "C" fn mp3_horse(
    handle: *mut mpg123_handle,
    src: *const u8,
    nsrc: *mut DWORD,
    dst: *mut u8,
    ndst: *mut DWORD,
) {
    let mut ret: i32;
    let mut size: usize;
    let mut dpos: DWORD = 0;

    if *nsrc > 0 {
        ret = mpg123_feed(handle, src, *nsrc as usize);
        if ret != MPG123_OK {
            ERR!("Error feeding data\n");
            *nsrc = 0;
            *ndst = *nsrc;
            return;
        }
    }

    loop {
        size = 0;
        ret = mpg123_read(
            handle,
            dst.add(dpos as usize) as *mut core::ffi::c_void,
            (*ndst).wrapping_sub(dpos) as usize,
            core::ptr::addr_of_mut!(size),
        );
        if ret == MPG123_ERR {
            *nsrc = 0;
            *ndst = *nsrc;
            return;
        }

        if ret == MPG123_NEW_FORMAT {
            let mut rate: core::ffi::c_long = 0;
            let mut channels: i32 = 0;
            let mut enc: i32 = 0;
            mpg123_getformat(handle, core::ptr::addr_of_mut!(rate), core::ptr::addr_of_mut!(channels), core::ptr::addr_of_mut!(enc));
            TRACE!("New format: %li Hz, %i channels, encoding value %i\n", rate, channels, enc);
        }
        dpos = (dpos as usize).wrapping_add(size) as DWORD;
        if dpos >= *ndst {
            break;
        }
        if !(ret != MPG123_ERR && ret != MPG123_NEED_MORE) {
            break;
        }
    }
    *ndst = dpos;
}

unsafe extern "C" fn MPEG3_StreamOpen(instance: *mut ACMDRVSTREAMINSTANCE) -> LRESULT {
    let mut handle: *mut mpg123_handle = core::ptr::null_mut();
    let mut err: core::ffi::c_int = 0;

    assert!(!(((*instance).fdwOpen & ACM_STREAMOPENF_ASYNC) != 0));

    if MPEG3_GetFormatIndex((*instance).pwfxSrc as LPWAVEFORMATEX) == 0xFFFFFFFF
        || MPEG3_GetFormatIndex((*instance).pwfxDst as LPWAVEFORMATEX) == 0xFFFFFFFF
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }

    if (*(*instance).pwfxDst).wFormatTag as core::ffi::c_int != (WAVE_FORMAT_PCM as i32) {
        return MMSYSERR_NOTSUPPORTED as LRESULT;
    }

    if (*(*instance).pwfxSrc).wFormatTag as core::ffi::c_int != (WAVE_FORMAT_MPEGLAYER3 as i32)
        && (*(*instance).pwfxSrc).wFormatTag as core::ffi::c_int != (WAVE_FORMAT_MPEG as i32)
    {
        return MMSYSERR_NOTSUPPORTED as LRESULT;
    }

    if (*(*instance).pwfxSrc).wFormatTag as core::ffi::c_int == (WAVE_FORMAT_MPEGLAYER3 as i32) {
        let mp3_format: *mut MPEGLAYER3WAVEFORMAT =
            (*instance).pwfxSrc as *mut MPEGLAYER3WAVEFORMAT;

        if ((*(*instance).pwfxSrc).cbSize as core::ffi::c_int) < (MPEGLAYER3_WFX_EXTRA_BYTES as i32)
            || (*mp3_format).wID as core::ffi::c_int != (MPEGLAYER3_ID_MPEG as i32)
        {
            return ACMERR_NOTPOSSIBLE as LRESULT;
        }
    }

    if (*(*instance).pwfxSrc).nSamplesPerSec != (*(*instance).pwfxDst).nSamplesPerSec
        || (*(*instance).pwfxSrc).nChannels as core::ffi::c_int
            != (*(*instance).pwfxDst).nChannels as core::ffi::c_int
        || (*(*instance).pwfxDst).wBitsPerSample as core::ffi::c_int != 16
    {
        return MMSYSERR_NOTSUPPORTED as LRESULT;
    }

    handle = mpg123_new(core::ptr::null_mut(), core::ptr::addr_of_mut!(err));
    (*instance).dwDriver = handle as DWORD_PTR;
    mpg123_open_feed(handle);

    /* mpg123 may find a XING header in the mp3 and use that information
     * to ask for seeks in order to read specific frames in the file.
     * We cannot allow that since the caller application is feeding us.
     * This fixes problems for mp3 files encoded with LAME (bug 42361)
     */
    mpg123_param(handle, MPG123_ADD_FLAGS, MPG123_IGNORE_INFOFRAME as c_long, 0.0);

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn MPEG3_StreamClose(instance: *mut ACMDRVSTREAMINSTANCE) -> LRESULT {
    let mut handle: *mut mpg123_handle = (*instance).dwDriver as *mut mpg123_handle;

    mpg123_close(handle);
    mpg123_delete(handle);
    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn MPEG3_DriverDetails(add: PACMDRIVERDETAILSW) -> LRESULT {
    (*add).fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
    (*add).fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
    (*add).wMid = (MM_FRAUNHOFER_IIS as u16);
    (*add).wPid = (MM_FHGIIS_MPEGLAYER3_DECODE as u16);
    (*add).vdwACM = 0x01000000;
    (*add).vdwDriver = 0x01000000;
    (*add).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    (*add).cFormatTags = 3; /* PCM, MPEG3 */
    (*add).cFilterTags = 0;
    (*add).hicon = core::ptr::null_mut();
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"MPEG Layer-3 Codec\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szShortName) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szShortName)) as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Wine MPEG3 decoder\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szLongName) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szLongName)) as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Brought to you by the Wine team...\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szCopyright) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szCopyright)) as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Refer to LICENSE file\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szLicensing) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szLicensing)) as i32,
    );
    (*add).szFeatures[0] = 0;

    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn MPEG3_FormatTagDetails(mut aftd: PACMFORMATTAGDETAILSW, mut dwQuery: DWORD) -> LRESULT {
    static mut szPcm: [u16; 4] = [0x0050u16, 0x0043, 0x004D, 0x0000];
    static mut szMpeg3: [u16; 6] = [0x004Du16, 0x0050, 0x0065, 0x0067, 0x0033, 0x0000];
    static mut szMpeg: [u16; 5] = [0x004Du16, 0x0050, 0x0065, 0x0067, 0x0000];

    let mut at: u8 = if dwQuery == ACM_FORMATTAGDETAILSF_INDEX {
        0
    } else if dwQuery == ACM_FORMATTAGDETAILSF_LARGESTSIZE {
        1
    } else if dwQuery == ACM_FORMATTAGDETAILSF_FORMATTAG {
        2
    } else {
        3
    };
    loop {
        if at == 0 {
            if (*aftd).dwFormatTagIndex > 2 {
                return (ACMERR_NOTPOSSIBLE) as LRESULT;
            }
            break;
        }
        if at == 1 {
            if (*aftd).dwFormatTag == WAVE_FORMAT_UNKNOWN {
                (*aftd).dwFormatTagIndex = 2; /* WAVE_FORMAT_MPEG is biggest */
                break;
            }
            /* fall through */
            at = 2;
            continue;
        }
        if at == 2 {
            if (*aftd).dwFormatTag == WAVE_FORMAT_PCM {
                (*aftd).dwFormatTagIndex = 0;
            } else if (*aftd).dwFormatTag == WAVE_FORMAT_MPEGLAYER3 {
                (*aftd).dwFormatTagIndex = 1;
            } else if (*aftd).dwFormatTag == WAVE_FORMAT_MPEG {
                (*aftd).dwFormatTagIndex = 2;
            } else {
                return (ACMERR_NOTPOSSIBLE) as LRESULT;
            }
            break;
        }
        WARN!("Unsupported query %08lx\n", dwQuery);
        return (MMSYSERR_NOTSUPPORTED) as LRESULT;
    }

    (*aftd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    if (*aftd).dwFormatTagIndex == 0 {
        (*aftd).dwFormatTag = WAVE_FORMAT_PCM;
        (*aftd).cbFormatSize = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
        (*aftd).cStandardFormats = ARRAY_SIZE!(PCM_Formats) as DWORD;
        lstrcpyW(
            core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
            core::ptr::addr_of!(szPcm) as LPCWSTR,
        );
    } else if (*aftd).dwFormatTagIndex == 1 {
        (*aftd).dwFormatTag = WAVE_FORMAT_MPEGLAYER3;
        (*aftd).cbFormatSize = core::mem::size_of::<MPEGLAYER3WAVEFORMAT>() as DWORD;
        (*aftd).cStandardFormats = 0;
        lstrcpyW(
            core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
            core::ptr::addr_of!(szMpeg3) as LPCWSTR,
        );
    } else if (*aftd).dwFormatTagIndex == 2 {
        (*aftd).dwFormatTag = WAVE_FORMAT_MPEG;
        (*aftd).cbFormatSize = core::mem::size_of::<MPEG1WAVEFORMAT>() as DWORD;
        (*aftd).cStandardFormats = 0;
        lstrcpyW(
            core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
            core::ptr::addr_of!(szMpeg) as LPCWSTR,
        );
    }
    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn MPEG3_FormatDetails(afd: PACMFORMATDETAILSW, dwQuery: DWORD) -> LRESULT {
    match dwQuery {
        ACM_FORMATDETAILSF_FORMAT => {
            if MPEG3_GetFormatIndex((*afd).pwfx as LPWAVEFORMATEX) == 0xFFFFFFFF {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATDETAILSF_INDEX => {
            (*(*afd).pwfx).wFormatTag = (*afd).dwFormatTag as WORD;
            match (*afd).dwFormatTag {
                WAVE_FORMAT_PCM => {
                    if (*afd).dwFormatIndex as usize >= ARRAY_SIZE!(PCM_Formats) as usize {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = PCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = PCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = PCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    /* native MSACM uses a PCMWAVEFORMAT structure, so cbSize is not accessible
                     * afd->pwfx->cbSize = 0;
                     */
                    (*(*afd).pwfx).nBlockAlign = (((*(*afd).pwfx).nChannels as i32
                        * (*(*afd).pwfx).wBitsPerSample as i32)
                        / 8) as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx)
                        .nSamplesPerSec
                        .wrapping_mul((*(*afd).pwfx).nBlockAlign as DWORD);
                    // break
                }
                WAVE_FORMAT_MPEGLAYER3 | WAVE_FORMAT_MPEG => {
                    WARN!("Encoding to MPEG is not supported\n");
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                _ => {
                    WARN!("Unsupported tag %08lx\n", (*afd).dwFormatTag);
                    return MMSYSERR_INVALPARAM as LRESULT;
                }
            }
            // break
        }
        _ => {
            WARN!("Unsupported query %08lx\n", dwQuery);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    (*afd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD;
    (*afd).szFormat[0 as usize] = 0 as WCHAR; /* let MSACM format this for us... */

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn MPEG3_FormatSuggest(adfs: PACMDRVFORMATSUGGEST) -> LRESULT {
    /* some tests ... */
    if ((*adfs).cbwfxSrc as usize) < core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || ((*adfs).cbwfxDst as usize) < core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || MPEG3_GetFormatIndex((*adfs).pwfxSrc as LPWAVEFORMATEX) == 0xFFFFFFFF as DWORD
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }
    /* FIXME: should do those tests against the real size (according to format tag */

    /* If no suggestion for destination, then copy source value */
    if ((*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_NCHANNELS as DWORD)) == 0 {
        (*(*adfs).pwfxDst).nChannels = (*(*adfs).pwfxSrc).nChannels;
    }
    if ((*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_NSAMPLESPERSEC as DWORD)) == 0 {
        (*(*adfs).pwfxDst).nSamplesPerSec = (*(*adfs).pwfxSrc).nSamplesPerSec;
    }
    if ((*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_WBITSPERSAMPLE as DWORD)) == 0 {
        (*(*adfs).pwfxDst).wBitsPerSample = 16 as WORD;
    }
    if ((*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_WFORMATTAG as DWORD)) == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag as core::ffi::c_int == WAVE_FORMAT_PCM as core::ffi::c_int {
            WARN!("Encoding to MPEG is not supported\n");
            return ACMERR_NOTPOSSIBLE as LRESULT;
        } else {
            (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_PCM as WORD;
        }
    }

    /* check if result is ok */
    if MPEG3_GetFormatIndex((*adfs).pwfxDst as LPWAVEFORMATEX) == 0xFFFFFFFF as DWORD {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }

    /* recompute other values */
    match ((*(*adfs).pwfxDst).wFormatTag as core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            (*(*adfs).pwfxDst).nBlockAlign = (((*(*adfs).pwfxDst).nChannels as core::ffi::c_int
                * (*(*adfs).pwfxDst).wBitsPerSample as core::ffi::c_int)
                / 8 as core::ffi::c_int) as WORD;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul((*(*adfs).pwfxDst).nBlockAlign as DWORD);
        }
        WAVE_FORMAT_MPEG | WAVE_FORMAT_MPEGLAYER3 => {
            WARN!("Encoding to MPEG is not supported\n");
            return ACMERR_NOTPOSSIBLE as LRESULT;
        }
        _ => {
            FIXME!("\n");
        }
    }

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn MPEG3_StreamSize(adsi: PACMDRVSTREAMINSTANCE, adss: PACMDRVSTREAMSIZE) -> LRESULT {
    let mut nblocks: DWORD = 0;
    match (*adss).fdwSize {
        ACM_STREAMSIZEF_DESTINATION => {
            /* cbDstLength => cbSrcLength */
            if (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
                && ((*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEGLAYER3 as i32)
                    || (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEG as i32))
            {
                nblocks = (*adss)
                    .cbDstLength
                    .wrapping_sub(3000 as DWORD)
                    .wrapping_div(
                        ((*(*adsi).pwfxDst)
                            .nAvgBytesPerSec
                            .wrapping_mul(1152 as DWORD)
                            .wrapping_div((*(*adsi).pwfxDst).nSamplesPerSec)
                            as ::core::ffi::c_double
                            + 0.5f64) as DWORD,
                    );
                if nblocks == 0 as DWORD {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                (*adss).cbSrcLength = nblocks
                    .wrapping_mul(1152 as DWORD)
                    .wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
            } else if ((*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEGLAYER3 as i32)
                || (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEG as i32))
                && (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
            {
                nblocks = (*adss).cbDstLength.wrapping_div(
                    ((*(*adsi).pwfxDst).nBlockAlign as ::core::ffi::c_int
                        * 1152 as ::core::ffi::c_int) as DWORD,
                );
                if nblocks == 0 as DWORD {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                (*adss).cbSrcLength = nblocks.wrapping_mul(
                    (*(*adsi).pwfxSrc)
                        .nAvgBytesPerSec
                        .wrapping_mul(1152 as DWORD)
                        .wrapping_div((*(*adsi).pwfxSrc).nSamplesPerSec),
                );
            } else {
                return MMSYSERR_NOTSUPPORTED as LRESULT;
            }
        }
        ACM_STREAMSIZEF_SOURCE => {
            /* cbSrcLength => cbDstLength */
            if (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
                && ((*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEGLAYER3 as i32)
                    || (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEG as i32))
            {
                nblocks = (*adss).cbSrcLength.wrapping_div(
                    ((*(*adsi).pwfxSrc).nBlockAlign as ::core::ffi::c_int
                        * 1152 as ::core::ffi::c_int) as DWORD,
                );
                if (*adss).cbSrcLength.wrapping_rem(
                    ((*(*adsi).pwfxSrc).nBlockAlign as ::core::ffi::c_int
                        * 1152 as ::core::ffi::c_int) as DWORD,
                ) != 0
                {
                    /* Round block count up. */
                    nblocks = nblocks.wrapping_add(1);
                }
                if nblocks == 0 as DWORD {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                (*adss).cbDstLength = (3000 as DWORD).wrapping_add(
                    nblocks.wrapping_mul(
                        ((*(*adsi).pwfxDst)
                            .nAvgBytesPerSec
                            .wrapping_mul(1152 as DWORD)
                            .wrapping_div((*(*adsi).pwfxDst).nSamplesPerSec)
                            as ::core::ffi::c_double
                            + 0.5f64) as DWORD,
                    ),
                );
            } else if ((*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEGLAYER3 as i32)
                || (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MPEG as i32))
                && (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
            {
                nblocks = (*adss).cbSrcLength.wrapping_div(
                    (*(*adsi).pwfxSrc)
                        .nAvgBytesPerSec
                        .wrapping_mul(1152 as DWORD)
                        .wrapping_div((*(*adsi).pwfxSrc).nSamplesPerSec),
                );
                if (*adss).cbSrcLength.wrapping_rem(
                    (*(*adsi).pwfxSrc)
                        .nAvgBytesPerSec
                        .wrapping_mul(1152 as DWORD)
                        .wrapping_div((*(*adsi).pwfxSrc).nSamplesPerSec),
                ) != 0
                {
                    /* Round block count up. */
                    nblocks = nblocks.wrapping_add(1);
                }
                if nblocks == 0 as DWORD {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                (*adss).cbDstLength = nblocks
                    .wrapping_mul(1152 as DWORD)
                    .wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD);
            } else {
                return MMSYSERR_NOTSUPPORTED as LRESULT;
            }
        }
        _ => {
            WARN!("Unsupported query %08lx\n", (*adss).fdwSize);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn MPEG3_StreamConvert(
    mut instance: *mut ACMDRVSTREAMINSTANCE,
    mut adsh: *mut ACMDRVSTREAMHEADER,
) -> LRESULT {
    let mut handle: *mut mpg123_handle = (*instance).dwDriver as *mut mpg123_handle;
    let mut nsrc: DWORD = (*adsh).cbSrcLength;
    let mut ndst: DWORD = (*adsh).cbDstLength;
    if (*adsh).fdwConvert
        & (!(ACM_STREAMCONVERTF_BLOCKALIGN | ACM_STREAMCONVERTF_END | ACM_STREAMCONVERTF_START)) as DWORD
        != 0
    {
        WARN!("Unsupported fdwConvert (%08lx), ignoring it\n", (*adsh).fdwConvert);
    }
    /* ACM_STREAMCONVERTF_BLOCKALIGN
     *	currently all conversions are block aligned, so do nothing for this flag
     * ACM_STREAMCONVERTF_END
     *	no pending data, so do nothing for this flag
     */
    if ((*adsh).fdwConvert & ACM_STREAMCONVERTF_START) != 0 {
        mpg123_feedseek(
            handle,
            0 as off_t,
            SEEK_SET as c_int,
            core::ptr::null_mut::<off_t>(),
        );
        mpg123_close(handle);
        mpg123_open_feed(handle);
    }

    mp3_horse(
        handle,
        (*adsh).pbSrc as *const core::ffi::c_uchar,
        &raw mut nsrc,
        (*adsh).pbDst as *mut core::ffi::c_uchar,
        &raw mut ndst,
    );
    (*adsh).cbSrcLengthUsed = nsrc;
    (*adsh).cbDstLengthUsed = ndst;

    return MMSYSERR_NOERROR as LRESULT;
}
#[no_mangle]
pub unsafe extern "system" fn MPEG3_DriverProc(
    mut dwDevID: DWORD_PTR,
    mut hDriv: HDRVR,
    mut wMsg: UINT,
    mut dwParam1: LPARAM,
    mut dwParam2: LPARAM,
) -> LRESULT {
    WINE_TRACE!("(%08Ix %p %04x %08Ix %08Ix);\n", dwDevID, hDriv, wMsg, dwParam1, dwParam2);
    match wMsg {
        DRV_LOAD => return 1,
        DRV_FREE => return 1,
        DRV_OPEN => return MPEG3_drvOpen(dwParam1 as LPSTR as LPCSTR),
        DRV_CLOSE => return MPEG3_drvClose(dwDevID),
        DRV_ENABLE => return 1,
        DRV_DISABLE => return 1,
        DRV_QUERYCONFIGURE => return 1,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"MPEG3 filter !\0" as *const u8 as LPCSTR,
                b"Wine Driver\0" as *const u8 as LPCSTR,
                MB_OK as UINT,
            );
            return 1;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        ACMDM_DRIVER_NOTIFY => {
            /* no caching from other ACM drivers is done so far */
            return MMSYSERR_NOERROR as LRESULT;
        }
        ACMDM_DRIVER_DETAILS => {
            return MPEG3_DriverDetails(dwParam1 as PACMDRIVERDETAILSW);
        }
        ACMDM_FORMATTAG_DETAILS => {
            return MPEG3_FormatTagDetails(dwParam1 as PACMFORMATTAGDETAILSW, dwParam2 as DWORD);
        }
        ACMDM_FORMAT_DETAILS => {
            return MPEG3_FormatDetails(dwParam1 as PACMFORMATDETAILSW, dwParam2 as DWORD);
        }
        ACMDM_FORMAT_SUGGEST => {
            return MPEG3_FormatSuggest(dwParam1 as PACMDRVFORMATSUGGEST);
        }
        ACMDM_STREAM_OPEN => {
            return MPEG3_StreamOpen(dwParam1 as *mut ACMDRVSTREAMINSTANCE);
        }
        ACMDM_STREAM_CLOSE => {
            return MPEG3_StreamClose(dwParam1 as *mut ACMDRVSTREAMINSTANCE);
        }
        ACMDM_STREAM_SIZE => {
            return MPEG3_StreamSize(
                dwParam1 as PACMDRVSTREAMINSTANCE,
                dwParam2 as PACMDRVSTREAMSIZE,
            );
        }
        ACMDM_STREAM_CONVERT => {
            return MPEG3_StreamConvert(
                dwParam1 as *mut ACMDRVSTREAMINSTANCE,
                dwParam2 as *mut ACMDRVSTREAMHEADER,
            );
        }
        ACMDM_HARDWARE_WAVE_CAPS_INPUT
        | ACMDM_HARDWARE_WAVE_CAPS_OUTPUT
        | ACMDM_FILTERTAG_DETAILS
        | ACMDM_FILTER_DETAILS
        | ACMDM_STREAM_RESET => {
            /* this converter is not a hardware driver / not a filter /
               only needed for asynchronous driver... we aren't, so just say it */
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
        ACMDM_STREAM_PREPARE | ACMDM_STREAM_UNPREPARE => {
            /* nothing special to do here... so don't do anything */
            return MMSYSERR_NOERROR as LRESULT;
        }
        _ => return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2),
    }
}
