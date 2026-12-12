// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_082DF83F7135: [u16; 13] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0020, 0x0057, 0x0061, 0x0076, 0x0065, 0x0020,
    0x0049, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_367CD69DFD7C: [u16; 20] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0027, 0x0073, 0x0020, 0x0061, 0x0075, 0x0064,
    0x0069, 0x006F, 0x0020, 0x0070, 0x006C, 0x0061, 0x0079, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_B6DD0EEC8B07: [u16; 14] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0020, 0x0057, 0x0061, 0x0076, 0x0065, 0x0020,
    0x004F, 0x0075, 0x0074, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "mciwave";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WINE_MCIWAVE {
    pub wDevID: UINT,
    pub hWave: HANDLE,
    pub nUseCount: i32,
    pub hFile: HMMIO,
    pub wNotifyDeviceID: MCIDEVICEID,
    pub hCallback: HANDLE,
    pub lpFileName: LPWSTR,
    pub wfxRef: WAVEFORMATEX,
    pub lpWaveFormat: LPWAVEFORMATEX,
    pub fInput: BOOL,
    pub wInput: WORD,
    pub wOutput: WORD,
    pub dwStatus: WORD,
    pub dwMciTimeFormat: DWORD,
    pub dwPosition: DWORD,
    pub hEvent: HANDLE,
    pub dwEventCount: LONG,
    pub ckMainRIFF: MMCKINFO,
    pub ckWaveData: MMCKINFO,
}

pub type PWINE_MCIWAVE = *mut WINE_MCIWAVE;

pub type async_cmd = Option<unsafe extern "C" fn(
    wDevID: MCIDEVICEID,
    dwFlags: DWORD_PTR,
    pmt: DWORD_PTR,
    evt: HANDLE,
) -> DWORD>;

#[repr(C)]
pub struct SCA {
    pub cmd: async_cmd,
    pub evt: HANDLE,
    pub wDevID: UINT,
    pub dwParam1: DWORD_PTR,
    pub dwParam2: DWORD_PTR,
}

// static DWORD WAVE_mciResume(UINT wDevID, DWORD dwFlags, LPMCI_GENERIC_PARMS lpParms);
// (forward prototype only; the function itself is translated separately)


unsafe extern "system" fn MCI_SCAStarter(arg: LPVOID) -> DWORD {
    let sca: *mut SCA = arg as *mut SCA;
    let mut ret: DWORD = 0;
    WINE_TRACE!("In thread before async command (%08x,%08Ix,%08Ix)\n", (*sca).wDevID, (*sca).dwParam1, (*sca).dwParam2);
    ret = ((*sca).cmd.unwrap_unchecked())(
        (*sca).wDevID as MCIDEVICEID,
        (*sca).dwParam1 | MCI_WAIT as DWORD_PTR,
        (*sca).dwParam2,
        (*sca).evt,
    );
    WINE_TRACE!("In thread after async command (%08x,%08Ix,%08Ix)\n", (*sca).wDevID, (*sca).dwParam1, (*sca).dwParam2);
    free(sca as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn MCI_SendCommandAsync(
    mut wDevID: UINT,
    mut cmd: async_cmd,
    mut dwParam1: DWORD_PTR,
    mut dwParam2: DWORD_PTR,
    mut size: UINT,
) -> DWORD {
    let mut handles: [HANDLE; 2] = [core::ptr::null_mut(); 2];
    let mut sca: *mut SCA = malloc(
        core::mem::size_of::<SCA>() + size as usize,
    ) as *mut SCA;

    if sca == core::ptr::null_mut() {
        return MCIERR_OUT_OF_MEMORY;
    }

    (*sca).wDevID = wDevID;
    (*sca).cmd = cmd;
    (*sca).dwParam1 = dwParam1;

    if size != 0 && dwParam2 != 0 {
        (*sca).dwParam2 = (sca as DWORD_PTR)
            .wrapping_add(core::mem::size_of::<SCA>() as DWORD_PTR);
        /* copy structure passed by program in dwParam2 to be sure
         * we can still use it whatever the program does
         */
        memcpy(
            (*sca).dwParam2 as LPVOID,
            dwParam2 as LPVOID,
            size as usize,
        );
    } else {
        (*sca).dwParam2 = dwParam2;
    }

    handles[1] = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );
    (*sca).evt = handles[1];
    if (*sca).evt.is_null() || {
        handles[0] = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(MCI_SCAStarter),
            sca as LPVOID,
            0,
            core::ptr::null_mut(),
        );
        handles[0] == core::ptr::null_mut()
    } {
        WARN!("Couldn't allocate thread for async command handling, sending synchronously\n");
        if !handles[1].is_null() {
            CloseHandle(handles[1]);
        }
        (*sca).evt = core::ptr::null_mut();
        return MCI_SCAStarter((sca).cast());
    }

    SetThreadPriority(handles[0], (THREAD_PRIORITY_TIME_CRITICAL as i32));
    /* wait until either:
     * - the thread has finished (handles[0], likely an error)
     * - init phase of async command is done (handles[1])
     */
    WaitForMultipleObjects(
        2,
        core::ptr::addr_of_mut!(handles) as *const HANDLE,
        (FALSE) as BOOL,
        INFINITE,
    );
    CloseHandle(handles[0]);
    CloseHandle(handles[1]);
    return 0;
}

unsafe extern "C" fn WAVE_drvOpen(str: LPCWSTR, modp: LPMCI_OPEN_DRIVER_PARMSW) -> LRESULT {
    let mut wmw: *mut WINE_MCIWAVE;

    if modp.is_null() {
        return 0xFFFFFFFF as LRESULT;
    }

    wmw = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<WINE_MCIWAVE>() as SIZE_T,
    ) as *mut WINE_MCIWAVE;

    if wmw.is_null() {
        return 0 as LRESULT;
    }

    (*wmw).wDevID = (*modp).wDeviceID;
    mciSetDriverData((*wmw).wDevID, wmw as DWORD_PTR);
    (*modp).wCustomCommandTable = MCI_NO_COMMAND_TABLE as UINT;
    (*modp).wType = MCI_DEVTYPE_WAVEFORM_AUDIO as UINT;

    (*wmw).wfxRef.wFormatTag = WAVE_FORMAT_PCM as WORD;
    (*wmw).wfxRef.nChannels = 1 as WORD;
    (*wmw).wfxRef.nSamplesPerSec = 11025 as DWORD;
    (*wmw).wfxRef.nAvgBytesPerSec = 11025 as DWORD;
    (*wmw).wfxRef.nBlockAlign = 1 as WORD;
    (*wmw).wfxRef.wBitsPerSample = 8 as WORD;
    (*wmw).wfxRef.cbSize = 0 as WORD;

    return (*modp).wDeviceID as LRESULT;
}

unsafe extern "C" fn WAVE_drvClose(mut dwDevID: MCIDEVICEID) -> LRESULT {
    let mut wmw: *mut WINE_MCIWAVE = mciGetDriverData(dwDevID as UINT) as *mut WINE_MCIWAVE;

    if !wmw.is_null() {
        free(wmw as *mut ::core::ffi::c_void);
        mciSetDriverData(dwDevID as UINT, 0 as DWORD_PTR);
        return 1 as LRESULT;
    }
    return (if dwDevID == 0xFFFFFFFF {
        1
    } else {
        0
    }) as LRESULT;
}

unsafe extern "C" fn WAVE_mciGetOpenDev(wDevID: MCIDEVICEID) -> *mut WINE_MCIWAVE {
    let mut wmw: *mut WINE_MCIWAVE = mciGetDriverData(wDevID as UINT) as *mut WINE_MCIWAVE;

    if wmw.is_null() || (*wmw).nUseCount == 0 {
        WARN!("Invalid wDevID=%u\n", wDevID);
        return core::ptr::null_mut();
    }
    return wmw;
}

unsafe extern "C" fn WAVE_mciNotify(hWndCallBack: DWORD_PTR, wmw: *mut WINE_MCIWAVE, wStatus: UINT) {
    /* We simply save one parameter by not passing the wDevID local
     * to the command.  They are the same (via mciGetDriverData).
     */
    let wDevID: MCIDEVICEID = (*wmw).wNotifyDeviceID;
    let old: HANDLE = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*wmw).hCallback) as *mut *mut ::core::ffi::c_void,
        core::ptr::null_mut(),
    ) as HANDLE;
    if !old.is_null() {
        mciDriverNotify(old as HWND, wDevID as UINT, MCI_NOTIFY_SUPERSEDED as UINT);
    }
    mciDriverNotify(HWND_32!(LOWORD!(hWndCallBack)), wDevID as UINT, wStatus);
}

unsafe extern "C" fn WAVE_ConvertByteToTimeFormat(wmw: *mut WINE_MCIWAVE, val: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    match (*wmw).dwMciTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            ret = MulDiv(
                val as i32,
                1000 as i32,
                (*(*wmw).lpWaveFormat).nAvgBytesPerSec as i32,
            ) as DWORD;
        }
        MCI_FORMAT_BYTES => {
            ret = val;
        }
        MCI_FORMAT_SAMPLES => {
            ret = MulDiv(
                val as i32,
                (*(*wmw).lpWaveFormat).nSamplesPerSec as i32,
                (*(*wmw).lpWaveFormat).nAvgBytesPerSec as i32,
            ) as DWORD;
        }
        _ => {
            WARN!("Bad time format %lu!\n", (*wmw).dwMciTimeFormat);
        }
    }

    TRACE!(
        "val=%lu=0x%08lx [tf=%lu] => ret=%lu\n",
        val,
        val,
        (*wmw).dwMciTimeFormat,
        ret
    );

    return ret;
}

unsafe extern "C" fn WAVE_ConvertTimeFormatToByte(wmw: *mut WINE_MCIWAVE, val: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    match (*wmw).dwMciTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            ret = MulDiv(
                val as i32,
                (*(*wmw).lpWaveFormat).nAvgBytesPerSec as i32,
                1000 as i32,
            ) as DWORD;
            if ret > (*wmw).ckWaveData.cksize
                && val == WAVE_ConvertByteToTimeFormat(wmw, (*wmw).ckWaveData.cksize)
            {
                ret = (*wmw).ckWaveData.cksize;
            }
        }
        MCI_FORMAT_BYTES => {
            ret = val;
        }
        MCI_FORMAT_SAMPLES => {
            ret = MulDiv(
                val as i32,
                (*(*wmw).lpWaveFormat).nAvgBytesPerSec as i32,
                (*(*wmw).lpWaveFormat).nSamplesPerSec as i32,
            ) as DWORD;
        }
        _ => {
            WARN!("Bad time format %lu!\n", (*wmw).dwMciTimeFormat);
        }
    }

    return ret;
}

