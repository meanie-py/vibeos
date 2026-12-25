//! mediabtns.cpp — CMultimediaBackend, the WinMM mixer behind the volume keys
//! (APPCOMMAND_VOLUME_MUTE/DOWN/UP reaching CTaskSwitchWnd::HandleAppCommand).
//!
//! Hand port of upstream's one non-virtual class. It is a POD member of the
//! HeapAlloc'd CTaskSwitchWnd, so construction and destruction are explicit
//! `_ctor`/`_dtor` calls in the C++ member order, like CHardErrorThread's.
//!
//! winmm is bound late (LoadLibraryW + GetProcAddress), as the C does, so
//! explorer still starts on a media without winmm.dll.
//!
//! DIVERGES from the C, each where the C reads memory it never wrote:
//! - `m_hWinMM` has no initializer in the C, so a failed LoadLibraryW leaves it
//!   garbage and Initialize() then calls never-assigned function pointers.
//!   Here the binding is an Option and every entry point checks it.
//! - Initialize() returning early leaves the C's control IDs and channel count
//!   stale or uninitialised, and AdjustVolume then writes through a NULL
//!   `m_pdwChannelSteps`. Here Mute/AdjustVolume act only on controls that
//!   Initialize actually found.
//! - `m_pdwChannelSteps` comes from a non-zeroing HeapAlloc, and CalculateSteps
//!   keeps it "unchanged" when every channel is at minimum. So the first
//!   VOLUME_UP from silence adds garbage, which the overflow guard clamps to
//!   full volume. Here each step starts at the loudest-channel step.
//! - The C's `dwWaveOutDeviceID` is read uninitialised when waveOutMessage
//!   fails. Here it starts at -1, which is the C's own "no preferred device"
//!   fallback to device 0.
//! - GetCurrentVolume leaks its buffer when mixerGetControlDetailsW fails.
//! - Mute toggles an uninitialised value when the get fails. Here it only sets
//!   what it read.
//! - The VOLUME_DOWN guard clamps at 0, not at dwMinimum. The VOLUME_UP guard
//!   measures headroom against dwMaximum. DOWN now does the same against
//!   dwMinimum, so a range with a nonzero floor cannot go below it.

use core::ffi::c_void;
use core::fmt::Write;
use core::mem::{size_of, transmute};
use core::ptr::{null_mut, write};
use winsrv_sys::w;
use winsrv_sys::winsrv::*;

// --- mmsystem.h / mmddk.h --------------------------------------------------

type MMRESULT = UINT;
type HMIXER = HANDLE;
type HMIXEROBJ = HANDLE;
type HWAVEOUT = HANDLE;

const MMSYSERR_NOERROR: MMRESULT = 0;
const MMSYSERR_NODRIVER: MMRESULT = 6;
const MMSYSERR_NOMEM: MMRESULT = 7;
const MAXERRORLENGTH: usize = 256;
const WAVE_MAPPER: UINT = UINT::MAX;
const DRVM_MAPPER_PREFERRED_GET: UINT = 0x2000 + 21;
const MIXER_OBJECTF_MIXER: DWORD = 0;
const MIXER_OBJECTF_HMIXER: DWORD = 0x8000_0000;
const MIXER_OBJECTF_WAVEOUT: DWORD = 0x1000_0000;
const MIXER_GETLINEINFOF_COMPONENTTYPE: DWORD = 3;
const MIXER_GETLINECONTROLSF_ONEBYTYPE: DWORD = 2;
const MIXER_GETCONTROLDETAILSF_VALUE: DWORD = 0;
const MIXER_SETCONTROLDETAILSF_VALUE: DWORD = 0;
const MIXERLINE_COMPONENTTYPE_DST_SPEAKERS: DWORD = 4;
// CLASS_SWITCH|SC_SWITCH_BOOLEAN|UNITS_BOOLEAN, +2
const MIXERCONTROL_CONTROLTYPE_MUTE: DWORD = 0x2001_0000 + 2;
// CLASS_FADER|UNITS_UNSIGNED, +1
const MIXERCONTROL_CONTROLTYPE_VOLUME: DWORD = 0x5003_0000 + 1;

const APPCOMMAND_VOLUME_DOWN: UINT = 9;
const APPCOMMAND_VOLUME_UP: UINT = 10;

