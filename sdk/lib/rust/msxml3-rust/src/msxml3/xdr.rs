use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut DT_prefix: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"dt\0") };

static mut DT_href: [xmlChar; 36] = unsafe {
    ::core::mem::transmute::<[u8; 36], [xmlChar; 36]>(*b"urn:schemas-microsoft-com:datatypes\0")
};

static mut XDR_href: [xmlChar; 35] = unsafe {
    ::core::mem::transmute::<[u8; 35], [xmlChar; 35]>(*b"urn:schemas-microsoft-com:xml-data\0")
};

static mut XSD_prefix: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"xsd\0") };

static mut XSD_href: [xmlChar; 33] = unsafe {
    ::core::mem::transmute::<[u8; 33], [xmlChar; 33]>(*b"http://www.w3.org/2001/XMLSchema\0")
};

static mut xs_all: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"all\0") };

static mut xs_annotation: [xmlChar; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [xmlChar; 11]>(*b"annotation\0") };

static mut xs_any: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"any\0") };

static mut xs_anyAttribute: [xmlChar; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [xmlChar; 13]>(*b"anyAttribute\0") };

static mut xs_attribute: [xmlChar; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [xmlChar; 10]>(*b"attribute\0") };

static mut xs_AttributeType: [xmlChar; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [xmlChar; 14]>(*b"AttributeType\0") };

static mut xs_base: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"base\0") };

static mut xs_choice: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"choice\0") };

static mut xs_complexType: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"complexType\0") };

static mut xs_content: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"content\0") };

static mut xs_datatype: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"datatype\0") };

static mut xs_default: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"default\0") };

static mut xs_description: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"description\0") };

static mut xs_documentation: [xmlChar; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [xmlChar; 14]>(*b"documentation\0") };

static mut xs_element: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"element\0") };

static mut xs_ElementType: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"ElementType\0") };

static mut xs_eltOnly: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"eltOnly\0") };

static mut xs_enumeration: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"enumeration\0") };

static mut xs_extension: [xmlChar; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [xmlChar; 10]>(*b"extension\0") };

static mut xs_group: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"group\0") };

static mut xs_lax: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"lax\0") };

static mut xs_length: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"length\0") };

static mut xs_many: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"many\0") };

static mut xs_maxOccurs: [xmlChar; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [xmlChar; 10]>(*b"maxOccurs\0") };

static mut xs_minOccurs: [xmlChar; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [xmlChar; 10]>(*b"minOccurs\0") };

static mut xs_mixed: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"mixed\0") };

static mut xs_model: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"model\0") };

static mut xs_name: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"name\0") };

static mut xs_namespace: [xmlChar; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [xmlChar; 10]>(*b"namespace\0") };

static mut xs_no: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"no\0") };

static mut xs_open: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"open\0") };

static mut xs_optional: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"optional\0") };

static mut xs_order: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"order\0") };

static mut xs_processContents: [xmlChar; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"processContents\0") };

static mut xs_ref: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"ref\0") };

static mut xs_required: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"required\0") };

static mut xs_restriction: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"restriction\0") };

static mut xs_schema: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"schema\0") };

static mut xs_seq: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"seq\0") };

static mut xs_sequence: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"sequence\0") };

static mut xs_simpleContent: [xmlChar; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [xmlChar; 14]>(*b"simpleContent\0") };

static mut xs_simpleType: [xmlChar; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [xmlChar; 11]>(*b"simpleType\0") };

static mut xs_strict: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"strict\0") };

static mut xs_targetNamespace: [xmlChar; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"targetNamespace\0") };

static mut xs_textOnly: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"textOnly\0") };

static mut xs_true: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"true\0") };

static mut xs_type: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"type\0") };

static mut xs_unbounded: [xmlChar; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [xmlChar; 10]>(*b"unbounded\0") };

static mut xs_use: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"use\0") };

static mut xs_value: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"value\0") };

static mut xs_values: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"values\0") };

static mut xs_xsd_string: [xmlChar; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [xmlChar; 11]>(*b"xsd:string\0") };

pub type CONTENT_TYPE = i32;
pub const CONTENT_EMPTY: CONTENT_TYPE = 0;
pub const CONTENT_TEXTONLY: CONTENT_TYPE = 1;
pub const CONTENT_ELTONLY: CONTENT_TYPE = 2;
pub const CONTENT_MIXED: CONTENT_TYPE = 3;

pub type ORDER_TYPE = i32;
pub const ORDER_SEQ: ORDER_TYPE = 0;
pub const ORDER_MANY: ORDER_TYPE = 1;
pub const ORDER_ONE: ORDER_TYPE = 2;

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel is handled by the crate's DPRINT/WARN/ERR macros.
// FOREACH_CHILD / FOREACH_ATTR / FOREACH_NS are function-like macros; they are inlined by the functions.

static_assertions_placeholder_removed!();

unsafe extern "C" fn get_schema(node: xmlNodePtr) -> xmlNodePtr {
    return xmlDocGetRootElement((*node).doc);
}

unsafe extern "C" fn get_child(mut node: xmlNodePtr, mut name: *const xmlChar) -> xmlNodePtr {
    let mut child: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    if !node.is_null() {
        child = (*node).children as xmlNodePtr;
        while !child.is_null() {
            if (*child).type_ as core::ffi::c_uint
                == XML_ELEMENT_NODE as core::ffi::c_int as core::ffi::c_uint
            {
                if xmlStrEqual((*child).name, name) != 0 {
                    break;
                }
            }
            child = (*child).next as xmlNodePtr;
        }
    }
    return child;
}