unsafe extern "C" fn WAVE_mciReadFmt(wmw: *mut WINE_MCIWAVE, pckMainRIFF: *const MMCKINFO) -> DWORD {
    let mut mmckInfo: MMCKINFO = core::mem::zeroed();
    let mut r: LONG;
    let mut pwfx: LPWAVEFORMATEX;

    mmckInfo.ckid = mmioFOURCC!('f' as i32, 'm' as i32, 't' as i32, ' ' as i32) as FOURCC;
    if mmioDescend((*wmw).hFile, &mut mmckInfo, pckMainRIFF, MMIO_FINDCHUNK) != 0 {
        return MCIERR_INVALID_FILE;
    }

    pwfx = malloc(mmckInfo.cksize as usize) as LPWAVEFORMATEX;
    if pwfx.is_null() {
        return MCIERR_OUT_OF_MEMORY;
    }

    r = mmioRead((*wmw).hFile, pwfx as HPSTR, mmckInfo.cksize as LONG);
    if r < 0 || (r as usize) < core::mem::size_of::<PCMWAVEFORMAT>() {
        free(pwfx as *mut core::ffi::c_void);
        return MCIERR_INVALID_FILE;
    }

    if r as usize >= core::mem::size_of::<WAVEFORMATEX>() {
        TRACE!("cbSize=%u !\n", (*pwfx).cbSize);
    }
    if (*pwfx).wFormatTag != (WAVE_FORMAT_PCM as u16)
        && ((r as usize) < core::mem::size_of::<WAVEFORMATEX>()
            || (r as usize) < core::mem::size_of::<WAVEFORMATEX>().wrapping_add((*pwfx).cbSize as usize))
    {
        free(pwfx as *mut core::ffi::c_void);
        return MCIERR_INVALID_FILE;
    }
    (*wmw).lpWaveFormat = pwfx;

    mmioAscend((*wmw).hFile, &mut mmckInfo, 0);
    (*wmw).ckWaveData.ckid = mmioFOURCC!('d' as i32, 'a' as i32, 't' as i32, 'a' as i32) as FOURCC;
    if mmioDescend((*wmw).hFile, core::ptr::addr_of_mut!((*wmw).ckWaveData), pckMainRIFF, MMIO_FINDCHUNK) != 0 {
        return MCIERR_INVALID_FILE;
    }
    return 0;
}

unsafe extern "C" fn WAVE_mciDefaultFmt(wmw: *mut WINE_MCIWAVE) {
    (*wmw).lpWaveFormat = core::ptr::addr_of_mut!((*wmw).wfxRef) as LPWAVEFORMATEX;
    (*(*wmw).lpWaveFormat).wFormatTag = WAVE_FORMAT_PCM as WORD;
    (*(*wmw).lpWaveFormat).nChannels = 1 as WORD;
    (*(*wmw).lpWaveFormat).nSamplesPerSec = 11025 as DWORD;
    (*(*wmw).lpWaveFormat).nAvgBytesPerSec = 11025 as DWORD;
    (*(*wmw).lpWaveFormat).nBlockAlign = 1 as WORD;
    (*(*wmw).lpWaveFormat).wBitsPerSample = 8 as WORD;
    (*(*wmw).lpWaveFormat).cbSize = 0 as WORD;
}

unsafe extern "C" fn WAVE_mciCreateRIFFSkeleton(wmw: *mut WINE_MCIWAVE) -> DWORD {
    let mut ckWaveFormat: MMCKINFO = core::mem::zeroed();
    let lpckRIFF: LPMMCKINFO = core::ptr::addr_of_mut!((*wmw).ckMainRIFF);
    let lpckWaveData: LPMMCKINFO = core::ptr::addr_of_mut!((*wmw).ckWaveData);

    'err: {
        (*lpckRIFF).ckid = FOURCC_RIFF;
        (*lpckRIFF).fccType = mmioFOURCC!('W', 'A', 'V', 'E');
        (*lpckRIFF).cksize = 0;

        if (MMSYSERR_NOERROR as MMRESULT)
            != mmioCreateChunk((*wmw).hFile, lpckRIFF, MMIO_CREATERIFF as UINT)
        {
            break 'err;
        }

        ckWaveFormat.fccType = 0;
        ckWaveFormat.ckid = mmioFOURCC!('f', 'm', 't', ' ');
        ckWaveFormat.cksize = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;

        /* Set wave format accepts PCM only, however open an
         * existing ADPCM file, record into it and the MCI will
         * happily save back in that format. */
        if (*(*wmw).lpWaveFormat).wFormatTag as i32 == WAVE_FORMAT_PCM as i32 {
            if (*(*wmw).lpWaveFormat).nBlockAlign as i32
                != (*(*wmw).lpWaveFormat).nChannels as i32
                    * (*(*wmw).lpWaveFormat).wBitsPerSample as i32
                    / 8
            {
                let size: WORD = ((*(*wmw).lpWaveFormat).nChannels as i32
                    * (*(*wmw).lpWaveFormat).wBitsPerSample as i32
                    / 8) as WORD;
                WARN!(
                    "Incorrect nBlockAlign (%d), setting it to %d\n",
                    (*(*wmw).lpWaveFormat).nBlockAlign,
                    size
                );
                (*(*wmw).lpWaveFormat).nBlockAlign = size;
            }
            if (*(*wmw).lpWaveFormat).nAvgBytesPerSec
                != (*(*wmw).lpWaveFormat)
                    .nSamplesPerSec
                    .wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD)
            {
                let speed: DWORD = (*(*wmw).lpWaveFormat)
                    .nSamplesPerSec
                    .wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD);
                WARN!(
                    "Incorrect nAvgBytesPerSec (%ld), setting it to %ld\n",
                    (*(*wmw).lpWaveFormat).nAvgBytesPerSec,
                    speed
                );
                (*(*wmw).lpWaveFormat).nAvgBytesPerSec = speed;
            }
        }

        if (*wmw).lpWaveFormat == core::ptr::addr_of_mut!((*wmw).wfxRef) {
            let pwfx: LPWAVEFORMATEX = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY as DWORD,
                core::mem::size_of::<WAVEFORMATEX>() as SIZE_T,
            ) as LPWAVEFORMATEX;
            if pwfx.is_null() {
                return MCIERR_OUT_OF_MEMORY as DWORD;
            }
            /* Set wave format accepts PCM only so the size is known. */
            assert!(((*wmw).wfxRef.wFormatTag as i32) == WAVE_FORMAT_PCM as i32);
            *pwfx = (*wmw).wfxRef;
            (*wmw).lpWaveFormat = pwfx;
        }

        if (MMSYSERR_NOERROR as MMRESULT)
            != mmioCreateChunk((*wmw).hFile, core::ptr::addr_of_mut!(ckWaveFormat), 0 as UINT)
        {
            break 'err;
        }

        if -(1 as LONG)
            == mmioWrite(
                (*wmw).hFile,
                (*wmw).lpWaveFormat as *const i8,
                (if (WAVE_FORMAT_PCM as i32) == (*(*wmw).lpWaveFormat).wFormatTag as i32 {
                    core::mem::size_of::<PCMWAVEFORMAT>()
                } else {
                    core::mem::size_of::<WAVEFORMATEX>()
                        .wrapping_add((*(*wmw).lpWaveFormat).cbSize as usize)
                }) as LONG,
            )
        {
            break 'err;
        }

        if (MMSYSERR_NOERROR as MMRESULT)
            != mmioAscend((*wmw).hFile, core::ptr::addr_of_mut!(ckWaveFormat), 0 as UINT)
        {
            break 'err;
        }

        (*lpckWaveData).cksize = 0;
        (*lpckWaveData).fccType = 0;
        (*lpckWaveData).ckid = mmioFOURCC!('d', 'a', 't', 'a');

        /* create data chunk */
        if (MMSYSERR_NOERROR as MMRESULT)
            != mmioCreateChunk((*wmw).hFile, lpckWaveData, 0 as UINT)
        {
            break 'err;
        }

        return 0 as DWORD;
    }

    /* mciClose takes care of wmw->lpWaveFormat. */
    return MCIERR_INVALID_FILE as DWORD;
}

unsafe extern "C" fn create_tmp_file(hFile: *mut HMMIO, pszTmpFileName: *mut LPWSTR) -> DWORD {
    let mut szTmpPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szPrefix: [WCHAR; 4] = [0; 4];
    let mut dwRet: DWORD = MMSYSERR_NOERROR;

    szPrefix[0 as usize] = 'M' as WCHAR;
    szPrefix[1 as usize] = 'C' as WCHAR;
    szPrefix[2 as usize] = 'I' as WCHAR;
    szPrefix[3 as usize] = '\0' as WCHAR;

    if GetTempPathW(
        ARRAY_SIZE!(szTmpPath) as DWORD,
        core::ptr::addr_of_mut!(szTmpPath) as *mut WCHAR as LPWSTR,
    ) == 0
    {
        WARN!("can't retrieve temp path!\n");
        *pszTmpFileName = core::ptr::null_mut::<WCHAR>();
        return MCIERR_FILE_NOT_FOUND;
    }

    *pszTmpFileName = calloc(
        (1 as usize) as _,
        (MAX_PATH as usize * core::mem::size_of::<WCHAR>()) as _,
    ) as LPWSTR;
    if GetTempFileNameW(
        core::ptr::addr_of_mut!(szTmpPath) as *mut WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!(szPrefix) as *mut WCHAR as LPCWSTR,
        0 as UINT,
        *pszTmpFileName,
    ) == 0
    {
        WARN!("can't retrieve temp file name!\n");
        free(*pszTmpFileName as *mut core::ffi::c_void);
        return MCIERR_FILE_NOT_FOUND;
    }

    if !(*pszTmpFileName).is_null()
        && *(*pszTmpFileName).offset(0 as isize) != 0
    {
        *hFile = mmioOpenW(
            *pszTmpFileName,
            core::ptr::null_mut::<_MMIOINFO>(),
            (MMIO_ALLOCBUF | MMIO_READWRITE | MMIO_CREATE) as DWORD,
        );
        if *hFile == core::ptr::null_mut() {
            WARN!(
                "can't create file=%s!\n",
                debugstr_w(*pszTmpFileName as *const WCHAR)
            );
            /* temporary file could not be created. clean filename. */
            free(*pszTmpFileName as *mut core::ffi::c_void);
            dwRet = MCIERR_FILE_NOT_FOUND;
        }
    }
    return dwRet;
}

