use crate::dmusic::buffer::DMUSIC_CreateDirectMusicBufferImpl;
use crate::dmusic::dmobject::debugstr_dmguid;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_C69EF3C3D418: [u16; 18] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0053, 0x006F, 0x0075, 0x006E,
    0x0064, 0x0020, 0x0043, 0x006C, 0x006F, 0x0063, 0x006B, 0x0000,
];
pub static RUSTCONV_WSTR_FE950BB85481: [u16; 13] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0020, 0x0043, 0x006C, 0x006F,
    0x0063, 0x006B, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmusic): debug-channel macro, replaced by the crate's DPRINT1!/ERR!/WARN! macros.

#[repr(C)]
pub struct master_clock {
    pub IReferenceClock_iface: IReferenceClock,
    pub ref_: LONG,
    pub freq: f64,
    pub last_time: REFERENCE_TIME,
}
unsafe extern "C" fn impl_from_IReferenceClock(iface: *mut IReferenceClock) -> *mut master_clock {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(master_clock, IReferenceClock_iface)) as *mut master_clock;
}

unsafe extern "system" fn master_IReferenceClock_QueryInterface(iface: *mut IReferenceClock, riid: *const GUID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IReferenceClock)) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
    } else {
        WARN!("no interface for %s\n", debugstr_dmguid(riid));
        *ret_iface = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IReferenceClock_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn master_IReferenceClock_AddRef(iface: *mut IReferenceClock) -> ULONG {
    let mut This: *mut master_clock = impl_from_IReferenceClock(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p) ref = %lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn master_IReferenceClock_Release(iface: *mut IReferenceClock) -> ULONG {
    let This: *mut master_clock = impl_from_IReferenceClock(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn master_IReferenceClock_GetTime(iface: *mut IReferenceClock, time: *mut REFERENCE_TIME) -> HRESULT {
    let This: *mut master_clock = impl_from_IReferenceClock(iface);
    let mut counter: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL `time` and faults (modrun dmusic's
    // `invalid` case); IReferenceClock::GetTime's contract is E_POINTER for it.
    if time.is_null() {
        return E_POINTER;
    }
    QueryPerformanceCounter(core::ptr::addr_of_mut!(counter));
    *time =((counter.QuadPart as f64) * (*This).freq) as REFERENCE_TIME;
    hr = if *time == (*This).last_time { S_FALSE } else { S_OK };
    (*This).last_time = *time;

    return hr;
}
unsafe extern "system" fn master_IReferenceClock_AdviseTime(
    iface: *mut IReferenceClock,
    base: REFERENCE_TIME,
    offset: REFERENCE_TIME,
    event: HEVENT,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    // FIXME("(%p, %I64d, %I64d, %#Ix, %p): stub\n", iface, base, offset, event, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn master_IReferenceClock_AdvisePeriodic(
    iface: *mut IReferenceClock,
    start: REFERENCE_TIME,
    period: REFERENCE_TIME,
    semaphore: HSEMAPHORE,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    // FIXME("(%p, %I64d, %I64d, %#Ix, %p): stub\n", iface, start, period, semaphore, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn master_IReferenceClock_Unadvise(
    iface: *mut IReferenceClock,
    cookie: DWORD_PTR,
) -> HRESULT {
    // FIXME("(%p, %#Ix): stub\n", iface, cookie);
    E_NOTIMPL
}

unsafe extern "C" fn master_clock_create(clock: *mut *mut IReferenceClock) -> HRESULT {
    let mut obj: *mut master_clock;
    let mut freq: LARGE_INTEGER = core::mem::zeroed();

    obj = calloc(1, (core::mem::size_of::<master_clock>() as size_t) as _) as *mut master_clock;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }

    (*obj).IReferenceClock_iface.lpVtbl = core::ptr::addr_of!(master_clock_vtbl);
    (*obj).ref_ = 1;
    QueryPerformanceFrequency(core::ptr::addr_of_mut!(freq));
    (*obj).freq = 10000000.0f64 / freq.QuadPart as f64;

    *clock = core::ptr::addr_of_mut!((*obj).IReferenceClock_iface);

    return S_OK;
}

unsafe extern "C" fn impl_from_IDirectMusic8(iface: *mut IDirectMusic8) -> *mut IDirectMusic8Impl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IDirectMusic8Impl, IDirectMusic8_iface)) as *mut IDirectMusic8Impl;
}

unsafe extern "system" fn IDirectMusic8Impl_QueryInterface(iface: LPDIRECTMUSIC8, riid: REFIID, ret_iface: *mut LPVOID) -> HRESULT {
    let This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusic))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusic2))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusic8))) != 0)
    {
        IDirectMusic8_AddRef(iface as *mut IDirectMusic8);
        *ret_iface = iface as LPVOID;
        return S_OK;
    }

    *ret_iface = core::ptr::null_mut();

    WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ret_iface);

    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectMusic8Impl_AddRef(iface: LPDIRECTMUSIC8) -> ULONG {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn IDirectMusic8Impl_Release(iface: LPDIRECTMUSIC8) -> ULONG {
    let This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        IReferenceClock_Release((*This).master_clock);
        if !(*This).dsound.is_null() {
            IDirectSound_Release((*This).dsound);
        }
        free(((*This).system_ports).cast());
        // Diverges from the C: MIDI ports leave `ports` on release (port.rs), so any still
        // alive must stop pointing here before it is freed.
        for i in 0..(*This).num_ports as usize {
            crate::dmusic::port::midi_port_orphan(*(*This).ports.add(i));
        }
        free(((*This).ports).cast());
        free((This).cast());
    }

    return ref_0;
}
unsafe extern "system" fn IDirectMusic8Impl_EnumPort(iface: LPDIRECTMUSIC8, index: DWORD, port_caps: LPDMUS_PORTCAPS) -> HRESULT {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);

    if port_caps.is_null() {
        return E_POINTER;
    }

    if index >= (*This).num_system_ports as DWORD {
        return S_FALSE;
    }

    *port_caps = (*(*This).system_ports.offset(index as isize)).caps;

    return S_OK;
}