/// mediabtns.h
const VOLUME_STEPS_COUNT: DWORD = 25;

// mmsystem.h wraps every struct in `#pragma pack(push,1)`, and winmm.c
// rejects any `cbStruct != sizeof(...)`. So these are packed, and the sizes
// below are what clang reports for the real header on each target.
#[repr(C, packed)]
struct MIXERLINEW_Target {
    dwType: DWORD,
    dwDeviceID: DWORD,
    wMid: WORD,
    wPid: WORD,
    vDriverVersion: UINT,
    szPname: [WCHAR; 32],
}
#[repr(C, packed)]
struct MIXERLINEW {
    cbStruct: DWORD,
    dwDestination: DWORD,
    dwSource: DWORD,
    dwLineID: DWORD,
    fdwLine: DWORD,
    dwUser: DWORD_PTR,
    dwComponentType: DWORD,
    cChannels: DWORD,
    cConnections: DWORD,
    cControls: DWORD,
    szShortName: [WCHAR; 16],
    szName: [WCHAR; 64],
    Target: MIXERLINEW_Target,
}
#[repr(C, packed)]
struct MIXERCONTROLW {
    cbStruct: DWORD,
    dwControlID: DWORD,
    dwControlType: DWORD,
    fdwControl: DWORD,
    cMultipleItems: DWORD,
    szShortName: [WCHAR; 16],
    szName: [WCHAR; 64],
    /// union Bounds: [0]/[1] are dwMinimum/dwMaximum.
    Bounds: [DWORD; 6],
    Metrics: [DWORD; 6],
}
#[repr(C, packed)]
struct MIXERLINECONTROLSW {
    cbStruct: DWORD,
    dwLineID: DWORD,
    /// union { dwControlID; dwControlType; }
    dwControlType: DWORD,
    cControls: DWORD,
    cbmxctrl: DWORD,
    pamxctrl: *mut MIXERCONTROLW,
}
#[repr(C, packed)]
struct MIXERCONTROLDETAILS {
    cbStruct: DWORD,
    dwControlID: DWORD,
    cChannels: DWORD,
    /// union { HWND hwndOwner; DWORD cMultipleItems; }
    cMultipleItems: HWND,
    cbDetails: DWORD,
    paDetails: *mut c_void,
}

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(size_of::<MIXERLINEW>() == 280);
    assert!(size_of::<MIXERLINECONTROLSW>() == 24);
    assert!(size_of::<MIXERCONTROLDETAILS>() == 24);
};
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<MIXERLINEW>() == 284);
    assert!(size_of::<MIXERLINECONTROLSW>() == 28);
    assert!(size_of::<MIXERCONTROLDETAILS>() == 32);
};
const _: () = assert!(size_of::<MIXERCONTROLW>() == 228);

type pmxControlDetails = unsafe extern "system" fn(HMIXEROBJ, *mut MIXERCONTROLDETAILS, DWORD) -> MMRESULT;
type pmxGetID = unsafe extern "system" fn(HMIXEROBJ, *mut UINT, DWORD) -> MMRESULT;
type pmxLine = unsafe extern "system" fn(HMIXEROBJ, *mut MIXERLINEW, DWORD) -> MMRESULT;
type pmxLineControls = unsafe extern "system" fn(HMIXEROBJ, *mut MIXERLINECONTROLSW, DWORD) -> MMRESULT;
type pmxOpen = unsafe extern "system" fn(*mut HMIXER, UINT, DWORD_PTR, DWORD_PTR, DWORD) -> MMRESULT;
type pmxClose = unsafe extern "system" fn(HMIXER) -> MMRESULT;
type pwoGetErrText = unsafe extern "system" fn(MMRESULT, *mut WCHAR, UINT) -> MMRESULT;
type pwoGetNumDevs = unsafe extern "system" fn() -> UINT;
type pwoMessage = unsafe extern "system" fn(HWAVEOUT, UINT, DWORD_PTR, DWORD_PTR) -> MMRESULT;

