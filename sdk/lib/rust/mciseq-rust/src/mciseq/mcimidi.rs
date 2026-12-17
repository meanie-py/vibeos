// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_77F36988401E: [u16; 22] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0027, 0x0073, 0x0020, 0x004D, 0x0049, 0x0044,
    0x0049, 0x0020, 0x0073, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(mcimidi);  -- debug channel declaration, no Rust equivalent emitted

pub const MIDI_NOTEOFF: i32 = 0x80;

pub const MIDI_NOTEON: i32 = 0x90;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MCI_MIDITRACK {
    pub dwFirst: DWORD,       // offset in file of track
    pub dwLast: DWORD,        // number of bytes in file of track
    pub dwIndex: DWORD,       // current index in file (dwFirst <= dwIndex < dwLast)
    pub dwLength: DWORD,      // number of pulses in this track
    pub dwEventPulse: DWORD,  // current pulse # (event) pointed by dwIndex
    pub dwEventData: DWORD,   // current data    (event) pointed by dwIndex
    pub wEventLength: WORD,   // current length  (event) pointed by dwIndex
    // C bitfields: wStatus:1, wTrackNr:7, wLastCommand:8 packed into one WORD.
    // Bit layout (LSB first): bit 0 = wStatus (1 : playing, 0 : done),
    // bits 1..=7 = wTrackNr, bits 8..=15 = wLastCommand (last MIDI command on track).
    pub wBitfields: WORD,
}
pub type PMCI_MIDITRACK = *mut MCI_MIDITRACK;

// C bitfield accessors (bindgen spelling), GCC/MSVC LSB-first packing in one WORD:
// wStatus:1 = bit 0, wTrackNr:7 = bits 1..=7, wLastCommand:8 = bits 8..=15.
// Setters truncate to the field width, as C bitfield assignment does.
impl MCI_MIDITRACK {
    #[inline]
    pub fn wStatus(&self) -> WORD {
        self.wBitfields & 0x1
    }
    #[inline]
    pub fn set_wStatus(&mut self, val: WORD) {
        self.wBitfields = (self.wBitfields & !0x1) | (val & 0x1);
    }
    #[inline]
    pub fn wTrackNr(&self) -> WORD {
        (self.wBitfields >> 1) & 0x7F
    }
    #[inline]
    pub fn set_wTrackNr(&mut self, val: WORD) {
        self.wBitfields = (self.wBitfields & !(0x7F << 1)) | ((val & 0x7F) << 1);
    }
    #[inline]
    pub fn wLastCommand(&self) -> WORD {
        (self.wBitfields >> 8) & 0xFF
    }
    #[inline]
    pub fn set_wLastCommand(&mut self, val: WORD) {
        self.wBitfields = (self.wBitfields & !(0xFF << 8)) | ((val & 0xFF) << 8);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WINE_MCIMIDI {
    pub wDevID: UINT,                 // the MCI one
    pub hMidi: HMIDI,
    pub nUseCount: i32,               // Incremented for each shared open
    pub hCallback: HANDLE,            // Callback handle for pending notification
    pub hThread: HANDLE,              // Player thread
    pub hFile: HMMIO,                 // mmio file handle open as Element
    pub lpstrElementName: LPWSTR,     // Name of file (if any)
    pub lpstrCopyright: LPWSTR,
    pub lpstrName: LPWSTR,
    pub wPort: WORD,                  // the WINMM device unit
    pub dwStatus: WORD,               // one from MCI_MODE_xxxx
    pub dwMciTimeFormat: DWORD,       // One of the supported MCI_FORMAT_xxxx
    pub wFormat: WORD,                // Format of MIDI hFile (0, 1 or 2)
    pub nTracks: WORD,                // Number of tracks in hFile
    pub nDivision: WORD,              // Number of division in hFile PPQN or SMPTE
    pub wStartedPlaying: WORD,
    pub dwTempo: DWORD,               // Tempo (# of 1/4 note per second
    pub tracks: *mut MCI_MIDITRACK,   // Content of each track
    pub dwPulse: DWORD,
    pub dwPositionMS: DWORD,
    pub dwEndMS: DWORD,
    pub dwStartTicks: DWORD,
}
pub type PWINE_MCIMIDI = *mut WINE_MCIMIDI;

pub const TIME_MS_IN_ONE_HOUR: i32 = 60 * 60 * 1000;

pub const TIME_MS_IN_ONE_MINUTE: i32 = 60 * 1000;

pub const TIME_MS_IN_ONE_SECOND: i32 = 1000;

unsafe extern "C" fn mmr2mci(mut ret: DWORD) -> DWORD {
    match ret {
        MMSYSERR_ALLOCATED => {
            return MCIERR_SEQ_PORT_INUSE as DWORD;
        }
        MMSYSERR_NOMEM => {
            return MCIERR_OUT_OF_MEMORY as DWORD;
        }
        MMSYSERR_BADDEVICEID => {
            return MCIERR_SEQ_PORT_NONEXISTENT as DWORD;
        }
        MIDIERR_INVALIDSETUP => {
            return MCIERR_SEQ_PORT_MAPNODEVICE as DWORD;
        }
        _ => {
            return ret;
        }
    }
}

unsafe extern "C" fn MIDI_drvOpen(str: LPCWSTR, modp: LPMCI_OPEN_DRIVER_PARMSW) -> DWORD {
    let mut wmm: *mut WINE_MCIMIDI;

    if modp.is_null() {
        return 0xFFFFFFFF as DWORD;
    }

    wmm = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<WINE_MCIMIDI>() as SIZE_T,
    ) as *mut WINE_MCIMIDI;

    if wmm.is_null() {
        return 0 as DWORD;
    }

    (*wmm).wDevID = (*modp).wDeviceID;
    mciSetDriverData((*wmm).wDevID, wmm as DWORD_PTR);
    (*modp).wCustomCommandTable = MCI_NO_COMMAND_TABLE as UINT;
    (*modp).wType = MCI_DEVTYPE_SEQUENCER as UINT;
    return (*modp).wDeviceID as DWORD;
}

unsafe extern "C" fn MIDI_drvClose(dwDevID: DWORD) -> DWORD {
    let wmm: *mut WINE_MCIMIDI = mciGetDriverData(dwDevID) as *mut WINE_MCIMIDI;

    if !wmm.is_null() {
        mciSetDriverData(dwDevID, 0);
        HeapFree(GetProcessHeap(), 0, wmm as PVOID);
        return 1;
    }
    return if dwDevID == 0xFFFFFFFF { 1 } else { 0 };
}

unsafe extern "C" fn MIDI_mciGetOpenDev(wDevID: MCIDEVICEID, wMsg: UINT) -> *mut WINE_MCIMIDI {
    let mut wmm: *mut WINE_MCIMIDI = mciGetDriverData(wDevID as UINT) as *mut WINE_MCIMIDI;

    if wmm.is_null()
        || (((*wmm).nUseCount == 0) as i32) ^ ((wMsg == MCI_OPEN_DRIVER) as i32) != 0
    {
        WARN!("Invalid wDevID=%u\n", wDevID);
        return 0 as *mut WINE_MCIMIDI;
    }
    return wmm;
}

unsafe extern "C" fn MIDI_mciNotify(hWndCallBack: DWORD_PTR, wmm: *mut WINE_MCIMIDI, wStatus: UINT) {
    /* We simply save one parameter by not passing the wDevID local
     * to the command.  They are the same (via mciGetDriverData).
     */
    let wDevID: MCIDEVICEID = (*wmm).wDevID as MCIDEVICEID;
    let old: HANDLE = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*wmm).hCallback) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
    ) as HANDLE;
    if !old.is_null() {
        mciDriverNotify((old).cast(), wDevID, MCI_NOTIFY_SUPERSEDED);
    }
    mciDriverNotify(HWND_32!(LOWORD!(hWndCallBack)), wDevID, wStatus);
}

unsafe extern "C" fn MIDI_mciReadByte(wmm: *mut WINE_MCIMIDI, lpbyt: *mut BYTE) -> DWORD {
    let mut ret: DWORD = 0;

    if mmioRead((*wmm).hFile, lpbyt as HPSTR, core::mem::size_of::<BYTE>() as LONG) as usize != core::mem::size_of::<BYTE>() {
        WARN!("Error reading wmm=%p\n", wmm);
        ret = MCIERR_INVALID_FILE;
    }

    return ret;
}

unsafe extern "C" fn MIDI_mciReadWord(wmm: *mut WINE_MCIMIDI, lpw: LPWORD) -> DWORD {
    let mut hibyte: BYTE = 0;
    let mut lobyte: BYTE = 0;
    let mut ret: DWORD = MCIERR_INVALID_FILE;

    if MIDI_mciReadByte(wmm, core::ptr::addr_of_mut!(hibyte)) == 0
        && MIDI_mciReadByte(wmm, core::ptr::addr_of_mut!(lobyte)) == 0
    {
        *lpw = (((hibyte as WORD as core::ffi::c_int) << 8)
            + lobyte as core::ffi::c_int) as WORD;
        ret = 0;
    }
    return ret;
}

unsafe extern "C" fn MIDI_mciReadLong(wmm: *mut WINE_MCIMIDI, lpdw: LPDWORD) -> DWORD {
    let mut hiword: WORD = 0;
    let mut loword: WORD = 0;
    let mut ret: DWORD = MCIERR_INVALID_FILE;

    if MIDI_mciReadWord(wmm, core::ptr::addr_of_mut!(hiword)) == 0
        && MIDI_mciReadWord(wmm, core::ptr::addr_of_mut!(loword)) == 0
    {
        *lpdw = MAKELONG!(loword, hiword) as DWORD;
        ret = 0;
    }
    return ret;
}

