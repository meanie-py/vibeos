// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1DBC1C4C22F4: [u16; 21] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0020, 0x0077, 0x0061, 0x0076, 0x0065, 0x0020,
    0x006F, 0x0075, 0x0074, 0x0020, 0x006D, 0x0061, 0x0070, 0x0070, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_DDA4503155E0: [u16; 20] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0020, 0x0077, 0x0061, 0x0076, 0x0065, 0x0020,
    0x0069, 0x006E, 0x0020, 0x006D, 0x0061, 0x0070, 0x0070, 0x0065, 0x0072, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
// `struct WINE_WAVEMAP` is only ever a pointer in wavemap.c (an opaque forward declaration).
#[repr(C)]
pub struct WINE_WAVEMAP {
    _opaque: [u8; 0],
}
static mut oss: *mut WINE_WAVEMAP = ::core::ptr::null::<WINE_WAVEMAP>() as *mut WINE_WAVEMAP;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WAVEMAPDATA_OUT {
    pub hOuterWave: HWAVEOUT,
    pub hInnerWave: HWAVEOUT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WAVEMAPDATA_IN {
    pub hOuterWave: HWAVEIN,
    pub hInnerWave: HWAVEIN,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union WAVEMAPDATA_U {
    pub out: WAVEMAPDATA_OUT,
    pub in_: WAVEMAPDATA_IN,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagWAVEMAPDATA {
    pub self_: *mut tagWAVEMAPDATA,
    pub u: WAVEMAPDATA_U,
    pub hAcmStream: HACMSTREAM,
    pub dwCallback: DWORD_PTR,
    pub dwClientInstance: DWORD_PTR,
    pub dwFlags: DWORD,
    pub avgSpeedOuter: DWORD,
    pub avgSpeedInner: DWORD,
    pub nSamplesPerSecOuter: DWORD,
    pub nSamplesPerSecInner: DWORD,
}

pub type WAVEMAPDATA = tagWAVEMAPDATA;
pub type PWAVEMAPDATA = *mut tagWAVEMAPDATA;

unsafe extern "C" fn WAVEMAP_IsData(wm: *const WAVEMAPDATA) -> BOOL {
    return ((IsBadReadPtr(
        wm as *const core::ffi::c_void,
        core::mem::size_of::<WAVEMAPDATA>() as UINT_PTR,
    ) == 0)
        && (*wm).self_ == wm as *mut WAVEMAPDATA) as BOOL;
}

unsafe extern "system" fn wodCallback(
    hWave: HWAVEOUT,
    uMsg: UINT,
    dwInstance: DWORD_PTR,
    mut dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) {
    let mut wom: *mut WAVEMAPDATA = dwInstance as *mut WAVEMAPDATA;

    if !(WAVEMAP_IsData(wom) != 0) {
        ERR!("Bad data\n");
        return;
    }

    if uMsg != WOM_OPEN && hWave != (*wom).u.out.hInnerWave {
        ERR!("Shouldn't happen (%p %p)\n", hWave, (*wom).u.out.hInnerWave);
    }

    match uMsg {
        WOM_OPEN | WOM_CLOSE => {
            // dwParam1 & dwParam2 are supposed to be 0, nothing to do
        }
        WOM_DONE => {
            if !(*wom).hAcmStream.is_null() {
                let mut lpWaveHdrDst: LPWAVEHDR = dwParam1 as LPWAVEHDR;
                let mut ash: PACMSTREAMHEADER = (lpWaveHdrDst as LPSTR)
                    .offset(-(core::mem::size_of::<ACMSTREAMHEADER>() as usize as isize))
                    as PACMSTREAMHEADER;
                let mut lpWaveHdrSrc: LPWAVEHDR = (*ash).dwUser as LPWAVEHDR;

                (*lpWaveHdrSrc).dwFlags &= !(WHDR_INQUEUE as DWORD);
                (*lpWaveHdrSrc).dwFlags |= WHDR_DONE as DWORD;
                dwParam1 = lpWaveHdrSrc as DWORD_PTR;
            }
        }
        _ => {
            ERR!("Unknown msg %u\n", uMsg);
        }
    }

    DriverCallback(
        (*wom).dwCallback,
        (HIWORD!((*wom).dwFlags as DWORD_PTR)) as DWORD,
        (*wom).u.out.hOuterWave as HDRVR,
        uMsg,
        (*wom).dwClientInstance,
        dwParam1,
        dwParam2,
    );
}

unsafe extern "C" fn wodOpenHelper(wom: *mut WAVEMAPDATA, idx: UINT, lpDesc: LPWAVEOPENDESC, lpwfx: LPWAVEFORMATEX, dwFlags: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    /* destination is always PCM, so the formulas below apply */
    (*lpwfx).nBlockAlign = (((*lpwfx).nChannels as i32 * (*lpwfx).wBitsPerSample as i32) / 8 as i32) as WORD;
    (*lpwfx).nAvgBytesPerSec = (*lpwfx).nSamplesPerSec.wrapping_mul((*lpwfx).nBlockAlign as DWORD);
    if (dwFlags & WAVE_FORMAT_QUERY as DWORD) != 0 {
        ret = acmStreamOpen(
            core::ptr::null_mut(),
            0 as _,
            (*lpDesc).lpFormat as PWAVEFORMATEX,
            lpwfx as PWAVEFORMATEX,
            core::ptr::null_mut(),
            0 as _,
            0 as _,
            ACM_STREAMOPENF_QUERY as _,
        ) as DWORD;
    } else {
        ret = acmStreamOpen(
            core::ptr::addr_of_mut!((*wom).hAcmStream),
            0 as _,
            (*lpDesc).lpFormat as PWAVEFORMATEX,
            lpwfx as PWAVEFORMATEX,
            core::ptr::null_mut(),
            0 as _,
            0 as _,
            0 as _,
        ) as DWORD;
    }
    if ret == MMSYSERR_NOERROR as DWORD {
        ret = waveOutOpen(
            core::ptr::addr_of_mut!((*wom).u.out.hInnerWave),
            idx,
            lpwfx as LPCWAVEFORMATEX,
            wodCallback as *const () as DWORD_PTR,
            wom as DWORD_PTR,
            (dwFlags & !(CALLBACK_TYPEMASK as DWORD)) | CALLBACK_FUNCTION as DWORD,
        ) as DWORD;
        if ret != MMSYSERR_NOERROR as DWORD && (dwFlags & WAVE_FORMAT_QUERY as DWORD) == 0 {
            acmStreamClose((*wom).hAcmStream, 0 as _);
            (*wom).hAcmStream = 0 as HACMSTREAM;
        }
    }
    return ret;
}

unsafe extern "C" fn wodClose(wom: *mut WAVEMAPDATA) -> DWORD {
    let mut ret: DWORD;

    ret = waveOutClose((*wom).u.out.hInnerWave);
    if ret == MMSYSERR_NOERROR {
        if !(*wom).hAcmStream.is_null() {
            ret = acmStreamClose((*wom).hAcmStream, 0);
        }
        if ret == MMSYSERR_NOERROR {
            HeapFree(GetProcessHeap(), 0, wom as PVOID);
        }
    }
    return ret;
}

unsafe extern "C" fn wodWrite(wom: *mut WAVEMAPDATA, lpWaveHdrSrc: LPWAVEHDR, dwParam2: DWORD) -> DWORD {
    let mut ash: PACMSTREAMHEADER = core::ptr::null_mut();
    let mut lpWaveHdrDst: LPWAVEHDR = core::ptr::null_mut();

    TRACE!("(%p %p %08lx)\n", wom, lpWaveHdrSrc, dwParam2);

    if (*wom).hAcmStream.is_null() {
        return waveOutWrite((*wom).u.out.hInnerWave, lpWaveHdrSrc, dwParam2 as UINT) as DWORD;
    }

    (*lpWaveHdrSrc).dwFlags |= WHDR_INQUEUE;
    ash = (*lpWaveHdrSrc).reserved as PACMSTREAMHEADER;
    /* acmStreamConvert will actually check that the new size is less than initial size */
    (*ash).cbSrcLength = (*lpWaveHdrSrc).dwBufferLength;
    if acmStreamConvert((*wom).hAcmStream, ash, 0) != MMSYSERR_NOERROR {
        WARN!("acmStreamConvert failed\n");
        return MMSYSERR_ERROR;
    }

    lpWaveHdrDst = (ash as LPSTR).add(core::mem::size_of::<ACMSTREAMHEADER>()) as LPWAVEHDR;
    if (*ash).cbSrcLength > (*ash).cbSrcLengthUsed {
        FIXME!("Not all src buffer has been written, expect bogus sound\n");
    } else if (*ash).cbSrcLength < (*ash).cbSrcLengthUsed {
        ERR!("Codec has read more data than it is allowed to\n");
    }

    if (*ash).cbDstLengthUsed == 0 {
        FIXME!("Got 0 length\n");
        /* something went wrong in decoding */
        return MMSYSERR_ERROR;
    }
    (*lpWaveHdrDst).dwBufferLength = (*ash).cbDstLengthUsed;
    return waveOutWrite(
        (*wom).u.out.hInnerWave,
        lpWaveHdrDst,
        core::mem::size_of::<wavehdr_tag>() as UINT,
    ) as DWORD;
}

// Hand-ported from wavemap.c wodPrepare: the C's `goto errCleanUp` is `break 'errCleanUp`, and the
// cleanup (HeapFree of the stream header, return dwRet) runs after the labeled block.
unsafe extern "C" fn wodPrepare(wom: *mut WAVEMAPDATA, lpWaveHdrSrc: LPWAVEHDR, dwParam2: DWORD) -> DWORD {
    TRACE!("(%p %p %08lx)\n", wom, lpWaveHdrSrc, dwParam2);
    if (*wom).hAcmStream.is_null() {
        return waveOutPrepareHeader((*wom).u.out.hInnerWave, lpWaveHdrSrc, dwParam2 as UINT) as DWORD;
    }
    let mut size: DWORD = 0;
    if acmStreamSize((*wom).hAcmStream, (*lpWaveHdrSrc).dwBufferLength, &mut size, ACM_STREAMSIZEF_SOURCE) != MMSYSERR_NOERROR {
        WARN!("acmStreamSize failed\n");
        return MMSYSERR_ERROR;
    }
    let ash = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<ACMSTREAMHEADER>() + core::mem::size_of::<WAVEHDR>()) as SIZE_T + size as SIZE_T,
    ) as PACMSTREAMHEADER;
    if ash.is_null() {
        WARN!("no memory\n");
        return MMSYSERR_NOMEM;
    }
    (*ash).cbStruct = core::mem::size_of::<ACMSTREAMHEADER>() as DWORD;
    (*ash).fdwStatus = 0;
    (*ash).dwUser = lpWaveHdrSrc as DWORD_PTR;
    (*ash).pbSrc = (*lpWaveHdrSrc).lpData as LPBYTE;
    (*ash).cbSrcLength = (*lpWaveHdrSrc).dwBufferLength;
    (*ash).dwSrcUser = (*lpWaveHdrSrc).dwUser;
    (*ash).pbDst = (ash as LPBYTE).add(core::mem::size_of::<ACMSTREAMHEADER>() + core::mem::size_of::<WAVEHDR>());
    (*ash).cbDstLength = size;
    (*ash).dwDstUser = 0;
    let mut dwRet: DWORD = acmStreamPrepareHeader((*wom).hAcmStream, ash, 0) as DWORD;

    'errCleanUp: {
        if dwRet != MMSYSERR_NOERROR as DWORD {
            WARN!("acmStreamPrepareHeader failed\n");
            break 'errCleanUp;
        }
        let lpWaveHdrDst = (ash as LPBYTE).add(core::mem::size_of::<ACMSTREAMHEADER>()) as LPWAVEHDR;
        (*lpWaveHdrDst).lpData = (*ash).pbDst as LPSTR;
        (*lpWaveHdrDst).dwBufferLength = size;
        (*lpWaveHdrDst).dwFlags = 0;
        (*lpWaveHdrDst).dwLoops = 0;
        dwRet = waveOutPrepareHeader((*wom).u.out.hInnerWave, lpWaveHdrDst, core::mem::size_of::<WAVEHDR>() as UINT) as DWORD;
        if dwRet != MMSYSERR_NOERROR as DWORD {
            WARN!("waveOutPrepareHeader failed\n");
            break 'errCleanUp;
        }
        (*lpWaveHdrSrc).reserved = ash as DWORD_PTR;
        (*lpWaveHdrSrc).dwFlags = WHDR_PREPARED as DWORD;
        TRACE!("=> (0)\n");
        return MMSYSERR_NOERROR as DWORD;
    }
    TRACE!("=> (%ld)\n", dwRet);
    HeapFree(GetProcessHeap(), 0, ash as PVOID);
    dwRet
}

