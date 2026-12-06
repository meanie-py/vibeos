use crate::dmusic::collection::collection_create;
use crate::dmusic::dmobject::debugstr_dmguid;
use crate::dmusic::dmusic::music_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut DirectMusic_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        create_instance: Some(music_create as unsafe extern "C" fn(*mut *mut IUnknown) -> HRESULT),
    }
};

static mut Collection_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        create_instance: Some(
            collection_create as unsafe extern "C" fn(*mut *mut IUnknown) -> HRESULT,
        ),
    }
};


#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub create_instance: Option<unsafe extern "C" fn(ret_iface: *mut *mut IUnknown) -> HRESULT>,
}

pub type PIClassFactoryImpl = *mut IClassFactoryImpl;

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface)) as *mut IClassFactoryImpl;
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", iface, ppv);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        TRACE!("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
    } else {
        FIXME!("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    *ppv = iface as *mut core::ffi::c_void;
    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn ClassFactory_CreateInstance(iface: *mut IClassFactory, unk_outer: *mut IUnknown, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut object: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;

    *ret_iface = core::ptr::null_mut();
    if !unk_outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    hr = (*This).create_instance.unwrap_unchecked()(&raw mut object);
    if hr >= 0 {
        hr = IUnknown_QueryInterface(object, riid, ret_iface);
        IUnknown_Release(object);
    }

    return hr;
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("(%d)\n", dolock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    if IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DirectMusic)) != 0
        && IsEqualIID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != 0
    {
        *ppv = core::ptr::addr_of_mut!(DirectMusic_CF) as LPVOID;
        IClassFactory_AddRef((*ppv) as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DirectMusicCollection)) != 0
        && IsEqualIID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != 0
    {
        *ppv = core::ptr::addr_of_mut!(Collection_CF) as LPVOID;
        IClassFactory_AddRef((*ppv) as *mut IClassFactory);
        return S_OK;
    }

    WARN!(
        "(%s, %s, %p): no interface found.\n",
        debugstr_dmguid(rclsid),
        debugstr_dmguid(riid),
        ppv
    );
    return CLASS_E_CLASSNOTAVAILABLE;
}
#[no_mangle]
pub unsafe extern "C" fn MIDILOCALE2Patch(pLocale: *const MIDILOCALE) -> DWORD {
    let mut dwPatch: DWORD = (0 as DWORD);
    if pLocale.is_null() {
        return (0 as DWORD);
    }
    dwPatch |= ((*pLocale).ulBank & (F_INSTRUMENT_DRUMS as DWORD));
    dwPatch |= (((*pLocale).ulBank & (0x00007F7F as DWORD)) << (8 as u32));
    dwPatch |= ((*pLocale).ulInstrument & (0x0000007F as DWORD));
    return dwPatch;
}
#[no_mangle]
pub unsafe extern "C" fn Patch2MIDILOCALE(dwPatch: DWORD, pLocale: LPMIDILOCALE) {
    memset(
        pLocale as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<MIDILOCALE>() as size_t,
    );

    (*pLocale).ulInstrument = (dwPatch & 0x7F as DWORD) as ULONG; /* get PC value */
    (*pLocale).ulBank = ((dwPatch & 0x007F7F00 as DWORD) >> 8) as ULONG; /* get MIDI bank location */
    (*pLocale).ulBank |= (dwPatch & F_INSTRUMENT_DRUMS as DWORD) as ULONG; /* get drum bit */
}

unsafe extern "C" fn debugstr_flags(
    flags: DWORD,
    names: *const flag_info,
    num_names: size_t,
) -> *const ::core::ffi::c_char {
    let mut buffer: [::core::ffi::c_char; 128] = [0; 128];
    let mut ptr: *mut ::core::ffi::c_char = (core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char)
        .offset(0 as isize)
        as *mut ::core::ffi::c_char;
    let mut i: ::core::ffi::c_uint = 0;
    let mut size: ::core::ffi::c_int =
        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < num_names {
        if flags & (*names.offset(i as isize)).val != 0
            || flags == 0 && (*names.offset(i as isize)).val == 0
        {
            let mut cnt: ::core::ffi::c_int = snprintf(
                ptr,
                size as size_t,
                b"%s \0" as *const u8 as *const ::core::ffi::c_char,
                (*names.offset(i as isize)).name,
            );
            if cnt < 0 as ::core::ffi::c_int || cnt >= size {
                break;
            }
            size -= cnt;
            ptr = ptr.offset(cnt as isize);
        }
        i = i.wrapping_add(1);
    }
    return wine_dbg_sprintf(
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn debugstr_DMUS_PORTPARAMS_FLAGS(flagmask: DWORD) -> *const core::ffi::c_char {
    static mut flags: [flag_info; 6] = [
        flag_info { val: DMUS_PORTPARAMS_VOICES as DWORD, name: b"DMUS_PORTPARAMS_VOICES\0".as_ptr() as *const core::ffi::c_char },
        flag_info { val: DMUS_PORTPARAMS_CHANNELGROUPS as DWORD, name: b"DMUS_PORTPARAMS_CHANNELGROUPS\0".as_ptr() as *const core::ffi::c_char },
        flag_info { val: DMUS_PORTPARAMS_AUDIOCHANNELS as DWORD, name: b"DMUS_PORTPARAMS_AUDIOCHANNELS\0".as_ptr() as *const core::ffi::c_char },
        flag_info { val: DMUS_PORTPARAMS_SAMPLERATE as DWORD, name: b"DMUS_PORTPARAMS_SAMPLERATE\0".as_ptr() as *const core::ffi::c_char },
        flag_info { val: DMUS_PORTPARAMS_EFFECTS as DWORD, name: b"DMUS_PORTPARAMS_EFFECTS\0".as_ptr() as *const core::ffi::c_char },
        flag_info { val: DMUS_PORTPARAMS_SHARE as DWORD, name: b"DMUS_PORTPARAMS_SHARE\0".as_ptr() as *const core::ffi::c_char },
    ];
    return debugstr_flags(flagmask, core::ptr::addr_of!(flags) as *const flag_info, (ARRAY_SIZE!(flags)) as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn dump_DMUS_PORTPARAMS(params: LPDMUS_PORTPARAMS) {
    TRACE!("DMUS_PORTPARAMS (%p):\n", params);
    TRACE!(" - dwSize = %ld\n", (*params).dwSize);
    TRACE!(" - dwValidParams = %s\n", debugstr_DMUS_PORTPARAMS_FLAGS((*params).dwValidParams));
    if (*params).dwValidParams & DMUS_PORTPARAMS_VOICES != 0 {
        TRACE!(" - dwVoices = %lu\n", (*params).dwVoices);
    }
    if (*params).dwValidParams & DMUS_PORTPARAMS_CHANNELGROUPS != 0 {
        TRACE!(" - dwChannelGroup = %lu\n", (*params).dwChannelGroups);
    }
    if (*params).dwValidParams & DMUS_PORTPARAMS_AUDIOCHANNELS != 0 {
        TRACE!(" - dwAudioChannels = %lu\n", (*params).dwAudioChannels);
    }
    if (*params).dwValidParams & DMUS_PORTPARAMS_SAMPLERATE != 0 {
        TRACE!(" - dwSampleRate = %lu\n", (*params).dwSampleRate);
    }
    if (*params).dwValidParams & DMUS_PORTPARAMS_EFFECTS != 0 {
        TRACE!(" - dwEffectFlags = %lx\n", (*params).dwEffectFlags);
    }
    if (*params).dwValidParams & DMUS_PORTPARAMS_SHARE != 0 {
        TRACE!(" - fShare = %u\n", (*params).fShare);
    }
}

// COM vtable tables — generated from dmusic_main.c by vtbl_gen.py
/// dmusic_main.c:109 `static const IClassFactoryVtbl classfactory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static classfactory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