unsafe extern "system" fn IDirectMusic8Impl_CreateMusicBuffer(iface: LPDIRECTMUSIC8, buffer_desc: LPDMUS_BUFFERDESC, buffer: *mut LPDIRECTMUSICBUFFER, unkouter: LPUNKNOWN) -> HRESULT {
    let This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);

    if !unkouter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    if buffer_desc.is_null() || buffer.is_null() {
        return E_POINTER;
    }

    return DMUSIC_CreateDirectMusicBufferImpl(buffer_desc, buffer as LPVOID as *mut LPVOID);
}
unsafe extern "system" fn IDirectMusic8Impl_CreatePort(iface: LPDIRECTMUSIC8, rclsid_port: *const CLSID, port_params: LPDMUS_PORTPARAMS, port: *mut LPDIRECTMUSICPORT, unkouter: LPUNKNOWN) -> HRESULT {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8) as *mut IDirectMusic8Impl;
    let mut i: ::core::ffi::c_int = 0;
    let mut port_caps: DMUS_PORTCAPS = core::mem::zeroed::<DMUS_PORTCAPS>();
    let mut new_port: *mut IDirectMusicPort = ::core::ptr::null_mut::<IDirectMusicPort>();
    let mut hr: HRESULT = 0;
    let mut default_port: GUID = core::mem::zeroed::<GUID>();
    let mut request_port: *const GUID = rclsid_port as *const GUID;

    if rclsid_port.is_null() || port.is_null() {
        return E_POINTER as HRESULT;
    }
    if port_params.is_null() {
        return E_INVALIDARG as HRESULT;
    }
    if !unkouter.is_null() {
        return CLASS_E_NOAGGREGATION as HRESULT;
    }
    if (*This).dsound.is_null() {
        return DMUS_E_DSOUND_NOT_SET as HRESULT;
    }

    if TRACE_ON!(__wine_dbch_dmusic) != 0 {
        dump_DMUS_PORTPARAMS(port_params);
    }

    ZeroMemory!(&raw mut port_caps as *mut ::core::ffi::c_void, core::mem::size_of::<DMUS_PORTCAPS>() as usize);
    port_caps.dwSize = core::mem::size_of::<DMUS_PORTCAPS>() as DWORD;

    if IsEqualGUID!(request_port, &raw const GUID_NULL) != false {
        hr = IDirectMusic8_GetDefaultPort(iface, &raw mut default_port);
        if hr < 0 as HRESULT {
            return hr;
        }
        request_port = &raw mut default_port;
    }

    i = 0 as ::core::ffi::c_int;
    while S_FALSE as HRESULT != IDirectMusic8Impl_EnumPort(iface, i as DWORD, &raw mut port_caps) {
        if IsEqualCLSID!(request_port, &raw const port_caps.guidPort) != 0 {
            hr = ((*(*This).system_ports.offset(i as isize)).create.unwrap_unchecked())(
                This,
                port_params as *mut DMUS_PORTPARAMS,
                &raw mut port_caps,
                &raw mut new_port,
            );
            if hr < 0 as HRESULT {
                *port = ::core::ptr::null_mut::<IDirectMusicPort>();
                return hr;
            }
            (*This).num_ports += 1;
            (*This).ports = realloc(
                (*This).ports as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut IDirectMusicPort>() as usize).wrapping_mul((*This).num_ports as usize),
            ) as *mut *mut IDirectMusicPort;
            let fresh15 = (*This).ports.offset(((*This).num_ports - 1 as ::core::ffi::c_int) as isize);
            *fresh15 = new_port;
            *port = new_port as LPDIRECTMUSICPORT;
            return S_OK as HRESULT;
        }
        i += 1;
    }

    return E_NOINTERFACE as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn dmusic_remove_port(dmusic: *mut IDirectMusic8Impl, port: *mut IDirectMusicPort) {
    let mut found: BOOL = (FALSE) as BOOL;
    let mut i: ::core::ffi::c_int = 0;
    while i < (*dmusic).num_ports {
        if *(*dmusic).ports.offset(i as isize) == port {
            found = (TRUE) as BOOL;
            break;
        }
        i += 1;
    }
    if found == 0 {
        ERR!("Port %p not found in ports array.\n", port);
        return;
    }
    (*dmusic).num_ports -= 1;
    if (*dmusic).num_ports == 0 {
        free((*dmusic).ports as *mut ::core::ffi::c_void);
        (*dmusic).ports = ::core::ptr::null_mut::<*mut IDirectMusicPort>();
        return;
    }
    memmove(
        (*dmusic).ports.offset(i as isize) as *mut ::core::ffi::c_void,
        (*dmusic).ports.offset((i + 1) as isize) as *const ::core::ffi::c_void,
        (((*dmusic).num_ports - i) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut IDirectMusicPort>()),
    );
    (*dmusic).ports = realloc(
        (*dmusic).ports as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<*mut IDirectMusicPort>()).wrapping_mul((*dmusic).num_ports as usize),
    ) as *mut *mut IDirectMusicPort;
}

