// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_08E65B2DF2FA: [u16; 7] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_B5B0A80B585D: [u16; 13] = [
    0x0046u16, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct MediaDetImpl {
    pub IUnknown_inner: IUnknown,
    pub IMediaDet_iface: IMediaDet,
    pub outer_unk: *mut IUnknown,
    pub ref_: LONG,
    pub graph: *mut IGraphBuilder,
    pub source: *mut IBaseFilter,
    pub splitter: *mut IBaseFilter,
    pub filename: *mut WCHAR,
    pub num_streams: LONG,
    pub cur_stream: LONG,
    pub cur_pin: *mut IPin,
}

// WINE_DEFAULT_DEBUG_CHANNEL(quartz)

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut MediaDetImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(MediaDetImpl, IUnknown_inner)) as *mut MediaDetImpl;
}

unsafe extern "C" fn impl_from_IMediaDet(iface: *mut IMediaDet) -> *mut MediaDetImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(MediaDetImpl, IMediaDet_iface)) as *mut MediaDetImpl;
}

unsafe extern "C" fn MD_cleanup(mut This: *mut MediaDetImpl) {
    if !(*This).cur_pin.is_null() {
        IPin_Release((*This).cur_pin);
    }
    (*This).cur_pin = ::core::ptr::null_mut::<IPin>();
    if !(*This).source.is_null() {
        IBaseFilter_Release((*This).source);
    }
    (*This).source = ::core::ptr::null_mut::<IBaseFilter>();
    if !(*This).splitter.is_null() {
        IBaseFilter_Release((*This).splitter);
    }
    (*This).splitter = ::core::ptr::null_mut::<IBaseFilter>();
    if !(*This).graph.is_null() {
        IGraphBuilder_Release((*This).graph);
    }
    (*This).graph = ::core::ptr::null_mut::<IGraphBuilder>();
    free((*This).filename as *mut ::core::ffi::c_void);
    (*This).filename = ::core::ptr::null_mut::<WCHAR>();
    (*This).num_streams = -(1 as LONG);
    (*This).cur_stream = 0 as LONG;
}

unsafe extern "C" fn get_filter_info(moniker: *mut IMoniker, clsid: *mut GUID, var: *mut VARIANT) -> HRESULT {
    let mut prop_bag: *mut IPropertyBag = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IMoniker_BindToStorage(
        moniker,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IPropertyBag),
        &mut prop_bag as *mut *mut IPropertyBag as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("Failed to get property bag, hr %#lx.\n", hr);
        return hr;
    }

    VariantInit(var);
    V_VT!(var) = VT_BSTR as VARTYPE;
    hr = IPropertyBag_Read(prop_bag, RUSTCONV_WSTR_AFF3436D7481.as_ptr(), var, core::ptr::null_mut());
    if hr < 0 {
        ERR!("Failed to get CLSID, hr %#lx.\n", hr);
        IPropertyBag_Release(prop_bag);
        return hr;
    }
    CLSIDFromString(V_BSTR!(var), clsid);
    VariantClear(var);

    hr = IPropertyBag_Read(prop_bag, RUSTCONV_WSTR_B5B0A80B585D.as_ptr(), var, core::ptr::null_mut());
    if hr < 0 {
        ERR!("Failed to get name, hr %#lx.\n", hr);
    }

    IPropertyBag_Release(prop_bag);
    return hr;
}

unsafe extern "C" fn get_pin_media_type(pin: *mut IPin, out: *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut enummt: *mut IEnumMediaTypes = core::ptr::null_mut();
    let mut pmt: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IPin_EnumMediaTypes(pin, core::ptr::addr_of_mut!(enummt));
    if hr < 0 {
        return hr;
    }
    hr = IEnumMediaTypes_Next(
        enummt,
        1 as ULONG,
        core::ptr::addr_of_mut!(pmt),
        core::ptr::null_mut(),
    );
    IEnumMediaTypes_Release(enummt);
    if hr != S_OK {
        return E_NOINTERFACE;
    }

    *out = *pmt;
    CoTaskMemFree(pmt as LPVOID);
    return S_OK;
}

