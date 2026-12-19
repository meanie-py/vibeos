// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_508DD5557C0E: [u16; 8] = [0x0073u16, 0x007A, 0x0050, 0x006E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_5714CBC7926F: [u16; 61] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x004D, 0x0075, 0x006C, 0x0074, 0x0069, 0x006D, 0x0065, 0x0064,
    0x0069, 0x0061, 0x005C, 0x004D, 0x0049, 0x0044, 0x0049, 0x004D, 0x0061, 0x0070,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut midiOutPorts: *mut MIDIOUTPORT = ::core::ptr::null::<MIDIOUTPORT>() as *mut MIDIOUTPORT;

static mut numMidiOutPorts: ::core::ffi::c_uint = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(msacm): debug-channel macro, no Rust declaration emitted here.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagMIDIOUTPORT {
    pub name: [WCHAR; (MAXPNAMELEN as _)],
    pub loaded: i32,
    pub hMidi: HMIDIOUT,
    pub uDevID: u16,
    pub lpbPatch: LPBYTE,
    pub aChn: [u32; 16],
}
pub type MIDIOUTPORT = tagMIDIOUTPORT;
pub type PMIDIOUTPORT = *mut MIDIOUTPORT;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagMIDIMAPDATA {
    // C field `self` is a Rust keyword; renamed to `self_`.
    pub self_: *mut tagMIDIMAPDATA,
    pub ChannelMap: [*mut MIDIOUTPORT; 16],
}
pub type MIDIMAPDATA = tagMIDIMAPDATA;
pub type PMIDIMAPDATA = *mut MIDIMAPDATA;