unsafe extern "system" fn IDirectMusic8Impl_EnumMasterClock(
    iface: LPDIRECTMUSIC8,
    index: DWORD,
    clock_info: LPDMUS_CLOCKINFO,
) -> HRESULT {
    if clock_info.is_null() {
        return E_POINTER;
    }

    if index > 1 {
        return S_FALSE;
    }

    if index == 0 {
        let guid_system_clock: GUID = GUID {
            Data1: 0x58d58419,
            Data2: 0x71b4,
            Data3: 0x11d1,
            Data4: [
                0xa7,
                0x4c,
                0x00,
                0x00,
                0xf8,
                0x75,
                0xac,
                0x12,
            ],
        };

        (*clock_info).ctType = 0;
        (*clock_info).guidClock = guid_system_clock;
        lstrcpyW(
            &raw mut (*clock_info).wszDescription as LPWSTR,
            RUSTCONV_WSTR_FE950BB85481.as_ptr(),
        );
    } else {
        let guid_dsound_clock: GUID = GUID {
            Data1: 0x58d58420,
            Data2: 0x71b4,
            Data3: 0x11d1,
            Data4: [
                0xa7,
                0x4c,
                0x00,
                0x00,
                0xf8,
                0x75,
                0xac,
                0x12,
            ],
        };

        (*clock_info).ctType = 0;
        (*clock_info).guidClock = guid_dsound_clock;
        lstrcpyW(
            &raw mut (*clock_info).wszDescription as LPWSTR,
            RUSTCONV_WSTR_C69EF3C3D418.as_ptr(),
        );
    }

    return S_OK;
}

