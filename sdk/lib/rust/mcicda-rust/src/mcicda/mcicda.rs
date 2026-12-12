// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_F3C6A8F2AC47: [u16; 4] = [0x0025u16, 0x006C, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_FB51B796DAB2: [u16; 16] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0027, 0x0073, 0x0020, 0x0061, 0x0075, 0x0064,
    0x0069, 0x006F, 0x0020, 0x0043, 0x0044, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut pDirectSoundCreate: LPDIRECTSOUNDCREATE = None;

pub const CDFRAMES_PERSEC: i32 = 75;

pub const CDFRAMES_PERMIN: i32 = CDFRAMES_PERSEC * 60;

pub const RAW_SECTOR_SIZE: u32 = 2352;

pub const CDDA_FRAG_SIZE: u32 = 32768;

pub const CDDA_FRAG_COUNT: u32 = 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WINE_MCICDAUDIO {
    pub wDevID: UINT,
    pub nUseCount: i32,
    pub fShareable: BOOL,
    pub wNotifyDeviceID: MCIDEVICEID,
    pub hCallback: HANDLE,
    pub dwTimeFormat: DWORD,
    pub handle: HANDLE,

    pub hThread: HANDLE,
    pub stopEvent: HANDLE,
    pub start: DWORD,
    pub end: DWORD,

    pub dsObj: *mut IDirectSound,
    pub dsBuf: *mut IDirectSoundBuffer,

    pub cs: CRITICAL_SECTION,
}
pub type PWINE_MCICDAUDIO = *mut WINE_MCICDAUDIO;

pub type LPDIRECTSOUNDCREATE =
    Option<unsafe extern "system" fn(LPCGUID, *mut LPDIRECTSOUND, LPUNKNOWN) -> HRESULT>;

// static DWORD MCICDA_Stop(UINT wDevID, DWORD dwFlags, LPMCI_GENERIC_PARMS lpParms);
// (forward prototype only; the definition is emitted with its function body)

unsafe extern "C" fn device_io(dev: HANDLE, code: DWORD, inbuffer: *mut core::ffi::c_void, insize: DWORD, outbuffer: *mut core::ffi::c_void, outsize: DWORD, retsize: *mut DWORD, overlapped: *mut OVERLAPPED) -> BOOL {
    let mut str: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
    let ret: BOOL = DeviceIoControl(dev, code, inbuffer as LPVOID, insize, outbuffer as LPVOID, outsize, retsize as LPDWORD, overlapped as LPOVERLAPPED);
    match code {
        147518 => {
            str = IOCTL_CDROM_RAW_READ as *const u8 as *const core::ffi::c_char;
        }
        147456 => {
            str = IOCTL_CDROM_READ_TOC as *const u8 as *const core::ffi::c_char;
        }
        147500 => {
            str = IOCTL_CDROM_READ_Q_CHANNEL as *const u8 as *const core::ffi::c_char;
        }
        147460 => {
            str = IOCTL_CDROM_SEEK_AUDIO_MSF as *const u8 as *const core::ffi::c_char;
        }
        147480 => {
            str = IOCTL_CDROM_PLAY_AUDIO_MSF as *const u8 as *const core::ffi::c_char;
        }
        147464 => {
            str = IOCTL_CDROM_STOP_AUDIO as *const u8 as *const core::ffi::c_char;
        }
        147468 => {
            str = IOCTL_CDROM_PAUSE_AUDIO as *const u8 as *const core::ffi::c_char;
        }
        147472 => {
            str = IOCTL_CDROM_RESUME_AUDIO as *const u8 as *const core::ffi::c_char;
        }
        2967560 => {
            str = IOCTL_STORAGE_EJECT_MEDIA as *const u8 as *const core::ffi::c_char;
        }
        2967564 => {
            str = IOCTL_STORAGE_LOAD_MEDIA as *const u8 as *const core::ffi::c_char;
        }
        _ => {
            str = wine_dbg_sprintf(b"UNKNOWN (0x%lx)\0" as *const u8 as *const core::ffi::c_char, code);
        }
    }
    TRACE!("Device %p, Code %s -> Return %d, Bytes %lu\n", dev, str, ret, *retsize);
    return ret;
}

unsafe extern "system" fn MCICDA_playLoop(ptr: *mut ::core::ffi::c_void) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = ptr as *mut WINE_MCICDAUDIO;
    let mut lastPos: DWORD;
    let mut curPos: DWORD;
    let mut endPos: DWORD;
    let mut br: DWORD = 0;
    let mut cdData: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut lockLen: DWORD = 0;
    let mut fragLen: DWORD;
    let mut caps: DSBCAPS = core::mem::zeroed();
    let mut rdInfo: RAW_READ_INFO = core::mem::zeroed();
    let mut hr: HRESULT = (DS_OK) as HRESULT;

    memset(
        core::ptr::addr_of_mut!(caps) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<DSBCAPS>() as usize,
    );
    caps.dwSize = core::mem::size_of::<DSBCAPS>() as DWORD;
    hr = IDirectSoundBuffer_GetCaps((*wmcda).dsBuf, core::ptr::addr_of_mut!(caps));

    fragLen = caps.dwBufferBytes / CDDA_FRAG_COUNT;
    lastPos = 0;
    curPos = lastPos;
    endPos = !0;
    while hr >= 0
        && endPos != lastPos
        && WaitForSingleObject((*wmcda).stopEvent, 0) != WAIT_OBJECT_0
    {
        hr = IDirectSoundBuffer_GetCurrentPosition(
            (*wmcda).dsBuf,
            core::ptr::addr_of_mut!(curPos),
            core::ptr::null_mut(),
        );
        if curPos
            .wrapping_sub(lastPos)
            .wrapping_add(caps.dwBufferBytes)
            .wrapping_rem(caps.dwBufferBytes)
            < fragLen
        {
            Sleep(1);
            continue;
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*wmcda).cs));
        rdInfo.DiskOffset.QuadPart = ((*wmcda).start << 11) as LONGLONG;
        rdInfo.SectorCount = min!(
            fragLen / RAW_SECTOR_SIZE,
            (*wmcda).end.wrapping_sub((*wmcda).start),
        );
        rdInfo.TrackMode = CDDA;

        hr = IDirectSoundBuffer_Lock(
            (*wmcda).dsBuf,
            lastPos,
            fragLen,
            core::ptr::addr_of_mut!(cdData),
            core::ptr::addr_of_mut!(lockLen),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        );
        if hr == DSERR_BUFFERLOST {
            if (IDirectSoundBuffer_Restore((*wmcda).dsBuf)) < 0
                || (IDirectSoundBuffer_Play(
                    (*wmcda).dsBuf,
                    0,
                    0,
                    DSBPLAY_LOOPING,
                )) < 0
            {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*wmcda).cs));
                break;
            }
            hr = IDirectSoundBuffer_Lock(
                (*wmcda).dsBuf,
                lastPos,
                fragLen,
                core::ptr::addr_of_mut!(cdData),
                core::ptr::addr_of_mut!(lockLen),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0,
            );
        }

        if hr >= 0 {
            if rdInfo.SectorCount > 0 {
                if device_io(
                    (*wmcda).handle,
                    (IOCTL_CDROM_RAW_READ) as DWORD,
                    core::ptr::addr_of_mut!(rdInfo) as *mut ::core::ffi::c_void,
                    core::mem::size_of::<RAW_READ_INFO>() as DWORD,
                    cdData,
                    lockLen,
                    core::ptr::addr_of_mut!(br),
                    core::ptr::null_mut(),
                ) == 0
                {
                    WARN!(
                        "CD read failed at sector %ld: 0x%lx\n",
                        (*wmcda).start,
                        GetLastError()
                    );
                }
            }
            if rdInfo.SectorCount.wrapping_mul(RAW_SECTOR_SIZE) < lockLen {
                if endPos == !0 {
                    endPos = lastPos;
                }
                memset(
                    (cdData as *mut BYTE).add(
                        rdInfo.SectorCount.wrapping_mul(RAW_SECTOR_SIZE) as usize,
                    ) as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    (lockLen as ULONG)
                        .wrapping_sub(rdInfo.SectorCount.wrapping_mul(RAW_SECTOR_SIZE))
                        as usize,
                );
            }
            hr = IDirectSoundBuffer_Unlock(
                (*wmcda).dsBuf,
                cdData,
                lockLen,
                core::ptr::null_mut(),
                0,
            );
        }

        lastPos = lastPos.wrapping_add(fragLen);
        lastPos = lastPos.wrapping_rem(caps.dwBufferBytes);
        (*wmcda).start = (*wmcda).start.wrapping_add(rdInfo.SectorCount);

        LeaveCriticalSection(core::ptr::addr_of_mut!((*wmcda).cs));
    }
    IDirectSoundBuffer_Stop((*wmcda).dsBuf);
    SetEvent((*wmcda).stopEvent);

    /* A design bug in native: the independent CD player called by the
     * MCI has no means to signal end of playing, therefore the MCI
     * notification is left hanging.  MCI_NOTIFY_SUPERSEDED will be
     * signaled by the next command that has MCI_NOTIFY set (or
     * MCI_NOTIFY_ABORTED for MCI_PLAY). */

    return 0;
}

