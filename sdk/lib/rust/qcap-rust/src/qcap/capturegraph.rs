// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_15D0AD0B06C7: [u16; 8] = [0x0043u16, 0x0061, 0x0070, 0x0074, 0x0075, 0x0072, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_672398BDC9EA: [u16; 6] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_C499E6731899: [u16; 8] = [0x0050u16, 0x0072, 0x0065, 0x0076, 0x0069, 0x0065, 0x0077, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct CaptureGraphImpl {
    pub ICaptureGraphBuilder2_iface: ICaptureGraphBuilder2,
    pub ICaptureGraphBuilder_iface: ICaptureGraphBuilder,
    pub ref_: LONG,
    pub mygraph: *mut IGraphBuilder,
    pub csFilter: CRITICAL_SECTION,
}

unsafe extern "C" fn impl_from_ICaptureGraphBuilder(
    iface: *mut ICaptureGraphBuilder,
) -> *mut CaptureGraphImpl {
    return CONTAINING_RECORD!(iface, CaptureGraphImpl, ICaptureGraphBuilder_iface);
}

unsafe extern "C" fn impl_from_ICaptureGraphBuilder2(
    iface: *mut ICaptureGraphBuilder2,
) -> *mut CaptureGraphImpl {
    return CONTAINING_RECORD!(iface, CaptureGraphImpl, ICaptureGraphBuilder2_iface);
}
#[no_mangle]
pub unsafe extern "C" fn capture_graph_create(mut outer: *mut IUnknown, mut out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut CaptureGraphImpl = ::core::ptr::null_mut::<CaptureGraphImpl>();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    object = calloc(
        1 as usize,
        ::core::mem::size_of::<CaptureGraphImpl>() as usize,
    ) as *mut CaptureGraphImpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).ICaptureGraphBuilder2_iface.lpVtbl = &raw const builder2_Vtbl;
    (*object).ICaptureGraphBuilder_iface.lpVtbl = &raw const builder_Vtbl;
    (*object).ref_ = 1 as LONG;
    (*object).mygraph = ::core::ptr::null_mut::<IGraphBuilder>();
    InitializeCriticalSectionEx(
        &raw mut (*object).csFilter,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).csFilter.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), "\0").as_ptr() as *const u8 as *const ::core::ffi::c_char as DWORD_PTR;
    WINE_TRACE!("Created capture graph builder %p.\n", object);
    *out = &raw mut (*object).ICaptureGraphBuilder_iface as *mut IUnknown;
    return S_OK;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_QueryInterface(iface: *mut ICaptureGraphBuilder2, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface) as LPVOID;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_ICaptureGraphBuilder)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder_iface) as LPVOID;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_ICaptureGraphBuilder2)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface) as LPVOID;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn fnCaptureGraphBuilder2_AddRef(iface: *mut ICaptureGraphBuilder2) -> ULONG {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    let ref_: DWORD = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as DWORD;

    return ref_ as ULONG;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_Release(
    iface: *mut ICaptureGraphBuilder2,
) -> ULONG {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    if ref_0 == 0 {
        (*(*This).csFilter.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).csFilter));
        if !(*This).mygraph.is_null() {
            IGraphBuilder_Release((*This).mygraph);
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_SetFilterGraph(iface: *mut ICaptureGraphBuilder2, pfg: *mut IGraphBuilder) -> HRESULT {
    let mut pmev: *mut IMediaEvent = core::ptr::null_mut();
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);

    TRACE!("(%p/%p)->(%p)\n", This, iface, pfg);

    if !(*This).mygraph.is_null() {
        return E_UNEXPECTED;
    }

    if pfg.is_null() {
        return E_POINTER;
    }

    (*This).mygraph = pfg;
    IGraphBuilder_AddRef((*This).mygraph);
    if IGraphBuilder_QueryInterface(
        (*This).mygraph,
        &raw const IID_IMediaEvent,
        &raw mut pmev as *mut LPVOID,
    ) >= 0
    {
        IMediaEvent_CancelDefaultHandling(pmev, (EC_REPAINT) as LONG);
        IMediaEvent_Release(pmev);
    }
    return S_OK;
}
unsafe extern "system" fn fnCaptureGraphBuilder2_GetFilterGraph(iface: *mut ICaptureGraphBuilder2, pfg: *mut *mut IGraphBuilder) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);

    TRACE!("(%p/%p)->(%p)\n", This, iface, pfg);

    if pfg.is_null() {
        return E_POINTER;
    }

    *pfg = (*This).mygraph;
    if (*This).mygraph.is_null() {
        TRACE!("(%p) Getting NULL filtergraph\n", iface);
        return E_UNEXPECTED;
    }

    IGraphBuilder_AddRef((*This).mygraph);

    TRACE!("(%p) return filtergraph %p\n", iface, *pfg);
    return S_OK;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_SetOutputFileName(mut iface: *mut ICaptureGraphBuilder2, mut pType: *const GUID, mut lpstrFile: LPCOLESTR, mut ppf: *mut *mut IBaseFilter, mut ppSink: *mut *mut IFileSinkFilter) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    WINE_FIXME!("(%p/%p)->(%s, %s, %p, %p) Stub!\n", This, iface, debugstr_guid(pType as *const _GUID), debugstr_w(lpstrFile as *const WCHAR), ppf, ppSink);
    return E_NOTIMPL;
}

