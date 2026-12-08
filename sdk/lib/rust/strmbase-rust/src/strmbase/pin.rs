use crate::strmbase::mediatype::CopyMediaType;
use crate::strmbase::mediatype::DeleteMediaType;
use crate::strmbase::mediatype::FreeMediaType;
use crate::strmbase::mediatype::strmbase_dump_media_type;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(quartz)
pub const dbch_quartz: &[u8] = b"quartz\0";

pub type SendPinFunc = Option<unsafe extern "C" fn(to: *mut IPin, arg: LPVOID) -> HRESULT>;

#[repr(C)]
pub struct enum_media_types {
    pub IEnumMediaTypes_iface: IEnumMediaTypes,
    pub refcount: LONG,
    pub index: u32,
    pub count: u32,
    pub pin: *mut strmbase_pin,
}

#[repr(C)]
pub struct newsegmentargs {
    pub tStart: REFERENCE_TIME,
    pub tStop: REFERENCE_TIME,
    pub rate: f64,
}

// __WINE_DBCL_TRACE: Wine debug class index for TRACE
const __WINE_DBCL_TRACE: i32 = 3;

static mut __RUSTCONV_NOOP_MARKER: u8 = 0;


unsafe extern "C" fn enum_media_types_create(
    mut pin: *mut strmbase_pin,
    mut out: *mut *mut IEnumMediaTypes,
) -> HRESULT {
    let mut object: *mut enum_media_types = ::core::ptr::null_mut::<enum_media_types>();
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();
    if out.is_null() {
        return E_POINTER;
    }
    object = heap_alloc_zero((::core::mem::size_of::<enum_media_types>() as SIZE_T) as _)
        as *mut enum_media_types;
    if object.is_null() {
        *out = ::core::ptr::null_mut::<IEnumMediaTypes>();
        return E_OUTOFMEMORY;
    }
    (*object).IEnumMediaTypes_iface.lpVtbl = &raw const enum_media_types_vtbl;
    (*object).refcount = 1;
    (*object).pin = pin;
    IPin_AddRef(&raw mut (*pin).IPin_iface);
    if (*(*pin).ops).pin_get_media_type.is_some() {
        while (*(*pin).ops)
            .pin_get_media_type
            .unwrap_unchecked()(pin, (*object).count, &raw mut mt)
            == S_OK
        {
            FreeMediaType(&raw mut mt);
            (*object).count = (*object).count.wrapping_add(1);
        }
    }
    WINE_TRACE!("Created enumerator %p.\n", object);
    *out = &raw mut (*object).IEnumMediaTypes_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IEnumMediaTypes(iface: *mut IEnumMediaTypes) -> *mut enum_media_types {
    return ((iface as *mut u8).wrapping_sub(core::mem::offset_of!(enum_media_types, IEnumMediaTypes_iface))) as *mut enum_media_types;
}

unsafe extern "system" fn enum_media_types_QueryInterface(iface: *mut IEnumMediaTypes, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumMediaTypes)) != false {
        IEnumMediaTypes_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn enum_media_types_AddRef(iface: *mut IEnumMediaTypes) -> ULONG {
    let enummt: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*enummt).refcount) as ULONG;
    return refcount;
}

unsafe extern "system" fn enum_media_types_Release(iface: *mut IEnumMediaTypes) -> ULONG {
    let enummt: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enummt).refcount) as *mut LONG) as ULONG;

    TRACE!("%p decreasing refcount to %lu.\n", enummt, refcount);
    if refcount == 0 {
        IPin_Release(core::ptr::addr_of_mut!((*(*enummt).pin).IPin_iface));
        heap_free(enummt as LPVOID);
    }
    return refcount;
}

unsafe extern "system" fn enum_media_types_Next(
    iface: *mut IEnumMediaTypes,
    count: ULONG,
    mts: *mut *mut AM_MEDIA_TYPE,
    ret_count: *mut ULONG,
) -> HRESULT {
    let enummt: *mut enum_media_types = impl_from_IEnumMediaTypes(iface) as *mut enum_media_types;
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;
    let mut hr: HRESULT;

    WINE_TRACE!("enummt %p, count %lu, mts %p, ret_count %p.\n", enummt, count, mts, ret_count);

    if (*(*(*enummt).pin).ops).pin_get_media_type.is_none() {
        if !ret_count.is_null() {
            *ret_count = 0;
        }
        return if count != 0 { S_FALSE } else { S_OK };
    }

    i = 0;
    while i < count {
        hr = (*(*(*enummt).pin).ops)
            .pin_get_media_type
            .unwrap_unchecked()(
            (*enummt).pin,
            (*enummt).index.wrapping_add(i),
            &raw mut mt,
        );
        if hr == S_OK {
            let slot: *mut *mut AM_MEDIA_TYPE = mts.add(i as usize);
            *slot = CoTaskMemAlloc(
                core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T,
            ) as *mut AM_MEDIA_TYPE;
            if !(*slot).is_null() {
                **slot = mt;
            } else {
                hr = E_OUTOFMEMORY;
            }
        }
        if hr < 0 {
            loop {
                let fresh = i;
                i = i.wrapping_sub(1);
                if !(fresh != 0) {
                    break;
                }
                DeleteMediaType(*mts.add(i as usize));
            }
            *ret_count = 0;
            return E_OUTOFMEMORY;
        } else if hr != S_OK {
            break;
        }

        if ((TRACE_ON!(__wine_dbch_quartz)) != 0) {
            WINE_TRACE!("Returning media type %u:\n", (*enummt).index.wrapping_add(i));
            strmbase_dump_media_type(*mts.add(i as usize));
        }
        // C: `for (i = 0; i < count; ++i)`. The translation dropped the ++i, so a pin with
        // media types to give spun forever re-filling mts[0] (quartz winetest avidec hang).
        i = i.wrapping_add(1);
    }

    if count != 1 || !ret_count.is_null() {
        *ret_count = i as ULONG;
    }
    (*enummt).index = (*enummt).index.wrapping_add(i);
    return if i as ULONG == count { S_OK } else { S_FALSE };
}