unsafe extern "C" fn wodUnprepare(
    mut wom: *mut WAVEMAPDATA,
    mut lpWaveHdrSrc: LPWAVEHDR,
    mut dwParam2: DWORD,
) -> DWORD {
    let mut ash: PACMSTREAMHEADER = core::ptr::null_mut();
    let mut lpWaveHdrDst: LPWAVEHDR = core::ptr::null_mut();
    let mut dwRet1: DWORD = 0;
    let mut dwRet2: DWORD = 0;
    if (*wom).hAcmStream.is_null() {
        return waveOutUnprepareHeader((*wom).u.out.hInnerWave, lpWaveHdrSrc, dwParam2 as UINT) as DWORD;
    }
    ash = (*lpWaveHdrSrc).reserved as PACMSTREAMHEADER;
    dwRet1 = acmStreamUnprepareHeader((*wom).hAcmStream, ash, 0 as DWORD) as DWORD;

    lpWaveHdrDst = (ash as LPSTR)
        .offset(core::mem::size_of::<ACMSTREAMHEADER>() as usize as isize) as LPWAVEHDR;
    dwRet2 = waveOutUnprepareHeader(
        (*wom).u.out.hInnerWave,
        lpWaveHdrDst,
        core::mem::size_of::<WAVEHDR>() as UINT,
    ) as DWORD;

    HeapFree(GetProcessHeap(), 0 as DWORD, ash as PVOID);

    (*lpWaveHdrSrc).dwFlags &= !(WHDR_PREPARED as DWORD);
    return if dwRet1 == MMSYSERR_NOERROR as DWORD {
        dwRet2
    } else {
        dwRet1
    };
}