unsafe extern "C" fn pin_has_majortype(pin: *mut IPin, majortype: *const GUID) -> BOOL {
    let mut enummt: *mut IEnumMediaTypes = core::ptr::null_mut();
    let mut mt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();

    if (IPin_EnumMediaTypes(pin, core::ptr::addr_of_mut!(enummt)) < 0) {
        return (FALSE) as BOOL;
    }
    while IEnumMediaTypes_Next(enummt, 1, core::ptr::addr_of_mut!(mt), core::ptr::null_mut()) == S_OK {
        if IsEqualGUID!(core::ptr::addr_of!((*mt).majortype), majortype) != false {
            DeleteMediaType(mt);
            IEnumMediaTypes_Release(enummt);
            return (TRUE) as BOOL;
        }
        DeleteMediaType(mt);
    }
    IEnumMediaTypes_Release(enummt);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn pin_matches(
    pin: *mut IPin,
    dir: PIN_DIRECTION,
    category: *const GUID,
    majortype: *const GUID,
    unconnected: BOOL,
) -> BOOL {
    let mut candidate_dir: PIN_DIRECTION = PINDIR_INPUT;
    let mut hr: HRESULT;
    let mut peer: *mut IPin = core::ptr::null_mut::<IPin>();

    hr = IPin_QueryDirection(pin, &raw mut candidate_dir);
    if hr < 0 {
        ERR!("Failed to query direction, hr %#lx.\n", hr);
    }

    if dir as ::core::ffi::c_uint != candidate_dir as ::core::ffi::c_uint {
        return (FALSE) as BOOL;
    }

    if unconnected != 0
        && IPin_ConnectedTo(pin, &raw mut peer) == S_OK
        && !peer.is_null()
    {
        IPin_Release(peer);
        return (FALSE) as BOOL;
    }

    if !category.is_null() {
        let mut set: *mut IKsPropertySet = core::ptr::null_mut::<IKsPropertySet>();
        let mut property: GUID = GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        };
        let mut size: DWORD = 0;

        if IPin_QueryInterface(
            pin,
            &raw const IID_IKsPropertySet,
            &raw mut set as *mut *mut ::core::ffi::c_void,
        ) < 0
        {
            return (FALSE) as BOOL;
        }

        hr = IKsPropertySet_Get(
            set,
            &raw const AMPROPSETID_Pin,
            AMPROPERTY_PIN_CATEGORY as DWORD,
            NULL,
            0 as DWORD,
            &raw mut property as LPVOID,
            core::mem::size_of::<GUID>() as DWORD,
            &raw mut size,
        );
        IKsPropertySet_Release(set);
        if (hr < 0) || !IsEqualGUID!(&raw const property, category) {
            return (FALSE) as BOOL;
        }
    }

    if !majortype.is_null() && !(pin_has_majortype(pin, majortype) != 0) {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn find_interface_recurse(dir: PIN_DIRECTION, category: *const GUID, majortype: *const GUID, filter: *mut IBaseFilter, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut found_category: BOOL = (FALSE) as BOOL;
    let mut enumpins: *mut IEnumPins = core::ptr::null_mut();
    let mut pin: *mut IPin = core::ptr::null_mut();
    let mut peer: *mut IPin = core::ptr::null_mut();
    let mut info: PIN_INFO = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = IBaseFilter_EnumPins(filter, core::ptr::addr_of_mut!(enumpins));
    if hr < 0 {
        ERR!("Failed to enumerate pins, hr %#lx.\n", hr);
        return hr;
    }

    while IEnumPins_Next(enumpins, 1, core::ptr::addr_of_mut!(pin), core::ptr::null_mut()) == S_OK {
        if pin_matches(pin, dir, category, majortype, (FALSE) as BOOL) == 0 {
            IPin_Release(pin);
            continue;
        }

        if !category.is_null() {
            found_category = (TRUE) as BOOL;
        }

        if IPin_QueryInterface(pin, iid, out) == S_OK {
            IPin_Release(pin);
            IEnumPins_Release(enumpins);
            return S_OK;
        }

        hr = IPin_ConnectedTo(pin, core::ptr::addr_of_mut!(peer));
        IPin_Release(pin);
        if hr == S_OK {
            if IPin_QueryInterface(peer, iid, out) == S_OK {
                IPin_Release(peer);
                IEnumPins_Release(enumpins);
                return S_OK;
            }

            IPin_QueryPinInfo(peer, core::ptr::addr_of_mut!(info));
            IPin_Release(peer);

            if IBaseFilter_QueryInterface(info.pFilter, iid, out) == S_OK {
                IBaseFilter_Release(info.pFilter);
                IEnumPins_Release(enumpins);
                return S_OK;
            }

            hr = find_interface_recurse(dir, core::ptr::null(), core::ptr::null(), info.pFilter, iid, out);
            IBaseFilter_Release(info.pFilter);
            if hr == S_OK {
                IEnumPins_Release(enumpins);
                return S_OK;
            }
        }
    }
    IEnumPins_Release(enumpins);

    if !category.is_null() && found_category == 0 {
        return E_NOINTERFACE;
    }

    return E_FAIL;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_FindInterface(
    iface: *mut ICaptureGraphBuilder2,
    category: *const GUID,
    mut majortype: *const GUID,
    filter: *mut IBaseFilter,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let graph: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    let mut hr: HRESULT = 0;

    if filter.is_null() {
        return E_POINTER;
    }

    if !category.is_null() && IsEqualGUID!(category, &raw const LOOK_DOWNSTREAM_ONLY) != false {
        return find_interface_recurse(
            PINDIR_OUTPUT,
            core::ptr::null::<GUID>(),
            core::ptr::null::<GUID>(),
            filter,
            iid,
            out,
        );
    }

    if !category.is_null() && IsEqualGUID!(category, &raw const LOOK_UPSTREAM_ONLY) != false {
        return find_interface_recurse(
            PINDIR_INPUT,
            core::ptr::null::<GUID>(),
            core::ptr::null::<GUID>(),
            filter,
            iid,
            out,
        );
    }

    if IBaseFilter_QueryInterface(filter, iid, out) == S_OK {
        return S_OK;
    }

    if category.is_null() {
        majortype = core::ptr::null::<GUID>();
    }

    hr = find_interface_recurse(PINDIR_OUTPUT, category, majortype, filter, iid, out);
    if hr == S_OK || hr == E_NOINTERFACE {
        return hr;
    }

    return find_interface_recurse(
        PINDIR_INPUT,
        core::ptr::null::<GUID>(),
        core::ptr::null::<GUID>(),
        filter,
        iid,
        out,
    );
}

unsafe extern "C" fn match_smart_tee_pin(
    This: *mut CaptureGraphImpl,
    pCategory: *const GUID,
    pType: *const GUID,
    pSource: *mut IUnknown,
    source_out: *mut *mut IPin,
) -> HRESULT {
    let mut capture: *mut IPin = core::ptr::null_mut();
    let mut preview: *mut IPin = core::ptr::null_mut();
    let mut peer: *mut IPin = core::ptr::null_mut();
    let mut smartTee: *mut IBaseFilter = core::ptr::null_mut();
    let mut needSmartTee: BOOL = (FALSE) as BOOL;
    let mut hr: HRESULT;

    'end: {
        hr = ICaptureGraphBuilder2_FindPin(
            core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
            pSource,
            PINDIR_OUTPUT,
            core::ptr::addr_of!(PIN_CATEGORY_CAPTURE),
            pType,
            (FALSE) as BOOL,
            0,
            core::ptr::addr_of_mut!(capture),
        );
        if hr >= 0 {
            hr = ICaptureGraphBuilder2_FindPin(
                core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
                pSource,
                PINDIR_OUTPUT,
                core::ptr::addr_of!(PIN_CATEGORY_PREVIEW),
                pType,
                (FALSE) as BOOL,
                0,
                core::ptr::addr_of_mut!(preview),
            );
            if hr < 0 {
                needSmartTee = (TRUE) as BOOL;
            }
        } else {
            hr = E_INVALIDARG;
            break 'end;
        }
        if needSmartTee == 0 {
            if ((IsEqualIID!(pCategory, core::ptr::addr_of!(PIN_CATEGORY_CAPTURE))) != 0) {
                hr = IPin_ConnectedTo(capture, core::ptr::addr_of_mut!(peer));
                if hr == VFW_E_NOT_CONNECTED {
                    *source_out = capture;
                    IPin_AddRef(*source_out);
                    hr = S_OK;
                } else {
                    hr = E_INVALIDARG;
                }
            } else {
                hr = IPin_ConnectedTo(preview, core::ptr::addr_of_mut!(peer));
                if hr == VFW_E_NOT_CONNECTED {
                    *source_out = preview;
                    IPin_AddRef(*source_out);
                    hr = S_OK;
                } else {
                    hr = E_INVALIDARG;
                }
            }
            break 'end;
        }
        hr = IPin_ConnectedTo(capture, core::ptr::addr_of_mut!(peer));
        if hr >= 0 {
            let mut pinInfo: PIN_INFO = core::mem::zeroed();
            let mut classID: GUID = core::mem::zeroed();
            hr = IPin_QueryPinInfo(peer, core::ptr::addr_of_mut!(pinInfo));
            if hr >= 0 {
                hr = IBaseFilter_GetClassID(pinInfo.pFilter, core::ptr::addr_of_mut!(classID));
                if hr >= 0 {
                    if ((IsEqualIID!(
                        core::ptr::addr_of!(classID),
                        core::ptr::addr_of!(CLSID_SmartTee),
                    )) != 0) {
                        smartTee = pinInfo.pFilter;
                        IBaseFilter_AddRef(smartTee);
                    }
                }
                IBaseFilter_Release(pinInfo.pFilter);
            }
            if smartTee.is_null() {
                hr = E_INVALIDARG;
                break 'end;
            }
        } else if hr == VFW_E_NOT_CONNECTED {
            hr = CoCreateInstance(
                core::ptr::addr_of!(CLSID_SmartTee),
                core::ptr::null_mut(),
                CLSCTX_INPROC_SERVER,
                core::ptr::addr_of!(IID_IBaseFilter),
                core::ptr::addr_of_mut!(smartTee) as *mut LPVOID,
            );
            if hr >= 0 {
                hr = IGraphBuilder_AddFilter((*This).mygraph, smartTee, core::ptr::null_mut());
                if hr >= 0 {
                    let mut smartTeeInput: *mut IPin = core::ptr::null_mut();
                    hr = IBaseFilter_FindPin(
                        smartTee,
                        RUSTCONV_WSTR_672398BDC9EA.as_ptr(),
                        core::ptr::addr_of_mut!(smartTeeInput),
                    );
                    if hr >= 0 {
                        hr = IGraphBuilder_ConnectDirect(
                            (*This).mygraph,
                            capture,
                            smartTeeInput,
                            core::ptr::null(),
                        );
                        IPin_Release(smartTeeInput);
                    }
                }
            }
            if hr < 0 {
                hr = E_INVALIDARG;
                break 'end;
            }
        } else {
            hr = E_INVALIDARG;
            break 'end;
        }
        if ((IsEqualIID!(pCategory, core::ptr::addr_of!(PIN_CATEGORY_CAPTURE))) != 0) {
            hr = IBaseFilter_FindPin(smartTee, RUSTCONV_WSTR_15D0AD0B06C7.as_ptr(), source_out);
        } else {
            hr = IBaseFilter_FindPin(smartTee, RUSTCONV_WSTR_C499E6731899.as_ptr(), source_out);
            if hr >= 0 {
                hr = VFW_S_NOPREVIEWPIN;
            }
        }
    }

    // end:
    if !capture.is_null() {
        IPin_Release(capture);
    }
    if !preview.is_null() {
        IPin_Release(preview);
    }
    if !peer.is_null() {
        IPin_Release(peer);
    }
    if !smartTee.is_null() {
        IBaseFilter_Release(smartTee);
    }
    return hr;
}

unsafe extern "C" fn find_unconnected_source_from_pin(
    mut capture_graph: *mut CaptureGraphImpl,
    mut category: *const GUID,
    mut majortype: *const GUID,
    mut pin: *mut IPin,
    mut ret: *mut *mut IPin,
) -> HRESULT {
    let mut dir: PIN_DIRECTION = PINDIR_INPUT;
    let mut info: PIN_INFO = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut peer: *mut IPin = core::ptr::null_mut();

    IPin_QueryDirection(pin, &raw mut dir);
    if dir as ::core::ffi::c_uint != PINDIR_OUTPUT as ::core::ffi::c_uint {
        return VFW_E_INVALID_DIRECTION;
    }

    if !category.is_null()
        && (IsEqualGUID!(category, &raw const PIN_CATEGORY_CAPTURE) != false
            || IsEqualGUID!(category, &raw const PIN_CATEGORY_PREVIEW) != false)
    {
        hr = match_smart_tee_pin(
            capture_graph,
            category,
            majortype,
            pin as *mut IUnknown,
            &raw mut pin,
        );
        if hr < 0 {
            return hr;
        }

        if IPin_ConnectedTo(pin, &raw mut peer) < 0 {
            *ret = pin;
            return S_OK;
        }
    } else {
        if IPin_ConnectedTo(pin, &raw mut peer) < 0 {
            if pin_matches(
                pin,
                PINDIR_OUTPUT,
                category,
                majortype,
                (FALSE) as BOOL,
            ) == 0
            {
                return E_FAIL;
            }

            *ret = pin;
            IPin_AddRef(*ret);
            return S_OK;
        }
        IPin_AddRef(pin);
    }

    IPin_QueryPinInfo(peer, &raw mut info);
    hr = find_unconnected_source_from_filter(capture_graph, category, majortype, info.pFilter, ret);
    IBaseFilter_Release(info.pFilter);
    IPin_Release(peer);
    IPin_Release(pin);
    return hr;
}

unsafe extern "C" fn find_unconnected_source_from_filter(capture_graph: *mut CaptureGraphImpl, category: *const GUID, majortype: *const GUID, filter: *mut IBaseFilter, ret: *mut *mut IPin) -> HRESULT {
    let mut enumpins: *mut IEnumPins = core::mem::zeroed();
    let mut pin: *mut IPin = core::ptr::null_mut();
    let mut peer: *mut IPin = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !category.is_null()
        && (IsEqualGUID!(category, core::ptr::addr_of!(PIN_CATEGORY_CAPTURE)) != false
            || IsEqualGUID!(category, core::ptr::addr_of!(PIN_CATEGORY_PREVIEW)) != false)
    {
        hr = match_smart_tee_pin(capture_graph, category, majortype, filter as *mut IUnknown, core::ptr::addr_of_mut!(pin));
        if hr < 0 {
            return hr;
        }

        if IPin_ConnectedTo(pin, core::ptr::addr_of_mut!(peer)) < 0 {
            *ret = pin;
            return hr;
        }

        IPin_Release(peer);
        IPin_Release(pin);
        return E_INVALIDARG;
    }

    hr = IBaseFilter_EnumPins(filter, core::ptr::addr_of_mut!(enumpins));
    if hr < 0 {
        return hr;
    }

    while IEnumPins_Next(enumpins, 1, core::ptr::addr_of_mut!(pin), core::ptr::null_mut()) == S_OK {
        hr = find_unconnected_source_from_pin(capture_graph, category, majortype, pin, ret);
        if hr >= 0 {
            IEnumPins_Release(enumpins);
            IPin_Release(pin);
            return hr;
        }
        IPin_Release(pin);
    }
    IEnumPins_Release(enumpins);

    return E_INVALIDARG;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_RenderStream(
    iface: *mut ICaptureGraphBuilder2,
    category: *const GUID,
    majortype: *const GUID,
    source: *mut IUnknown,
    pfCompressor: *mut IBaseFilter,
    mut pfRenderer: *mut IBaseFilter,
) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    let mut source_out: *mut IPin = core::ptr::null_mut();
    let mut renderer_in: *mut IPin = core::ptr::null_mut();
    let mut rendererNeedsRelease: BOOL = (FALSE) as BOOL;
    let mut hr: HRESULT;
    let mut return_hr: HRESULT = S_OK;
    let mut filter: *mut IBaseFilter = core::ptr::null_mut();
    let mut pin: *mut IPin = core::ptr::null_mut();

    if (*This).mygraph.is_null()
    {
        return E_UNEXPECTED;
    }

    if !category.is_null() && IsEqualGUID!(category, &raw const PIN_CATEGORY_VBI)
    {
        return E_NOTIMPL;
    }

    if IUnknown_QueryInterface(source, &raw const IID_IPin, &raw mut pin as *mut *mut core::ffi::c_void) == S_OK
    {
        hr = find_unconnected_source_from_pin(This, category, majortype, pin, &raw mut source_out);
        IPin_Release(pin);
    }
    else if IUnknown_QueryInterface(source, &raw const IID_IBaseFilter, &raw mut filter as *mut *mut core::ffi::c_void) == S_OK
    {
        hr = find_unconnected_source_from_filter(This, category, majortype, filter, &raw mut source_out);
        IBaseFilter_Release(filter);
    }
    else
    {
        WARN!("Source object does not expose IBaseFilter or IPin.\n");
        return E_INVALIDARG;
    }
    if hr < 0
    {
        return hr;
    }
    return_hr = hr;

    if pfRenderer.is_null()
    {
        let mut enumMedia: *mut IEnumMediaTypes = core::ptr::null_mut();
        hr = IPin_EnumMediaTypes(source_out, &raw mut enumMedia);
        if hr >= 0 {
            let mut mediaType: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
            hr = IEnumMediaTypes_Next(enumMedia, 1, &raw mut mediaType, core::ptr::null_mut());
            if hr >= 0 {
                if ((IsEqualIID!(&raw const (*mediaType).majortype, &raw const MEDIATYPE_Video)) != 0) {
                    hr = CoCreateInstance(&raw const CLSID_VideoRenderer, core::ptr::null_mut(), CLSCTX_INPROC_SERVER,
                            &raw const IID_IBaseFilter, &raw mut pfRenderer as *mut LPVOID);
                } else if ((IsEqualIID!(&raw const (*mediaType).majortype, &raw const MEDIATYPE_Audio)) != 0) {
                    hr = CoCreateInstance(&raw const CLSID_DSoundRender, core::ptr::null_mut(), CLSCTX_INPROC_SERVER,
                            &raw const IID_IBaseFilter, &raw mut pfRenderer as *mut LPVOID);
                } else {
                    WARN!("cannot automatically load renderer for majortype %s\n", debugstr_guid(&raw const (*mediaType).majortype));
                    hr = E_FAIL;
                }
                if hr >= 0 {
                    rendererNeedsRelease = (TRUE) as BOOL;
                    hr = IGraphBuilder_AddFilter((*This).mygraph, pfRenderer, core::ptr::null());
                }
                DeleteMediaType(mediaType);
            }
            IEnumMediaTypes_Release(enumMedia);
        }
        if hr < 0 {
            if rendererNeedsRelease != 0 {
                IBaseFilter_Release(pfRenderer);
            }
            IPin_Release(source_out);
            return hr;
        }
    }

    hr = ICaptureGraphBuilder2_FindPin(iface, pfRenderer as *mut IUnknown, PINDIR_INPUT, core::ptr::null(), core::ptr::null(), (TRUE) as BOOL, 0, &raw mut renderer_in);
    if hr < 0
    {
        if rendererNeedsRelease != 0 {
            IBaseFilter_Release(pfRenderer);
        }
        IPin_Release(source_out);
        return hr;
    }

    if pfCompressor.is_null() {
        hr = IGraphBuilder_Connect((*This).mygraph, source_out, renderer_in);
    }
    else
    {
        let mut compressor_in: *mut IPin = core::ptr::null_mut();
        let mut compressor_out: *mut IPin = core::ptr::null_mut();

        hr = ICaptureGraphBuilder2_FindPin(iface, pfCompressor as *mut IUnknown,
                PINDIR_INPUT, core::ptr::null(), core::ptr::null(), (TRUE) as BOOL, 0, &raw mut compressor_in);
        if hr >= 0
        {
            hr = IGraphBuilder_Connect((*This).mygraph, source_out, compressor_in);
            IPin_Release(compressor_in);
        }

        if hr >= 0
        {
            hr = ICaptureGraphBuilder2_FindPin(iface, pfCompressor as *mut IUnknown,
                    PINDIR_OUTPUT, core::ptr::null(), core::ptr::null(), (TRUE) as BOOL, 0, &raw mut compressor_out);
            if hr >= 0
            {
                hr = IGraphBuilder_Connect((*This).mygraph, compressor_out, renderer_in);
                IPin_Release(compressor_out);
            }
        }
    }

    IPin_Release(source_out);
    IPin_Release(renderer_in);
    if rendererNeedsRelease != 0 {
        IBaseFilter_Release(pfRenderer);
    }
    if hr >= 0 {
        return return_hr;
    }
    return hr;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_ControlStream(iface: *mut ICaptureGraphBuilder2, pCategory: *const GUID, pType: *const GUID, pFilter: *mut IBaseFilter, pstart: *mut REFERENCE_TIME, pstop: *mut REFERENCE_TIME, wStartCookie: WORD, wStopCookie: WORD) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn fnCaptureGraphBuilder2_AllocCapFile(iface: *mut ICaptureGraphBuilder2, lpwstr: LPCOLESTR, dwlSize: DWORDLONG) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    WINE_FIXME!("(%p/%p)->(%s, 0x%s) Stub!\n", This, iface, debugstr_w(lpwstr as *const WCHAR), wine_dbgstr_longlong(dwlSize as ULONGLONG));
    return E_NOTIMPL;
}
unsafe extern "system" fn fnCaptureGraphBuilder2_CopyCaptureFile(iface: *mut ICaptureGraphBuilder2, lpwstrOld: LPOLESTR, lpwstrNew: LPOLESTR, fAllowEscAbort: ::core::ffi::c_int, pCallback: *mut IAMCopyCaptureFileProgress) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);
    WINE_FIXME!("(%p/%p)->(%s, %s, %i, %p) Stub!\n", This, iface, debugstr_w(lpwstrOld as *const WCHAR), debugstr_w(lpwstrNew as *const WCHAR), fAllowEscAbort, pCallback);
    return E_NOTIMPL;
}

