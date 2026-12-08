use crate::prelude::*;
use core::ffi::c_void;


unsafe extern "C" fn impl_from_IMediaSeeking(iface: *mut IMediaSeeking) -> *mut SourceSeeking {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(SourceSeeking, IMediaSeeking_iface)) as *mut SourceSeeking;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_seeking_init(pSeeking: *mut SourceSeeking, Vtbl: *const IMediaSeekingVtbl, fnChangeStop: SourceSeeking_ChangeStop, fnChangeStart: SourceSeeking_ChangeStart, fnChangeRate: SourceSeeking_ChangeRate) -> HRESULT {
    assert!(((fnChangeStop).map_or(0, |f| f as usize) as usize != 0) && ((fnChangeStart).map_or(0, |f| f as usize) as usize != 0) && ((fnChangeRate).map_or(0, |f| f as usize) as usize != 0));

    (*pSeeking).IMediaSeeking_iface.lpVtbl = Vtbl;
    (*pSeeking).refCount = 1;
    (*pSeeking).fnChangeRate = fnChangeRate;
    (*pSeeking).fnChangeStop = fnChangeStop;
    (*pSeeking).fnChangeStart = fnChangeStart;
    (*pSeeking).dwCapabilities = (AM_SEEKING_CanSeekForwards as ::core::ffi::c_int
        | AM_SEEKING_CanSeekBackwards as ::core::ffi::c_int
        | AM_SEEKING_CanSeekAbsolute as ::core::ffi::c_int
        | AM_SEEKING_CanGetStopPos as ::core::ffi::c_int
        | AM_SEEKING_CanGetDuration as ::core::ffi::c_int) as DWORD;
    (*pSeeking).llCurrent = 0;
    (*pSeeking).llStop = ((0x80000000 as ULONGLONG) << 32) as LONGLONG;
    (*pSeeking).llDuration = (*pSeeking).llStop;
    (*pSeeking).dRate = 1.0f64;
    (*pSeeking).timeformat = TIME_FORMAT_MEDIA_TIME;
    if InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*pSeeking).cs),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    ) == 0
    {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*pSeeking).cs));
    }
    (*(*pSeeking).cs.DebugInfo).__bindgen_anon_1.Spare[0] = concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_seeking_cleanup(seeking: *mut SourceSeeking) {
    (*(*seeking).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*seeking).cs));
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetCapabilities(iface: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);

    *pCapabilities = (*This).dwCapabilities;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_CheckCapabilities(
    mut iface: *mut IMediaSeeking,
    mut pCapabilities: *mut DWORD,
) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    let mut hr: HRESULT = 0;
    let mut dwCommonCaps: DWORD = 0;
    WINE_TRACE!("(%p)\n", pCapabilities);
    if pCapabilities.is_null() {
        return E_POINTER;
    }
    dwCommonCaps = *pCapabilities & (*This).dwCapabilities;
    if dwCommonCaps == 0 {
        hr = E_FAIL;
    } else {
        hr = if *pCapabilities == dwCommonCaps {
            S_OK
        } else {
            S_FALSE
        };
    }
    *pCapabilities = dwCommonCaps;
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_IsFormatSupported(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    return if IsEqualIID!(pFormat, &raw const TIME_FORMAT_MEDIA_TIME) != 0 { S_OK } else { S_FALSE };
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_QueryPreferredFormat(
    mut iface: *mut IMediaSeeking,
    mut pFormat: *mut GUID,
) -> HRESULT {
    WINE_TRACE!("(%s)\n", debugstr_guid(pFormat));
    *pFormat = TIME_FORMAT_MEDIA_TIME;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetTimeFormat(iface: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    WINE_TRACE!("(%s)\n", debugstr_guid(pFormat));
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    *pFormat = (*This).timeformat;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_IsUsingTimeFormat(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if IsEqualIID!(pFormat, core::ptr::addr_of!((*This).timeformat)) == 0 {
        hr = S_FALSE;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_SetTimeFormat(iface: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT {
    let This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    return if ((IsEqualIID!(pFormat, core::ptr::addr_of!(TIME_FORMAT_MEDIA_TIME))) != 0) {
        S_OK
    } else {
        E_INVALIDARG
    };
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetDuration(iface: *mut IMediaSeeking, pDuration: *mut LONGLONG) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    TRACE!("(%p)\n", pDuration);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    *pDuration = (*This).llDuration;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetStopPosition(
    iface: *mut IMediaSeeking,
    pStop: *mut LONGLONG,
) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);

    WINE_TRACE!("(%p)\n", pStop);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    *pStop = (*This).llStop;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetCurrentPosition(
    mut iface: *mut IMediaSeeking,
    mut pCurrent: *mut LONGLONG,
) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    WINE_TRACE!("(%p)\n", pCurrent);
    EnterCriticalSection(&raw mut (*This).cs);
    *pCurrent = (*This).llCurrent;
    LeaveCriticalSection(&raw mut (*This).cs);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_ConvertTimeFormat(iface: *mut IMediaSeeking, pTarget: *mut LONGLONG, mut pTargetFormat: *const GUID, Source: LONGLONG, mut pSourceFormat: *const GUID) -> HRESULT {
    let This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    if pTargetFormat.is_null() {
        pTargetFormat = core::ptr::addr_of_mut!((*This).timeformat) as *const GUID;
    }
    if pSourceFormat.is_null() {
        pSourceFormat = core::ptr::addr_of_mut!((*This).timeformat) as *const GUID;
    }
    if IsEqualIID!(pTargetFormat, &TIME_FORMAT_MEDIA_TIME as *const GUID) != 0 && IsEqualIID!(pSourceFormat, &TIME_FORMAT_MEDIA_TIME as *const GUID) != 0 {
        *pTarget = Source;
        return S_OK;
    }
    /* FIXME: clear pTarget? */
    return E_INVALIDARG;
}

unsafe extern "C" fn Adjust(mut value: LONGLONG, mut pModifier: *const LONGLONG, mut dwFlags: DWORD) -> LONGLONG {
    // AM_SEEKING_PositioningBitsMask = 0x3
    match dwFlags & 0x3 {
        // AM_SEEKING_NoPositioning = 0
        0 => return value,
        // AM_SEEKING_AbsolutePositioning = 1
        1 => return *pModifier,
        // AM_SEEKING_RelativePositioning = 2, AM_SEEKING_IncrementalPositioning = 3
        2 | 3 => return value + *pModifier,
        _ => {
            assert!(((FALSE) != 0));
            return 0;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_SetPositions(iface: *mut IMediaSeeking, pCurrent: *mut LONGLONG, dwCurrentFlags: DWORD, pStop: *mut LONGLONG, dwStopFlags: DWORD) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    let mut bChangeCurrent: BOOL = (FALSE) as BOOL;
    let mut bChangeStop: BOOL = (FALSE) as BOOL;
    let mut llNewCurrent: LONGLONG = 0;
    let mut llNewStop: LONGLONG = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    llNewCurrent = Adjust((*This).llCurrent, pCurrent, dwCurrentFlags);
    llNewStop = Adjust((*This).llStop, pStop, dwStopFlags);

    if !pCurrent.is_null() {
        bChangeCurrent = (TRUE) as BOOL;
    }
    if llNewStop != (*This).llStop {
        bChangeStop = (TRUE) as BOOL;
    }

    (*This).llCurrent = llNewCurrent;
    (*This).llStop = llNewStop;

    if !pCurrent.is_null() && (dwCurrentFlags & AM_SEEKING_ReturnTime as DWORD) != 0 {
        *pCurrent = llNewCurrent;
    }
    if !pStop.is_null() && (dwStopFlags & AM_SEEKING_ReturnTime as DWORD) != 0 {
        *pStop = llNewStop;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    if bChangeCurrent != 0 {
        (*This).fnChangeStart.unwrap_unchecked()(iface);
    }
    if bChangeStop != 0 {
        (*This).fnChangeStop.unwrap_unchecked()(iface);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetPositions(iface: *mut IMediaSeeking, pCurrent: *mut LONGLONG, pStop: *mut LONGLONG) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    WINE_TRACE!("(%p, %p)\n", pCurrent, pStop);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    IMediaSeeking_GetCurrentPosition(iface, pCurrent);
    IMediaSeeking_GetStopPosition(iface, pStop);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetAvailable(iface: *mut IMediaSeeking, pEarliest: *mut LONGLONG, pLatest: *mut LONGLONG) -> HRESULT {
    let mut This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    TRACE!("(%p, %p)\n", pEarliest, pLatest);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    *pEarliest = 0;
    *pLatest = (*This).llDuration;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_SetRate(iface: *mut IMediaSeeking, dRate: f64) -> HRESULT {
    let This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    let bChangeRate: BOOL = (dRate != (*This).dRate) as BOOL;
    let mut hr: HRESULT = S_OK;

    if dRate > 100.0 || dRate < 0.001f64 {
        return VFW_E_UNSUPPORTED_AUDIO;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    (*This).dRate = dRate;
    if bChangeRate != 0 {
        hr = (*This).fnChangeRate.unwrap_unchecked()(iface);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetRate(iface: *mut IMediaSeeking, dRate: *mut f64) -> HRESULT {
    let This: *mut SourceSeeking = impl_from_IMediaSeeking(iface);
    TRACE!("(%p)\n", dRate);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    /* Forward? */
    *dRate = (*This).dRate;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn SourceSeekingImpl_GetPreroll(iface: *mut IMediaSeeking, pPreroll: *mut LONGLONG) -> HRESULT {
    TRACE!("(%p)\n", pPreroll);
    *pPreroll = 0;
    return S_OK;
}
