use crate::strmbase::dispatch::strmbase_get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(quartz): handled by the crate's DPRINT!/WARN!/ERR! macros; no declaration emitted.
// The three static const *Vtbl tables (ISeekingPassThru_Vtbl, IMediaSeekingPassThru_Vtbl,
// IMediaPositionPassThru_Vtbl) are skipped; they are generated from the bindgen structs by vtbl_gen.py.

unsafe extern "C" fn impl_from_ISeekingPassThru(iface: *mut ISeekingPassThru) -> *mut strmbase_passthrough {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(strmbase_passthrough, ISeekingPassThru_iface)) as *mut strmbase_passthrough;
}

unsafe extern "C" fn impl_from_IMediaSeeking(iface: *mut IMediaSeeking) -> *mut strmbase_passthrough {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(strmbase_passthrough, IMediaSeeking_iface)) as *mut strmbase_passthrough;
}

unsafe extern "C" fn impl_from_IMediaPosition(iface: *mut IMediaPosition) -> *mut strmbase_passthrough {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(strmbase_passthrough, IMediaPosition_iface)) as *mut strmbase_passthrough;
}

unsafe extern "system" fn SeekingPassThru_QueryInterface(iface: *mut ISeekingPassThru, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut passthrough: *mut strmbase_passthrough = impl_from_ISeekingPassThru(iface);

    return IUnknown_QueryInterface((*passthrough).outer_unk, iid, out);
}

unsafe extern "system" fn SeekingPassThru_AddRef(iface: *mut ISeekingPassThru) -> ULONG {
    let passthrough: *mut strmbase_passthrough = impl_from_ISeekingPassThru(iface);

    return IUnknown_AddRef((*passthrough).outer_unk);
}

unsafe extern "system" fn SeekingPassThru_Release(iface: *mut ISeekingPassThru) -> ULONG {
    let passthrough: *mut strmbase_passthrough = impl_from_ISeekingPassThru(iface);

    return IUnknown_Release((*passthrough).outer_unk);
}

unsafe extern "system" fn SeekingPassThru_Init(iface: *mut ISeekingPassThru, renderer: BOOL, pin: *mut IPin) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_ISeekingPassThru(iface);
    TRACE!("(%p/%p)->(%d, %p)\n", This, iface, renderer, pin);
    if !(*This).pin.is_null() {
        FIXME!("Re-initializing?\n");
    }
    (*This).renderer = renderer;
    (*This).pin = pin;
    return S_OK;
}

unsafe extern "system" fn MediaSeekingPassThru_QueryInterface(iface: *mut IMediaSeeking, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let passthrough: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);

    return IUnknown_QueryInterface((*passthrough).outer_unk, iid, out);
}

unsafe extern "system" fn MediaSeekingPassThru_AddRef(iface: *mut IMediaSeeking) -> ULONG {
    let passthrough: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);

    return IUnknown_AddRef((*passthrough).outer_unk);
}
unsafe extern "system" fn MediaSeekingPassThru_Release(iface: *mut IMediaSeeking) -> ULONG {
    let passthrough: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);

    return IUnknown_Release((*passthrough).outer_unk);
}

