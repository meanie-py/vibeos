use crate::msxml3::attribute::create_attribute;
use crate::msxml3::domdoc::create_domdoc;
use crate::msxml3::domdoc::is_xpathmode;
use crate::msxml3::domdoc::set_xpathmode;
use crate::msxml3::domdoc::tagName_to_XPath;
use crate::msxml3::domdoc::xmldoc_add_orphan;
use crate::msxml3::domdoc::xmldoc_remove_orphan;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut DT_prefix: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"dt\0") };

static mut DT_nsURI: [xmlChar; 36] = unsafe {
    ::core::mem::transmute::<[u8; 36], [xmlChar; 36]>(*b"urn:schemas-microsoft-com:datatypes\0")
};

static mut domelem_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMElement_tid, NULL_tid];

static mut domelem_attr_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            domelem_get_named_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            domelem_set_named_item
                as unsafe extern "C" fn(
                    xmlNodePtr,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            domelem_remove_named_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            domelem_get_item
                as unsafe extern "C" fn(xmlNodePtr, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            domelem_get_length as unsafe extern "C" fn(xmlNodePtr, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            domelem_get_qualified_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        remove_qualified_item: Some(
            domelem_remove_qualified_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            domelem_next_node
                as unsafe extern "C" fn(xmlNodePtr, *mut LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
    }
};

static mut domelem_iface_tids: [tid_t; 2] = [IXMLDOMElement_tid, NULL_tid];

static mut domelem_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domelem_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct domelem {
    pub node: xmlnode,
    pub IXMLDOMElement_iface: IXMLDOMElement,
    pub ref_: LONG,
}


static WINAPI_DOMELEM_GET_TEXT_FILE: &[u8] =
    b"dll/win32/msxml3/element.c\0";
static WINAPI_DOMELEM_GET_TEXT_FUNC: &[u8] = b"domelem_get_text\0";
static WINAPI_DOMELEM_GET_TEXT_FMT: &[u8] = b"(%p)->(%p)\n\0";

static mut domelem_get_xml_dummy: u8 = 0;

unsafe extern "C" fn impl_from_IXMLDOMElement(iface: *mut IXMLDOMElement) -> *mut domelem {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domelem, IXMLDOMElement_iface)) as *mut domelem;
}

unsafe extern "C" fn get_element(This: *const domelem) -> xmlNodePtr {
    return (*This).node.node;
}

unsafe extern "system" fn domelem_QueryInterface(
    iface: *mut IXMLDOMElement,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMElement) != false
        || IsEqualGUID!(riid, &IID_IXMLDOMNode) != false
        || IsEqualGUID!(riid, &IID_IDispatch) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        *ppvObject = &raw mut (*This).IXMLDOMElement_iface as *mut core::ffi::c_void;
    } else if node_query_interface(&raw mut (*This).node, riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) != false {
        return node_create_supporterrorinfo(&raw const domelem_se_tids as *const tid_t, ppvObject);
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn domelem_AddRef(iface: *mut IXMLDOMElement) -> ULONG {
    let element: *mut domelem = impl_from_IXMLDOMElement(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*element).ref_)) as LONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn domelem_Release(iface: *mut IXMLDOMElement) -> ULONG {
    let mut element: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*element).ref_)) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*element).node));
        free(element as *mut core::ffi::c_void);
    }
    return ref_0;
}
unsafe extern "system" fn domelem_GetTypeInfoCount(
    mut iface: *mut IXMLDOMElement,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domelem_GetTypeInfo(
    iface: *mut IXMLDOMElement,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn domelem_GetIDsOfNames(
    iface: *mut IXMLDOMElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn domelem_Invoke(
    iface: *mut IXMLDOMElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn domelem_get_nodeName(
    iface: *mut IXMLDOMElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domelem_get_nodeValue(
    mut iface: *mut IXMLDOMElement,
    mut value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);

    if value.is_null() {
        return E_INVALIDARG;
    }

    V_VT!(value) = VT_NULL as VARTYPE;
    *V_BSTR!(value) = core::ptr::null_mut(); /* tests show that we should do this */
    return S_FALSE;
}

unsafe extern "system" fn domelem_put_nodeValue(
    mut iface: *mut IXMLDOMElement,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut value));
    return E_FAIL;
}
unsafe extern "system" fn domelem_get_nodeType(
    iface: *mut IXMLDOMElement,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNodeType);
    *domNodeType = NODE_ELEMENT;
    return S_OK;
}

unsafe extern "system" fn domelem_get_parentNode(
    iface: *mut IXMLDOMElement,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);

    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}

unsafe extern "system" fn domelem_get_childNodes(
    iface: *mut IXMLDOMElement,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, outList);
    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}
unsafe extern "system" fn domelem_get_firstChild(
    mut iface: *mut IXMLDOMElement,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_first_child(&raw mut (*This).node, domNode);
}

unsafe extern "system" fn domelem_get_lastChild(
    iface: *mut IXMLDOMElement,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_last_child(&raw mut (*This).node, domNode);
}

unsafe extern "system" fn domelem_get_previousSibling(
    iface: *mut IXMLDOMElement,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_previous_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domelem_get_nextSibling(
    iface: *mut IXMLDOMElement,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);

    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domelem_get_attributes(
    iface: *mut IXMLDOMElement,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);

    *map = create_nodemap((*This).node.node, core::ptr::addr_of!(domelem_attr_map));
    return S_OK;
}

unsafe extern "system" fn domelem_insertBefore(
    iface: *mut IXMLDOMElement,
    newNode: *mut IXMLDOMNode,
    refChild: VARIANT,
    old_node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut refChild = refChild;
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut type_: DOMNodeType = 0;
    let mut hr: HRESULT;

    if newNode.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMNode_get_nodeType(newNode, &raw mut type_);
    if hr != S_OK {
        return hr;
    }

    match type_ as u32 {
        NODE_DOCUMENT | NODE_DOCUMENT_TYPE | NODE_ENTITY | NODE_NOTATION => {
            if !old_node.is_null() {
                *old_node = core::ptr::null_mut();
            }
            return E_FAIL;
        }
        _ => {
            return node_insert_before(
                core::ptr::addr_of_mut!((*This).node),
                newNode,
                core::ptr::addr_of_mut!(refChild),
                old_node,
            );
        }
    }
}

unsafe extern "system" fn domelem_replaceChild(
    iface: *mut IXMLDOMElement,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p %p %p)\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newNode, oldNode, outOldNode);
}

unsafe extern "system" fn domelem_removeChild(
    iface: *mut IXMLDOMElement,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), child, oldChild);
}

unsafe extern "system" fn domelem_appendChild(
    mut iface: *mut IXMLDOMElement,
    mut child: *mut IXMLDOMNode,
    mut outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, outChild);
    return node_append_child(&raw mut (*This).node, child, outChild);
}

unsafe extern "system" fn domelem_hasChildNodes(
    iface: *mut IXMLDOMElement,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ret);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), ret);
}
unsafe extern "system" fn domelem_get_ownerDocument(
    mut iface: *mut IXMLDOMElement,
    mut doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}

unsafe extern "system" fn domelem_cloneNode(
    iface: *mut IXMLDOMElement,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}

unsafe extern "system" fn domelem_get_nodeTypeString(
    iface: *mut IXMLDOMElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    static elementW: [u16; 8] = [0x0065u16, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];

    return return_bstr(elementW.as_ptr(), p);
}
unsafe extern "system" fn domelem_get_text(iface: *mut IXMLDOMElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            WINAPI_DOMELEM_GET_TEXT_FILE.as_ptr() as *const core::ffi::c_char,
            WINAPI_DOMELEM_GET_TEXT_FUNC.as_ptr() as *const core::ffi::c_char,
            399 as core::ffi::c_int,
            WINAPI_DOMELEM_GET_TEXT_FMT.as_ptr() as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domelem_put_text(mut iface: *mut IXMLDOMElement, mut p: BSTR) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    return node_put_text(&raw mut (*This).node, p);
}

