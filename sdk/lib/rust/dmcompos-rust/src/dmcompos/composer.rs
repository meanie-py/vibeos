use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmcompos): debug channel is handled by the crate's DPRINT macros.

#[repr(C)]
pub struct IDirectMusicComposerImpl {
    pub IDirectMusicComposer_iface: IDirectMusicComposer,
    pub ref_: LONG,
}
pub type PIDirectMusicComposerImpl = *mut IDirectMusicComposerImpl;

unsafe extern "C" fn impl_from_IDirectMusicComposer(iface: *mut IDirectMusicComposer) -> *mut IDirectMusicComposerImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectMusicComposerImpl, IDirectMusicComposer_iface)) as *mut IDirectMusicComposerImpl;
}

unsafe extern "system" fn IDirectMusicComposerImpl_QueryInterface(iface: *mut IDirectMusicComposer, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    // Diverges from the C, which stores through a NULL out-pointer.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicComposer)) != 0 {
        *ret_iface = iface as *mut core::ffi::c_void;
        IDirectMusicComposer_AddRef(iface);
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);
    *ret_iface = core::ptr::null_mut();

    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectMusicComposerImpl_AddRef(iface: *mut IDirectMusicComposer) -> ULONG {
    let This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn IDirectMusicComposerImpl_Release(iface: *mut IDirectMusicComposer) -> ULONG {
    let This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    let ref_: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_);
    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return ref_;
}
unsafe extern "system" fn IDirectMusicComposerImpl_ComposeSegmentFromTemplate(iface: *mut IDirectMusicComposer, style: *mut IDirectMusicStyle, template: *mut IDirectMusicSegment, activity: WORD, chordmap: *mut IDirectMusicChordMap, segment: *mut *mut IDirectMusicSegment) -> HRESULT {
    let This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    let mut track: *mut IDirectMusicTrack = core::ptr::null_mut();
    let mut hr: HRESULT;

    if segment.is_null() {
        return E_POINTER;
    }
    if template.is_null() {
        return E_INVALIDARG;
    }

    if style.is_null() {
        hr = IDirectMusicSegment_GetTrack(template, &raw const CLSID_DirectMusicStyleTrack, 0xFFFFFFFF as DWORD,
                DMUS_SEG_ANYTRACK as DWORD, &raw mut track);
        if hr < 0 {
            return E_INVALIDARG;
        } else {
            IDirectMusicTrack_Release(track); /* Temp to not leak memory */
        }
    }
    if chordmap.is_null() {
        hr = IDirectMusicSegment_GetTrack(template, &raw const CLSID_DirectMusicChordMapTrack, 0xFFFFFFFF as DWORD,
                DMUS_SEG_ANYTRACK as DWORD, &raw mut track);
        if hr < 0 {
            return E_INVALIDARG;
        } else {
            IDirectMusicTrack_Release(track); /* Temp to not leak memory */
        }
    }

    return IDirectMusicSegment_Clone(template, -1, 0, segment);
}

unsafe extern "system" fn IDirectMusicComposerImpl_ComposeSegmentFromShape(
    iface: *mut IDirectMusicComposer,
    pStyle: *mut IDirectMusicStyle,
    wNumMeasures: WORD,
    wShape: WORD,
    wActivity: WORD,
    fIntro: BOOL,
    fEnd: BOOL,
    pChordMap: *mut IDirectMusicChordMap,
    ppSegment: *mut *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    DPRINT1!(
        "IDirectMusicComposerImpl_ComposeSegmentFromShape(%p, %p, %d, %d, %d, %d, %d, %p, %p): stub\n",
        This,
        pStyle,
        wNumMeasures as i32,
        wShape as i32,
        wActivity as i32,
        fIntro,
        fEnd,
        pChordMap,
        ppSegment
    );
    return S_OK;
}