/// The ten winmm entry points, all resolved or none (the C's
/// `bFailedGetProcAddress`).
#[derive(Clone, Copy)]
struct WinMM {
    mixerSetControlDetails: pmxControlDetails,
    mixerGetControlDetailsW: pmxControlDetails,
    mixerGetID: pmxGetID,
    mixerGetLineInfoW: pmxLine,
    mixerGetLineControlsW: pmxLineControls,
    mixerOpen: pmxOpen,
    mixerClose: pmxClose,
    waveOutGetErrorTextW: pwoGetErrText,
    waveOutGetNumDevs: pwoGetNumDevs,
    waveOutMessage: pwoMessage,
}

// --- ERR/WARN/TRACE ------------------------------------------------------------
// The debug channels are macros, never no-op fns. ERR is on by default;
// WARN and TRACE are off by default: they emit nothing but still type-check.

struct DbgBuf {
    buf: [u8; 320],
    len: usize,
}
impl Write for DbgBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        // Keep one byte for the NUL; truncate rather than fail.
        let room = self.buf.len() - 1 - self.len;
        let n = s.len().min(room);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

macro_rules! ERR {
    ($($arg:tt)*) => {{
        let mut b = DbgBuf { buf: [0; 320], len: 0 };
        let _ = write!(b, "err:(explorer:mediabtns) ");
        let _ = write!(b, $($arg)*);
        b.buf[b.len] = 0;
        OutputDebugStringA(b.buf.as_ptr() as *const i8);
    }};
}
macro_rules! WARN {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
macro_rules! TRACE {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}

/// `ceil` for the non-negative products CalculateSteps forms. `no_std` has no
/// f32::ceil, and these values are far inside u32.
#[inline]
fn ceil_nonneg(x: f32) -> DWORD {
    let t = x as DWORD;
    if (t as f32) < x {
        t + 1
    } else {
        t
    }
}

pub struct CMultimediaBackend {
    winmm: Option<WinMM>,
    m_hWinMM: HMODULE,
    pub m_hMixer: HMIXER,
    m_dwMasterMuteControlID: DWORD,
    m_bMasterMuteFound: bool,
    m_dwMasterVolumeID: DWORD,
    m_dwMasterChannels: DWORD,
    m_dwMinimum: DWORD,
    m_dwMaximum: DWORD,
    /// Non-null only once Initialize found the volume control. It doubles as
    /// "volume is configured".
    m_pdwChannelSteps: *mut DWORD,
}

/// CMultimediaBackend::CMultimediaBackend
pub unsafe fn CMultimediaBackend_ctor(this: *mut CMultimediaBackend) {
    write(
        this,
        CMultimediaBackend {
            winmm: None,
            m_hWinMM: null_mut(),
            m_hMixer: null_mut(),
            m_dwMasterMuteControlID: 0,
            m_bMasterMuteFound: false,
            m_dwMasterVolumeID: 0,
            m_dwMasterChannels: 0,
            m_dwMinimum: 0,
            m_dwMaximum: 0,
            m_pdwChannelSteps: null_mut(),
        },
    );

    let hWinMM = LoadLibraryW(w!("winmm.dll").as_ptr());
    if hWinMM.is_null() {
        return;
    }

    macro_rules! WINMM_PROC {
        ($name:literal) => {
            GetProcAddress(hWinMM, concat!($name, "\0").as_ptr() as *const i8)
        };
    }
    // FARPROC is Option<fn>, so transmuting it to Option<typed fn> keeps NULL
    // as None.
    macro_rules! bind {
        ($name:literal, $ty:ty) => {
            transmute::<FARPROC, Option<$ty>>(WINMM_PROC!($name))
        };
    }
    let bound = (|| {
        Some(WinMM {
            mixerOpen: bind!("mixerOpen", pmxOpen)?,
            mixerClose: bind!("mixerClose", pmxClose)?,
            mixerSetControlDetails: bind!("mixerSetControlDetails", pmxControlDetails)?,
            mixerGetControlDetailsW: bind!("mixerGetControlDetailsW", pmxControlDetails)?,
            mixerGetID: bind!("mixerGetID", pmxGetID)?,
            mixerGetLineInfoW: bind!("mixerGetLineInfoW", pmxLine)?,
            mixerGetLineControlsW: bind!("mixerGetLineControlsW", pmxLineControls)?,
            waveOutGetErrorTextW: bind!("waveOutGetErrorTextW", pwoGetErrText)?,
            waveOutGetNumDevs: bind!("waveOutGetNumDevs", pwoGetNumDevs)?,
            waveOutMessage: bind!("waveOutMessage", pwoMessage)?,
        })
    })();

    match bound {
        Some(f) => {
            (*this).winmm = Some(f);
            (*this).m_hWinMM = hWinMM;
        }
        None => {
            ERR!("CMultimediaBackend::ctor: One or more entry points to WinMM functions not found\n");
            FreeLibrary(hWinMM);
        }
    }
}

/// CMultimediaBackend::~CMultimediaBackend
pub unsafe fn CMultimediaBackend_dtor(this: *mut CMultimediaBackend) {
    let t = &mut *this;
    if let Some(f) = t.winmm {
        if !t.m_hMixer.is_null() {
            (f.mixerClose)(t.m_hMixer);
        }
    }
    t.m_hMixer = null_mut();
    free_steps(t);
    if !t.m_hWinMM.is_null() {
        FreeLibrary(t.m_hWinMM);
    }
    t.m_hWinMM = null_mut();
    t.winmm = None;
}

unsafe fn free_steps(t: &mut CMultimediaBackend) {
    if !t.m_pdwChannelSteps.is_null() {
        HeapFree(explorer_sys::globals::hProcessHeap, 0, t.m_pdwChannelSteps as *mut c_void);
    }
    t.m_pdwChannelSteps = null_mut();
}

/// CMultimediaBackend::LogError
unsafe fn LogError(f: &WinMM, pszFunctionName: &str, pszMessage: &str, mmres: MMRESULT) {
    let mut text = [0u16; MAXERRORLENGTH];
    (f.waveOutGetErrorTextW)(mmres, text.as_mut_ptr(), MAXERRORLENGTH as UINT);
    let mut b = DbgBuf { buf: [0; 320], len: 0 };
    let _ = write!(b, "err:(explorer:mediabtns) CMultimediaBackend::{pszFunctionName}: {pszMessage}: {mmres} (");
    for &c in text.iter().take_while(|&&c| c != 0) {
        let _ = b.write_char(char::from_u32(c as u32).filter(|c| c.is_ascii()).unwrap_or('?'));
    }
    let _ = b.write_str(")\n");
    b.buf[b.len] = 0;
    OutputDebugStringA(b.buf.as_ptr() as *const i8);
}

/// CMultimediaBackend::Initialize — (re)open the mixer of the preferred
/// waveOut device and find its master speaker Mute and Volume controls. Also
/// re-run on every `winmm_devicechange`.
pub unsafe fn Initialize(this: *mut CMultimediaBackend) {
    let t = &mut *this;
    let Some(f) = t.winmm else {
        WARN!("CMultimediaBackend::Initialize: WinMM functions unavailable\n");
        return;
    };

    if !t.m_hMixer.is_null() {
        (f.mixerClose)(t.m_hMixer);
    }
    t.m_hMixer = null_mut();
    free_steps(t);
    t.m_bMasterMuteFound = false;
    t.m_dwMasterChannels = 0;

    if (f.waveOutGetNumDevs)() == 0 {
        ERR!("CMultimediaBackend::Initialize: No waveform-audio output devices detected\n");
        return;
    }

    let mut dwWaveOutDeviceID: DWORD = DWORD::MAX;
    let mut dw2: DWORD = 0;
    let mut mmres = (f.waveOutMessage)(
        WAVE_MAPPER as usize as HWAVEOUT,
        DRVM_MAPPER_PREFERRED_GET,
        &mut dwWaveOutDeviceID as *mut DWORD as DWORD_PTR,
        &mut dw2 as *mut DWORD as DWORD_PTR,
    );
    if mmres != MMSYSERR_NOERROR {
        LogError(&f, "Initialize", "waveOutMessage failed", mmres);
    }

    if dwWaveOutDeviceID == DWORD::MAX {
        TRACE!("no default output device was assigned, falling back to the first device\n");
        dwWaveOutDeviceID = 0;
    }

    let mut mxID: UINT = 0;
    mmres = (f.mixerGetID)(dwWaveOutDeviceID as usize as HMIXEROBJ, &mut mxID, MIXER_OBJECTF_WAVEOUT);
    if mmres != MMSYSERR_NOERROR {
        LogError(&f, "Initialize", "mixerGetID failed", mmres);
        if mmres == MMSYSERR_NODRIVER {
            ERR!("    Not providing fallback to the first mixer device.\n");
            return;
        }
        mxID = 0;
    }

    mmres = (f.mixerOpen)(&mut t.m_hMixer, mxID, 0, 0, MIXER_OBJECTF_MIXER);
    if mmres != MMSYSERR_NOERROR {
        t.m_hMixer = null_mut();
        LogError(&f, "Initialize", "mixerOpen failed", mmres);
        return;
    }

    let mut mxln: MIXERLINEW = core::mem::zeroed();
    mxln.cbStruct = size_of::<MIXERLINEW>() as DWORD;
    mxln.dwComponentType = MIXERLINE_COMPONENTTYPE_DST_SPEAKERS;
    mmres = (f.mixerGetLineInfoW)(
        t.m_hMixer,
        &mut mxln,
        MIXER_OBJECTF_HMIXER | MIXER_GETLINEINFOF_COMPONENTTYPE,
    );
    if mmres != MMSYSERR_NOERROR {
        LogError(&f, "Initialize", "mixerGetLineInfoW failed", mmres);
        return;
    }

    let channels = mxln.cChannels;

    let mut mxc: MIXERCONTROLW = core::mem::zeroed();
    let mut mxlctrl = MIXERLINECONTROLSW {
        cbStruct: size_of::<MIXERLINECONTROLSW>() as DWORD,
        dwLineID: mxln.dwLineID,
        dwControlType: MIXERCONTROL_CONTROLTYPE_MUTE,
        cControls: 1,
        cbmxctrl: size_of::<MIXERCONTROLW>() as DWORD,
        pamxctrl: &mut mxc,
    };
    mmres = (f.mixerGetLineControlsW)(
        t.m_hMixer,
        &mut mxlctrl,
        MIXER_OBJECTF_HMIXER | MIXER_GETLINECONTROLSF_ONEBYTYPE,
    );
    if mmres != MMSYSERR_NOERROR {
        LogError(&f, "Initialize", "mixerGetLineControlsW failed retrieving Master Mute control", mmres);
        return;
    }
    t.m_dwMasterMuteControlID = mxc.dwControlID;
    t.m_bMasterMuteFound = true;

    mxlctrl.dwControlType = MIXERCONTROL_CONTROLTYPE_VOLUME;
    mmres = (f.mixerGetLineControlsW)(
        t.m_hMixer,
        &mut mxlctrl,
        MIXER_OBJECTF_HMIXER | MIXER_GETLINECONTROLSF_ONEBYTYPE,
    );
    if mmres != MMSYSERR_NOERROR {
        LogError(&f, "Initialize", "mixerGetLineControlsW failed retrieving Master Volume control", mmres);
        return;
    }

    t.m_dwMasterVolumeID = mxc.dwControlID;
    let bounds = mxc.Bounds;
    t.m_dwMinimum = bounds[0];
    t.m_dwMaximum = bounds[1];
    if channels == 0 {
        ERR!("CMultimediaBackend::Initialize: Master Volume has no channels\n");
        return;
    }

    let steps = HeapAlloc(
        explorer_sys::globals::hProcessHeap,
        0,
        (channels as usize * size_of::<DWORD>()) as SIZE_T,
    ) as *mut DWORD;
    if steps.is_null() {
        ERR!("CMultimediaBackend::Initialize: HeapAlloc failed for {} channel steps\n", channels);
        return;
    }
    let full = t.m_dwMaximum.wrapping_sub(t.m_dwMinimum) / VOLUME_STEPS_COUNT;
    for i in 0..channels as usize {
        *steps.add(i) = full;
    }
    t.m_dwMasterChannels = channels;
    t.m_pdwChannelSteps = steps;

    TRACE!("CMultimediaBackend::Initialize: Master controls configured successfully\n");
}

/// CMultimediaBackend::Mute — toggle the master mute.
pub unsafe fn Mute(this: *mut CMultimediaBackend) -> bool {
    let t = &mut *this;
    let Some(f) = t.winmm else {
        WARN!("CMultimediaBackend::Mute: WinMM functions unavailable; cannot (un)mute sound\n");
        return false;
    };
    if !t.m_bMasterMuteFound {
        // The C still answers TRUE here (handled), its mixer calls failing on
        // a NULL/invalid control.
        return true;
    }

    let mut fValue: LONG = 0;
    let mut mxcd = MIXERCONTROLDETAILS {
        cbStruct: size_of::<MIXERCONTROLDETAILS>() as DWORD,
        dwControlID: t.m_dwMasterMuteControlID,
        cChannels: 1,
        cMultipleItems: null_mut(),
        cbDetails: size_of::<LONG>() as DWORD,
        paDetails: &mut fValue as *mut LONG as *mut c_void,
    };

    let mmres = (f.mixerGetControlDetailsW)(
        t.m_hMixer,
        &mut mxcd,
        MIXER_OBJECTF_HMIXER | MIXER_GETCONTROLDETAILSF_VALUE,
    );
    if mmres != MMSYSERR_NOERROR {
        LogError(&f, "Mute", "mixerGetControlDetailsW failed reading Master Mute", mmres);
        return true;
    }
    // Through the pointer the mixer holds; a direct write to the local would
    // invalidate it.
    let p = mxcd.paDetails as *mut LONG;
    *p = (*p == 0) as LONG;
    (f.mixerSetControlDetails)(t.m_hMixer, &mut mxcd, MIXER_OBJECTF_HMIXER | MIXER_SETCONTROLDETAILSF_VALUE);
    true
}

/// CMultimediaBackend::AdjustVolume — one VOLUME_STEPS_COUNT-th of the range
/// up or down. Channels keep their balance: each moves in proportion to the
/// loudest one.
pub unsafe fn AdjustVolume(this: *mut CMultimediaBackend, direction: UINT, hProcessHeap: HANDLE) -> bool {
    let t = &mut *this;
    let Some(f) = t.winmm else {
        WARN!("CMultimediaBackend: WinMM functions unavailable; cannot change volume\n");
        return false;
    };
    if t.m_pdwChannelSteps.is_null() {
        // Initialize never found the volume control. The C goes on with stale
        // or uninitialised state and fails in the mixer (or writes through
        // NULL steps); GetCurrentVolume failing gives the same FALSE.
        return false;
    }

    let mut mxcd = MIXERCONTROLDETAILS {
        cbStruct: size_of::<MIXERCONTROLDETAILS>() as DWORD,
        dwControlID: 0,
        cChannels: 0,
        cMultipleItems: null_mut(),
        cbDetails: 0,
        paDetails: null_mut(),
    };

    // If sound is muted and we want to increase volume, we are unmuting it.
    if direction == APPCOMMAND_VOLUME_UP && t.m_bMasterMuteFound {
        let mut fValue: LONG = 0;
        mxcd.cChannels = 1;
        mxcd.dwControlID = t.m_dwMasterMuteControlID;
        mxcd.cbDetails = size_of::<LONG>() as DWORD;
        mxcd.paDetails = &mut fValue as *mut LONG as *mut c_void;
        let mmres =
            (f.mixerSetControlDetails)(t.m_hMixer, &mut mxcd, MIXER_OBJECTF_HMIXER | MIXER_SETCONTROLDETAILSF_VALUE);
        if mmres != MMSYSERR_NOERROR {
            LogError(&f, "AdjustVolume", "mixerSetControlDetails failed unmuting Master Volume", mmres);
        }
    }

    if GetCurrentVolume(t, &f, &mut mxcd) != MMSYSERR_NOERROR {
        return false;
    }

    let n = t.m_dwMasterChannels as usize;
    let vol = core::slice::from_raw_parts_mut(mxcd.paDetails as *mut DWORD, n);

    let dwValue = vol.iter().copied().fold(t.m_dwMinimum, DWORD::max);
    let bEitherCeiling = if direction == APPCOMMAND_VOLUME_DOWN {
        dwValue == t.m_dwMinimum
    } else {
        dwValue == t.m_dwMaximum
    };

    if bEitherCeiling {
        TRACE!("CMultimediaBackend::AdjustVolume: Volume boundary hit, no action\n");
    } else {
        CalculateSteps(t, vol);
        let steps = core::slice::from_raw_parts(t.m_pdwChannelSteps, n);
        for (v, &step) in vol.iter_mut().zip(steps) {
            if direction == APPCOMMAND_VOLUME_DOWN {
                // Underflow guard, measured against the floor like UP's
                // guard is against the ceiling.
                if v.saturating_sub(t.m_dwMinimum) < step {
                    *v = t.m_dwMinimum;
                } else {
                    *v -= step;
                }
            } else if direction == APPCOMMAND_VOLUME_UP {
                if t.m_dwMaximum.saturating_sub(*v) < step {
                    *v = t.m_dwMaximum;
                } else {
                    *v += step;
                }
            }
        }

        let mmres =
            (f.mixerSetControlDetails)(t.m_hMixer, &mut mxcd, MIXER_OBJECTF_HMIXER | MIXER_SETCONTROLDETAILSF_VALUE);
        if mmres == MMSYSERR_NOERROR {
            TRACE!("CMultimediaBackend::AdjustVolume: Volume values were updated\n");
        } else {
            LogError(&f, "AdjustVolume", "mixerSetControlDetails failed updating Master Volume control details", mmres);
        }
    }

    HeapFree(hProcessHeap, 0, mxcd.paDetails);
    true
}

/// CMultimediaBackend::CalculateSteps — the loudest channel moves a full
/// step. Every other channel moves in proportion to its share of the loudest.
unsafe fn CalculateSteps(t: &mut CMultimediaBackend, vol: &[DWORD]) {
    let mut dwHighestVolume = t.m_dwMinimum;
    let mut dwLoudestChIdx = 0usize;

    // Find the loudest channel (the last of equals, as the C's `<` gives).
    for (i, &v) in vol.iter().enumerate() {
        if v < dwHighestVolume {
            continue;
        }
        dwLoudestChIdx = i;
        dwHighestVolume = v;
    }

    if dwHighestVolume == t.m_dwMinimum {
        TRACE!("CMultimediaBackend::CalculateSteps: All channels were at minimum volume, steps will be unchanged\n");
        return;
    }

    let steps = core::slice::from_raw_parts_mut(t.m_pdwChannelSteps, vol.len());
    // The C reads steps[loudest] for channels before the loudest one, before
    // this call has written it. It is always this value, so set it first.
    let full = t.m_dwMaximum.wrapping_sub(t.m_dwMinimum) / VOLUME_STEPS_COUNT;
    steps[dwLoudestChIdx] = full;
    for (i, &v) in vol.iter().enumerate() {
        if i == dwLoudestChIdx || v == dwHighestVolume {
            steps[i] = full;
        } else if dwHighestVolume > 0 {
            let ratio = v as f32 / dwHighestVolume as f32;
            steps[i] = ceil_nonneg(ratio * full as f32);
        } else {
            steps[i] = 0;
        }
    }
}

/// CMultimediaBackend::GetCurrentVolume — fills `pmxcd` for the master volume
/// with a fresh per-channel buffer. The caller frees it on success.
unsafe fn GetCurrentVolume(t: &CMultimediaBackend, f: &WinMM, pmxcd: &mut MIXERCONTROLDETAILS) -> MMRESULT {
    let bytes = t.m_dwMasterChannels as usize * size_of::<DWORD>();
    let mxcdVolume = HeapAlloc(explorer_sys::globals::hProcessHeap, 0, bytes as SIZE_T) as *mut DWORD;
    if mxcdVolume.is_null() {
        ERR!("CMultimediaBackend::GetCurrentVolume: HeapAlloc failed, requested {} bytes\n", bytes);
        return MMSYSERR_NOMEM;
    }

    pmxcd.cChannels = t.m_dwMasterChannels;
    pmxcd.dwControlID = t.m_dwMasterVolumeID;
    pmxcd.cbDetails = size_of::<DWORD>() as DWORD;
    pmxcd.paDetails = mxcdVolume as *mut c_void;

    let mmres = (f.mixerGetControlDetailsW)(t.m_hMixer, pmxcd, MIXER_OBJECTF_HMIXER | MIXER_GETCONTROLDETAILSF_VALUE);
    if mmres != MMSYSERR_NOERROR {
        // The C returns here holding the buffer, leaking it on every failed press.
        HeapFree(explorer_sys::globals::hProcessHeap, 0, mxcdVolume as *mut c_void);
        pmxcd.paDetails = null_mut();
    }
    mmres
}