unsafe extern "C" fn MCICDA_drvOpen(mut str: LPCWSTR, mut modp: LPMCI_OPEN_DRIVER_PARMSW) -> DWORD {
    static mut dsHandle: HMODULE = core::ptr::null_mut();
    let mut wmcda: *mut WINE_MCICDAUDIO = core::ptr::null_mut();

    if modp.is_null() {
        return 0xFFFFFFFF as DWORD;
    }

    wmcda = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<WINE_MCICDAUDIO>() as SIZE_T,
    ) as *mut WINE_MCICDAUDIO;

    if wmcda.is_null() {
        return 0 as DWORD;
    }

    if dsHandle.is_null() {
        dsHandle = LoadLibraryA(b"dsound.dll\0" as *const u8 as LPCSTR) as HMODULE;
        if !dsHandle.is_null() {
            pDirectSoundCreate = core::mem::transmute::<FARPROC, LPDIRECTSOUNDCREATE>(
                GetProcAddress(
                    dsHandle as HINSTANCE,
                    b"DirectSoundCreate\0" as *const u8 as LPCSTR,
                ),
            );
        }
    }

    (*wmcda).wDevID = (*modp).wDeviceID;
    mciSetDriverData((*wmcda).wDevID, wmcda as DWORD_PTR);
    (*modp).wCustomCommandTable = MCI_NO_COMMAND_TABLE as UINT;
    (*modp).wType = MCI_DEVTYPE_CD_AUDIO as UINT;
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*wmcda).cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*wmcda).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": WINE_MCICDAUDIO.cs\0").as_ptr() as DWORD_PTR;
    return (*modp).wDeviceID as DWORD;
}

unsafe extern "C" fn MCICDA_drvClose(dwDevID: DWORD) -> DWORD {
    let wmcda: *mut WINE_MCICDAUDIO = mciGetDriverData(dwDevID as UINT) as *mut WINE_MCICDAUDIO;

    if !wmcda.is_null() {
        (*(*wmcda).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(&raw mut (*wmcda).cs);
        HeapFree(GetProcessHeap(), 0 as DWORD, wmcda as PVOID);
        mciSetDriverData(dwDevID as UINT, 0 as DWORD_PTR);
    }
    return (if dwDevID == 0xFFFFFFFF {
        1
    } else {
        0
    }) as DWORD;
}

unsafe extern "C" fn MCICDA_GetOpenDrv(wDevID: UINT) -> *mut WINE_MCICDAUDIO {
    let mut wmcda: *mut WINE_MCICDAUDIO = mciGetDriverData(wDevID) as *mut WINE_MCICDAUDIO;

    if wmcda.is_null() || (*wmcda).nUseCount == 0 {
        WARN!("Invalid wDevID=%u\n", wDevID);
        return core::ptr::null_mut();
    }
    return wmcda;
}

unsafe extern "C" fn MCICDA_Notify(hWndCallBack: DWORD_PTR, wmcda: *mut WINE_MCICDAUDIO, wStatus: UINT) {
    let wDevID: MCIDEVICEID = (*wmcda).wNotifyDeviceID;
    let old: HANDLE = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*wmcda).hCallback) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
    ) as HANDLE;
    if !old.is_null() {
        mciDriverNotify((old).cast(), wDevID as UINT, MCI_NOTIFY_SUPERSEDED as UINT);
    }
    mciDriverNotify(HWND_32!(LOWORD!(hWndCallBack)), wDevID as UINT, wStatus);
}

unsafe extern "C" fn MCICDA_ReadTOC(wmcda: *mut WINE_MCICDAUDIO, toc: *mut CDROM_TOC, br: *mut DWORD) -> BOOL {
    if device_io(
        (*wmcda).handle,
        IOCTL_CDROM_READ_TOC as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        toc as *mut core::ffi::c_void,
        core::mem::size_of::<CDROM_TOC>() as DWORD,
        br,
        core::ptr::null_mut(),
    ) == 0
    {
        WARN!("error reading TOC !\n");
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn MCICDA_GetStatus(wmcda: *mut WINE_MCICDAUDIO) -> DWORD {
    let mut fmt: CDROM_SUB_Q_DATA_FORMAT = core::mem::zeroed();
    let mut data: SUB_Q_CHANNEL_DATA = core::mem::zeroed();
    let mut br: DWORD = 0;
    let mut mode: DWORD = MCI_MODE_NOT_READY;

    fmt.Format = (IOCTL_CDROM_CURRENT_POSITION as u8);
    if (*wmcda).hThread != core::ptr::null_mut() {
        let mut status: DWORD = 0;
        let mut hr: HRESULT;

        hr = IDirectSoundBuffer_GetStatus((*wmcda).dsBuf, core::ptr::addr_of_mut!(status));
        if hr >= 0 {
            if (status & DSBSTATUS_PLAYING) == 0 {
                if WaitForSingleObject((*wmcda).stopEvent, 0) == WAIT_OBJECT_0 {
                    mode = MCI_MODE_STOP;
                } else {
                    mode = MCI_MODE_PAUSE;
                }
            } else {
                mode = MCI_MODE_PLAY;
            }
        }
    } else if device_io(
        (*wmcda).handle,
        (IOCTL_CDROM_READ_Q_CHANNEL) as DWORD,
        core::ptr::addr_of_mut!(fmt) as *mut core::ffi::c_void,
        core::mem::size_of::<CDROM_SUB_Q_DATA_FORMAT>() as DWORD,
        core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
        core::mem::size_of::<SUB_Q_CHANNEL_DATA>() as DWORD,
        core::ptr::addr_of_mut!(br),
        core::ptr::null_mut::<OVERLAPPED>(),
    ) == 0
    {
        if GetLastError() == ERROR_NOT_READY {
            mode = MCI_MODE_OPEN;
        }
    } else {
        match (data.CurrentPosition.Header.AudioStatus) as u32 {
            AUDIO_STATUS_IN_PROGRESS => {
                mode = MCI_MODE_PLAY;
            }
            AUDIO_STATUS_PAUSED => {
                mode = MCI_MODE_PAUSE;
            }
            AUDIO_STATUS_NO_STATUS | AUDIO_STATUS_PLAY_COMPLETE => {
                mode = MCI_MODE_STOP;
            }
            AUDIO_STATUS_PLAY_ERROR | AUDIO_STATUS_NOT_SUPPORTED | _ => {}
        }
    }
    return mode;
}

unsafe extern "C" fn MCICDA_GetError(mut wmcda: *mut WINE_MCICDAUDIO) -> ::core::ffi::c_int {
    match GetLastError() {
        ERROR_NOT_READY => return (MCIERR_DEVICE_NOT_READY as i32),
        ERROR_NOT_SUPPORTED | ERROR_IO_DEVICE => return (MCIERR_HARDWARE as i32),
        _ => {
            WINE_FIXME!("Unknown mode %lu\n", GetLastError());
        }
    }
    return (MCIERR_DRIVER_INTERNAL as i32);
}

unsafe extern "C" fn MCICDA_CalcFrame(mut wmcda: *mut WINE_MCICDAUDIO, mut dwTime: DWORD) -> DWORD {
    let mut dwFrame: DWORD = 0;
    let mut wTrack: UINT;
    let mut toc: CDROM_TOC = core::mem::zeroed();
    let mut br: DWORD = 0;
    let mut addr: *mut BYTE;

    match (*wmcda).dwTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            dwFrame = dwTime
                .wrapping_sub(1 as DWORD)
                .wrapping_mul(CDFRAMES_PERSEC as DWORD)
                .wrapping_add(500 as DWORD)
                .wrapping_div(1000 as DWORD);
        }
        MCI_FORMAT_MSF => {
            TRACE!(
                "MSF %02u:%02u:%02u\n",
                MCI_MSF_MINUTE!(dwTime),
                MCI_MSF_SECOND!(dwTime),
                MCI_MSF_FRAME!(dwTime)
            );
            dwFrame = dwFrame.wrapping_add(
                (75u32 * 60u32).wrapping_mul(MCI_MSF_MINUTE!(dwTime) as DWORD),
            );
            dwFrame = dwFrame.wrapping_add(
                (75u32).wrapping_mul(MCI_MSF_SECOND!(dwTime) as DWORD),
            );
            dwFrame = dwFrame.wrapping_add(MCI_MSF_FRAME!(dwTime) as DWORD);
        }
        MCI_FORMAT_TMSF | _ => {
            wTrack = MCI_TMSF_TRACK!(dwTime) as UINT;
            if device_io(
                (*wmcda).handle,
                IOCTL_CDROM_READ_TOC as DWORD,
                core::ptr::null_mut(),
                0 as DWORD,
                &raw mut toc as *mut core::ffi::c_void,
                core::mem::size_of::<CDROM_TOC>() as DWORD,
                &raw mut br,
                core::ptr::null_mut::<OVERLAPPED>(),
            ) == 0
            {
                return 0 as DWORD;
            }
            if wTrack < toc.FirstTrack as UINT || wTrack > toc.LastTrack as UINT {
                return 0 as DWORD;
            }
            addr = (*(&raw mut toc.TrackData as *mut TRACK_DATA)
                .offset(wTrack.wrapping_sub(toc.FirstTrack as UINT) as isize))
            .Address
            .as_mut_ptr();
            TRACE!(
                "TMSF trackpos[%u]=%d:%d:%d\n",
                wTrack,
                *addr.add(1),
                *addr.add(2),
                *addr.add(3)
            );
            let a1: DWORD = (*addr.add(1 as usize) as DWORD)
                .wrapping_add(MCI_TMSF_MINUTE!(dwTime) as DWORD);
            let a2: DWORD = (*addr.add(2 as usize) as DWORD)
                .wrapping_add(MCI_TMSF_SECOND!(dwTime) as DWORD);
            dwFrame = (CDFRAMES_PERMIN as DWORD)
                .wrapping_mul(a1)
                .wrapping_add((CDFRAMES_PERSEC as DWORD).wrapping_mul(a2))
                .wrapping_add(*addr.add(3 as usize) as DWORD)
                .wrapping_add(MCI_TMSF_FRAME!(dwTime) as DWORD);
        }
    }
    return dwFrame;
}