unsafe extern "C" fn wodGetPosition(wom: *mut WAVEMAPDATA, lpTime: LPMMTIME, dwParam2: DWORD) -> DWORD {
    let mut val: DWORD = 0;
    let mut timepos: MMTIME = *lpTime;

    if (*lpTime).wType == TIME_MS as UINT {
        timepos.wType = TIME_BYTES as UINT;
    }

    val = waveOutGetPosition((*wom).u.out.hInnerWave, core::ptr::addr_of_mut!(timepos), dwParam2 as UINT) as DWORD;

    if timepos.wType == TIME_BYTES as UINT {
        let mut dwInnerSamplesPerOuter: DWORD = (*wom).nSamplesPerSecInner.wrapping_div((*wom).nSamplesPerSecOuter);
        if dwInnerSamplesPerOuter > 0 as DWORD {
            let mut dwInnerBytesPerSample: DWORD = (*wom).avgSpeedInner.wrapping_div((*wom).nSamplesPerSecInner);
            let mut dwInnerBytesPerOuterSample: DWORD = dwInnerBytesPerSample.wrapping_mul(dwInnerSamplesPerOuter);
            let mut remainder: DWORD = 0 as DWORD;

            remainder = timepos.u.cb.wrapping_rem(dwInnerBytesPerOuterSample);
            if remainder > 0 as DWORD {
                timepos.u.cb = timepos.u.cb.wrapping_sub(remainder);
                timepos.u.cb = timepos.u.cb.wrapping_add(dwInnerBytesPerOuterSample);
            }
        }

        (*lpTime).u.cb = MulDiv(
            timepos.u.cb as ::core::ffi::c_int,
            (*wom).avgSpeedOuter as ::core::ffi::c_int,
            (*wom).avgSpeedInner as ::core::ffi::c_int,
        ) as DWORD;

        if (*lpTime).wType == TIME_MS as UINT {
            (*lpTime).u.ms = MulDiv(
                (*lpTime).u.cb as ::core::ffi::c_int,
                1000 as ::core::ffi::c_int,
                (*wom).avgSpeedOuter as ::core::ffi::c_int,
            ) as DWORD;
        } else {
            (*lpTime).wType = TIME_BYTES as UINT;
        }
    } else if (*lpTime).wType == TIME_SAMPLES as UINT && timepos.wType == TIME_SAMPLES as UINT {
        (*lpTime).u.sample = MulDiv(
            timepos.u.sample as ::core::ffi::c_int,
            (*wom).nSamplesPerSecOuter as ::core::ffi::c_int,
            (*wom).nSamplesPerSecInner as ::core::ffi::c_int,
        ) as DWORD;
    } else {
        /* other time types don't require conversion */
        (*lpTime).u = timepos.u;
    }

    return val;
}
unsafe extern "C" fn wodGetDevCaps(wDevID: UINT, wom: *mut WAVEMAPDATA, lpWaveCaps: LPWAVEOUTCAPSW, dwParam2: DWORD) -> DWORD {
    /* if opened low driver, forward message */
    if WAVEMAP_IsData(wom) != 0 {
        return waveOutGetDevCapsW((*wom).u.out.hInnerWave as UINT_PTR, lpWaveCaps, dwParam2 as UINT) as DWORD;
    }
    /* else if no drivers, nothing to map so return bad device */
    if waveOutGetNumDevs() == 0 {
        WARN!("bad device id\n");
        return MMSYSERR_BADDEVICEID;
    }
    /* otherwise, return caps of mapper itself */
    if wDevID == (1 as u32).wrapping_neg() as UINT || wDevID == ((1 as u16).wrapping_neg() as UINT16) as _ {
        let mut woc: WAVEOUTCAPSW = core::mem::zeroed();
        woc.wMid = 0x00FF;
        woc.wPid = 0x0001;
        woc.vDriverVersion = 0x0332;
        lstrcpyW(core::ptr::addr_of_mut!(woc.szPname).cast(), RUSTCONV_WSTR_1DBC1C4C22F4.as_ptr());
        woc.dwFormats =
            WAVE_FORMAT_96M08 | WAVE_FORMAT_96S08 | WAVE_FORMAT_96M16 | WAVE_FORMAT_96S16 |
            WAVE_FORMAT_48M08 | WAVE_FORMAT_48S08 | WAVE_FORMAT_48M16 | WAVE_FORMAT_48S16 |
            WAVE_FORMAT_4M08 | WAVE_FORMAT_4S08 | WAVE_FORMAT_4M16 | WAVE_FORMAT_4S16 |
            WAVE_FORMAT_2M08 | WAVE_FORMAT_2S08 | WAVE_FORMAT_2M16 | WAVE_FORMAT_2S16 |
            WAVE_FORMAT_1M08 | WAVE_FORMAT_1S08 | WAVE_FORMAT_1M16 | WAVE_FORMAT_1S16;
        woc.wChannels = 2;
        woc.wReserved1 = 0;
        woc.dwSupport = WAVECAPS_VOLUME | WAVECAPS_LRVOLUME;
        memcpy(lpWaveCaps as *mut core::ffi::c_void, &mut woc as *mut WAVEOUTCAPSW as *const core::ffi::c_void, min!(dwParam2 as usize, core::mem::size_of::<WAVEOUTCAPSW>()));

        return MMSYSERR_NOERROR;
    }
    ERR!("This shouldn't happen\n");
    return MMSYSERR_ERROR;
}

unsafe extern "C" fn wodGetVolume(wDevID: UINT, wom: *mut WAVEMAPDATA, lpVol: LPDWORD) -> DWORD {
    if WAVEMAP_IsData(wom) != 0 {
        return waveOutGetVolume((*wom).u.out.hInnerWave, lpVol);
    }
    return MMSYSERR_NOERROR;
}

unsafe extern "C" fn wodSetVolume(wDevID: UINT, wom: *mut WAVEMAPDATA, vol: DWORD) -> DWORD {
    if WAVEMAP_IsData(wom) != 0 {
        return waveOutSetVolume((*wom).u.out.hInnerWave, vol);
    }
    return MMSYSERR_NOERROR;
}

unsafe extern "C" fn wodPause(wom: *mut WAVEMAPDATA) -> DWORD {
    TRACE!("(%p)\n", wom);
    return waveOutPause((*wom).u.out.hInnerWave) as DWORD;
}

unsafe extern "C" fn wodRestart(wom: *mut WAVEMAPDATA) -> DWORD {
    WINE_TRACE!("(%p)\n", wom);
    return waveOutRestart((*wom).u.out.hInnerWave) as DWORD;
}

unsafe extern "C" fn wodReset(wom: *mut WAVEMAPDATA) -> DWORD {
    TRACE!("(%p)\n", wom);
    return waveOutReset((*wom).u.out.hInnerWave) as DWORD;
}

unsafe extern "C" fn wodBreakLoop(wom: *mut WAVEMAPDATA) -> DWORD {
    return waveOutBreakLoop((*wom).u.out.hInnerWave) as DWORD;
}

unsafe extern "C" fn wodMapperStatus(wom: *mut WAVEMAPDATA, flags: DWORD, ptr: LPVOID) -> DWORD {
    let mut id: UINT = 0;
    let mut ret: DWORD = MMSYSERR_NOTSUPPORTED;

    match flags {
        WAVEOUT_MAPPER_STATUS_DEVICE => {
            ret = waveOutGetID((*wom).u.out.hInnerWave, core::ptr::addr_of_mut!(id)) as DWORD;
            *(ptr as LPDWORD) = id as DWORD;
        }
        WAVEOUT_MAPPER_STATUS_MAPPED => {
            FIXME!("Unsupported flag=%ld\n", flags);
            *(ptr as LPDWORD) = 0 as DWORD; /* FIXME ?? */
        }
        WAVEOUT_MAPPER_STATUS_FORMAT => {
            FIXME!("Unsupported flag=%ld\n", flags);
            /* ptr points to a WAVEFORMATEX struct - before or after streaming ? */
            *(ptr as LPDWORD) = 0 as DWORD;
        }
        _ => {
            FIXME!("Unsupported flag=%ld\n", flags);
            *(ptr as LPDWORD) = 0 as DWORD;
        }
    }
    return ret;
}

unsafe extern "C" fn wodMapperReconfigure(
    wom: *mut WAVEMAPDATA,
    dwParam1: DWORD,
    dwParam2: DWORD,
) -> DWORD {
    FIXME!("(%p %08lx %08lx) stub!\n", wom, dwParam1, dwParam2);
    MMSYSERR_NOERROR
}