unsafe extern "system" fn enum_media_types_Skip(iface: *mut IEnumMediaTypes, count: ULONG) -> HRESULT {
    let enummt: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    TRACE!("enummt %p, count %lu.\n", enummt, count);
    (*enummt).index = (*enummt).index.wrapping_add(count);
    return if (*enummt).index > (*enummt).count { S_FALSE } else { S_OK };
}

unsafe extern "system" fn enum_media_types_Reset(iface: *mut IEnumMediaTypes) -> HRESULT {
    let enummt: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();

    (*enummt).count = 0;
    if (*(*(*enummt).pin).ops).pin_get_media_type.is_some() {
        while (*(*(*enummt).pin).ops)
            .pin_get_media_type
            .unwrap_unchecked()(
            (*enummt).pin,
            (*enummt).count,
            core::ptr::addr_of_mut!(mt),
        ) == S_OK
        {
            FreeMediaType(core::ptr::addr_of_mut!(mt));
            (*enummt).count = (*enummt).count.wrapping_add(1);
        }
    }

    (*enummt).index = 0;

    return S_OK;
}

unsafe extern "system" fn enum_media_types_Clone(iface: *mut IEnumMediaTypes, out: *mut *mut IEnumMediaTypes) -> HRESULT {
    let enummt: *mut enum_media_types = impl_from_IEnumMediaTypes(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("enummt %p, out %p.\n", enummt, out);
    hr = enum_media_types_create((*enummt).pin, out);
    if hr < 0 {
        return hr;
    }
    return IEnumMediaTypes_Skip(*out, (*enummt).index as ULONG);
}

unsafe extern "C" fn impl_from_IPin(iface: *mut IPin) -> *mut strmbase_pin {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(strmbase_pin, IPin_iface)) as *mut strmbase_pin;
}

unsafe extern "C" fn updatehres(mut original: HRESULT, mut new: HRESULT) -> HRESULT {
    if original < 0 || new == E_NOTIMPL {
        return original;
    }
    if new < 0 || original == S_OK {
        return new;
    }
    return original;
}

unsafe extern "C" fn SendFurther(sink: *mut strmbase_sink, func: SendPinFunc, arg: *mut ::core::ffi::c_void) -> HRESULT {
    let mut pin: *mut strmbase_pin = ::core::ptr::null_mut::<strmbase_pin>();
    let mut hr: HRESULT = S_OK;
    let mut i: ::core::ffi::c_uint = 0;
    loop {
        pin = (*(*(*sink).pin.filter).ops)
            .filter_get_pin
            .unwrap_unchecked()(
            (*sink).pin.filter as *mut strmbase_filter, i
        );
        if pin.is_null() {
            break;
        }
        if (*pin).dir as ::core::ffi::c_uint
            == PINDIR_OUTPUT as ::core::ffi::c_uint
            && !(*pin).peer.is_null()
        {
            hr = updatehres(
                hr,
                (func.unwrap_unchecked())((*pin).peer, arg as LPVOID),
            );
        }
        i = i.wrapping_add(1);
    }
    return hr;
}

unsafe extern "system" fn pin_QueryInterface(iface: *mut IPin, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut pin: *mut strmbase_pin = impl_from_IPin(iface);
    let mut hr: HRESULT = 0;

    *out = core::ptr::null_mut();

    if (*(*pin).ops).pin_query_interface.is_some() && {
        hr = (*(*pin).ops)
            .pin_query_interface
            .unwrap_unchecked()(pin, iid, out);
        hr >= 0
    } {
        return hr;
    }

    if IsEqualIID!(iid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(iid, core::ptr::addr_of!(IID_IPin)) != 0
    {
        *out = iface as *mut core::ffi::c_void;
    } else {
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn pin_AddRef(iface: *mut IPin) -> ULONG {
    let pin: *mut strmbase_pin = impl_from_IPin(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*(*pin).filter).IBaseFilter_iface));
}

unsafe extern "system" fn pin_Release(iface: *mut IPin) -> ULONG {
    let pin: *mut strmbase_pin = impl_from_IPin(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*(*pin).filter).IBaseFilter_iface));
}

unsafe extern "system" fn pin_ConnectedTo(iface: *mut IPin, ppPin: *mut *mut IPin) -> HRESULT {
    let mut This: *mut strmbase_pin = impl_from_IPin(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).filter).filter_cs));
    {
        if !(*This).peer.is_null() {
            *ppPin = (*This).peer;
            IPin_AddRef(*ppPin);
            hr = S_OK;
        } else {
            hr = VFW_E_NOT_CONNECTED;
            *ppPin = core::ptr::null_mut();
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).filter).filter_cs));

    return hr;
}

