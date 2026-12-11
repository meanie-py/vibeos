use crate::msacm32::internal::MSACM_FindFormatTagInCache;
use crate::msacm32::internal::MSACM_GetDriver;
use crate::msacm32::internal::MSACM_Message;
use crate::msacm32::driver::acmDriverClose;
use crate::msacm32::driver::acmDriverOpen;
use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn ACM_GetStream(mut has: HACMSTREAM) -> PWINE_ACMSTREAM {
    WINE_TRACE!("(%p)\n", has);
    return has as PWINE_ACMSTREAM;
}

unsafe extern "C" fn ACM_ValidatePointers(padsh: PACMDRVSTREAMHEADER) -> BOOL {
    /* check that pointers have not been modified */
    return !((*padsh).pbPreparedSrc != (*padsh).pbSrc
        || (*padsh).cbPreparedSrcLength < (*padsh).cbSrcLength
        || (*padsh).pbPreparedDst != (*padsh).pbDst
        || (*padsh).cbPreparedDstLength < (*padsh).cbDstLength) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamClose(has: HACMSTREAM, fdwClose: DWORD) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut ret: MMRESULT = 0;

    was = ACM_GetStream(has);
    if was.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    ret = MSACM_Message(
        (*was).pDrv as HACMDRIVER,
        ACMDM_STREAM_CLOSE as UINT,
        core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
        0 as LPARAM,
    );
    if ret == MMSYSERR_NOERROR as MMRESULT {
        if !(*was).hAcmDriver.is_null() {
            acmDriverClose((*was).hAcmDriver, 0 as DWORD);
        }
        HeapFree(MSACM_hHeap, 0 as DWORD, was as LPVOID);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamConvert(
    has: HACMSTREAM,
    pash: PACMSTREAMHEADER,
    fdwConvert: DWORD,
) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR as MMRESULT;
    let mut padsh: PACMDRVSTREAMHEADER = core::ptr::null_mut();

    if {
        was = ACM_GetStream(has);
        was.is_null()
    } {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    if pash.is_null() || (*pash).cbStruct < (core::mem::size_of::<ACMSTREAMHEADER>() as DWORD) {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if !((*pash).fdwStatus & (ACMSTREAMHEADER_STATUSF_PREPARED as DWORD) != 0) {
        WARN!("unprepared header\n");
        return ACMERR_UNPREPARED as MMRESULT;
    }

    (*pash).cbSrcLengthUsed = 0 as DWORD;
    (*pash).cbDstLengthUsed = 0 as DWORD;

    /* Note: the ACMSTREAMHEADER and ACMDRVSTREAMHEADER structs are of same
     * size. some fields are private to msacm internals, and are exposed
     * in ACMSTREAMHEADER in the dwReservedDriver array
     */
    padsh = pash as PACMDRVSTREAMHEADER;

    if ACM_ValidatePointers(padsh) == 0 {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    (*padsh).fdwConvert = fdwConvert;

    ret = MSACM_Message(
        (*was).pDrv as HACMDRIVER,
        ACMDM_STREAM_CONVERT as UINT,
        core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
        padsh as LPARAM,
    );
    if ret == (MMSYSERR_NOERROR as MMRESULT) {
        (*padsh).fdwStatus |= ACMSTREAMHEADER_STATUSF_DONE as DWORD;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamMessage(
    has: HACMSTREAM,
    uMsg: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> MMRESULT {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return MMSYSERR_ERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamOpen(
    mut phas: PHACMSTREAM,
    mut had: HACMDRIVER,
    mut pwfxSrc: PWAVEFORMATEX,
    mut pwfxDst: PWAVEFORMATEX,
    mut pwfltr: PWAVEFILTER,
    dwCallback: DWORD_PTR,
    dwInstance: DWORD_PTR,
    fdwOpen: DWORD,
) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut wad: PWINE_ACMDRIVER = core::ptr::null_mut();
    let mut ret: MMRESULT = 0;
    let mut wfxSrcSize: i32 = 0;
    let mut wfxDstSize: i32 = 0;
    let mut wfxSrc: WAVEFORMATEX = core::mem::zeroed();
    let mut wfxDst: WAVEFORMATEX = core::mem::zeroed();

    /* NOTE: pwfxSrc and/or pwfxDst can point to a structure smaller than
     * WAVEFORMATEX so don't use them directly when not sure */
    if (*pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16) {
        memcpy(
            core::ptr::addr_of_mut!(wfxSrc) as *mut core::ffi::c_void,
            pwfxSrc as *const core::ffi::c_void,
            core::mem::size_of::<PCMWAVEFORMAT>(),
        );
        wfxSrc.wBitsPerSample = (*pwfxSrc).wBitsPerSample;
        wfxSrc.cbSize = 0;
        pwfxSrc = core::ptr::addr_of_mut!(wfxSrc);
    }

    if (*pwfxDst).wFormatTag == (WAVE_FORMAT_PCM as u16) {
        memcpy(
            core::ptr::addr_of_mut!(wfxDst) as *mut core::ffi::c_void,
            pwfxDst as *const core::ffi::c_void,
            core::mem::size_of::<PCMWAVEFORMAT>(),
        );
        wfxDst.wBitsPerSample = (*pwfxDst).wBitsPerSample;
        wfxDst.cbSize = 0;
        pwfxDst = core::ptr::addr_of_mut!(wfxDst);
    }

    /* (WS) In query mode, phas should be NULL. If it is not, then instead
     * of returning an error we are making sure it is NULL, preventing some
     * applications that pass garbage for phas from crashing.
     */
    if fdwOpen & ACM_STREAMOPENF_QUERY != 0 {
        phas = core::ptr::null_mut();
    }

    if !pwfltr.is_null() && ((*pwfxSrc).wFormatTag != (*pwfxDst).wFormatTag) {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    wfxDstSize = core::mem::size_of::<WAVEFORMATEX>() as i32;
    wfxSrcSize = wfxDstSize;
    if (*pwfxSrc).wFormatTag != (WAVE_FORMAT_PCM as u16) {
        wfxSrcSize += (*pwfxSrc).cbSize as i32;
    }
    if (*pwfxDst).wFormatTag != (WAVE_FORMAT_PCM as u16) {
        wfxDstSize += (*pwfxDst).cbSize as i32;
    }

    was = HeapAlloc(
        MSACM_hHeap,
        0,
        (core::mem::size_of::<_WINE_ACMSTREAM>()
            + wfxSrcSize as usize
            + wfxDstSize as usize
            + (if !pwfltr.is_null() {
                core::mem::size_of::<WAVEFILTER>()
            } else {
                0 as usize
            })) as SIZE_T,
    ) as PWINE_ACMSTREAM;
    if was.is_null() {
        WARN!("no memory\n");
        return MMSYSERR_NOMEM;
    }

    (*was).drvInst.cbStruct = core::mem::size_of::<ACMDRVSTREAMINSTANCE>() as DWORD;
    (*was).drvInst.pwfxSrc = (was as LPSTR).add(core::mem::size_of::<_WINE_ACMSTREAM>()) as PWAVEFORMATEX;
    memcpy(
        (*was).drvInst.pwfxSrc as *mut core::ffi::c_void,
        pwfxSrc as *const core::ffi::c_void,
        wfxSrcSize as usize,
    );
    (*was).drvInst.pwfxDst = (was as LPSTR)
        .add(core::mem::size_of::<_WINE_ACMSTREAM>() + wfxSrcSize as usize) as PWAVEFORMATEX;
    memcpy(
        (*was).drvInst.pwfxDst as *mut core::ffi::c_void,
        pwfxDst as *const core::ffi::c_void,
        wfxDstSize as usize,
    );
    if !pwfltr.is_null() {
        (*was).drvInst.pwfltr = (was as LPSTR).add(
            core::mem::size_of::<_WINE_ACMSTREAM>() + wfxSrcSize as usize + wfxDstSize as usize,
        ) as PWAVEFILTER;
        memcpy(
            (*was).drvInst.pwfltr as *mut core::ffi::c_void,
            pwfltr as *const core::ffi::c_void,
            core::mem::size_of::<WAVEFILTER>(),
        );
    } else {
        (*was).drvInst.pwfltr = core::ptr::null_mut();
    }
    (*was).drvInst.dwCallback = dwCallback;
    (*was).drvInst.dwInstance = dwInstance;
    (*was).drvInst.fdwOpen = fdwOpen;
    (*was).drvInst.fdwDriver = 0;
    (*was).drvInst.dwDriver = 0;
    /* real value will be stored once ACMDM_STREAM_OPEN succeeds */
    (*was).drvInst.has = core::ptr::null_mut();

    'err_cleanup: {
        if !had.is_null() {
            wad = MSACM_GetDriver(had);
            if wad.is_null() {
                ret = MMSYSERR_INVALPARAM;
                break 'err_cleanup;
            }

            (*was).obj.dwType = WINE_ACMOBJ_STREAM;
            (*was).obj.pACMDriverID = (*wad).obj.pACMDriverID;
            (*was).pDrv = wad;
            (*was).hAcmDriver = core::ptr::null_mut(); /* not to close it in acmStreamClose */

            ret = MSACM_Message(
                wad as HACMDRIVER,
                ACMDM_STREAM_OPEN,
                core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
                0,
            );
            if ret != MMSYSERR_NOERROR {
                break 'err_cleanup;
            }
        } else {
            let mut wadi: PWINE_ACMDRIVERID = core::ptr::null_mut();

            ret = ACMERR_NOTPOSSIBLE;
            wadi = MSACM_pFirstACMDriverID;
            'drivers: while !wadi.is_null() {
                'body: {
                    if ((*wadi).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) != 0
                        || MSACM_FindFormatTagInCache(wadi, ((*pwfxSrc).wFormatTag) as DWORD, core::ptr::null_mut()) == 0
                        || MSACM_FindFormatTagInCache(wadi, ((*pwfxDst).wFormatTag) as DWORD, core::ptr::null_mut()) == 0
                    {
                        break 'body;
                    }
                    ret = acmDriverOpen(
                        core::ptr::addr_of_mut!(had),
                        wadi as HACMDRIVERID,
                        0,
                    );
                    if ret != MMSYSERR_NOERROR {
                        break 'body;
                    }
                    wad = MSACM_GetDriver(had);
                    if wad != core::ptr::null_mut() {
                        (*was).obj.dwType = WINE_ACMOBJ_STREAM;
                        (*was).obj.pACMDriverID = (*wad).obj.pACMDriverID;
                        (*was).pDrv = wad;
                        (*was).hAcmDriver = had;

                        ret = MSACM_Message(
                            wad as HACMDRIVER,
                            ACMDM_STREAM_OPEN,
                            core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
                            0,
                        );
                        if ret == MMSYSERR_NOERROR {
                            if fdwOpen & ACM_STREAMOPENF_QUERY != 0 {
                                MSACM_Message(
                                    wad as HACMDRIVER,
                                    ACMDM_STREAM_CLOSE,
                                    core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
                                    0,
                                );
                                acmDriverClose(had, 0);
                            }
                            break 'drivers;
                        }
                    }
                    /* no match, close this acm driver and try next one */
                    acmDriverClose(had, 0);
                }
                wadi = (*wadi).pNextACMDriverID;
            }
            if ret != MMSYSERR_NOERROR {
                ret = ACMERR_NOTPOSSIBLE;
                break 'err_cleanup;
            }
        }
        ret = MMSYSERR_NOERROR;
        (*was).drvInst.has = was as HACMSTREAM;
        if fdwOpen & ACM_STREAMOPENF_QUERY == 0 {
            if !phas.is_null() {
                *phas = was as HACMSTREAM;
            }
            return ret;
        }
    }
    /* errCleanUp: */
    if !phas.is_null() {
        *phas = core::ptr::null_mut();
    }
    HeapFree(MSACM_hHeap, 0, was as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamPrepareHeader(
    has: HACMSTREAM,
    pash: PACMSTREAMHEADER,
    fdwPrepare: DWORD,
) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR as MMRESULT;
    let mut padsh: PACMDRVSTREAMHEADER = core::ptr::null_mut();

    was = ACM_GetStream(has);
    if was.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    if pash.is_null()
        || ((*pash).cbStruct as usize) < core::mem::size_of::<ACMSTREAMHEADER>()
    {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if fdwPrepare != 0 {
        WARN!("invalid use of reserved parameter\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }
    if (((*(*was).drvInst.pwfxSrc).wFormatTag as u32) == (WAVE_FORMAT_ADPCM as u32)
        || ((*(*was).drvInst.pwfxSrc).wFormatTag as u32) == (WAVE_FORMAT_PCM as u32))
        && (*pash).cbSrcLength < ((*(*was).drvInst.pwfxSrc).nBlockAlign as DWORD)
    {
        WARN!(
            "source smaller than block align (%d < %d)\n",
            (*pash).cbSrcLength,
            (*(*was).drvInst.pwfxSrc).nBlockAlign as core::ffi::c_uint
        );
        return (if (*pash).cbSrcLength != 0 {
            ACMERR_NOTPOSSIBLE
        } else {
            MMSYSERR_INVALPARAM
        }) as MMRESULT;
    }

    /* Note: the ACMSTREAMHEADER and ACMDRVSTREAMHEADER structs are of same
     * size. some fields are private to msacm internals, and are exposed
     * in ACMSTREAMHEADER in the dwReservedDriver array
     */
    padsh = pash as PACMDRVSTREAMHEADER;

    (*padsh).fdwConvert = fdwPrepare;
    (*padsh).padshNext = core::ptr::null_mut();
    (*padsh).dwDriver = 0 as DWORD_PTR;
    (*padsh).fdwDriver = (*padsh).dwDriver as DWORD;

    (*padsh).fdwPrepared = 0 as DWORD;
    (*padsh).dwPrepared = 0 as DWORD_PTR;
    (*padsh).pbPreparedSrc = 0 as *mut BYTE;
    (*padsh).cbPreparedSrcLength = 0 as DWORD;
    (*padsh).pbPreparedDst = 0 as *mut BYTE;
    (*padsh).cbPreparedDstLength = 0 as DWORD;

    ret = MSACM_Message(
        (*was).pDrv as HACMDRIVER,
        ACMDM_STREAM_PREPARE as UINT,
        core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
        padsh as LPARAM,
    );
    if ret == (MMSYSERR_NOERROR as MMRESULT) || ret == (MMSYSERR_NOTSUPPORTED as MMRESULT) {
        ret = MMSYSERR_NOERROR as MMRESULT;
        (*padsh).fdwStatus &= !(ACMSTREAMHEADER_STATUSF_INQUEUE as DWORD);
        (*padsh).fdwStatus |= ACMSTREAMHEADER_STATUSF_PREPARED as DWORD;
        (*padsh).fdwPrepared = (*padsh).fdwStatus;
        (*padsh).dwPrepared = 0 as DWORD_PTR;
        (*padsh).pbPreparedSrc = (*padsh).pbSrc;
        (*padsh).cbPreparedSrcLength = (*padsh).cbSrcLength;
        (*padsh).pbPreparedDst = (*padsh).pbDst;
        (*padsh).cbPreparedDstLength = (*padsh).cbDstLength;
    } else {
        (*padsh).fdwPrepared = 0 as DWORD;
        (*padsh).dwPrepared = 0 as DWORD_PTR;
        (*padsh).pbPreparedSrc = 0 as *mut BYTE;
        (*padsh).cbPreparedSrcLength = 0 as DWORD;
        (*padsh).pbPreparedDst = 0 as *mut BYTE;
        (*padsh).cbPreparedDstLength = 0 as DWORD;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamReset(has: HACMSTREAM, fdwReset: DWORD) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR;

    if fdwReset != 0 {
        WARN!("invalid flag\n");
        ret = MMSYSERR_INVALFLAG;
    } else {
        was = ACM_GetStream(has);
        if was.is_null() {
            WARN!("invalid handle\n");
            return MMSYSERR_INVALHANDLE;
        } else if ((*was).drvInst.fdwOpen & ACM_STREAMOPENF_ASYNC) != 0 {
            ret = MSACM_Message(
                (*was).pDrv as HACMDRIVER,
                ACMDM_STREAM_RESET,
                core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
                0,
            );
        }
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamSize(
    has: HACMSTREAM,
    cbInput: DWORD,
    pdwOutputBytes: LPDWORD,
    fdwSize: DWORD,
) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut adss: ACMDRVSTREAMSIZE = core::mem::zeroed();
    let mut ret: MMRESULT = 0;

    if {
        was = ACM_GetStream(has);
        was
    }
    .is_null()
    {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE;
    }
    if (fdwSize & !ACM_STREAMSIZEF_QUERYMASK) != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    *pdwOutputBytes = 0;

    let sel = fdwSize & ACM_STREAMSIZEF_QUERYMASK;
    if sel == ACM_STREAMSIZEF_DESTINATION {
        adss.cbDstLength = cbInput;
        adss.cbSrcLength = 0;
    } else if sel == ACM_STREAMSIZEF_SOURCE {
        adss.cbSrcLength = cbInput;
        adss.cbDstLength = 0;
    } else {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    adss.cbStruct = core::mem::size_of::<ACMDRVSTREAMSIZE>() as DWORD;
    adss.fdwSize = fdwSize;
    ret = MSACM_Message(
        (*was).pDrv as HACMDRIVER,
        ACMDM_STREAM_SIZE,
        core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
        core::ptr::addr_of_mut!(adss) as LPARAM,
    );
    if ret == MMSYSERR_NOERROR {
        let sel2 = fdwSize & ACM_STREAMSIZEF_QUERYMASK;
        if sel2 == ACM_STREAMSIZEF_DESTINATION {
            *pdwOutputBytes = adss.cbSrcLength;
        } else if sel2 == ACM_STREAMSIZEF_SOURCE {
            *pdwOutputBytes = adss.cbDstLength;
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmStreamUnprepareHeader(
    has: HACMSTREAM,
    pash: PACMSTREAMHEADER,
    fdwUnprepare: DWORD,
) -> MMRESULT {
    let mut was: PWINE_ACMSTREAM = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR as MMRESULT;
    let mut padsh: PACMDRVSTREAMHEADER = core::ptr::null_mut();

    was = ACM_GetStream(has);
    if was.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    if pash.is_null() || ((*pash).cbStruct as usize) < core::mem::size_of::<ACMSTREAMHEADER>() as usize {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if ((*pash).fdwStatus & ACMSTREAMHEADER_STATUSF_PREPARED as DWORD) == 0 {
        WARN!("unprepared header\n");
        return ACMERR_UNPREPARED as MMRESULT;
    }

    /* Note: the ACMSTREAMHEADER and ACMDRVSTREAMHEADER structs are of same
     * size. some fields are private to msacm internals, and are exposed
     * in ACMSTREAMHEADER in the dwReservedDriver array
     */
    padsh = pash as PACMDRVSTREAMHEADER;

    if ACM_ValidatePointers(padsh) == 0 {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    (*padsh).fdwConvert = fdwUnprepare;

    ret = MSACM_Message(
        (*was).pDrv as HACMDRIVER,
        ACMDM_STREAM_UNPREPARE as UINT,
        core::ptr::addr_of_mut!((*was).drvInst) as LPARAM,
        padsh as LPARAM,
    );
    if ret == MMSYSERR_NOERROR as MMRESULT || ret == MMSYSERR_NOTSUPPORTED as MMRESULT {
        ret = MMSYSERR_NOERROR as MMRESULT;
        (*padsh).fdwStatus &=
            (!(ACMSTREAMHEADER_STATUSF_INQUEUE | ACMSTREAMHEADER_STATUSF_PREPARED)) as DWORD;
    }

    return ret;
}