#[no_mangle]
pub unsafe extern "system" fn WAVEMAP_wodMessage(
    wDevID: UINT,
    wMsg: UINT,
    dwUser: DWORD_PTR,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> DWORD {
    TRACE!("(%u, %04X, %08IX, %08IX, %08IX);\n", wDevID, wMsg, dwUser, dwParam1, dwParam2);

    match wMsg {
        DRVM_INIT | DRVM_EXIT | DRVM_ENABLE | DRVM_DISABLE => {
            /* FIXME: Pretend this is supported */
            return 0;
        }
        WODM_OPEN => {
            return wodOpen(dwUser as *mut DWORD_PTR, dwParam1 as LPWAVEOPENDESC, dwParam2 as DWORD);
        }
        WODM_CLOSE => {
            return wodClose(dwUser as *mut WAVEMAPDATA);
        }
        WODM_WRITE => {
            return wodWrite(dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEHDR, dwParam2 as DWORD);
        }
        WODM_PAUSE => {
            return wodPause(dwUser as *mut WAVEMAPDATA);
        }
        WODM_GETPOS => {
            return wodGetPosition(dwUser as *mut WAVEMAPDATA, dwParam1 as LPMMTIME, dwParam2 as DWORD);
        }
        WODM_BREAKLOOP => {
            return wodBreakLoop(dwUser as *mut WAVEMAPDATA);
        }
        WODM_PREPARE => {
            return wodPrepare(dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEHDR, dwParam2 as DWORD);
        }
        WODM_UNPREPARE => {
            return wodUnprepare(dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEHDR, dwParam2 as DWORD);
        }
        WODM_GETDEVCAPS => {
            return wodGetDevCaps(wDevID, dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEOUTCAPSW, dwParam2 as DWORD);
        }
        WODM_GETNUMDEVS => {
            return 1;
        }
        WODM_GETPITCH => {
            return MMSYSERR_NOTSUPPORTED;
        }
        WODM_SETPITCH => {
            return MMSYSERR_NOTSUPPORTED;
        }
        WODM_GETPLAYBACKRATE => {
            return MMSYSERR_NOTSUPPORTED;
        }
        WODM_SETPLAYBACKRATE => {
            return MMSYSERR_NOTSUPPORTED;
        }
        WODM_GETVOLUME => {
            return wodGetVolume(wDevID, dwUser as *mut WAVEMAPDATA, dwParam1 as LPDWORD);
        }
        WODM_SETVOLUME => {
            return wodSetVolume(wDevID, dwUser as *mut WAVEMAPDATA, dwParam1 as DWORD);
        }
        WODM_RESTART => {
            return wodRestart(dwUser as *mut WAVEMAPDATA);
        }
        WODM_RESET => {
            return wodReset(dwUser as *mut WAVEMAPDATA);
        }
        WODM_MAPPER_STATUS => {
            return wodMapperStatus(dwUser as *mut WAVEMAPDATA, dwParam1 as DWORD, dwParam2 as LPVOID);
        }
        DRVM_MAPPER_RECONFIGURE => {
            return wodMapperReconfigure(dwUser as *mut WAVEMAPDATA, dwParam1 as DWORD, dwParam2 as DWORD);
        }
        /* known but not supported */
        DRV_QUERYDEVICEINTERFACESIZE | DRV_QUERYDEVICEINTERFACE => {
            return MMSYSERR_NOTSUPPORTED;
        }
        _ => {
            FIXME!("unknown message %d!\n", wMsg);
        }
    }
    return MMSYSERR_NOTSUPPORTED;
}

unsafe extern "system" fn widCallback(
    hWave: HWAVEIN,
    uMsg: UINT,
    dwInstance: DWORD_PTR,
    mut dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) {
    let wim: *mut WAVEMAPDATA = dwInstance as *mut WAVEMAPDATA;

    if WAVEMAP_IsData(wim) == 0 {
        ERR!("Bad data\n");
        return;
    }

    if uMsg != WIM_OPEN && hWave != (*wim).u.in_.hInnerWave {
        ERR!("Shouldn't happen (%p %p)\n", hWave, (*wim).u.in_.hInnerWave);
    }

    match uMsg {
        WIM_OPEN | WIM_CLOSE => {
            /* dwParam1 & dwParam2 are supposed to be 0, nothing to do */
        }
        WIM_DATA => {
            if !(*wim).hAcmStream.is_null() {
                let lpWaveHdrSrc: LPWAVEHDR = dwParam1 as LPWAVEHDR;
                let ash: PACMSTREAMHEADER = (lpWaveHdrSrc as LPSTR)
                    .offset(-(core::mem::size_of::<ACMSTREAMHEADER>() as usize as isize))
                    as PACMSTREAMHEADER;
                let lpWaveHdrDst: LPWAVEHDR = (*ash).dwUser as LPWAVEHDR;

                /* convert data just gotten from waveIn into requested format */
                if acmStreamConvert(
                    (*wim).hAcmStream,
                    ash,
                    0 as DWORD,
                ) != MMSYSERR_NOERROR as MMRESULT
                {
                    ERR!("ACM conversion failed\n");
                    return;
                }

                /* and setup the wavehdr to return accordingly */
                (*lpWaveHdrDst).dwFlags &= !(WHDR_INQUEUE as DWORD);
                (*lpWaveHdrDst).dwFlags |= WHDR_DONE as DWORD;
                (*lpWaveHdrDst).dwBytesRecorded = (*ash).cbDstLengthUsed;
                dwParam1 = lpWaveHdrDst as DWORD_PTR;
            }
        }
        _ => {
            ERR!("Unknown msg %u\n", uMsg);
        }
    }

    DriverCallback(
        (*wim).dwCallback,
        (HIWORD!((*wim).dwFlags)) as DWORD,
        (*wim).u.in_.hOuterWave as HDRVR,
        uMsg as DWORD,
        (*wim).dwClientInstance,
        dwParam1,
        dwParam2,
    );
}
unsafe extern "C" fn widOpenHelper(wim: *mut WAVEMAPDATA, idx: UINT, lpDesc: LPWAVEOPENDESC, lpwfx: LPWAVEFORMATEX, dwFlags: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    TRACE!("(%p %04x %p %p %08lx)\n", wim, idx, lpDesc, lpwfx, dwFlags);

    /* source is always PCM, so the formulas below apply */
    (*lpwfx).nBlockAlign = (((*lpwfx).nChannels as i32 * (*lpwfx).wBitsPerSample as i32) / 8) as WORD;
    (*lpwfx).nAvgBytesPerSec = (*lpwfx).nSamplesPerSec.wrapping_mul((*lpwfx).nBlockAlign as DWORD);
    if (dwFlags & WAVE_FORMAT_QUERY) != 0 {
        ret = acmStreamOpen(
            core::ptr::null_mut::<HACMSTREAM>(),
            core::ptr::null_mut(),
            lpwfx as PWAVEFORMATEX,
            (*lpDesc).lpFormat as PWAVEFORMATEX,
            core::ptr::null_mut::<_WAVEFILTER>(),
            0,
            0,
            ACM_STREAMOPENF_QUERY,
        ) as DWORD;
    } else {
        ret = acmStreamOpen(
            core::ptr::addr_of_mut!((*wim).hAcmStream),
            core::ptr::null_mut(),
            lpwfx as PWAVEFORMATEX,
            (*lpDesc).lpFormat as PWAVEFORMATEX,
            core::ptr::null_mut::<_WAVEFILTER>(),
            0,
            0,
            0,
        ) as DWORD;
    }
    if ret == MMSYSERR_NOERROR {
        ret = waveInOpen(
            core::ptr::addr_of_mut!((*wim).u.in_.hInnerWave),
            idx,
            lpwfx as LPCWAVEFORMATEX,
            widCallback as *const () as DWORD_PTR,
            wim as DWORD_PTR,
            (dwFlags & !CALLBACK_TYPEMASK) | CALLBACK_FUNCTION,
        ) as DWORD;
        if ret != MMSYSERR_NOERROR && (dwFlags & WAVE_FORMAT_QUERY) == 0 {
            acmStreamClose((*wim).hAcmStream, 0);
            (*wim).hAcmStream = core::ptr::null_mut();
        }
    }

    TRACE!("ret = %08lx\n", ret);

    return ret;
}

unsafe extern "C" fn widClose(wim: *mut WAVEMAPDATA) -> DWORD {
    let mut ret: DWORD;

    ret = waveInClose((*wim).u.in_.hInnerWave);
    if ret == MMSYSERR_NOERROR {
        if !(*wim).hAcmStream.is_null() {
            ret = acmStreamClose((*wim).hAcmStream, 0);
        }
        if ret == MMSYSERR_NOERROR {
            HeapFree(GetProcessHeap(), 0, wim as LPVOID);
        }
    }
    return ret;
}

unsafe extern "C" fn widAddBuffer(wim: *mut WAVEMAPDATA, lpWaveHdrDst: LPWAVEHDR, dwParam2: DWORD) -> DWORD {
    let mut ash: PACMSTREAMHEADER = core::ptr::null_mut();
    let mut lpWaveHdrSrc: LPWAVEHDR = core::ptr::null_mut();

    if (*wim).hAcmStream.is_null() {
        return waveInAddBuffer((*wim).u.in_.hInnerWave, lpWaveHdrDst, dwParam2 as UINT) as DWORD;
    }

    (*lpWaveHdrDst).dwFlags |= WHDR_INQUEUE as DWORD;
    ash = (*lpWaveHdrDst).reserved as PACMSTREAMHEADER;

    lpWaveHdrSrc = (ash as LPSTR).add(core::mem::size_of::<ACMSTREAMHEADER>()) as LPWAVEHDR;
    return waveInAddBuffer(
        (*wim).u.in_.hInnerWave,
        lpWaveHdrSrc,
        core::mem::size_of::<wavehdr_tag>() as UINT,
    ) as DWORD;
}

// Hand-ported from wavemap.c widPrepare (same goto -> labeled-block mapping as wodPrepare).
unsafe extern "C" fn widPrepare(wim: *mut WAVEMAPDATA, lpWaveHdrDst: LPWAVEHDR, dwParam2: DWORD) -> DWORD {
    TRACE!("(%p %p %08lx)\n", wim, lpWaveHdrDst, dwParam2);
    if (*wim).hAcmStream.is_null() {
        return waveInPrepareHeader((*wim).u.in_.hInnerWave, lpWaveHdrDst, dwParam2 as UINT) as DWORD;
    }
    let mut size: DWORD = 0;
    if acmStreamSize((*wim).hAcmStream, (*lpWaveHdrDst).dwBufferLength, &mut size, ACM_STREAMSIZEF_DESTINATION) != MMSYSERR_NOERROR {
        WARN!("acmStreamSize failed\n");
        return MMSYSERR_ERROR;
    }
    let ash = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<ACMSTREAMHEADER>() + core::mem::size_of::<WAVEHDR>()) as SIZE_T + size as SIZE_T,
    ) as PACMSTREAMHEADER;
    if ash.is_null() {
        WARN!("no memory\n");
        return MMSYSERR_NOMEM;
    }
    (*ash).cbStruct = core::mem::size_of::<ACMSTREAMHEADER>() as DWORD;
    (*ash).fdwStatus = 0;
    (*ash).dwUser = lpWaveHdrDst as DWORD_PTR;
    (*ash).pbSrc = (ash as LPBYTE).add(core::mem::size_of::<ACMSTREAMHEADER>() + core::mem::size_of::<WAVEHDR>());
    (*ash).cbSrcLength = size;
    (*ash).dwSrcUser = 0;
    (*ash).pbDst = (*lpWaveHdrDst).lpData as LPBYTE;
    (*ash).cbDstLength = (*lpWaveHdrDst).dwBufferLength;
    (*ash).dwDstUser = (*lpWaveHdrDst).dwUser;
    let mut dwRet: DWORD = acmStreamPrepareHeader((*wim).hAcmStream, ash, 0) as DWORD;

    'errCleanUp: {
        if dwRet != MMSYSERR_NOERROR as DWORD {
            WARN!("acmStreamPrepareHeader failed\n");
            break 'errCleanUp;
        }
        let lpWaveHdrSrc = (ash as LPBYTE).add(core::mem::size_of::<ACMSTREAMHEADER>()) as LPWAVEHDR;
        (*lpWaveHdrSrc).lpData = (*ash).pbSrc as LPSTR;
        (*lpWaveHdrSrc).dwBufferLength = size;
        (*lpWaveHdrSrc).dwFlags = 0;
        (*lpWaveHdrSrc).dwLoops = 0;
        dwRet = waveInPrepareHeader((*wim).u.in_.hInnerWave, lpWaveHdrSrc, core::mem::size_of::<WAVEHDR>() as UINT) as DWORD;
        if dwRet != MMSYSERR_NOERROR as DWORD {
            WARN!("waveInPrepareHeader failed\n");
            break 'errCleanUp;
        }
        (*lpWaveHdrDst).reserved = ash as DWORD_PTR;
        (*lpWaveHdrDst).dwFlags = WHDR_PREPARED as DWORD;
        TRACE!("=> (0)\n");
        return MMSYSERR_NOERROR as DWORD;
    }
    TRACE!("=> (%ld)\n", dwRet);
    HeapFree(GetProcessHeap(), 0, ash as PVOID);
    dwRet
}

