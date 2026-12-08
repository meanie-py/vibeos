use crate::mshtml::htmlnode::HTMLDOMNode_Init;
use crate::mshtml::htmlnode::HTMLDOMNode_QI;
use crate::mshtml::htmlnode::HTMLDOMNode_destructor;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlnode::get_node;
use crate::mshtml::dispex::init_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLDOMTextNode_cpc: [cpc_entry_t; 1] = [cpc_entry_t {
    riid: ::core::ptr::null::<IID>(),
    desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
}];

static mut HTMLDOMTextNode_iface_tids: [tid_t; 5] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLDOMTextNode_tid,
    IHTMLDOMTextNode2_tid,
    NULL_tid,
];

static mut HTMLDOMTextNode_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLDOMTextNode_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLDOMTextNode_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLDOMTextNode {
    pub node: HTMLDOMNode,
    pub IHTMLDOMTextNode_iface: IHTMLDOMTextNode,
    pub IHTMLDOMTextNode2_iface: IHTMLDOMTextNode2,
    pub nstext: *mut nsIDOMText,
}

unsafe extern "system" fn HTMLDOMTextNode_QueryInterface(
    iface: *mut IHTMLDOMTextNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLDOMTextNode_AddRef(iface: *mut IHTMLDOMTextNode) -> ULONG {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLDOMTextNode_Release(iface: *mut IHTMLDOMTextNode) -> ULONG {
    let This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLDOMTextNode_GetTypeInfoCount(iface: *mut IHTMLDOMTextNode, pctinfo: *mut UINT32) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDOMTextNode_GetTypeInfo(
    iface: *mut IHTMLDOMTextNode,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLDOMTextNode_GetIDsOfNames(
    mut iface: *mut IHTMLDOMTextNode,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*This).node.event_target.dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLDOMTextNode_Invoke(iface: *mut IHTMLDOMTextNode, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).node.event_target.dispex.IDispatchEx_iface,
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
unsafe extern "system" fn HTMLDOMTextNode_put_data(iface: *mut IHTMLDOMTextNode, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0"
                as *const u8 as *const i8,
            b"HTMLDOMTextNode_put_data\0" as *const u8 as *const i8,
            93 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMText_SetData((*This).nstext, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    return if NS_SUCCEEDED(nsres) {
        S_OK
    } else {
        E_FAIL
    };
}

unsafe extern "system" fn HTMLDOMTextNode_get_data(
    iface: *mut IHTMLDOMTextNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMTextNode_get_data\0" as *const u8 as *const ::core::ffi::c_char,
            107 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut nsstr, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMText_GetData((*This).nstext, &raw mut nsstr);
    return return_nsstr(nsres, &raw mut nsstr, p);
}

unsafe extern "system" fn HTMLDOMTextNode_toString(iface: *mut IHTMLDOMTextNode, String: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMTextNode_get_length(iface: *mut IHTMLDOMTextNode, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    let mut length: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMText_GetLength((*This).nstext, core::ptr::addr_of_mut!(length));
    if NS_FAILED(nsres) {
        ERR!("GetLength failed: %08x\n", nsres);
    }

    *p = length as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLDOMTextNode_splitText(iface: *mut IHTMLDOMTextNode, offset: LONG, pRetNode: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode(iface);
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut text: *mut nsIDOMText = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsIDOMText_SplitText((*This).nstext, offset as UINT32, core::ptr::addr_of_mut!(text));
    if NS_FAILED(nsres) {
        ERR!("SplitText failed: %x08x\n", nsres);
        return E_FAIL;
    }

    if text.is_null() {
        *pRetNode = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).node.doc, text as *mut nsIDOMNode, TRUE, core::ptr::addr_of_mut!(node));
    nsIDOMText_Release(text);
    if hres < 0 {
        return hres;
    }

    *pRetNode = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLDOMTextNode2(
    iface: *mut IHTMLDOMTextNode2,
) -> *mut HTMLDOMTextNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMTextNode, IHTMLDOMTextNode2_iface)) as *mut HTMLDOMTextNode
}

unsafe extern "system" fn HTMLDOMTextNode2_QueryInterface(iface: *mut IHTMLDOMTextNode2, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLDOMTextNode2_AddRef(iface: *mut IHTMLDOMTextNode2) -> ULONG {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLDOMTextNode2_Release(iface: *mut IHTMLDOMTextNode2) -> ULONG {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLDOMTextNode2_GetTypeInfoCount(iface: *mut IHTMLDOMTextNode2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDOMTextNode2_GetTypeInfo(
    iface: *mut IHTMLDOMTextNode2,
    iTInfo: UINT32,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLDOMTextNode2_GetIDsOfNames(iface: *mut IHTMLDOMTextNode2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLDOMTextNode2_Invoke(iface: *mut IHTMLDOMTextNode2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLDOMTextNode2_substringData(iface: *mut IHTMLDOMTextNode2, offset: LONG, count: LONG, string: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMTextNode2_substringData\0" as *const u8 as *const ::core::ffi::c_char,
            241 as ::core::ffi::c_int,
            b"(%p)->(%d %d %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            offset,
            count,
            string,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMTextNode2_appendData(iface: *mut IHTMLDOMTextNode2, string: BSTR) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), string as *const PRUnichar);
    nsres = nsIDOMText_AppendData((*This).nstext, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        ERR!("AppendData failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDOMTextNode2_insertData(
    iface: *mut IHTMLDOMTextNode2,
    offset: LONG,
    string: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMTextNode2_insertData\0" as *const u8 as *const ::core::ffi::c_char,
            267 as ::core::ffi::c_int,
            b"(%p)->(%d %s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            offset,
            debugstr_w(string as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMTextNode2_deleteData(
    iface: *mut IHTMLDOMTextNode2,
    offset: LONG,
    count: LONG,
) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMTextNode2_deleteData\0" as *const u8 as *const ::core::ffi::c_char,
            274 as ::core::ffi::c_int,
            b"(%p)->(%d %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            offset,
            count,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMTextNode2_replaceData(
    iface: *mut IHTMLDOMTextNode2,
    offset: LONG,
    count: LONG,
    string: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDOMTextNode = impl_from_IHTMLDOMTextNode2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMTextNode2_replaceData\0" as *const u8 as *const ::core::ffi::c_char,
            281 as ::core::ffi::c_int,
            b"(%p)->(%d %d %s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            offset,
            count,
            debugstr_w(string as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(iface: *mut HTMLDOMNode) -> *mut HTMLDOMTextNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMTextNode, node)) as *mut HTMLDOMTextNode
}

unsafe extern "C" fn HTMLDOMTextNode_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLDOMTextNode = impl_from_HTMLDOMNode(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMTextNode_QI\0" as *const u8 as *const ::core::ffi::c_char,
            309 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_mshtml_guid(riid as *const GUID),
            ppv,
        );
    }
    if IsEqualGUID(&raw const IID_IHTMLDOMTextNode, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDOMTextNode_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDOMTextNode2, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDOMTextNode2_iface as *mut ::core::ffi::c_void;
    } else {
        return HTMLDOMNode_QI(&raw mut (*This).node, riid, ppv);
    }
    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLDOMTextNode_clone(iface: *mut HTMLDOMNode, nsnode: *mut nsIDOMNode, ret: *mut *mut HTMLDOMNode) -> HRESULT {
    let This: *mut HTMLDOMTextNode = impl_from_HTMLDOMNode(iface);

    return HTMLDOMTextNode_Create((*This).node.doc, nsnode, ret);
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDOMTextNode_Create(
    doc: *mut HTMLDocumentNode,
    nsnode: *mut nsIDOMNode,
    node: *mut *mut HTMLDOMNode,
) -> HRESULT {
    let mut ret: *mut HTMLDOMTextNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLDOMTextNode>()) as *mut HTMLDOMTextNode;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).node.vtbl = core::ptr::addr_of!(HTMLDOMTextNodeImplVtbl);
    (*ret).IHTMLDOMTextNode_iface.lpVtbl = core::ptr::addr_of!(HTMLDOMTextNodeVtbl);
    (*ret).IHTMLDOMTextNode2_iface.lpVtbl = core::ptr::addr_of!(HTMLDOMTextNode2Vtbl);

    init_dispex(
        core::ptr::addr_of_mut!((*ret).node.event_target.dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLDOMTextNode_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLDOMTextNode_dispex),
    );

    HTMLDOMNode_Init(doc, core::ptr::addr_of_mut!((*ret).node), nsnode);

    nsres = nsIDOMNode_QueryInterface(
        nsnode,
        core::ptr::addr_of!(IID_nsIDOMText),
        core::ptr::addr_of_mut!((*ret).nstext) as *mut *mut core::ffi::c_void,
    );
    assert(
        nsres == NS_OK
            && ((*ret).nstext as *mut nsIDOMNode == (*ret).node.nsnode),
    );

    /* Share reference with nsnode */
    nsIDOMNode_Release((*ret).node.nsnode);

    *node = core::ptr::addr_of_mut!((*ret).node);
    return S_OK;
}

// COM vtable tables — generated from htmltextnode.c by vtbl_gen.py
/// htmltextnode.c:167 `static const IHTMLDOMTextNodeVtbl HTMLDOMTextNodeVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMTextNodeVtbl: IHTMLDOMTextNodeVtbl = IHTMLDOMTextNodeVtbl {
    QueryInterface: Some(HTMLDOMTextNode_QueryInterface),
    AddRef: Some(HTMLDOMTextNode_AddRef),
    Release: Some(HTMLDOMTextNode_Release),
    GetTypeInfoCount: Some(HTMLDOMTextNode_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMTextNode_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMTextNode_GetIDsOfNames),
    Invoke: Some(HTMLDOMTextNode_Invoke),
    put_data: Some(HTMLDOMTextNode_put_data),
    get_data: Some(HTMLDOMTextNode_get_data),
    toString: Some(HTMLDOMTextNode_toString),
    get_length: Some(HTMLDOMTextNode_get_length),
    splitText: Some(HTMLDOMTextNode_splitText),
};

/// htmltextnode.c:285 `static const IHTMLDOMTextNode2Vtbl HTMLDOMTextNode2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMTextNode2Vtbl: IHTMLDOMTextNode2Vtbl = IHTMLDOMTextNode2Vtbl {
    QueryInterface: Some(HTMLDOMTextNode2_QueryInterface),
    AddRef: Some(HTMLDOMTextNode2_AddRef),
    Release: Some(HTMLDOMTextNode2_Release),
    GetTypeInfoCount: Some(HTMLDOMTextNode2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMTextNode2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMTextNode2_GetIDsOfNames),
    Invoke: Some(HTMLDOMTextNode2_Invoke),
    substringData: Some(HTMLDOMTextNode2_substringData),
    appendData: Some(HTMLDOMTextNode2_appendData),
    insertData: Some(HTMLDOMTextNode2_insertData),
    deleteData: Some(HTMLDOMTextNode2_deleteData),
    replaceData: Some(HTMLDOMTextNode2_replaceData),
};

/// htmltextnode.c:331 `static const NodeImplVtbl HTMLDOMTextNodeImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMTextNodeImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLDOMTextNode_QI),
    destructor: Some(HTMLDOMNode_destructor),
    cpc_entries: HTMLDOMTextNode_cpc,
    clone: Some(HTMLDOMTextNode_clone),
    handle_event: None,
    get_attr_col: None,
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: None,
    unlink: None,
    is_text_edit: None,
};
