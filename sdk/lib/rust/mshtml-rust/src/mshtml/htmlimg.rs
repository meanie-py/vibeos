use crate::mshtml::htmlelem::HTMLElement_Create;
use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlelem::create_nselem;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::dispex::init_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
    static mut __wine_dbch___default: __wine_debug_channel;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLImgElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLImgElement_tid,
    NULL_tid,
];

static mut HTMLImgElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLImg_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLImgElement_iface_tids as *const tid_t,
    }
};

static mut HTMLImageElementFactory_iface_tids: [tid_t; 2] =
    [IHTMLImageElementFactory_tid, NULL_tid];

static mut HTMLImageElementFactory_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: Some(
            HTMLImageElementFactory_value
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        get_dispid: None,
        invoke: None,
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: None,
    }
};

static mut HTMLImageElementFactory_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLImageElementFactory_dispex_vtbl,
        disp_tid: IHTMLImageElementFactory_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLImageElementFactory_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLImgElement {
    pub element: HTMLElement,
    pub IHTMLImgElement_iface: IHTMLImgElement,
    pub nsimg: *mut nsIDOMHTMLImageElement,
}

pub type PHTMLImgElement = *mut HTMLImgElement;
unsafe extern "system" fn HTMLImgElement_QueryInterface(iface: *mut IHTMLImgElement, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLImgElement_AddRef(iface: *mut IHTMLImgElement) -> ULONG {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLImgElement_Release(iface: *mut IHTMLImgElement) -> ULONG {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLImgElement_GetTypeInfoCount(iface: *mut IHTMLImgElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLImgElement_GetTypeInfo(iface: *mut IHTMLImgElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLImgElement_GetIDsOfNames(iface: *mut IHTMLImgElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLImgElement_Invoke(iface: *mut IHTMLImgElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLImgElement_put_isMap(iface: *mut IHTMLImgElement, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut nsres: nsresult;

    TRACE!("(%p)->(%x)\n", This, v);

    nsres = nsIDOMHTMLImageElement_SetIsMap((*This).nsimg, (v != VARIANT_FALSE) as cpp_bool);
    if NS_FAILED(nsres) {
        ERR!("Set IsMap failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLImgElement_get_isMap(
    mut iface: *mut IHTMLImgElement,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut b: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    if p.is_null() {
        return E_INVALIDARG;
    }

    nsres = nsIDOMHTMLImageElement_GetIsMap((*This).nsimg, &raw mut b);
    if NS_FAILED(nsres) != 0 {
        ERR!("Get IsMap failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = if b != 0 { VARIANT_TRUE } else { VARIANT_FALSE } as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn HTMLImgElement_put_useMap(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0" as *const u8 as *const i8,
            b"HTMLImgElement_put_useMap\0" as *const u8 as *const i8,
            126i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_get_useMap(
    iface: *mut IHTMLImgElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                .as_ptr() as *const i8,
            b"HTMLImgElement_get_useMap\0".as_ptr() as *const i8,
            133i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_mimeType(mut iface: *mut IHTMLImgElement, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_get_fileSize(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0" as *const u8 as *const i8,
            b"HTMLImgElement_get_fileSize\0" as *const u8 as *const i8,
            147i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_fileCreatedDate(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_get_fileModifiedDate(
    mut iface: *mut IHTMLImgElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImgElement_get_fileModifiedDate\0" as *const u8 as *const ::core::ffi::c_char,
            161 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_get_fileUpdatedDate(
    mut iface: *mut IHTMLImgElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLImgElement_get_fileUpdatedDate\0" as *const u8 as *const core::ffi::c_char,
            168 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_protocol(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0" as *const u8 as *const i8,
            b"HTMLImgElement_get_protocol\0" as *const u8 as *const i8,
            175i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_href(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_get_nameProp(
    mut iface: *mut IHTMLImgElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut ::core::ffi::c_void = __wine_dbch___default as *mut ::core::ffi::c_void;
        let __dbcl: ::core::ffi::c_int = __WINE_DBCL_FIXME as ::core::ffi::c_int;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImgElement_get_nameProp\0" as *const u8 as *const ::core::ffi::c_char,
            189 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_put_border(iface: *mut IHTMLImgElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_border(iface: *mut IHTMLImgElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_put_vspace(iface: *mut IHTMLImgElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLImgElement_put_vspace\0" as *const u8 as *const core::ffi::c_char,
            210 as core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_vspace(iface: *mut IHTMLImgElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0" as *const u8 as *const i8,
            b"HTMLImgElement_get_vspace\0" as *const u8 as *const i8,
            217i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_put_hspace(iface: *mut IHTMLImgElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*core::ptr::addr_of_mut!(__wine_dbch___default)).flags as i32
        & ((1 as i32) << __WINE_DBCL_FIXME as i32))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                .as_ptr() as *const i8,
            b"HTMLImgElement_put_hspace\0".as_ptr() as *const i8,
            224 as i32,
            b"(%p)->(%d)\n\0".as_ptr() as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_hspace(mut iface: *mut IHTMLImgElement, mut p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_put_alt(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut alt_str: nsAString = core::mem::zeroed();
    let nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(alt_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLImageElement_SetAlt((*This).nsimg, core::ptr::addr_of_mut!(alt_str));
    nsAString_Finish(core::ptr::addr_of_mut!(alt_str));
    if NS_FAILED(nsres) {
        ERR!("SetAlt failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLImgElement_get_alt(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut alt_str: nsAString = core::mem::zeroed();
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
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImgElement_get_alt\0" as *const u8 as *const ::core::ffi::c_char,
            258 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(alt_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLImageElement_GetAlt((*This).nsimg, core::ptr::addr_of_mut!(alt_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(alt_str), p);
}

unsafe extern "system" fn HTMLImgElement_put_src(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut src_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(src_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLImageElement_SetSrc((*This).nsimg, core::ptr::addr_of_mut!(src_str));
    nsAString_Finish(core::ptr::addr_of_mut!(src_str));
    if NS_FAILED(nsres) {
        ERR!("SetSrc failed: %08x\n", nsres);
    }

    return NS_OK;
}

unsafe extern "system" fn HTMLImgElement_get_src(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut src: *const PRUnichar = core::ptr::null();
    let mut src_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    static blockedW: [u16; 10] = [0x0042u16, 0x004C, 0x004F, 0x0043, 0x004B, 0x0045, 0x0044, 0x003A, 0x003A, 0x0000];

    TRACE!("(%p)->(%p)\n", This, p);

    nsAString_Init(core::ptr::addr_of_mut!(src_str), core::ptr::null());
    nsres = nsIDOMHTMLImageElement_GetSrc((*This).nsimg, core::ptr::addr_of_mut!(src_str));
    if NS_SUCCEEDED(nsres) {
        nsAString_GetData(core::ptr::addr_of_mut!(src_str), core::ptr::addr_of_mut!(src));

        if strncmpiW(
            src,
            core::ptr::addr_of!(blockedW) as *const u16,
            (core::mem::size_of::<[u16; 10]>() / core::mem::size_of::<u16>()) - 1,
        ) == 0
        {
            TRACE!("returning BLOCKED::\n");
            *p = SysAllocString(core::ptr::addr_of!(blockedW) as *const u16);
            if (*p).is_null() {
                hres = E_OUTOFMEMORY;
            }
        } else {
            hres = nsuri_to_url(src, TRUE, p);
        }
    } else {
        ERR!("GetSrc failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(src_str));
    return hres;
}

unsafe extern "system" fn HTMLImgElement_put_lowsrc(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0".as_ptr() as *const i8,
            b"HTMLImgElement_put_lowsrc\0".as_ptr() as *const i8,
            319 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_lowsrc(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLImgElement_put_vrml(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImgElement_put_vrml\0" as *const u8 as *const ::core::ffi::c_char,
            333 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_vrml(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_put_dynsrc(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0" as *const u8 as *const i8,
            b"HTMLImgElement_put_dynsrc\0" as *const u8 as *const i8,
            347i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const u16),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_dynsrc(
    iface: *mut IHTMLImgElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0".as_ptr() as *const i8,
            b"HTMLImgElement_get_dynsrc\0".as_ptr() as *const i8,
            354 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_readyState(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_complete(iface: *mut IHTMLImgElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut complete: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", iface, p);

    nsres = nsIDOMHTMLImageElement_GetComplete((*This).nsimg, &raw mut complete);
    if NS_FAILED(nsres) {
        ERR!("GetComplete failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if complete != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLImgElement_put_loop(iface: *mut IHTMLImgElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_loop(iface: *mut IHTMLImgElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_put_align(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);

    nsres = nsIDOMHTMLImageElement_SetAlign((*This).nsimg, core::ptr::addr_of_mut!(str));
    nsAString_Finish(core::ptr::addr_of_mut!(str));
    if NS_FAILED(nsres) {
        ERR!("Set Align(%s) failed: %08x\n", debugstr_w(v as *const WCHAR), nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLImgElement_get_align(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut str: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_TRACE as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLImgElement_get_align\0" as *const u8 as *const core::ffi::c_char,
            423 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLImageElement_GetAlign((*This).nsimg, core::ptr::addr_of_mut!(str));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(str), p);
}

unsafe extern "system" fn HTMLImgElement_put_onload(mut iface: *mut IHTMLImgElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImgElement_put_onload\0" as *const u8 as *const ::core::ffi::c_char,
            435 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(&raw mut (*This).element.node, EVENTID_LOAD, &raw mut v);
}
unsafe extern "system" fn HTMLImgElement_get_onload(iface: *mut IHTMLImgElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_LOAD, p);
}

unsafe extern "system" fn HTMLImgElement_put_onerror(iface: *mut IHTMLImgElement, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);

    return set_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_ERROR, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLImgElement_get_onerror(iface: *mut IHTMLImgElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    return get_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_ERROR, p);
}

unsafe extern "system" fn HTMLImgElement_put_onabort(iface: *mut IHTMLImgElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0".as_ptr() as *const i8,
            b"HTMLImgElement_put_onabort\0".as_ptr() as *const i8,
            471i32,
            b"(%p)->()\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return set_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_ABORT, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLImgElement_get_onabort(iface: *mut IHTMLImgElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_ABORT, p);
}

unsafe extern "system" fn HTMLImgElement_put_name(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    DPRINT1!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_name(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut name: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(name), core::ptr::null_mut());
    nsres = nsIDOMHTMLImageElement_GetName((*This).nsimg, core::ptr::addr_of_mut!(name));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(name), p);
}

unsafe extern "system" fn HTMLImgElement_put_width(mut iface: *mut IHTMLImgElement, mut v: LONG) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLImageElement_SetWidth((*This).nsimg, v as UINT32);
    if NS_FAILED(nsres) {
        ERR!("SetWidth failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLImgElement_get_width(iface: *mut IHTMLImgElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut width: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLImageElement_GetWidth((*This).nsimg, core::ptr::addr_of_mut!(width));
    if NS_FAILED(nsres) {
        ERR!("GetWidth failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = width as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLImgElement_put_height(iface: *mut IHTMLImgElement, v: LONG) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLImageElement_SetHeight((*This).nsimg, v as UINT32);
    if NS_FAILED(nsres) {
        ERR!("SetHeight failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLImgElement_get_height(iface: *mut IHTMLImgElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    let mut height: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLImageElement_GetHeight((*This).nsimg, core::ptr::addr_of_mut!(height));
    if NS_FAILED(nsres) {
        ERR!("GetHeight failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = height as LONG;
    return S_OK;
}
unsafe extern "system" fn HTMLImgElement_put_start(iface: *mut IHTMLImgElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const i8,
            b"HTMLImgElement_put_start\0" as *const u8 as *const i8,
            576i32,
            b"(%p)->()\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLImgElement_get_start(iface: *mut IHTMLImgElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_IHTMLImgElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImgElement_get_start\0" as *const u8 as *const ::core::ffi::c_char,
            583 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLImgElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLImgElement, element.node)) as *mut HTMLImgElement
}

unsafe extern "C" fn HTMLImgElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLImgElement = impl_from_HTMLDOMNode(iface);
    *ppv = core::ptr::null_mut();
    if IsEqualGUID(&raw const IID_IHTMLImgElement, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmlimg.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLImgElement_QI\0" as *const u8 as *const ::core::ffi::c_char,
                657 as ::core::ffi::c_int,
                b"(%p)->(IID_IHTMLImgElement %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IHTMLImgElement_iface as *mut ::core::ffi::c_void;
    } else {
        return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
    }
    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLImgElement_get_readystate(
    mut iface: *mut HTMLDOMNode,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLImgElement = impl_from_HTMLDOMNode(iface);

    return IHTMLImgElement_get_readyState(core::ptr::addr_of_mut!((*This).IHTMLImgElement_iface), p);
}

unsafe extern "C" fn HTMLImgElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let mut This: *mut HTMLImgElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsimg.is_null() {
        note_cc_edge(
            (*This).nsimg as *mut nsISupports,
            b"This->nsimg\0" as *const u8 as *const ::core::ffi::c_char,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLImgElement_unlink(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLImgElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsimg.is_null() {
        let mut nsimg: *mut nsIDOMHTMLImageElement = (*This).nsimg;

        (*This).nsimg = core::ptr::null_mut();
        nsIDOMHTMLImageElement_Release(nsimg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLImgElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLImgElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLImgElement>()) as *mut HTMLImgElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLImgElement_iface.lpVtbl = core::ptr::addr_of!(HTMLImgElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLImgElementImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLImgElement_dispex));

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLImageElement), core::ptr::addr_of_mut!((*ret).nsimg) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLImageElementFactory(
    iface: *mut IHTMLImageElementFactory,
) -> *mut HTMLImageElementFactory {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLImageElementFactory, IHTMLImageElementFactory_iface)) as *mut HTMLImageElementFactory
}

unsafe extern "system" fn HTMLImageElementFactory_QueryInterface(
    iface: *mut IHTMLImageElementFactory,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLImageElementFactory_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLImageElementFactory), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLImageElementFactory_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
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
unsafe extern "system" fn HTMLImageElementFactory_AddRef(
    iface: *mut IHTMLImageElementFactory,
) -> ULONG {
    let mut This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLImageElementFactory_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            780 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLImageElementFactory_Release(
    iface: *mut IHTMLImageElementFactory,
) -> ULONG {
    let This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlimg.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLImageElementFactory_Release\0" as *const u8 as *const core::ffi::c_char,
            790 as core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_0,
        );
    }
    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLImageElementFactory_GetTypeInfoCount(
    iface: *mut IHTMLImageElementFactory,
    pctinfo: *mut UINT32,
) -> HRESULT {
    let This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLImageElementFactory_GetTypeInfo(
    iface: *mut IHTMLImageElementFactory,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLImageElementFactory_GetIDsOfNames(
    iface: *mut IHTMLImageElementFactory,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT32,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLImageElementFactory_Invoke(
    mut iface: *mut IHTMLImageElementFactory,
    mut dispIdMember: DISPID,
    mut riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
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

unsafe extern "C" fn var_to_size(v: *const VARIANT) -> LONG {
    match V_VT(v) {
        VT_EMPTY => {
            return 0;
        }
        VT_I4 => {
            return V_I4(v);
        }
        VT_BSTR => {
            let mut ret: LONG = 0;
            let mut hres: HRESULT = 0;
            hres = VarI4FromStr(
                V_BSTR(v),
                0,
                0,
                core::ptr::addr_of_mut!(ret),
            );
            if hres < 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/win32/mshtml/htmlimg.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"var_to_size\0" as *const u8 as *const ::core::ffi::c_char,
                        843 as ::core::ffi::c_int,
                        b"VarI4FromStr failed: %08x\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        hres,
                    );
                }
                return 0;
            }
            return ret;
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
                    b"dll/win32/mshtml/htmlimg.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"var_to_size\0" as *const u8 as *const ::core::ffi::c_char,
                    849 as ::core::ffi::c_int,
                    b"unsupported size %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    debugstr_variant(v),
                );
            }
        }
    }
    return 0;
}

unsafe extern "system" fn HTMLImageElementFactory_create(
    iface: *mut IHTMLImageElementFactory,
    mut width: VARIANT,
    mut height: VARIANT,
    img_elem: *mut *mut IHTMLImgElement,
) -> HRESULT {
    let mut This: *mut HTMLImageElementFactory = impl_from_IHTMLImageElementFactory(iface);
    let mut doc: *mut HTMLDocumentNode = core::ptr::null_mut();
    let mut img: *mut IHTMLImgElement = core::ptr::null_mut();
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut l: LONG = 0;
    let mut hres: HRESULT = 0;

    static mut imgW: [PRUnichar; 4] = [
        'I' as PRUnichar,
        'M' as PRUnichar,
        'G' as PRUnichar,
        0,
    ];

    if (*This).window.is_null() || (*(*This).window).doc.is_null() {
        WARN!("NULL doc\n");
        return E_UNEXPECTED;
    }

    doc = (*(*This).window).doc;

    *img_elem = core::ptr::null_mut();

    hres = create_nselem(
        doc,
        core::ptr::addr_of!(imgW) as *const WCHAR,
        core::ptr::addr_of_mut!(nselem),
    );
    if hres < 0 {
        return hres;
    }

    hres = HTMLElement_Create(
        doc,
        nselem as *mut nsIDOMNode,
        FALSE,
        core::ptr::addr_of_mut!(elem),
    );
    nsIDOMHTMLElement_Release(nselem);
    if hres < 0 {
        ERR!("HTMLElement_Create failed\n");
        return hres;
    }

    hres = IHTMLElement_QueryInterface(
        core::ptr::addr_of_mut!((*elem).IHTMLElement_iface),
        core::ptr::addr_of!(IID_IHTMLImgElement),
        core::ptr::addr_of_mut!(img) as *mut *mut core::ffi::c_void,
    );
    IHTMLElement_Release(core::ptr::addr_of_mut!((*elem).IHTMLElement_iface));
    if hres < 0 {
        ERR!("IHTMLElement_QueryInterface failed: 0x%08x\n", hres);
        return hres;
    }

    l = var_to_size(core::ptr::addr_of_mut!(width));
    if l != 0 {
        IHTMLImgElement_put_width(img, l);
    }
    l = var_to_size(core::ptr::addr_of_mut!(height));
    if l != 0 {
        IHTMLImgElement_put_height(img, l);
    }

    *img_elem = img;
    return S_OK;
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLImageElementFactory {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLImageElementFactory, dispex)) as *mut HTMLImageElementFactory
}

unsafe extern "C" fn HTMLImageElementFactory_value(
    mut dispex: *mut DispatchEx,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut res: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
    mut caller: *mut IServiceProvider,
) -> HRESULT {
    let mut This: *mut HTMLImageElementFactory = impl_from_DispatchEx(dispex);
    let mut img: *mut IHTMLImgElement = core::ptr::null_mut();
    let mut empty: VARIANT = core::mem::zeroed();
    let mut width: *mut VARIANT = core::ptr::null_mut();
    let mut height: *mut VARIANT = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut argc: i32 = (*params).cArgs.wrapping_sub((*params).cNamedArgs) as i32;

    *V_VT(res) = VT_NULL as u16;

    *V_VT(core::ptr::addr_of_mut!(empty)) = VT_EMPTY as u16;

    width = if argc >= 1 as i32 {
        (*params)
            .rgvarg
            .offset((*params).cArgs.wrapping_sub(1 as u32) as isize)
    } else {
        core::ptr::addr_of_mut!(empty)
    };
    height = if argc >= 2 as i32 {
        (*params)
            .rgvarg
            .offset((*params).cArgs.wrapping_sub(2 as u32) as isize)
    } else {
        core::ptr::addr_of_mut!(empty)
    };

    hres = IHTMLImageElementFactory_create(
        core::ptr::addr_of_mut!((*This).IHTMLImageElementFactory_iface),
        *width,
        *height,
        core::ptr::addr_of_mut!(img),
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    *V_VT(res) = VT_DISPATCH as u16;
    *V_DISPATCH(res) = img as *mut IDispatch;

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLImageElementFactory_Create(window: *mut HTMLInnerWindow, ret_val: *mut *mut HTMLImageElementFactory) -> HRESULT {
    let mut ret: *mut HTMLImageElementFactory = core::ptr::null_mut();

    ret = heap_alloc(core::mem::size_of::<HTMLImageElementFactory>() as usize) as *mut HTMLImageElementFactory;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLImageElementFactory_iface.lpVtbl = core::ptr::addr_of!(HTMLImageElementFactoryVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).window = window;

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLImageElementFactory_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLImageElementFactory_dispex),
    );

    *ret_val = ret;
    return S_OK;
}

// COM vtable tables — generated from htmlimg.c by vtbl_gen.py
/// htmlimg.c:587 `static const IHTMLImgElementVtbl HTMLImgElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLImgElementVtbl: IHTMLImgElementVtbl = IHTMLImgElementVtbl {
    QueryInterface: Some(HTMLImgElement_QueryInterface),
    AddRef: Some(HTMLImgElement_AddRef),
    Release: Some(HTMLImgElement_Release),
    GetTypeInfoCount: Some(HTMLImgElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLImgElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLImgElement_GetIDsOfNames),
    Invoke: Some(HTMLImgElement_Invoke),
    put_isMap: Some(HTMLImgElement_put_isMap),
    get_isMap: Some(HTMLImgElement_get_isMap),
    put_useMap: Some(HTMLImgElement_put_useMap),
    get_useMap: Some(HTMLImgElement_get_useMap),
    get_mimeType: Some(HTMLImgElement_get_mimeType),
    get_fileSize: Some(HTMLImgElement_get_fileSize),
    get_fileCreatedDate: Some(HTMLImgElement_get_fileCreatedDate),
    get_fileModifiedDate: Some(HTMLImgElement_get_fileModifiedDate),
    get_fileUpdatedDate: Some(HTMLImgElement_get_fileUpdatedDate),
    get_protocol: Some(HTMLImgElement_get_protocol),
    get_href: Some(HTMLImgElement_get_href),
    get_nameProp: Some(HTMLImgElement_get_nameProp),
    put_border: Some(HTMLImgElement_put_border),
    get_border: Some(HTMLImgElement_get_border),
    put_vspace: Some(HTMLImgElement_put_vspace),
    get_vspace: Some(HTMLImgElement_get_vspace),
    put_hspace: Some(HTMLImgElement_put_hspace),
    get_hspace: Some(HTMLImgElement_get_hspace),
    put_alt: Some(HTMLImgElement_put_alt),
    get_alt: Some(HTMLImgElement_get_alt),
    put_src: Some(HTMLImgElement_put_src),
    get_src: Some(HTMLImgElement_get_src),
    put_lowsrc: Some(HTMLImgElement_put_lowsrc),
    get_lowsrc: Some(HTMLImgElement_get_lowsrc),
    put_vrml: Some(HTMLImgElement_put_vrml),
    get_vrml: Some(HTMLImgElement_get_vrml),
    put_dynsrc: Some(HTMLImgElement_put_dynsrc),
    get_dynsrc: Some(HTMLImgElement_get_dynsrc),
    get_readyState: Some(HTMLImgElement_get_readyState),
    get_complete: Some(HTMLImgElement_get_complete),
    put_loop: Some(HTMLImgElement_put_loop),
    get_loop: Some(HTMLImgElement_get_loop),
    put_align: Some(HTMLImgElement_put_align),
    get_align: Some(HTMLImgElement_get_align),
    put_onload: Some(HTMLImgElement_put_onload),
    get_onload: Some(HTMLImgElement_get_onload),
    put_onerror: Some(HTMLImgElement_put_onerror),
    get_onerror: Some(HTMLImgElement_get_onerror),
    put_onabort: Some(HTMLImgElement_put_onabort),
    get_onabort: Some(HTMLImgElement_get_onabort),
    put_name: Some(HTMLImgElement_put_name),
    get_name: Some(HTMLImgElement_get_name),
    put_width: Some(HTMLImgElement_put_width),
    get_width: Some(HTMLImgElement_get_width),
    put_height: Some(HTMLImgElement_put_height),
    get_height: Some(HTMLImgElement_get_height),
    put_start: Some(HTMLImgElement_put_start),
    get_start: Some(HTMLImgElement_get_start),
};

/// htmlimg.c:694 `static const NodeImplVtbl HTMLImgElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLImgElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLImgElement_QI),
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
    get_readystate: Some(HTMLImgElement_get_readystate),
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLImgElement_traverse),
    unlink: Some(HTMLImgElement_unlink),
    is_text_edit: None,
};

/// htmlimg.c:909 `static const IHTMLImageElementFactoryVtbl HTMLImageElementFactoryVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLImageElementFactoryVtbl: IHTMLImageElementFactoryVtbl = IHTMLImageElementFactoryVtbl {
    QueryInterface: Some(HTMLImageElementFactory_QueryInterface),
    AddRef: Some(HTMLImageElementFactory_AddRef),
    Release: Some(HTMLImageElementFactory_Release),
    GetTypeInfoCount: Some(HTMLImageElementFactory_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLImageElementFactory_GetTypeInfo),
    GetIDsOfNames: Some(HTMLImageElementFactory_GetIDsOfNames),
    Invoke: Some(HTMLImageElementFactory_Invoke),
    create: Some(HTMLImageElementFactory_create),
};