unsafe extern "system" fn pin_ConnectionMediaType(iface: *mut IPin, pmt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let This: *mut strmbase_pin = impl_from_IPin(iface);
    let hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).filter).filter_cs));
    {
        if !(*This).peer.is_null() {
            CopyMediaType(pmt, core::ptr::addr_of_mut!((*This).mt));
            strmbase_dump_media_type(pmt);
            hr = S_OK;
        } else {
            ZeroMemory!(pmt as *mut core::ffi::c_void, core::mem::size_of::<AM_MEDIA_TYPE>());
            hr = VFW_E_NOT_CONNECTED;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).filter).filter_cs));

    return hr;
}
unsafe extern "system" fn pin_QueryPinInfo(iface: *mut IPin, info: *mut PIN_INFO) -> HRESULT {
    let pin: *mut strmbase_pin = impl_from_IPin(iface);
    TRACE!(
        "pin %p %s:%s, info %p.\n",
        pin,
        debugstr_w(&raw mut (*(*pin).filter).name as *mut WCHAR),
        debugstr_w(&raw mut (*pin).name as *mut WCHAR),
        info
    );
    (*info).dir = (*pin).dir;
    (*info).pFilter = &raw mut (*(*pin).filter).IBaseFilter_iface;
    IBaseFilter_AddRef((*info).pFilter);
    lstrcpyW(
        &raw mut (*info).achName as LPWSTR,
        &raw mut (*pin).name as *mut WCHAR as LPCWSTR,
    );
    return S_OK;
}
unsafe extern "system" fn pin_QueryDirection(iface: *mut IPin, dir: *mut PIN_DIRECTION) -> HRESULT {
    let mut pin: *mut strmbase_pin = impl_from_IPin(iface);

    if (((*__wine_dbch___default).flags as i32) & ((1i32) << __WINE_DBCL_TRACE)) != 0 {
        let __dbch: *mut core::ffi::c_void =
            core::ptr::addr_of_mut!(__wine_dbch___default) as *mut core::ffi::c_void;
        let __dbcl: i32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            (__dbcl) as u32,
            (__dbch).cast(),
            b"sdk/lib/strmbase/pin.c\0"
                .as_ptr() as *const i8,
            b"pin_QueryDirection\0".as_ptr() as *const i8,
            373,
            b"pin %p %s:%s, dir %p.\n\0".as_ptr() as *const i8,
            pin,
            debugstr_w(core::ptr::addr_of_mut!((*(*pin).filter).name) as *mut u16),
            debugstr_w(core::ptr::addr_of_mut!((*pin).name) as *mut u16),
            dir,
        );
    }

    *dir = (*pin).dir;

    return S_OK;
}

unsafe extern "system" fn pin_QueryId(iface: *mut IPin, id: *mut *mut WCHAR) -> HRESULT {
    let pin: *mut strmbase_pin = impl_from_IPin(iface);

    *id = CoTaskMemAlloc(
        ((lstrlenW(&raw mut (*pin).id as *mut WCHAR as LPCWSTR) as SIZE_T)
            + 1 as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if (*id).is_null() {
        return E_OUTOFMEMORY;
    }

    lstrcpyW(*id, &raw mut (*pin).id as *mut WCHAR as LPCWSTR);

    return S_OK;
}

unsafe extern "C" fn query_accept(mut pin: *mut strmbase_pin, mut mt: *const AM_MEDIA_TYPE) -> BOOL {
    if let Some(pin_query_accept) = (*(*pin).ops).pin_query_accept {
        if pin_query_accept(pin, mt) != S_OK {
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "system" fn pin_QueryAccept(
    iface: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let pin: *mut strmbase_pin = impl_from_IPin(iface);

    WINE_TRACE!("pin %p %s:%s, mt %p.\n", pin, debugstr_w(&raw mut (*(*pin).filter).name as *mut WCHAR), debugstr_w(&raw mut (*pin).name as *mut WCHAR), mt);
    strmbase_dump_media_type(mt);

    return if query_accept(pin, mt) != 0 {
        S_OK
    } else {
        S_FALSE
    };
}
unsafe extern "system" fn pin_EnumMediaTypes(
    iface: *mut IPin,
    enum_media_types: *mut *mut IEnumMediaTypes,
) -> HRESULT {
    let pin: *mut strmbase_pin = impl_from_IPin(iface);
    let mut mt: AM_MEDIA_TYPE = core::mem::zeroed();
    let mut hr: HRESULT;

    TRACE!(
        "pin %p %s:%s, enum_media_types %p.\n",
        pin,
        debugstr_w(core::ptr::addr_of_mut!((*(*pin).filter).name) as *mut WCHAR),
        debugstr_w(core::ptr::addr_of_mut!((*pin).name) as *mut WCHAR),
        enum_media_types,
    );

    if (*(*pin).ops).pin_get_media_type.is_some() {
        hr = (*(*pin).ops).pin_get_media_type.unwrap_unchecked()(
            pin,
            0,
            core::ptr::addr_of_mut!(mt),
        );
        if hr < 0 {
            return hr;
        }
        if hr == S_OK {
            FreeMediaType(core::ptr::addr_of_mut!(mt));
        }
    }

    return enum_media_types_create(pin, enum_media_types);
}
unsafe extern "system" fn pin_QueryInternalConnections(
    mut iface: *mut IPin,
    mut pins: *mut *mut IPin,
    mut count: *mut ULONG,
) -> HRESULT {
    let mut pin: *mut strmbase_pin = impl_from_IPin(iface);
    WINE_TRACE!("pin %p %s:%s, pins %p, count %p.\n", pin, debugstr_w(&raw mut (*(*pin).filter).name as *mut WCHAR), debugstr_w(&raw mut (*pin).name as *mut WCHAR), pins, count);
    return E_NOTIMPL; /* to tell caller that all input pins connected to all output pins */
}

unsafe extern "C" fn impl_source_from_IPin(iface: *mut IPin) -> *mut strmbase_source {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(strmbase_source, pin.IPin_iface))
        as *mut strmbase_source;
}

unsafe extern "C" fn compare_media_types(req_mt: *const AM_MEDIA_TYPE, pin_mt: *const AM_MEDIA_TYPE) -> BOOL {
    if req_mt.is_null() {
        return (TRUE) as BOOL;
    }

    if IsEqualGUID!(&raw const (*req_mt).majortype, &raw const (*pin_mt).majortype) == false
        && IsEqualGUID!(&raw const (*req_mt).majortype, &raw const GUID_NULL) == false
    {
        return (FALSE) as BOOL;
    }

    if IsEqualGUID!(&raw const (*req_mt).subtype, &raw const (*pin_mt).subtype) == false
        && IsEqualGUID!(&raw const (*req_mt).subtype, &raw const GUID_NULL) == false
    {
        return (FALSE) as BOOL;
    }

    if IsEqualGUID!(&raw const (*req_mt).formattype, &raw const (*pin_mt).formattype) == false
        && IsEqualGUID!(&raw const (*req_mt).formattype, &raw const GUID_NULL) == false
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "system" fn source_Connect(
    iface: *mut IPin,
    peer: *mut IPin,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let pin: *mut strmbase_source = impl_source_from_IPin(iface);
    let mut candidate: AM_MEDIA_TYPE = core::mem::zeroed();
    let mut candidate_ptr: *mut AM_MEDIA_TYPE = core::ptr::null_mut();
    let mut enummt: *mut IEnumMediaTypes = core::ptr::null_mut();
    let mut dir: PIN_DIRECTION = PINDIR_INPUT;
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ULONG = 0;
    let mut hr: HRESULT = 0;

    strmbase_dump_media_type(mt);

    if peer.is_null() {
        return E_POINTER;
    }

    IPin_QueryDirection(peer, &raw mut dir);
    if dir != PINDIR_INPUT {
        WARN!("Attempt to connect to another source pin, returning VFW_E_INVALID_DIRECTION.\n");
        return VFW_E_INVALID_DIRECTION;
    }

    EnterCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);

    if !(*pin).pin.peer.is_null() {
        LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);
        WARN!("Pin is already connected, returning VFW_E_ALREADY_CONNECTED.\n");
        return VFW_E_ALREADY_CONNECTED;
    }

    if (*(*pin).pin.filter).state != State_Stopped {
        LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);
        WARN!("Filter is not stopped; returning VFW_E_NOT_STOPPED.\n");
        return VFW_E_NOT_STOPPED;
    }

    /* We don't check the subtype here. The rationale (as given by the DirectX
     * documentation) is that the format type is supposed to provide at least
     * as much information as the subtype. */
    if !mt.is_null()
        && IsEqualGUID!(&raw const (*mt).majortype, &raw const GUID_NULL) == false
        && IsEqualGUID!(&raw const (*mt).formattype, &raw const GUID_NULL) == false
    {
        hr = (*(*pin).pFuncsTable)
            .pfnAttemptConnection
            .unwrap_unchecked()(pin, peer, mt);
        LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);
        return hr;
    }

    if IPin_EnumMediaTypes(peer, &raw mut enummt) >= 0 {
        while IEnumMediaTypes_Next(
            enummt,
            1,
            &raw mut candidate_ptr,
            &raw mut count,
        ) == S_OK
        {
            if compare_media_types(mt, candidate_ptr) != 0
                && (*(*pin).pFuncsTable)
                    .pfnAttemptConnection
                    .unwrap_unchecked()(pin, peer, candidate_ptr)
                    == S_OK
            {
                LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);
                DeleteMediaType(candidate_ptr);
                IEnumMediaTypes_Release(enummt);
                return S_OK;
            }
            DeleteMediaType(candidate_ptr);
        }

        IEnumMediaTypes_Release(enummt);
    }

    if (*(*pin).pFuncsTable).base.pin_get_media_type.is_some() {
        i = 0;
        while (*(*pin).pFuncsTable)
            .base
            .pin_get_media_type
            .unwrap_unchecked()(
            &raw mut (*pin).pin,
            i,
            &raw mut candidate,
        ) == S_OK
        {
            strmbase_dump_media_type(&raw mut candidate);
            if compare_media_types(mt, &raw mut candidate) != 0
                && (*(*pin).pFuncsTable)
                    .pfnAttemptConnection
                    .unwrap_unchecked()(
                    pin,
                    peer,
                    &raw mut candidate,
                ) == S_OK
            {
                LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);
                FreeMediaType(&raw mut candidate);
                return S_OK;
            }
            FreeMediaType(&raw mut candidate);
            i = i.wrapping_add(1);
        }
    }

    LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);

    return VFW_E_NO_ACCEPTABLE_TYPES;
}