unsafe extern "C" fn WAVE_mciOpenFile(wmw: *mut WINE_MCIWAVE, filename: LPCWSTR) -> LRESULT {
    let mut dwRet: LRESULT = (MMSYSERR_NOERROR) as LRESULT;
    let mut fn_0: LPWSTR;

    fn_0 = wcsdup(filename as *const wchar_t) as LPWSTR;
    if fn_0.is_null() {
        return (MCIERR_OUT_OF_MEMORY) as LRESULT;
    }
    free((*wmw).lpFileName as *mut ::core::ffi::c_void);
    (*wmw).lpFileName = fn_0;

    if *filename.offset(0 as isize) != 0 {
        (*wmw).hFile = mmioOpenW(
            filename as LPWSTR,
            core::ptr::null_mut(),
            (MMIO_ALLOCBUF | MMIO_DENYWRITE | MMIO_READ) as DWORD,
        );

        if (*wmw).hFile == core::ptr::null_mut() {
            WARN!("can't find file=%s!\n", debugstr_w(filename as *const WCHAR));
            dwRet = (MCIERR_FILE_NOT_FOUND) as LRESULT;
        } else {
            let lpckMainRIFF: LPMMCKINFO = core::ptr::addr_of_mut!((*wmw).ckMainRIFF);

            /* make sure we're at the beginning of the file */
            mmioSeek((*wmw).hFile, 0, (SEEK_SET as i32));

            /* first reading of this file. read the waveformat chunk */
            if mmioDescend(
                (*wmw).hFile,
                lpckMainRIFF,
                core::ptr::null::<MMCKINFO>(),
                0,
            ) != 0
            {
                dwRet = (MCIERR_INVALID_FILE) as LRESULT;
            } else {
                if (*lpckMainRIFF).ckid != FOURCC_RIFF
                    || (*lpckMainRIFF).fccType != mmioFOURCC!('W' as u8, 'A' as u8, 'V' as u8, 'E' as u8)
                {
                    dwRet = (MCIERR_INVALID_FILE) as LRESULT;
                } else {
                    dwRet = WAVE_mciReadFmt(wmw, lpckMainRIFF) as LRESULT;
                }
            }
        }
    }
    return dwRet;
}

unsafe extern "C" fn WAVE_mciOpen(
    mut wDevID: MCIDEVICEID,
    mut dwFlags: DWORD,
    mut lpOpenParms: LPMCI_WAVE_OPEN_PARMSW,
) -> LRESULT {
    let mut dwRet: DWORD = 0;
    let mut wmw: *mut WINE_MCIWAVE = mciGetDriverData(wDevID as UINT) as *mut WINE_MCIWAVE;
    TRACE!("(%04X, %08lX, %p)\n", wDevID, dwFlags, lpOpenParms);
    if lpOpenParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as LRESULT;
    }
    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as LRESULT;
    }
    if (dwFlags & MCI_OPEN_SHAREABLE as DWORD) != 0 {
        return MCIERR_UNSUPPORTED_FUNCTION as LRESULT;
    }
    if (*wmw).nUseCount > 0 {
        /* The driver is already opened on this channel
         * Wave driver cannot be shared
         */
        return MCIERR_DEVICE_OPEN as LRESULT;
    }
    (*wmw).nUseCount += 1;
    (*wmw).wOutput = WAVE_MAPPER as WORD;
    (*wmw).wInput = (*wmw).wOutput;
    (*wmw).fInput = FALSE as BOOL;
    (*wmw).hWave = core::ptr::null_mut();
    ::core::ptr::write_volatile(
        &mut (*wmw).dwStatus as *mut WORD,
        MCI_MODE_NOT_READY as WORD,
    );
    (*wmw).hFile = core::ptr::null_mut();
    (*wmw).lpFileName = core::ptr::null_mut();
    (*wmw).hCallback = core::ptr::null_mut();
    WAVE_mciDefaultFmt(wmw);
    /* Logs show the native winmm calls us with 0 still in lpOpenParms.wDeviceID */
    TRACE!("wDevID=%04X (lpParams->wDeviceID=%08X)\n", wDevID, (*lpOpenParms).wDeviceID);
    (*wmw).wNotifyDeviceID = wDevID;
    if (dwFlags & MCI_OPEN_ELEMENT as DWORD) != 0 {
        if (dwFlags & MCI_OPEN_ELEMENT_ID as DWORD) != 0 {
            /* could it be that (DWORD)lpOpenParms->lpstrElementName
             * contains the hFile value ?
             */
            dwRet = MCIERR_UNRECOGNIZED_COMMAND as DWORD;
        } else {
            dwRet = WAVE_mciOpenFile(wmw, (*lpOpenParms).lpstrElementName) as DWORD;
        }
    }
    TRACE!("hFile=%p\n", (*wmw).hFile);
    if dwRet == 0 as DWORD {
        (*wmw).dwPosition = 0 as DWORD;
        ::core::ptr::write_volatile(
            &mut (*wmw).dwStatus as *mut WORD,
            MCI_MODE_STOP as WORD,
        );
        if (dwFlags & MCI_NOTIFY as DWORD) != 0 {
            WAVE_mciNotify(
                (*lpOpenParms).dwCallback,
                wmw,
                MCI_NOTIFY_SUCCESSFUL as UINT,
            );
        }
    } else {
        (*wmw).nUseCount -= 1;
        if (*wmw).hFile != core::ptr::null_mut() {
            mmioClose((*wmw).hFile, 0 as UINT);
        }
        (*wmw).hFile = core::ptr::null_mut();
        free((*wmw).lpFileName as *mut ::core::ffi::c_void);
        (*wmw).lpFileName = core::ptr::null_mut();
    }
    return dwRet as LRESULT;
}

unsafe extern "C" fn WAVE_mciCue(
    mut wDevID: MCIDEVICEID,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_GENERIC_PARMS,
) -> DWORD {
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);

    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (*wmw).dwStatus as i32 != (MCI_MODE_STOP as i32) {
        return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
    }

    if (dwFlags & (MCI_NOTIFY as DWORD) != 0) && !lpParms.is_null() {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL as UINT);
    }

    return MMSYSERR_NOERROR as DWORD;
}

unsafe extern "C" fn WAVE_mciStop(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut dwRet: DWORD = 0;
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);

    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if (*wmw).dwStatus as ::core::ffi::c_int != (MCI_MODE_STOP as i32) {
        let mut old: HANDLE = InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*wmw).hCallback) as *mut *mut ::core::ffi::c_void,
            core::ptr::null_mut(),
        ) as HANDLE;
        if !old.is_null() {
            mciDriverNotify(old as HWND, wDevID as UINT, MCI_NOTIFY_ABORTED as UINT);
        }
    }

    /* wait for playback thread (if any) to exit before processing further */
    match ((*wmw).dwStatus as ::core::ffi::c_int) as u32 {
        MCI_MODE_PAUSE | MCI_MODE_PLAY | MCI_MODE_RECORD => {
            (*wmw).dwStatus = MCI_MODE_NOT_READY as WORD;
            dwRet = (if (*wmw).fInput != 0 {
                waveInReset((*wmw).hWave as HWAVEIN)
            } else {
                waveOutReset((*wmw).hWave as HWAVEOUT)
            }) as DWORD;
            while (*wmw).dwStatus as ::core::ffi::c_int != (MCI_MODE_STOP as i32) {
                Sleep(10 as DWORD);
            }
        }
        _ => {}
    }

    /* sanity resets */
    (*wmw).dwStatus = MCI_MODE_STOP as WORD;

    if (dwFlags & MCI_NOTIFY as DWORD) != 0
        && !lpParms.is_null()
        && MMSYSERR_NOERROR as DWORD == dwRet
    {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL as UINT);
    }

    return dwRet;
}

unsafe extern "C" fn WAVE_mciClose(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut dwRet: DWORD = 0 as DWORD;
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);

    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    if (*wmw).dwStatus != MCI_MODE_STOP as WORD {
        dwRet = WAVE_mciStop(wDevID, MCI_WAIT as DWORD, lpParms);
    }

    (*wmw).nUseCount -= 1;

    if (*wmw).nUseCount == 0 as i32 {
        if (*wmw).hFile != 0 as HMMIO {
            mmioClose((*wmw).hFile, 0 as UINT);
            (*wmw).hFile = 0 as HMMIO;
        }
    }

    if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) as LPWAVEFORMATEX {
        free((*wmw).lpWaveFormat as *mut core::ffi::c_void);
    }
    (*wmw).lpWaveFormat = core::ptr::addr_of_mut!((*wmw).wfxRef) as LPWAVEFORMATEX;
    free((*wmw).lpFileName as *mut core::ffi::c_void);
    (*wmw).lpFileName = core::ptr::null_mut();

    if (dwFlags & MCI_NOTIFY as DWORD) != 0 && !lpParms.is_null() {
        WAVE_mciNotify(
            (*lpParms).dwCallback,
            wmw,
            (if dwRet == 0 as DWORD {
                MCI_NOTIFY_SUCCESSFUL
            } else {
                MCI_NOTIFY_FAILURE
            }) as UINT,
        );
    }

    return 0 as DWORD;
}

unsafe extern "system" fn WAVE_mciPlayCallback(hwo: HWAVEOUT, uMsg: UINT, dwInstance: DWORD_PTR, dwParam1: LPARAM, dwParam2: LPARAM) {
    let mut wmw: *mut WINE_MCIWAVE = dwInstance as *mut WINE_MCIWAVE;
    match uMsg {
        WOM_OPEN | WOM_CLOSE => {}
        WOM_DONE => {
            InterlockedIncrement(core::ptr::addr_of_mut!((*wmw).dwEventCount) as *mut i32);
            SetEvent((*wmw).hEvent);
        }
        _ => {
            ERR!("Unknown uMsg=%d\n", uMsg);
        }
    }
}

unsafe extern "C" fn WAVE_mciPlayWaitDone(mut wmw: *mut WINE_MCIWAVE) {
    loop {
        ResetEvent((*wmw).hEvent);
        if InterlockedDecrement(
            &raw mut (*wmw).dwEventCount as *mut ::core::ffi::c_long,
        ) >= 0 as ::core::ffi::c_long
        {
            break;
        }
        InterlockedIncrement(
            &raw mut (*wmw).dwEventCount as *mut ::core::ffi::c_long,
        );
        WaitForSingleObject((*wmw).hEvent, INFINITE as DWORD);
    }
}