unsafe extern "system" fn domelem_get_specified(
    iface: *mut IXMLDOMElement,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isSpecified);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domelem_get_definition(
    iface: *mut IXMLDOMElement,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    TRACE!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "C" fn hex_to_byte(c: xmlChar) -> BYTE {
    if c as i32 <= '9' as i32 {
        return (c as i32 - '0' as i32) as BYTE;
    }
    if c as i32 <= 'F' as i32 {
        return (c as i32 - 'A' as i32 + 10) as BYTE;
    }
    return (c as i32 - 'a' as i32 + 10) as BYTE;
}

unsafe extern "C" fn base64_to_byte(mut c: xmlChar) -> BYTE {
    if c as ::core::ffi::c_int == '+' as i32 {
        return 62 as BYTE;
    }
    if c as ::core::ffi::c_int == '/' as i32 {
        return 63 as BYTE;
    }
    if c as ::core::ffi::c_int <= '9' as i32 {
        return (c as ::core::ffi::c_int - '0' as i32 + 52 as ::core::ffi::c_int) as BYTE;
    }
    if c as ::core::ffi::c_int <= 'Z' as i32 {
        return (c as ::core::ffi::c_int - 'A' as i32) as BYTE;
    }
    return (c as ::core::ffi::c_int - 'a' as i32 + 26 as ::core::ffi::c_int) as BYTE;
}

unsafe extern "C" fn variant_from_dt(dt: XDR_DT, str: *mut xmlChar, v: *mut VARIANT) -> HRESULT {
    let mut src: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut handled: BOOL = (FALSE as i32);

    VariantInit(core::ptr::addr_of_mut!(src));

    match dt as ::core::ffi::c_int {
        DT_STRING | DT_NMTOKEN | DT_NMTOKENS | DT_NUMBER | DT_URI | DT_UUID => {
            (*v).n1.n2.vt = VT_BSTR as VARTYPE;
            (*v).n1.n2.n3.bstrVal = bstr_from_xmlChar(str);

            if (*v).n1.n2.n3.bstrVal.is_null() {
                return E_OUTOFMEMORY;
            }
            handled = (TRUE as i32);
        }
        DT_DATE | DT_DATE_TZ | DT_DATETIME | DT_DATETIME_TZ | DT_TIME | DT_TIME_TZ => {
            let mut p: *mut WCHAR = core::ptr::null_mut();
            let mut e: *mut WCHAR = core::ptr::null_mut();
            let mut st: SYSTEMTIME = core::mem::zeroed();
            let mut date: DOUBLE = 0.0;

            st.wYear = 1899 as WORD;
            st.wMonth = 12 as WORD;
            st.wDay = 30 as WORD;
            st.wDayOfWeek = 0 as WORD;
            st.wHour = st.wDayOfWeek;
            st.wMinute = st.wHour;
            st.wSecond = st.wMinute;
            st.wMilliseconds = st.wSecond;

            src.n1.n2.vt = VT_BSTR as VARTYPE;
            src.n1.n2.n3.bstrVal = bstr_from_xmlChar(str);

            if src.n1.n2.n3.bstrVal.is_null() {
                return E_OUTOFMEMORY;
            }

            p = src.n1.n2.n3.bstrVal as *mut WCHAR;
            e = p.offset(SysStringLen(src.n1.n2.n3.bstrVal) as isize);

            if p.offset(4 as isize) < e && *p.offset(4 as isize) == '-' as WCHAR {
                /* parse date (yyyy-mm-dd) */
                st.wYear = wcstol(p, core::ptr::null_mut(), 10) as WORD;
                st.wMonth = wcstol(p.offset(5 as isize), core::ptr::null_mut(), 10) as WORD;
                st.wDay = wcstol(p.offset(8 as isize), core::ptr::null_mut(), 10) as WORD;
                p = p.offset(10 as isize);

                if *p == 'T' as WCHAR {
                    p = p.offset(1);
                }
            }

            if p.offset(2 as isize) < e && *p.offset(2 as isize) == ':' as WCHAR {
                /* parse time (hh:mm:ss.?) */
                st.wHour = wcstol(p, core::ptr::null_mut(), 10) as WORD;
                st.wMinute = wcstol(p.offset(3 as isize), core::ptr::null_mut(), 10) as WORD;
                st.wSecond = wcstol(p.offset(6 as isize), core::ptr::null_mut(), 10) as WORD;
                p = p.offset(8 as isize);

                if *p == '.' as WCHAR {
                    p = p.offset(1);
                    while *p >= '0' as WCHAR && *p <= '9' as WCHAR {
                        p = p.offset(1);
                    }
                }
            }

            SystemTimeToVariantTime(core::ptr::addr_of_mut!(st), core::ptr::addr_of_mut!(date));
            (*v).n1.n2.vt = VT_DATE as VARTYPE;
            (*v).n1.n2.n3.date = date as DATE;

            if *p == '+' as WCHAR {
                /* parse timezone offset (+hh:mm) */
                (*v).n1.n2.n3.date += (wcstol(p.offset(1 as isize), core::ptr::null_mut(), 10) as DOUBLE / 24 as DOUBLE
                    + wcstol(p.offset(4 as isize), core::ptr::null_mut(), 10) as DOUBLE / 1440 as DOUBLE) as DOUBLE;
            } else if *p == '-' as WCHAR {
                /* parse timezone offset (-hh:mm) */
                (*v).n1.n2.n3.date -= (wcstol(p.offset(1 as isize), core::ptr::null_mut(), 10) as DOUBLE / 24 as DOUBLE
                    + wcstol(p.offset(4 as isize), core::ptr::null_mut(), 10) as DOUBLE / 1440 as DOUBLE) as DOUBLE;
            }

            VariantClear(core::ptr::addr_of_mut!(src));
            handled = (TRUE as i32);
        }
        DT_BIN_HEX => {
            let mut sab: SAFEARRAYBOUND = core::mem::zeroed();
            let mut i: ::core::ffi::c_int;
            let mut len: ::core::ffi::c_int;

            len = xmlStrlen(str) / 2;
            sab.lLbound = 0 as LONG;
            sab.cElements = len as ULONG;

            (*v).n1.n2.vt = (VT_ARRAY | VT_UI1) as VARTYPE;
            (*v).n1.n2.n3.parray = SafeArrayCreate((VT_UI1 as u16), 1, core::ptr::addr_of_mut!(sab));

            if (*v).n1.n2.n3.parray.is_null() {
                return E_OUTOFMEMORY;
            }

            i = 0;
            while i < len {
                *((*(*v).n1.n2.n3.parray).pvData as *mut BYTE).offset(i as isize) =
                    (((hex_to_byte(*str.offset((2 * i) as isize)) as ::core::ffi::c_int)
                        << 4)
                        + hex_to_byte(*str.offset((2 * i + 1) as isize)) as ::core::ffi::c_int) as BYTE;
                i += 1;
            }
            handled = (TRUE as i32);
        }
        DT_BIN_BASE64 => {
            let mut sab_0: SAFEARRAYBOUND = core::mem::zeroed();
            let mut c1: *mut xmlChar;
            let mut c2: *mut xmlChar;
            let mut i_0: ::core::ffi::c_int;
            let mut len_0: ::core::ffi::c_int;

            /* remove all formatting chars */
            c2 = str;
            c1 = c2;
            len_0 = 0;
            while *c2 != 0 {
                if *c2 == ' ' as xmlChar
                    || *c2 == '\t' as xmlChar
                    || *c2 == '\n' as xmlChar
                    || *c2 == '\r' as xmlChar
                {
                    c2 = c2.offset(1);
                    continue;
                }
                *c1 = *c2;
                c1 = c1.offset(1);
                c2 = c2.offset(1);
                len_0 += 1;
            }

            /* skip padding */
            if *str.offset((len_0 - 2) as isize) == '=' as xmlChar {
                i_0 = 2;
            } else if *str.offset((len_0 - 1) as isize) == '=' as xmlChar {
                i_0 = 1;
            } else {
                i_0 = 0;
            }

            sab_0.lLbound = 0 as LONG;
            sab_0.cElements = (len_0 / 4 * 3 - i_0) as ULONG;

            (*v).n1.n2.vt = (VT_ARRAY | VT_UI1) as VARTYPE;
            (*v).n1.n2.n3.parray = SafeArrayCreate((VT_UI1 as u16), 1, core::ptr::addr_of_mut!(sab_0));

            if (*v).n1.n2.n3.parray.is_null() {
                return E_OUTOFMEMORY;
            }

            i_0 = 0;
            while i_0 < len_0 / 4 {
                *((*(*v).n1.n2.n3.parray).pvData as *mut BYTE).offset((3 * i_0) as isize) =
                    (((base64_to_byte(*str.offset((4 * i_0) as isize)) as ::core::ffi::c_int)
                        << 2)
                        + (base64_to_byte(*str.offset((4 * i_0 + 1) as isize)) as ::core::ffi::c_int
                            >> 4)) as BYTE;
                if ((3 * i_0 + 1) as ULONG) < sab_0.cElements {
                    *((*(*v).n1.n2.n3.parray).pvData as *mut BYTE).offset((3 * i_0 + 1) as isize) =
                        (((base64_to_byte(*str.offset((4 * i_0 + 1) as isize)) as ::core::ffi::c_int)
                            << 4)
                            + (base64_to_byte(*str.offset((4 * i_0 + 2) as isize)) as ::core::ffi::c_int
                                >> 2)) as BYTE;
                }
                if ((3 * i_0 + 2) as ULONG) < sab_0.cElements {
                    *((*(*v).n1.n2.n3.parray).pvData as *mut BYTE).offset((3 * i_0 + 2) as isize) =
                        (((base64_to_byte(*str.offset((4 * i_0 + 2) as isize)) as ::core::ffi::c_int)
                            << 6)
                            + base64_to_byte(*str.offset((4 * i_0 + 3) as isize)) as ::core::ffi::c_int) as BYTE;
                }
                i_0 += 1;
            }
            handled = (TRUE as i32);
        }
        DT_BOOLEAN => {
            (*v).n1.n2.vt = VT_BOOL as VARTYPE;
        }
        DT_FIXED_14_4 => {
            (*v).n1.n2.vt = VT_CY as VARTYPE;
        }
        DT_I1 => {
            (*v).n1.n2.vt = VT_I1 as VARTYPE;
        }
        DT_I2 => {
            (*v).n1.n2.vt = VT_I2 as VARTYPE;
        }
        DT_I4 | DT_INT => {
            (*v).n1.n2.vt = VT_I4 as VARTYPE;
        }
        DT_I8 => {
            (*v).n1.n2.vt = VT_I8 as VARTYPE;
        }
        DT_R4 => {
            (*v).n1.n2.vt = VT_R4 as VARTYPE;
        }
        DT_FLOAT | DT_R8 => {
            (*v).n1.n2.vt = VT_R8 as VARTYPE;
        }
        DT_UI1 => {
            (*v).n1.n2.vt = VT_UI1 as VARTYPE;
        }
        DT_UI2 => {
            (*v).n1.n2.vt = VT_UI2 as VARTYPE;
        }
        DT_UI4 => {
            (*v).n1.n2.vt = VT_UI4 as VARTYPE;
        }
        DT_UI8 => {
            (*v).n1.n2.vt = VT_UI8 as VARTYPE;
        }
        DT_CHAR | DT_ENTITY | DT_ENTITIES | DT_ENUMERATION | DT_ID | DT_IDREF | DT_IDREFS | DT_NOTATION => {
            FIXME!("need to handle dt:%s\n", debugstr_dt(dt));
            (*v).n1.n2.vt = VT_BSTR as VARTYPE;
            (*v).n1.n2.n3.bstrVal = bstr_from_xmlChar(str);
            if (*v).n1.n2.n3.bstrVal.is_null() {
                return E_OUTOFMEMORY;
            }
            handled = (TRUE as i32);
        }
        _ => {
            WARN!("unknown type %d\n", dt as ::core::ffi::c_int);
        }
    }

    if handled == 0 {
        src.n1.n2.vt = VT_BSTR as VARTYPE;
        src.n1.n2.n3.bstrVal = bstr_from_xmlChar(str);

        if src.n1.n2.n3.bstrVal.is_null() {
            return E_OUTOFMEMORY;
        }

        hr = VariantChangeTypeEx(
            v as *mut VARIANTARG,
            core::ptr::addr_of_mut!(src),
            MAKELCID!(MAKELANGID!(LANG_ENGLISH, SUBLANG_ENGLISH_US), SORT_DEFAULT),
            0,
            (*v).n1.n2.vt,
        );
        VariantClear(core::ptr::addr_of_mut!(src));
    }
    return hr;
}

unsafe extern "C" fn element_get_dt(node: xmlNodePtr) -> XDR_DT {
    let mut dt: XDR_DT = DT_INVALID;

    if (*node).type_ as u32 != XML_ELEMENT_NODE as u32 {
        return dt;
    }

    if !(*node).ns.is_null()
        && xmlStrEqual((*(*node).ns).href, &raw const DT_nsURI as *const xmlChar) != 0
    {
        dt = str_to_dt((*node).name, -1);
    } else {
        { BAD_CAST };
        let mut pVal: *mut xmlChar = xmlGetNsProp(
            node as *const xmlNode,
            b"dt\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            &raw const DT_nsURI as *const xmlChar,
        );
        if !pVal.is_null() {
            dt = str_to_dt(pVal, -1);
            xmlFree(pVal as *mut ::core::ffi::c_void);
        } else if !(*node).doc.is_null() {
            let mut doc: *mut IXMLDOMDocument3 =
                create_domdoc((*node).doc as xmlNodePtr) as *mut IXMLDOMDocument3;
            if !doc.is_null() {
                let mut v: VARIANT = core::mem::zeroed();
                VariantInit(&raw mut v);

                if IXMLDOMDocument3_get_schemas(doc, &raw mut v) == S_OK
                    && V_VT!(&raw mut v) == (VT_DISPATCH as u16)
                {
                    dt = SchemaCache_get_node_dt(
                        V_DISPATCH!(&raw mut v) as *mut IXMLDOMSchemaCollection2,
                        node,
                    );
                }
                VariantClear(&raw mut v);
                IXMLDOMDocument3_Release(doc);
            }
        }
    }

    return dt;
}

unsafe extern "system" fn domelem_get_nodeTypedValue(
    iface: *mut IXMLDOMElement,
    v: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut dt: XDR_DT = 0 as XDR_DT;
    let mut content: *mut xmlChar = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if v.is_null() {
        return E_INVALIDARG;
    }

    (*v).n1.n2.vt = VT_NULL as VARTYPE;

    dt = element_get_dt(get_element(This));

    if dt as ::core::ffi::c_int == DT_INVALID as ::core::ffi::c_int {
        hr = node_get_text(
            core::ptr::addr_of_mut!((*This).node),
            core::ptr::addr_of_mut!((*v).n1.n2.n3.bstrVal),
        );
        if hr >= 0 {
            (*v).n1.n2.vt = VT_BSTR as VARTYPE;
        }
        return hr;
    }

    content = xmlNodeGetContent(get_element(This));
    hr = variant_from_dt(dt, content, v);
    xmlFree(content as *mut core::ffi::c_void);

    return hr;
}

unsafe extern "C" fn encode_base64(buf: *const BYTE, len: ::core::ffi::c_int, ret: *mut BSTR) -> HRESULT {
    static b64: [u8; 65] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/\0";
    let mut d: *const BYTE = buf;
    let mut bytes: ::core::ffi::c_int = 0;
    let mut pad_bytes: ::core::ffi::c_int = 0;
    let mut div: ::core::ffi::c_int = 0;
    let mut needed: DWORD = 0;
    let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

    bytes = (len * 8 + 5) / 6;
    pad_bytes = if bytes % 4 != 0 {
        4 - (bytes % 4)
    } else {
        0
    };

    needed = (bytes + pad_bytes + 1) as DWORD;
    *ret = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), needed as UINT);
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }

    /* Three bytes of input give 4 chars of output */
    div = len / 3;

    ptr = *ret as *mut WCHAR;
    while div > 0 {
        /* first char is the first 6 bits of the first byte*/
        *ptr = b64[((*d.offset(0 as isize) as ::core::ffi::c_int)
            >> 2
            & 0x3f) as usize] as WCHAR;
        ptr = ptr.add(1);
        /* second char is the last 2 bits of the first byte and the first 4
         * bits of the second byte */
        *ptr = b64[((((*d.offset(0 as isize) as ::core::ffi::c_int)
            << 4)
            & 0x30)
            | (((*d.offset(1 as isize) as ::core::ffi::c_int)
                >> 4)
                & 0x0f)) as usize] as WCHAR;
        ptr = ptr.add(1);
        /* third char is the last 4 bits of the second byte and the first 2
         * bits of the third byte */
        *ptr = b64[((((*d.offset(1 as isize) as ::core::ffi::c_int)
            << 2)
            & 0x3c)
            | (((*d.offset(2 as isize) as ::core::ffi::c_int)
                >> 6)
                & 0x03)) as usize] as WCHAR;
        ptr = ptr.add(1);
        /* fourth char is the remaining 6 bits of the third byte */
        *ptr = b64[((*d.offset(2 as isize) as ::core::ffi::c_int)
            & 0x3f) as usize] as WCHAR;
        ptr = ptr.add(1);
        d = d.offset(3 as isize);
        div -= 1;
    }

    match pad_bytes {
        1 => {
            /* first char is the first 6 bits of the first byte*/
            *ptr = b64[((*d.offset(0 as isize) as ::core::ffi::c_int)
                >> 2
                & 0x3f) as usize] as WCHAR;
            ptr = ptr.add(1);
            /* second char is the last 2 bits of the first byte and the first 4
             * bits of the second byte */
            *ptr = b64[((((*d.offset(0 as isize) as ::core::ffi::c_int)
                << 4)
                & 0x30)
                | (((*d.offset(1 as isize) as ::core::ffi::c_int)
                    >> 4)
                    & 0x0f)) as usize] as WCHAR;
            ptr = ptr.add(1);
            /* third char is the last 4 bits of the second byte padded with
             * two zeroes */
            *ptr = b64[(((*d.offset(1 as isize) as ::core::ffi::c_int)
                << 2)
                & 0x3c) as usize] as WCHAR;
            ptr = ptr.add(1);
            /* fourth char is a = to indicate one byte of padding */
            *ptr = '=' as WCHAR;
            ptr = ptr.add(1);
        }
        2 => {
            /* first char is the first 6 bits of the first byte*/
            *ptr = b64[((*d.offset(0 as isize) as ::core::ffi::c_int)
                >> 2
                & 0x3f) as usize] as WCHAR;
            ptr = ptr.add(1);
            /* second char is the last 2 bits of the first byte padded with
             * four zeroes*/
            *ptr = b64[(((*d.offset(0 as isize) as ::core::ffi::c_int)
                << 4)
                & 0x30) as usize] as WCHAR;
            ptr = ptr.add(1);
            /* third char is = to indicate padding */
            *ptr = '=' as WCHAR;
            ptr = ptr.add(1);
            /* fourth char is = to indicate padding */
            *ptr = '=' as WCHAR;
            ptr = ptr.add(1);
        }
        _ => {}
    }

    return S_OK;
}