unsafe extern "system" fn source_ReceiveConnection(iface: *mut IPin, peer: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let pin: *mut strmbase_source = impl_source_from_IPin(iface);

    WARN!("pin %p %s:%s, peer %p, mt %p, unexpected call.\n", pin,
            debugstr_w((*(*pin).pin.filter).name.as_ptr()), debugstr_w((*pin).pin.name.as_ptr()), peer, mt);

    return E_UNEXPECTED;
}

unsafe extern "system" fn source_Disconnect(iface: *mut IPin) -> HRESULT {
    let mut hr: HRESULT;
    let mut This: *mut strmbase_source = impl_source_from_IPin(iface);

    EnterCriticalSection(&raw mut (*(*This).pin.filter).filter_cs);
    'quit: {
        if (*(*This).pin.filter).state != State_Stopped {
            LeaveCriticalSection(&raw mut (*(*This).pin.filter).filter_cs);
            WARN!("Filter is not stopped; returning VFW_E_NOT_STOPPED.\n");
            return VFW_E_NOT_STOPPED;
        }

        if (*(*This).pFuncsTable).source_disconnect.is_some() {
            (*(*This).pFuncsTable)
                .source_disconnect
                .unwrap_unchecked()(This);
        }

        if !(*This).pMemInputPin.is_null() {
            IMemInputPin_Release((*This).pMemInputPin);
            (*This).pMemInputPin = core::ptr::null_mut();
        }

        if !(*This).pAllocator.is_null() {
            IMemAllocator_Release((*This).pAllocator);
            (*This).pAllocator = core::ptr::null_mut();
        }

        if !(*This).pin.peer.is_null() {
            IPin_Release((*This).pin.peer);
            (*This).pin.peer = core::ptr::null_mut();
            FreeMediaType(&raw mut (*This).pin.mt);
            ZeroMemory!(
                &raw mut (*This).pin.mt as *mut core::ffi::c_void,
                core::mem::size_of::<AM_MEDIA_TYPE>(),
            );
            hr = S_OK;
        } else {
            hr = S_FALSE;
        }
    }
    LeaveCriticalSection(&raw mut (*(*This).pin.filter).filter_cs);

    return hr;
}

unsafe extern "system" fn source_EndOfStream(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_source = impl_source_from_IPin(iface);

    WARN!("pin %p %s:%s, unexpected call.\n", pin, debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR), debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR));

    /* not supposed to do anything in an output pin */

    return E_UNEXPECTED;
}