unsafe extern "C" fn MIDI_mciReadVaryLen(mut wmm: *mut WINE_MCIMIDI, mut lpdw: LPDWORD) -> WORD {
    let mut byte: BYTE = 0;
    let mut value: DWORD = 0 as DWORD;
    let mut len: WORD = 0 as WORD;
    loop {
        if MIDI_mciReadByte(wmm, core::ptr::addr_of_mut!(byte)) != 0 as DWORD {
            *lpdw = 0 as DWORD;
            return 0 as WORD;
        }
        value = (value << (7 as u32))
            .wrapping_add((byte as DWORD & 0x7F as DWORD) as DWORD);
        len = len.wrapping_add(1);
        if !(byte as DWORD & 0x80 as DWORD != 0) {
            break;
        }
    }
    *lpdw = value;
    return len;
}

unsafe extern "C" fn MIDI_mciReadNextEvent(
    mut wmm: *mut WINE_MCIMIDI,
    mut mmt: *mut MCI_MIDITRACK,
) -> DWORD {
    let mut b1: BYTE = 0;
    let mut b2: BYTE = 0 as BYTE;
    let mut b3: BYTE = 0;
    let mut hw: WORD = 0 as WORD;
    let mut evtPulse: DWORD = 0;
    let mut evtLength: DWORD = 0;
    let mut tmp: DWORD = 0;
    if mmioSeek((*wmm).hFile, (*mmt).dwIndex as LONG, (SEEK_SET as i32)) as DWORD != (*mmt).dwIndex {
        WARN!("Can't seek at %08lX\n", (*mmt).dwIndex);
        return MCIERR_INVALID_FILE as DWORD;
    }
    evtLength = (MIDI_mciReadVaryLen(wmm, &raw mut evtPulse) as u32 + 1 as u32) as DWORD;
    MIDI_mciReadByte(wmm, &raw mut b1);
    match b1 as u32 {
        0xF0 | 0xF7 => {
            evtLength = evtLength.wrapping_add(MIDI_mciReadVaryLen(wmm, &raw mut tmp) as DWORD);
            evtLength = evtLength.wrapping_add(tmp);
        }
        0xFF => {
            MIDI_mciReadByte(wmm, &raw mut b2);
            evtLength = evtLength.wrapping_add(1);
            evtLength = evtLength.wrapping_add(MIDI_mciReadVaryLen(wmm, &raw mut tmp) as DWORD);
            if evtLength >= 0x10000 as DWORD {
                WARN!("Ouch !! Implementation limitation to 64k bytes for a MIDI event is overflowed\n");
                hw = 0xFFFF as WORD;
            } else {
                hw = LOWORD!(evtLength);
            }
            evtLength = evtLength.wrapping_add(tmp);
        }
        _ => {
            if b1 as u32 & 0x80 as u32 != 0 {
                (*mmt).set_wLastCommand(b1 as WORD as WORD);
                MIDI_mciReadByte(wmm, &raw mut b2);
                evtLength = evtLength.wrapping_add(1);
            } else {
                b2 = b1;
                b1 = (*mmt).wLastCommand() as BYTE;
            }
            match ((b1 as u32 >> 4) & 0x07) {
                0 | 1 | 2 | 3 | 6 => {
                    MIDI_mciReadByte(wmm, &raw mut b3);
                    evtLength = evtLength.wrapping_add(1);
                    hw = b3 as WORD;
                }
                4 | 5 => {}
                7 => {
                    WARN!("Strange indeed b1=0x%02x\n", b1 as u32);
                }
                _ => {}
            }
        }
    }
    if (*mmt).dwIndex.wrapping_add(evtLength) > (*mmt).dwLast {
        return MCIERR_INTERNAL as DWORD;
    }
    (*mmt).dwEventPulse = (*mmt).dwEventPulse.wrapping_add(evtPulse);
    (*mmt).dwEventData = (((hw as u32) << 16)
        + ((b2 as u32) << 8)
        + b1 as u32) as DWORD;
    (*mmt).wEventLength = evtLength as WORD;
    return 0 as DWORD;
}

