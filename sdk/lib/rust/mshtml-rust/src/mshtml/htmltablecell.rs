use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlbody::nscolor_to_str;
use crate::mshtml::htmlbody::variant_to_nscolor;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLTableCell_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLTableCell_tid,
    NULL_tid,
];

static mut HTMLTableCell_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLTableCell_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLTableCell_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLTableCell {
    pub element: HTMLElement,
    pub IHTMLTableCell_iface: IHTMLTableCell,
    pub nscell: *mut nsIDOMHTMLTableCellElement,
}

unsafe extern "system" fn HTMLTableCell_QueryInterface(iface: *mut IHTMLTableCell, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLTableCell_AddRef(iface: *mut IHTMLTableCell) -> ULONG {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTableCell_Release(iface: *mut IHTMLTableCell) -> ULONG {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTableCell_GetTypeInfoCount(iface: *mut IHTMLTableCell, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTableCell_GetTypeInfo(iface: *mut IHTMLTableCell, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLTableCell_GetIDsOfNames(iface: *mut IHTMLTableCell, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLTableCell_Invoke(iface: *mut IHTMLTableCell, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLTableCell_put_rowSpan(iface: *mut IHTMLTableCell, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_put_rowSpan\0" as *const u8 as *const i8,
            89i32,
            b"(%p)->(%d)\n\0" as *const u8 as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_rowSpan(iface: *mut IHTMLTableCell, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_colSpan(iface: *mut IHTMLTableCell, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0".as_ptr() as *const i8,
            b"HTMLTableCell_put_colSpan\0".as_ptr() as *const i8,
            103i32,
            b"(%p)->(%d)\n\0".as_ptr() as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_colSpan(iface: *mut IHTMLTableCell, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        DPRINT1!("(%p)->(%p)\n", This, p);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_align(iface: *mut IHTMLTableCell, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);
    nsres = nsIDOMHTMLTableCellElement_SetAlign((*This).nscell, core::ptr::addr_of_mut!(str));
    nsAString_Finish(core::ptr::addr_of_mut!(str));
    if NS_FAILED(nsres) {
        ERR!("Set Align failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTableCell_get_align(iface: *mut IHTMLTableCell, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    let mut str: nsAString = core::mem::zeroed::<nsAString>();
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
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTableCell_get_align\0" as *const u8 as *const ::core::ffi::c_char,
            138 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableCellElement_GetAlign((*This).nscell, core::ptr::addr_of_mut!(str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(str), p);
}

unsafe extern "system" fn HTMLTableCell_put_vAlign(iface: *mut IHTMLTableCell, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_put_vAlign\0" as *const u8 as *const i8,
            149i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_vAlign(iface: *mut IHTMLTableCell, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_bgColor(iface: *mut IHTMLTableCell, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    let mut strColor: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(strColor)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLTableCellElement_SetBgColor((*This).nscell, core::ptr::addr_of_mut!(strColor));
    nsAString_Finish(core::ptr::addr_of_mut!(strColor));
    if NS_FAILED(nsres) {
        ERR!("SetBgColor(%s) failed: %08x\n", debugstr_variant(core::ptr::addr_of_mut!(v)), nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTableCell_get_bgColor(iface: *mut IHTMLTableCell, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    let mut strColor: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsAString_Init(&raw mut strColor, core::ptr::null());
    nsres = nsIDOMHTMLTableCellElement_GetBgColor((*This).nscell, &raw mut strColor);

    if NS_SUCCEEDED(nsres) {
        let mut color: *const PRUnichar = core::ptr::null();
        nsAString_GetData(&raw mut strColor, &raw mut color);
        *V_VT(p) = VT_BSTR;
        hres = nscolor_to_str(color, V_BSTR(p));
    } else {
        ERR!("GetBgColor failed: %08x\n", nsres);
        hres = E_FAIL;
    }
    nsAString_Finish(&raw mut strColor);
    return hres;
}

unsafe extern "system" fn HTMLTableCell_put_noWrap(iface: *mut IHTMLTableCell, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_noWrap(
    iface: *mut IHTMLTableCell,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_get_noWrap\0" as *const u8 as *const i8,
            216 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTableCell_put_background(
    mut iface: *mut IHTMLTableCell,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTableCell_put_background\0" as *const u8 as *const ::core::ffi::c_char,
            223 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTableCell_get_background(iface: *mut IHTMLTableCell, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTableCell_get_background\0" as *const u8 as *const ::core::ffi::c_char,
            230 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTableCell_put_borderColor(
    mut iface: *mut IHTMLTableCell,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_put_borderColor\0" as *const u8 as *const i8,
            237i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_borderColor(iface: *mut IHTMLTableCell, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_borderColorLight(
    iface: *mut IHTMLTableCell,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_put_borderColorLight\0" as *const u8 as *const i8,
            251i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_borderColorLight(iface: *mut IHTMLTableCell, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_borderColorDark(iface: *mut IHTMLTableCell, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    DPRINT1!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_borderColorDark(iface: *mut IHTMLTableCell, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTableCell_get_borderColorDark\0" as *const u8 as *const core::ffi::c_char,
            272 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_width(iface: *mut IHTMLTableCell, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_put_width\0" as *const u8 as *const i8,
            279 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_width(iface: *mut IHTMLTableCell, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                as *const u8 as *const i8,
            b"HTMLTableCell_get_width\0" as *const u8 as *const i8,
            286i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_put_height(iface: *mut IHTMLTableCell, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltablecell.c\0"
                .as_ptr() as *const i8,
            b"HTMLTableCell_put_height\0".as_ptr() as *const i8,
            293i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTableCell_get_height(iface: *mut IHTMLTableCell, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTableCell_get_cellIndex(iface: *mut IHTMLTableCell, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTableCell = impl_from_IHTMLTableCell(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLTableCellElement_GetCellIndex((*This).nscell, p);
    if NS_FAILED(nsres) {
        ERR!("Get CellIndex failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLTableCell {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTableCell, element.node)) as *mut HTMLTableCell
}

unsafe extern "C" fn HTMLTableCell_QI(iface: *mut HTMLDOMNode, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLTableCell = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTableCell_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTableCell_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLTableCell), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTableCell_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLTableCell_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLTableCell = impl_from_HTMLDOMNode(iface);

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}

unsafe extern "C" fn HTMLTableCell_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLTableCell = impl_from_HTMLDOMNode(iface);

    if !(*This).nscell.is_null() {
        note_cc_edge((*This).nscell as *mut nsISupports, b"This->nstablecell\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLTableCell_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLTableCell = impl_from_HTMLDOMNode(iface);

    if !(*This).nscell.is_null() {
        let nscell: *mut nsIDOMHTMLTableCellElement = (*This).nscell;

        (*This).nscell = core::ptr::null_mut();
        nsIDOMHTMLTableCellElement_Release(nscell);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTableCell_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLTableCell;
    let mut nsres: nsresult;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLTableCell>() as size_t) as *mut HTMLTableCell;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLTableCell_iface.lpVtbl = core::ptr::addr_of!(HTMLTableCellVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLTableCellImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLTableCell_dispex));

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLTableCellElement), core::ptr::addr_of_mut!((*ret).nscell) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmltablecell.c by vtbl_gen.py
/// htmltablecell.c:319 `static const IHTMLTableCellVtbl HTMLTableCellVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTableCellVtbl: IHTMLTableCellVtbl = IHTMLTableCellVtbl {
    QueryInterface: Some(HTMLTableCell_QueryInterface),
    AddRef: Some(HTMLTableCell_AddRef),
    Release: Some(HTMLTableCell_Release),
    GetTypeInfoCount: Some(HTMLTableCell_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTableCell_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTableCell_GetIDsOfNames),
    Invoke: Some(HTMLTableCell_Invoke),
    put_rowSpan: Some(HTMLTableCell_put_rowSpan),
    get_rowSpan: Some(HTMLTableCell_get_rowSpan),
    put_colSpan: Some(HTMLTableCell_put_colSpan),
    get_colSpan: Some(HTMLTableCell_get_colSpan),
    put_align: Some(HTMLTableCell_put_align),
    get_align: Some(HTMLTableCell_get_align),
    put_vAlign: Some(HTMLTableCell_put_vAlign),
    get_vAlign: Some(HTMLTableCell_get_vAlign),
    put_bgColor: Some(HTMLTableCell_put_bgColor),
    get_bgColor: Some(HTMLTableCell_get_bgColor),
    put_noWrap: Some(HTMLTableCell_put_noWrap),
    get_noWrap: Some(HTMLTableCell_get_noWrap),
    put_background: Some(HTMLTableCell_put_background),
    get_background: Some(HTMLTableCell_get_background),
    put_borderColor: Some(HTMLTableCell_put_borderColor),
    get_borderColor: Some(HTMLTableCell_get_borderColor),
    put_borderColorLight: Some(HTMLTableCell_put_borderColorLight),
    get_borderColorLight: Some(HTMLTableCell_get_borderColorLight),
    put_borderColorDark: Some(HTMLTableCell_put_borderColorDark),
    get_borderColorDark: Some(HTMLTableCell_get_borderColorDark),
    put_width: Some(HTMLTableCell_put_width),
    get_width: Some(HTMLTableCell_get_width),
    put_height: Some(HTMLTableCell_put_height),
    get_height: Some(HTMLTableCell_get_height),
    get_cellIndex: Some(HTMLTableCell_get_cellIndex),
};

/// htmltablecell.c:407 `static const NodeImplVtbl HTMLTableCellImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTableCellImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLTableCell_QI),
    destructor: Some(HTMLTableCell_destructor),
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
    traverse: Some(HTMLTableCell_traverse),
    unlink: Some(HTMLTableCell_unlink),
    is_text_edit: None,
};