unsafe extern "C" fn WAVE_mciPlay(
    wDevID: MCIDEVICEID,
    dwFlags: DWORD_PTR,
    pmt: DWORD_PTR,
    hEvent: HANDLE,
) -> DWORD {
    let mut lpParms: LPMCI_PLAY_PARMS = pmt as *mut core::ffi::c_void as LPMCI_PLAY_PARMS;
    let mut end: DWORD = 0;
    let mut bufsize: LONG = 0;
    let mut count: LONG = 0;
    let mut left: LONG = 0;
    let mut dwRet: DWORD = 0;
    let mut waveHdr: LPWAVEHDR = core::ptr::null_mut();
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut oldcb: HANDLE = core::ptr::null_mut();
    let mut whidx: i32 = 0;

    'cleanUp: {
        if wmw.is_null() {
            return MCIERR_INVALID_DEVICE_ID as DWORD;
        }
        if lpParms.is_null() {
            return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
        }

        if (*wmw).hFile == core::ptr::null_mut() {
            WARN!("Can't play: no file=%s!\n", debugstr_w((*wmw).lpFileName));
            return MCIERR_FILE_NOT_FOUND as DWORD;
        }

        if ((*wmw).dwStatus as DWORD == MCI_MODE_PAUSE as DWORD)
            && (*wmw).fInput == 0
            && (dwFlags & ((MCI_FROM | MCI_TO) as DWORD_PTR)) == 0
        {
            /* FIXME: notification is different with Resume than Play */
            return WAVE_mciResume(wDevID, dwFlags as DWORD, lpParms as LPMCI_GENERIC_PARMS);
        }

        /** This function will be called again by a thread when async is used.
         * We have to set MCI_MODE_PLAY before we do this so that the app can spin
         * on MCI_STATUS, so we have to allow it here if we're not going to start this thread.
         */
        if !((*wmw).dwStatus as DWORD == MCI_MODE_STOP as DWORD)
            && !(((*wmw).dwStatus as DWORD == MCI_MODE_PLAY as DWORD)
                && (dwFlags & (MCI_WAIT as DWORD_PTR)) != 0
                && (*wmw).hWave.is_null())
        {
            /* FIXME: Check FROM/TO parameters first. */
            /* FIXME: Play; Play [notify|wait] must hook into the running player. */
            dwRet = WAVE_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());
            if dwRet != 0 {
                return dwRet;
            }
        }

        if (*(*wmw).lpWaveFormat).wFormatTag as DWORD == WAVE_FORMAT_PCM as DWORD {
            if (*(*wmw).lpWaveFormat).nBlockAlign as i32
                != (*(*wmw).lpWaveFormat).nChannels as i32
                    * (*(*wmw).lpWaveFormat).wBitsPerSample as i32
                    / 8 as i32
            {
                WARN!(
                    "Incorrect nBlockAlign (%d), setting it to %d\n",
                    (*(*wmw).lpWaveFormat).nBlockAlign as i32,
                    (*(*wmw).lpWaveFormat).nChannels as i32
                        * (*(*wmw).lpWaveFormat).wBitsPerSample as i32
                        / 8 as i32
                );
                (*(*wmw).lpWaveFormat).nBlockAlign = ((*(*wmw).lpWaveFormat).nChannels as i32
                    * (*(*wmw).lpWaveFormat).wBitsPerSample as i32
                    / 8 as i32) as WORD;
            }
            if (*(*wmw).lpWaveFormat).nAvgBytesPerSec
                != (*(*wmw).lpWaveFormat)
                    .nSamplesPerSec
                    .wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD)
            {
                WARN!(
                    "Incorrect nAvgBytesPerSec (%ld), setting it to %ld\n",
                    (*(*wmw).lpWaveFormat).nAvgBytesPerSec,
                    (*(*wmw).lpWaveFormat)
                        .nSamplesPerSec
                        .wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD)
                );
                (*(*wmw).lpWaveFormat).nAvgBytesPerSec = (*(*wmw).lpWaveFormat)
                    .nSamplesPerSec
                    .wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD);
            }
        }

        end = (*wmw).ckWaveData.cksize;
        if dwFlags & (MCI_TO as DWORD_PTR) != 0 {
            let mut position: DWORD = WAVE_ConvertTimeFormatToByte(wmw, (*lpParms).dwTo);
            if position > end {
                return MCIERR_OUTOFRANGE as DWORD;
            }
            end = position;
        }
        if dwFlags & (MCI_FROM as DWORD_PTR) != 0 {
            let mut position: DWORD = WAVE_ConvertTimeFormatToByte(wmw, (*lpParms).dwFrom);
            if position > end {
                return MCIERR_OUTOFRANGE as DWORD;
            }
            /* Seek rounds down, so do we. */
            position /= (*(*wmw).lpWaveFormat).nBlockAlign as DWORD;
            position = position.wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD);
            (*wmw).dwPosition = position;
        }
        if end < (*wmw).dwPosition {
            return MCIERR_OUTOFRANGE as DWORD;
        }
        left = end.wrapping_sub((*wmw).dwPosition) as LONG;
        if (0 as LONG) == left {
            return MMSYSERR_NOERROR as DWORD; /* FIXME: NOTIFY */
        }

        (*wmw).fInput = FALSE as BOOL; /* FIXME: waveInOpen may have been called. */
        (*wmw).dwStatus = MCI_MODE_PLAY as WORD;

        if dwFlags & (MCI_WAIT as DWORD_PTR) == 0 {
            return MCI_SendCommandAsync(
                wDevID,
                Some(
                    WAVE_mciPlay
                        as unsafe extern "C" fn(MCIDEVICEID, DWORD_PTR, DWORD_PTR, HANDLE) -> DWORD,
                ),
                dwFlags,
                lpParms as DWORD_PTR,
                core::mem::size_of::<MCI_PLAY_PARMS>() as UINT,
            );
        }

        oldcb = InterlockedExchangePointer(
            &raw mut (*wmw).hCallback as *mut *mut core::ffi::c_void,
            if dwFlags & (MCI_NOTIFY as DWORD_PTR) != 0 {
                HWND_32!(LOWORD!((*lpParms).dwCallback)) as *mut core::ffi::c_void
            } else {
                core::ptr::null_mut()
            },
        ) as HANDLE;
        if !oldcb.is_null() {
            mciDriverNotify(oldcb as HWND, wDevID as UINT, MCI_NOTIFY_ABORTED as UINT);
        }
        oldcb = core::ptr::null_mut();

        /* go back to beginning of chunk plus the requested position */
        /* FIXME: I'm not sure this is correct, notably because some data linked to
         * the decompression state machine will not be correctly initialized.
         * try it this way (other way would be to decompress from 0 up to dwPosition
         * and to start sending to hWave when dwPosition is reached)
         */
        mmioSeek(
            (*wmw).hFile,
            (*wmw).ckWaveData.dwDataOffset.wrapping_add((*wmw).dwPosition) as LONG,
            SEEK_SET as i32,
        ); /* >= 0 */

        dwRet = waveOutOpen(
            &raw mut (*wmw).hWave as LPHWAVEOUT,
            (*wmw).wOutput as UINT,
            (*wmw).lpWaveFormat as LPCWAVEFORMATEX,
            (WAVE_mciPlayCallback as usize) as DWORD_PTR,
            wmw as DWORD_PTR,
            CALLBACK_FUNCTION as DWORD,
        ) as DWORD;

        if dwRet != 0 as DWORD {
            /* (error path) */
            dwRet = MCIERR_DEVICE_OPEN as DWORD;
            (*wmw).hWave = core::ptr::null_mut();
            break 'cleanUp;
        }

        /* make it so that 3 buffers per second are needed */
        bufsize = WAVE_ALIGN_ON_BLOCK!(
            wmw,
            (*(*wmw).lpWaveFormat).nAvgBytesPerSec / (3 as DWORD),
        );

        waveHdr = malloc(
            (2 as usize)
                .wrapping_mul(core::mem::size_of::<WAVEHDR>())
                .wrapping_add((2 as LONG * bufsize) as usize),
        ) as LPWAVEHDR;
        (*waveHdr.offset(0 as isize)).lpData = (waveHdr as *mut core::ffi::c_char)
            .offset(
                (2 as usize).wrapping_mul(core::mem::size_of::<WAVEHDR>())
                    as isize,
            ) as LPSTR;
        (*waveHdr.offset(1 as isize)).lpData = (waveHdr as *mut core::ffi::c_char)
            .offset(
                (2 as usize).wrapping_mul(core::mem::size_of::<WAVEHDR>()) as isize,
            )
            .offset(bufsize as isize) as LPSTR;

        (*waveHdr.offset(1 as isize)).dwUser = 0 as DWORD_PTR;
        (*waveHdr.offset(0 as isize)).dwUser =
            (*waveHdr.offset(1 as isize)).dwUser;

        (*waveHdr.offset(1 as isize)).dwLoops = 0 as DWORD;
        (*waveHdr.offset(0 as isize)).dwLoops =
            (*waveHdr.offset(1 as isize)).dwLoops;

        (*waveHdr.offset(1 as isize)).dwFlags = 0 as DWORD;
        (*waveHdr.offset(0 as isize)).dwFlags =
            (*waveHdr.offset(1 as isize)).dwFlags;

        (*waveHdr.offset(1 as isize)).dwBufferLength = bufsize as DWORD;
        (*waveHdr.offset(0 as isize)).dwBufferLength =
            (*waveHdr.offset(1 as isize)).dwBufferLength;

        if waveOutPrepareHeader(
            (*wmw).hWave as HWAVEOUT,
            waveHdr.offset(0 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        ) != 0
            || waveOutPrepareHeader(
                (*wmw).hWave as HWAVEOUT,
                waveHdr.offset(1 as isize) as LPWAVEHDR,
                core::mem::size_of::<WAVEHDR>() as UINT,
            ) != 0
        {
            dwRet = MCIERR_INTERNAL as DWORD;
            break 'cleanUp;
        }

        whidx = 0 as i32;
        (*wmw).hEvent = CreateEventW(
            core::ptr::null_mut(),
            FALSE as BOOL,
            FALSE as BOOL,
            core::ptr::null(),
        );
        if (*wmw).hEvent.is_null() {
            dwRet = MCIERR_OUT_OF_MEMORY as DWORD;
            break 'cleanUp;
        }
        (*wmw).dwEventCount = 1 as LONG; /* for first buffer */

        /* just a hint for the play thread */
        if !hEvent.is_null() {
            SetEvent(hEvent);
        }

        /* FIXME: this doesn't work if wmw->dwPosition != 0 */
        while left > (0 as LONG)
            && (*wmw).dwStatus as DWORD != MCI_MODE_STOP as DWORD
            && (*wmw).dwStatus as DWORD != MCI_MODE_NOT_READY as DWORD
        {
            count = mmioRead(
                (*wmw).hFile,
                (*waveHdr.offset(whidx as isize)).lpData as HPSTR,
                min!(bufsize, left),
            ) as LONG;
            /* (count < 1 means end of data) */
            if count < (1 as LONG) {
                break;
            }
            /* count is always <= bufsize, so this is correct regarding the
             * waveOutPrepareHeader function
             */
            (*waveHdr.offset(whidx as isize)).dwBufferLength = count as DWORD;
            (*waveHdr.offset(whidx as isize)).dwFlags &= !(WHDR_DONE as DWORD);
            /* the write is done asynchronously, wait for the callback */
            dwRet = waveOutWrite(
                (*wmw).hWave as HWAVEOUT,
                waveHdr.offset(whidx as isize) as LPWAVEHDR,
                core::mem::size_of::<WAVEHDR>() as UINT,
            ) as DWORD;
            if dwRet != 0 {
                ERR!("Aborting play loop, WODM_WRITE error %ld\n", dwRet);
                dwRet = MCIERR_HARDWARE as DWORD;
                break;
            }
            left -= count;
            (*wmw).dwPosition = (*wmw).dwPosition.wrapping_add(count as DWORD);
            /* InterlockedDecrement if and only if waveOutWrite is successful */
            WAVE_mciPlayWaitDone(wmw);
            whidx ^= 1 as i32;
        }

        WAVE_mciPlayWaitDone(wmw); /* to balance first buffer */

        /* just to get rid of some race conditions between play, stop and pause */
        waveOutReset((*wmw).hWave as HWAVEOUT);

        waveOutUnprepareHeader(
            (*wmw).hWave as HWAVEOUT,
            waveHdr.offset(0 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        );
        waveOutUnprepareHeader(
            (*wmw).hWave as HWAVEOUT,
            waveHdr.offset(1 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        );
    }

    /* cleanUp: */
    if dwFlags & (MCI_NOTIFY as DWORD_PTR) != 0 {
        oldcb = InterlockedExchangePointer(
            &raw mut (*wmw).hCallback as *mut *mut core::ffi::c_void,
            core::ptr::null_mut(),
        ) as HANDLE;
    }

    free(waveHdr as *mut core::ffi::c_void);

    if !(*wmw).hWave.is_null() {
        waveOutClose((*wmw).hWave as HWAVEOUT);
        (*wmw).hWave = core::ptr::null_mut();
    }
    CloseHandle((*wmw).hEvent);
    (*wmw).hEvent = core::ptr::null_mut();

    (*wmw).dwStatus = MCI_MODE_STOP as WORD;

    /* Let the potentially asynchronous commands support FAILURE notification. */
    if !oldcb.is_null() {
        mciDriverNotify(
            oldcb as HWND,
            wDevID as UINT,
            (if dwRet != 0 {
                MCI_NOTIFY_FAILURE
            } else {
                MCI_NOTIFY_SUCCESSFUL
            }) as UINT,
        );
    }

    return dwRet;
}

unsafe extern "system" fn WAVE_mciRecordCallback(
    hwo: HWAVEOUT,
    uMsg: UINT,
    dwInstance: DWORD_PTR,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) {
    let mut wmw: *mut WINE_MCIWAVE = dwInstance as *mut WINE_MCIWAVE;
    let mut lpWaveHdr: LPWAVEHDR = core::ptr::null_mut();
    let mut count: LONG = 0;

    match uMsg {
        WIM_OPEN | WIM_CLOSE => {}
        WIM_DATA => {
            lpWaveHdr = dwParam1 as LPWAVEHDR;

            InterlockedIncrement(core::ptr::addr_of_mut!((*wmw).dwEventCount) as *mut core::ffi::c_long);

            count = mmioWrite(
                (*wmw).hFile,
                (*lpWaveHdr).lpData as *const core::ffi::c_char,
                (*lpWaveHdr).dwBytesRecorded as LONG,
            );

            (*lpWaveHdr).dwFlags &= !(WHDR_DONE as DWORD);
            if count > 0 {
                (*wmw).dwPosition = (*wmw).dwPosition.wrapping_add(count as DWORD);
            }
            if (*wmw).dwStatus == (MCI_MODE_RECORD as WORD) {
                /* Only queue up another buffer if we are recording.  We could receive this
                   message also when waveInReset() is called, since it notifies on all wave
                   buffers that are outstanding.  Queueing up more sometimes causes waveInClose
                   to fail. */
                waveInAddBuffer(
                    (*wmw).hWave as HWAVEIN,
                    lpWaveHdr,
                    core::mem::size_of::<WAVEHDR>() as UINT,
                );
            }

            SetEvent((*wmw).hEvent);
        }
        _ => {
            ERR!("Unknown uMsg=%d\n", uMsg);
        }
    }
}

unsafe extern "C" fn WAVE_mciRecordWaitDone(wmw: *mut WINE_MCIWAVE) {
    loop {
        ResetEvent((*wmw).hEvent);
        if InterlockedDecrement(core::ptr::addr_of_mut!((*wmw).dwEventCount)) >= 0 {
            break;
        }
        InterlockedIncrement(core::ptr::addr_of_mut!((*wmw).dwEventCount));

        WaitForSingleObject((*wmw).hEvent, INFINITE);
    }
}

unsafe extern "C" fn WAVE_mciRecord(
    wDevID: MCIDEVICEID,
    mut dwFlags: DWORD_PTR,
    pmt: DWORD_PTR,
    hEvent: HANDLE,
) -> DWORD {
    let lpParms: LPMCI_RECORD_PARMS = pmt as *mut core::ffi::c_void as LPMCI_RECORD_PARMS;
    let mut end: DWORD = 0;
    let mut dwRet: DWORD = MMSYSERR_NOERROR as DWORD;
    let mut bufsize: LONG = 0;
    let mut waveHdr: LPWAVEHDR = core::ptr::null_mut();
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut oldcb: HANDLE = core::ptr::null_mut();

    TRACE!("(%u, %08IX, %p);\n", wDevID, dwFlags, lpParms);

    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    if (*wmw).dwStatus == MCI_MODE_PAUSE as WORD && (*wmw).fInput != 0 {
        /* FIXME: parameters (start/end) in lpParams may not be used */
        return WAVE_mciResume(wDevID, dwFlags as DWORD, lpParms as LPMCI_GENERIC_PARMS);
    }

    /** This function will be called again by a thread when async is used.
     * We have to set MCI_MODE_RECORD before we do this so that the app can spin
     * on MCI_STATUS, so we have to allow it here if we're not going to start this thread.
     */
    if !((*wmw).dwStatus == MCI_MODE_STOP as WORD)
        && !(((*wmw).dwStatus == MCI_MODE_RECORD as WORD)
            && (dwFlags & MCI_WAIT as DWORD_PTR) != 0
            && (*wmw).hWave.is_null())
    {
        return MCIERR_INTERNAL as DWORD;
    }

    (*wmw).fInput = TRUE as BOOL; /* FIXME: waveOutOpen may have been called. */
    core::ptr::write_volatile(
        core::ptr::addr_of_mut!((*wmw).dwStatus),
        MCI_MODE_RECORD as WORD,
    );

    if (dwFlags & MCI_WAIT as DWORD_PTR) == 0 {
        return MCI_SendCommandAsync(
            wDevID as UINT,
            Some(
                WAVE_mciRecord
                    as unsafe extern "C" fn(MCIDEVICEID, DWORD_PTR, DWORD_PTR, HANDLE) -> DWORD,
            ),
            dwFlags,
            lpParms as DWORD_PTR,
            core::mem::size_of::<MCI_RECORD_PARMS>() as UINT,
        );
    }

    /* FIXME: we only re-create the RIFF structure from an existing file (if any)
     * we don't modify the wave part of an existing file (ie. we always erase an
     * existing content, we don't overwrite)
     */
    free((*wmw).lpFileName as *mut core::ffi::c_void);
    dwRet = create_tmp_file(
        core::ptr::addr_of_mut!((*wmw).hFile),
        core::ptr::addr_of_mut!((*wmw).lpFileName),
    );
    if dwRet != 0 as DWORD {
        return dwRet;
    }

    /* new RIFF file, lpWaveFormat now valid */
    dwRet = WAVE_mciCreateRIFFSkeleton(wmw);
    if dwRet != 0 as DWORD {
        return dwRet;
    }

    if (dwFlags & MCI_TO as DWORD_PTR) != 0 {
        end = WAVE_ConvertTimeFormatToByte(wmw, (*lpParms).dwTo);
    } else {
        end = 0xFFFFFFFF as DWORD;
    }
    if (dwFlags & MCI_FROM as DWORD_PTR) != 0 {
        let mut position: DWORD = WAVE_ConvertTimeFormatToByte(wmw, (*lpParms).dwFrom);
        if (*wmw).ckWaveData.cksize < position {
            return MCIERR_OUTOFRANGE as DWORD;
        }
        /* Seek rounds down, so do we. */
        position /= (*(*wmw).lpWaveFormat).nBlockAlign as DWORD;
        position *= (*(*wmw).lpWaveFormat).nBlockAlign as DWORD;
        (*wmw).dwPosition = position;
    }
    if end == (*wmw).dwPosition {
        return MMSYSERR_NOERROR as DWORD; /* FIXME: NOTIFY */
    }

    TRACE!(
        "Recording from byte=%lu to byte=%lu\n",
        (*wmw).dwPosition,
        end
    );

    oldcb = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*wmw).hCallback),
        (if (dwFlags & MCI_NOTIFY as DWORD_PTR) != 0 {
            HWND_32!(LOWORD!((*lpParms).dwCallback))
        } else {
            core::ptr::null_mut()
        }) as *mut core::ffi::c_void,
    );
    if !oldcb.is_null() {
        mciDriverNotify(oldcb as HWND, wDevID as UINT, MCI_NOTIFY_ABORTED as UINT);
    }
    oldcb = core::ptr::null_mut();

    (*wmw).ckWaveData.cksize = WAVE_ALIGN_ON_BLOCK!(wmw, (*wmw).ckWaveData.cksize);

    /* Go back to the beginning of the chunk plus the requested position */
    /* FIXME: I'm not sure this is correct, notably because some data linked to
     * the decompression state machine will not be correctly initialized.
     * Try it this way (other way would be to decompress from 0 up to dwPosition
     * and to start sending to hWave when dwPosition is reached).
     */
    mmioSeek(
        (*wmw).hFile,
        (*wmw).ckWaveData.dwDataOffset.wrapping_add((*wmw).dwPosition) as LONG,
        SEEK_SET as i32,
    ); /* >= 0 */

    'cleanUp: {
        dwRet = waveInOpen(
            core::ptr::addr_of_mut!((*wmw).hWave) as *mut HWAVEIN,
            (*wmw).wInput as UINT,
            (*wmw).lpWaveFormat as LPCWAVEFORMATEX,
            (WAVE_mciRecordCallback
                as unsafe extern "C" fn(HWAVEIN, UINT, DWORD_PTR, DWORD_PTR, DWORD_PTR))
                as DWORD_PTR,
            wmw as DWORD_PTR,
            CALLBACK_FUNCTION as DWORD,
        ) as DWORD;

        if dwRet != MMSYSERR_NOERROR as DWORD {
            TRACE!(
                "Can't open low level audio device %ld\n",
                dwRet
            );
            dwRet = MCIERR_DEVICE_OPEN as DWORD;
            (*wmw).hWave = 0 as HANDLE;
            break 'cleanUp;
        }

        /* make it so that 3 buffers per second are needed */
        bufsize = WAVE_ALIGN_ON_BLOCK!(
            wmw,
            (*(*wmw).lpWaveFormat).nAvgBytesPerSec / 3 as DWORD,
        ) as LONG;

        waveHdr = malloc(
            ((2 as usize) * core::mem::size_of::<WAVEHDR>()
                + ((2 as LONG) * bufsize) as usize),
        ) as LPWAVEHDR;
        (*waveHdr.offset(0 as isize)).lpData = ((waveHdr as *mut core::ffi::c_char)
            .offset(
                ((2 as usize) * core::mem::size_of::<WAVEHDR>())
                    as isize,
            )) as LPSTR;
        (*waveHdr.offset(1 as isize)).lpData = ((waveHdr as *mut core::ffi::c_char)
            .offset(
                ((2 as usize) * core::mem::size_of::<WAVEHDR>()) as isize,
            )
            .offset(bufsize as isize)) as LPSTR;
        (*waveHdr.offset(1 as isize)).dwUser = 0 as DWORD_PTR;
        (*waveHdr.offset(0 as isize)).dwUser =
            (*waveHdr.offset(1 as isize)).dwUser;
        (*waveHdr.offset(1 as isize)).dwLoops = 0 as DWORD;
        (*waveHdr.offset(0 as isize)).dwLoops =
            (*waveHdr.offset(1 as isize)).dwLoops;
        (*waveHdr.offset(1 as isize)).dwFlags = 0 as DWORD;
        (*waveHdr.offset(0 as isize)).dwFlags =
            (*waveHdr.offset(1 as isize)).dwFlags;
        (*waveHdr.offset(1 as isize)).dwBufferLength = bufsize as DWORD;
        (*waveHdr.offset(0 as isize)).dwBufferLength =
            (*waveHdr.offset(1 as isize)).dwBufferLength;

        if (waveInPrepareHeader(
            (*wmw).hWave as HWAVEIN,
            waveHdr.offset(0 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        ) != 0)
            || (waveInPrepareHeader(
                (*wmw).hWave as HWAVEIN,
                waveHdr.offset(1 as isize) as LPWAVEHDR,
                core::mem::size_of::<WAVEHDR>() as UINT,
            ) != 0)
        {
            dwRet = MCIERR_INTERNAL as DWORD;
            break 'cleanUp;
        }

        if (waveInAddBuffer(
            (*wmw).hWave as HWAVEIN,
            waveHdr.offset(0 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        ) != 0)
            || (waveInAddBuffer(
                (*wmw).hWave as HWAVEIN,
                waveHdr.offset(1 as isize) as LPWAVEHDR,
                core::mem::size_of::<WAVEHDR>() as UINT,
            ) != 0)
        {
            dwRet = MCIERR_INTERNAL as DWORD;
            break 'cleanUp;
        }

        (*wmw).hEvent = CreateEventW(
            core::ptr::null_mut(),
            FALSE as BOOL,
            FALSE as BOOL,
            core::ptr::null(),
        );
        (*wmw).dwEventCount = 1 as LONG; /* for first buffer */

        TRACE!(
            "Recording (normalized) from byte=%lu for %lu bytes\n",
            (*wmw).dwPosition,
            end.wrapping_sub((*wmw).dwPosition)
        );

        waveInStart((*wmw).hWave as HWAVEIN);

        if !hEvent.is_null() {
            SetEvent(hEvent);
        }

        while (*wmw).dwPosition < end
            && core::ptr::read_volatile(core::ptr::addr_of!((*wmw).dwStatus))
                != MCI_MODE_STOP as WORD
            && core::ptr::read_volatile(core::ptr::addr_of!((*wmw).dwStatus))
                != MCI_MODE_NOT_READY as WORD
        {
            WAVE_mciRecordWaitDone(wmw);
        }
        /* Grab callback before another thread kicks in after we change dwStatus. */
        if (dwFlags & MCI_NOTIFY as DWORD_PTR) != 0 {
            oldcb = InterlockedExchangePointer(
                core::ptr::addr_of_mut!((*wmw).hCallback),
                core::ptr::null_mut(),
            );
            dwFlags &= !(MCI_NOTIFY as DWORD_PTR);
        }
        /* needed so that the callback above won't add again the buffers returned by the reset */
        core::ptr::write_volatile(
            core::ptr::addr_of_mut!((*wmw).dwStatus),
            MCI_MODE_STOP as WORD,
        );

        waveInReset((*wmw).hWave as HWAVEIN);

        waveInUnprepareHeader(
            (*wmw).hWave as HWAVEIN,
            waveHdr.offset(0 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        );
        waveInUnprepareHeader(
            (*wmw).hWave as HWAVEIN,
            waveHdr.offset(1 as isize) as LPWAVEHDR,
            core::mem::size_of::<WAVEHDR>() as UINT,
        );

        dwRet = 0 as DWORD;
    }

    /* cleanUp: */
    if (dwFlags & MCI_NOTIFY as DWORD_PTR) != 0 {
        oldcb = InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*wmw).hCallback),
            core::ptr::null_mut(),
        );
    }

    free(waveHdr as *mut core::ffi::c_void);

    if !(*wmw).hWave.is_null() {
        waveInClose((*wmw).hWave as HWAVEIN);
        (*wmw).hWave = 0 as HANDLE;
    }
    CloseHandle((*wmw).hEvent);

    core::ptr::write_volatile(
        core::ptr::addr_of_mut!((*wmw).dwStatus),
        MCI_MODE_STOP as WORD,
    );

    if !oldcb.is_null() {
        mciDriverNotify(
            oldcb as HWND,
            wDevID as UINT,
            (if dwRet != 0 {
                MCI_NOTIFY_FAILURE as UINT
            } else {
                MCI_NOTIFY_SUCCESSFUL as UINT
            }),
        );
    }

    return dwRet;
}