unsafe extern "C" fn widUnprepare(mut wim: *mut WAVEMAPDATA, mut lpWaveHdrDst: LPWAVEHDR, mut dwParam2: DWORD) -> DWORD {
    let mut ash: PACMSTREAMHEADER = core::ptr::null_mut();
    let mut lpWaveHdrSrc: LPWAVEHDR = core::ptr::null_mut();
    let mut dwRet1: DWORD = 0;
    let mut dwRet2: DWORD = 0;

    TRACE!("(%p %p %08lx)\n", wim, lpWaveHdrDst, dwParam2);

    if (*wim).hAcmStream.is_null() {
        return waveInUnprepareHeader((*wim).u.in_.hInnerWave, lpWaveHdrDst, dwParam2 as UINT) as DWORD;
    }
    ash = (*lpWaveHdrDst).reserved as PACMSTREAMHEADER;
    dwRet1 = acmStreamUnprepareHeader((*wim).hAcmStream, ash, 0 as DWORD) as DWORD;

    lpWaveHdrSrc = (ash as LPSTR)
        .offset(core::mem::size_of::<ACMSTREAMHEADER>() as usize as isize) as LPWAVEHDR;
    dwRet2 = waveInUnprepareHeader(
        (*wim).u.in_.hInnerWave,
        lpWaveHdrSrc,
        core::mem::size_of::<wavehdr_tag>() as UINT,
    ) as DWORD;

    HeapFree(GetProcessHeap(), 0 as DWORD, ash as PVOID);

    (*lpWaveHdrDst).dwFlags &= !WHDR_PREPARED as DWORD;
    return if dwRet1 == MMSYSERR_NOERROR as DWORD {
        dwRet2
    } else {
        dwRet1
    };
}