unsafe extern "C" fn encode_binhex(buf: *const BYTE, len: i32, ret: *mut BSTR) -> HRESULT {
    static byte_to_hex: [u8; 16] = *b"0123456789abcdef";
    let mut i: i32;

    *ret = SysAllocStringLen(
        core::ptr::null::<OLECHAR>(),
        (len * 2) as UINT,
    );
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < len {
        *(*ret).offset((2 * i) as isize) =
            byte_to_hex[(*buf.offset(i as isize) >> 4) as usize] as OLECHAR;
        *(*ret).offset((2 * i + 1) as isize) =
            byte_to_hex[(0x0f & (*buf.offset(i as isize) as i32)) as usize]
                as OLECHAR;
        i += 1;
    }

    return S_OK;
}

unsafe extern "system" fn domelem_put_nodeTypedValue(
    mut iface: *mut IXMLDOMElement,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut dt: XDR_DT;
    let mut hr: HRESULT = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut value));

    dt = element_get_dt(get_element(This));
    match dt as i32 {
        /* for untyped node coerce to BSTR and set */
        DT_INVALID | DT_INT => {
            if V_VT!(&raw mut value) as i32 != VT_BSTR {
                let mut content: VARIANT = core::mem::zeroed();
                VariantInit(&raw mut content);
                hr = VariantChangeType(
                    &raw mut content,
                    &raw mut value,
                    0 as USHORT,
                    VT_BSTR as VARTYPE,
                );
                if hr == S_OK {
                    hr = node_set_content(
                        &raw mut (*This).node,
                        V_BSTR!(&raw mut content) as LPCWSTR,
                    );
                    VariantClear(&raw mut content);
                }
            } else {
                hr = node_set_content(
                    &raw mut (*This).node,
                    V_BSTR!(&raw mut value) as LPCWSTR,
                );
            }
        }
        DT_BIN_BASE64 => {
            if V_VT!(&raw mut value) as i32 == VT_BSTR {
                hr = node_set_content(
                    &raw mut (*This).node,
                    V_BSTR!(&raw mut value) as LPCWSTR,
                );
            } else if V_VT!(&raw mut value) as i32
                == (VT_UI1 | VT_ARRAY)
            {
                let mut dim: UINT = SafeArrayGetDim(V_ARRAY!(&raw mut value));
                let mut lbound: LONG = 0;
                let mut ubound: LONG = 0;
                let mut encoded: BSTR = core::ptr::null_mut();
                let mut ptr: *mut BYTE = core::ptr::null_mut();
                let mut len: i32 = 0;

                if dim > 1 {
                    FIXME!("unexpected array dimension count %u\n", dim);
                }

                SafeArrayGetUBound(
                    V_ARRAY!(&raw mut value),
                    1 as UINT,
                    &raw mut ubound,
                );
                SafeArrayGetLBound(
                    V_ARRAY!(&raw mut value),
                    1 as UINT,
                    &raw mut lbound,
                );

                len = ((ubound - lbound + 1) as UINT)
                    .wrapping_mul(SafeArrayGetElemsize(V_ARRAY!(&raw mut value)))
                    as i32;

                hr = SafeArrayAccessData(
                    V_ARRAY!(&raw mut value),
                    &raw mut ptr as *mut core::ffi::c_void as *mut *mut core::ffi::c_void,
                );
                if hr < 0 {
                    return hr;
                }

                hr = encode_base64(ptr, len, &raw mut encoded);
                SafeArrayUnaccessData(V_ARRAY!(&raw mut value));
                if hr < 0 {
                    return hr;
                }

                hr = node_set_content(&raw mut (*This).node, encoded as LPCWSTR);
                SysFreeString(encoded);
            } else {
                FIXME!(
                    "unhandled variant type %d for dt:%s\n",
                    V_VT!(&raw mut value) as i32,
                    debugstr_dt(dt)
                );
                return E_NOTIMPL;
            }
        }
        DT_BIN_HEX => {
            if V_VT!(&raw mut value) as i32
                == (VT_UI1 | VT_ARRAY)
            {
                let mut dim: UINT = SafeArrayGetDim(V_ARRAY!(&raw mut value));
                let mut lbound: LONG = 0;
                let mut ubound: LONG = 0;
                let mut encoded: BSTR = core::ptr::null_mut();
                let mut ptr: *mut BYTE = core::ptr::null_mut();
                let mut len: i32 = 0;

                if dim > 1 {
                    FIXME!("unexpected array dimension count %u\n", dim);
                }

                SafeArrayGetUBound(
                    V_ARRAY!(&raw mut value),
                    1 as UINT,
                    &raw mut ubound,
                );
                SafeArrayGetLBound(
                    V_ARRAY!(&raw mut value),
                    1 as UINT,
                    &raw mut lbound,
                );

                len = ((ubound - lbound + 1) as UINT)
                    .wrapping_mul(SafeArrayGetElemsize(V_ARRAY!(&raw mut value)))
                    as i32;

                hr = SafeArrayAccessData(
                    V_ARRAY!(&raw mut value),
                    &raw mut ptr as *mut core::ffi::c_void as *mut *mut core::ffi::c_void,
                );
                if hr < 0 {
                    return hr;
                }

                hr = encode_binhex(ptr, len, &raw mut encoded);
                SafeArrayUnaccessData(V_ARRAY!(&raw mut value));
                if hr < 0 {
                    return hr;
                }

                hr = node_set_content(&raw mut (*This).node, encoded as LPCWSTR);
                SysFreeString(encoded);
            } else {
                FIXME!(
                    "unhandled variant type %d for dt:%s\n",
                    V_VT!(&raw mut value) as i32,
                    debugstr_dt(dt)
                );
                return E_NOTIMPL;
            }
        }
        _ => {
            FIXME!(
                "not implemented for dt:%s\n",
                debugstr_dt(dt)
            );
            return E_NOTIMPL;
        }
    }

    return hr;
}

