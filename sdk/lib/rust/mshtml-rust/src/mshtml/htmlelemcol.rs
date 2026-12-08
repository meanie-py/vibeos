use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlelem::get_elem_attr_value;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLElementColection_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: Some(
            HTMLElementCollection_get_dispid
                as unsafe extern "C" fn(*mut DispatchEx, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            HTMLElementCollection_invoke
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

static mut HTMLElementCollection_iface_tids: [tid_t; 2] = [IHTMLElementCollection_tid, NULL_tid];

static mut HTMLElementCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLElementColection_dispex_vtbl,
        disp_tid: DispHTMLElementCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLElementCollection_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLElementCollection {
    pub dispex: DispatchEx,
    pub IHTMLElementCollection_iface: IHTMLElementCollection,

    pub elems: *mut *mut HTMLElement,
    pub len: DWORD,

    pub ref_: LONG,
}

#[repr(C)]
pub struct HTMLElementCollectionEnum {
    pub IEnumVARIANT_iface: IEnumVARIANT,

    pub ref_: LONG,

    pub iter: ULONG,
    pub col: *mut HTMLElementCollection,
}

#[repr(C)]
pub struct elem_vector_t {
    pub buf: *mut *mut HTMLElement,
    pub len: DWORD,
    pub size: DWORD,
}

// MSHTML_DISPID_CUSTOM_MIN (macro from mshtml_private.h, not in the import list)
pub const MSHTML_DISPID_CUSTOM_MIN: LONG = 0x6000_0000;

pub const DISPID_ELEMCOL_0: LONG = MSHTML_DISPID_CUSTOM_MIN;

unsafe extern "C" fn elem_vector_add(buf: *mut elem_vector_t, elem: *mut HTMLElement) {
    if (*buf).len == (*buf).size {
        (*buf).size <<= 1;
        (*buf).buf = heap_realloc(
            (*buf).buf as *mut core::ffi::c_void,
            ((*buf).size as usize).wrapping_mul(core::mem::size_of::<*mut HTMLElement>()),
        ) as *mut *mut HTMLElement;
    }

    let fresh15 = (*buf).len;
    (*buf).len = (*buf).len.wrapping_add(1);
    let fresh16 = (*buf).buf.offset(fresh15 as isize);
    *fresh16 = elem;
}

unsafe extern "C" fn elem_vector_normalize(buf: *mut elem_vector_t) {
    if (*buf).len == 0 {
        heap_free((*buf).buf as *mut ::core::ffi::c_void);
        (*buf).buf = core::ptr::null_mut();
    } else if (*buf).size > (*buf).len {
        (*buf).buf = heap_realloc(
            (*buf).buf as *mut ::core::ffi::c_void,
            ((*buf).len as usize).wrapping_mul(core::mem::size_of::<*mut HTMLElement>()),
        ) as *mut *mut HTMLElement;
    }
    (*buf).size = (*buf).len;
}

unsafe extern "C" fn is_elem_node(node: *mut nsIDOMNode) -> BOOL {
    let mut type_: UINT16 = 0 as UINT16;

    nsIDOMNode_GetNodeType(node, &mut type_ as *mut UINT16);

    return (type_ as i32 == ELEMENT_NODE as i32 || type_ as i32 == COMMENT_NODE as i32) as BOOL;
}

unsafe extern "C" fn impl_from_IEnumVARIANT(
    iface: *mut IEnumVARIANT,
) -> *mut HTMLElementCollectionEnum {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElementCollectionEnum, IEnumVARIANT_iface)) as *mut HTMLElementCollectionEnum
}
unsafe extern "system" fn HTMLElementCollectionEnum_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);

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

