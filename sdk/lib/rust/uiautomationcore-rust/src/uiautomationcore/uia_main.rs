use crate::uiautomationcore::uia_com_client::create_uia_iface;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0A6D93FF0956: [u16; 26] = [
    0x0057u16, 0x0069, 0x006E, 0x0065, 0x003A, 0x0020, 0x0048, 0x0057, 0x004E, 0x0044,
    0x0020, 0x0050, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x0020,
    0x0050, 0x0072, 0x006F, 0x0078, 0x0079, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IRawElementProviderSimple: GUID = _GUID {
    Data1: 0xd6dd68d1 as ::core::ffi::c_uint,
    Data2: 0x86fd as ::core::ffi::c_ushort,
    Data3: 0x4332 as ::core::ffi::c_ushort,
    Data4: [
        0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CUIAutomation: GUID = _GUID {
    Data1: 0xff48dba4 as ::core::ffi::c_uint,
    Data2: 0x60ef as ::core::ffi::c_ushort,
    Data3: 0x4201 as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CUIAutomation8: GUID = _GUID {
    Data1: 0xe22ad333 as ::core::ffi::c_uint,
    Data2: 0xb25f as ::core::ffi::c_ushort,
    Data3: 0x460c as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut huia_module: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut uia_reserved_ns_iface: IUnknown = unsafe {
    IUnknown {
        lpVtbl: &raw const uia_reserved_obj_vtbl,
    }
};

static mut uia_reserved_ma_iface: IUnknown = unsafe {
    IUnknown {
        lpVtbl: &raw const uia_reserved_obj_vtbl,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_object_wrapper {
    pub IUnknown_iface: IUnknown,
    pub refcount: LONG,
    pub marshaler: *mut IUnknown,
    pub marshal_object: *mut IUnknown,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwnd_host_provider {
    pub IRawElementProviderSimple_iface: IRawElementProviderSimple,
    pub refcount: LONG,
    pub hwnd: HWND,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct uia_cf {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    pub clsid: *const GUID,
}

unsafe extern "C" fn impl_uia_object_wrapper_from_IUnknown(iface: *mut IUnknown) -> *mut uia_object_wrapper {
    return CONTAINING_RECORD!(iface, uia_object_wrapper, IUnknown_iface);
}

unsafe extern "system" fn uia_object_wrapper_QueryInterface(
    iface: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let wrapper: *mut uia_object_wrapper = impl_uia_object_wrapper_from_IUnknown(iface);
    return IUnknown_QueryInterface((*wrapper).marshal_object, riid, ppv);
}
unsafe extern "system" fn uia_object_wrapper_AddRef(iface: *mut IUnknown) -> ULONG {
    let wrapper: *mut uia_object_wrapper = impl_uia_object_wrapper_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*wrapper).refcount as *mut ::core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn uia_object_wrapper_Release(iface: *mut IUnknown) -> ULONG {
    let wrapper: *mut uia_object_wrapper = impl_uia_object_wrapper_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*wrapper).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        IUnknown_Release((*wrapper).marshaler);
        free(wrapper as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "C" fn create_uia_object_wrapper(
    reserved: *mut IUnknown,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut wrapper: *mut uia_object_wrapper = core::ptr::null_mut();
    let mut hr: HRESULT;

    wrapper = calloc(1, core::mem::size_of::<uia_object_wrapper>()) as *mut uia_object_wrapper;
    if wrapper.is_null() {
        return E_OUTOFMEMORY;
    }

    (*wrapper).IUnknown_iface.lpVtbl = core::ptr::addr_of!(uia_object_wrapper_vtbl);
    (*wrapper).marshal_object = reserved;
    (*wrapper).refcount = 1;

    hr = CoCreateFreeThreadedMarshaler(core::ptr::addr_of_mut!((*wrapper).IUnknown_iface), core::ptr::addr_of_mut!((*wrapper).marshaler));
    if hr < 0 {
        free(wrapper as *mut core::ffi::c_void);
        return hr;
    }

    hr = IUnknown_QueryInterface((*wrapper).marshaler, core::ptr::addr_of!(IID_IMarshal), ppv);
    IUnknown_Release(core::ptr::addr_of_mut!((*wrapper).IUnknown_iface));

    hr
}
unsafe extern "system" fn uia_reserved_obj_QueryInterface(iface: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as *mut ::core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IMarshal) != 0 {
        return create_uia_object_wrapper(iface, ppv);
    } else {
        return E_NOINTERFACE;
    }

    return S_OK;
}
unsafe extern "system" fn uia_reserved_obj_AddRef(iface: *mut IUnknown) -> ULONG {
    1
}
unsafe extern "system" fn uia_reserved_obj_Release(iface: *mut IUnknown) -> ULONG {
    1
}

unsafe extern "C" fn impl_from_hwnd_host_provider(
    iface: *mut IRawElementProviderSimple,
) -> *mut hwnd_host_provider {
    CONTAINING_RECORD!(iface, hwnd_host_provider, IRawElementProviderSimple_iface)
}

#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_QueryInterface(
    iface: *mut IRawElementProviderSimple,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IRawElementProviderSimple)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IRawElementProviderSimple_AddRef(iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_AddRef(iface: *mut IRawElementProviderSimple) -> ULONG {
    let host_prov: *mut hwnd_host_provider = impl_from_hwnd_host_provider(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*host_prov).refcount) as *mut LONG) as ULONG;

    return refcount;
}
#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_Release(iface: *mut IRawElementProviderSimple) -> ULONG {
    let host_prov: *mut hwnd_host_provider = impl_from_hwnd_host_provider(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*host_prov).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        free(host_prov as *mut ::core::ffi::c_void);
    }

    return refcount;
}
#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_get_ProviderOptions(
    iface: *mut IRawElementProviderSimple,
    ret_val: *mut ProviderOptions,
) -> HRESULT {
    *ret_val = ProviderOptions_ServerSideProvider;
    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_GetPatternProvider(iface: *mut IRawElementProviderSimple, pattern_id: PATTERNID, ret_val: *mut *mut IUnknown) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_GetPropertyValue(
    iface: *mut IRawElementProviderSimple,
    prop_id: PROPERTYID,
    ret_val: *mut VARIANT,
) -> HRESULT {
    let host_prov: *mut hwnd_host_provider = impl_from_hwnd_host_provider(iface);

    VariantInit(ret_val);
    match (prop_id) as u32 {
        UIA_NativeWindowHandlePropertyId => {
            (*ret_val).n1.n2.vt = (VT_I4) as u16;
            (*ret_val).n1.n2.n3.lVal = HandleToUlong!((*host_prov).hwnd) as LONG;
        }
        UIA_ProviderDescriptionPropertyId => {
            (*ret_val).n1.n2.vt = (VT_BSTR) as u16;
            (*ret_val).n1.n2.n3.bstrVal = SysAllocString(RUSTCONV_WSTR_0A6D93FF0956.as_ptr());
        }
        _ => {}
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn hwnd_host_provider_get_HostRawElementProvider(
    iface: *mut IRawElementProviderSimple,
    ret_val: *mut *mut IRawElementProviderSimple,
) -> HRESULT {
    *ret_val = core::ptr::null_mut();
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn UiaClientsAreListening() -> BOOL {
    // TRACE("()\n");
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn UiaGetReservedMixedAttributeValue(value: *mut *mut IUnknown) -> HRESULT {
    if value.is_null() {
        return E_INVALIDARG;
    }

    *value = core::ptr::addr_of_mut!(uia_reserved_ma_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn UiaGetReservedNotSupportedValue(value: *mut *mut IUnknown) -> HRESULT {
    if value.is_null() {
        return E_INVALIDARG;
    }

    *value = core::ptr::addr_of_mut!(uia_reserved_ns_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseAutomationPropertyChangedEvent(
    provider: *mut IRawElementProviderSimple,
    id: PROPERTYID,
    old: VARIANT,
    new: VARIANT,
) -> HRESULT {
    // FIXME("(%p, %d, %s, %s): stub\n", provider, id, debugstr_variant(&old), debugstr_variant(&new));
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseStructureChangedEvent(
    provider: *mut IRawElementProviderSimple,
    struct_change_type: StructureChangeType,
    runtime_id: *mut i32,
    runtime_id_len: i32,
) -> HRESULT {
    // FIXME("(%p, %d, %p, %d): stub\n", provider, struct_change_type, runtime_id, runtime_id_len);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseAsyncContentLoadedEvent(
    provider: *mut IRawElementProviderSimple,
    async_content_loaded_state: AsyncContentLoadedState,
    percent_complete: f64,
) -> HRESULT {
    // FIXME("(%p, %d, %f): stub\n", provider, async_content_loaded_state, percent_complete);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseTextEditTextChangedEvent(
    provider: *mut IRawElementProviderSimple,
    text_edit_change_type: TextEditChangeType,
    changed_data: *mut SAFEARRAY,
) -> HRESULT {
    // FIXME("(%p, %d, %p): stub\n", provider, text_edit_change_type, changed_data);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseNotificationEvent(
    provider: *mut IRawElementProviderSimple,
    notification_kind: NotificationKind,
    notification_processing: NotificationProcessing,
    display_str: BSTR,
    activity_id: BSTR,
) -> HRESULT {
    // FIXME("(%p, %d, %d, %s, %s): stub\n", provider, notification_kind, notification_processing, debugstr_w(display_str), debugstr_w(activity_id));
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaRaiseChangesEvent(
    provider: *mut IRawElementProviderSimple,
    event_id_count: i32,
    uia_changes: *mut UiaChangeInfo,
) -> HRESULT {
    // FIXME("(%p, %d, %p): stub\n", provider, event_id_count, uia_changes);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UiaHostProviderFromHwnd(
    hwnd: HWND,
    provider: *mut *mut IRawElementProviderSimple,
) -> HRESULT {
    let mut host_prov: *mut hwnd_host_provider = core::ptr::null_mut::<hwnd_host_provider>();
    WINE_TRACE!("(%p, %p)\n", hwnd, provider);
    if !provider.is_null() {
        *provider = core::ptr::null_mut::<IRawElementProviderSimple>();
    }
    if IsWindow(hwnd) == 0 || provider.is_null() {
        return E_INVALIDARG;
    }
    host_prov = calloc(
        1 as size_t,
        core::mem::size_of::<hwnd_host_provider>() as size_t,
    ) as *mut hwnd_host_provider;
    if host_prov.is_null() {
        return E_OUTOFMEMORY;
    }
    (*host_prov).IRawElementProviderSimple_iface.lpVtbl = &raw const hwnd_host_provider_vtbl;
    (*host_prov).refcount = 1 as LONG;
    (*host_prov).hwnd = hwnd;
    *provider = &raw mut (*host_prov).IRawElementProviderSimple_iface;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinst as HMODULE);
            huia_module = hinst as HMODULE;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut uia_cf {
    return CONTAINING_RECORD!(iface, uia_cf, IClassFactory_iface);
}

unsafe extern "system" fn uia_cf_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &IID_IClassFactory as *const IID) != 0 || IsEqualIID!(riid, &IID_IUnknown as *const IID) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IClassFactory_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn uia_cf_AddRef(iface: *mut IClassFactory) -> ULONG {
    let cf: *mut uia_cf = impl_from_IClassFactory(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*cf).ref_ as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn uia_cf_Release(iface: *mut IClassFactory) -> ULONG {
    let cf: *mut uia_cf = impl_from_IClassFactory(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*cf).ref_ as *mut c_long) as ULONG;

    if ref_ == 0 {
        free(cf as *mut c_void);
    }

    return ref_;
}

unsafe extern "system" fn uia_cf_CreateInstance(iface: *mut IClassFactory, pouter: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let cf: *mut uia_cf = impl_from_IClassFactory(iface);
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppv = core::ptr::null_mut();
    if !pouter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    if IsEqualGUID!((*cf).clsid, &raw const CLSID_CUIAutomation) {
        hr = create_uia_iface(&raw mut obj, (FALSE) as BOOL);
    } else if IsEqualGUID!((*cf).clsid, &raw const CLSID_CUIAutomation8) {
        hr = create_uia_iface(&raw mut obj, (TRUE) as BOOL);
    } else {
        return E_NOINTERFACE;
    }

    if hr >= 0 {
        hr = ((*(*obj).lpVtbl).QueryInterface.unwrap_unchecked())(obj, riid, ppv);
        ((*(*obj).lpVtbl).Release.unwrap_unchecked())(obj);
    }

    hr
}
unsafe extern "system" fn uia_cf_LockServer(
    iface: *mut IClassFactory,
    do_lock: BOOL,
) -> HRESULT {
    // FIXME("%p, %d: stub\n", iface, do_lock);
    S_OK
}

unsafe extern "C" fn create_uia_cf(
    clsid: *const CLSID,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let cf: *mut uia_cf = calloc(1, core::mem::size_of::<uia_cf>()) as *mut uia_cf;
    let mut hr: HRESULT;

    *ppv = core::ptr::null_mut();
    if cf.is_null() {
        return E_OUTOFMEMORY;
    }

    (*cf).IClassFactory_iface.lpVtbl = core::ptr::addr_of!(uia_cf_Vtbl);
    (*cf).clsid = clsid as *const GUID;
    (*cf).ref_ = 1;

    hr = IClassFactory_QueryInterface(core::ptr::addr_of_mut!((*cf).IClassFactory_iface), riid, ppv);
    IClassFactory_Release(core::ptr::addr_of_mut!((*cf).IClassFactory_iface));

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(clsid: REFCLSID, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(clsid, &CLSID_CUIAutomation) || IsEqualGUID!(clsid, &CLSID_CUIAutomation8) {
        return create_uia_cf(clsid, riid, ppv);
    }

    CLASS_E_CLASSNOTAVAILABLE
}

// COM vtable tables — generated from uia_main.c by vtbl_gen.py
/// uia_main.c:77 `static const IUnknownVtbl uia_object_wrapper_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static uia_object_wrapper_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(uia_object_wrapper_QueryInterface),
    AddRef: Some(uia_object_wrapper_AddRef),
    Release: Some(uia_object_wrapper_Release),
};

/// uia_main.c:142 `static const IUnknownVtbl uia_reserved_obj_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static uia_reserved_obj_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(uia_reserved_obj_QueryInterface),
    AddRef: Some(uia_reserved_obj_AddRef),
    Release: Some(uia_reserved_obj_Release),
};

/// uia_main.c:252 `static const IRawElementProviderSimpleVtbl hwnd_host_provider_vtbl`  (slot order: rust:types_amd64.rs)
pub static hwnd_host_provider_vtbl: IRawElementProviderSimpleVtbl = IRawElementProviderSimpleVtbl {
    QueryInterface: Some(hwnd_host_provider_QueryInterface),
    AddRef: Some(hwnd_host_provider_AddRef),
    Release: Some(hwnd_host_provider_Release),
    get_ProviderOptions: Some(hwnd_host_provider_get_ProviderOptions),
    GetPatternProvider: Some(hwnd_host_provider_GetPatternProvider),
    GetPropertyValue: Some(hwnd_host_provider_GetPropertyValue),
    get_HostRawElementProvider: Some(hwnd_host_provider_get_HostRawElementProvider),
};

/// uia_main.c:488 `static const IClassFactoryVtbl uia_cf_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static uia_cf_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(uia_cf_QueryInterface),
    AddRef: Some(uia_cf_AddRef),
    Release: Some(uia_cf_Release),
    CreateInstance: Some(uia_cf_CreateInstance),
    LockServer: Some(uia_cf_LockServer),
};