unsafe extern "C" fn MIDIMAP_IsBadData(mut mm: *mut MIDIMAPDATA) -> BOOL {
    if IsBadReadPtr(
        mm as *const core::ffi::c_void,
        (core::mem::size_of::<MIDIMAPDATA>()) as UINT_PTR,
    ) == 0
        && (*mm).self_ == mm
    {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn MIDIMAP_FindPort(name: *const WCHAR, dev: *mut ::core::ffi::c_uint) -> BOOL {
    *dev = 0;
    while *dev < numMidiOutPorts {
        if strcmpW!(
            &raw mut (*midiOutPorts.offset(*dev as isize)).name as *mut WCHAR,
            name,
        ) == 0
        {
            return (TRUE) as BOOL;
        }
        *dev = (*dev).wrapping_add(1);
    }
    /* try the form #nnn */
    if *name as ::core::ffi::c_int == '#' as ::core::ffi::c_int
        && isdigit(
            *name.offset(1) as ::core::ffi::c_int,
        ) != 0
    {
        let mut ptr: *const WCHAR = name.offset(1);
        *dev = 0;
        loop {
            *dev = (*dev)
                .wrapping_mul(10)
                .wrapping_add(*ptr as ::core::ffi::c_uint)
                .wrapping_sub('0' as ::core::ffi::c_uint);
            ptr = ptr.offset(1);
            if !(isdigit(*ptr as ::core::ffi::c_int) != 0) {
                break;
            }
        }
        if *dev < numMidiOutPorts {
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn MIDIMAP_LoadSettingsDefault(mom: *mut MIDIMAPDATA, port: *const WCHAR) -> BOOL {
    let mut i: core::ffi::c_uint;
    let mut dev: core::ffi::c_uint = 0;

    if !port.is_null() && MIDIMAP_FindPort(port, core::ptr::addr_of_mut!(dev)) == 0 {
        ERR!("Registry glitch: couldn't find midi out (%s)\n", wine_dbgstr_w(port));
        dev = 0;
    }

    /* this is necessary when no midi out ports are present */
    if dev >= numMidiOutPorts {
        return (FALSE) as BOOL;
    }
    /* sets default */
    i = 0;
    while i < 16 {
        (*mom).ChannelMap[i as usize] = midiOutPorts.offset(dev as isize) as *mut MIDIOUTPORT;
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn MIDIMAP_LoadSettingsScheme(mom: *mut MIDIMAPDATA, scheme: *const WCHAR) -> BOOL {
    let mut hSchemesKey: HKEY = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut hPortKey: HKEY = core::ptr::null_mut();
    let mut i: u32;
    let mut idx: u32;
    let mut dev: u32 = core::mem::zeroed();
    let mut buffer: [WCHAR; 256] = [0; 256];
    let mut port: [WCHAR; 256] = [0; 256];
    let mut type_0: DWORD = 0;
    let mut size: DWORD;
    let mut mask: DWORD = 0;

    i = 0;
    while i < 16 {
        (*mom).ChannelMap[i as usize] = core::ptr::null_mut();
        i = i.wrapping_add(1);
    }

    if RegOpenKeyA(
        HKEY_LOCAL_MACHINE,
        b"System\\CurrentControlSet\\Control\\MediaProperties\\PrivateProperties\\Midi\\Schemes\0"
            .as_ptr() as LPCSTR,
        core::ptr::addr_of_mut!(hSchemesKey),
    ) != 0
    {
        return (FALSE) as BOOL;
    }
    if RegOpenKeyW(hSchemesKey, scheme as LPCWSTR, core::ptr::addr_of_mut!(hKey)) != 0 {
        RegCloseKey(hSchemesKey);
        return (FALSE) as BOOL;
    }

    idx = 0;
    while RegEnumKeyW(
        hKey,
        idx as DWORD,
        core::ptr::addr_of_mut!(buffer) as LPWSTR,
        core::mem::size_of::<[WCHAR; 256]>() as DWORD,
    ) == 0
    {
        'body: {
            if RegOpenKeyW(
                hKey,
                core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPCWSTR,
                core::ptr::addr_of_mut!(hPortKey),
            ) != 0
            {
                break 'body;
            }

            size = core::mem::size_of::<[WCHAR; 256]>() as DWORD;
            if RegQueryValueExW(
                hPortKey,
                core::ptr::null::<WCHAR>(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(type_0),
                core::ptr::addr_of_mut!(port) as *mut WCHAR as *mut core::ffi::c_void as LPBYTE,
                core::ptr::addr_of_mut!(size),
            ) != 0
            {
                break 'body;
            }

            if !(MIDIMAP_FindPort(
                core::ptr::addr_of_mut!(port) as *mut WCHAR,
                core::ptr::addr_of_mut!(dev),
            ) != 0)
            {
                break 'body;
            }

            size = core::mem::size_of::<DWORD>() as DWORD;
            if RegQueryValueExA(
                hPortKey,
                b"Channels\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(type_0),
                core::ptr::addr_of_mut!(mask) as *mut core::ffi::c_void as LPBYTE,
                core::ptr::addr_of_mut!(size),
            ) != 0
            {
                break 'body;
            }

            i = 0;
            while i < 16 {
                if (mask & (1 << i)) != 0 {
                    if !(*mom).ChannelMap[i as usize].is_null() {
                        ERR!("Quirks in registry, channel %u is mapped twice\n", i);
                    }
                    (*mom).ChannelMap[i as usize] =
                        midiOutPorts.offset(dev as isize) as *mut MIDIOUTPORT;
                }
                i = i.wrapping_add(1);
            }
        }
        idx = idx.wrapping_add(1);
    }

    RegCloseKey(hSchemesKey);
    RegCloseKey(hKey);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn MIDIMAP_LoadSettings(mut mom: *mut MIDIMAPDATA) -> BOOL {
    let mut hUserKey: HKEY = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut err: DWORD;
    let mut ret: BOOL;

    err = RegOpenCurrentUser(KEY_READ as REGSAM, &raw mut hUserKey) as DWORD;
    if err == ERROR_SUCCESS as DWORD {
        err = RegOpenKeyW(
            hUserKey,
            RUSTCONV_WSTR_5714CBC7926F.as_ptr() as LPCWSTR,
            &raw mut hKey,
        ) as DWORD;
        RegCloseKey(hUserKey);
    }

    if err != ERROR_SUCCESS as DWORD {
        ret = MIDIMAP_LoadSettingsDefault(mom, core::ptr::null::<WCHAR>());
    } else {
        let mut type_0: DWORD = 0;
        let mut size: DWORD = 0;
        let mut out: DWORD = 0;
        let mut buffer: [WCHAR; 256 as usize] =
            [0; 256 as usize];

        ret = 2 as BOOL;
        size = core::mem::size_of::<DWORD>() as DWORD;
        if RegQueryValueExA(
            hKey,
            b"UseScheme\0" as *const u8 as LPCSTR,
            0 as LPDWORD,
            &raw mut type_0,
            &raw mut out as *mut core::ffi::c_void as LPBYTE,
            &raw mut size,
        ) == 0
            && out != 0
        {
            static cs: [WCHAR; 14] = [
    0x0043u16, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0053, 0x0063, 0x0068,
    0x0065, 0x006D, 0x0065, 0x0000,
];
            size = core::mem::size_of::<[WCHAR; 256]>() as DWORD;
            if RegQueryValueExW(
                hKey,
                &raw const cs as LPCWSTR,
                0 as LPDWORD,
                &raw mut type_0,
                &raw mut buffer as *mut WCHAR as *mut core::ffi::c_void as LPBYTE,
                &raw mut size,
            ) == 0
            {
                ret = MIDIMAP_LoadSettingsScheme(mom, &raw mut buffer as *mut WCHAR);
                if ret == 0 {
                    ret = MIDIMAP_LoadSettingsDefault(mom, core::ptr::null::<WCHAR>());
                }
            } else {
                ERR!("Wrong registry: UseScheme is active, but no CurrentScheme found\n");
            }
        }
        if ret == 2 as BOOL {
            static ci: [WCHAR; 18] = [
    0x0043u16, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0049, 0x006E, 0x0073,
    0x0074, 0x0072, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000,
];
            size = core::mem::size_of::<[WCHAR; 256]>() as DWORD;
            if RegQueryValueExW(
                hKey,
                &raw const ci as LPCWSTR,
                0 as LPDWORD,
                &raw mut type_0,
                &raw mut buffer as *mut WCHAR as *mut core::ffi::c_void as LPBYTE,
                &raw mut size,
            ) == 0
                && *(&raw mut buffer as *mut WCHAR) != 0
            {
                ret = MIDIMAP_LoadSettingsDefault(mom, &raw mut buffer as *mut WCHAR);
            } else if RegQueryValueExW(
                hKey,
                RUSTCONV_WSTR_508DD5557C0E.as_ptr() as LPCWSTR,
                0 as LPDWORD,
                &raw mut type_0,
                &raw mut buffer as *mut WCHAR as *mut core::ffi::c_void as LPBYTE,
                &raw mut size,
            ) == 0
                && *(&raw mut buffer as *mut WCHAR) != 0
            {
                /* Windows XP and higher setting */
                ret = MIDIMAP_LoadSettingsDefault(mom, &raw mut buffer as *mut WCHAR);
            } else {
                ret = MIDIMAP_LoadSettingsDefault(mom, core::ptr::null::<WCHAR>());
            }
        }
    }
    RegCloseKey(hKey);

    if ret != 0 && ((TRACE_ON!(__wine_dbch_msacm)) != 0) {
        let mut i: core::ffi::c_uint;

        i = 0 as core::ffi::c_uint;
        while i < 16 as core::ffi::c_uint {
            i = i.wrapping_add(1);
        }
    }
    return ret;
}

unsafe extern "C" fn modOpen(
    mut lpdwUser: *mut DWORD_PTR,
    mut lpDesc: LPMIDIOPENDESC,
    mut dwFlags: DWORD,
) -> DWORD {
    let mut mom: *mut MIDIMAPDATA = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ::core::mem::size_of::<MIDIMAPDATA>() as SIZE_T,
    ) as *mut MIDIMAPDATA;
    WINE_TRACE!("(%p %p %08lx)\n", lpdwUser, lpDesc, dwFlags);
    if mom.is_null() {
        return MMSYSERR_NOMEM as DWORD;
    }
    if MIDIMAP_LoadSettings(mom as *mut MIDIMAPDATA) != 0 {
        *lpdwUser = mom as DWORD_PTR;
        (*mom).self_ = mom as *mut tagMIDIMAPDATA;
        return MMSYSERR_NOERROR as DWORD;
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        mom as PVOID,
    );
    return MIDIERR_INVALIDSETUP as DWORD;
}

unsafe extern "C" fn modClose(mom: *mut MIDIMAPDATA) -> DWORD {
    let mut i: UINT;
    let mut ret: DWORD = MMSYSERR_NOERROR;

    if MIDIMAP_IsBadData(mom) != 0 {
        return MMSYSERR_ERROR;
    }

    i = 0;
    while i < 16 {
        let mut t: DWORD = 0;
        if !(*mom).ChannelMap[i as usize].is_null()
            && (*(*mom).ChannelMap[i as usize]).loaded > 0
        {
            t = midiOutClose((*(*mom).ChannelMap[i as usize]).hMidi) as DWORD;
            if t == MMSYSERR_NOERROR {
                (*(*mom).ChannelMap[i as usize]).loaded = 0;
                (*(*mom).ChannelMap[i as usize]).hMidi = core::ptr::null_mut();
            } else if ret == MMSYSERR_NOERROR {
                ret = t;
            }
        }
        i += 1;
    }
    if ret == MMSYSERR_NOERROR {
        HeapFree(GetProcessHeap(), 0, mom as PVOID);
    }
    return ret;
}

unsafe extern "C" fn modLongData(
    mom: *mut MIDIMAPDATA,
    lpMidiHdr: LPMIDIHDR,
    dwParam2: DWORD_PTR,
) -> DWORD {
    let mut chn: WORD = 0;
    let mut ret: DWORD = MMSYSERR_NOERROR as DWORD;
    let mut mh: MIDIHDR = *lpMidiHdr;

    if MIDIMAP_IsBadData(mom) != 0 {
        return MMSYSERR_ERROR as DWORD;
    }

    mh = *lpMidiHdr;
    chn = 0 as WORD;
    while (chn as i32) < 16 as i32 {
        if !(*mom).ChannelMap[chn as usize].is_null()
            && (*(*mom).ChannelMap[chn as usize]).loaded > 0 as i32
        {
            mh.dwFlags = 0 as DWORD;
            midiOutPrepareHeader(
                (*(*mom).ChannelMap[chn as usize]).hMidi,
                &raw mut mh,
                ::core::mem::size_of::<MIDIHDR>() as UINT,
            );
            ret = midiOutLongMsg(
                (*(*mom).ChannelMap[chn as usize]).hMidi,
                &raw mut mh,
                ::core::mem::size_of::<MIDIHDR>() as UINT,
            ) as DWORD;
            midiOutUnprepareHeader(
                (*(*mom).ChannelMap[chn as usize]).hMidi,
                &raw mut mh,
                ::core::mem::size_of::<MIDIHDR>() as UINT,
            );
            if ret != MMSYSERR_NOERROR as DWORD {
                break;
            }
        }
        chn = chn.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn modData(mom: *mut MIDIMAPDATA, mut dwParam: DWORD_PTR) -> DWORD {
    let mut lb: BYTE = LOBYTE!(LOWORD!(dwParam)) as BYTE;
    let mut chn: WORD = (lb as ::core::ffi::c_int & 0x0F as ::core::ffi::c_int) as WORD;
    let mut ret: DWORD = MMSYSERR_NOERROR as DWORD;

    if MIDIMAP_IsBadData(mom) != 0 {
        return MMSYSERR_ERROR as DWORD;
    }

    if (*mom).ChannelMap[chn as usize].is_null() {
        return MMSYSERR_NOERROR as DWORD;
    }

    match lb as ::core::ffi::c_int & 0xF0 as ::core::ffi::c_int {
        0x80
        | 0x90
        | 0xA0
        | 0xB0
        | 0xC0
        | 0xD0
        | 0xE0 => {
            if (*(*mom).ChannelMap[chn as usize]).loaded == 0 {
                if midiOutOpen(
                    core::ptr::addr_of_mut!((*(*mom).ChannelMap[chn as usize]).hMidi),
                    (*(*mom).ChannelMap[chn as usize]).uDevID as UINT,
                    0 as DWORD_PTR,
                    0 as DWORD_PTR,
                    CALLBACK_NULL as DWORD,
                ) == MMSYSERR_NOERROR as MMRESULT
                {
                    (*(*mom).ChannelMap[chn as usize]).loaded = 1 as ::core::ffi::c_int;
                } else {
                    (*(*mom).ChannelMap[chn as usize]).loaded = -(1 as ::core::ffi::c_int);
                }
                /* FIXME: should load here the IDF midi data... and allow channel and
                 * patch mappings
                 */
            }
            if (*(*mom).ChannelMap[chn as usize]).loaded > 0 as ::core::ffi::c_int {
                /* change channel */
                dwParam &= !(0x0F as DWORD_PTR);
                dwParam |= (*(*mom).ChannelMap[chn as usize]).aChn[chn as usize] as DWORD_PTR;

                if ((LOBYTE!(LOWORD!(dwParam)) as ::core::ffi::c_int)
                    & (0xF0 as ::core::ffi::c_int))
                    == 0xC0 as ::core::ffi::c_int /* program change */
                    && !(*(*mom).ChannelMap[chn as usize]).lpbPatch.is_null()
                {
                    let mut patch: BYTE = HIBYTE!(LOWORD!(dwParam)) as BYTE;

                    /* change patch */
                    dwParam &= !(0x0000FF00 as DWORD_PTR);
                    dwParam |= *(*(*mom).ChannelMap[chn as usize])
                        .lpbPatch
                        .offset(patch as isize) as DWORD_PTR;
                }
                ret = midiOutShortMsg((*(*mom).ChannelMap[chn as usize]).hMidi, dwParam as DWORD) as DWORD;
            }
        }
        0xF0 => {
            chn = 0 as WORD;
            while (chn as ::core::ffi::c_int) < 16 as ::core::ffi::c_int {
                if (*(*mom).ChannelMap[chn as usize]).loaded > 0 as ::core::ffi::c_int {
                    ret = midiOutShortMsg((*(*mom).ChannelMap[chn as usize]).hMidi, dwParam as DWORD) as DWORD;
                }
                chn = chn.wrapping_add(1);
            }
        }
        _ => {
            FIXME!("ooch %lx\n", dwParam);
        }
    }

    return ret;
}

unsafe extern "C" fn modPrepare(mut mom: *mut MIDIMAPDATA, mut lpMidiHdr: LPMIDIHDR, mut dwParam2: DWORD_PTR) -> DWORD {
    if MIDIMAP_IsBadData(mom) != 0 {
        return MMSYSERR_ERROR as DWORD;
    }
    if (*lpMidiHdr).dwFlags & (MHDR_ISSTRM | MHDR_PREPARED) as DWORD != 0 {
        return MMSYSERR_INVALPARAM as DWORD;
    }
    (*lpMidiHdr).dwFlags |= MHDR_PREPARED as DWORD;
    return MMSYSERR_NOERROR as DWORD;
}

unsafe extern "C" fn modUnprepare(
    mom: *mut MIDIMAPDATA,
    lpMidiHdr: LPMIDIHDR,
    dwParam2: DWORD_PTR,
) -> DWORD {
    if MIDIMAP_IsBadData(mom) != 0 {
        return MMSYSERR_ERROR as DWORD;
    }
    if ((*lpMidiHdr).dwFlags & (MHDR_ISSTRM as DWORD) != 0)
        || ((*lpMidiHdr).dwFlags & (MHDR_PREPARED as DWORD) == 0)
    {
        return MMSYSERR_INVALPARAM as DWORD;
    }

    (*lpMidiHdr).dwFlags &= !(MHDR_PREPARED as DWORD);
    return MMSYSERR_NOERROR as DWORD;
}

unsafe extern "C" fn modGetDevCaps(wDevID: UINT, mom: *mut MIDIMAPDATA, lpMidiCaps: LPMIDIOUTCAPSW, size: DWORD_PTR) -> DWORD {
    static name: [WCHAR; 17] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x0020, 0x006D, 0x0069, 0x0064, 0x0069, 0x0020,
    0x006D, 0x0061, 0x0070, 0x0070, 0x0065, 0x0072, 0x0000,
];
    (*lpMidiCaps).wMid = 0x00FF;
    (*lpMidiCaps).wPid = 0x0001;
    (*lpMidiCaps).vDriverVersion = 0x0100;
    lstrcpyW(
        &raw mut (*lpMidiCaps).szPname as LPWSTR,
        &raw const name as LPCWSTR,
    );
    (*lpMidiCaps).wTechnology = (MOD_MAPPER as u16);
    (*lpMidiCaps).wVoices = 0;
    (*lpMidiCaps).wNotes = 0;
    (*lpMidiCaps).wChannelMask = 0xFFFF;
    (*lpMidiCaps).dwSupport = 0;

    return MMSYSERR_NOERROR;
}

unsafe extern "C" fn modReset(mom: *mut MIDIMAPDATA) -> DWORD {
    let mut chn: WORD = 0;
    let mut ret: DWORD = MMSYSERR_NOERROR;
    if MIDIMAP_IsBadData(mom) != 0 {
        return MMSYSERR_ERROR;
    }
    while chn < 16 {
        if !(*mom).ChannelMap[chn as usize].is_null()
            && (*(*mom).ChannelMap[chn as usize]).loaded > 0
        {
            ret = midiOutReset((*(*mom).ChannelMap[chn as usize]).hMidi);
            if ret != MMSYSERR_NOERROR {
                break;
            }
        }
        chn = chn.wrapping_add(1);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MIDIMAP_modMessage(
    wDevID: UINT,
    wMsg: UINT,
    dwUser: DWORD_PTR,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> DWORD {
    TRACE!("(%u, %04X, %08lX, %08lX, %08lX);\n", wDevID, wMsg, dwUser, dwParam1, dwParam2);
    match wMsg {
        DRVM_INIT | DRVM_EXIT | DRVM_ENABLE | DRVM_DISABLE => {
            /* FIXME: Pretend this is supported */
            return 0;
        }

        MODM_OPEN => {
            return modOpen(dwUser as *mut DWORD_PTR, dwParam1 as LPMIDIOPENDESC, dwParam2 as DWORD);
        }
        MODM_CLOSE => {
            return modClose(dwUser as *mut MIDIMAPDATA);
        }

        MODM_DATA => {
            return modData(dwUser as *mut MIDIMAPDATA, dwParam1);
        }
        MODM_LONGDATA => {
            return modLongData(dwUser as *mut MIDIMAPDATA, dwParam1 as LPMIDIHDR, dwParam2);
        }
        MODM_PREPARE => {
            return modPrepare(dwUser as *mut MIDIMAPDATA, dwParam1 as LPMIDIHDR, dwParam2);
        }
        MODM_UNPREPARE => {
            return modUnprepare(dwUser as *mut MIDIMAPDATA, dwParam1 as LPMIDIHDR, dwParam2);
        }
        MODM_RESET => {
            return modReset(dwUser as *mut MIDIMAPDATA);
        }

        MODM_GETDEVCAPS => {
            return modGetDevCaps(wDevID, dwUser as *mut MIDIMAPDATA, dwParam1 as LPMIDIOUTCAPSW, dwParam2);
        }
        MODM_GETNUMDEVS => {
            return 1;
        }
        MODM_GETVOLUME => {
            return MMSYSERR_NOTSUPPORTED;
        }
        MODM_SETVOLUME => {
            return MMSYSERR_NOTSUPPORTED;
        }
        _ => {
            FIXME!("unknown message %d!\n", wMsg);
        }
    }
    return MMSYSERR_NOTSUPPORTED;
}

unsafe extern "C" fn MIDIMAP_drvOpen(str: LPSTR) -> LRESULT {
    let mut moc: MIDIOUTCAPSW = core::mem::zeroed();
    let mut dev: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;

    if !midiOutPorts.is_null() {
        return 0 as LRESULT;
    }

    numMidiOutPorts = midiOutGetNumDevs() as ::core::ffi::c_uint;
    midiOutPorts = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (numMidiOutPorts as SIZE_T).wrapping_mul(core::mem::size_of::<MIDIOUTPORT>() as SIZE_T),
    ) as *mut MIDIOUTPORT;

    dev = 0 as ::core::ffi::c_uint;
    while dev < numMidiOutPorts {
        if midiOutGetDevCapsW(
            dev as UINT_PTR,
            &raw mut moc,
            core::mem::size_of::<MIDIOUTCAPSW>() as UINT,
        ) == 0 as u32
        {
            strcpyW!(
                &raw mut (*midiOutPorts.add(dev as usize)).name as *mut WCHAR,
                &raw mut moc.szPname as *mut WCHAR,
            );
            (*midiOutPorts.add(dev as usize)).loaded = 0 as ::core::ffi::c_int;
            (*midiOutPorts.add(dev as usize)).hMidi = (0 as usize) as HMIDIOUT;
            (*midiOutPorts.add(dev as usize)).uDevID = dev as ::core::ffi::c_ushort;
            (*midiOutPorts.add(dev as usize)).lpbPatch = core::ptr::null_mut();
            i = 0 as ::core::ffi::c_uint;
            while i < 16 as ::core::ffi::c_uint {
                (*midiOutPorts.add(dev as usize)).aChn[i as usize] = i;
                i = i.wrapping_add(1);
            }
        } else {
            (*midiOutPorts.add(dev as usize)).loaded = -(1 as ::core::ffi::c_int);
        }
        dev = dev.wrapping_add(1);
    }

    return 1 as LRESULT;
}

unsafe extern "C" fn MIDIMAP_drvClose(dwDevID: DWORD_PTR) -> LRESULT {
    if !midiOutPorts.is_null() {
        HeapFree(GetProcessHeap(), 0 as DWORD, midiOutPorts as PVOID);
        midiOutPorts = ::core::ptr::null_mut::<MIDIOUTPORT>();
        return 1 as LRESULT;
    }
    return 0 as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn MIDIMAP_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    match wMsg {
        DRV_LOAD => return 1 as LRESULT,
        DRV_FREE => return 1 as LRESULT,
        DRV_OPEN => return MIDIMAP_drvOpen(dwParam1 as LPSTR),
        DRV_CLOSE => return MIDIMAP_drvClose(dwDevID),
        DRV_ENABLE => return 1 as LRESULT,
        DRV_DISABLE => return 1 as LRESULT,
        DRV_QUERYCONFIGURE => return 1 as LRESULT,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"MIDIMAP MultiMedia Driver !\0" as *const u8 as LPCSTR,
                b"OSS Driver\0" as *const u8 as LPCSTR,
                MB_OK,
            );
            return 1 as LRESULT;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        _ => {
            return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2);
        }
    }
}
