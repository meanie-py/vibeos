use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut gsm_rates: [DWORD; 6] = [
    8000 as ::core::ffi::c_int as DWORD,
    11025 as ::core::ffi::c_int as DWORD,
    22050 as ::core::ffi::c_int as DWORD,
    44100 as ::core::ffi::c_int as DWORD,
    48000 as ::core::ffi::c_int as DWORD,
    96000 as ::core::ffi::c_int as DWORD,
];

// WINE_DEFAULT_DEBUG_CHANNEL(gsm): debug channel is handled by the crate's ERR!/WARN!/FIXME!/TRACE! macros.

// The `#ifdef SONAME_LIBGSM` arm (libgsm dlopen state, GSM_Stream*) is compiled OUT: config.h
// leaves SONAME_LIBGSM undefined. Only the `#else` arms are ported.
unsafe extern "C" fn GSM_drvFree() -> LRESULT {
    return 1;
}

unsafe extern "C" fn GSM_DriverDetails(add: PACMDRIVERDETAILSW) -> LRESULT {
    (*add).fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC as FOURCC;
    (*add).fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED as FOURCC;
    /* Details found from probing native msgsm32.acm */
    (*add).wMid = MM_MICROSOFT as WORD;
    (*add).wPid = MM_MSFT_ACM_GSM610 as WORD;
    (*add).vdwACM = 0x3320000 as DWORD;
    (*add).vdwDriver = 0x4000000 as DWORD;
    (*add).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD;
    (*add).cFormatTags = 2 as DWORD;
    (*add).cFilterTags = 0 as DWORD;
    (*add).hicon = core::ptr::null_mut();
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        b"Microsoft GSM 6.10\0".as_ptr() as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!((*add).szShortName) as LPWSTR,
        ARRAY_SIZE_PACKED!((*add).szShortName) as ::core::ffi::c_int,
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        b"Wine GSM 6.10 libgsm codec\0".as_ptr() as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!((*add).szLongName) as LPWSTR,
        ARRAY_SIZE_PACKED!((*add).szLongName) as ::core::ffi::c_int,
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        b"Brought to you by the Wine team...\0".as_ptr() as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!((*add).szCopyright) as LPWSTR,
        ARRAY_SIZE_PACKED!((*add).szCopyright) as ::core::ffi::c_int,
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        b"Refer to LICENSE file\0".as_ptr() as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!((*add).szLicensing) as LPWSTR,
        ARRAY_SIZE_PACKED!((*add).szLicensing) as ::core::ffi::c_int,
    );
    (*add).szFeatures[0 as usize] = 0 as WCHAR;
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn GSM_FormatValidate(wfx: *const WAVEFORMATEX) -> BOOL {
    if (*wfx).nChannels as i32 != 1 {
        return (FALSE) as BOOL;
    }

    match ((*wfx).wFormatTag as i32) as u32 {
        WAVE_FORMAT_PCM => {
            if (*wfx).wBitsPerSample as i32 != 16 {
                WARN!("PCM wBitsPerSample %u\n", (*wfx).wBitsPerSample);
                return (FALSE) as BOOL;
            }
            if (*wfx).nBlockAlign as i32 != 2 {
                WARN!("PCM nBlockAlign %u\n", (*wfx).nBlockAlign);
                return (FALSE) as BOOL;
            }
            if (*wfx).nAvgBytesPerSec
                != ((*wfx).nBlockAlign as DWORD).wrapping_mul((*wfx).nSamplesPerSec)
            {
                WARN!(
                    "PCM nAvgBytesPerSec %u/%u\n",
                    (*wfx).nAvgBytesPerSec,
                    ((*wfx).nBlockAlign as DWORD).wrapping_mul((*wfx).nSamplesPerSec)
                );
                return (FALSE) as BOOL;
            }
            return (TRUE) as BOOL;
        }
        WAVE_FORMAT_GSM610 => {
            if ((*wfx).cbSize as usize) < (core::mem::size_of::<WORD>() as usize) {
                WARN!("GSM cbSize %u\n", (*wfx).cbSize);
                return (FALSE) as BOOL;
            }
            if (*wfx).wBitsPerSample as i32 != 0 {
                WARN!("GSM wBitsPerSample %u\n", (*wfx).wBitsPerSample);
                return FALSE as BOOL;
            }
            if (*wfx).nBlockAlign as i32 != 65 {
                WARN!("GSM nBlockAlign %u\n", (*wfx).nBlockAlign);
                return FALSE as BOOL;
            }
            if (*(wfx as *const GSM610WAVEFORMAT)).wSamplesPerBlock as i32
                != 320
            {
                WARN!(
                    "GSM wSamplesPerBlock %u\n",
                    (*(wfx as *const GSM610WAVEFORMAT)).wSamplesPerBlock
                );
                return FALSE as BOOL;
            }
            if (*wfx).nAvgBytesPerSec
                != (*wfx)
                    .nSamplesPerSec
                    .wrapping_mul(65 as DWORD)
                    .wrapping_div(320 as DWORD)
            {
                WARN!(
                    "GSM nAvgBytesPerSec %d / %d\n",
                    (*wfx).nAvgBytesPerSec,
                    (*wfx)
                        .nSamplesPerSec
                        .wrapping_mul(65 as DWORD)
                        .wrapping_div(320 as DWORD)
                );
                return FALSE as BOOL;
            }
            return TRUE as BOOL;
        }
        _ => return FALSE as BOOL,
    }

    (FALSE as i32)
}

