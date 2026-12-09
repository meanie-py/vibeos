// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winmm::mmio::mmioAscend;
use crate::winmm::mmio::mmioClose;
use crate::winmm::mmio::mmioDescend;
use crate::winmm::mmio::mmioOpenW;
use crate::winmm::mmio::mmioRead;
use crate::winmm::mmio::mmioSeek;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_002A542757EB: [u16; 9] = [0x002Eu16, 0x0044, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_2680D837A730: [u16; 23] = [
    0x0041u16, 0x0070, 0x0070, 0x0045, 0x0076, 0x0065, 0x006E, 0x0074, 0x0073, 0x005C,
    0x0053, 0x0063, 0x0068, 0x0065, 0x006D, 0x0065, 0x0073, 0x005C, 0x0041, 0x0070,
    0x0070, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_2872FAAF7237: [u16; 5] = [0x002Eu16, 0x0077, 0x0061, 0x0076, 0x0000];
pub static RUSTCONV_WSTR_340EF3D1C2FD: [u16; 9] = [0x002Eu16, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_39CDE5D97C33: [u16; 8] = [0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_5C31364FB448: [u16; 7] = [0x0053u16, 0x006F, 0x0075, 0x006E, 0x0064, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_66E63B3744B4: [u16; 15] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0041, 0x0073, 0x0074, 0x0065,
    0x0072, 0x0069, 0x0073, 0x006B, 0x0000,
];
pub static RUSTCONV_WSTR_6EEDE5ABD218: [u16; 15] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0051, 0x0075, 0x0065, 0x0073,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_6FAB03D43C61: [u16; 18] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0045, 0x0078, 0x0063, 0x006C,
    0x0061, 0x006D, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_944BBC4A8D4E: [u16; 5] = [0x0057u16, 0x0041, 0x0056, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9C2D1425F6E1: [u16; 11] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0045, 0x0078, 0x0069, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_A497980FC1B9: [u16; 14] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0044, 0x0065, 0x0066, 0x0061,
    0x0075, 0x006C, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_B97FBD1B79B8: [u16; 14] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0057, 0x0065, 0x006C, 0x0063,
    0x006F, 0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_D963035FD941: [u16; 11] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0048, 0x0061, 0x006E, 0x0064,
    0x0000,
];
pub static RUSTCONV_WSTR_E1F04B883D23: [u16; 12] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0053, 0x0074, 0x0061, 0x0072,
    0x0074, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut PlaySoundCurrent: *mut WINE_PLAYSOUND =
    ::core::ptr::null::<WINE_PLAYSOUND>() as *mut WINE_PLAYSOUND;

static mut bPlaySoundStop: BOOL = 0;

#[repr(C)]
pub struct tagWINE_PLAYSOUND {
    pub _bitfield_bLoop: u32,
    pub hmmio: HMMIO,
    pub hWave: HWAVEOUT,
}

pub type WINE_PLAYSOUND = tagWINE_PLAYSOUND;
pub type PWINE_PLAYSOUND = *mut tagWINE_PLAYSOUND;
impl tagWINE_PLAYSOUND {
    #[inline]
    pub fn bLoop(&self) -> ::core::ffi::c_uint {
        self._bitfield_bLoop & 1
    }
    #[inline]
    pub fn set_bLoop(&mut self, val: ::core::ffi::c_uint) {
        self._bitfield_bLoop = (self._bitfield_bLoop & !1) | (val & 1);
    }
}

#[repr(C)]
pub struct playsound_data {
    pub hEvent: HANDLE,
    pub dwEventCount: LONG,
}
unsafe extern "C" fn PlaySound_ExpandEnvironmentStrings(lpSrc: LPCWSTR, lpDst: LPWSTR, nSize: DWORD) -> DWORD {
    let mut hToken: HANDLE = core::ptr::null_mut();
    let mut dwError: DWORD = 0;
    let mut dwLength: DWORD = 0;

    if OpenThreadToken(
        GetCurrentThread(),
        TOKEN_QUERY | TOKEN_IMPERSONATE | TOKEN_DUPLICATE,
        (TRUE) as BOOL,
        &mut hToken,
    ) == 0
    {
        dwError = GetLastError();

        if dwError == ERROR_NO_TOKEN {
            return ExpandEnvironmentStringsW(lpSrc, lpDst, nSize);
        }

        ERR!(b"OpenThreadToken failed (0x%x)\n\0".as_ptr() as PCHAR, dwError);
        return 0;
    }

    'cleanup: {
        if ExpandEnvironmentStringsForUserW(hToken, lpSrc, lpDst, nSize) == 0 {
            dwError = GetLastError();

            if dwError == ERROR_INSUFFICIENT_BUFFER || nSize == 0 {
                let mut szExpanded: [u16; 1024] = [0; 1024];

                if ExpandEnvironmentStringsForUserW(
                    hToken,
                    lpSrc,
                    szExpanded.as_mut_ptr(),
                    ARRAY_SIZE!(szExpanded),
                ) != 0
                {
                    dwLength = (lstrlenW(szExpanded.as_ptr() as LPCWSTR) + 1) as DWORD;
                    break 'cleanup;
                }
            }

            ERR!(b"ExpandEnvironmentStringsForUser failed (0x%x)\n\0".as_ptr() as PCHAR, dwError);
        } else {
            dwLength = (lstrlenW(lpDst as LPCWSTR) + 1) as DWORD;
        }
    }

    CloseHandle(hToken);
    dwLength
}
unsafe extern "C" fn get_mmioFromFile(lpszName: LPCWSTR) -> HMMIO {
    let mut ret: HMMIO;
    let mut buf: [WCHAR; 256] = [0; 256];
    let mut dummy: LPWSTR = core::mem::zeroed();

    ret = mmioOpenW(
        lpszName as LPWSTR,
        core::ptr::null_mut(),
        (MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE) as DWORD,
    );
    if ret != (0) as HMMIO {
        return ret;
    }
    if SearchPathW(
        core::ptr::null(),
        lpszName,
        RUSTCONV_WSTR_2872FAAF7237.as_ptr(),
        ARRAY_SIZE!(buf),
        buf.as_mut_ptr(),
        &raw mut dummy,
    ) != 0
    {
        return mmioOpenW(
            buf.as_mut_ptr(),
            core::ptr::null_mut(),
            (MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE) as DWORD,
        );
    }
    return (0) as HMMIO;
}
unsafe extern "C" fn get_mmioFromProfile(uFlags: UINT, lpszName: LPCWSTR) -> HMMIO {
    let mut str: [WCHAR; 128] = [0; 128];
    let mut ptr: LPWSTR = core::ptr::null_mut();
    let mut pszSnd: LPWSTR = core::ptr::null_mut();
    let mut hmmio: HMMIO = core::ptr::null_mut();
    let mut hUserKey: HKEY = core::ptr::null_mut();
    let mut hRegSnd: HKEY = core::ptr::null_mut();
    let mut hRegApp: HKEY = core::ptr::null_mut();
    let mut hScheme: HKEY = core::ptr::null_mut();
    let mut hSnd: HKEY = core::ptr::null_mut();
    let mut err: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut count: DWORD = 0;
    let mut bIsDefault: BOOL;

    bIsDefault = (_wcsicmp(lpszName, RUSTCONV_WSTR_A497980FC1B9.as_ptr()) == 0) as BOOL;

    GetProfileStringW(
        RUSTCONV_WSTR_5C31364FB448.as_ptr(),
        if bIsDefault != 0 { RUSTCONV_WSTR_39CDE5D97C33.as_ptr() } else { lpszName },
        RUSTCONV_WSTR_96A296D224F2.as_ptr(),
        str.as_mut_ptr(),
        ARRAY_SIZE!(str) as DWORD,
    );

    'none: {
        'next: {
            if str[0] == 0 {
                break 'next;
            }

            ptr = str.as_mut_ptr();
            while *ptr != 0 && *ptr != 0x002Cu16 {
                ptr = ptr.offset(1);
            }

            if *ptr != 0 {
                *ptr = UNICODE_NULL;
            }

            hmmio = mmioOpenW(
                str.as_mut_ptr(),
                core::ptr::null_mut(),
                MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE,
            );
            if !hmmio.is_null() {
                return hmmio;
            }
        }

        err = RegOpenCurrentUser(KEY_READ, &raw mut hUserKey) as DWORD;
        if err == ERROR_SUCCESS {
            err = RegOpenKeyW(hUserKey, RUSTCONV_WSTR_2680D837A730.as_ptr(), &raw mut hRegSnd) as DWORD;
            RegCloseKey(hUserKey);
        }

        if err != ERROR_SUCCESS {
            break 'none;
        }

        if (uFlags & SND_APPLICATION) != 0 {
            let mut len: DWORD;

            err = ERROR_FILE_NOT_FOUND;
            len = GetModuleFileNameW(core::ptr::null_mut(), str.as_mut_ptr(), ARRAY_SIZE!(str) as DWORD);
            if len > 0 && (len as usize) < ARRAY_SIZE!(str) as usize {
                let start: LPWSTR = str.as_mut_ptr();
                ptr = start.offset(
                    lstrlenW(str.as_ptr()) as isize - (1 as isize),
                );
                while ptr >= start {
                    if *ptr == 0x002Eu16 {
                        *ptr = UNICODE_NULL;
                    }

                    if *ptr == 0x005Cu16 {
                        err = RegOpenKeyW(
                            hRegSnd,
                            ptr.offset(1 as isize) as LPCWSTR,
                            &raw mut hRegApp,
                        ) as DWORD;
                        break;
                    }
                    ptr = ptr.wrapping_sub(1);
                }
            }
        } else {
            err = RegOpenKeyW(hRegSnd, RUSTCONV_WSTR_002A542757EB.as_ptr(), &raw mut hRegApp) as DWORD;
        }

        RegCloseKey(hRegSnd);

        if err != ERROR_SUCCESS {
            break 'none;
        }

        err = RegOpenKeyW(
            hRegApp,
            if bIsDefault != 0 { RUSTCONV_WSTR_002A542757EB.as_ptr() } else { lpszName },
            &raw mut hScheme,
        ) as DWORD;

        RegCloseKey(hRegApp);

        if err != ERROR_SUCCESS {
            break 'none;
        }

        err = RegOpenKeyW(hScheme, RUSTCONV_WSTR_340EF3D1C2FD.as_ptr(), &raw mut hSnd) as DWORD;

        RegCloseKey(hScheme);

        if err != ERROR_SUCCESS {
            break 'none;
        }

        count = core::mem::size_of_val(&str) as DWORD;
        err = RegQueryValueExW(
            hSnd,
            core::ptr::null(),
            0 as *mut DWORD,
            &raw mut type_0,
            str.as_mut_ptr() as LPBYTE,
            &raw mut count,
        ) as DWORD;

        RegCloseKey(hSnd);

        if err != ERROR_SUCCESS || str[0] == 0 {
            break 'none;
        }

        if type_0 == REG_EXPAND_SZ {
            count = PlaySound_ExpandEnvironmentStrings(str.as_ptr(), core::ptr::null_mut(), 0) as DWORD;
            if count == 0 {
                break 'none;
            }

            pszSnd = HeapAlloc(
                GetProcessHeap(),
                0,
                (count as usize * core::mem::size_of::<WCHAR>()) as SIZE_T,
            ) as LPWSTR;
            if pszSnd.is_null() {
                break 'none;
            }

            if PlaySound_ExpandEnvironmentStrings(str.as_ptr(), pszSnd, count) == 0 {
                HeapFree(GetProcessHeap(), 0, pszSnd as LPVOID);
                break 'none;
            }
        } else if type_0 == REG_SZ {
            pszSnd = str.as_mut_ptr();
        } else {
            break 'none;
        }

        hmmio = mmioOpenW(
            pszSnd,
            core::ptr::null_mut(),
            MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE,
        );

        if type_0 == REG_EXPAND_SZ {
            HeapFree(GetProcessHeap(), 0, pszSnd as LPVOID);
        }

        if !hmmio.is_null() {
            return hmmio;
        }
    }

    WARN!(
        b"can't find SystemSound=%s !\n\0".as_ptr() as PCHAR,
        debugstr_w(lpszName),
    );
    return core::ptr::null_mut();
}
unsafe extern "C" fn PlaySound_GetMMIO(pszSound: LPCWSTR, hMod: HMODULE, fdwSound: DWORD) -> HMMIO {
    let mut bIsDefault: BOOL = (FALSE) as BOOL;
    let mut hmmio: HMMIO = core::ptr::null_mut();
    'quit: {
        if (fdwSound & SND_MEMORY) != 0 {
            let mut data: PVOID = core::ptr::null_mut();
            let mut mminfo: MMIOINFO = core::mem::zeroed();
            if (fdwSound & SND_RESOURCE) == SND_RESOURCE {
                let mut hRes: HRSRC;
                let mut hGlob: HGLOBAL;
                hRes = FindResourceW(hMod, pszSound, RUSTCONV_WSTR_944BBC4A8D4E.as_ptr());
                hGlob = LoadResource(hMod, hRes);
                if hRes.is_null() || hGlob.is_null() {
                    break 'quit;
                }
                data = LockResource(hGlob);
                FreeResource(hGlob);
                if data.is_null() {
                    break 'quit;
                }
            } else {
                data = pszSound as PVOID;
            }

            ZeroMemory!(&raw mut mminfo as PVOID, core::mem::size_of::<MMIOINFO>());
            mminfo.fccIOProc = FOURCC_MEM;
            mminfo.pchBuffer = data as HPSTR;
            mminfo.cchBuffer = -(1 as LONG);

            hmmio = mmioOpenW(core::ptr::null_mut(), &raw mut mminfo, MMIO_READ);
        } else if (fdwSound & SND_ALIAS) != 0 {
            let mut pszName: LPCWSTR;
            if (fdwSound & SND_ALIAS_ID) == SND_ALIAS_ID {
                if pszSound == SND_ALIAS_SYSTEMASTERISK as LPCWSTR {
                    pszName = RUSTCONV_WSTR_66E63B3744B4.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMDEFAULT as LPCWSTR {
                    pszName = RUSTCONV_WSTR_A497980FC1B9.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMEXCLAMATION as LPCWSTR {
                    pszName = RUSTCONV_WSTR_6FAB03D43C61.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMEXIT as LPCWSTR {
                    pszName = RUSTCONV_WSTR_9C2D1425F6E1.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMHAND as LPCWSTR {
                    pszName = RUSTCONV_WSTR_D963035FD941.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMQUESTION as LPCWSTR {
                    pszName = RUSTCONV_WSTR_6EEDE5ABD218.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMSTART as LPCWSTR {
                    pszName = RUSTCONV_WSTR_E1F04B883D23.as_ptr();
                } else if pszSound == SND_ALIAS_SYSTEMWELCOME as LPCWSTR {
                    pszName = RUSTCONV_WSTR_B97FBD1B79B8.as_ptr();
                } else {
                    break 'quit;
                }
            } else {
                pszName = pszSound;
            }

            bIsDefault = (_wcsicmp(pszName, RUSTCONV_WSTR_A497980FC1B9.as_ptr()) == 0) as BOOL;
            hmmio = get_mmioFromProfile(fdwSound as UINT, pszName);
        } else if (fdwSound & SND_FILENAME) != 0 {
            hmmio = get_mmioFromFile(pszSound);
        } else {
            hmmio = get_mmioFromProfile(fdwSound as UINT, pszSound);
            if hmmio.is_null() {
                hmmio = get_mmioFromFile(pszSound);
            }
        }
    }

    if hmmio.is_null() && (fdwSound & SND_NODEFAULT) == 0 {
        if (fdwSound & SND_APPLICATION) != 0 {
            if bIsDefault == 0 {
                hmmio = get_mmioFromProfile(fdwSound as UINT, RUSTCONV_WSTR_A497980FC1B9.as_ptr());
                if !hmmio.is_null() {
                    return hmmio;
                }
            }
            hmmio = get_mmioFromProfile((fdwSound & !SND_APPLICATION) as UINT, RUSTCONV_WSTR_A497980FC1B9.as_ptr());
        } else if bIsDefault == 0 {
            hmmio = get_mmioFromProfile(fdwSound as UINT, RUSTCONV_WSTR_A497980FC1B9.as_ptr());
        }
    }

    return hmmio;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn PlaySound_Callback(hwo: HWAVEOUT, uMsg: UINT, dwInstance: DWORD_PTR, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) {
    let s: *mut playsound_data = dwInstance as *mut playsound_data;
    match uMsg {
        WOM_OPEN | WOM_CLOSE => {}
        WOM_DONE => {
            InterlockedIncrement(core::ptr::addr_of_mut!((*s).dwEventCount) as *mut ::core::ffi::c_long);
            SetEvent((*s).hEvent);
        }
        _ => {
            ERR!(b"Unknown uMsg=%d\n\0".as_ptr() as PCHAR, uMsg);
        }
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn PlaySound_Callback(hwo: HWAVEOUT, uMsg: UINT, dwInstance: DWORD_PTR, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) {
    let s: *mut playsound_data = dwInstance as *mut playsound_data;
    match uMsg {
        WOM_OPEN | WOM_CLOSE => {}
        WOM_DONE => {
            InterlockedIncrement(core::ptr::addr_of_mut!((*s).dwEventCount) as *mut ::core::ffi::c_long);
            SetEvent((*s).hEvent);
        }
        _ => {
            ERR!(b"Unknown uMsg=%d\n\0".as_ptr() as PCHAR, uMsg);
        }
    }
}
unsafe extern "C" fn PlaySound_WaitDone(s: *mut playsound_data) {
    loop {
        if InterlockedDecrement(core::ptr::addr_of_mut!((*s).dwEventCount)) >= 0 {
            break;
        }
        InterlockedIncrement(core::ptr::addr_of_mut!((*s).dwEventCount));

        WaitForSingleObject((*s).hEvent, INFINITE);
    }
}
unsafe extern "C" fn PlaySound_IsString(fdwSound: DWORD, psz: *const core::ffi::c_void) -> BOOL {
    let m = fdwSound & (SND_RESOURCE | SND_ALIAS_ID | SND_FILENAME);
    if m == SND_RESOURCE {
        return (HIWORD!(psz) != 0) as BOOL;
    }
    if m == SND_ALIAS_ID || m == SND_MEMORY {
        return (FALSE) as BOOL;
    }
    if m == SND_ALIAS || m == SND_FILENAME || m == 0 {
        return (TRUE) as BOOL;
    }
    FIXME!("WTF\n");
    return (FALSE) as BOOL;
}
unsafe extern "C" fn PlaySound_Free(wps: *mut WINE_PLAYSOUND) {
    EnterCriticalSection(&raw mut WINMM_cs);
    PlaySoundCurrent = core::ptr::null_mut();
    SetEvent(psLastEvent);
    LeaveCriticalSection(&raw mut WINMM_cs);
    if !(*wps).hmmio.is_null() {
        mmioClose((*wps).hmmio, 0);
    }
    HeapFree(GetProcessHeap(), 0, wps as PVOID);
}
unsafe extern "C" fn PlaySound_AllocAndGetMMIO(pszSound: *const core::ffi::c_void, hmod: HMODULE, fdwSound: DWORD, bUnicode: BOOL) -> *mut WINE_PLAYSOUND {
    let mut bIsString: BOOL;
    let mut pszSoundW: LPCWSTR;
    let mut usBuffer: _UNICODE_STRING = core::mem::zeroed();
    let mut wps: *mut WINE_PLAYSOUND;
    bIsString = PlaySound_IsString(fdwSound, pszSound);
    if bIsString != 0 && bUnicode == 0 {
        RtlCreateUnicodeStringFromAsciiz(&raw mut usBuffer, pszSound as LPCSTR);
        if usBuffer.Buffer.is_null() {
            return core::ptr::null_mut();
        }
        pszSoundW = usBuffer.Buffer as LPCWSTR;
    } else {
        pszSoundW = pszSound as LPCWSTR;
    }
    wps = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<WINE_PLAYSOUND>() as _,
    ) as *mut WINE_PLAYSOUND;
    if !wps.is_null() {
        (*wps).hmmio = PlaySound_GetMMIO(pszSoundW, hmod, fdwSound);
        if (*wps).hmmio.is_null() {
            PlaySound_Free(wps);
            wps = core::ptr::null_mut();
        }
    }
    if bIsString != 0 && bUnicode == 0 {
        RtlFreeUnicodeString(&raw mut usBuffer);
    }
    wps
}
unsafe extern "C" fn proc_PlaySound(wps: *mut WINE_PLAYSOUND) -> BOOL {
    let mut bRet: BOOL = (FALSE) as BOOL;
    let mut ckMainRIFF: MMCKINFO = core::mem::zeroed();
    let mut mmckInfo: MMCKINFO = core::mem::zeroed();
    let mut lpWaveFormat: LPWAVEFORMATEX = core::ptr::null_mut();
    let mut hWave: HWAVEOUT = core::ptr::null_mut();
    let mut waveHdr: LPWAVEHDR = core::ptr::null_mut();
    let mut count: INT = 0;
    let mut bufsize: INT = 0;
    let mut left: INT = 0;
    let mut index: INT = 0;
    let mut s: playsound_data = core::mem::zeroed();
    let mut r: LONG = 0;

    s.hEvent = core::ptr::null_mut();

    'body: {
        if mmioDescend((*wps).hmmio, &raw mut ckMainRIFF, core::ptr::null_mut(), 0) != 0 {
            break 'body;
        }

        if (ckMainRIFF.ckid != FOURCC_RIFF)
            || (ckMainRIFF.fccType != mmioFOURCC('W' as u8, 'A' as u8, 'V' as u8, 'E' as u8))
        {
            break 'body;
        }

        mmckInfo.ckid = mmioFOURCC('f' as u8, 'm' as u8, 't' as u8, ' ' as u8);
        if mmioDescend((*wps).hmmio, &raw mut mmckInfo, &raw mut ckMainRIFF, MMIO_FINDCHUNK) != 0 {
            break 'body;
        }

        lpWaveFormat = HeapAlloc(GetProcessHeap(), 0, (mmckInfo.cksize) as SIZE_T) as LPWAVEFORMATEX;
        if lpWaveFormat.is_null() {
            break 'body;
        }
        r = mmioRead((*wps).hmmio, lpWaveFormat as HPSTR, mmckInfo.cksize as LONG);
        if r < 0 || (r as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() {
            break 'body;
        }

        /* move to end of 'fmt ' chunk */
        mmioAscend((*wps).hmmio, &raw mut mmckInfo, 0);

        mmckInfo.ckid = mmioFOURCC('d' as u8, 'a' as u8, 't' as u8, 'a' as u8);
        if mmioDescend((*wps).hmmio, &raw mut mmckInfo, &raw mut ckMainRIFF, MMIO_FINDCHUNK) != 0 {
            break 'body;
        }

        s.hEvent = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
        if s.hEvent.is_null() || bPlaySoundStop != 0 {
            break 'body;
        }

        if waveOutOpen(
            &raw mut hWave,
            WAVE_MAPPER,
            lpWaveFormat as LPCWAVEFORMATEX,
            (PlaySound_Callback as usize) as DWORD_PTR,
            &raw mut s as DWORD_PTR,
            CALLBACK_FUNCTION,
        ) != MMSYSERR_NOERROR
        {
            break 'body;
        }

        /* make it so that 3 buffers per second are needed */
        bufsize = (((*lpWaveFormat)
            .nAvgBytesPerSec
            .wrapping_div(3 as DWORD)
            .wrapping_sub(1 as DWORD))
            .wrapping_div((*lpWaveFormat).nBlockAlign as DWORD)
            .wrapping_add(1 as DWORD))
            .wrapping_mul((*lpWaveFormat).nBlockAlign as DWORD) as INT;
        waveHdr = HeapAlloc(
            GetProcessHeap(),
            0,
            (2 as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<WAVEHDR>() as SIZE_T)
                .wrapping_add((2 as INT * bufsize) as SIZE_T),
        ) as LPWAVEHDR;
        if waveHdr.is_null() {
            break 'body;
        }
        (*waveHdr.offset(0 as isize)).lpData =
            (waveHdr as *mut ::core::ffi::c_char)
                .offset(((2 as usize) * ::core::mem::size_of::<WAVEHDR>()) as isize)
                as LPSTR;
        (*waveHdr.offset(1 as isize)).lpData =
            (waveHdr as *mut ::core::ffi::c_char)
                .offset(
                    ((2 as usize) * ::core::mem::size_of::<WAVEHDR>()) as isize
                        + bufsize as isize,
                )
                as LPSTR;

        (*waveHdr.offset(1 as isize)).dwUser = 0 as DWORD_PTR;
        (*waveHdr.offset(0 as isize)).dwUser = (*waveHdr.offset(1 as isize)).dwUser;

        (*waveHdr.offset(1 as isize)).dwLoops = 0 as DWORD;
        (*waveHdr.offset(0 as isize)).dwLoops = (*waveHdr.offset(1 as isize)).dwLoops;

        (*waveHdr.offset(1 as isize)).dwFlags = 0 as DWORD;
        (*waveHdr.offset(0 as isize)).dwFlags = (*waveHdr.offset(1 as isize)).dwFlags;

        (*waveHdr.offset(1 as isize)).dwBufferLength = bufsize as DWORD;
        (*waveHdr.offset(0 as isize)).dwBufferLength = (*waveHdr.offset(1 as isize)).dwBufferLength;

        if waveOutPrepareHeader(
            hWave,
            &raw mut (*waveHdr.offset(0 as isize)),
            ::core::mem::size_of::<WAVEHDR>() as UINT,
        ) != 0
            || waveOutPrepareHeader(
                hWave,
                &raw mut (*waveHdr.offset(1 as isize)),
                ::core::mem::size_of::<WAVEHDR>() as UINT,
            ) != 0
        {
            break 'body;
        }

        (*wps).hWave = hWave;
        s.dwEventCount = 1 as LONG; /* for first buffer */
        index = 0 as INT;

        loop {
            left = mmckInfo.cksize as INT;

            mmioSeek((*wps).hmmio, mmckInfo.dwDataOffset as LONG, (SEEK_SET) as INT);
            while left != 0 {
                if bPlaySoundStop != 0 {
                    (*wps).set_bLoop(FALSE as ::core::ffi::c_uint);
                    break;
                }
                count = mmioRead(
                    (*wps).hmmio,
                    (*waveHdr.offset(index as isize)).lpData as HPSTR,
                    min(bufsize, left) as LONG,
                ) as INT;
                if count < 1 {
                    break;
                }
                left -= count;
                (*waveHdr.offset(index as isize)).dwBufferLength = count as DWORD;
                if waveOutWrite(
                    hWave,
                    waveHdr.offset(index as isize) as LPWAVEHDR,
                    ::core::mem::size_of::<WAVEHDR>() as UINT,
                ) == MMSYSERR_NOERROR
                {
                    index ^= 1 as INT;
                    PlaySound_WaitDone(&raw mut s);
                } else {
                    ERR!(b"Aborting play loop, waveOutWrite error\n\0".as_ptr() as PCHAR);
                    (*wps).set_bLoop(FALSE as ::core::ffi::c_uint);
                    break;
                }
            }
            bRet = TRUE as BOOL;
            if (*wps).bLoop() == 0 {
                break;
            }
        }

        PlaySound_WaitDone(&raw mut s); /* to balance first buffer */
        waveOutReset(hWave);

        waveOutUnprepareHeader(
            hWave,
            waveHdr.offset(0 as isize) as LPWAVEHDR,
            ::core::mem::size_of::<WAVEHDR>() as UINT,
        );
        waveOutUnprepareHeader(
            hWave,
            waveHdr.offset(1 as isize) as LPWAVEHDR,
            ::core::mem::size_of::<WAVEHDR>() as UINT,
        );
    }

    /* errCleanUp: */
    TRACE!(
        b"Done playing sound => %s!\n\0".as_ptr() as PCHAR,
        if bRet != 0 {
            b"ok\0".as_ptr() as PCHAR
        } else {
            b"ko\0".as_ptr() as PCHAR
        },
    );
    HeapFree(GetProcessHeap(), 0, lpWaveFormat as PVOID);
    if !hWave.is_null() {
        EnterCriticalSection(&raw mut WINMM_cs);
        /* the CS prevents a concurrent waveOutReset */
        (*wps).hWave = core::ptr::null_mut();
        LeaveCriticalSection(&raw mut WINMM_cs);
        while waveOutClose(hWave) == WAVERR_STILLPLAYING {
            Sleep(100);
        }
    }
    CloseHandle(s.hEvent);
    HeapFree(GetProcessHeap(), 0, waveHdr as PVOID);

    PlaySound_Free(wps);

    return bRet;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn PlaySoundAsyncThreadProc(lpParameter: LPVOID) -> DWORD {
    let wps: *mut WINE_PLAYSOUND = lpParameter as *mut WINE_PLAYSOUND;

    /* Play the sound */
    proc_PlaySound(wps);

    return 0 as DWORD;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn PlaySoundAsyncThreadProc(lpParameter: LPVOID) -> DWORD {
    let wps: *mut WINE_PLAYSOUND = lpParameter as *mut WINE_PLAYSOUND;

    /* Play the sound */
    proc_PlaySound(wps);

    return 0 as DWORD;
}
unsafe extern "C" fn proc_PlaySoundAsync(wps: *mut WINE_PLAYSOUND) -> BOOL {
    let hThread: HANDLE = CreateThread(core::ptr::null_mut(), 0, Some(PlaySoundAsyncThreadProc), wps as PVOID, 0, core::ptr::null_mut());
    if !hThread.is_null() {
        SetThreadPriority(hThread, (THREAD_PRIORITY_TIME_CRITICAL as i32));
        CloseHandle(hThread);
        return (TRUE) as BOOL;
    }
    PlaySound_Free(wps);
    return (FALSE) as BOOL;
}
unsafe extern "C" fn MULTIMEDIA_PlaySound(pszSound: *const core::ffi::c_void, hmod: HMODULE, fdwSound: DWORD, bUnicode: BOOL) -> BOOL {
    let mut wps: *mut WINE_PLAYSOUND = core::ptr::null_mut();

    if (fdwSound & SND_NOSTOP) != 0 && !PlaySoundCurrent.is_null() {
        return (FALSE) as BOOL;
    }

    if !pszSound.is_null() && (fdwSound & SND_PURGE) == 0 {
        wps = PlaySound_AllocAndGetMMIO(pszSound, hmod, fdwSound, bUnicode);
        if wps.is_null() {
            return (FALSE) as BOOL;
        }
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
    while !PlaySoundCurrent.is_null() {
        ResetEvent(psLastEvent);
        bPlaySoundStop = (TRUE as i32);
        if !(*PlaySoundCurrent).hWave.is_null() {
            waveOutReset((*PlaySoundCurrent).hWave);
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
        WaitForSingleObject(psLastEvent, INFINITE);
        EnterCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));

        bPlaySoundStop = (FALSE as i32);
    }

    PlaySoundCurrent = wps;
    LeaveCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));

    if wps.is_null() {
        return (TRUE) as BOOL;
    }

    if (fdwSound & SND_ASYNC) != 0 {
        (*wps).set_bLoop(
            (if (fdwSound & SND_LOOP) != 0 {
                TRUE
            } else {
                FALSE
            }) as core::ffi::c_uint,
        );
        return proc_PlaySoundAsync(wps);
    }

    proc_PlaySound(wps)
}

#[no_mangle]
pub unsafe extern "system" fn PlaySoundA(pszSoundA: LPCSTR, hmod: HMODULE, fdwSound: DWORD) -> BOOL {
    MULTIMEDIA_PlaySound(pszSoundA as *const core::ffi::c_void, hmod, fdwSound, (FALSE) as BOOL)
}

#[no_mangle]
pub unsafe extern "system" fn PlaySoundW(pszSoundW: LPCWSTR, hmod: HMODULE, fdwSound: DWORD) -> BOOL {
    MULTIMEDIA_PlaySound(pszSoundW as *const core::ffi::c_void, hmod, fdwSound, (TRUE) as BOOL)
}

#[no_mangle]
pub unsafe extern "system" fn sndPlaySoundA(pszSoundA: LPCSTR, uFlags: UINT) -> BOOL {
    let mut uFlags = uFlags;
    uFlags &= SND_RESOURCE | SND_ALIAS_ID | SND_FILENAME | SND_ASYNC | SND_LOOP | SND_MEMORY | SND_NODEFAULT | SND_NOSTOP | SND_SYNC;
    return MULTIMEDIA_PlaySound(pszSoundA as *const core::ffi::c_void, core::ptr::null_mut(), uFlags as DWORD, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn sndPlaySoundW(pszSound: LPCWSTR, mut uFlags: UINT) -> BOOL {
    uFlags &= (SND_RESOURCE
        | SND_ALIAS_ID
        | SND_FILENAME
        | SND_ASYNC
        | SND_LOOP
        | SND_MEMORY
        | SND_NODEFAULT
        | SND_NOSTOP
        | SND_SYNC) as UINT;
    return MULTIMEDIA_PlaySound(
        pszSound as *const core::ffi::c_void,
        core::ptr::null_mut(),
        uFlags as DWORD,
        (TRUE) as BOOL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn mmsystemGetVersion() -> UINT {
    // TRACE("3.10 (Win95?)\n");
    0x030a
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /* -*- tab-width: 8; c-basic-offset: 4 -*- */
//
// /*
//  * MMSYSTEM functions
//  *
//  * Copyright 1993      Martin Ayotte
//  *           1998-2002 Eric Pouech
//  *
//  * Modified for use with ReactOS by Thamatip Chitpong, 2023
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "winemm.h"
//
// #include <winternl.h>
// #include <userenv.h>
//
// WINE_DEFAULT_DEBUG_CHANNEL(winmm);
//
// typedef struct tagWINE_PLAYSOUND
// {
//     unsigned                    bLoop : 1;
//     HMMIO                       hmmio;
//     HWAVEOUT                    hWave;
// } WINE_PLAYSOUND;
//
// static WINE_PLAYSOUND *PlaySoundCurrent;
// static BOOL bPlaySoundStop;
//
// /* An impersonation-aware equivalent of ExpandEnvironmentStringsW */
// static DWORD PlaySound_ExpandEnvironmentStrings(LPCWSTR lpSrc, LPWSTR lpDst, DWORD nSize)
// {
//     HANDLE hToken;
//     DWORD dwError;
//     DWORD dwLength = 0;
//
//     if (!OpenThreadToken(GetCurrentThread(),
//                          TOKEN_QUERY | TOKEN_IMPERSONATE | TOKEN_DUPLICATE,
//                          TRUE,
//                          &hToken))
//     {
//         dwError = GetLastError();
//
//         if (dwError == ERROR_NO_TOKEN)
//         {
//             /* We are not impersonating, forward this to ExpandEnvironmentStrings */
//             return ExpandEnvironmentStringsW(lpSrc, lpDst, nSize);
//         }
//
//         ERR("OpenThreadToken failed (0x%x)\n", dwError);
//         return 0;
//     }
//
//     if (!ExpandEnvironmentStringsForUserW(hToken, lpSrc, lpDst, nSize))
//     {
//         dwError = GetLastError();
//
//         if (dwError == ERROR_INSUFFICIENT_BUFFER || nSize == 0)
//         {
//             /* The buffer is too small, find the required buffer size.
//              * NOTE: ExpandEnvironmentStringsForUser doesn't support retrieving buffer size. */
//             WCHAR szExpanded[1024];
//
//             if (ExpandEnvironmentStringsForUserW(hToken, lpSrc, szExpanded, ARRAY_SIZE(szExpanded)))
//             {
//                 /* We success, return the required buffer size */
//                 dwLength = lstrlenW(szExpanded) + 1;
//                 goto Cleanup;
//             }
//         }
//
//         ERR("ExpandEnvironmentStringsForUser failed (0x%x)\n", dwError);
//     }
//     else
//     {
//         /* We success, return the size of the string */
//         dwLength = lstrlenW(lpDst) + 1;
//     }
//
// Cleanup:
//     CloseHandle(hToken);
//     return dwLength;
// }
//
// static HMMIO    get_mmioFromFile(LPCWSTR lpszName)
// {
//     HMMIO       ret;
//     WCHAR       buf[256];
//     LPWSTR      dummy;
//
//     ret = mmioOpenW((LPWSTR)lpszName, NULL,
//                     MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE);
//     if (ret != 0) return ret;
//     if (SearchPathW(NULL, lpszName, L".wav", ARRAY_SIZE(buf), buf, &dummy))
//     {
//         return mmioOpenW(buf, NULL,
//                          MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE);
//     }
//     return 0;
// }
//
// static HMMIO get_mmioFromProfile(UINT uFlags, LPCWSTR lpszName)
// {
//     WCHAR str[128];
//     LPWSTR ptr, pszSnd;
//     HMMIO hmmio;
//     HKEY hUserKey, hRegSnd, hRegApp, hScheme, hSnd;
//     DWORD err, type, count;
//     BOOL bIsDefault;
//
//     TRACE("searching in SystemSound list for %s\n", debugstr_w(lpszName));
//
//     bIsDefault = (_wcsicmp(lpszName, L"SystemDefault") == 0);
//
//     GetProfileStringW(L"Sounds",
//                       bIsDefault ? L"Default" : lpszName,
//                       L"",
//                       str,
//                       ARRAY_SIZE(str));
//     if (!*str)
//         goto Next;
//
//     for (ptr = str; *ptr && *ptr != L','; ptr++);
//
//     if (*ptr)
//         *ptr = UNICODE_NULL;
//
//     hmmio = mmioOpenW(str, NULL, MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE);
//     if (hmmio)
//         return hmmio;
//
// Next:
//     /* we look up the registry under
//      *      HKCU\AppEvents\Schemes\Apps\.Default
//      *      HKCU\AppEvents\Schemes\Apps\<AppName>
//      */
//     err = RegOpenCurrentUser(KEY_READ, &hUserKey);
//     if (err == ERROR_SUCCESS)
//     {
//         err = RegOpenKeyW(hUserKey, L"AppEvents\\Schemes\\Apps", &hRegSnd);
//         RegCloseKey(hUserKey);
//     }
//
//     if (err != ERROR_SUCCESS)
//         goto None;
//
//     if (uFlags & SND_APPLICATION)
//     {
//         DWORD len;
//
//         err = ERROR_FILE_NOT_FOUND; /* error */
//         len = GetModuleFileNameW(NULL, str, ARRAY_SIZE(str));
//         if (len > 0 && len < ARRAY_SIZE(str))
//         {
//             for (ptr = str + lstrlenW(str) - 1; ptr >= str; ptr--)
//             {
//                 if (*ptr == L'.')
//                     *ptr = UNICODE_NULL;
//
//                 if (*ptr == L'\\')
//                 {
//                     err = RegOpenKeyW(hRegSnd, ptr + 1, &hRegApp);
//                     break;
//                 }
//             }
//         }
//     }
//     else
//     {
//         err = RegOpenKeyW(hRegSnd, L".Default", &hRegApp);
//     }
//
//     RegCloseKey(hRegSnd);
//
//     if (err != ERROR_SUCCESS)
//         goto None;
//
//     err = RegOpenKeyW(hRegApp,
//                       bIsDefault ? L".Default" : lpszName,
//                       &hScheme);
//
//     RegCloseKey(hRegApp);
//
//     if (err != ERROR_SUCCESS)
//         goto None;
//
//     err = RegOpenKeyW(hScheme, L".Current", &hSnd);
//
//     RegCloseKey(hScheme);
//
//     if (err != ERROR_SUCCESS)
//         goto None;
//
//     count = sizeof(str);
//     err = RegQueryValueExW(hSnd, NULL, 0, &type, (LPBYTE)str, &count);
//
//     RegCloseKey(hSnd);
//
//     if (err != ERROR_SUCCESS || !*str)
//         goto None;
//
//     if (type == REG_EXPAND_SZ)
//     {
//         count = PlaySound_ExpandEnvironmentStrings(str, NULL, 0);
//         if (count == 0)
//             goto None;
//
//         pszSnd = HeapAlloc(GetProcessHeap(), 0, count * sizeof(WCHAR));
//         if (!pszSnd)
//             goto None;
//
//         if (PlaySound_ExpandEnvironmentStrings(str, pszSnd, count) == 0)
//         {
//             HeapFree(GetProcessHeap(), 0, pszSnd);
//             goto None;
//         }
//     }
//     else if (type == REG_SZ)
//     {
//         /* The type is REG_SZ, no need to expand */
//         pszSnd = str;
//     }
//     else
//     {
//         /* Invalid type */
//         goto None;
//     }
//
//     hmmio = mmioOpenW(pszSnd, NULL, MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE);
//
//     if (type == REG_EXPAND_SZ)
//         HeapFree(GetProcessHeap(), 0, pszSnd);
//
//     if (hmmio)
//         return hmmio;
//
// None:
//     WARN("can't find SystemSound=%s !\n", debugstr_w(lpszName));
//     return NULL;
// }
//
// static HMMIO PlaySound_GetMMIO(LPCWSTR pszSound, HMODULE hMod, DWORD fdwSound)
// {
//     BOOL bIsDefault = FALSE;
//     HMMIO hmmio = NULL;
//
//     TRACE("SoundName=%s !\n", debugstr_w(pszSound));
//
//     if (fdwSound & SND_MEMORY)
//     {
//         PVOID data;
//         MMIOINFO mminfo;
//
//         /* NOTE: SND_RESOURCE has the SND_MEMORY bit set */
//         if ((fdwSound & SND_RESOURCE) == SND_RESOURCE)
//         {
//             HRSRC hRes;
//             HGLOBAL hGlob;
//
//             hRes = FindResourceW(hMod, pszSound, L"WAVE");
//             hGlob = LoadResource(hMod, hRes);
//             if (!hRes || !hGlob)
//                 goto Quit;
//
//             data = LockResource(hGlob);
//             FreeResource(hGlob);
//             if (!data)
//                 goto Quit;
//         }
//         else
//         {
//             data = (PVOID)pszSound;
//         }
//
//         ZeroMemory(&mminfo, sizeof(mminfo));
//         mminfo.fccIOProc = FOURCC_MEM;
//         mminfo.pchBuffer = data;
//         mminfo.cchBuffer = -1; /* FIXME: when a resource, could grab real size */
//
//         TRACE("Memory sound %p\n", data);
//
//         hmmio = mmioOpenW(NULL, &mminfo, MMIO_READ);
//     }
//     else if (fdwSound & SND_ALIAS)
//     {
//         LPCWSTR pszName;
//
//         /* NOTE: SND_ALIAS_ID has the SND_ALIAS bit set */
//         if ((fdwSound & SND_ALIAS_ID) == SND_ALIAS_ID)
//         {
//             if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMASTERISK)
//                 pszName = L"SystemAsterisk";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMDEFAULT)
//                 pszName = L"SystemDefault";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMEXCLAMATION)
//                 pszName = L"SystemExclamation";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMEXIT)
//                 pszName = L"SystemExit";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMHAND)
//                 pszName = L"SystemHand";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMQUESTION)
//                 pszName = L"SystemQuestion";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMSTART)
//                 pszName = L"SystemStart";
//             else if (pszSound == (LPCWSTR)SND_ALIAS_SYSTEMWELCOME)
//                 pszName = L"SystemWelcome";
//             else
//                 goto Quit;
//         }
//         else
//         {
//             pszName = pszSound;
//         }
//
//         bIsDefault = (_wcsicmp(pszName, L"SystemDefault") == 0);
//         hmmio = get_mmioFromProfile(fdwSound, pszName);
//     }
//     else if (fdwSound & SND_FILENAME)
//     {
//         hmmio = get_mmioFromFile(pszSound);
//     }
//     else
//     {
//         hmmio = get_mmioFromProfile(fdwSound, pszSound);
//         if (!hmmio)
//             hmmio = get_mmioFromFile(pszSound);
//     }
//
// Quit:
//     if (!hmmio && !(fdwSound & SND_NODEFAULT))
//     {
//         if (fdwSound & SND_APPLICATION)
//         {
//             if (!bIsDefault)
//             {
//                 /* Find application-defined default sound */
//                 hmmio = get_mmioFromProfile(fdwSound, L"SystemDefault");
//                 if (hmmio)
//                     return hmmio;
//             }
//
//             /* Find system default sound */
//             hmmio = get_mmioFromProfile(fdwSound & ~SND_APPLICATION, L"SystemDefault");
//         }
//         else if (!bIsDefault)
//         {
//             hmmio = get_mmioFromProfile(fdwSound, L"SystemDefault");
//         }
//     }
//
//     return hmmio;
// }
//
// struct playsound_data
// {
//     HANDLE  hEvent;
//     LONG    dwEventCount;
// };
//
// static void __stdcall PlaySound_Callback(HWAVEOUT hwo, UINT uMsg,
//                                         DWORD_PTR dwInstance,
//                                         DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     struct playsound_data*  s = (struct playsound_data*)dwInstance;
//
//     switch (uMsg) {
//     case WOM_OPEN:
//     case WOM_CLOSE:
//         break;
//     case WOM_DONE:
//         InterlockedIncrement(&s->dwEventCount);
//         TRACE("Returning waveHdr=%lx\n", dwParam1);
//         SetEvent(s->hEvent);
//         break;
//     default:
//         ERR("Unknown uMsg=%d\n", uMsg);
//     }
// }
//
// static void PlaySound_WaitDone(struct playsound_data* s)
// {
//     for (;;) {
//         if (InterlockedDecrement(&s->dwEventCount) >= 0) break;
//         InterlockedIncrement(&s->dwEventCount);
//
//         WaitForSingleObject(s->hEvent, INFINITE);
//     }
// }
//
// static BOOL PlaySound_IsString(DWORD fdwSound, const void* psz)
// {
//     /* SND_RESOURCE is 0x40004 while
//      * SND_MEMORY is 0x00004
//      */
//     switch (fdwSound & (SND_RESOURCE | SND_ALIAS_ID | SND_FILENAME))
//     {
//         case SND_RESOURCE:
//             return HIWORD(psz) != 0; /* by name or by ID ? */
//
//         case SND_ALIAS_ID:
//         case SND_MEMORY:
//             return FALSE;
//
//         case SND_ALIAS:
//         case SND_FILENAME:
//         case 0:
//             return TRUE;
//
//         default:
//             FIXME("WTF\n");
//             return FALSE;
//     }
// }
//
// static void     PlaySound_Free(WINE_PLAYSOUND* wps)
// {
//     EnterCriticalSection(&WINMM_cs);
//     PlaySoundCurrent = NULL;
//     SetEvent(psLastEvent);
//     LeaveCriticalSection(&WINMM_cs);
//     if (wps->hmmio) mmioClose(wps->hmmio, 0);
//     HeapFree(GetProcessHeap(), 0, wps);
// }
//
// static WINE_PLAYSOUND* PlaySound_AllocAndGetMMIO(const void* pszSound, HMODULE hmod,
//                                                  DWORD fdwSound, BOOL bUnicode)
// {
//     BOOL bIsString;
//     LPCWSTR pszSoundW;
//     UNICODE_STRING usBuffer;
//     WINE_PLAYSOUND* wps;
//
//     bIsString = PlaySound_IsString(fdwSound, pszSound);
//
//     if (bIsString && !bUnicode)
//     {
//         RtlCreateUnicodeStringFromAsciiz(&usBuffer, pszSound);
//         if (!usBuffer.Buffer)
//             return NULL;
//
//         pszSoundW = usBuffer.Buffer;
//     }
//     else
//     {
//         pszSoundW = pszSound;
//     }
//
//     wps = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(*wps));
//     if (wps)
//     {
//         /* construct an MMIO stream (either in memory, or from a file) */
//         wps->hmmio = PlaySound_GetMMIO(pszSoundW, hmod, fdwSound);
//         if (!wps->hmmio)
//         {
//             PlaySound_Free(wps);
//             wps = NULL;
//         }
//     }
//
//     if (bIsString && !bUnicode)
//         RtlFreeUnicodeString(&usBuffer);
//
//     return wps;
// }
//
// static BOOL proc_PlaySound(WINE_PLAYSOUND *wps)
// {
//     BOOL                bRet = FALSE;
//     MMCKINFO            ckMainRIFF;
//     MMCKINFO            mmckInfo;
//     LPWAVEFORMATEX      lpWaveFormat = NULL;
//     HWAVEOUT            hWave = 0;
//     LPWAVEHDR           waveHdr = NULL;
//     INT                 count, bufsize, left, index;
//     struct playsound_data       s;
//     LONG                r;
//
//     s.hEvent = 0;
//
//     if (mmioDescend(wps->hmmio, &ckMainRIFF, NULL, 0))
//         goto errCleanUp;
//
//     TRACE("ParentChunk ckid=%.4s fccType=%.4s cksize=%08X\n",
//           (LPSTR)&ckMainRIFF.ckid, (LPSTR)&ckMainRIFF.fccType, ckMainRIFF.cksize);
//
//     if ((ckMainRIFF.ckid != FOURCC_RIFF) ||
//         (ckMainRIFF.fccType != mmioFOURCC('W', 'A', 'V', 'E')))
//         goto errCleanUp;
//
//     mmckInfo.ckid = mmioFOURCC('f', 'm', 't', ' ');
//     if (mmioDescend(wps->hmmio, &mmckInfo, &ckMainRIFF, MMIO_FINDCHUNK))
//         goto errCleanUp;
//
//     TRACE("Chunk Found ckid=%.4s fccType=%08x cksize=%08X\n",
//           (LPSTR)&mmckInfo.ckid, mmckInfo.fccType, mmckInfo.cksize);
//
//     lpWaveFormat = HeapAlloc(GetProcessHeap(), 0, mmckInfo.cksize);
//     if (!lpWaveFormat)
//         goto errCleanUp;
//     r = mmioRead(wps->hmmio, (HPSTR)lpWaveFormat, mmckInfo.cksize);
//     if (r < 0 || r < sizeof(PCMWAVEFORMAT))
//         goto errCleanUp;
//
//     TRACE("wFormatTag=%04X !\n",    lpWaveFormat->wFormatTag);
//     TRACE("nChannels=%d\n",         lpWaveFormat->nChannels);
//     TRACE("nSamplesPerSec=%d\n",    lpWaveFormat->nSamplesPerSec);
//     TRACE("nAvgBytesPerSec=%d\n",   lpWaveFormat->nAvgBytesPerSec);
//     TRACE("nBlockAlign=%d\n",       lpWaveFormat->nBlockAlign);
//     TRACE("wBitsPerSample=%u !\n",  lpWaveFormat->wBitsPerSample);
//
//     /* move to end of 'fmt ' chunk */
//     mmioAscend(wps->hmmio, &mmckInfo, 0);
//
//     mmckInfo.ckid = mmioFOURCC('d', 'a', 't', 'a');
//     if (mmioDescend(wps->hmmio, &mmckInfo, &ckMainRIFF, MMIO_FINDCHUNK))
//         goto errCleanUp;
//
//     TRACE("Chunk Found ckid=%.4s fccType=%08x cksize=%08X\n",
//           (LPSTR)&mmckInfo.ckid, mmckInfo.fccType, mmckInfo.cksize);
//
//     s.hEvent = CreateEventW(NULL, FALSE, FALSE, NULL);
//     if (!s.hEvent || bPlaySoundStop)
//         goto errCleanUp;
//
//     if (waveOutOpen(&hWave, WAVE_MAPPER, lpWaveFormat, (DWORD_PTR)PlaySound_Callback,
//                     (DWORD_PTR)&s, CALLBACK_FUNCTION) != MMSYSERR_NOERROR)
//         goto errCleanUp;
//
//     /* make it so that 3 buffers per second are needed */
//     bufsize = (((lpWaveFormat->nAvgBytesPerSec / 3) - 1) / lpWaveFormat->nBlockAlign + 1) *
//         lpWaveFormat->nBlockAlign;
//     waveHdr = HeapAlloc(GetProcessHeap(), 0, 2 * sizeof(WAVEHDR) + 2 * bufsize);
//     if (!waveHdr)
//         goto errCleanUp;
//     waveHdr[0].lpData = (char*)waveHdr + 2 * sizeof(WAVEHDR);
//     waveHdr[1].lpData = (char*)waveHdr + 2 * sizeof(WAVEHDR) + bufsize;
//     waveHdr[0].dwUser = waveHdr[1].dwUser = 0L;
//     waveHdr[0].dwLoops = waveHdr[1].dwLoops = 0L;
//     waveHdr[0].dwFlags = waveHdr[1].dwFlags = 0L;
//     waveHdr[0].dwBufferLength = waveHdr[1].dwBufferLength = bufsize;
//     if (waveOutPrepareHeader(hWave, &waveHdr[0], sizeof(WAVEHDR)) ||
//         waveOutPrepareHeader(hWave, &waveHdr[1], sizeof(WAVEHDR))) {
//         goto errCleanUp;
//     }
//
//     wps->hWave = hWave;
//     s.dwEventCount = 1L; /* for first buffer */
//     index = 0;
//
//     do {
//         left = mmckInfo.cksize;
//
//         mmioSeek(wps->hmmio, mmckInfo.dwDataOffset, SEEK_SET);
//         while (left)
//         {
//             if (bPlaySoundStop)
//             {
//                 wps->bLoop = FALSE;
//                 break;
//             }
//             count = mmioRead(wps->hmmio, waveHdr[index].lpData, min(bufsize, left));
//             if (count < 1) break;
//             left -= count;
//             waveHdr[index].dwBufferLength = count;
//             if (waveOutWrite(hWave, &waveHdr[index], sizeof(WAVEHDR)) == MMSYSERR_NOERROR) {
//                 index ^= 1;
//                 PlaySound_WaitDone(&s);
//             }
//             else {
//                 ERR("Aborting play loop, waveOutWrite error\n");
//                 wps->bLoop = FALSE;
//                 break;
//             }
//         }
//         bRet = TRUE;
//     } while (wps->bLoop);
//
//     PlaySound_WaitDone(&s); /* to balance first buffer */
//     waveOutReset(hWave);
//
//     waveOutUnprepareHeader(hWave, &waveHdr[0], sizeof(WAVEHDR));
//     waveOutUnprepareHeader(hWave, &waveHdr[1], sizeof(WAVEHDR));
//
// errCleanUp:
//     TRACE("Done playing sound => %s!\n", bRet ? "ok" : "ko");
//     HeapFree(GetProcessHeap(), 0, lpWaveFormat);
//     if (hWave)
//     {
//         EnterCriticalSection(&WINMM_cs);
//         /* the CS prevents a concurrent waveOutReset */
//         wps->hWave = 0;
//         LeaveCriticalSection(&WINMM_cs);
//         while (waveOutClose(hWave) == WAVERR_STILLPLAYING)
//             Sleep(100);
//     }
//     CloseHandle(s.hEvent);
//     HeapFree(GetProcessHeap(), 0, waveHdr);
//
//     PlaySound_Free(wps);
//
//     return bRet;
// }
//
// static DWORD WINAPI PlaySoundAsyncThreadProc(LPVOID lpParameter)
// {
//     WINE_PLAYSOUND *wps = (WINE_PLAYSOUND*)lpParameter;
//
//     /* Play the sound */
//     proc_PlaySound(wps);
//
//     return 0;
// }
//
// static BOOL proc_PlaySoundAsync(WINE_PLAYSOUND *wps)
// {
//     HANDLE hThread;
//
//     /* Create a thread to play the sound asynchronously */
//     hThread = CreateThread(NULL, 0, PlaySoundAsyncThreadProc, wps, 0, NULL);
//     if (hThread)
//     {
//         SetThreadPriority(hThread, THREAD_PRIORITY_TIME_CRITICAL);
//         CloseHandle(hThread);
//         return TRUE;
//     }
//
//     /* Error cases */
//     PlaySound_Free(wps);
//     return FALSE;
// }
//
// static BOOL MULTIMEDIA_PlaySound(const void* pszSound, HMODULE hmod, DWORD fdwSound, BOOL bUnicode)
// {
//     WINE_PLAYSOUND*     wps = NULL;
//
//     TRACE("pszSound='%p' hmod=%p fdwSound=%08X\n",
//           pszSound, hmod, fdwSound);
//
//     /* SND_NOWAIT is ignored in w95/2k/xp. */
//     if ((fdwSound & SND_NOSTOP) && PlaySoundCurrent != NULL)
//         return FALSE;
//
//     /* alloc internal structure, if we need to play something */
//     if (pszSound && !(fdwSound & SND_PURGE))
//     {
//         if (!(wps = PlaySound_AllocAndGetMMIO(pszSound, hmod, fdwSound, bUnicode)))
//             return FALSE;
//     }
//
//     EnterCriticalSection(&WINMM_cs);
//     /* since several threads can enter PlaySound in parallel, we're not
//      * sure, at this point, that another thread didn't start a new playsound
//      */
//     while (PlaySoundCurrent != NULL)
//     {
//         ResetEvent(psLastEvent);
//         /* FIXME: doc says we have to stop all instances of pszSound if it's non
//          * NULL... as of today, we stop all playing instances */
//         bPlaySoundStop = TRUE;
//         if (PlaySoundCurrent->hWave)
//             waveOutReset(PlaySoundCurrent->hWave);
//
//         LeaveCriticalSection(&WINMM_cs);
//         WaitForSingleObject(psLastEvent, INFINITE);
//         EnterCriticalSection(&WINMM_cs);
//
//         bPlaySoundStop = FALSE;
//     }
//
//     PlaySoundCurrent = wps;
//     LeaveCriticalSection(&WINMM_cs);
//
//     if (!wps) return TRUE;
//
//     if (fdwSound & SND_ASYNC)
//     {
//         wps->bLoop = (fdwSound & SND_LOOP) ? TRUE : FALSE;
//
//         return proc_PlaySoundAsync(wps);
//     }
//
//     return proc_PlaySound(wps);
// }
//
// /**************************************************************************
//  * 				PlaySoundA		[WINMM.@]
//  */
// BOOL WINAPI PlaySoundA(LPCSTR pszSoundA, HMODULE hmod, DWORD fdwSound)
// {
//     return MULTIMEDIA_PlaySound(pszSoundA, hmod, fdwSound, FALSE);
// }
//
// /**************************************************************************
//  * 				PlaySoundW		[WINMM.@]
//  */
// BOOL WINAPI PlaySoundW(LPCWSTR pszSoundW, HMODULE hmod, DWORD fdwSound)
// {
//     return MULTIMEDIA_PlaySound(pszSoundW, hmod, fdwSound, TRUE);
// }
//
// /**************************************************************************
//  * 				sndPlaySoundA		[WINMM.@]
//  */
// BOOL WINAPI sndPlaySoundA(LPCSTR pszSoundA, UINT uFlags)
// {
//     uFlags &= SND_RESOURCE|SND_ALIAS_ID|SND_FILENAME|SND_ASYNC|SND_LOOP|SND_MEMORY|SND_NODEFAULT|SND_NOSTOP|SND_SYNC;
//     return MULTIMEDIA_PlaySound(pszSoundA, 0, uFlags, FALSE);
// }
//
// /**************************************************************************
//  * 				sndPlaySoundW		[WINMM.@]
//  */
// BOOL WINAPI sndPlaySoundW(LPCWSTR pszSound, UINT uFlags)
// {
//     uFlags &= SND_RESOURCE|SND_ALIAS_ID|SND_FILENAME|SND_ASYNC|SND_LOOP|SND_MEMORY|SND_NODEFAULT|SND_NOSTOP|SND_SYNC;
//     return MULTIMEDIA_PlaySound(pszSound, 0, uFlags, TRUE);
// }
//
// /**************************************************************************
//  * 				mmsystemGetVersion	[WINMM.@]
//  */
// UINT WINAPI mmsystemGetVersion(void)
// {
//     TRACE("3.10 (Win95?)\n");
//     return 0x030a;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