unsafe extern "C" fn WAVE_mciPause(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut dwRet: DWORD = 0;
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);

    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    let st: DWORD = (*wmw).dwStatus as DWORD;
    if st == (MCI_MODE_PLAY as DWORD) {
        dwRet = waveOutPause((*wmw).hWave as HWAVEOUT) as DWORD;
        if dwRet == (MMSYSERR_NOERROR as DWORD) {
            (*wmw).dwStatus = MCI_MODE_PAUSE as WORD;
        } else {
            /* When playthread was not started yet, winmm not opened, error 5 MMSYSERR_INVALHANDLE */
            ERR!("waveOutPause error %ld\n", dwRet);
            dwRet = MCIERR_INTERNAL as DWORD;
        }
    } else if st == (MCI_MODE_RECORD as DWORD) {
        dwRet = waveInStop((*wmw).hWave as HWAVEIN) as DWORD;
        if dwRet == (MMSYSERR_NOERROR as DWORD) {
            (*wmw).dwStatus = MCI_MODE_PAUSE as WORD;
        } else {
            ERR!("waveInStop error %ld\n", dwRet);
            dwRet = MCIERR_INTERNAL as DWORD;
        }
    } else if st == (MCI_MODE_PAUSE as DWORD) {
        dwRet = MMSYSERR_NOERROR as DWORD;
    } else {
        dwRet = MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
    }

    if (MMSYSERR_NOERROR as DWORD) == dwRet
        && (dwFlags & (MCI_NOTIFY as DWORD)) != 0
        && !lpParms.is_null()
    {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return dwRet;
}