unsafe extern "system" fn IDirectMusic8Impl_GetMasterClock(iface: LPDIRECTMUSIC8, guid_clock: LPGUID, reference_clock: *mut *mut IReferenceClock) -> HRESULT {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);

    if !guid_clock.is_null() {
        *guid_clock = GUID_NULL;
    }
    if !reference_clock.is_null() {
        *reference_clock = (*This).master_clock;
        IReferenceClock_AddRef(*reference_clock);
    }

    return S_OK;
}

unsafe extern "system" fn IDirectMusic8Impl_SetMasterClock(iface: LPDIRECTMUSIC8, rguidClock: *const GUID) -> HRESULT {
    let This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);

    FIXME!("(%p)->(%s): stub\n", This, debugstr_dmguid(rguidClock));

    return S_OK;
}

unsafe extern "system" fn IDirectMusic8Impl_Activate(iface: LPDIRECTMUSIC8, enable: BOOL) -> HRESULT {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface);
    let mut i: i32;
    let mut hr: HRESULT;

    i = 0;
    while i < (*This).num_ports {
        hr = IDirectMusicPort_Activate(*(*This).ports.offset(i as isize), enable);
        if ((hr) < 0) {
            return hr;
        }
        i += 1;
    }

    return S_OK;
}

unsafe extern "system" fn IDirectMusic8Impl_GetDefaultPort(iface: LPDIRECTMUSIC8, guid_port: LPGUID) -> HRESULT {
    let This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface);
    let mut hkGUID: HKEY = core::ptr::null_mut();
    let mut returnTypeGUID: DWORD = 0;
    let mut sizeOfReturnBuffer: DWORD = 50;
    let mut returnBuffer: [i8; 51] = [0; 51];
    let mut defaultPortGUID: GUID = core::mem::zeroed::<GUID>();
    // Diverges from the C, which stores through a NULL `guid_port` on both paths and faults
    // (modrun dmusic's `invalid` case); the contract is E_POINTER for it.
    if guid_port.is_null() {
        return E_POINTER;
    }
    let mut buff: [WCHAR; 51] = [0; 51];

    TRACE!("(%p)->(%p)\n", This, guid_port);

    if (RegOpenKeyExA(
        HKEY_LOCAL_MACHINE,
        b"Software\\Microsoft\\DirectMusic\\Defaults\0".as_ptr() as LPCSTR,
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::addr_of_mut!(hkGUID),
    ) != (ERROR_SUCCESS as i32))
        || (RegQueryValueExA(
            hkGUID,
            b"DefaultOutputPort\0".as_ptr() as LPCSTR,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(returnTypeGUID),
            core::ptr::addr_of_mut!(returnBuffer) as *mut i8 as LPBYTE,
            core::ptr::addr_of_mut!(sizeOfReturnBuffer),
        ) != (ERROR_SUCCESS as i32))
    {
        WARN!(": registry entry missing\n");
        *guid_port = CLSID_DirectMusicSynth;
        return S_OK;
    }
    /* FIXME: Check return types to ensure we're interpreting data right */
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(returnBuffer) as *mut i8 as LPCSTR,
        -(1),
        core::ptr::addr_of_mut!(buff) as LPWSTR,
        ARRAY_SIZE!(buff) as core::ffi::c_int,
    );
    CLSIDFromString(
        core::ptr::addr_of_mut!(buff) as *mut WCHAR as LPCOLESTR,
        core::ptr::addr_of_mut!(defaultPortGUID),
    );
    *guid_port = defaultPortGUID;

    return S_OK;
}

