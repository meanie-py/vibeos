use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut domimpl_iface_tids: [tid_t; 2] = [IXMLDOMImplementation_tid, NULL_tid];

static mut domimpl_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMImplementation_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domimpl_iface_tids as *const tid_t,
    }
};

// #define COBJMACROS: flag-only macro with no value, no Rust declaration emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(msxml): function-like macro, skipped.
// static const struct IXMLDOMImplementationVtbl domimpl_vtbl: COM vtable, skipped.

#[repr(C)]
pub struct domimpl {
    pub dispex: DispatchEx,
    pub IXMLDOMImplementation_iface: IXMLDOMImplementation,
    pub ref_: LONG,
}

unsafe extern "C" fn impl_from_IXMLDOMImplementation(
    mut iface: *mut IXMLDOMImplementation,
) -> *mut domimpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(domimpl, IXMLDOMImplementation_iface),
    ) as *mut domimpl;
}

unsafe extern "system" fn domimpl_QueryInterface(
    iface: *mut IXMLDOMImplementation,
    riid: *const GUID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppvObject);

    if IsEqualGUID!(riid, &raw const IID_IXMLDOMImplementation) != false
        || IsEqualGUID!(riid, &raw const IID_IDispatch) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        TRACE!("Unsupported interface %s\n", debugstr_guid(riid));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMImplementation_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn domimpl_AddRef(iface: *mut IXMLDOMImplementation) -> ULONG {
    let domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*domimpl).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn domimpl_Release(mut iface: *mut IXMLDOMImplementation) -> ULONG {
    let mut domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*domimpl).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        free(domimpl as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn domimpl_GetTypeInfoCount(
    iface: *mut IXMLDOMImplementation,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domimpl_GetTypeInfo(
    iface: *mut IXMLDOMImplementation,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn domimpl_GetIDsOfNames(
    iface: *mut IXMLDOMImplementation,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn domimpl_Invoke(
    iface: *mut IXMLDOMImplementation,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn domimpl_hasFeature(This: *mut IXMLDOMImplementation, feature: BSTR, version: BSTR, hasFeature: *mut VARIANT_BOOL) -> HRESULT {
    static bVersion: [WCHAR; 4] = [0x0031u16, 0x002E, 0x0030, 0x0000];
    static bXML: [WCHAR; 4] = [0x0058u16, 0x004D, 0x004C, 0x0000];
    static bDOM: [WCHAR; 4] = [0x0044u16, 0x004F, 0x004D, 0x0000];
    static bMSDOM: [WCHAR; 7] = [0x004Du16, 0x0053, 0x002D, 0x0044, 0x004F, 0x004D, 0x0000];
    let mut bValidFeature: BOOL = (FALSE as i32);
    let mut bValidVersion: BOOL = (FALSE as i32);
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_w(feature as *const WCHAR), debugstr_w(version as *const WCHAR), hasFeature);

    if feature.is_null() || hasFeature.is_null() {
        return E_INVALIDARG;
    }

    *hasFeature = VARIANT_FALSE;

    if version.is_null()
        || lstrcmpiW(version as LPCWSTR, core::ptr::addr_of!(bVersion) as LPCWSTR) == 0
    {
        bValidVersion = (TRUE as i32);
    }

    if lstrcmpiW(feature as LPCWSTR, core::ptr::addr_of!(bXML) as LPCWSTR) == 0
        || lstrcmpiW(feature as LPCWSTR, core::ptr::addr_of!(bDOM) as LPCWSTR) == 0
        || lstrcmpiW(feature as LPCWSTR, core::ptr::addr_of!(bMSDOM) as LPCWSTR) == 0
    {
        bValidFeature = (TRUE as i32);
    }

    if bValidVersion != 0 && bValidFeature != 0 {
        *hasFeature = VARIANT_TRUE;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dom_implementation(ret: *mut *mut IXMLDOMImplementation) -> HRESULT {
    let mut object: *mut domimpl;

    object = malloc(core::mem::size_of::<domimpl>()) as *mut domimpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMImplementation_iface.lpVtbl = &raw const domimpl_vtbl as *const IXMLDOMImplementationVtbl;
    (*object).ref_ = 1;
    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMImplementation_iface as *mut IUnknown,
        &raw mut domimpl_dispex,
    );

    *ret = &raw mut (*object).IXMLDOMImplementation_iface;

    return S_OK;
}

// COM vtable tables — generated from domimpl.c by vtbl_gen.py
/// domimpl.c:167 `static const IXMLDOMImplementationVtbl domimpl_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domimpl_vtbl: IXMLDOMImplementationVtbl = IXMLDOMImplementationVtbl {
    QueryInterface: Some(domimpl_QueryInterface),
    AddRef: Some(domimpl_AddRef),
    Release: Some(domimpl_Release),
    GetTypeInfoCount: Some(domimpl_GetTypeInfoCount),
    GetTypeInfo: Some(domimpl_GetTypeInfo),
    GetIDsOfNames: Some(domimpl_GetIDsOfNames),
    Invoke: Some(domimpl_Invoke),
    hasFeature: Some(domimpl_hasFeature),
};