unsafe extern "C" fn find_splitter(detector: *mut MediaDetImpl) -> HRESULT {
    let mut source_pin: *mut IPin = core::ptr::null_mut();
    let mut splitter_pin: *mut IPin = core::ptr::null_mut();
    let mut enum_moniker: *mut IEnumMoniker = core::ptr::null_mut();
    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut splitter: *mut IBaseFilter = core::ptr::null_mut();
    let mut enum_pins: *mut IEnumPins = core::ptr::null_mut();
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut type_: [GUID; 2] = core::mem::zeroed();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut clsid: GUID = core::mem::zeroed();

    hr = IBaseFilter_EnumPins((*detector).source, core::ptr::addr_of_mut!(enum_pins));
    if hr < 0 {
        ERR!("Failed to enumerate source pins, hr %#lx.\n", hr);
        return hr;
    }
    hr = IEnumPins_Next(
        enum_pins,
        1,
        core::ptr::addr_of_mut!(source_pin),
        core::ptr::null_mut(),
    );
    IEnumPins_Release(enum_pins);
    if hr != S_OK {
        ERR!("Failed to get source pin, hr %#lx.\n", hr);
        return hr;
    }

    hr = get_pin_media_type(source_pin, core::ptr::addr_of_mut!(mt));
    if hr < 0 {
        ERR!("Failed to get media type, hr %#lx.\n", hr);
        IPin_Release(source_pin);
        return hr;
    }

    type_[0] = mt.majortype;
    type_[1] = mt.subtype;
    FreeMediaType(core::ptr::addr_of_mut!(mt));

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterMapper2),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapper) as *mut LPVOID,
    );
    if hr < 0 {
        IPin_Release(source_pin);
        return hr;
    }

    hr = IFilterMapper2_EnumMatchingFilters(
        mapper,
        core::ptr::addr_of_mut!(enum_moniker),
        0,
        (TRUE) as BOOL,
        MERIT_UNLIKELY,
        (FALSE) as BOOL,
        1,
        addr_of_mut!(type_) as *mut GUID,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (TRUE) as BOOL,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    IFilterMapper2_Release(mapper);
    if hr < 0 {
        IPin_Release(source_pin);
        return hr;
    }

    hr = E_NOINTERFACE;
    'walk: while IEnumMoniker_Next(
        enum_moniker,
        1,
        core::ptr::addr_of_mut!(mon),
        core::ptr::null_mut(),
    ) == S_OK
    {
        hr = get_filter_info(
            mon,
            core::ptr::addr_of_mut!(clsid),
            core::ptr::addr_of_mut!(var),
        );
        IMoniker_Release(mon);
        if hr < 0 {
            continue 'walk;
        }

        hr = CoCreateInstance(
            core::ptr::addr_of_mut!(clsid),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IBaseFilter),
            core::ptr::addr_of_mut!(splitter) as *mut LPVOID,
        );
        if hr < 0 {
            VariantClear(core::ptr::addr_of_mut!(var));
            continue 'walk;
        }

        hr = IGraphBuilder_AddFilter(
            (*detector).graph,
            splitter,
            V_BSTR!(core::ptr::addr_of_mut!(var)),
        );
        VariantClear(core::ptr::addr_of_mut!(var));
        if hr < 0 {
            IBaseFilter_Release(splitter);
            continue 'walk;
        }

        'next: {
            hr = IBaseFilter_EnumPins(splitter, core::ptr::addr_of_mut!(enum_pins));
            if hr < 0 {
                break 'next;
            }

            hr = IEnumPins_Next(
                enum_pins,
                1,
                core::ptr::addr_of_mut!(splitter_pin),
                core::ptr::null_mut(),
            );
            IEnumPins_Release(enum_pins);
            if hr != S_OK {
                break 'next;
            }

            hr = IPin_Connect(source_pin, splitter_pin, core::ptr::null());
            IPin_Release(splitter_pin);
            if hr >= 0 {
                (*detector).splitter = splitter;
                break 'walk;
            }
        }

        IGraphBuilder_RemoveFilter((*detector).graph, splitter);
        IBaseFilter_Release(splitter);
    }

    IEnumMoniker_Release(enum_moniker);
    IPin_Release(source_pin);
    return hr;
}