unsafe extern "system" fn source_BeginFlush(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_source = impl_source_from_IPin(iface);

    WARN!("pin %p %s:%s, unexpected call.\n", pin, debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR), debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR));

    /* not supposed to do anything in an output pin */

    return E_UNEXPECTED;
}

unsafe extern "system" fn source_EndFlush(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_source = impl_source_from_IPin(iface);

    WARN!("pin %p %s:%s, unexpected call.\n", pin, debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR), debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR));

    /* not supposed to do anything in an output pin */

    return E_UNEXPECTED;
}

unsafe extern "system" fn source_NewSegment(iface: *mut IPin, start: REFERENCE_TIME, stop: REFERENCE_TIME, rate: f64) -> HRESULT {
    let mut pin: *mut strmbase_source = impl_source_from_IPin(iface);
    WINE_TRACE!("pin %p %s:%s, start %s, stop %s, rate %.16e.\n", pin, debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR), debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR), debugstr_time(start), debugstr_time(stop), rate);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn BaseOutputPinImpl_DecideAllocator(
    This: *mut strmbase_source,
    pPin: *mut IMemInputPin,
    pAlloc: *mut *mut IMemAllocator,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = IMemInputPin_GetAllocator(pPin, pAlloc);

    if hr == VFW_E_NO_ALLOCATOR {
        hr = CoCreateInstance(
            &raw const CLSID_MemoryAllocator,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER as DWORD,
            &raw const IID_IMemAllocator,
            pAlloc as *mut LPVOID,
        );
    }

    if hr >= 0 {
        let mut rProps: ALLOCATOR_PROPERTIES = core::mem::zeroed();
        core::ptr::write_bytes(
            &raw mut rProps as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<ALLOCATOR_PROPERTIES>(),
        );

        IMemInputPin_GetAllocatorRequirements(pPin, &raw mut rProps);
        hr = ((*(*This).pFuncsTable).pfnDecideBufferSize)
            .unwrap_unchecked()(This, *pAlloc, &raw mut rProps);
    }

    if hr >= 0 {
        hr = IMemInputPin_NotifyAllocator(pPin, *pAlloc, (FALSE) as BOOL);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn BaseOutputPinImpl_AttemptConnection(This: *mut strmbase_source, pReceivePin: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut hr: HRESULT;
    let mut pMemAlloc: *mut IMemAllocator = core::ptr::null_mut();

    if ((query_accept(core::ptr::addr_of_mut!((*This).pin), pmt)) == 0) {
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    (*This).pin.peer = pReceivePin;
    IPin_AddRef(pReceivePin);
    CopyMediaType(core::ptr::addr_of_mut!((*This).pin.mt), pmt);

    hr = IPin_ReceiveConnection(pReceivePin, core::ptr::addr_of_mut!((*This).pin.IPin_iface), pmt);

    /* get the IMemInputPin interface we will use to deliver samples to the
     * connected pin */
    if (hr) >= 0 {
        (*This).pMemInputPin = core::ptr::null_mut();
        hr = IPin_QueryInterface(pReceivePin, core::ptr::addr_of!(IID_IMemInputPin), (core::ptr::addr_of_mut!((*This).pMemInputPin) as LPVOID).cast());

        if (hr) >= 0 {
            hr = (((*(*This).pFuncsTable).pfnDecideAllocator).unwrap_unchecked())(This, (*This).pMemInputPin, core::ptr::addr_of_mut!(pMemAlloc));
            if (hr) >= 0 {
                (*This).pAllocator = pMemAlloc;
            } else if !pMemAlloc.is_null() {
                IMemAllocator_Release(pMemAlloc);
            }
        }

        /* break connection if we couldn't get the allocator */
        if (hr) < 0 {
            if !(*This).pMemInputPin.is_null() {
                IMemInputPin_Release((*This).pMemInputPin);
            }
            (*This).pMemInputPin = core::ptr::null_mut();

            IPin_Disconnect(pReceivePin);
        }
    }

    if (hr) < 0 {
        IPin_Release((*This).pin.peer);
        (*This).pin.peer = core::ptr::null_mut();
        FreeMediaType(core::ptr::addr_of_mut!((*This).pin.mt));
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_source_init(
    pin: *mut strmbase_source,
    filter: *mut strmbase_filter,
    name: *const WCHAR,
    func_table: *const strmbase_source_ops,
) {
    memset(pin as *mut core::ffi::c_void, 0, core::mem::size_of::<strmbase_source>());
    (*pin).pin.IPin_iface.lpVtbl = core::ptr::addr_of!(source_vtbl);
    (*pin).pin.filter = filter as *mut strmbase_filter;
    (*pin).pin.dir = PINDIR_OUTPUT;
    lstrcpyW(core::ptr::addr_of_mut!((*pin).pin.name) as LPWSTR, name as LPCWSTR);
    lstrcpyW(core::ptr::addr_of_mut!((*pin).pin.id) as LPWSTR, name as LPCWSTR);
    (*pin).pin.ops = core::ptr::addr_of!((*func_table).base) as *const strmbase_pin_ops;
    (*pin).pFuncsTable = func_table as *const strmbase_source_ops;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_source_cleanup(pin: *mut strmbase_source) {
    FreeMediaType(core::ptr::addr_of_mut!((*pin).pin.mt));
    if !(*pin).pAllocator.is_null() {
        IMemAllocator_Release((*pin).pAllocator);
    }
    (*pin).pAllocator = core::ptr::null_mut();
}

unsafe extern "C" fn impl_sink_from_IPin(mut iface: *mut IPin) -> *mut strmbase_sink {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(strmbase_sink, pin.IPin_iface),
    ) as *mut strmbase_sink;
}

unsafe extern "system" fn sink_Connect(iface: *mut IPin, peer: *mut IPin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut pin: *mut strmbase_sink = impl_sink_from_IPin(iface);

    WARN!("pin %p %s:%s, peer %p, mt %p, unexpected call.\n", pin, debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR),
            debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR), peer, mt);

    return E_UNEXPECTED;
}

unsafe extern "system" fn sink_ReceiveConnection(iface: *mut IPin, pReceivePin: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut strmbase_sink = impl_sink_from_IPin(iface);
    let mut pindirReceive: PIN_DIRECTION = PINDIR_INPUT;
    let mut hr: HRESULT = S_OK;

    strmbase_dump_media_type(pmt);

    if pmt.is_null() {
        return E_POINTER;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).pin.filter).filter_cs));
    {
        if (*(*This).pin.filter).state != State_Stopped {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).pin.filter).filter_cs));
            WARN!("Filter is not stopped; returning VFW_E_NOT_STOPPED.\n");
            return VFW_E_NOT_STOPPED;
        }

        if !(*This).pin.peer.is_null() {
            hr = VFW_E_ALREADY_CONNECTED;
        }

        if (hr >= 0) && query_accept(core::ptr::addr_of_mut!((*This).pin), pmt) == 0 {
            hr = VFW_E_TYPE_NOT_ACCEPTED;
        }

        if hr >= 0 {
            IPin_QueryDirection(pReceivePin, core::ptr::addr_of_mut!(pindirReceive));

            if pindirReceive != PINDIR_OUTPUT {
                ERR!("Can't connect from non-output pin\n");
                hr = VFW_E_INVALID_DIRECTION;
            }
        }

        if (hr >= 0) && (*(*This).pFuncsTable).sink_connect.is_some() {
            hr = (*(*This).pFuncsTable)
                .sink_connect
                .unwrap_unchecked()(This, pReceivePin, pmt);
        }

        if hr >= 0 {
            CopyMediaType(core::ptr::addr_of_mut!((*This).pin.mt), pmt);
            (*This).pin.peer = pReceivePin;
            IPin_AddRef(pReceivePin);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).pin.filter).filter_cs));

    return hr;
}

