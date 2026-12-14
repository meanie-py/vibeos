use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::domdoc::dom_document_create;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut xsltemplate_iface_tids: [tid_t; 2] = [IXSLTemplate_tid, NULL_tid];

static mut xsltemplate_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXSLTemplate_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const xsltemplate_iface_tids as *const tid_t,
    }
};

static mut xslprocessor_iface_tids: [tid_t; 2] = [IXSLProcessor_tid, NULL_tid];

static mut xslprocessor_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXSLProcessor_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const xslprocessor_iface_tids as *const tid_t,
    }
};

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xsltemplate {
    pub dispex: DispatchEx,
    pub IXSLTemplate_iface: IXSLTemplate,
    pub ref_: LONG,
    pub node: *mut IXMLDOMNode,
}
#[allow(non_camel_case_types)]
pub type Pxsltemplate = *mut xsltemplate;

pub const PROCESSOR_OUTPUT_NOT_SET: i32 = 0;
pub const PROCESSOR_OUTPUT_STREAM: i32 = 1; // IStream or ISequentialStream
pub const PROCESSOR_OUTPUT_PERSISTSTREAM: i32 = 2; // IPersistStream or IPersistStreamInit
pub const PROCESSOR_OUTPUT_RESPONSE: i32 = 3; // IResponse
#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub union xslprocessor_output_object {
    pub obj: *mut IUnknown,
    pub stream: *mut ISequentialStream,
    pub persiststream: *mut IPersistStream,
    pub response: *mut IResponse,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xslprocessor_output {
    pub object: xslprocessor_output_object,
    pub type_: output_type,
    pub output: *mut IUnknown,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xslprocessor {
    pub dispex: DispatchEx,
    pub IXSLProcessor_iface: IXSLProcessor,
    pub ref_: LONG,
    pub template: *mut xsltemplate,
    pub input: *mut IXMLDOMNode,
    pub output: xslprocessor_output,
    pub outstr: BSTR,
    pub params: xslprocessor_params,
}
#[allow(non_camel_case_types)]
pub type Pxslprocessor = *mut xslprocessor;

unsafe extern "C" fn impl_from_IXSLTemplate(mut iface: *mut IXSLTemplate) -> *mut xsltemplate {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(xsltemplate, IXSLTemplate_iface)) as *mut xsltemplate;
}

unsafe extern "C" fn impl_from_IXSLProcessor(mut iface: *mut IXSLProcessor) -> *mut xslprocessor {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(xslprocessor, IXSLProcessor_iface),
    ) as *mut xslprocessor;
}

unsafe extern "C" fn xslprocessor_par_free(params: *mut xslprocessor_params, par: *mut xslprocessor_par) {
    (*params).count = (*params).count.wrapping_sub(1);
    list_remove(core::ptr::addr_of_mut!((*par).entry));
    SysFreeString((*par).name);
    SysFreeString((*par).value);
    free(par as *mut core::ffi::c_void);
}

unsafe extern "C" fn xsltemplate_set_node(This: *mut xsltemplate, node: *mut IXMLDOMNode) {
    if !(*This).node.is_null() {
        IXMLDOMNode_Release((*This).node);
    }
    (*This).node = node;
    if !node.is_null() {
        IXMLDOMNode_AddRef(node);
    }
}