unsafe extern "system" fn MediaDet_inner_QueryInterface(iface: *mut IUnknown, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IUnknown(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid as *const GUID, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid as *const GUID, core::ptr::addr_of!(IID_IMediaDet)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IMediaDet_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s,%p): not found\n", This, debugstr_guid(riid), ppv);
    }

    if (*ppv).is_null() {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn MediaDet_inner_AddRef(mut iface: *mut IUnknown) -> ULONG {
    let mut detector: *mut MediaDetImpl = impl_from_IUnknown(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*detector).ref_) as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", detector, refcount);
    return refcount;
}
unsafe extern "system" fn MediaDet_inner_Release(iface: *mut IUnknown) -> ULONG {
    let detector: *mut MediaDetImpl = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*detector).ref_)) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", detector, refcount);
    if refcount == 0 {
        MD_cleanup(detector);
        CoTaskMemFree(detector as LPVOID);
    }
    return refcount;
}

unsafe extern "system" fn MediaDet_QueryInterface(iface: *mut IMediaDet, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn MediaDet_AddRef(iface: *mut IMediaDet) -> ULONG {
    let This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    return IUnknown_AddRef((*This).outer_unk);
}

unsafe extern "system" fn MediaDet_Release(iface: *mut IMediaDet) -> ULONG {
    let This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn MediaDet_get_Filter(iface: *mut IMediaDet, filter: *mut *mut IUnknown) -> HRESULT {
    let detector: *mut MediaDetImpl = impl_from_IMediaDet(iface);

    if filter.is_null() {
        return E_POINTER;
    }

    *filter = (*detector).source as *mut IUnknown;
    if !(*filter).is_null() {
        IUnknown_AddRef(*filter);
    } else {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn MediaDet_put_Filter(iface: *mut IMediaDet, unk: *mut IUnknown) -> HRESULT {
    let detector: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut graph: *mut IGraphBuilder = core::ptr::null_mut();
    let mut filter: *mut IBaseFilter = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("detector %p, unk %p.\n", detector, unk);

    if unk.is_null() {
        return E_POINTER;
    }

    if {
        hr = IUnknown_QueryInterface(
            unk,
            core::ptr::addr_of!(IID_IBaseFilter),
            core::ptr::addr_of_mut!(filter) as *mut *mut core::ffi::c_void,
        );
        hr
    } < 0
    {
        WARN!("Object does not expose IBaseFilter.\n");
        return hr;
    }

    if !(*detector).graph.is_null() {
        MD_cleanup(detector);
    }

    if {
        hr = CoCreateInstance(
            core::ptr::addr_of!(CLSID_FilterGraph),
            core::ptr::null_mut::<IUnknown>(),
            CLSCTX_INPROC_SERVER as DWORD,
            core::ptr::addr_of!(IID_IGraphBuilder),
            core::ptr::addr_of_mut!(graph) as *mut LPVOID,
        );
        hr
    } < 0
    {
        IBaseFilter_Release(filter);
        return hr;
    }

    if {
        hr = IGraphBuilder_AddFilter(graph, filter, RUSTCONV_WSTR_08E65B2DF2FA.as_ptr());
        hr
    } < 0
    {
        IGraphBuilder_Release(graph);
        IBaseFilter_Release(filter);
        return hr;
    }

    (*detector).graph = graph;
    (*detector).source = filter;
    if find_splitter(detector) < 0 {
        (*detector).splitter = (*detector).source;
        IBaseFilter_AddRef((*detector).splitter);
    }

    return IMediaDet_put_CurrentStream(
        core::ptr::addr_of_mut!((*detector).IMediaDet_iface),
        0,
    );
}

unsafe extern "system" fn MediaDet_get_OutputStreams(iface: *mut IMediaDet, pVal: *mut LONG) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut pins: *mut IEnumPins = core::ptr::null_mut::<IEnumPins>();
    let mut pin: *mut IPin = core::ptr::null_mut::<IPin>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p)\n", This);

    if (*This).splitter.is_null() {
        return E_INVALIDARG;
    }

    if (*This).num_streams != -1 {
        *pVal = (*This).num_streams;
        return S_OK;
    }

    *pVal = 0;

    hr = IBaseFilter_EnumPins((*This).splitter, core::ptr::addr_of_mut!(pins));
    if hr < 0 {
        return hr;
    }

    while IEnumPins_Next(
        pins,
        1,
        core::ptr::addr_of_mut!(pin),
        core::ptr::null_mut(),
    ) == S_OK
    {
        let mut dir: PIN_DIRECTION = PINDIR_INPUT;
        hr = IPin_QueryDirection(pin, core::ptr::addr_of_mut!(dir));
        IPin_Release(pin);
        if hr < 0 {
            IEnumPins_Release(pins);
            return hr;
        }

        if dir as ::core::ffi::c_uint == PINDIR_OUTPUT as ::core::ffi::c_uint {
            *pVal += 1;
        }
    }
    IEnumPins_Release(pins);

    (*This).num_streams = *pVal;
    return S_OK;
}

unsafe extern "system" fn MediaDet_get_CurrentStream(iface: *mut IMediaDet, pVal: *mut LONG) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);

    if pVal.is_null() {
        return E_POINTER;
    }

    *pVal = (*This).cur_stream;
    return S_OK;
}