unsafe extern "system" fn domelem_get_dataType(
    iface: *mut IXMLDOMElement,
    typename: *mut VARIANT,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut dt: XDR_DT;

    if typename.is_null() {
        return E_INVALIDARG;
    }

    dt = element_get_dt(get_element(This));
    match dt as i32 {
        DT_BIN_BASE64
        | DT_BIN_HEX
        | DT_BOOLEAN
        | DT_CHAR
        | DT_DATE
        | DT_DATE_TZ
        | DT_DATETIME
        | DT_DATETIME_TZ
        | DT_FIXED_14_4
        | DT_FLOAT
        | DT_I1
        | DT_I2
        | DT_I4
        | DT_I8
        | DT_INT
        | DT_NUMBER
        | DT_R4
        | DT_R8
        | DT_TIME
        | DT_TIME_TZ
        | DT_UI1
        | DT_UI2
        | DT_UI4
        | DT_UI8
        | DT_URI
        | DT_UUID => {
            (*typename).n1.n2.vt = VT_BSTR as VARTYPE;
            (*typename).n1.n2.n3.bstrVal = SysAllocString(dt_to_bstr(dt));

            if (*typename).n1.n2.n3.bstrVal.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        _ => {
            /* Other types (DTD equivalents) do not return anything here,
             * but the pointer part of the VARIANT is set to NULL */
            (*typename).n1.n2.vt = VT_NULL as VARTYPE;
            (*typename).n1.n2.n3.bstrVal = core::ptr::null_mut();
        }
    }
    return if (*typename).n1.n2.vt as i32 != VT_NULL {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn domelem_put_dataType(
    iface: *mut IXMLDOMElement,
    dtName: BSTR,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut hr: HRESULT = E_FAIL;
    let mut str: *mut xmlChar;
    let mut dt: XDR_DT;

    TRACE!("(%p)->(%s)\n", This, __RUSTCONV_CALL_0018_PLACEHOLDER__);

    if dtName.is_null() {
        return E_INVALIDARG;
    }

    dt = bstr_to_dt(dtName as *const OLECHAR, -1);

    str = xmlNodeGetContent(get_element(This) as *const xmlNode);
    hr = dt_validate(dt, str);
    xmlFree(str as *mut core::ffi::c_void);

    if hr == S_OK {
        match dt as i32 {
            DT_BIN_BASE64
            | DT_BIN_HEX
            | DT_BOOLEAN
            | DT_CHAR
            | DT_DATE
            | DT_DATE_TZ
            | DT_DATETIME
            | DT_DATETIME_TZ
            | DT_FIXED_14_4
            | DT_FLOAT
            | DT_I1
            | DT_I2
            | DT_I4
            | DT_I8
            | DT_INT
            | DT_NMTOKEN
            | DT_NMTOKENS
            | DT_NUMBER
            | DT_R4
            | DT_R8
            | DT_STRING
            | DT_TIME
            | DT_TIME_TZ
            | DT_UI1
            | DT_UI2
            | DT_UI4
            | DT_UI8
            | DT_URI
            | DT_UUID => {
                let mut attr: xmlAttrPtr = xmlHasNsProp(
                    get_element(This) as *const xmlNode,
                    core::ptr::addr_of!(DT_prefix) as *const xmlChar,
                    core::ptr::addr_of!(DT_nsURI) as *const xmlChar,
                );
                if !attr.is_null() {
                    attr = xmlSetNsProp(
                        get_element(This),
                        (*attr).ns as xmlNsPtr,
                        core::ptr::addr_of!(DT_prefix) as *const xmlChar,
                        dt_to_str(dt),
                    );
                    hr = S_OK;
                } else {
                    let mut ns: xmlNsPtr = xmlNewNs(
                        get_element(This),
                        core::ptr::addr_of!(DT_nsURI) as *const xmlChar,
                        core::ptr::addr_of!(DT_prefix) as *const xmlChar,
                    );
                    if !ns.is_null() {
                        attr = xmlNewNsProp(
                            get_element(This),
                            ns,
                            core::ptr::addr_of!(DT_prefix) as *const xmlChar,
                            dt_to_str(dt),
                        );
                        if !attr.is_null() {
                            xmlAddChild(
                                get_element(This),
                                attr as xmlNodePtr,
                            );
                            hr = S_OK;
                        } else {
                            ERR!("Failed to create Attribute\n");
                        }
                    } else {
                        ERR!("Failed to create Namespace\n");
                    }
                }
            }
            _ => {
                FIXME!("need to handle dt:%s\n", debugstr_dt(dt));
            }
        }
    }

    return hr;
}

unsafe extern "system" fn domelem_get_xml(iface: *mut IXMLDOMElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);

    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (TRUE) as BOOL, p);
}

unsafe extern "system" fn domelem_transformNode(
    iface: *mut IXMLDOMElement,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn domelem_selectNodes(
    iface: *mut IXMLDOMElement,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}
unsafe extern "system" fn domelem_selectSingleNode(
    mut iface: *mut IXMLDOMElement,
    mut p: BSTR,
    mut outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outNode);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn domelem_get_parsed(
    iface: *mut IXMLDOMElement,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domelem_get_namespaceURI(
    mut iface: *mut IXMLDOMElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_namespaceURI(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domelem_get_prefix(
    iface: *mut IXMLDOMElement,
    prefix: *mut BSTR,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, prefix);
    return node_get_prefix(core::ptr::addr_of_mut!((*This).node), prefix);
}

unsafe extern "system" fn domelem_get_baseName(
    iface: *mut IXMLDOMElement,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    return node_get_base_name(core::ptr::addr_of_mut!((*This).node), name);
}

unsafe extern "system" fn domelem_transformNodeToObject(
    iface: *mut IXMLDOMElement,
    domNode: *mut IXMLDOMNode,
    mut var1: VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(core::ptr::addr_of_mut!(var1)));
    return E_NOTIMPL;
}
unsafe extern "system" fn domelem_get_tagName(
    mut iface: *mut IXMLDOMElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut element: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut prefix: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut qname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }
    element = get_element(This);
    if element.is_null() {
        return E_FAIL;
    }
    prefix = if !(*element).ns.is_null() {
        (*(*element).ns).prefix
    } else {
        ::core::ptr::null::<xmlChar>()
    };
    qname = xmlBuildQName(
        (*element).name,
        prefix,
        ::core::ptr::null_mut::<xmlChar>(),
        0,
    );
    *p = bstr_from_xmlChar(qname);
    if qname != (*element).name as *mut xmlChar {
        xmlFree(qname as *mut ::core::ffi::c_void);
    }
    return if !(*p).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}
unsafe extern "system" fn domelem_getAttribute(
    mut iface: *mut IXMLDOMElement,
    mut name: BSTR,
    mut value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut element: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut xml_name: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut xml_value: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut local: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut hr: HRESULT = S_FALSE;
    let mut ns: xmlNsPtr = core::ptr::null_mut::<xmlNs>();
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(name as *const WCHAR), value);
    if value.is_null() || name.is_null() {
        return E_INVALIDARG;
    }
    element = get_element(This);
    if element.is_null() {
        return E_FAIL;
    }
    (*value).n1.n2.n3.bstrVal = core::ptr::null_mut::<OLECHAR>();
    (*value).n1.n2.vt = VT_NULL as VARTYPE;
    xml_name = xmlchar_from_wchar(name as *const WCHAR);
    if xmlValidateNameValue(xml_name) == 0 {
        hr = E_FAIL;
    } else {
        local = xmlSplitQName2(xml_name, core::ptr::addr_of_mut!(prefix));
        if !local.is_null() {
            let _fact5 = BAD_CAST;
            if xmlStrEqual(prefix, b"xmlns\0".as_ptr() as *const xmlChar) != 0 {
                ns = xmlSearchNs((*element).doc as xmlDocPtr, element, local);
                if !ns.is_null() {
                    xml_value = xmlStrdup((*ns).href);
                }
            } else {
                ns = xmlSearchNs((*element).doc as xmlDocPtr, element, prefix);
                if !ns.is_null() {
                    xml_value = xmlGetNsProp(element as *const xmlNode, local, (*ns).href);
                }
            }
            xmlFree(prefix as *mut core::ffi::c_void);
            xmlFree(local as *mut core::ffi::c_void);
        } else {
            xml_value = xmlGetNsProp(
                element as *const xmlNode,
                xml_name,
                core::ptr::null::<xmlChar>(),
            );
        }
    }
    free(xml_name as *mut core::ffi::c_void);
    if !xml_value.is_null() {
        (*value).n1.n2.vt = VT_BSTR as VARTYPE;
        (*value).n1.n2.n3.bstrVal = bstr_from_xmlChar(xml_value);
        xmlFree(xml_value as *mut core::ffi::c_void);
        hr = S_OK;
    }
    return hr;
}
unsafe extern "system" fn domelem_setAttribute(
    mut iface: *mut IXMLDOMElement,
    mut name: BSTR,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut xml_name: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut xml_value: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut local: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut element: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut hr: HRESULT = S_OK;
    WINE_TRACE!("(%p)->(%s %s)\n", This, debugstr_w(name as *const WCHAR), debugstr_variant(&raw mut value));
    element = get_element(This);
    if element.is_null() {
        return E_FAIL;
    }
    if V_VT!(&raw mut value) as ::core::ffi::c_int != VT_BSTR as ::core::ffi::c_int {
        let mut var: VARIANT = tagVARIANT {
            n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                    vt: 0,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
                },
            },
        };
        VariantInit(&raw mut var);
        hr = VariantChangeType(
            &raw mut var,
            &raw mut value,
            0 as USHORT,
            VT_BSTR as VARTYPE,
        );
        if hr != S_OK {
            WINE_FIXME!("VariantChangeType failed\n");
            return hr;
        }
        xml_value = xmlchar_from_wchar(V_BSTR!(&raw mut var) as *const WCHAR);
        VariantClear(&raw mut var);
    } else {
        xml_value = xmlchar_from_wchar(V_BSTR!(&raw mut value) as *const WCHAR);
    }
    xml_name = xmlchar_from_wchar(name as *const WCHAR);
    local = xmlSplitQName2(xml_name, &raw mut prefix);
    if !local.is_null() {
        static mut xmlnsA: *const xmlChar =
            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
        let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        if xmlStrEqual(prefix, xmlnsA) != 0 {
            ns = xmlSearchNs((*element).doc as xmlDocPtr, element, local);
        }
        xmlFree(prefix as *mut ::core::ffi::c_void);
        xmlFree(local as *mut ::core::ffi::c_void);
        if !ns.is_null() {
            let mut cmp: ::core::ffi::c_int = xmlStrEqual((*ns).href, xml_value);
            free(xml_value as *mut ::core::ffi::c_void);
            free(xml_name as *mut ::core::ffi::c_void);
            return if cmp != 0 {
                S_OK
            } else {
                E_INVALIDARG
            };
        }
    }
    if xmlSetNsProp(
        element,
        ::core::ptr::null_mut::<xmlNs>(),
        xml_name,
        xml_value,
    )
    .is_null()
    {
        hr = E_FAIL;
    }
    free(xml_value as *mut ::core::ffi::c_void);
    free(xml_name as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn domelem_removeAttribute(
    iface: *mut IXMLDOMElement,
    p: BSTR,
) -> HRESULT {
    let This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut attr: *mut IXMLDOMNamedNodeMap = core::ptr::null_mut::<IXMLDOMNamedNodeMap>();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));

    hr = IXMLDOMElement_get_attributes(iface, core::ptr::addr_of_mut!(attr));
    if hr != S_OK {
        return hr;
    }

    hr = IXMLDOMNamedNodeMap_removeNamedItem(attr, p, core::ptr::null_mut::<*mut IXMLDOMNode>());
    IXMLDOMNamedNodeMap_Release(attr);

    return hr;
}

