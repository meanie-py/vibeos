use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_8120D4A175C8: [u16; 4] = [0x0058u16, 0x004D, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_895E81AF2074: [u16; 4] = [0x0044u16, 0x004F, 0x004D, 0x0000];
pub static RUSTCONV_WSTR_D698E77C4A4C: [u16; 4] = [0x0031u16, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_FD7C6F18D848: [u16; 7] = [0x004Du16, 0x0053, 0x002D, 0x0044, 0x004F, 0x004D, 0x0000];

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

// #define COBJMACROS: flag-only macro, no Rust constant emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel declaration, handled by the DPRINT1!/WARN!/ERR! macros.

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct domimpl {
    pub dispex: DispatchEx,
    pub IXMLDOMImplementation_iface: IXMLDOMImplementation,
    pub refcount: LONG,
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
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMImplementation)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut ::core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*domimpl).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMImplementation_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn domimpl_AddRef(iface: *mut IXMLDOMImplementation) -> ULONG {
    let domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*domimpl).refcount) as ULONG;

    return refcount;
}
unsafe extern "system" fn domimpl_Release(mut iface: *mut IXMLDOMImplementation) -> ULONG {
    let mut domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    let mut refcount: ULONG = InterlockedDecrement(&raw mut (*domimpl).refcount as *mut ::core::ffi::c_long) as ULONG;
    if refcount == 0 {
        free(domimpl as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn domimpl_GetTypeInfoCount(
    mut iface: *mut IXMLDOMImplementation,
    mut count: *mut UINT,
) -> HRESULT {
    let mut domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*domimpl).dispex.IDispatchEx_iface, count);
}
unsafe extern "system" fn domimpl_GetTypeInfo(
    mut iface: *mut IXMLDOMImplementation,
    mut index: UINT,
    mut lcid: LCID,
    mut ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_GetTypeInfo(
        &raw mut (*domimpl).dispex.IDispatchEx_iface,
        index,
        lcid,
        ti,
    );
}
unsafe extern "system" fn domimpl_GetIDsOfNames(
    iface: *mut IXMLDOMImplementation,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*domimpl).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn domimpl_Invoke(
    mut iface: *mut IXMLDOMImplementation,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut result: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut domimpl: *mut domimpl = impl_from_IXMLDOMImplementation(iface);
    return IDispatchEx_Invoke(
        &raw mut (*domimpl).dispex.IDispatchEx_iface,
        dispIdMember,
        riid,
        lcid,
        flags,
        params,
        result,
        ei,
        puArgErr,
    );
}

unsafe extern "system" fn domimpl_hasFeature(
    iface: *mut IXMLDOMImplementation,
    feature: BSTR,
    version: BSTR,
    hasFeature: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut bValidFeature: BOOL = (FALSE) as BOOL;
    let mut bValidVersion: BOOL = (FALSE) as BOOL;

    WINE_TRACE!("%p, %s, %s, %p.\n", iface, debugstr_w(feature as *const u16), debugstr_w(version as *const u16), hasFeature);

    if feature.is_null() || hasFeature.is_null() {
        return E_INVALIDARG;
    }

    *hasFeature = VARIANT_FALSE;

    if version.is_null()
        || wcsicmp(version as *const u16, RUSTCONV_WSTR_D698E77C4A4C.as_ptr()) == 0
    {
        bValidVersion = (TRUE) as BOOL;
    }

    if wcsicmp(feature as *const u16, RUSTCONV_WSTR_8120D4A175C8.as_ptr()) == 0
        || wcsicmp(feature as *const u16, RUSTCONV_WSTR_895E81AF2074.as_ptr()) == 0
        || wcsicmp(feature as *const u16, RUSTCONV_WSTR_FD7C6F18D848.as_ptr()) == 0
    {
        bValidFeature = (TRUE) as BOOL;
    }

    if bValidVersion != 0 && bValidFeature != 0 {
        *hasFeature = VARIANT_TRUE;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_dom_implementation(ret: *mut *mut IXMLDOMImplementation) -> HRESULT {
    let mut object: *mut domimpl = malloc(core::mem::size_of::<domimpl>()) as *mut domimpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMImplementation_iface.lpVtbl = core::ptr::addr_of!(domimpl_vtbl) as *const IXMLDOMImplementationVtbl;
    (*object).refcount = 1 as LONG;
    init_dispex(
        core::ptr::addr_of_mut!((*object).dispex),
        core::ptr::addr_of_mut!((*object).IXMLDOMImplementation_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(domimpl_dispex),
    );

    *ret = core::ptr::addr_of_mut!((*object).IXMLDOMImplementation_iface);

    return S_OK;
}

// COM vtable tables — generated from domimpl.c by vtbl_gen.py
/// domimpl.c:152 `static const IXMLDOMImplementationVtbl domimpl_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