unsafe extern "C" fn SetCurPin(This: *mut MediaDetImpl, mut strm: LONG) -> HRESULT {
    let mut pins: *mut IEnumPins = core::ptr::null_mut::<IEnumPins>();
    let mut pin: *mut IPin = core::ptr::null_mut::<IPin>();
    let mut hr: HRESULT;

    assert!(((!(*This).splitter.is_null())));
    assert!((0 <= strm && strm < (*This).num_streams));

    if !(*This).cur_pin.is_null() {
        IPin_Release((*This).cur_pin);
        (*This).cur_pin = core::ptr::null_mut::<IPin>();
    }

    hr = IBaseFilter_EnumPins((*This).splitter, core::ptr::addr_of_mut!(pins));
    if hr < 0 {
        return hr;
    }

    while IEnumPins_Next(
        pins,
        1,
        core::ptr::addr_of_mut!(pin),
        core::ptr::null_mut::<ULONG>(),
    ) == S_OK
        && (*This).cur_pin.is_null()
    {
        let mut dir: PIN_DIRECTION = PINDIR_INPUT;
        hr = IPin_QueryDirection(pin, core::ptr::addr_of_mut!(dir));
        if hr < 0 {
            IPin_Release(pin);
            IEnumPins_Release(pins);
            return hr;
        }

        if dir as u32 == PINDIR_OUTPUT as u32 && {
            let fresh20 = strm;
            strm = strm - 1;
            fresh20 == 0
        } {
            (*This).cur_pin = pin;
        } else {
            IPin_Release(pin);
        }
    }
    IEnumPins_Release(pins);

    assert!(((!(*This).cur_pin.is_null())));
    return S_OK;
}

unsafe extern "system" fn MediaDet_put_CurrentStream(iface: *mut IMediaDet, newVal: LONG) -> HRESULT {
    let This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut hr: HRESULT;

    if (*This).num_streams == -1 {
        let mut n: LONG = 0;
        hr = MediaDet_get_OutputStreams(iface, core::ptr::addr_of_mut!(n));
        if hr < 0 {
            return hr;
        }
    }

    if newVal < 0 || (*This).num_streams <= newVal {
        return E_INVALIDARG;
    }

    hr = SetCurPin(This, newVal);
    if hr < 0 {
        return hr;
    }

    (*This).cur_stream = newVal;
    return S_OK;
}

unsafe extern "system" fn MediaDet_get_StreamType(iface: *mut IMediaDet, majortype: *mut GUID) -> HRESULT {
    let mut detector: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("detector %p, majortype %p.\n", detector, majortype);

    if majortype.is_null() {
        return E_POINTER;
    }

    hr = IMediaDet_get_StreamMediaType(iface, core::ptr::addr_of_mut!(mt));
    if hr >= 0 {
        *majortype = mt.majortype;
        FreeMediaType(core::ptr::addr_of_mut!(mt));
    }

    return hr;
}