unsafe extern "system" fn fnCaptureGraphBuilder2_FindPin(iface: *mut ICaptureGraphBuilder2, pSource: *mut IUnknown, pindir: PIN_DIRECTION, pCategory: *const GUID, pType: *const GUID, fUnconnected: BOOL, num: INT, ppPin: *mut *mut IPin) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut enumpins: *mut IEnumPins = core::ptr::null_mut();
    let mut pin: *mut IPin = core::ptr::null_mut();
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder2(iface);

    pin = core::ptr::null_mut();

    hr = IUnknown_QueryInterface(
        pSource,
        core::ptr::addr_of!(IID_IPin),
        core::ptr::addr_of_mut!(pin) as *mut *mut core::ffi::c_void,
    );
    if hr == E_NOINTERFACE {
        let mut filter: *mut IBaseFilter = core::ptr::null_mut();
        let mut numcurrent: core::ffi::c_int = 0;

        hr = IUnknown_QueryInterface(
            pSource,
            core::ptr::addr_of!(IID_IBaseFilter),
            core::ptr::addr_of_mut!(filter) as *mut *mut core::ffi::c_void,
        );
        if hr == E_NOINTERFACE {
            WARN!("Input not filter or pin?!\n");
            return E_NOINTERFACE;
        }

        hr = IBaseFilter_EnumPins(filter, core::ptr::addr_of_mut!(enumpins));
        if hr < 0 {
            WARN!("Could not enumerate\n");
            IBaseFilter_Release(filter);
            return hr;
        }

        while 1 != 0 {
            let mut fetched: ULONG = 0;

            hr = IEnumPins_Next(
                enumpins,
                1,
                core::ptr::addr_of_mut!(pin),
                core::ptr::addr_of_mut!(fetched),
            );
            if hr == VFW_E_ENUM_OUT_OF_SYNC {
                numcurrent = 0;
                IEnumPins_Reset(enumpins);
                pin = core::ptr::null_mut();
                continue;
            }
            if hr != S_OK {
                break;
            }
            if fetched != 1 {
                hr = E_FAIL;
                break;
            }

            if pin_matches(pin, pindir, pCategory, pType, fUnconnected) != 0 && {
                let fresh20 = numcurrent;
                numcurrent = numcurrent + 1;
                fresh20 == num
            } {
                break;
            }
            IPin_Release(pin);
            pin = core::ptr::null_mut();
        }
        IEnumPins_Release(enumpins);
        IBaseFilter_Release(filter);

        if hr != S_OK {
            WARN!(
                "Could not find %s pin # %d\n",
                if pindir == PINDIR_OUTPUT {
                    b"output\0".as_ptr() as *const core::ffi::c_char
                } else {
                    b"input\0".as_ptr() as *const core::ffi::c_char
                },
                numcurrent
            );
            return E_FAIL;
        }
    } else if pin_matches(pin, pindir, pCategory, pType, fUnconnected) == 0 {
        IPin_Release(pin);
        return E_FAIL;
    }

    *ppPin = pin;
    return S_OK;
}

