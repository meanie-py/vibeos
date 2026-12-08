use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmltablecell::HTMLTableCell_Create;
use crate::mshtml::htmlelemcol::create_collection_from_htmlcol;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlbody::nscolor_to_str;
use crate::mshtml::htmlbody::variant_to_nscolor;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLTableRow_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLTableRow_tid,
    NULL_tid,
];

static mut HTMLTableRow_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLTableRow_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLTableRow_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLTableRow {
    pub element: HTMLElement,
    pub IHTMLTableRow_iface: IHTMLTableRow,
    pub nsrow: *mut nsIDOMHTMLTableRowElement,
}

pub type PHTMLTableRow = *mut HTMLTableRow;

unsafe extern "system" fn HTMLTableRow_QueryInterface(
    iface: *mut IHTMLTableRow,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLTableRow_AddRef(iface: *mut IHTMLTableRow) -> ULONG {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTableRow_Release(iface: *mut IHTMLTableRow) -> ULONG {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTableRow_GetTypeInfoCount(iface: *mut IHTMLTableRow, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTableRow_GetTypeInfo(iface: *mut IHTMLTableRow, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLTableRow_GetIDsOfNames(iface: *mut IHTMLTableRow, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLTableRow_Invoke(iface: *mut IHTMLTableRow, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLTableRow_put_align(iface: *mut IHTMLTableRow, v: BSTR) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(val), v as *const PRUnichar);

    nsres = nsIDOMHTMLTableRowElement_SetAlign((*This).nsrow, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) != 0 {
        ERR!("Set Align(%s) failed!\n", debugstr_w(v));
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTableRow_get_align(iface: *mut IHTMLTableRow, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTableRow_get_align\0" as *const u8 as *const core::ffi::c_char,
            113 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(val), core::ptr::null());
    nsres = nsIDOMHTMLTableRowElement_GetAlign((*This).nsrow, core::ptr::addr_of_mut!(val));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(val), p);
}

unsafe extern "system" fn HTMLTableRow_put_vAlign(iface: *mut IHTMLTableRow, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(val), v);

    nsres = nsIDOMHTMLTableRowElement_SetVAlign((*This).nsrow, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));

    if NS_FAILED(nsres) {
        ERR!("Set VAlign(%s) failed!\n", debugstr_w(v));
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTableRow_get_vAlign(
    mut iface: *mut IHTMLTableRow,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTableRow_get_vAlign\0" as *const u8 as *const ::core::ffi::c_char,
            148 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut val, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableRowElement_GetVAlign((*This).nsrow, &raw mut val);

    return return_nsstr(nsres, &raw mut val, p);
}
unsafe extern "system" fn HTMLTableRow_put_bgColor(iface: *mut IHTMLTableRow, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(val)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLTableRowElement_SetBgColor((*This).nsrow, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));

    if NS_FAILED(nsres) != 0 {
        ERR!("Set BgColor(%s) failed!\n", debugstr_variant(core::ptr::addr_of_mut!(v)));
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLTableRow_get_bgColor(
    mut iface: *mut IHTMLTableRow,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut strColor: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    let mut color: *const PRUnichar = core::ptr::null::<PRUnichar>();
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTableRow_get_bgColor\0" as *const u8 as *const ::core::ffi::c_char,
            186 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(strColor), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableRowElement_GetBgColor((*This).nsrow, core::ptr::addr_of_mut!(strColor));

    if NS_SUCCEEDED(nsres) != 0 {
        nsAString_GetData(core::ptr::addr_of_mut!(strColor), core::ptr::addr_of_mut!(color));
        (*p).n1.n2.vt = VT_BSTR as VARTYPE;
        hres = nscolor_to_str(color as LPCWSTR, core::ptr::addr_of_mut!((*p).n1.n2.n3.bstrVal));
    } else {
        ERR!("SetBgColor failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(strColor));
    return hres;
}

unsafe extern "system" fn HTMLTableRow_put_borderColor(iface: *mut IHTMLTableRow, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0"
                as *const u8 as *const i8,
            b"HTMLTableRow_put_borderColor\0" as *const u8 as *const i8,
            207 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableRow_get_borderColor(iface: *mut IHTMLTableRow, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableRow_put_borderColorLight(iface: *mut IHTMLTableRow, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0" as *const u8 as *const i8,
            b"HTMLTableRow_put_borderColorLight\0" as *const u8 as *const i8,
            221 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableRow_get_borderColorLight(
    iface: *mut IHTMLTableRow,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0"
                as *const u8 as *const i8,
            b"HTMLTableRow_get_borderColorLight\0" as *const u8 as *const i8,
            228i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableRow_put_borderColorDark(mut iface: *mut IHTMLTableRow, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    DPRINT1!("(%p)->(%s)\n", This, debugstr_variant(&raw mut v));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableRow_get_borderColorDark(iface: *mut IHTMLTableRow, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablerow.c\0".as_ptr() as *const i8,
            b"HTMLTableRow_get_borderColorDark\0".as_ptr() as *const i8,
            242i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableRow_get_rowIndex(
    mut iface: *mut IHTMLTableRow,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLTableRowElement_GetRowIndex((*This).nsrow, p);
    if NS_FAILED(nsres) {
        ERR!("Get rowIndex failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTableRow_get_sectionRowIndex(iface: *mut IHTMLTableRow, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut nsres: nsresult = 0;
    TRACE!("(%p)->(%p)\n", This, p);
    nsres = nsIDOMHTMLTableRowElement_GetSectionRowIndex((*This).nsrow, p);
    if NS_FAILED(nsres) {
        ERR!("Get selectionRowIndex failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTableRow_get_cells(iface: *mut IHTMLTableRow, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut nscol: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    nsres = nsIDOMHTMLTableRowElement_GetCells((*This).nsrow, core::ptr::addr_of_mut!(nscol));
    if NS_FAILED(nsres) != 0 {
        ERR!("GetCells failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = create_collection_from_htmlcol((*This).element.node.doc, nscol);

    nsIDOMHTMLCollection_Release(nscol);
    return S_OK;
}

unsafe extern "system" fn HTMLTableRow_insertCell(iface: *mut IHTMLTableRow, index: LONG, row: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMHTMLTableRowElement_InsertCell((*This).nsrow, index, core::ptr::addr_of_mut!(nselem));
    if NS_FAILED(nsres) != 0 {
        ERR!("Insert Cell at %d failed: %08x\n", index, nsres);
        return E_FAIL;
    }

    hres = HTMLTableCell_Create((*This).element.node.doc, nselem, core::ptr::addr_of_mut!(elem));
    nsIDOMHTMLElement_Release(nselem);
    if hres < 0 {
        ERR!("Create TableCell failed: %08x\n", hres);
        return hres;
    }

    *row = core::ptr::addr_of_mut!((*elem).IHTMLElement_iface) as *mut IDispatch;
    return S_OK;
}

unsafe extern "system" fn HTMLTableRow_deleteCell(iface: *mut IHTMLTableRow, index: LONG) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_IHTMLTableRow(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLTableRowElement_DeleteCell((*This).nsrow, index);
    if NS_FAILED(nsres) {
        ERR!("Delete Cell failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLTableRow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTableRow, element.node)) as *mut HTMLTableRow
}

unsafe extern "C" fn HTMLTableRow_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLTableRow = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmltablerow.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLTableRow_QI\0" as *const u8 as *const core::ffi::c_char,
                373 as core::ffi::c_int,
                b"(%p)->(IID_IUnknown %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTableRow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmltablerow.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLTableRow_QI\0" as *const u8 as *const core::ffi::c_char,
                376 as core::ffi::c_int,
                b"(%p)->(IID_IDispatch %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTableRow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLTableRow), riid) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/htmltablerow.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLTableRow_QI\0" as *const u8 as *const core::ffi::c_char,
                379 as core::ffi::c_int,
                b"(%p)->(IID_IHTMLTableRow %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTableRow_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLTableRow_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLTableRow = impl_from_HTMLDOMNode(iface);

    if !(*This).nsrow.is_null() {
        note_cc_edge((*This).nsrow as *mut nsISupports, b"This->nstablerow\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLTableRow_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLTableRow = impl_from_HTMLDOMNode(iface);

    if !(*This).nsrow.is_null() {
        let nsrow: *mut nsIDOMHTMLTableRowElement = (*This).nsrow;

        (*This).nsrow = core::ptr::null_mut();
        nsIDOMHTMLTableRowElement_Release(nsrow);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTableRow_Create(mut doc: *mut HTMLDocumentNode, mut nselem: *mut nsIDOMHTMLElement, mut elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLTableRow = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLTableRow>() as usize) as *mut HTMLTableRow;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLTableRow_iface.lpVtbl = core::ptr::addr_of!(HTMLTableRowVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLTableRowImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLTableRow_dispex));

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLTableRowElement), core::ptr::addr_of_mut!((*ret).nsrow) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmltablerow.c by vtbl_gen.py
/// htmltablerow.c:334 `static const IHTMLTableRowVtbl HTMLTableRowVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTableRowVtbl: IHTMLTableRowVtbl = IHTMLTableRowVtbl {
    QueryInterface: Some(HTMLTableRow_QueryInterface),
    AddRef: Some(HTMLTableRow_AddRef),
    Release: Some(HTMLTableRow_Release),
    GetTypeInfoCount: Some(HTMLTableRow_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTableRow_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTableRow_GetIDsOfNames),
    Invoke: Some(HTMLTableRow_Invoke),
    put_align: Some(HTMLTableRow_put_align),
    get_align: Some(HTMLTableRow_get_align),
    put_vAlign: Some(HTMLTableRow_put_vAlign),
    get_vAlign: Some(HTMLTableRow_get_vAlign),
    put_bgColor: Some(HTMLTableRow_put_bgColor),
    get_bgColor: Some(HTMLTableRow_get_bgColor),
    put_borderColor: Some(HTMLTableRow_put_borderColor),
    get_borderColor: Some(HTMLTableRow_get_borderColor),
    put_borderColorLight: Some(HTMLTableRow_put_borderColorLight),
    get_borderColorLight: Some(HTMLTableRow_get_borderColorLight),
    put_borderColorDark: Some(HTMLTableRow_put_borderColorDark),
    get_borderColorDark: Some(HTMLTableRow_get_borderColorDark),
    get_rowIndex: Some(HTMLTableRow_get_rowIndex),
    get_sectionRowIndex: Some(HTMLTableRow_get_sectionRowIndex),
    get_cells: Some(HTMLTableRow_get_cells),
    insertCell: Some(HTMLTableRow_insertCell),
    deleteCell: Some(HTMLTableRow_deleteCell),
};

/// htmltablerow.c:411 `static const NodeImplVtbl HTMLTableRowImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTableRowImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLTableRow_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLTableRow_traverse),
    unlink: Some(HTMLTableRow_unlink),
    is_text_edit: None,
};
