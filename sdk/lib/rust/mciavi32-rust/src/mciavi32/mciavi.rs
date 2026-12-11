use crate::mciavi32::info::MCIAVI_ConvertTimeFormatToFrame;
use crate::mciavi32::info::MCIAVI_mciGetDevCaps;
use crate::mciavi32::info::MCIAVI_mciInfo;
use crate::mciavi32::info::MCIAVI_mciSet;
use crate::mciavi32::info::MCIAVI_mciStatus;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_9F162BF901B0: [u16; 7] = [0x004Du16, 0x0043, 0x0049, 0x0041, 0x0056, 0x0049, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut MCIAVI_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// WINE_DEFAULT_DEBUG_CHANNEL(mciavi): debug-channel macro, no Rust declaration emitted.
// static DWORD MCIAVI_mciStop(UINT, DWORD, LPMCI_GENERIC_PARMS): prototype only, the function is translated separately.
// MCIAVI_hInstance: emitted by the file-scope data pass.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MCIAVI_play_data {
    pub wma: *mut WINE_MCIAVI,
    pub flags: DWORD,
    pub params: MCI_PLAY_PARMS, // FIXME: notify via wma->hCallback like the other MCI drivers
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
            MCIAVI_hInstance = hInstDLL;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn MCIAVI_drvOpen(str: LPCWSTR, modp: LPMCI_OPEN_DRIVER_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    /* session instance */
    if modp.is_null() {
        return 0xFFFFFFFF;
    }

    if MCIAVI_RegisterClass() == 0 {
        return 0;
    }

    wma = calloc(
        1 as size_t,
        core::mem::size_of::<WINE_MCIAVI>() as size_t,
    ) as *mut WINE_MCIAVI;
    if wma.is_null() {
        return 0;
    }

    InitializeCriticalSectionEx(
        &raw mut (*wma).cs,
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*wma).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), "\0").as_ptr() as DWORD_PTR;
    (*wma).hStopEvent = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );
    (*wma).wDevID = (*modp).wDeviceID;
    (*wma).wCommandTable = mciLoadCommandResource(
        MCIAVI_hInstance,
        RUSTCONV_WSTR_9F162BF901B0.as_ptr(),
        0,
    ) as WORD;
    (*wma).dwStatus = MCI_MODE_NOT_READY;
    (*modp).wCustomCommandTable = (*wma).wCommandTable as UINT;
    (*modp).wType = MCI_DEVTYPE_DIGITAL_VIDEO;
    mciSetDriverData((*wma).wDevID as UINT, wma as DWORD_PTR);

    return (*modp).wDeviceID;
}

unsafe extern "C" fn MCIAVI_drvClose(dwDevID: DWORD) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    /* finish all outstanding things */
    MCIAVI_mciClose(dwDevID, MCI_WAIT, core::ptr::null_mut());

    wma = mciGetDriverData(dwDevID) as *mut WINE_MCIAVI;

    if !wma.is_null() {
        MCIAVI_UnregisterClass();

        EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

        mciSetDriverData(dwDevID, 0);
        mciFreeCommandResource(((*wma).wCommandTable) as UINT);

        CloseHandle((*wma).hStopEvent);

        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        (*(*wma).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

        free(wma as *mut core::ffi::c_void);
        return 1;
    }
    return if dwDevID == 0xFFFFFFFF {
        1
    } else {
        0
    };
}

