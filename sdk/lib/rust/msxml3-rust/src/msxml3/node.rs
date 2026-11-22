use crate::msxml3::bsc::bind_url;
use crate::msxml3::attribute::create_attribute;
use crate::msxml3::cdata::create_cdata;
use crate::msxml3::comment::create_comment;
use crate::msxml3::entityref::create_doc_entity_ref;
use crate::msxml3::docfrag::create_doc_fragment;
use crate::msxml3::doctype::create_doc_type;
use crate::msxml3::domdoc::create_domdoc;
use crate::msxml3::element::create_element;
use crate::msxml3::bsc::detach_bsc;
use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::domdoc::get_domdoc_from_xmldoc;
use crate::msxml3::dispex::get_riid_from_tid;
use crate::msxml3::dispex::get_typeinfo;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::domdoc::is_preserving_whitespace;
use crate::msxml3::mxnamespace::ns;
use crate::msxml3::domdoc::xmldoc_add_orphan;
use crate::msxml3::domdoc::xmldoc_add_ref;
use crate::msxml3::domdoc::xmldoc_add_refs;
use crate::msxml3::domdoc::xmldoc_link_xmldecl;
use crate::msxml3::domdoc::xmldoc_release;
use crate::msxml3::domdoc::xmldoc_release_refs;
use crate::msxml3::domdoc::xmldoc_remove_orphan;
use crate::msxml3::domdoc::xmldoc_unlink_xmldecl;
use crate::msxml3::domdoc::xmldoc_version;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_C8EDD75B0565: [u16; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut IID_xmlnode: IID = _GUID {
    Data1: 0x4f2f4ba2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb822 as ::core::ffi::c_ushort,
    Data3: 0x11df as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[repr(C)]
pub struct SupportErrorInfo {
    pub ISupportErrorInfo_iface: ISupportErrorInfo,
    pub ref_: LONG,
    pub iids: *const tid_t,
}

#[repr(C)]
pub struct import_buffer {
    pub data: *mut i8,
    pub cur: i32,
    pub len: i32,
}

#[repr(C)]
pub struct unknode {
    pub node: xmlnode,
    pub IXMLDOMNode_iface: IXMLDOMNode,
    pub ref_: LONG,
}


#[no_mangle]
pub unsafe extern "C" fn xmlNodePtr_from_domnode(iface: *mut IXMLDOMNode, type_: xmlElementType) -> xmlNodePtr {
    let mut This: *mut xmlnode = core::ptr::null_mut();

    if iface.is_null() {
        return core::ptr::null_mut();
    }
    This = get_node_obj(iface);
    if This.is_null() || (*This).node.is_null() {
        return core::ptr::null_mut();
    }
    if type_ as u32 != 0 && (*(*This).node).type_ as u32 != type_ as u32 {
        return core::ptr::null_mut();
    }
    return (*This).node;
}
#[no_mangle]
pub unsafe extern "C" fn node_query_interface(This: *mut xmlnode, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> BOOL {
    if IsEqualGUID!(core::ptr::addr_of!(IID_xmlnode) as *const IID, riid) != false {
        *ppv = This as *mut core::ffi::c_void;
        return (TRUE) as BOOL;
    }

    return dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv);
}

unsafe extern "C" fn impl_from_ISupportErrorInfo(
    iface: *mut ISupportErrorInfo,
) -> *mut SupportErrorInfo {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(SupportErrorInfo, ISupportErrorInfo_iface),
    ) as *mut SupportErrorInfo;
}

unsafe extern "system" fn SupportErrorInfo_QueryInterface(iface: *mut ISupportErrorInfo, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid as *const _, core::ptr::addr_of!(IID_IUnknown) as *const _) != false
        || IsEqualGUID!(riid as *const _, core::ptr::addr_of!(IID_ISupportErrorInfo) as *const _) != false
    {
        *obj = iface as *mut core::ffi::c_void;
        ISupportErrorInfo_AddRef(iface);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn SupportErrorInfo_AddRef(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    return ref_0;
}

unsafe extern "system" fn SupportErrorInfo_Release(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn SupportErrorInfo_InterfaceSupportsErrorInfo(iface: *mut ISupportErrorInfo, riid: *const IID) -> HRESULT {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);
    let mut tid: *const tid_t;

    tid = (*This).iids;
    while *tid as u32 != NULL_tid as u32 {
        if IsEqualGUID!(riid, get_riid_from_tid(*tid)) != false {
            return S_OK;
        }
        tid = tid.add(1);
    }

    return S_FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn node_create_supporterrorinfo(iids: *const tid_t, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut SupportErrorInfo = core::ptr::null_mut::<SupportErrorInfo>();
    This = malloc(core::mem::size_of::<SupportErrorInfo>()) as *mut SupportErrorInfo;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).ISupportErrorInfo_iface.lpVtbl =
        core::ptr::addr_of!(SupportErrorInfoVtbl) as *const ISupportErrorInfoVtbl;
    (*This).ref_ = 1;
    (*This).iids = iids;

    *obj = core::ptr::addr_of_mut!((*This).ISupportErrorInfo_iface) as *mut core::ffi::c_void;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_node_obj(node: *mut IXMLDOMNode) -> *mut xmlnode {
    let mut obj: *mut xmlnode = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IXMLDOMNode_QueryInterface(node, core::ptr::addr_of!(IID_xmlnode), core::ptr::addr_of_mut!(obj) as *mut LPVOID);
    if obj.is_null() {
        WARN!("node is not our IXMLDOMNode implementation\n");
    }
    return if (hres) >= 0 { obj } else { core::ptr::null_mut() };
}
#[no_mangle]
pub unsafe extern "C" fn node_get_nodeName(This: *mut xmlnode, name: *mut BSTR) -> HRESULT {
    let mut prefix: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut base: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hr: HRESULT;

    if name.is_null() {
        return E_INVALIDARG;
    }

    hr = node_get_base_name(This, core::ptr::addr_of_mut!(base));
    if hr != S_OK {
        return hr;
    }

    if *base.offset(0) == 0
        && xmldoc_version((*(*This).node).doc as xmlDocPtr) != MSXML6
    {
        SysFreeString(base);
        *name = SysAllocString(RUSTCONV_WSTR_C8EDD75B0565.as_ptr() as *const OLECHAR);
        return S_OK;
    }

    hr = node_get_prefix(This, core::ptr::addr_of_mut!(prefix));
    if hr == S_OK {
        let colW: WCHAR = ':' as u16 as WCHAR;
        let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

        /* +1 for ':' */
        *name = SysAllocStringLen(
            ::core::ptr::null::<OLECHAR>(),
            SysStringLen(base)
                .wrapping_add(SysStringLen(prefix))
                .wrapping_add(1 as UINT),
        );
        ptr = *name as *mut WCHAR;
        if SysStringByteLen(prefix) != 0 {
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                prefix as *const ::core::ffi::c_void,
                SysStringByteLen(prefix) as usize,
            );
            ptr = ptr.offset(SysStringLen(prefix) as isize);
        }
        if SysStringByteLen(base) != 0 {
            if SysStringByteLen(prefix) != 0 {
                let fresh = ptr;
                ptr = ptr.add(1);
                memcpy(
                    fresh as *mut ::core::ffi::c_void,
                    core::ptr::addr_of!(colW) as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<WCHAR>() as usize,
                );
            }
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                base as *const ::core::ffi::c_void,
                SysStringByteLen(base) as usize,
            );
        }

        SysFreeString(base);
        SysFreeString(prefix);
    } else {
        *name = base;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn node_get_content(This: *mut xmlnode, value: *mut VARIANT) -> HRESULT {
    let mut content: *mut xmlChar = core::ptr::null_mut();
    if value.is_null() {
        return E_INVALIDARG;
    }
    content = xmlNodeGetContent((*This).node);
    (*value).n1.n2.vt = VT_BSTR as VARTYPE;
    (*value).n1.n2.n3.bstrVal = bstr_from_xmlChar(content);
    xmlFree(content as *mut core::ffi::c_void);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_set_content(This: *mut xmlnode, value: LPCWSTR) -> HRESULT {
    let mut str: *mut xmlChar = core::ptr::null_mut();
    str = xmlchar_from_wchar(value as *const WCHAR);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }
    xmlNodeSetContent((*This).node, str);
    free(str as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn node_set_content_escaped(mut This: *mut xmlnode, mut value: LPCWSTR) -> HRESULT {
    let mut str: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut escaped: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(value as *const WCHAR));
    str = xmlchar_from_wchar(value as *const WCHAR);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }
    escaped = xmlEncodeSpecialChars(::core::ptr::null::<xmlDoc>(), str);
    if escaped.is_null() {
        free(str as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    xmlNodeSetContent((*This).node, escaped);
    free(str as *mut ::core::ffi::c_void);
    xmlFree(escaped as *mut ::core::ffi::c_void);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_put_value(This: *mut xmlnode, value: *mut VARIANT) -> HRESULT {
    let mut hr: HRESULT = 0;
    if V_VT!(value) != (VT_BSTR as u16) {
        let mut string_value: VARIANT = core::mem::zeroed();

        VariantInit(&raw mut string_value);
        hr = VariantChangeType(&raw mut string_value, value, 0, (VT_BSTR as u16));
        if hr < 0 {
            WARN!("Couldn't convert to VT_BSTR\n");
            return hr;
        }

        hr = node_set_content(This, V_BSTR!(&raw mut string_value) as LPCWSTR);
        VariantClear(&raw mut string_value);
    } else {
        hr = node_set_content(This, V_BSTR!(value) as LPCWSTR);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_put_value_escaped(This: *mut xmlnode, value: *mut VARIANT) -> HRESULT {
    let mut hr: HRESULT;

    if V_VT!(value) != (VT_BSTR as u16) {
        let mut string_value: VARIANT = core::mem::zeroed();

        VariantInit(&raw mut string_value);
        hr = VariantChangeType(&raw mut string_value, value, 0, (VT_BSTR as u16));
        if hr < 0 {
            WARN!("Couldn't convert to VT_BSTR\n");
            return hr;
        }

        hr = node_set_content_escaped(This, V_BSTR!(&raw mut string_value));
        VariantClear(&raw mut string_value);
    } else {
        hr = node_set_content_escaped(This, V_BSTR!(value));
    }

    return hr;
}

unsafe extern "C" fn get_node(
    mut This: *mut xmlnode,
    mut name: *const ::core::ffi::c_char,
    mut node: xmlNodePtr,
    mut out: *mut *mut IXMLDOMNode,
) -> HRESULT {
    if out.is_null() {
        return E_INVALIDARG;
    }
    if !node.is_null() && (*node).doc.is_null() && !(*node).parent.is_null() {
        (*node).doc = (*(*node).parent).doc;
    }
    *out = create_node(node);
    if (*out).is_null() {
        return S_FALSE;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_parent(This: *mut xmlnode, parent: *mut *mut IXMLDOMNode) -> HRESULT {
    return get_node(
        This,
        b"parent\0" as *const u8 as *const i8,
        (*(*This).node).parent as xmlNodePtr,
        parent,
    );
}
#[no_mangle]
pub unsafe extern "C" fn node_get_child_nodes(This: *mut xmlnode, ret: *mut *mut IXMLDOMNodeList) -> HRESULT {
    if ret.is_null() {
        return E_INVALIDARG;
    }

    *ret = create_children_nodelist((*This).node);
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_first_child(This: *mut xmlnode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    return get_node(
        This,
        b"firstChild\0".as_ptr() as *const i8,
        (*(*This).node).children as xmlNodePtr,
        ret,
    );
}
#[no_mangle]
pub unsafe extern "C" fn node_get_last_child(This: *mut xmlnode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    return get_node(This, b"lastChild\0".as_ptr() as *const i8, (*(*This).node).last as xmlNodePtr, ret);
}
#[no_mangle]
pub unsafe extern "C" fn node_get_previous_sibling(This: *mut xmlnode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    return get_node(
        This,
        b"previous\0".as_ptr() as *const i8,
        (*(*This).node).prev as xmlNodePtr,
        ret,
    );
}
#[no_mangle]
pub unsafe extern "C" fn node_get_next_sibling(This: *mut xmlnode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    return get_node(
        This,
        b"next\0".as_ptr() as *const i8,
        (*(*This).node).next as xmlNodePtr,
        ret,
    );
}

unsafe extern "C" fn node_get_inst_cnt(mut node: xmlNodePtr) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = ((*(&raw mut (*node)._private as *mut LONG)) as ::core::ffi::c_uint
        & (NODE_PRIV_REFCOUNT_MASK) as u32) as ::core::ffi::c_int;
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if (*node).type_ as ::core::ffi::c_uint == XML_ELEMENT_NODE as ::core::ffi::c_uint {
        let mut prop: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while !prop.is_null() {
            ret += node_get_inst_cnt(prop as xmlNodePtr);
            prop = (*prop).next as xmlAttrPtr;
        }
    }
    child = (*node).children as xmlNodePtr;
    while !child.is_null() {
        ret += node_get_inst_cnt(child);
        child = (*child).next as xmlNodePtr;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn xmlnode_get_inst_cnt(node: *mut xmlnode) -> core::ffi::c_int {
    return node_get_inst_cnt((*node).node);
}

#[no_mangle]
pub unsafe extern "C" fn xmlnode_add_ref(node: xmlNodePtr) {
    if (*node).type_ as ::core::ffi::c_uint == XML_DOCUMENT_NODE as ::core::ffi::c_uint {
        return;
    }
    InterlockedIncrement(&raw mut (*node)._private as *mut LONG as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long);
}
#[no_mangle]
pub unsafe extern "C" fn xmlnode_release(mut node: xmlNodePtr) {
    if (*node).type_ as ::core::ffi::c_uint == XML_DOCUMENT_NODE as ::core::ffi::c_uint {
        return;
    }
    InterlockedDecrement(&raw mut (*node)._private as *mut LONG);
}
#[no_mangle]
pub unsafe extern "C" fn node_insert_before(This: *mut xmlnode, new_child: *mut IXMLDOMNode, ref_child: *const VARIANT, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut before: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut node_obj: *mut xmlnode = core::ptr::null_mut();
    let mut refcount: i32 = 0;
    let mut doc: xmlDocPtr = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if new_child.is_null() {
        return E_INVALIDARG;
    }

    node_obj = get_node_obj(new_child);
    if node_obj.is_null() {
        return E_FAIL;
    }

    match V_VT!(ref_child) as i32 {
        VT_EMPTY | VT_NULL => {}
        VT_UNKNOWN | VT_DISPATCH => {
            if !V_UNKNOWN!(ref_child).is_null() {
                hr = IUnknown_QueryInterface(
                    V_UNKNOWN!(ref_child),
                    core::ptr::addr_of!(IID_IXMLDOMNode),
                    core::ptr::addr_of_mut!(before) as *mut *mut core::ffi::c_void,
                );
                if hr < 0 {
                    return hr;
                }
            }
        }
        _ => {
            FIXME!("refChild var type %x\n", V_VT!(ref_child));
            return E_FAIL;
        }
    }

    if (*(*node_obj).node).parent.is_null() {
        if xmldoc_remove_orphan((*(*node_obj).node).doc, (*node_obj).node) != S_OK {
            WARN!(
                "%p is not an orphan of %p\n",
                (*node_obj).node,
                (*(*node_obj).node).doc
            );
        }
    }

    refcount = xmlnode_get_inst_cnt(node_obj);

    if !before.is_null() {
        let before_node_obj: *mut xmlnode = get_node_obj(before);
        IXMLDOMNode_Release(before);
        if before_node_obj.is_null() {
            return E_FAIL;
        }
    }

    /* unlink from current parent first */
    if !(*node_obj).parent.is_null() {
        hr = IXMLDOMNode_removeChild(
            (*node_obj).parent,
            (*node_obj).iface,
            core::ptr::null_mut(),
        );
        if hr == S_OK {
            xmldoc_remove_orphan((*(*node_obj).node).doc, (*node_obj).node);
        }
    }
    doc = (*(*node_obj).node).doc;

    if !before.is_null() {
        let mut new_node: xmlNodePtr = core::ptr::null_mut();
        let before_node_obj: *mut xmlnode = get_node_obj(before);

        /* refs count including subtree */
        if doc != (*(*before_node_obj).node).doc {
            refcount = xmlnode_get_inst_cnt(node_obj);
        }

        if refcount != 0 {
            xmldoc_add_refs((*(*before_node_obj).node).doc, refcount);
        }
        new_node = xmlAddPrevSibling((*before_node_obj).node, (*node_obj).node);
        if new_node != (*node_obj).node {
            if refcount != 1 {
                FIXME!("referenced xmlNode was freed, expect crashes\n");
            }
            xmlnode_add_ref(new_node);
            (*node_obj).node = new_node;
        }
        if refcount != 0 {
            xmldoc_release_refs(doc, refcount);
        }
        (*node_obj).parent = (*This).parent;
    } else {
        let mut new_node: xmlNodePtr = core::ptr::null_mut();

        if doc != (*(*This).node).doc {
            refcount = xmlnode_get_inst_cnt(node_obj);
        }

        if refcount != 0 {
            xmldoc_add_refs((*(*This).node).doc, refcount);
        }
        /* xmlAddChild doesn't unlink node from previous parent */
        xmlUnlinkNode((*node_obj).node);
        new_node = xmlAddChild((*This).node, (*node_obj).node);
        if new_node != (*node_obj).node {
            if refcount != 1 {
                FIXME!("referenced xmlNode was freed, expect crashes\n");
            }
            xmlnode_add_ref(new_node);
            (*node_obj).node = new_node;
        }
        if refcount != 0 {
            xmldoc_release_refs(doc, refcount);
        }
        (*node_obj).parent = (*This).iface;
    }

    if !ret.is_null() {
        IXMLDOMNode_AddRef(new_child);
        *ret = new_child;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_replace_child(mut This: *mut xmlnode, mut newChild: *mut IXMLDOMNode, mut oldChild: *mut IXMLDOMNode, mut ret: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut old_child: *mut xmlnode = ::core::ptr::null_mut::<xmlnode>();
    let mut new_child: *mut xmlnode = ::core::ptr::null_mut::<xmlnode>();
    let mut leaving_doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut my_ancestor: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut refcount: ::core::ffi::c_int = 0;

    if newChild.is_null() || oldChild.is_null() {
        return E_INVALIDARG;
    }

    if !ret.is_null() {
        *ret = ::core::ptr::null_mut::<IXMLDOMNode>();
    }

    old_child = get_node_obj(oldChild);
    if old_child.is_null() {
        return E_FAIL;
    }

    if (*(*old_child).node).parent != (*This).node {
        WARN!(
            "childNode %p is not a child of %p\n",
            oldChild,
            This
        );
        return E_INVALIDARG;
    }

    new_child = get_node_obj(newChild);
    if new_child.is_null() {
        return E_FAIL;
    }

    my_ancestor = (*This).node as *mut xmlNode;
    while !my_ancestor.is_null() {
        if my_ancestor == (*new_child).node {
            WARN!("tried to create loop\n");
            return E_FAIL;
        }
        my_ancestor = (*my_ancestor).parent as *mut xmlNode;
    }

    if (*(*new_child).node).parent.is_null() {
        if xmldoc_remove_orphan((*(*new_child).node).doc as xmlDocPtr, (*new_child).node)
            != S_OK
        {
            WARN!(
                "%p is not an orphan of %p\n",
                (*new_child).node,
                (*(*new_child).node).doc
            );
        }
    }

    leaving_doc = (*(*new_child).node).doc as xmlDocPtr;

    if leaving_doc != (*(*old_child).node).doc {
        refcount = xmlnode_get_inst_cnt(new_child);
    }

    if refcount != 0 {
        xmldoc_add_refs((*(*old_child).node).doc as xmlDocPtr, refcount as LONG);
    }
    xmlReplaceNode((*old_child).node, (*new_child).node);
    if refcount != 0 {
        xmldoc_release_refs(leaving_doc, refcount as LONG);
    }
    (*new_child).parent = (*old_child).parent;
    (*old_child).parent = ::core::ptr::null_mut::<IXMLDOMNode>();

    xmldoc_add_orphan((*(*old_child).node).doc as xmlDocPtr, (*old_child).node);

    if !ret.is_null() {
        IXMLDOMNode_AddRef(oldChild);
        *ret = oldChild;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_remove_child(mut This: *mut xmlnode, mut child: *mut IXMLDOMNode, mut oldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut child_node: *mut xmlnode = core::ptr::null_mut();

    if child.is_null() {
        return E_INVALIDARG;
    }

    if !oldChild.is_null() {
        *oldChild = core::ptr::null_mut();
    }

    child_node = get_node_obj(child);
    if child_node.is_null() {
        return E_FAIL;
    }

    if (*(*child_node).node).parent != (*This).node {
        WARN!("childNode %p is not a child of %p\n", child, This);
        return E_INVALIDARG;
    }

    xmlUnlinkNode((*child_node).node);
    (*child_node).parent = core::ptr::null_mut();
    xmldoc_add_orphan((*(*child_node).node).doc as xmlDocPtr, (*child_node).node);

    if !oldChild.is_null() {
        IXMLDOMNode_AddRef(child);
        *oldChild = child;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_append_child(This: *mut xmlnode, child: *mut IXMLDOMNode, outChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut type_0: DOMNodeType = NODE_INVALID;
    let mut var: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if child.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMNode_get_nodeType(child, &raw mut type_0);
    if hr < 0 as ::core::ffi::c_int
        || type_0 as ::core::ffi::c_uint == NODE_ATTRIBUTE as ::core::ffi::c_uint
    {
        if !outChild.is_null() {
            *outChild = core::ptr::null_mut::<IXMLDOMNode>();
        }
        return E_FAIL;
    }

    VariantInit(&raw mut var);
    return IXMLDOMNode_insertBefore((*This).iface, child, var, outChild);
}
#[no_mangle]
pub unsafe extern "C" fn node_has_childnodes(This: *const xmlnode, ret: *mut VARIANT_BOOL) -> HRESULT {
    if ret.is_null() {
        return E_INVALIDARG;
    }

    if (*(*This).node).children.is_null() {
        *ret = VARIANT_FALSE;
        return S_FALSE;
    }

    *ret = VARIANT_TRUE;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_owner_doc(This: *const xmlnode, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    if doc.is_null() {
        return E_INVALIDARG;
    }
    return get_domdoc_from_xmldoc((*(*This).node).doc as xmlDocPtr, doc as *mut *mut IXMLDOMDocument3);
}
#[no_mangle]
pub unsafe extern "C" fn node_clone(mut This: *mut xmlnode, mut deep: VARIANT_BOOL, mut cloneNode: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut clone: *mut xmlNode = core::ptr::null_mut::<xmlNode>();
    if cloneNode.is_null() {
        return E_INVALIDARG;
    }
    clone = xmlCopyNode(
        (*This).node,
        if deep != 0 {
            1
        } else {
            2
        },
    );
    if !clone.is_null() {
        xmlSetTreeDoc(clone, (*(*This).node).doc as xmlDocPtr);
        xmldoc_add_orphan((*clone).doc as xmlDocPtr, clone);

        node = create_node(clone);
        if node.is_null() {
            ERR!("Copy failed\n");
            xmldoc_remove_orphan((*clone).doc as xmlDocPtr, clone);
            xmlFreeNode(clone);
            return E_FAIL;
        }

        *cloneNode = node;
    } else {
        ERR!("Copy failed\n");
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn do_get_text(node: xmlNodePtr, trim: BOOL, first: *mut DWORD, last: *mut DWORD, trail_ig_ws: *mut BOOL) -> *mut xmlChar {
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut str: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let preserving: BOOL = is_preserving_whitespace(node);

    *first = (-(1 as ::core::ffi::c_int)) as DWORD;
    *last = 0 as DWORD;

    if (*node).children.is_null() {
        str = xmlNodeGetContent(node as *const xmlNode);
        *trail_ig_ws = ((*(&raw mut (*node)._private as *mut DWORD)) & NODE_PRIV_CHILD_IGNORABLE_WS) as BOOL;
    } else {
        let mut ig_ws: BOOL = FALSE as BOOL;
        let mut tmp: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
        let mut pos: DWORD = 0 as DWORD;
        let _fact_0005 = BAD_CAST;
        str = xmlStrdup(b"\0".as_ptr() as *const ::core::ffi::c_char as *mut xmlChar);

        if (*node).type_ as ::core::ffi::c_uint != XML_DOCUMENT_NODE as ::core::ffi::c_uint {
            ig_ws = ((*(&raw mut (*node)._private as *mut DWORD)) & NODE_PRIV_CHILD_IGNORABLE_WS) as BOOL;
        }
        *trail_ig_ws = FALSE as BOOL;

        child = (*node).children as xmlNodePtr;
        while !child.is_null() {
            match (*child).type_ as ::core::ffi::c_uint {
                XML_ELEMENT_NODE => {
                    let mut node_first: DWORD = 0;
                    let mut node_last: DWORD = 0;

                    tmp = do_get_text(
                        child,
                        FALSE as BOOL,
                        &raw mut node_first,
                        &raw mut node_last,
                        trail_ig_ws,
                    );

                    if node_first != (-(1 as ::core::ffi::c_int)) as DWORD
                        && pos.wrapping_add(node_first) < *first
                    {
                        *first = pos.wrapping_add(node_first);
                    }
                    if node_last != 0 && pos.wrapping_add(node_last) > *last {
                        *last = pos.wrapping_add(node_last);
                    }
                }
                XML_TEXT_NODE => {
                    tmp = xmlNodeGetContent(child as *const xmlNode);
                    if preserving == 0
                        && *tmp.offset(0 as isize) as ::core::ffi::c_int != 0
                    {
                        let mut beg: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();

                        beg = tmp;
                        while *beg != 0 {
                            if isspace(*beg as ::core::ffi::c_int) == 0 {
                                break;
                            }
                            beg = beg.offset(1);
                        }
                        if *beg == 0 {
                            ig_ws = TRUE as BOOL;
                            xmlFree(tmp as *mut ::core::ffi::c_void);
                            tmp = ::core::ptr::null_mut::<xmlChar>();
                        }
                    }
                }
                XML_CDATA_SECTION_NODE | XML_ENTITY_REF_NODE | XML_ENTITY_NODE => {
                    tmp = xmlNodeGetContent(child as *const xmlNode);
                }
                _ => {
                    tmp = ::core::ptr::null_mut::<xmlChar>();
                }
            }

            if (!tmp.is_null() && *tmp as ::core::ffi::c_int != 0)
                || (*child).type_ as ::core::ffi::c_uint == XML_CDATA_SECTION_NODE as ::core::ffi::c_uint
            {
                if ig_ws != 0
                    && *str.offset(0 as isize) as ::core::ffi::c_int != 0
                {
                    let _fact_0020 = BAD_CAST;
                    str = xmlStrcat(str, b" \0".as_ptr() as *const ::core::ffi::c_char as *mut xmlChar);
                    pos = pos.wrapping_add(1);
                }
                if !tmp.is_null() && *tmp as ::core::ffi::c_int != 0 {
                    str = xmlStrcat(str, tmp);
                }
                if (*child).type_ as ::core::ffi::c_uint == XML_CDATA_SECTION_NODE as ::core::ffi::c_uint
                    && pos < *first
                {
                    *first = pos;
                }
                if !tmp.is_null() && *tmp as ::core::ffi::c_int != 0 {
                    pos = pos.wrapping_add(xmlStrlen(tmp) as DWORD);
                }
                if (*child).type_ as ::core::ffi::c_uint == XML_CDATA_SECTION_NODE as ::core::ffi::c_uint
                    && pos > *last
                {
                    *last = pos;
                }
                ig_ws = FALSE as BOOL;
            }
            if !tmp.is_null() {
                xmlFree(tmp as *mut ::core::ffi::c_void);
            }

            if ig_ws == 0 {
                ig_ws = ((*(&raw mut (*child)._private as *mut DWORD)) & NODE_PRIV_TRAILING_IGNORABLE_WS) as BOOL;
            }
            if ig_ws == 0 {
                ig_ws = *trail_ig_ws;
            }
            *trail_ig_ws = FALSE as BOOL;

            child = (*child).next as xmlNodePtr;
        }

        *trail_ig_ws = ig_ws;
    }

    match (*node).type_ as ::core::ffi::c_uint {
        XML_ELEMENT_NODE | XML_TEXT_NODE | XML_ENTITY_REF_NODE | XML_ENTITY_NODE | XML_DOCUMENT_NODE | XML_DOCUMENT_FRAG_NODE => {
            if trim != 0 && preserving == 0 {
                let mut ret: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
                let mut len: ::core::ffi::c_int = 0;

                if !str.is_null() {
                    ret = str;
                    while *ret as ::core::ffi::c_int != 0
                        && isspace(*ret as ::core::ffi::c_int) != 0
                        && {
                            let fresh20 = *first;
                            *first = (*first).wrapping_sub(1);
                            fresh20 != 0
                        }
                    {
                        if *last != 0 {
                            *last = (*last).wrapping_sub(1);
                        }
                        ret = ret.offset(1);
                    }

                    len = xmlStrlen(ret) - 1 as ::core::ffi::c_int;
                    while len >= 0 as ::core::ffi::c_int && len as DWORD >= *last {
                        if isspace(*ret.offset(len as isize) as ::core::ffi::c_int) == 0 {
                            break;
                        }
                        len -= 1;
                    }

                    ret = xmlStrndup(ret, len + 1 as ::core::ffi::c_int);
                    xmlFree(str as *mut ::core::ffi::c_void);
                    str = ret;
                }
            }
        }
        _ => {}
    }

    return str;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_text(mut This: *const xmlnode, mut text: *mut BSTR) -> HRESULT {
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut content: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut first: DWORD = 0;
    let mut last: DWORD = 0;
    let mut tmp: BOOL = 0;
    if text.is_null() {
        return E_INVALIDARG;
    }
    content = do_get_text(
        (*This).node,
        (TRUE) as BOOL,
        &raw mut first,
        &raw mut last,
        &raw mut tmp,
    );
    if !content.is_null() {
        str = bstr_from_xmlChar(content);
        xmlFree(content as *mut ::core::ffi::c_void);
    }
    if str.is_null() {
        str = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), 0 as UINT);
    }
    WINE_TRACE!("%p %s\n", This, debugstr_w(str as *const WCHAR));
    *text = str;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_put_text(This: *mut xmlnode, text: BSTR) -> HRESULT {
    let mut str: *mut xmlChar = core::ptr::null_mut();
    let mut str2: *mut xmlChar = core::ptr::null_mut();

    TRACE!("(%p)->(%s)\n", This, debugstr_w(text as *const WCHAR));

    str = xmlchar_from_wchar(text as *const WCHAR);

    /* Escape the string. */
    str2 = xmlEncodeEntitiesReentrant((*(*This).node).doc as xmlDocPtr, str);
    free(str as *mut core::ffi::c_void);

    xmlNodeSetContent((*This).node, str2);
    xmlFree(str2 as *mut core::ffi::c_void);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn EnsureCorrectEOL(mut sInput: BSTR) -> BSTR {
    let mut nNum: ::core::ffi::c_int = 0;
    let mut sNew: BSTR;
    let mut nLen: ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int;

    nLen = SysStringLen(sInput) as ::core::ffi::c_int;
    /* Count line endings */
    i = 0;
    while i < nLen {
        if (*sInput.offset(i as isize) as ::core::ffi::c_int) == ('\n' as ::core::ffi::c_int) {
            nNum += 1;
        }
        i += 1;
    }

    /* Add linefeed as needed */
    if nNum > 0 {
        let mut nPlace: ::core::ffi::c_int = 0;
        sNew = SysAllocStringLen(core::ptr::null(), (nLen + nNum) as UINT);
        i = 0;
        while i < nLen {
            if (*sInput.offset(i as isize) as ::core::ffi::c_int) == ('\n' as ::core::ffi::c_int) {
                *sNew.offset((i + nPlace) as isize) = '\r' as OLECHAR;
                nPlace += 1;
            }
            *sNew.offset((i + nPlace) as isize) = *sInput.offset(i as isize);
            i += 1;
        }

        SysFreeString(sInput);
    } else {
        sNew = sInput;
    }

    return sNew;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_xml(This: *mut xmlnode, ensure_eol: BOOL, ret: *mut BSTR) -> HRESULT {
    let mut xml_buf: xmlBufferPtr = core::ptr::null_mut::<xmlBuffer>();
    let mut xmldecl: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut size: core::ffi::c_int = 0;

    if ret.is_null() {
        return E_INVALIDARG;
    }

    *ret = core::ptr::null_mut::<OLECHAR>();

    xml_buf = xmlBufferCreate();
    if xml_buf.is_null() {
        return E_OUTOFMEMORY;
    }

    xmldecl = xmldoc_unlink_xmldecl((*(*This).node).doc as xmlDocPtr);

    size = xmlNodeDump(
        xml_buf,
        (*(*This).node).doc as xmlDocPtr,
        (*This).node,
        0,
        1,
    );
    if size > 0 {
        let mut buf_content: *const xmlChar = core::ptr::null::<xmlChar>();
        let mut content: BSTR = core::ptr::null_mut::<OLECHAR>();

        /* Attribute Nodes return a space in front of their name */
        buf_content = xmlBufferContent(xml_buf as *const xmlBuffer);

        content = bstr_from_xmlChar(
            buf_content.offset(
                (if *buf_content.offset(0 as isize) as core::ffi::c_int == ' ' as i32 {
                    1
                } else {
                    0
                }) as isize,
            ),
        );
        if ensure_eol != 0 {
            content = EnsureCorrectEOL(content);
        }

        *ret = content;
    } else {
        *ret = SysAllocStringLen(core::ptr::null::<OLECHAR>(), 0);
    }

    xmlBufferFree(xml_buf);
    xmldoc_link_xmldecl((*(*This).node).doc as xmlDocPtr, xmldecl);
    return if !(*ret).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn xml_write_quotedstring(mut buf: xmlOutputBufferPtr, mut string: *const xmlChar) {
    let mut cur: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut base: *const xmlChar = ::core::ptr::null::<xmlChar>();
    if !xmlStrchr(string, '"' as i32 as xmlChar).is_null() {
        if !xmlStrchr(string, '\'' as i32 as xmlChar).is_null() {
            xmlOutputBufferWrite(
                buf,
                1,
                b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            );
            cur = string;
            base = cur;
            while *cur != 0 {
                if *cur as ::core::ffi::c_int == '"' as i32 {
                    if base != cur {
                        xmlOutputBufferWrite(
                            buf,
                            cur.offset_from(base) as ::core::ffi::c_longlong as ::core::ffi::c_int,
                            base as *const ::core::ffi::c_char,
                        );
                    }
                    xmlOutputBufferWrite(
                        buf,
                        6,
                        b"&quot;\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    cur = cur.offset(1);
                    base = cur;
                } else {
                    cur = cur.offset(1);
                }
            }
            if base != cur {
                xmlOutputBufferWrite(
                    buf,
                    cur.offset_from(base) as ::core::ffi::c_longlong as ::core::ffi::c_int,
                    base as *const ::core::ffi::c_char,
                );
            }
            xmlOutputBufferWrite(
                buf,
                1,
                b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            xmlOutputBufferWrite(
                buf,
                1,
                b"'\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, string as *const ::core::ffi::c_char);
            xmlOutputBufferWrite(
                buf,
                1,
                b"'\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        xmlOutputBufferWrite(
            buf,
            1,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        xmlOutputBufferWriteString(buf, string as *const ::core::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn transform_to_stream_write(context: *mut core::ffi::c_void, buffer: *const core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let mut written: DWORD = 0;
    let mut hr: HRESULT = ISequentialStream_Write(
        context as *mut ISequentialStream,
        buffer as *const core::ffi::c_void,
        len as ULONG,
        core::ptr::addr_of_mut!(written),
    );
    return (if hr == S_OK {
        written as core::ffi::c_int
    } else {
        -(1 as core::ffi::c_int)
    }) as core::ffi::c_int;
}

unsafe extern "C" fn transform_write_text(result: xmlDocPtr, style: xsltStylesheetPtr, output: xmlOutputBufferPtr) {
    let mut cur: xmlNodePtr = (*result).children as xmlNodePtr;
    while !cur.is_null() {
        if (*cur).type_ as ::core::ffi::c_uint == XML_TEXT_NODE as ::core::ffi::c_uint {
            xmlOutputBufferWriteString(output, (*cur).content as *const ::core::ffi::c_char);
        }

        /* skip to next node */
        if !(*cur).children.is_null() {
            if (*(*cur).children).type_ as ::core::ffi::c_uint != XML_ENTITY_DECL as ::core::ffi::c_uint
                && (*(*cur).children).type_ as ::core::ffi::c_uint != XML_ENTITY_REF_NODE as ::core::ffi::c_uint
                && (*(*cur).children).type_ as ::core::ffi::c_uint != XML_ENTITY_NODE as ::core::ffi::c_uint
            {
                cur = (*cur).children as xmlNodePtr;
                continue;
            }
        }

        if !(*cur).next.is_null() {
            cur = (*cur).next as xmlNodePtr;
            continue;
        }

        loop {
            cur = (*cur).parent as xmlNodePtr;
            if cur.is_null() {
                break;
            }
            if cur == (*style).doc as xmlNodePtr {
                cur = ::core::ptr::null_mut::<xmlNode>();
                break;
            }
            if !(*cur).next.is_null() {
                cur = (*cur).next as xmlNodePtr;
                break;
            }
            if cur.is_null() {
                break;
            }
        }
    }
}

unsafe extern "C" fn transform_write_xmldecl(
    result: xmlDocPtr,
    style: xsltStylesheetPtr,
    omit_encoding: BOOL,
    output: xmlOutputBufferPtr,
) {
    let mut omit_xmldecl: ::core::ffi::c_int = 0;
    let mut standalone: ::core::ffi::c_int = 0;
    let mut st: xsltStylesheetPtr = style;
    omit_xmldecl = -(1 as ::core::ffi::c_int);
    while !st.is_null() {
        if (*st).omitXmlDeclaration != -(1 as ::core::ffi::c_int) {
            omit_xmldecl = (*st).omitXmlDeclaration;
            break;
        } else {
            st = xsltNextImport(st);
        }
    }
    if omit_xmldecl == 1 {
        return;
    }
    let mut st_0: xsltStylesheetPtr = style;
    standalone = -(1 as ::core::ffi::c_int);
    while !st_0.is_null() {
        if (*st_0).standalone != -(1 as ::core::ffi::c_int) {
            standalone = (*st_0).standalone;
            break;
        } else {
            st_0 = xsltNextImport(st_0);
        }
    }
    xmlOutputBufferWriteString(
        output,
        b"<?xml version=\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !(*result).version.is_null() {
        xmlOutputBufferWriteString(output, b"\"\0" as *const u8 as *const ::core::ffi::c_char);
        xmlOutputBufferWriteString(output, (*result).version as *const ::core::ffi::c_char);
        xmlOutputBufferWriteString(output, b"\"\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        xmlOutputBufferWriteString(
            output,
            b"\"1.0\"\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if omit_encoding == 0 {
        let mut encoding: *const xmlChar = ::core::ptr::null::<xmlChar>();
        let mut st_1: xsltStylesheetPtr = style;
        encoding = ::core::ptr::null::<xmlChar>();
        while !st_1.is_null() {
            if !(*st_1).encoding.is_null() {
                encoding = (*st_1).encoding;
                break;
            } else {
                st_1 = xsltNextImport(st_1);
            }
        }
        xmlOutputBufferWriteString(
            output,
            b" encoding=\0" as *const u8 as *const ::core::ffi::c_char,
        );
        xmlOutputBufferWriteString(output, b"\"\0" as *const u8 as *const ::core::ffi::c_char);
        xmlOutputBufferWriteString(
            output,
            if !encoding.is_null() {
                encoding as *const ::core::ffi::c_char
            } else {
                b"UTF-16\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        xmlOutputBufferWriteString(output, b"\"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if standalone != -(1 as ::core::ffi::c_int) {
        xmlOutputBufferWriteString(
            output,
            if standalone == 0 as ::core::ffi::c_int {
                b" standalone=\"no\"\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b" standalone=\"yes\"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    xmlOutputBufferWriteString(output, b"?>\0" as *const u8 as *const ::core::ffi::c_char);
}

unsafe extern "C" fn htmldtd_dumpcontent(buf: xmlOutputBufferPtr, doc: xmlDocPtr) {
    let mut cur: xmlDtdPtr = (*doc).intSubset as xmlDtdPtr;

    xmlOutputBufferWriteString(buf, b"<!DOCTYPE \0".as_ptr() as *const ::core::ffi::c_char);
    xmlOutputBufferWriteString(buf, (*cur).name as *const ::core::ffi::c_char);
    if !(*cur).ExternalID.is_null() {
        xmlOutputBufferWriteString(buf, b" PUBLIC \0".as_ptr() as *const ::core::ffi::c_char);
        xml_write_quotedstring(buf, (*cur).ExternalID);
        if !(*cur).SystemID.is_null() {
            xmlOutputBufferWriteString(buf, b" \0".as_ptr() as *const ::core::ffi::c_char);
            xml_write_quotedstring(buf, (*cur).SystemID);
        }
    } else if !(*cur).SystemID.is_null() {
        xmlOutputBufferWriteString(buf, b" SYSTEM \0".as_ptr() as *const ::core::ffi::c_char);
        xml_write_quotedstring(buf, (*cur).SystemID);
    }
    xmlOutputBufferWriteString(buf, b">\n\0".as_ptr() as *const ::core::ffi::c_char);
}

unsafe extern "C" fn htmldoc_dumpcontent(
    mut buf: xmlOutputBufferPtr,
    mut doc: xmlDocPtr,
    mut encoding: *const ::core::ffi::c_char,
    mut format: ::core::ffi::c_int,
) {
    let mut type_0: xmlElementType = 0 as xmlElementType;
    type_0 = (*doc).type_;
    (*doc).type_ = XML_HTML_DOCUMENT_NODE;
    if !(*doc).intSubset.is_null() {
        htmldtd_dumpcontent(buf, doc);
    }
    if !(*doc).children.is_null() {
        let mut cur: xmlNodePtr = (*doc).children as xmlNodePtr;
        while !cur.is_null() {
            htmlNodeDumpFormatOutput(buf, doc, cur, encoding, format);
            cur = (*cur).next as xmlNodePtr;
        }
    }
    (*doc).type_ = type_0;
}

unsafe extern "C" fn transform_is_empty_resultdoc(result: xmlDocPtr) -> BOOL {
    return ((*result).children.is_null()
        || (((*(*result).children).type_ as ::core::ffi::c_uint == XML_DTD_NODE as ::core::ffi::c_uint)
            && (*(*result).children).next.is_null())) as BOOL;
}

unsafe extern "C" fn transform_is_valid_method(mut style: xsltStylesheetPtr) -> BOOL {
    return ((*style).methodURI.is_null()
        || !(!(*style).method.is_null()
            && xmlStrEqual(
                (*style).method,
                b"xhtml\0".as_ptr() as *const xmlChar,
            ) != 0)) as BOOL;
}

unsafe extern "C" fn node_transform_write(
    mut style: xsltStylesheetPtr,
    mut result: xmlDocPtr,
    mut omit_encoding: BOOL,
    mut encoding: *const ::core::ffi::c_char,
    mut output: xmlOutputBufferPtr,
) -> HRESULT {
    let mut method: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut indent: ::core::ffi::c_int = 0;
    if transform_is_valid_method(style) == 0 {
        ERR!("unknown output method\n");
        return E_FAIL;
    }
    let mut st: xsltStylesheetPtr = style;
    method = ::core::ptr::null::<xmlChar>();
    while !st.is_null() {
        if !(*st).method.is_null() {
            method = (*st).method;
            break;
        } else {
            st = xsltNextImport(st);
        }
    }
    let mut st_0: xsltStylesheetPtr = style;
    indent = -(1 as ::core::ffi::c_int);
    while !st_0.is_null() {
        if (*st_0).indent != -(1 as ::core::ffi::c_int) {
            indent = (*st_0).indent;
            break;
        } else {
            st_0 = xsltNextImport(st_0);
        }
    }
    if method.is_null()
        && (*result).type_ as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_uint
    {
        method = b"html\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
    }
    if !method.is_null()
        && xmlStrEqual(
            method,
            b"html\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        ) != 0
    {
        htmlSetMetaEncoding(
            result,
            encoding as *const xmlChar,
        );
        if indent == -1 {
            indent = 1;
        }
        htmldoc_dumpcontent(output, result, encoding, indent);
    } else if !method.is_null()
        && xmlStrEqual(
            method,
            b"xhtml\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        ) != 0
    {
        htmlSetMetaEncoding(
            result,
            encoding as *const xmlChar,
        );
        htmlDocContentDumpOutput(output, result, encoding);
    } else if !method.is_null()
        && xmlStrEqual(
            method,
            b"text\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        ) != 0
    {
        transform_write_text(result, style, output);
    } else {
        transform_write_xmldecl(result, style, omit_encoding, output);

        if !(*result).children.is_null() {
            let mut child: xmlNodePtr = (*result).children as xmlNodePtr;
            while !child.is_null() {
                xmlNodeDumpOutput(
                    output,
                    result,
                    child,
                    0,
                    (indent == 1) as ::core::ffi::c_int,
                    encoding,
                );
                if indent != 0
                    && ((*child).type_ as ::core::ffi::c_uint
                        == XML_DTD_NODE as ::core::ffi::c_uint
                        || (*child).type_ as ::core::ffi::c_uint
                            == XML_COMMENT_NODE as ::core::ffi::c_uint
                            && !(*child).next.is_null())
                {
                    xmlOutputBufferWriteString(
                        output,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                child = (*child).next as xmlNodePtr;
            }
        }
    }
    xmlOutputBufferFlush(output);
    return S_OK;
}

unsafe extern "C" fn node_transform_write_to_bstr(style: xsltStylesheetPtr, result: xmlDocPtr, str: *mut BSTR) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if transform_is_empty_resultdoc(result) != 0 {
        *str = SysAllocStringLen(core::ptr::null_mut(), 0 as UINT);
    } else {
        let output: xmlOutputBufferPtr = xmlAllocOutputBuffer(xmlFindCharEncodingHandler(b"UTF-16\0".as_ptr() as *const i8));
        let mut content: *const xmlChar = core::ptr::null();
        let mut len: size_t = 0;

        *str = core::ptr::null_mut();
        if output.is_null() {
            return E_OUTOFMEMORY;
        }

        hr = node_transform_write(style, result, TRUE as BOOL, b"UTF-16\0".as_ptr() as *const i8, output);
        content = xmlBufContent((*output).conv);
        len = xmlBufUse((*output).conv);
        /* UTF-16 encoder places UTF-16 bom, we don't need it for BSTR */
        content = content.offset(core::mem::size_of::<WCHAR>() as isize);
        *str = SysAllocStringLen(
            content as *mut WCHAR,
            ((len / core::mem::size_of::<WCHAR>()) - 1 as usize) as UINT,
        );
        xmlOutputBufferClose(output);
    }

    if !(*str).is_null() { hr } else { E_OUTOFMEMORY }
}

unsafe extern "C" fn node_transform_write_to_stream(
    mut style: xsltStylesheetPtr,
    mut result: xmlDocPtr,
    mut stream: *mut ISequentialStream,
) -> HRESULT {
    static mut utf16: *const xmlChar = b"UTF-16\0" as *const u8 as *const xmlChar;
    let mut output: xmlOutputBufferPtr = core::ptr::null_mut();
    let mut encoding: *const xmlChar = core::ptr::null();
    let mut hr: HRESULT;

    if transform_is_empty_resultdoc(result) != 0 {
        WARN!("empty result document\n");
        return S_OK;
    }

    if !(*style).methodURI.is_null()
        && ((*style).method.is_null()
            || xmlStrEqual(
                (*style).method,
                b"xhtml\0" as *const u8 as *const xmlChar,
            ) == 0)
    {
        ERR!("unknown output method\n");
        return E_FAIL;
    }

    /* default encoding is UTF-16 */
    {
        let mut st: xsltStylesheetPtr = style;
        encoding = core::ptr::null();
        while !st.is_null() {
            if !(*st).encoding.is_null() {
                encoding = (*st).encoding;
                break;
            } else {
                st = xsltNextImport(st);
            }
        }
    }
    if encoding.is_null() {
        encoding = utf16;
    }

    output = xmlOutputBufferCreateIO(
        Some(
            transform_to_stream_write
                as unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const core::ffi::c_char,
                    core::ffi::c_int,
                ) -> core::ffi::c_int,
        ),
        None,
        stream as *mut core::ffi::c_void,
        xmlFindCharEncodingHandler(encoding as *const core::ffi::c_char),
    );
    if output.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = node_transform_write(
        style,
        result,
        (FALSE) as BOOL,
        encoding as *const core::ffi::c_char,
        output,
    );
    xmlOutputBufferClose(output);
    return hr;
}

unsafe extern "C" fn import_loader_io_read(context: *mut core::ffi::c_void, out: *mut core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let buffer: *mut import_buffer = context as *mut import_buffer;

    if (*buffer).cur == (*buffer).len {
        return 0;
    }

    let len = min!(len, (*buffer).len - (*buffer).cur);
    memcpy(
        out as *mut core::ffi::c_void,
        (*buffer).data.offset((*buffer).cur as isize) as *const core::ffi::c_void,
        len as usize,
    );
    (*buffer).cur += len;

    return len;
}

unsafe extern "C" fn import_loader_io_close(mut context: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut buffer: *mut import_buffer = context as *mut import_buffer;
    WINE_TRACE!("%p\n", context);
    free((*buffer).data as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
    return 0;
}

unsafe extern "C" fn import_loader_onDataAvailable(mut ctxt: *mut ::core::ffi::c_void, mut ptr: *mut ::core::ffi::c_char, mut len: DWORD) -> HRESULT {
    let mut input: *mut xmlParserInputPtr = ctxt as *mut xmlParserInputPtr;
    let mut inputbuffer: xmlParserInputBufferPtr = ::core::ptr::null_mut::<xmlParserInputBuffer>();
    let mut buffer: *mut import_buffer = ::core::ptr::null_mut::<import_buffer>();

    buffer = malloc(::core::mem::size_of::<import_buffer>() as size_t) as *mut import_buffer;

    (*buffer).data = malloc(len as size_t) as *mut ::core::ffi::c_char;
    memcpy((*buffer).data as *mut ::core::ffi::c_void, ptr as *const ::core::ffi::c_void, len as size_t);
    (*buffer).cur = 0;
    (*buffer).len = len as ::core::ffi::c_int;

    inputbuffer = xmlParserInputBufferCreateIO(
        Some(
            import_loader_io_read
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            import_loader_io_close
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        buffer as *mut ::core::ffi::c_void,
        XML_CHAR_ENCODING_NONE,
    );
    *input = xmlNewIOInputStream(
        ::core::ptr::null_mut::<xmlParserCtxt>(),
        inputbuffer,
        XML_CHAR_ENCODING_NONE,
    );
    if (*input).is_null() {
        xmlFreeParserInputBuffer(inputbuffer);
    }

    return if !(*input).is_null() { S_OK } else { E_FAIL };
}

unsafe extern "C" fn xslt_doc_get_uri(uri: *const xmlChar, _ctxt: *mut ::core::ffi::c_void, type_0: xsltLoadType, doc_uri: *mut *mut IUri) -> HRESULT {
    let style: xsltStylesheetPtr = _ctxt as xsltStylesheetPtr;
    let mut href_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut hr: HRESULT = 0;
    let mut uriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();

    *doc_uri = ::core::ptr::null_mut::<IUri>();

    uriW = bstr_from_xmlChar(uri);
    hr = CreateUri(
        uriW as LPCWSTR,
        (Uri_CREATE_ALLOW_RELATIVE | Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME) as DWORD,
        0 as DWORD_PTR,
        ::core::ptr::addr_of_mut!(href_uri),
    );
    SysFreeString(uriW);
    if hr < 0 {
        WARN!("Failed to create href uri, %#lx.\n", hr);
        return hr;
    }

    if type_0 as ::core::ffi::c_uint == XSLT_LOAD_STYLESHEET as ::core::ffi::c_uint
        && !(*style).doc.is_null()
        && !(*(*style).doc).name.is_null()
    {
        let mut base_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
        let mut baseuriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();

        baseuriW = bstr_from_xmlChar((*(*style).doc).name as *mut xmlChar);
        hr = CreateUri(
            baseuriW as LPCWSTR,
            Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME as DWORD,
            0 as DWORD_PTR,
            ::core::ptr::addr_of_mut!(base_uri),
        );
        SysFreeString(baseuriW);
        if hr < 0 {
            WARN!("Failed to create base uri, %#lx.\n", hr);
            return hr;
        }

        hr = CoInternetCombineIUri(
            base_uri,
            href_uri,
            0 as DWORD,
            doc_uri,
            0 as DWORD_PTR,
        );
        IUri_Release(base_uri);
        if hr < 0 {
            WARN!("Failed to combine uris, hr %#lx.\n", hr);
        }
    } else {
        *doc_uri = href_uri;
        IUri_AddRef(*doc_uri);
    }

    IUri_Release(href_uri);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn xslt_doc_default_loader(mut uri: *const xmlChar, mut dict: xmlDictPtr, mut options: ::core::ffi::c_int, mut _ctxt: *mut ::core::ffi::c_void, mut type_: xsltLoadType) -> xmlDocPtr {
    let mut import_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut input: xmlParserInputPtr = ::core::ptr::null_mut::<xmlParserInput>();
    let mut pctxt: xmlParserCtxtPtr = ::core::ptr::null_mut::<xmlParserCtxt>();
    let mut doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut moniker: *mut IMoniker = ::core::ptr::null_mut::<IMoniker>();
    let mut hr: HRESULT = 0;
    let mut bsc: *mut bsc_t = ::core::ptr::null_mut::<bsc_t>();
    let mut uriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    WINE_TRACE!("%s, %p, %#x, %p, %d\n", debugstr_a(uri as *const ::core::ffi::c_char), dict, options, _ctxt, type_ as ::core::ffi::c_uint);
    pctxt = xmlNewParserCtxt();
    if pctxt.is_null() {
        return ::core::ptr::null_mut::<xmlDoc>();
    }
    if !dict.is_null() && !(*pctxt).dict.is_null() {
        xmlDictFree((*pctxt).dict);
        (*pctxt).dict = ::core::ptr::null_mut::<xmlDict>();
    }
    if !dict.is_null() {
        (*pctxt).dict = dict;
        xmlDictReference((*pctxt).dict);
    }
    xmlCtxtUseOptions(pctxt, options);
    hr = xslt_doc_get_uri(uri, _ctxt, type_, core::ptr::addr_of_mut!(import_uri));
    'failed: {
        if hr < 0 {
            break 'failed;
        }
        hr = CreateURLMonikerEx2(
            ::core::ptr::null_mut::<IMoniker>(),
            import_uri,
            core::ptr::addr_of_mut!(moniker),
            0,
        );
        if hr < 0 {
            break 'failed;
        }
        hr = bind_url(
            moniker,
            Some(
                import_loader_onDataAvailable
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_char,
                        DWORD,
                    ) -> HRESULT,
            ),
            core::ptr::addr_of_mut!(input) as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!(bsc),
        );
        IMoniker_Release(moniker);
        if hr < 0 {
            break 'failed;
        }
        if detach_bsc(bsc) < 0 {
            break 'failed;
        }
        if input.is_null() {
            break 'failed;
        }
        inputPush(pctxt, input);
        xmlParseDocument(pctxt);
        if (*pctxt).wellFormed != 0 {
            doc = (*pctxt).myDoc;
            if IUri_GetPropertyBSTR(
                import_uri,
                Uri_PROPERTY_ABSOLUTE_URI,
                core::ptr::addr_of_mut!(uriW),
                0,
            ) == S_OK
            {
                (*doc).name = xmlchar_from_wcharn(
                    uriW as *const WCHAR,
                    SysStringLen(uriW) as ::core::ffi::c_int,
                    (TRUE) as BOOL,
                ) as *mut ::core::ffi::c_char;
                SysFreeString(uriW);
            }
        } else {
            doc = ::core::ptr::null_mut::<xmlDoc>();
            xmlFreeDoc((*pctxt).myDoc);
            (*pctxt).myDoc = ::core::ptr::null_mut::<xmlDoc>();
        }
    }
    xmlFreeParserCtxt(pctxt);
    if !import_uri.is_null() {
        IUri_Release(import_uri);
    }
    return doc;
}
#[no_mangle]
pub unsafe extern "C" fn node_transform_node_params(mut This: *const xmlnode, mut stylesheet: *mut IXMLDOMNode, mut p: *mut BSTR, mut stream: *mut ISequentialStream, mut params: *const xslprocessor_params) -> HRESULT {
    let mut xsltSS: xsltStylesheetPtr = ::core::ptr::null_mut::<xsltStylesheet>();
    let mut sheet_doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut hr: HRESULT = S_OK;
    let mut sheet: *mut xmlnode = ::core::ptr::null_mut::<xmlnode>();
    if stylesheet.is_null() || p.is_null() && stream.is_null() {
        return E_INVALIDARG;
    }
    if !p.is_null() {
        *p = ::core::ptr::null_mut::<OLECHAR>();
    }
    sheet = get_node_obj(stylesheet);
    if sheet.is_null() {
        return E_FAIL;
    }
    sheet_doc = xmlCopyDoc(
        (*(*sheet).node).doc as xmlDocPtr,
        1 as ::core::ffi::c_int,
    );
    xsltSS = xsltParseStylesheetDoc(sheet_doc);
    if !xsltSS.is_null() {
        let mut xslparams: *mut *const ::core::ffi::c_char =
            ::core::ptr::null_mut::<*const ::core::ffi::c_char>();
        let mut result: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
        let mut i: ::core::ffi::c_uint = 0;
        if !params.is_null() && (*params).count != 0 {
            let mut par: *mut xslprocessor_par = ::core::ptr::null_mut::<xslprocessor_par>();
            i = 0 as ::core::ffi::c_uint;
            xslparams = malloc(
                ((*params)
                    .count
                    .wrapping_mul(2 as ::core::ffi::c_uint)
                    .wrapping_add(1 as ::core::ffi::c_uint) as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
            ) as *mut *const ::core::ffi::c_char;
            par = ((*params).list.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(xslprocessor_par, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut xslprocessor_par;
            while &raw mut (*par).entry != &raw const (*params).list as *mut list {
                let fresh15 = i;
                i = i.wrapping_add(1);
                let ref mut fresh16 = *xslparams.offset(fresh15 as isize);
                *fresh16 = xmlchar_from_wchar((*par).name as *const WCHAR)
                    as *mut ::core::ffi::c_char;
                let fresh17 = i;
                i = i.wrapping_add(1);
                let ref mut fresh18 = *xslparams.offset(fresh17 as isize);
                *fresh18 = xmlchar_from_wchar((*par).value as *const WCHAR)
                    as *mut ::core::ffi::c_char;
                par = ((*par).entry.next as *mut ::core::ffi::c_char).offset(
                    -(core::mem::offset_of!(xslprocessor_par, entry)
                        as ::core::ffi::c_ulonglong as isize),
                ) as *mut xslprocessor_par;
            }
            let ref mut fresh19 = *xslparams.offset(i as isize);
            *fresh19 = ::core::ptr::null::<::core::ffi::c_char>();
        }
        if !xslparams.is_null() {
            let mut ctxt: xsltTransformContextPtr =
                xsltNewTransformContext(xsltSS, (*(*This).node).doc as xmlDocPtr);
            xsltQuoteUserParams(ctxt, xslparams);
            result = xsltApplyStylesheetUser(
                xsltSS,
                (*(*This).node).doc as xmlDocPtr,
                ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<FILE>(),
                ctxt,
            );
            xsltFreeTransformContext(ctxt);
            i = 0 as ::core::ffi::c_uint;
            while i < (*params).count.wrapping_mul(2 as ::core::ffi::c_uint) {
                free(
                    *xslparams.offset(i as isize) as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
                i = i.wrapping_add(1);
            }
            free(xslparams as *mut ::core::ffi::c_void);
        } else {
            result = xsltApplyStylesheet(
                xsltSS,
                (*(*This).node).doc as xmlDocPtr,
                ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            );
        }
        if !result.is_null() {
            if !stream.is_null() {
                hr = node_transform_write_to_stream(xsltSS, result, stream);
            } else {
                hr = node_transform_write_to_bstr(xsltSS, result, p);
            }
            xmlFreeDoc(result);
        }
        xsltFreeStylesheet(xsltSS);
    } else {
        xmlFreeDoc(sheet_doc);
    }
    if !p.is_null() && (*p).is_null() {
        *p = SysAllocStringLen(
            ::core::ptr::null::<OLECHAR>(),
            0 as UINT,
        );
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "C" fn node_transform_node(node: *const xmlnode, stylesheet: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    node_transform_node_params(node, stylesheet, p, core::ptr::null_mut(), core::ptr::null())
}
#[no_mangle]
pub unsafe extern "C" fn node_select_nodes(This: *const xmlnode, query: BSTR, nodes: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let mut str: *mut xmlChar = core::ptr::null_mut();
    let mut hr: HRESULT;

    if query.is_null() || nodes.is_null() {
        return E_INVALIDARG;
    }

    str = xmlchar_from_wchar(query as *const WCHAR);
    hr = create_selection((*This).node, str, nodes);
    free(str as *mut core::ffi::c_void);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_select_singlenode(This: *const xmlnode, query: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut list: *mut IXMLDOMNodeList = core::ptr::null_mut::<IXMLDOMNodeList>();
    let mut hr: HRESULT = 0;
    if !node.is_null() {
        *node = core::ptr::null_mut::<IXMLDOMNode>();
    }
    hr = node_select_nodes(This, query, core::ptr::addr_of_mut!(list));
    if hr == S_OK {
        hr = IXMLDOMNodeList_nextNode(list, node);
        IXMLDOMNodeList_Release(list);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_namespaceURI(This: *mut xmlnode, namespaceURI: *mut BSTR) -> HRESULT {
    let mut ns: xmlNsPtr = (*(*This).node).ns as xmlNsPtr;
    if namespaceURI.is_null() {
        return E_INVALIDARG;
    }
    *namespaceURI = core::ptr::null_mut::<OLECHAR>();
    if !ns.is_null() && !(*ns).href.is_null() {
        *namespaceURI = bstr_from_xmlChar((*ns).href);
    }
    WINE_TRACE!("uri: %s\n", debugstr_w(*namespaceURI as *const WCHAR));
    return if !(*namespaceURI).is_null() {
        S_OK
    } else {
        S_FALSE
    };
}
#[no_mangle]
pub unsafe extern "C" fn node_get_prefix(mut This: *mut xmlnode, mut prefix: *mut BSTR) -> HRESULT {
    let mut ns: xmlNsPtr = (*(*This).node).ns as xmlNsPtr;
    if prefix.is_null() {
        return E_INVALIDARG;
    }
    *prefix = core::ptr::null_mut::<OLECHAR>();
    if !ns.is_null() && !(*ns).prefix.is_null() {
        *prefix = bstr_from_xmlChar((*ns).prefix);
    }
    WINE_TRACE!("prefix: %s\n", debugstr_w(*prefix as *const WCHAR));
    return if !(*prefix).is_null() { S_OK } else { S_FALSE };
}
#[no_mangle]
pub unsafe extern "C" fn node_get_base_name(This: *mut xmlnode, name: *mut BSTR) -> HRESULT {
    if name.is_null() {
        return E_INVALIDARG;
    }
    if xmldoc_version((*(*This).node).doc as xmlDocPtr) != MSXML6
        && xmlStrEqual(
            (*(*This).node).name,
            {
                let _ = BAD_CAST;
                b"xmlns\0".as_ptr() as *const xmlChar
            },
        ) != 0
    {
        *name = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
    } else {
        *name = bstr_from_xmlChar((*(*This).node).name);
    }
    if (*name).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn destroy_xmlnode(This: *mut xmlnode) {
    if !(*This).node.is_null() {
        xmlnode_release((*This).node);
        xmldoc_release((*(*This).node).doc as xmlDocPtr);
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_xmlnode(mut This: *mut xmlnode, mut node: xmlNodePtr, mut node_iface: *mut IXMLDOMNode, mut dispex_data: *mut dispex_static_data_t) {
    if !node.is_null() {
        xmlnode_add_ref(node);
        xmldoc_add_ref((*node).doc as xmlDocPtr);
    }
    (*This).node = node;
    (*This).iface = node_iface;
    (*This).parent = core::ptr::null_mut();
    init_dispex(core::ptr::addr_of_mut!((*This).dispex), (*This).iface as *mut IUnknown, dispex_data);
}

unsafe extern "C" fn unknode_from_IXMLDOMNode(mut iface: *mut IXMLDOMNode) -> *mut unknode {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(unknode, IXMLDOMNode_iface)) as *mut unknode;
}

unsafe extern "system" fn unknode_QueryInterface(
    iface: *mut IXMLDOMNode,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNode)) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IXMLDOMNode_iface) as *mut core::ffi::c_void;
    } else if node_query_interface(core::ptr::addr_of_mut!((*This).node), riid, ppvObject) != 0 {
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

unsafe extern "system" fn unknode_AddRef(iface: *mut IXMLDOMNode) -> ULONG {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}

unsafe extern "system" fn unknode_Release(iface: *mut IXMLDOMNode) -> ULONG {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    let mut ref_: LONG = 0;

    ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if ref_ == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*This).node));
        free((This).cast());
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn unknode_GetTypeInfoCount(
    iface: *mut IXMLDOMNode,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    *pctinfo = 1;

    return S_OK;
}
unsafe extern "system" fn unknode_GetTypeInfo(
    iface: *mut IXMLDOMNode,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return get_typeinfo(IXMLDOMNode_tid, ppTInfo);
}

unsafe extern "system" fn unknode_GetIDsOfNames(
    iface: *mut IXMLDOMNode,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "%p, %s, %p, %u, %lx, %p.\n",
        iface,
        debugstr_guid(riid),
        rgszNames,
        cNames,
        lcid,
        rgDispId
    );

    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IXMLDOMNode_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn unknode_Invoke(
    iface: *mut IXMLDOMNode,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;
    // TRACE block from the anchor omitted: it only emits a log line and
    // does not affect the return value (the C source has it stripped).
    let _ = (riid, lcid);

    hr = get_typeinfo(IXMLDOMNode_tid, core::ptr::addr_of_mut!(typeinfo));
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

unsafe extern "system" fn unknode_get_nodeName(
    iface: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(&raw mut (*This).node, p);
}

unsafe extern "system" fn unknode_get_nodeValue(
    iface: *mut IXMLDOMNode,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    if value.is_null() {
        return E_INVALIDARG;
    }
    (*value).n1.n2.vt = VT_NULL as VARTYPE;
    return S_FALSE;
}

unsafe extern "system" fn unknode_put_nodeValue(
    iface: *mut IXMLDOMNode,
    value: VARIANT,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return E_FAIL;
}

unsafe extern "system" fn unknode_get_nodeType(
    iface: *mut IXMLDOMNode,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    match (*(*This).node.node).type_ as u32 {
        XML_ELEMENT_NODE | XML_ATTRIBUTE_NODE | XML_TEXT_NODE | XML_CDATA_SECTION_NODE | XML_ENTITY_REF_NODE | XML_ENTITY_NODE | XML_PI_NODE | XML_COMMENT_NODE | XML_DOCUMENT_NODE | XML_DOCUMENT_TYPE_NODE | XML_DOCUMENT_FRAG_NODE | XML_NOTATION_NODE => {
            /* we only care about this set of types, libxml2 type values are
               exactly what we need */
            *domNodeType = (*(*This).node.node).type_ as DOMNodeType;
        }
        _ => {
            *domNodeType = NODE_INVALID;
        }
    }

    return S_OK;
}

unsafe extern "system" fn unknode_get_parentNode(
    iface: *mut IXMLDOMNode,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, parent);
    if parent.is_null() {
        return E_INVALIDARG;
    }
    *parent = core::ptr::null_mut::<IXMLDOMNode>();
    return S_FALSE;
}

unsafe extern "system" fn unknode_get_childNodes(
    iface: *mut IXMLDOMNode,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    TRACE!("(%p)->(%p)\n", This, outList);

    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn unknode_get_firstChild(
    iface: *mut IXMLDOMNode,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_first_child(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn unknode_get_lastChild(
    iface: *mut IXMLDOMNode,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    return node_get_last_child(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn unknode_get_previousSibling(
    iface: *mut IXMLDOMNode,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_previous_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn unknode_get_nextSibling(
    iface: *mut IXMLDOMNode,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn unknode_get_attributes(
    iface: *mut IXMLDOMNode,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, attributeMap);
    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn unknode_insertBefore(
    mut iface: *mut IXMLDOMNode,
    mut newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    mut outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p x%d %p)\n", This, newNode, refChild.n1.n2.vt as ::core::ffi::c_int, outOldNode);
    return node_insert_before(
        &raw mut (*This).node,
        newNode,
        &raw mut refChild,
        outOldNode,
    );
}
unsafe extern "system" fn unknode_replaceChild(
    iface: *mut IXMLDOMNode,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p %p %p)\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newNode, oldNode, outOldNode);
}

unsafe extern "system" fn unknode_removeChild(
    iface: *mut IXMLDOMNode,
    domNode: *mut IXMLDOMNode,
    oldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), domNode, oldNode);
}

unsafe extern "system" fn unknode_appendChild(
    iface: *mut IXMLDOMNode,
    newNode: *mut IXMLDOMNode,
    outNewNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_append_child(core::ptr::addr_of_mut!((*This).node), newNode, outNewNode);
}

unsafe extern "system" fn unknode_hasChildNodes(
    iface: *mut IXMLDOMNode,
    pbool: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), pbool);
}

unsafe extern "system" fn unknode_get_ownerDocument(
    iface: *mut IXMLDOMNode,
    domDocument: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), domDocument);
}

unsafe extern "system" fn unknode_cloneNode(
    iface: *mut IXMLDOMNode,
    pbool: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_clone(core::ptr::addr_of_mut!((*This).node), pbool, outNode);
}
unsafe extern "system" fn unknode_get_nodeTypeString(
    iface: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn unknode_get_text(iface: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn unknode_put_text(iface: *mut IXMLDOMNode, p: BSTR) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_put_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn unknode_get_specified(
    iface: *mut IXMLDOMNode,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn unknode_get_definition(
    mut iface: *mut IXMLDOMNode,
    mut definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn unknode_get_nodeTypedValue(
    mut iface: *mut IXMLDOMNode,
    mut var1: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return return_null_var(var1);
}

unsafe extern "system" fn unknode_put_nodeTypedValue(
    mut iface: *mut IXMLDOMNode,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw mut typedValue));
    return E_NOTIMPL;
}

unsafe extern "system" fn unknode_get_dataType(
    mut iface: *mut IXMLDOMNode,
    mut var1: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, var1);
    return return_null_var(var1);
}

unsafe extern "system" fn unknode_put_dataType(iface: *mut IXMLDOMNode, p: BSTR) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}
unsafe extern "system" fn unknode_get_xml(iface: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (FALSE) as BOOL, p);
}

unsafe extern "system" fn unknode_transformNode(
    iface: *mut IXMLDOMNode,
    domNode: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), domNode, p);
}

unsafe extern "system" fn unknode_selectNodes(
    iface: *mut IXMLDOMNode,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}

unsafe extern "system" fn unknode_selectSingleNode(
    mut iface: *mut IXMLDOMNode,
    mut p: BSTR,
    mut outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn unknode_get_parsed(
    iface: *mut IXMLDOMNode,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn unknode_get_namespaceURI(
    iface: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_namespaceURI(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn unknode_get_prefix(iface: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_get_prefix(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn unknode_get_baseName(
    iface: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    return node_get_base_name(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn unknode_transformNodeToObject(
    iface: *mut IXMLDOMNode,
    domNode: *mut IXMLDOMNode,
    mut var1: VARIANT,
) -> HRESULT {
    let mut This: *mut unknode = unknode_from_IXMLDOMNode(iface);
    TRACE!(
        "(%p)->(%p %s)\n",
        This,
        domNode,
        debugstr_variant(core::ptr::addr_of_mut!(var1))
    );
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_node(node: xmlNodePtr) -> *mut IXMLDOMNode {
    let mut pUnk: *mut IUnknown = core::ptr::null_mut();
    let mut ret: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if node.is_null() {
        return core::ptr::null_mut();
    }

    match (*node).type_ as u32 {
        XML_ELEMENT_NODE => {
            pUnk = create_element(node);
        }
        XML_ATTRIBUTE_NODE => {
            pUnk = create_attribute(node, (FALSE) as BOOL);
        }
        XML_TEXT_NODE => {
            pUnk = create_text(node);
        }
        XML_CDATA_SECTION_NODE => {
            pUnk = create_cdata(node);
        }
        XML_ENTITY_REF_NODE => {
            pUnk = create_doc_entity_ref(node);
        }
        XML_PI_NODE => {
            pUnk = create_pi(node);
        }
        XML_COMMENT_NODE => {
            pUnk = create_comment(node);
        }
        XML_DOCUMENT_NODE => {
            pUnk = create_domdoc(node);
        }
        XML_DOCUMENT_FRAG_NODE => {
            pUnk = create_doc_fragment(node);
        }
        XML_DTD_NODE | XML_DOCUMENT_TYPE_NODE => {
            pUnk = create_doc_type(node);
        }
        XML_ENTITY_NODE | XML_NOTATION_NODE => {
            let mut new_node: *mut unknode = core::ptr::null_mut();

            new_node = malloc(core::mem::size_of::<unknode>()) as *mut unknode;
            if new_node.is_null() {
                return core::ptr::null_mut();
            }

            (*new_node).IXMLDOMNode_iface.lpVtbl =
                core::ptr::addr_of!(unknode_vtbl) as *const IXMLDOMNodeVtbl;
            (*new_node).ref_ = 1;
            init_xmlnode(
                core::ptr::addr_of_mut!((*new_node).node),
                node,
                core::ptr::addr_of_mut!((*new_node).IXMLDOMNode_iface),
                core::ptr::null_mut(),
            );
            pUnk = core::ptr::addr_of_mut!((*new_node).IXMLDOMNode_iface) as *mut IUnknown;
        }
        _ => {
            ERR!("Called for unsupported node type %d\n", (*node).type_);
            return core::ptr::null_mut();
        }
    }

    hr = IUnknown_QueryInterface(
        pUnk,
        core::ptr::addr_of!(IID_IXMLDOMNode),
        core::ptr::addr_of_mut!(ret) as *mut LPVOID,
    );
    IUnknown_Release(pUnk);
    if hr < 0 {
        return core::ptr::null_mut();
    }
    ret
}

// COM vtable tables — generated from node.c by vtbl_gen.py
/// node.c:145 `static const ISupportErrorInfoVtbl SupportErrorInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SupportErrorInfoVtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(SupportErrorInfo_QueryInterface),
    AddRef: Some(SupportErrorInfo_AddRef),
    Release: Some(SupportErrorInfo_Release),
    InterfaceSupportsErrorInfo: Some(SupportErrorInfo_InterfaceSupportsErrorInfo),
};

/// node.c:2178 `static const IXMLDOMNodeVtbl unknode_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static unknode_vtbl: IXMLDOMNodeVtbl = IXMLDOMNodeVtbl {
    QueryInterface: Some(unknode_QueryInterface),
    AddRef: Some(unknode_AddRef),
    Release: Some(unknode_Release),
    GetTypeInfoCount: Some(unknode_GetTypeInfoCount),
    GetTypeInfo: Some(unknode_GetTypeInfo),
    GetIDsOfNames: Some(unknode_GetIDsOfNames),
    Invoke: Some(unknode_Invoke),
    get_nodeName: Some(unknode_get_nodeName),
    get_nodeValue: Some(unknode_get_nodeValue),
    put_nodeValue: Some(unknode_put_nodeValue),
    get_nodeType: Some(unknode_get_nodeType),
    get_parentNode: Some(unknode_get_parentNode),
    get_childNodes: Some(unknode_get_childNodes),
    get_firstChild: Some(unknode_get_firstChild),
    get_lastChild: Some(unknode_get_lastChild),
    get_previousSibling: Some(unknode_get_previousSibling),
    get_nextSibling: Some(unknode_get_nextSibling),
    get_attributes: Some(unknode_get_attributes),
    insertBefore: Some(unknode_insertBefore),
    replaceChild: Some(unknode_replaceChild),
    removeChild: Some(unknode_removeChild),
    appendChild: Some(unknode_appendChild),
    hasChildNodes: Some(unknode_hasChildNodes),
    get_ownerDocument: Some(unknode_get_ownerDocument),
    cloneNode: Some(unknode_cloneNode),
    get_nodeTypeString: Some(unknode_get_nodeTypeString),
    get_text: Some(unknode_get_text),
    put_text: Some(unknode_put_text),
    get_specified: Some(unknode_get_specified),
    get_definition: Some(unknode_get_definition),
    get_nodeTypedValue: Some(unknode_get_nodeTypedValue),
    put_nodeTypedValue: Some(unknode_put_nodeTypedValue),
    get_dataType: Some(unknode_get_dataType),
    put_dataType: Some(unknode_put_dataType),
    get_xml: Some(unknode_get_xml),
    transformNode: Some(unknode_transformNode),
    selectNodes: Some(unknode_selectNodes),
    selectSingleNode: Some(unknode_selectSingleNode),
    get_parsed: Some(unknode_get_parsed),
    get_namespaceURI: Some(unknode_get_namespaceURI),
    get_prefix: Some(unknode_get_prefix),
    get_baseName: Some(unknode_get_baseName),
    transformNodeToObject: Some(unknode_transformNodeToObject),
};