unsafe extern "C" fn WAVE_mciResume(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut dwRet: DWORD = 0;

    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    match ((*wmw).dwStatus as i32) as u32 {
        MCI_MODE_PAUSE => {
            /* Only update dwStatus if wave* succeeds and will exchange buffers buffers. */
            if (*wmw).fInput != 0 {
                dwRet = waveInStart((*wmw).hWave as HWAVEIN) as DWORD;
                if dwRet == MMSYSERR_NOERROR as DWORD {
                    ::core::ptr::write_volatile(
                        core::ptr::addr_of_mut!((*wmw).dwStatus),
                        MCI_MODE_RECORD as WORD,
                    );
                } else {
                    ERR!("waveInStart error %ld\n", dwRet);
                    dwRet = MCIERR_INTERNAL as DWORD;
                }
            } else {
                dwRet = waveOutRestart((*wmw).hWave as HWAVEOUT) as DWORD;
                if dwRet == MMSYSERR_NOERROR as DWORD {
                    ::core::ptr::write_volatile(
                        core::ptr::addr_of_mut!((*wmw).dwStatus),
                        MCI_MODE_PLAY as WORD,
                    );
                } else {
                    ERR!("waveOutRestart error %ld\n", dwRet);
                    dwRet = MCIERR_INTERNAL as DWORD;
                }
            }
        }
        MCI_MODE_PLAY | MCI_MODE_RECORD => {
            dwRet = MMSYSERR_NOERROR as DWORD;
        }
        _ => {
            dwRet = MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
    }

    if (MMSYSERR_NOERROR as DWORD == dwRet)
        && ((dwFlags & (MCI_NOTIFY as DWORD)) != 0)
        && !lpParms.is_null()
    {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return dwRet;
}

unsafe extern "C" fn WAVE_mciSeek(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_SEEK_PARMS) -> DWORD {
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut position: DWORD = 0;
    let mut dwRet: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    position = dwFlags & (MCI_SEEK_TO_START as DWORD | MCI_SEEK_TO_END as DWORD | MCI_TO as DWORD);
    if position == 0 {
        return MCIERR_MISSING_PARAMETER as DWORD;
    }
    if position & position.wrapping_sub(1 as DWORD) != 0 {
        return MCIERR_FLAGS_NOT_COMPATIBLE as DWORD;
    }

    /* Stop sends MCI_NOTIFY_ABORTED when needed */
    dwRet = WAVE_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());
    if dwRet != MMSYSERR_NOERROR as DWORD {
        return dwRet;
    }

    if dwFlags & MCI_TO as DWORD != 0 {
        position = WAVE_ConvertTimeFormatToByte(wmw, (*lpParms).dwTo);
        if position > (*wmw).ckWaveData.cksize {
            return MCIERR_OUTOFRANGE as DWORD;
        }
    } else if dwFlags & MCI_SEEK_TO_START as DWORD != 0 {
        position = 0 as DWORD;
    } else {
        position = (*wmw).ckWaveData.cksize;
    }
    /* Seek rounds down, unless at end */
    if position != (*wmw).ckWaveData.cksize {
        position = position.wrapping_div((*(*wmw).lpWaveFormat).nBlockAlign as DWORD);
        position = position.wrapping_mul((*(*wmw).lpWaveFormat).nBlockAlign as DWORD);
    }
    (*wmw).dwPosition = position;

    if dwFlags & MCI_NOTIFY as DWORD != 0 {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL as UINT);
    }

    return MMSYSERR_NOERROR as DWORD;
}