unsafe extern "system" fn IDirectMusic8Impl_SetDirectSound(iface: *mut IDirectMusic8, dsound: *mut IDirectSound, hwnd: HWND) -> HRESULT {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface);
    let mut hr: HRESULT = 0;
    let mut i: i32;

    i = 0;
    while i < (*This).num_ports {
        hr = IDirectMusicPort_SetDirectSound(*(*This).ports.offset(i as isize), core::ptr::null_mut(), core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }
        i += 1;
    }

    if !(*This).dsound.is_null() {
        IDirectSound_Release((*This).dsound);
    }

    if dsound.is_null() {
        hr = DirectSoundCreate8(core::ptr::null(), core::ptr::addr_of_mut!((*This).dsound) as *mut LPDIRECTSOUND8, core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }
        hr = IDirectSound_SetCooperativeLevel(
            (*This).dsound,
            if !hwnd.is_null() { hwnd } else { GetForegroundWindow() },
            DSSCL_PRIORITY as DWORD,
        );
        if hr < 0 {
            IDirectSound_Release((*This).dsound);
            (*This).dsound = core::ptr::null_mut();
        }
        return hr;
    }

    IDirectSound_AddRef(dsound);
    (*This).dsound = dsound;

    return S_OK;
}
unsafe extern "system" fn IDirectMusic8Impl_SetExternalMasterClock(iface: LPDIRECTMUSIC8, clock: *mut IReferenceClock) -> HRESULT {
    let mut This: *mut IDirectMusic8Impl = impl_from_IDirectMusic8(iface as *mut IDirectMusic8);
    WINE_FIXME!("(%p)->(%p): stub\n", This, clock);
    return S_OK;
}