unsafe extern "C" fn MCICDA_CalcTime(
    wmcda: *mut WINE_MCICDAUDIO,
    tf: DWORD,
    mut dwFrame: DWORD,
    lpRet: LPDWORD,
) -> DWORD {
    let mut dwTime: DWORD = 0;
    let mut wTrack: UINT = 0;
    let mut wMinutes: UINT = 0;
    let mut wSeconds: UINT = 0;
    let mut wFrames: UINT = 0;
    let mut toc: CDROM_TOC = core::mem::zeroed();
    let mut br: DWORD = 0;

    match tf {
        MCI_FORMAT_MILLISECONDS => {
            dwTime = (dwFrame.wrapping_mul(1000 as DWORD))
                .wrapping_div(CDFRAMES_PERSEC as DWORD)
                .wrapping_add(1 as DWORD);
            *lpRet = 0 as DWORD;
        }
        MCI_FORMAT_MSF => {
            wMinutes = dwFrame.wrapping_div(CDFRAMES_PERMIN as DWORD) as UINT;
            wSeconds = dwFrame
                .wrapping_sub((CDFRAMES_PERMIN as UINT).wrapping_mul(wMinutes) as DWORD)
                .wrapping_div(CDFRAMES_PERSEC as DWORD) as UINT;
            wFrames = dwFrame
                .wrapping_sub((CDFRAMES_PERMIN as UINT).wrapping_mul(wMinutes) as DWORD)
                .wrapping_sub((CDFRAMES_PERSEC as UINT).wrapping_mul(wSeconds) as DWORD)
                as UINT;
            dwTime = MCI_MAKE_MSF!(wMinutes, wSeconds, wFrames);
            *lpRet = MCI_COLONIZED3_RETURN as DWORD;
        }
        MCI_FORMAT_TMSF | _ => {
            if device_io(
                (*wmcda).handle,
                IOCTL_CDROM_READ_TOC as DWORD,
                core::ptr::null_mut(),
                0 as DWORD,
                core::ptr::addr_of_mut!(toc) as *mut core::ffi::c_void,
                core::mem::size_of::<CDROM_TOC>() as DWORD,
                core::ptr::addr_of_mut!(br),
                core::ptr::null_mut(),
            ) == 0
            {
                return 0 as DWORD;
            }
            if dwFrame < (FRAME_OF_TOC!(toc, toc.FirstTrack as UINT) as DWORD)
                || dwFrame
                    > (FRAME_OF_TOC!(toc, (toc.LastTrack as UINT + 1 as UINT))
                        as DWORD)
            {
                ERR!(
                    "Out of range value %lu [%u,%u]\n",
                    dwFrame,
                    FRAME_OF_TOC!(toc, toc.FirstTrack as UINT),
                    FRAME_OF_TOC!(toc, (toc.LastTrack as UINT + 1 as UINT))
                );
                *lpRet = 0 as DWORD;
                return 0 as DWORD;
            }
            wTrack = toc.FirstTrack as UINT;
            while wTrack <= toc.LastTrack as UINT {
                if (FRAME_OF_TOC!(toc, wTrack) as DWORD) > dwFrame {
                    break;
                }
                wTrack = wTrack.wrapping_add(1);
            }
            wTrack = wTrack.wrapping_sub(1);
            dwFrame = dwFrame.wrapping_sub(FRAME_OF_TOC!(toc, wTrack) as DWORD);
            wMinutes = dwFrame.wrapping_div(CDFRAMES_PERMIN as DWORD) as UINT;
            wSeconds = dwFrame
                .wrapping_sub((CDFRAMES_PERMIN as UINT).wrapping_mul(wMinutes) as DWORD)
                .wrapping_div(CDFRAMES_PERSEC as DWORD) as UINT;
            wFrames = dwFrame
                .wrapping_sub((CDFRAMES_PERMIN as UINT).wrapping_mul(wMinutes) as DWORD)
                .wrapping_sub((CDFRAMES_PERSEC as UINT).wrapping_mul(wSeconds) as DWORD)
                as UINT;
            dwTime = MCI_MAKE_TMSF!(wTrack, wMinutes, wSeconds, wFrames);
            *lpRet = MCI_COLONIZED4_RETURN as DWORD;
        }
    }
    return dwTime;
}

unsafe extern "C" fn MCICDA_Open(wDevID: UINT, dwFlags: DWORD, lpOpenParms: LPMCI_OPEN_PARMSW) -> DWORD {
    let mut dwDeviceID: MCIDEVICEID = 0;
    let mut ret: DWORD = 0;
    let mut wmcda: *mut WINE_MCICDAUDIO = mciGetDriverData(wDevID) as *mut WINE_MCICDAUDIO;
    let mut root: [WCHAR; 7 as usize] = [0 as WCHAR; 7 as usize];
    let mut drive: WCHAR = 0 as WCHAR;

    if lpOpenParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    dwDeviceID = (*lpOpenParms).wDeviceID;

    if (*wmcda).nUseCount > 0 as i32 {
        if (*wmcda).fShareable != 0 && (dwFlags & MCI_OPEN_SHAREABLE as DWORD) != 0 {
            (*wmcda).nUseCount += 1;
        } else {
            return MCIERR_MUST_USE_SHAREABLE as DWORD;
        }
    } else {
        (*wmcda).nUseCount = 1 as i32;
        (*wmcda).fShareable = (dwFlags & MCI_OPEN_SHAREABLE as DWORD) as BOOL;
    }

    'the_error: {
        if (dwFlags & MCI_OPEN_ELEMENT as DWORD) != 0 {
            if (dwFlags & MCI_OPEN_ELEMENT_ID as DWORD) != 0 {
                WARN!("MCI_OPEN_ELEMENT_ID %p! Abort\n", (*lpOpenParms).lpstrElementName);
                ret = MCIERR_FLAGS_NOT_COMPATIBLE as DWORD;
                break 'the_error;
            }

            /* Only the first letter counts since w2k
             * Win9x-NT accept only d: and w98SE accepts d:\foobar as well.
             * Play d:\Track03.cda plays from the first track, not #3. */
            if isalpha(*(*lpOpenParms).lpstrElementName.offset(0 as isize) as i32) == 0 {
                ret = MCIERR_INVALID_FILE as DWORD;
                break 'the_error;
            }

            drive = toupper(*(*lpOpenParms).lpstrElementName.offset(0 as isize) as i32) as WCHAR;
            root[0 as usize] = drive;
            root[1 as usize] = ':' as WCHAR;
            root[2 as usize] = '\\' as WCHAR;
            root[3 as usize] = '\0' as WCHAR;
            if GetDriveTypeW(core::ptr::addr_of_mut!(root) as *mut WCHAR as LPCWSTR) as UINT != DRIVE_CDROM as UINT {
                ret = MCIERR_INVALID_FILE as DWORD;
                break 'the_error;
            }
        } else {
            root[0 as usize] = 'A' as WCHAR;
            root[1 as usize] = ':' as WCHAR;
            root[2 as usize] = '\\' as WCHAR;
            root[3 as usize] = '\0' as WCHAR;
            while root[0 as usize] <= 'Z' as WCHAR {
                if GetDriveTypeW(core::ptr::addr_of_mut!(root) as *mut WCHAR as LPCWSTR) as UINT == DRIVE_CDROM as UINT {
                    drive = root[0 as usize];
                    break;
                }
                root[0 as usize] = root[0 as usize].wrapping_add(1);
            }
            if drive == 0 {
                ret = MCIERR_CANNOT_LOAD_DRIVER as DWORD; /* drvOpen should return this */
                break 'the_error;
            }
        }

        (*wmcda).wNotifyDeviceID = dwDeviceID;
        (*wmcda).dwTimeFormat = MCI_FORMAT_MSF as DWORD;

        /* now, open the handle */
        root[0 as usize] = '\\' as WCHAR;
        root[1 as usize] = '\\' as WCHAR;
        root[2 as usize] = '.' as WCHAR;
        root[3 as usize] = '\\' as WCHAR;
        root[4 as usize] = drive;
        root[5 as usize] = ':' as WCHAR;
        root[6 as usize] = '\0' as WCHAR;
        (*wmcda).handle = CreateFileW(
            core::ptr::addr_of_mut!(root) as *mut WCHAR as LPCWSTR,
            GENERIC_READ as DWORD,
            FILE_SHARE_READ as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            0 as DWORD,
            0 as HANDLE,
        );
        if (*wmcda).handle == INVALID_HANDLE_VALUE as HANDLE {
            ret = MCIERR_MUST_USE_SHAREABLE as DWORD;
            break 'the_error;
        }

        if (dwFlags & MCI_NOTIFY as DWORD) != 0 {
            mciDriverNotify(
                HWND_32!(LOWORD!((*lpOpenParms).dwCallback)),
                dwDeviceID,
                MCI_NOTIFY_SUCCESSFUL as UINT,
            );
        }
        return 0 as DWORD;
    }

    (*wmcda).nUseCount -= 1;
    return ret;
}