unsafe extern "system" fn MediaDet_get_StreamTypeB(iface: *mut IMediaDet, bstr: *mut BSTR) -> HRESULT {
    let detector: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut hr: HRESULT;
    let mut guid: GUID = core::mem::zeroed();

    hr = IMediaDet_get_StreamType(iface, core::ptr::addr_of_mut!(guid));
    if hr >= 0 {
        *bstr = SysAllocStringLen(
            core::ptr::null_mut(),
            (CHARS_IN_GUID - 1) as UINT,
        );
        if (*bstr).is_null() {
            return E_OUTOFMEMORY;
        }
        StringFromGUID2(
            core::ptr::addr_of_mut!(guid),
            *bstr,
            (CHARS_IN_GUID) as INT,
        );
    }
    let _ = detector;
    return hr;
}
unsafe extern "system" fn MediaDet_get_StreamLength(
    mut iface: *mut IMediaDet,
    mut length: *mut ::core::ffi::c_double,
) -> HRESULT {
    let mut detector: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut seeking: *mut IMediaSeeking = core::ptr::null_mut::<IMediaSeeking>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("detector %p, length %p.\n", detector, length);
    if length.is_null() {
        return E_POINTER;
    }
    if (*detector).cur_pin.is_null() {
        return E_INVALIDARG;
    }
    hr = IPin_QueryInterface(
        (*detector).cur_pin,
        core::ptr::addr_of!(IID_IMediaSeeking),
        core::ptr::addr_of_mut!(seeking) as *mut *mut ::core::ffi::c_void,
    );
    if hr >= 0 {
        let mut duration: LONGLONG = 0;
        hr = IMediaSeeking_GetDuration(seeking, core::ptr::addr_of_mut!(duration));
        if hr >= 0 {
            *length = (duration as REFTIME / 10000000 as REFTIME)
                as ::core::ffi::c_double;
        }
        IMediaSeeking_Release(seeking);
    }
    return hr;
}

unsafe extern "system" fn MediaDet_get_Filename(iface: *mut IMediaDet, pVal: *mut BSTR) -> HRESULT {
    let This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    TRACE!("(%p)\n", This);
    if pVal.is_null() {
        return E_POINTER;
    }
    *pVal = core::ptr::null_mut::<OLECHAR>();
    if (*This).filename.is_null() {
        return S_OK;
    }
    *pVal = SysAllocString((*This).filename);
    if (*pVal).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn MediaDet_put_Filename(iface: *mut IMediaDet, filename: BSTR) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut gb: *mut IGraphBuilder = core::ptr::null_mut();
    let mut bf: *mut IBaseFilter = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !(*This).graph.is_null() {
        WARN!("MSDN says not to call this method twice\n");
        MD_cleanup(This);
    }

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterGraph),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IGraphBuilder),
        core::ptr::addr_of_mut!(gb) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    hr = IGraphBuilder_AddSourceFilter(
        gb,
        filename as LPCWSTR,
        RUSTCONV_WSTR_08E65B2DF2FA.as_ptr(),
        core::ptr::addr_of_mut!(bf),
    );
    if hr < 0 {
        IGraphBuilder_Release(gb);
        return hr;
    }

    (*This).filename = wcsdup(filename as *const wchar_t) as *mut WCHAR;
    if (*This).filename.is_null() {
        IBaseFilter_Release(bf);
        IGraphBuilder_Release(gb);
        return E_OUTOFMEMORY;
    }

    (*This).graph = gb;
    (*This).source = bf;
    hr = find_splitter(This);
    if hr < 0 {
        return hr;
    }

    return MediaDet_put_CurrentStream(iface, 0);
}

unsafe extern "system" fn MediaDet_GetBitmapBits(iface: *mut IMediaDet, StreamTime: f64, pBufferSize: *mut LONG, pBuffer: *mut i8, Width: LONG, Height: LONG) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaDet_WriteBitmapBits(iface: *mut IMediaDet, StreamTime: f64, Width: LONG, Height: LONG, Filename: BSTR) -> HRESULT {
    let This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaDet_get_StreamMediaType(iface: *mut IMediaDet, pVal: *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);

    TRACE!("(%p)\n", This);

    if pVal.is_null() {
        return E_POINTER;
    }

    if (*This).cur_pin.is_null() {
        return E_INVALIDARG;
    }

    return get_pin_media_type((*This).cur_pin, pVal);
}

unsafe extern "system" fn MediaDet_GetSampleGrabber(iface: *mut IMediaDet, ppVal: *mut *mut ISampleGrabber) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, ppVal);
    return E_NOTIMPL;
}