unsafe extern "system" fn HTMLElementCollectionEnum_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLElementCollectionEnum_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        IHTMLElementCollection_Release(core::ptr::addr_of_mut!(
            (*(*This).col).IHTMLElementCollection_iface
        ));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLElementCollectionEnum_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    rgVar: *mut VARIANT,
    pCeltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);
    let mut fetched: ULONG = 0;

    while (*This).iter.wrapping_add(fetched) < (*(*This).col).len && fetched < celt {
        (*rgVar.offset(fetched as isize)).n1.n2.vt = VT_DISPATCH as VARTYPE;
        (*rgVar.offset(fetched as isize)).n1.n2.n3.pdispVal =
            core::ptr::addr_of_mut!(
                (**(*(*This).col).elems.offset((*This).iter.wrapping_add(fetched) as isize))
                    .IHTMLElement_iface
            ) as *mut IDispatch;
        IDispatch_AddRef((*rgVar.offset(fetched as isize)).n1.n2.n3.pdispVal);
        fetched = fetched.wrapping_add(1);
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

unsafe extern "system" fn HTMLElementCollectionEnum_Skip(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
) -> HRESULT {
    let mut This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);

    if (*This).iter.wrapping_add(celt) > (*(*This).col).len {
        (*This).iter = (*(*This).col).len as ULONG;
        return S_FALSE;
    }

    (*This).iter = (*This).iter.wrapping_add(celt);
    return S_OK;
}

unsafe extern "system" fn HTMLElementCollectionEnum_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);

    (*This).iter = 0;
    return S_OK;
}
unsafe extern "system" fn HTMLElementCollectionEnum_Clone(
    mut iface: *mut IEnumVARIANT,
    mut ppEnum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElementCollectionEnum = impl_from_IEnumVARIANT(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollectionEnum_Clone\0" as *const u8 as *const ::core::ffi::c_char,
            183 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ppEnum,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLElementCollection(
    iface: *mut IHTMLElementCollection,
) -> *mut HTMLElementCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElementCollection, IHTMLElementCollection_iface)) as *mut HTMLElementCollection
}