unsafe extern "C" fn get_child_with_attr(mut node: xmlNodePtr, name: *const xmlChar, attr_ns: *const xmlChar, attr_name: *const xmlChar, attr_val: *const xmlChar) -> xmlNodePtr {
    let mut str: *mut xmlChar = core::ptr::null_mut();
    if !node.is_null() {
        node = (*node).children as xmlNodePtr;
        while !node.is_null() {
            if (*node).type_ as core::ffi::c_uint == XML_ELEMENT_NODE as core::ffi::c_int as core::ffi::c_uint {
                if xmlStrEqual((*node).name, name) != 0 {
                    str = if !attr_ns.is_null() {
                        xmlGetNsProp(node as *const xmlNode, attr_name, attr_ns)
                    } else {
                        xmlGetProp(node as *const xmlNode, attr_name)
                    };
                    if !str.is_null() {
                        if xmlStrEqual(str, attr_val) != 0 {
                            xmlFree(str as *mut core::ffi::c_void);
                            return node;
                        }
                        xmlFree(str as *mut core::ffi::c_void);
                    }
                }
            }
            node = (*node).next as xmlNodePtr;
        }
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn get_dt_ns(mut node: xmlNodePtr) -> xmlNsPtr {
    let mut ns: xmlNsPtr = core::ptr::null_mut();
    node = get_schema(node);
    assert!(!node.is_null());
    ns = (*node).nsDef as xmlNsPtr;
    while !ns.is_null() {
        if xmlStrEqual((*ns).href, core::ptr::addr_of!(DT_href) as *const xmlChar) != 0 {
            break;
        }
        ns = (*ns).next as xmlNsPtr;
    }
    return ns;
}

unsafe extern "C" fn get_dt_type(mut xdr: xmlNodePtr) -> *mut xmlChar {
    let mut str: *mut xmlChar = xmlGetNsProp(
        xdr as *const xmlNode,
        &raw const xs_type as *const xmlChar,
        &raw const DT_href as *const xmlChar,
    );
    if str.is_null() {
        let mut datatype: xmlNodePtr = get_child(xdr, &raw const xs_datatype as *const xmlChar);
        if !datatype.is_null() {
            str = xmlGetNsProp(
                datatype as *const xmlNode,
                &raw const xs_type as *const xmlChar,
                &raw const DT_href as *const xmlChar,
            );
        }
    }
    return str;
}

unsafe extern "C" fn get_attr_val(attr: xmlAttrPtr) -> *mut xmlChar {
    return xmlNodeGetContent(attr as xmlNodePtr as *const xmlNode);
}

unsafe extern "C" fn add_any_child(mut parent: xmlNodePtr, mut set_occurs: BOOL) -> xmlNodePtr {
    let mut child: xmlNodePtr = xmlNewChild(
        parent,
        ::core::ptr::null_mut::<xmlNs>(),
        &raw const xs_any as *const xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    if set_occurs != 0 {
        let _ = BAD_CAST;
        xmlSetProp(
            child,
            &raw const xs_minOccurs as *const xmlChar,
            b"0\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        );
        xmlSetProp(
            child,
            &raw const xs_maxOccurs as *const xmlChar,
            &raw const xs_unbounded as *const xmlChar,
        );
    }
    xmlSetProp(
        child,
        &raw const xs_processContents as *const xmlChar,
        &raw const xs_strict as *const xmlChar,
    );
    return child;
}

unsafe extern "C" fn add_anyAttribute_child(parent: xmlNodePtr) -> xmlNodePtr {
    let mut child: xmlNodePtr = xmlNewChild(
        parent,
        core::ptr::null_mut::<xmlNs>(),
        xs_anyAttribute.as_ptr(),
        core::ptr::null::<xmlChar>(),
    );
    xmlSetProp(
        child,
        xs_processContents.as_ptr(),
        xs_lax.as_ptr(),
    );
    return child;
}

unsafe extern "C" fn copy_prop_ignore_ns(mut xdr_attr: xmlAttrPtr, mut node: xmlNodePtr) -> xmlAttrPtr {
    let mut str: *mut xmlChar = get_attr_val(xdr_attr);
    let mut attr: xmlAttrPtr = xmlSetProp(node, (*xdr_attr).name, str);
    xmlFree(str);
    return attr;
}

unsafe extern "C" fn XDR_A_default(xdr_attr: xmlAttrPtr, node: xmlNodePtr) -> xmlAttrPtr {
    // TRACE("(%p, %p)\n", xdr_attr, node);
    copy_prop_ignore_ns(xdr_attr, node)
}

unsafe extern "C" fn XDR_A_dt_type(mut xdr_attr: xmlAttrPtr, mut node: xmlNodePtr) -> xmlAttrPtr {
    let mut str: *mut xmlChar = get_attr_val(xdr_attr);
    let mut attr: xmlAttrPtr = core::ptr::null_mut::<xmlAttr>();
    WINE_TRACE!("(%p, %p)\n", xdr_attr, node);
    if xmlStrEqual(str, &raw const xs_enumeration as *const xmlChar) != 0 {
        attr = core::ptr::null_mut::<xmlAttr>();
    } else {
        attr = xmlSetNsProp(
            node,
            get_dt_ns(node),
            &raw const DT_prefix as *const xmlChar,
            str,
        );
    }
    xmlFree(str as *mut core::ffi::c_void);
    return attr;
}

unsafe extern "C" fn XDR_A_maxOccurs(xdr_attr: xmlAttrPtr, node: xmlNodePtr) -> xmlAttrPtr {
    let mut str: *mut xmlChar = get_attr_val(xdr_attr);
    let mut attr: xmlAttrPtr;
    let _ = BAD_CAST;

    if xmlStrEqual(str, b"*\0".as_ptr() as *mut xmlChar) != 0 {
        attr = xmlSetProp(
            node,
            &raw const xs_maxOccurs as *const xmlChar,
            &raw const xs_unbounded as *const xmlChar,
        );
    } else {
        attr = copy_prop_ignore_ns(xdr_attr, node);
    }

    xmlFree(str);
    return attr;
}

unsafe extern "C" fn XDR_A_minOccurs(xdr_attr: xmlAttrPtr, node: xmlNodePtr) -> xmlAttrPtr {
    // TRACE("(%p, %p)\n", xdr_attr, node);
    copy_prop_ignore_ns(xdr_attr, node)
}

unsafe extern "C" fn XDR_A_name(xdr_attr: xmlAttrPtr, node: xmlNodePtr) -> xmlAttrPtr {
    // TRACE("(%p, %p)\n", xdr_attr, node);
    copy_prop_ignore_ns(xdr_attr, node)
}

unsafe extern "C" fn XDR_A_type(mut xdr_attr: xmlAttrPtr, mut node: xmlNodePtr) -> xmlAttrPtr {
    let mut str: *mut xmlChar = get_attr_val(xdr_attr);
    let mut attr: xmlAttrPtr = xmlSetProp(node, xs_ref.as_ptr() as *const xmlChar, str);
    TRACE!("(%p, %p)\n", xdr_attr, node);
    xmlFree(str as *mut core::ffi::c_void);
    return attr;
}

unsafe extern "C" fn XDR_A_required(mut xdr_attr: xmlAttrPtr, mut node: xmlNodePtr) -> xmlAttrPtr {
    let mut str: *mut xmlChar = get_attr_val(xdr_attr);
    let mut attr: xmlAttrPtr = core::ptr::null_mut::<xmlAttr>();
    WINE_TRACE!("(%p, %p)\n", xdr_attr, node);
    if xmlStrEqual(str, &raw const xs_no as *const xmlChar) != 0 {
        attr = xmlSetProp(
            node,
            &raw const xs_use as *const xmlChar,
            &raw const xs_optional as *const xmlChar,
        );
    } else {
        attr = xmlSetProp(
            node,
            &raw const xs_use as *const xmlChar,
            &raw const xs_required as *const xmlChar,
        );
    }
    xmlFree(str as *mut ::core::ffi::c_void);
    return attr;
}

unsafe extern "C" fn XDR_E_description(mut xdr: xmlNodePtr, mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut xsd_node: xmlNodePtr = xmlNewChild(
        parent,
        core::ptr::null_mut(),
        &raw const xs_annotation as *const xmlChar,
        core::ptr::null(),
    );
    let mut xdr_attr: xmlAttrPtr = core::ptr::null_mut();

    TRACE!("(%p, %p)\n", xdr, parent);

    xmlNewChild(
        xsd_node,
        core::ptr::null_mut(),
        &raw const xs_documentation as *const xmlChar,
        (*xdr).content,
    );

    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        xmlCopyProp(xsd_node, xdr_attr);
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }
    return xsd_node;
}

unsafe extern "C" fn XDR_E_AttributeType(mut xdr: xmlNodePtr, mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut str: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut type_0: *mut xmlChar = get_dt_type(xdr);
    let mut xsd_node: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut xsd_child: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut xdr_child: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut xdr_attr: xmlAttrPtr = core::ptr::null_mut::<xmlAttr>();

    TRACE!("(%p, %p)\n", xdr, parent);

    xsd_node = xmlNewChild(
        parent,
        core::ptr::null_mut::<xmlNs>(),
        &raw const xs_attribute as *const xmlChar,
        core::ptr::null::<xmlChar>(),
    );

    if !type_0.is_null()
        && xmlStrEqual(type_0, &raw const xs_enumeration as *const xmlChar) != 0
    {
        let mut tmp: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
        let mut tokBegin: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
        let mut tokEnd: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
        let mut xsd_enum: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
        xsd_child = xmlNewChild(
            xsd_node,
            core::ptr::null_mut::<xmlNs>(),
            &raw const xs_simpleType as *const xmlChar,
            core::ptr::null::<xmlChar>(),
        );
        xsd_child = xmlNewChild(
            xsd_child,
            core::ptr::null_mut::<xmlNs>(),
            &raw const xs_restriction as *const xmlChar,
            core::ptr::null::<xmlChar>(),
        );
        xmlSetProp(
            xsd_child,
            &raw const xs_base as *const xmlChar,
            &raw const xs_xsd_string as *const xmlChar,
        );

        str = xmlGetNsProp(
            xdr as *const xmlNode,
            &raw const xs_values as *const xmlChar,
            &raw const DT_href as *const xmlChar,
        );
        tokBegin = str;
        while !tokBegin.is_null() && *tokBegin != 0 {
            while *tokBegin != 0 && isspace(*tokBegin as core::ffi::c_int) != 0 {
                tokBegin = tokBegin.offset(1);
            }
            tokEnd = tokBegin;
            while *tokEnd != 0 && isspace(*tokEnd as core::ffi::c_int) == 0 {
                tokEnd = tokEnd.offset(1);
            }
            if tokEnd == tokBegin {
                break;
            }
            xsd_enum = xmlNewChild(
                xsd_child,
                core::ptr::null_mut::<xmlNs>(),
                &raw const xs_enumeration as *const xmlChar,
                core::ptr::null::<xmlChar>(),
            );
            tmp = xmlStrndup(
                tokBegin,
                tokEnd.offset_from(tokBegin) as core::ffi::c_int,
            );
            xmlSetProp(
                xsd_enum,
                &raw const xs_value as *const xmlChar,
                tmp,
            );
            xmlFree(tmp as *mut core::ffi::c_void);
            tokBegin = tokEnd;
        }
        xmlFree(str as *mut core::ffi::c_void);
    } else if !type_0.is_null() {
        let _fact0 = BAD_CAST;
        str = xmlStrdup(&raw const DT_prefix as *const xmlChar);
        str = xmlStrcat(
            str,
            b":\0" as *const u8 as *const core::ffi::c_char as *mut xmlChar,
        );
        str = xmlStrcat(str, type_0);
        xmlSetProp(
            xsd_node,
            &raw const xs_type as *const xmlChar,
            str,
        );
        xmlFree(str as *mut core::ffi::c_void);
    }
    xmlFree(type_0 as *mut core::ffi::c_void);

    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        if xmlStrEqual((*xdr_attr).name, &raw const xs_default as *const xmlChar) != 0 {
            XDR_A_default(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_name as *const xmlChar) != 0 {
            XDR_A_name(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_type as *const xmlChar) != 0
            && (*xdr_attr).ns == get_dt_ns(xdr)
        {
            XDR_A_dt_type(xdr_attr, xsd_node);
        } else if !(xmlStrEqual((*xdr_attr).name, &raw const xs_values as *const xmlChar) != 0
            && (*xdr_attr).ns == get_dt_ns(xdr))
        {
            if xmlStrEqual((*xdr_attr).name, &raw const xs_required as *const xmlChar) != 0 {
                XDR_A_required(xdr_attr, xsd_node);
            } else {
                xmlCopyProp(xsd_node, xdr_attr);
            }
        }
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }

    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as core::ffi::c_uint == XML_ELEMENT_NODE as core::ffi::c_int as core::ffi::c_uint {
            if xmlStrEqual((*xdr_child).name, &raw const xs_datatype as *const xmlChar) != 0 {
                // already handled
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_description as *const xmlChar) != 0 {
                XDR_E_description(xdr_child, xsd_node);
            } else {
                FIXME!("unexpected child <%s>\n", (*xdr_child).name);
            }
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }

    return xsd_node;
}

unsafe extern "C" fn XDR_E_attribute(mut xdr: xmlNodePtr, mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut str: *mut xmlChar =
        xmlGetProp(xdr as *const xmlNode, &raw const xs_type as *const xmlChar);
    let mut xsd_node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xdr_child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xdr_attrType: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xdr_attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    WINE_TRACE!("(%p, %p)\n", xdr, parent);
    xdr_attrType = get_child_with_attr(
        (*xdr).parent as xmlNodePtr,
        &raw const xs_AttributeType as *const xmlChar,
        ::core::ptr::null::<xmlChar>(),
        &raw const xs_name as *const xmlChar,
        str,
    );
    xmlFree(str as *mut ::core::ffi::c_void);
    if !xdr_attrType.is_null() {
        xsd_node = XDR_E_AttributeType(xdr_attrType, parent);
    } else {
        xsd_node = xmlNewChild(
            parent,
            ::core::ptr::null_mut::<xmlNs>(),
            &raw const xs_attribute as *const xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
    }
    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        if xmlStrEqual((*xdr_attr).name, &raw const xs_default as *const xmlChar) != 0 {
            XDR_A_default(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_type as *const xmlChar) != 0
            && xdr_attrType.is_null()
        {
            XDR_A_type(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_required as *const xmlChar) != 0 {
            XDR_A_required(xdr_attr, xsd_node);
        } else {
            xmlCopyProp(xsd_node, xdr_attr);
        }
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }
    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            WINE_FIXME!("unexpected child <%s>\n", (*xdr_child).name);
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }
    return xsd_node;
}

unsafe extern "C" fn XDR_E_element(mut xdr: xmlNodePtr, mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut xdr_child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xsd_node: xmlNodePtr = xmlNewChild(
        parent,
        ::core::ptr::null_mut::<xmlNs>(),
        &raw const xs_element as *const xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    let mut xdr_attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        if xmlStrEqual((*xdr_attr).name, &raw const xs_type as *const xmlChar) != 0 {
            XDR_A_type(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_maxOccurs as *const xmlChar) != 0 {
            XDR_A_maxOccurs(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_minOccurs as *const xmlChar) != 0 {
            XDR_A_minOccurs(xdr_attr, xsd_node);
        } else {
            xmlCopyProp(xsd_node, xdr_attr);
        }
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }
    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            WINE_FIXME!("unexpected child <%s>\n", (*xdr_child).name);
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }
    return xsd_node;
}

unsafe extern "C" fn XDR_E_group(xdr: xmlNodePtr, parent: xmlNodePtr) -> xmlNodePtr {
    let mut xdr_child: xmlNodePtr = core::ptr::null_mut();
    let mut xsd_node: xmlNodePtr = core::ptr::null_mut();
    let mut str: *mut xmlChar =
        xmlGetProp(xdr as *const xmlNode, &raw const xs_order as *const xmlChar);
    let mut xdr_attr: xmlAttrPtr = core::ptr::null_mut();

    TRACE!("(%p, %p)\n", xdr, parent);

    if str.is_null()
        || xmlStrEqual(str, &raw const xs_seq as *const xmlChar) != 0
    {
        xsd_node = xmlNewChild(
            parent,
            core::ptr::null_mut::<xmlNs>(),
            &raw const xs_sequence as *const xmlChar,
            core::ptr::null::<xmlChar>(),
        );
    } else if xmlStrEqual(str, &raw const xs_many as *const xmlChar) != 0 {
        xsd_node = xmlNewChild(
            parent,
            core::ptr::null_mut::<xmlNs>(),
            &raw const xs_choice as *const xmlChar,
            core::ptr::null::<xmlChar>(),
        );
    } else {
        /* one */
        xsd_node = xmlNewChild(
            parent,
            core::ptr::null_mut::<xmlNs>(),
            &raw const xs_all as *const xmlChar,
            core::ptr::null::<xmlChar>(),
        );
    }
    xmlFree(str as *mut core::ffi::c_void);

    /* FOREACH_ATTR(xdr, xdr_attr) */
    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        if xmlStrEqual((*xdr_attr).name, &raw const xs_order as *const xmlChar) != 0 {
            /* already handled */
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_model as *const xmlChar)
            != 0
        {
            /* ignored */
        } else if xmlStrEqual(
            (*xdr_attr).name,
            &raw const xs_maxOccurs as *const xmlChar,
        ) != 0
        {
            XDR_A_maxOccurs(xdr_attr, xsd_node);
        } else if xmlStrEqual(
            (*xdr_attr).name,
            &raw const xs_minOccurs as *const xmlChar,
        ) != 0
        {
            XDR_A_minOccurs(xdr_attr, xsd_node);
        } else {
            xmlCopyProp(xsd_node, xdr_attr);
        }
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }

    /* FOREACH_CHILD(xdr, xdr_child) */
    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if xmlStrEqual(
                (*xdr_child).name,
                &raw const xs_description as *const xmlChar,
            ) != 0
            {
                XDR_E_description(xdr_child, xsd_node);
            } else if xmlStrEqual(
                (*xdr_child).name,
                &raw const xs_element as *const xmlChar,
            ) != 0
            {
                XDR_E_element(xdr_child, xsd_node);
            }
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }

    return xsd_node;
}

unsafe extern "C" fn XDR_E_ElementType(mut xdr: xmlNodePtr, mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut str: *mut xmlChar = core::ptr::null_mut();
    let mut type_0: *mut xmlChar = get_dt_type(xdr);
    let mut is_open: BOOL = (TRUE as i32);
    let mut n_attributes: ::core::ffi::c_int = 0;
    let mut n_elements: ::core::ffi::c_int = 0;
    let mut n_groups: ::core::ffi::c_int = 0;
    let mut content: CONTENT_TYPE = CONTENT_EMPTY;
    let mut order: ORDER_TYPE = ORDER_SEQ;
    let mut xsd_node: xmlNodePtr = core::ptr::null_mut();
    let mut xsd_type: xmlNodePtr = core::ptr::null_mut();
    let mut xsd_child: xmlNodePtr = core::ptr::null_mut();
    let mut xdr_child: xmlNodePtr = core::ptr::null_mut();
    let mut xdr_attr: xmlAttrPtr = core::ptr::null_mut();
    let mut dt_ns: xmlNsPtr = get_dt_ns(parent);

    str = xmlGetProp(xdr as *const xmlNode, &raw const xs_model as *const xmlChar);
    if !str.is_null() && xmlStrEqual(str, &raw const xs_open as *const xmlChar) == 0 {
        is_open = (FALSE as i32);
    }
    xmlFree(str as *mut ::core::ffi::c_void);

    if !type_0.is_null() {
        content = CONTENT_TEXTONLY;
    } else {
        str = xmlGetProp(xdr as *const xmlNode, &raw const xs_content as *const xmlChar);
        if str.is_null() || xmlStrEqual(str, &raw const xs_mixed as *const xmlChar) != 0 {
            content = CONTENT_MIXED;
        } else if xmlStrEqual(str, &raw const xs_eltOnly as *const xmlChar) != 0 {
            content = CONTENT_ELTONLY;
        } else if xmlStrEqual(str, &raw const xs_textOnly as *const xmlChar) != 0 {
            content = CONTENT_TEXTONLY;
        } else {
            content = CONTENT_EMPTY;
        }
        xmlFree(str as *mut ::core::ffi::c_void);
    }

    str = xmlGetProp(xdr as *const xmlNode, &raw const xs_order as *const xmlChar);
    if str.is_null() || xmlStrEqual(str, &raw const xs_seq as *const xmlChar) != 0 {
        order = ORDER_SEQ;
    } else if xmlStrEqual(str, &raw const xs_many as *const xmlChar) != 0 {
        order = ORDER_MANY;
    } else {
        order = ORDER_ONE;
        is_open = (FALSE as i32);
    }
    xmlFree(str as *mut ::core::ffi::c_void);

    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if xmlStrEqual((*xdr_child).name, &raw const xs_element as *const xmlChar) != 0 {
                n_elements += 1;
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_group as *const xmlChar) != 0 {
                n_groups += 1;
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_attribute as *const xmlChar) != 0 {
                n_attributes += 1;
            }
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }

    xsd_node = xmlNewChild(
        parent,
        core::ptr::null_mut(),
        &raw const xs_element as *const xmlChar,
        core::ptr::null(),
    );
    assert!(!xsd_node.is_null());
    match (content as ::core::ffi::c_uint) as i32 {
        CONTENT_MIXED | CONTENT_ELTONLY => {
            let mut xsd_base: xmlNodePtr = core::ptr::null_mut();
            xsd_type = xmlNewChild(
                xsd_node,
                core::ptr::null_mut(),
                &raw const xs_complexType as *const xmlChar,
                core::ptr::null(),
            );

            if content as ::core::ffi::c_uint == CONTENT_MIXED as ::core::ffi::c_uint {
                xmlSetProp(
                    xsd_type,
                    &raw const xs_mixed as *const xmlChar,
                    &raw const xs_true as *const xmlChar,
                );
            }

            if is_open != 0 {
                xsd_base = xmlNewChild(
                    xsd_type,
                    core::ptr::null_mut(),
                    &raw const xs_sequence as *const xmlChar,
                    core::ptr::null(),
                );
            } else {
                xsd_base = xsd_type;
            }

            if is_open != 0 && n_elements < 2 && n_groups == 0 {
                xdr_child = get_child(xdr, &raw const xs_element as *const xmlChar);
                if !xdr_child.is_null() {
                    xsd_child = XDR_E_element(xdr_child, xsd_base);
                    xmlUnsetProp(xsd_child, &raw const xs_maxOccurs as *const xmlChar);
                }
            } else {
                match (order as ::core::ffi::c_uint) as i32 {
                    ORDER_SEQ => {
                        xsd_child = xmlNewChild(
                            xsd_base,
                            core::ptr::null_mut(),
                            &raw const xs_sequence as *const xmlChar,
                            core::ptr::null(),
                        );
                    }
                    ORDER_MANY => {
                        xsd_child = xmlNewChild(
                            xsd_base,
                            core::ptr::null_mut(),
                            &raw const xs_choice as *const xmlChar,
                            core::ptr::null(),
                        );
                        xmlSetProp(
                            xsd_child,
                            &raw const xs_maxOccurs as *const xmlChar,
                            &raw const xs_unbounded as *const xmlChar,
                        );
                    }
                    ORDER_ONE => {
                        xsd_child = xmlNewChild(
                            xsd_base,
                            core::ptr::null_mut(),
                            &raw const xs_all as *const xmlChar,
                            core::ptr::null(),
                        );
                    }
                    _ => {}
                }

                xdr_child = (*xdr).children as xmlNodePtr;
                while !xdr_child.is_null() {
                    if (*xdr_child).type_ as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        if xmlStrEqual((*xdr_child).name, &raw const xs_element as *const xmlChar) != 0 {
                            XDR_E_element(xdr_child, xsd_child);
                        } else if xmlStrEqual((*xdr_child).name, &raw const xs_group as *const xmlChar) != 0 {
                            XDR_E_group(xdr_child, xsd_child);
                        }
                    }
                    xdr_child = (*xdr_child).next as xmlNodePtr;
                }
            }

            if n_attributes != 0 {
                xdr_child = (*xdr).children as xmlNodePtr;
                while !xdr_child.is_null() {
                    if (*xdr_child).type_ as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        if xmlStrEqual((*xdr_child).name, &raw const xs_attribute as *const xmlChar) != 0 {
                            XDR_E_attribute(xdr_child, xsd_type);
                        }
                    }
                    xdr_child = (*xdr_child).next as xmlNodePtr;
                }
            }

            if is_open != 0 {
                add_any_child(xsd_base, (TRUE) as BOOL);
                add_anyAttribute_child(xsd_type);
            }
        }
        CONTENT_TEXTONLY => {
            if is_open != 0 {
                xsd_type = xmlNewChild(
                    xsd_node,
                    core::ptr::null_mut(),
                    &raw const xs_complexType as *const xmlChar,
                    core::ptr::null(),
                );
                if !type_0.is_null() {
                    xsd_child = xmlNewChild(
                        xsd_type,
                        core::ptr::null_mut(),
                        &raw const xs_simpleContent as *const xmlChar,
                        core::ptr::null(),
                    );
                    xsd_child = xmlNewChild(
                        xsd_child,
                        core::ptr::null_mut(),
                        &raw const xs_extension as *const xmlChar,
                        core::ptr::null(),
                    );
                    str = xmlStrdup(&raw const DT_prefix as *const xmlChar);
                    str = xmlStrcat(
                        str,
                        concat!(BAD_CAST, ":\0").as_ptr() as *mut xmlChar,
                    );
                    str = xmlStrcat(str, type_0);
                    xmlSetProp(xsd_child, &raw const xs_base as *const xmlChar, str);
                    xmlFree(str as *mut ::core::ffi::c_void);
                    assert!(!dt_ns.is_null());
                    xmlSetNsProp(
                        xsd_node,
                        dt_ns,
                        &raw const DT_prefix as *const xmlChar,
                        type_0,
                    );
                } else {
                    xmlSetProp(
                        xsd_type,
                        &raw const xs_mixed as *const xmlChar,
                        &raw const xs_true as *const xmlChar,
                    );
                    xsd_child = xmlNewChild(
                        xsd_type,
                        core::ptr::null_mut(),
                        &raw const xs_choice as *const xmlChar,
                        core::ptr::null(),
                    );
                    xmlSetProp(
                        xsd_child,
                        &raw const xs_minOccurs as *const xmlChar,
                        concat!(BAD_CAST, "0\0").as_ptr() as *mut xmlChar,
                    );
                    xmlSetProp(
                        xsd_child,
                        &raw const xs_maxOccurs as *const xmlChar,
                        &raw const xs_unbounded as *const xmlChar,
                    );
                    xsd_child = add_any_child(xsd_child, (FALSE) as BOOL);
                    xmlSetProp(
                        xsd_child,
                        &raw const xs_namespace as *const xmlChar,
                        concat!(BAD_CAST, "##other\0").as_ptr() as *mut xmlChar,
                    );
                    xsd_child = xsd_type;
                }

                if n_attributes != 0 {
                    xdr_child = (*xdr).children as xmlNodePtr;
                    while !xdr_child.is_null() {
                        if (*xdr_child).type_ as ::core::ffi::c_uint
                            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            if xmlStrEqual((*xdr_child).name, &raw const xs_attribute as *const xmlChar) != 0 {
                                XDR_E_attribute(xdr_child, xsd_child);
                            }
                        }
                        xdr_child = (*xdr_child).next as xmlNodePtr;
                    }
                }

                xmlNewChild(
                    xsd_child,
                    core::ptr::null_mut(),
                    &raw const xs_anyAttribute as *const xmlChar,
                    core::ptr::null(),
                );
            } else if n_attributes == 0 {
                if !type_0.is_null() {
                    str = xmlStrdup(&raw const DT_prefix as *const xmlChar);
                    str = xmlStrcat(
                        str,
                        concat!(BAD_CAST, ":\0").as_ptr() as *mut xmlChar,
                    );
                    str = xmlStrcat(str, type_0);
                    xmlSetProp(xsd_node, &raw const xs_type as *const xmlChar, str);
                    xmlFree(str as *mut ::core::ffi::c_void);
                    str = core::ptr::null_mut();
                    xmlSetNsProp(
                        xsd_node,
                        dt_ns,
                        &raw const DT_prefix as *const xmlChar,
                        type_0,
                    );
                } else {
                    xmlSetProp(
                        xsd_node,
                        &raw const xs_type as *const xmlChar,
                        &raw const xs_xsd_string as *const xmlChar,
                    );
                }
            } else {
                xsd_type = xmlNewChild(
                    xsd_node,
                    core::ptr::null_mut(),
                    &raw const xs_complexType as *const xmlChar,
                    core::ptr::null(),
                );
                xsd_child = xmlNewChild(
                    xsd_type,
                    core::ptr::null_mut(),
                    &raw const xs_simpleContent as *const xmlChar,
                    core::ptr::null(),
                );
                xsd_child = xmlNewChild(
                    xsd_child,
                    core::ptr::null_mut(),
                    &raw const xs_extension as *const xmlChar,
                    core::ptr::null(),
                );
                xmlSetProp(
                    xsd_child,
                    &raw const xs_base as *const xmlChar,
                    &raw const xs_xsd_string as *const xmlChar,
                );

                xdr_child = (*xdr).children as xmlNodePtr;
                while !xdr_child.is_null() {
                    if (*xdr_child).type_ as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        if xmlStrEqual((*xdr_child).name, &raw const xs_attribute as *const xmlChar) != 0 {
                            XDR_E_attribute(xdr_child, xsd_child);
                        }
                    }
                    xdr_child = (*xdr_child).next as xmlNodePtr;
                }
            }
        }
        CONTENT_EMPTY => {
            if n_attributes != 0 {
                xsd_type = xmlNewChild(
                    xsd_node,
                    core::ptr::null_mut(),
                    &raw const xs_complexType as *const xmlChar,
                    core::ptr::null(),
                );

                xdr_child = (*xdr).children as xmlNodePtr;
                while !xdr_child.is_null() {
                    if (*xdr_child).type_ as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        if xmlStrEqual((*xdr_child).name, &raw const xs_attribute as *const xmlChar) != 0 {
                            XDR_E_attribute(xdr_child, xsd_type);
                        }
                    }
                    xdr_child = (*xdr_child).next as xmlNodePtr;
                }
            } else {
                xsd_type = xmlNewChild(
                    xsd_node,
                    core::ptr::null_mut(),
                    &raw const xs_simpleType as *const xmlChar,
                    core::ptr::null(),
                );
                xsd_child = xmlNewChild(
                    xsd_type,
                    core::ptr::null_mut(),
                    &raw const xs_restriction as *const xmlChar,
                    core::ptr::null(),
                );
                xmlSetProp(
                    xsd_child,
                    &raw const xs_base as *const xmlChar,
                    &raw const xs_xsd_string as *const xmlChar,
                );
                xsd_child = xmlNewChild(
                    xsd_child,
                    core::ptr::null_mut(),
                    &raw const xs_length as *const xmlChar,
                    core::ptr::null(),
                );
                xmlSetProp(
                    xsd_child,
                    &raw const xs_value as *const xmlChar,
                    concat!(BAD_CAST, "0\0").as_ptr() as *mut xmlChar,
                );
            }
        }
        _ => {}
    }
    xmlFree(type_0 as *mut ::core::ffi::c_void);

    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        if xmlStrEqual((*xdr_attr).name, &raw const xs_content as *const xmlChar) != 0 {
            ; /* already handled */
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_name as *const xmlChar) != 0 {
            XDR_A_name(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_type as *const xmlChar) != 0
            && (*xdr_attr).ns == get_dt_ns(xdr)
        {
            XDR_A_dt_type(xdr_attr, xsd_node);
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_model as *const xmlChar) != 0 {
            ; /* already handled */
        } else if xmlStrEqual((*xdr_attr).name, &raw const xs_order as *const xmlChar) != 0 {
            ; /* already handled */
        } else {
            xmlCopyProp(xsd_node, xdr_attr);
        }
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }

    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if xmlStrEqual((*xdr_child).name, &raw const xs_attribute as *const xmlChar) != 0 {
                ; /* already handled */
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_AttributeType as *const xmlChar) != 0 {
                ; /* handled through XDR_E_attribute when parent is not <Schema> */
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_datatype as *const xmlChar) != 0 {
                ; /* already handled */
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_description as *const xmlChar) != 0 {
                XDR_E_description(xdr_child, xsd_node);
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_element as *const xmlChar) != 0 {
                ; /* already handled */
            } else if xmlStrEqual((*xdr_child).name, &raw const xs_group as *const xmlChar) != 0 {
                ; /* already handled */
            } else {
                FIXME!("unexpected child <%s>\n", (*xdr_child).name);
            }
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }

    return xsd_node;
}

