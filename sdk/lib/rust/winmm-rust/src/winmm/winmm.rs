// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winmm::mci::MCI_SendCommand;
use crate::winmm::driver::DRIVER_UnloadAll;
use crate::winmm::driver::DriverCallback;
use crate::winmm::lolvldrv::MMDRV_Alloc;
use crate::winmm::lolvldrv::MMDRV_Close;
use crate::winmm::lolvldrv::MMDRV_Exit;
use crate::winmm::lolvldrv::MMDRV_Free;
use crate::winmm::lolvldrv::MMDRV_Get;
use crate::winmm::lolvldrv::MMDRV_GetNum;
use crate::winmm::lolvldrv::MMDRV_GetRelated;
use crate::winmm::lolvldrv::MMDRV_Init;
use crate::winmm::lolvldrv::MMDRV_Message;
use crate::winmm::lolvldrv::MMDRV_Open;
use crate::winmm::lolvldrv::MMDRV_PhysicalFeatures;
use crate::winmm::time::TIME_MMTimeStop;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut hWinMM32Instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut psLastEvent: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

#[no_mangle]
pub static mut WINMM_cs: CRITICAL_SECTION = _RTL_CRITICAL_SECTION {
    DebugInfo: ::core::ptr::null::<_RTL_CRITICAL_SECTION_DEBUG>()
        as *mut _RTL_CRITICAL_SECTION_DEBUG,
    LockCount: 0,
    RecursionCount: 0,
    OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    SpinCount: 0,
};

// krnl386 entry points declared `(WINAPI *)` in winmm.c: `extern "system"`.
static mut pGetModuleHandle16: Option<unsafe extern "system" fn(LPCSTR) -> HANDLE> = None;

static mut pLoadLibrary16: Option<unsafe extern "system" fn(LPCSTR) -> DWORD> = None;

#[repr(C)]
pub struct WINE_MIDIStream {
    pub hDevice: HMIDIOUT,
    pub hThread: HANDLE,
    pub dwThreadID: DWORD,
    pub dwTempo: DWORD,
    pub dwTimeDiv: DWORD,
    pub dwPositionMS: DWORD,
    pub dwPulses: DWORD,
    pub dwStartTicks: DWORD,
    pub wFlags: WORD,
    pub hEvent: HANDLE,
    pub lpMidiHdr: LPMIDIHDR,
}

pub const WINE_MSM_HEADER: u32 = WM_USER + 0;

pub const WINE_MSM_STOP: u32 = WM_USER + 1;