unsafe extern "system" fn domelem_getAttributeNode(
    iface: *mut IXMLDOMElement,
    p: BSTR,
    attributeNode: *mut *mut IXMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut local: *mut xmlChar = core::ptr::null_mut();
    let mut prefix: *mut xmlChar = core::ptr::null_mut();
    let mut nameA: *mut xmlChar = core::ptr::null_mut();
    let mut hr: HRESULT = S_FALSE;
    let mut element: xmlNodePtr = core::ptr::null_mut();
    let mut attr: xmlAttrPtr = core::ptr::null_mut();

    element = get_element(This);
    if element.is_null() {
        return E_FAIL;
    }

    if !attributeNode.is_null() {
        *attributeNode = core::ptr::null_mut();
    }

    nameA = xmlchar_from_wchar(p);
    if xmlValidateNameValue(nameA) == 0 {
        free(nameA as *mut core::ffi::c_void);
        return E_FAIL;
    }

    if attributeNode.is_null() {
        free(nameA as *mut core::ffi::c_void);
        return S_FALSE;
    }

    *attributeNode = core::ptr::null_mut();

    local = xmlSplitQName2(nameA, core::ptr::addr_of_mut!(prefix));

    if !local.is_null() {
        /* try to get namespace for supplied qualified name */
        let ns: xmlNsPtr = xmlSearchNs((*element).doc, element, prefix);
        xmlFree(prefix as *mut core::ffi::c_void);

        attr = xmlHasNsProp(
            element as *const xmlNode,
            local,
            if !ns.is_null() {
                (*ns).href
            } else {
                core::ptr::null::<xmlChar>()
            },
        );
        xmlFree(local as *mut core::ffi::c_void);
    } else {
        attr = xmlHasProp(element as *const xmlNode, nameA);
        /* attribute has attached namespace and we requested non-qualified
           name - it's a failure case */
        if !attr.is_null() && !(*attr).ns.is_null() {
            attr = core::ptr::null_mut();
        }
    }

    free(nameA as *mut core::ffi::c_void);

    if !attr.is_null() {
        let unk: *mut IUnknown = create_attribute(attr as xmlNodePtr, (FALSE) as BOOL);
        hr = IUnknown_QueryInterface(
            unk,
            core::ptr::addr_of!(IID_IXMLDOMAttribute),
            attributeNode as *mut *mut core::ffi::c_void,
        );
        IUnknown_Release(unk);
    }

    return hr;
}