unsafe extern "system" fn HTMLElementCollection_QueryInterface(
    iface: *mut IHTMLElementCollection,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLElementCollection_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLElementCollection, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLElementCollection_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IHTMLElementCollection_AddRef(&raw mut (*This).IHTMLElementCollection_iface);
    return S_OK;
}
unsafe extern "system" fn HTMLElementCollection_AddRef(mut iface: *mut IHTMLElementCollection) -> ULONG {
    let mut This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    let mut ref_0: LONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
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
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            230 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLElementCollection_Release(
    iface: *mut IHTMLElementCollection,
) -> ULONG {
    let mut This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    let mut ref_0: LONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut LONG,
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
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_Release\0" as *const u8 as *const ::core::ffi::c_char,
            240 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    if ref_0 == 0 {
        let mut i: ::core::ffi::c_uint = 0;
        i = 0 as ::core::ffi::c_uint;
        while i < (*This).len {
            node_release(core::ptr::addr_of_mut!((**(*This).elems.offset(i as isize)).node));
            i = i.wrapping_add(1);
        }
        heap_free((*This).elems as *mut ::core::ffi::c_void);
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLElementCollection_GetTypeInfoCount(
    iface: *mut IHTMLElementCollection,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLElementCollection_GetTypeInfo(
    iface: *mut IHTMLElementCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLElementCollection_GetIDsOfNames(
    iface: *mut IHTMLElementCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLElementCollection_Invoke(
    iface: *mut IHTMLElementCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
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
unsafe extern "system" fn HTMLElementCollection_toString(
    mut iface: *mut IHTMLElementCollection,
    mut String: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_toString\0" as *const u8 as *const ::core::ffi::c_char,
            291 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            String,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElementCollection_put_length(
    mut iface: *mut IHTMLElementCollection,
    mut v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_put_length\0" as *const u8 as *const ::core::ffi::c_char,
            299 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElementCollection_get_length(
    mut iface: *mut IHTMLElementCollection,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_get_length\0" as *const u8 as *const ::core::ffi::c_char,
            308 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    *p = (*This).len as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLElementCollection_get__newEnum(
    mut iface: *mut IHTMLElementCollection,
    mut p: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    let mut ret: *mut HTMLElementCollectionEnum = core::ptr::null_mut::<HTMLElementCollectionEnum>();
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const i8,
            b"HTMLElementCollection_get__newEnum\0" as *const u8 as *const i8,
            320 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    ret = heap_alloc(core::mem::size_of::<HTMLElementCollectionEnum>()) as *mut HTMLElementCollectionEnum;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(HTMLElementCollectionEnumVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).iter = 0 as ULONG;

    IHTMLElementCollection_AddRef(core::ptr::addr_of_mut!((*This).IHTMLElementCollection_iface));
    (*ret).col = This;

    *p = core::ptr::addr_of_mut!((*ret).IEnumVARIANT_iface) as *mut IUnknown;
    return S_OK;
}

unsafe extern "C" fn is_elem_id(elem: *mut HTMLElement, name: LPCWSTR) -> BOOL {
    let mut elem_id: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = IHTMLElement_get_id(core::ptr::addr_of_mut!((*elem).IHTMLElement_iface), core::ptr::addr_of_mut!(elem_id));
    if hres < 0 {
        WARN!("IHTMLElement_get_id failed: 0x%08x\n", hres);
        return FALSE;
    }

    if !elem_id.is_null() && strcmpW(elem_id, name) == 0 {
        SysFreeString(elem_id);
        return TRUE;
    }

    SysFreeString(elem_id);
    return FALSE;
}

unsafe extern "C" fn is_elem_name(elem: *mut HTMLElement, name: LPCWSTR) -> BOOL {
    let mut str: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut ret: BOOL = FALSE;
    let mut nsres: nsresult = 0;

    static mut nameW: [PRUnichar; 5] = [
        'n' as u16,
        'a' as u16,
        'm' as u16,
        'e' as u16,
        0 as PRUnichar,
    ];

    if (*elem).nselem.is_null() {
        return FALSE;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    nsIDOMHTMLElement_GetId((*elem).nselem, core::ptr::addr_of_mut!(nsstr));
    nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(str));
    if strcmpiW(str, name) == 0 {
        nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
        return TRUE;
    }

    nsres = get_elem_attr_value(
        (*elem).nselem,
        core::ptr::addr_of!(nameW) as *const PRUnichar,
        core::ptr::addr_of_mut!(nsstr),
        core::ptr::addr_of_mut!(str),
    );
    if NS_SUCCEEDED(nsres) != 0 {
        ret = (strcmpiW(str, name) == 0) as BOOL;
        nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    }

    return ret;
}

unsafe extern "C" fn get_item_idx(mut This: *mut HTMLElementCollection, mut idx: UINT, mut ret: *mut *mut IDispatch) -> HRESULT {
    if idx < (*This).len {
        *ret = *(*This).elems.offset(idx as isize) as *mut IDispatch;
        IDispatch_AddRef(*ret);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElementCollection_item(
    iface: *mut IHTMLElementCollection,
    mut name: VARIANT,
    mut index: VARIANT,
    pdisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    let mut hres: HRESULT = S_OK;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_item\0" as *const u8 as *const ::core::ffi::c_char,
            402 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut name),
            debugstr_variant(&raw mut index),
            pdisp,
        );
    }

    *pdisp = ::core::ptr::null_mut::<IDispatch>();

    match V_VT(&raw mut name) {
        VT_I4 | VT_INT => {
            if V_I4(&raw mut name) < 0 {
                return E_INVALIDARG;
            }
            hres = get_item_idx(This, V_I4(&raw mut name) as UINT, pdisp);
        }

        VT_UI4 | VT_UINT => {
            hres = get_item_idx(This, V_UINT(&raw mut name), pdisp);
        }

        VT_BSTR => {
            let mut i: DWORD = 0;

            if V_VT(&raw mut index) == VT_I4 {
                let mut idx: LONG = V_I4(&raw mut index);

                if idx < 0 {
                    return E_INVALIDARG;
                }

                i = 0;
                while i < (*This).len {
                    if is_elem_name(
                        *(*This).elems.offset(i as isize),
                        V_BSTR(&raw mut name) as LPCWSTR,
                    ) != 0
                        && {
                            let fresh = idx;
                            idx = idx - 1;
                            fresh == 0
                        }
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }

                if i != (*This).len {
                    *pdisp = &raw mut (**(*This).elems.offset(i as isize)).IHTMLElement_iface
                        as *mut IDispatch;
                    IDispatch_AddRef(*pdisp);
                }
            } else {
                let mut buf: elem_vector_t = elem_vector_t {
                    buf: ::core::ptr::null_mut::<*mut HTMLElement>(),
                    len: 0,
                    size: 8,
                };

                buf.buf = heap_alloc(
                    (buf.size as usize).wrapping_mul(
                        ::core::mem::size_of::<*mut HTMLElement>() as usize,
                    ),
                ) as *mut *mut HTMLElement;

                i = 0;
                while i < (*This).len {
                    if is_elem_name(
                        *(*This).elems.offset(i as isize),
                        V_BSTR(&raw mut name) as LPCWSTR,
                    ) != 0
                    {
                        node_addref(
                            &raw mut (**(*This).elems.offset(i as isize)).node,
                        );
                        elem_vector_add(
                            &raw mut buf,
                            *(*This).elems.offset(i as isize),
                        );
                    }
                    i = i.wrapping_add(1);
                }

                if buf.len > 1 {
                    elem_vector_normalize(&raw mut buf);
                    *pdisp = HTMLElementCollection_Create(buf.buf, buf.len) as *mut IDispatch;
                } else {
                    if buf.len == 1 {
                        /* Already AddRef-ed */
                        *pdisp = &raw mut (**buf.buf.offset(0 as isize))
                            .IHTMLElement_iface as *mut IDispatch;
                    }

                    heap_free(buf.buf as *mut ::core::ffi::c_void);
                }
            }
        }

        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/htmlelemcol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"HTMLElementCollection_item\0" as *const u8
                        as *const ::core::ffi::c_char,
                    465 as ::core::ffi::c_int,
                    b"Unsupported name %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    debugstr_variant(&raw mut name),
                );
            }
            hres = E_NOTIMPL;
        }
    }

    if hres >= 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/htmlelemcol.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElementCollection_item\0" as *const u8
                    as *const ::core::ffi::c_char,
                470 as ::core::ffi::c_int,
                b"returning %p\n\0" as *const u8 as *const ::core::ffi::c_char,
                *pdisp,
            );
        }
    }
    return hres;
}

unsafe extern "system" fn HTMLElementCollection_tags(
    iface: *mut IHTMLElementCollection,
    mut tagName: VARIANT,
    pdisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut HTMLElementCollection = impl_from_IHTMLElementCollection(iface);
    let mut i: DWORD;
    let mut tag_str: nsAString = core::mem::zeroed();
    let mut tag: *const PRUnichar = core::ptr::null();
    let mut buf: elem_vector_t = elem_vector_t {
        buf: core::ptr::null_mut(),
        len: 0,
        size: 8,
    };

    if V_VT(&raw mut tagName) != VT_BSTR {
        WARN!("Invalid arg\n");
        return DISP_E_MEMBERNOTFOUND;
    }

    buf.buf = heap_alloc(
        (buf.size as usize).wrapping_mul(core::mem::size_of::<*mut HTMLElement>()),
    ) as *mut *mut HTMLElement;

    nsAString_Init(&raw mut tag_str, core::ptr::null());

    i = 0;
    while i < (*This).len {
        'body: {
            if (**(*This).elems.offset(i as isize)).nselem.is_null() {
                break 'body;
            }

            nsIDOMHTMLElement_GetTagName(
                (**(*This).elems.offset(i as isize)).nselem,
                &raw mut tag_str,
            );
            nsAString_GetData(&raw mut tag_str, &raw mut tag);

            if CompareStringW(
                LOCALE_SYSTEM_DEFAULT,
                NORM_IGNORECASE,
                tag as LPCWSTR,
                -1,
                V_BSTR(&raw mut tagName) as LPCWSTR,
                -1,
            ) == CSTR_EQUAL
            {
                node_addref(&raw mut (**(*This).elems.offset(i as isize)).node);
                elem_vector_add(&raw mut buf, *(*This).elems.offset(i as isize));
            }
        }
        i = i.wrapping_add(1);
    }

    nsAString_Finish(&raw mut tag_str);
    elem_vector_normalize(&raw mut buf);

    *pdisp = HTMLElementCollection_Create(buf.buf, buf.len) as *mut IDispatch;
    return S_OK;
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLElementCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElementCollection, dispex)) as *mut HTMLElementCollection
}