unsafe extern "C" fn MCICDA_Close(mut wDevID: UINT, mut dwParam: DWORD, mut lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    WINE_TRACE!("(%04X, %08lX, %p);\n", wDevID, dwParam, lpParms);
    if wmcda.is_null() {
        return (MCIERR_INVALID_DEVICE_ID as DWORD);
    }
    MCICDA_Stop(
        wDevID,
        (MCI_WAIT as DWORD),
        core::ptr::null_mut::<tagMCI_GENERIC_PARMS>(),
    );
    (*wmcda).nUseCount -= 1;
    if (*wmcda).nUseCount == (0 as ::core::ffi::c_int) {
        CloseHandle((*wmcda).handle);
    }
    if (dwParam & (MCI_NOTIFY as DWORD)) != 0 && !lpParms.is_null() {
        MCICDA_Notify(
            (*lpParms).dwCallback,
            wmcda,
            (MCI_NOTIFY_SUCCESSFUL as UINT),
        );
    }
    return (0 as DWORD);
}

unsafe extern "C" fn MCICDA_GetDevCaps(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GETDEVCAPS_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = mciGetDriverData(wDevID) as *mut WINE_MCICDAUDIO;
    let mut ret: DWORD = 0 as DWORD;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    if (dwFlags & (MCI_GETDEVCAPS_ITEM as DWORD)) != 0 {
        match (*lpParms).dwItem {
            MCI_GETDEVCAPS_CAN_RECORD => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_HAS_AUDIO => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_HAS_VIDEO => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_DEVICE_TYPE => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_DEVTYPE_CD_AUDIO, MCI_DEVTYPE_CD_AUDIO) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_USES_FILES => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_COMPOUND_DEVICE => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_CAN_EJECT => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_CAN_PLAY => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_GETDEVCAPS_CAN_SAVE => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            _ => {
                WARN!("Unsupported %lx devCaps item\n", (*lpParms).dwItem);
                return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
            }
        }
    } else {
        return MCIERR_MISSING_PARAMETER as DWORD;
    }

    if (dwFlags & (MCI_NOTIFY as DWORD)) != 0 {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return ret;
}

unsafe extern "C" fn CDROM_Audio_GetSerial(toc: *mut CDROM_TOC) -> DWORD {
    let mut serial: DWORD = 0;
    let mut i: ::core::ffi::c_int;
    let mut wMagic: WORD;
    let mut dwStart: DWORD;
    let mut dwEnd: DWORD;

    wMagic = (*toc).TrackData[0 as usize].Address[3 as usize] as WORD;
    dwStart = (FRAME_OF_TOC!(*toc, (*toc).FirstTrack)) as u32;

    i = 0;
    while i <= (*toc).LastTrack as ::core::ffi::c_int - (*toc).FirstTrack as ::core::ffi::c_int {
        serial = serial.wrapping_add(
            ((((*toc).TrackData[i as usize].Address[1 as usize] as ::core::ffi::c_int)
                << 16)
                | (((*toc).TrackData[i as usize].Address[2 as usize] as ::core::ffi::c_int)
                    << 8)
                | ((*toc).TrackData[i as usize].Address[3 as usize] as ::core::ffi::c_int))
                as DWORD,
        );
        i += 1;
    }

    dwEnd = (FRAME_OF_TOC!(*toc, ((*toc).LastTrack as ::core::ffi::c_int + 1) as ::core::ffi::c_int)) as u32;

    if (*toc).LastTrack as ::core::ffi::c_int - (*toc).FirstTrack as ::core::ffi::c_int + 1
        < 3
    {
        serial = serial.wrapping_add((wMagic as DWORD).wrapping_add(dwEnd.wrapping_sub(dwStart)));
    }

    return serial;
}

