use crate::mshtml::htmlelem::HTMLElement_Init;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const i8, function: *const i8, line: i32, fmt: *const i8, ... ) -> i32;
}

unsafe extern "system" fn HTMLTextContainer_QueryInterface(
    iface: *mut IHTMLTextContainer,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IHTMLElement_QueryInterface(core::ptr::addr_of_mut!((*This).element.IHTMLElement_iface), riid, ppv);
}

unsafe extern "system" fn HTMLTextContainer_AddRef(iface: *mut IHTMLTextContainer) -> ULONG {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IHTMLElement_AddRef(core::ptr::addr_of_mut!((*This).element.IHTMLElement_iface));
}

unsafe extern "system" fn HTMLTextContainer_Release(iface: *mut IHTMLTextContainer) -> ULONG {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IHTMLElement_Release(core::ptr::addr_of_mut!((*This).element.IHTMLElement_iface));
}

unsafe extern "system" fn HTMLTextContainer_GetTypeInfoCount(iface: *mut IHTMLTextContainer, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTextContainer_GetTypeInfo(iface: *mut IHTMLTextContainer, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLTextContainer_GetIDsOfNames(iface: *mut IHTMLTextContainer, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLTextContainer_Invoke(iface: *mut IHTMLTextContainer, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLTextContainer_createControlRange(
    iface: *mut IHTMLTextContainer,
    range: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    let _ = range;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextContainer_get_scrollHeight(iface: *mut IHTMLTextContainer, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextcont.c\0".as_ptr() as *const i8,
            b"HTMLTextContainer_get_scrollHeight\0".as_ptr() as *const i8,
            89i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return IHTMLElement2_get_scrollHeight(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}

unsafe extern "system" fn HTMLTextContainer_get_scrollWidth(iface: *mut IHTMLTextContainer, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextcont.c\0".as_ptr() as *const i8,
            b"HTMLTextContainer_get_scrollWidth\0".as_ptr() as *const i8,
            98i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return IHTMLElement2_get_scrollWidth(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}
unsafe extern "system" fn HTMLTextContainer_put_scrollTop(iface: *mut IHTMLTextContainer, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextcont.c\0"
                as *const u8 as *const i8,
            b"HTMLTextContainer_put_scrollTop\0" as *const u8 as *const i8,
            107i32,
            b"(%p)->(%d)\n\0" as *const u8 as *const i8,
            This,
            v,
        );
    }
    return IHTMLElement2_put_scrollTop(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), v);
}

unsafe extern "system" fn HTMLTextContainer_get_scrollTop(iface: *mut IHTMLTextContainer, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextcont.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextContainer_get_scrollTop\0" as *const u8
                as *const ::core::ffi::c_char,
            116 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLElement2_get_scrollTop(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}
unsafe extern "system" fn HTMLTextContainer_put_scrollLeft(iface: *mut IHTMLTextContainer, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextcont.c\0" as *const u8 as *const i8,
            b"HTMLTextContainer_put_scrollLeft\0" as *const u8 as *const i8,
            125i32,
            b"(%p)->(%d)\n\0" as *const u8 as *const i8,
            This,
            v,
        );
    }
    return IHTMLElement2_put_scrollLeft(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), v);
}

unsafe extern "system" fn HTMLTextContainer_get_scrollLeft(iface: *mut IHTMLTextContainer, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return IHTMLElement2_get_scrollLeft(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}

unsafe extern "system" fn HTMLTextContainer_put_onscroll(iface: *mut IHTMLTextContainer, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    DPRINT1!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextContainer_get_onscroll(iface: *mut IHTMLTextContainer, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTextContainer = impl_from_IHTMLTextContainer(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextcont.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextContainer_get_onscroll\0" as *const u8
                as *const ::core::ffi::c_char,
            149 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTextContainer_Init(
    This: *mut HTMLTextContainer,
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    dispex_data: *mut dispex_static_data_t,
) {
    (*This).IHTMLTextContainer_iface.lpVtbl = core::ptr::addr_of!(HTMLTextContainerVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*This).element), doc, nselem, dispex_data);
}

// COM vtable tables — generated from htmltextcont.c by vtbl_gen.py
/// htmltextcont.c:153 `static const IHTMLTextContainerVtbl HTMLTextContainerVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTextContainerVtbl: IHTMLTextContainerVtbl = IHTMLTextContainerVtbl {
    QueryInterface: Some(HTMLTextContainer_QueryInterface),
    AddRef: Some(HTMLTextContainer_AddRef),
    Release: Some(HTMLTextContainer_Release),
    GetTypeInfoCount: Some(HTMLTextContainer_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTextContainer_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTextContainer_GetIDsOfNames),
    Invoke: Some(HTMLTextContainer_Invoke),
    createControlRange: Some(HTMLTextContainer_createControlRange),
    get_scrollHeight: Some(HTMLTextContainer_get_scrollHeight),
    get_scrollWidth: Some(HTMLTextContainer_get_scrollWidth),
    put_scrollTop: Some(HTMLTextContainer_put_scrollTop),
    get_scrollTop: Some(HTMLTextContainer_get_scrollTop),
    put_scrollLeft: Some(HTMLTextContainer_put_scrollLeft),
    get_scrollLeft: Some(HTMLTextContainer_get_scrollLeft),
    put_onscroll: Some(HTMLTextContainer_put_onscroll),
    get_onscroll: Some(HTMLTextContainer_get_onscroll),
};