unsafe extern "C" fn HTMLElementCollection_get_dispid(
    mut dispex: *mut DispatchEx,
    mut name: BSTR,
    mut flags: DWORD,
    mut dispid: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLElementCollection = impl_from_DispatchEx(dispex);
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut idx: DWORD = 0 as DWORD;
    if *name == 0 {
        return DISP_E_UNKNOWNNAME;
    }
    ptr = name as *mut WCHAR;
    while *ptr != 0 && isdigitW(*ptr) != 0 {
        idx = idx
            .wrapping_mul(10 as DWORD)
            .wrapping_add((*ptr as ::core::ffi::c_int - '0' as i32) as DWORD);
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        idx = 0 as DWORD;
        while idx < (*This).len {
            if is_elem_id(*(*This).elems.offset(idx as isize), name as LPCWSTR) != 0
                || is_elem_name(*(*This).elems.offset(idx as isize), name as LPCWSTR) != 0
            {
                break;
            }
            idx = idx.wrapping_add(1);
        }
    }
    if idx >= (*This).len {
        return DISP_E_UNKNOWNNAME;
    }
    *dispid = (DISPID_ELEMCOL_0 as DWORD).wrapping_add(idx) as DISPID;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_get_dispid\0" as *const u8 as *const ::core::ffi::c_char,
            565 as ::core::ffi::c_int,
            b"ret %x\n\0" as *const u8 as *const ::core::ffi::c_char,
            *dispid,
        );
    }
    return S_OK;
}

