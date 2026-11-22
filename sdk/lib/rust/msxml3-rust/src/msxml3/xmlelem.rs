use crate::msxml3::dispex::get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct _xmlelem {
    pub IXMLElement_iface: IXMLElement,
    pub ref_: LONG,
    pub node: xmlNodePtr,
    pub own: BOOL,
}
pub type xmlelem = _xmlelem;
pub type Pxmlelem = *mut xmlelem;

#[repr(C)]
pub struct _xmlelem_collection {
    pub IXMLElementCollection_iface: IXMLElementCollection,
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,
    pub length: LONG,
    pub node: xmlNodePtr,
    /* IEnumVARIANT members */
    pub current: xmlNodePtr,
}
pub type xmlelem_collection = _xmlelem_collection;
pub type Pxmlelem_collection = *mut xmlelem_collection;

static xmlelem_collection_AddRef_FILE: [u8; 0] = [];

unsafe extern "C" fn impl_from_IXMLElement(mut iface: *mut IXMLElement) -> *mut xmlelem {
    return (iface as usize)
        .wrapping_sub(core::mem::offset_of!(xmlelem, IXMLElement_iface))
        as *mut xmlelem;
}

unsafe extern "system" fn xmlelem_QueryInterface(iface: *mut IXMLElement, riid: REFIID, ppvObject: *mut LPVOID) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppvObject);
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLElement))
    {
        *ppvObject = iface as LPVOID;
    } else {
        FIXME!("interface %s not implemented\n", debugstr_guid(riid));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLElement_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn xmlelem_AddRef(iface: *mut IXMLElement) -> ULONG {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn xmlelem_Release(iface: *mut IXMLElement) -> ULONG {
    let This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut ref_: LONG;

    ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_ == 0 {
        if (*This).own != 0 {
            xmlFreeNode((*This).node);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn xmlelem_GetTypeInfoCount(iface: *mut IXMLElement, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut xmlelem = impl_from_IXMLElement(iface);

    *pctinfo = 1;

    return S_OK;
}

unsafe extern "system" fn xmlelem_GetTypeInfo(iface: *mut IXMLElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let _ = (iface, iTInfo, lcid);
    return get_typeinfo(IXMLElement_tid, ppTInfo);
}

unsafe extern "system" fn xmlelem_GetIDsOfNames(
    mut iface: *mut IXMLElement,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }
    hr = get_typeinfo(IXMLElement_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn xmlelem_Invoke(
    iface: *mut IXMLElement,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IXMLElement_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn xmlelem_get_tagName(iface: *mut IXMLElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);

    if p.is_null() {
        return E_INVALIDARG;
    }

    if *(*(*This).node).name != 0 {
        *p = bstr_from_xmlChar((*(*This).node).name);
        CharUpperBuffW(*p, SysStringLen(*p) as DWORD);
    } else {
        *p = ::core::ptr::null_mut::<OLECHAR>();
    }

    WINE_TRACE!("returning %s\n", debugstr_w(*p as *const WCHAR));

    return S_OK;
}

unsafe extern "system" fn xmlelem_put_tagName(iface: *mut IXMLElement, p: BSTR) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlelem_get_parent(iface: *mut IXMLElement, parent: *mut *mut IXMLElement) -> HRESULT {
    let This: *mut xmlelem = impl_from_IXMLElement(iface);
    if parent.is_null() {
        return E_INVALIDARG;
    }
    *parent = core::ptr::null_mut::<IXMLElement>();
    if (*(*This).node).parent.is_null() {
        return S_FALSE;
    }
    return XMLElement_create(
        (*(*This).node).parent as xmlNodePtr,
        parent as *mut LPVOID,
        (FALSE) as BOOL,
    );
}

unsafe extern "system" fn xmlelem_setAttribute(
    iface: *mut IXMLElement,
    strPropertyName: BSTR,
    mut PropertyValue: VARIANT,
) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut name: *mut xmlChar = core::ptr::null_mut();
    let mut value: *mut xmlChar = core::ptr::null_mut();
    let mut attr: xmlAttrPtr = core::ptr::null_mut();

    TRACE!(
        "(%p)->(%s %s)\n",
        This,
        debugstr_w(strPropertyName as *const WCHAR),
        debugstr_variant(core::ptr::addr_of_mut!(PropertyValue))
    );

    if strPropertyName.is_null()
        || V_VT!(core::ptr::addr_of_mut!(PropertyValue)) != (VT_BSTR as u16)
    {
        return E_INVALIDARG;
    }

    name = xmlchar_from_wchar(strPropertyName as *const WCHAR);
    value = xmlchar_from_wchar(V_BSTR!(core::ptr::addr_of_mut!(PropertyValue)) as *const WCHAR);
    attr = xmlSetProp((*This).node, name, value);

    free(name as *mut core::ffi::c_void);
    free(value as *mut core::ffi::c_void);
    return if !attr.is_null() {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn xmlelem_getAttribute(iface: *mut IXMLElement, name: BSTR, value: *mut VARIANT) -> HRESULT {
    static xmllangW: [u16; 9] = [0x0078u16, 0x006D, 0x006C, 0x003A, 0x006C, 0x0061, 0x006E, 0x0067, 0x0000];
    let This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut val: *mut xmlChar = core::ptr::null_mut();

    if value.is_null() {
        return E_INVALIDARG;
    }

    VariantInit(value);
    (*value).n1.n2.n3.bstrVal = core::ptr::null_mut();

    if name.is_null() {
        return E_INVALIDARG;
    }

    /* case for xml:lang attribute */
    if lstrcmpiW(name as LPCWSTR, core::ptr::addr_of!(xmllangW) as LPCWSTR) == 0 {
        let mut ns: xmlNsPtr;
        ns = xmlSearchNs((*(*This).node).doc as xmlDocPtr, (*This).node, b"xml\0".as_ptr() as *mut xmlChar);
        val = xmlGetNsProp((*This).node, b"lang\0".as_ptr() as *mut xmlChar, (*ns).href);
    } else {
        let mut attr: xmlAttrPtr;
        let mut xml_name: *mut xmlChar;

        xml_name = xmlchar_from_wchar(name as *const WCHAR);
        attr = (*(*This).node).properties as xmlAttrPtr;
        while !attr.is_null() {
            let mut attr_name: BSTR;

            attr_name = bstr_from_xmlChar((*attr).name);
            if lstrcmpiW(name as LPCWSTR, attr_name as LPCWSTR) == 0 {
                val = xmlNodeListGetString(
                    (*attr).doc as xmlDocPtr,
                    (*attr).children,
                    1 as ::core::ffi::c_int,
                );
                SysFreeString(attr_name);
                break;
            }

            attr = (*attr).next as xmlAttrPtr;
            SysFreeString(attr_name);
        }

        free(xml_name as *mut core::ffi::c_void);
    }

    if !val.is_null() {
        (*value).n1.n2.vt = VT_BSTR as VARTYPE;
        (*value).n1.n2.n3.bstrVal = bstr_from_xmlChar(val);
    }

    xmlFree(val as *mut core::ffi::c_void);

    if !val.is_null() { S_OK } else { S_FALSE }
}

unsafe extern "system" fn xmlelem_removeAttribute(
    iface: *mut IXMLElement,
    strPropertyName: BSTR,
) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut name: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut attr: xmlAttrPtr = core::ptr::null_mut::<xmlAttr>();
    let mut res: core::ffi::c_int = 0;
    let mut hr: HRESULT = S_FALSE;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(strPropertyName as *const WCHAR));
    if strPropertyName.is_null() {
        return E_INVALIDARG;
    }
    name = xmlchar_from_wchar(strPropertyName as *const WCHAR);
    'done: {
        attr = xmlHasProp((*This).node as *const xmlNode, name);
        if attr.is_null() {
            break 'done;
        }

        res = xmlRemoveProp(attr);

        if res == 0 {
            hr = S_OK;
        }
    }
    free(name as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn xmlelem_get_children(
    mut iface: *mut IXMLElement,
    mut p: *mut *mut IXMLElementCollection,
) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }
    return XMLElementCollection_create((*This).node, p as *mut LPVOID);
}

unsafe extern "C" fn type_libxml_to_msxml(mut type_0: xmlElementType) -> LONG {
    match type_0 {
        XML_ELEMENT_NODE => {
            return (XMLELEMTYPE_ELEMENT) as LONG;
        }
        XML_TEXT_NODE => {
            return (XMLELEMTYPE_TEXT) as LONG;
        }
        XML_COMMENT_NODE => {
            return (XMLELEMTYPE_COMMENT) as LONG;
        }
        XML_DOCUMENT_NODE => {
            return (XMLELEMTYPE_DOCUMENT) as LONG;
        }
        XML_DTD_NODE => {
            return (XMLELEMTYPE_DTD) as LONG;
        }
        XML_PI_NODE => {
            return (XMLELEMTYPE_PI) as LONG;
        }
        _ => {}
    }
    return (XMLELEMTYPE_OTHER) as LONG;
}

unsafe extern "system" fn xmlelem_get_type(iface: *mut IXMLElement, p: *mut LONG) -> HRESULT {
    let This: *mut xmlelem = impl_from_IXMLElement(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = type_libxml_to_msxml((*(*This).node).type_);
    return S_OK;
}
unsafe extern "system" fn xmlelem_get_text(mut iface: *mut IXMLElement, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut content: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }
    content = xmlNodeGetContent((*This).node as *const xmlNode);
    *p = bstr_from_xmlChar(content);
    WINE_TRACE!("returning %s\n", debugstr_w(*p as *const WCHAR));
    xmlFree(content as *mut ::core::ffi::c_void);
    return S_OK;
}

unsafe extern "system" fn xmlelem_put_text(iface: *mut IXMLElement, p: BSTR) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut content: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    /* FIXME: test which types can be used */
    if (*(*This).node).type_ as core::ffi::c_uint
        == XML_ELEMENT_NODE as core::ffi::c_uint
    {
        return E_NOTIMPL;
    }

    content = xmlchar_from_wchar(p as *const WCHAR);
    xmlNodeSetContent((*This).node, content);

    free(content as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "system" fn xmlelem_addChild(iface: *mut IXMLElement, pChildElem: *mut IXMLElement, lIndex: LONG, lreserved: LONG) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut childElem: *mut xmlelem = impl_from_IXMLElement(pChildElem);
    let mut child: xmlNodePtr = core::ptr::null_mut();
    TRACE!("%p, %p, %ld, %ld.\n", iface, pChildElem, lIndex, lreserved);
    if lIndex == 0 {
        child = xmlAddChild((*This).node, (*childElem).node);
    } else {
        child = xmlAddNextSibling((*This).node, (*(*childElem).node).last as xmlNodePtr);
    }
    /* parent is responsible for child data */
    if !child.is_null() {
        (*childElem).own = FALSE as BOOL;
    }
    return if !child.is_null() { S_OK } else { S_FALSE };
}
unsafe extern "system" fn xmlelem_removeChild(mut iface: *mut IXMLElement, mut pChildElem: *mut IXMLElement) -> HRESULT {
    let mut This: *mut xmlelem = impl_from_IXMLElement(iface);
    let mut childElem: *mut xmlelem = impl_from_IXMLElement(pChildElem);
    WINE_TRACE!("(%p)->(%p)\n", This, childElem);
    if pChildElem.is_null() {
        return E_INVALIDARG;
    }
    if (*This).node != (*(*childElem).node).parent {
        return E_INVALIDARG;
    }
    xmlUnlinkNode((*childElem).node);
    (*childElem).own = TRUE as BOOL;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn XMLElement_create(
    mut node: xmlNodePtr,
    mut ppObj: *mut LPVOID,
    mut own: BOOL,
) -> HRESULT {
    let mut elem: *mut xmlelem = core::ptr::null_mut::<xmlelem>();
    WINE_TRACE!("(%p)\n", ppObj);
    if ppObj.is_null() {
        return E_INVALIDARG;
    }
    *ppObj = core::ptr::null_mut();
    elem = malloc(core::mem::size_of::<xmlelem>() as usize) as *mut xmlelem;
    if elem.is_null() {
        return E_OUTOFMEMORY;
    }
    (*elem).IXMLElement_iface.lpVtbl = core::ptr::addr_of!(xmlelem_vtbl) as *const IXMLElementVtbl;
    (*elem).ref_ = 1 as LONG;
    (*elem).node = node;
    (*elem).own = own;
    *ppObj = core::ptr::addr_of_mut!((*elem).IXMLElement_iface) as LPVOID;
    WINE_TRACE!("returning iface %p\n", *ppObj);
    return S_OK;
}

unsafe extern "C" fn xmlelem_collection_updatelength(collection: *mut xmlelem_collection) -> LONG {
    let mut ptr: xmlNodePtr = (*(*collection).node).children as xmlNodePtr;

    (*collection).length = 0;
    while !ptr.is_null() {
        (*collection).length += 1;
        ptr = (*ptr).next as xmlNodePtr;
    }
    return (*collection).length;
}

unsafe extern "C" fn impl_from_IXMLElementCollection(
    iface: *mut IXMLElementCollection,
) -> *mut xmlelem_collection {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(xmlelem_collection, IXMLElementCollection_iface),
    ) as *mut xmlelem_collection;
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut xmlelem_collection {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(xmlelem_collection, IEnumVARIANT_iface)) as *mut xmlelem_collection;
}

unsafe extern "system" fn xmlelem_collection_QueryInterface(iface: *mut IXMLElementCollection, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppvObject);
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLElementCollection)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("interface %s not implemented\n", debugstr_guid(riid as *const _GUID));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
    IXMLElementCollection_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn xmlelem_collection_AddRef(iface: *mut IXMLElementCollection) -> ULONG {
    let mut This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    WINE_TRACE!("(%p)\n", This);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn xmlelem_collection_Release(iface: *mut IXMLElementCollection) -> ULONG {
    let This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    let mut ref_0: LONG;

    ref_0 = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn xmlelem_collection_GetTypeInfoCount(
    iface: *mut IXMLElementCollection,
    pctinfo: *mut UINT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_GetTypeInfo(
    iface: *mut IXMLElementCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_GetIDsOfNames(
    iface: *mut IXMLElementCollection,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_Invoke(
    iface: *mut IXMLElementCollection,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_put_length(
    iface: *mut IXMLElementCollection,
    v: LONG,
) -> HRESULT {
    // TRACE("%p, %ld.\n", iface, v);
    E_FAIL
}

unsafe extern "system" fn xmlelem_collection_get_length(
    mut iface: *mut IXMLElementCollection,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = xmlelem_collection_updatelength(This);
    return S_OK;
}

unsafe extern "system" fn xmlelem_collection_get__newEnum(iface: *mut IXMLElementCollection, ppUnk: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);

    if ppUnk.is_null() {
        return E_INVALIDARG;
    }

    IXMLElementCollection_AddRef(iface);
    *ppUnk = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut IUnknown;
    return S_OK;
}

unsafe extern "system" fn xmlelem_collection_item(
    iface: *mut IXMLElementCollection,
    mut var1: VARIANT,
    mut var2: VARIANT,
    ppDisp: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    let mut ptr: xmlNodePtr = (*(*This).node).children as xmlNodePtr;
    let mut index: i32 = 0;
    let mut i: i32 = 0;
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_variant(&raw mut var1), debugstr_variant(&raw mut var2), ppDisp);
    if ppDisp.is_null() {
        return E_INVALIDARG;
    }
    *ppDisp = core::ptr::null_mut::<IDispatch>();
    index = V_I4!(&raw mut var1) as i32;
    if index < 0 {
        return E_INVALIDARG;
    }
    xmlelem_collection_updatelength(This);
    if index >= (*This).length {
        return E_FAIL;
    }
    i = 0;
    while i < index {
        ptr = (*ptr).next as xmlNodePtr;
        i += 1;
    }
    return XMLElement_create(ptr, ppDisp as *mut LPVOID, (FALSE) as BOOL);
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let mut this: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != false
    {
        *ppvObj = iface as LPVOID;
        IEnumVARIANT_AddRef(iface);
        return S_OK;
    }

    *ppvObj = core::ptr::null_mut() as LPVOID;
    return E_NOINTERFACE;
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let this: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    return IXMLElementCollection_AddRef(core::ptr::addr_of_mut!((*this).IXMLElementCollection_iface));
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let this: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    return IXMLElementCollection_Release(core::ptr::addr_of_mut!((*this).IXMLElementCollection_iface));
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    rgVar: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let mut celt = celt;
    let mut rgVar = rgVar;
    let This: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    let mut hr: HRESULT;

    TRACE!("%p, %lu, %p, %p.\n", iface, celt, rgVar, fetched);

    if rgVar.is_null() {
        return E_INVALIDARG;
    }

    if !fetched.is_null() {
        *fetched = 0;
    }

    if (*This).current.is_null() {
        V_VT!(rgVar) = VT_EMPTY as VARTYPE;
        return S_FALSE;
    }

    while celt > 0 && !(*This).current.is_null() {
        V_VT!(rgVar) = VT_DISPATCH as VARTYPE;
        hr = XMLElement_create(
            (*This).current,
            V_DISPATCH!(rgVar) as *mut LPVOID,
            (FALSE) as BOOL,
        );
        if hr < 0 {
            return hr;
        }
        (*This).current = (*(*This).current).next as xmlNodePtr;
        if !fetched.is_null() {
            *fetched = (*fetched).wrapping_add(1);
        }
        rgVar = rgVar.offset(1);
        celt = celt.wrapping_sub(1);
    }
    if celt == 0 {
        return S_OK;
    }
    V_VT!(rgVar) = VT_EMPTY as VARTYPE;
    return S_FALSE;
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Skip(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
) -> HRESULT {
    // FIXME("%p, %lu: stub\n", iface, celt);
    E_NOTIMPL
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Reset(
    iface: *mut IEnumVARIANT,
) -> HRESULT {
    let mut This: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    WINE_TRACE!("(%p)\n", This);
    (*This).current = (*(*This).node).children as xmlNodePtr;
    return S_OK;
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Clone(
    iface: *mut IEnumVARIANT,
    ppEnum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut This: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    FIXME!("(%p)->(%p): stub\n", This, ppEnum);
    return E_NOTIMPL;
}

unsafe extern "C" fn XMLElementCollection_create(
    mut node: xmlNodePtr,
    mut ppObj: *mut LPVOID,
) -> HRESULT {
    let mut collection: *mut xmlelem_collection = ::core::ptr::null_mut::<xmlelem_collection>();
    WINE_TRACE!("(%p)\n", ppObj);
    *ppObj = NULL as LPVOID;
    if (*node).children.is_null() {
        return S_FALSE;
    }
    collection = malloc(::core::mem::size_of::<xmlelem_collection>() as size_t)
        as *mut xmlelem_collection;
    if collection.is_null() {
        return E_OUTOFMEMORY;
    }
    (*collection).IXMLElementCollection_iface.lpVtbl =
        &raw const xmlelem_collection_vtbl as *const IXMLElementCollectionVtbl;
    (*collection).IEnumVARIANT_iface.lpVtbl =
        &raw const xmlelem_collection_IEnumVARIANTvtbl as *const IEnumVARIANTVtbl;
    (*collection).ref_ = 1 as LONG;
    (*collection).length = 0 as LONG;
    (*collection).node = node;
    (*collection).current = (*node).children as xmlNodePtr;
    xmlelem_collection_updatelength(collection);
    *ppObj = &raw mut (*collection).IXMLElementCollection_iface as LPVOID;
    WINE_TRACE!("returning iface %p\n", *ppObj);
    return S_OK;
}

// COM vtable tables — generated from xmlelem.c by vtbl_gen.py
/// xmlelem.c:457 `static const IXMLElementVtbl xmlelem_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlelem_vtbl: IXMLElementVtbl = IXMLElementVtbl {
    QueryInterface: Some(xmlelem_QueryInterface),
    AddRef: Some(xmlelem_AddRef),
    Release: Some(xmlelem_Release),
    GetTypeInfoCount: Some(xmlelem_GetTypeInfoCount),
    GetTypeInfo: Some(xmlelem_GetTypeInfo),
    GetIDsOfNames: Some(xmlelem_GetIDsOfNames),
    Invoke: Some(xmlelem_Invoke),
    get_tagName: Some(xmlelem_get_tagName),
    put_tagName: Some(xmlelem_put_tagName),
    get_parent: Some(xmlelem_get_parent),
    setAttribute: Some(xmlelem_setAttribute),
    getAttribute: Some(xmlelem_getAttribute),
    removeAttribute: Some(xmlelem_removeAttribute),
    get_children: Some(xmlelem_get_children),
    get_type: Some(xmlelem_get_type),
    get_text: Some(xmlelem_get_text),
    put_text: Some(xmlelem_put_text),
    addChild: Some(xmlelem_addChild),
    removeChild: Some(xmlelem_removeChild),
};

/// xmlelem.c:686 `static const IXMLElementCollectionVtbl xmlelem_collection_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlelem_collection_vtbl: IXMLElementCollectionVtbl = IXMLElementCollectionVtbl {
    QueryInterface: Some(xmlelem_collection_QueryInterface),
    AddRef: Some(xmlelem_collection_AddRef),
    Release: Some(xmlelem_collection_Release),
    GetTypeInfoCount: Some(xmlelem_collection_GetTypeInfoCount),
    GetTypeInfo: Some(xmlelem_collection_GetTypeInfo),
    GetIDsOfNames: Some(xmlelem_collection_GetIDsOfNames),
    Invoke: Some(xmlelem_collection_Invoke),
    put_length: Some(xmlelem_collection_put_length),
    get_length: Some(xmlelem_collection_get_length),
    get__newEnum: Some(xmlelem_collection_get__newEnum),
    item: Some(xmlelem_collection_item),
};

/// xmlelem.c:796 `static const IEnumVARIANTVtbl xmlelem_collection_IEnumVARIANTvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlelem_collection_IEnumVARIANTvtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(xmlelem_collection_IEnumVARIANT_QueryInterface),
    AddRef: Some(xmlelem_collection_IEnumVARIANT_AddRef),
    Release: Some(xmlelem_collection_IEnumVARIANT_Release),
    Next: Some(xmlelem_collection_IEnumVARIANT_Next),
    Skip: Some(xmlelem_collection_IEnumVARIANT_Skip),
    Reset: Some(xmlelem_collection_IEnumVARIANT_Reset),
    Clone: Some(xmlelem_collection_IEnumVARIANT_Clone),
};