unsafe extern "system" fn sink_Disconnect(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_sink = impl_sink_from_IPin(iface);
    let mut hr: HRESULT = 0;

    TRACE!(
        "pin %p %s:%s.\n",
        pin,
        debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR),
        debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR)
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));

    if (*(*pin).pin.filter).state != State_Stopped {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));
        WARN!("Filter is not stopped; returning VFW_E_NOT_STOPPED.\n");
        return VFW_E_NOT_STOPPED;
    }

    if !(*pin).pin.peer.is_null() {
        if let Some(f) = (*(*pin).pFuncsTable).sink_disconnect {
            f(pin);
        }

        if !(*pin).pAllocator.is_null() {
            IMemAllocator_Release((*pin).pAllocator);
            (*pin).pAllocator = core::ptr::null_mut();
        }

        IPin_Release((*pin).pin.peer);
        (*pin).pin.peer = core::ptr::null_mut();
        FreeMediaType(core::ptr::addr_of_mut!((*pin).pin.mt));
        memset(
            core::ptr::addr_of_mut!((*pin).pin.mt) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<AM_MEDIA_TYPE>(),
        );
        hr = S_OK;
    } else {
        hr = S_FALSE;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));

    return hr;
}

unsafe extern "C" fn deliver_endofstream(pin: *mut IPin, unused: LPVOID) -> HRESULT {
    return IPin_EndOfStream(pin);
}

unsafe extern "system" fn sink_EndOfStream(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_sink = impl_sink_from_IPin(iface);
    let mut hr: HRESULT = S_OK;
    WINE_TRACE!("pin %p %s:%s.\n", pin, debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR), debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR));
    if (*(*pin).pFuncsTable).sink_eos.is_some() {
        EnterCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).stream_cs));
        hr = (*(*pin).pFuncsTable)
            .sink_eos
            .unwrap_unchecked()(pin);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).stream_cs));
        return hr;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));
    if (*pin).flushing != 0 {
        hr = S_FALSE;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));

    if hr == S_OK {
        hr = SendFurther(
            pin,
            Some(deliver_endofstream as unsafe extern "C" fn(*mut IPin, LPVOID) -> HRESULT),
            core::ptr::null_mut(),
        );
    }
    return hr;
}

unsafe extern "C" fn deliver_beginflush(pin: *mut IPin, unused: LPVOID) -> HRESULT {
    return IPin_BeginFlush(pin);
}

unsafe extern "system" fn sink_BeginFlush(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_sink = impl_sink_from_IPin(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);

    (*pin).flushing = (TRUE as i32);

    if !(*(*pin).pFuncsTable).sink_begin_flush.is_none() {
        hr = (*(*pin).pFuncsTable).sink_begin_flush.unwrap_unchecked()(pin);
    } else {
        hr = SendFurther(pin, Some(deliver_beginflush as unsafe extern "C" fn(*mut IPin, LPVOID) -> HRESULT), core::ptr::null_mut());
    }

    LeaveCriticalSection(&raw mut (*(*pin).pin.filter).filter_cs);

    return hr;
}

unsafe extern "C" fn deliver_endflush(pin: *mut IPin, unused: LPVOID) -> HRESULT {
    return IPin_EndFlush(pin);
}

unsafe extern "system" fn sink_EndFlush(iface: *mut IPin) -> HRESULT {
    let pin: *mut strmbase_sink = impl_sink_from_IPin(iface);
    let mut hr: HRESULT;

    TRACE!(
        "pin %p %s:%s.\n",
        pin,
        debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR),
        debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR)
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));

    (*pin).flushing = (FALSE as i32);

    if (*(*pin).pFuncsTable).sink_end_flush.is_some() {
        hr = (*(*pin).pFuncsTable)
            .sink_end_flush
            .unwrap_unchecked()(pin);
    } else {
        hr = SendFurther(
            pin,
            Some(deliver_endflush as unsafe extern "C" fn(*mut IPin, LPVOID) -> HRESULT),
            core::ptr::null_mut(),
        );
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*pin).pin.filter).filter_cs));

    return hr;
}

unsafe extern "C" fn deliver_newsegment(pin: *mut IPin, data: LPVOID) -> HRESULT {
    let args: *mut newsegmentargs = data as *mut newsegmentargs;
    return IPin_NewSegment(pin, (*args).tStart, (*args).tStop, (*args).rate);
}