unsafe extern "system" fn MediaDet_get_FrameRate(iface: *mut IMediaDet, pVal: *mut f64) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();
    let mut vh: *mut VIDEOINFOHEADER = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p)\n", This);

    if pVal.is_null() {
        return E_POINTER;
    }

    hr = MediaDet_get_StreamMediaType(iface, &raw mut mt);
    if hr < 0 {
        return hr;
    }

    if !IsEqualGUID!(&raw const mt.majortype, &raw const MEDIATYPE_Video) {
        CoTaskMemFree(mt.pbFormat as LPVOID);
        return VFW_E_INVALIDMEDIATYPE;
    }

    vh = mt.pbFormat as *mut VIDEOINFOHEADER;
    *pVal = 1.0e7f64 / ((*vh).AvgTimePerFrame as f64);

    CoTaskMemFree(mt.pbFormat as LPVOID);
    return S_OK;
}

unsafe extern "system" fn MediaDet_EnterBitmapGrabMode(iface: *mut IMediaDet, SeekTime: f64) -> HRESULT {
    let mut This: *mut MediaDetImpl = impl_from_IMediaDet(iface);
    FIXME!("(%p)->(%f): not implemented!\n", This, SeekTime);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn media_detector_create(pUnkOuter: *mut IUnknown, ppv: *mut *mut IUnknown) -> HRESULT {
    let mut obj: *mut MediaDetImpl = core::ptr::null_mut();

    obj = CoTaskMemAlloc(core::mem::size_of::<MediaDetImpl>() as SIZE_T) as *mut MediaDetImpl;
    if obj.is_null() {
        *ppv = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    ZeroMemory!(obj as *mut core::ffi::c_void, core::mem::size_of::<MediaDetImpl>() as SIZE_T);

    (*obj).ref_ = 1;
    (*obj).IUnknown_inner.lpVtbl = core::ptr::addr_of!(mediadet_vtbl);
    (*obj).IMediaDet_iface.lpVtbl = core::ptr::addr_of!(IMediaDet_VTable);
    (*obj).graph = core::ptr::null_mut();
    (*obj).source = core::ptr::null_mut();
    (*obj).splitter = core::ptr::null_mut();
    (*obj).cur_pin = core::ptr::null_mut();
    (*obj).num_streams = -1;
    (*obj).cur_stream = 0;

    if !pUnkOuter.is_null() {
        (*obj).outer_unk = pUnkOuter;
    } else {
        (*obj).outer_unk = core::ptr::addr_of_mut!((*obj).IUnknown_inner);
    }

    *ppv = core::ptr::addr_of_mut!((*obj).IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from mediadet.c by vtbl_gen.py
/// mediadet.c:275 `static const IUnknownVtbl mediadet_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static mediadet_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(MediaDet_inner_QueryInterface),
    AddRef: Some(MediaDet_inner_AddRef),
    Release: Some(MediaDet_inner_Release),
};

/// mediadet.c:701 `static const IMediaDetVtbl IMediaDet_VTable`  (slot order: rust:types_amd64.rs)
pub static IMediaDet_VTable: IMediaDetVtbl = IMediaDetVtbl {
    QueryInterface: Some(MediaDet_QueryInterface),
    AddRef: Some(MediaDet_AddRef),
    Release: Some(MediaDet_Release),
    get_Filter: Some(MediaDet_get_Filter),
    put_Filter: Some(MediaDet_put_Filter),
    get_OutputStreams: Some(MediaDet_get_OutputStreams),
    get_CurrentStream: Some(MediaDet_get_CurrentStream),
    put_CurrentStream: Some(MediaDet_put_CurrentStream),
    get_StreamType: Some(MediaDet_get_StreamType),
    get_StreamTypeB: Some(MediaDet_get_StreamTypeB),
    get_StreamLength: Some(MediaDet_get_StreamLength),
    get_Filename: Some(MediaDet_get_Filename),
    put_Filename: Some(MediaDet_put_Filename),
    GetBitmapBits: Some(MediaDet_GetBitmapBits),
    WriteBitmapBits: Some(MediaDet_WriteBitmapBits),
    get_StreamMediaType: Some(MediaDet_get_StreamMediaType),
    GetSampleGrabber: Some(MediaDet_GetSampleGrabber),
    get_FrameRate: Some(MediaDet_get_FrameRate),
    EnterBitmapGrabMode: Some(MediaDet_EnterBitmapGrabMode),
};