unsafe extern "system" fn IDirectMusicComposerImpl_ComposeTransition(
    iface: *mut IDirectMusicComposer,
    pFromSeg: *mut IDirectMusicSegment,
    pToSeg: *mut IDirectMusicSegment,
    mtTime: MUSIC_TIME,
    wCommand: WORD,
    dwFlags: DWORD,
    pChordMap: *mut IDirectMusicChordMap,
    ppTransSeg: *mut *mut IDirectMusicSegment,
) -> HRESULT {
    let mut This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    WINE_FIXME!("(%p, %p, %p, %ld, %d, %ld, %p, %p): stub\n", This, pFromSeg, pToSeg, mtTime, wCommand as ::core::ffi::c_int, dwFlags, pChordMap, ppTransSeg);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicComposerImpl_AutoTransition(
    iface: *mut IDirectMusicComposer,
    pPerformance: *mut IDirectMusicPerformance,
    pToSeg: *mut IDirectMusicSegment,
    wCommand: WORD,
    dwFlags: DWORD,
    pChordMap: *mut IDirectMusicChordMap,
    ppTransSeg: *mut *mut IDirectMusicSegment,
    ppToSegState: *mut *mut IDirectMusicSegmentState,
    ppTransSegState: *mut *mut IDirectMusicSegmentState,
) -> HRESULT {
    let This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    return S_OK;
}

unsafe extern "system" fn IDirectMusicComposerImpl_ComposeTemplateFromShape(iface: *mut IDirectMusicComposer, wNumMeasures: WORD, wShape: WORD, fIntro: BOOL, fEnd: BOOL, wEndLength: WORD, ppTemplate: *mut *mut IDirectMusicSegment) -> HRESULT {
    let mut This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    return S_OK;
}
unsafe extern "system" fn IDirectMusicComposerImpl_ChangeChordMap(
    mut iface: *mut IDirectMusicComposer,
    mut pSegment: *mut IDirectMusicSegment,
    mut fTrackScale: BOOL,
    mut pChordMap: *mut IDirectMusicChordMap,
) -> HRESULT {
    let mut This: *mut IDirectMusicComposerImpl = impl_from_IDirectMusicComposer(iface);
    WINE_FIXME!("(%p, %p, %d, %p): stub\n", This, pSegment, fTrackScale, pChordMap);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dmcomposer(riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut IDirectMusicComposerImpl = core::ptr::null_mut::<IDirectMusicComposerImpl>();
    let mut hr: HRESULT;

    // Diverges from the C, which stores through a NULL out-pointer.
    if ret_iface.is_null() {
        return E_POINTER;
    }
    *ret_iface = core::ptr::null_mut();
    obj = calloc(1, core::mem::size_of::<IDirectMusicComposerImpl>() as usize) as *mut IDirectMusicComposerImpl;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicComposer_iface.lpVtbl = &raw const dmcomposer_vtbl as *const IDirectMusicComposerVtbl;
    (*obj).ref_ = 1;

    hr = IDirectMusicComposer_QueryInterface(&raw mut (*obj).IDirectMusicComposer_iface, riid, ret_iface);
    IDirectMusicComposer_Release(&raw mut (*obj).IDirectMusicComposer_iface);

    return hr;
}

// COM vtable tables — generated from composer.c by vtbl_gen.py
/// composer.c:157 `static const IDirectMusicComposerVtbl dmcomposer_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmcomposer_vtbl: IDirectMusicComposerVtbl = IDirectMusicComposerVtbl {
    QueryInterface: Some(IDirectMusicComposerImpl_QueryInterface),
    AddRef: Some(IDirectMusicComposerImpl_AddRef),
    Release: Some(IDirectMusicComposerImpl_Release),
    ComposeSegmentFromTemplate: Some(IDirectMusicComposerImpl_ComposeSegmentFromTemplate),
    ComposeSegmentFromShape: Some(IDirectMusicComposerImpl_ComposeSegmentFromShape),
    ComposeTransition: Some(IDirectMusicComposerImpl_ComposeTransition),
    AutoTransition: Some(IDirectMusicComposerImpl_AutoTransition),
    ComposeTemplateFromShape: Some(IDirectMusicComposerImpl_ComposeTemplateFromShape),
    ChangeChordMap: Some(IDirectMusicComposerImpl_ChangeChordMap),
};