unsafe extern "C" fn HTMLElementCollection_invoke(
    mut dispex: *mut DispatchEx,
    mut id: DISPID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut res: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
    mut caller: *mut IServiceProvider,
) -> HRESULT {
    let mut This: *mut HTMLElementCollection = impl_from_DispatchEx(dispex);
    let mut idx: DWORD = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelemcol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElementCollection_invoke\0" as *const u8 as *const ::core::ffi::c_char,
            575 as ::core::ffi::c_int,
            b"(%p)->(%x %x %x %p %p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            id,
            lcid,
            flags as ::core::ffi::c_int,
            params,
            res,
            ei,
            caller,
        );
    }
    idx = (id as ::core::ffi::c_int - DISPID_ELEMCOL_0) as DWORD;
    if idx >= (*This).len {
        return DISP_E_UNKNOWNNAME;
    }
    match flags as ::core::ffi::c_int {
        DISPATCH_PROPERTYGET => {
            (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
            (*res).n1.n2.n3.pdispVal = &raw mut (**(*This).elems.offset(idx as isize))
                .IHTMLElement_iface as *mut IDispatch;
            IHTMLElement_AddRef(&raw mut (**(*This).elems.offset(idx as isize)).IHTMLElement_iface);
        }
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/htmlelemcol.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"HTMLElementCollection_invoke\0" as *const u8
                        as *const ::core::ffi::c_char,
                    588 as ::core::ffi::c_int,
                    b"unimplemented flags %x\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    flags as ::core::ffi::c_int,
                );
            }
            return E_NOTIMPL;
        }
    }
    return S_OK;
}