unsafe extern "C" fn widGetPosition(
    wim: *mut WAVEMAPDATA,
    lpTime: LPMMTIME,
    dwParam2: DWORD,
) -> DWORD {
    let mut val: DWORD = 0;
    let mut timepos: MMTIME = *lpTime;
    TRACE!("(%p %p %08lx)\n", wim, lpTime, dwParam2);

    if (*lpTime).wType == TIME_MS {
        timepos.wType = TIME_BYTES;
    }

    val = waveInGetPosition(
        (*wim).u.in_.hInnerWave,
        core::ptr::addr_of_mut!(timepos),
        dwParam2 as UINT,
    ) as DWORD;

    if timepos.wType == TIME_BYTES {
        let mut dwInnerSamplesPerOuter: DWORD = (*wim)
            .nSamplesPerSecInner
            .wrapping_div((*wim).nSamplesPerSecOuter);
        if dwInnerSamplesPerOuter > 0 {
            let mut dwInnerBytesPerSample: DWORD = (*wim)
                .avgSpeedInner
                .wrapping_div((*wim).nSamplesPerSecInner);
            let mut dwInnerBytesPerOuterSample: DWORD =
                dwInnerBytesPerSample.wrapping_mul(dwInnerSamplesPerOuter);
            let mut remainder: DWORD = 0;

            remainder = timepos.u.cb.wrapping_rem(dwInnerBytesPerOuterSample);
            if remainder > 0 {
                timepos.u.cb = timepos.u.cb.wrapping_sub(remainder);
                timepos.u.cb = timepos.u.cb.wrapping_add(dwInnerBytesPerOuterSample);
            }
        }

        (*lpTime).u.cb = MulDiv(
            timepos.u.cb as ::core::ffi::c_int,
            (*wim).avgSpeedOuter as ::core::ffi::c_int,
            (*wim).avgSpeedInner as ::core::ffi::c_int,
        ) as DWORD;

        if (*lpTime).wType == TIME_MS {
            (*lpTime).u.ms = MulDiv(
                (*lpTime).u.cb as ::core::ffi::c_int,
                1000 as ::core::ffi::c_int,
                (*wim).avgSpeedOuter as ::core::ffi::c_int,
            ) as DWORD;
        } else {
            (*lpTime).wType = TIME_BYTES;
        }
    } else if (*lpTime).wType == TIME_SAMPLES && timepos.wType == TIME_SAMPLES {
        (*lpTime).u.sample = MulDiv(
            timepos.u.sample as ::core::ffi::c_int,
            (*wim).nSamplesPerSecOuter as ::core::ffi::c_int,
            (*wim).nSamplesPerSecInner as ::core::ffi::c_int,
        ) as DWORD;
    } else {
        (*lpTime).u = timepos.u;
    }

    return val;
}

unsafe extern "C" fn widGetDevCaps(wDevID: UINT, wim: *mut WAVEMAPDATA, lpWaveCaps: LPWAVEINCAPSW, dwParam2: DWORD) -> DWORD {
    /* if opened low driver, forward message */
    if WAVEMAP_IsData(wim) != 0 {
        return waveInGetDevCapsW((*wim).u.in_.hInnerWave as UINT_PTR, lpWaveCaps, dwParam2 as UINT) as DWORD;
    }
    /* else if no drivers, nothing to map so return bad device */
    if waveInGetNumDevs() == 0 {
        WARN!("bad device id\n");
        return MMSYSERR_BADDEVICEID;
    }
    /* otherwise, return caps of mapper itself */
    if wDevID == (-(1 as i32)) as UINT || wDevID == ((-(1 as i32)) as UINT16) as UINT {
        let mut wic: WAVEINCAPSW = core::mem::zeroed();
        wic.wMid = 0x00FF;
        wic.wPid = 0x0001;
        wic.vDriverVersion = 0x0001;
        lstrcpyW(&raw mut wic.szPname as LPWSTR, RUSTCONV_WSTR_DDA4503155E0.as_ptr());
        wic.dwFormats = (
            WAVE_FORMAT_96M08 | WAVE_FORMAT_96S08 | WAVE_FORMAT_96M16 | WAVE_FORMAT_96S16 |
            WAVE_FORMAT_48M08 | WAVE_FORMAT_48S08 | WAVE_FORMAT_48M16 | WAVE_FORMAT_48S16 |
            WAVE_FORMAT_4M08 | WAVE_FORMAT_4S08 | WAVE_FORMAT_4M16 | WAVE_FORMAT_4S16 |
            WAVE_FORMAT_2M08 | WAVE_FORMAT_2S08 | WAVE_FORMAT_2M16 | WAVE_FORMAT_2S16 |
            WAVE_FORMAT_1M08 | WAVE_FORMAT_1S08 | WAVE_FORMAT_1M16 | WAVE_FORMAT_1S16
        ) as DWORD;
        wic.wChannels = 2;
        wic.wReserved1 = 0;
        memcpy(
            lpWaveCaps as *mut core::ffi::c_void,
            &raw mut wic as *const core::ffi::c_void,
            min!(dwParam2 as usize, core::mem::size_of::<WAVEINCAPSW>()),
        );

        return MMSYSERR_NOERROR;
    }
    ERR!("This shouldn't happen\n");
    return MMSYSERR_ERROR;
}

unsafe extern "C" fn widStop(mut wim: *mut WAVEMAPDATA) -> DWORD {
    return waveInStop((*wim).u.in_.hInnerWave) as DWORD;
}

unsafe extern "C" fn widStart(wim: *mut WAVEMAPDATA) -> DWORD {
    TRACE!("(%p)\n", wim);
    return waveInStart((*wim).u.in_.hInnerWave) as DWORD;
}

unsafe extern "C" fn widReset(mut wim: *mut WAVEMAPDATA) -> DWORD {
    return waveInReset((*wim).u.in_.hInnerWave) as DWORD;
}

unsafe extern "C" fn widMapperStatus(wim: *mut WAVEMAPDATA, flags: DWORD, ptr: LPVOID) -> DWORD {
    let mut id: UINT = 0;
    let mut ret: DWORD = MMSYSERR_NOTSUPPORTED;

    match flags {
        WAVEIN_MAPPER_STATUS_DEVICE => {
            ret = waveInGetID((*wim).u.in_.hInnerWave, core::ptr::addr_of_mut!(id)) as DWORD;
            *(ptr as LPDWORD) = id as DWORD;
        }
        WAVEIN_MAPPER_STATUS_MAPPED => {
            FIXME!("Unsupported yet flag=%ld\n", flags);
            *(ptr as LPDWORD) = 0; /* FIXME ?? */
        }
        WAVEIN_MAPPER_STATUS_FORMAT => {
            FIXME!("Unsupported flag=%ld\n", flags);
            /* ptr points to a WAVEFORMATEX struct  - before or after streaming ? */
            *(ptr as LPDWORD) = 0; /* FIXME ?? */
        }
        _ => {
            FIXME!("Unsupported flag=%ld\n", flags);
            *(ptr as LPDWORD) = 0;
        }
    }
    return ret;
}

