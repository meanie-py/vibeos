use crate::mshtml::htmlelem::HTMLElement_Create;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::dispex_traverse;
use crate::mshtml::dispex::dispex_unlink;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::htmlevent::release_event_target;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
    static mut __wine_dbch___default: *mut __wine_debug_channel;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut node_ccp: ExternalCycleCollectionParticipant = ExternalCycleCollectionParticipant {
    vtbl: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    ref_flags: 0,
    callbacks: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
};

static mut HTMLDOMChildrenCollection_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: Some(
            HTMLDOMChildrenCollection_get_dispid
                as unsafe extern "C" fn(*mut DispatchEx, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            HTMLDOMChildrenCollection_invoke
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: None,
    }
};

static mut HTMLDOMChildrenCollection_iface_tids: [tid_t; 2] =
    [IHTMLDOMChildrenCollection_tid, NULL_tid];

static mut HTMLDOMChildrenCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLDOMChildrenCollection_dispex_vtbl,
        disp_tid: DispDOMChildrenCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLDOMChildrenCollection_iface_tids as *const tid_t,
    }
};

static mut HTMLDOMNode_cpc: [cpc_entry_t; 1] = [cpc_entry_t {
    riid: ::core::ptr::null::<IID>(),
    desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
}];

#[repr(C)]
pub struct HTMLDOMChildrenCollection {
    pub dispex: DispatchEx,
    pub IHTMLDOMChildrenCollection_iface: IHTMLDOMChildrenCollection,
    pub ref_: LONG,
    pub doc: *mut HTMLDocumentNode,
    pub nslist: *mut nsIDOMNodeList,
}

pub type PHTMLDOMChildrenCollection = *mut HTMLDOMChildrenCollection;

#[repr(C)]
pub struct HTMLDOMChildrenCollectionEnum {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,
    pub iter: ULONG,
    pub col: *mut HTMLDOMChildrenCollection,
}

pub type PHTMLDOMChildrenCollectionEnum = *mut HTMLDOMChildrenCollectionEnum;

pub const DISPID_CHILDCOL_0: i32 = 0x60000000; // MSHTML_DISPID_CUSTOM_MIN

unsafe extern "C" fn impl_from_IEnumVARIANT(
    iface: *mut IEnumVARIANT,
) -> *mut HTMLDOMChildrenCollectionEnum {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMChildrenCollectionEnum, IEnumVARIANT_iface)) as *mut HTMLDOMChildrenCollectionEnum
}
unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_QueryInterface(iface: *mut IEnumVARIANT, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);

    if IsEqualGUID(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_AddRef(mut iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);
    let mut ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMChildrenCollectionEnum_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            77 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_,
        );
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        IHTMLDOMChildrenCollection_Release(core::ptr::addr_of_mut!((*(*This).col).IHTMLDOMChildrenCollection_iface));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "C" fn get_enum_len(This: *mut HTMLDOMChildrenCollectionEnum) -> ULONG {
    let mut len: ULONG = 0;
    let mut nsres: nsresult;
    nsres = nsIDOMNodeList_GetLength((*(*This).col).nslist, &raw mut len);
    assert!(nsres == NS_OK);
    return len;
}

unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    rgVar: *mut VARIANT,
    pCeltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);
    let mut fetched: ULONG = 0;
    let mut len: ULONG;
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    len = get_enum_len(This);

    while (*This).iter.wrapping_add(fetched) < len && fetched < celt {
        nsres = nsIDOMNodeList_Item(
            (*(*This).col).nslist,
            ((*This).iter as UINT32).wrapping_add(fetched as UINT32),
            core::ptr::addr_of_mut!(nsnode),
        );
        assert(nsres == NS_OK);

        hres = get_node(
            (*(*This).col).doc,
            nsnode,
            TRUE,
            core::ptr::addr_of_mut!(node),
        );
        nsIDOMNode_Release(nsnode);
        if hres < 0 {
            ERR!("get_node failed: %08x\n", hres);
            break;
        }

        (*rgVar.offset(fetched as isize)).n1.n2.vt = VT_DISPATCH as VARTYPE;
        IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface));
        (*rgVar.offset(fetched as isize)).n1.n2.n3.pdispVal =
            core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface) as *mut IDispatch;
        fetched += 1;
    }

    (*This).iter = (*This).iter.wrapping_add(fetched);
    if !pCeltFetched.is_null() {
        *pCeltFetched = fetched;
    }
    return if fetched == celt {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_Skip(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);
    let mut len: ULONG = 0;
    TRACE!("(%p)->(%d)\n", This, celt);
    len = get_enum_len(This);
    if (*This).iter.wrapping_add(celt) > len {
        (*This).iter = len;
        return S_FALSE;
    }
    (*This).iter = (*This).iter.wrapping_add(celt);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);

    (*This).iter = 0;
    return S_OK;
}
unsafe extern "system" fn HTMLDOMChildrenCollectionEnum_Clone(iface: *mut IEnumVARIANT, ppEnum: *mut *mut IEnumVARIANT) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollectionEnum = impl_from_IEnumVARIANT(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLDOMChildrenCollection(
    iface: *mut IHTMLDOMChildrenCollection,
) -> *mut HTMLDOMChildrenCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMChildrenCollection, IHTMLDOMChildrenCollection_iface)) as *mut HTMLDOMChildrenCollection
}