unsafe extern "C" fn create_all_list(doc: *mut HTMLDocumentNode, elem: *mut HTMLDOMNode, buf: *mut elem_vector_t) {
    let mut nsnode_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut iter: *mut nsIDOMNode = core::ptr::null_mut();
    let mut list_len: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMNode_GetChildNodes((*elem).nsnode, core::ptr::addr_of_mut!(nsnode_list));
    if NS_FAILED(nsres) {
        ERR!("GetChildNodes failed: %08x\n", nsres);
        return;
    }

    nsIDOMNodeList_GetLength(nsnode_list, core::ptr::addr_of_mut!(list_len));
    if list_len == 0 {
        return;
    }

    i = 0;
    while i < list_len {
        'body: {
            nsres = nsIDOMNodeList_Item(nsnode_list, i, core::ptr::addr_of_mut!(iter));
            if NS_FAILED(nsres) {
                ERR!("Item failed: %08x\n", nsres);
                break 'body;
            }

            if is_elem_node(iter) != 0 {
                let mut node: *mut HTMLDOMNode = core::ptr::null_mut();

                hres = get_node(doc, iter, TRUE, core::ptr::addr_of_mut!(node));
                if hres < 0 {
                    break 'body;
                }

                elem_vector_add(buf, elem_from_HTMLDOMNode(node));
                create_all_list(doc, node, buf);
            }
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn create_all_collection(node: *mut HTMLDOMNode, include_root: BOOL) -> *mut IHTMLElementCollection {
    let mut buf: elem_vector_t = elem_vector_t {
        buf: core::ptr::null_mut(),
        len: 0,
        size: 8,
    };

    buf.buf = heap_alloc(
        (buf.size as usize).wrapping_mul(core::mem::size_of::<*mut HTMLElement>()),
    ) as *mut *mut HTMLElement;

    if include_root != 0 {
        node_addref(node);
        elem_vector_add(
            core::ptr::addr_of_mut!(buf),
            elem_from_HTMLDOMNode(node),
        );
    }
    create_all_list((*node).doc, node, core::ptr::addr_of_mut!(buf));
    elem_vector_normalize(core::ptr::addr_of_mut!(buf));

    return HTMLElementCollection_Create(buf.buf, buf.len);
}
#[no_mangle]
pub unsafe extern "C" fn create_collection_from_nodelist(doc: *mut HTMLDocumentNode, nslist: *mut nsIDOMNodeList) -> *mut IHTMLElementCollection {
    let mut length: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut buf: elem_vector_t = elem_vector_t {
        buf: core::ptr::null_mut::<*mut HTMLElement>(),
        len: 0,
        size: 0,
    };
    let mut hres: HRESULT = 0;

    nsIDOMNodeList_GetLength(nslist, &raw mut length);

    buf.len = 0;
    buf.size = length;
    if length != 0 {
        let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();

        buf.buf = heap_alloc(
            (buf.size as usize).wrapping_mul(core::mem::size_of::<*mut HTMLElement>())
        ) as *mut *mut HTMLElement;

        i = 0;
        while i < length {
            nsIDOMNodeList_Item(nslist, i, &raw mut nsnode);
            'body: {
                if is_elem_node(nsnode) != 0 {
                    hres = get_node(doc, nsnode, TRUE, &raw mut node);
                    if hres < 0 {
                        break 'body;
                    }
                    let fresh19 = buf.len;
                    buf.len = buf.len.wrapping_add(1);
                    let fresh20 = buf.buf.offset(fresh19 as isize);
                    *fresh20 = elem_from_HTMLDOMNode(node);
                }
                nsIDOMNode_Release(nsnode);
            }
            i = i.wrapping_add(1);
        }

        elem_vector_normalize(&raw mut buf);
    } else {
        buf.buf = core::ptr::null_mut::<*mut HTMLElement>();
    }

    return HTMLElementCollection_Create(buf.buf, buf.len);
}
#[no_mangle]
pub unsafe extern "C" fn create_collection_from_htmlcol(doc: *mut HTMLDocumentNode, nscol: *mut nsIDOMHTMLCollection) -> *mut IHTMLElementCollection {
    let mut length: UINT32 = 0 as UINT32;
    let mut i: UINT32;
    let mut buf: elem_vector_t = elem_vector_t {
        buf: core::ptr::null_mut::<*mut HTMLElement>(),
        len: 0,
        size: 0,
    };
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut hres: HRESULT = S_OK as HRESULT;

    nsIDOMHTMLCollection_GetLength(nscol, core::ptr::addr_of_mut!(length));

    buf.len = length as DWORD;
    buf.size = buf.len;
    if buf.len != 0 {
        let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();

        buf.buf = heap_alloc(
            (buf.size as usize).wrapping_mul(core::mem::size_of::<*mut HTMLElement>()),
        ) as *mut *mut HTMLElement;

        i = 0 as UINT32;
        while i < length {
            nsIDOMHTMLCollection_Item(nscol, i, core::ptr::addr_of_mut!(nsnode));
            hres = get_node(doc, nsnode, TRUE as i32, core::ptr::addr_of_mut!(node));
            nsIDOMNode_Release(nsnode);
            if hres < (0 as HRESULT) {
                break;
            }
            *buf.buf.offset(i as isize) = elem_from_HTMLDOMNode(node);
            i = i.wrapping_add(1);
        }
    } else {
        buf.buf = core::ptr::null_mut::<*mut HTMLElement>();
    }

    if hres < (0 as HRESULT) {
        heap_free(buf.buf as *mut core::ffi::c_void);
        return core::ptr::null_mut::<IHTMLElementCollection>();
    }

    return HTMLElementCollection_Create(buf.buf, buf.len);
}
#[no_mangle]
pub unsafe extern "C" fn get_elem_source_index(elem: *mut HTMLElement, ret: *mut LONG) -> HRESULT {
    let mut buf: elem_vector_t = elem_vector_t {
        buf: core::ptr::null_mut(),
        len: 0,
        size: 8,
    };
    let mut parent_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut iter: *mut nsIDOMNode = core::ptr::null_mut();
    let mut parent_type: UINT16 = 0;
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut i: i32 = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    iter = (*elem).node.nsnode;
    nsIDOMNode_AddRef(iter);

    /* Find document or document fragment parent. */
    while 1 != 0 {
        nsres = nsIDOMNode_GetParentNode(iter, core::ptr::addr_of_mut!(parent_node));
        nsIDOMNode_Release(iter);
        assert(nsres == NS_OK);
        if parent_node.is_null() {
            break;
        }

        nsres = nsIDOMNode_GetNodeType(parent_node, core::ptr::addr_of_mut!(parent_type));
        assert(nsres == NS_OK);

        if parent_type != ELEMENT_NODE {
            if parent_type != DOCUMENT_NODE && parent_type != DOCUMENT_FRAGMENT_NODE {
                FIXME!("Unexpected parent_type %d\n", parent_type);
            }
            break;
        }

        iter = parent_node;
    }

    if parent_node.is_null() {
        *ret = -1;
        return S_OK;
    }

    hres = get_node(
        (*elem).node.doc,
        parent_node,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMNode_Release(parent_node);
    if hres < 0 {
        return hres;
    }

    /* Create all children collection and find the element in it.
     * This could be optimized if we ever find the reason. */
    buf.buf = heap_alloc(buf.size as usize * core::mem::size_of::<*mut HTMLElement>())
        as *mut *mut HTMLElement;
    if buf.buf.is_null() {
        IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface));
        return E_OUTOFMEMORY;
    }

    create_all_list((*elem).node.doc, node, core::ptr::addr_of_mut!(buf));

    i = 0;
    while (i as DWORD) < buf.len {
        if *buf.buf.offset(i as isize) == elem {
            break;
        }
        i += 1;
    }
    IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface));
    heap_free(buf.buf as *mut core::ffi::c_void);
    if i as DWORD == buf.len {
        return E_UNEXPECTED;
    }

    *ret = i as LONG;
    return S_OK;
}

