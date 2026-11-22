use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut parseError_iface_tids: [tid_t; 2] = [IXMLDOMParseError2_tid, NULL_tid];

static mut parseError_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMParseError2_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const parseError_iface_tids as *const tid_t,
    }
};

// #define COBJMACROS (flag only, no Rust equivalent needed)

pub static __WINE_DBCH_DEFAULT: [u8; 7] = *b"msxml\0";

#[repr(C)]
pub struct parse_error_t {
    pub dispex: DispatchEx,
    pub IXMLDOMParseError2_iface: IXMLDOMParseError2,
    pub ref_: LONG,
    pub code: LONG,
    pub line: LONG,
    pub linepos: LONG,
    pub filepos: LONG,
    pub url: BSTR,
    pub reason: BSTR,
    pub srcText: BSTR,
}
unsafe extern "C" fn impl_from_IXMLDOMParseError2(
    mut iface: *mut IXMLDOMParseError2,
) -> *mut parse_error_t {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(parse_error_t, IXMLDOMParseError2_iface),
    ) as *mut parse_error_t;
}

unsafe extern "system" fn parseError_QueryInterface(
    iface: *mut IXMLDOMParseError2,
    riid: *const IID,
    ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMParseError)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMParseError2)
    {
        *ppvObject = iface as *mut ::core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMParseError2_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn parseError_AddRef(iface: *mut IXMLDOMParseError2) -> ULONG {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn parseError_Release(iface: *mut IXMLDOMParseError2) -> ULONG {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_0 == 0 {
        SysFreeString((*This).url);
        SysFreeString((*This).reason);
        SysFreeString((*This).srcText);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn parseError_GetTypeInfoCount(
    iface: *mut IXMLDOMParseError2,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn parseError_GetTypeInfo(
    iface: *mut IXMLDOMParseError2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn parseError_GetIDsOfNames(
    iface: *mut IXMLDOMParseError2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn parseError_Invoke(
    iface: *mut IXMLDOMParseError2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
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

unsafe extern "system" fn parseError_get_errorCode(
    iface: *mut IXMLDOMParseError2,
    code: *mut LONG,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);

    *code = (*This).code;

    if (*This).code == 0 {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn parseError_get_url(
    iface: *mut IXMLDOMParseError2,
    url: *mut BSTR,
) -> HRESULT {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, url);
    return E_NOTIMPL;
}

unsafe extern "system" fn parseError_get_reason(
    iface: *mut IXMLDOMParseError2,
    reason: *mut BSTR,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    if (*This).reason.is_null() {
        *reason = core::ptr::null_mut();
        return S_FALSE;
    }
    *reason = SysAllocString((*This).reason as *const OLECHAR);
    return S_OK;
}

unsafe extern "system" fn parseError_get_srcText(
    iface: *mut IXMLDOMParseError2,
    srcText: *mut BSTR,
) -> HRESULT {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    if srcText.is_null() {
        return E_INVALIDARG;
    }
    *srcText = SysAllocString((*This).srcText as *const OLECHAR);
    return S_OK;
}

unsafe extern "system" fn parseError_get_line(
    iface: *mut IXMLDOMParseError2,
    line: *mut LONG,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);

    if line.is_null() {
        return E_INVALIDARG;
    }

    *line = (*This).line;
    return S_OK;
}

unsafe extern "system" fn parseError_get_linepos(
    iface: *mut IXMLDOMParseError2,
    linepos: *mut LONG,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    TRACE!("(%p)->(%p)\n", This, linepos);
    if linepos.is_null() {
        return E_INVALIDARG;
    }
    *linepos = (*This).linepos;
    return S_OK;
}

unsafe extern "system" fn parseError_get_filepos(
    iface: *mut IXMLDOMParseError2,
    filepos: *mut LONG,
) -> HRESULT {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn parseError_get_errorXPath(
    iface: *mut IXMLDOMParseError2,
    xpathexpr: *mut BSTR,
) -> HRESULT {
    let This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn parseError_get_AllErrors(
    mut iface: *mut IXMLDOMParseError2,
    mut allErrors: *mut *mut IXMLDOMParseErrorCollection,
) -> HRESULT {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, allErrors);
    return E_NOTIMPL;
}
unsafe extern "system" fn parseError_errorParameters(
    iface: *mut IXMLDOMParseError2,
    index: LONG,
    param: *mut BSTR,
) -> HRESULT {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    FIXME!("(%p)->(%p)\n", This, param);
    return E_NOTIMPL;
}
unsafe extern "system" fn parseError_get_errorParametersCount(
    mut iface: *mut IXMLDOMParseError2,
    mut count: *mut LONG,
) -> HRESULT {
    let mut This: *mut parse_error_t = impl_from_IXMLDOMParseError2(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, count);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_parseError(
    code: LONG,
    url: BSTR,
    reason: BSTR,
    srcText: BSTR,
    line: LONG,
    linepos: LONG,
    filepos: LONG,
) -> *mut IXMLDOMParseError {
    let mut This: *mut parse_error_t = core::ptr::null_mut::<parse_error_t>();

    This = malloc(core::mem::size_of::<parse_error_t>() as usize) as *mut parse_error_t;
    if This.is_null() {
        return core::ptr::null_mut::<IXMLDOMParseError>();
    }

    (*This).IXMLDOMParseError2_iface.lpVtbl =
        core::ptr::addr_of!(XMLDOMParseError2Vtbl) as *const IXMLDOMParseError2Vtbl;
    (*This).ref_ = 1;

    (*This).code = code;
    (*This).url = url;
    (*This).reason = reason;
    (*This).srcText = srcText;
    (*This).line = line;
    (*This).linepos = linepos;
    (*This).filepos = filepos;

    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IXMLDOMParseError2_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(parseError_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMParseError2_iface) as *mut IXMLDOMParseError;
}

// COM vtable tables — generated from parseerror.c by vtbl_gen.py
/// parseerror.c:286 `static const IXMLDOMParseError2Vtbl XMLDOMParseError2Vtbl`  (slot order: rust:types_amd64.rs)
pub static XMLDOMParseError2Vtbl: IXMLDOMParseError2Vtbl = IXMLDOMParseError2Vtbl {
    QueryInterface: Some(parseError_QueryInterface),
    AddRef: Some(parseError_AddRef),
    Release: Some(parseError_Release),
    GetTypeInfoCount: Some(parseError_GetTypeInfoCount),
    GetTypeInfo: Some(parseError_GetTypeInfo),
    GetIDsOfNames: Some(parseError_GetIDsOfNames),
    Invoke: Some(parseError_Invoke),
    get_errorCode: Some(parseError_get_errorCode),
    get_url: Some(parseError_get_url),
    get_reason: Some(parseError_get_reason),
    get_srcText: Some(parseError_get_srcText),
    get_line: Some(parseError_get_line),
    get_linepos: Some(parseError_get_linepos),
    get_filepos: Some(parseError_get_filepos),
    get_errorXPath: Some(parseError_get_errorXPath),
    get_allErrors: Some(parseError_get_AllErrors),
    errorParameters: Some(parseError_errorParameters),
    get_errorParametersCount: Some(parseError_get_errorParametersCount),
};