unsafe extern "C" fn MCICDA_Info(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_INFO_PARMSW) -> DWORD {
    let mut str: LPCWSTR = core::ptr::null_mut();
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut ret: DWORD = 0;
    let mut buffer: [WCHAR; 16] = [0; 16];

    if lpParms.is_null() || (*lpParms).lpstrReturn.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if dwFlags & MCI_INFO_PRODUCT != 0 {
        str = RUSTCONV_WSTR_FB51B796DAB2.as_ptr();
    } else if dwFlags & MCI_INFO_MEDIA_UPC != 0 {
        ret = MCIERR_NO_IDENTITY;
    } else if dwFlags & MCI_INFO_MEDIA_IDENTITY != 0 {
        let mut res: DWORD = 0;
        let mut toc: CDROM_TOC = core::mem::zeroed();
        let mut br: DWORD = 0;

        if device_io(
            (*wmcda).handle,
            (IOCTL_CDROM_READ_TOC) as DWORD,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(toc) as *mut core::ffi::c_void,
            core::mem::size_of::<CDROM_TOC>() as DWORD,
            core::ptr::addr_of_mut!(br),
            core::ptr::null_mut(),
        ) == 0
        {
            return MCICDA_GetError(wmcda) as DWORD;
        }

        res = CDROM_Audio_GetSerial(core::ptr::addr_of_mut!(toc));
        swprintf(
            core::ptr::addr_of_mut!(buffer) as *mut WCHAR,
            (ARRAY_SIZE!(buffer)) as _,
            RUSTCONV_WSTR_F3C6A8F2AC47.as_ptr(),
            res,
        );
        str = core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPCWSTR;
    } else {
        WARN!("Don't know this info command (%lu)\n", dwFlags);
        ret = MCIERR_MISSING_PARAMETER;
    }

    if ret == 0 {
        if (*lpParms).dwRetSize != 0 {
            lstrcpynW(
                (*lpParms).lpstrReturn,
                str,
                (*lpParms).dwRetSize as core::ffi::c_int,
            );
        } else {
            ret = MCIERR_PARAM_OVERFLOW;
        }
    }
    if MMSYSERR_NOERROR == ret && (dwFlags & MCI_NOTIFY) != 0 {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

unsafe extern "C" fn MCICDA_Status(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_STATUS_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut ret: DWORD = 0 as DWORD;
    let mut fmt: CDROM_SUB_Q_DATA_FORMAT = core::mem::zeroed();
    let mut data: SUB_Q_CHANNEL_DATA = core::mem::zeroed();
    let mut toc: CDROM_TOC = core::mem::zeroed();
    let mut br: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    if (dwFlags & (MCI_STATUS_ITEM as DWORD)) != 0 {
        TRACE!("(%04X, %08lX, %p);\n", wDevID, dwFlags, lpParms);
        TRACE!("dwItem = %lx\n", (*lpParms).dwItem);
        match (*lpParms).dwItem {
            MCI_STATUS_CURRENT_TRACK => {
                fmt.Format = IOCTL_CDROM_CURRENT_POSITION as UCHAR;
                if device_io(
                    (*wmcda).handle,
                    IOCTL_CDROM_READ_Q_CHANNEL as DWORD,
                    core::ptr::addr_of_mut!(fmt) as *mut core::ffi::c_void,
                    core::mem::size_of::<CDROM_SUB_Q_DATA_FORMAT>() as DWORD,
                    core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
                    core::mem::size_of::<SUB_Q_CHANNEL_DATA>() as DWORD,
                    core::ptr::addr_of_mut!(br),
                    core::ptr::null_mut::<OVERLAPPED>(),
                ) == 0
                {
                    return MCICDA_GetError(wmcda) as DWORD;
                }
                (*lpParms).dwReturn = data.CurrentPosition.TrackNumber as DWORD_PTR;
                TRACE!("CURRENT_TRACK=%Iu\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_LENGTH => {
                if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
                    return MCICDA_GetError(wmcda) as DWORD;
                }
                if (dwFlags & (MCI_TRACK as DWORD)) != 0 {
                    TRACE!("MCI_TRACK #%lu LENGTH=??? !\n", (*lpParms).dwTrack);
                    if (*lpParms).dwTrack < toc.FirstTrack as DWORD || (*lpParms).dwTrack > toc.LastTrack as DWORD {
                        return MCIERR_OUTOFRANGE as DWORD;
                    }
                    (*lpParms).dwReturn = (FRAME_OF_TOC!(
                        toc,
                        (*lpParms).dwTrack.wrapping_add(1 as DWORD),
                    ) - FRAME_OF_TOC!(toc, (*lpParms).dwTrack)) as DWORD_PTR;
                    if (*lpParms).dwTrack == toc.LastTrack as DWORD {
                        (*lpParms).dwReturn = (*lpParms).dwReturn.wrapping_sub(1);
                    }
                } else {
                    (*lpParms).dwReturn = (FRAME_OF_TOC!(
                        toc,
                        toc.LastTrack as DWORD + (1 as DWORD),
                    ) - FRAME_OF_TOC!(toc, toc.FirstTrack as DWORD)
                        - 1) as DWORD_PTR;
                }
                (*lpParms).dwReturn = MCICDA_CalcTime(
                    wmcda,
                    if (*wmcda).dwTimeFormat == MCI_FORMAT_TMSF as DWORD {
                        MCI_FORMAT_MSF as DWORD
                    } else {
                        (*wmcda).dwTimeFormat
                    },
                    (*lpParms).dwReturn as DWORD,
                    core::ptr::addr_of_mut!(ret),
                ) as DWORD_PTR;
                TRACE!("LENGTH=%Iu\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_MODE => {
                (*lpParms).dwReturn = MCICDA_GetStatus(wmcda) as DWORD_PTR;
                TRACE!("MCI_STATUS_MODE=%08IX\n", (*lpParms).dwReturn);
                (*lpParms).dwReturn = MAKEMCIRESOURCE!((*lpParms).dwReturn, (*lpParms).dwReturn) as DWORD_PTR;
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_STATUS_MEDIA_PRESENT => {
                (*lpParms).dwReturn = (if MCICDA_GetStatus(wmcda) == MCI_MODE_OPEN as DWORD {
                    MAKEMCIRESOURCE!(FALSE, MCI_FALSE)
                } else {
                    MAKEMCIRESOURCE!(TRUE, MCI_TRUE)
                }) as DWORD_PTR;
                TRACE!("MCI_STATUS_MEDIA_PRESENT =%c!\n", if ((*lpParms).dwReturn & 0xffff) != 0 { 'Y' as i32 } else { 'N' as i32 });
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_STATUS_NUMBER_OF_TRACKS => {
                if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
                    return MCICDA_GetError(wmcda) as DWORD;
                }
                (*lpParms).dwReturn = (toc.LastTrack as DWORD - toc.FirstTrack as DWORD
                    + 1 as DWORD) as DWORD_PTR;
                TRACE!("MCI_STATUS_NUMBER_OF_TRACKS = %Iu\n", (*lpParms).dwReturn);
                if (*lpParms).dwReturn == ((-(1 as i32)) as WORD) as DWORD_PTR {
                    return MCICDA_GetError(wmcda) as DWORD;
                }
            }
            MCI_STATUS_POSITION => {
                match dwFlags & ((MCI_STATUS_START as DWORD) | (MCI_TRACK as DWORD)) {
                    MCI_STATUS_START => {
                        if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
                            return MCICDA_GetError(wmcda) as DWORD;
                        }
                        (*lpParms).dwReturn = FRAME_OF_TOC!(toc, toc.FirstTrack as DWORD) as DWORD_PTR;
                        TRACE!("get MCI_STATUS_START !\n");
                    }
                    MCI_TRACK => {
                        if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
                            return MCICDA_GetError(wmcda) as DWORD;
                        }
                        if (*lpParms).dwTrack < toc.FirstTrack as DWORD || (*lpParms).dwTrack > toc.LastTrack as DWORD {
                            return MCIERR_OUTOFRANGE as DWORD;
                        }
                        (*lpParms).dwReturn = FRAME_OF_TOC!(toc, (*lpParms).dwTrack) as DWORD_PTR;
                        TRACE!("get MCI_TRACK #%lu !\n", (*lpParms).dwTrack);
                    }
                    0 => {
                        fmt.Format = IOCTL_CDROM_CURRENT_POSITION as UCHAR;
                        if device_io(
                            (*wmcda).handle,
                            IOCTL_CDROM_READ_Q_CHANNEL as DWORD,
                            core::ptr::addr_of_mut!(fmt) as *mut core::ffi::c_void,
                            core::mem::size_of::<CDROM_SUB_Q_DATA_FORMAT>() as DWORD,
                            core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
                            core::mem::size_of::<SUB_Q_CHANNEL_DATA>() as DWORD,
                            core::ptr::addr_of_mut!(br),
                            core::ptr::null_mut::<OVERLAPPED>(),
                        ) == 0
                        {
                            return MCICDA_GetError(wmcda) as DWORD;
                        }
                        (*lpParms).dwReturn = FRAME_OF_ADDR!(data.CurrentPosition.AbsoluteAddress) as DWORD_PTR;
                    }
                    _ => {
                        return MCIERR_FLAGS_NOT_COMPATIBLE as DWORD;
                    }
                }
                (*lpParms).dwReturn = MCICDA_CalcTime(
                    wmcda,
                    (*wmcda).dwTimeFormat,
                    (*lpParms).dwReturn as DWORD,
                    core::ptr::addr_of_mut!(ret),
                ) as DWORD_PTR;
                TRACE!("MCI_STATUS_POSITION=%08IX\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_READY => {
                TRACE!("MCI_STATUS_READY !\n");
                match MCICDA_GetStatus(wmcda) {
                    MCI_MODE_NOT_READY | MCI_MODE_OPEN => {
                        (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD_PTR;
                    }
                    _ => {
                        (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD_PTR;
                    }
                }
                TRACE!("MCI_STATUS_READY=%u!\n", ((*lpParms).dwReturn & 0xffff) as WORD as ::core::ffi::c_int);
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            MCI_STATUS_TIME_FORMAT => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(
                    (*wmcda).dwTimeFormat,
                    (MCI_FORMAT_RETURN_BASE as DWORD).wrapping_add((*wmcda).dwTimeFormat),
                ) as DWORD_PTR;
                TRACE!("MCI_STATUS_TIME_FORMAT=%08x!\n", ((*lpParms).dwReturn & 0xffff) as WORD as ::core::ffi::c_int);
                ret = MCI_RESOURCE_RETURNED as DWORD;
            }
            4001 | MCI_CDA_STATUS_TYPE_TRACK => {
                if (dwFlags & (MCI_TRACK as DWORD)) == 0 {
                    ret = MCIERR_MISSING_PARAMETER as DWORD;
                } else {
                    if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
                        return MCICDA_GetError(wmcda) as DWORD;
                    }
                    if (*lpParms).dwTrack < toc.FirstTrack as DWORD || (*lpParms).dwTrack > toc.LastTrack as DWORD {
                        ret = MCIERR_OUTOFRANGE as DWORD;
                    } else {
                        (*lpParms).dwReturn = (if ((toc.TrackData
                            [(*lpParms).dwTrack.wrapping_sub(toc.FirstTrack as DWORD) as usize]
                            .Control() as i32)
                            & (0x04 as i32))
                            != 0
                        {
                            MCI_CDA_TRACK_OTHER
                        } else {
                            MCI_CDA_TRACK_AUDIO
                        }) as DWORD_PTR;
                        /* FIXME: MAKEMCIRESOURCE "audio" | "other", localised */
                    }
                }
                TRACE!(
                    "MCI_CDA_STATUS_TYPE_TRACK[%ld]=%Id\n",
                    (*lpParms).dwTrack,
                    (*lpParms).dwReturn
                );
            }
            _ => {
                FIXME!("unknown command %08lX !\n", (*lpParms).dwItem);
                return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
            }
        }
    } else {
        return MCIERR_MISSING_PARAMETER as DWORD;
    }
    if ((dwFlags & (MCI_NOTIFY as DWORD)) != 0)
        && HRESULT_CODE!(ret) == 0
    {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return ret;
}

unsafe extern "C" fn MCICDA_SkipDataTracks(wmcda: *mut WINE_MCICDAUDIO, frame: *mut DWORD) -> DWORD {
    let mut i: ::core::ffi::c_int = 0;
    let mut br: DWORD = 0;
    let mut toc: CDROM_TOC = _CDROM_TOC {
        Length: [0; 2],
        FirstTrack: 0,
        LastTrack: 0,
        TrackData: [_TRACK_DATA {
            Reserved: 0,
            _bitfield_1: __BindgenBitfieldUnit::new([0; 1]),
            TrackNumber: 0,
            Reserved1: 0,
            Address: [0; 4],
        }; 100],
    };
    if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
        return MCICDA_GetError(wmcda) as DWORD;
    }

    if *frame < FRAME_OF_TOC!(toc, toc.FirstTrack as ::core::ffi::c_int) as DWORD
        || *frame >= FRAME_OF_TOC!(toc, toc.LastTrack as ::core::ffi::c_int + 1) as DWORD
    {
        return MCIERR_OUTOFRANGE;
    }
    i = toc.LastTrack as ::core::ffi::c_int + 1;
    while i > toc.FirstTrack as ::core::ffi::c_int {
        if ((FRAME_OF_TOC!(toc, i)) as u32) <= *frame {
            break;
        }
        i -= 1;
    }
    while i <= toc.LastTrack as ::core::ffi::c_int {
        if (toc.TrackData[(i - toc.FirstTrack as ::core::ffi::c_int) as usize].Control()
            as ::core::ffi::c_int
            & 4)
            == 0
        {
            break;
        }
        i += 1;
    }
    if (FRAME_OF_TOC!(toc, i)) as u32 > *frame {
        *frame = FRAME_OF_TOC!(toc, i) as DWORD;
    }
    if *frame
        == FRAME_OF_TOC!(
            toc,
            toc.LastTrack as ::core::ffi::c_int + 1,
        ) as DWORD
    {
        *frame = (*frame).wrapping_sub(1);
    }
    return 0;
}

unsafe extern "C" fn MCICDA_Play(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_PLAY_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut ret: DWORD = 0;
    let mut start: DWORD = 0;
    let mut end: DWORD = 0;
    let mut oldcb: HANDLE = core::ptr::null_mut();
    let mut br: DWORD = 0;
    let mut play: CDROM_PLAY_AUDIO_MSF = core::mem::zeroed();
    let mut fmt: CDROM_SUB_Q_DATA_FORMAT = core::mem::zeroed();
    let mut data: SUB_Q_CHANNEL_DATA = core::mem::zeroed();
    let mut toc: CDROM_TOC = core::mem::zeroed();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if MCICDA_ReadTOC(wmcda, core::ptr::addr_of_mut!(toc), core::ptr::addr_of_mut!(br)) == 0 {
        return (MCICDA_GetError(wmcda)) as DWORD;
    }

    if (dwFlags & MCI_FROM) != 0 {
        start = MCICDA_CalcFrame(wmcda, (*lpParms).dwFrom);
        ret = MCICDA_SkipDataTracks(wmcda, core::ptr::addr_of_mut!(start));
        if ret != 0 {
            return ret;
        }
    } else {
        fmt.Format = IOCTL_CDROM_CURRENT_POSITION as UCHAR;
        if device_io(
            (*wmcda).handle,
            (IOCTL_CDROM_READ_Q_CHANNEL) as DWORD,
            core::ptr::addr_of_mut!(fmt) as *mut core::ffi::c_void,
            core::mem::size_of::<CDROM_SUB_Q_DATA_FORMAT>() as DWORD,
            core::ptr::addr_of_mut!(data) as *mut core::ffi::c_void,
            core::mem::size_of::<SUB_Q_CHANNEL_DATA>() as DWORD,
            core::ptr::addr_of_mut!(br),
            core::ptr::null_mut(),
        ) == 0
        {
            return (MCICDA_GetError(wmcda)) as DWORD;
        }
        start = FRAME_OF_ADDR!(data.CurrentPosition.AbsoluteAddress) as DWORD;
        ret = MCICDA_SkipDataTracks(wmcda, core::ptr::addr_of_mut!(start));
        if ret != 0 {
            return ret;
        }
    }
    if (dwFlags & MCI_TO) != 0 {
        end = MCICDA_CalcFrame(wmcda, (*lpParms).dwTo);
        ret = MCICDA_SkipDataTracks(wmcda, core::ptr::addr_of_mut!(end));
        if ret != 0 {
            return ret;
        }
    } else {
        end = (FRAME_OF_TOC!(toc, toc.LastTrack as ::core::ffi::c_int + 1) - 1) as DWORD;
    }
    if end < start {
        return MCIERR_OUTOFRANGE;
    }

    oldcb = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*wmcda).hCallback) as *mut *mut core::ffi::c_void,
        (if (dwFlags & MCI_NOTIFY) != 0 {
            HWND_32!(LOWORD!((*lpParms).dwCallback))
        } else {
            core::ptr::null_mut()
        }) as *mut core::ffi::c_void,
    ) as HANDLE;
    if !oldcb.is_null() {
        mciDriverNotify((oldcb).cast(), (*wmcda).wNotifyDeviceID, MCI_NOTIFY_ABORTED);
    }

    if start == end || start == (FRAME_OF_TOC!(toc, toc.LastTrack as ::core::ffi::c_int + 1) - 1) as _ {
        if (dwFlags & MCI_NOTIFY) != 0 {
            oldcb = InterlockedExchangePointer(
                core::ptr::addr_of_mut!((*wmcda).hCallback) as *mut *mut core::ffi::c_void,
                core::ptr::null_mut(),
            ) as HANDLE;
            if !oldcb.is_null() {
                mciDriverNotify((oldcb).cast(), wDevID, MCI_NOTIFY_SUCCESSFUL);
            }
        }
        return MMSYSERR_NOERROR;
    }

    if (*wmcda).hThread != 0 as HANDLE {
        SetEvent((*wmcda).stopEvent);
        WaitForSingleObject((*wmcda).hThread, INFINITE);

        CloseHandle((*wmcda).hThread);
        (*wmcda).hThread = 0 as HANDLE;
        CloseHandle((*wmcda).stopEvent);
        (*wmcda).stopEvent = 0 as HANDLE;

        IDirectSoundBuffer_Stop((*wmcda).dsBuf);
        IDirectSoundBuffer_Release((*wmcda).dsBuf);
        (*wmcda).dsBuf = core::ptr::null_mut();
        IDirectSound_Release((*wmcda).dsObj);
        (*wmcda).dsObj = core::ptr::null_mut();
    }

    if pDirectSoundCreate.is_some() {
        let mut format: WAVEFORMATEX = core::mem::zeroed();
        let mut desc: DSBUFFERDESC = core::mem::zeroed();
        let mut lockLen: DWORD = 0;
        let mut cdData: *mut core::ffi::c_void = core::ptr::null_mut();
        let mut hr: HRESULT = 0;

        hr = (pDirectSoundCreate.unwrap_unchecked())(
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*wmcda).dsObj),
            core::ptr::null_mut(),
        );
        if hr >= 0 {
            IDirectSound_SetCooperativeLevel((*wmcda).dsObj, GetDesktopWindow(), DSSCL_PRIORITY);

            /* The "raw" frame is relative to the start of the first track */
            (*wmcda).start = start.wrapping_sub((FRAME_OF_TOC!(toc, toc.FirstTrack)) as _);
            (*wmcda).end = end.wrapping_sub((FRAME_OF_TOC!(toc, toc.FirstTrack)) as _);

            memset(
                core::ptr::addr_of_mut!(format) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<WAVEFORMATEX>(),
            );
            format.wFormatTag = (WAVE_FORMAT_PCM as u16);
            format.nChannels = 2;
            format.nSamplesPerSec = 44100;
            format.wBitsPerSample = 16;
            format.nBlockAlign = format.nChannels * format.wBitsPerSample / 8;
            format.nAvgBytesPerSec = format.nSamplesPerSec.wrapping_mul(format.nBlockAlign as DWORD);
            format.cbSize = 0;

            memset(
                core::ptr::addr_of_mut!(desc) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<DSBUFFERDESC>(),
            );
            desc.dwSize = core::mem::size_of::<DSBUFFERDESC>() as DWORD;
            desc.dwFlags = DSBCAPS_GETCURRENTPOSITION2 | DSBCAPS_GLOBALFOCUS;
            desc.dwBufferBytes = ((CDDA_FRAG_SIZE - (CDDA_FRAG_SIZE % RAW_SECTOR_SIZE)) * CDDA_FRAG_COUNT) as DWORD;
            desc.lpwfxFormat = core::ptr::addr_of_mut!(format);

            hr = IDirectSound_CreateSoundBuffer(
                (*wmcda).dsObj,
                core::ptr::addr_of_mut!(desc),
                core::ptr::addr_of_mut!((*wmcda).dsBuf),
                core::ptr::null_mut(),
            );
        }
        if hr >= 0 {
            hr = IDirectSoundBuffer_Lock(
                (*wmcda).dsBuf,
                0,
                0,
                core::ptr::addr_of_mut!(cdData),
                core::ptr::addr_of_mut!(lockLen),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                DSBLOCK_ENTIREBUFFER,
            );
        }
        if hr >= 0 {
            let mut rdInfo: RAW_READ_INFO = core::mem::zeroed();
            let mut readok: core::ffi::c_int = 0;

            rdInfo.DiskOffset.QuadPart = ((*wmcda).start << 11) as LONGLONG;
            rdInfo.SectorCount = min!(
                desc.dwBufferBytes / RAW_SECTOR_SIZE,
                (*wmcda).end.wrapping_sub((*wmcda).start),
            ) as ULONG;
            rdInfo.TrackMode = CDDA;

            readok = device_io(
                (*wmcda).handle,
                (IOCTL_CDROM_RAW_READ) as DWORD,
                core::ptr::addr_of_mut!(rdInfo) as *mut core::ffi::c_void,
                core::mem::size_of::<RAW_READ_INFO>() as DWORD,
                cdData,
                lockLen,
                core::ptr::addr_of_mut!(br),
                core::ptr::null_mut(),
            ) as core::ffi::c_int;
            IDirectSoundBuffer_Unlock(
                (*wmcda).dsBuf,
                cdData,
                lockLen,
                core::ptr::null_mut(),
                0,
            );

            if readok != 0 {
                (*wmcda).start = (*wmcda).start.wrapping_add(rdInfo.SectorCount as DWORD);
                (*wmcda).stopEvent = CreateEventA(
                    core::ptr::null_mut(),
                    (TRUE) as BOOL,
                    (FALSE) as BOOL,
                    core::ptr::null_mut(),
                );
            }
            if (*wmcda).stopEvent != 0 as HANDLE {
                (*wmcda).hThread = CreateThread(
                    core::ptr::null_mut(),
                    0,
                    Some(MCICDA_playLoop),
                    wmcda as PVOID,
                    0,
                    core::ptr::addr_of_mut!(br),
                );
            }
            if (*wmcda).hThread != 0 as HANDLE {
                hr = IDirectSoundBuffer_Play(
                    (*wmcda).dsBuf,
                    0,
                    0,
                    DSBPLAY_LOOPING,
                );
                if hr >= 0 {
                    /* FIXME: implement MCI_WAIT and send notification only in that case */
                    if (dwFlags & 0) != 0 {
                        oldcb = InterlockedExchangePointer(
                            core::ptr::addr_of_mut!((*wmcda).hCallback) as *mut *mut core::ffi::c_void,
                            core::ptr::null_mut(),
                        ) as HANDLE;
                        if !oldcb.is_null() {
                            mciDriverNotify(
                                (oldcb).cast(),
                                (*wmcda).wNotifyDeviceID,
                                if hr < 0 {
                                    MCI_NOTIFY_FAILURE
                                } else {
                                    MCI_NOTIFY_SUCCESSFUL
                                },
                            );
                        }
                    }
                    return ret;
                }

                SetEvent((*wmcda).stopEvent);
                WaitForSingleObject((*wmcda).hThread, INFINITE);
                CloseHandle((*wmcda).hThread);
                (*wmcda).hThread = 0 as HANDLE;
            }
        }

        if (*wmcda).stopEvent != 0 as HANDLE {
            CloseHandle((*wmcda).stopEvent);
            (*wmcda).stopEvent = 0 as HANDLE;
        }
        if !(*wmcda).dsBuf.is_null() {
            IDirectSoundBuffer_Release((*wmcda).dsBuf);
            (*wmcda).dsBuf = core::ptr::null_mut();
        }
        if !(*wmcda).dsObj.is_null() {
            IDirectSound_Release((*wmcda).dsObj);
            (*wmcda).dsObj = core::ptr::null_mut();
        }
    }

    play.StartingM = (start / (CDFRAMES_PERMIN) as u32) as UCHAR;
    play.StartingS = ((start / (CDFRAMES_PERSEC as DWORD)) % 60) as UCHAR;
    play.StartingF = (start % (CDFRAMES_PERSEC as u32)) as UCHAR;
    play.EndingM = (end / (CDFRAMES_PERMIN) as u32) as UCHAR;
    play.EndingS = ((end / (CDFRAMES_PERSEC as DWORD)) % 60) as UCHAR;
    play.EndingF = (end % (CDFRAMES_PERSEC as u32)) as UCHAR;
    if device_io(
        (*wmcda).handle,
        (IOCTL_CDROM_PLAY_AUDIO_MSF) as DWORD,
        core::ptr::addr_of_mut!(play) as *mut core::ffi::c_void,
        core::mem::size_of::<CDROM_PLAY_AUDIO_MSF>() as DWORD,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(br),
        core::ptr::null_mut(),
    ) == 0
    {
        (*wmcda).hCallback = core::ptr::null_mut();
        ret = MCIERR_HARDWARE;
    }
    return ret;
}