unsafe extern "system" fn sink_NewSegment(
    mut iface: *mut IPin,
    mut start: REFERENCE_TIME,
    mut stop: REFERENCE_TIME,
    mut rate: ::core::ffi::c_double,
) -> HRESULT {
    let mut pin: *mut strmbase_sink = impl_sink_from_IPin(iface);
    let mut args: newsegmentargs = newsegmentargs {
        tStart: 0,
        tStop: 0,
        rate: 0.,
    };
    WINE_TRACE!("pin %p %s:%s, start %s, stop %s, rate %.16e.\n", pin, debugstr_w(&raw mut (*(*pin).pin.filter).name as *mut WCHAR), debugstr_w(&raw mut (*pin).pin.name as *mut WCHAR), debugstr_time(start), debugstr_time(stop), rate);
    if (*(*pin).pFuncsTable).sink_new_segment.is_some() {
        return (*(*pin).pFuncsTable)
            .sink_new_segment
            .unwrap_unchecked()(pin, start, stop, rate);
    }
    args.tStart = start;
    args.tStop = stop;
    args.rate = rate;
    return SendFurther(
        pin,
        Some(deliver_newsegment as unsafe extern "C" fn(*mut IPin, LPVOID) -> HRESULT),
        &raw mut args as *mut ::core::ffi::c_void,
    );
}

unsafe extern "C" fn impl_from_IMemInputPin(iface: *mut IMemInputPin) -> *mut strmbase_sink {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(strmbase_sink, IMemInputPin_iface)) as *mut strmbase_sink;
}

unsafe extern "system" fn MemInputPin_QueryInterface(iface: *mut IMemInputPin, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut strmbase_sink = impl_from_IMemInputPin(iface);

    return IPin_QueryInterface(core::ptr::addr_of_mut!((*This).pin.IPin_iface), riid, ppv);
}

unsafe extern "system" fn MemInputPin_AddRef(iface: *mut IMemInputPin) -> ULONG {
    let mut This: *mut strmbase_sink = impl_from_IMemInputPin(iface);

    return IPin_AddRef(core::ptr::addr_of_mut!((*This).pin.IPin_iface));
}

unsafe extern "system" fn MemInputPin_Release(iface: *mut IMemInputPin) -> ULONG {
    let This: *mut strmbase_sink = impl_from_IMemInputPin(iface);

    return IPin_Release(core::ptr::addr_of_mut!((*This).pin.IPin_iface));
}

unsafe extern "system" fn MemInputPin_GetAllocator(iface: *mut IMemInputPin, ppAllocator: *mut *mut IMemAllocator) -> HRESULT {
    let mut This: *mut strmbase_sink = impl_from_IMemInputPin(iface);

    *ppAllocator = (*This).pAllocator;
    if !(*ppAllocator).is_null() {
        IMemAllocator_AddRef(*ppAllocator);
    }

    return if !(*ppAllocator).is_null() {
        S_OK
    } else {
        VFW_E_NO_ALLOCATOR
    };
}

unsafe extern "system" fn MemInputPin_NotifyAllocator(
    mut iface: *mut IMemInputPin,
    mut pAllocator: *mut IMemAllocator,
    mut bReadOnly: BOOL,
) -> HRESULT {
    let mut This: *mut strmbase_sink = impl_from_IMemInputPin(iface);

    if bReadOnly != 0 {
        FIXME!("Read only flag not handled yet!\n");
    }

    /* FIXME: Should we release the allocator on disconnection? */
    if pAllocator.is_null() {
        WARN!("Null allocator\n");
        return E_POINTER;
    }

    if !(*This).preferred_allocator.is_null() && pAllocator != (*This).preferred_allocator {
        return E_FAIL;
    }

    if !(*This).pAllocator.is_null() {
        IMemAllocator_Release((*This).pAllocator);
    }
    (*This).pAllocator = pAllocator;
    if !(*This).pAllocator.is_null() {
        IMemAllocator_AddRef((*This).pAllocator);
    }

    return S_OK;
}
unsafe extern "system" fn MemInputPin_GetAllocatorRequirements(
    mut iface: *mut IMemInputPin,
    mut props: *mut ALLOCATOR_PROPERTIES,
) -> HRESULT {
    let mut pin: *mut strmbase_sink = impl_from_IMemInputPin(iface);
    WINE_TRACE!("pin %p %s:%s, props %p.\n", pin, debugstr_w(&raw mut (*(*pin).pin.filter).name as *mut WCHAR), debugstr_w(&raw mut (*pin).pin.name as *mut WCHAR), props);
    return E_NOTIMPL;
}

unsafe extern "system" fn MemInputPin_Receive(iface: *mut IMemInputPin, sample: *mut IMediaSample) -> HRESULT {
    let mut pin: *mut strmbase_sink = impl_from_IMemInputPin(iface);
    let mut hr: HRESULT = S_FALSE;

    if (*(*pin).pFuncsTable).pfnReceive.is_some() {
        EnterCriticalSection(&raw mut (*(*pin).pin.filter).stream_cs);
        hr = (*(*pin).pFuncsTable)
            .pfnReceive
            .unwrap_unchecked()(pin, sample);
        LeaveCriticalSection(&raw mut (*(*pin).pin.filter).stream_cs);
    }
    return hr;
}

unsafe extern "system" fn MemInputPin_ReceiveMultiple(iface: *mut IMemInputPin, pSamples: *mut *mut IMediaSample, nSamples: LONG, nSamplesProcessed: *mut LONG) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    *nSamplesProcessed = 0;
    while *nSamplesProcessed < nSamples {
        hr = IMemInputPin_Receive(iface, *pSamples.offset(*nSamplesProcessed as isize));
        if hr != S_OK {
            break;
        }
        *nSamplesProcessed += 1;
    }

    return hr;
}