unsafe extern "C" fn widMapperReconfigure(
    wim: *mut WAVEMAPDATA,
    dwParam1: DWORD,
    dwParam2: DWORD,
) -> DWORD {
    FIXME!("(%p %08lx %08lx) stub!\n", wim, dwParam1, dwParam2);
    MMSYSERR_NOERROR
}
#[no_mangle]
pub unsafe extern "system" fn WAVEMAP_widMessage(
    wDevID: WORD,
    wMsg: WORD,
    dwUser: DWORD_PTR,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> DWORD {
    TRACE!("(%u, %04X, %08IX, %08IX, %08IX);\n", wDevID, wMsg, dwUser, dwParam1, dwParam2);
    match (wMsg as i32) as u32 {
        DRVM_INIT | DRVM_EXIT | DRVM_ENABLE | DRVM_DISABLE => {
            /* FIXME: Pretend this is supported */
            return 0 as DWORD;
        }
        WIDM_OPEN => return widOpen(dwUser as *mut DWORD_PTR, dwParam1 as LPWAVEOPENDESC, dwParam2 as DWORD),
        WIDM_CLOSE => return widClose(dwUser as *mut WAVEMAPDATA),
        WIDM_ADDBUFFER => return widAddBuffer(dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEHDR, dwParam2 as DWORD),
        WIDM_PREPARE => return widPrepare(dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEHDR, dwParam2 as DWORD),
        WIDM_UNPREPARE => return widUnprepare(dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEHDR, dwParam2 as DWORD),
        WIDM_GETDEVCAPS => return widGetDevCaps(wDevID as UINT, dwUser as *mut WAVEMAPDATA, dwParam1 as LPWAVEINCAPSW, dwParam2 as DWORD),
        WIDM_GETNUMDEVS => return 1 as DWORD,
        WIDM_GETPOS => return widGetPosition(dwUser as *mut WAVEMAPDATA, dwParam1 as LPMMTIME, dwParam2 as DWORD),
        WIDM_RESET => return widReset(dwUser as *mut WAVEMAPDATA),
        WIDM_START => return widStart(dwUser as *mut WAVEMAPDATA),
        WIDM_STOP => return widStop(dwUser as *mut WAVEMAPDATA),
        WIDM_MAPPER_STATUS => return widMapperStatus(dwUser as *mut WAVEMAPDATA, dwParam1 as DWORD, dwParam2 as LPVOID),
        DRVM_MAPPER_RECONFIGURE => return widMapperReconfigure(dwUser as *mut WAVEMAPDATA, dwParam1 as DWORD, dwParam2 as DWORD),
        /* known but not supported */
        DRV_QUERYDEVICEINTERFACESIZE | DRV_QUERYDEVICEINTERFACE => {
            return MMSYSERR_NOTSUPPORTED as DWORD;
        }
        _ => {
            FIXME!("unknown message %u!\n", wMsg);
        }
    }
    return MMSYSERR_NOTSUPPORTED as DWORD;
}

unsafe extern "C" fn WAVEMAP_drvOpen(str: LPSTR) -> LRESULT {
    if !oss.is_null() {
        return 0 as LRESULT;
    }

    /* I know, this is ugly, but who cares... */
    oss = 1 as *mut WINE_WAVEMAP;
    return 1 as LRESULT;
}

unsafe extern "C" fn WAVEMAP_drvClose(dwDevID: DWORD_PTR) -> LRESULT {
    if !oss.is_null() {
        oss = core::ptr::null_mut();
        return 1 as LRESULT;
    }
    return 0 as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn WAVEMAP_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    TRACE!(
        "(%08IX, %p, %08X, %08IX, %08IX)\n",
        dwDevID,
        hDriv,
        wMsg,
        dwParam1,
        dwParam2
    );
    match wMsg {
        DRV_LOAD => return 1,
        DRV_FREE => return 1,
        DRV_OPEN => return WAVEMAP_drvOpen(dwParam1 as LPSTR),
        DRV_CLOSE => return WAVEMAP_drvClose(dwDevID),
        DRV_ENABLE => return 1,
        DRV_DISABLE => return 1,
        DRV_QUERYCONFIGURE => return 1,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"WAVEMAP MultiMedia Driver !\0" as *const u8 as LPCSTR,
                b"Wave mapper Driver\0" as *const u8 as LPCSTR,
                MB_OK as UINT,
            );
            return 1;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        _ => return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2),
    };
}

// ---- wodOpen / widOpen: hand-ported. The translator's bodies failed (output truncated at the
// token cap, two bodies never cached), so these follow wavemap.c line for line. The C's
// `goto found` is `break 'search Ok(())`, `goto error` is `Err(Some(res))`, and falling out of the
// search (WAVERR_BADFORMAT) is `Err(None)`.
#[allow(unused_assignments, unused_labels)]
unsafe extern "C" fn wodOpen(lpdwUser: *mut DWORD_PTR, lpDesc: LPWAVEOPENDESC, mut dwFlags: DWORD) -> DWORD {
    let wom = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<WAVEMAPDATA>() as SIZE_T) as *mut WAVEMAPDATA;
    TRACE!("(%p %p %08lx)\n", lpdwUser, lpDesc, dwFlags);
    if wom.is_null() {
        WARN!("no memory\n");
        return MMSYSERR_NOMEM;
    }
    let mut ndhi: UINT = waveOutGetNumDevs();
    let ndlo: UINT;
    if (dwFlags & WAVE_MAPPED) != 0 {
        if (*lpDesc).uMappedDeviceID >= ndhi {
            WARN!("invalid parameter: dwFlags WAVE_MAPPED\n");
            HeapFree(GetProcessHeap(), 0, wom as PVOID);
            return MMSYSERR_INVALPARAM;
        }
        ndlo = (*lpDesc).uMappedDeviceID;
        ndhi = ndlo + 1;
        dwFlags &= !WAVE_MAPPED;
    } else {
        ndlo = 0;
    }
    (*wom).self_ = wom;
    (*wom).dwCallback = (*lpDesc).dwCallback;
    (*wom).dwFlags = dwFlags;
    (*wom).dwClientInstance = (*lpDesc).dwInstance;
    (*wom).u.out.hOuterWave = (*lpDesc).hWave as HWAVEOUT;
    (*wom).avgSpeedOuter = (*(*lpDesc).lpFormat).nAvgBytesPerSec;
    (*wom).avgSpeedInner = (*(*lpDesc).lpFormat).nAvgBytesPerSec;
    (*wom).nSamplesPerSecOuter = (*(*lpDesc).lpFormat).nSamplesPerSec;
    (*wom).nSamplesPerSecInner = (*(*lpDesc).lpFormat).nSamplesPerSec;

    let mut res: DWORD = 0;
    let mut wfx: WAVEFORMATEX = core::mem::zeroed();
    let outcome: Result<(), Option<DWORD>> = 'search: {
        // C's TRY(sps,bps): set the format, ask the helper, and dispatch on its result.
        macro_rules! try_fmt {
            ($i:expr, $sps:expr, $bps:expr) => {{
                wfx.nSamplesPerSec = $sps;
                wfx.wBitsPerSample = $bps;
                res = wodOpenHelper(wom, $i, lpDesc, &mut wfx, dwFlags | WAVE_FORMAT_DIRECT);
                match res {
                    MMSYSERR_NOERROR => {
                        (*wom).avgSpeedInner = wfx.nAvgBytesPerSec;
                        (*wom).nSamplesPerSecInner = wfx.nSamplesPerSec;
                        break 'search Ok(());
                    }
                    WAVERR_BADFORMAT => {}
                    _ => break 'search Err(Some(res)),
                }
            }};
        }

        for i in ndlo..ndhi {
            if waveOutOpen(
                &mut (*wom).u.out.hInnerWave,
                i,
                (*lpDesc).lpFormat,
                wodCallback as DWORD_PTR,
                wom as DWORD_PTR,
                (dwFlags & !CALLBACK_TYPEMASK) | CALLBACK_FUNCTION | WAVE_FORMAT_DIRECT,
            ) == MMSYSERR_NOERROR
            {
                (*wom).hAcmStream = core::ptr::null_mut();
                break 'search Ok(());
            }
        }

        if (dwFlags & WAVE_FORMAT_DIRECT) == 0 {
            wfx.wFormatTag = WAVE_FORMAT_PCM as WORD;
            wfx.cbSize = 0;
            if (*(*lpDesc).lpFormat).wFormatTag != WAVE_FORMAT_PCM as WORD {
                for i in ndlo..ndhi {
                    wfx.nSamplesPerSec = (*(*lpDesc).lpFormat).nSamplesPerSec;
                    wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                    try_fmt!(i, wfx.nSamplesPerSec, 16);
                    try_fmt!(i, wfx.nSamplesPerSec, 8);
                }
            } else {
                // Our resampling is primitive: first just change bit depth and channel count.
                for i in ndlo..ndhi {
                    wfx.nSamplesPerSec = (*(*lpDesc).lpFormat).nSamplesPerSec;
                    wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                    try_fmt!(i, wfx.nSamplesPerSec, 16);
                    try_fmt!(i, wfx.nSamplesPerSec, 8);
                    wfx.nChannels ^= 3;
                    try_fmt!(i, wfx.nSamplesPerSec, 16);
                    try_fmt!(i, wfx.nSamplesPerSec, 8);
                }
                for i in ndlo..ndhi {
                    // first try with same stereo/mono option as source
                    wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                    try_fmt!(i, 96000, 16);
                    try_fmt!(i, 48000, 16);
                    try_fmt!(i, 44100, 16);
                    try_fmt!(i, 22050, 16);
                    try_fmt!(i, 11025, 16);
                    // 2^3 => 1, 1^3 => 2: if stereo, try mono (and the other way around)
                    wfx.nChannels ^= 3;
                    try_fmt!(i, 96000, 16);
                    try_fmt!(i, 48000, 16);
                    try_fmt!(i, 44100, 16);
                    try_fmt!(i, 22050, 16);
                    try_fmt!(i, 11025, 16);
                    wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                    try_fmt!(i, 96000, 8);
                    try_fmt!(i, 48000, 8);
                    try_fmt!(i, 44100, 8);
                    try_fmt!(i, 22050, 8);
                    try_fmt!(i, 11025, 8);
                    wfx.nChannels ^= 3;
                    try_fmt!(i, 96000, 8);
                    try_fmt!(i, 48000, 8);
                    try_fmt!(i, 44100, 8);
                    try_fmt!(i, 22050, 8);
                    try_fmt!(i, 11025, 8);
                }
            }
        }
        break 'search Err(None);
    };

    match outcome {
        Ok(()) => {
            // found:
            if (dwFlags & WAVE_FORMAT_QUERY) != 0 {
                *lpdwUser = 0;
                HeapFree(GetProcessHeap(), 0, wom as PVOID);
            } else {
                *lpdwUser = wom as DWORD_PTR;
            }
            MMSYSERR_NOERROR
        }
        Err(None) => {
            HeapFree(GetProcessHeap(), 0, wom as PVOID);
            WARN!("ret = WAVERR_BADFORMAT\n");
            WAVERR_BADFORMAT
        }
        Err(Some(res)) => {
            // error:
            HeapFree(GetProcessHeap(), 0, wom as PVOID);
            if res == ACMERR_NOTPOSSIBLE {
                WARN!("ret = WAVERR_BADFORMAT\n");
                return WAVERR_BADFORMAT;
            }
            WARN!("ret = 0x%08lx\n", res);
            res
        }
    }
}