unsafe extern "C" fn GSM_FormatTagDetails(aftd: PACMFORMATTAGDETAILSW, dwQuery: DWORD) -> LRESULT {
    static szPcm: [WCHAR; 4] = [0x0050u16, 0x0043, 0x004D, 0x0000];
    static szGsm: [WCHAR; 9] = [0x0047u16, 0x0053, 0x004D, 0x0020, 0x0036, 0x002E, 0x0031, 0x0030, 0x0000];
    let mut run_inner: bool = false;

    match dwQuery {
        ACM_FORMATTAGDETAILSF_INDEX => {
            if (*aftd).dwFormatTagIndex > 1 {
                return (ACMERR_NOTPOSSIBLE) as LRESULT;
            }
        }
        ACM_FORMATTAGDETAILSF_LARGESTSIZE => {
            if (*aftd).dwFormatTag == WAVE_FORMAT_UNKNOWN {
                (*aftd).dwFormatTagIndex = 1;
            } else {
                /* fall through */
                run_inner = true;
            }
        }
        ACM_FORMATTAGDETAILSF_FORMATTAG => {
            run_inner = true;
        }
        _ => {
            WARN!("Unsupported query %08x\n", dwQuery);
            return (MMSYSERR_NOTSUPPORTED) as LRESULT;
        }
    }

    if run_inner {
        match (*aftd).dwFormatTag {
            WAVE_FORMAT_PCM => {
                (*aftd).dwFormatTagIndex = 0;
            }
            WAVE_FORMAT_GSM610 => {
                (*aftd).dwFormatTagIndex = 1;
            }
            _ => {
                return (ACMERR_NOTPOSSIBLE) as LRESULT;
            }
        }
    }

    (*aftd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    match (*aftd).dwFormatTagIndex {
        0 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_PCM;
            (*aftd).cbFormatSize = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(gsm_rates);
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                core::ptr::addr_of!(szPcm) as LPCWSTR,
            );
        }
        1 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_GSM610;
            (*aftd).cbFormatSize = core::mem::size_of::<GSM610WAVEFORMAT>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(gsm_rates);
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                core::ptr::addr_of!(szGsm) as LPCWSTR,
            );
        }
        _ => {}
    }
    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn GSM_FormatDetails(mut afd: PACMFORMATDETAILSW, mut dwQuery: DWORD) -> LRESULT {
    match dwQuery {
        ACM_FORMATDETAILSF_FORMAT => {
            if GSM_FormatValidate((*afd).pwfx as *const WAVEFORMATEX) == 0 {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATDETAILSF_INDEX => {
            (*(*afd).pwfx).wFormatTag = (*afd).dwFormatTag as WORD;
            match (*afd).dwFormatTag {
                WAVE_FORMAT_PCM => {
                    if (*afd).dwFormatIndex as usize >= ARRAY_SIZE!(gsm_rates) as usize {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = 1 as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = gsm_rates[(*afd).dwFormatIndex as usize];
                    (*(*afd).pwfx).wBitsPerSample = 16 as WORD;
                    (*(*afd).pwfx).nBlockAlign = 2 as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx)
                        .nSamplesPerSec
                        .wrapping_mul((*(*afd).pwfx).nBlockAlign as DWORD);
                }
                WAVE_FORMAT_GSM610 => {
                    if (*afd).dwFormatIndex as usize >= ARRAY_SIZE!(gsm_rates) as usize {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = 1 as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = gsm_rates[(*afd).dwFormatIndex as usize];
                    (*(*afd).pwfx).wBitsPerSample = 0 as WORD;
                    (*(*afd).pwfx).nBlockAlign = 65 as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx)
                        .nSamplesPerSec
                        .wrapping_mul(65 as DWORD)
                        .wrapping_div(320 as DWORD);
                    (*(*afd).pwfx).cbSize = core::mem::size_of::<WORD>() as WORD;
                    (*((*afd).pwfx as *mut GSM610WAVEFORMAT)).wSamplesPerBlock =
                        320 as WORD;
                }
                _ => {
                    WARN!("Unsupported tag %08x\n", (*afd).dwFormatTag);
                    return MMSYSERR_INVALPARAM as LRESULT;
                }
            }
        }
        _ => {
            WARN!("Unsupported query %08x\n", dwQuery);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    (*afd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD;
    (*afd).szFormat[0 as usize] = 0 as WCHAR;

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn GSM_FormatSuggest(mut adfs: PACMDRVFORMATSUGGEST) -> LRESULT {
    if ((*adfs).cbwfxSrc as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || ((*adfs).cbwfxDst as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || GSM_FormatValidate((*adfs).pwfxSrc as *const WAVEFORMATEX) == 0
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NCHANNELS as DWORD == 0 {
        (*(*adfs).pwfxDst).nChannels = (*(*adfs).pwfxSrc).nChannels;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NSAMPLESPERSEC as DWORD == 0 {
        (*(*adfs).pwfxDst).nSamplesPerSec = (*(*adfs).pwfxSrc).nSamplesPerSec;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WBITSPERSAMPLE as DWORD == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32) {
            (*(*adfs).pwfxDst).wBitsPerSample = 0 as WORD;
        } else {
            (*(*adfs).pwfxDst).wBitsPerSample = 16 as WORD;
        }
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG as DWORD == 0 {
        match ((*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int) as u32 {
            WAVE_FORMAT_PCM => {
                (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_GSM610 as WORD;
            }
            WAVE_FORMAT_GSM610 => {
                (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_PCM as WORD;
            }
            _ => {}
        }
    }
    match ((*(*adfs).pwfxDst).wFormatTag as ::core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            (*(*adfs).pwfxDst).nBlockAlign = 2 as WORD;
            (*(*adfs).pwfxDst).nAvgBytesPerSec =
                (*(*adfs).pwfxDst).nSamplesPerSec.wrapping_mul(2 as DWORD);
        }
        WAVE_FORMAT_GSM610 => {
            if ((*(*adfs).pwfxDst).cbSize as usize) < ::core::mem::size_of::<WORD>() as usize {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            (*(*adfs).pwfxDst).nBlockAlign = 65 as WORD;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul(65 as DWORD)
                .wrapping_div(320 as DWORD);
            (*((*adfs).pwfxDst as *mut GSM610WAVEFORMAT)).wSamplesPerBlock = 320 as WORD;
        }
        _ => return ACMERR_NOTPOSSIBLE as LRESULT,
    }
    if GSM_FormatValidate((*adfs).pwfxDst as *const WAVEFORMATEX) == 0 {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }
    return MMSYSERR_NOERROR as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn GSM_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    match wMsg {
        DRV_LOAD => return 1,
        DRV_FREE => return GSM_drvFree(),
        DRV_OPEN => return 1,
        DRV_CLOSE => return 1,
        DRV_ENABLE => return 1,
        DRV_DISABLE => return 1,
        DRV_QUERYCONFIGURE => return 1,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"GSM 06.10 codec\0".as_ptr() as LPCSTR,
                b"Wine Driver\0".as_ptr() as LPCSTR,
                MB_OK,
            );
            return 1;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,

        // no caching from other ACM drivers is done so far
        ACMDM_DRIVER_NOTIFY => return MMSYSERR_NOERROR as LRESULT,

        ACMDM_DRIVER_DETAILS => {
            return GSM_DriverDetails(dwParam1 as PACMDRIVERDETAILSW);
        }

        ACMDM_FORMATTAG_DETAILS => {
            return GSM_FormatTagDetails(dwParam1 as PACMFORMATTAGDETAILSW, dwParam2 as DWORD);
        }

        ACMDM_FORMAT_DETAILS => {
            return GSM_FormatDetails(dwParam1 as PACMFORMATDETAILSW, dwParam2 as DWORD);
        }

        ACMDM_FORMAT_SUGGEST => {
            return GSM_FormatSuggest(dwParam1 as PACMDRVFORMATSUGGEST);
        }

        ACMDM_STREAM_OPEN => {
            WARN!("libgsm support not compiled in!\n");
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
        ACMDM_STREAM_CLOSE | ACMDM_STREAM_SIZE | ACMDM_STREAM_CONVERT => {
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }

        // this converter is not a hardware driver
        // this converter is not a filter
        // only needed for asynchronous driver... we aren't, so just say it
        ACMDM_HARDWARE_WAVE_CAPS_INPUT
        | ACMDM_HARDWARE_WAVE_CAPS_OUTPUT
        | ACMDM_FILTERTAG_DETAILS
        | ACMDM_FILTER_DETAILS
        | ACMDM_STREAM_RESET => {
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }

        // nothing special to do here... so don't do anything
        ACMDM_STREAM_PREPARE | ACMDM_STREAM_UNPREPARE => {
            return MMSYSERR_NOERROR as LRESULT;
        }

        _ => return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2),
    }
}