unsafe extern "system" fn HTMLDOMChildrenCollection_QueryInterface(iface: *mut IHTMLDOMChildrenCollection, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMChildrenCollection_iface) as *mut c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLDOMChildrenCollection), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMChildrenCollection_iface) as *mut c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLDOMChildrenCollection_AddRef(iface: *mut IHTMLDOMChildrenCollection) -> ULONG {
    let This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLDOMChildrenCollection_Release(iface: *mut IHTMLDOMChildrenCollection) -> ULONG {
    let This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_ == 0 {
        htmldoc_release(core::ptr::addr_of_mut!((*(*This).doc).basedoc));
        nsIDOMNodeList_Release((*This).nslist);
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLDOMChildrenCollection_GetTypeInfoCount(iface: *mut IHTMLDOMChildrenCollection, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLDOMChildrenCollection_GetTypeInfo(iface: *mut IHTMLDOMChildrenCollection, iTInfo: UINT32, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLDOMChildrenCollection_GetIDsOfNames(
    iface: *mut IHTMLDOMChildrenCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLDOMChildrenCollection_Invoke(
    iface: *mut IHTMLDOMChildrenCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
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

unsafe extern "system" fn HTMLDOMChildrenCollection_get_length(iface: *mut IHTMLDOMChildrenCollection, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    let mut length: UINT32 = 0;

    nsIDOMNodeList_GetLength((*This).nslist, core::ptr::addr_of_mut!(length));
    *p = length as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLDOMChildrenCollection_get__newEnum(
    iface: *mut IHTMLDOMChildrenCollection,
    p: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    let mut ret: *mut HTMLDOMChildrenCollectionEnum = core::ptr::null_mut::<HTMLDOMChildrenCollectionEnum>();
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const i8,
            b"HTMLDOMChildrenCollection_get__newEnum\0" as *const u8 as *const i8,
            287 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    ret = heap_alloc(core::mem::size_of::<HTMLDOMChildrenCollectionEnum>() as size_t)
        as *mut HTMLDOMChildrenCollectionEnum;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IEnumVARIANT_iface.lpVtbl = &raw const HTMLDOMChildrenCollectionEnumVtbl;
    (*ret).ref_ = 1 as LONG;
    (*ret).iter = 0 as ULONG;

    IHTMLDOMChildrenCollection_AddRef(&raw mut (*This).IHTMLDOMChildrenCollection_iface);
    (*ret).col = This;

    *p = &raw mut (*ret).IEnumVARIANT_iface as *mut IUnknown;
    return S_OK;
}

unsafe extern "system" fn HTMLDOMChildrenCollection_item(iface: *mut IHTMLDOMChildrenCollection, index: LONG, ppItem: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollection = impl_from_IHTMLDOMChildrenCollection(iface);
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%d %p)\n", This, index, ppItem);

    if !ppItem.is_null() {
        *ppItem = core::ptr::null_mut();
    } else {
        return E_POINTER;
    }

    nsIDOMNodeList_GetLength((*This).nslist, core::ptr::addr_of_mut!(length));
    if index < 0 || index as UINT32 >= length {
        return E_INVALIDARG;
    }

    nsres = nsIDOMNodeList_Item((*This).nslist, index as UINT32, core::ptr::addr_of_mut!(nsnode));
    if NS_FAILED(nsres) || nsnode.is_null() {
        ERR!("Item failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = get_node((*This).doc, nsnode, TRUE, core::ptr::addr_of_mut!(node));
    if hres < 0 {
        return hres;
    }

    *ppItem = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface) as *mut IDispatch;
    return S_OK;
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLDOMChildrenCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMChildrenCollection, dispex)) as *mut HTMLDOMChildrenCollection
}

unsafe extern "C" fn HTMLDOMChildrenCollection_get_dispid(
    mut dispex: *mut DispatchEx,
    mut name: BSTR,
    mut flags: DWORD,
    mut dispid: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLDOMChildrenCollection = impl_from_DispatchEx(dispex);
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut idx: DWORD = 0 as DWORD;
    let mut len: UINT32 = 0 as UINT32;
    ptr = name as *mut WCHAR;
    while *ptr as ::core::ffi::c_int != 0 && isdigitW(*ptr as WCHAR) != 0 {
        idx = idx
            .wrapping_mul(10 as DWORD)
            .wrapping_add((*ptr as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as DWORD);
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME;
    }
    nsIDOMNodeList_GetLength((*This).nslist, &raw mut len);
    if idx >= len {
        return DISP_E_UNKNOWNNAME;
    }
    *dispid = (DISPID_CHILDCOL_0 as DWORD).wrapping_add(idx) as DISPID;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMChildrenCollection_get_dispid\0" as *const u8 as *const ::core::ffi::c_char,
            375 as ::core::ffi::c_int,
            b"ret %x\n\0" as *const u8 as *const ::core::ffi::c_char,
            *dispid,
        );
    }
    return S_OK;
}

unsafe extern "C" fn HTMLDOMChildrenCollection_invoke(
    dispex: *mut DispatchEx,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut HTMLDOMChildrenCollection = impl_from_DispatchEx(dispex);

    TRACE!(
        "(%p)->(%x %x %x %p %p %p %p)\n",
        This,
        id,
        lcid,
        flags as i32,
        params,
        res,
        ei,
        caller
    );

    match flags as i32 {
        DISPATCH_PROPERTYGET => {
            let mut disp: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
            let mut hres: HRESULT = 0;

            hres = IHTMLDOMChildrenCollection_item(
                core::ptr::addr_of_mut!((*This).IHTMLDOMChildrenCollection_iface),
                id as LONG - DISPID_CHILDCOL_0,
                core::ptr::addr_of_mut!(disp),
            );
            if hres < 0 {
                return hres;
            }

            (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
            (*res).n1.n2.n3.pdispVal = disp;
        }
        _ => {
            FIXME!("unimplemented flags %x\n", flags as i32);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn create_child_collection(doc: *mut HTMLDocumentNode, nslist: *mut nsIDOMNodeList) -> *mut IHTMLDOMChildrenCollection {
    let mut ret: *mut HTMLDOMChildrenCollection;
    ret = heap_alloc_zero(core::mem::size_of::<HTMLDOMChildrenCollection>()) as *mut HTMLDOMChildrenCollection;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).IHTMLDOMChildrenCollection_iface.lpVtbl = core::ptr::addr_of!(HTMLDOMChildrenCollectionVtbl);
    (*ret).ref_ = 1;

    nsIDOMNodeList_AddRef(nslist);
    (*ret).nslist = nslist;

    htmldoc_addref(core::ptr::addr_of_mut!((*doc).basedoc));
    (*ret).doc = doc;

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLDOMChildrenCollection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLDOMChildrenCollection_dispex),
    );

    return core::ptr::addr_of_mut!((*ret).IHTMLDOMChildrenCollection_iface) as *mut IHTMLDOMChildrenCollection;
}

unsafe extern "C" fn impl_from_IHTMLDOMNode(
    iface: *mut IHTMLDOMNode,
) -> *mut HTMLDOMNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMNode, IHTMLDOMNode_iface)) as *mut HTMLDOMNode
}
unsafe extern "system" fn HTMLDOMNode_QueryInterface(
    mut iface: *mut IHTMLDOMNode,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);

    return ((*(*This).vtbl).qi).expect("non-null function pointer")(This, riid, ppv);
}

unsafe extern "system" fn HTMLDOMNode_AddRef(iface: *mut IHTMLDOMNode) -> ULONG {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut ref_0: LONG = 0;

    ref_0 = ccref_incr(
        core::ptr::addr_of_mut!((*This).ccref),
        core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface) as *mut nsISupports,
    ) as LONG;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMNode_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            471 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLDOMNode_Release(iface: *mut IHTMLDOMNode) -> ULONG {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut ref_0: LONG = ccref_decr(
        &raw mut (*This).ccref,
        &raw mut (*This).IHTMLDOMNode_iface as *mut nsISupports,
        ::core::ptr::null_mut::<ExternalCycleCollectionParticipant>(),
    ) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMNode_Release\0" as *const u8 as *const ::core::ffi::c_char,
            481 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLDOMNode_GetTypeInfoCount(iface: *mut IHTMLDOMNode, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDOMNode_GetTypeInfo(iface: *mut IHTMLDOMNode, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLDOMNode_GetIDsOfNames(
    iface: *mut IHTMLDOMNode,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLDOMNode_Invoke(
    iface: *mut IHTMLDOMNode,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn HTMLDOMNode_get_nodeType(iface: *mut IHTMLDOMNode, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut type_: UINT16 = (-(1)) as UINT16;

    nsIDOMNode_GetNodeType((*This).nsnode, core::ptr::addr_of_mut!(type_));

    match type_ as i32 {
        ELEMENT_NODE => {
            *p = 1 as LONG;
        }
        TEXT_NODE => {
            *p = 3 as LONG;
        }
        COMMENT_NODE | DOCUMENT_TYPE_NODE => {
            *p = 8 as LONG;
        }
        DOCUMENT_NODE => {
            *p = 9 as LONG;
        }
        DOCUMENT_FRAGMENT_NODE => {
            *p = 11 as LONG;
        }
        _ => {
            // FIXME:
            // According to MSDN only ELEMENT_NODE and TEXT_NODE are supported.
            // It needs more tests.
            FIXME!("type %u\n", type_);
            *p = 0 as LONG;
        }
    }

    S_OK
}

unsafe extern "system" fn HTMLDOMNode_get_parentNode(iface: *mut IHTMLDOMNode, p: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMNode_GetParentNode((*This).nsnode, core::ptr::addr_of_mut!(nsnode));
    if NS_FAILED(nsres) {
        ERR!("GetParentNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    if nsnode.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).doc, nsnode, TRUE, core::ptr::addr_of_mut!(node));
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    *p = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_hasChildNodes(iface: *mut IHTMLDOMNode, fChildren: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut has_child: cpp_bool = FALSE;
    let mut nsres: nsresult;

    nsres = nsIDOMNode_HasChildNodes((*This).nsnode, &mut has_child as *mut cpp_bool);
    if NS_FAILED(nsres) {
        ERR!("HasChildNodes failed: %08x\n", nsres);
    }

    *fChildren = if has_child { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_get_childNodes(iface: *mut IHTMLDOMNode, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut nslist: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMNode_GetChildNodes((*This).nsnode, core::ptr::addr_of_mut!(nslist));
    if NS_FAILED(nsres) {
        ERR!("GetChildNodes failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = create_child_collection((*This).doc, nslist) as *mut IDispatch;
    nsIDOMNodeList_Release(nslist);

    return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn HTMLDOMNode_get_attributes(iface: *mut IHTMLDOMNode, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut col: *mut HTMLAttributeCollection = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if (*(*This).vtbl).get_attr_col.is_some() {
        hres = (*(*This).vtbl).get_attr_col.expect("non-null function pointer")(This, core::ptr::addr_of_mut!(col));
        if hres < 0 {
            return hres;
        }

        *p = core::ptr::addr_of_mut!((*col).IHTMLAttributeCollection_iface) as *mut IDispatch;
        return S_OK;
    }

    *p = core::ptr::null_mut();
    return S_OK;
}
unsafe extern "system" fn HTMLDOMNode_insertBefore(
    iface: *mut IHTMLDOMNode,
    newChild: *mut IHTMLDOMNode,
    mut refChild: VARIANT,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut new_child: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut node_obj: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut ref_node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    new_child = get_node_obj(newChild);
    if new_child.is_null() {
        ERR!("invalid newChild\n");
        return E_INVALIDARG;
    }

    'sw: {
        match V_VT(core::ptr::addr_of_mut!(refChild)) {
            VT_NULL => {}
            VT_DISPATCH => {
                let mut ref_iface: *mut IHTMLDOMNode = core::ptr::null_mut();

                if V_DISPATCH(core::ptr::addr_of_mut!(refChild)).is_null() {
                    break 'sw;
                }

                hres = IDispatch_QueryInterface(
                    V_DISPATCH(core::ptr::addr_of_mut!(refChild)),
                    core::ptr::addr_of!(IID_IHTMLDOMNode),
                    core::ptr::addr_of_mut!(ref_iface) as *mut *mut core::ffi::c_void,
                );
                if hres < 0 {
                    break 'sw;
                }

                ref_node = get_node_obj(ref_iface);
                IHTMLDOMNode_Release(ref_iface);
                if ref_node.is_null() {
                    ERR!("unvalid node\n");
                    hres = E_FAIL;
                    break 'sw;
                }
            }
            _ => {
                FIXME!(
                    "unimplemented refChild %s\n",
                    debugstr_variant(core::ptr::addr_of_mut!(refChild))
                );
                hres = E_NOTIMPL;
            }
        }
    }

    if hres >= 0 {
        nsres = nsIDOMNode_InsertBefore(
            (*This).nsnode,
            (*new_child).nsnode,
            if !ref_node.is_null() {
                (*ref_node).nsnode
            } else {
                core::ptr::null_mut()
            },
            core::ptr::addr_of_mut!(nsnode),
        );
        if NS_FAILED(nsres) {
            ERR!("InsertBefore failed: %08x\n", nsres);
            hres = E_FAIL;
        }
    }
    node_release(new_child);
    if !ref_node.is_null() {
        node_release(ref_node);
    }
    if hres < 0 {
        return hres;
    }

    hres = get_node(
        (*This).doc,
        nsnode,
        TRUE,
        core::ptr::addr_of_mut!(node_obj),
    );
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    *node = core::ptr::addr_of_mut!((*node_obj).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_removeChild(
    iface: *mut IHTMLDOMNode,
    oldChild: *mut IHTMLDOMNode,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut node_obj: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p %p)\n", This, oldChild, node);

    node_obj = get_node_obj(oldChild);
    if node_obj.is_null() {
        return E_FAIL;
    }

    nsres = nsIDOMNode_RemoveChild((*This).nsnode, (*node_obj).nsnode, core::ptr::addr_of_mut!(nsnode));
    node_release(node_obj);
    if NS_FAILED(nsres) {
        ERR!("RemoveChild failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = get_node((*This).doc, nsnode, TRUE, core::ptr::addr_of_mut!(node_obj));
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    /* FIXME: Make sure that node != newChild */
    *node = core::ptr::addr_of_mut!((*node_obj).IHTMLDOMNode_iface);
    return S_OK;
}
unsafe extern "system" fn HTMLDOMNode_replaceChild(
    iface: *mut IHTMLDOMNode,
    newChild: *mut IHTMLDOMNode,
    oldChild: *mut IHTMLDOMNode,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut node_new: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut node_old: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut ret_node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const i8,
            b"HTMLDOMNode_replaceChild\0" as *const u8 as *const i8,
            750 as i32,
            b"(%p)->(%p %p %p)\n\0" as *const u8 as *const i8,
            This,
            newChild,
            oldChild,
            node,
        );
    }

    node_new = get_node_obj(newChild);
    if node_new.is_null() {
        return E_FAIL;
    }

    node_old = get_node_obj(oldChild);
    if node_old.is_null() {
        node_release(node_new);
        return E_FAIL;
    }

    nsres = nsIDOMNode_ReplaceChild(
        (*This).nsnode,
        (*node_new).nsnode,
        (*node_old).nsnode,
        core::ptr::addr_of_mut!(nsnode),
    );
    node_release(node_new);
    node_release(node_old);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    hres = get_node(
        (*This).doc,
        nsnode,
        TRUE,
        core::ptr::addr_of_mut!(ret_node),
    );
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    *node = core::ptr::addr_of_mut!((*ret_node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_cloneNode(
    iface: *mut IHTMLDOMNode,
    fDeep: VARIANT_BOOL,
    clonedNode: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut new_node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsIDOMNode_CloneNode((*This).nsnode, fDeep != VARIANT_FALSE, 1, core::ptr::addr_of_mut!(nsnode));
    if NS_FAILED(nsres) || nsnode.is_null() {
        ERR!("CloneNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = ((*(*This).vtbl).clone.expect("non-null function pointer"))(This, nsnode, core::ptr::addr_of_mut!(new_node));
    if hres < 0 {
        return hres;
    }

    *clonedNode = core::ptr::addr_of_mut!((*new_node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_removeNode(iface: *mut IHTMLDOMNode, fDeep: VARIANT_BOOL, removed: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMNode_swapNode(
    iface: *mut IHTMLDOMNode,
    otherNode: *mut IHTMLDOMNode,
    swappedNode: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMNode_swapNode\0" as *const u8 as *const ::core::ffi::c_char,
            814 as ::core::ffi::c_int,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            otherNode,
            swappedNode,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMNode_replaceNode(
    iface: *mut IHTMLDOMNode,
    replacement: *mut IHTMLDOMNode,
    replaced: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMNode_replaceNode\0" as *const u8 as *const ::core::ffi::c_char,
            822 as ::core::ffi::c_int,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            replacement,
            replaced,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMNode_appendChild(
    iface: *mut IHTMLDOMNode,
    newChild: *mut IHTMLDOMNode,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut node_obj: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p %p)\n", This, newChild, node);

    node_obj = get_node_obj(newChild);
    if node_obj.is_null() {
        return E_FAIL;
    }

    nsres = nsIDOMNode_AppendChild((*This).nsnode, (*node_obj).nsnode, core::ptr::addr_of_mut!(nsnode));
    node_release(node_obj);
    if NS_FAILED(nsres) {
        ERR!("AppendChild failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = get_node((*This).doc, nsnode, TRUE, core::ptr::addr_of_mut!(node_obj));
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    /* FIXME: Make sure that node != newChild */
    *node = core::ptr::addr_of_mut!((*node_obj).IHTMLDOMNode_iface);
    return S_OK;
}
unsafe extern "system" fn HTMLDOMNode_get_nodeName(iface: *mut IHTMLDOMNode, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut name: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMNode_get_nodeName\0" as *const u8 as *const ::core::ffi::c_char,
            864 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut name, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMNode_GetNodeName((*This).nsnode, &raw mut name);
    return return_nsstr(nsres, &raw mut name, p);
}

unsafe extern "system" fn HTMLDOMNode_put_nodeValue(
    iface: *mut IHTMLDOMNode,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);

    match V_VT(&raw mut v) {
        VT_BSTR => {
            let mut val_str: nsAString = __WIDL_nsiface_generated_name_0000000B {
                v: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                d1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                d2: 0,
                d3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };

            nsAString_InitDepend(&raw mut val_str, V_BSTR(&raw mut v));
            nsIDOMNode_SetNodeValue((*This).nsnode, &raw mut val_str);
            nsAString_Finish(&raw mut val_str);

            return S_OK;
        }

        _ => {
            FIXME!("unsupported value %s\n", debugstr_variant(&raw mut v));
        }
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMNode_get_nodeValue(
    iface: *mut IHTMLDOMNode,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut val: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut val_str: nsAString = __WIDL_nsiface_generated_name_0000000B {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDOMNode_get_nodeValue\0" as *const u8 as *const core::ffi::c_char,
            901 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(val_str), core::ptr::null::<PRUnichar>());
    nsIDOMNode_GetNodeValue((*This).nsnode, core::ptr::addr_of_mut!(val_str));
    nsAString_GetData(core::ptr::addr_of_mut!(val_str), core::ptr::addr_of_mut!(val));

    if *val != 0 {
        (*p).n1.n2.vt = VT_BSTR as VARTYPE;
        (*p).n1.n2.n3.bstrVal = SysAllocString(val as *const OLECHAR);
    } else {
        (*p).n1.n2.vt = VT_NULL as VARTYPE;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(val_str));

    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_get_firstChild(iface: *mut IHTMLDOMNode, p: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut nschild: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    nsIDOMNode_GetFirstChild((*This).nsnode, core::ptr::addr_of_mut!(nschild));
    if nschild.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).doc, nschild, TRUE, core::ptr::addr_of_mut!(node));
    nsIDOMNode_Release(nschild);
    if hres < 0 {
        return hres;
    }

    *p = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_get_lastChild(iface: *mut IHTMLDOMNode, p: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut nschild: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    nsIDOMNode_GetLastChild((*This).nsnode, core::ptr::addr_of_mut!(nschild));
    if nschild.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).doc, nschild, TRUE, core::ptr::addr_of_mut!(node));
    nsIDOMNode_Release(nschild);
    if hres < 0 {
        return hres;
    }

    *p = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_get_previousSibling(iface: *mut IHTMLDOMNode, p: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut nschild: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT;

    nsIDOMNode_GetPreviousSibling((*This).nsnode, core::ptr::addr_of_mut!(nschild));
    if nschild.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).doc, nschild, TRUE, core::ptr::addr_of_mut!(node));
    nsIDOMNode_Release(nschild);
    if hres < 0 {
        return hres;
    }

    *p = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMNode_get_nextSibling(iface: *mut IHTMLDOMNode, p: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(iface);
    let mut nssibling: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0" as *const u8 as *const i8,
            b"HTMLDOMNode_get_nextSibling\0" as *const u8 as *const i8,
            998 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    nsIDOMNode_GetNextSibling((*This).nsnode, &raw mut nssibling);
    if nssibling.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).doc, nssibling, TRUE, &raw mut node);
    nsIDOMNode_Release(nssibling);
    if hres < 0 {
        return hres;
    }

    *p = &raw mut (*node).IHTMLDOMNode_iface;
    return S_OK;
}

unsafe extern "C" fn get_node_obj(iface: *mut IHTMLDOMNode) -> *mut HTMLDOMNode {
    let mut ret: *mut HTMLDOMNode = core::ptr::null_mut();

    if (*iface).lpVtbl != core::ptr::addr_of!(HTMLDOMNodeVtbl) {
        return core::ptr::null_mut();
    }

    ret = impl_from_IHTMLDOMNode(iface);
    node_addref(ret);
    return ret;
}

unsafe extern "C" fn impl_from_IHTMLDOMNode2(
    iface: *mut IHTMLDOMNode2,
) -> *mut HTMLDOMNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMNode, IHTMLDOMNode2_iface)) as *mut HTMLDOMNode
}

unsafe extern "system" fn HTMLDOMNode2_QueryInterface(
    iface: *mut IHTMLDOMNode2,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface), riid, ppv);
}
unsafe extern "system" fn HTMLDOMNode2_AddRef(iface: *mut IHTMLDOMNode2) -> ULONG {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLDOMNode2_Release(iface: *mut IHTMLDOMNode2) -> ULONG {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLDOMNode2_GetTypeInfoCount(iface: *mut IHTMLDOMNode2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDOMNode2_GetTypeInfo(
    mut iface: *mut IHTMLDOMNode2,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLDOMNode2_GetIDsOfNames(
    mut iface: *mut IHTMLDOMNode2,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*This).event_target.dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLDOMNode2_Invoke(
    iface: *mut IHTMLDOMNode2,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).event_target.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn HTMLDOMNode2_get_ownerDocument(iface: *mut IHTMLDOMNode2, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode2(iface);

    /* FIXME: Better check for document node */
    if This == core::ptr::addr_of_mut!((*(*This).doc).node) {
        *p = core::ptr::null_mut();
    } else {
        *p = core::ptr::addr_of_mut!((*(*This).doc).basedoc.IHTMLDocument2_iface) as *mut IDispatch;
        IDispatch_AddRef(*p);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDOMNode_QI(This: *mut HTMLDOMNode, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLDOMNode), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLDOMNode2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMNode2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_nsXPCOMCycleCollectionParticipant), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!(node_ccp) as *mut core::ffi::c_void;
        return NS_OK;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_nsCycleCollectionISupports), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMNode_iface) as *mut core::ffi::c_void;
        return NS_OK;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).event_target.dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDOMNode_destructor(This: *mut HTMLDOMNode) {
    if !(*This).nsnode.is_null() {
        nsIDOMNode_Release((*This).nsnode);
    }
    if !(*This).doc.is_null() && core::ptr::addr_of_mut!((*(*This).doc).node) != This {
        htmldoc_release(core::ptr::addr_of_mut!((*(*This).doc).basedoc));
    }
    if !(*This).event_target.ptr.is_null() {
        release_event_target((*This).event_target.ptr);
    }
}

unsafe extern "C" fn HTMLDOMNode_clone(This: *mut HTMLDOMNode, nsnode: *mut nsIDOMNode, ret: *mut *mut HTMLDOMNode) -> HRESULT {
    return create_node((*This).doc, nsnode, ret);
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDOMNode_Init(doc: *mut HTMLDocumentNode, node: *mut HTMLDOMNode, nsnode: *mut nsIDOMNode) {
    let mut nsres: nsresult;

    (*node).IHTMLDOMNode_iface.lpVtbl = core::ptr::addr_of!(HTMLDOMNodeVtbl);
    (*node).IHTMLDOMNode2_iface.lpVtbl = core::ptr::addr_of!(HTMLDOMNode2Vtbl);

    ccref_init(core::ptr::addr_of_mut!((*node).ccref), 1);

    if core::ptr::addr_of_mut!((*doc).node) != node {
        htmldoc_addref(core::ptr::addr_of_mut!((*doc).basedoc));
    }
    (*node).doc = doc;

    nsIDOMNode_AddRef(nsnode);
    (*node).nsnode = nsnode;

    nsres = nsIDOMNode_SetMshtmlNode(nsnode, core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface) as *mut nsISupports);
    assert!(nsres == NS_OK);
}

unsafe extern "C" fn create_node(doc: *mut HTMLDocumentNode, nsnode: *mut nsIDOMNode, ret: *mut *mut HTMLDOMNode) -> HRESULT {
    let mut node_type: UINT16 = 0;
    let mut hres: HRESULT = 0;

    nsIDOMNode_GetNodeType(nsnode, core::ptr::addr_of_mut!(node_type));

    match node_type as i32 {
        ELEMENT_NODE => {
            let mut elem: *mut HTMLElement = core::ptr::null_mut();
            hres = HTMLElement_Create(doc, nsnode, FALSE, core::ptr::addr_of_mut!(elem));
            if hres < 0 {
                return hres;
            }
            *ret = core::ptr::addr_of_mut!((*elem).node);
        }
        TEXT_NODE => {
            hres = HTMLDOMTextNode_Create(doc, nsnode, ret);
            if hres < 0 {
                return hres;
            }
        }
        /* doctype nodes are represented as comment nodes (at least in quirks mode) */
        DOCUMENT_TYPE_NODE | COMMENT_NODE => {
            let mut comment: *mut HTMLElement = core::ptr::null_mut();
            hres = HTMLCommentElement_Create(doc, nsnode, core::ptr::addr_of_mut!(comment));
            if hres < 0 {
                return hres;
            }
            *ret = core::ptr::addr_of_mut!((*comment).node);
        }
        ATTRIBUTE_NODE => {
            ERR!("Called on attribute node\n");
            return E_UNEXPECTED;
        }
        _ => {
            let mut node: *mut HTMLDOMNode = core::ptr::null_mut();

            node = heap_alloc_zero(core::mem::size_of::<HTMLDOMNode>()) as *mut HTMLDOMNode;
            if node.is_null() {
                return E_OUTOFMEMORY;
            }

            (*node).vtbl = core::ptr::addr_of!(HTMLDOMNodeImplVtbl);
            HTMLDOMNode_Init(doc, node, nsnode);
            *ret = node;
        }
    }

    return S_OK;
}

unsafe extern "C" fn HTMLDOMNode_traverse(
    ccp: *mut core::ffi::c_void,
    p: *mut core::ffi::c_void,
    cb: *mut nsCycleCollectionTraversalCallback,
) -> nsresult {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(p as *mut IHTMLDOMNode);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDOMNode_traverse\0" as *const u8 as *const core::ffi::c_char,
            1271 as core::ffi::c_int,
            b"%p\n\0" as *const u8 as *const core::ffi::c_char,
            This,
        );
    }

    describe_cc_node(
        &raw mut (*This).ccref,
        b"HTMLDOMNode\0" as *const u8 as *const core::ffi::c_char,
        cb,
    );

    if !(*This).nsnode.is_null() {
        note_cc_edge(
            (*This).nsnode as *mut nsISupports,
            b"This->nsnode\0" as *const u8 as *const core::ffi::c_char,
            cb,
        );
    }
    if !(*This).doc.is_null() && &raw mut (*(*This).doc).node != This {
        note_cc_edge(
            &raw mut (*(*This).doc).node.IHTMLDOMNode_iface as *mut nsISupports,
            b"This->doc\0" as *const u8 as *const core::ffi::c_char,
            cb,
        );
    }
    dispex_traverse(&raw mut (*This).event_target.dispex, cb);

    if let Some(traverse) = (*(*This).vtbl).traverse {
        traverse(This, cb);
    }

    return NS_OK;
}

unsafe extern "C" fn HTMLDOMNode_unlink(mut p: *mut ::core::ffi::c_void) -> nsresult {
    let mut This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(p as *mut IHTMLDOMNode);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlnode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMNode_unlink\0" as *const u8 as *const ::core::ffi::c_char,
            1291 as ::core::ffi::c_int,
            b"%p\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if (*(*This).vtbl).unlink.is_some() {
        (*(*This).vtbl).unlink.expect("non-null function pointer")(This);
    }
    dispex_unlink(core::ptr::addr_of_mut!((*This).event_target.dispex));
    if !(*This).nsnode.is_null() {
        let mut nsnode: *mut nsIDOMNode = (*This).nsnode;
        (*This).nsnode = core::ptr::null_mut::<nsIDOMNode>();
        nsIDOMNode_Release(nsnode);
    }
    if !(*This).doc.is_null() && core::ptr::addr_of_mut!((*(*This).doc).node) != This {
        let mut doc: *mut HTMLDocument = core::ptr::addr_of_mut!((*(*This).doc).basedoc);
        (*This).doc = core::ptr::null_mut::<HTMLDocumentNode>();
        htmldoc_release(doc);
    } else {
        (*This).doc = core::ptr::null_mut::<HTMLDocumentNode>();
    }
    return NS_OK;
}

unsafe extern "C" fn HTMLDOMNode_delete_cycle_collectable(p: *mut core::ffi::c_void) {
    let This: *mut HTMLDOMNode = impl_from_IHTMLDOMNode(p as *mut IHTMLDOMNode);

    if (*(*This).vtbl).unlink.is_some() {
        (*(*This).vtbl).unlink.expect("non-null function pointer")(This);
    }
    (*(*This).vtbl).destructor.expect("non-null function pointer")(This);
    release_dispex(core::ptr::addr_of_mut!((*This).event_target.dispex));
    heap_free(This as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn init_node_cc() {
    static mut node_ccp_callback: CCObjCallback = unsafe {
        CCObjCallback {
            traverse: Some(
                HTMLDOMNode_traverse
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut nsCycleCollectionTraversalCallback,
                    ) -> nsresult,
            ),
            unlink: Some(
                HTMLDOMNode_unlink as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> nsresult,
            ),
            delete_cycle_collectable: Some(
                HTMLDOMNode_delete_cycle_collectable
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
        }
    };
    ccp_init(
        core::ptr::addr_of_mut!(node_ccp),
        core::ptr::addr_of!(node_ccp_callback),
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_node(
    This: *mut HTMLDocumentNode,
    nsnode: *mut nsIDOMNode,
    create: BOOL,
    ret: *mut *mut HTMLDOMNode,
) -> HRESULT {
    let mut unk: *mut nsISupports = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsIDOMNode_GetMshtmlNode(nsnode, core::ptr::addr_of_mut!(unk));
    assert!(nsres == NS_OK);

    if !unk.is_null() {
        *ret = get_node_obj(unk as *mut IHTMLDOMNode);
        nsISupports_Release(unk);
        return NS_OK;
    }

    if create == 0 {
        *ret = core::ptr::null_mut();
        return S_OK;
    }

    return create_node(This, nsnode, ret);
}

// COM vtable tables — generated from htmlnode.c by vtbl_gen.py
/// htmlnode.c:177 `static const IEnumVARIANTVtbl HTMLDOMChildrenCollectionEnumVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HTMLDOMChildrenCollectionEnumVtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(HTMLDOMChildrenCollectionEnum_QueryInterface),
    AddRef: Some(HTMLDOMChildrenCollectionEnum_AddRef),
    Release: Some(HTMLDOMChildrenCollectionEnum_Release),
    Next: Some(HTMLDOMChildrenCollectionEnum_Next),
    Skip: Some(HTMLDOMChildrenCollectionEnum_Skip),
    Reset: Some(HTMLDOMChildrenCollectionEnum_Reset),
    Clone: Some(HTMLDOMChildrenCollectionEnum_Clone),
};

/// htmlnode.c:338 `static const IHTMLDOMChildrenCollectionVtbl HTMLDOMChildrenCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMChildrenCollectionVtbl: IHTMLDOMChildrenCollectionVtbl = IHTMLDOMChildrenCollectionVtbl {
    QueryInterface: Some(HTMLDOMChildrenCollection_QueryInterface),
    AddRef: Some(HTMLDOMChildrenCollection_AddRef),
    Release: Some(HTMLDOMChildrenCollection_Release),
    GetTypeInfoCount: Some(HTMLDOMChildrenCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMChildrenCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMChildrenCollection_GetIDsOfNames),
    Invoke: Some(HTMLDOMChildrenCollection_Invoke),
    get_length: Some(HTMLDOMChildrenCollection_get_length),
    get__newEnum: Some(HTMLDOMChildrenCollection_get__newEnum),
    item: Some(HTMLDOMChildrenCollection_item),
};

/// htmlnode.c:1015 `static const IHTMLDOMNodeVtbl HTMLDOMNodeVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMNodeVtbl: IHTMLDOMNodeVtbl = IHTMLDOMNodeVtbl {
    QueryInterface: Some(HTMLDOMNode_QueryInterface),
    AddRef: Some(HTMLDOMNode_AddRef),
    Release: Some(HTMLDOMNode_Release),
    GetTypeInfoCount: Some(HTMLDOMNode_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMNode_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMNode_GetIDsOfNames),
    Invoke: Some(HTMLDOMNode_Invoke),
    get_nodeType: Some(HTMLDOMNode_get_nodeType),
    get_parentNode: Some(HTMLDOMNode_get_parentNode),
    hasChildNodes: Some(HTMLDOMNode_hasChildNodes),
    get_childNodes: Some(HTMLDOMNode_get_childNodes),
    get_attributes: Some(HTMLDOMNode_get_attributes),
    insertBefore: Some(HTMLDOMNode_insertBefore),
    removeChild: Some(HTMLDOMNode_removeChild),
    replaceChild: Some(HTMLDOMNode_replaceChild),
    cloneNode: Some(HTMLDOMNode_cloneNode),
    removeNode: Some(HTMLDOMNode_removeNode),
    swapNode: Some(HTMLDOMNode_swapNode),
    replaceNode: Some(HTMLDOMNode_replaceNode),
    appendChild: Some(HTMLDOMNode_appendChild),
    get_nodeName: Some(HTMLDOMNode_get_nodeName),
    put_nodeValue: Some(HTMLDOMNode_put_nodeValue),
    get_nodeValue: Some(HTMLDOMNode_get_nodeValue),
    get_firstChild: Some(HTMLDOMNode_get_firstChild),
    get_lastChild: Some(HTMLDOMNode_get_lastChild),
    get_previousSibling: Some(HTMLDOMNode_get_previousSibling),
    get_nextSibling: Some(HTMLDOMNode_get_nextSibling),
};

/// htmlnode.c:1131 `static const IHTMLDOMNode2Vtbl HTMLDOMNode2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMNode2Vtbl: IHTMLDOMNode2Vtbl = IHTMLDOMNode2Vtbl {
    QueryInterface: Some(HTMLDOMNode2_QueryInterface),
    AddRef: Some(HTMLDOMNode2_AddRef),
    Release: Some(HTMLDOMNode2_Release),
    GetTypeInfoCount: Some(HTMLDOMNode2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMNode2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMNode2_GetIDsOfNames),
    Invoke: Some(HTMLDOMNode2_Invoke),
    get_ownerDocument: Some(HTMLDOMNode2_get_ownerDocument),
};

/// htmlnode.c:1189 `static const NodeImplVtbl HTMLDOMNodeImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMNodeImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLDOMNode_QI),
    destructor: Some(HTMLDOMNode_destructor),
    cpc_entries: HTMLDOMNode_cpc,
    clone: Some(HTMLDOMNode_clone),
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
