use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::node::domnode_addref;
use crate::msxml3::node::domnode_release;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::xpath::xpath_create_context;
use crate::msxml3::xpath::xpath_eval;
use crate::msxml3::xpath::xpath_free_context;
use crate::msxml3::xpath::xpath_free_object;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut selection_enumvariant: enumvariant_funcs = unsafe {
    enumvariant_funcs {
        get_item: Some(
            selection_get_item
                as unsafe extern "C" fn(*mut IUnknown, LONG, *mut VARIANT) -> HRESULT,
        ),
        next: Some(selection_next as unsafe extern "C" fn(*mut IUnknown) -> HRESULT),
    }
};

static mut domselection_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        get_dispid: Some(
            domselection_get_dispid
                as unsafe extern "C" fn(*mut IUnknown, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            domselection_invoke
                as unsafe extern "C" fn(
                    *mut IUnknown,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                ) -> HRESULT,
        ),
    }
};

static mut domselection_iface_tids: [tid_t; 2] = [IXMLDOMSelection_tid, NULL_tid];

static mut domselection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const domselection_dispex_vtbl,
        disp_tid: IXMLDOMSelection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domselection_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel macro, no Rust declaration emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumvariant {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,
    pub outer: *mut IUnknown,
    pub own: BOOL,
    pub pos: LONG,
    pub funcs: *const enumvariant_funcs,
}
pub type Penumvariant = *mut enumvariant;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct selected_list {
    pub nodes: *mut *mut domnode,
    pub count: LONG,
    pub pos: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct domselection {
    pub dispex: DispatchEx,
    pub IXMLDOMSelection_iface: IXMLDOMSelection,
    pub refcount: LONG,
    pub node: *mut domnode,
    pub result: selected_list,
    pub enumvariant: *mut IEnumVARIANT,
}
pub type Pdomselection = *mut domselection;

unsafe extern "C" fn selection_get_item(
    iface: *mut IUnknown,
    index: LONG,
    item: *mut VARIANT,
) -> HRESULT {
    (*item).n1.n2.vt = VT_DISPATCH as VARTYPE;
    return IXMLDOMSelection_get_item(
        iface as *mut IXMLDOMSelection,
        index,
        core::ptr::addr_of_mut!((*item).n1.n2.n3.pdispVal) as *mut *mut IXMLDOMNode,
    );
}

unsafe extern "C" fn selection_next(iface: *mut IUnknown) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let hr: HRESULT = IXMLDOMSelection_nextNode(iface as *mut IXMLDOMSelection, core::ptr::addr_of_mut!(node));
    if hr == S_OK {
        IXMLDOMNode_Release(node);
    }
    return hr;
}

unsafe extern "C" fn impl_from_IXMLDOMSelection(iface: *mut IXMLDOMSelection) -> *mut domselection {
    return CONTAINING_RECORD!(iface, domselection, IXMLDOMSelection_iface);
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut enumvariant {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(enumvariant, IEnumVARIANT_iface)) as *mut enumvariant;
}
unsafe extern "system" fn domselection_QueryInterface(
    iface: *mut IXMLDOMSelection,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);

    if obj.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMNodeList)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMSelection)
    {
        *obj = &raw mut (*selection).IXMLDOMSelection_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IEnumVARIANT) {
        if (*selection).enumvariant.is_null() {
            let hr: HRESULT = create_enumvariant(
                iface as *mut IUnknown,
                (FALSE) as BOOL,
                &raw const selection_enumvariant,
                &raw mut (*selection).enumvariant,
            );
            if hr < 0 {
                return hr;
            }
        }

        return IEnumVARIANT_QueryInterface((*selection).enumvariant, &raw const IID_IEnumVARIANT, obj);
    } else if dispex_query_interface(&raw mut (*selection).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMSelection_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn domselection_AddRef(iface: *mut IXMLDOMSelection) -> ULONG {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*selection).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn domselection_Release(iface: *mut IXMLDOMSelection) -> ULONG {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*selection).refcount as *mut LONG) as ULONG;

    if refcount == 0 {
        if !(*selection).enumvariant.is_null() {
            IEnumVARIANT_Release((*selection).enumvariant);
        }

        let mut i: core::ffi::c_int = 0;
        while i < (*selection).result.count {
            domnode_release(*(*selection).result.nodes.offset(i as isize));
            i += 1;
        }
        free((*selection).result.nodes as *mut core::ffi::c_void);
        free(selection as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn domselection_GetTypeInfoCount(iface: *mut IXMLDOMSelection, count: *mut UINT) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*selection).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn domselection_GetTypeInfo(
    iface: *mut IXMLDOMSelection,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*selection).dispex.IDispatchEx_iface),
        index,
        lcid,
        ti,
    );
}