unsafe extern "C" fn WAVE_mciSet(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_WAVE_SET_PARMS) -> DWORD {
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    if dwFlags & MCI_SET_TIME_FORMAT as DWORD != 0 {
        match (*lpParms).dwTimeFormat {
            MCI_FORMAT_MILLISECONDS => {
                TRACE!("MCI_FORMAT_MILLISECONDS !\n");
                (*wmw).dwMciTimeFormat = MCI_FORMAT_MILLISECONDS as DWORD;
            }
            MCI_FORMAT_BYTES => {
                TRACE!("MCI_FORMAT_BYTES !\n");
                (*wmw).dwMciTimeFormat = MCI_FORMAT_BYTES as DWORD;
            }
            MCI_FORMAT_SAMPLES => {
                TRACE!("MCI_FORMAT_SAMPLES !\n");
                (*wmw).dwMciTimeFormat = MCI_FORMAT_SAMPLES as DWORD;
            }
            _ => {
                WARN!("Bad time format %lu!\n", (*lpParms).dwTimeFormat);
                return MCIERR_BAD_TIME_FORMAT as DWORD;
            }
        }
    }
    if dwFlags & MCI_SET_VIDEO as DWORD != 0 {
        TRACE!("No support for video !\n");
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if dwFlags & MCI_SET_DOOR_OPEN as DWORD != 0 {
        TRACE!("No support for door open !\n");
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if dwFlags & MCI_SET_DOOR_CLOSED as DWORD != 0 {
        TRACE!("No support for door close !\n");
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if dwFlags & MCI_SET_AUDIO as DWORD != 0 {
        if dwFlags & MCI_SET_ON as DWORD != 0 {
            TRACE!("MCI_SET_ON audio !\n");
        } else if dwFlags & MCI_SET_OFF as DWORD != 0 {
            TRACE!("MCI_SET_OFF audio !\n");
        } else {
            WARN!("MCI_SET_AUDIO without SET_ON or SET_OFF\n");
            return MCIERR_BAD_INTEGER as DWORD;
        }

        match (*lpParms).dwAudio {
            MCI_SET_AUDIO_ALL => {
                TRACE!("MCI_SET_AUDIO_ALL !\n");
            }
            MCI_SET_AUDIO_LEFT => {
                TRACE!("MCI_SET_AUDIO_LEFT !\n");
            }
            MCI_SET_AUDIO_RIGHT => {
                TRACE!("MCI_SET_AUDIO_RIGHT !\n");
            }
            _ => {
                WARN!("Unknown audio channel %lu\n", (*lpParms).dwAudio);
            }
        }
    }
    if dwFlags & MCI_WAVE_INPUT as DWORD != 0 {
        TRACE!("MCI_WAVE_INPUT = %d\n", (*lpParms).wInput);
        if (*lpParms).wInput >= waveInGetNumDevs() {
            return MCIERR_OUTOFRANGE as DWORD;
        }
        if ((*wmw).wInput) as u32 != (*lpParms).wInput {
            WAVE_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());
        }
        (*wmw).wInput = ((*lpParms).wInput) as u16;
    }
    if dwFlags & MCI_WAVE_OUTPUT as DWORD != 0 {
        TRACE!("MCI_WAVE_OUTPUT = %d\n", (*lpParms).wOutput);
        if (*lpParms).wOutput >= waveOutGetNumDevs() {
            return MCIERR_OUTOFRANGE as DWORD;
        }
        if ((*wmw).wOutput) as u32 != (*lpParms).wOutput {
            WAVE_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());
        }
        (*wmw).wOutput = ((*lpParms).wOutput) as u16;
    }
    if dwFlags & MCI_WAVE_SET_ANYINPUT as DWORD != 0 {
        TRACE!("MCI_WAVE_SET_ANYINPUT\n");
        if ((*wmw).wInput) as u32 != (*lpParms).wInput {
            WAVE_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());
        }
        (*wmw).wInput = WAVE_MAPPER as WORD;
    }
    if dwFlags & MCI_WAVE_SET_ANYOUTPUT as DWORD != 0 {
        TRACE!("MCI_WAVE_SET_ANYOUTPUT\n");
        if ((*wmw).wOutput) as u32 != (*lpParms).wOutput {
            WAVE_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());
        }
        (*wmw).wOutput = WAVE_MAPPER as WORD;
    }
    /* Set wave format parameters is refused after Open or Record.*/
    if dwFlags & MCI_WAVE_SET_FORMATTAG as DWORD != 0 {
        TRACE!("MCI_WAVE_SET_FORMATTAG = %d\n", (*lpParms).wFormatTag);
        if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) {
            return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
        if ((*lpParms).wFormatTag) as u32 != WAVE_FORMAT_PCM as DWORD {
            return MCIERR_OUTOFRANGE as DWORD;
        }
    }
    if dwFlags & MCI_WAVE_SET_AVGBYTESPERSEC as DWORD != 0 {
        if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) {
            return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
        (*wmw).wfxRef.nAvgBytesPerSec = (*lpParms).nAvgBytesPerSec;
        TRACE!("MCI_WAVE_SET_AVGBYTESPERSEC = %ld\n", (*wmw).wfxRef.nAvgBytesPerSec);
    }
    if dwFlags & MCI_WAVE_SET_BITSPERSAMPLE as DWORD != 0 {
        if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) {
            return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
        (*wmw).wfxRef.wBitsPerSample = ((*lpParms).wBitsPerSample) as u16;
        TRACE!("MCI_WAVE_SET_BITSPERSAMPLE = %d\n", (*wmw).wfxRef.wBitsPerSample as i32);
    }
    if dwFlags & MCI_WAVE_SET_BLOCKALIGN as DWORD != 0 {
        if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) {
            return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
        (*wmw).wfxRef.nBlockAlign = ((*lpParms).nBlockAlign) as u16;
        TRACE!("MCI_WAVE_SET_BLOCKALIGN = %d\n", (*wmw).wfxRef.nBlockAlign as i32);
    }
    if dwFlags & MCI_WAVE_SET_CHANNELS as DWORD != 0 {
        if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) {
            return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
        (*wmw).wfxRef.nChannels = ((*lpParms).nChannels) as u16;
        TRACE!("MCI_WAVE_SET_CHANNELS = %d\n", (*wmw).wfxRef.nChannels as i32);
    }
    if dwFlags & MCI_WAVE_SET_SAMPLESPERSEC as DWORD != 0 {
        if (*wmw).lpWaveFormat != core::ptr::addr_of_mut!((*wmw).wfxRef) {
            return MCIERR_NONAPPLICABLE_FUNCTION as DWORD;
        }
        (*wmw).wfxRef.nSamplesPerSec = (*lpParms).nSamplesPerSec;
        TRACE!("MCI_WAVE_SET_SAMPLESPERSEC = %ld\n", (*wmw).wfxRef.nSamplesPerSec);
    }
    if dwFlags & MCI_NOTIFY as DWORD != 0 {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return 0 as DWORD;
}

unsafe extern "C" fn WAVE_mciSave(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_SAVE_PARMSW) -> DWORD {
    let wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut ret: DWORD = MCIERR_FILE_NOT_SAVED;
    let mut tmpRet: DWORD = 0;

    WINE_TRACE!("%d, %08lX, %p);\n", wDevID, dwFlags, lpParms);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if dwFlags & MCI_WAIT != 0 {
        WINE_FIXME!("MCI_WAIT not implemented\n");
    }
    WAVE_mciStop(wDevID, 0, core::ptr::null_mut());

    ret = mmioAscend((*wmw).hFile, core::ptr::addr_of_mut!((*wmw).ckWaveData), 0);
    ret = mmioAscend((*wmw).hFile, core::ptr::addr_of_mut!((*wmw).ckMainRIFF), 0);

    ret = mmioClose((*wmw).hFile, 0);
    (*wmw).hFile = core::ptr::null_mut();

    /*
      If the destination file already exists, it has to be overwritten.  (Behaviour
      verified in Windows (2000)).  If it doesn't overwrite, it is breaking one of
      my applications.  We are making use of mmioRename, which WILL NOT overwrite
      the destination file (which is what Windows does, also verified in Win2K)
      So, lets delete the destination file before calling mmioRename.  If the
      destination file DOESN'T exist, the delete will fail silently.  Let's also be
      careful not to lose our previous error code.
    */
    tmpRet = GetLastError();
    DeleteFileW((*lpParms).lpfilename);
    SetLastError(tmpRet);

    /* FIXME: Open file.wav; Save; must not rename the original file.
     * Nor must Save a.wav; Save b.wav rename a. */
    if 0 == mmioRenameW((*wmw).lpFileName as LPCWSTR, (*lpParms).lpfilename, core::ptr::null(), 0) {
        ret = MMSYSERR_NOERROR;
    }

    if MMSYSERR_NOERROR == ret && (dwFlags & MCI_NOTIFY) != 0 {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL);
    }

    if ret == MMSYSERR_NOERROR {
        ret = WAVE_mciOpenFile(wmw, (*lpParms).lpfilename) as DWORD;
    }

    return ret;
}