#[repr(C)]
pub struct mm_starter {
    pub cb: LPTASKCALLBACK,
    pub client: DWORD,
    pub event: HANDLE,
}
unsafe extern "C" fn WINMM_CreateIData(hInstDLL: HINSTANCE) -> BOOL {
    hWinMM32Instance = hInstDLL;
    psLastEvent = CreateEventW(core::ptr::null_mut(), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    InitializeCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
    return (TRUE) as BOOL;
}
unsafe extern "C" fn WINMM_DeleteIData() {
    TIME_MMTimeStop();

    CloseHandle(psLastEvent);
    DeleteCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
}
#[no_mangle]
pub unsafe extern "C" fn WINMM_CheckForMMSystem() -> BOOL {
    static mut loaded: c_int = 0;
    if loaded == 0 {
        let mut h: HANDLE = GetModuleHandleA(b"kernel32\0".as_ptr() as LPCSTR) as HANDLE;
        loaded = -1;
        if !h.is_null() {
            pGetModuleHandle16 = core::mem::transmute(GetProcAddress(
                h as HINSTANCE,
                b"GetModuleHandle16\0".as_ptr() as LPCSTR,
            ));
            pLoadLibrary16 = core::mem::transmute(GetProcAddress(
                h as HINSTANCE,
                35 as usize as LPCSTR,
            ));
            if pGetModuleHandle16.is_some()
                && pLoadLibrary16.is_some()
                && (!((pGetModuleHandle16.unwrap_unchecked())(b"MMSYSTEM.DLL\0".as_ptr() as LPCSTR))
                    .is_null()
                    || (pLoadLibrary16.unwrap_unchecked())(b"MMSYSTEM.DLL\0".as_ptr() as LPCSTR) != 0)
            {
                loaded = 1;
            }
        }
    }
    (loaded > 0) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn WINMM_ErrorToString(mut error: MMRESULT) -> *const ::core::ffi::c_char {
    static mut unknown: [::core::ffi::c_char; 32] = [0; 32];
    match error {
        MMSYSERR_NOERROR => return b"MMSYSERR_NOERROR\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_ERROR => return b"MMSYSERR_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_BADDEVICEID => return b"MMSYSERR_BADDEVICEID\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_NOTENABLED => return b"MMSYSERR_NOTENABLED\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_ALLOCATED => return b"MMSYSERR_ALLOCATED\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_INVALHANDLE => return b"MMSYSERR_INVALHANDLE\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_NODRIVER => return b"MMSYSERR_NODRIVER\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_NOMEM => return b"MMSYSERR_NOMEM\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_NOTSUPPORTED => return b"MMSYSERR_NOTSUPPORTED\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_BADERRNUM => return b"MMSYSERR_BADERRNUM\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_INVALFLAG => return b"MMSYSERR_INVALFLAG\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_INVALPARAM => return b"MMSYSERR_INVALPARAM\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_HANDLEBUSY => return b"MMSYSERR_HANDLEBUSY\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_INVALIDALIAS => return b"MMSYSERR_INVALIDALIAS\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_BADDB => return b"MMSYSERR_BADDB\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_KEYNOTFOUND => return b"MMSYSERR_KEYNOTFOUND\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_READERROR => return b"MMSYSERR_READERROR\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_WRITEERROR => return b"MMSYSERR_WRITEERROR\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_DELETEERROR => return b"MMSYSERR_DELETEERROR\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_VALNOTFOUND => return b"MMSYSERR_VALNOTFOUND\0" as *const u8 as *const ::core::ffi::c_char,
        MMSYSERR_NODRIVERCB => return b"MMSYSERR_NODRIVERCB\0" as *const u8 as *const ::core::ffi::c_char,
        WAVERR_BADFORMAT => return b"WAVERR_BADFORMAT\0" as *const u8 as *const ::core::ffi::c_char,
        WAVERR_STILLPLAYING => return b"WAVERR_STILLPLAYING\0" as *const u8 as *const ::core::ffi::c_char,
        WAVERR_UNPREPARED => return b"WAVERR_UNPREPARED\0" as *const u8 as *const ::core::ffi::c_char,
        WAVERR_SYNC => return b"WAVERR_SYNC\0" as *const u8 as *const ::core::ffi::c_char,
        MIDIERR_INVALIDSETUP => return b"MIDIERR_INVALIDSETUP\0" as *const u8 as *const ::core::ffi::c_char,
        MIDIERR_NODEVICE => return b"MIDIERR_NODEVICE\0" as *const u8 as *const ::core::ffi::c_char,
        MIDIERR_STILLPLAYING => return b"MIDIERR_STILLPLAYING\0" as *const u8 as *const ::core::ffi::c_char,
        MIDIERR_UNPREPARED => return b"MIDIERR_UNPREPARED\0" as *const u8 as *const ::core::ffi::c_char,
        _ => {}
    }
    sprintf(
        &raw mut unknown as *mut ::core::ffi::c_char,
        b"Unknown(0x%08x)\0" as *const u8 as *const ::core::ffi::c_char,
        error,
    );
    return &raw mut unknown as *mut ::core::ffi::c_char;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL);

            if WINMM_CreateIData(hInstDLL) == 0 {
                return (FALSE) as BOOL;
            }
            if MMDRV_Init() == 0 {
                WINMM_DeleteIData();
                return (FALSE) as BOOL;
            }
        }
        DLL_PROCESS_DETACH => {
            MCI_SendCommand(MCI_ALL_DEVICE_ID, MCI_CLOSE as UINT16, MCI_WAIT as DWORD_PTR, 0);
            MMDRV_Exit();

            if fImpLoad.is_null() {
                DRIVER_UnloadAll();
            }

            WINMM_DeleteIData();
        }
        _ => {}
    }
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn WINMM_CheckCallback(dwCallback: DWORD_PTR, fdwOpen: DWORD, mixer: BOOL) -> MMRESULT {
    match fdwOpen & CALLBACK_TYPEMASK {
        CALLBACK_NULL => {}
        CALLBACK_WINDOW => {
            if dwCallback != 0 && IsWindow(dwCallback as HWND) == 0 {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
        }
        CALLBACK_FUNCTION => {
            if mixer != 0 {
                return MMSYSERR_INVALFLAG as MMRESULT;
            }
        }
        CALLBACK_THREAD | CALLBACK_EVENT => {
            if mixer != 0 {
                return MMSYSERR_NOTSUPPORTED as MMRESULT;
            }
        }
        _ => {
            WARN!(
                b"Unknown callback type %d\n\0".as_ptr() as PCHAR,
                HIWORD!(fdwOpen) as ::core::ffi::c_int,
            );
        }
    }
    MMSYSERR_NOERROR as MMRESULT
}
unsafe extern "C" fn MIXER_GetDev(hmix: HMIXEROBJ, dwFlags: DWORD, lplpwm: *mut LPWINE_MIXER) -> UINT {
    let mut lpwm: LPWINE_MIXER = core::ptr::null_mut();
    let mut uRet: UINT = MMSYSERR_NOERROR;
    match dwFlags & 0xF0000000 {
        MIXER_OBJECTF_MIXER => {
            lpwm = MMDRV_Get(hmix as HANDLE, MMDRV_MIXER as UINT, TRUE as BOOL) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_HMIXER => {
            lpwm = MMDRV_Get(hmix as HANDLE, MMDRV_MIXER as UINT, FALSE as BOOL) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_WAVEOUT => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_WAVEOUT as UINT, TRUE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_HWAVEOUT => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_WAVEOUT as UINT, FALSE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_WAVEIN => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_WAVEIN as UINT, TRUE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_HWAVEIN => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_WAVEIN as UINT, FALSE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_MIDIOUT => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_MIDIOUT as UINT, TRUE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_HMIDIOUT => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_MIDIOUT as UINT, FALSE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_MIDIIN => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_MIDIIN as UINT, TRUE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_HMIDIIN => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_MIDIIN as UINT, FALSE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        MIXER_OBJECTF_AUX => {
            lpwm = MMDRV_GetRelated(hmix as HANDLE, MMDRV_AUX as UINT, TRUE as BOOL, MMDRV_MIXER as UINT) as LPWINE_MIXER;
        }
        _ => {
            WINE_WARN!("Unsupported flag (%08lx)\n", dwFlags & 0xF0000000);
            lpwm = core::ptr::null_mut();
            uRet = MMSYSERR_INVALFLAG;
        }
    }
    *lplpwm = lpwm;
    if lpwm == core::ptr::null_mut() && uRet == MMSYSERR_NOERROR {
        uRet = MMSYSERR_INVALPARAM;
    }
    return uRet;
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetNumDevs() -> UINT {
    return MMDRV_GetNum(MMDRV_MIXER);
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetDevCapsA(uDeviceID: UINT_PTR, lpCaps: LPMIXERCAPSA, uSize: UINT) -> UINT {
    let mut micW: MIXERCAPSW = core::mem::zeroed();
    let mut ret: UINT;

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    ret = mixerGetDevCapsW(uDeviceID, core::ptr::addr_of_mut!(micW), core::mem::size_of::<MIXERCAPSW>() as UINT);

    if ret == MMSYSERR_NOERROR as UINT {
        let mut micA: MIXERCAPSA = core::mem::zeroed();
        micA.wMid = micW.wMid;
        micA.wPid = micW.wPid;
        micA.vDriverVersion = micW.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(micW.szPname) as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::addr_of_mut!(micA.szPname) as LPSTR,
            core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        micA.fdwSupport = micW.fdwSupport;
        micA.cDestinations = micW.cDestinations;
        memcpy(
            lpCaps as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(micA) as *const core::ffi::c_void,
            min(uSize as size_t, core::mem::size_of::<MIXERCAPSA>() as size_t),
        );
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetDevCapsW(uDeviceID: UINT_PTR, lpCaps: LPMIXERCAPSW, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD;

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    wmld = MMDRV_Get(uDeviceID as HANDLE, MMDRV_MIXER as UINT, (TRUE as BOOLEAN) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_BADDEVICEID as UINT;
    }

    return MMDRV_Message(wmld, MXDM_GETDEVCAPS as UINT, lpCaps as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn MIXER_WCallback(hmx: HMIXEROBJ, uMsg: UINT, dwInstance: DWORD_PTR, dwParam: DWORD_PTR, param2: DWORD_PTR) {
    let hWnd: HWND = dwInstance as HWND;

    if dwInstance == 0 {
        return;
    }

    PostMessageW(hWnd, uMsg, hmx as WPARAM, dwParam as LPARAM);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn MIXER_WCallback(hmx: HMIXEROBJ, uMsg: UINT, dwInstance: DWORD_PTR, dwParam: DWORD_PTR, param2: DWORD_PTR) {
    let hWnd: HWND = dwInstance as HWND;

    if dwInstance == 0 {
        return;
    }

    PostMessageW(hWnd, uMsg, hmx as WPARAM, dwParam as LPARAM);
}

#[no_mangle]
pub unsafe extern "system" fn mixerOpen(
    lphMix: LPHMIXER,
    uDeviceID: UINT,
    mut dwCallback: DWORD_PTR,
    mut dwInstance: DWORD_PTR,
    mut fdwOpen: DWORD,
) -> UINT {
    let mut hMix: HANDLE = core::ptr::null_mut();
    let mut wmld: LPWINE_MLD;
    let mut dwRet: DWORD;
    let mut mod_0: MIXEROPENDESC = core::mem::zeroed();

    dwRet = WINMM_CheckCallback(dwCallback, fdwOpen, TRUE as BOOL) as DWORD;
    if dwRet != MMSYSERR_NOERROR as DWORD {
        return dwRet as UINT;
    }

    mod_0.dwCallback = MIXER_WCallback as DWORD_PTR;
    if (fdwOpen & CALLBACK_TYPEMASK as DWORD) == CALLBACK_WINDOW as DWORD {
        mod_0.dwInstance = dwCallback;
    } else {
        mod_0.dwInstance = 0 as DWORD_PTR;
    }

    wmld = MMDRV_Alloc(
        core::mem::size_of::<WINE_MIXER>() as UINT,
        MMDRV_MIXER as UINT,
        &raw mut hMix,
        &raw mut fdwOpen,
        &raw mut dwCallback,
        &raw mut dwInstance,
    );
    (*wmld).uDeviceID = uDeviceID;
    mod_0.hmx = hMix as HMIXEROBJ;

    dwRet = MMDRV_Open(
        wmld,
        MXDM_OPEN as UINT,
        &raw mut mod_0 as DWORD_PTR,
        CALLBACK_FUNCTION as DWORD,
    ) as DWORD;

    if dwRet != MMSYSERR_NOERROR as DWORD {
        MMDRV_Free(hMix, wmld);
        hMix = core::ptr::null_mut();
    }
    if !lphMix.is_null() {
        *lphMix = hMix as HMIXER;
    }

    return dwRet as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn mixerClose(hMix: HMIXER) -> UINT {
    let mut wmld: LPWINE_MLD;
    let mut dwRet: DWORD;
    wmld = MMDRV_Get(hMix as HANDLE, MMDRV_MIXER, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    dwRet = MMDRV_Close(wmld, MXDM_CLOSE);
    MMDRV_Free(hMix as HANDLE, wmld);
    return dwRet;
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetID(hmix: HMIXEROBJ, lpid: LPUINT, fdwID: DWORD) -> UINT {
    let mut lpwm: LPWINE_MIXER = core::ptr::null_mut();
    let mut uRet: UINT = MMSYSERR_NOERROR;
    uRet = MIXER_GetDev(hmix, fdwID, &mut lpwm);
    if uRet != MMSYSERR_NOERROR {
        return uRet;
    }
    if !lpid.is_null() {
        *lpid = (*lpwm).mld.uDeviceID;
    }
    uRet
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetControlDetailsW(hmix: HMIXEROBJ, lpmcdW: LPMIXERCONTROLDETAILS, fdwDetails: DWORD) -> UINT {
    let mut lpwm: LPWINE_MIXER = core::ptr::null_mut();
    let mut uRet: UINT = MMSYSERR_NOERROR;
    uRet = MIXER_GetDev(hmix, fdwDetails, &mut lpwm);
    if uRet != MMSYSERR_NOERROR {
        return uRet;
    }
    if lpmcdW.is_null() || (*lpmcdW).cbStruct != core::mem::size_of::<MIXERCONTROLDETAILS>() as DWORD {
        return MMSYSERR_INVALPARAM;
    }
    MMDRV_Message(&raw mut (*lpwm).mld, MXDM_GETCONTROLDETAILS, lpmcdW as DWORD_PTR, fdwDetails as DWORD_PTR)
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetControlDetailsA(hmix: HMIXEROBJ, lpmcdA: LPMIXERCONTROLDETAILS, fdwDetails: DWORD) -> UINT {
    let mut ret: DWORD = MMSYSERR_NOTENABLED;
    if lpmcdA.is_null() || (*lpmcdA).cbStruct as usize != core::mem::size_of::<MIXERCONTROLDETAILS>() {
        return MMSYSERR_INVALPARAM;
    }
    match fdwDetails & MIXER_GETCONTROLDETAILSF_QUERYMASK {
        MIXER_GETCONTROLDETAILSF_VALUE => {
            ret = mixerGetControlDetailsW(hmix, lpmcdA, fdwDetails) as DWORD;
        }
        MIXER_GETCONTROLDETAILSF_LISTTEXT => {
            let mut pDetailsA: *mut MIXERCONTROLDETAILS_LISTTEXTA = (*lpmcdA).paDetails as *mut MIXERCONTROLDETAILS_LISTTEXTA;
            let mut pDetailsW: *mut MIXERCONTROLDETAILS_LISTTEXTW = core::ptr::null_mut();
            let mut size: ::core::ffi::c_int = (max(1, (*lpmcdA).cChannels) as usize
                * core::mem::size_of::<MIXERCONTROLDETAILS_LISTTEXTW>()) as ::core::ffi::c_int;
            let mut i: ::core::ffi::c_uint = 0;

            if (*lpmcdA).u.cMultipleItems != 0 {
                size = (size as DWORD).wrapping_mul((*lpmcdA).u.cMultipleItems) as ::core::ffi::c_int;
            }
            pDetailsW = HeapAlloc(GetProcessHeap(), 0, size as SIZE_T)
                as *mut MIXERCONTROLDETAILS_LISTTEXTW;
            (*lpmcdA).paDetails = pDetailsW as PVOID;
            (*lpmcdA).cbDetails = core::mem::size_of::<MIXERCONTROLDETAILS_LISTTEXTW>() as DWORD;
            ret = mixerGetControlDetailsW(hmix, lpmcdA, fdwDetails) as DWORD;
            if ret == MMSYSERR_NOERROR {
                i = 0;
                while (i as DWORD) < (*lpmcdA).u.cMultipleItems.wrapping_mul((*lpmcdA).cChannels) {
                    (*pDetailsA).dwParam1 = (*pDetailsW).dwParam1;
                    (*pDetailsA).dwParam2 = (*pDetailsW).dwParam2;
                    WideCharToMultiByte(
                        CP_ACP,
                        0,
                        core::ptr::addr_of_mut!((*pDetailsW).szName) as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        core::ptr::addr_of_mut!((*pDetailsA).szName) as LPSTR,
                        core::mem::size_of::<[CHAR; 64]>() as ::core::ffi::c_int,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    pDetailsA = pDetailsA.offset(1);
                    pDetailsW = pDetailsW.offset(1);
                    i = i.wrapping_add(1);
                }
                pDetailsA = pDetailsA.offset(
                    -((*lpmcdA).u.cMultipleItems.wrapping_mul((*lpmcdA).cChannels) as isize),
                );
                pDetailsW = pDetailsW.offset(
                    -((*lpmcdA).u.cMultipleItems.wrapping_mul((*lpmcdA).cChannels) as isize),
                );
            }
            HeapFree(GetProcessHeap(), 0, pDetailsW as PVOID);
            (*lpmcdA).paDetails = pDetailsA as PVOID;
            (*lpmcdA).cbDetails = core::mem::size_of::<MIXERCONTROLDETAILS_LISTTEXTA>() as DWORD;
        }
        _ => {
            ERR!(b"Unsupported fdwDetails=0x%08x\n\0".as_ptr() as PCHAR, fdwDetails);
        }
    }

    ret as UINT
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetLineControlsA(hmix: HMIXEROBJ, lpmlcA: LPMIXERLINECONTROLSA, fdwControls: DWORD) -> UINT {
    let mut mlcW: MIXERLINECONTROLSW = core::mem::zeroed();
    let mut ret: DWORD;
    let mut i: ::core::ffi::c_uint;

    if lpmlcA.is_null()
        || (*lpmlcA).cbStruct as usize != ::core::mem::size_of::<MIXERLINECONTROLSA>()
        || (*lpmlcA).cbmxctrl as usize != ::core::mem::size_of::<MIXERCONTROLA>()
    {
        return MMSYSERR_INVALPARAM as UINT;
    }

    mlcW.cbStruct = ::core::mem::size_of::<MIXERLINECONTROLSW>() as DWORD;
    mlcW.dwLineID = (*lpmlcA).dwLineID;
    mlcW.u.dwControlID = (*lpmlcA).u.dwControlID;
    mlcW.u.dwControlType = (*lpmlcA).u.dwControlType;

    if MIXER_GETLINECONTROLSF_ONEBYTYPE as DWORD == (fdwControls & MIXER_GETLINECONTROLSF_QUERYMASK as DWORD) {
        mlcW.cControls = 1 as DWORD;
    } else {
        mlcW.cControls = (*lpmlcA).cControls;
    }
    mlcW.cbmxctrl = ::core::mem::size_of::<MIXERCONTROLW>() as DWORD;
    mlcW.pamxctrl = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        mlcW.cControls.wrapping_mul(mlcW.cbmxctrl) as SIZE_T,
    ) as LPMIXERCONTROLW;

    ret = mixerGetLineControlsW(hmix, &mut mlcW, fdwControls) as DWORD;

    if ret == MMSYSERR_NOERROR as DWORD {
        (*lpmlcA).dwLineID = mlcW.dwLineID;
        (*lpmlcA).u.dwControlID = mlcW.u.dwControlID;
        (*lpmlcA).u.dwControlType = mlcW.u.dwControlType;

        i = 0 as ::core::ffi::c_uint;
        while (i as DWORD) < mlcW.cControls {
            (*(*lpmlcA).pamxctrl.offset(i as isize)).cbStruct =
                ::core::mem::size_of::<MIXERCONTROLA>() as DWORD;
            (*(*lpmlcA).pamxctrl.offset(i as isize)).dwControlID =
                (*mlcW.pamxctrl.offset(i as isize)).dwControlID;
            (*(*lpmlcA).pamxctrl.offset(i as isize)).dwControlType =
                (*mlcW.pamxctrl.offset(i as isize)).dwControlType;
            (*(*lpmlcA).pamxctrl.offset(i as isize)).fdwControl =
                (*mlcW.pamxctrl.offset(i as isize)).fdwControl;
            (*(*lpmlcA).pamxctrl.offset(i as isize)).cMultipleItems =
                (*mlcW.pamxctrl.offset(i as isize)).cMultipleItems;
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut (*mlcW.pamxctrl.offset(i as isize)).szShortName as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                &raw mut (*(*lpmlcA).pamxctrl.offset(i as isize)).szShortName as LPSTR,
                ::core::mem::size_of_val(&(*(*lpmlcA).pamxctrl.offset(i as isize)).szShortName) as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut (*mlcW.pamxctrl.offset(i as isize)).szName as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                &raw mut (*(*lpmlcA).pamxctrl.offset(i as isize)).szName as LPSTR,
                ::core::mem::size_of_val(&(*(*lpmlcA).pamxctrl.offset(i as isize)).szName) as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
            memcpy(
                &raw mut (*(*lpmlcA).pamxctrl.offset(i as isize)).Bounds as *mut ::core::ffi::c_void,
                &raw mut (*mlcW.pamxctrl.offset(i as isize)).Bounds as *const ::core::ffi::c_void,
                ::core::mem::size_of_val(&(*mlcW.pamxctrl.offset(i as isize)).Bounds) as size_t,
            );
            memcpy(
                &raw mut (*(*lpmlcA).pamxctrl.offset(i as isize)).Metrics as *mut ::core::ffi::c_void,
                &raw mut (*mlcW.pamxctrl.offset(i as isize)).Metrics as *const ::core::ffi::c_void,
                ::core::mem::size_of_val(&(*mlcW.pamxctrl.offset(i as isize)).Metrics) as size_t,
            );
            i = i.wrapping_add(1);
        }
    }

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        mlcW.pamxctrl as PVOID,
    );

    ret as UINT
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetLineControlsW(hmix: HMIXEROBJ, lpmlcW: LPMIXERLINECONTROLSW, fdwControls: DWORD) -> UINT {
    let mut lpwm: LPWINE_MIXER = core::ptr::null_mut();
    let mut uRet: UINT = MMSYSERR_NOERROR;

    uRet = MIXER_GetDev(hmix, fdwControls, &mut lpwm);
    if uRet != MMSYSERR_NOERROR {
        return uRet;
    }

    if lpmlcW.is_null() || (*lpmlcW).cbStruct as usize != core::mem::size_of::<tagMIXERLINECONTROLSW>() {
        return MMSYSERR_INVALPARAM;
    }

    return MMDRV_Message(
        core::ptr::addr_of_mut!((*lpwm).mld),
        MXDM_GETLINECONTROLS,
        lpmlcW as DWORD_PTR,
        fdwControls as DWORD_PTR,
    );
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetLineInfoW(hmix: HMIXEROBJ, lpmliW: LPMIXERLINEW, fdwInfo: DWORD) -> UINT {
    let mut lpwm: LPWINE_MIXER = core::ptr::null_mut();
    let mut uRet: UINT = MMSYSERR_NOERROR;

    if lpmliW.is_null() || (*lpmliW).cbStruct as usize != core::mem::size_of::<MIXERLINEW>() {
        return MMSYSERR_INVALPARAM;
    }

    uRet = MIXER_GetDev(hmix, fdwInfo, &mut lpwm);
    if uRet != MMSYSERR_NOERROR {
        return uRet;
    }

    return MMDRV_Message(
        core::ptr::addr_of_mut!((*lpwm).mld),
        MXDM_GETLINEINFO,
        lpmliW as DWORD_PTR,
        fdwInfo as DWORD_PTR,
    );
}

#[no_mangle]
pub unsafe extern "system" fn mixerGetLineInfoA(hmix: HMIXEROBJ, lpmliA: LPMIXERLINEA, fdwInfo: DWORD) -> UINT {
    let mut mliW: MIXERLINEW = core::mem::zeroed();
    let mut ret: UINT;

    if lpmliA.is_null() || (*lpmliA).cbStruct as usize != core::mem::size_of::<MIXERLINEA>() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    mliW.cbStruct = core::mem::size_of::<MIXERLINEW>() as DWORD;
    match fdwInfo & MIXER_GETLINEINFOF_QUERYMASK as DWORD {
        MIXER_GETLINEINFOF_COMPONENTTYPE => {
            mliW.dwComponentType = (*lpmliA).dwComponentType;
        }
        MIXER_GETLINEINFOF_DESTINATION => {
            mliW.dwDestination = (*lpmliA).dwDestination;
        }
        MIXER_GETLINEINFOF_LINEID => {
            mliW.dwLineID = (*lpmliA).dwLineID;
        }
        MIXER_GETLINEINFOF_SOURCE => {
            mliW.dwDestination = (*lpmliA).dwDestination;
            mliW.dwSource = (*lpmliA).dwSource;
        }
        MIXER_GETLINEINFOF_TARGETTYPE => {
            mliW.Target.dwType = (*lpmliA).Target.dwType;
            mliW.Target.wMid = (*lpmliA).Target.wMid;
            mliW.Target.wPid = (*lpmliA).Target.wPid;
            mliW.Target.vDriverVersion = (*lpmliA).Target.vDriverVersion;
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                core::ptr::addr_of_mut!((*lpmliA).Target.szPname) as *mut CHAR as LPCSTR,
                -(1 as ::core::ffi::c_int),
                core::ptr::addr_of_mut!(mliW.Target.szPname) as LPWSTR,
                (core::mem::size_of::<[WCHAR; 32]>() / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
            );
        }
        _ => {
            WARN!(
                b"Unsupported fdwControls=0x%08x\n\0".as_ptr() as *const ::core::ffi::c_char,
                fdwInfo,
            );
            return MMSYSERR_INVALFLAG as UINT;
        }
    }

    ret = mixerGetLineInfoW(hmix, core::ptr::addr_of_mut!(mliW), fdwInfo) as UINT;

    if ret == MMSYSERR_NOERROR as UINT {
        (*lpmliA).dwDestination = mliW.dwDestination;
        (*lpmliA).dwSource = mliW.dwSource;
        (*lpmliA).dwLineID = mliW.dwLineID;
        (*lpmliA).fdwLine = mliW.fdwLine;
        (*lpmliA).dwUser = mliW.dwUser;
        (*lpmliA).dwComponentType = mliW.dwComponentType;
        (*lpmliA).cChannels = mliW.cChannels;
        (*lpmliA).cConnections = mliW.cConnections;
        (*lpmliA).cControls = mliW.cControls;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(mliW.szShortName) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::addr_of_mut!((*lpmliA).szShortName) as LPSTR,
            core::mem::size_of::<[CHAR; 16]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(mliW.szName) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::addr_of_mut!((*lpmliA).szName) as LPSTR,
            core::mem::size_of::<[CHAR; 64]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        (*lpmliA).Target.dwType = mliW.Target.dwType;
        (*lpmliA).Target.dwDeviceID = mliW.Target.dwDeviceID;
        (*lpmliA).Target.wMid = mliW.Target.wMid;
        (*lpmliA).Target.wPid = mliW.Target.wPid;
        (*lpmliA).Target.vDriverVersion = mliW.Target.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(mliW.Target.szPname) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::addr_of_mut!((*lpmliA).Target.szPname) as LPSTR,
            core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn mixerSetControlDetails(hmix: HMIXEROBJ, lpmcd: LPMIXERCONTROLDETAILS, fdwDetails: DWORD) -> UINT {
    let mut lpwm: LPWINE_MIXER = core::ptr::null_mut();
    let mut uRet: UINT = MMSYSERR_NOERROR;

    uRet = MIXER_GetDev(hmix, fdwDetails, &raw mut lpwm);
    if uRet != MMSYSERR_NOERROR {
        return uRet;
    }

    return MMDRV_Message(&raw mut (*lpwm).mld, MXDM_SETCONTROLDETAILS, lpmcd as DWORD_PTR, fdwDetails as DWORD_PTR);
}

#[no_mangle]
pub unsafe extern "system" fn mixerMessage(hmix: HMIXER, uMsg: UINT, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) -> DWORD {
    let wmld: LPWINE_MLD = MMDRV_Get(hmix as HANDLE, MMDRV_MIXER as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as DWORD;
    }
    return MMDRV_Message(wmld, uMsg, dwParam1, dwParam2);
}

#[no_mangle]
pub unsafe extern "system" fn auxGetNumDevs() -> UINT {
    return MMDRV_GetNum(MMDRV_AUX);
}

#[no_mangle]
pub unsafe extern "system" fn auxGetDevCapsW(uDeviceID: UINT_PTR, lpCaps: LPAUXCAPSW, uSize: UINT) -> UINT {
    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    let wmld: LPWINE_MLD = MMDRV_Get(uDeviceID as HANDLE, MMDRV_AUX as UINT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, AUXDM_GETDEVCAPS as UINT, lpCaps as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn auxGetDevCapsA(uDeviceID: UINT_PTR, lpCaps: LPAUXCAPSA, uSize: UINT) -> UINT {
    let mut acW: AUXCAPSW = core::mem::zeroed();
    let mut ret: UINT = 0;

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    ret = auxGetDevCapsW(
        uDeviceID,
        &raw mut acW,
        ::core::mem::size_of::<AUXCAPSW>() as UINT,
    ) as UINT;

    if ret == MMSYSERR_NOERROR as UINT {
        let mut acA: AUXCAPSA = core::mem::zeroed();
        acA.wMid = acW.wMid;
        acA.wPid = acW.wPid;
        acA.vDriverVersion = acW.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            &raw mut acW.szPname as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut acA.szPname as LPSTR,
            ::core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        acA.wTechnology = acW.wTechnology;
        acA.dwSupport = acW.dwSupport;
        memcpy(
            lpCaps as *mut ::core::ffi::c_void,
            &raw mut acA as *const ::core::ffi::c_void,
            min(uSize as usize, ::core::mem::size_of::<AUXCAPSA>()) as size_t,
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn auxGetVolume(uDeviceID: UINT, lpdwVolume: *mut DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(UlongToHandle!(uDeviceID), MMDRV_AUX, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, AUXDM_GETVOLUME, lpdwVolume as DWORD_PTR, 0) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn auxSetVolume(uDeviceID: UINT, dwVolume: DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(UlongToHandle!(uDeviceID), MMDRV_AUX, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, AUXDM_SETVOLUME, dwVolume as DWORD_PTR, 0) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn auxOutMessage(uDeviceID: UINT, uMessage: UINT, dw1: DWORD_PTR, dw2: DWORD_PTR) -> UINT {
    let mut wmld: LPWINE_MLD;
    if {
        wmld = MMDRV_Get(UlongToHandle!(uDeviceID), MMDRV_AUX, (TRUE) as BOOL);
        wmld.is_null()
    } {
        return MMSYSERR_INVALHANDLE;
    }

    return MMDRV_Message(wmld, uMessage, dw1, dw2);
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetNumDevs() -> UINT {
    return MMDRV_GetNum(MMDRV_MIDIOUT as UINT);
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetDevCapsW(uDeviceID: UINT_PTR, lpCaps: LPMIDIOUTCAPSW, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM;
    }

    wmld = MMDRV_Get(uDeviceID as HANDLE, MMDRV_MIDIOUT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    return MMDRV_Message(wmld, MODM_GETDEVCAPS, lpCaps as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetDevCapsA(uDeviceID: UINT_PTR, lpCaps: LPMIDIOUTCAPSA, uSize: UINT) -> UINT {
    let mut mocW: MIDIOUTCAPSW = core::mem::zeroed();
    let mut ret: UINT;
    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    ret = midiOutGetDevCapsW(uDeviceID, &mut mocW, core::mem::size_of::<MIDIOUTCAPSW>() as UINT) as UINT;
    if ret == MMSYSERR_NOERROR as UINT {
        let mut mocA: MIDIOUTCAPSA = core::mem::zeroed();
        mocA.wMid = mocW.wMid;
        mocA.wPid = mocW.wPid;
        mocA.vDriverVersion = mocW.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of!(mocW.szPname) as LPCWSTR,
            -(1 as core::ffi::c_int),
            mocA.szPname.as_mut_ptr() as LPSTR,
            core::mem::size_of_val(&mocA.szPname) as core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        mocA.wTechnology = mocW.wTechnology;
        mocA.wVoices = mocW.wVoices;
        mocA.wNotes = mocW.wNotes;
        mocA.wChannelMask = mocW.wChannelMask;
        mocA.dwSupport = mocW.dwSupport;
        memcpy(
            lpCaps as *mut core::ffi::c_void,
            &mocA as *const MIDIOUTCAPSA as *const core::ffi::c_void,
            min(uSize as usize, core::mem::size_of::<MIDIOUTCAPSA>()),
        );
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetErrorTextA(mut uError: UINT, mut lpText: LPSTR, mut uSize: UINT) -> UINT {
    let mut ret: UINT;
    if lpText.is_null() {
        ret = MMSYSERR_INVALPARAM as UINT;
    } else if uSize == 0 as UINT {
        ret = MMSYSERR_NOERROR as UINT;
    } else {
        let mut xstr: LPWSTR = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (uSize as SIZE_T) * (::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if xstr.is_null() {
            ret = MMSYSERR_NOMEM as UINT;
        } else {
            ret = midiOutGetErrorTextW(uError, xstr, uSize) as UINT;
            if ret == MMSYSERR_NOERROR as UINT {
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    xstr as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    lpText,
                    uSize as ::core::ffi::c_int,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }
            HeapFree(GetProcessHeap(), 0 as DWORD, xstr as PVOID);
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetErrorTextW(mut uError: UINT, mut lpText: LPWSTR, mut uSize: UINT) -> UINT {
    let mut ret: UINT = MMSYSERR_BADERRNUM as UINT;
    if lpText.is_null() {
        ret = MMSYSERR_INVALPARAM as UINT;
    } else if uSize == 0 as UINT {
        ret = MMSYSERR_NOERROR as UINT;
    } else if uError <= MMSYSERR_LASTERROR as UINT || (uError >= MIDIERR_BASE as UINT && uError <= MIDIERR_LASTERROR as UINT) {
        if LoadStringW(hWinMM32Instance, uError, lpText, uSize as ::core::ffi::c_int) > 0 as ::core::ffi::c_int {
            ret = MMSYSERR_NOERROR as UINT;
        }
    }
    return ret;
}
unsafe extern "C" fn MIDI_OutAlloc(
    lphMidiOut: *mut HMIDIOUT,
    lpdwCallback: *mut DWORD_PTR,
    lpdwInstance: *mut DWORD_PTR,
    lpdwFlags: LPDWORD,
    cIDs: DWORD,
    lpIDs: *mut MIDIOPENSTRMID,
) -> LPWINE_MIDI {
    let mut hMidiOut: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut lpwm: LPWINE_MIDI = core::ptr::null_mut::<WINE_MIDI>();
    let mut size: UINT = 0;
    size = (core::mem::size_of::<WINE_MIDI>() as usize).wrapping_add(
        ((if cIDs != 0 {
            cIDs.wrapping_sub(1 as DWORD)
        } else {
            0 as DWORD
        }) as usize)
            .wrapping_mul(core::mem::size_of::<MIDIOPENSTRMID>() as usize),
    ) as UINT;
    lpwm = MMDRV_Alloc(
        size,
        MMDRV_MIDIOUT as UINT,
        &raw mut hMidiOut,
        lpdwFlags as *mut DWORD,
        lpdwCallback,
        lpdwInstance,
    ) as LPWINE_MIDI;
    *lphMidiOut = hMidiOut as HMIDIOUT;
    if !lpwm.is_null() {
        (*lpwm).mod_.hMidi = hMidiOut as HMIDI;
        (*lpwm).mod_.dwCallback = *lpdwCallback;
        (*lpwm).mod_.dwInstance = *lpdwInstance;
        (*lpwm).mod_.dnDevNode = 0 as DWORD_PTR;
        (*lpwm).mod_.cIds = cIDs;
        if cIDs != 0 {
            memcpy(
                &raw mut (*lpwm).mod_.rgIds as *mut core::ffi::c_void,
                lpIDs as *const core::ffi::c_void,
                (cIDs as size_t).wrapping_mul(
                    core::mem::size_of::<MIDIOPENSTRMID>() as size_t,
                ),
            );
        }
    }
    return lpwm;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutOpen(
    lphMidiOut: LPHMIDIOUT,
    uDeviceID: UINT,
    mut dwCallback: DWORD_PTR,
    mut dwInstance: DWORD_PTR,
    mut dwFlags: DWORD,
) -> MMRESULT {
    let mut hMidiOut: HMIDIOUT = core::ptr::null_mut();
    let mut lpwm: LPWINE_MIDI = core::ptr::null_mut();
    let mut dwRet: UINT;

    if !lphMidiOut.is_null() {
        *lphMidiOut = core::ptr::null_mut();
    }

    dwRet = WINMM_CheckCallback(dwCallback, dwFlags, FALSE as BOOL) as UINT;
    if dwRet != MMSYSERR_NOERROR as UINT {
        return dwRet as MMRESULT;
    }

    lpwm = MIDI_OutAlloc(
        &raw mut hMidiOut,
        &raw mut dwCallback,
        &raw mut dwInstance,
        &raw mut dwFlags,
        0 as DWORD,
        core::ptr::null_mut(),
    );

    if lpwm.is_null() {
        return MMSYSERR_NOMEM as MMRESULT;
    }

    (*lpwm).mld.uDeviceID = uDeviceID;

    dwRet = MMDRV_Open(
        lpwm as LPWINE_MLD,
        MODM_OPEN as UINT,
        &raw mut (*lpwm).mod_ as DWORD_PTR,
        dwFlags,
    ) as UINT;

    if dwRet != MMSYSERR_NOERROR as UINT {
        MMDRV_Free(hMidiOut as HANDLE, lpwm as LPWINE_MLD);
        hMidiOut = core::ptr::null_mut();
    }

    if !lphMidiOut.is_null() {
        *lphMidiOut = hMidiOut;
    }

    return dwRet as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutClose(hMidiOut: HMIDIOUT) -> UINT {
    let mut wmld: LPWINE_MLD;
    let mut dwRet: DWORD;
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    dwRet = MMDRV_Close(wmld, MODM_CLOSE);
    MMDRV_Free(hMidiOut as HANDLE, wmld);
    dwRet as UINT
}

#[no_mangle]
pub unsafe extern "system" fn midiOutPrepareHeader(hMidiOut: HMIDIOUT, lpMidiOutHdr: *mut MIDIHDR, uSize: UINT) -> UINT {
    let wmld: LPWINE_MLD;
    if lpMidiOutHdr.is_null() || (uSize as usize) < core::mem::size_of::<MIDIHDR>() {
        return MMSYSERR_INVALPARAM;
    }
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    MMDRV_Message(wmld, MODM_PREPARE, lpMidiOutHdr as DWORD_PTR, uSize as DWORD_PTR) as UINT
}

#[no_mangle]
pub unsafe extern "system" fn midiOutUnprepareHeader(hMidiOut: HMIDIOUT, lpMidiOutHdr: *mut MIDIHDR, uSize: UINT) -> MMRESULT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    if lpMidiOutHdr.is_null() || (uSize as usize) < core::mem::size_of::<MIDIHDR>() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if ((*lpMidiOutHdr).dwFlags & (MHDR_PREPARED as DWORD)) == 0 {
        return MMSYSERR_NOERROR as MMRESULT;
    }
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    return MMDRV_Message(
        wmld,
        MODM_UNPREPARE as UINT,
        lpMidiOutHdr as DWORD_PTR,
        uSize as DWORD_PTR,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutShortMsg(hMidiOut: HMIDIOUT, dwMsg: DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    return MMDRV_Message(wmld, MODM_DATA as UINT, dwMsg as DWORD_PTR, 0 as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutLongMsg(hMidiOut: HMIDIOUT, lpMidiOutHdr: *mut MIDIHDR, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD;
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, MODM_LONGDATA, lpMidiOutHdr as DWORD_PTR, uSize as DWORD_PTR);
}

#[no_mangle]
pub unsafe extern "system" fn midiOutReset(hMidiOut: HMIDIOUT) -> UINT {
    let mut wmld: LPWINE_MLD;

    wmld = MMDRV_Get((hMidiOut).cast(), MMDRV_MIDIOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    return MMDRV_Message(wmld, MODM_RESET, 0, 0) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetVolume(hMidiOut: HMIDIOUT, lpdwVolume: *mut DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT as UINT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, MODM_GETVOLUME as UINT, lpdwVolume as DWORD_PTR, 0 as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutSetVolume(hMidiOut: HMIDIOUT, dwVolume: DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, MODM_SETVOLUME, dwVolume as DWORD_PTR, 0);
}

#[no_mangle]
pub unsafe extern "system" fn midiOutCachePatches(
    hMidiOut: HMIDIOUT,
    uBank: UINT,
    lpwPatchArray: *mut WORD,
    uFlags: UINT,
) -> UINT {
    FIXME!(b"not supported yet\n\0".as_ptr() as PCHAR);
    MMSYSERR_NOTSUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn midiOutCacheDrumPatches(
    hMidiOut: HMIDIOUT,
    uPatch: UINT,
    lpwKeyArray: *mut WORD,
    uFlags: UINT,
) -> UINT {
    FIXME!(b"not supported yet\n\0".as_ptr() as PCHAR);
    MMSYSERR_NOTSUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn midiOutGetID(hMidiOut: HMIDIOUT, lpuDeviceID: *mut UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    if lpuDeviceID.is_null() {
        return MMSYSERR_INVALPARAM;
    }
    wmld = MMDRV_Get((hMidiOut).cast(), MMDRV_MIDIOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    *lpuDeviceID = (*wmld).uDeviceID;
    return MMSYSERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn midiOutMessage(hMidiOut: HMIDIOUT, uMessage: UINT, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    TRACE!(b"(%p, %04X, %08lX, %08lX)\n\0".as_ptr() as PCHAR, hMidiOut, uMessage as ::core::ffi::c_uint, dwParam1 as ::core::ffi::c_ulong, dwParam2 as ::core::ffi::c_ulong);
    wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        if uMessage == 0x0001 as UINT {
            *(dwParam1 as LPDWORD) = 1 as DWORD;
            return 0 as UINT;
        }
        wmld = MMDRV_Get(hMidiOut as HANDLE, MMDRV_MIDIOUT as UINT, (TRUE) as BOOL);
        if !wmld.is_null() {
            return MMDRV_PhysicalFeatures(wmld, uMessage, dwParam1, dwParam2) as UINT;
        }
        return MMSYSERR_INVALHANDLE as UINT;
    }
    match uMessage {
        MODM_OPEN | MODM_CLOSE => {
            FIXME!(b"can't handle OPEN or CLOSE message!\n\0".as_ptr() as PCHAR);
            return MMSYSERR_NOTSUPPORTED as UINT;
        }
        _ => {}
    }
    return MMDRV_Message(wmld, uMessage, dwParam1, dwParam2) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInGetNumDevs() -> UINT {
    return MMDRV_GetNum(MMDRV_MIDIIN);
}

#[no_mangle]
pub unsafe extern "system" fn midiInGetDevCapsW(uDeviceID: UINT_PTR, lpCaps: LPMIDIINCAPSW, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    wmld = MMDRV_Get(uDeviceID as HANDLE, MMDRV_MIDIIN as UINT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    return MMDRV_Message(wmld, MIDM_GETDEVCAPS as UINT, lpCaps as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInGetDevCapsA(uDeviceID: UINT_PTR, lpCaps: LPMIDIINCAPSA, uSize: UINT) -> UINT {
    let mut micW: MIDIINCAPSW = core::mem::zeroed();
    let mut ret: UINT;

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    ret = midiInGetDevCapsW(uDeviceID, core::ptr::addr_of_mut!(micW), core::mem::size_of::<MIDIINCAPSW>() as UINT);

    if ret == MMSYSERR_NOERROR as UINT {
        let mut micA: MIDIINCAPSA = core::mem::zeroed();
        micA.wMid = micW.wMid;
        micA.wPid = micW.wPid;
        micA.vDriverVersion = micW.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(micW.szPname) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::addr_of_mut!(micA.szPname) as LPSTR,
            core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        micA.dwSupport = micW.dwSupport;
        memcpy(
            lpCaps as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(micA) as *const core::ffi::c_void,
            min(uSize as usize, core::mem::size_of::<MIDIINCAPSA>()) as size_t,
        );
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn midiInOpen(
    lphMidiIn: *mut HMIDIIN,
    uDeviceID: UINT,
    mut dwCallback: DWORD_PTR,
    mut dwInstance: DWORD_PTR,
    mut dwFlags: DWORD,
) -> MMRESULT {
    let mut hMidiIn: HANDLE = core::ptr::null_mut();
    let mut lpwm: LPWINE_MIDI = core::ptr::null_mut();
    let mut dwRet: DWORD;

    if !lphMidiIn.is_null() {
        *lphMidiIn = core::ptr::null_mut();
    }

    dwRet = WINMM_CheckCallback(dwCallback, dwFlags, (FALSE) as BOOL) as DWORD;
    if dwRet != MMSYSERR_NOERROR as DWORD {
        return dwRet as MMRESULT;
    }

    lpwm = MMDRV_Alloc(
        core::mem::size_of::<WINE_MIDI>() as UINT,
        MMDRV_MIDIIN as UINT,
        &raw mut hMidiIn,
        &raw mut dwFlags,
        &raw mut dwCallback,
        &raw mut dwInstance,
    ) as LPWINE_MIDI;

    if lpwm.is_null() {
        return MMSYSERR_NOMEM as MMRESULT;
    }

    (*lpwm).mod_.hMidi = hMidiIn as HMIDI;
    (*lpwm).mod_.dwCallback = dwCallback;
    (*lpwm).mod_.dwInstance = dwInstance;

    (*lpwm).mld.uDeviceID = uDeviceID;
    dwRet = MMDRV_Open(
        &raw mut (*lpwm).mld,
        MIDM_OPEN as UINT,
        &raw mut (*lpwm).mod_ as DWORD_PTR,
        dwFlags,
    );

    if dwRet != MMSYSERR_NOERROR as DWORD {
        MMDRV_Free(hMidiIn, &raw mut (*lpwm).mld);
        hMidiIn = core::ptr::null_mut();
    }

    if !lphMidiIn.is_null() {
        *lphMidiIn = hMidiIn as HMIDIIN;
    }

    return dwRet as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInClose(hMidiIn: HMIDIIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    let mut dwRet: DWORD = 0;

    wmld = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    dwRet = MMDRV_Close(wmld, MIDM_CLOSE as UINT);
    MMDRV_Free(hMidiIn as HANDLE, wmld);
    return dwRet as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInPrepareHeader(hMidiIn: HMIDIIN, lpMidiInHdr: *mut MIDIHDR, uSize: UINT) -> UINT {
    if lpMidiInHdr.is_null() || (uSize as usize) < core::mem::size_of::<MIDIHDR>() as usize {
        return MMSYSERR_INVALPARAM as UINT;
    }
    let wmld: LPWINE_MLD = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, MIDM_PREPARE as UINT, lpMidiInHdr as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInUnprepareHeader(hMidiIn: HMIDIIN, lpMidiInHdr: *mut MIDIHDR, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    if lpMidiInHdr.is_null() || (uSize as usize) < core::mem::size_of::<MIDIHDR>() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    if ((*lpMidiInHdr).dwFlags & MHDR_PREPARED as DWORD) == 0 {
        return MMSYSERR_NOERROR as UINT;
    }
    wmld = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN as UINT, FALSE as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, MIDM_UNPREPARE as UINT, lpMidiInHdr as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInAddBuffer(
    hMidiIn: HMIDIIN,
    lpMidiInHdr: *mut MIDIHDR,
    uSize: UINT,
) -> MMRESULT {
    let wmld: LPWINE_MLD = MMDRV_Get(
        hMidiIn as HANDLE,
        MMDRV_MIDIIN as UINT,
        (FALSE) as BOOL,
    );
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    return MMDRV_Message(
        wmld,
        MIDM_ADDBUFFER as UINT,
        lpMidiInHdr as DWORD_PTR,
        uSize as DWORD_PTR,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInStart(hMidiIn: HMIDIIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get((hMidiIn).cast(), MMDRV_MIDIIN, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, MIDM_START, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn midiInStop(hMidiIn: HMIDIIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    wmld = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    return MMDRV_Message(wmld, MIDM_STOP as UINT, 0 as DWORD_PTR, 0 as DWORD_PTR);
}

#[no_mangle]
pub unsafe extern "system" fn midiInReset(hMidiIn: HMIDIIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    wmld = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    return MMDRV_Message(wmld, MIDM_RESET as UINT, 0 as DWORD_PTR, 0 as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInGetID(hMidiIn: HMIDIIN, lpuDeviceID: *mut UINT) -> UINT {
    let mut wmld: LPWINE_MLD;
    if lpuDeviceID.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    wmld = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN as UINT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    *lpuDeviceID = (*wmld).uDeviceID;
    return MMSYSERR_NOERROR as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn midiInMessage(
    hMidiIn: HMIDIIN,
    uMessage: UINT,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    TRACE!(b"(%p, %04X, %08lX, %08lX)\n\0".as_ptr() as PCHAR, hMidiIn, uMessage as ::core::ffi::c_uint, dwParam1 as ::core::ffi::c_ulong, dwParam2 as ::core::ffi::c_ulong);

    wmld = MMDRV_Get(hMidiIn as HANDLE, MMDRV_MIDIIN, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    match uMessage {
        MIDM_OPEN | MIDM_CLOSE => {
            FIXME!(b"can't handle OPEN or CLOSE message!\n\0".as_ptr() as PCHAR);
            return MMSYSERR_NOTSUPPORTED;
        }
        _ => {}
    }

    MMDRV_Message(wmld, uMessage, dwParam1, dwParam2)
}

#[no_mangle]
pub unsafe extern "system" fn midiConnect(
    hMidi: HMIDI,
    hmo: HMIDIOUT,
    pReserved: LPVOID,
) -> MMRESULT {
    FIXME!(b"(%p, %p, %p): Stub\n\0".as_ptr() as PCHAR, hMidi, hmo, pReserved);
    MMSYSERR_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn midiDisconnect(
    hMidi: HMIDI,
    hmo: HMIDIOUT,
    pReserved: LPVOID,
) -> MMRESULT {
    FIXME!(b"(%p, %p, %p): Stub\n\0".as_ptr() as PCHAR, hMidi, hmo, pReserved);
    MMSYSERR_ERROR
}
unsafe extern "C" fn MMSYSTEM_GetMidiStream(hMidiStrm: HMIDISTRM, lpMidiStrm: *mut *mut WINE_MIDIStream, lplpwm: *mut *mut WINE_MIDI) -> BOOL {
    let lpwm: *mut WINE_MIDI = MMDRV_Get(hMidiStrm as HANDLE, MMDRV_MIDIOUT as UINT, (FALSE) as BOOL) as *mut WINE_MIDI;

    if !lplpwm.is_null() {
        *lplpwm = lpwm as *mut WINE_MIDI;
    }

    if lpwm.is_null() {
        return (FALSE) as BOOL;
    }

    *lpMidiStrm = (*lpwm).mod_.rgIds.dwStreamID as ULONG_PTR as *mut WINE_MIDIStream;

    (!(*lpMidiStrm).is_null()) as BOOL
}
unsafe extern "C" fn MMSYSTEM_MidiStream_Convert(lpMidiStrm: *mut WINE_MIDIStream, pulse: DWORD) -> DWORD {
    let mut ret: DWORD = 0;
    if (*lpMidiStrm).dwTimeDiv == 0 {
        FIXME!(b"Shouldn't happen. lpMidiStrm->dwTimeDiv = 0\n\0".as_ptr() as PCHAR);
    } else if (*lpMidiStrm).dwTimeDiv > 0x8000 {
        let nf: core::ffi::c_int = -(HIBYTE!((*lpMidiStrm).dwTimeDiv) as i8 as core::ffi::c_int);
        let nsf: core::ffi::c_int = LOBYTE!((*lpMidiStrm).dwTimeDiv) as core::ffi::c_int;
        ret = pulse.wrapping_mul(1000 as DWORD) / ((nf * nsf) as DWORD);
    } else {
        ret = ((pulse as f64)
            * (((*lpMidiStrm).dwTempo as f64) / (1000 as f64))
            / ((*lpMidiStrm).dwTimeDiv as f64)) as DWORD;
    }
    ret
}
unsafe extern "C" fn MMSYSTEM_MidiStream_MessageHandler(
    lpMidiStrm: *mut WINE_MIDIStream,
    lpwm: LPWINE_MIDI,
    msg: LPMSG,
) -> BOOL {
    let mut lpMidiHdr: LPMIDIHDR = ::core::ptr::null_mut();
    let mut lpmh: *mut LPMIDIHDR = ::core::ptr::null_mut();
    let mut lpData: LPBYTE = ::core::ptr::null_mut();

    match (*msg).message {
        WM_QUIT => {
            SetEvent((*lpMidiStrm).hEvent);
            return (FALSE) as BOOL;
        }
        WINE_MSM_STOP => {
            WINE_TRACE!("STOP\n");
            midiOutReset((*lpMidiStrm).hDevice);
            lpMidiHdr = (*lpMidiStrm).lpMidiHdr;
            while !lpMidiHdr.is_null() {
                (*lpMidiHdr).dwFlags |= MHDR_DONE as DWORD;
                (*lpMidiHdr).dwFlags &= !(MHDR_INQUEUE as DWORD);
                DriverCallback(
                    (*lpwm).mod_.dwCallback,
                    (*lpMidiStrm).wFlags as DWORD,
                    (*lpMidiStrm).hDevice as HDRVR,
                    MM_MOM_DONE as DWORD,
                    (*lpwm).mod_.dwInstance,
                    lpMidiHdr as DWORD_PTR,
                    0 as DWORD_PTR,
                );
                lpMidiHdr = (*lpMidiHdr).lpNext;
            }
            (*lpMidiStrm).lpMidiHdr = core::ptr::null_mut();
            SetEvent((*lpMidiStrm).hEvent);
        }
        WINE_MSM_HEADER => {
            if (*lpMidiStrm).dwStartTicks == 0 {
                (*lpMidiStrm).dwStartTicks = GetTickCount();
            }

            lpMidiHdr = (*msg).lParam as LPMIDIHDR;
            lpData = (*lpMidiHdr).lpData as LPBYTE;

            WINE_TRACE!("Adding %s lpMidiHdr=%p [lpData=0x%p dwBufferLength=%u/%u dwFlags=0x%08x size=%lu]\n", if (*lpMidiHdr).dwFlags & 8 as DWORD != 0 { b"stream\0" as *const u8 as *const ::core::ffi::c_char } else { b"regular\0" as *const u8 as *const ::core::ffi::c_char }, lpMidiHdr, lpMidiHdr, (*lpMidiHdr).dwBufferLength, (*lpMidiHdr).dwBytesRecorded, (*lpMidiHdr).dwFlags, (*msg).wParam);

            if (*(lpData as LPMIDIEVENT)).dwStreamID != 0 as DWORD
                && (*(lpData as LPMIDIEVENT)).dwStreamID != 0xFFFFFFFF as DWORD
                && (*(lpData as LPMIDIEVENT)).dwStreamID as DWORD_PTR != lpMidiStrm as DWORD_PTR
            {
                WINE_FIXME!("Dropping bad %s lpMidiHdr (streamID=%08x)\n", if (*lpMidiHdr).dwFlags & 8 as DWORD != 0 { b"stream\0" as *const u8 as *const ::core::ffi::c_char } else { b"regular\0" as *const u8 as *const ::core::ffi::c_char }, (*(lpData as LPMIDIEVENT)).dwStreamID);

                (*lpMidiHdr).dwFlags |= MHDR_DONE as DWORD;
                (*lpMidiHdr).dwFlags &= !(MHDR_INQUEUE as DWORD);

                DriverCallback(
                    (*lpwm).mod_.dwCallback,
                    (*lpMidiStrm).wFlags as DWORD,
                    (*lpMidiStrm).hDevice as HDRVR,
                    MM_MOM_DONE as DWORD,
                    (*lpwm).mod_.dwInstance,
                    lpMidiHdr as DWORD_PTR,
                    0 as DWORD_PTR,
                );
            } else {
                lpmh = &raw mut (*lpMidiStrm).lpMidiHdr;
                while !(*lpmh).is_null() {
                    lpmh = &raw mut (**lpmh).lpNext;
                }
                *lpmh = lpMidiHdr;

                lpMidiHdr = (*msg).lParam as LPMIDIHDR;
                (*lpMidiHdr).lpNext = core::ptr::null_mut();
                (*lpMidiHdr).dwFlags |= MHDR_INQUEUE as DWORD;
                (*lpMidiHdr).dwFlags &= !(MHDR_DONE as DWORD);
                (*lpMidiHdr).dwOffset = 0 as DWORD;
            }
        }
        _ => {
            WINE_FIXME!("Unknown message %d\n", (*msg).message);
        }
    }
    return (TRUE) as BOOL;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn MMSYSTEM_MidiStream_Player(pmt: LPVOID) -> DWORD {
    let lpMidiStrm: *mut WINE_MIDIStream = pmt as *mut WINE_MIDIStream;
    let mut lpwm: *mut WINE_MIDI = core::ptr::null_mut();
    let mut msg: MSG = core::mem::zeroed();
    let mut dwToGo: DWORD = 0;
    let mut dwCurrTC: DWORD = 0;
    let mut lpMidiHdr: LPMIDIHDR = core::ptr::null_mut();
    let mut me: LPMIDIEVENT = core::ptr::null_mut();
    let mut lpData: LPBYTE = core::ptr::null_mut();

    'the_end: {
        if lpMidiStrm.is_null() {
            break 'the_end;
        }
        lpwm = MMDRV_Get(
            (*lpMidiStrm).hDevice as HANDLE,
            MMDRV_MIDIOUT,
            (FALSE) as BOOL,
        ) as *mut WINE_MIDI;
        if lpwm.is_null() {
            break 'the_end;
        }

        PeekMessageA(
            &raw mut msg,
            core::ptr::null_mut(),
            0,
            0,
            0,
        );

        SetEvent((*lpMidiStrm).hEvent);

        SuspendThread((*lpMidiStrm).hThread);

        (*lpMidiStrm).dwStartTicks = 0;
        (*lpMidiStrm).dwPulses = 0;

        (*lpMidiStrm).lpMidiHdr = core::ptr::null_mut();

        loop {
            lpMidiHdr = (*lpMidiStrm).lpMidiHdr;
            if lpMidiHdr.is_null() {
                GetMessageA(
                    &raw mut msg,
                    core::ptr::null_mut(),
                    0,
                    0,
                );
                loop {
                    if MMSYSTEM_MidiStream_MessageHandler(lpMidiStrm, lpwm as LPWINE_MIDI, &raw mut msg) == 0 {
                        break 'the_end;
                    }
                    if !(PeekMessageA(
                        &raw mut msg,
                        core::ptr::null_mut(),
                        0,
                        0,
                        PM_REMOVE,
                    ) != 0)
                    {
                        break;
                    }
                }
                lpData = core::ptr::null_mut();
                continue;
            }

            if lpData.is_null() {
                lpData = (*lpMidiHdr).lpData as LPBYTE;
            }

            me = lpData.add((*lpMidiHdr).dwOffset as usize) as LPMIDIEVENT;

            if (*me).dwDeltaTime != 0 {
                (*lpMidiStrm).dwPositionMS = (*lpMidiStrm)
                    .dwPositionMS
                    .wrapping_add(MMSYSTEM_MidiStream_Convert(lpMidiStrm, (*me).dwDeltaTime));
                (*lpMidiStrm).dwPulses = (*lpMidiStrm).dwPulses.wrapping_add((*me).dwDeltaTime);

                dwToGo = (*lpMidiStrm)
                    .dwStartTicks
                    .wrapping_add((*lpMidiStrm).dwPositionMS);

                loop {
                    dwCurrTC = GetTickCount();
                    if !(dwCurrTC < dwToGo) {
                        break;
                    }
                    if MsgWaitForMultipleObjects(
                        0,
                        core::ptr::null(),
                        (FALSE) as BOOL,
                        dwToGo.wrapping_sub(dwCurrTC),
                        QS_ALLINPUT,
                    ) == WAIT_OBJECT_0
                    {
                        while PeekMessageA(
                            &raw mut msg,
                            core::ptr::null_mut(),
                            0,
                            0,
                            PM_REMOVE,
                        ) != 0
                        {
                            if MMSYSTEM_MidiStream_MessageHandler(lpMidiStrm, lpwm as LPWINE_MIDI, &raw mut msg) == 0 {
                                break 'the_end;
                            }
                        }
                        lpData = core::ptr::null_mut();
                    } else {
                        break;
                    }
                }
            }

            match MEVT_EVENTTYPE((*me).dwEvent & !MEVT_F_CALLBACK) {
                MEVT_COMMENT => {
                    FIXME!(b"NIY: MEVT_COMMENT\n\0".as_ptr() as PCHAR);
                }
                MEVT_LONGMSG => {
                    FIXME!(b"NIY: MEVT_LONGMSG, aka sending Sysex event\n\0".as_ptr() as PCHAR);
                }
                MEVT_NOP => {}
                MEVT_SHORTMSG => {
                    midiOutShortMsg(
                        (*lpMidiStrm).hDevice,
                        MEVT_EVENTPARM((*me).dwEvent),
                    );
                }
                MEVT_TEMPO => {
                    (*lpMidiStrm).dwTempo = MEVT_EVENTPARM((*me).dwEvent);
                }
                MEVT_VERSION => {}
                _ => {
                    FIXME!(
                        b"Unknown MEVT (0x%02x)\n\0".as_ptr() as PCHAR,
                        MEVT_EVENTTYPE((*me).dwEvent & !MEVT_F_CALLBACK) as ::core::ffi::c_int,
                    );
                }
            }

            if (*me).dwEvent & MEVT_F_CALLBACK != 0 {
                DriverCallback(
                    (*lpwm).mod_.dwCallback,
                    (*lpMidiStrm).wFlags as DWORD,
                    (*lpMidiStrm).hDevice as HDRVR,
                    MM_MOM_POSITIONCB,
                    (*lpwm).mod_.dwInstance,
                    (lpMidiHdr as LPARAM) as DWORD_PTR,
                    0,
                );
            }

            (*lpMidiHdr).dwOffset = (*lpMidiHdr).dwOffset.wrapping_add(
                (::core::mem::size_of::<MIDIEVENT>() - ::core::mem::size_of::<[DWORD; 1]>()) as DWORD,
            );

            if (*me).dwEvent & MEVT_F_LONG != 0 {
                (*lpMidiHdr).dwOffset = (*lpMidiHdr).dwOffset.wrapping_add(
                    (MEVT_EVENTPARM((*me).dwEvent).wrapping_add(3))
                        & !3,
                );
            }

            if (*lpMidiHdr).dwOffset >= (*lpMidiHdr).dwBufferLength {
                (*lpMidiHdr).dwFlags |= MHDR_DONE;
                (*lpMidiHdr).dwFlags &= !MHDR_INQUEUE;

                (*lpMidiStrm).lpMidiHdr = (*lpMidiHdr).lpNext as LPMIDIHDR;
                DriverCallback(
                    (*lpwm).mod_.dwCallback,
                    (*lpMidiStrm).wFlags as DWORD,
                    (*lpMidiStrm).hDevice as HDRVR,
                    MM_MOM_DONE,
                    (*lpwm).mod_.dwInstance,
                    lpMidiHdr as DWORD_PTR,
                    0,
                );
                lpData = core::ptr::null_mut();
            }
        }
    }

    TRACE!(b"End of thread\n\0".as_ptr() as PCHAR);
    ExitThread(0);
    return 0;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn MMSYSTEM_MidiStream_Player(pmt: LPVOID) -> DWORD {
    let lpMidiStrm: *mut WINE_MIDIStream = pmt as *mut WINE_MIDIStream;
    let mut lpwm: *mut WINE_MIDI = core::ptr::null_mut();
    let mut msg: MSG = core::mem::zeroed();
    let mut dwToGo: DWORD = 0;
    let mut dwCurrTC: DWORD = 0;
    let mut lpMidiHdr: LPMIDIHDR = core::ptr::null_mut();
    let mut me: LPMIDIEVENT = core::ptr::null_mut();
    let mut lpData: LPBYTE = core::ptr::null_mut();

    'the_end: {
        if lpMidiStrm.is_null() {
            break 'the_end;
        }
        lpwm = MMDRV_Get(
            (*lpMidiStrm).hDevice as HANDLE,
            MMDRV_MIDIOUT,
            (FALSE) as BOOL,
        ) as *mut WINE_MIDI;
        if lpwm.is_null() {
            break 'the_end;
        }

        PeekMessageA(
            &raw mut msg,
            core::ptr::null_mut(),
            0,
            0,
            0,
        );

        SetEvent((*lpMidiStrm).hEvent);

        SuspendThread((*lpMidiStrm).hThread);

        (*lpMidiStrm).dwStartTicks = 0;
        (*lpMidiStrm).dwPulses = 0;

        (*lpMidiStrm).lpMidiHdr = core::ptr::null_mut();

        loop {
            lpMidiHdr = (*lpMidiStrm).lpMidiHdr;
            if lpMidiHdr.is_null() {
                GetMessageA(
                    &raw mut msg,
                    core::ptr::null_mut(),
                    0,
                    0,
                );
                loop {
                    if MMSYSTEM_MidiStream_MessageHandler(lpMidiStrm, lpwm as LPWINE_MIDI, &raw mut msg) == 0 {
                        break 'the_end;
                    }
                    if !(PeekMessageA(
                        &raw mut msg,
                        core::ptr::null_mut(),
                        0,
                        0,
                        PM_REMOVE,
                    ) != 0)
                    {
                        break;
                    }
                }
                lpData = core::ptr::null_mut();
                continue;
            }

            if lpData.is_null() {
                lpData = (*lpMidiHdr).lpData as LPBYTE;
            }

            me = lpData.add((*lpMidiHdr).dwOffset as usize) as LPMIDIEVENT;

            if (*me).dwDeltaTime != 0 {
                (*lpMidiStrm).dwPositionMS = (*lpMidiStrm)
                    .dwPositionMS
                    .wrapping_add(MMSYSTEM_MidiStream_Convert(lpMidiStrm, (*me).dwDeltaTime));
                (*lpMidiStrm).dwPulses = (*lpMidiStrm).dwPulses.wrapping_add((*me).dwDeltaTime);

                dwToGo = (*lpMidiStrm)
                    .dwStartTicks
                    .wrapping_add((*lpMidiStrm).dwPositionMS);

                loop {
                    dwCurrTC = GetTickCount();
                    if !(dwCurrTC < dwToGo) {
                        break;
                    }
                    if MsgWaitForMultipleObjects(
                        0,
                        core::ptr::null(),
                        (FALSE) as BOOL,
                        dwToGo.wrapping_sub(dwCurrTC),
                        QS_ALLINPUT,
                    ) == WAIT_OBJECT_0
                    {
                        while PeekMessageA(
                            &raw mut msg,
                            core::ptr::null_mut(),
                            0,
                            0,
                            PM_REMOVE,
                        ) != 0
                        {
                            if MMSYSTEM_MidiStream_MessageHandler(lpMidiStrm, lpwm as LPWINE_MIDI, &raw mut msg) == 0 {
                                break 'the_end;
                            }
                        }
                        lpData = core::ptr::null_mut();
                    } else {
                        break;
                    }
                }
            }

            match MEVT_EVENTTYPE((*me).dwEvent & !MEVT_F_CALLBACK) {
                MEVT_COMMENT => {
                    FIXME!(b"NIY: MEVT_COMMENT\n\0".as_ptr() as PCHAR);
                }
                MEVT_LONGMSG => {
                    FIXME!(b"NIY: MEVT_LONGMSG, aka sending Sysex event\n\0".as_ptr() as PCHAR);
                }
                MEVT_NOP => {}
                MEVT_SHORTMSG => {
                    midiOutShortMsg(
                        (*lpMidiStrm).hDevice,
                        MEVT_EVENTPARM((*me).dwEvent),
                    );
                }
                MEVT_TEMPO => {
                    (*lpMidiStrm).dwTempo = MEVT_EVENTPARM((*me).dwEvent);
                }
                MEVT_VERSION => {}
                _ => {
                    FIXME!(
                        b"Unknown MEVT (0x%02x)\n\0".as_ptr() as PCHAR,
                        MEVT_EVENTTYPE((*me).dwEvent & !MEVT_F_CALLBACK) as ::core::ffi::c_int,
                    );
                }
            }

            if (*me).dwEvent & MEVT_F_CALLBACK != 0 {
                DriverCallback(
                    (*lpwm).mod_.dwCallback,
                    (*lpMidiStrm).wFlags as DWORD,
                    (*lpMidiStrm).hDevice as HDRVR,
                    MM_MOM_POSITIONCB,
                    (*lpwm).mod_.dwInstance,
                    (lpMidiHdr as LPARAM) as DWORD_PTR,
                    0,
                );
            }

            (*lpMidiHdr).dwOffset = (*lpMidiHdr).dwOffset.wrapping_add(
                (::core::mem::size_of::<MIDIEVENT>() - ::core::mem::size_of::<[DWORD; 1]>()) as DWORD,
            );

            if (*me).dwEvent & MEVT_F_LONG != 0 {
                (*lpMidiHdr).dwOffset = (*lpMidiHdr).dwOffset.wrapping_add(
                    (MEVT_EVENTPARM((*me).dwEvent).wrapping_add(3))
                        & !3,
                );
            }

            if (*lpMidiHdr).dwOffset >= (*lpMidiHdr).dwBufferLength {
                (*lpMidiHdr).dwFlags |= MHDR_DONE;
                (*lpMidiHdr).dwFlags &= !MHDR_INQUEUE;

                (*lpMidiStrm).lpMidiHdr = (*lpMidiHdr).lpNext as LPMIDIHDR;
                DriverCallback(
                    (*lpwm).mod_.dwCallback,
                    (*lpMidiStrm).wFlags as DWORD,
                    (*lpMidiStrm).hDevice as HDRVR,
                    MM_MOM_DONE,
                    (*lpwm).mod_.dwInstance,
                    lpMidiHdr as DWORD_PTR,
                    0,
                );
                lpData = core::ptr::null_mut();
            }
        }
    }

    TRACE!(b"End of thread\n\0".as_ptr() as PCHAR);
    ExitThread(0);
    return 0;
}
unsafe extern "C" fn MMSYSTEM_MidiStream_PostMessage(lpMidiStrm: *mut WINE_MIDIStream, msg: WORD, pmt1: DWORD, pmt2: DWORD) -> BOOL {
    if PostThreadMessageA((*lpMidiStrm).dwThreadID, msg as UINT, pmt1 as WPARAM, pmt2 as LPARAM) != 0 {
        WaitForSingleObject((*lpMidiStrm).hEvent, INFINITE);
    } else {
        WARN!(b"bad PostThreadMessageA\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn midiStreamClose(hMidiStrm: HMIDISTRM) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    if MMSYSTEM_GetMidiStream(hMidiStrm, &mut lpMidiStrm, core::ptr::null_mut()) == 0 {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    midiStreamStop(hMidiStrm);
    MMSYSTEM_MidiStream_PostMessage(lpMidiStrm, WM_QUIT as WORD, 0 as DWORD, 0 as DWORD);
    HeapFree(GetProcessHeap(), 0 as DWORD, lpMidiStrm as PVOID);
    CloseHandle((*lpMidiStrm).hEvent);
    return midiOutClose(hMidiStrm as HMIDIOUT);
}

#[no_mangle]
pub unsafe extern "system" fn midiStreamOpen(mut lphMidiStrm: *mut HMIDISTRM, mut lpuDeviceID: LPUINT, mut cMidi: DWORD, mut dwCallback: DWORD_PTR, mut dwInstance: DWORD_PTR, mut fdwOpen: DWORD) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: MMRESULT;
    let mut mosm: MIDIOPENSTRMID = core::mem::zeroed();
    let mut lpwm: LPWINE_MIDI;
    let mut hMidiOut: HMIDIOUT = core::ptr::null_mut();

    if cMidi != 1 || lphMidiStrm.is_null() || lpuDeviceID.is_null() {
        return MMSYSERR_INVALPARAM;
    }

    ret = WINMM_CheckCallback(dwCallback, fdwOpen, (FALSE) as BOOL);
    if ret != MMSYSERR_NOERROR {
        return ret;
    }

    lpMidiStrm = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<WINE_MIDIStream>() as SIZE_T) as *mut WINE_MIDIStream;
    if lpMidiStrm.is_null() {
        return MMSYSERR_NOMEM;
    }

    (*lpMidiStrm).dwTempo = 500000;
    (*lpMidiStrm).dwTimeDiv = 480;
    (*lpMidiStrm).dwPositionMS = 0;

    mosm.dwStreamID = lpMidiStrm as DWORD;
    mosm.wDeviceID = *lpuDeviceID as WORD;
    lpwm = MIDI_OutAlloc(
        core::ptr::addr_of_mut!(hMidiOut),
        core::ptr::addr_of_mut!(dwCallback),
        core::ptr::addr_of_mut!(dwInstance),
        core::ptr::addr_of_mut!(fdwOpen),
        1,
        core::ptr::addr_of_mut!(mosm),
    );
    (*lpMidiStrm).hDevice = hMidiOut;
    *lphMidiStrm = hMidiOut as HMIDISTRM;

    (*lpwm).mld.uDeviceID = *lpuDeviceID as UINT;

    ret = MMDRV_Open(
        core::ptr::addr_of_mut!((*lpwm).mld),
        MODM_OPEN as UINT,
        core::ptr::addr_of_mut!((*lpwm).mod_) as DWORD_PTR,
        fdwOpen,
    ) as MMRESULT;
    (*lpMidiStrm).hEvent = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );
    (*lpMidiStrm).wFlags = HIWORD!(fdwOpen);

    (*lpMidiStrm).hThread = CreateThread(
        core::ptr::null_mut(),
        0,
        Some(MMSYSTEM_MidiStream_Player),
        lpMidiStrm as PVOID,
        0,
        core::ptr::addr_of_mut!((*lpMidiStrm).dwThreadID),
    );

    if (*lpMidiStrm).hThread.is_null() {
        midiStreamClose(hMidiOut as HMIDISTRM);
        return MMSYSERR_NOMEM;
    }
    SetThreadPriority((*lpMidiStrm).hThread, (THREAD_PRIORITY_TIME_CRITICAL as i32));

    WaitForSingleObject((*lpMidiStrm).hEvent, INFINITE);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn midiStreamOut(hMidiStrm: HMIDISTRM, lpMidiHdr: LPMIDIHDR, cbMidiHdr: UINT) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: DWORD = MMSYSERR_NOERROR as DWORD;

    if (cbMidiHdr as usize) < core::mem::offset_of!(MIDIHDR, dwOffset)
        || lpMidiHdr.is_null()
        || (*lpMidiHdr).lpData.is_null()
        || (*lpMidiHdr).dwBufferLength < (*lpMidiHdr).dwBytesRecorded
        || (*lpMidiHdr).dwBytesRecorded % (4 as DWORD) != 0
    {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if ((*lpMidiHdr).dwFlags & (MHDR_PREPARED as DWORD)) == 0 {
        return MIDIERR_UNPREPARED as MMRESULT;
    }

    if ((*lpMidiHdr).dwFlags & (MHDR_INQUEUE as DWORD)) != 0 {
        return MIDIERR_STILLPLAYING as MMRESULT;
    }

    if MMSYSTEM_GetMidiStream(
        hMidiStrm,
        core::ptr::addr_of_mut!(lpMidiStrm),
        core::ptr::null_mut(),
    ) == 0
    {
        ret = MMSYSERR_INVALHANDLE as DWORD;
    } else {
        (*lpMidiHdr).dwFlags |= MHDR_ISSTRM as DWORD;
        if PostThreadMessageA(
            (*lpMidiStrm).dwThreadID,
            WINE_MSM_HEADER as UINT,
            cbMidiHdr as WPARAM,
            lpMidiHdr as LPARAM,
        ) == 0
        {
            WARN!(b"bad PostThreadMessageA\n\0".as_ptr() as PCHAR);
            ret = MMSYSERR_ERROR as DWORD;
        }
    }
    ret as MMRESULT
}
#[no_mangle]
pub unsafe extern "system" fn midiStreamPause(hMidiStrm: HMIDISTRM) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: DWORD = MMSYSERR_NOERROR;

    if MMSYSTEM_GetMidiStream(hMidiStrm, core::ptr::addr_of_mut!(lpMidiStrm), core::ptr::null_mut()) == 0 {
        ret = MMSYSERR_INVALHANDLE;
    } else {
        if SuspendThread((*lpMidiStrm).hThread) == 0xFFFFFFFF {
            WARN!("bad Suspend (%d)\n", GetLastError());
            ret = MMSYSERR_ERROR;
        }
    }
    ret as MMRESULT
}
#[no_mangle]
pub unsafe extern "system" fn midiStreamPosition(hMidiStrm: HMIDISTRM, lpMMT: LPMMTIME, cbmmt: UINT) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: DWORD = MMSYSERR_NOERROR as DWORD;
    if MMSYSTEM_GetMidiStream(hMidiStrm, core::ptr::addr_of_mut!(lpMidiStrm), core::ptr::null_mut()) == 0 {
        ret = MMSYSERR_INVALHANDLE as DWORD;
    } else if lpMMT.is_null() || cbmmt as usize != core::mem::size_of::<MMTIME>() {
        ret = MMSYSERR_INVALPARAM as DWORD;
    } else if (*lpMMT).wType as UINT == TIME_MS as UINT {
        (*lpMMT).u.ms = (*lpMidiStrm).dwPositionMS;
    } else if (*lpMMT).wType as UINT == TIME_TICKS as UINT {
        (*lpMMT).u.ticks = (*lpMidiStrm).dwPulses;
    } else {
        WARN!(
            b"Unsupported time type %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*lpMMT).wType,
        );
        (*lpMMT).wType = TIME_MS as _;
        ret = MMSYSERR_INVALPARAM as DWORD;
    }
    return ret as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn midiStreamProperty(hMidiStrm: HMIDISTRM, lpPropData: LPBYTE, dwProperty: DWORD) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR;

    if MMSYSTEM_GetMidiStream(hMidiStrm, &raw mut lpMidiStrm, core::ptr::null_mut()) == 0 {
        ret = MMSYSERR_INVALHANDLE;
    } else if (dwProperty & (MIDIPROP_GET | MIDIPROP_SET)) == 0 {
        ret = MMSYSERR_INVALPARAM;
    } else if dwProperty & MIDIPROP_TEMPO != 0 {
        let mpt: *mut MIDIPROPTEMPO = lpPropData as *mut MIDIPROPTEMPO;

        if core::mem::size_of::<MIDIPROPTEMPO>() as usize != (*mpt).cbStruct as usize {
            ret = MMSYSERR_INVALPARAM;
        } else if dwProperty & MIDIPROP_SET != 0 {
            (*lpMidiStrm).dwTempo = (*mpt).dwTempo;
        } else if dwProperty & MIDIPROP_GET != 0 {
            (*mpt).dwTempo = (*lpMidiStrm).dwTempo;
        }
    } else if dwProperty & MIDIPROP_TIMEDIV != 0 {
        let mptd: *mut MIDIPROPTIMEDIV = lpPropData as *mut MIDIPROPTIMEDIV;

        if core::mem::size_of::<MIDIPROPTIMEDIV>() as usize != (*mptd).cbStruct as usize {
            ret = MMSYSERR_INVALPARAM;
        } else if dwProperty & MIDIPROP_SET != 0 {
            (*lpMidiStrm).dwTimeDiv = (*mptd).dwTimeDiv;
        } else if dwProperty & MIDIPROP_GET != 0 {
            (*mptd).dwTimeDiv = (*lpMidiStrm).dwTimeDiv;
        }
    } else {
        ret = MMSYSERR_INVALPARAM;
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn midiStreamRestart(hMidiStrm: HMIDISTRM) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR;
    if MMSYSTEM_GetMidiStream(hMidiStrm, &raw mut lpMidiStrm, core::ptr::null_mut()) == 0 {
        ret = MMSYSERR_INVALHANDLE;
    } else {
        let mut ret_0: DWORD = 0;
        loop {
            ret_0 = ResumeThread((*lpMidiStrm).hThread);
            if !(ret_0 != 0xFFFFFFFF && ret_0 != 0) {
                break;
            }
        }
        if ret_0 == 0xFFFFFFFF {
            WARN!(b"bad Resume (%d)\n\0".as_ptr() as PCHAR, GetLastError());
            ret_0 = MMSYSERR_ERROR as DWORD;
        } else {
            (*lpMidiStrm).dwStartTicks =
                GetTickCount().wrapping_sub((*lpMidiStrm).dwPositionMS);
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn midiStreamStop(hMidiStrm: HMIDISTRM) -> MMRESULT {
    let mut lpMidiStrm: *mut WINE_MIDIStream = core::ptr::null_mut();
    let mut ret: MMRESULT = MMSYSERR_NOERROR;
    if MMSYSTEM_GetMidiStream(hMidiStrm, core::ptr::addr_of_mut!(lpMidiStrm), core::ptr::null_mut()) == 0 {
        ret = MMSYSERR_INVALHANDLE;
    } else {
        midiStreamRestart(hMidiStrm);
        MMSYSTEM_MidiStream_PostMessage(lpMidiStrm, WINE_MSM_STOP as WORD, 0, 0);
    }
    return ret;
}
unsafe extern "C" fn WAVE_Open(mut lphndl: *mut HANDLE, mut uDeviceID: UINT, mut uType: UINT, mut lpFormat: LPCWAVEFORMATEX, mut dwCallback: DWORD_PTR, mut dwInstance: DWORD_PTR, mut dwFlags: DWORD) -> UINT {
    let mut handle: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut wmld: LPWINE_MLD = ::core::ptr::null_mut::<tagWINE_MLD>();
    let mut dwRet: DWORD = 0;
    let mut wod: WAVEOPENDESC = WAVEOPENDESC {
        hWave: ::core::ptr::null_mut::<HWAVE__>(),
        lpFormat: ::core::ptr::null_mut::<tWAVEFORMATEX>(),
        dwCallback: 0,
        dwInstance: 0,
        uMappedDeviceID: 0,
        dnDevNode: 0,
    };
    WINE_TRACE!("(%p, %d, %s, %p, %08lX, %08lX, %08X);\n", lphndl, uDeviceID as ::core::ffi::c_int, if uType == 5 as UINT { b"Out\0" as *const u8 as *const ::core::ffi::c_char } else { b"In\0" as *const u8 as *const ::core::ffi::c_char }, lpFormat, dwCallback, dwInstance, dwFlags);
    if dwFlags & WAVE_FORMAT_QUERY as DWORD != 0 {
        WINE_TRACE!("WAVE_FORMAT_QUERY requested !\n");
    }
    dwRet = WINMM_CheckCallback(dwCallback, dwFlags, (FALSE) as BOOL) as DWORD;
    if dwRet != MMSYSERR_NOERROR as DWORD {
        return dwRet as UINT;
    }
    if lpFormat.is_null() {
        WINE_WARN!("bad format\n");
        return WAVERR_BADFORMAT as UINT;
    }
    if dwFlags & WAVE_MAPPED as DWORD != 0
        && uDeviceID == -(1 as ::core::ffi::c_int) as UINT
    {
        WINE_WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as UINT;
    }
    WINE_TRACE!("wFormatTag=%u, nChannels=%u, nSamplesPerSec=%u, nAvgBytesPerSec=%u, nBlockAlign=%u, wBitsPerSample=%u\n", (*lpFormat).wFormatTag as ::core::ffi::c_int, (*lpFormat).nChannels as ::core::ffi::c_int, (*lpFormat).nSamplesPerSec, (*lpFormat).nAvgBytesPerSec, (*lpFormat).nBlockAlign as ::core::ffi::c_int, (*lpFormat).wBitsPerSample as ::core::ffi::c_int);
    wmld = MMDRV_Alloc(
        ::core::mem::size_of::<WINE_WAVE>() as UINT,
        uType,
        &raw mut handle,
        &raw mut dwFlags,
        &raw mut dwCallback,
        &raw mut dwInstance,
    );
    if wmld.is_null() {
        return MMSYSERR_NOMEM as UINT;
    }
    wod.hWave = handle as HWAVE;
    wod.lpFormat = lpFormat as LPWAVEFORMATEX;
    wod.dwCallback = dwCallback;
    wod.dwInstance = dwInstance;
    wod.dnDevNode = 0 as DWORD_PTR;
    WINE_TRACE!("cb=%08lx\n", wod.dwCallback);
    loop {
        if dwFlags & WAVE_MAPPED as DWORD != 0 {
            wod.uMappedDeviceID = uDeviceID;
            uDeviceID = WAVE_MAPPER as UINT;
        } else {
            wod.uMappedDeviceID = -(1 as ::core::ffi::c_int) as UINT;
        }
        (*wmld).uDeviceID = uDeviceID;
        dwRet = MMDRV_Open(
            wmld,
            (if uType == MMDRV_WAVEOUT as UINT {
                WODM_OPEN
            } else {
                WIDM_OPEN
            }) as UINT,
            &raw mut wod as DWORD_PTR,
            dwFlags,
        );
        WINE_TRACE!("dwRet = %s\n", WINMM_ErrorToString(dwRet as MMRESULT));
        if dwRet != WAVERR_BADFORMAT as DWORD
            || dwFlags & (WAVE_MAPPED | WAVE_FORMAT_DIRECT) as DWORD
                != 0 as DWORD
            || uDeviceID == WAVE_MAPPER as UINT
        {
            break;
        }
        dwFlags |= WAVE_MAPPED as DWORD;
    }
    if dwFlags & WAVE_FORMAT_QUERY as DWORD != 0 || dwRet != MMSYSERR_NOERROR as DWORD {
        MMDRV_Free(handle, wmld);
        handle = 0 as HANDLE;
    }
    if !lphndl.is_null() {
        *lphndl = handle;
    }
    WINE_TRACE!("=> %s hWave=%p\n", WINMM_ErrorToString(dwRet as MMRESULT), handle);
    return dwRet as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetNumDevs() -> UINT {
    return MMDRV_GetNum(MMDRV_WAVEOUT);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetDevCapsA(
    uDeviceID: UINT_PTR,
    lpCaps: LPWAVEOUTCAPSA,
    uSize: UINT,
) -> UINT {
    let mut wocW: WAVEOUTCAPSW = core::mem::zeroed();
    let mut ret: UINT;

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    ret = waveOutGetDevCapsW(uDeviceID, core::ptr::addr_of_mut!(wocW), core::mem::size_of::<WAVEOUTCAPSW>() as UINT);

    if ret == MMSYSERR_NOERROR as UINT {
        let mut wocA: WAVEOUTCAPSA = core::mem::zeroed();
        wocA.wMid = wocW.wMid;
        wocA.wPid = wocW.wPid;
        wocA.vDriverVersion = wocW.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(wocW.szPname) as *mut WCHAR as LPCWSTR,
            (-(1)) as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(wocA.szPname) as LPSTR,
            core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        wocA.dwFormats = wocW.dwFormats;
        wocA.wChannels = wocW.wChannels;
        wocA.dwSupport = wocW.dwSupport;
        memcpy(
            lpCaps as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(wocA) as *const core::ffi::c_void,
            min(uSize as usize, core::mem::size_of::<WAVEOUTCAPSA>()) as size_t,
        );
    }
    ret
}
#[no_mangle]
pub unsafe extern "system" fn waveOutGetDevCapsW(uDeviceID: UINT_PTR, lpCaps: LPWAVEOUTCAPSW, uSize: UINT) -> UINT {
    let mut uDeviceID = uDeviceID;
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    TRACE!(b"(%lu %p %u)!\n\0".as_ptr() as PCHAR, uDeviceID as ::core::ffi::c_ulong, lpCaps, uSize as ::core::ffi::c_uint);

    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    if uDeviceID == WAVE_MAPPER as UINT_PTR {
        FIXME!(b"Support WAVE_MAPPER\n\0".as_ptr() as PCHAR);
        uDeviceID = 0 as UINT_PTR;
    }

    wmld = MMDRV_Get(uDeviceID as HANDLE, MMDRV_WAVEOUT as UINT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_BADDEVICEID as UINT;
    }

    return MMDRV_Message(wmld, WODM_GETDEVCAPS as UINT, lpCaps as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetErrorTextA(uError: UINT, lpText: LPSTR, uSize: UINT) -> UINT {
    let mut ret: UINT;
    if lpText.is_null() {
        ret = MMSYSERR_INVALPARAM as UINT;
    } else if uSize == 0 as UINT {
        ret = MMSYSERR_NOERROR as UINT;
    } else {
        let xstr: LPWSTR = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (uSize as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if xstr.is_null() {
            ret = MMSYSERR_NOMEM as UINT;
        } else {
            ret = waveOutGetErrorTextW(uError, xstr, uSize) as UINT;
            if ret == MMSYSERR_NOERROR as UINT {
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    xstr as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    lpText,
                    uSize as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
            }
            HeapFree(GetProcessHeap(), 0 as DWORD, xstr as PVOID);
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetErrorTextW(uError: UINT, lpText: LPWSTR, uSize: UINT) -> UINT {
    let mut ret: UINT = MMSYSERR_BADERRNUM as UINT;

    if lpText.is_null() {
        ret = MMSYSERR_INVALPARAM as UINT;
    } else if uSize == 0 as UINT {
        ret = MMSYSERR_NOERROR as UINT;
    } else if (uError <= MMSYSERR_LASTERROR as UINT)
        || (uError >= WAVERR_BASE as UINT && uError <= WAVERR_LASTERROR as UINT)
    {
        if LoadStringW(
            hWinMM32Instance,
            uError,
            lpText,
            uSize as ::core::ffi::c_int,
        ) > 0 as ::core::ffi::c_int
        {
            ret = MMSYSERR_NOERROR as UINT;
        }
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn waveOutOpen(
    lphWaveOut: LPHWAVEOUT,
    uDeviceID: UINT,
    lpFormat: LPCWAVEFORMATEX,
    dwCallback: DWORD_PTR,
    dwInstance: DWORD_PTR,
    dwFlags: DWORD,
) -> MMRESULT {
    return WAVE_Open(
        lphWaveOut as *mut HANDLE,
        uDeviceID,
        MMDRV_WAVEOUT as UINT,
        lpFormat,
        dwCallback,
        dwInstance,
        dwFlags,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutClose(hWaveOut: HWAVEOUT) -> UINT {
    let mut wmld: LPWINE_MLD;
    let mut dwRet: DWORD;

    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, FALSE as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    dwRet = MMDRV_Close(wmld, WODM_CLOSE as UINT);
    if dwRet != WAVERR_STILLPLAYING as DWORD {
        MMDRV_Free(hWaveOut as HANDLE, wmld);
    }

    return dwRet as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutPrepareHeader(
    hWaveOut: HWAVEOUT,
    lpWaveOutHdr: *mut WAVEHDR,
    uSize: UINT,
) -> MMRESULT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    let mut result: UINT;

    if lpWaveOutHdr.is_null() || (uSize as usize) < core::mem::size_of::<WAVEHDR>() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }

    result = MMDRV_Message(
        wmld,
        WODM_PREPARE as UINT,
        lpWaveOutHdr as DWORD_PTR,
        uSize as DWORD_PTR,
    ) as UINT;
    if result != (MMSYSERR_NOTSUPPORTED as UINT) {
        return result as MMRESULT;
    }

    if ((*lpWaveOutHdr).dwFlags & (WHDR_INQUEUE as DWORD)) != 0 {
        return WAVERR_STILLPLAYING as MMRESULT;
    }

    (*lpWaveOutHdr).dwFlags |= WHDR_PREPARED as DWORD;
    (*lpWaveOutHdr).dwFlags &= !(WHDR_DONE as DWORD);

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutUnprepareHeader(hWaveOut: HWAVEOUT, lpWaveOutHdr: LPWAVEHDR, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD;
    let mut result: UINT;
    if lpWaveOutHdr.is_null() || (uSize as usize) < core::mem::size_of::<WAVEHDR>() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    if ((*lpWaveOutHdr).dwFlags & (WHDR_PREPARED as DWORD)) == 0 {
        return MMSYSERR_NOERROR as UINT;
    }
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, FALSE as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    result = MMDRV_Message(wmld, WODM_UNPREPARE as UINT, lpWaveOutHdr as DWORD_PTR, uSize as DWORD_PTR) as UINT;
    if result != (MMSYSERR_NOTSUPPORTED as UINT) {
        return result;
    }
    if ((*lpWaveOutHdr).dwFlags & (WHDR_INQUEUE as DWORD)) != 0 {
        return WAVERR_STILLPLAYING as UINT;
    }
    (*lpWaveOutHdr).dwFlags &= !(WHDR_PREPARED as DWORD);
    (*lpWaveOutHdr).dwFlags |= WHDR_DONE as DWORD;
    return MMSYSERR_NOERROR as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutWrite(hWaveOut: HWAVEOUT, lpWaveOutHdr: LPWAVEHDR, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    wmld = MMDRV_Get((hWaveOut).cast(), MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    return MMDRV_Message(wmld, WODM_WRITE, lpWaveOutHdr as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutBreakLoop(hWaveOut: HWAVEOUT) -> UINT {
    let mut wmld: LPWINE_MLD = MMDRV_Get((hWaveOut).cast(), MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_BREAKLOOP, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutPause(hWaveOut: HWAVEOUT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, WODM_PAUSE as UINT, 0 as DWORD_PTR, 0 as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutReset(hWaveOut: HWAVEOUT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get((hWaveOut).cast(), MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_RESET, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutRestart(hWaveOut: HWAVEOUT) -> UINT {
    let mut wmld: LPWINE_MLD;
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_RESTART, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetPosition(hWaveOut: HWAVEOUT, lpTime: LPMMTIME, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, WODM_GETPOS as UINT, lpTime as DWORD_PTR, uSize as DWORD_PTR);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetPitch(hWaveOut: HWAVEOUT, lpdw: LPDWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_GETPITCH, lpdw as DWORD_PTR, 0) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutSetPitch(hWaveOut: HWAVEOUT, dw: DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_SETPITCH, dw as DWORD_PTR, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetPlaybackRate(hWaveOut: HWAVEOUT, lpdw: LPDWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_GETPLAYBACKRATE as UINT, lpdw as DWORD_PTR, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutSetPlaybackRate(hWaveOut: HWAVEOUT, dw: DWORD) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, FALSE as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, WODM_SETPLAYBACKRATE as UINT, dw as DWORD_PTR, 0 as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetVolume(hWaveOut: HWAVEOUT, lpdw: LPDWORD) -> UINT {
    let mut wmld: LPWINE_MLD;

    if lpdw.is_null() {
        WARN!(b"invalid parameter\n\0".as_ptr() as PCHAR);
        return MMSYSERR_INVALPARAM;
    }

    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    return MMDRV_Message(wmld, WODM_GETVOLUME, lpdw as DWORD_PTR, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutSetVolume(hWaveOut: HWAVEOUT, dw: DWORD) -> UINT {
    let mut wmld: LPWINE_MLD;
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT, (TRUE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WODM_SETVOLUME, dw as DWORD_PTR, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveOutGetID(hWaveOut: HWAVEOUT, lpuDeviceID: *mut UINT) -> UINT {
    let mut wmld: LPWINE_MLD;
    if lpuDeviceID.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    *lpuDeviceID = (*wmld).uDeviceID;
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn waveOutMessage(
    hWaveOut: HWAVEOUT,
    uMessage: UINT,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, FALSE as BOOL);
    if wmld.is_null() {
        wmld = MMDRV_Get(hWaveOut as HANDLE, MMDRV_WAVEOUT as UINT, TRUE as BOOL);
        if !wmld.is_null() {
            return MMDRV_PhysicalFeatures(wmld, uMessage, dwParam1, dwParam2) as UINT;
        }
        WARN!(b"invalid handle\n\0".as_ptr() as *const ::core::ffi::c_char);
        return MMSYSERR_INVALHANDLE as UINT;
    }

    if uMessage < DRVM_IOCTL as UINT
        || (uMessage >= DRVM_IOCTL_LAST as UINT && uMessage < DRVM_MAPPER as UINT)
    {
        WARN!(b"invalid parameter\n\0".as_ptr() as *const ::core::ffi::c_char);
        return MMSYSERR_INVALPARAM as UINT;
    }

    MMDRV_Message(wmld, uMessage, dwParam1, dwParam2) as UINT
}

#[no_mangle]
pub unsafe extern "system" fn waveInGetNumDevs() -> UINT {
    return MMDRV_GetNum(MMDRV_WAVEIN);
}

#[no_mangle]
pub unsafe extern "system" fn waveInGetDevCapsW(mut uDeviceID: UINT_PTR, mut lpCaps: LPWAVEINCAPSW, mut uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    TRACE!(b"(%lu %p %u)!\n\0".as_ptr() as PCHAR, uDeviceID as ::core::ffi::c_ulong, lpCaps, uSize as ::core::ffi::c_uint);
    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    if uDeviceID == WAVE_MAPPER as UINT_PTR {
        FIXME!(b"Support WAVE_MAPPER\n\0".as_ptr() as PCHAR);
        uDeviceID = 0 as UINT_PTR;
    }
    wmld = MMDRV_Get(uDeviceID as HANDLE, MMDRV_WAVEIN as UINT, TRUE as _);
    if wmld.is_null() {
        return MMSYSERR_BADDEVICEID as UINT;
    }
    return MMDRV_Message(wmld, WIDM_GETDEVCAPS as UINT, lpCaps as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveInGetDevCapsA(mut uDeviceID: UINT_PTR, mut lpCaps: LPWAVEINCAPSA, mut uSize: UINT) -> UINT {
    let mut wicW: WAVEINCAPSW = core::mem::zeroed();
    let mut ret: UINT;
    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    ret = waveInGetDevCapsW(uDeviceID, &raw mut wicW, core::mem::size_of::<WAVEINCAPSW>() as UINT) as UINT;
    if ret == MMSYSERR_NOERROR as UINT {
        let mut wicA: WAVEINCAPSA = core::mem::zeroed();
        wicA.wMid = wicW.wMid;
        wicA.wPid = wicW.wPid;
        wicA.vDriverVersion = wicW.vDriverVersion;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            &raw mut wicW.szPname as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut wicA.szPname as LPSTR,
            core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        wicA.dwFormats = wicW.dwFormats;
        wicA.wChannels = wicW.wChannels;
        memcpy(
            lpCaps as *mut core::ffi::c_void,
            &raw mut wicA as *const core::ffi::c_void,
            min(uSize as size_t, core::mem::size_of::<WAVEINCAPSA>() as size_t),
        );
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn waveInOpen(lphWaveIn: *mut HWAVEIN, uDeviceID: UINT, lpFormat: LPCWAVEFORMATEX, dwCallback: DWORD_PTR, dwInstance: DWORD_PTR, dwFlags: DWORD) -> MMRESULT {
    WAVE_Open(lphWaveIn as *mut HANDLE, uDeviceID, MMDRV_WAVEIN as UINT, lpFormat, dwCallback, dwInstance, dwFlags) as MMRESULT
}
#[no_mangle]
pub unsafe extern "system" fn waveInClose(hWaveIn: HWAVEIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    let mut dwRet: DWORD;

    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    dwRet = MMDRV_Message(wmld, WIDM_CLOSE as UINT, 0 as DWORD_PTR, 0 as DWORD_PTR) as DWORD;
    if dwRet != WAVERR_STILLPLAYING as DWORD {
        MMDRV_Free(hWaveIn as HANDLE, wmld);
    }
    return dwRet as UINT;
}
#[no_mangle]
pub unsafe extern "system" fn waveInPrepareHeader(hWaveIn: HWAVEIN, lpWaveInHdr: *mut WAVEHDR, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    let mut result: UINT;

    if lpWaveInHdr.is_null() || (uSize as usize) < core::mem::size_of::<WAVEHDR>() {
        return MMSYSERR_INVALPARAM as UINT;
    }

    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, FALSE as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    result = MMDRV_Message(
        wmld,
        WIDM_PREPARE as UINT,
        lpWaveInHdr as DWORD_PTR,
        uSize as DWORD_PTR,
    ) as UINT;
    if result != MMSYSERR_NOTSUPPORTED as UINT {
        return result;
    }

    if (*lpWaveInHdr).dwFlags & (WHDR_INQUEUE as DWORD) != 0 {
        return WAVERR_STILLPLAYING as UINT;
    }

    (*lpWaveInHdr).dwFlags |= WHDR_PREPARED as DWORD;
    (*lpWaveInHdr).dwFlags &= !(WHDR_DONE as DWORD);
    (*lpWaveInHdr).dwBytesRecorded = 0 as DWORD;

    MMSYSERR_NOERROR as UINT
}

#[no_mangle]
pub unsafe extern "system" fn waveInUnprepareHeader(
    hWaveIn: HWAVEIN,
    lpWaveInHdr: *mut WAVEHDR,
    uSize: UINT,
) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    let mut result: UINT;

    if lpWaveInHdr.is_null() || (uSize as usize) < core::mem::size_of::<WAVEHDR>() {
        return MMSYSERR_INVALPARAM;
    }

    if ((*lpWaveInHdr).dwFlags & WHDR_PREPARED) == 0 {
        return MMSYSERR_NOERROR;
    }

    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    result = MMDRV_Message(
        wmld,
        WIDM_UNPREPARE,
        lpWaveInHdr as DWORD_PTR,
        uSize as DWORD_PTR,
    ) as UINT;
    if result != MMSYSERR_NOTSUPPORTED {
        return result;
    }

    if ((*lpWaveInHdr).dwFlags & WHDR_INQUEUE) != 0 {
        return WAVERR_STILLPLAYING;
    }

    (*lpWaveInHdr).dwFlags &= !WHDR_PREPARED;
    (*lpWaveInHdr).dwFlags |= WHDR_DONE;

    MMSYSERR_NOERROR
}

#[no_mangle]
pub unsafe extern "system" fn waveInAddBuffer(hWaveIn: HWAVEIN, lpWaveInHdr: *mut WAVEHDR, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    if lpWaveInHdr.is_null() {
        return MMSYSERR_INVALPARAM as UINT;
    }
    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }

    return MMDRV_Message(wmld, WIDM_ADDBUFFER as UINT, lpWaveInHdr as DWORD_PTR, uSize as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveInReset(hWaveIn: HWAVEIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get((hWaveIn).cast(), MMDRV_WAVEIN, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WIDM_RESET, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveInStart(hWaveIn: HWAVEIN) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    return MMDRV_Message(wmld, WIDM_START, 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn waveInStop(hWaveIn: HWAVEIN) -> UINT {
    let wmld: LPWINE_MLD = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE as UINT;
    }
    return MMDRV_Message(wmld, WIDM_STOP as UINT, 0 as DWORD_PTR, 0 as DWORD_PTR) as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn waveInGetPosition(hWaveIn: HWAVEIN, lpTime: LPMMTIME, uSize: UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }
    return MMDRV_Message(wmld, WIDM_GETPOS, lpTime as DWORD_PTR, uSize as DWORD_PTR);
}

#[no_mangle]
pub unsafe extern "system" fn waveInGetID(hWaveIn: HWAVEIN, lpuDeviceID: *mut UINT) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();

    if lpuDeviceID.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, (FALSE) as BOOL);
    if wmld.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    *lpuDeviceID = (*wmld).uDeviceID;
    return MMSYSERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn waveInMessage(
    hWaveIn: HWAVEIN,
    uMessage: UINT,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> UINT {
    let mut wmld: LPWINE_MLD = core::ptr::null_mut();
    wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, FALSE as _);
    if wmld.is_null() {
        wmld = MMDRV_Get(hWaveIn as HANDLE, MMDRV_WAVEIN as UINT, TRUE as _);
        if !wmld.is_null() {
            return MMDRV_PhysicalFeatures(wmld, uMessage, dwParam1, dwParam2) as UINT;
        }
        return MMSYSERR_INVALHANDLE as UINT;
    }

    if uMessage < DRVM_IOCTL as UINT
        || (uMessage >= DRVM_IOCTL_LAST as UINT && uMessage < DRVM_MAPPER as UINT)
    {
        return MMSYSERR_INVALPARAM as UINT;
    }

    return MMDRV_Message(wmld, uMessage, dwParam1, dwParam2) as UINT;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn mmTaskRun(pmt: *mut core::ffi::c_void) -> DWORD {
    let mut mms: mm_starter = core::mem::zeroed();
    memcpy(core::ptr::addr_of_mut!(mms) as *mut core::ffi::c_void, pmt, core::mem::size_of::<mm_starter>());
    HeapFree(GetProcessHeap(), 0, pmt);
    (mms.cb.unwrap_unchecked())(mms.client);
    if !mms.event.is_null() {
        SetEvent(mms.event);
    }
    return 0;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn mmTaskRun(pmt: *mut core::ffi::c_void) -> DWORD {
    let mut mms: mm_starter = core::mem::zeroed();
    memcpy(core::ptr::addr_of_mut!(mms) as *mut core::ffi::c_void, pmt, core::mem::size_of::<mm_starter>());
    HeapFree(GetProcessHeap(), 0, pmt);
    (mms.cb.unwrap_unchecked())(mms.client);
    if !mms.event.is_null() {
        SetEvent(mms.event);
    }
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn mmTaskCreate(
    cb: LPTASKCALLBACK,
    ph: *mut HANDLE,
    client: DWORD_PTR,
) -> UINT {
    let mut hThread: HANDLE = core::ptr::null_mut();
    let mut hEvent: HANDLE = 0 as HANDLE;
    let mut mms: *mut mm_starter = core::ptr::null_mut();

    mms = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<mm_starter>() as SIZE_T,
    ) as *mut mm_starter;
    if mms.is_null() {
        return TASKERR_OUTOFMEMORY as UINT;
    }

    (*mms).cb = cb;
    (*mms).client = client as DWORD;
    if !ph.is_null() {
        hEvent = CreateEventW(
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            FALSE as BOOL,
            FALSE as BOOL,
            core::ptr::null::<WCHAR>(),
        );
    }
    (*mms).event = hEvent;

    hThread = CreateThread(
        0 as *mut _SECURITY_ATTRIBUTES,
        (0 as SIZE_T) as DWORD,
        Some(mmTaskRun),
        mms as PVOID,
        0 as DWORD,
        core::ptr::null_mut::<DWORD>(),
    );
    if hThread.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            mms as PVOID,
        );
        if !hEvent.is_null() {
            CloseHandle(hEvent);
        }
        return TASKERR_OUTOFMEMORY as UINT;
    }

    SetThreadPriority(hThread, THREAD_PRIORITY_TIME_CRITICAL as i32);
    if !ph.is_null() {
        *ph = hEvent;
    }
    CloseHandle(hThread);
    return 0 as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn mmTaskBlock(tid: DWORD) {
    let mut msg: MSG = core::mem::zeroed();
    loop {
        GetMessageA(&mut msg, core::ptr::null_mut(), 0, 0);
        if !msg.hwnd.is_null() {
            DispatchMessageA(&mut msg);
        }
        if msg.message == WM_USER {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn mmTaskSignal(tid: DWORD) -> BOOL {
    PostThreadMessageW(tid, WM_USER, 0, 0)
}

#[no_mangle]
pub unsafe extern "system" fn mmTaskYield() {}

#[no_mangle]
pub unsafe extern "system" fn mmGetCurrentTask() -> DWORD {
    GetCurrentThreadId()
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /* -*- tab-width: 8; c-basic-offset: 4 -*- */
//
// /*
//  * WINMM functions
//  *
//  * Copyright 1993      Martin Ayotte
//  *           1998-2002 Eric Pouech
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
// /*
//  * Eric POUECH :
//  * 	98/9	added Win32 MCI support
//  *  	99/4	added midiStream support
//  *      99/9	added support for loadable low level drivers
//  */
//
// /* TODO
//  *      + it seems that some programs check what's installed in
//  *        registry against the value returned by drivers. Wine is
//  *        currently broken regarding this point.
//  *      + check thread-safeness for MMSYSTEM and WINMM entry points
//  *      + unicode entry points are badly supported (would require
//  *        moving 32 bit drivers as Unicode as they are supposed to be)
//  *      + allow joystick and timer external calls as we do for wave,
//  *        midi, mixer and aux
//  */
//
// #include "winemm.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winmm);
//
// /* ========================================================================
//  *                   G L O B A L   S E T T I N G S
//  * ========================================================================*/
//
// HINSTANCE hWinMM32Instance;
// HANDLE psLastEvent;
//
// CRITICAL_SECTION WINMM_cs;
//
// /**************************************************************************
//  * 			WINMM_CreateIData			[internal]
//  */
// static	BOOL	WINMM_CreateIData(HINSTANCE hInstDLL)
// {
//     hWinMM32Instance = hInstDLL;
//     psLastEvent = CreateEventW(NULL, TRUE, FALSE, NULL);
//     InitializeCriticalSection(&WINMM_cs);
//     return TRUE;
// }
//
// /**************************************************************************
//  * 			WINMM_DeleteIData			[internal]
//  */
// static	void WINMM_DeleteIData(void)
// {
//     TIME_MMTimeStop();
//
//     /* FIXME: should also free content and resources allocated
//      * inside WINMM_IData */
//     CloseHandle(psLastEvent);
//     DeleteCriticalSection(&WINMM_cs);
// }
//
// /******************************************************************
//  *             WINMM_LoadMMSystem
//  *
//  */
// static HANDLE (WINAPI *pGetModuleHandle16)(LPCSTR);
// static DWORD (WINAPI *pLoadLibrary16)(LPCSTR);
//
// BOOL WINMM_CheckForMMSystem(void)
// {
//     /* 0 is not checked yet, -1 is not present, 1 is present */
//     static      int    loaded /* = 0 */;
//
//     if (loaded == 0)
//     {
//         HANDLE      h = GetModuleHandleA("kernel32");
//         loaded = -1;
//         if (h)
//         {
//             pGetModuleHandle16 = (void*)GetProcAddress(h, "GetModuleHandle16");
//             pLoadLibrary16 = (void*)GetProcAddress(h, (LPCSTR)35); /* ordinal for LoadLibrary16 */
//             if (pGetModuleHandle16 && pLoadLibrary16 &&
//                 (pGetModuleHandle16("MMSYSTEM.DLL") || pLoadLibrary16("MMSYSTEM.DLL")))
//                 loaded = 1;
//         }
//     }
//     return loaded > 0;
// }
//
// /******************************************************************
//  *             WINMM_ErrorToString
//  */
// const char* WINMM_ErrorToString(MMRESULT error)
// {
//
//     static char unknown[32];
//     switch (error) {
//     case MMSYSERR_NOERROR: return #MMSYSERR_NOERROR;
//     case MMSYSERR_ERROR: return #MMSYSERR_ERROR;
//     case MMSYSERR_BADDEVICEID: return #MMSYSERR_BADDEVICEID;
//     case MMSYSERR_NOTENABLED: return #MMSYSERR_NOTENABLED;
//     case MMSYSERR_ALLOCATED: return #MMSYSERR_ALLOCATED;
//     case MMSYSERR_INVALHANDLE: return #MMSYSERR_INVALHANDLE;
//     case MMSYSERR_NODRIVER: return #MMSYSERR_NODRIVER;
//     case MMSYSERR_NOMEM: return #MMSYSERR_NOMEM;
//     case MMSYSERR_NOTSUPPORTED: return #MMSYSERR_NOTSUPPORTED;
//     case MMSYSERR_BADERRNUM: return #MMSYSERR_BADERRNUM;
//     case MMSYSERR_INVALFLAG: return #MMSYSERR_INVALFLAG;
//     case MMSYSERR_INVALPARAM: return #MMSYSERR_INVALPARAM;
//     case MMSYSERR_HANDLEBUSY: return #MMSYSERR_HANDLEBUSY;
//     case MMSYSERR_INVALIDALIAS: return #MMSYSERR_INVALIDALIAS;
//     case MMSYSERR_BADDB: return #MMSYSERR_BADDB;
//     case MMSYSERR_KEYNOTFOUND: return #MMSYSERR_KEYNOTFOUND;
//     case MMSYSERR_READERROR: return #MMSYSERR_READERROR;
//     case MMSYSERR_WRITEERROR: return #MMSYSERR_WRITEERROR;
//     case MMSYSERR_DELETEERROR: return #MMSYSERR_DELETEERROR;
//     case MMSYSERR_VALNOTFOUND: return #MMSYSERR_VALNOTFOUND;
//     case MMSYSERR_NODRIVERCB: return #MMSYSERR_NODRIVERCB;
//     case WAVERR_BADFORMAT: return #WAVERR_BADFORMAT;
//     case WAVERR_STILLPLAYING: return #WAVERR_STILLPLAYING;
//     case WAVERR_UNPREPARED: return #WAVERR_UNPREPARED;
//     case WAVERR_SYNC: return #WAVERR_SYNC;
//     case MIDIERR_INVALIDSETUP: return #MIDIERR_INVALIDSETUP;
//     case MIDIERR_NODEVICE: return #MIDIERR_NODEVICE;
//     case MIDIERR_STILLPLAYING: return #MIDIERR_STILLPLAYING;
//     case MIDIERR_UNPREPARED: return #MIDIERR_UNPREPARED;
//     }
//     sprintf(unknown, "Unknown(0x%08x)", error);
//     return unknown;
// #undef ERR_TO_STR
// }
//
// /**************************************************************************
//  *		DllMain (WINMM.init)
//  *
//  * WINMM DLL entry point
//  *
//  */
// BOOL WINAPI DllMain(HINSTANCE hInstDLL, DWORD fdwReason, LPVOID fImpLoad)
// {
//     TRACE("%p 0x%x %p\n", hInstDLL, fdwReason, fImpLoad);
//
//     switch (fdwReason) {
//     case DLL_PROCESS_ATTACH:
//         DisableThreadLibraryCalls(hInstDLL);
//
// 	if (!WINMM_CreateIData(hInstDLL))
// 	    return FALSE;
//         if (!MMDRV_Init()) {
//             WINMM_DeleteIData();
//             return FALSE;
// 	}
// 	break;
//     case DLL_PROCESS_DETACH:
//         /* close all opened MCI drivers */
//         MCI_SendCommand(MCI_ALL_DEVICE_ID, MCI_CLOSE, MCI_WAIT, 0L);
//         MMDRV_Exit();
//         /* There's no guarantee the drivers haven't already been unloaded on
//          * process shutdown.
//          */
//         if (!fImpLoad)
//         {
//             /* now unload all remaining drivers... */
//             DRIVER_UnloadAll();
//         }
//
// 	WINMM_DeleteIData();
// 	break;
//     }
//     return TRUE;
// }
//
// /**************************************************************************
//  * 			WINMM_CheckCallback			[internal]
//  */
// MMRESULT WINMM_CheckCallback(DWORD_PTR dwCallback, DWORD fdwOpen, BOOL mixer)
// {
//     switch (fdwOpen & CALLBACK_TYPEMASK) {
//     case CALLBACK_NULL:     /* dwCallback need not be NULL */
//         break;
//     case CALLBACK_WINDOW:
//         if (dwCallback && !IsWindow((HWND)dwCallback))
//             return MMSYSERR_INVALPARAM;
//         break;
//
//     case CALLBACK_FUNCTION:
//         /* a NULL cb is acceptable since w2k, MMSYSERR_INVALPARAM earlier */
//         if (mixer)
//             return MMSYSERR_INVALFLAG; /* since w2k, MMSYSERR_NOTSUPPORTED earlier */
//         break;
//     case CALLBACK_THREAD:
//     case CALLBACK_EVENT:
//         if (mixer) /* FIXME: mixer supports THREAD+EVENT since w2k */
//             return MMSYSERR_NOTSUPPORTED; /* w9X */
//         break;
//     default:
//         WARN("Unknown callback type %d\n", HIWORD(fdwOpen));
//     }
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 	Mixer devices. New to Win95
//  */
//
// /**************************************************************************
//  * find out the real mixer ID depending on hmix (depends on dwFlags)
//  */
// static UINT MIXER_GetDev(HMIXEROBJ hmix, DWORD dwFlags, LPWINE_MIXER * lplpwm)
// {
//     LPWINE_MIXER	lpwm = NULL;
//     UINT		uRet = MMSYSERR_NOERROR;
//
//     switch (dwFlags & 0xF0000000ul) {
//     case MIXER_OBJECTF_MIXER:
// 	lpwm = (LPWINE_MIXER)MMDRV_Get(hmix, MMDRV_MIXER, TRUE);
// 	break;
//     case MIXER_OBJECTF_HMIXER:
// 	lpwm = (LPWINE_MIXER)MMDRV_Get(hmix, MMDRV_MIXER, FALSE);
// 	break;
//     case MIXER_OBJECTF_WAVEOUT:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_WAVEOUT, TRUE,  MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_HWAVEOUT:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_WAVEOUT, FALSE, MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_WAVEIN:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_WAVEIN,  TRUE,  MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_HWAVEIN:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_WAVEIN,  FALSE, MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_MIDIOUT:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_MIDIOUT, TRUE,  MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_HMIDIOUT:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_MIDIOUT, FALSE, MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_MIDIIN:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_MIDIIN,  TRUE,  MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_HMIDIIN:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_MIDIIN,  FALSE, MMDRV_MIXER);
// 	break;
//     case MIXER_OBJECTF_AUX:
// 	lpwm = (LPWINE_MIXER)MMDRV_GetRelated(hmix, MMDRV_AUX,     TRUE,  MMDRV_MIXER);
// 	break;
//     default:
// 	WARN("Unsupported flag (%08lx)\n", dwFlags & 0xF0000000ul);
//         lpwm = 0;
//         uRet = MMSYSERR_INVALFLAG;
// 	break;
//     }
//     *lplpwm = lpwm;
//     if (lpwm == 0 && uRet == MMSYSERR_NOERROR)
//         uRet = MMSYSERR_INVALPARAM;
//     return uRet;
// }
//
// /**************************************************************************
//  * 				mixerGetNumDevs			[WINMM.@]
//  */
// UINT WINAPI mixerGetNumDevs(void)
// {
//     return MMDRV_GetNum(MMDRV_MIXER);
// }
//
// /**************************************************************************
//  * 				mixerGetDevCapsA		[WINMM.@]
//  */
// UINT WINAPI mixerGetDevCapsA(UINT_PTR uDeviceID, LPMIXERCAPSA lpCaps, UINT uSize)
// {
//     MIXERCAPSW micW;
//     UINT       ret;
//
//     if (lpCaps == NULL) return MMSYSERR_INVALPARAM;
//
//     ret = mixerGetDevCapsW(uDeviceID, &micW, sizeof(micW));
//
//     if (ret == MMSYSERR_NOERROR) {
//         MIXERCAPSA micA;
//         micA.wMid           = micW.wMid;
//         micA.wPid           = micW.wPid;
//         micA.vDriverVersion = micW.vDriverVersion;
//         WideCharToMultiByte( CP_ACP, 0, micW.szPname, -1, micA.szPname,
//                              sizeof(micA.szPname), NULL, NULL );
//         micA.fdwSupport     = micW.fdwSupport;
//         micA.cDestinations  = micW.cDestinations;
//         memcpy(lpCaps, &micA, min(uSize, sizeof(micA)));
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				mixerGetDevCapsW		[WINMM.@]
//  */
// UINT WINAPI mixerGetDevCapsW(UINT_PTR uDeviceID, LPMIXERCAPSW lpCaps, UINT uSize)
// {
//     LPWINE_MLD wmld;
//
//     if (lpCaps == NULL)        return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get((HANDLE)uDeviceID, MMDRV_MIXER, TRUE)) == NULL)
//         return MMSYSERR_BADDEVICEID;
//
//     return MMDRV_Message(wmld, MXDM_GETDEVCAPS, (DWORD_PTR)lpCaps, uSize);
// }
//
// static void __stdcall MIXER_WCallback(HMIXEROBJ hmx, UINT uMsg, DWORD_PTR dwInstance, DWORD_PTR dwParam, DWORD_PTR param2)
// {
//     HWND hWnd = (HWND)dwInstance;
//
//     if (!dwInstance)
//         return;
//
//     PostMessageW(hWnd, uMsg, (WPARAM)hmx, (LPARAM)dwParam);
// }
//
// /**************************************************************************
//  * 				mixerOpen			[WINMM.@]
//  */
// UINT WINAPI mixerOpen(LPHMIXER lphMix, UINT uDeviceID, DWORD_PTR dwCallback,
//                       DWORD_PTR dwInstance, DWORD fdwOpen)
// {
//     HANDLE		hMix;
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//     MIXEROPENDESC	mod;
//
//     TRACE("(%p, %d, %08lx, %08lx, %08x)\n",
// 	  lphMix, uDeviceID, dwCallback, dwInstance, fdwOpen);
//
//     dwRet = WINMM_CheckCallback(dwCallback, fdwOpen, TRUE);
//     if(dwRet != MMSYSERR_NOERROR)
//         return dwRet;
//
//     mod.dwCallback = (DWORD_PTR)MIXER_WCallback;
//     if ((fdwOpen & CALLBACK_TYPEMASK) == CALLBACK_WINDOW)
//         mod.dwInstance = dwCallback;
//     else
//         mod.dwInstance = 0;
//
//     /* We're remapping to CALLBACK_FUNCTION because that's what old winmm is
//      * documented to do when opening the mixer driver.
//      * FIXME: Native supports CALLBACK_EVENT + CALLBACK_THREAD flags since w2k.
//      * FIXME: The non ALSA drivers ignore callback requests - bug.
//      */
//
//     wmld = MMDRV_Alloc(sizeof(WINE_MIXER), MMDRV_MIXER, &hMix, &fdwOpen,
// 		       &dwCallback, &dwInstance);
//     wmld->uDeviceID = uDeviceID;
//     mod.hmx = hMix;
//
//     dwRet = MMDRV_Open(wmld, MXDM_OPEN, (DWORD_PTR)&mod, CALLBACK_FUNCTION);
//
//     if (dwRet != MMSYSERR_NOERROR) {
// 	MMDRV_Free(hMix, wmld);
// 	hMix = 0;
//     }
//     if (lphMix) *lphMix = hMix;
//     TRACE("=> %d hMixer=%p\n", dwRet, hMix);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				mixerClose			[WINMM.@]
//  */
// UINT WINAPI mixerClose(HMIXER hMix)
// {
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//
//     TRACE("(%p)\n", hMix);
//
//     if ((wmld = MMDRV_Get(hMix, MMDRV_MIXER, FALSE)) == NULL) return MMSYSERR_INVALHANDLE;
//
//     dwRet = MMDRV_Close(wmld, MXDM_CLOSE);
//     MMDRV_Free(hMix, wmld);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				mixerGetID			[WINMM.@]
//  */
// UINT WINAPI mixerGetID(HMIXEROBJ hmix, LPUINT lpid, DWORD fdwID)
// {
//     LPWINE_MIXER	lpwm;
//     UINT		uRet = MMSYSERR_NOERROR;
//
//     TRACE("(%p %p %08x)\n", hmix, lpid, fdwID);
//
//     if ((uRet = MIXER_GetDev(hmix, fdwID, &lpwm)) != MMSYSERR_NOERROR)
// 	return uRet;
//
//     if (lpid)
//       *lpid = lpwm->mld.uDeviceID;
//
//     return uRet;
// }
//
// /**************************************************************************
//  * 				mixerGetControlDetailsW		[WINMM.@]
//  */
// UINT WINAPI mixerGetControlDetailsW(HMIXEROBJ hmix, LPMIXERCONTROLDETAILS lpmcdW,
// 				    DWORD fdwDetails)
// {
//     LPWINE_MIXER	lpwm;
//     UINT		uRet = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmcdW, fdwDetails);
//
//     if ((uRet = MIXER_GetDev(hmix, fdwDetails, &lpwm)) != MMSYSERR_NOERROR)
// 	return uRet;
//
//     if (lpmcdW == NULL || lpmcdW->cbStruct != sizeof(*lpmcdW))
// 	return MMSYSERR_INVALPARAM;
//
//     return MMDRV_Message(&lpwm->mld, MXDM_GETCONTROLDETAILS, (DWORD_PTR)lpmcdW,
// 			 fdwDetails);
// }
//
// /**************************************************************************
//  * 				mixerGetControlDetailsA	[WINMM.@]
//  */
// UINT WINAPI mixerGetControlDetailsA(HMIXEROBJ hmix, LPMIXERCONTROLDETAILS lpmcdA,
//                                     DWORD fdwDetails)
// {
//     DWORD			ret = MMSYSERR_NOTENABLED;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmcdA, fdwDetails);
//
//     if (lpmcdA == NULL || lpmcdA->cbStruct != sizeof(*lpmcdA))
// 	return MMSYSERR_INVALPARAM;
//
//     switch (fdwDetails & MIXER_GETCONTROLDETAILSF_QUERYMASK) {
//     case MIXER_GETCONTROLDETAILSF_VALUE:
// 	/* can safely use A structure as it is, no string inside */
// 	ret = mixerGetControlDetailsW(hmix, lpmcdA, fdwDetails);
// 	break;
//     case MIXER_GETCONTROLDETAILSF_LISTTEXT:
// 	{
//             MIXERCONTROLDETAILS_LISTTEXTA *pDetailsA = lpmcdA->paDetails;
//             MIXERCONTROLDETAILS_LISTTEXTW *pDetailsW;
// 	    int size = max(1, lpmcdA->cChannels) * sizeof(MIXERCONTROLDETAILS_LISTTEXTW);
//             unsigned int i;
//
// 	    if (lpmcdA->u.cMultipleItems != 0) {
// 		size *= lpmcdA->u.cMultipleItems;
// 	    }
// 	    pDetailsW = HeapAlloc(GetProcessHeap(), 0, size);
//             lpmcdA->paDetails = pDetailsW;
//             lpmcdA->cbDetails = sizeof(MIXERCONTROLDETAILS_LISTTEXTW);
// 	    /* set up lpmcd->paDetails */
// 	    ret = mixerGetControlDetailsW(hmix, lpmcdA, fdwDetails);
// 	    /* copy from lpmcd->paDetails back to paDetailsW; */
//             if (ret == MMSYSERR_NOERROR) {
//                 for (i = 0; i < lpmcdA->u.cMultipleItems * lpmcdA->cChannels; i++) {
//                     pDetailsA->dwParam1 = pDetailsW->dwParam1;
//                     pDetailsA->dwParam2 = pDetailsW->dwParam2;
//                     WideCharToMultiByte( CP_ACP, 0, pDetailsW->szName, -1,
//                                          pDetailsA->szName,
//                                          sizeof(pDetailsA->szName), NULL, NULL );
//                     pDetailsA++;
//                     pDetailsW++;
//                 }
//                 pDetailsA -= lpmcdA->u.cMultipleItems * lpmcdA->cChannels;
//                 pDetailsW -= lpmcdA->u.cMultipleItems * lpmcdA->cChannels;
//             }
// 	    HeapFree(GetProcessHeap(), 0, pDetailsW);
// 	    lpmcdA->paDetails = pDetailsA;
//             lpmcdA->cbDetails = sizeof(MIXERCONTROLDETAILS_LISTTEXTA);
// 	}
// 	break;
//     default:
// 	ERR("Unsupported fdwDetails=0x%08x\n", fdwDetails);
//     }
//
//     return ret;
// }
//
// /**************************************************************************
//  * 				mixerGetLineControlsA	[WINMM.@]
//  */
// UINT WINAPI mixerGetLineControlsA(HMIXEROBJ hmix, LPMIXERLINECONTROLSA lpmlcA,
// 				  DWORD fdwControls)
// {
//     MIXERLINECONTROLSW	mlcW;
//     DWORD		ret;
//     unsigned int	i;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmlcA, fdwControls);
//
//     if (lpmlcA == NULL || lpmlcA->cbStruct != sizeof(*lpmlcA) ||
// 	lpmlcA->cbmxctrl != sizeof(MIXERCONTROLA))
// 	return MMSYSERR_INVALPARAM;
//
//     mlcW.cbStruct = sizeof(mlcW);
//     mlcW.dwLineID = lpmlcA->dwLineID;
//     mlcW.u.dwControlID = lpmlcA->u.dwControlID;
//     mlcW.u.dwControlType = lpmlcA->u.dwControlType;
//
//     /* Debugging on Windows shows for MIXER_GETLINECONTROLSF_ONEBYTYPE only,
//        the control count is assumed to be 1 - This is relied upon by a game,
//        "Dynomite Deluze"                                                    */
//     if (MIXER_GETLINECONTROLSF_ONEBYTYPE == (fdwControls & MIXER_GETLINECONTROLSF_QUERYMASK)) {
//         mlcW.cControls = 1;
//     } else {
//         mlcW.cControls = lpmlcA->cControls;
//     }
//     mlcW.cbmxctrl = sizeof(MIXERCONTROLW);
//     mlcW.pamxctrl = HeapAlloc(GetProcessHeap(), 0,
// 			      mlcW.cControls * mlcW.cbmxctrl);
//
//     ret = mixerGetLineControlsW(hmix, &mlcW, fdwControls);
//
//     if (ret == MMSYSERR_NOERROR) {
// 	lpmlcA->dwLineID = mlcW.dwLineID;
// 	lpmlcA->u.dwControlID = mlcW.u.dwControlID;
// 	lpmlcA->u.dwControlType = mlcW.u.dwControlType;
//
// 	for (i = 0; i < mlcW.cControls; i++) {
// 	    lpmlcA->pamxctrl[i].cbStruct = sizeof(MIXERCONTROLA);
// 	    lpmlcA->pamxctrl[i].dwControlID = mlcW.pamxctrl[i].dwControlID;
// 	    lpmlcA->pamxctrl[i].dwControlType = mlcW.pamxctrl[i].dwControlType;
// 	    lpmlcA->pamxctrl[i].fdwControl = mlcW.pamxctrl[i].fdwControl;
// 	    lpmlcA->pamxctrl[i].cMultipleItems = mlcW.pamxctrl[i].cMultipleItems;
//             WideCharToMultiByte( CP_ACP, 0, mlcW.pamxctrl[i].szShortName, -1,
//                                  lpmlcA->pamxctrl[i].szShortName,
//                                  sizeof(lpmlcA->pamxctrl[i].szShortName), NULL, NULL );
//             WideCharToMultiByte( CP_ACP, 0, mlcW.pamxctrl[i].szName, -1,
//                                  lpmlcA->pamxctrl[i].szName,
//                                  sizeof(lpmlcA->pamxctrl[i].szName), NULL, NULL );
// 	    /* sizeof(lpmlcA->pamxctrl[i].Bounds) ==
// 	     * sizeof(mlcW.pamxctrl[i].Bounds) */
// 	    memcpy(&lpmlcA->pamxctrl[i].Bounds, &mlcW.pamxctrl[i].Bounds,
// 		   sizeof(mlcW.pamxctrl[i].Bounds));
// 	    /* sizeof(lpmlcA->pamxctrl[i].Metrics) ==
// 	     * sizeof(mlcW.pamxctrl[i].Metrics) */
// 	    memcpy(&lpmlcA->pamxctrl[i].Metrics, &mlcW.pamxctrl[i].Metrics,
// 		   sizeof(mlcW.pamxctrl[i].Metrics));
// 	}
//     }
//
//     HeapFree(GetProcessHeap(), 0, mlcW.pamxctrl);
//
//     return ret;
// }
//
// /**************************************************************************
//  * 				mixerGetLineControlsW		[WINMM.@]
//  */
// UINT WINAPI mixerGetLineControlsW(HMIXEROBJ hmix, LPMIXERLINECONTROLSW lpmlcW,
// 				  DWORD fdwControls)
// {
//     LPWINE_MIXER	lpwm;
//     UINT		uRet = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmlcW, fdwControls);
//
//     if ((uRet = MIXER_GetDev(hmix, fdwControls, &lpwm)) != MMSYSERR_NOERROR)
// 	return uRet;
//
//     if (lpmlcW == NULL || lpmlcW->cbStruct != sizeof(*lpmlcW))
// 	return MMSYSERR_INVALPARAM;
//
//     return MMDRV_Message(&lpwm->mld, MXDM_GETLINECONTROLS, (DWORD_PTR)lpmlcW,
// 			 fdwControls);
// }
//
// /**************************************************************************
//  * 				mixerGetLineInfoW		[WINMM.@]
//  */
// UINT WINAPI mixerGetLineInfoW(HMIXEROBJ hmix, LPMIXERLINEW lpmliW, DWORD fdwInfo)
// {
//     LPWINE_MIXER	lpwm;
//     UINT		uRet = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmliW, fdwInfo);
//
//     if (lpmliW == NULL || lpmliW->cbStruct != sizeof(*lpmliW))
// 	return MMSYSERR_INVALPARAM;
//
//     if ((uRet = MIXER_GetDev(hmix, fdwInfo, &lpwm)) != MMSYSERR_NOERROR)
// 	return uRet;
//
//     return MMDRV_Message(&lpwm->mld, MXDM_GETLINEINFO, (DWORD_PTR)lpmliW,
// 			 fdwInfo);
// }
//
// /**************************************************************************
//  * 				mixerGetLineInfoA		[WINMM.@]
//  */
// UINT WINAPI mixerGetLineInfoA(HMIXEROBJ hmix, LPMIXERLINEA lpmliA,
// 			      DWORD fdwInfo)
// {
//     MIXERLINEW		mliW;
//     UINT		ret;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmliA, fdwInfo);
//
//     if (lpmliA == NULL || lpmliA->cbStruct != sizeof(*lpmliA))
// 	return MMSYSERR_INVALPARAM;
//
//     mliW.cbStruct = sizeof(mliW);
//     switch (fdwInfo & MIXER_GETLINEINFOF_QUERYMASK) {
//     case MIXER_GETLINEINFOF_COMPONENTTYPE:
// 	mliW.dwComponentType = lpmliA->dwComponentType;
// 	break;
//     case MIXER_GETLINEINFOF_DESTINATION:
// 	mliW.dwDestination = lpmliA->dwDestination;
// 	break;
//     case MIXER_GETLINEINFOF_LINEID:
// 	mliW.dwLineID = lpmliA->dwLineID;
// 	break;
//     case MIXER_GETLINEINFOF_SOURCE:
// 	mliW.dwDestination = lpmliA->dwDestination;
// 	mliW.dwSource = lpmliA->dwSource;
// 	break;
//     case MIXER_GETLINEINFOF_TARGETTYPE:
// 	mliW.Target.dwType = lpmliA->Target.dwType;
// 	mliW.Target.wMid = lpmliA->Target.wMid;
// 	mliW.Target.wPid = lpmliA->Target.wPid;
// 	mliW.Target.vDriverVersion = lpmliA->Target.vDriverVersion;
//         MultiByteToWideChar( CP_ACP, 0, lpmliA->Target.szPname, -1, mliW.Target.szPname, sizeof(mliW.Target.szPname)/sizeof(WCHAR));
// 	break;
//     default:
// 	WARN("Unsupported fdwControls=0x%08x\n", fdwInfo);
//         return MMSYSERR_INVALFLAG;
//     }
//
//     ret = mixerGetLineInfoW(hmix, &mliW, fdwInfo);
//
//     if(ret == MMSYSERR_NOERROR)
//     {
//         lpmliA->dwDestination = mliW.dwDestination;
//         lpmliA->dwSource = mliW.dwSource;
//         lpmliA->dwLineID = mliW.dwLineID;
//         lpmliA->fdwLine = mliW.fdwLine;
//         lpmliA->dwUser = mliW.dwUser;
//         lpmliA->dwComponentType = mliW.dwComponentType;
//         lpmliA->cChannels = mliW.cChannels;
//         lpmliA->cConnections = mliW.cConnections;
//         lpmliA->cControls = mliW.cControls;
//         WideCharToMultiByte( CP_ACP, 0, mliW.szShortName, -1, lpmliA->szShortName,
//                              sizeof(lpmliA->szShortName), NULL, NULL);
//         WideCharToMultiByte( CP_ACP, 0, mliW.szName, -1, lpmliA->szName,
//                              sizeof(lpmliA->szName), NULL, NULL );
//         lpmliA->Target.dwType = mliW.Target.dwType;
//         lpmliA->Target.dwDeviceID = mliW.Target.dwDeviceID;
//         lpmliA->Target.wMid = mliW.Target.wMid;
//         lpmliA->Target.wPid = mliW.Target.wPid;
//         lpmliA->Target.vDriverVersion = mliW.Target.vDriverVersion;
//         WideCharToMultiByte( CP_ACP, 0, mliW.Target.szPname, -1, lpmliA->Target.szPname,
//                              sizeof(lpmliA->Target.szPname), NULL, NULL );
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				mixerSetControlDetails	[WINMM.@]
//  */
// UINT WINAPI mixerSetControlDetails(HMIXEROBJ hmix, LPMIXERCONTROLDETAILS lpmcd,
// 				   DWORD fdwDetails)
// {
//     LPWINE_MIXER	lpwm;
//     UINT		uRet = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %08x)\n", hmix, lpmcd, fdwDetails);
//
//     if ((uRet = MIXER_GetDev(hmix, fdwDetails, &lpwm)) != MMSYSERR_NOERROR)
// 	return uRet;
//
//     return MMDRV_Message(&lpwm->mld, MXDM_SETCONTROLDETAILS, (DWORD_PTR)lpmcd,
// 			 fdwDetails);
// }
//
// /**************************************************************************
//  * 				mixerMessage		[WINMM.@]
//  */
// DWORD WINAPI mixerMessage(HMIXER hmix, UINT uMsg, DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %d, %08lx, %08lx): semi-stub?\n",
// 	  hmix, uMsg, dwParam1, dwParam2);
//
//     if ((wmld = MMDRV_Get(hmix, MMDRV_MIXER, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, uMsg, dwParam1, dwParam2);
// }
//
// /**************************************************************************
//  * 				auxGetNumDevs		[WINMM.@]
//  */
// UINT WINAPI auxGetNumDevs(void)
// {
//     return MMDRV_GetNum(MMDRV_AUX);
// }
//
// /**************************************************************************
//  * 				auxGetDevCapsW		[WINMM.@]
//  */
// UINT WINAPI auxGetDevCapsW(UINT_PTR uDeviceID, LPAUXCAPSW lpCaps, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%04lX, %p, %d) !\n", uDeviceID, lpCaps, uSize);
//
//     if (lpCaps == NULL)	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get((HANDLE)uDeviceID, MMDRV_AUX, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, AUXDM_GETDEVCAPS, (DWORD_PTR)lpCaps, uSize);
// }
//
// /**************************************************************************
//  * 				auxGetDevCapsA		[WINMM.@]
//  */
// UINT WINAPI auxGetDevCapsA(UINT_PTR uDeviceID, LPAUXCAPSA lpCaps, UINT uSize)
// {
//     AUXCAPSW	acW;
//     UINT	ret;
//
//     if (lpCaps == NULL)        return MMSYSERR_INVALPARAM;
//
//     ret = auxGetDevCapsW(uDeviceID, &acW, sizeof(acW));
//
//     if (ret == MMSYSERR_NOERROR) {
// 	AUXCAPSA acA;
// 	acA.wMid           = acW.wMid;
// 	acA.wPid           = acW.wPid;
// 	acA.vDriverVersion = acW.vDriverVersion;
// 	WideCharToMultiByte( CP_ACP, 0, acW.szPname, -1, acA.szPname,
//                              sizeof(acA.szPname), NULL, NULL );
// 	acA.wTechnology    = acW.wTechnology;
// 	acA.dwSupport      = acW.dwSupport;
// 	memcpy(lpCaps, &acA, min(uSize, sizeof(acA)));
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				auxGetVolume		[WINMM.@]
//  */
// UINT WINAPI auxGetVolume(UINT uDeviceID, DWORD* lpdwVolume)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%04X, %p) !\n", uDeviceID, lpdwVolume);
//
//     if ((wmld = MMDRV_Get(UlongToHandle(uDeviceID), MMDRV_AUX, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, AUXDM_GETVOLUME, (DWORD_PTR)lpdwVolume, 0L);
// }
//
// /**************************************************************************
//  * 				auxSetVolume		[WINMM.@]
//  */
// UINT WINAPI auxSetVolume(UINT uDeviceID, DWORD dwVolume)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%04X, %u) !\n", uDeviceID, dwVolume);
//
//     if ((wmld = MMDRV_Get(UlongToHandle(uDeviceID), MMDRV_AUX, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, AUXDM_SETVOLUME, dwVolume, 0L);
// }
//
// /**************************************************************************
//  * 				auxOutMessage		[WINMM.@]
//  */
// UINT WINAPI auxOutMessage(UINT uDeviceID, UINT uMessage, DWORD_PTR dw1, DWORD_PTR dw2)
// {
//     LPWINE_MLD		wmld;
//
//     if ((wmld = MMDRV_Get(UlongToHandle(uDeviceID), MMDRV_AUX, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, uMessage, dw1, dw2);
// }
//
// /**************************************************************************
//  * 				midiOutGetNumDevs	[WINMM.@]
//  */
// UINT WINAPI midiOutGetNumDevs(void)
// {
//     return MMDRV_GetNum(MMDRV_MIDIOUT);
// }
//
// /**************************************************************************
//  * 				midiOutGetDevCapsW	[WINMM.@]
//  */
// UINT WINAPI midiOutGetDevCapsW(UINT_PTR uDeviceID, LPMIDIOUTCAPSW lpCaps,
// 			       UINT uSize)
// {
//     LPWINE_MLD	wmld;
//
//     TRACE("(%lu, %p, %u);\n", uDeviceID, lpCaps, uSize);
//
//     if (lpCaps == NULL)	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get((HANDLE)uDeviceID, MMDRV_MIDIOUT, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_GETDEVCAPS, (DWORD_PTR)lpCaps, uSize);
// }
//
// /**************************************************************************
//  * 				midiOutGetDevCapsA	[WINMM.@]
//  */
// UINT WINAPI midiOutGetDevCapsA(UINT_PTR uDeviceID, LPMIDIOUTCAPSA lpCaps,
// 			       UINT uSize)
// {
//     MIDIOUTCAPSW	mocW;
//     UINT		ret;
//
//     if (lpCaps == NULL)        return MMSYSERR_INVALPARAM;
//
//     ret = midiOutGetDevCapsW(uDeviceID, &mocW, sizeof(mocW));
//
//     if (ret == MMSYSERR_NOERROR) {
// 	MIDIOUTCAPSA mocA;
// 	mocA.wMid		= mocW.wMid;
// 	mocA.wPid		= mocW.wPid;
// 	mocA.vDriverVersion	= mocW.vDriverVersion;
// 	WideCharToMultiByte( CP_ACP, 0, mocW.szPname, -1, mocA.szPname,
//                              sizeof(mocA.szPname), NULL, NULL );
// 	mocA.wTechnology        = mocW.wTechnology;
// 	mocA.wVoices		= mocW.wVoices;
// 	mocA.wNotes		= mocW.wNotes;
// 	mocA.wChannelMask	= mocW.wChannelMask;
// 	mocA.dwSupport	        = mocW.dwSupport;
// 	memcpy(lpCaps, &mocA, min(uSize, sizeof(mocA)));
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiOutGetErrorTextA 	[WINMM.@]
//  * 				midiInGetErrorTextA 	[WINMM.@]
//  */
// UINT WINAPI midiOutGetErrorTextA(UINT uError, LPSTR lpText, UINT uSize)
// {
//     UINT	ret;
//
//     if (lpText == NULL) ret = MMSYSERR_INVALPARAM;
//     else if (uSize == 0) ret = MMSYSERR_NOERROR;
//     else
//     {
//         LPWSTR	xstr = HeapAlloc(GetProcessHeap(), 0, uSize * sizeof(WCHAR));
//         if (!xstr) ret = MMSYSERR_NOMEM;
//         else
//         {
//             ret = midiOutGetErrorTextW(uError, xstr, uSize);
//             if (ret == MMSYSERR_NOERROR)
//                 WideCharToMultiByte(CP_ACP, 0, xstr, -1, lpText, uSize, NULL, NULL);
//             HeapFree(GetProcessHeap(), 0, xstr);
//         }
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiOutGetErrorTextW 	[WINMM.@]
//  * 				midiInGetErrorTextW 	[WINMM.@]
//  */
// UINT WINAPI midiOutGetErrorTextW(UINT uError, LPWSTR lpText, UINT uSize)
// {
//     UINT        ret = MMSYSERR_BADERRNUM;
//
//     if (lpText == NULL) ret = MMSYSERR_INVALPARAM;
//     else if (uSize == 0) ret = MMSYSERR_NOERROR;
//     else if (
// 	       /* test has been removed because MMSYSERR_BASE is 0, and gcc did emit
// 		* a warning for the test was always true */
// 	       (/*uError >= MMSYSERR_BASE && */ uError <= MMSYSERR_LASTERROR) ||
// 	       (uError >= MIDIERR_BASE  && uError <= MIDIERR_LASTERROR)) {
// 	if (LoadStringW(hWinMM32Instance, uError, lpText, uSize) > 0) {
// 	    ret = MMSYSERR_NOERROR;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				MIDI_OutAlloc    		[internal]
//  */
// static	LPWINE_MIDI	MIDI_OutAlloc(HMIDIOUT* lphMidiOut, DWORD_PTR* lpdwCallback,
// 				      DWORD_PTR* lpdwInstance, LPDWORD lpdwFlags,
// 				      DWORD cIDs, MIDIOPENSTRMID* lpIDs)
// {
//     HANDLE	      	hMidiOut;
//     LPWINE_MIDI		lpwm;
//     UINT		size;
//
//     size = sizeof(WINE_MIDI) + (cIDs ? (cIDs-1) : 0) * sizeof(MIDIOPENSTRMID);
//
//     lpwm = (LPWINE_MIDI)MMDRV_Alloc(size, MMDRV_MIDIOUT, &hMidiOut, lpdwFlags,
// 				    lpdwCallback, lpdwInstance);
//
//     *lphMidiOut = hMidiOut;
//
//     if (lpwm) {
//         lpwm->mod.hMidi = hMidiOut;
// 	lpwm->mod.dwCallback = *lpdwCallback;
// 	lpwm->mod.dwInstance = *lpdwInstance;
// 	lpwm->mod.dnDevNode = 0;
// 	lpwm->mod.cIds = cIDs;
// 	if (cIDs)
// 	    memcpy(&(lpwm->mod.rgIds), lpIDs, cIDs * sizeof(MIDIOPENSTRMID));
//     }
//     return lpwm;
// }
//
// /**************************************************************************
//  * 				midiOutOpen    		[WINMM.@]
//  */
// MMRESULT WINAPI midiOutOpen(LPHMIDIOUT lphMidiOut, UINT uDeviceID,
//                        DWORD_PTR dwCallback, DWORD_PTR dwInstance, DWORD dwFlags)
// {
//     HMIDIOUT		hMidiOut;
//     LPWINE_MIDI		lpwm;
//     UINT		dwRet;
//
//     TRACE("(%p, %d, %08lX, %08lX, %08X);\n",
// 	  lphMidiOut, uDeviceID, dwCallback, dwInstance, dwFlags);
//
//     if (lphMidiOut != NULL) *lphMidiOut = 0;
//
//     dwRet = WINMM_CheckCallback(dwCallback, dwFlags, FALSE);
//     if (dwRet != MMSYSERR_NOERROR)
// 	return dwRet;
//
//     lpwm = MIDI_OutAlloc(&hMidiOut, &dwCallback, &dwInstance, &dwFlags, 0, NULL);
//
//     if (lpwm == NULL)
// 	return MMSYSERR_NOMEM;
//
//     lpwm->mld.uDeviceID = uDeviceID;
//
//     dwRet = MMDRV_Open((LPWINE_MLD)lpwm, MODM_OPEN, (DWORD_PTR)&lpwm->mod, dwFlags);
//
//     if (dwRet != MMSYSERR_NOERROR) {
// 	MMDRV_Free(hMidiOut, (LPWINE_MLD)lpwm);
// 	hMidiOut = 0;
//     }
//
//     if (lphMidiOut) *lphMidiOut = hMidiOut;
//     TRACE("=> %d hMidi=%p\n", dwRet, hMidiOut);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				midiOutClose		[WINMM.@]
//  */
// UINT WINAPI midiOutClose(HMIDIOUT hMidiOut)
// {
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//
//     TRACE("(%p)\n", hMidiOut);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     dwRet = MMDRV_Close(wmld, MODM_CLOSE);
//     MMDRV_Free(hMidiOut, wmld);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				midiOutPrepareHeader	[WINMM.@]
//  */
// UINT WINAPI midiOutPrepareHeader(HMIDIOUT hMidiOut,
// 				 MIDIHDR* lpMidiOutHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %d)\n", hMidiOut, lpMidiOutHdr, uSize);
//
//     if (lpMidiOutHdr == NULL || uSize < sizeof (MIDIHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_PREPARE, (DWORD_PTR)lpMidiOutHdr, uSize);
// }
//
// /**************************************************************************
//  * 				midiOutUnprepareHeader	[WINMM.@]
//  */
// UINT WINAPI midiOutUnprepareHeader(HMIDIOUT hMidiOut,
// 				   MIDIHDR* lpMidiOutHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %d)\n", hMidiOut, lpMidiOutHdr, uSize);
//
//     if (lpMidiOutHdr == NULL || uSize < sizeof (MIDIHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if (!(lpMidiOutHdr->dwFlags & MHDR_PREPARED)) {
// 	return MMSYSERR_NOERROR;
//     }
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_UNPREPARE, (DWORD_PTR)lpMidiOutHdr, uSize);
// }
//
// /**************************************************************************
//  * 				midiOutShortMsg		[WINMM.@]
//  */
// UINT WINAPI midiOutShortMsg(HMIDIOUT hMidiOut, DWORD dwMsg)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %08X)\n", hMidiOut, dwMsg);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_DATA, dwMsg, 0L);
// }
//
// /**************************************************************************
//  * 				midiOutLongMsg		[WINMM.@]
//  */
// UINT WINAPI midiOutLongMsg(HMIDIOUT hMidiOut,
// 			   MIDIHDR* lpMidiOutHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %d)\n", hMidiOut, lpMidiOutHdr, uSize);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_LONGDATA, (DWORD_PTR)lpMidiOutHdr, uSize);
// }
//
// /**************************************************************************
//  * 				midiOutReset		[WINMM.@]
//  */
// UINT WINAPI midiOutReset(HMIDIOUT hMidiOut)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p)\n", hMidiOut);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_RESET, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				midiOutGetVolume	[WINMM.@]
//  */
// UINT WINAPI midiOutGetVolume(HMIDIOUT hMidiOut, DWORD* lpdwVolume)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p);\n", hMidiOut, lpdwVolume);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_GETVOLUME, (DWORD_PTR)lpdwVolume, 0L);
// }
//
// /**************************************************************************
//  * 				midiOutSetVolume	[WINMM.@]
//  */
// UINT WINAPI midiOutSetVolume(HMIDIOUT hMidiOut, DWORD dwVolume)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %d);\n", hMidiOut, dwVolume);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MODM_SETVOLUME, dwVolume, 0L);
// }
//
// /**************************************************************************
//  * 				midiOutCachePatches		[WINMM.@]
//  */
// UINT WINAPI midiOutCachePatches(HMIDIOUT hMidiOut, UINT uBank,
// 				WORD* lpwPatchArray, UINT uFlags)
// {
//     /* not really necessary to support this */
//     FIXME("not supported yet\n");
//     return MMSYSERR_NOTSUPPORTED;
// }
//
// /**************************************************************************
//  * 				midiOutCacheDrumPatches	[WINMM.@]
//  */
// UINT WINAPI midiOutCacheDrumPatches(HMIDIOUT hMidiOut, UINT uPatch,
// 				    WORD* lpwKeyArray, UINT uFlags)
// {
//     FIXME("not supported yet\n");
//     return MMSYSERR_NOTSUPPORTED;
// }
//
// /**************************************************************************
//  * 				midiOutGetID		[WINMM.@]
//  */
// UINT WINAPI midiOutGetID(HMIDIOUT hMidiOut, UINT* lpuDeviceID)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p)\n", hMidiOut, lpuDeviceID);
//
//     if (lpuDeviceID == NULL) return MMSYSERR_INVALPARAM;
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     *lpuDeviceID = wmld->uDeviceID;
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				midiOutMessage		[WINMM.@]
//  */
// UINT WINAPI midiOutMessage(HMIDIOUT hMidiOut, UINT uMessage,
//                            DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %04X, %08lX, %08lX)\n", hMidiOut, uMessage, dwParam1, dwParam2);
//
//     if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, FALSE)) == NULL) {
// 	/* HACK... */
// 	if (uMessage == 0x0001) {
// 	    *(LPDWORD)dwParam1 = 1;
// 	    return 0;
// 	}
// 	if ((wmld = MMDRV_Get(hMidiOut, MMDRV_MIDIOUT, TRUE)) != NULL) {
// 	    return MMDRV_PhysicalFeatures(wmld, uMessage, dwParam1, dwParam2);
// 	}
// 	return MMSYSERR_INVALHANDLE;
//     }
//
//     switch (uMessage) {
//     case MODM_OPEN:
//     case MODM_CLOSE:
// 	FIXME("can't handle OPEN or CLOSE message!\n");
// 	return MMSYSERR_NOTSUPPORTED;
//     }
//     return MMDRV_Message(wmld, uMessage, dwParam1, dwParam2);
// }
//
// /**************************************************************************
//  * 				midiInGetNumDevs	[WINMM.@]
//  */
// UINT WINAPI midiInGetNumDevs(void)
// {
//     return MMDRV_GetNum(MMDRV_MIDIIN);
// }
//
// /**************************************************************************
//  * 				midiInGetDevCapsW	[WINMM.@]
//  */
// UINT WINAPI midiInGetDevCapsW(UINT_PTR uDeviceID, LPMIDIINCAPSW lpCaps, UINT uSize)
// {
//     LPWINE_MLD	wmld;
//
//     TRACE("(%ld, %p, %d);\n", uDeviceID, lpCaps, uSize);
//
//     if (lpCaps == NULL)	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get((HANDLE)uDeviceID, MMDRV_MIDIIN, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//    return MMDRV_Message(wmld, MIDM_GETDEVCAPS, (DWORD_PTR)lpCaps, uSize);
// }
//
// /**************************************************************************
//  * 				midiInGetDevCapsA	[WINMM.@]
//  */
// UINT WINAPI midiInGetDevCapsA(UINT_PTR uDeviceID, LPMIDIINCAPSA lpCaps, UINT uSize)
// {
//     MIDIINCAPSW		micW;
//     UINT		ret;
//
//     if (lpCaps == NULL)        return MMSYSERR_INVALPARAM;
//
//     ret = midiInGetDevCapsW(uDeviceID, &micW, sizeof(micW));
//
//     if (ret == MMSYSERR_NOERROR) {
// 	MIDIINCAPSA micA;
// 	micA.wMid           = micW.wMid;
// 	micA.wPid           = micW.wPid;
// 	micA.vDriverVersion = micW.vDriverVersion;
//         WideCharToMultiByte( CP_ACP, 0, micW.szPname, -1, micA.szPname,
//                              sizeof(micA.szPname), NULL, NULL );
// 	micA.dwSupport      = micW.dwSupport;
// 	memcpy(lpCaps, &micA, min(uSize, sizeof(micA)));
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiInOpen		[WINMM.@]
//  */
// MMRESULT WINAPI midiInOpen(HMIDIIN* lphMidiIn, UINT uDeviceID,
// 		       DWORD_PTR dwCallback, DWORD_PTR dwInstance, DWORD dwFlags)
// {
//     HANDLE		hMidiIn;
//     LPWINE_MIDI		lpwm;
//     DWORD		dwRet;
//
//     TRACE("(%p, %d, %08lX, %08lX, %08X);\n",
// 	  lphMidiIn, uDeviceID, dwCallback, dwInstance, dwFlags);
//
//     if (lphMidiIn != NULL) *lphMidiIn = 0;
//
//     dwRet = WINMM_CheckCallback(dwCallback, dwFlags, FALSE);
//     if (dwRet != MMSYSERR_NOERROR)
// 	return dwRet;
//
//     lpwm = (LPWINE_MIDI)MMDRV_Alloc(sizeof(WINE_MIDI), MMDRV_MIDIIN, &hMidiIn,
// 				    &dwFlags, &dwCallback, &dwInstance);
//
//     if (lpwm == NULL)
// 	return MMSYSERR_NOMEM;
//
//     lpwm->mod.hMidi = hMidiIn;
//     lpwm->mod.dwCallback = dwCallback;
//     lpwm->mod.dwInstance = dwInstance;
//
//     lpwm->mld.uDeviceID = uDeviceID;
//     dwRet = MMDRV_Open(&lpwm->mld, MIDM_OPEN, (DWORD_PTR)&lpwm->mod, dwFlags);
//
//     if (dwRet != MMSYSERR_NOERROR) {
// 	MMDRV_Free(hMidiIn, &lpwm->mld);
// 	hMidiIn = 0;
//     }
//     if (lphMidiIn != NULL) *lphMidiIn = hMidiIn;
//     TRACE("=> %d hMidi=%p\n", dwRet, hMidiIn);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				midiInClose		[WINMM.@]
//  */
// UINT WINAPI midiInClose(HMIDIIN hMidiIn)
// {
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//
//     TRACE("(%p)\n", hMidiIn);
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     dwRet = MMDRV_Close(wmld, MIDM_CLOSE);
//     MMDRV_Free(hMidiIn, wmld);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				midiInPrepareHeader	[WINMM.@]
//  */
// UINT WINAPI midiInPrepareHeader(HMIDIIN hMidiIn,
// 				MIDIHDR* lpMidiInHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %d)\n", hMidiIn, lpMidiInHdr, uSize);
//
//     if (lpMidiInHdr == NULL || uSize < sizeof (MIDIHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MIDM_PREPARE, (DWORD_PTR)lpMidiInHdr, uSize);
// }
//
// /**************************************************************************
//  * 				midiInUnprepareHeader	[WINMM.@]
//  */
// UINT WINAPI midiInUnprepareHeader(HMIDIIN hMidiIn,
// 				  MIDIHDR* lpMidiInHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %d)\n", hMidiIn, lpMidiInHdr, uSize);
//
//     if (lpMidiInHdr == NULL || uSize < sizeof (MIDIHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if (!(lpMidiInHdr->dwFlags & MHDR_PREPARED)) {
// 	return MMSYSERR_NOERROR;
//     }
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MIDM_UNPREPARE, (DWORD_PTR)lpMidiInHdr, uSize);
// }
//
// /**************************************************************************
//  * 				midiInAddBuffer		[WINMM.@]
//  */
// UINT WINAPI midiInAddBuffer(HMIDIIN hMidiIn,
// 			    MIDIHDR* lpMidiInHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %d)\n", hMidiIn, lpMidiInHdr, uSize);
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MIDM_ADDBUFFER, (DWORD_PTR)lpMidiInHdr, uSize);
// }
//
// /**************************************************************************
//  * 				midiInStart			[WINMM.@]
//  */
// UINT WINAPI midiInStart(HMIDIIN hMidiIn)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p)\n", hMidiIn);
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MIDM_START, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				midiInStop			[WINMM.@]
//  */
// UINT WINAPI midiInStop(HMIDIIN hMidiIn)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p)\n", hMidiIn);
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MIDM_STOP, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				midiInReset			[WINMM.@]
//  */
// UINT WINAPI midiInReset(HMIDIIN hMidiIn)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p)\n", hMidiIn);
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, MIDM_RESET, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				midiInGetID			[WINMM.@]
//  */
// UINT WINAPI midiInGetID(HMIDIIN hMidiIn, UINT* lpuDeviceID)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p)\n", hMidiIn, lpuDeviceID);
//
//     if (lpuDeviceID == NULL) return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, TRUE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     *lpuDeviceID = wmld->uDeviceID;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				midiInMessage		[WINMM.@]
//  */
// UINT WINAPI midiInMessage(HMIDIIN hMidiIn, UINT uMessage,
//                           DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %04X, %08lX, %08lX)\n", hMidiIn, uMessage, dwParam1, dwParam2);
//
//     if ((wmld = MMDRV_Get(hMidiIn, MMDRV_MIDIIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     switch (uMessage) {
//     case MIDM_OPEN:
//     case MIDM_CLOSE:
// 	FIXME("can't handle OPEN or CLOSE message!\n");
// 	return MMSYSERR_NOTSUPPORTED;
//     }
//     return MMDRV_Message(wmld, uMessage, dwParam1, dwParam2);
// }
//
// /**************************************************************************
//  * 				midiConnect			[WINMM.@]
//  */
// MMRESULT WINAPI midiConnect(HMIDI hMidi, HMIDIOUT hmo, LPVOID pReserved)
// {
//     FIXME("(%p, %p, %p): Stub\n", hMidi, hmo, pReserved);
//     return MMSYSERR_ERROR;
// }
//
// /**************************************************************************
//  * 				midiDisconnect			[WINMM.@]
//  */
// MMRESULT WINAPI midiDisconnect(HMIDI hMidi, HMIDIOUT hmo, LPVOID pReserved)
// {
//     FIXME("(%p, %p, %p): Stub\n", hMidi, hmo, pReserved);
//     return MMSYSERR_ERROR;
// }
//
// typedef struct WINE_MIDIStream {
//     HMIDIOUT			hDevice;
//     HANDLE			hThread;
//     DWORD			dwThreadID;
//     DWORD			dwTempo;
//     DWORD			dwTimeDiv;
//     DWORD			dwPositionMS;
//     DWORD			dwPulses;
//     DWORD			dwStartTicks;
//     WORD			wFlags;
//     HANDLE			hEvent;
//     LPMIDIHDR			lpMidiHdr;
// } WINE_MIDIStream;
//
// #define WINE_MSM_HEADER		(WM_USER+0)
// #define WINE_MSM_STOP		(WM_USER+1)
//
// /**************************************************************************
//  * 				MMSYSTEM_GetMidiStream		[internal]
//  */
// static	BOOL	MMSYSTEM_GetMidiStream(HMIDISTRM hMidiStrm, WINE_MIDIStream** lpMidiStrm, WINE_MIDI** lplpwm)
// {
//     WINE_MIDI* lpwm = (LPWINE_MIDI)MMDRV_Get(hMidiStrm, MMDRV_MIDIOUT, FALSE);
//
//     if (lplpwm)
// 	*lplpwm = lpwm;
//
//     if (lpwm == NULL) {
// 	return FALSE;
//     }
//
//     *lpMidiStrm = (WINE_MIDIStream*)(ULONG_PTR)lpwm->mod.rgIds.dwStreamID; // FIXME: not 64 bit safe
//
//     return *lpMidiStrm != NULL;
// }
//
// /**************************************************************************
//  * 				MMSYSTEM_MidiStream_Convert	[internal]
//  */
// static	DWORD	MMSYSTEM_MidiStream_Convert(WINE_MIDIStream* lpMidiStrm, DWORD pulse)
// {
//     DWORD	ret = 0;
//
//     if (lpMidiStrm->dwTimeDiv == 0) {
// 	FIXME("Shouldn't happen. lpMidiStrm->dwTimeDiv = 0\n");
//     } else if (lpMidiStrm->dwTimeDiv > 0x8000) { /* SMPTE, unchecked FIXME? */
// 	int	nf = -(char)HIBYTE(lpMidiStrm->dwTimeDiv);	/* number of frames     */
// 	int	nsf = LOBYTE(lpMidiStrm->dwTimeDiv);		/* number of sub-frames */
// 	ret = (pulse * 1000) / (nf * nsf);
//     } else {
// 	ret = (DWORD)((double)pulse * ((double)lpMidiStrm->dwTempo / 1000) /
// 		      (double)lpMidiStrm->dwTimeDiv);
//     }
//
//     return ret;
// }
//
// /**************************************************************************
//  * 			MMSYSTEM_MidiStream_MessageHandler	[internal]
//  */
// static	BOOL	MMSYSTEM_MidiStream_MessageHandler(WINE_MIDIStream* lpMidiStrm, LPWINE_MIDI lpwm, LPMSG msg)
// {
//     LPMIDIHDR	lpMidiHdr;
//     LPMIDIHDR*	lpmh;
//     LPBYTE	lpData;
//
//     switch (msg->message) {
//     case WM_QUIT:
// 	SetEvent(lpMidiStrm->hEvent);
// 	return FALSE;
//     case WINE_MSM_STOP:
// 	TRACE("STOP\n");
// 	/* this is not quite what MS doc says... */
// 	midiOutReset(lpMidiStrm->hDevice);
// 	/* empty list of already submitted buffers */
// 	for (lpMidiHdr = lpMidiStrm->lpMidiHdr; lpMidiHdr; lpMidiHdr = lpMidiHdr->lpNext) {
// 	    lpMidiHdr->dwFlags |= MHDR_DONE;
// 	    lpMidiHdr->dwFlags &= ~MHDR_INQUEUE;
//
// 	    DriverCallback(lpwm->mod.dwCallback, lpMidiStrm->wFlags,
// 			   (HDRVR)lpMidiStrm->hDevice, MM_MOM_DONE,
// 			   lpwm->mod.dwInstance, (DWORD_PTR)lpMidiHdr, 0);
// 	}
// 	lpMidiStrm->lpMidiHdr = 0;
// 	SetEvent(lpMidiStrm->hEvent);
// 	break;
//     case WINE_MSM_HEADER:
// 	/* sets initial tick count for first MIDIHDR */
// 	if (!lpMidiStrm->dwStartTicks)
// 	    lpMidiStrm->dwStartTicks = GetTickCount();
//
// 	/* FIXME(EPP): "I don't understand the content of the first MIDIHDR sent
// 	 * by native mcimidi, it doesn't look like a correct one".
// 	 * this trick allows to throw it away... but I don't like it.
// 	 * It looks like part of the file I'm trying to play and definitively looks
// 	 * like raw midi content
// 	 * I'd really like to understand why native mcimidi sends it. Perhaps a bad
// 	 * synchronization issue where native mcimidi is still processing raw MIDI
// 	 * content before generating MIDIEVENTs ?
// 	 *
// 	 * 4c 04 89 3b 00 81 7c 99 3b 43 00 99 23 5e 04 89 L..;..|.;C..#^..
// 	 * 3b 00 00 89 23 00 7c 99 3b 45 00 99 28 62 04 89 ;...#.|.;E..(b..
// 	 * 3b 00 00 89 28 00 81 7c 99 3b 4e 00 99 23 5e 04 ;...(..|.;N..#^.
// 	 * 89 3b 00 00 89 23 00 7c 99 3b 45 00 99 23 78 04 .;...#.|.;E..#x.
// 	 * 89 3b 00 00 89 23 00 81 7c 99 3b 48 00 99 23 5e .;...#..|.;H..#^
// 	 * 04 89 3b 00 00 89 23 00 7c 99 3b 4e 00 99 28 62 ..;...#.|.;N..(b
// 	 * 04 89 3b 00 00 89 28 00 81 7c 99 39 4c 00 99 23 ..;...(..|.9L..#
// 	 * 5e 04 89 39 00 00 89 23 00 82 7c 99 3b 4c 00 99 ^..9...#..|.;L..
// 	 * 23 5e 04 89 3b 00 00 89 23 00 7c 99 3b 48 00 99 #^..;...#.|.;H..
// 	 * 28 62 04 89 3b 00 00 89 28 00 81 7c 99 3b 3f 04 (b..;...(..|.;?.
// 	 * 89 3b 00 1c 99 23 5e 04 89 23 00 5c 99 3b 45 00 .;...#^..#.\.;E.
// 	 * 99 23 78 04 89 3b 00 00 89 23 00 81 7c 99 3b 46 .#x..;...#..|.;F
// 	 * 00 99 23 5e 04 89 3b 00 00 89 23 00 7c 99 3b 48 ..#^..;...#.|.;H
// 	 * 00 99 28 62 04 89 3b 00 00 89 28 00 81 7c 99 3b ..(b..;...(..|.;
// 	 * 46 00 99 23 5e 04 89 3b 00 00 89 23 00 7c 99 3b F..#^..;...#.|.;
// 	 * 48 00 99 23 78 04 89 3b 00 00 89 23 00 81 7c 99 H..#x..;...#..|.
// 	 * 3b 4c 00 99 23 5e 04 89 3b 00 00 89 23 00 7c 99 ;L..#^..;...#.|.
// 	 */
// 	lpMidiHdr = (LPMIDIHDR)msg->lParam;
// 	lpData = (LPBYTE)lpMidiHdr->lpData;
// 	TRACE("Adding %s lpMidiHdr=%p [lpData=0x%p dwBufferLength=%u/%u dwFlags=0x%08x size=%lu]\n",
// 	      (lpMidiHdr->dwFlags & MHDR_ISSTRM) ? "stream" : "regular", lpMidiHdr,
// 	      lpMidiHdr, lpMidiHdr->dwBufferLength, lpMidiHdr->dwBytesRecorded,
// 	      lpMidiHdr->dwFlags, msg->wParam);
// 	if (((LPMIDIEVENT)lpData)->dwStreamID != 0 &&
// 	    ((LPMIDIEVENT)lpData)->dwStreamID != 0xFFFFFFFF &&
// 	    /* FIXME: not 64 bit safe */
// 	    ((LPMIDIEVENT)lpData)->dwStreamID != (DWORD_PTR)lpMidiStrm) {
// 	    FIXME("Dropping bad %s lpMidiHdr (streamID=%08x)\n",
// 		  (lpMidiHdr->dwFlags & MHDR_ISSTRM) ? "stream" : "regular",
// 		  ((LPMIDIEVENT)lpData)->dwStreamID);
// 	    lpMidiHdr->dwFlags |= MHDR_DONE;
// 	    lpMidiHdr->dwFlags &= ~MHDR_INQUEUE;
//
// 	    DriverCallback(lpwm->mod.dwCallback, lpMidiStrm->wFlags,
// 			   (HDRVR)lpMidiStrm->hDevice, MM_MOM_DONE,
// 			   lpwm->mod.dwInstance, (DWORD_PTR)lpMidiHdr, 0);
// 	    break;
// 	}
//
// 	for (lpmh = &lpMidiStrm->lpMidiHdr; *lpmh; lpmh = &(*lpmh)->lpNext);
// 	*lpmh = lpMidiHdr;
// 	lpMidiHdr = (LPMIDIHDR)msg->lParam;
// 	lpMidiHdr->lpNext = 0;
// 	lpMidiHdr->dwFlags |= MHDR_INQUEUE;
// 	lpMidiHdr->dwFlags &= ~MHDR_DONE;
// 	lpMidiHdr->dwOffset = 0;
//
// 	break;
//     default:
// 	FIXME("Unknown message %d\n", msg->message);
// 	break;
//     }
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				MMSYSTEM_MidiStream_Player	[internal]
//  */
// static	DWORD	__stdcall	MMSYSTEM_MidiStream_Player(LPVOID pmt)
// {
//     WINE_MIDIStream* 	lpMidiStrm = pmt;
//     WINE_MIDI*		lpwm;
//     MSG			msg;
//     DWORD		dwToGo;
//     DWORD		dwCurrTC;
//     LPMIDIHDR		lpMidiHdr;
//     LPMIDIEVENT 	me;
//     LPBYTE		lpData = 0;
//
//     TRACE("(%p)!\n", lpMidiStrm);
//
//     if (!lpMidiStrm ||
// 	(lpwm = (LPWINE_MIDI)MMDRV_Get(lpMidiStrm->hDevice, MMDRV_MIDIOUT, FALSE)) == NULL)
// 	goto the_end;
//
//     /* force thread's queue creation */
//     /* Used to be InitThreadInput16(0, 5); */
//     /* but following works also with hack in midiStreamOpen */
//     PeekMessageA(&msg, 0, 0, 0, 0);
//
//     /* FIXME: this next line must be called before midiStreamOut or midiStreamRestart are called */
//     SetEvent(lpMidiStrm->hEvent);
//     TRACE("Ready to go 1\n");
//     /* thread is started in paused mode */
//     SuspendThread(lpMidiStrm->hThread);
//     TRACE("Ready to go 2\n");
//
//     lpMidiStrm->dwStartTicks = 0;
//     lpMidiStrm->dwPulses = 0;
//
//     lpMidiStrm->lpMidiHdr = 0;
//
//     for (;;) {
// 	lpMidiHdr = lpMidiStrm->lpMidiHdr;
// 	if (!lpMidiHdr) {
// 	    /* for first message, block until one arrives, then process all that are available */
// 	    GetMessageA(&msg, 0, 0, 0);
// 	    do {
// 		if (!MMSYSTEM_MidiStream_MessageHandler(lpMidiStrm, lpwm, &msg))
// 		    goto the_end;
// 	    } while (PeekMessageA(&msg, 0, 0, 0, PM_REMOVE));
// 	    lpData = 0;
// 	    continue;
// 	}
//
// 	if (!lpData)
// 	    lpData = (LPBYTE)lpMidiHdr->lpData;
//
// 	me = (LPMIDIEVENT)(lpData + lpMidiHdr->dwOffset);
//
// 	/* do we have to wait ? */
// 	if (me->dwDeltaTime) {
// 	    lpMidiStrm->dwPositionMS += MMSYSTEM_MidiStream_Convert(lpMidiStrm, me->dwDeltaTime);
// 	    lpMidiStrm->dwPulses += me->dwDeltaTime;
//
// 	    dwToGo = lpMidiStrm->dwStartTicks + lpMidiStrm->dwPositionMS;
//
// 	    TRACE("%d/%d/%d\n", dwToGo, GetTickCount(), me->dwDeltaTime);
// 	    while ((dwCurrTC = GetTickCount()) < dwToGo) {
// 		if (MsgWaitForMultipleObjects(0, NULL, FALSE, dwToGo - dwCurrTC, QS_ALLINPUT) == WAIT_OBJECT_0) {
// 		    /* got a message, handle it */
// 		    while (PeekMessageA(&msg, 0, 0, 0, PM_REMOVE)) {
// 			if (!MMSYSTEM_MidiStream_MessageHandler(lpMidiStrm, lpwm, &msg))
// 			    goto the_end;
// 		    }
// 		    lpData = 0;
// 		} else {
// 		    /* timeout, so me->dwDeltaTime is elapsed, can break the while loop */
// 		    break;
// 		}
// 	    }
// 	}
// 	switch (MEVT_EVENTTYPE(me->dwEvent & ~MEVT_F_CALLBACK)) {
// 	case MEVT_COMMENT:
// 	    FIXME("NIY: MEVT_COMMENT\n");
// 	    /* do nothing, skip bytes */
// 	    break;
// 	case MEVT_LONGMSG:
// 	    FIXME("NIY: MEVT_LONGMSG, aka sending Sysex event\n");
// 	    break;
// 	case MEVT_NOP:
// 	    break;
// 	case MEVT_SHORTMSG:
// 	    midiOutShortMsg(lpMidiStrm->hDevice, MEVT_EVENTPARM(me->dwEvent));
// 	    break;
// 	case MEVT_TEMPO:
// 	    lpMidiStrm->dwTempo = MEVT_EVENTPARM(me->dwEvent);
// 	    break;
// 	case MEVT_VERSION:
// 	    break;
// 	default:
// 	    FIXME("Unknown MEVT (0x%02x)\n", MEVT_EVENTTYPE(me->dwEvent & ~MEVT_F_CALLBACK));
// 	    break;
// 	}
// 	if (me->dwEvent & MEVT_F_CALLBACK) {
// 	    DriverCallback(lpwm->mod.dwCallback, lpMidiStrm->wFlags,
// 			   (HDRVR)lpMidiStrm->hDevice, MM_MOM_POSITIONCB,
// 			   lpwm->mod.dwInstance, (LPARAM)lpMidiHdr, 0L);
// 	}
// 	lpMidiHdr->dwOffset += sizeof(MIDIEVENT) - sizeof(me->dwParms);
// 	if (me->dwEvent & MEVT_F_LONG)
// 	    lpMidiHdr->dwOffset += (MEVT_EVENTPARM(me->dwEvent) + 3) & ~3;
// 	if (lpMidiHdr->dwOffset >= lpMidiHdr->dwBufferLength) {
// 	    /* done with this header */
// 	    lpMidiHdr->dwFlags |= MHDR_DONE;
// 	    lpMidiHdr->dwFlags &= ~MHDR_INQUEUE;
//
// 	    lpMidiStrm->lpMidiHdr = lpMidiHdr->lpNext;
// 	    DriverCallback(lpwm->mod.dwCallback, lpMidiStrm->wFlags,
// 			   (HDRVR)lpMidiStrm->hDevice, MM_MOM_DONE,
// 			   lpwm->mod.dwInstance, (DWORD_PTR)lpMidiHdr, 0);
// 	    lpData = 0;
// 	}
//     }
// the_end:
//     TRACE("End of thread\n");
//     ExitThread(0);
//     return 0;	/* for removing the warning, never executed */
// }
//
// /**************************************************************************
//  * 				MMSYSTEM_MidiStream_PostMessage	[internal]
//  */
// static	BOOL MMSYSTEM_MidiStream_PostMessage(WINE_MIDIStream* lpMidiStrm, WORD msg, DWORD pmt1, DWORD pmt2)
// {
//     if (PostThreadMessageA(lpMidiStrm->dwThreadID, msg, pmt1, pmt2)) {
// 	//DWORD	count;
//
// 	//ReleaseThunkLock(&count);
// 	WaitForSingleObject(lpMidiStrm->hEvent, INFINITE);
// 	//RestoreThunkLock(count);
//     } else {
// 	WARN("bad PostThreadMessageA\n");
// 	return FALSE;
//     }
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				midiStreamClose			[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamClose(HMIDISTRM hMidiStrm)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//
//     TRACE("(%p)!\n", hMidiStrm);
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL))
// 	return MMSYSERR_INVALHANDLE;
//
//     midiStreamStop(hMidiStrm);
//     MMSYSTEM_MidiStream_PostMessage(lpMidiStrm, WM_QUIT, 0, 0);
//     HeapFree(GetProcessHeap(), 0, lpMidiStrm);
//     CloseHandle(lpMidiStrm->hEvent);
//
//     return midiOutClose((HMIDIOUT)hMidiStrm);
// }
//
// /**************************************************************************
//  * 				midiStreamOpen			[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamOpen(HMIDISTRM* lphMidiStrm, LPUINT lpuDeviceID,
// 			       DWORD cMidi, DWORD_PTR dwCallback,
// 			       DWORD_PTR dwInstance, DWORD fdwOpen)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     MMRESULT		ret;
//     MIDIOPENSTRMID	mosm;
//     LPWINE_MIDI		lpwm;
//     HMIDIOUT		hMidiOut;
//
//     TRACE("(%p, %p, %d, 0x%08lx, 0x%08lx, 0x%08x)!\n",
// 	  lphMidiStrm, lpuDeviceID, cMidi, dwCallback, dwInstance, fdwOpen);
//
//     if (cMidi != 1 || lphMidiStrm == NULL || lpuDeviceID == NULL)
// 	return MMSYSERR_INVALPARAM;
//
//     ret = WINMM_CheckCallback(dwCallback, fdwOpen, FALSE);
//     if (ret != MMSYSERR_NOERROR)
// 	return ret;
//
//     lpMidiStrm = HeapAlloc(GetProcessHeap(), 0, sizeof(WINE_MIDIStream));
//     if (!lpMidiStrm)
// 	return MMSYSERR_NOMEM;
//
//     lpMidiStrm->dwTempo = 500000;
//     lpMidiStrm->dwTimeDiv = 480; 	/* 480 is 120 quarter notes per minute *//* FIXME ??*/
//     lpMidiStrm->dwPositionMS = 0;
//
//     mosm.dwStreamID = (DWORD_PTR)lpMidiStrm; // FIXME: not 64 bit safe
//     /* FIXME: the correct value is not allocated yet for MAPPER */
//     mosm.wDeviceID  = *lpuDeviceID;
//     lpwm = MIDI_OutAlloc(&hMidiOut, &dwCallback, &dwInstance, &fdwOpen, 1, &mosm);
//     lpMidiStrm->hDevice = hMidiOut;
//     *lphMidiStrm = (HMIDISTRM)hMidiOut;
//
//     lpwm->mld.uDeviceID = *lpuDeviceID;
//
//     ret = MMDRV_Open(&lpwm->mld, MODM_OPEN, (DWORD_PTR)&lpwm->mod, fdwOpen);
//     lpMidiStrm->hEvent = CreateEventW(NULL, FALSE, FALSE, NULL);
//     lpMidiStrm->wFlags = HIWORD(fdwOpen);
//
//     lpMidiStrm->hThread = CreateThread(NULL, 0, MMSYSTEM_MidiStream_Player,
// 				       lpMidiStrm, 0, &(lpMidiStrm->dwThreadID));
//
//     if (!lpMidiStrm->hThread) {
// 	midiStreamClose((HMIDISTRM)hMidiOut);
// 	return MMSYSERR_NOMEM;
//     }
//     SetThreadPriority(lpMidiStrm->hThread, THREAD_PRIORITY_TIME_CRITICAL);
//
//     /* wait for thread to have started, and for its queue to be created */
//     {
// 	//DWORD	count;
//
// 	/* (Release|Restore)ThunkLock() is needed when this method is called from 16 bit code,
// 	 * (meaning the Win16Lock is set), so that it's released and the 32 bit thread running
// 	 * MMSYSTEM_MidiStreamPlayer can acquire Win16Lock to create its queue.
// 	 */
// 	//ReleaseThunkLock(&count);
// 	WaitForSingleObject(lpMidiStrm->hEvent, INFINITE);
// 	//RestoreThunkLock(count);
//     }
//
//     TRACE("=> (%u/%d) hMidi=%p ret=%d lpMidiStrm=%p\n",
// 	  *lpuDeviceID, lpwm->mld.uDeviceID, *lphMidiStrm, ret, lpMidiStrm);
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiStreamOut			[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamOut(HMIDISTRM hMidiStrm, LPMIDIHDR lpMidiHdr,
// 			      UINT cbMidiHdr)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     DWORD		ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %u)!\n", hMidiStrm, lpMidiHdr, cbMidiHdr);
//
//     if (cbMidiHdr < core::mem::offset_of!(MIDIHDR, dwOffset) || !lpMidiHdr || !lpMidiHdr->lpData
// 	|| lpMidiHdr->dwBufferLength < lpMidiHdr->dwBytesRecorded
// 	|| lpMidiHdr->dwBytesRecorded % 4 /* player expects DWORD padding */)
// 	return MMSYSERR_INVALPARAM;
//     /* FIXME: Native additionally checks if the MIDIEVENTs in lpData
//      * exactly fit dwBytesRecorded. */
//
//     if (!(lpMidiHdr->dwFlags & MHDR_PREPARED))
// 	return MIDIERR_UNPREPARED;
//
//     if (lpMidiHdr->dwFlags & MHDR_INQUEUE)
// 	return MIDIERR_STILLPLAYING;
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL)) {
// 	ret = MMSYSERR_INVALHANDLE;
//     } else {
// 	lpMidiHdr->dwFlags |= MHDR_ISSTRM;
// 	if (!PostThreadMessageA(lpMidiStrm->dwThreadID,
//                                 WINE_MSM_HEADER, cbMidiHdr,
//                                 (LPARAM)lpMidiHdr)) {
// 	    WARN("bad PostThreadMessageA\n");
// 	    ret = MMSYSERR_ERROR;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiStreamPause			[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamPause(HMIDISTRM hMidiStrm)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     DWORD		ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p)!\n", hMidiStrm);
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL)) {
// 	ret = MMSYSERR_INVALHANDLE;
//     } else {
// 	if (SuspendThread(lpMidiStrm->hThread) == 0xFFFFFFFF) {
// 	    WARN("bad Suspend (%d)\n", GetLastError());
// 	    ret = MMSYSERR_ERROR;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiStreamPosition		[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamPosition(HMIDISTRM hMidiStrm, LPMMTIME lpMMT, UINT cbmmt)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     DWORD		ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %u)!\n", hMidiStrm, lpMMT, cbmmt);
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL)) {
// 	ret = MMSYSERR_INVALHANDLE;
//     } else if (lpMMT == NULL || cbmmt != sizeof(MMTIME)) {
// 	ret = MMSYSERR_INVALPARAM;
//     } else {
// 	switch (lpMMT->wType) {
// 	case TIME_MS:
// 	    lpMMT->u.ms = lpMidiStrm->dwPositionMS;
// 	    TRACE("=> %d ms\n", lpMMT->u.ms);
// 	    break;
// 	case TIME_TICKS:
// 	    lpMMT->u.ticks = lpMidiStrm->dwPulses;
// 	    TRACE("=> %d ticks\n", lpMMT->u.ticks);
// 	    break;
// 	default:
// 	    WARN("Unsupported time type %d\n", lpMMT->wType);
// 	    lpMMT->wType = TIME_MS;
// 	    ret = MMSYSERR_INVALPARAM;
// 	    break;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiStreamProperty		[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamProperty(HMIDISTRM hMidiStrm, LPBYTE lpPropData, DWORD dwProperty)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     MMRESULT		ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %p, %x)\n", hMidiStrm, lpPropData, dwProperty);
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL)) {
// 	ret = MMSYSERR_INVALHANDLE;
//     } else if ((dwProperty & (MIDIPROP_GET|MIDIPROP_SET)) == 0) {
// 	ret = MMSYSERR_INVALPARAM;
//     } else if (dwProperty & MIDIPROP_TEMPO) {
// 	MIDIPROPTEMPO*	mpt = (MIDIPROPTEMPO*)lpPropData;
//
// 	if (sizeof(MIDIPROPTEMPO) != mpt->cbStruct) {
// 	    ret = MMSYSERR_INVALPARAM;
// 	} else if (dwProperty & MIDIPROP_SET) {
// 	    lpMidiStrm->dwTempo = mpt->dwTempo;
// 	    TRACE("Setting tempo to %d\n", mpt->dwTempo);
// 	} else if (dwProperty & MIDIPROP_GET) {
// 	    mpt->dwTempo = lpMidiStrm->dwTempo;
// 	    TRACE("Getting tempo <= %d\n", mpt->dwTempo);
// 	}
//     } else if (dwProperty & MIDIPROP_TIMEDIV) {
// 	MIDIPROPTIMEDIV*	mptd = (MIDIPROPTIMEDIV*)lpPropData;
//
// 	if (sizeof(MIDIPROPTIMEDIV) != mptd->cbStruct) {
// 	    ret = MMSYSERR_INVALPARAM;
// 	} else if (dwProperty & MIDIPROP_SET) {
// 	    lpMidiStrm->dwTimeDiv = mptd->dwTimeDiv;
// 	    TRACE("Setting time div to %d\n", mptd->dwTimeDiv);
// 	} else if (dwProperty & MIDIPROP_GET) {
// 	    mptd->dwTimeDiv = lpMidiStrm->dwTimeDiv;
// 	    TRACE("Getting time div <= %d\n", mptd->dwTimeDiv);
// 	}
//     } else {
// 	ret = MMSYSERR_INVALPARAM;
//     }
//
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiStreamRestart		[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamRestart(HMIDISTRM hMidiStrm)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     MMRESULT		ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p)!\n", hMidiStrm);
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL)) {
// 	ret = MMSYSERR_INVALHANDLE;
//     } else {
// 	DWORD	ret;
//
// 	/* since we increase the thread suspend count on each midiStreamPause
// 	 * there may be a need for several midiStreamResume
// 	 */
// 	do {
// 	    ret = ResumeThread(lpMidiStrm->hThread);
// 	} while (ret != 0xFFFFFFFF && ret != 0);
// 	if (ret == 0xFFFFFFFF) {
// 	    WARN("bad Resume (%d)\n", GetLastError());
// 	    ret = MMSYSERR_ERROR;
// 	} else {
// 	    lpMidiStrm->dwStartTicks = GetTickCount() - lpMidiStrm->dwPositionMS;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				midiStreamStop			[WINMM.@]
//  */
// MMRESULT WINAPI midiStreamStop(HMIDISTRM hMidiStrm)
// {
//     WINE_MIDIStream*	lpMidiStrm;
//     MMRESULT		ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p)!\n", hMidiStrm);
//
//     if (!MMSYSTEM_GetMidiStream(hMidiStrm, &lpMidiStrm, NULL)) {
// 	ret = MMSYSERR_INVALHANDLE;
//     } else {
// 	/* in case stream has been paused... FIXME is the current state correct ? */
// 	midiStreamRestart(hMidiStrm);
// 	MMSYSTEM_MidiStream_PostMessage(lpMidiStrm, WINE_MSM_STOP, 0, 0);
//     }
//     return ret;
// }
//
// static UINT WAVE_Open(HANDLE* lphndl, UINT uDeviceID, UINT uType,
//                       LPCWAVEFORMATEX lpFormat, DWORD_PTR dwCallback,
//                       DWORD_PTR dwInstance, DWORD dwFlags)
// {
//     HANDLE		handle;
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//     WAVEOPENDESC	wod;
//
//     TRACE("(%p, %d, %s, %p, %08lX, %08lX, %08X);\n",
// 	  lphndl, (int)uDeviceID, (uType==MMDRV_WAVEOUT)?"Out":"In", lpFormat, dwCallback,
// 	  dwInstance, dwFlags);
//
//     if (dwFlags & WAVE_FORMAT_QUERY)
//         TRACE("WAVE_FORMAT_QUERY requested !\n");
//
//     dwRet = WINMM_CheckCallback(dwCallback, dwFlags, FALSE);
//     if (dwRet != MMSYSERR_NOERROR)
//         return dwRet;
//
//     if (lpFormat == NULL) {
//         WARN("bad format\n");
//         return WAVERR_BADFORMAT;
//     }
//
//     if ((dwFlags & WAVE_MAPPED) && (uDeviceID == (UINT)-1)) {
//         WARN("invalid parameter\n");
// 	return MMSYSERR_INVALPARAM;
//     }
//
//     /* may have a PCMWAVEFORMAT rather than a WAVEFORMATEX so don't read cbSize */
//     TRACE("wFormatTag=%u, nChannels=%u, nSamplesPerSec=%u, nAvgBytesPerSec=%u, nBlockAlign=%u, wBitsPerSample=%u\n",
// 	  lpFormat->wFormatTag, lpFormat->nChannels, lpFormat->nSamplesPerSec,
// 	  lpFormat->nAvgBytesPerSec, lpFormat->nBlockAlign, lpFormat->wBitsPerSample);
//
//     if ((wmld = MMDRV_Alloc(sizeof(WINE_WAVE), uType, &handle,
// 			    &dwFlags, &dwCallback, &dwInstance)) == NULL) {
// 	return MMSYSERR_NOMEM;
//     }
//
//     wod.hWave = handle;
//     wod.lpFormat = (LPWAVEFORMATEX)lpFormat;  /* should the struct be copied iso pointer? */
//     wod.dwCallback = dwCallback;
//     wod.dwInstance = dwInstance;
//     wod.dnDevNode = 0L;
//
//     TRACE("cb=%08lx\n", wod.dwCallback);
//
//     for (;;) {
//         if (dwFlags & WAVE_MAPPED) {
//             wod.uMappedDeviceID = uDeviceID;
//             uDeviceID = WAVE_MAPPER;
//         } else {
//             wod.uMappedDeviceID = -1;
//         }
//         wmld->uDeviceID = uDeviceID;
//
//         dwRet = MMDRV_Open(wmld, (uType == MMDRV_WAVEOUT) ? WODM_OPEN : WIDM_OPEN,
//                            (DWORD_PTR)&wod, dwFlags);
//
//         TRACE("dwRet = %s\n", WINMM_ErrorToString(dwRet));
//         if (dwRet != WAVERR_BADFORMAT ||
//             ((dwFlags & (WAVE_MAPPED|WAVE_FORMAT_DIRECT)) != 0) || (uDeviceID == WAVE_MAPPER)) break;
//         /* if we ask for a format which isn't supported by the physical driver,
//          * let's try to map it through the wave mapper (except, if we already tried
//          * or user didn't allow us to use acm codecs or the device is already the mapper)
//          */
//         dwFlags |= WAVE_MAPPED;
//         /* we shall loop only one */
//     }
//
//     if ((dwFlags & WAVE_FORMAT_QUERY) || dwRet != MMSYSERR_NOERROR) {
//         MMDRV_Free(handle, wmld);
//         handle = 0;
//     }
//
//     if (lphndl != NULL) *lphndl = handle;
//     TRACE("=> %s hWave=%p\n", WINMM_ErrorToString(dwRet), handle);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				waveOutGetNumDevs		[WINMM.@]
//  */
// UINT WINAPI waveOutGetNumDevs(void)
// {
//     return MMDRV_GetNum(MMDRV_WAVEOUT);
// }
//
// /**************************************************************************
//  * 				waveOutGetDevCapsA		[WINMM.@]
//  */
// UINT WINAPI waveOutGetDevCapsA(UINT_PTR uDeviceID, LPWAVEOUTCAPSA lpCaps,
// 			       UINT uSize)
// {
//     WAVEOUTCAPSW	wocW;
//     UINT 		ret;
//
//     if (lpCaps == NULL)        return MMSYSERR_INVALPARAM;
//
//     ret = waveOutGetDevCapsW(uDeviceID, &wocW, sizeof(wocW));
//
//     if (ret == MMSYSERR_NOERROR) {
// 	WAVEOUTCAPSA wocA;
// 	wocA.wMid           = wocW.wMid;
// 	wocA.wPid           = wocW.wPid;
// 	wocA.vDriverVersion = wocW.vDriverVersion;
//         WideCharToMultiByte( CP_ACP, 0, wocW.szPname, -1, wocA.szPname,
//                              sizeof(wocA.szPname), NULL, NULL );
// 	wocA.dwFormats      = wocW.dwFormats;
// 	wocA.wChannels      = wocW.wChannels;
// 	wocA.dwSupport      = wocW.dwSupport;
// 	memcpy(lpCaps, &wocA, min(uSize, sizeof(wocA)));
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				waveOutGetDevCapsW		[WINMM.@]
//  */
// UINT WINAPI waveOutGetDevCapsW(UINT_PTR uDeviceID, LPWAVEOUTCAPSW lpCaps,
// 			       UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%lu %p %u)!\n", uDeviceID, lpCaps, uSize);
//
//     if (lpCaps == NULL)	return MMSYSERR_INVALPARAM;
//
//     if (uDeviceID == WAVE_MAPPER)
//     {
//         FIXME("Support WAVE_MAPPER\n");
//         uDeviceID = 0;
//     }
//
//     if ((wmld = MMDRV_Get((HANDLE)uDeviceID, MMDRV_WAVEOUT, TRUE)) == NULL)
//         return MMSYSERR_BADDEVICEID;
//
//     return MMDRV_Message(wmld, WODM_GETDEVCAPS, (DWORD_PTR)lpCaps, uSize);
// }
//
// /**************************************************************************
//  * 				waveOutGetErrorTextA 	[WINMM.@]
//  * 				waveInGetErrorTextA 	[WINMM.@]
//  */
// UINT WINAPI waveOutGetErrorTextA(UINT uError, LPSTR lpText, UINT uSize)
// {
//     UINT	ret;
//
//     if (lpText == NULL) ret = MMSYSERR_INVALPARAM;
//     else if (uSize == 0) ret = MMSYSERR_NOERROR;
//     else
//     {
//         LPWSTR	xstr = HeapAlloc(GetProcessHeap(), 0, uSize * sizeof(WCHAR));
//         if (!xstr) ret = MMSYSERR_NOMEM;
//         else
//         {
//             ret = waveOutGetErrorTextW(uError, xstr, uSize);
//             if (ret == MMSYSERR_NOERROR)
//                 WideCharToMultiByte(CP_ACP, 0, xstr, -1, lpText, uSize, NULL, NULL);
//             HeapFree(GetProcessHeap(), 0, xstr);
//         }
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				waveOutGetErrorTextW 	[WINMM.@]
//  * 				waveInGetErrorTextW 	[WINMM.@]
//  */
// UINT WINAPI waveOutGetErrorTextW(UINT uError, LPWSTR lpText, UINT uSize)
// {
//     UINT        ret = MMSYSERR_BADERRNUM;
//
//     if (lpText == NULL) ret = MMSYSERR_INVALPARAM;
//     else if (uSize == 0) ret = MMSYSERR_NOERROR;
//     else if (
// 	       /* test has been removed because MMSYSERR_BASE is 0, and gcc did emit
// 		* a warning for the test was always true */
// 	       (/*uError >= MMSYSERR_BASE && */ uError <= MMSYSERR_LASTERROR) ||
// 	       (uError >= WAVERR_BASE  && uError <= WAVERR_LASTERROR)) {
// 	if (LoadStringW(hWinMM32Instance,
// 			uError, lpText, uSize) > 0) {
// 	    ret = MMSYSERR_NOERROR;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  *			waveOutOpen			[WINMM.@]
//  * All the args/structs have the same layout as the win16 equivalents
//  */
// MMRESULT WINAPI waveOutOpen(LPHWAVEOUT lphWaveOut, UINT uDeviceID,
//                        LPCWAVEFORMATEX lpFormat, DWORD_PTR dwCallback,
//                        DWORD_PTR dwInstance, DWORD dwFlags)
// {
//     return WAVE_Open((HANDLE*)lphWaveOut, uDeviceID, MMDRV_WAVEOUT, lpFormat,
//                      dwCallback, dwInstance, dwFlags);
// }
//
// /**************************************************************************
//  * 				waveOutClose		[WINMM.@]
//  */
// UINT WINAPI waveOutClose(HWAVEOUT hWaveOut)
// {
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//
//     TRACE("(%p)\n", hWaveOut);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     dwRet = MMDRV_Close(wmld, WODM_CLOSE);
//     if (dwRet != WAVERR_STILLPLAYING)
// 	MMDRV_Free(hWaveOut, wmld);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				waveOutPrepareHeader	[WINMM.@]
//  */
// UINT WINAPI waveOutPrepareHeader(HWAVEOUT hWaveOut,
// 				 WAVEHDR* lpWaveOutHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//     UINT		result;
//
//     TRACE("(%p, %p, %u);\n", hWaveOut, lpWaveOutHdr, uSize);
//
//     if (lpWaveOutHdr == NULL || uSize < sizeof (WAVEHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     if ((result = MMDRV_Message(wmld, WODM_PREPARE, (DWORD_PTR)lpWaveOutHdr,
//                                 uSize)) != MMSYSERR_NOTSUPPORTED)
//         return result;
//
//     if (lpWaveOutHdr->dwFlags & WHDR_INQUEUE)
// 	return WAVERR_STILLPLAYING;
//
//     lpWaveOutHdr->dwFlags |= WHDR_PREPARED;
//     lpWaveOutHdr->dwFlags &= ~WHDR_DONE;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				waveOutUnprepareHeader	[WINMM.@]
//  */
// UINT WINAPI waveOutUnprepareHeader(HWAVEOUT hWaveOut,
// 				   LPWAVEHDR lpWaveOutHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//     UINT		result;
//
//     TRACE("(%p, %p, %u);\n", hWaveOut, lpWaveOutHdr, uSize);
//
//     if (lpWaveOutHdr == NULL || uSize < sizeof (WAVEHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if (!(lpWaveOutHdr->dwFlags & WHDR_PREPARED)) {
// 	return MMSYSERR_NOERROR;
//     }
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     if ((result = MMDRV_Message(wmld, WODM_UNPREPARE, (DWORD_PTR)lpWaveOutHdr,
//                                 uSize)) != MMSYSERR_NOTSUPPORTED)
//         return result;
//
//     if (lpWaveOutHdr->dwFlags & WHDR_INQUEUE)
// 	return WAVERR_STILLPLAYING;
//
//     lpWaveOutHdr->dwFlags &= ~WHDR_PREPARED;
//     lpWaveOutHdr->dwFlags |= WHDR_DONE;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				waveOutWrite		[WINMM.@]
//  */
// UINT WINAPI waveOutWrite(HWAVEOUT hWaveOut, LPWAVEHDR lpWaveOutHdr,
// 			 UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %u);\n", hWaveOut, lpWaveOutHdr, uSize);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WODM_WRITE, (DWORD_PTR)lpWaveOutHdr, uSize);
// }
//
// /**************************************************************************
//  * 				waveOutBreakLoop	[WINMM.@]
//  */
// UINT WINAPI waveOutBreakLoop(HWAVEOUT hWaveOut)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveOut);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_BREAKLOOP, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutPause		[WINMM.@]
//  */
// UINT WINAPI waveOutPause(HWAVEOUT hWaveOut)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveOut);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_PAUSE, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutReset		[WINMM.@]
//  */
// UINT WINAPI waveOutReset(HWAVEOUT hWaveOut)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveOut);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_RESET, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutRestart		[WINMM.@]
//  */
// UINT WINAPI waveOutRestart(HWAVEOUT hWaveOut)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveOut);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_RESTART, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutGetPosition	[WINMM.@]
//  */
// UINT WINAPI waveOutGetPosition(HWAVEOUT hWaveOut, LPMMTIME lpTime,
// 			       UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %u);\n", hWaveOut, lpTime, uSize);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WODM_GETPOS, (DWORD_PTR)lpTime, uSize);
// }
//
// /**************************************************************************
//  * 				waveOutGetPitch		[WINMM.@]
//  */
// UINT WINAPI waveOutGetPitch(HWAVEOUT hWaveOut, LPDWORD lpdw)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p);\n", hWaveOut, lpdw);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_GETPITCH, (DWORD_PTR)lpdw, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutSetPitch		[WINMM.@]
//  */
// UINT WINAPI waveOutSetPitch(HWAVEOUT hWaveOut, DWORD dw)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %08x);\n", hWaveOut, dw);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_SETPITCH, dw, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutGetPlaybackRate	[WINMM.@]
//  */
// UINT WINAPI waveOutGetPlaybackRate(HWAVEOUT hWaveOut, LPDWORD lpdw)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p);\n", hWaveOut, lpdw);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_GETPLAYBACKRATE, (DWORD_PTR)lpdw, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutSetPlaybackRate	[WINMM.@]
//  */
// UINT WINAPI waveOutSetPlaybackRate(HWAVEOUT hWaveOut, DWORD dw)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %08x);\n", hWaveOut, dw);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//     return MMDRV_Message(wmld, WODM_SETPLAYBACKRATE, dw, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutGetVolume	[WINMM.@]
//  */
// UINT WINAPI waveOutGetVolume(HWAVEOUT hWaveOut, LPDWORD lpdw)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p);\n", hWaveOut, lpdw);
//
//     if (lpdw == NULL) {
//         WARN("invalid parameter\n");
//         return MMSYSERR_INVALPARAM;
//     }
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, TRUE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WODM_GETVOLUME, (DWORD_PTR)lpdw, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutSetVolume	[WINMM.@]
//  */
// UINT WINAPI waveOutSetVolume(HWAVEOUT hWaveOut, DWORD dw)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %08x);\n", hWaveOut, dw);
//
//      if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, TRUE)) == NULL)
//         return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WODM_SETVOLUME, dw, 0L);
// }
//
// /**************************************************************************
//  * 				waveOutGetID		[WINMM.@]
//  */
// UINT WINAPI waveOutGetID(HWAVEOUT hWaveOut, UINT* lpuDeviceID)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p);\n", hWaveOut, lpuDeviceID);
//
//     if (lpuDeviceID == NULL) return MMSYSERR_INVALHANDLE;
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     *lpuDeviceID = wmld->uDeviceID;
//     return 0;
// }
//
// /**************************************************************************
//  * 				waveOutMessage 		[WINMM.@]
//  */
// UINT WINAPI waveOutMessage(HWAVEOUT hWaveOut, UINT uMessage,
//                            DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %u, %ld, %ld)\n", hWaveOut, uMessage, dwParam1, dwParam2);
//
//     if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, FALSE)) == NULL) {
// 	if ((wmld = MMDRV_Get(hWaveOut, MMDRV_WAVEOUT, TRUE)) != NULL) {
// 	    return MMDRV_PhysicalFeatures(wmld, uMessage, dwParam1, dwParam2);
// 	}
//         WARN("invalid handle\n");
// 	return MMSYSERR_INVALHANDLE;
//     }
//
//     /* from M$ KB */
//     if (uMessage < DRVM_IOCTL || (uMessage >= DRVM_IOCTL_LAST && uMessage < DRVM_MAPPER)) {
//         WARN("invalid parameter\n");
// 	return MMSYSERR_INVALPARAM;
//     }
//
//     return MMDRV_Message(wmld, uMessage, dwParam1, dwParam2);
// }
//
// /**************************************************************************
//  * 				waveInGetNumDevs 		[WINMM.@]
//  */
// UINT WINAPI waveInGetNumDevs(void)
// {
//     return MMDRV_GetNum(MMDRV_WAVEIN);
// }
//
// /**************************************************************************
//  * 				waveInGetDevCapsW 		[WINMM.@]
//  */
// UINT WINAPI waveInGetDevCapsW(UINT_PTR uDeviceID, LPWAVEINCAPSW lpCaps, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%lu %p %u)!\n", uDeviceID, lpCaps, uSize);
//
//     if (lpCaps == NULL)	return MMSYSERR_INVALPARAM;
//
//     if (uDeviceID == WAVE_MAPPER)
//     {
//         FIXME("Support WAVE_MAPPER\n");
//         uDeviceID = 0;
//     }
//
//
//     if ((wmld = MMDRV_Get((HANDLE)uDeviceID, MMDRV_WAVEIN, TRUE)) == NULL)
// 	return MMSYSERR_BADDEVICEID;
//
//     return MMDRV_Message(wmld, WIDM_GETDEVCAPS, (DWORD_PTR)lpCaps, uSize);
// }
//
// /**************************************************************************
//  * 				waveInGetDevCapsA 		[WINMM.@]
//  */
// UINT WINAPI waveInGetDevCapsA(UINT_PTR uDeviceID, LPWAVEINCAPSA lpCaps, UINT uSize)
// {
//     WAVEINCAPSW		wicW;
//     UINT		ret;
//
//     if (lpCaps == NULL)	return MMSYSERR_INVALPARAM;
//
//     ret = waveInGetDevCapsW(uDeviceID, &wicW, sizeof(wicW));
//
//     if (ret == MMSYSERR_NOERROR) {
// 	WAVEINCAPSA wicA;
// 	wicA.wMid           = wicW.wMid;
// 	wicA.wPid           = wicW.wPid;
// 	wicA.vDriverVersion = wicW.vDriverVersion;
//         WideCharToMultiByte( CP_ACP, 0, wicW.szPname, -1, wicA.szPname,
//                              sizeof(wicA.szPname), NULL, NULL );
// 	wicA.dwFormats      = wicW.dwFormats;
// 	wicA.wChannels      = wicW.wChannels;
// 	memcpy(lpCaps, &wicA, min(uSize, sizeof(wicA)));
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				waveInOpen			[WINMM.@]
//  */
// MMRESULT WINAPI waveInOpen(HWAVEIN* lphWaveIn, UINT uDeviceID,
//                            LPCWAVEFORMATEX lpFormat, DWORD_PTR dwCallback,
//                            DWORD_PTR dwInstance, DWORD dwFlags)
// {
//     return WAVE_Open((HANDLE*)lphWaveIn, uDeviceID, MMDRV_WAVEIN, lpFormat,
//                      dwCallback, dwInstance, dwFlags);
// }
//
// /**************************************************************************
//  * 				waveInClose			[WINMM.@]
//  */
// UINT WINAPI waveInClose(HWAVEIN hWaveIn)
// {
//     LPWINE_MLD		wmld;
//     DWORD		dwRet;
//
//     TRACE("(%p)\n", hWaveIn);
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     dwRet = MMDRV_Message(wmld, WIDM_CLOSE, 0L, 0L);
//     if (dwRet != WAVERR_STILLPLAYING)
// 	MMDRV_Free(hWaveIn, wmld);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				waveInPrepareHeader		[WINMM.@]
//  */
// UINT WINAPI waveInPrepareHeader(HWAVEIN hWaveIn, WAVEHDR* lpWaveInHdr,
// 				UINT uSize)
// {
//     LPWINE_MLD		wmld;
//     UINT                result;
//
//     TRACE("(%p, %p, %u);\n", hWaveIn, lpWaveInHdr, uSize);
//
//     if (lpWaveInHdr == NULL || uSize < sizeof (WAVEHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     if ((result = MMDRV_Message(wmld, WIDM_PREPARE, (DWORD_PTR)lpWaveInHdr,
//                                 uSize)) != MMSYSERR_NOTSUPPORTED)
//         return result;
//
//     if (lpWaveInHdr->dwFlags & WHDR_INQUEUE)
//         return WAVERR_STILLPLAYING;
//
//     lpWaveInHdr->dwFlags |= WHDR_PREPARED;
//     lpWaveInHdr->dwFlags &= ~WHDR_DONE;
//     lpWaveInHdr->dwBytesRecorded = 0;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				waveInUnprepareHeader	[WINMM.@]
//  */
// UINT WINAPI waveInUnprepareHeader(HWAVEIN hWaveIn, WAVEHDR* lpWaveInHdr,
// 				  UINT uSize)
// {
//     LPWINE_MLD		wmld;
//     UINT                result;
//
//     TRACE("(%p, %p, %u);\n", hWaveIn, lpWaveInHdr, uSize);
//
//     if (lpWaveInHdr == NULL || uSize < sizeof (WAVEHDR))
// 	return MMSYSERR_INVALPARAM;
//
//     if (!(lpWaveInHdr->dwFlags & WHDR_PREPARED))
// 	return MMSYSERR_NOERROR;
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     if ((result = MMDRV_Message(wmld, WIDM_UNPREPARE, (DWORD_PTR)lpWaveInHdr,
//                                 uSize)) != MMSYSERR_NOTSUPPORTED)
//         return result;
//
//     if (lpWaveInHdr->dwFlags & WHDR_INQUEUE)
//         return WAVERR_STILLPLAYING;
//
//     lpWaveInHdr->dwFlags &= ~WHDR_PREPARED;
//     lpWaveInHdr->dwFlags |= WHDR_DONE;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				waveInAddBuffer		[WINMM.@]
//  */
// UINT WINAPI waveInAddBuffer(HWAVEIN hWaveIn,
// 			    WAVEHDR* lpWaveInHdr, UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %u);\n", hWaveIn, lpWaveInHdr, uSize);
//
//     if (lpWaveInHdr == NULL) return MMSYSERR_INVALPARAM;
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WIDM_ADDBUFFER, (DWORD_PTR)lpWaveInHdr, uSize);
// }
//
// /**************************************************************************
//  * 				waveInReset		[WINMM.@]
//  */
// UINT WINAPI waveInReset(HWAVEIN hWaveIn)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveIn);
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WIDM_RESET, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveInStart		[WINMM.@]
//  */
// UINT WINAPI waveInStart(HWAVEIN hWaveIn)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveIn);
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WIDM_START, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveInStop		[WINMM.@]
//  */
// UINT WINAPI waveInStop(HWAVEIN hWaveIn)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p);\n", hWaveIn);
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld,WIDM_STOP, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				waveInGetPosition	[WINMM.@]
//  */
// UINT WINAPI waveInGetPosition(HWAVEIN hWaveIn, LPMMTIME lpTime,
// 			      UINT uSize)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p, %u);\n", hWaveIn, lpTime, uSize);
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMDRV_Message(wmld, WIDM_GETPOS, (DWORD_PTR)lpTime, uSize);
// }
//
// /**************************************************************************
//  * 				waveInGetID			[WINMM.@]
//  */
// UINT WINAPI waveInGetID(HWAVEIN hWaveIn, UINT* lpuDeviceID)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %p);\n", hWaveIn, lpuDeviceID);
//
//     if (lpuDeviceID == NULL) return MMSYSERR_INVALHANDLE;
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     *lpuDeviceID = wmld->uDeviceID;
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				waveInMessage 		[WINMM.@]
//  */
// UINT WINAPI waveInMessage(HWAVEIN hWaveIn, UINT uMessage,
//                           DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     LPWINE_MLD		wmld;
//
//     TRACE("(%p, %u, %ld, %ld)\n", hWaveIn, uMessage, dwParam1, dwParam2);
//
//     if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, FALSE)) == NULL) {
// 	if ((wmld = MMDRV_Get(hWaveIn, MMDRV_WAVEIN, TRUE)) != NULL) {
// 	    return MMDRV_PhysicalFeatures(wmld, uMessage, dwParam1, dwParam2);
// 	}
// 	return MMSYSERR_INVALHANDLE;
//     }
//
//     /* from M$ KB */
//     if (uMessage < DRVM_IOCTL || (uMessage >= DRVM_IOCTL_LAST && uMessage < DRVM_MAPPER))
// 	return MMSYSERR_INVALPARAM;
//
//
//     return MMDRV_Message(wmld, uMessage, dwParam1, dwParam2);
// }
//
// struct mm_starter
// {
//     LPTASKCALLBACK      cb;
//     DWORD               client;
//     HANDLE              event;
// };
//
// static DWORD WINAPI mmTaskRun(void* pmt)
// {
//     struct mm_starter mms;
//
//     memcpy(&mms, pmt, sizeof(struct mm_starter));
//     HeapFree(GetProcessHeap(), 0, pmt);
//     mms.cb(mms.client);
//     if (mms.event) SetEvent(mms.event);
//     return 0;
// }
//
// /******************************************************************
//  *		mmTaskCreate (WINMM.@)
//  */
// UINT     WINAPI mmTaskCreate(LPTASKCALLBACK cb, HANDLE* ph, DWORD_PTR client)
// {
//     HANDLE               hThread;
//     HANDLE               hEvent = 0;
//     struct mm_starter   *mms;
//
//     mms = HeapAlloc(GetProcessHeap(), 0, sizeof(struct mm_starter));
//     if (mms == NULL) return TASKERR_OUTOFMEMORY;
//
//     mms->cb = cb;
//     mms->client = client;
//     if (ph) hEvent = CreateEventW(NULL, FALSE, FALSE, NULL);
//     mms->event = hEvent;
//
//     hThread = CreateThread(0, 0, mmTaskRun, mms, 0, NULL);
//     if (!hThread) {
//         HeapFree(GetProcessHeap(), 0, mms);
//         if (hEvent) CloseHandle(hEvent);
//         return TASKERR_OUTOFMEMORY;
//     }
//     SetThreadPriority(hThread, THREAD_PRIORITY_TIME_CRITICAL);
//     if (ph) *ph = hEvent;
//     CloseHandle(hThread);
//     return 0;
// }
//
// /******************************************************************
//  *		mmTaskBlock (WINMM.@)
//  */
// VOID     WINAPI mmTaskBlock(DWORD tid)
// {
//     MSG		msg;
//
//     do
//     {
// 	GetMessageA(&msg, 0, 0, 0);
// 	if (msg.hwnd) DispatchMessageA(&msg);
//     } while (msg.message != WM_USER);
// }
//
// /******************************************************************
//  *		mmTaskSignal (WINMM.@)
//  */
// BOOL     WINAPI mmTaskSignal(DWORD tid)
// {
//     return PostThreadMessageW(tid, WM_USER, 0, 0);
// }
//
// /******************************************************************
//  *		mmTaskYield (WINMM.@)
//  */
// VOID     WINAPI mmTaskYield(VOID) {}
//
// /******************************************************************
//  *		mmGetCurrentTask (WINMM.@)
//  */
// DWORD    WINAPI mmGetCurrentTask(VOID)
// {
//     return GetCurrentThreadId();
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