unsafe extern "C" fn MCICDA_Stop(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut oldcb: HANDLE = core::ptr::null_mut();
    let mut br: DWORD = 0;

    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    oldcb = InterlockedExchangePointer(core::ptr::addr_of_mut!((*wmcda).hCallback), core::ptr::null_mut()) as HANDLE;
    if !oldcb.is_null() {
        mciDriverNotify(oldcb as HWND, (*wmcda).wNotifyDeviceID, MCI_NOTIFY_ABORTED);
    }

    if (*wmcda).hThread != core::ptr::null_mut() {
        SetEvent((*wmcda).stopEvent);
        WaitForSingleObject((*wmcda).hThread, INFINITE);

        CloseHandle((*wmcda).hThread);
        (*wmcda).hThread = core::ptr::null_mut();
        CloseHandle((*wmcda).stopEvent);
        (*wmcda).stopEvent = core::ptr::null_mut();

        IDirectSoundBuffer_Release((*wmcda).dsBuf);
        (*wmcda).dsBuf = core::ptr::null_mut();
        IDirectSound_Release((*wmcda).dsObj);
        (*wmcda).dsObj = core::ptr::null_mut();
    } else if device_io(
        (*wmcda).handle,
        (IOCTL_CDROM_STOP_AUDIO) as DWORD,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(br),
        core::ptr::null_mut(),
    ) == 0
    {
        return MCIERR_HARDWARE;
    }

    if (dwFlags & MCI_NOTIFY) != 0 && !lpParms.is_null() {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL);
    }
    return 0;
}