unsafe extern "C" fn get_connected(
    This: *mut strmbase_passthrough,
    riid: REFIID,
    ppvObj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut pin: *mut IPin = core::ptr::null_mut();
    *ppvObj = core::ptr::null_mut();
    hr = IPin_ConnectedTo((*This).pin, core::ptr::addr_of_mut!(pin));
    if hr < 0 {
        return VFW_E_NOT_CONNECTED;
    }
    hr = IPin_QueryInterface(pin, riid, ppvObj);
    IPin_Release(pin);
    if hr < 0 {
        hr = E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetCapabilities(iface: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::mem::zeroed();
    let mut hr: HRESULT;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetCapabilities(seek, pCapabilities);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_CheckCapabilities(iface: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_CheckCapabilities(seek, pCapabilities);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_IsFormatSupported(mut iface: *mut IMediaSeeking, mut pFormat: *const GUID) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut::<IMediaSeeking>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%s)\n", iface, This, debugstr_guid(pFormat as *const _GUID));
    hr = get_connected(
        This,
        core::ptr::addr_of!(IID_IMediaSeeking),
        core::ptr::addr_of_mut!(seek) as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IMediaSeeking_IsFormatSupported(seek, pFormat);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_QueryPreferredFormat(iface: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    TRACE!("(%p/%p)->(%p)\n", iface, This, pFormat);
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IMediaSeeking_QueryPreferredFormat(seek, pFormat);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}
unsafe extern "system" fn MediaSeekingPassThru_GetTimeFormat(iface: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    TRACE!("(%p/%p)->(%p)\n", iface, This, pFormat);
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetTimeFormat(seek, pFormat);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_IsUsingTimeFormat(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_IsUsingTimeFormat(seek, pFormat);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}
unsafe extern "system" fn MediaSeekingPassThru_SetTimeFormat(
    mut iface: *mut IMediaSeeking,
    mut pFormat: *const GUID,
) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = ::core::ptr::null_mut::<IMediaSeeking>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%s)\n", iface, This, debugstr_guid(pFormat as *const _GUID));
    hr = get_connected(
        This,
        &raw const IID_IMediaSeeking,
        &raw mut seek as *mut *mut ::core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IMediaSeeking_SetTimeFormat(seek, pFormat);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}
unsafe extern "system" fn MediaSeekingPassThru_GetDuration(iface: *mut IMediaSeeking, pDuration: *mut LONGLONG) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    TRACE!("(%p/%p)->(%p)\n", iface, This, pDuration);
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetDuration(seek, pDuration);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetStopPosition(iface: *mut IMediaSeeking, pStop: *mut LONGLONG) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetStopPosition(seek, pStop);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetCurrentPosition(iface: *mut IMediaSeeking, pCurrent: *mut LONGLONG) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    TRACE!("(%p/%p)->(%p)\n", iface, This, pCurrent);

    if pCurrent.is_null() {
        return E_POINTER;
    }
    EnterCriticalSection(&raw mut (*This).time_cs);
    if (*This).timevalid != 0 {
        *pCurrent = (*This).time_earliest as LONGLONG;
    } else {
        hr = E_FAIL;
    }
    LeaveCriticalSection(&raw mut (*This).time_cs);
    if hr >= 0 {
        hr = IMediaSeeking_ConvertTimeFormat(iface, pCurrent, core::ptr::null_mut(), *pCurrent, &raw const TIME_FORMAT_MEDIA_TIME);
        return hr;
    }
    hr = get_connected(This, &raw const IID_IMediaSeeking, &raw mut seek as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IMediaSeeking_GetCurrentPosition(seek, pCurrent);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_ConvertTimeFormat(iface: *mut IMediaSeeking, pTarget: *mut LONGLONG, pTargetFormat: *const GUID, Source: LONGLONG, pSourceFormat: *const GUID) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut::<IMediaSeeking>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, target %p, target_format %s, source %s, source_format %s.\n", iface, pTarget, debugstr_guid(pTargetFormat as *const _GUID), wine_dbgstr_longlong(Source as ULONGLONG), debugstr_guid(pSourceFormat as *const _GUID));
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IMediaSeeking_ConvertTimeFormat(seek, pTarget, pTargetFormat, Source, pSourceFormat);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_SetPositions(iface: *mut IMediaSeeking, pCurrent: *mut LONGLONG, dwCurrentFlags: DWORD, pStop: *mut LONGLONG, dwStopFlags: DWORD) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut::<IMediaSeeking>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, current %p, current_flags %#lx, stop %p, stop_flags %#lx.\n", iface, pCurrent, dwCurrentFlags, pStop, dwStopFlags);
    hr = get_connected(
        This,
        core::ptr::addr_of!(IID_IMediaSeeking),
        core::ptr::addr_of_mut!(seek) as *mut LPVOID,
    );
    if hr >= 0 {
        hr = IMediaSeeking_SetPositions(seek, pCurrent, dwCurrentFlags, pStop, dwStopFlags);
        IMediaSeeking_Release(seek);
    } else if hr == VFW_E_NOT_CONNECTED {
        hr = S_OK;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetPositions(iface: *mut IMediaSeeking, pCurrent: *mut LONGLONG, pStop: *mut LONGLONG) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p/%p)->(%p, %p)\n", iface, This, pCurrent, pStop);
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetPositions(seek, pCurrent, pStop);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetAvailable(iface: *mut IMediaSeeking, pEarliest: *mut LONGLONG, pLatest: *mut LONGLONG) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetAvailable(seek, pEarliest, pLatest);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_SetRate(iface: *mut IMediaSeeking, dRate: f64) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    hr = get_connected(
        This,
        core::ptr::addr_of!(IID_IMediaSeeking),
        core::ptr::addr_of_mut!(seek) as *mut LPVOID,
    );
    if hr >= 0 {
        hr = IMediaSeeking_SetRate(seek, dRate);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetRate(iface: *mut IMediaSeeking, dRate: *mut f64) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetRate(seek, dRate);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaSeekingPassThru_GetPreroll(iface: *mut IMediaSeeking, pPreroll: *mut LONGLONG) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaSeeking(iface);
    let mut seek: *mut IMediaSeeking = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaSeeking), core::ptr::addr_of_mut!(seek) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaSeeking_GetPreroll(seek, pPreroll);
        IMediaSeeking_Release(seek);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_QueryInterface(iface: *mut IMediaPosition, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut passthrough: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);

    return IUnknown_QueryInterface((*passthrough).outer_unk, iid, out);
}
unsafe extern "system" fn MediaPositionPassThru_AddRef(mut iface: *mut IMediaPosition) -> ULONG {
    let mut passthrough: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);

    return IUnknown_AddRef((*passthrough).outer_unk);
}

unsafe extern "system" fn MediaPositionPassThru_Release(iface: *mut IMediaPosition) -> ULONG {
    let passthrough: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);

    return IUnknown_Release((*passthrough).outer_unk);
}
unsafe extern "system" fn MediaPositionPassThru_GetTypeInfoCount(iface: *mut IMediaPosition, count: *mut UINT) -> HRESULT {
    let _ = iface;
    *count = 1;
    return S_OK;
}
unsafe extern "system" fn MediaPositionPassThru_GetTypeInfo(
    mut iface: *mut IMediaPosition,
    mut index: UINT,
    mut lcid: LCID,
    mut typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("iface %p, index %u, lcid %#lx, typeinfo %p.\n", iface, index, lcid, typeinfo);
    return strmbase_get_typeinfo(IMediaPosition_tid, typeinfo);
}

unsafe extern "system" fn MediaPositionPassThru_GetIDsOfNames(
    iface: *mut IMediaPosition,
    iid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    ids: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, iid %s, names %p, count %u, lcid %#lx, ids %p.\n", iface, debugstr_guid(iid as *const _GUID), names, count, lcid, ids);

    if ({
        hr = strmbase_get_typeinfo(IMediaPosition_tid, core::ptr::addr_of_mut!(typeinfo));
        hr
    }) >= 0
    {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, ids as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_Invoke(iface: *mut IMediaPosition, id: DISPID, iid: REFIID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, result: *mut VARIANT, excepinfo: *mut EXCEPINFO, error_arg: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, id %ld, iid %s, lcid %#lx, flags %#x, params %p, result %p, excepinfo %p, error_arg %p.\n", iface, id, debugstr_guid(iid), lcid, flags as i32, params, result, excepinfo, error_arg);

    hr = strmbase_get_typeinfo(IMediaPosition_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0
    {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, id as MEMBERID, flags, params, result, excepinfo, error_arg);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_get_Duration(
    iface: *mut IMediaPosition,
    plength: *mut REFTIME,
) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut::<IMediaPosition>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)\n", plength);
    hr = get_connected(
        This,
        core::ptr::addr_of!(IID_IMediaPosition),
        core::ptr::addr_of_mut!(pos) as *mut LPVOID,
    );
    if hr >= 0 {
        hr = IMediaPosition_get_Duration(pos, plength);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_put_CurrentPosition(iface: *mut IMediaPosition, llTime: REFTIME) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaPosition), core::ptr::addr_of_mut!(pos) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_put_CurrentPosition(pos, llTime);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_get_CurrentPosition(iface: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p)\n", pllTime);

    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaPosition), core::ptr::addr_of_mut!(pos) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_get_CurrentPosition(pos, pllTime);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_get_StopTime(iface: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = get_connected(This, &raw const IID_IMediaPosition, &raw mut pos as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_get_StopTime(pos, pllTime);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_put_StopTime(iface: *mut IMediaPosition, llTime: REFTIME) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut::<IMediaPosition>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, time %.16e.\n", iface, llTime);
    hr = get_connected(
        This,
        &raw const IID_IMediaPosition,
        &raw mut pos as *mut LPVOID,
    );
    if hr >= 0 {
        hr = IMediaPosition_put_StopTime(pos, llTime);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_get_PrerollTime(iface: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaPosition), core::ptr::addr_of_mut!(pos) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_get_PrerollTime(pos, pllTime);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_put_PrerollTime(iface: *mut IMediaPosition, llTime: REFTIME) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, time %.16e.\n", iface, llTime);

    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaPosition), core::ptr::addr_of_mut!(pos) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_put_PrerollTime(pos, llTime);
        IMediaPosition_Release(pos);
    }
    else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_put_Rate(iface: *mut IMediaPosition, dRate: f64) -> HRESULT {
    let This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("(%f)\n", dRate);

    hr = get_connected(
        This,
        core::ptr::addr_of!(IID_IMediaPosition),
        core::ptr::addr_of_mut!(pos) as *mut LPVOID,
    );
    if hr >= 0 {
        hr = IMediaPosition_put_Rate(pos, dRate);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_get_Rate(
    mut iface: *mut IMediaPosition,
    mut pdRate: *mut ::core::ffi::c_double,
) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = ::core::ptr::null_mut::<IMediaPosition>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)\n", pdRate);
    hr = get_connected(
        This,
        &raw const IID_IMediaPosition,
        &raw mut pos as *mut *mut ::core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IMediaPosition_get_Rate(pos, pdRate);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_CanSeekForward(iface: *mut IMediaPosition, pCanSeekForward: *mut LONG) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = get_connected(This, core::ptr::addr_of!(IID_IMediaPosition), core::ptr::addr_of_mut!(pos) as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_CanSeekForward(pos, pCanSeekForward);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}

unsafe extern "system" fn MediaPositionPassThru_CanSeekBackward(iface: *mut IMediaPosition, pCanSeekBackward: *mut LONG) -> HRESULT {
    let mut This: *mut strmbase_passthrough = impl_from_IMediaPosition(iface);
    let mut pos: *mut IMediaPosition = core::ptr::null_mut::<IMediaPosition>();
    let mut hr: HRESULT;

    hr = get_connected(This, &raw const IID_IMediaPosition, &raw mut pos as *mut LPVOID);
    if hr >= 0 {
        hr = IMediaPosition_CanSeekBackward(pos, pCanSeekBackward);
        IMediaPosition_Release(pos);
    } else {
        return E_NOTIMPL;
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_passthrough_init(passthrough: *mut strmbase_passthrough, outer: *mut IUnknown) {
    memset(passthrough as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<strmbase_passthrough>());

    (*passthrough).outer_unk = outer;
    (*passthrough).IMediaPosition_iface.lpVtbl = &raw const IMediaPositionPassThru_Vtbl;
    (*passthrough).IMediaSeeking_iface.lpVtbl = &raw const IMediaSeekingPassThru_Vtbl;
    (*passthrough).ISeekingPassThru_iface.lpVtbl = &raw const ISeekingPassThru_Vtbl;
    if InitializeCriticalSectionEx(&raw mut (*passthrough).time_cs, 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO) == 0 {
        InitializeCriticalSection(&raw mut (*passthrough).time_cs);
    }
    (*(*passthrough).time_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = concat!(file!(), ": strmbase_passthrough.time_cs\0").as_ptr() as DWORD_PTR;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_passthrough_cleanup(passthrough: *mut strmbase_passthrough) {
    (*(*passthrough).time_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_passthrough_update_time(passthrough: *mut strmbase_passthrough, time: REFERENCE_TIME) {
    EnterCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
    (*passthrough).time_earliest = time;
    (*passthrough).timevalid = TRUE as BOOL;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_passthrough_invalidate_time(passthrough: *mut strmbase_passthrough) {
    EnterCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
    (*passthrough).timevalid = (FALSE as i32);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_passthrough_eos(passthrough: *mut strmbase_passthrough) {
    let mut time: REFERENCE_TIME = 0;
    let mut hr: HRESULT = 0;

    hr = IMediaSeeking_GetStopPosition(core::ptr::addr_of_mut!((*passthrough).IMediaSeeking_iface), core::ptr::addr_of_mut!(time));
    EnterCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
    if hr >= 0 as HRESULT {
        (*passthrough).timevalid = TRUE as BOOL;
        (*passthrough).time_earliest = time;
    } else {
        (*passthrough).timevalid = FALSE as BOOL;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*passthrough).time_cs));
}

// COM vtable tables — generated from pospass.c by vtbl_gen.py
/// pospass.c:78 `static const ISeekingPassThruVtbl ISeekingPassThru_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ISeekingPassThru_Vtbl: ISeekingPassThruVtbl = ISeekingPassThruVtbl {
    QueryInterface: Some(SeekingPassThru_QueryInterface),
    AddRef: Some(SeekingPassThru_AddRef),
    Release: Some(SeekingPassThru_Release),
    Init: Some(SeekingPassThru_Init),
};

/// pospass.c:412 `static const IMediaSeekingVtbl IMediaSeekingPassThru_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IMediaSeekingPassThru_Vtbl: IMediaSeekingVtbl = IMediaSeekingVtbl {
    QueryInterface: Some(MediaSeekingPassThru_QueryInterface),
    AddRef: Some(MediaSeekingPassThru_AddRef),
    Release: Some(MediaSeekingPassThru_Release),
    GetCapabilities: Some(MediaSeekingPassThru_GetCapabilities),
    CheckCapabilities: Some(MediaSeekingPassThru_CheckCapabilities),
    IsFormatSupported: Some(MediaSeekingPassThru_IsFormatSupported),
    QueryPreferredFormat: Some(MediaSeekingPassThru_QueryPreferredFormat),
    GetTimeFormat: Some(MediaSeekingPassThru_GetTimeFormat),
    IsUsingTimeFormat: Some(MediaSeekingPassThru_IsUsingTimeFormat),
    SetTimeFormat: Some(MediaSeekingPassThru_SetTimeFormat),
    GetDuration: Some(MediaSeekingPassThru_GetDuration),
    GetStopPosition: Some(MediaSeekingPassThru_GetStopPosition),
    GetCurrentPosition: Some(MediaSeekingPassThru_GetCurrentPosition),
    ConvertTimeFormat: Some(MediaSeekingPassThru_ConvertTimeFormat),
    SetPositions: Some(MediaSeekingPassThru_SetPositions),
    GetPositions: Some(MediaSeekingPassThru_GetPositions),
    GetAvailable: Some(MediaSeekingPassThru_GetAvailable),
    SetRate: Some(MediaSeekingPassThru_SetRate),
    GetRate: Some(MediaSeekingPassThru_GetRate),
    GetPreroll: Some(MediaSeekingPassThru_GetPreroll),
};

/// pospass.c:703 `static const IMediaPositionVtbl IMediaPositionPassThru_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IMediaPositionPassThru_Vtbl: IMediaPositionVtbl = IMediaPositionVtbl {
    QueryInterface: Some(MediaPositionPassThru_QueryInterface),
    AddRef: Some(MediaPositionPassThru_AddRef),
    Release: Some(MediaPositionPassThru_Release),
    GetTypeInfoCount: Some(MediaPositionPassThru_GetTypeInfoCount),
    GetTypeInfo: Some(MediaPositionPassThru_GetTypeInfo),
    GetIDsOfNames: Some(MediaPositionPassThru_GetIDsOfNames),
    Invoke: Some(MediaPositionPassThru_Invoke),
    get_Duration: Some(MediaPositionPassThru_get_Duration),
    put_CurrentPosition: Some(MediaPositionPassThru_put_CurrentPosition),
    get_CurrentPosition: Some(MediaPositionPassThru_get_CurrentPosition),
    get_StopTime: Some(MediaPositionPassThru_get_StopTime),
    put_StopTime: Some(MediaPositionPassThru_put_StopTime),
    get_PrerollTime: Some(MediaPositionPassThru_get_PrerollTime),
    put_PrerollTime: Some(MediaPositionPassThru_put_PrerollTime),
    put_Rate: Some(MediaPositionPassThru_put_Rate),
    get_Rate: Some(MediaPositionPassThru_get_Rate),
    CanSeekForward: Some(MediaPositionPassThru_CanSeekForward),
    CanSeekBackward: Some(MediaPositionPassThru_CanSeekBackward),
};