unsafe extern "C" fn MIDI_mciReadMTrk(wmm: *mut WINE_MCIMIDI, mmt: *mut MCI_MIDITRACK) -> DWORD {
    let mut toberead: DWORD = 0;
    let mut fourcc: FOURCC = 0;

    if mmioRead((*wmm).hFile, core::ptr::addr_of_mut!(fourcc) as HPSTR, core::mem::size_of::<FOURCC>() as LONG) as usize != core::mem::size_of::<FOURCC>() as usize {
        return MCIERR_INVALID_FILE;
    }

    if fourcc != mmioFOURCC!('M', 'T', 'r', 'k') {
        WARN!("Can't synchronize on 'MTrk' !\n");
        return MCIERR_INVALID_FILE;
    }

    if MIDI_mciReadLong(wmm, core::ptr::addr_of_mut!(toberead)) != 0 {
        return MCIERR_INVALID_FILE;
    }
    (*mmt).dwFirst = mmioSeek((*wmm).hFile, 0, (SEEK_CUR as i32)) as DWORD; /* >= 0 */
    (*mmt).dwLast = (*mmt).dwFirst.wrapping_add(toberead);

    /* compute # of pulses in this track */
    (*mmt).dwIndex = (*mmt).dwFirst;
    (*mmt).dwEventPulse = 0;

    while MIDI_mciReadNextEvent(wmm, mmt) == 0 && LOWORD!((*mmt).dwEventData) != 0x2FFF {
        let mut buf: [c_char; 1024] = [0; 1024];
        let mut len: WORD = 0;

        (*mmt).dwIndex = (*mmt).dwIndex.wrapping_add((*mmt).wEventLength as DWORD);

        match LOWORD!((*mmt).dwEventData) {
            0x02FF | 0x03FF => {
                len = ((*mmt).wEventLength as c_int - HIWORD!((*mmt).dwEventData) as c_int) as WORD;
                if len as usize >= core::mem::size_of::<[c_char; 1024]>() {
                    WARN!("Buffer for text is too small (%u are needed)\n", len as c_int);
                    len = (core::mem::size_of::<[c_char; 1024]>() - 1 as usize) as WORD;
                }
                if mmioRead((*wmm).hFile, core::ptr::addr_of_mut!(buf) as HPSTR, len as LONG) == len as LONG {
                    buf[len as usize] = 0 as c_char; /* end string in case */
                    match HIBYTE!(LOWORD!((*mmt).dwEventData)) {
                        0x02 => {
                            if !(*wmm).lpstrCopyright.is_null() {
                                WARN!(
                                    "Two copyright notices (%s|%s)\n",
                                    debugstr_w((*wmm).lpstrCopyright),
                                    core::ptr::addr_of_mut!(buf) as *mut c_char
                                );
                                HeapFree(GetProcessHeap(), 0, ((*wmm).lpstrCopyright).cast());
                            }
                            len = MultiByteToWideChar(
                                CP_ACP,
                                0,
                                core::ptr::addr_of_mut!(buf) as LPCSTR,
                                -(1),
                                core::ptr::null_mut(),
                                0
                            ) as WORD;
                            (*wmm).lpstrCopyright = HeapAlloc(
                                GetProcessHeap(),
                                0,
                                (len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T
                            ) as LPWSTR;
                            MultiByteToWideChar(
                                CP_ACP,
                                0,
                                core::ptr::addr_of_mut!(buf) as LPCSTR,
                                -(1),
                                (*wmm).lpstrCopyright,
                                len as c_int
                            );
                        }
                        0x03 => {
                            if !(*wmm).lpstrName.is_null() {
                                WARN!(
                                    "Two names (%s|%s)\n",
                                    debugstr_w((*wmm).lpstrName),
                                    core::ptr::addr_of_mut!(buf) as *mut c_char
                                );
                                HeapFree(GetProcessHeap(), 0, ((*wmm).lpstrName).cast());
                            } /* last name or name from last track wins */
                            len = MultiByteToWideChar(
                                CP_ACP,
                                0,
                                core::ptr::addr_of_mut!(buf) as LPCSTR,
                                -(1),
                                core::ptr::null_mut(),
                                0
                            ) as WORD;
                            (*wmm).lpstrName = HeapAlloc(
                                GetProcessHeap(),
                                0,
                                (len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T
                            ) as LPWSTR;
                            MultiByteToWideChar(
                                CP_ACP,
                                0,
                                core::ptr::addr_of_mut!(buf) as LPCSTR,
                                -(1),
                                (*wmm).lpstrName,
                                len as c_int
                            );
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    (*mmt).dwLength = (*mmt).dwEventPulse;

    TRACE!(
        "Track %u has %lu bytes and %lu pulses\n",
        (*mmt).wTrackNr() as c_uint,
        toberead,
        (*mmt).dwLength
    );

    /* reset track data */
    (*mmt).set_wStatus(1 as WORD); /* ok, playing */
    (*mmt).dwIndex = (*mmt).dwFirst;
    (*mmt).dwEventPulse = 0;

    if mmioSeek((*wmm).hFile, 0, (SEEK_CUR as i32)) as DWORD != (*mmt).dwLast {
        WARN!(
            "Ouch, out of sync seek=%lu track=%lu\n",
            mmioSeek((*wmm).hFile, 0, (SEEK_CUR as i32)),
            (*mmt).dwLast
        );
        /* position at end of this track, to be ready to read next track */
        mmioSeek((*wmm).hFile, (*mmt).dwLast as LONG, (SEEK_SET as i32));
    }

    return 0;
}

unsafe extern "C" fn MIDI_mciReadMThd(wmm: *mut WINE_MCIMIDI, dwOffset: DWORD) -> DWORD {
    let mut toberead: DWORD = 0;
    let mut fourcc: FOURCC = 0;
    let mut nt: WORD;

    if mmioSeek((*wmm).hFile, dwOffset as LONG, SEEK_SET as i32) as DWORD != dwOffset {
        WARN!("Can't seek at %08lX begin of 'MThd'\n", dwOffset);
        return MCIERR_INVALID_FILE as DWORD;
    }
    if mmioRead(
        (*wmm).hFile,
        core::ptr::addr_of_mut!(fourcc) as HPSTR,
        (core::mem::size_of::<FOURCC>() as usize) as LONG,
    ) as usize != (core::mem::size_of::<FOURCC>() as usize)
    {
        return MCIERR_INVALID_FILE as DWORD;
    }

    if fourcc != mmioFOURCC!('M' as u8, 'T' as u8, 'h' as u8, 'd' as u8) {
        WARN!("Can't synchronize on 'MThd' !\n");
        return MCIERR_INVALID_FILE as DWORD;
    }

    toberead = 0;
    if MIDI_mciReadLong(wmm, core::ptr::addr_of_mut!(toberead)) != 0 as DWORD
        || toberead < (3 as DWORD) * (core::mem::size_of::<WORD>() as DWORD)
    {
        return MCIERR_INVALID_FILE as DWORD;
    }

    if MIDI_mciReadWord(wmm, core::ptr::addr_of_mut!((*wmm).wFormat)) != 0 as DWORD
        || MIDI_mciReadWord(wmm, core::ptr::addr_of_mut!((*wmm).nTracks)) != 0 as DWORD
        || MIDI_mciReadWord(wmm, core::ptr::addr_of_mut!((*wmm).nDivision)) != 0 as DWORD
    {
        return MCIERR_INVALID_FILE as DWORD;
    }

    if (*wmm).nDivision > 0x8000 as WORD {
        match HIBYTE!((*wmm).nDivision) as i32 {
            0xE8 => {
                (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_24 as DWORD;
            }
            0xE7 => {
                (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_25 as DWORD;
            }
            0xE3 => {
                (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_30DROP as DWORD;
            }
            0xE2 => {
                (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_30 as DWORD;
            }
            _ => {
                WARN!("Unsupported number of frames %d\n", -(HIBYTE!((*wmm).nDivision) as i8 as i32));
                return MCIERR_INVALID_FILE as DWORD;
            }
        }
        // The C lists `case 4: /* MIDI Time Code */ case 8: case 10: case 80: /* SMPTE bit
        // resolution */ case 100:` and falls every one of them through to `default`: no
        // sub-frame count is supported, so a single arm says the same thing.
        match LOBYTE!((*wmm).nDivision) as i32 {
            _ => {
                WARN!("Unsupported number of sub-frames %d\n", LOBYTE!((*wmm).nDivision) as i32);
                return MCIERR_INVALID_FILE as DWORD;
            }
        }
    } else if (*wmm).nDivision == 0 as WORD {
        WARN!("Number of division is 0, can't support that !!\n");
        return MCIERR_INVALID_FILE as DWORD;
    } else {
        (*wmm).dwMciTimeFormat = MCI_FORMAT_MILLISECONDS as DWORD;
    }

    match (*wmm).wFormat as i32 {
        0 => {
            if (*wmm).nTracks != 1 as WORD {
                WARN!("Got type 0 file whose number of track is not 1. Setting it to 1\n");
                (*wmm).nTracks = 1 as WORD;
            }
        }
        1 | 2 => {}
        _ => {
            WARN!(
                "Handling MIDI files which format = %d is not (yet) supported\nPlease report with MIDI file !\n",
                (*wmm).wFormat as i32
            );
            return MCIERR_INVALID_FILE as DWORD;
        }
    }

    if (*wmm).nTracks > 0x80 as WORD {
        (*wmm).nTracks = 0x80 as WORD;
    }

    (*wmm).tracks = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ((::core::mem::size_of::<MCI_MIDITRACK>() as usize) * ((*wmm).nTracks as usize)) as SIZE_T,
    ) as *mut MCI_MIDITRACK;
    if (*wmm).tracks.is_null() {
        return MCIERR_OUT_OF_MEMORY as DWORD;
    }

    toberead = toberead.wrapping_sub(
        (3 as DWORD) * (core::mem::size_of::<WORD>() as DWORD),
    );
    if toberead > 0 as DWORD {
        mmioSeek((*wmm).hFile, toberead as LONG, SEEK_CUR as i32);
    }

    nt = 0 as WORD;
    while nt < (*wmm).nTracks {
        (*(*wmm).tracks.offset(nt as isize)).set_wTrackNr(nt as WORD);
        if MIDI_mciReadMTrk(wmm, (*wmm).tracks.offset(nt as isize)) != 0 as DWORD {
            WARN!("Can't read 'MTrk' header\n");
            return MCIERR_INVALID_FILE as DWORD;
        }
        nt = nt.wrapping_add(1);
    }

    (*wmm).dwTempo = 500000 as DWORD;

    return 0 as DWORD;
}

unsafe extern "C" fn MIDI_ConvertPulseToMS(wmm: *mut WINE_MCIMIDI, pulse: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    /* FIXME: this function may return false values since the tempo (wmm->dwTempo)
     * may change during file playing
     */
    if (*wmm).nDivision as i32 == 0 {
        // Shouldn't happen. wmm->nDivision = 0 (FIXME debug channel output elided in source)
    } else if (*wmm).nDivision as i32 > 0x8000 {
        /* SMPTE, unchecked FIXME? */
        let nf: ::core::ffi::c_int = -((HIBYTE!((*wmm).nDivision) as i8) as ::core::ffi::c_int); /* number of frames */
        let nsf: ::core::ffi::c_int = LOBYTE!((*wmm).nDivision) as ::core::ffi::c_int; /* number of sub-frames */
        ret = pulse
            .wrapping_mul(1000 as DWORD)
            .wrapping_div((nf * nsf) as DWORD);
    } else {
        ret = (pulse as ::core::ffi::c_double
            * ((*wmm).dwTempo as ::core::ffi::c_double
                / 1000 as ::core::ffi::c_double)
            / (*wmm).nDivision as ::core::ffi::c_double) as DWORD;
    }

    /*
      TRACE("pulse=%u tempo=%u division=%u=0x%04x => ms=%u\n",
      pulse, wmm->dwTempo, wmm->nDivision, wmm->nDivision, ret);
    */

    return ret;
}

unsafe extern "C" fn MIDI_ConvertTimeFormatToMS(wmm: *mut WINE_MCIMIDI, val: DWORD) -> DWORD {
    let mut ret: DWORD = 0;

    match (*wmm).dwMciTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            ret = val;
        }
        MCI_FORMAT_SMPTE_24 => {
            ret = ((HIBYTE!(HIWORD!(val)) as DWORD * 125) / 3)
                + (LOBYTE!(HIWORD!(val)) as DWORD * (TIME_MS_IN_ONE_SECOND as DWORD))
                + (HIBYTE!(LOWORD!(val)) as DWORD * (TIME_MS_IN_ONE_MINUTE) as u32)
                + (LOBYTE!(LOWORD!(val)) as DWORD * (TIME_MS_IN_ONE_HOUR) as u32);
        }
        MCI_FORMAT_SMPTE_25 => {
            ret = (HIBYTE!(HIWORD!(val)) as DWORD * 40)
                + (LOBYTE!(HIWORD!(val)) as DWORD * (TIME_MS_IN_ONE_SECOND as DWORD))
                + (HIBYTE!(LOWORD!(val)) as DWORD * (TIME_MS_IN_ONE_MINUTE) as u32)
                + (LOBYTE!(LOWORD!(val)) as DWORD * (TIME_MS_IN_ONE_HOUR) as u32);
        }
        MCI_FORMAT_SMPTE_30 => {
            ret = ((HIBYTE!(HIWORD!(val)) as DWORD * 100) / 3)
                + (LOBYTE!(HIWORD!(val)) as DWORD * (TIME_MS_IN_ONE_SECOND as DWORD))
                + (HIBYTE!(LOWORD!(val)) as DWORD * (TIME_MS_IN_ONE_MINUTE) as u32)
                + (LOBYTE!(LOWORD!(val)) as DWORD * (TIME_MS_IN_ONE_HOUR) as u32);
        }
        _ => {
            WARN!("Bad time format %lu!\n", (*wmm).dwMciTimeFormat);
        }
    }
    return ret;
}

unsafe extern "C" fn MIDI_ConvertMSToTimeFormat(wmm: *mut WINE_MCIMIDI, _val: DWORD) -> DWORD {
    let mut ret: DWORD = 0;
    let mut val: DWORD = _val;
    let mut h: DWORD = 0;
    let mut m: DWORD = 0;
    let mut s: DWORD = 0;
    let mut f: DWORD = 0;

    match (*wmm).dwMciTimeFormat {
        MCI_FORMAT_MILLISECONDS => {
            ret = val;
        }
        MCI_FORMAT_SMPTE_24 | MCI_FORMAT_SMPTE_25 | MCI_FORMAT_SMPTE_30 => {
            h = val.wrapping_div((TIME_MS_IN_ONE_HOUR) as u32);
            val = val.wrapping_sub(h.wrapping_mul((TIME_MS_IN_ONE_HOUR) as u32));
            m = val.wrapping_div((TIME_MS_IN_ONE_MINUTE) as u32);
            val = val.wrapping_sub(m.wrapping_mul((TIME_MS_IN_ONE_MINUTE) as u32));
            s = val.wrapping_div((TIME_MS_IN_ONE_SECOND as u32));
            match (*wmm).dwMciTimeFormat {
                MCI_FORMAT_SMPTE_24 => {
                    /* one frame is 1000/24 val long, 1000/24 == 125/3 */
                    f = val.wrapping_mul(3).wrapping_div(125);
                    val = val.wrapping_sub(f.wrapping_mul(125).wrapping_div(3));
                }
                MCI_FORMAT_SMPTE_25 => {
                    /* one frame is 1000/25 ms long, 1000/25 == 40 */
                    f = val.wrapping_div(40);
                    val = val.wrapping_sub(f.wrapping_mul(40));
                }
                MCI_FORMAT_SMPTE_30 => {
                    /* one frame is 1000/30 ms long, 1000/30 == 100/3 */
                    f = val.wrapping_mul(3).wrapping_div(100);
                    val = val.wrapping_sub(f.wrapping_mul(100).wrapping_div(3));
                }
                _ => {
                    FIXME!("There must be some bad bad programmer\n");
                    f = 0;
                }
            }
            /* val contains the number of ms which cannot make a complete frame */
            /* FIXME: is this correct ? programs seem to be happy with that */
            ret = (f << 24)
                | (s << 16)
                | (m << 8)
                | (h << 0);
        }
        _ => {
            WARN!("Bad time format %lu!\n", (*wmm).dwMciTimeFormat);
        }
    }
    /*
      TRACE("val=%u [tf=%u] => ret=%u=0x%08x\n", _val, wmm->dwMciTimeFormat, ret, ret);
    */
    return ret;
}

unsafe extern "C" fn MIDI_GetMThdLengthMS(wmm: *mut WINE_MCIMIDI) -> DWORD {
    let mut nt: WORD = 0;
    let mut ret: DWORD = 0;
    while nt < (*wmm).nTracks {
        if (*wmm).wFormat == 2 {
            ret = ret.wrapping_add((*(*wmm).tracks.offset(nt as isize)).dwLength);
        } else if (*(*wmm).tracks.offset(nt as isize)).dwLength > ret {
            ret = (*(*wmm).tracks.offset(nt as isize)).dwLength;
        }
        nt = nt.wrapping_add(1);
    }
    /* FIXME: this is wrong if there is a tempo change inside the file */
    return MIDI_ConvertPulseToMS(wmm, ret);
}

unsafe extern "C" fn MIDI_mciOpen(
    wmm: *mut WINE_MCIMIDI,
    dwFlags: DWORD,
    lpParms: LPMCI_OPEN_PARMSW,
) -> DWORD {
    let mut dwRet: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if dwFlags & MCI_OPEN_SHAREABLE != 0 {
        return MCIERR_HARDWARE;
    }

    if (*wmm).nUseCount > 0 {
        return MCIERR_DEVICE_OPEN;
    }
    (*wmm).nUseCount += 1;

    (*wmm).hFile = core::ptr::null_mut();
    (*wmm).hMidi = core::ptr::null_mut();
    (*wmm).wPort = (MIDI_MAPPER) as u16;
    (*wmm).lpstrElementName = core::ptr::null_mut();

    if dwFlags & MCI_OPEN_ELEMENT != 0 {
        if !(*lpParms).lpstrElementName.is_null()
            && *(*lpParms).lpstrElementName.offset(0) != 0
        {
            (*wmm).hFile = mmioOpenW(
                (*lpParms).lpstrElementName as LPWSTR,
                core::ptr::null_mut(),
                (MMIO_ALLOCBUF | MMIO_READ | MMIO_DENYWRITE) as DWORD,
            );
            if (*wmm).hFile == core::ptr::null_mut() {
                WARN!(
                    "Can't find file %s!\n",
                    debugstr_w((*lpParms).lpstrElementName)
                );
                (*wmm).nUseCount -= 1;
                return MCIERR_FILE_NOT_FOUND;
            }
            (*wmm).lpstrElementName = HeapAlloc(
                GetProcessHeap(),
                0,
                ((lstrlenW((*lpParms).lpstrElementName) + 1)
                    as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            lstrcpyW((*wmm).lpstrElementName, (*lpParms).lpstrElementName);
        }
    }

    (*wmm).lpstrCopyright = core::ptr::null_mut();
    (*wmm).lpstrName = core::ptr::null_mut();

    (*wmm).dwStatus = (MCI_MODE_NOT_READY as u16);
    (*wmm).dwMciTimeFormat = MCI_FORMAT_MILLISECONDS;

    if (*wmm).hFile != core::ptr::null_mut() {
        let mut ckMainRIFF: MMCKINFO = core::mem::zeroed();
        let mut mmckInfo: MMCKINFO = core::mem::zeroed();
        let mut dwOffset: DWORD = 0;

        if mmioDescend(
            (*wmm).hFile,
            &raw mut ckMainRIFF,
            core::ptr::null(),
            0,
        ) != 0
        {
            dwRet = MCIERR_INVALID_FILE;
        } else {
            if ckMainRIFF.ckid == FOURCC_RIFF
                && ckMainRIFF.fccType == mmioFOURCC!('R', 'M', 'I', 'D')
            {
                mmckInfo.ckid = mmioFOURCC!('d', 'a', 't', 'a');
                if mmioDescend(
                    (*wmm).hFile,
                    &raw mut mmckInfo,
                    &raw mut ckMainRIFF,
                    MMIO_FINDCHUNK,
                ) == 0
                {
                    dwOffset = mmckInfo.dwDataOffset;
                } else {
                    dwRet = MCIERR_INVALID_FILE;
                }
            }
            if dwRet == 0
                && MIDI_mciReadMThd(wmm, dwOffset) != 0
            {
                WARN!("Can't read 'MThd' header\n");
                dwRet = MCIERR_INVALID_FILE;
            }
        }
    } else {
        (*wmm).nTracks = 0;
        (*wmm).wFormat = 0;
        (*wmm).nDivision = 1;
    }

    if dwRet != 0 {
        (*wmm).nUseCount -= 1;
        if (*wmm).hFile != core::ptr::null_mut() {
            mmioClose((*wmm).hFile, 0);
        }
        (*wmm).hFile = core::ptr::null_mut();
        HeapFree(
            GetProcessHeap(),
            0,
            (*wmm).tracks as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0,
            (*wmm).lpstrElementName as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0,
            (*wmm).lpstrCopyright as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0,
            (*wmm).lpstrName as PVOID,
        );
    } else {
        (*wmm).dwPositionMS = 0;
        (*wmm).dwStatus = (MCI_MODE_STOP as u16);
        if dwFlags & MCI_NOTIFY != 0 {
            MIDI_mciNotify(
                (*lpParms).dwCallback,
                wmm,
                MCI_NOTIFY_SUCCESSFUL,
            );
        }
    }
    return dwRet;
}

unsafe extern "C" fn MIDI_mciStop(
    mut wmm: *mut WINE_MCIMIDI,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_GENERIC_PARMS,
) -> DWORD {
    let mut dwRet: DWORD = 0 as DWORD;
    if (*wmm).dwStatus as ::core::ffi::c_int != MCI_MODE_STOP as ::core::ffi::c_int {
        let mut old: HANDLE = InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*wmm).hCallback) as *mut *mut ::core::ffi::c_void,
            core::ptr::null_mut(),
        ) as HANDLE;
        if !old.is_null() {
            mciDriverNotify(old as HWND, (*wmm).wDevID, MCI_NOTIFY_ABORTED as UINT);
        }
    }
    if (*wmm).dwStatus as ::core::ffi::c_int != MCI_MODE_STOP as ::core::ffi::c_int {
        let mut oldstat: ::core::ffi::c_int = (*wmm).dwStatus as ::core::ffi::c_int;
        (*wmm).dwStatus = MCI_MODE_NOT_READY as WORD;
        if oldstat == MCI_MODE_PAUSE as ::core::ffi::c_int {
            dwRet = midiOutReset((*wmm).hMidi as HMIDIOUT) as DWORD;
        }
        if !(*wmm).hThread.is_null() {
            WaitForSingleObject((*wmm).hThread, INFINITE as DWORD);
        }
    }
    /* sanity reset */
    (*wmm).dwStatus = MCI_MODE_STOP as WORD;
    if dwFlags & MCI_NOTIFY as DWORD != 0
        && !lpParms.is_null()
        && MMSYSERR_NOERROR as DWORD == dwRet
    {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return dwRet;
}

unsafe extern "C" fn MIDI_mciClose(wmm: *mut WINE_MCIMIDI, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {

    if (*wmm).dwStatus != (MCI_MODE_STOP as WORD) {
        /* mciStop handles MCI_NOTIFY_ABORTED */
        MIDI_mciStop(wmm, MCI_WAIT, lpParms);
    }

    (*wmm).nUseCount -= 1;
    if (*wmm).nUseCount == 0 {
        if (*wmm).hFile != core::ptr::null_mut() {
            mmioClose((*wmm).hFile, 0);
            (*wmm).hFile = core::ptr::null_mut();
        }
        if !(*wmm).hThread.is_null() {
            CloseHandle((*wmm).hThread);
            (*wmm).hThread = core::ptr::null_mut();
        }
        HeapFree(GetProcessHeap(), 0, (*wmm).tracks as PVOID);
        HeapFree(GetProcessHeap(), 0, (*wmm).lpstrElementName as PVOID);
        HeapFree(GetProcessHeap(), 0, (*wmm).lpstrCopyright as PVOID);
        HeapFree(GetProcessHeap(), 0, (*wmm).lpstrName as PVOID);
    } else {
        /* Shouldn't happen... nUseCount is negative */
        return MCIERR_INTERNAL;
    }

    if ((dwFlags & MCI_NOTIFY) != 0) && !lpParms.is_null() {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL);
    }
    return 0;
}

unsafe extern "C" fn MIDI_mciFindNextEvent(wmm: *mut WINE_MCIMIDI, hiPulse: LPDWORD) -> *mut MCI_MIDITRACK {
    let mut cnt: WORD;
    let mut nt: WORD;
    let mut mmt: *mut MCI_MIDITRACK;

    *hiPulse = 0xFFFFFFFF as DWORD;
    cnt = 0xFFFF as WORD;
    nt = 0 as WORD;
    while (nt as i32) < (*wmm).nTracks as i32 {
        mmt = (*wmm).tracks.offset(nt as isize);

        'body: {
            if (*mmt).wStatus() == 0 as WORD {
                break 'body;
            }
            if (*mmt).dwEventPulse < *hiPulse {
                *hiPulse = (*mmt).dwEventPulse;
                cnt = nt;
            }
        }
        nt = nt.wrapping_add(1);
    }
    return if cnt == 0xFFFF as WORD {
        core::ptr::null_mut()
    } else {
        (*wmm).tracks.offset(cnt as isize)
    };
}

unsafe extern "C" fn MIDI_player(mut wmm: *mut WINE_MCIMIDI, mut dwFlags: DWORD) -> DWORD {
    let mut dwRet: DWORD = 0;
    let mut doPlay: WORD = 0;
    let mut nt: WORD = 0;
    let mut mmt: *mut MCI_MIDITRACK = core::ptr::null_mut();
    let mut hiPulse: DWORD = 0;
    let mut dwStartMS: DWORD = (*wmm).dwPositionMS;
    let mut oldcb: HANDLE = core::ptr::null_mut();

    /* init tracks */
    nt = (0) as WORD;
    while (nt as i32) < ((*wmm).nTracks as i32) {
        mmt = (*wmm).tracks.add(nt as usize);

        (*mmt).set_wStatus((1) as WORD); /* ok, playing */
        (*mmt).dwIndex = (*mmt).dwFirst;
        if ((*wmm).wFormat as i32) == ((2) as i32)
            && (nt as i32) > ((0) as i32)
        {
            (*mmt).dwEventPulse =
                (*(*wmm).tracks.offset(((nt as i32) - ((1) as i32)) as isize))
                    .dwLength;
        } else {
            (*mmt).dwEventPulse = (0) as DWORD;
        }
        MIDI_mciReadNextEvent(wmm, mmt); /* FIXME == 0 */
        nt = nt.wrapping_add(1);
    }

    dwRet = midiOutOpen(
        (&raw mut (*wmm).hMidi) as LPHMIDIOUT,
        (*wmm).wPort as UINT,
        (0) as DWORD_PTR,
        (0) as DWORD_PTR,
        (CALLBACK_NULL) as DWORD,
    );
    if dwRet != (MMSYSERR_NOERROR) as DWORD {
        return mmr2mci(dwRet);
    }

    (*wmm).dwPulse = (0) as DWORD;
    (*wmm).dwTempo = (500000) as DWORD;
    (*wmm).dwPositionMS = (0) as DWORD;
    (*wmm).wStartedPlaying = (FALSE) as WORD;

    while (*wmm).dwStatus != ((MCI_MODE_STOP) as WORD)
        && (*wmm).dwStatus != ((MCI_MODE_NOT_READY) as WORD)
    {
        /* it seems that in case of multi-threading, gcc is optimizing just a little bit
         * too much. Tell gcc not to optimize status value using volatile.
         */
        while core::ptr::read_volatile(
            &raw const (*(wmm as *mut WINE_MCIMIDI)).dwStatus,
        ) == ((MCI_MODE_PAUSE) as WORD)
        {}

        doPlay = (((*wmm).dwPositionMS >= dwStartMS && (*wmm).dwPositionMS <= (*wmm).dwEndMS)
            as i32) as WORD;

        mmt = MIDI_mciFindNextEvent(wmm, &raw mut hiPulse);
        if mmt.is_null() {
            break; /* no more event on tracks */
        }

        /* if starting playing, then set StartTicks to the value it would have had
         * if play had started at position 0
         */
        if doPlay != 0 && (*wmm).wStartedPlaying == 0 {
            (*wmm).dwStartTicks = GetTickCount()
                .wrapping_sub(MIDI_ConvertPulseToMS(wmm, (*wmm).dwPulse));
            (*wmm).wStartedPlaying = (TRUE) as WORD;
        }

        if hiPulse > (*wmm).dwPulse {
            (*wmm).dwPositionMS = (*wmm)
                .dwPositionMS
                .wrapping_add(MIDI_ConvertPulseToMS(wmm, hiPulse.wrapping_sub((*wmm).dwPulse)));
            if doPlay != 0 {
                let mut togo: DWORD = (*wmm).dwStartTicks.wrapping_add((*wmm).dwPositionMS);
                let mut tc: DWORD = GetTickCount();

                if tc < togo {
                    Sleep(togo.wrapping_sub(tc));
                }
            }
            (*wmm).dwPulse = hiPulse;
        }

        match (LOBYTE!(LOWORD!((*mmt).dwEventData)) as i32) {
            0xF0 | 0xF7 => {
                /* sysex events */
                if ((FIXME_ON!(__wine_dbch_mcimidi)) != 0) {
                    FIXME!("Not handling SysEx events (yet)\n");
                }
            }
            0xFF => {
                /* position after meta data header */
                mmioSeek(
                    (*wmm).hFile,
                    (*mmt).dwIndex.wrapping_add(HIWORD!((*mmt).dwEventData) as DWORD) as LONG,
                    (SEEK_SET) as i32,
                );
                match (HIBYTE!(LOWORD!((*mmt).dwEventData)) as i32) {
                    0x00 => {
                        /* 16-bit sequence number */
                        if ((TRACE_ON!(__wine_dbch_mcimidi)) != 0) {
                            let mut twd: WORD = 0;

                            MIDI_mciReadWord(wmm, &raw mut twd); /* == 0 */
                        }
                    }
                    0x01
                    | 0x02
                    | 0x03
                    | 0x04
                    | 0x05
                    | 0x06
                    | 0x07 => {
                        /* any text */
                        if ((TRACE_ON!(__wine_dbch_mcimidi)) != 0) {
                            let mut buf: [i8; 1024] = [0; 1024];
                            let mut len: WORD = ((*mmt).wEventLength as i32
                                - (HIWORD!((*mmt).dwEventData) as i32))
                                as WORD;
                            let info: [*const i8; 8] = [
                                b"\0".as_ptr() as *const i8,
                                b"Text\0".as_ptr() as *const i8,
                                b"Copyright\0".as_ptr() as *const i8,
                                b"Seq/Trk name\0".as_ptr() as *const i8,
                                b"Instrument\0".as_ptr() as *const i8,
                                b"Lyric\0".as_ptr() as *const i8,
                                b"Marker\0".as_ptr() as *const i8,
                                b"Cue-point\0".as_ptr() as *const i8,
                            ];
                            let mut idx: WORD = HIBYTE!(LOWORD!((*mmt).dwEventData)) as WORD;

                            if (len as usize) >= core::mem::size_of::<[i8; 1024]>() {
                                WARN!("Buffer for text is too small (%u are needed)\n", len);
                                len = (core::mem::size_of::<[i8; 1024]>()
                                    - (1) as usize)
                                    as WORD;
                            }
                            if mmioRead((*wmm).hFile, &raw mut buf as HPSTR, len as LONG)
                                == len as LONG
                            {
                                buf[len as usize] = (0) as i8; /* end string in case */
                            } else {
                                WARN!(
                                    "Couldn't read data for %s\n",
                                    if (idx as i32) < ((8) as i32) {
                                        info[idx as usize]
                                    } else {
                                        b"\0".as_ptr() as *const i8
                                    },
                                );
                            }
                        }
                    }
                    0x20 => {
                        /* MIDI channel (cc) */
                        if ((FIXME_ON!(__wine_dbch_mcimidi)) != 0) {
                            let mut bt: BYTE = 0;

                            MIDI_mciReadByte(wmm, &raw mut bt); /* == 0 */
                            FIXME!(
                                "NIY: MIDI channel=%u, track=%u\n",
                                bt as i32,
                                (*mmt).wTrackNr() as i32,
                            );
                        }
                    }
                    0x21 => {
                        /* MIDI port (pp) */
                        if ((FIXME_ON!(__wine_dbch_mcimidi)) != 0) {
                            let mut bt: BYTE = 0;

                            MIDI_mciReadByte(wmm, &raw mut bt); /* == 0 */
                            FIXME!(
                                "NIY: MIDI port=%u, track=%u\n",
                                bt as i32,
                                (*mmt).wTrackNr() as i32,
                            );
                        }
                    }
                    0x2F => {
                        /* end of track */
                        (*mmt).set_wStatus((0) as WORD);
                    }
                    0x51 => {
                        /* set tempo */
                        /* Tempo is expressed in -seconds per midi quarter note
                         * for format 1 MIDI files, this can only be present on track #0
                         */
                        if ((*mmt).wTrackNr() as i32) != ((0) as i32)
                            && ((*wmm).wFormat as i32) == ((1) as i32)
                        {
                            WARN!(
                                "For format #1 MIDI files, tempo can only be changed on track #0 (%u)\n",
                                (*mmt).wTrackNr() as i32,
                            );
                        } else {
                            let mut tbt: BYTE = 0;
                            let mut value: DWORD = (0) as DWORD;

                            MIDI_mciReadByte(wmm, &raw mut tbt);
                            value = ((tbt as DWORD) << (16)) as DWORD;
                            MIDI_mciReadByte(wmm, &raw mut tbt);
                            value |= ((tbt as DWORD) << (8)) as DWORD;
                            MIDI_mciReadByte(wmm, &raw mut tbt);
                            value |= ((tbt as DWORD) << (0)) as DWORD;
                            (*wmm).dwTempo = value;
                        }
                    }
                    0x54 => {
                        /* (hour) (min) (second) (frame) (fractional-frame) - SMPTE track start */
                        if ((*mmt).wTrackNr() as i32) != ((0) as i32)
                            && ((*wmm).wFormat as i32) == ((1) as i32)
                        {
                            WARN!(
                                "For format #1 MIDI files, SMPTE track start can only be expressed on track #0 (%u)\n",
                                (*mmt).wTrackNr() as i32,
                            );
                        }
                        if (*mmt).dwEventPulse != (0) as DWORD {
                            WARN!(
                                "SMPTE track start can only be expressed at start of track (%lu)\n",
                                (*mmt).dwEventPulse,
                            );
                        } else {
                            let mut h: BYTE = 0;
                            let mut m: BYTE = 0;
                            let mut s: BYTE = 0;
                            let mut f: BYTE = 0;
                            let mut ff: BYTE = 0;

                            MIDI_mciReadByte(wmm, &raw mut h);
                            MIDI_mciReadByte(wmm, &raw mut m);
                            MIDI_mciReadByte(wmm, &raw mut s);
                            MIDI_mciReadByte(wmm, &raw mut f);
                            MIDI_mciReadByte(wmm, &raw mut ff);
                        }
                    }
                    0x58 => {
                        /* file rhythm */
                        if ((TRACE_ON!(__wine_dbch_mcimidi)) != 0) {
                            let mut num: BYTE = 0;
                            let mut den: BYTE = 0;
                            let mut cpmc: BYTE = 0;
                            let mut _32npqn: BYTE = 0;

                            MIDI_mciReadByte(wmm, &raw mut num);
                            MIDI_mciReadByte(wmm, &raw mut den); /* to notate e.g. 6/8 */
                            MIDI_mciReadByte(wmm, &raw mut cpmc); /* number of MIDI clocks per metronome click */
                            MIDI_mciReadByte(wmm, &raw mut _32npqn); /* number of notated 32nd notes per MIDI quarter note */

                            TRACE!(
                                "%u/%u, clock per metronome click=%u, 32nd notes by 1/4 note=%u\n",
                                num as i32,
                                (1 as i32) << (den as i32),
                                cpmc as i32,
                                _32npqn as i32,
                            );
                        }
                    }
                    0x59 => {
                        /* key signature */
                        if ((TRACE_ON!(__wine_dbch_mcimidi)) != 0) {
                            let mut sf: BYTE = 0;
                            let mut mm: BYTE = 0;

                            MIDI_mciReadByte(wmm, &raw mut sf);
                            MIDI_mciReadByte(wmm, &raw mut mm);

                            if (sf as i32) >= ((0x80) as i32) {
                                TRACE!("%d flats\n", -(sf as i8) as i32);
                            } else if (sf as i32) > ((0) as i32) {
                                TRACE!("%d sharps\n", sf as i8 as i32);
                            } else {
                                TRACE!("Key of C\n");
                            }
                            TRACE!(
                                "Mode: %s\n",
                                if (mm as i32) == 0 {
                                    b"major\0".as_ptr() as *const i8
                                } else {
                                    b"minor\0".as_ptr() as *const i8
                                },
                            );
                        }
                    }
                    _ => {
                        WARN!(
                            "Unknown MIDI meta event %02x. Skipping...\n",
                            HIBYTE!(LOWORD!((*mmt).dwEventData)) as i32,
                        );
                    }
                }
            }
            _ => {
                if doPlay != 0 {
                    dwRet = midiOutShortMsg((*wmm).hMidi as HMIDIOUT, (*mmt).dwEventData)
                        as DWORD;
                } else {
                    match (LOBYTE!(LOWORD!((*mmt).dwEventData)) as i32) & ((0xF0) as i32)
                    {
                        MIDI_NOTEON | MIDI_NOTEOFF => {
                            dwRet = (0) as DWORD;
                        }
                        _ => {
                            dwRet = midiOutShortMsg((*wmm).hMidi as HMIDIOUT, (*mmt).dwEventData)
                                as DWORD;
                        }
                    }
                }
            }
        }

        (*mmt).dwIndex = (*mmt).dwIndex.wrapping_add((*mmt).wEventLength as DWORD);
        if (*mmt).dwIndex < (*mmt).dwFirst || (*mmt).dwIndex >= (*mmt).dwLast {
            (*mmt).set_wStatus((0) as WORD);
        }
        if (*mmt).wStatus() != 0 {
            MIDI_mciReadNextEvent(wmm, mmt);
        }
    }

    midiOutReset((*wmm).hMidi as HMIDIOUT);

    dwRet = midiOutClose((*wmm).hMidi as HMIDIOUT) as DWORD;

    if (dwFlags & ((MCI_NOTIFY) as DWORD)) != 0 {
        oldcb = InterlockedExchangePointer(
            &raw mut (*wmm).hCallback as *mut *mut core::ffi::c_void,
            core::ptr::null_mut(),
        ) as HANDLE;
    }

    (*wmm).dwStatus = (MCI_MODE_STOP) as WORD;

    /* Let the potentially asynchronous commands support FAILURE notification. */
    if !oldcb.is_null() {
        mciDriverNotify(
            oldcb as HWND,
            (*wmm).wDevID,
            (if dwRet != 0 {
                (MCI_NOTIFY_FAILURE)
            } else {
                (MCI_NOTIFY_SUCCESSFUL)
            }) as UINT,
        );
    }
    return mmr2mci(dwRet);
}

unsafe extern "system" fn MIDI_Starter(ptr: *mut ::core::ffi::c_void) -> DWORD {
    let mut wmm: *mut WINE_MCIMIDI = ptr as *mut WINE_MCIMIDI;
    return MIDI_player(wmm, MCI_NOTIFY as DWORD);
}

unsafe extern "C" fn ensurePlayerThread(wmm: *mut WINE_MCIMIDI) -> DWORD {
    if true {
        let mut dwRet: DWORD;

        match ((*wmm).dwStatus as ::core::ffi::c_int) as u32 {
            MCI_MODE_PAUSE => {
                return MIDI_mciResume(
                    wmm,
                    0,
                    ::core::ptr::null_mut::<tagMCI_GENERIC_PARMS>(),
                );
            }
            MCI_MODE_PLAY => {
                /* the player was not stopped, use it */
                return 0;
            }
            MCI_MODE_STOP => {}
            _ => {
                return MCIERR_NONAPPLICABLE_FUNCTION;
            }
        }
        (*wmm).dwStatus = MCI_MODE_PLAY as WORD;
        if !(*wmm).hThread.is_null() {
            WaitForSingleObject((*wmm).hThread, INFINITE as DWORD);
            CloseHandle((*wmm).hThread);
            (*wmm).hThread = core::ptr::null_mut();
        }
        (*wmm).hThread = CreateThread(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            0 as DWORD,
            Some(MIDI_Starter),
            wmm as PVOID,
            0 as DWORD,
            ::core::ptr::null_mut::<DWORD>(),
        );
        if (*wmm).hThread.is_null() {
            dwRet = MCIERR_OUT_OF_MEMORY as DWORD;
        } else {
            SetThreadPriority((*wmm).hThread, (THREAD_PRIORITY_TIME_CRITICAL as i32));
            dwRet = 0 as DWORD;
        }
        if dwRet != 0 {
            (*wmm).dwStatus = MCI_MODE_STOP as WORD;
        }
        return dwRet;
    }
    0
}

unsafe extern "C" fn MIDI_mciPlay(wmm: *mut WINE_MCIMIDI, dwFlags: DWORD, lpParms: LPMCI_PLAY_PARMS) -> DWORD {
    let mut dwStartMS: DWORD = 0;
    let mut dwEndMS: DWORD = 0;
    let mut dwRet: DWORD = 0;
    let mut oldcb: HANDLE = core::ptr::null_mut();

    if (*wmm).hFile == core::ptr::null_mut() {
        WARN!("Can't play: no file %s!\n", debugstr_w((*wmm).lpstrElementName));
        return MCIERR_FILE_NOT_FOUND;
    }

    if !lpParms.is_null() && (dwFlags & MCI_TO) != 0 {
        dwEndMS = MIDI_ConvertTimeFormatToMS(wmm, (*lpParms).dwTo);
        /* FIXME: if (dwEndMS > length) return MCIERR_OUTOFRANGE; */
    } else {
        dwEndMS = 0xFFFFFFFF; /* FIXME: dwEndMS = length; */
    }
    if !lpParms.is_null() && (dwFlags & MCI_FROM) != 0 {
        dwStartMS = MIDI_ConvertTimeFormatToMS(wmm, (*lpParms).dwFrom);
    } else {
        dwStartMS = (*wmm).dwPositionMS;
    }
    if dwEndMS < dwStartMS {
        return MCIERR_OUTOFRANGE;
    }

    if (dwFlags & MCI_FROM) != 0 {
        /* Stop with MCI_NOTIFY_ABORTED and set new position. */
        MIDI_mciStop(wmm, MCI_WAIT as DWORD, core::ptr::null_mut());
        (*wmm).dwPositionMS = dwStartMS;
    } /* else use existing player. */
    if (*wmm).dwEndMS != dwEndMS {
        oldcb = InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*wmm).hCallback) as *mut *mut core::ffi::c_void,
            core::ptr::null_mut(),
        ) as HANDLE;
        if !oldcb.is_null() {
            mciDriverNotify(oldcb as HWND, (*wmm).wDevID, MCI_NOTIFY_ABORTED as UINT);
        }
        (*wmm).dwEndMS = dwEndMS;
    }

    if (dwFlags & MCI_NOTIFY) != 0 && !lpParms.is_null() {
        oldcb = InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*wmm).hCallback) as *mut *mut core::ffi::c_void,
            HWND_32!(LOWORD!((*lpParms).dwCallback)) as *mut core::ffi::c_void,
        ) as HANDLE;
        if !oldcb.is_null() {
            mciDriverNotify(oldcb as HWND, (*wmm).wDevID, MCI_NOTIFY_SUPERSEDED as UINT);
        }
    }

    dwRet = ensurePlayerThread(wmm);

    if dwRet == 0 && (dwFlags & MCI_WAIT) != 0 {
        WaitForSingleObject((*wmm).hThread, INFINITE as DWORD);
        GetExitCodeThread((*wmm).hThread, core::ptr::addr_of_mut!(dwRet));
        /* STATUS_PENDING cannot happen. It folds onto MCIERR_UNRECOGNIZED_KEYWORD */
    }
    /* The player thread performs notification at exit. */
    return dwRet;
}

unsafe extern "C" fn MIDI_mciPause(wmm: *mut WINE_MCIMIDI, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    if (*wmm).dwStatus as DWORD == MCI_MODE_PLAY {
        /* stop all notes */
        let mut chn: u32;
        chn = 0;
        while chn < 16 {
            midiOutShortMsg((*wmm).hMidi as HMIDIOUT, (0x78B0 | chn) as DWORD);
            chn = chn.wrapping_add(1);
        }
        (*wmm).dwStatus = MCI_MODE_PAUSE as WORD;
    }
    if (dwFlags & MCI_NOTIFY as DWORD) != 0 && !lpParms.is_null() {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MIDI_mciResume(
    mut wmm: *mut WINE_MCIMIDI,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_GENERIC_PARMS,
) -> DWORD {
    if (*wmm).dwStatus as UINT == MCI_MODE_PAUSE as UINT {
        (*wmm).wStartedPlaying = FALSE as WORD;
        (*wmm).dwStatus = MCI_MODE_PLAY as WORD;
    }
    if (dwFlags & MCI_NOTIFY as DWORD) != 0 && !lpParms.is_null() {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MIDI_mciSet(wmm: *mut WINE_MCIMIDI, dwFlags: DWORD, lpParms: LPMCI_SEQ_SET_PARMS) -> DWORD {
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    if (dwFlags & (MCI_SET_TIME_FORMAT as DWORD)) != 0 {
        if (*lpParms).dwTimeFormat == (MCI_FORMAT_MILLISECONDS as DWORD) {
            TRACE!("MCI_FORMAT_MILLISECONDS !\n");
            (*wmm).dwMciTimeFormat = MCI_FORMAT_MILLISECONDS as DWORD;
        } else if (*lpParms).dwTimeFormat == (MCI_FORMAT_SMPTE_24 as DWORD) {
            TRACE!("MCI_FORMAT_SMPTE_24 !\n");
            (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_24 as DWORD;
        } else if (*lpParms).dwTimeFormat == (MCI_FORMAT_SMPTE_25 as DWORD) {
            TRACE!("MCI_FORMAT_SMPTE_25 !\n");
            (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_25 as DWORD;
        } else if (*lpParms).dwTimeFormat == (MCI_FORMAT_SMPTE_30 as DWORD) {
            TRACE!("MCI_FORMAT_SMPTE_30 !\n");
            (*wmm).dwMciTimeFormat = MCI_FORMAT_SMPTE_30 as DWORD;
        } else {
            WARN!("Bad time format %lu!\n", (*lpParms).dwTimeFormat);
            return MCIERR_BAD_TIME_FORMAT as DWORD;
        }
    }
    if (dwFlags & (MCI_SET_VIDEO as DWORD)) != 0 {
        TRACE!("No support for video !\n");
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if (dwFlags & (MCI_SET_DOOR_OPEN as DWORD)) != 0 {
        TRACE!("No support for door open !\n");
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if (dwFlags & (MCI_SET_DOOR_CLOSED as DWORD)) != 0 {
        TRACE!("No support for door close !\n");
        return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
    }
    if (dwFlags & (MCI_SET_AUDIO as DWORD)) != 0 {
        if (dwFlags & (MCI_SET_ON as DWORD)) != 0 {
            TRACE!("MCI_SET_ON audio !\n");
        } else if (dwFlags & (MCI_SET_OFF as DWORD)) != 0 {
            TRACE!("MCI_SET_OFF audio !\n");
        } else {
            WARN!("MCI_SET_AUDIO without SET_ON or SET_OFF\n");
            return MCIERR_BAD_INTEGER as DWORD;
        }

        if (*lpParms).dwAudio == (MCI_SET_AUDIO_ALL as DWORD) {
            TRACE!("MCI_SET_AUDIO_ALL !\n");
        } else if (*lpParms).dwAudio == (MCI_SET_AUDIO_LEFT as DWORD) {
            TRACE!("MCI_SET_AUDIO_LEFT !\n");
        } else if (*lpParms).dwAudio == (MCI_SET_AUDIO_RIGHT as DWORD) {
            TRACE!("MCI_SET_AUDIO_RIGHT !\n");
        } else {
            WARN!("Unknown audio channel %lu\n", (*lpParms).dwAudio);
        }
    }

    if (dwFlags & (MCI_SEQ_SET_MASTER as DWORD)) != 0 {
        TRACE!("MCI_SEQ_SET_MASTER !\n");
    }
    if (dwFlags & (MCI_SEQ_SET_SLAVE as DWORD)) != 0 {
        TRACE!("MCI_SEQ_SET_SLAVE !\n");
    }
    if (dwFlags & (MCI_SEQ_SET_OFFSET as DWORD)) != 0 {
        TRACE!("MCI_SEQ_SET_OFFSET !\n");
    }
    if (dwFlags & (MCI_SEQ_SET_PORT as DWORD)) != 0 {
        TRACE!("MCI_SEQ_SET_PORT = %ld\n", (*lpParms).dwPort);
        if (((*lpParms).dwPort as UINT16) != (MIDI_MAPPER as UINT16))
            && (((*lpParms).dwPort as UINT16 as UINT) >= midiOutGetNumDevs())
        {
            /* FIXME: input/output port distinction? */
            return MCIERR_SEQ_PORT_NONEXISTENT as DWORD;
        }
        /* FIXME: Native manages to swap the device while playing! */
        (*wmm).wPort = (*lpParms).dwPort as WORD;
    }
    if (dwFlags & (MCI_SEQ_SET_TEMPO as DWORD)) != 0 {
        TRACE!("MCI_SEQ_SET_TEMPO !\n");
    }
    if (dwFlags & (MCI_NOTIFY as DWORD)) != 0 {
        MIDI_mciNotify((*lpParms).dwCallback as DWORD_PTR, wmm, MCI_NOTIFY_SUCCESSFUL as UINT);
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MIDI_mciStatus(wmm: *mut WINE_MCIMIDI, dwFlags: DWORD, lpParms: LPMCI_STATUS_PARMS) -> DWORD {
    let mut ret: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    if (dwFlags & MCI_STATUS_ITEM) != 0 {
        let item: DWORD = (*lpParms).dwItem;
        if item == MCI_STATUS_CURRENT_TRACK {
            /* FIXME in Format 2 */
            (*lpParms).dwReturn = 1;
        } else if item == MCI_STATUS_LENGTH {
            if ((dwFlags & MCI_TRACK) != 0) && (*wmm).wFormat == 2 {
                if (*lpParms).dwTrack >= (*wmm).nTracks as DWORD {
                    return MCIERR_OUTOFRANGE;
                }
                /* FIXME: this is wrong if there is a tempo change inside the file */
                (*lpParms).dwReturn = MIDI_ConvertPulseToMS(
                    wmm,
                    (*(*wmm).tracks.offset((*lpParms).dwTrack as isize)).dwLength,
                ) as DWORD_PTR;
            } else {
                (*lpParms).dwReturn = MIDI_GetMThdLengthMS(wmm) as DWORD_PTR;
            }
            (*lpParms).dwReturn = MIDI_ConvertMSToTimeFormat(wmm, (*lpParms).dwReturn as DWORD) as DWORD_PTR;
            /* FIXME: ret = MCI_COLONIZED4_RETURN if SMPTE */
        } else if item == MCI_STATUS_MODE {
            TRACE!("MCI_STATUS_MODE => %u\n", (*wmm).dwStatus);
            (*lpParms).dwReturn = MAKEMCIRESOURCE!((*wmm).dwStatus, (*wmm).dwStatus) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_STATUS_MEDIA_PRESENT {
            TRACE!("MCI_STATUS_MEDIA_PRESENT => TRUE\n");
            (*lpParms).dwReturn = MAKEMCIRESOURCE!(TRUE, MCI_TRUE) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_STATUS_NUMBER_OF_TRACKS {
            (*lpParms).dwReturn = (if (*wmm).wFormat == 2 {
                (*wmm).nTracks as DWORD_PTR
            } else {
                1 as DWORD_PTR
            }) as DWORD_PTR;
        } else if item == MCI_STATUS_POSITION {
            /* FIXME: check MCI_TRACK == 1 if set */
            (*lpParms).dwReturn = MIDI_ConvertMSToTimeFormat(
                wmm,
                if (dwFlags & MCI_STATUS_START) != 0 {
                    0
                } else {
                    (*wmm).dwPositionMS
                },
            ) as DWORD_PTR;
            /* FIXME: ret = MCI_COLONIZED4_RETURN if SMPTE */
        } else if item == MCI_STATUS_READY {
            (*lpParms).dwReturn = (if (*wmm).dwStatus == (MCI_MODE_NOT_READY as WORD) {
                MAKEMCIRESOURCE!(FALSE, MCI_FALSE)
            } else {
                MAKEMCIRESOURCE!(TRUE, MCI_TRUE)
            }) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_STATUS_TIME_FORMAT {
            (*lpParms).dwReturn = MAKEMCIRESOURCE!((*wmm).dwMciTimeFormat, MCI_FORMAT_RETURN_BASE + ((*wmm).dwMciTimeFormat) as i32) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_SEQ_STATUS_DIVTYPE {
            TRACE!("MCI_SEQ_STATUS_DIVTYPE !\n");
            if (*wmm).nDivision > 0x8000 {
                let hb: BYTE = HIBYTE!((*wmm).nDivision);
                if hb == 0xE8 {
                    (*lpParms).dwReturn = MCI_SEQ_DIV_SMPTE_24 as DWORD_PTR;
                } else if hb == 0xE7 {
                    (*lpParms).dwReturn = MCI_SEQ_DIV_SMPTE_25 as DWORD_PTR;
                } else if hb == 0xE3 {
                    /* -29 */ /* is the MCI constant correct ? */
                    (*lpParms).dwReturn = MCI_SEQ_DIV_SMPTE_30DROP as DWORD_PTR;
                } else if hb == 0xE2 {
                    (*lpParms).dwReturn = MCI_SEQ_DIV_SMPTE_30 as DWORD_PTR;
                } else {
                    FIXME!("There is a bad bad programmer\n");
                }
            } else {
                (*lpParms).dwReturn = MCI_SEQ_DIV_PPQN as DWORD_PTR;
            }
            (*lpParms).dwReturn = MAKEMCIRESOURCE!((*lpParms).dwReturn as DWORD, (*lpParms).dwReturn as DWORD) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_SEQ_STATUS_MASTER {
            TRACE!("MCI_SEQ_STATUS_MASTER !\n");
            (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_SEQ_NONE, MCI_SEQ_NONE_S) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_SEQ_STATUS_SLAVE {
            TRACE!("MCI_SEQ_STATUS_SLAVE !\n");
            (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_SEQ_FILE, MCI_SEQ_FILE_S) as DWORD_PTR;
            ret = MCI_RESOURCE_RETURNED;
        } else if item == MCI_SEQ_STATUS_OFFSET {
            TRACE!("MCI_SEQ_STATUS_OFFSET !\n");
            (*lpParms).dwReturn = 0;
        } else if item == MCI_SEQ_STATUS_PORT {
            if (*wmm).wPort != (MIDI_MAPPER as UINT16) {
                (*lpParms).dwReturn = (*wmm).wPort as DWORD_PTR;
            } else {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!(MIDI_MAPPER, MCI_SEQ_MAPPER_S) as DWORD_PTR;
                ret = MCI_RESOURCE_RETURNED;
            }
        } else if item == MCI_SEQ_STATUS_TEMPO {
            TRACE!("MCI_SEQ_STATUS_TEMPO !\n");
            (*lpParms).dwReturn = (*wmm).dwTempo as DWORD_PTR;
        } else {
            FIXME!("Unknown command %08lX !\n", (*lpParms).dwItem);
            return MCIERR_UNSUPPORTED_FUNCTION;
        }
    } else {
        return MCIERR_MISSING_PARAMETER;
    }

    if ((dwFlags & MCI_NOTIFY) != 0) && HRESULT_CODE!(ret) == 0 {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

unsafe extern "C" fn MIDI_mciGetDevCaps(mut wmm: *mut WINE_MCIMIDI, mut dwFlags: DWORD, mut lpParms: LPMCI_GETDEVCAPS_PARMS) -> DWORD {
    let mut ret: DWORD;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    if (dwFlags & MCI_GETDEVCAPS_ITEM) != 0 {
        match (*lpParms).dwItem {
            MCI_GETDEVCAPS_DEVICE_TYPE => {
                TRACE!("MCI_GETDEVCAPS_DEVICE_TYPE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(MCI_DEVTYPE_SEQUENCER, MCI_DEVTYPE_SEQUENCER)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_HAS_AUDIO => {
                TRACE!("MCI_GETDEVCAPS_HAS_AUDIO !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_HAS_VIDEO => {
                TRACE!("MCI_GETDEVCAPS_HAS_VIDEO !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_USES_FILES => {
                TRACE!("MCI_GETDEVCAPS_USES_FILES !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_COMPOUND_DEVICE => {
                TRACE!("MCI_GETDEVCAPS_COMPOUND_DEVICE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_EJECT => {
                TRACE!("MCI_GETDEVCAPS_CAN_EJECT !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_PLAY => {
                TRACE!("MCI_GETDEVCAPS_CAN_PLAY !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_RECORD => {
                TRACE!("MCI_GETDEVCAPS_CAN_RECORD !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
            }
            MCI_GETDEVCAPS_CAN_SAVE => {
                TRACE!("MCI_GETDEVCAPS_CAN_SAVE !\n");
                (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
                ret = MCI_RESOURCE_RETURNED;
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
    if ((dwFlags & MCI_NOTIFY) != 0) && HRESULT_CODE!(ret) == 0 {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

unsafe extern "C" fn MIDI_mciInfo(wmm: *mut WINE_MCIMIDI, dwFlags: DWORD, lpParms: LPMCI_INFO_PARMSW) -> DWORD {
    let mut str: LPCWSTR = core::ptr::null();
    let mut ret: DWORD = 0;

    if lpParms.is_null() || (*lpParms).lpstrReturn.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    match dwFlags & !(MCI_WAIT | MCI_NOTIFY) {
        MCI_INFO_PRODUCT => {
            str = RUSTCONV_WSTR_77F36988401E.as_ptr();
        }
        MCI_INFO_FILE => {
            str = (*wmm).lpstrElementName;
        }
        MCI_INFO_COPYRIGHT => {
            str = (*wmm).lpstrCopyright;
        }
        MCI_INFO_NAME => {
            str = (*wmm).lpstrName;
        }
        _ => {
            WARN!("Don't know this info command (%lu)\n", dwFlags);
            return MCIERR_MISSING_PARAMETER;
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
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}

unsafe extern "C" fn MIDI_mciSeek(
    mut wmm: *mut WINE_MCIMIDI,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_SEEK_PARMS,
) -> DWORD {
    let mut position: DWORD;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    position = dwFlags & (MCI_SEEK_TO_START | MCI_SEEK_TO_END | MCI_TO);
    if position == 0 {
        return MCIERR_MISSING_PARAMETER;
    }
    if position & (position - 1) != 0 {
        return MCIERR_FLAGS_NOT_COMPATIBLE;
    }

    MIDI_mciStop(wmm, MCI_WAIT, core::ptr::null_mut());

    if dwFlags & MCI_TO != 0 {
        /* FIXME: compare with length */
        (*wmm).dwPositionMS = MIDI_ConvertTimeFormatToMS(wmm, (*lpParms).dwTo);
    } else if dwFlags & MCI_SEEK_TO_START != 0 {
        (*wmm).dwPositionMS = 0;
    } else {
        (*wmm).dwPositionMS = 0xFFFFFFFF; /* FIXME */
    }

    if dwFlags & MCI_NOTIFY != 0 {
        MIDI_mciNotify((*lpParms).dwCallback, wmm, MCI_NOTIFY_SUCCESSFUL);
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn MCIMIDI_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    let mut wmm: *mut WINE_MCIMIDI = core::ptr::null_mut();
    match wMsg {
        DRV_LOAD => return 1 as LRESULT,
        DRV_FREE => return 1 as LRESULT,
        DRV_ENABLE => return 1 as LRESULT,
        DRV_DISABLE => return 1 as LRESULT,
        DRV_QUERYCONFIGURE => return 1 as LRESULT,
        DRV_CONFIGURE => {
            MessageBoxA(
                0 as HWND,
                b"Sample Midi Driver !\0".as_ptr() as LPCSTR,
                b"OSS Driver\0".as_ptr() as LPCSTR,
                MB_OK as UINT,
            );
            return 1 as LRESULT;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        DRV_OPEN => {
            return MIDI_drvOpen(dwParam1 as LPCWSTR, dwParam2 as LPMCI_OPEN_DRIVER_PARMSW)
                as LRESULT;
        }
        DRV_CLOSE => return MIDI_drvClose(dwDevID as DWORD) as LRESULT,
        _ => {}
    }
    if wMsg < DRV_MCI_FIRST as UINT || wMsg > DRV_MCI_LAST as UINT {
        WINE_TRACE!("Sending msg %04x to default driver proc\n", wMsg);
        return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2);
    }

    wmm = MIDI_mciGetOpenDev(dwDevID as MCIDEVICEID, wMsg);
    if wmm.is_null() {
        return MCIERR_INVALID_DEVICE_ID as LRESULT;
    }

    match wMsg {
        MCI_OPEN_DRIVER => {
            return MIDI_mciOpen(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_OPEN_PARMSW)
                as LRESULT;
        }
        MCI_CLOSE_DRIVER => {
            return MIDI_mciClose(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS)
                as LRESULT;
        }
        MCI_PLAY => {
            return MIDI_mciPlay(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_PLAY_PARMS)
                as LRESULT;
        }
        MCI_STOP => {
            return MIDI_mciStop(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS)
                as LRESULT;
        }
        MCI_SET => {
            return MIDI_mciSet(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_SEQ_SET_PARMS)
                as LRESULT;
        }
        MCI_PAUSE => {
            return MIDI_mciPause(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS)
                as LRESULT;
        }
        MCI_RESUME => {
            return MIDI_mciResume(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS)
                as LRESULT;
        }
        MCI_STATUS => {
            return MIDI_mciStatus(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_STATUS_PARMS)
                as LRESULT;
        }
        MCI_GETDEVCAPS => {
            return MIDI_mciGetDevCaps(
                wmm,
                dwParam1 as DWORD,
                dwParam2 as LPMCI_GETDEVCAPS_PARMS,
            ) as LRESULT;
        }
        MCI_INFO => {
            return MIDI_mciInfo(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_INFO_PARMSW)
                as LRESULT;
        }
        MCI_SEEK => {
            return MIDI_mciSeek(wmm, dwParam1 as DWORD, dwParam2 as LPMCI_SEEK_PARMS)
                as LRESULT;
        }
        MCI_OPEN | MCI_CLOSE => {
            WINE_FIXME!("Shouldn't receive a MCI_OPEN or CLOSE message\n");
        }
        _ => {}
    }
    WINE_TRACE!("Unsupported command [0x%x]\n", wMsg);
    return MCIERR_UNSUPPORTED_FUNCTION as LRESULT;
}