unsafe extern "C" fn create_system_ports_list(mut object: *mut IDirectMusic8Impl) {
    static emulated: [WCHAR; 12] = [
    0x0020u16, 0x005B, 0x0045, 0x006D, 0x0075, 0x006C, 0x0061, 0x0074, 0x0065, 0x0064,
    0x005D, 0x0000,
];
    let mut port: *mut port_info = ::core::ptr::null_mut::<port_info>();
    let mut nb_ports: ULONG = 0;
    let mut nb_midi_out: ULONG = 0;
    let mut nb_midi_in: ULONG = 0;
    let mut caps_out: MIDIOUTCAPSW = tagMIDIOUTCAPSW {
        wMid: 0,
        wPid: 0,
        vDriverVersion: 0,
        szPname: [0; 32],
        wTechnology: 0,
        wVoices: 0,
        wNotes: 0,
        wChannelMask: 0,
        dwSupport: 0,
    };
    let mut caps_in: MIDIINCAPSW = tagMIDIINCAPSW {
        wMid: 0,
        wPid: 0,
        vDriverVersion: 0,
        szPname: [0; 32],
        dwSupport: 0,
    };
    let mut synth: *mut IDirectMusicSynth8 = ::core::ptr::null_mut::<IDirectMusicSynth8>();
    let mut hr: HRESULT = 0;
    let mut i: ULONG = 0;

    nb_midi_out = midiOutGetNumDevs() as ULONG;
    nb_midi_in = midiInGetNumDevs() as ULONG;
    nb_ports = 1 + nb_midi_out + nb_midi_in + 1;

    (*object).system_ports = malloc(
        (nb_ports as usize).wrapping_mul(core::mem::size_of::<port_info>()),
    ) as *mut port_info;
    port = (*object).system_ports;
    if (*object).system_ports.is_null() {
        return;
    }

    i = 0 as ULONG;
    while i < nb_ports.wrapping_sub(1 as ULONG) {
        (*(*object).system_ports.offset(i as isize)).caps.dwSize =
            core::mem::size_of::<DMUS_PORTCAPS>() as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.dwType =
            DMUS_PORT_WINMM_DRIVER as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.dwMemorySize =
            0 as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.dwMaxChannelGroups =
            1 as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.dwMaxVoices =
            0 as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.dwMaxAudioChannels =
            0 as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.dwEffectFlags =
            DMUS_EFFECT_NONE as DWORD;
        (*(*object).system_ports.offset(i as isize)).caps.guidPort = IID_IUnknown;
        (*(*object).system_ports.offset(i as isize)).caps.guidPort.Data1 =
            (i.wrapping_add(1 as ULONG)) as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }

    (*port).device = MIDI_MAPPER as ULONG;
    (*port).create = Some(
        midi_out_port_create
            as unsafe extern "C" fn(
                *mut IDirectMusic8Impl,
                *mut DMUS_PORTPARAMS,
                *mut DMUS_PORTCAPS,
                *mut *mut IDirectMusicPort,
            ) -> HRESULT,
    )
        as Option<
            unsafe extern "C" fn(
                *mut IDirectMusic8Impl,
                *mut DMUS_PORTPARAMS,
                *mut DMUS_PORTCAPS,
                *mut *mut IDirectMusicPort,
            ) -> HRESULT,
        >;
    midiOutGetDevCapsW(
        MIDI_MAPPER as UINT_PTR,
        &raw mut caps_out,
        core::mem::size_of::<MIDIOUTCAPSW>() as UINT,
    );
    lstrcpyW(
        &raw mut (*port).caps.wszDescription as LPWSTR,
        &raw mut caps_out.szPname as *mut WCHAR as LPCWSTR,
    );
    lstrcatW(
        &raw mut (*port).caps.wszDescription as LPWSTR,
        &raw const emulated as LPCWSTR,
    );
    (*port).caps.dwFlags = DMUS_PC_SHAREABLE as DWORD;
    (*port).caps.dwClass = DMUS_PC_OUTPUTCLASS as DWORD;
    port = port.offset(1);

    i = 0 as ULONG;
    while i < nb_midi_out {
        (*port).device = i;
        (*port).create = Some(
            midi_out_port_create
                as unsafe extern "C" fn(
                    *mut IDirectMusic8Impl,
                    *mut DMUS_PORTPARAMS,
                    *mut DMUS_PORTCAPS,
                    *mut *mut IDirectMusicPort,
                ) -> HRESULT,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut IDirectMusic8Impl,
                    *mut DMUS_PORTPARAMS,
                    *mut DMUS_PORTCAPS,
                    *mut *mut IDirectMusicPort,
                ) -> HRESULT,
            >;
        midiOutGetDevCapsW(
            i as UINT_PTR,
            &raw mut caps_out,
            core::mem::size_of::<MIDIOUTCAPSW>() as UINT,
        );
        lstrcpyW(
            &raw mut (*port).caps.wszDescription as LPWSTR,
            &raw mut caps_out.szPname as *mut WCHAR as LPCWSTR,
        );
        lstrcatW(
            &raw mut (*port).caps.wszDescription as LPWSTR,
            &raw const emulated as LPCWSTR,
        );
        (*port).caps.dwFlags =
            (DMUS_PC_SHAREABLE | DMUS_PC_EXTERNAL) as DWORD;
        (*port).caps.dwClass = DMUS_PC_OUTPUTCLASS as DWORD;
        port = port.offset(1);
        i = i.wrapping_add(1);
    }

    i = 0 as ULONG;
    while i < nb_midi_in {
        (*port).device = i;
        (*port).create = Some(
            midi_in_port_create
                as unsafe extern "C" fn(
                    *mut IDirectMusic8Impl,
                    *mut DMUS_PORTPARAMS,
                    *mut DMUS_PORTCAPS,
                    *mut *mut IDirectMusicPort,
                ) -> HRESULT,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut IDirectMusic8Impl,
                    *mut DMUS_PORTPARAMS,
                    *mut DMUS_PORTCAPS,
                    *mut *mut IDirectMusicPort,
                ) -> HRESULT,
            >;
        midiInGetDevCapsW(
            i as UINT_PTR,
            &raw mut caps_in,
            core::mem::size_of::<MIDIINCAPSW>() as UINT,
        );
        lstrcpyW(
            &raw mut (*port).caps.wszDescription as LPWSTR,
            &raw mut caps_in.szPname as *mut WCHAR as LPCWSTR,
        );
        lstrcatW(
            &raw mut (*port).caps.wszDescription as LPWSTR,
            &raw const emulated as LPCWSTR,
        );
        (*port).caps.dwFlags = DMUS_PC_EXTERNAL as DWORD;
        (*port).caps.dwClass = DMUS_PC_INPUTCLASS as DWORD;
        port = port.offset(1);
        i = i.wrapping_add(1);
    }

    (*port).create = Some(
        synth_port_create
            as unsafe extern "C" fn(
                *mut IDirectMusic8Impl,
                *mut DMUS_PORTPARAMS,
                *mut DMUS_PORTCAPS,
                *mut *mut IDirectMusicPort,
            ) -> HRESULT,
    )
        as Option<
            unsafe extern "C" fn(
                *mut IDirectMusic8Impl,
                *mut DMUS_PORTPARAMS,
                *mut DMUS_PORTCAPS,
                *mut *mut IDirectMusicPort,
            ) -> HRESULT,
        >;
    hr = CoCreateInstance(
        &raw const CLSID_DirectMusicSynth,
        ::core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER as DWORD,
        &raw const IID_IDirectMusicSynth8,
        &raw mut synth as *mut LPVOID,
    );
    if hr >= 0 {
        (*port).caps.dwSize = core::mem::size_of::<DMUS_PORTCAPS>() as DWORD;
        hr = IDirectMusicSynth8_GetPortCaps(synth, &raw mut (*port).caps);
        IDirectMusicSynth8_Release(synth);
    }
    if hr < 0 {
        nb_ports = nb_ports.wrapping_sub(1);
    }

    (*object).num_system_ports = nb_ports as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn music_create(ret_iface: *mut *mut IUnknown) -> HRESULT {
    let mut dmusic: *mut IDirectMusic8Impl = core::ptr::null_mut();
    let mut ret: HRESULT = 0;

    *ret_iface = core::ptr::null_mut();
    dmusic = calloc((1 as usize) as _, (core::mem::size_of::<IDirectMusic8Impl>()) as _) as *mut IDirectMusic8Impl;
    if dmusic.is_null() {
        return E_OUTOFMEMORY;
    }
    (*dmusic).IDirectMusic8_iface.lpVtbl = core::ptr::addr_of!(DirectMusic8_Vtbl) as *const IDirectMusic8Vtbl;
    (*dmusic).ref_ = 1 as LONG;
    ret = master_clock_create(core::ptr::addr_of_mut!((*dmusic).master_clock));
    if ret < 0 {
        free(dmusic as *mut core::ffi::c_void);
        return ret;
    }

    create_system_ports_list(dmusic);

    *ret_iface = core::ptr::addr_of_mut!((*dmusic).IDirectMusic8_iface) as *mut IUnknown;
    return S_OK;
}

// COM vtable tables — generated from dmusic.c by vtbl_gen.py
/// dmusic.c:118 `static const IReferenceClockVtbl master_clock_vtbl`  (slot order: rust:types_amd64.rs)
pub static master_clock_vtbl: IReferenceClockVtbl = IReferenceClockVtbl {
    QueryInterface: Some(master_IReferenceClock_QueryInterface),
    AddRef: Some(master_IReferenceClock_AddRef),
    Release: Some(master_IReferenceClock_Release),
    GetTime: Some(master_IReferenceClock_GetTime),
    AdviseTime: Some(master_IReferenceClock_AdviseTime),
    AdvisePeriodic: Some(master_IReferenceClock_AdvisePeriodic),
    Unadvise: Some(master_IReferenceClock_Unadvise),
};

/// dmusic.c:469 `static const IDirectMusic8Vtbl DirectMusic8_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectMusic8_Vtbl: IDirectMusic8Vtbl = IDirectMusic8Vtbl {
    QueryInterface: Some(IDirectMusic8Impl_QueryInterface),
    AddRef: Some(IDirectMusic8Impl_AddRef),
    Release: Some(IDirectMusic8Impl_Release),
    EnumPort: Some(IDirectMusic8Impl_EnumPort),
    CreateMusicBuffer: Some(IDirectMusic8Impl_CreateMusicBuffer),
    CreatePort: Some(IDirectMusic8Impl_CreatePort),
    EnumMasterClock: Some(IDirectMusic8Impl_EnumMasterClock),
    GetMasterClock: Some(IDirectMusic8Impl_GetMasterClock),
    SetMasterClock: Some(IDirectMusic8Impl_SetMasterClock),
    Activate: Some(IDirectMusic8Impl_Activate),
    GetDefaultPort: Some(IDirectMusic8Impl_GetDefaultPort),
    SetDirectSound: Some(IDirectMusic8Impl_SetDirectSound),
    SetExternalMasterClock: Some(IDirectMusic8Impl_SetExternalMasterClock),
};