unsafe extern "C" fn MCIAVI_drvConfigure(dwDevID: DWORD) -> DWORD {
    let mut wma: *mut WINE_MCIAVI;

    TRACE!("%04lx\n", dwDevID);

    MCIAVI_mciStop(
        dwDevID as UINT,
        MCI_WAIT as DWORD,
        core::ptr::null_mut::<tagMCI_GENERIC_PARMS>(),
    );

    wma = mciGetDriverData(dwDevID as UINT) as *mut WINE_MCIAVI;

    if !wma.is_null() {
        MessageBoxA(
            0 as HWND,
            b"Sample AVI Wine Driver !\0" as *const u8 as LPCSTR,
            b"MM-Wine Driver\0" as *const u8 as LPCSTR,
            MB_OK as UINT,
        );
        return 1 as DWORD;
    }
    return 0 as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciGetOpenDev(wDevID: UINT) -> *mut WINE_MCIAVI {
    let mut wma: *mut WINE_MCIAVI = mciGetDriverData(wDevID) as *mut WINE_MCIAVI;
    if wma.is_null() || (*wma).nUseCount == 0 {
        WARN!("Invalid wDevID=%u\n", wDevID);
        return core::ptr::null_mut();
    }
    return wma;
}

unsafe extern "C" fn MCIAVI_CleanUp(wma: *mut WINE_MCIAVI) {
    /* to prevent handling in WindowProc */
    (*wma).dwStatus = MCI_MODE_NOT_READY as DWORD;
    if !(*wma).hFile.is_null() {
        mmioClose((*wma).hFile, 0 as UINT);
        (*wma).hFile = core::ptr::null_mut();

        free((*wma).lpFileName as *mut core::ffi::c_void);
        (*wma).lpFileName = core::ptr::null_mut::<WCHAR>();

        DrawDibClose((*wma).hdd);

        free((*wma).lpVideoIndex as *mut core::ffi::c_void);
        (*wma).lpVideoIndex = core::ptr::null_mut::<MMIOPos>();
        free((*wma).lpAudioIndex as *mut core::ffi::c_void);
        (*wma).lpAudioIndex = core::ptr::null_mut::<MMIOPos>();
        if !(*wma).hic.is_null() {
            ICClose((*wma).hic);
        }
        (*wma).hic = core::ptr::null_mut();
        free((*wma).inbih as *mut core::ffi::c_void);
        (*wma).inbih = core::ptr::null_mut::<tagBITMAPINFOHEADER>();
        free((*wma).outbih as *mut core::ffi::c_void);
        (*wma).outbih = core::ptr::null_mut::<tagBITMAPINFOHEADER>();
        free((*wma).indata as *mut core::ffi::c_void);
        (*wma).indata = core::ptr::null_mut::<core::ffi::c_void>() as LPVOID;
        free((*wma).outdata as *mut core::ffi::c_void);
        (*wma).outdata = core::ptr::null_mut::<core::ffi::c_void>() as LPVOID;
        if !(*wma).hbmFrame.is_null() {
            DeleteObject((*wma).hbmFrame as HGDIOBJ);
        }
        (*wma).hbmFrame = core::ptr::null_mut();
        if !(*wma).hWnd.is_null() {
            DestroyWindow((*wma).hWnd);
        }
        (*wma).hWnd = core::ptr::null_mut();

        free((*wma).lpWaveFormat as *mut core::ffi::c_void);
        (*wma).lpWaveFormat = core::ptr::null_mut();

        memset(
            core::ptr::addr_of_mut!((*wma).mah) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<MainAVIHeader>(),
        );
        memset(
            core::ptr::addr_of_mut!((*wma).ash_video) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<AVIStreamHeader>(),
        );
        memset(
            core::ptr::addr_of_mut!((*wma).ash_audio) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<AVIStreamHeader>(),
        );
        (*wma).dwCurrAudioBlock = 0 as DWORD;
        (*wma).dwCurrVideoFrame = (*wma).dwCurrAudioBlock;
        (*wma).dwCachedFrame = (1 as u32).wrapping_neg() as DWORD;
    }
}

unsafe extern "C" fn MCIAVI_mciOpen(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpOpenParms: LPMCI_DGV_OPEN_PARMSW,
) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = ::core::ptr::null_mut::<WINE_MCIAVI>();
    let mut dwRet: LRESULT = 0 as LRESULT;
    if lpOpenParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    wma = mciGetDriverData(wDevID) as *mut WINE_MCIAVI;
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    if (*wma).nUseCount > 0 {
        if (*wma).fShareable != 0 && dwFlags & MCI_OPEN_SHAREABLE as DWORD != 0 {
            (*wma).nUseCount += 1;
        } else {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            return MCIERR_MUST_USE_SHAREABLE as DWORD;
        }
    } else {
        (*wma).nUseCount = 1;
        (*wma).fShareable = (dwFlags & MCI_OPEN_SHAREABLE as DWORD) as BOOL;
    }
    (*wma).dwStatus = MCI_MODE_NOT_READY as DWORD;
    if dwFlags & MCI_OPEN_ELEMENT as DWORD != 0 {
        if dwFlags & MCI_OPEN_ELEMENT_ID as DWORD != 0 {
            /* could it be that (DWORD)lpOpenParms->lpstrElementName
             * contains the hFile value ?
             */
            dwRet = MCIERR_UNRECOGNIZED_COMMAND as LRESULT;
        } else if !(*lpOpenParms).lpstrElementName.is_null()
            && *(*lpOpenParms)
                .lpstrElementName
                .offset(0 as isize) as ::core::ffi::c_int
                != 0
        {
            /* FIXME : what should be done id wma->hFile is already != 0, or the driver is playin' */

            (*wma).lpFileName = wcsdup((*lpOpenParms).lpstrElementName as *const wchar_t) as LPWSTR;
            if *(*lpOpenParms)
                .lpstrElementName
                .offset(0 as isize) as ::core::ffi::c_int
                == '@' as i32
            {
                /* The file name @11223344 encodes an AVIFile handle in decimal notation
                 * in Win3.1 and w2k/NT, but this feature is absent in win95 (KB140750).
                 * wma->hFile = LongToHandle(wcstol(lpOpenParms->lpstrElementName+1, NULL, 10)); */
            }
            (*wma).hFile = mmioOpenW(
                (*lpOpenParms).lpstrElementName,
                ::core::ptr::null_mut(),
                MMIO_ALLOCBUF as DWORD | MMIO_DENYWRITE as DWORD | MMIO_READ as DWORD,
            );
            if (*wma).hFile == 0 as HMMIO {
                WARN!(
                    "can't find file=%s!\n",
                    debugstr_w((*lpOpenParms).lpstrElementName as LPCWSTR)
                );
                dwRet = MCIERR_FILE_NOT_FOUND as LRESULT;
            } else {
                if MCIAVI_GetInfo(wma) == 0 {
                    dwRet = MCIERR_INVALID_FILE as LRESULT;
                } else if MCIAVI_OpenVideo(wma) == 0 {
                    dwRet = MCIERR_CANNOT_LOAD_DRIVER as LRESULT;
                } else if MCIAVI_CreateWindow(wma, dwFlags, lpOpenParms) == 0 {
                    dwRet = MCIERR_CREATEWINDOW as LRESULT;
                }
            }
        } else {
            dwRet = MCIERR_UNSUPPORTED_FUNCTION as LRESULT;
        }
    }
    if dwRet == 0 as LRESULT {
        (*wma).dwStatus = MCI_MODE_STOP as DWORD;
        (*wma).dwMciTimeFormat = MCI_FORMAT_FRAMES as DWORD;
    } else {
        MCIAVI_CleanUp(wma);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    if dwRet == 0 && dwFlags & MCI_NOTIFY as DWORD != 0 {
        mciDriverNotify(
            HWND_32!(LOWORD!((*lpOpenParms).dwCallback)),
            wDevID,
            MCI_NOTIFY_SUCCESSFUL as UINT,
        );
    }
    return dwRet as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn MCIAVI_mciClose(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();
    let mut dwRet: DWORD = 0 as DWORD;

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    MCIAVI_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (*wma).nUseCount == 1 as ::core::ffi::c_int {
        MCIAVI_CleanUp(wma);

        if (dwFlags & (MCI_NOTIFY as DWORD) != 0) && !lpParms.is_null() {
            mciDriverNotify(
                HWND_32!(LOWORD!((*lpParms).dwCallback)),
                wDevID,
                MCI_NOTIFY_SUCCESSFUL as UINT,
            );
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return dwRet;
    }
    (*wma).nUseCount -= 1;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return dwRet;
}

unsafe extern "C" fn currenttime_us() -> f64 {
    let mut lc: LARGE_INTEGER = core::mem::zeroed();
    let mut lf: LARGE_INTEGER = core::mem::zeroed();
    QueryPerformanceCounter(core::ptr::addr_of_mut!(lc));
    QueryPerformanceFrequency(core::ptr::addr_of_mut!(lf));
    return ((lc.QuadPart * 1000000 as LONGLONG) / lf.QuadPart) as f64;
}

unsafe extern "C" fn MCIAVI_player(wma: *mut WINE_MCIAVI, dwFlags: DWORD, lpParms: LPMCI_PLAY_PARMS) -> DWORD {
    let mut dwRet: DWORD = 0;
    let mut waveHdr: LPWAVEHDR = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut nHdr: core::ffi::c_uint = 0;
    let mut numEvents: DWORD = 1;
    let mut events: [HANDLE; 2] = [core::ptr::null_mut::<core::ffi::c_void>(); 2];
    let mut next_frame_us: f64 = 0.0;
    let mut wait_audio: BOOL = (TRUE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    'mci_play_done: {
        if (*wma).dwToVideoFrame <= (*wma).dwCurrVideoFrame {
            dwRet = 0;
            break 'mci_play_done;
        }

        events[0] = (*wma).hStopEvent;
        if !(*wma).lpWaveFormat.is_null() {
            if MCIAVI_OpenAudio(wma, core::ptr::addr_of_mut!(nHdr), core::ptr::addr_of_mut!(waveHdr)) != 0 {
                /* can't play audio */
                free((*wma).lpWaveFormat as *mut core::ffi::c_void);
                (*wma).lpWaveFormat = core::ptr::null_mut();
            } else {
                /* fill the queue with as many wave headers as possible */
                MCIAVI_PlayAudioBlocks(wma, nHdr, waveHdr);
                events[1] = (*wma).hEvent;
                numEvents = 2;
            }
        }

        next_frame_us = currenttime_us();
        while (*wma).dwStatus == MCI_MODE_PLAY {
            let mut hDC: HDC = core::ptr::null_mut();
            let mut tc: f64 = 0.0;
            let mut delta: f64 = 0.0;
            let mut ret: DWORD = 0;

            tc = currenttime_us();

            hDC = if !(*wma).hWndPaint.is_null() {
                GetDC((*wma).hWndPaint)
            } else {
                0 as HDC
            };
            if !hDC.is_null() {
                while next_frame_us <= tc && (*wma).dwCurrVideoFrame < (*wma).dwToVideoFrame {
                    let mut dur: f64 = 0.0;
                    dur = MCIAVI_PaintFrame(wma, hDC);
                    (*wma).dwCurrVideoFrame = (*wma).dwCurrVideoFrame.wrapping_add(1);
                    if dur == 0.0 {
                        break;
                    }
                    next_frame_us += dur;
                }
                ReleaseDC((*wma).hWndPaint, hDC);
            }
            if (*wma).dwCurrVideoFrame >= (*wma).dwToVideoFrame {
                if (dwFlags & MCI_DGV_PLAY_REPEAT) == 0 {
                    break;
                }
                (*wma).dwCurrAudioBlock = 0;
                (*wma).dwCurrVideoFrame = 0;
            }

            if !(*wma).lpWaveFormat.is_null() {
                MCIAVI_PlayAudioBlocks(wma, nHdr, waveHdr);
            }

            tc = currenttime_us();
            if tc < next_frame_us {
                delta = next_frame_us - tc;
            } else {
                delta = 0.0;
            }

            /* check if the playback was cancelled */
            if ((*wma).mci_break.flags & MCI_BREAK_KEY) != 0
                && ((GetAsyncKeyState((*wma).mci_break.parms.nVirtKey) as i32) & 0x8000) != 0
            {
                if ((*wma).mci_break.flags & MCI_BREAK_HWND) == 0
                    || GetForegroundWindow() == (*wma).mci_break.parms.hwndBreak
                {
                    /* we queue audio blocks ahead so ignore them otherwise the audio
                     * will keep playing until the buffer is empty */
                    wait_audio = (FALSE) as BOOL;

                    break;
                }
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            ret = WaitForMultipleObjects(
                numEvents,
                core::ptr::addr_of_mut!(events) as *mut HANDLE,
                (FALSE) as BOOL,
                (delta / 1000.0) as DWORD,
            );
            EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            if ret == WAIT_OBJECT_0 || (*wma).dwStatus != MCI_MODE_PLAY {
                break;
            }
        }

        if !(*wma).lpWaveFormat.is_null() {
            if wait_audio != 0 {
                while ((*wma).dwEventCount) as u32 != nHdr.wrapping_sub(1) {
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                    Sleep(100);
                    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                }
            }

            /* just to get rid of some race conditions between play, stop and pause */
            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            waveOutReset(((*wma).hWave).cast());
            EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

            i = 0;
            while i < nHdr {
                waveOutUnprepareHeader(((*wma).hWave).cast(), waveHdr.offset(i as isize), core::mem::size_of::<WAVEHDR>() as UINT);
                i = i.wrapping_add(1);
            }
        }

        dwRet = 0;

        if !(*wma).lpWaveFormat.is_null() {
            free(waveHdr as *mut core::ffi::c_void);

            if !(*wma).hWave.is_null() {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                waveOutClose(((*wma).hWave).cast());
                EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
                (*wma).hWave = 0 as HANDLE;
            }
            CloseHandle((*wma).hEvent);
        }
    }

    (*wma).dwStatus = MCI_MODE_STOP;

    if (dwFlags & MCI_NOTIFY) != 0 {
        mciDriverNotify(
            HWND_32!(LOWORD!((*lpParms).dwCallback)),
            (*wma).wDevID as UINT,
            MCI_NOTIFY_SUCCESSFUL,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return dwRet;
}

unsafe extern "system" fn MCIAVI_mciPlay_thread(arg: LPVOID) -> DWORD {
    let data: *mut MCIAVI_play_data = arg as *mut MCIAVI_play_data;
    let mut ret: DWORD = 0;
    ret = MCIAVI_player(
        (*data).wma,
        (*data).flags,
        core::ptr::addr_of_mut!((*data).params),
    );
    free(data as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn MCIAVI_mciPlay_async(
    mut wma: *mut WINE_MCIAVI,
    mut dwFlags: DWORD,
    mut lpParams: LPMCI_PLAY_PARMS,
) -> DWORD {
    let mut handle: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut data: *mut MCIAVI_play_data =
        malloc(core::mem::size_of::<MCIAVI_play_data>() as size_t) as *mut MCIAVI_play_data;

    if data.is_null() {
        return MCIERR_OUT_OF_MEMORY as DWORD;
    }

    (*data).wma = wma;
    (*data).flags = dwFlags;
    if (dwFlags & (MCI_NOTIFY as DWORD)) != 0 {
        (*data).params.dwCallback = (*lpParams).dwCallback;
    }

    handle = CreateThread(
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        0 as DWORD,
        Some(MCIAVI_mciPlay_thread),
        data as PVOID,
        0 as DWORD,
        core::ptr::null_mut::<DWORD>(),
    );
    if handle.is_null() {
        WARN!("Couldn't create thread for async play, playing synchronously\n");
        return MCIAVI_mciPlay_thread((data).cast()) as DWORD;
    }
    SetThreadPriority(handle, THREAD_PRIORITY_TIME_CRITICAL as i32);
    CloseHandle(handle);
    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciPlay(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_PLAY_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();
    let mut dwRet: DWORD = 0;
    let mut dwFromFrame: DWORD = 0;
    let mut dwToFrame: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if dwFlags & (MCI_DGV_PLAY_REVERSE as DWORD) != 0 {
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if dwFlags & (MCI_TEST as DWORD) != 0 {
        return 0 as DWORD;
    }

    if dwFlags & ((MCI_MCIAVI_PLAY_WINDOW | MCI_MCIAVI_PLAY_FULLBY2) as DWORD) != 0 {
        FIXME!("Unsupported flag %08lx\n", dwFlags);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if (*wma).hFile.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_FILE_NOT_FOUND as DWORD;
    }
    if (*wma).hWndPaint.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_NO_WINDOW as DWORD;
    }

    dwFromFrame = (*wma).dwCurrVideoFrame;
    dwToFrame = (*wma).dwPlayableVideoFrames;

    if dwFlags & (MCI_FROM as DWORD) != 0 {
        dwFromFrame = MCIAVI_ConvertTimeFormatToFrame(wma, (*lpParms).dwFrom);
    }
    if dwFlags & (MCI_TO as DWORD) != 0 {
        dwToFrame = MCIAVI_ConvertTimeFormatToFrame(wma, (*lpParms).dwTo);
    }
    if dwToFrame > (*wma).dwPlayableVideoFrames {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return MCIERR_OUTOFRANGE as DWORD;
    }

    (*wma).dwCurrVideoFrame = dwFromFrame;
    (*wma).dwToVideoFrame = dwToFrame;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if dwFlags & (MCI_MCIAVI_PLAY_FULLSCREEN as DWORD) != 0 {
        let mon: HMONITOR = MonitorFromWindow((*wma).hWndPaint, MONITOR_DEFAULTTONEAREST as DWORD);
        let mut mi: MONITORINFO = core::mem::zeroed();
        mi.cbSize = core::mem::size_of::<MONITORINFO>() as DWORD;
        GetMonitorInfoA(mon, core::ptr::addr_of_mut!(mi));
        (*wma).hWndPaint = CreateWindowA!(
            b"STATIC\0".as_ptr() as *const i8,
            core::ptr::null(),
            (WS_POPUP | WS_VISIBLE) as DWORD,
            mi.rcMonitor.left,
            mi.rcMonitor.top,
            mi.rcMonitor.right - mi.rcMonitor.left,
            mi.rcMonitor.bottom - mi.rcMonitor.top,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0 as *mut core::ffi::c_void,
        );
    }
    /* if not fullscreen ensure the window is visible */
    else if (GetWindowLongW((*wma).hWndPaint, GWL_STYLE as i32) & (WS_VISIBLE as i32)) == 0 {
        ShowWindow((*wma).hWndPaint, SW_SHOWNA as i32);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    /* if already playing exit */
    if (*wma).dwStatus == MCI_MODE_PLAY as DWORD {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        return 0 as DWORD;
    }

    (*wma).dwStatus = MCI_MODE_PLAY as DWORD;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    if dwFlags & (MCI_WAIT as DWORD) != 0 {
        return MCIAVI_player(wma, dwFlags, lpParms);
    }

    dwRet = MCIAVI_mciPlay_async(wma, dwFlags, lpParms);

    if dwRet != 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        (*wma).dwStatus = MCI_MODE_STOP as DWORD;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    }
    return dwRet;
}

unsafe extern "C" fn MCIAVI_mciStop(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();
    let mut dwRet: DWORD = 0;

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_TEST) != 0 {
        return 0;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    let st: DWORD = (*wma).dwStatus;
    let mut at: u8 = if st == MCI_MODE_PLAY || st == MCI_MODE_RECORD {
        0
    } else if st == MCI_MODE_PAUSE {
        1
    } else if st == MCI_MODE_NOT_READY {
        3
    } else {
        2
    };

    if at == 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        SetEvent((*wma).hStopEvent);
        EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        at = 1;
    }
    if at == 1 {
        /* Since our wave notification callback takes the lock,
         * we must release it before resetting the device */
        LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        dwRet = waveOutReset((*wma).hWave as HWAVEOUT) as DWORD;
        EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
        at = 2;
    }
    if at == 2 {
        /* one more chance for an async thread to finish */
        loop {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            Sleep(10);
            EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
            if !((*wma).dwStatus != MCI_MODE_STOP) {
                break;
            }
        }
    }

    if (dwFlags & MCI_NOTIFY) != 0 && !lpParms.is_null() {
        mciDriverNotify(
            HWND_32!(LOWORD!((*lpParms).dwCallback)),
            wDevID,
            MCI_NOTIFY_SUCCESSFUL,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return dwRet;
}

unsafe extern "C" fn MCIAVI_mciPause(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_GENERIC_PARMS,
) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = ::core::ptr::null_mut::<WINE_MCIAVI>();
    WINE_TRACE!("(%04x, %08lX, %p)\n", wDevID, dwFlags, lpParms);

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (dwFlags & MCI_TEST as DWORD) != 0 {
        return 0 as DWORD;
    }

    EnterCriticalSection(&raw mut (*wma).cs);

    if (*wma).dwStatus == MCI_MODE_PLAY as DWORD {
        (*wma).dwStatus = MCI_MODE_PAUSE as DWORD;
    }

    if !(*wma).lpWaveFormat.is_null() {
        LeaveCriticalSection(&raw mut (*wma).cs);
        return waveOutPause(((*wma).hWave).cast()) as DWORD;
    }

    LeaveCriticalSection(&raw mut (*wma).cs);
    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciResume(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = ::core::ptr::null_mut::<WINE_MCIAVI>();
    WINE_TRACE!("(%04x, %08lX, %p)\n", wDevID, dwFlags, lpParms);
    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if dwFlags & MCI_TEST as DWORD != 0 {
        return 0 as DWORD;
    }
    EnterCriticalSection(&raw mut (*wma).cs);
    if (*wma).dwStatus == MCI_MODE_PAUSE as DWORD {
        (*wma).dwStatus = MCI_MODE_PLAY as DWORD;
    }
    if !(*wma).lpWaveFormat.is_null() {
        LeaveCriticalSection(&raw mut (*wma).cs);
        return waveOutRestart((*wma).hWave as HWAVEOUT) as DWORD;
    }
    LeaveCriticalSection(&raw mut (*wma).cs);
    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciSeek(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_SEEK_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();
    let mut position: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    position = dwFlags & (MCI_SEEK_TO_START as DWORD | MCI_SEEK_TO_END as DWORD | MCI_TO as DWORD);
    if position == 0 {
        return MCIERR_MISSING_PARAMETER as DWORD;
    }
    if position & position.wrapping_sub(1 as DWORD) != 0 {
        return MCIERR_FLAGS_NOT_COMPATIBLE as DWORD;
    }

    if dwFlags & MCI_TO as DWORD != 0 {
        position = MCIAVI_ConvertTimeFormatToFrame(wma, (*lpParms).dwTo);
        if position > (*wma).dwPlayableVideoFrames {
            return MCIERR_OUTOFRANGE as DWORD;
        }
    } else if dwFlags & MCI_SEEK_TO_START as DWORD != 0 {
        position = 0 as DWORD;
    } else {
        position = (*wma).dwPlayableVideoFrames;
    }
    if dwFlags & MCI_TEST as DWORD != 0 {
        return 0 as DWORD;
    }

    MCIAVI_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    (*wma).dwCurrVideoFrame = position;

    if dwFlags & MCI_NOTIFY as DWORD != 0 {
        mciDriverNotify(
            HWND_32!(LOWORD!((*lpParms).dwCallback)),
            wDevID,
            MCI_NOTIFY_SUCCESSFUL as UINT,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciLoad(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_DGV_LOAD_PARMSW,
) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut::<WINE_MCIAVI>();
    WINE_FIXME!("(%04x, %08lx, %p) : stub\n", wDevID, dwFlags, lpParms);
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    return MCIERR_UNSUPPORTED_FUNCTION as DWORD; /* like w2k */
}

unsafe extern "C" fn MCIAVI_mciRealize(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = ::core::ptr::null_mut::<WINE_MCIAVI>();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (dwFlags & (MCI_TEST as DWORD)) != 0 {
        return 0 as DWORD;
    }

    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciUpdate(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_UPDATE_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    EnterCriticalSection(&raw mut (*wma).cs);

    if dwFlags & MCI_DGV_UPDATE_HDC != 0 {
        MCIAVI_PaintFrame(wma, (*lpParms).hDC);
    }

    LeaveCriticalSection(&raw mut (*wma).cs);

    return 0;
}

unsafe extern "C" fn MCIAVI_mciStep(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_DGV_STEP_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();
    let mut position: DWORD;
    let mut delta: core::ffi::c_int = 1;

    TRACE!("(%04x, %08lx, %p)\n", wDevID, dwFlags, lpParms);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if (dwFlags & MCI_DGV_STEP_FRAMES as DWORD) != 0 {
        delta = (*lpParms).dwFrames as core::ffi::c_int;
    }
    if (dwFlags & MCI_DGV_STEP_REVERSE as DWORD) != 0 {
        delta = -delta;
    }
    position = (*wma).dwCurrVideoFrame.wrapping_add(delta as DWORD);
    if position > (*wma).dwPlayableVideoFrames {
        return MCIERR_OUTOFRANGE;
    }
    if (dwFlags & MCI_TEST as DWORD) != 0 {
        return 0;
    }

    MCIAVI_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    (*wma).dwCurrVideoFrame = position;

    TRACE!("Stepping to frame=%lu\n", (*wma).dwCurrVideoFrame);

    if (dwFlags & MCI_NOTIFY as DWORD) != 0 {
        mciDriverNotify(
            HWND_32!(LOWORD!((*lpParms).dwCallback)),
            wDevID,
            MCI_NOTIFY_SUCCESSFUL as UINT,
        );
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));
    return 0;
}

unsafe extern "C" fn MCIAVI_mciCue(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_CUE_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (dwFlags & (MCI_DGV_CUE_INPUT as DWORD)) != 0 {
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if (dwFlags & (MCI_TEST as DWORD)) != 0 {
        return 0 as DWORD;
    }

    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciBreak(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_BREAK_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    (*wma).mci_break.flags = dwFlags;
    (*wma).mci_break.parms = *lpParms;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*wma).cs));

    return 0;
}

unsafe extern "C" fn MCIAVI_mciSetAudio(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_DGV_SETAUDIO_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut::<WINE_MCIAVI>();
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    WINE_FIXME!("(%04x, %08lx, %p) Item %04lx: stub\n", wDevID, dwFlags, lpParms, if dwFlags & 0x800000 as DWORD != 0 { (*lpParms).dwItem } else { 0 as DWORD });
    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciSignal(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_DGV_SIGNAL_PARMS,
) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    return 0;
}

unsafe extern "C" fn MCIAVI_mciSetVideo(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_SETVIDEO_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    return 0 as DWORD;
}

unsafe extern "C" fn MCIAVI_mciConfigure(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIAVI = core::ptr::null_mut();

    FIXME!("(%04x, %08lx, %p) : stub\n", wDevID, dwFlags, lpParms);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIAVI_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_TEST) != 0 {
        return 0;
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn MCIAVI_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    if wMsg == DRV_LOAD {
        return 1;
    } else if wMsg == DRV_FREE {
        return 1;
    } else if wMsg == DRV_OPEN {
        return MCIAVI_drvOpen(dwParam1 as LPCWSTR, dwParam2 as LPMCI_OPEN_DRIVER_PARMSW) as LRESULT;
    } else if wMsg == DRV_CLOSE {
        return MCIAVI_drvClose(dwDevID as DWORD) as LRESULT;
    } else if wMsg == DRV_ENABLE {
        return 1;
    } else if wMsg == DRV_DISABLE {
        return 1;
    } else if wMsg == DRV_QUERYCONFIGURE {
        return 1;
    } else if wMsg == DRV_CONFIGURE {
        return MCIAVI_drvConfigure(dwDevID as DWORD) as LRESULT;
    } else if wMsg == DRV_INSTALL {
        return (DRVCNF_RESTART) as LRESULT;
    } else if wMsg == DRV_REMOVE {
        return (DRVCNF_RESTART) as LRESULT;
    }

    /* session instance */
    if dwDevID == 0xFFFFFFFF {
        return 1;
    }

    'sw: {
        if wMsg == MCI_OPEN_DRIVER {
            return MCIAVI_mciOpen(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_OPEN_PARMSW) as LRESULT;
        } else if wMsg == MCI_CLOSE_DRIVER {
            return MCIAVI_mciClose(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        } else if wMsg == MCI_PLAY {
            return MCIAVI_mciPlay(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_PLAY_PARMS) as LRESULT;
        } else if wMsg == MCI_STOP {
            return MCIAVI_mciStop(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        } else if wMsg == MCI_SET {
            return MCIAVI_mciSet(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_SET_PARMS) as LRESULT;
        } else if wMsg == MCI_PAUSE {
            return MCIAVI_mciPause(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        } else if wMsg == MCI_RESUME {
            return MCIAVI_mciResume(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        } else if wMsg == MCI_STATUS {
            return MCIAVI_mciStatus(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_STATUS_PARMSW) as LRESULT;
        } else if wMsg == MCI_GETDEVCAPS {
            return MCIAVI_mciGetDevCaps(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GETDEVCAPS_PARMS) as LRESULT;
        } else if wMsg == MCI_INFO {
            return MCIAVI_mciInfo(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_INFO_PARMSW) as LRESULT;
        } else if wMsg == MCI_SEEK {
            return MCIAVI_mciSeek(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_SEEK_PARMS) as LRESULT;
        } else if wMsg == MCI_PUT {
            return MCIAVI_mciPut(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_PUT_PARMS) as LRESULT;
        } else if wMsg == MCI_WINDOW {
            return MCIAVI_mciWindow(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_WINDOW_PARMSW) as LRESULT;
        } else if wMsg == MCI_LOAD {
            return MCIAVI_mciLoad(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_LOAD_PARMSW) as LRESULT;
        } else if wMsg == MCI_REALIZE {
            return MCIAVI_mciRealize(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        } else if wMsg == MCI_UPDATE {
            return MCIAVI_mciUpdate(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_UPDATE_PARMS) as LRESULT;
        } else if wMsg == MCI_WHERE {
            return MCIAVI_mciWhere(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_RECT_PARMS) as LRESULT;
        } else if wMsg == MCI_STEP {
            return MCIAVI_mciStep(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_STEP_PARMS) as LRESULT;
        } else if wMsg == MCI_CUE {
            return MCIAVI_mciCue(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_CUE_PARMS) as LRESULT;
        } else if wMsg == MCI_BREAK {
            return MCIAVI_mciBreak(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_BREAK_PARMS) as LRESULT;
        } else if wMsg == MCI_SETAUDIO {
            return MCIAVI_mciSetAudio(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_SETAUDIO_PARMSW) as LRESULT;
        } else if wMsg == MCI_SIGNAL {
            return MCIAVI_mciSignal(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_SIGNAL_PARMS) as LRESULT;
        } else if wMsg == MCI_SETVIDEO {
            return MCIAVI_mciSetVideo(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_SETVIDEO_PARMSW) as LRESULT;
        } else if wMsg == MCI_CONFIGURE {
            return MCIAVI_mciConfigure(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        } else if wMsg == MCI_CAPTURE
            || wMsg == MCI_COPY
            || wMsg == MCI_CUT
            || wMsg == MCI_DELETE
            || wMsg == MCI_FREEZE
            || wMsg == MCI_LIST
            || wMsg == MCI_MONITOR
            || wMsg == MCI_PASTE
            || wMsg == MCI_QUALITY
            || wMsg == MCI_RECORD
            || wMsg == MCI_RESERVE
            || wMsg == MCI_RESTORE
            || wMsg == MCI_SAVE
            || wMsg == MCI_UNDO
            || wMsg == MCI_UNFREEZE
        {
            TRACE!("Unsupported function [0x%x] flags=%08Ix\n", wMsg, dwParam1);
            return (MCIERR_UNSUPPORTED_FUNCTION) as LRESULT;
        } else if wMsg == MCI_SPIN || wMsg == MCI_ESCAPE {
            WARN!("Unsupported command [0x%x] %08Ix\n", wMsg, dwParam1);
            break 'sw;
        } else if wMsg == MCI_OPEN || wMsg == MCI_CLOSE {
            FIXME!("Shouldn't receive a MCI_OPEN or CLOSE message\n");
            break 'sw;
        } else {
            TRACE!("Sending msg [%u] to default driver proc\n", wMsg);
            return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2);
        }
    }
    return (MCIERR_UNRECOGNIZED_COMMAND) as LRESULT;
}