unsafe extern "system" fn MemInputPin_ReceiveCanBlock(iface: *mut IMemInputPin) -> HRESULT {
    let pin: *mut strmbase_sink = impl_from_IMemInputPin(iface);

    TRACE!(
        "pin %p %s:%s.\n",
        pin,
        debugstr_w(core::ptr::addr_of_mut!((*(*pin).pin.filter).name) as *mut WCHAR),
        debugstr_w(core::ptr::addr_of_mut!((*pin).pin.name) as *mut WCHAR)
    );

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_sink_init(
    mut pin: *mut strmbase_sink,
    mut filter: *mut strmbase_filter,
    mut name: *const WCHAR,
    mut func_table: *const strmbase_sink_ops,
    mut allocator: *mut IMemAllocator,
) {
    memset(
        pin as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<strmbase_sink>() as size_t,
    );
    (*pin).pin.IPin_iface.lpVtbl = &raw const sink_vtbl;
    (*pin).pin.filter = filter as *mut strmbase_filter;
    (*pin).pin.dir = PINDIR_INPUT;
    lstrcpyW(
        core::ptr::addr_of_mut!((*pin).pin.name) as LPWSTR,
        name as LPCWSTR,
    );
    lstrcpyW(
        core::ptr::addr_of_mut!((*pin).pin.id) as LPWSTR,
        name as LPCWSTR,
    );
    (*pin).pin.ops = core::ptr::addr_of!((*func_table).base) as *const strmbase_pin_ops;
    (*pin).pFuncsTable = func_table as *const strmbase_sink_ops;
    (*pin).preferred_allocator = allocator;
    (*pin).pAllocator = (*pin).preferred_allocator;
    if !(*pin).preferred_allocator.is_null() {
        IMemAllocator_AddRef((*pin).preferred_allocator);
    }
    (*pin).IMemInputPin_iface.lpVtbl = &raw const MemInputPin_Vtbl;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_sink_cleanup(pin: *mut strmbase_sink) {
    FreeMediaType(core::ptr::addr_of_mut!((*pin).pin.mt));
    if !(*pin).pAllocator.is_null() {
        IMemAllocator_Release((*pin).pAllocator);
    }
    (*pin).pAllocator = core::ptr::null_mut();
    (*pin).pin.IPin_iface.lpVtbl = core::ptr::null();
}

// COM vtable tables — generated from pin.c by vtbl_gen.py
/// pin.c:213 `static const IEnumMediaTypesVtbl enum_media_types_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_media_types_vtbl: IEnumMediaTypesVtbl = IEnumMediaTypesVtbl {
    QueryInterface: Some(enum_media_types_QueryInterface),
    AddRef: Some(enum_media_types_AddRef),
    Release: Some(enum_media_types_Release),
    Next: Some(enum_media_types_Next),
    Skip: Some(enum_media_types_Skip),
    Reset: Some(enum_media_types_Reset),
    Clone: Some(enum_media_types_Clone),
};

/// pin.c:658 `static const IPinVtbl source_vtbl`  (slot order: rust:types_amd64.rs)
pub static source_vtbl: IPinVtbl = IPinVtbl {
    QueryInterface: Some(pin_QueryInterface),
    AddRef: Some(pin_AddRef),
    Release: Some(pin_Release),
    Connect: Some(source_Connect),
    ReceiveConnection: Some(source_ReceiveConnection),
    Disconnect: Some(source_Disconnect),
    ConnectedTo: Some(pin_ConnectedTo),
    ConnectionMediaType: Some(pin_ConnectionMediaType),
    QueryPinInfo: Some(pin_QueryPinInfo),
    QueryDirection: Some(pin_QueryDirection),
    QueryId: Some(pin_QueryId),
    QueryAccept: Some(pin_QueryAccept),
    EnumMediaTypes: Some(pin_EnumMediaTypes),
    QueryInternalConnections: Some(pin_QueryInternalConnections),
    EndOfStream: Some(source_EndOfStream),
    BeginFlush: Some(source_BeginFlush),
    EndFlush: Some(source_EndFlush),
    NewSegment: Some(source_NewSegment),
};

/// pin.c:1010 `static const IPinVtbl sink_vtbl`  (slot order: rust:types_amd64.rs)
pub static sink_vtbl: IPinVtbl = IPinVtbl {
    QueryInterface: Some(pin_QueryInterface),
    AddRef: Some(pin_AddRef),
    Release: Some(pin_Release),
    Connect: Some(sink_Connect),
    ReceiveConnection: Some(sink_ReceiveConnection),
    Disconnect: Some(sink_Disconnect),
    ConnectedTo: Some(pin_ConnectedTo),
    ConnectionMediaType: Some(pin_ConnectionMediaType),
    QueryPinInfo: Some(pin_QueryPinInfo),
    QueryDirection: Some(pin_QueryDirection),
    QueryId: Some(pin_QueryId),
    QueryAccept: Some(pin_QueryAccept),
    EnumMediaTypes: Some(pin_EnumMediaTypes),
    QueryInternalConnections: Some(pin_QueryInternalConnections),
    EndOfStream: Some(sink_EndOfStream),
    BeginFlush: Some(sink_BeginFlush),
    EndFlush: Some(sink_EndFlush),
    NewSegment: Some(sink_NewSegment),
};

/// pin.c:1155 `static const IMemInputPinVtbl MemInputPin_Vtbl`  (slot order: rust:types_amd64.rs)
pub static MemInputPin_Vtbl: IMemInputPinVtbl = IMemInputPinVtbl {
    QueryInterface: Some(MemInputPin_QueryInterface),
    AddRef: Some(MemInputPin_AddRef),
    Release: Some(MemInputPin_Release),
    GetAllocator: Some(MemInputPin_GetAllocator),
    NotifyAllocator: Some(MemInputPin_NotifyAllocator),
    GetAllocatorRequirements: Some(MemInputPin_GetAllocatorRequirements),
    Receive: Some(MemInputPin_Receive),
    ReceiveMultiple: Some(MemInputPin_ReceiveMultiple),
    ReceiveCanBlock: Some(MemInputPin_ReceiveCanBlock),
};