unsafe extern "system" fn fnCaptureGraphBuilder_QueryInterface(iface: *mut ICaptureGraphBuilder, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    WINE_TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_QueryInterface(
        core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
        riid,
        ppv as *mut *mut ::core::ffi::c_void,
    );
}

unsafe extern "system" fn fnCaptureGraphBuilder_AddRef(iface: *mut ICaptureGraphBuilder) -> ULONG {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    WINE_TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_AddRef(core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface));
}

unsafe extern "system" fn fnCaptureGraphBuilder_Release(iface: *mut ICaptureGraphBuilder) -> ULONG {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_Release(core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface));
}

unsafe extern "system" fn fnCaptureGraphBuilder_SetFiltergraph(mut iface: *mut ICaptureGraphBuilder, mut pfg: *mut IGraphBuilder) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    WINE_TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_SetFiltergraph(core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface), pfg);
}

unsafe extern "system" fn fnCaptureGraphBuilder_GetFiltergraph(iface: *mut ICaptureGraphBuilder, pfg: *mut *mut IGraphBuilder) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_GetFiltergraph(core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface), pfg);
}
unsafe extern "system" fn fnCaptureGraphBuilder_SetOutputFileName(mut iface: *mut ICaptureGraphBuilder, mut pType: *const GUID, mut lpstrFile: LPCOLESTR, mut ppf: *mut *mut IBaseFilter, mut ppSink: *mut *mut IFileSinkFilter) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    WINE_TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_SetOutputFileName(
        core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
        pType,
        lpstrFile,
        ppf,
        ppSink,
    );
}
unsafe extern "system" fn fnCaptureGraphBuilder_FindInterface(iface: *mut ICaptureGraphBuilder, pCategory: *const GUID, pf: *mut IBaseFilter, riid: *const IID, ppint: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    WINE_TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_FindInterface(
        core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
        pCategory,
        core::ptr::null::<GUID>(),
        pf,
        riid,
        ppint,
    );
}