#[allow(unused_assignments, unused_labels)]
unsafe extern "C" fn widOpen(lpdwUser: *mut DWORD_PTR, lpDesc: LPWAVEOPENDESC, mut dwFlags: DWORD) -> DWORD {
    let wim = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<WAVEMAPDATA>() as SIZE_T) as *mut WAVEMAPDATA;
    TRACE!("(%p %p %08lx)\n", lpdwUser, lpDesc, dwFlags);
    if wim.is_null() {
        WARN!("no memory\n");
        return MMSYSERR_NOMEM;
    }
    (*wim).self_ = wim;
    (*wim).dwCallback = (*lpDesc).dwCallback;
    (*wim).dwFlags = dwFlags;
    (*wim).dwClientInstance = (*lpDesc).dwInstance;
    (*wim).u.in_.hOuterWave = (*lpDesc).hWave as HWAVEIN;

    let mut ndhi: UINT = waveInGetNumDevs();
    let ndlo: UINT;
    if (dwFlags & WAVE_MAPPED) != 0 {
        if (*lpDesc).uMappedDeviceID >= ndhi {
            return MMSYSERR_INVALPARAM;
        }
        ndlo = (*lpDesc).uMappedDeviceID;
        ndhi = ndlo + 1;
        dwFlags &= !WAVE_MAPPED;
    } else {
        ndlo = 0;
    }

    (*wim).avgSpeedOuter = (*(*lpDesc).lpFormat).nAvgBytesPerSec;
    (*wim).avgSpeedInner = (*(*lpDesc).lpFormat).nAvgBytesPerSec;
    (*wim).nSamplesPerSecOuter = (*(*lpDesc).lpFormat).nSamplesPerSec;
    (*wim).nSamplesPerSecInner = (*(*lpDesc).lpFormat).nSamplesPerSec;

    let mut res: DWORD = 0;
    let mut wfx: WAVEFORMATEX = core::mem::zeroed();
    let outcome: Result<(), Option<DWORD>> = 'search: {
        macro_rules! try_fmt {
            ($i:expr, $sps:expr, $bps:expr) => {{
                wfx.nSamplesPerSec = $sps;
                wfx.wBitsPerSample = $bps;
                res = widOpenHelper(wim, $i, lpDesc, &mut wfx, dwFlags | WAVE_FORMAT_DIRECT);
                match res {
                    MMSYSERR_NOERROR => {
                        (*wim).avgSpeedInner = wfx.nAvgBytesPerSec;
                        (*wim).nSamplesPerSecInner = wfx.nSamplesPerSec;
                        break 'search Ok(());
                    }
                    WAVERR_BADFORMAT => {}
                    _ => break 'search Err(Some(res)),
                }
            }};
        }

        for i in ndlo..ndhi {
            if waveInOpen(
                &mut (*wim).u.in_.hInnerWave,
                i,
                (*lpDesc).lpFormat,
                widCallback as DWORD_PTR,
                wim as DWORD_PTR,
                (dwFlags & !CALLBACK_TYPEMASK) | CALLBACK_FUNCTION | WAVE_FORMAT_DIRECT,
            ) == MMSYSERR_NOERROR
            {
                (*wim).hAcmStream = core::ptr::null_mut();
                break 'search Ok(());
            }
        }

        if (dwFlags & WAVE_FORMAT_DIRECT) == 0 {
            wfx.wFormatTag = WAVE_FORMAT_PCM as WORD;
            wfx.cbSize = 0;
            for i in ndlo..ndhi {
                wfx.nSamplesPerSec = (*(*lpDesc).lpFormat).nSamplesPerSec;
                wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                try_fmt!(i, wfx.nSamplesPerSec, 16);
                try_fmt!(i, wfx.nSamplesPerSec, 8);
                wfx.nChannels ^= 3;
                try_fmt!(i, wfx.nSamplesPerSec, 16);
                try_fmt!(i, wfx.nSamplesPerSec, 8);
            }
            for i in ndlo..ndhi {
                wfx.nSamplesPerSec = (*(*lpDesc).lpFormat).nSamplesPerSec;
                // first try with same stereo/mono option as source
                wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                try_fmt!(i, 96000, 16);
                try_fmt!(i, 48000, 16);
                try_fmt!(i, 44100, 16);
                try_fmt!(i, 22050, 16);
                try_fmt!(i, 11025, 16);
                // 2^3 => 1, 1^3 => 2: if stereo, try mono (and the other way around)
                wfx.nChannels ^= 3;
                try_fmt!(i, 96000, 16);
                try_fmt!(i, 48000, 16);
                try_fmt!(i, 44100, 16);
                try_fmt!(i, 22050, 16);
                try_fmt!(i, 11025, 16);
                wfx.nChannels = (*(*lpDesc).lpFormat).nChannels;
                try_fmt!(i, 96000, 8);
                try_fmt!(i, 48000, 8);
                try_fmt!(i, 44100, 8);
                try_fmt!(i, 22050, 8);
                try_fmt!(i, 11025, 8);
                wfx.nChannels ^= 3;
                try_fmt!(i, 96000, 8);
                try_fmt!(i, 48000, 8);
                try_fmt!(i, 44100, 8);
                try_fmt!(i, 22050, 8);
                try_fmt!(i, 11025, 8);
            }
        }
        break 'search Err(None);
    };

    match outcome {
        Ok(()) => {
            // found:
            if (dwFlags & WAVE_FORMAT_QUERY) != 0 {
                *lpdwUser = 0;
                HeapFree(GetProcessHeap(), 0, wim as PVOID);
            } else {
                *lpdwUser = wim as DWORD_PTR;
                TRACE!("Ok (stream=%p)\n", (*wim).hAcmStream);
            }
            MMSYSERR_NOERROR
        }
        Err(None) => {
            HeapFree(GetProcessHeap(), 0, wim as PVOID);
            WARN!("ret = WAVERR_BADFORMAT\n");
            WAVERR_BADFORMAT
        }
        Err(Some(res)) => {
            // error:
            HeapFree(GetProcessHeap(), 0, wim as PVOID);
            if res == ACMERR_NOTPOSSIBLE {
                WARN!("ret = WAVERR_BADFORMAT\n");
                return WAVERR_BADFORMAT;
            }
            WARN!("ret = 0x%08lx\n", res);
            res
        }
    }
}