unsafe extern "C" fn XDR_E_Schema(
    xdr: xmlNodePtr,
    parent: xmlNodePtr,
    nsURI: *const xmlChar,
) -> xmlNodePtr {
    let mut xsd_node: xmlNodePtr = core::ptr::null_mut();
    let mut xdr_child: xmlNodePtr = core::ptr::null_mut();
    let mut ns: xmlNsPtr = core::ptr::null_mut();
    let mut xdr_ns: xmlNsPtr = core::ptr::null_mut();
    let mut xdr_attr: xmlAttrPtr = core::ptr::null_mut();

    TRACE!("(%p, %p)\n", xdr, parent);

    xsd_node = xmlNewDocNode(
        parent as xmlDocPtr,
        core::ptr::null_mut(),
        &raw const xs_schema as *const xmlChar,
        core::ptr::null(),
    );
    xmlDocSetRootElement(parent as xmlDocPtr, xsd_node);
    if !(!xsd_node.is_null()) {
        _assert(
            b"xsd_node != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"xdr.c\0" as *const u8 as *const ::core::ffi::c_char,
            768 as ::core::ffi::c_uint,
        );
    }

    if !nsURI.is_null() && *nsURI as ::core::ffi::c_int != 0 {
        xmlNewNs(xsd_node, nsURI, core::ptr::null());
    }
    ns = xmlNewNs(
        xsd_node,
        &raw const XSD_href as *const xmlChar,
        &raw const XSD_prefix as *const xmlChar,
    );
    if !(!ns.is_null()) {
        _assert(
            b"ns != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"xdr.c\0" as *const u8 as *const ::core::ffi::c_char,
            772 as ::core::ffi::c_uint,
        );
    }

    xmlSetNs(xsd_node, ns);

    if !nsURI.is_null() && *nsURI as ::core::ffi::c_int != 0 {
        xmlSetProp(
            xsd_node,
            &raw const xs_targetNamespace as *const xmlChar,
            nsURI,
        );
    }

    xdr_ns = (*xdr).nsDef as xmlNsPtr;
    while !xdr_ns.is_null() {
        if !(!(*xdr_ns).href.is_null()) {
            _assert(
                b"xdr_ns->href != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"xdr.c\0" as *const u8 as *const ::core::ffi::c_char,
                781 as ::core::ffi::c_uint,
            );
        }
        if xmlStrEqual((*xdr_ns).href, &raw const XDR_href as *const xmlChar) != 0 {
            /* ignored */
        } else if !(*xdr_ns).prefix.is_null() {
            xmlNewNs(xsd_node, (*xdr_ns).href, (*xdr_ns).prefix);
        } else {
            FIXME!("unexpected default xmlns: %s\n", (*xdr_ns).href);
        }
        xdr_ns = (*xdr_ns).next as xmlNsPtr;
    }

    xdr_attr = (*xdr).properties as xmlAttrPtr;
    while !xdr_attr.is_null() {
        xmlCopyProp(xsd_node, xdr_attr);
        xdr_attr = (*xdr_attr).next as xmlAttrPtr;
    }

    xdr_child = (*xdr).children as xmlNodePtr;
    while !xdr_child.is_null() {
        if (*xdr_child).type_ as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if xmlStrEqual(
                (*xdr_child).name,
                &raw const xs_AttributeType as *const xmlChar,
            ) != 0
            {
                XDR_E_AttributeType(xdr_child, xsd_node);
            } else if xmlStrEqual(
                (*xdr_child).name,
                &raw const xs_description as *const xmlChar,
            ) != 0
            {
                XDR_E_description(xdr_child, xsd_node);
            } else if xmlStrEqual(
                (*xdr_child).name,
                &raw const xs_ElementType as *const xmlChar,
            ) != 0
            {
                XDR_E_ElementType(xdr_child, xsd_node);
            } else {
                FIXME!("unexpected child <%s>\n", (*xdr_child).name);
            }
        }
        xdr_child = (*xdr_child).next as xmlNodePtr;
    }

    return xsd_node;
}
#[no_mangle]
pub unsafe extern "C" fn XDR_to_XSD_doc(mut xdr_doc: xmlDocPtr, mut nsURI: *const xmlChar) -> xmlDocPtr {
    let mut xsd_doc: xmlDocPtr = xmlNewDoc(core::ptr::null::<xmlChar>());
    WINE_TRACE!("(%p)\n", xdr_doc);
    XDR_E_Schema(
        get_schema(xdr_doc as xmlNodePtr),
        xsd_doc as xmlNodePtr,
        nsURI,
    );
    return xsd_doc;
}