unsafe extern "C" fn HTMLElementCollection_Create(
    elems: *mut *mut HTMLElement,
    len: DWORD,
) -> *mut IHTMLElementCollection {
    let mut ret: *mut HTMLElementCollection = heap_alloc_zero(
        core::mem::size_of::<HTMLElementCollection>() as size_t,
    ) as *mut HTMLElementCollection;

    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).IHTMLElementCollection_iface.lpVtbl = core::ptr::addr_of!(HTMLElementCollectionVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).elems = elems;
    (*ret).len = len;

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLElementCollection_iface) as *mut IUnknown,
        core::ptr::addr_of!(HTMLElementCollection_dispex) as *mut _,
    );

    return core::ptr::addr_of_mut!((*ret).IHTMLElementCollection_iface) as *mut IHTMLElementCollection;
}

// COM vtable tables — generated from htmlelemcol.c by vtbl_gen.py
/// htmlelemcol.c:187 `static const IEnumVARIANTVtbl HTMLElementCollectionEnumVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HTMLElementCollectionEnumVtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(HTMLElementCollectionEnum_QueryInterface),
    AddRef: Some(HTMLElementCollectionEnum_AddRef),
    Release: Some(HTMLElementCollectionEnum_Release),
    Next: Some(HTMLElementCollectionEnum_Next),
    Skip: Some(HTMLElementCollectionEnum_Skip),
    Reset: Some(HTMLElementCollectionEnum_Reset),
    Clone: Some(HTMLElementCollectionEnum_Clone),
};

/// htmlelemcol.c:517 `static const IHTMLElementCollectionVtbl HTMLElementCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLElementCollectionVtbl: IHTMLElementCollectionVtbl = IHTMLElementCollectionVtbl {
    QueryInterface: Some(HTMLElementCollection_QueryInterface),
    AddRef: Some(HTMLElementCollection_AddRef),
    Release: Some(HTMLElementCollection_Release),
    GetTypeInfoCount: Some(HTMLElementCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLElementCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLElementCollection_GetIDsOfNames),
    Invoke: Some(HTMLElementCollection_Invoke),
    toString: Some(HTMLElementCollection_toString),
    put_length: Some(HTMLElementCollection_put_length),
    get_length: Some(HTMLElementCollection_get_length),
    get__newEnum: Some(HTMLElementCollection_get__newEnum),
    item: Some(HTMLElementCollection_item),
    tags: Some(HTMLElementCollection_tags),
};