unsafe extern "system" fn fnCaptureGraphBuilder_RenderStream(iface: *mut ICaptureGraphBuilder, pCategory: *const GUID, pSource: *mut IUnknown, pfCompressor: *mut IBaseFilter, pfRenderer: *mut IBaseFilter) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    return ICaptureGraphBuilder2_RenderStream(core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface), pCategory, core::ptr::null_mut(), pSource, pfCompressor, pfRenderer);
}

unsafe extern "system" fn fnCaptureGraphBuilder_ControlStream(mut iface: *mut ICaptureGraphBuilder, mut pCategory: *const GUID, mut pFilter: *mut IBaseFilter, mut pstart: *mut REFERENCE_TIME, mut pstop: *mut REFERENCE_TIME, mut wStartCookie: WORD, mut wStopCookie: WORD) -> HRESULT {
    let mut This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    WINE_TRACE!("%p --> Forwarding to v2 (%p)\n", iface, This);
    return ICaptureGraphBuilder2_ControlStream(
        core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
        pCategory,
        core::ptr::null::<GUID>(),
        pFilter,
        pstart,
        pstop,
        wStartCookie,
        wStopCookie,
    );
}

unsafe extern "system" fn fnCaptureGraphBuilder_AllocCapFile(iface: *mut ICaptureGraphBuilder, lpstr: LPCOLESTR, dwlSize: DWORDLONG) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    return ICaptureGraphBuilder2_AllocCapFile(
        core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
        lpstr,
        dwlSize,
    );
}
unsafe extern "system" fn fnCaptureGraphBuilder_CopyCaptureFile(iface: *mut ICaptureGraphBuilder, lpwstrOld: LPOLESTR, lpwstrNew: LPOLESTR, fAllowEscAbort: ::core::ffi::c_int, pCallback: *mut IAMCopyCaptureFileProgress) -> HRESULT {
    let This: *mut CaptureGraphImpl = impl_from_ICaptureGraphBuilder(iface);
    return ICaptureGraphBuilder2_CopyCaptureFile(
        core::ptr::addr_of_mut!((*This).ICaptureGraphBuilder2_iface),
        lpwstrOld,
        lpwstrNew,
        fAllowEscAbort,
        pCallback,
    );
}