unsafe extern "system" fn xsltemplate_QueryInterface(
    iface: *mut IXSLTemplate,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut xsltemplate = impl_from_IXSLTemplate(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXSLTemplate)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn xsltemplate_AddRef(iface: *mut IXSLTemplate) -> ULONG {
    let mut This: *mut xsltemplate = impl_from_IXSLTemplate(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn xsltemplate_Release(iface: *mut IXSLTemplate) -> ULONG {
    let This: *mut xsltemplate = impl_from_IXSLTemplate(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;

    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        if !(*This).node.is_null() {
            IXMLDOMNode_Release((*This).node);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn xsltemplate_GetTypeInfoCount(iface: *mut IXSLTemplate, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut xsltemplate = impl_from_IXSLTemplate(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn xsltemplate_GetTypeInfo(
    iface: *mut IXSLTemplate,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut xsltemplate = impl_from_IXSLTemplate(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn xsltemplate_GetIDsOfNames(
    iface: *mut IXSLTemplate,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut xsltemplate = impl_from_IXSLTemplate(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn xsltemplate_Invoke(
    iface: *mut IXSLTemplate,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut xsltemplate = impl_from_IXSLTemplate(iface);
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

unsafe extern "system" fn xsltemplate_putref_stylesheet(
    iface: *mut IXSLTemplate,
    node: *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut xsltemplate = impl_from_IXSLTemplate(iface);

    if node.is_null() {
        xsltemplate_set_node(This, core::ptr::null_mut());
        return S_OK;
    }

    /* FIXME: test for document type */
    xsltemplate_set_node(This, node);

    return S_OK;
}
unsafe extern "system" fn xsltemplate_get_stylesheet(mut iface: *mut IXSLTemplate, mut node: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut template: *mut xsltemplate = impl_from_IXSLTemplate(iface);

    if node.is_null() {
        return E_INVALIDARG;
    }

    *node = (*template).node;
    if !(*node).is_null() {
        IXMLDOMNode_AddRef(*node);
    }

    return S_OK;
}

unsafe extern "system" fn xsltemplate_createProcessor(
    iface: *mut IXSLTemplate,
    processor: *mut *mut IXSLProcessor,
) -> HRESULT {
    let mut This: *mut xsltemplate = impl_from_IXSLTemplate(iface);

    TRACE!("(%p)->(%p)\n", This, processor);

    if processor.is_null() {
        return E_INVALIDARG;
    }

    return XSLProcessor_create(This, processor);
}
#[no_mangle]
pub unsafe extern "C" fn XSLTemplate_create(ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut xsltemplate;

    This = malloc(core::mem::size_of::<xsltemplate>() as usize) as *mut xsltemplate;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IXSLTemplate_iface.lpVtbl = core::ptr::addr_of!(XSLTemplateVtbl) as _;
    (*This).ref_ = 1;
    (*This).node = core::ptr::null_mut();
    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IXSLTemplate_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(xsltemplate_dispex),
    );

    *ppObj = core::ptr::addr_of_mut!((*This).IXSLTemplate_iface) as *mut core::ffi::c_void;

    return S_OK;
}

unsafe extern "system" fn xslprocessor_QueryInterface(
    iface: *mut IXSLProcessor,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);

    if IsEqualGUID!(riid, &raw const IID_IXSLProcessor) != false
        || IsEqualGUID!(riid, &raw const IID_IDispatch) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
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

    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn xslprocessor_AddRef(iface: *mut IXSLProcessor) -> ULONG {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn xslprocessor_Release(iface: *mut IXSLProcessor) -> ULONG {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        let mut par: *mut xslprocessor_par;
        let mut par2: *mut xslprocessor_par;

        if !(*This).input.is_null() {
            IXMLDOMNode_Release((*This).input);
        }
        if !(*This).output.object.obj.is_null() {
            IUnknown_Release((*This).output.object.obj);
        }
        if !(*This).output.output.is_null() {
            IUnknown_Release((*This).output.output);
        }
        SysFreeString((*This).outstr);

        par = ((*This).params.list.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(xslprocessor_par, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut xslprocessor_par;
        par2 = ((*par).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(xslprocessor_par, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut xslprocessor_par;
        while &raw mut (*par).entry != &raw mut (*This).params.list {
            xslprocessor_par_free(&raw mut (*This).params, par);
            par = par2;
            par2 = ((*par).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(xslprocessor_par, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut xslprocessor_par;
        }

        IXSLTemplate_Release(&raw mut (*(*This).template).IXSLTemplate_iface);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn xslprocessor_GetTypeInfoCount(
    iface: *mut IXSLProcessor,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn xslprocessor_GetTypeInfo(
    iface: *mut IXSLProcessor,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn xslprocessor_GetIDsOfNames(
    iface: *mut IXSLProcessor,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn xslprocessor_Invoke(
    iface: *mut IXSLProcessor,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).dispex.IDispatchEx_iface,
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

unsafe extern "system" fn xslprocessor_put_input(iface: *mut IXSLProcessor, mut input: VARIANT) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    let mut input_node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut hr: HRESULT = 0;

    /* try IXMLDOMNode directly first */
    if V_VT!(core::ptr::addr_of_mut!(input)) == (VT_UNKNOWN as u16) {
        hr = IUnknown_QueryInterface(
            V_UNKNOWN!(core::ptr::addr_of_mut!(input)),
            core::ptr::addr_of!(IID_IXMLDOMNode),
            core::ptr::addr_of_mut!(input_node) as *mut *mut core::ffi::c_void,
        );
    } else if V_VT!(core::ptr::addr_of_mut!(input)) == (VT_DISPATCH as u16) {
        hr = IDispatch_QueryInterface(
            V_DISPATCH!(core::ptr::addr_of_mut!(input)),
            core::ptr::addr_of!(IID_IXMLDOMNode),
            core::ptr::addr_of_mut!(input_node) as *mut *mut core::ffi::c_void,
        );
    } else {
        let mut doc: *mut IXMLDOMDocument = core::ptr::null_mut::<IXMLDOMDocument>();

        hr = dom_document_create(
            MSXML_DEFAULT,
            core::ptr::addr_of_mut!(doc) as *mut *mut core::ffi::c_void,
        );
        if hr == S_OK {
            let mut b: VARIANT_BOOL = 0;

            hr = IXMLDOMDocument_load(doc, input, core::ptr::addr_of_mut!(b));
            if hr == S_OK {
                hr = IXMLDOMDocument_QueryInterface(
                    doc,
                    core::ptr::addr_of!(IID_IXMLDOMNode),
                    core::ptr::addr_of_mut!(input_node) as *mut *mut core::ffi::c_void,
                );
            }
            IXMLDOMDocument_Release(doc);
        }
    }

    if hr == S_OK {
        if !(*This).input.is_null() {
            IXMLDOMNode_Release((*This).input);
        }
        (*This).input = input_node;
    }

    return hr;
}

unsafe extern "system" fn xslprocessor_get_input(iface: *mut IXSLProcessor, input: *mut VARIANT) -> HRESULT {
    let mut This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, input);
    return E_NOTIMPL;
}
unsafe extern "system" fn xslprocessor_get_ownerTemplate(mut iface: *mut IXSLProcessor, mut template: *mut *mut IXSLTemplate) -> HRESULT {
    let processor: *mut xslprocessor = impl_from_IXSLProcessor(iface);

    if template.is_null() {
        return E_INVALIDARG;
    }

    *template = &raw mut (*(*processor).template).IXSLTemplate_iface;
    IXSLTemplate_AddRef(*template);

    return S_OK;
}

unsafe extern "system" fn xslprocessor_setStartMode(
    iface: *mut IXSLProcessor,
    p: BSTR,
    uri: BSTR,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    WINE_FIXME!("(%p)->(%s %s): stub\n", This, debugstr_w(p as *const u16), debugstr_w(uri as *const u16));
    return E_NOTIMPL;
}

unsafe extern "system" fn xslprocessor_get_startMode(
    iface: *mut IXSLProcessor,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn xslprocessor_get_startModeURI(
    iface: *mut IXSLProcessor,
    uri: *mut BSTR,
) -> HRESULT {
    let mut This: *mut xslprocessor = impl_from_IXSLProcessor(iface);

    return E_NOTIMPL;
}

unsafe extern "C" fn xslprocessor_resolve_output(
    output: *mut IUnknown,
    output_type: *mut output_type,
    typed_output: *mut *mut IUnknown,
) -> HRESULT {
    let mut hr: HRESULT;

    if output.is_null() {
        *output_type = (PROCESSOR_OUTPUT_NOT_SET as u32);
        *typed_output = core::ptr::null_mut();
        return S_OK;
    }

    *output_type = (PROCESSOR_OUTPUT_STREAM as u32);
    hr = IUnknown_QueryInterface(output, &raw const IID_IStream, typed_output as *mut *mut core::ffi::c_void);
    if hr < 0 {
        hr = IUnknown_QueryInterface(output, &raw const IID_ISequentialStream, typed_output as *mut *mut core::ffi::c_void);
    }
    if hr < 0 {
        *output_type = (PROCESSOR_OUTPUT_RESPONSE as u32);
        hr = IUnknown_QueryInterface(output, &raw const IID_IResponse, typed_output as *mut *mut core::ffi::c_void);
    }
    if hr < 0 {
        *output_type = (PROCESSOR_OUTPUT_PERSISTSTREAM as u32);
        hr = IUnknown_QueryInterface(output, &raw const IID_IPersistStream, typed_output as *mut *mut core::ffi::c_void);
    }
    if hr < 0 {
        hr = IUnknown_QueryInterface(output, &raw const IID_IPersistStreamInit, typed_output as *mut *mut core::ffi::c_void);
    }
    if hr < 0 {
        *output_type = (PROCESSOR_OUTPUT_NOT_SET as u32);
        WARN!("failed to get output interface, hr %#lx.\n", hr);
    }

    hr
}
unsafe extern "system" fn xslprocessor_put_output(
    iface: *mut IXSLProcessor,
    var: VARIANT,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    let mut output_type: output_type = (PROCESSOR_OUTPUT_NOT_SET) as output_type;
    let mut output: *mut IUnknown = core::ptr::null_mut();
    let mut typed_output: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    match (V_VT!(&var)) as i32 {
        VT_EMPTY => {}
        VT_UNKNOWN | VT_DISPATCH => {
            if V_UNKNOWN!(&var).is_null() {
            } else {
                output = V_UNKNOWN!(&var);
                IUnknown_AddRef(output);

                hr = xslprocessor_resolve_output(output, &mut output_type, &mut typed_output);
            }
        }
        _ => {
            FIXME!("output type %d not handled\n", V_VT!(&var));
            hr = E_FAIL;
        }
    }

    if hr == S_OK {
        if !(*This).output.object.obj.is_null() {
            IUnknown_Release((*This).output.object.obj);
        }
        if !(*This).output.output.is_null() {
            IUnknown_Release((*This).output.output);
        }

        (*This).output.output = output;
        (*This).output.object.obj = typed_output;
        (*This).output.type_ = output_type;
    } else {
        if !output.is_null() {
            IUnknown_Release(output);
        }
    }

    hr
}
unsafe extern "system" fn xslprocessor_get_output(
    iface: *mut IXSLProcessor,
    output: *mut VARIANT,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);

    if output.is_null() { return E_INVALIDARG; }

    if !(*This).output.output.is_null() {
        V_VT!(output) = (VT_UNKNOWN as u16);
        V_UNKNOWN!(output) = (*This).output.output;
        IUnknown_AddRef((*This).output.output);
    } else if !(*This).outstr.is_null() {
        V_VT!(output) = (VT_BSTR as u16);
        V_BSTR!(output) = SysAllocString((*This).outstr);
    } else {
        V_VT!(output) = (VT_EMPTY as u16);
    }

    return S_OK;
}
unsafe extern "system" fn xslprocessor_transform(
    iface: *mut IXSLProcessor,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    let mut stream: *mut ISequentialStream = core::ptr::null_mut::<ISequentialStream>();
    let mut hr: HRESULT = 0;

    if ret.is_null() {
        return E_INVALIDARG;
    }

    /* Typed output instance is released after each transformation */
    if !(*This).output.output.is_null() && (*This).output.type_ == (PROCESSOR_OUTPUT_NOT_SET as output_type) {
        hr = xslprocessor_resolve_output(
            (*This).output.output,
            &raw mut (*This).output.type_,
            &raw mut (*This).output.object.obj,
        );
        if (hr) < 0 {
            return hr;
        }
    }

    if (*This).output.type_ == (PROCESSOR_OUTPUT_STREAM as output_type) {
        stream = (*This).output.object.stream;
        ISequentialStream_AddRef(stream);
    } else if (*This).output.type_ == (PROCESSOR_OUTPUT_PERSISTSTREAM as output_type)
        || (*This).output.type_ == (PROCESSOR_OUTPUT_RESPONSE as output_type)
    {
        hr = CreateStreamOnHGlobal(
            core::ptr::null_mut::<core::ffi::c_void>(),
            (TRUE) as BOOL,
            &raw mut stream as *mut LPSTREAM,
        );
        if hr < 0 {
            return hr;
        }
    }

    SysFreeString((*This).outstr);

    hr = node_transform_node_params(
        get_node_obj((*This).input as *mut core::ffi::c_void),
        (*(*This).template).node,
        &raw mut (*This).outstr,
        stream,
        &raw mut (*This).params,
    );
    if hr >= 0 {
        let src: *mut IStream = stream as *mut IStream;

        match ((*This).output.type_) as i32 {
            PROCESSOR_OUTPUT_PERSISTSTREAM => {
                let mut zero: LARGE_INTEGER = core::mem::zeroed();
                /* for IPersistStream* output seekable stream is used */
                zero.QuadPart = 0;
                IStream_Seek(
                    src,
                    zero,
                    STREAM_SEEK_SET,
                    core::ptr::null_mut(),
                );
                hr = IPersistStream_Load((*This).output.object.persiststream, src);
            }
            PROCESSOR_OUTPUT_RESPONSE => {
                let mut bound: SAFEARRAYBOUND = core::mem::zeroed();
                let mut array: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
                let mut hglobal: HGLOBAL = core::ptr::null_mut::<core::ffi::c_void>();
                let mut bin: VARIANT = core::mem::zeroed();
                let mut size: DWORD = 0;
                let mut dest: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();

                hr = GetHGlobalFromStream(src as LPSTREAM, &raw mut hglobal);
                if hr < 0 {
                    // break out of the case
                } else {
                    size = GlobalSize(hglobal) as DWORD;

                    bound.lLbound = 0;
                    bound.cElements = size;
                    array = SafeArrayCreate((VT_UI1 as u16), 1, &raw mut bound);
                    if !array.is_null() {
                        V_VT!(&raw mut bin) = (VT_ARRAY | VT_UI1) as u16;
                        V_ARRAY!(&raw mut bin) = array;

                        hr = SafeArrayAccessData(array, &raw mut dest);
                        if hr == S_OK {
                            let data: *mut core::ffi::c_void = GlobalLock(hglobal) as *mut core::ffi::c_void;
                            memcpy(dest, data, size as usize);
                            GlobalUnlock(hglobal);
                            SafeArrayUnaccessData(array);

                            IResponse_BinaryWrite((*This).output.object.response, bin);
                        }

                        VariantClear(&raw mut bin);
                    }
                }
            }
            _ => {}
        }
    }

    if !stream.is_null() {
        ISequentialStream_Release(stream);
    }

    /* Reset resolved typed output object. */
    if !(*This).output.object.obj.is_null() {
        IUnknown_Release((*This).output.object.obj);
    }
    (*This).output.object.obj = core::ptr::null_mut::<IUnknown>();
    (*This).output.type_ = (PROCESSOR_OUTPUT_NOT_SET as u32);

    *ret = if hr == S_OK {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return hr;
}

unsafe extern "system" fn xslprocessor_reset(iface: *mut IXSLProcessor) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn xslprocessor_get_readyState(
    iface: *mut IXSLProcessor,
    state: *mut LONG,
) -> HRESULT {
    let mut This: *mut xslprocessor = impl_from_IXSLProcessor(iface);

    FIXME!("(%p)->(%p): stub\n", This, state);
    return E_NOTIMPL;
}

unsafe extern "C" fn xslprocessor_set_parvalue(var: *const VARIANT, par: *mut xslprocessor_par) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    match (V_VT!(var)) as i32 {
        VT_BSTR => {
            (*par).value = SysAllocString(V_BSTR!(var) as *const OLECHAR);
            if (*par).value.is_null() {
                hr = E_OUTOFMEMORY;
            }
            // break;
        }
        _ => {
            FIXME!("value type %d not handled\n", V_VT!(var));
            hr = E_NOTIMPL;
        }
    }

    return hr;
}

unsafe extern "system" fn xslprocessor_addParameter(
    iface: *mut IXSLProcessor,
    p: BSTR,
    mut var: VARIANT,
    uri: BSTR,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    let mut cur: *mut xslprocessor_par = core::ptr::null_mut();
    let mut par: *mut xslprocessor_par = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        TRACE!(
            "(%p)->(%s %s %s)\n",
            This,
            debugstr_w(p as *const WCHAR),
            debugstr_variant(&raw mut var),
            debugstr_w(uri as *const WCHAR)
        );
    }

    if !uri.is_null() && *uri as i32 != 0 {
        FIXME!("namespace uri is not supported\n");
    }

    /* search for existing parameter first */
    cur = ((*This).params.list.next as *mut i8).offset(
        -(core::mem::offset_of!(xslprocessor_par, entry) as isize),
    ) as *mut xslprocessor_par;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*This).params.list) {
        if wcscmp((*cur).name as *const u16, p as *const u16) == 0 {
            par = cur;
            break;
        } else {
            cur = ((*cur).entry.next as *mut i8).offset(
                -(core::mem::offset_of!(xslprocessor_par, entry) as isize),
            ) as *mut xslprocessor_par;
        }
    }

    /* override with new value or add new parameter */
    if !par.is_null() {
        if V_VT!(&raw mut var) == (VT_NULL as u16) || V_VT!(&raw mut var) == (VT_EMPTY as u16) {
            /* remove parameter */
            xslprocessor_par_free(core::ptr::addr_of_mut!((*This).params), par);
            return S_OK;
        }
        SysFreeString((*par).value);
        (*par).value = core::ptr::null_mut();
    } else {
        /* new parameter */
        par = malloc(core::mem::size_of::<xslprocessor_par>()) as *mut xslprocessor_par;
        if par.is_null() {
            return E_OUTOFMEMORY;
        }

        (*par).name = SysAllocString(p);
        if (*par).name.is_null() {
            free(par as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        list_add_tail(
            core::ptr::addr_of_mut!((*This).params.list),
            core::ptr::addr_of_mut!((*par).entry),
        );
        (*This).params.count = (*This).params.count.wrapping_add(1);
    }

    hr = xslprocessor_set_parvalue(&raw mut var, par);
    if hr < 0 {
        xslprocessor_par_free(core::ptr::addr_of_mut!((*This).params), par);
    }

    return hr;
}

unsafe extern "system" fn xslprocessor_addObject(
    iface: *mut IXSLProcessor,
    obj: *mut IDispatch,
    uri: BSTR,
) -> HRESULT {
    let This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    WINE_FIXME!("(%p)->(%p %s): stub\n", This, obj, debugstr_w(uri as *const u16));
    return E_NOTIMPL;
}

unsafe extern "system" fn xslprocessor_get_stylesheet(
    iface: *mut IXSLProcessor,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut xslprocessor = impl_from_IXSLProcessor(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, node);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn XSLProcessor_create(template: *mut xsltemplate, ret: *mut *mut IXSLProcessor) -> HRESULT {
    let mut object: *mut xslprocessor;

    *ret = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<xslprocessor>()) as _) as *mut xslprocessor;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXSLProcessor_iface.lpVtbl = &raw const XSLProcessorVtbl as *const IXSLProcessorVtbl;
    (*object).ref_ = 1;
    (*object).output.type_ = (PROCESSOR_OUTPUT_NOT_SET as u32);
    list_init(&raw mut (*object).params.list);
    (*object).template = template;
    IXSLTemplate_AddRef(&raw mut (*template).IXSLTemplate_iface);
    init_dispex(&raw mut (*object).dispex, &raw mut (*object).IXSLProcessor_iface as *mut IUnknown, &raw mut xslprocessor_dispex);

    *ret = &raw mut (*object).IXSLProcessor_iface;

    return S_OK;
}

// COM vtable tables — generated from stylesheet.c by vtbl_gen.py
/// stylesheet.c:251 `static const IXSLTemplateVtbl XSLTemplateVtbl`  (slot order: rust:types_amd64.rs)
pub static XSLTemplateVtbl: IXSLTemplateVtbl = IXSLTemplateVtbl {
    QueryInterface: Some(xsltemplate_QueryInterface),
    AddRef: Some(xsltemplate_AddRef),
    Release: Some(xsltemplate_Release),
    GetTypeInfoCount: Some(xsltemplate_GetTypeInfoCount),
    GetTypeInfo: Some(xsltemplate_GetTypeInfo),
    GetIDsOfNames: Some(xsltemplate_GetIDsOfNames),
    Invoke: Some(xsltemplate_Invoke),
    putref_stylesheet: Some(xsltemplate_putref_stylesheet),
    get_stylesheet: Some(xsltemplate_get_stylesheet),
    createProcessor: Some(xsltemplate_createProcessor),
};

/// stylesheet.c:834 `static const IXSLProcessorVtbl XSLProcessorVtbl`  (slot order: rust:types_amd64.rs)
pub static XSLProcessorVtbl: IXSLProcessorVtbl = IXSLProcessorVtbl {
    QueryInterface: Some(xslprocessor_QueryInterface),
    AddRef: Some(xslprocessor_AddRef),
    Release: Some(xslprocessor_Release),
    GetTypeInfoCount: Some(xslprocessor_GetTypeInfoCount),
    GetTypeInfo: Some(xslprocessor_GetTypeInfo),
    GetIDsOfNames: Some(xslprocessor_GetIDsOfNames),
    Invoke: Some(xslprocessor_Invoke),
    put_input: Some(xslprocessor_put_input),
    get_input: Some(xslprocessor_get_input),
    get_ownerTemplate: Some(xslprocessor_get_ownerTemplate),
    setStartMode: Some(xslprocessor_setStartMode),
    get_startMode: Some(xslprocessor_get_startMode),
    get_startModeURI: Some(xslprocessor_get_startModeURI),
    put_output: Some(xslprocessor_put_output),
    get_output: Some(xslprocessor_get_output),
    transform: Some(xslprocessor_transform),
    reset: Some(xslprocessor_reset),
    get_readyState: Some(xslprocessor_get_readyState),
    addParameter: Some(xslprocessor_addParameter),
    addObject: Some(xslprocessor_addObject),
    get_stylesheet: Some(xslprocessor_get_stylesheet),
};