unsafe extern "system" fn domelem_setAttributeNode(
    iface: *mut IXMLDOMElement,
    attribute: *mut IXMLDOMAttribute,
    old: *mut *mut IXMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    static mut xmlnsW: [WCHAR; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
    let mut name: *mut xmlChar;
    let mut value: *mut xmlChar;
    let mut nameW: BSTR = core::ptr::null_mut();
    let mut prefix: BSTR = core::ptr::null_mut();
    let mut attr_node: *mut xmlnode;
    let mut attr: xmlAttrPtr;
    let mut valueW: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if attribute.is_null() {
        return E_INVALIDARG;
    }

    attr_node = get_node_obj(attribute as *mut IXMLDOMNode);
    if attr_node.is_null() {
        return E_FAIL;
    }

    if !(*attr_node).parent.is_null() {
        WARN!("attempt to add already used attribute\n");
        return E_FAIL;
    }

    hr = IXMLDOMAttribute_get_nodeName(attribute, core::ptr::addr_of_mut!(nameW));
    if hr != S_OK {
        return hr;
    }

    /* adding xmlns attribute doesn't change a tree or existing namespace definition */
    if wcscmp(
        nameW as *const wchar_t,
        core::ptr::addr_of!(xmlnsW) as *const wchar_t,
    ) == 0
    {
        SysFreeString(nameW);
        return DISP_E_UNKNOWNNAME;
    }

    hr = IXMLDOMAttribute_get_nodeValue(attribute, core::ptr::addr_of_mut!(valueW));
    if hr != S_OK {
        SysFreeString(nameW);
        return hr;
    }

    if !old.is_null() {
        *old = core::ptr::null_mut();
    }

    hr = IXMLDOMAttribute_get_prefix(attribute, core::ptr::addr_of_mut!(prefix));
    if hr == S_OK {
        SysFreeString(prefix);
    }

    name = xmlchar_from_wchar(nameW as *const WCHAR);
    value = xmlchar_from_wchar(V_BSTR!(core::ptr::addr_of_mut!(valueW)) as *const WCHAR);

    if name.is_null() || value.is_null() {
        SysFreeString(nameW);
        VariantClear(core::ptr::addr_of_mut!(valueW));
        free(name as *mut core::ffi::c_void);
        free(value as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    attr = xmlSetNsProp(
        get_element(This),
        core::ptr::null_mut(),
        name,
        value,
    );
    if !attr.is_null() {
        (*attr_node).parent = iface as *mut IXMLDOMNode;
    }

    SysFreeString(nameW);
    VariantClear(core::ptr::addr_of_mut!(valueW));
    free(name as *mut core::ffi::c_void);
    free(value as *mut core::ffi::c_void);

    if !attr.is_null() {
        S_OK
    } else {
        E_FAIL
    }
}

unsafe extern "system" fn domelem_removeAttributeNode(
    mut iface: *mut IXMLDOMElement,
    mut domAttribute: *mut IXMLDOMAttribute,
    mut attributeNode: *mut *mut IXMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, domAttribute, attributeNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domelem_getElementsByTagName(
    iface: *mut IXMLDOMElement,
    tagName: BSTR,
    resultList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    let mut query: *mut xmlChar = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut XPath: BOOL;

    if tagName.is_null() || resultList.is_null() {
        return E_INVALIDARG;
    }

    XPath = is_xpathmode((*get_element(This)).doc as xmlDocPtr);
    set_xpathmode((*get_element(This)).doc as xmlDocPtr, (TRUE) as BOOL);
    query = tagName_to_XPath(tagName);
    hr = create_selection(get_element(This), query, resultList);
    xmlFree(query as *mut ::core::ffi::c_void);
    set_xpathmode((*get_element(This)).doc as xmlDocPtr, XPath);

    return hr;
}

unsafe extern "system" fn domelem_normalize(iface: *mut IXMLDOMElement) -> HRESULT {
    let mut This: *mut domelem = impl_from_IXMLDOMElement(iface);
    DPRINT1!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn domelem_get_qualified_item(
    node: xmlNodePtr,
    mut name: BSTR,
    mut uri: BSTR,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut nameA: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut href: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    WINE_TRACE!("(%p)->(%s %s %p)\n", node, debugstr_w(name as *const WCHAR), debugstr_w(uri as *const WCHAR), item);
    if name.is_null() || item.is_null() {
        return E_INVALIDARG;
    }
    if !uri.is_null() && *uri as ::core::ffi::c_int != 0 {
        href = xmlchar_from_wchar(uri as *const WCHAR);
        if href.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        href = ::core::ptr::null_mut::<xmlChar>();
    }
    nameA = xmlchar_from_wchar(name as *const WCHAR);
    if nameA.is_null() {
        free(href as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    attr = xmlHasNsProp(node as *const xmlNode, nameA, href);
    free(nameA as *mut ::core::ffi::c_void);
    free(href as *mut ::core::ffi::c_void);
    if attr.is_null() {
        *item = ::core::ptr::null_mut::<IXMLDOMNode>();
        return S_FALSE;
    }
    *item = create_node(attr as xmlNodePtr);
    return S_OK;
}

unsafe extern "C" fn domelem_get_named_item(
    node: xmlNodePtr,
    mut name: BSTR,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut nameA: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut local: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut uriW: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut localW: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ns: xmlNsPtr = core::ptr::null_mut::<xmlNs>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", node, debugstr_w(name as *const WCHAR), item);
    nameA = xmlchar_from_wchar(name as *const WCHAR);
    local = xmlSplitQName2(nameA, core::ptr::addr_of_mut!(prefix));
    free(nameA as *mut ::core::ffi::c_void);

    if local.is_null() {
        return domelem_get_qualified_item(node, name, core::ptr::null_mut::<OLECHAR>(), item);
    }

    /* try to get namespace uri for supplied qualified name */
    ns = xmlSearchNs((*node).doc as xmlDocPtr, node, prefix);

    xmlFree(prefix as *mut ::core::ffi::c_void);

    if ns.is_null() {
        xmlFree(local as *mut ::core::ffi::c_void);
        if !item.is_null() {
            *item = core::ptr::null_mut::<IXMLDOMNode>();
        }
        return if !item.is_null() {
            S_FALSE
        } else {
            E_INVALIDARG
        };
    }

    uriW = bstr_from_xmlChar((*ns).href);
    localW = bstr_from_xmlChar(local);
    xmlFree(local as *mut ::core::ffi::c_void);

    WINE_TRACE!("got qualified node %s, uri=%s\n", debugstr_w(localW as *const WCHAR), debugstr_w(uriW as *const WCHAR));

    hr = domelem_get_qualified_item(node, localW, uriW, item);

    SysFreeString(localW);
    SysFreeString(uriW);

    return hr;
}

unsafe extern "C" fn domelem_set_named_item(
    mut node: xmlNodePtr,
    mut newItem: *mut IXMLDOMNode,
    mut namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut nodeNew: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ThisNew: *mut xmlnode = ::core::ptr::null_mut::<xmlnode>();
    TRACE!("(%p)->(%p %p)\n", node, newItem, namedItem);
    if newItem.is_null() {
        return E_INVALIDARG;
    }
    if !namedItem.is_null() {
        *namedItem = ::core::ptr::null_mut::<IXMLDOMNode>();
    }
    ThisNew = get_node_obj(newItem);
    if ThisNew.is_null() {
        return E_FAIL;
    }
    if (*(*ThisNew).node).type_ != XML_ATTRIBUTE_NODE {
        return E_FAIL;
    }
    if (*(*ThisNew).node).parent.is_null() {
        if xmldoc_remove_orphan((*(*ThisNew).node).doc as xmlDocPtr, (*ThisNew).node)
            != S_OK
        {
            WARN!(
                "%p is not an orphan of %p\n",
                (*ThisNew).node,
                (*(*ThisNew).node).doc
            );
        }
    }
    nodeNew = xmlAddChild(node, (*ThisNew).node);
    if !namedItem.is_null() {
        *namedItem = create_node(nodeNew);
    }
    return S_OK;
}

unsafe extern "C" fn domelem_remove_qualified_item(
    mut node: xmlNodePtr,
    mut name: BSTR,
    mut uri: BSTR,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut nameA: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut href: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    WINE_TRACE!("(%p)->(%s %s %p)\n", node, debugstr_w(name as *const WCHAR), debugstr_w(uri as *const WCHAR), item);
    if name.is_null() {
        return E_INVALIDARG;
    }
    if !uri.is_null() && *uri as ::core::ffi::c_int != 0 {
        href = xmlchar_from_wchar(uri as *const WCHAR);
        if href.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        href = ::core::ptr::null_mut::<xmlChar>();
    }
    nameA = xmlchar_from_wchar(name as *const WCHAR);
    if nameA.is_null() {
        free(href as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    attr = xmlHasNsProp(node as *const xmlNode, nameA, href);
    free(nameA as *mut ::core::ffi::c_void);
    free(href as *mut ::core::ffi::c_void);
    if attr.is_null() {
        if !item.is_null() {
            *item = ::core::ptr::null_mut::<IXMLDOMNode>();
        }
        return S_FALSE;
    }
    if !item.is_null() {
        xmlUnlinkNode(attr as xmlNodePtr);
        xmldoc_add_orphan((*attr).doc as xmlDocPtr, attr as xmlNodePtr);
        *item = create_node(attr as xmlNodePtr);
    } else if xmlRemoveProp(attr) == -1 {
        WINE_ERR!("xmlRemoveProp failed\n");
        ERR!("xmlRemoveProp failed\n");
    }
    return S_OK;
}

unsafe extern "C" fn domelem_remove_named_item(
    mut node: xmlNodePtr,
    mut name: BSTR,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut nameA: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut local: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut uriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut localW: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", node, debugstr_w(name as *const WCHAR), item);
    nameA = xmlchar_from_wchar(name as *const WCHAR);
    local = xmlSplitQName2(nameA, &raw mut prefix);
    free(nameA as *mut ::core::ffi::c_void);
    if local.is_null() {
        return domelem_remove_qualified_item(node, name, ::core::ptr::null_mut::<OLECHAR>(), item);
    }
    ns = xmlSearchNs((*node).doc as xmlDocPtr, node, prefix);
    xmlFree(prefix as *mut ::core::ffi::c_void);
    if ns.is_null() {
        xmlFree(local as *mut ::core::ffi::c_void);
        if !item.is_null() {
            *item = ::core::ptr::null_mut::<IXMLDOMNode>();
        }
        return if !item.is_null() {
            S_FALSE
        } else {
            E_INVALIDARG
        };
    }
    uriW = bstr_from_xmlChar((*ns).href);
    localW = bstr_from_xmlChar(local);
    xmlFree(local as *mut ::core::ffi::c_void);
    WINE_TRACE!("removing qualified node %s, uri=%s\n", debugstr_w(localW as *const WCHAR), debugstr_w(uriW as *const WCHAR));
    hr = domelem_remove_qualified_item(node, localW, uriW, item);
    SysFreeString(localW);
    SysFreeString(uriW);
    return hr;
}

unsafe extern "C" fn domelem_get_item(
    node: xmlNodePtr,
    mut index: LONG,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut xmlns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut curr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut attrIndex: LONG = 0;
    let mut unk: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;
    *item = ::core::ptr::null_mut::<IXMLDOMNode>();
    if index < 0 as LONG {
        return S_FALSE as HRESULT;
    }
    attrIndex = 0 as LONG;
    curr = (*node).properties as xmlAttrPtr;
    if !curr.is_null() {
        while attrIndex < index && !(*curr).next.is_null() {
            curr = (*curr).next as xmlAttrPtr;
            attrIndex += 1;
        }
        if attrIndex == index {
            *item = create_node(curr as xmlNodePtr) as *mut IXMLDOMNode;
            return S_OK as HRESULT;
        }
    }
    if (*node).nsDef.is_null() {
        return S_FALSE as HRESULT;
    }
    ns = (*node).nsDef as xmlNsPtr;
    while attrIndex < index {
        attrIndex += 1;
        if (*ns).next.is_null() {
            break;
        }
        ns = (*ns).next as xmlNsPtr;
    }
    if attrIndex < index {
        return S_FALSE as HRESULT;
    }
    if (*ns).prefix.is_null() {
        xmlns = ::core::ptr::null_mut::<xmlNs>();
        let _ = BAD_CAST;
        curr = xmlNewProp(
            ::core::ptr::null_mut::<xmlNode>(),
            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            (*ns).href,
        );
    } else {
        let _ = BAD_CAST;
        let _ = BAD_CAST;
        xmlns = xmlNewNs(
            ::core::ptr::null_mut::<xmlNode>(),
            b"http://www.w3.org/2000/xmlns/\0" as *const u8 as *const ::core::ffi::c_char
                as *mut xmlChar,
            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        );
        if xmlns.is_null() {
            return E_OUTOFMEMORY as HRESULT;
        }
        curr = xmlNewNsProp(
            ::core::ptr::null_mut::<xmlNode>(),
            xmlns,
            (*ns).prefix,
            (*ns).href,
        );
    }
    if curr.is_null() {
        xmlFreeNs(xmlns);
        return E_OUTOFMEMORY as HRESULT;
    }
    (*curr).doc = (*node).doc;
    unk = create_attribute(curr as xmlNodePtr, TRUE as LONG);
    if unk.is_null() {
        xmlFreeNs(xmlns);
        xmlFreeProp(curr);
        return E_OUTOFMEMORY as HRESULT;
    }
    hr = IUnknown_QueryInterface(
        unk,
        &raw const IID_IXMLDOMNode,
        item as *mut *mut ::core::ffi::c_void,
    );
    IUnknown_Release(unk);
    return hr;
}

unsafe extern "C" fn domelem_get_length(node: xmlNodePtr, length: *mut LONG) -> HRESULT {
    let mut curr: xmlAttrPtr = core::ptr::null_mut::<xmlAttr>();
    let mut attrCount: LONG;
    let mut ns: xmlNsPtr = core::ptr::null_mut::<xmlNs>();

    if length.is_null() {
        return E_INVALIDARG;
    }

    attrCount = 0;
    curr = (*node).properties as xmlAttrPtr;
    while !curr.is_null() {
        attrCount += 1;
        curr = (*curr).next as xmlAttrPtr;
    }

    ns = (*node).nsDef as xmlNsPtr;
    while !ns.is_null() {
        attrCount += 1;
        ns = (*ns).next as xmlNsPtr;
    }
    *length = attrCount;

    return S_OK;
}

unsafe extern "C" fn domelem_next_node(
    node: xmlNodePtr,
    mut iter: *mut LONG,
    mut nextNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut curr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut i: LONG = 0 as LONG;
    WINE_TRACE!("%p, %ld, %p.\n", node, *iter, nextNode);
    *nextNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    curr = (*node).properties as xmlAttrPtr;
    if curr.is_null() {
        return S_FALSE as HRESULT;
    }
    i = 0 as LONG;
    while i < *iter {
        if (*curr).next.is_null() {
            return S_FALSE as HRESULT;
        } else {
            curr = (*curr).next as xmlAttrPtr;
        }
        i += 1;
    }
    *iter += 1;
    *nextNode = create_node(curr as xmlNodePtr);
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn create_element(element: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut domelem = core::ptr::null_mut();
    This = malloc(core::mem::size_of::<domelem>() as size_t) as *mut domelem;
    if This.is_null() {
        return core::ptr::null_mut();
    }
    (*This).IXMLDOMElement_iface.lpVtbl = core::ptr::addr_of!(domelem_vtbl) as *const IXMLDOMElementVtbl;
    (*This).ref_ = 1 as LONG;
    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        element,
        core::ptr::addr_of_mut!((*This).IXMLDOMElement_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(domelem_dispex),
    );
    return core::ptr::addr_of_mut!((*This).IXMLDOMElement_iface) as *mut IUnknown;
}

// COM vtable tables — generated from element.c by vtbl_gen.py
/// element.c:1531 `static const IXMLDOMElementVtbl domelem_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domelem_vtbl: IXMLDOMElementVtbl = IXMLDOMElementVtbl {
    QueryInterface: Some(domelem_QueryInterface),
    AddRef: Some(domelem_AddRef),
    Release: Some(domelem_Release),
    GetTypeInfoCount: Some(domelem_GetTypeInfoCount),
    GetTypeInfo: Some(domelem_GetTypeInfo),
    GetIDsOfNames: Some(domelem_GetIDsOfNames),
    Invoke: Some(domelem_Invoke),
    get_nodeName: Some(domelem_get_nodeName),
    get_nodeValue: Some(domelem_get_nodeValue),
    put_nodeValue: Some(domelem_put_nodeValue),
    get_nodeType: Some(domelem_get_nodeType),
    get_parentNode: Some(domelem_get_parentNode),
    get_childNodes: Some(domelem_get_childNodes),
    get_firstChild: Some(domelem_get_firstChild),
    get_lastChild: Some(domelem_get_lastChild),
    get_previousSibling: Some(domelem_get_previousSibling),
    get_nextSibling: Some(domelem_get_nextSibling),
    get_attributes: Some(domelem_get_attributes),
    insertBefore: Some(domelem_insertBefore),
    replaceChild: Some(domelem_replaceChild),
    removeChild: Some(domelem_removeChild),
    appendChild: Some(domelem_appendChild),
    hasChildNodes: Some(domelem_hasChildNodes),
    get_ownerDocument: Some(domelem_get_ownerDocument),
    cloneNode: Some(domelem_cloneNode),
    get_nodeTypeString: Some(domelem_get_nodeTypeString),
    get_text: Some(domelem_get_text),
    put_text: Some(domelem_put_text),
    get_specified: Some(domelem_get_specified),
    get_definition: Some(domelem_get_definition),
    get_nodeTypedValue: Some(domelem_get_nodeTypedValue),
    put_nodeTypedValue: Some(domelem_put_nodeTypedValue),
    get_dataType: Some(domelem_get_dataType),
    put_dataType: Some(domelem_put_dataType),
    get_xml: Some(domelem_get_xml),
    transformNode: Some(domelem_transformNode),
    selectNodes: Some(domelem_selectNodes),
    selectSingleNode: Some(domelem_selectSingleNode),
    get_parsed: Some(domelem_get_parsed),
    get_namespaceURI: Some(domelem_get_namespaceURI),
    get_prefix: Some(domelem_get_prefix),
    get_baseName: Some(domelem_get_baseName),
    transformNodeToObject: Some(domelem_transformNodeToObject),
    get_tagName: Some(domelem_get_tagName),
    getAttribute: Some(domelem_getAttribute),
    setAttribute: Some(domelem_setAttribute),
    removeAttribute: Some(domelem_removeAttribute),
    getAttributeNode: Some(domelem_getAttributeNode),
    setAttributeNode: Some(domelem_setAttributeNode),
    removeAttributeNode: Some(domelem_removeAttributeNode),
    getElementsByTagName: Some(domelem_getElementsByTagName),
    normalize: Some(domelem_normalize),
};