// COM vtable tables — generated from capturegraph.c by vtbl_gen.py
/// capturegraph.c:823 `static const ICaptureGraphBuilder2Vtbl builder2_Vtbl`  (slot order: rust:types_amd64.rs)
pub static builder2_Vtbl: ICaptureGraphBuilder2Vtbl = ICaptureGraphBuilder2Vtbl {
    QueryInterface: Some(fnCaptureGraphBuilder2_QueryInterface),
    AddRef: Some(fnCaptureGraphBuilder2_AddRef),
    Release: Some(fnCaptureGraphBuilder2_Release),
    SetFiltergraph: Some(fnCaptureGraphBuilder2_SetFilterGraph),
    GetFiltergraph: Some(fnCaptureGraphBuilder2_GetFilterGraph),
    SetOutputFileName: Some(fnCaptureGraphBuilder2_SetOutputFileName),
    FindInterface: Some(fnCaptureGraphBuilder2_FindInterface),
    RenderStream: Some(fnCaptureGraphBuilder2_RenderStream),
    ControlStream: Some(fnCaptureGraphBuilder2_ControlStream),
    AllocCapFile: Some(fnCaptureGraphBuilder2_AllocCapFile),
    CopyCaptureFile: Some(fnCaptureGraphBuilder2_CopyCaptureFile),
    FindPin: Some(fnCaptureGraphBuilder2_FindPin),
};

/// capturegraph.c:949 `static const ICaptureGraphBuilderVtbl builder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static builder_Vtbl: ICaptureGraphBuilderVtbl = ICaptureGraphBuilderVtbl {
    QueryInterface: Some(fnCaptureGraphBuilder_QueryInterface),
    AddRef: Some(fnCaptureGraphBuilder_AddRef),
    Release: Some(fnCaptureGraphBuilder_Release),
    SetFiltergraph: Some(fnCaptureGraphBuilder_SetFiltergraph),
    GetFiltergraph: Some(fnCaptureGraphBuilder_GetFiltergraph),
    SetOutputFileName: Some(fnCaptureGraphBuilder_SetOutputFileName),
    FindInterface: Some(fnCaptureGraphBuilder_FindInterface),
    RenderStream: Some(fnCaptureGraphBuilder_RenderStream),
    ControlStream: Some(fnCaptureGraphBuilder_ControlStream),
    AllocCapFile: Some(fnCaptureGraphBuilder_AllocCapFile),
    CopyCaptureFile: Some(fnCaptureGraphBuilder_CopyCaptureFile),
};