unsafe extern "system" fn domselection_GetIDsOfNames(
    iface: *mut IXMLDOMSelection,
    riid: *const IID,
    names: *mut LPOLESTR,
    name_count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*selection).dispex.IDispatchEx_iface),
        riid,
        names,
        name_count,
        lcid,
        dispid,
    );
}

unsafe extern "system" fn domselection_Invoke(
    iface: *mut IXMLDOMSelection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    argerr: *mut UINT,
) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*selection).dispex.IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        flags,
        params,
        result,
        ei,
        argerr,
    );
}
unsafe extern "system" fn domselection_get_item(
    iface: *mut IXMLDOMSelection,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);

    if item.is_null() {
        return E_INVALIDARG;
    }

    *item = core::ptr::null_mut::<IXMLDOMNode>();

    if index < 0 || index >= (*selection).result.count {
        return S_FALSE;
    }

    (*selection).result.pos = index + 1;

    return create_node(*(*selection).result.nodes.offset(index as isize), item);
}

unsafe extern "system" fn domselection_get_length(iface: *mut IXMLDOMSelection, length: *mut LONG) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);

    if length.is_null() {
        return E_INVALIDARG;
    }

    *length = (*selection).result.count;
    return S_OK;
}
unsafe extern "system" fn domselection_nextNode(iface: *mut IXMLDOMSelection, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);

    if node.is_null() {
        return E_INVALIDARG;
    }

    *node = core::ptr::null_mut();

    if (*selection).result.pos >= (*selection).result.count {
        return S_FALSE;
    }

    let fresh15 = (*selection).result.pos;
    (*selection).result.pos = (*selection).result.pos + 1;
    return create_node(*(*selection).result.nodes.offset(fresh15 as isize), node);
}
unsafe extern "system" fn domselection_reset(iface: *mut IXMLDOMSelection) -> HRESULT {
    let selection: *mut domselection = impl_from_IXMLDOMSelection(iface);

    (*selection).result.pos = 0;
    return S_OK;
}
unsafe extern "system" fn domselection_get__newEnum(iface: *mut IXMLDOMSelection, enumv: *mut *mut IUnknown) -> HRESULT {
    TRACE!("%p, %p.\n", iface, enumv);
    return create_enumvariant(iface as *mut IUnknown, (TRUE) as BOOL, &raw const selection_enumvariant, enumv as *mut *mut IEnumVARIANT);
}
unsafe extern "system" fn domselection_get_expr(
    iface: *mut IXMLDOMSelection,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_put_expr(
    iface: *mut IXMLDOMSelection,
    p: BSTR,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_w(p));
    E_NOTIMPL
}
unsafe extern "system" fn domselection_get_context(
    iface: *mut IXMLDOMSelection,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_putref_context(
    iface: *mut IXMLDOMSelection,
    node: *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_peekNode(
    iface: *mut IXMLDOMSelection,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_matches(
    iface: *mut IXMLDOMSelection,
    node: *mut IXMLDOMNode,
    out_node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p, %p.\n", iface, node, out_node);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_removeNext(
    iface: *mut IXMLDOMSelection,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_removeAll(iface: *mut IXMLDOMSelection) -> HRESULT {
    FIXME!("%p.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_clone(
    iface: *mut IXMLDOMSelection,
    node: *mut *mut IXMLDOMSelection,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_getProperty(
    iface: *mut IXMLDOMSelection,
    p: BSTR,
    var: *mut VARIANT,
) -> HRESULT {
    FIXME!("%p, %s, %p.\n", iface, debugstr_w(p), var);
    E_NOTIMPL
}
unsafe extern "system" fn domselection_setProperty(
    iface: *mut IXMLDOMSelection,
    p: BSTR,
    var: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s, %s.\n", iface, debugstr_w(p), debugstr_variant(&var));
    E_NOTIMPL
}
unsafe extern "system" fn enumvariant_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut enumvariant = impl_from_IEnumVARIANT(iface);

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        if (*This).own != 0 {
            *ppvObject = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
        } else {
            return IUnknown_QueryInterface((*This).outer, riid, ppvObject);
        }
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else {
        return IUnknown_QueryInterface((*This).outer, riid, ppvObject);
    }

    IEnumVARIANT_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn enumvariant_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn enumvariant_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;
    if ref_0 == 0 {
        if (*This).own != 0 {
            IUnknown_Release((*This).outer);
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}
unsafe extern "system" fn enumvariant_Next(
    iface: *mut IEnumVARIANT,
    mut celt: ULONG,
    mut var: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut ret_count: ULONG = 0;

    if !fetched.is_null() {
        *fetched = 0;
    }

    if celt != 0 && var.is_null() {
        return E_INVALIDARG;
    }

    while celt > 0 {
        let mut hr: HRESULT = (*(*This).funcs)
            .get_item
            .unwrap_unchecked()((*This).outer, (*This).pos, var);
        if hr != S_OK {
            (*var).n1.n2.vt = VT_EMPTY as VARTYPE;
            break;
        } else {
            ret_count = ret_count.wrapping_add(1);
            celt = celt.wrapping_sub(1);
            var = var.offset(1);
            (*This).pos += 1;
        }
    }

    if !fetched.is_null() {
        *fetched = ret_count;
    }

    /* we need to advance one step more for some reason */
    if ret_count != 0 {
        if (*(*This).funcs).next.is_some() {
            (*(*This).funcs).next.unwrap_unchecked()((*This).outer);
        }
    }

    return if celt == 0 { S_OK } else { S_FALSE };
}
unsafe extern "system" fn enumvariant_Skip(iface: *mut IEnumVARIANT, celt: ULONG) -> HRESULT {
    FIXME!("%p, %lu: stub\n", iface, celt);
    E_NOTIMPL
}

unsafe extern "system" fn enumvariant_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    (*This).pos = 0;
    return S_OK;
}
unsafe extern "system" fn enumvariant_Clone(
    iface: *mut IEnumVARIANT,
    ppenum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, ppenum);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_enumvariant(
    mut outer: *mut IUnknown,
    mut own: BOOL,
    mut funcs: *const enumvariant_funcs,
    mut penum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut This: *mut enumvariant = core::ptr::null_mut::<enumvariant>();
    This = malloc(core::mem::size_of::<enumvariant>() as usize) as *mut enumvariant;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(EnumVARIANTVtbl) as *const IEnumVARIANTVtbl;
    (*This).ref_ = 0;
    (*This).outer = outer;
    (*This).own = own;
    (*This).pos = 0;
    (*This).funcs = funcs;
    if (*This).own != 0 {
        IUnknown_AddRef((*This).outer);
    }
    *penum = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface);
    IEnumVARIANT_AddRef(*penum);
    return S_OK;
}

unsafe extern "C" fn domselection_get_dispid(iface: *mut IUnknown, name: BSTR, flags: DWORD, dispid: *mut DISPID) -> HRESULT {
    let mut ptr: *mut WCHAR = name as *mut WCHAR;
    let mut idx: ::core::ffi::c_int = 0;

    while *ptr as ::core::ffi::c_int >= '0' as ::core::ffi::c_int && *ptr as ::core::ffi::c_int <= '9' as ::core::ffi::c_int {
        idx = idx * 10 + (*ptr as ::core::ffi::c_int - '0' as ::core::ffi::c_int);
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME;
    }

    *dispid = (DISPID_DOM_COLLECTION_BASE + (idx as u32)) as DISPID;

    TRACE!("ret %lx\n", *dispid);

    return S_OK;
}

unsafe extern "C" fn domselection_invoke(
    iface: *mut IUnknown,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
) -> HRESULT {
    let selection: *mut domselection =
        impl_from_IXMLDOMSelection(iface as *mut IXMLDOMSelection);

    V_VT!(res) = (VT_DISPATCH as u16);
    V_DISPATCH!(res) = core::ptr::null_mut();

    if id < (DISPID_DOM_COLLECTION_BASE as DISPID) || id > (DISPID_DOM_COLLECTION_MAX as DISPID) {
        return DISP_E_UNKNOWNNAME;
    }

    match (flags as i32) as u32 {
        INVOKE_PROPERTYGET => {
            let mut disp: *mut IXMLDOMNode = core::ptr::null_mut();

            IXMLDOMSelection_get_item(
                core::ptr::addr_of_mut!((*selection).IXMLDOMSelection_iface),
                id - (DISPID_DOM_COLLECTION_BASE as DISPID),
                &mut disp,
            );
            V_DISPATCH!(res) = disp as *mut IDispatch;
        }
        _ => {}
    }

    S_OK
}

unsafe extern "C" fn select_nodes(
    node: *mut domnode,
    query: *const WCHAR,
    xpath: bool,
    list: *mut selected_list,
) -> HRESULT {
    let mut result: *mut xpath_object = core::ptr::null_mut();
    let mut ctxt: *mut xpath_context = core::ptr::null_mut();
    let mut hr: HRESULT;

    ctxt = xpath_create_context(xpath, node);

    result = xpath_eval(query, ctxt);
    if !result.is_null() && (*result).type_ == _XPATH_NODESET {
        (*list).count = if !(*result).nodesetval.is_null() {
            ((*(*result).nodesetval).count) as i32
        } else {
            0
        };
        (*list).nodes = calloc(
            ((*list).count as usize) as _,
            (core::mem::size_of::<*mut domnode>()) as _,
        ) as *mut *mut domnode;

        let mut i: i32 = 0;
        while i < (*list).count {
            *(*list).nodes.offset(i as isize) =
                domnode_addref(*(*(*result).nodesetval).nodes.offset(i as isize));
            i += 1;
        }

        hr = S_OK;
    } else {
        hr = E_FAIL;
    }

    xpath_free_object(result);
    xpath_free_context(ctxt);

    hr
}
#[no_mangle]
pub unsafe extern "C" fn create_selection(
    node: *mut domnode,
    query: BSTR,
    xpath: bool,
    out: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut object: *mut domselection = core::ptr::null_mut();
    let mut hr: HRESULT;

    *out = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domselection>()) as _) as *mut domselection;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = select_nodes(node, query as *const WCHAR, xpath, &raw mut (*object).result);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    (*object).IXMLDOMSelection_iface.lpVtbl = &raw const domselection_vtbl as *const IXMLDOMSelectionVtbl;
    (*object).refcount = 1;
    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMSelection_iface as *mut IUnknown,
        &raw mut domselection_dispex,
    );

    *out = &raw mut (*object).IXMLDOMSelection_iface as *mut IXMLDOMNodeList;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_selection_from_nodeset(
    mut result: xmlXPathObjectPtr,
    mut out: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut node: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut xmlnode: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut obj: *mut domselection = core::ptr::null_mut::<domselection>();

    *out = core::ptr::null_mut::<IXMLDOMNodeList>();

    obj = calloc(1, (core::mem::size_of::<domselection>()) as _) as *mut domselection;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }

    (*obj).IXMLDOMSelection_iface.lpVtbl = core::ptr::addr_of!(domselection_vtbl) as *const IXMLDOMSelectionVtbl;
    (*obj).refcount = 1;
    init_dispex(
        core::ptr::addr_of_mut!((*obj).dispex),
        core::ptr::addr_of_mut!((*obj).IXMLDOMSelection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(domselection_dispex),
    );

    if !result.is_null() && (*result).type_ as u32 == XPATH_NODESET as u32 {
        (*obj).result.count = xmlXPathNodeSetGetLength!((*result).nodesetval) as LONG;
        (*obj).result.nodes = calloc(
            ((*obj).result.count as size_t) as _,
            (core::mem::size_of::<*mut domnode>() as size_t) as _,
        ) as *mut *mut domnode;

        // DIVERGES FROM THE C, deliberately. The C's `for` both decrements `count` and runs
        // `++i` on a skipped node, so the slot it skipped stays NULL inside the list and the
        // last `count`-many shrink drops that many real nodes off the end (`[ns, a, b]` ->
        // `[NULL, a]`). Here the kept nodes are packed with their own write index instead,
        // so `count` matches the nodes stored.
        let total = (*obj).result.count;
        let mut kept: LONG = 0;
        let mut i: core::ffi::c_int = 0;
        while i < total { // nolint: dowhile-continue (a skipped node must NOT advance `kept`; see above)
            xmlnode = xmlXPathNodeSetItem!((*result).nodesetval, i);
            i += 1;

            if (*xmlnode).type_ as u32 == XML_NAMESPACE_DECL as u32 {
                FIXME!("Not implemented for namespace nodes.\n");
                continue;
            } else if (*xmlnode)._private2.is_null() {
                WARN!("Skipping untracked node.\n");
                continue;
            }
            node = (*xmlnode)._private2 as *mut domnode;
            *(*obj).result.nodes.offset(kept as isize) = domnode_addref(node);
            kept += 1;
        }
        (*obj).result.count = kept;
    }

    *out = core::ptr::addr_of_mut!((*obj).IXMLDOMSelection_iface) as *mut IXMLDOMNodeList;

    S_OK
}

// COM vtable tables — generated from selection.c by vtbl_gen.py
/// selection.c:359 `static const IXMLDOMSelectionVtbl domselection_vtbl`  (slot order: rust:types_amd64.rs)
pub static domselection_vtbl: IXMLDOMSelectionVtbl = IXMLDOMSelectionVtbl {
    QueryInterface: Some(domselection_QueryInterface),
    AddRef: Some(domselection_AddRef),
    Release: Some(domselection_Release),
    GetTypeInfoCount: Some(domselection_GetTypeInfoCount),
    GetTypeInfo: Some(domselection_GetTypeInfo),
    GetIDsOfNames: Some(domselection_GetIDsOfNames),
    Invoke: Some(domselection_Invoke),
    get_item: Some(domselection_get_item),
    get_length: Some(domselection_get_length),
    nextNode: Some(domselection_nextNode),
    reset: Some(domselection_reset),
    get__newEnum: Some(domselection_get__newEnum),
    get_expr: Some(domselection_get_expr),
    put_expr: Some(domselection_put_expr),
    get_context: Some(domselection_get_context),
    putref_context: Some(domselection_putref_context),
    peekNode: Some(domselection_peekNode),
    matches: Some(domselection_matches),
    removeNext: Some(domselection_removeNext),
    removeAll: Some(domselection_removeAll),
    clone: Some(domselection_clone),
    getProperty: Some(domselection_getProperty),
    setProperty: Some(domselection_setProperty),
};

/// selection.c:496 `static const IEnumVARIANTVtbl EnumVARIANTVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static EnumVARIANTVtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(enumvariant_QueryInterface),
    AddRef: Some(enumvariant_AddRef),
    Release: Some(enumvariant_Release),
    Next: Some(enumvariant_Next),
    Skip: Some(enumvariant_Skip),
    Reset: Some(enumvariant_Reset),
    Clone: Some(enumvariant_Clone),
};
