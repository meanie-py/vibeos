// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_22EC3EA68313: [u16; 18] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0027, 0x0073, 0x0020, 0x0041, 0x0056, 0x0049,
    0x0020, 0x0070, 0x006C, 0x0061, 0x0079, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_EBBAFF7A700E: [u16; 4] = [0x0031u16, 0x002E, 0x0031, 0x0000];

use core::ffi::c_void;

unsafe extern "C" fn MCIAVI_ConvertFrameToTimeFormat(
    wma: *mut WINE_MCIAVI,
    val: DWORD,
    lpRet: LPDWORD,
) -> DWORD {
    let mut ret: DWORD = 0 as DWORD;

    match (*wma).dwMciTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            ret = val
                .wrapping_mul((*wma).mah.dwMicroSecPerFrame)
                .wrapping_div(1000 as DWORD);
        }
        MCI_FORMAT_FRAMES => {
            ret = val;
        }
        _ => {
            WARN!("Bad time format %lu!\n", (*wma).dwMciTimeFormat);
        }
    }

    TRACE!(
        "val=%lu=0x%08lx [tf=%lu] => ret=%lu\n",
        val,
        val,
        (*wma).dwMciTimeFormat,
        ret
    );

    *lpRet = 0 as DWORD;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_ConvertTimeFormatToFrame(wma: *mut WINE_MCIAVI, val: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    match (*wma).dwMciTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            ret = val
                .wrapping_mul(1000)
                .wrapping_div((*wma).mah.dwMicroSecPerFrame);
        }
        MCI_FORMAT_FRAMES => {
            ret = val;
        }
        _ => {
            WARN!("Bad time format %lu!\n", (*wma).dwMciTimeFormat);
        }
    }

    TRACE!(
        "val=%lu=0x%08lx [tf=%lu] => ret=%lu\n",
        val,
        val,
        (*wma).dwMciTimeFormat,
        ret
    );

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciGetDevCaps(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GETDEVCAPS_PARMS) -> DWORD {
    let wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);
    let mut ret: DWORD = MCIERR_UNSUPPORTED_FUNCTION;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_GETDEVCAPS_ITEM) == 0 {
        return MCIERR_MISSING_PARAMETER;
    }
    if (dwFlags & MCI_TEST) != 0 {
        return 0;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (dwFlags & MCI_GETDEVCAPS_ITEM) != 0 {
        match (*lpParms).dwItem {
            MCI_GETDEVCAPS_DEVICE_TYPE => {
                TRACE!("MCI_GETDEVCAPS_DEVICE_TYPE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(MCI_DEVTYPE_DIGITAL_VIDEO, MCI_DEVTYPE_DIGITAL_VIDEO)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_HAS_AUDIO => {
                TRACE!("MCI_GETDEVCAPS_HAS_AUDIO !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_HAS_VIDEO => {
                TRACE!("MCI_GETDEVCAPS_HAS_VIDEO !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_USES_FILES => {
                TRACE!("MCI_GETDEVCAPS_USES_FILES !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_COMPOUND_DEVICE => {
                TRACE!("MCI_GETDEVCAPS_COMPOUND_DEVICE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_EJECT => {
                TRACE!("MCI_GETDEVCAPS_CAN_EJECT !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_PLAY => {
                TRACE!("MCI_GETDEVCAPS_CAN_PLAY !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_RECORD => {
                TRACE!("MCI_GETDEVCAPS_CAN_RECORD !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_SAVE => {
                TRACE!("MCI_GETDEVCAPS_CAN_SAVE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_CAN_REVERSE => {
                TRACE!("MCI_DGV_GETDEVCAPS_CAN_REVERSE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as DWORD; /* FIXME */
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_CAN_STRETCH => {
                TRACE!("MCI_DGV_GETDEVCAPS_CAN_STRETCH !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as DWORD; /* FIXME */
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_CAN_LOCK => {
                TRACE!("MCI_DGV_GETDEVCAPS_CAN_LOCK !\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_CAN_FREEZE => {
                TRACE!("MCI_DGV_GETDEVCAPS_CAN_FREEZE !\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_CAN_STR_IN => {
                TRACE!("MCI_DGV_GETDEVCAPS_CAN_STRETCH_INPUT !\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_HAS_STILL => {
                TRACE!("MCI_DGV_GETDEVCAPS_HAS_STILL !\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_CAN_TEST => {
                TRACE!("MCI_DGV_GETDEVCAPS_CAN_TEST !\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_DGV_GETDEVCAPS_PALETTES => {
                TRACE!("MCI_DGV_GETDEVCAPS_PALETTES !\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD; /* FIXME */
                ret = MCI_RESOURCE_RETURNED;
            }
            /* w2k does not know MAX_WINDOWS or MAX/MINIMUM_RATE */
            _ => {
                FIXME!("Unknown capability (%08lx) !\n", (*lpParms).dwItem);
            }
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciInfo(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_INFO_PARMSW) -> DWORD {
    let mut str: LPCWSTR = core::ptr::null();
    let mut wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);
    let mut ret: DWORD = 0;

    if lpParms.is_null() || (*lpParms).lpstrReturn.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_TEST) != 0 {
        return 0;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (dwFlags & MCI_INFO_PRODUCT) != 0 {
        str = RUSTCONV_WSTR_22EC3EA68313.as_ptr();
    } else if (dwFlags & MCI_INFO_VERSION) != 0 {
        str = RUSTCONV_WSTR_EBBAFF7A700E.as_ptr();
    } else if (dwFlags & MCI_INFO_FILE) != 0 {
        str = (*wma).lpFileName;
    } else {
        WARN!("Don't know this info command (%lu)\n", dwFlags);
        ret = MCIERR_UNRECOGNIZED_COMMAND;
    }
    if ret == 0 {
        /* Only mciwave, mciseq and mcicda set dwRetSize (since NT). */
        lstrcpynW(
            (*lpParms).lpstrReturn,
            if !str.is_null() { str } else { RUSTCONV_WSTR_96A296D224F2.as_ptr() },
            ((*lpParms).dwRetSize) as i32,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciSet(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_SET_PARMS) -> DWORD {
    let wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_TEST) != 0 {
        return 0;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (dwFlags & MCI_SET_TIME_FORMAT) != 0 {
        let tf: DWORD = (*lpParms).dwTimeFormat;
        if tf == MCI_FORMAT_MILLISECONDS {
            TRACE!("MCI_FORMAT_MILLISECONDS !\n");
            (*wma).dwMciTimeFormat = MCI_FORMAT_MILLISECONDS;
        } else if tf == MCI_FORMAT_FRAMES {
            TRACE!("MCI_FORMAT_FRAMES !\n");
            (*wma).dwMciTimeFormat = MCI_FORMAT_FRAMES;
        } else {
            WARN!("Bad time format %lu!\n", (*lpParms).dwTimeFormat);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            return MCIERR_BAD_TIME_FORMAT;
        }
    }

    if (dwFlags & MCI_SET_DOOR_OPEN) != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_UNSUPPORTED_FUNCTION;
    }
    if (dwFlags & MCI_SET_DOOR_CLOSED) != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_UNSUPPORTED_FUNCTION;
    }

    if (dwFlags & MCI_SET_ON) != 0 {
        let mut szVideo: LPCSTR = b"\0".as_ptr() as LPCSTR;
        let mut szAudio: LPCSTR = b"\0".as_ptr() as LPCSTR;
        let mut szSeek: LPCSTR = b"\0".as_ptr() as LPCSTR;

        if (dwFlags & MCI_SET_VIDEO) != 0 {
            szVideo = b" video\0".as_ptr() as LPCSTR;
            (*wma).dwSet |= 4;
        }
        if (dwFlags & MCI_SET_AUDIO) != 0 {
            let au: DWORD = (*lpParms).dwAudio;
            if au == MCI_SET_AUDIO_ALL {
                szAudio = b" audio all\0".as_ptr() as LPCSTR;
                (*wma).dwSet |= 3;
            } else if au == MCI_SET_AUDIO_LEFT {
                szAudio = b" audio left\0".as_ptr() as LPCSTR;
                (*wma).dwSet |= 1;
            } else if au == MCI_SET_AUDIO_RIGHT {
                szAudio = b" audio right\0".as_ptr() as LPCSTR;
                (*wma).dwSet |= 2;
            } else {
                szAudio = b" audio unknown\0".as_ptr() as LPCSTR;
                WARN!("Unknown audio channel %lu\n", (*lpParms).dwAudio);
            }
        }
        if (dwFlags & MCI_DGV_SET_SEEK_EXACTLY) != 0 {
            szSeek = b" seek_exactly\0".as_ptr() as LPCSTR;
        }
        FIXME!("MCI_SET_ON:%s%s%s\n", szVideo, szAudio, szSeek);
    }

    if (dwFlags & MCI_SET_OFF) != 0 {
        let mut szVideo_0: LPCSTR = b"\0".as_ptr() as LPCSTR;
        let mut szAudio_0: LPCSTR = b"\0".as_ptr() as LPCSTR;
        let mut szSeek_0: LPCSTR = b"\0".as_ptr() as LPCSTR;

        if (dwFlags & MCI_SET_VIDEO) != 0 {
            szVideo_0 = b" video\0".as_ptr() as LPCSTR;
            (*wma).dwSet &= !(4);
        }
        if (dwFlags & MCI_SET_AUDIO) != 0 {
            let au: DWORD = (*lpParms).dwAudio;
            if au == MCI_SET_AUDIO_ALL {
                szAudio_0 = b" audio all\0".as_ptr() as LPCSTR;
                (*wma).dwSet &= !(3);
            } else if au == MCI_SET_AUDIO_LEFT {
                szAudio_0 = b" audio left\0".as_ptr() as LPCSTR;
                (*wma).dwSet &= !(2);
            } else if au == MCI_SET_AUDIO_RIGHT {
                szAudio_0 = b" audio right\0".as_ptr() as LPCSTR;
                (*wma).dwSet &= !(2);
            } else {
                szAudio_0 = b" audio unknown\0".as_ptr() as LPCSTR;
                WARN!("Unknown audio channel %lu\n", (*lpParms).dwAudio);
            }
        }
        if (dwFlags & MCI_DGV_SET_SEEK_EXACTLY) != 0 {
            szSeek_0 = b" seek_exactly\0".as_ptr() as LPCSTR;
        }
        FIXME!("MCI_SET_OFF:%s%s%s\n", szVideo_0, szAudio_0, szSeek_0);
    }

    if (dwFlags & MCI_DGV_SET_FILEFORMAT) != 0 {
        let mut str: LPCSTR = b"save\0".as_ptr() as LPCSTR;
        if (dwFlags & MCI_DGV_SET_STILL) != 0 {
            str = b"capture\0".as_ptr() as LPCSTR;
        }

        let ff: DWORD = (*lpParms).dwFileFormat;
        if ff == MCI_DGV_FF_AVI {
            FIXME!("Setting file format (%s) to 'AVI'\n", str);
        } else if ff == MCI_DGV_FF_AVSS {
            FIXME!("Setting file format (%s) to 'AVSS'\n", str);
        } else if ff == MCI_DGV_FF_DIB {
            FIXME!("Setting file format (%s) to 'DIB'\n", str);
        } else if ff == MCI_DGV_FF_JFIF {
            FIXME!("Setting file format (%s) to 'JFIF'\n", str);
        } else if ff == MCI_DGV_FF_JPEG {
            FIXME!("Setting file format (%s) to 'JPEG'\n", str);
        } else if ff == MCI_DGV_FF_MPEG {
            FIXME!("Setting file format (%s) to 'MPEG'\n", str);
        } else if ff == MCI_DGV_FF_RDIB {
            FIXME!("Setting file format (%s) to 'RLE DIB'\n", str);
        } else if ff == MCI_DGV_FF_RJPEG {
            FIXME!("Setting file format (%s) to 'RJPEG'\n", str);
        } else {
            FIXME!("Setting unknown file format (%s): %ld\n", str, (*lpParms).dwFileFormat);
        }
    }

    if (dwFlags & MCI_DGV_SET_SPEED) != 0 {
        FIXME!("Setting speed to %ld\n", (*lpParms).dwSpeed);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciStatus(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_STATUS_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = MCIAVI_mciGetOpenDev(wDevID);
    let mut ret: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_STATUS_ITEM) == 0 {
        return MCIERR_MISSING_PARAMETER;
    }
    if (dwFlags & MCI_TEST) != 0 {
        return 0;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (dwFlags & MCI_STATUS_ITEM) != 0 {
        let __sw: DWORD = (*lpParms).dwItem;
        if __sw == MCI_STATUS_CURRENT_TRACK {
            (*lpParms).dwReturn = 1 as DWORD_PTR;
        } else if __sw == MCI_STATUS_LENGTH {
            if (*wma).hFile.is_null() {
                (*lpParms).dwReturn = 0 as DWORD_PTR;
                LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                return MCIERR_UNSUPPORTED_FUNCTION;
            }
            // only one track in file is currently handled, so don't take care of MCI_TRACK flag
            (*lpParms).dwReturn = MCIAVI_ConvertFrameToTimeFormat(
                wma,
                (*wma).mah.dwTotalFrames,
                core::ptr::addr_of_mut!(ret),
            ) as DWORD_PTR;
        } else if __sw == MCI_STATUS_MODE {
            (*lpParms).dwReturn =
                MAKEMCIRESOURCE!((*wma).dwStatus, (*wma).dwStatus) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_STATUS_MEDIA_PRESENT {
            TRACE!("MCI_STATUS_MEDIA_PRESENT => TRUE\n");
            (*lpParms).dwReturn = MAKEMCIRESOURCE!(
                TRUE,
                MCI_TRUE,
            ) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_STATUS_NUMBER_OF_TRACKS {
            (*lpParms).dwReturn = 1 as DWORD_PTR;
        } else if __sw == MCI_STATUS_POSITION {
            if (*wma).hFile.is_null() {
                (*lpParms).dwReturn = 0 as DWORD_PTR;
                LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                return MCIERR_UNSUPPORTED_FUNCTION;
            }
            // only one track in file is currently handled, so don't take care of MCI_TRACK flag
            (*lpParms).dwReturn = MCIAVI_ConvertFrameToTimeFormat(
                wma,
                if (dwFlags & MCI_STATUS_START) != 0 {
                    0
                } else {
                    (*wma).dwCurrVideoFrame
                },
                core::ptr::addr_of_mut!(ret),
            ) as DWORD_PTR;
        } else if __sw == MCI_STATUS_READY {
            (*lpParms).dwReturn = (if (*wma).dwStatus == MCI_MODE_NOT_READY {
                MAKEMCIRESOURCE!(FALSE, MCI_FALSE)
            } else {
                MAKEMCIRESOURCE!(TRUE, MCI_TRUE)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_STATUS_TIME_FORMAT {
            (*lpParms).dwReturn = MAKEMCIRESOURCE!(
                (*wma).dwMciTimeFormat,
                (*wma).dwMciTimeFormat + (MCI_FORMAT_RETURN_BASE as u32),
            ) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_DGV_STATUS_AUDIO {
            (*lpParms).dwReturn = (if ((*wma).dwSet & 3) != 0 {
                MAKEMCIRESOURCE!(MCI_ON, MCI_ON_S)
            } else {
                MAKEMCIRESOURCE!(MCI_OFF, MCI_OFF_S)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED | MCI_RESOURCE_DRIVER;
        } else if __sw == MCI_DGV_STATUS_VIDEO {
            (*lpParms).dwReturn = (if ((*wma).dwSet & 4) != 0 {
                MAKEMCIRESOURCE!(MCI_ON, MCI_ON_S)
            } else {
                MAKEMCIRESOURCE!(MCI_OFF, MCI_OFF_S)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED | MCI_RESOURCE_DRIVER;
        } else if __sw == MCI_DGV_STATUS_BITSPERPEL {
            (*lpParms).dwReturn = (*(*wma).inbih).biBitCount as DWORD_PTR;
        } else if __sw == MCI_DGV_STATUS_HPAL {
            (*lpParms).dwReturn = 0 as DWORD_PTR;
        } else if __sw == MCI_DGV_STATUS_HWND {
            (*lpParms).dwReturn = (*wma).hWndPaint as DWORD_PTR;
        } else if __sw == MCI_DGV_STATUS_WINDOW_VISIBLE {
            (*lpParms).dwReturn = (if IsWindowVisible((*wma).hWndPaint) != 0 {
                MAKEMCIRESOURCE!(TRUE, MCI_TRUE)
            } else {
                MAKEMCIRESOURCE!(FALSE, MCI_FALSE)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_DGV_STATUS_WINDOW_MINIMIZED {
            (*lpParms).dwReturn = (if IsIconic((*wma).hWndPaint) != 0 {
                MAKEMCIRESOURCE!(TRUE, MCI_TRUE)
            } else {
                MAKEMCIRESOURCE!(FALSE, MCI_FALSE)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_DGV_STATUS_WINDOW_MAXIMIZED {
            (*lpParms).dwReturn = (if IsZoomed((*wma).hWndPaint) != 0 {
                MAKEMCIRESOURCE!(TRUE, MCI_TRUE)
            } else {
                MAKEMCIRESOURCE!(FALSE, MCI_FALSE)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_DGV_STATUS_SPEED {
            (*lpParms).dwReturn = 1000 as DWORD_PTR;
        } else if __sw == MCI_DGV_STATUS_FRAME_RATE {
            // FIXME: 1000 is a settable speed multiplier
            (*lpParms).dwReturn = MulDiv(
                1000000 as i32,
                1000 as i32,
                (*wma).mah.dwMicroSecPerFrame as i32,
            ) as DWORD_PTR;
        } else if __sw == MCI_DGV_STATUS_FORWARD {
            (*lpParms).dwReturn =
                MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_DGV_STATUS_PAUSE_MODE {
            if (*wma).dwStatus != MCI_MODE_PAUSE {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                return MCIERR_NONAPPLICABLE_FUNCTION;
            }
            (*lpParms).dwReturn =
                MAKEMCIRESOURCE!(MCI_MODE_PLAY, MCI_MODE_PLAY) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if __sw == MCI_DGV_STATUS_AUDIO_STREAM {
            (*lpParms).dwReturn = (*wma).audio_stream_n as DWORD_PTR;
        } else {
            FIXME!("Unknown command %08lX !\n", (*lpParms).dwItem);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            return MCIERR_UNSUPPORTED_FUNCTION;
        }
    }

    if (dwFlags & MCI_NOTIFY) != 0 {
        mciDriverNotify(
            HWND_32!(LOWORD!((*lpParms).dwCallback)),
            wDevID,
            MCI_NOTIFY_SUCCESSFUL,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return ret;
}