unsafe extern "C" fn MCICDA_Pause(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut oldcb: HANDLE;
    let mut br: DWORD = 0;

    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    oldcb = InterlockedExchangePointer(core::ptr::addr_of_mut!((*wmcda).hCallback) as *mut *mut core::ffi::c_void, core::ptr::null_mut()) as HANDLE;
    if !oldcb.is_null() {
        mciDriverNotify(oldcb as HWND, (*wmcda).wNotifyDeviceID, MCI_NOTIFY_ABORTED);
    }

    if (*wmcda).hThread != core::ptr::null_mut() {
        /* Don't bother calling stop if the playLoop thread has already stopped */
        if WaitForSingleObject((*wmcda).stopEvent, 0) != WAIT_OBJECT_0
            && (IDirectSoundBuffer_Stop((*wmcda).dsBuf)) < 0
        {
            return MCIERR_HARDWARE;
        }
    } else if device_io(
        (*wmcda).handle,
        (IOCTL_CDROM_PAUSE_AUDIO) as DWORD,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(br),
        core::ptr::null_mut(),
    ) == 0
    {
        return MCIERR_HARDWARE;
    }

    if (dwFlags & MCI_NOTIFY) != 0 && !lpParms.is_null() {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL);
    }
    return 0;
}

unsafe extern "C" fn MCICDA_Resume(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut br: DWORD = 0;
    TRACE!("(%04X, %08lX, %p);\n", wDevID, dwFlags, lpParms);

    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if (*wmcda).hThread != core::ptr::null_mut() {
        /* Don't restart if the playLoop thread has already stopped */
        if WaitForSingleObject((*wmcda).stopEvent, 0) != WAIT_OBJECT_0
            && (IDirectSoundBuffer_Play((*wmcda).dsBuf, 0, 0, DSBPLAY_LOOPING)) < 0
        {
            return MCIERR_HARDWARE;
        }
    } else if device_io(
        (*wmcda).handle,
        (IOCTL_CDROM_RESUME_AUDIO) as DWORD,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(br),
        core::ptr::null_mut(),
    ) == 0
    {
        return MCIERR_HARDWARE;
    }

    if (dwFlags & MCI_NOTIFY) != 0 && !lpParms.is_null() {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL);
    }
    return 0;
}