unsafe extern "C" fn WAVE_mciStatus(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_STATUS_PARMS) -> DWORD {
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut ret: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (dwFlags & MCI_STATUS_ITEM) == 0 {
        return MCIERR_MISSING_PARAMETER;
    }

    if (dwFlags & MCI_STATUS_ITEM) != 0 {
        match (*lpParms).dwItem {
            MCI_STATUS_CURRENT_TRACK => {
                (*lpParms).dwReturn = 1;
                TRACE!("MCI_STATUS_CURRENT_TRACK => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_LENGTH => {
                if (*wmw).hFile.is_null() {
                    (*lpParms).dwReturn = 0;
                    return MCIERR_UNSUPPORTED_FUNCTION;
                }
                (*lpParms).dwReturn = WAVE_ConvertByteToTimeFormat(wmw, (*wmw).ckWaveData.cksize) as DWORD_PTR;
                TRACE!("MCI_STATUS_LENGTH => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_MODE => {
                TRACE!("MCI_STATUS_MODE => %u\n", (*wmw).dwStatus);
                (*lpParms).dwReturn = MAKEMCIRESOURCE!((*wmw).dwStatus, (*wmw).dwStatus) as DWORD_PTR;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_STATUS_MEDIA_PRESENT => {
                TRACE!("MCI_STATUS_MEDIA_PRESENT => TRUE!\n");
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD_PTR;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_STATUS_NUMBER_OF_TRACKS => {
                (*lpParms).dwReturn = 1;
                TRACE!("MCI_STATUS_NUMBER_OF_TRACKS => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_POSITION => {
                if (*wmw).hFile.is_null() {
                    (*lpParms).dwReturn = 0;
                    return MCIERR_UNSUPPORTED_FUNCTION;
                }
                (*lpParms).dwReturn = WAVE_ConvertByteToTimeFormat(
                    wmw,
                    if (dwFlags & MCI_STATUS_START) != 0 {
                        0
                    } else {
                        (*wmw).dwPosition
                    },
                ) as DWORD_PTR;
                TRACE!("MCI_STATUS_POSITION => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_STATUS_READY => {
                (*lpParms).dwReturn = if (*wmw).dwStatus == (MCI_MODE_NOT_READY as WORD) {
                    MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD_PTR
                } else {
                    MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD_PTR
                };
                TRACE!("MCI_STATUS_READY => %u!\n", (*lpParms).dwReturn & 0xffff);
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_STATUS_TIME_FORMAT => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(
                    (*wmw).dwMciTimeFormat,
                    MCI_FORMAT_RETURN_BASE + ((*wmw).dwMciTimeFormat) as i32,
                ) as DWORD_PTR;
                TRACE!("MCI_STATUS_TIME_FORMAT => %Iu\n", (*lpParms).dwReturn);
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_WAVE_INPUT => {
                if (*wmw).wInput != (WAVE_MAPPER as WORD) {
                    (*lpParms).dwReturn = (*wmw).wInput as DWORD_PTR;
                } else {
                    (*lpParms).dwReturn = MAKEMCIRESOURCE!(WAVE_MAPPER, WAVE_MAPPER_S) as DWORD_PTR;
                    ret = MCI_RESOURCE_RETURNED;
                }
                TRACE!("MCI_WAVE_INPUT => %d\n", (*wmw).wInput as i32);
            }
            MCI_WAVE_OUTPUT => {
                if (*wmw).wOutput != (WAVE_MAPPER as WORD) {
                    (*lpParms).dwReturn = (*wmw).wOutput as DWORD_PTR;
                } else {
                    (*lpParms).dwReturn = MAKEMCIRESOURCE!(WAVE_MAPPER, WAVE_MAPPER_S) as DWORD_PTR;
                    ret = MCI_RESOURCE_RETURNED;
                }
                TRACE!("MCI_WAVE_OUTPUT => %d\n", (*wmw).wOutput as i32);
            }
            /* It is always ok to query wave format parameters,
             * except on auto-open yield MCIERR_UNSUPPORTED_FUNCTION. */
            MCI_WAVE_STATUS_FORMATTAG => {
                if (*(*wmw).lpWaveFormat).wFormatTag != (WAVE_FORMAT_PCM as WORD) {
                    (*lpParms).dwReturn = (*(*wmw).lpWaveFormat).wFormatTag as DWORD_PTR;
                } else {
                    (*lpParms).dwReturn = MAKEMCIRESOURCE!(WAVE_FORMAT_PCM, WAVE_FORMAT_PCM_S) as DWORD_PTR;
                    ret = MCI_RESOURCE_RETURNED;
                }
                TRACE!("MCI_WAVE_FORMATTAG => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_WAVE_STATUS_AVGBYTESPERSEC => {
                (*lpParms).dwReturn = (*(*wmw).lpWaveFormat).nAvgBytesPerSec as DWORD_PTR;
                TRACE!("MCI_WAVE_STATUS_AVGBYTESPERSEC => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_WAVE_STATUS_BITSPERSAMPLE => {
                (*lpParms).dwReturn = (*(*wmw).lpWaveFormat).wBitsPerSample as DWORD_PTR;
                TRACE!("MCI_WAVE_STATUS_BITSPERSAMPLE => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_WAVE_STATUS_BLOCKALIGN => {
                (*lpParms).dwReturn = (*(*wmw).lpWaveFormat).nBlockAlign as DWORD_PTR;
                TRACE!("MCI_WAVE_STATUS_BLOCKALIGN => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_WAVE_STATUS_CHANNELS => {
                (*lpParms).dwReturn = (*(*wmw).lpWaveFormat).nChannels as DWORD_PTR;
                TRACE!("MCI_WAVE_STATUS_CHANNELS => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_WAVE_STATUS_SAMPLESPERSEC => {
                (*lpParms).dwReturn = (*(*wmw).lpWaveFormat).nSamplesPerSec as DWORD_PTR;
                TRACE!("MCI_WAVE_STATUS_SAMPLESPERSEC => %Iu\n", (*lpParms).dwReturn);
            }
            MCI_WAVE_STATUS_LEVEL => {
                TRACE!("MCI_WAVE_STATUS_LEVEL !\n");
                (*lpParms).dwReturn = 0xAAAA5555;
            }
            _ => {
                WARN!("unknown command %08lX !\n", (*lpParms).dwItem);
                return MCIERR_UNSUPPORTED_FUNCTION;
            }
        }
    }
    if ((dwFlags & MCI_NOTIFY) != 0) && HRESULT_CODE!(ret) == 0 {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

unsafe extern "C" fn WAVE_mciGetDevCaps(
    wDevID: MCIDEVICEID,
    dwFlags: DWORD,
    lpParms: LPMCI_GETDEVCAPS_PARMS,
) -> DWORD {
    let wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);
    let mut ret: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if wmw.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if dwFlags & MCI_GETDEVCAPS_ITEM != 0 {
        match (*lpParms).dwItem {
            MCI_GETDEVCAPS_DEVICE_TYPE => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_DEVTYPE_WAVEFORM_AUDIO, MCI_DEVTYPE_WAVEFORM_AUDIO) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_HAS_AUDIO => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_HAS_VIDEO => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_USES_FILES => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_COMPOUND_DEVICE => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_RECORD => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_EJECT => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(FALSE, MCI_FALSE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_PLAY => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_SAVE => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_WAVE_GETDEVCAPS_INPUTS => {
                (*lpParms).dwReturn = waveInGetNumDevs() as DWORD;
            }
            MCI_WAVE_GETDEVCAPS_OUTPUTS => {
                (*lpParms).dwReturn = waveOutGetNumDevs() as DWORD;
            }
            _ => {
                FIXME!("Unknown capability (%08lx) !\n", (*lpParms).dwItem);
                return MCIERR_UNRECOGNIZED_COMMAND;
            }
        }
    } else {
        WARN!("No GetDevCaps-Item !\n");
        return MCIERR_UNRECOGNIZED_COMMAND;
    }
    if (dwFlags & MCI_NOTIFY) != 0 && HRESULT_CODE!(ret) == 0 {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

unsafe extern "C" fn WAVE_mciInfo(wDevID: MCIDEVICEID, dwFlags: DWORD, lpParms: LPMCI_INFO_PARMSW) -> DWORD {
    let mut ret: DWORD = 0;
    let mut str: LPCWSTR = core::ptr::null();
    let mut wmw: *mut WINE_MCIWAVE = WAVE_mciGetOpenDev(wDevID);

    if lpParms.is_null() || (*lpParms).lpstrReturn.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    if wmw.is_null() {
        ret = MCIERR_INVALID_DEVICE_ID;
    } else {
        match dwFlags & !(MCI_WAIT | MCI_NOTIFY) {
            MCI_INFO_PRODUCT => {
                str = RUSTCONV_WSTR_367CD69DFD7C.as_ptr();
            }
            MCI_INFO_FILE => {
                str = (*wmw).lpFileName as LPCWSTR;
            }
            MCI_WAVE_INPUT => {
                str = RUSTCONV_WSTR_082DF83F7135.as_ptr();
            }
            MCI_WAVE_OUTPUT => {
                str = RUSTCONV_WSTR_B6DD0EEC8B07.as_ptr();
            }
            _ => {
                WARN!("Don't know this info command (%lu)\n", dwFlags);
                ret = MCIERR_UNRECOGNIZED_KEYWORD;
            }
        }
    }
    if ret == 0 {
        if (*lpParms).dwRetSize != 0 {
            lstrcpynW(
                (*lpParms).lpstrReturn,
                if !str.is_null() { str } else { RUSTCONV_WSTR_96A296D224F2.as_ptr() },
                (*lpParms).dwRetSize as i32,
            );
        } else {
            ret = MCIERR_PARAM_OVERFLOW;
        }
    }
    if MMSYSERR_NOERROR == ret && (dwFlags & MCI_NOTIFY) != 0 {
        WAVE_mciNotify((*lpParms).dwCallback, wmw, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MCIWAVE_DriverProc(
    mut dwDevID: DWORD_PTR,
    mut hDriv: HDRVR,
    mut wMsg: UINT,
    mut dwParam1: LPARAM,
    mut dwParam2: LPARAM,
) -> LRESULT {
    match wMsg {
        DRV_LOAD => return 1,
        DRV_FREE => return 1,
        DRV_OPEN => {
            return WAVE_drvOpen(
                dwParam1 as LPCWSTR,
                dwParam2 as LPMCI_OPEN_DRIVER_PARMSW,
            );
        }
        DRV_CLOSE => return WAVE_drvClose(dwDevID as MCIDEVICEID),
        DRV_ENABLE => return 1,
        DRV_DISABLE => return 1,
        DRV_QUERYCONFIGURE => return 1,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"MCI waveaudio Driver !\0" as *const u8 as LPCSTR,
                b"Wine Driver\0" as *const u8 as LPCSTR,
                MB_OK,
            );
            return 1;
        }
        DRV_INSTALL => return DRVCNF_RESTART,
        DRV_REMOVE => return DRVCNF_RESTART,
        _ => {}
    }

    if dwDevID == 0xFFFFFFFF {
        return MCIERR_UNSUPPORTED_FUNCTION;
    }

    match wMsg {
        MCI_OPEN_DRIVER => {
            return WAVE_mciOpen(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_WAVE_OPEN_PARMSW,
            );
        }
        MCI_CLOSE_DRIVER => {
            return WAVE_mciClose(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_CUE => {
            return WAVE_mciCue(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_PLAY => {
            return WAVE_mciPlay(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD_PTR,
                dwParam2 as DWORD_PTR,
                core::ptr::null_mut(),
            ) as LRESULT;
        }
        MCI_RECORD => {
            return WAVE_mciRecord(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD_PTR,
                dwParam2 as DWORD_PTR,
                core::ptr::null_mut(),
            ) as LRESULT;
        }
        MCI_STOP => {
            return WAVE_mciStop(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_SET => {
            return WAVE_mciSet(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_WAVE_SET_PARMS,
            ) as LRESULT;
        }
        MCI_PAUSE => {
            return WAVE_mciPause(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_RESUME => {
            return WAVE_mciResume(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GENERIC_PARMS,
            ) as LRESULT;
        }
        MCI_STATUS => {
            return WAVE_mciStatus(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_STATUS_PARMS,
            ) as LRESULT;
        }
        MCI_GETDEVCAPS => {
            return WAVE_mciGetDevCaps(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GETDEVCAPS_PARMS,
            ) as LRESULT;
        }
        MCI_INFO => {
            return WAVE_mciInfo(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_INFO_PARMSW,
            ) as LRESULT;
        }
        MCI_SEEK => {
            return WAVE_mciSeek(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_SEEK_PARMS,
            ) as LRESULT;
        }
        MCI_SAVE => {
            return WAVE_mciSave(
                dwDevID as MCIDEVICEID,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_SAVE_PARMSW,
            ) as LRESULT;
        }
        // commands that should be supported
        MCI_LOAD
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
        | MCI_PASTE => {
            FIXME!("Unsupported command [%u]\n", wMsg);
        }
        MCI_WINDOW => {
            TRACE!("Unsupported command [%u]\n", wMsg);
        }
        // option which can be silenced
        MCI_CONFIGURE => {
            return 0;
        }
        MCI_OPEN | MCI_CLOSE => {
            ERR!("Shouldn't receive a MCI_OPEN or CLOSE message\n");
        }
        _ => {
            FIXME!("is probably wrong msg [%u]\n", wMsg);
            return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2);
        }
    }
    return MCIERR_UNRECOGNIZED_COMMAND;
}