unsafe extern "C" fn MCICDA_Seek(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_SEEK_PARMS) -> DWORD {
    let mut at: DWORD = 0;
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut seek: CDROM_SEEK_AUDIO_MSF = core::mem::zeroed();
    let mut br: DWORD = 0;
    let mut position: DWORD = 0;
    let mut ret: DWORD = 0;
    let mut toc: CDROM_TOC = core::mem::zeroed();

    TRACE!("(%04X, %08lX, %p);\n", wDevID, dwFlags, lpParms);

    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    position = dwFlags & (MCI_SEEK_TO_START | MCI_SEEK_TO_END | MCI_TO) as DWORD;
    if position == 0 {
        return MCIERR_MISSING_PARAMETER;
    }
    if (position & (position.wrapping_sub(1 as DWORD))) != 0 {
        return MCIERR_FLAGS_NOT_COMPATIBLE;
    }

    /* Stop sends MCI_NOTIFY_ABORTED when needed.
     * Tests show that native first sends ABORTED and reads the TOC,
     * then only checks the position flags, then stops and seeks. */
    MCICDA_Stop(wDevID, MCI_WAIT, core::ptr::null_mut());

    if MCICDA_ReadTOC(wmcda, &raw mut toc, &raw mut br) == 0 {
        return MCICDA_GetError(wmcda) as DWORD;
    }

    match position {
        MCI_SEEK_TO_START => {
            TRACE!("Seeking to start\n");
            at = (toc.TrackData[(toc.FirstTrack as i32 - toc.FirstTrack as i32) as usize].Address[1] as i32 * 4500
                + toc.TrackData[(toc.FirstTrack as i32 - toc.FirstTrack as i32) as usize].Address[2] as i32 * 75
                + toc.TrackData[(toc.FirstTrack as i32 - toc.FirstTrack as i32) as usize].Address[3] as i32) as DWORD;
            ret = MCICDA_SkipDataTracks(wmcda, &raw mut at);
            if ret != 0 {
                return ret;
            }
        }
        MCI_SEEK_TO_END => {
            TRACE!("Seeking to end\n");
            /* End is prior to lead-out
             * yet Win9X seeks to even one frame less than that. */
            at = (toc.TrackData[(toc.LastTrack as i32 + 1 - toc.FirstTrack as i32) as usize].Address[1] as i32 * 4500
                + toc.TrackData[(toc.LastTrack as i32 + 1 - toc.FirstTrack as i32) as usize].Address[2] as i32 * 75
                + toc.TrackData[(toc.LastTrack as i32 + 1 - toc.FirstTrack as i32) as usize].Address[3] as i32
                - 1) as DWORD;
            ret = MCICDA_SkipDataTracks(wmcda, &raw mut at);
            if ret != 0 {
                return ret;
            }
        }
        MCI_TO => {
            TRACE!("Seeking to %lu\n", (*lpParms).dwTo);
            at = MCICDA_CalcFrame(wmcda, (*lpParms).dwTo);
            ret = MCICDA_SkipDataTracks(wmcda, &raw mut at);
            if ret != 0 {
                return ret;
            }
        }
        _ => {
            return MCIERR_FLAGS_NOT_COMPATIBLE;
        }
    }

    {
        seek.M = (at / (CDFRAMES_PERMIN) as u32) as UCHAR;
        seek.S = ((at / (CDFRAMES_PERSEC as DWORD)) % 60) as UCHAR;
        seek.F = (at % (CDFRAMES_PERSEC as u32)) as UCHAR;
        if device_io(
            (*wmcda).handle,
            IOCTL_CDROM_SEEK_AUDIO_MSF as DWORD,
            &raw mut seek as *mut core::ffi::c_void,
            core::mem::size_of::<CDROM_SEEK_AUDIO_MSF>() as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            &raw mut br,
            core::ptr::null_mut(),
        ) == 0
        {
            return MCIERR_HARDWARE;
        }
    }

    if (dwFlags & MCI_NOTIFY as DWORD) != 0 {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return 0;
}

unsafe extern "C" fn MCICDA_SetDoor(mut wDevID: UINT, mut open: BOOL) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    let mut br: DWORD = 0;
    TRACE!(
        "(%04x, %s) !\n",
        wDevID,
        if open != 0 {
            b"OPEN\0".as_ptr() as *const i8
        } else {
            b"CLOSE\0".as_ptr() as *const i8
        }
    );
    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if device_io(
        (*wmcda).handle,
        (if open != 0 {
            IOCTL_STORAGE_EJECT_MEDIA
        } else {
            IOCTL_STORAGE_LOAD_MEDIA
        }) as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        &raw mut br,
        core::ptr::null_mut(),
    ) == 0
    {
        return MCIERR_HARDWARE as DWORD;
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MCICDA_Set(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_SET_PARMS,
) -> DWORD {
    let mut wmcda: *mut WINE_MCICDAUDIO = MCICDA_GetOpenDrv(wDevID);
    WINE_TRACE!("(%04X, %08lX, %p);\n", wDevID, dwFlags, lpParms);
    if wmcda.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if dwFlags & MCI_SET_DOOR_OPEN as DWORD != 0 {
        MCICDA_SetDoor(wDevID, (TRUE) as BOOL);
    }
    if dwFlags & MCI_SET_DOOR_CLOSED as DWORD != 0 {
        MCICDA_SetDoor(wDevID, (FALSE) as BOOL);
    }
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if dwFlags & MCI_SET_TIME_FORMAT as DWORD != 0 {
        match (*lpParms).dwTimeFormat {
            MCI_FORMAT_MILLISECONDS => {
                WINE_TRACE!("MCI_FORMAT_MILLISECONDS !\n");
            }
            MCI_FORMAT_MSF => {
                WINE_TRACE!("MCI_FORMAT_MSF !\n");
            }
            MCI_FORMAT_TMSF => {
                WINE_TRACE!("MCI_FORMAT_TMSF !\n");
            }
            _ => return MCIERR_BAD_TIME_FORMAT as DWORD,
        }
        (*wmcda).dwTimeFormat = (*lpParms).dwTimeFormat;
    }
    if dwFlags & MCI_SET_AUDIO as DWORD != 0 {
        WINE_TRACE!("SET_AUDIO %lX %lx\n", dwFlags, (*lpParms).dwAudio);
    }
    if dwFlags & MCI_NOTIFY as DWORD != 0 {
        MCICDA_Notify((*lpParms).dwCallback, wmcda, MCI_NOTIFY_SUCCESSFUL);
    }
    return 0 as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn MCICDA_DriverProc(
    mut dwDevID: DWORD_PTR,
    mut hDriv: HDRVR,
    mut wMsg: UINT,
    mut dwParam1: LPARAM,
    mut dwParam2: LPARAM,
) -> LRESULT {
    match wMsg {
        DRV_LOAD => return 1 as LRESULT,
        DRV_FREE => return 1 as LRESULT,
        DRV_OPEN => {
            return MCICDA_drvOpen(
                dwParam1 as LPCWSTR,
                dwParam2 as LPMCI_OPEN_DRIVER_PARMSW,
            ) as LRESULT;
        }
        DRV_CLOSE => {
            return MCICDA_drvClose(dwDevID as DWORD) as LRESULT;
        }
        DRV_ENABLE => return 1 as LRESULT,
        DRV_DISABLE => return 1 as LRESULT,
        DRV_QUERYCONFIGURE => return 1 as LRESULT,
        DRV_CONFIGURE => {
            MessageBoxA(
                0 as *mut HWND__,
                b"MCI audio CD driver !\0".as_ptr() as *const i8,
                b"Wine Driver\0".as_ptr() as *const i8,
                MB_OK as UINT,
            );
            return 1 as LRESULT;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        _ => {}
    }

    if dwDevID == 0xFFFFFFFF {
        return MCIERR_UNSUPPORTED_FUNCTION as LRESULT;
    }

    match wMsg {
        MCI_OPEN_DRIVER => {
            return MCICDA_Open(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_OPEN_PARMSW,
            ) as LRESULT;
        }
        MCI_CLOSE_DRIVER => {
            return MCICDA_Close(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_GETDEVCAPS => {
            return MCICDA_GetDevCaps(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GETDEVCAPS_PARMS,
            ) as LRESULT;
        }
        MCI_INFO => {
            return MCICDA_Info(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_INFO_PARMSW,
            ) as LRESULT;
        }
        MCI_STATUS => {
            return MCICDA_Status(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_STATUS_PARMS,
            ) as LRESULT;
        }
        MCI_SET => {
            return MCICDA_Set(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_SET_PARMS,
            ) as LRESULT;
        }
        MCI_PLAY => {
            return MCICDA_Play(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_PLAY_PARMS,
            ) as LRESULT;
        }
        MCI_STOP => {
            return MCICDA_Stop(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_PAUSE => {
            return MCICDA_Pause(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_RESUME => {
            return MCICDA_Resume(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_SEEK => {
            return MCICDA_Seek(
                dwDevID as UINT,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_SEEK_PARMS,
            ) as LRESULT;
        }
        /* commands that should report an error as they are not supported in
         * the native version */
        MCI_RECORD | MCI_LOAD | MCI_SAVE => {
            return MCIERR_UNSUPPORTED_FUNCTION as LRESULT;
        }
        MCI_BREAK
        | MCI_FREEZE
        | MCI_PUT
        | MCI_REALIZE
        | MCI_UNFREEZE
        | MCI_UPDATE
        | MCI_WHERE
        | MCI_STEP
        | MCI_SPIN
        | MCI_ESCAPE
        | MCI_COPY
        | MCI_CUT
        | MCI_DELETE
        | MCI_PASTE
        | MCI_WINDOW => {
            TRACE!("Unsupported command [0x%x]\n", wMsg);
        }
        MCI_OPEN | MCI_CLOSE => {
            ERR!("Shouldn't receive a MCI_OPEN or CLOSE message\n");
        }
        _ => {
            TRACE!("Sending msg [0x%x] to default driver proc\n", wMsg);
            return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2);
        }
    }
    return MCIERR_UNRECOGNIZED_COMMAND as LRESULT;
}
