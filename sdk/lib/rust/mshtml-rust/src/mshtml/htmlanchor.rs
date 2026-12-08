use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlwindow::get_frame_by_name;
use crate::mshtml::htmlwindow::get_top_window;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    static mut __wine_dbch___default: *mut __wine_debug_channel;
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLAnchorElement_iface_tids: [tid_t; 9] = [
    IHTMLAnchorElement_tid,
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLUniqueName_tid,
    NULL_tid,
];

static mut HTMLAnchorElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLAnchorElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLAnchorElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLAnchorElement {
    pub element: HTMLElement,
    pub IHTMLAnchorElement_iface: IHTMLAnchorElement,
    pub nsanchor: *mut nsIDOMHTMLAnchorElement,
}

pub type PHTMLAnchorElement = *mut HTMLAnchorElement;

const __WINE_DBCL_FIXME: u32 = 1;

static HTMLAnchorElement_focus_unused_marker: () = ();

unsafe extern "C" fn navigate_href_new_window(mut element: *mut HTMLElement, mut href_str: *mut nsAString, mut target: *const WCHAR) -> HRESULT {
    let mut href: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    nsAString_GetData(href_str, core::ptr::addr_of_mut!(href));
    hres = create_relative_uri(
        (*(*element).node.doc).basedoc.window,
        href as *const WCHAR,
        core::ptr::addr_of_mut!(uri),
    );
    if hres < 0 {
        return hres;
    }
    hres = navigate_new_window(
        (*(*element).node.doc).basedoc.window,
        uri,
        target,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    IUri_Release(uri);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_target_window(
    window: *mut HTMLOuterWindow,
    target_str: *mut nsAString,
    use_new_window: *mut BOOL,
) -> *mut HTMLOuterWindow {
    let mut top_window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut ret_window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut target: *const PRUnichar = core::ptr::null();
    let mut hres: HRESULT = 0;

    static mut _parentW: [WCHAR; 8] = [0x005Fu16, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E, 0x0074, 0x0000];
    static mut _selfW: [WCHAR; 6] = [0x005Fu16, 0x0073, 0x0065, 0x006C, 0x0066, 0x0000];
    static mut _topW: [WCHAR; 5] = [0x005Fu16, 0x0074, 0x006F, 0x0070, 0x0000];

    *use_new_window = FALSE;

    nsAString_GetData(target_str, core::ptr::addr_of_mut!(target));

    if *target == 0 || strcmpiW(target, core::ptr::addr_of!(_selfW) as *const WCHAR) == 0 {
        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
        return window;
    }

    if strcmpiW(target, core::ptr::addr_of!(_topW) as *const WCHAR) == 0 {
        get_top_window(window, core::ptr::addr_of_mut!(top_window));
        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*top_window).base.IHTMLWindow2_iface));
        return top_window;
    }

    if strcmpiW(target, core::ptr::addr_of!(_parentW) as *const WCHAR) == 0 {
        if (*window).parent.is_null() {
            WARN!("Window has no parent, treat as self\n");
            IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
            return window;
        }

        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*(*window).parent).base.IHTMLWindow2_iface));
        return (*window).parent;
    }

    get_top_window(window, core::ptr::addr_of_mut!(top_window));

    hres = get_frame_by_name(
        top_window,
        target,
        TRUE,
        core::ptr::addr_of_mut!(ret_window),
    );
    if (hres < 0) || ret_window.is_null() {
        *use_new_window = TRUE;
        return core::ptr::null_mut();
    }

    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*ret_window).base.IHTMLWindow2_iface));
    return ret_window;
}

unsafe extern "C" fn navigate_href(mut element: *mut HTMLElement, mut href_str: *mut nsAString, mut target_str: *mut nsAString) -> HRESULT {
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut::<HTMLOuterWindow>();
    let mut use_new_window: BOOL = 0;
    let mut href: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut hres: HRESULT = 0;
    window = get_target_window(
        (*(*element).node.doc).basedoc.window,
        target_str,
        core::ptr::addr_of_mut!(use_new_window),
    );
    if window.is_null() {
        if use_new_window != 0 {
            let mut target: *const PRUnichar = core::ptr::null::<PRUnichar>();
            nsAString_GetData(target_str, core::ptr::addr_of_mut!(target));
            return navigate_href_new_window(element, href_str, target as *const WCHAR);
        } else {
            return S_OK;
        }
    }
    nsAString_GetData(href_str, core::ptr::addr_of_mut!(href));
    if *href != 0 {
        hres = navigate_url(
            window,
            href as *const WCHAR,
            (*window).uri_nofrag,
            BINDING_NAVIGATED as DWORD,
        );
    } else {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmlanchor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"navigate_href\0" as *const u8 as *const ::core::ffi::c_char,
                116 as ::core::ffi::c_int,
                b"empty href\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        hres = S_OK;
    }
    IHTMLWindow2_Release(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn handle_link_click_event(
    mut element: *mut HTMLElement,
    mut href_str: *mut nsAString,
    mut target_str: *mut nsAString,
    mut event: *mut nsIDOMEvent,
    mut prevent_default: *mut BOOL,
) -> HRESULT {
    let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
    let mut button: INT16 = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!("CLICK\n");

    nsres = nsIDOMEvent_QueryInterface(
        event,
        core::ptr::addr_of!(IID_nsIDOMMouseEvent),
        core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
    );
    assert!(nsres == NS_OK);

    nsres = nsIDOMMouseEvent_GetButton(mouse_event, core::ptr::addr_of_mut!(button));
    assert!(nsres == NS_OK);

    nsIDOMMouseEvent_Release(mouse_event);

    match button {
        0 => {
            *prevent_default = TRUE;
            hres = navigate_href(element, href_str, target_str);
        }
        1 => {
            *prevent_default = TRUE;
            hres = navigate_href_new_window(element, href_str, core::ptr::null::<WCHAR>());
        }
        _ => {
            *prevent_default = FALSE;
            hres = S_OK;
        }
    }

    nsAString_Finish(href_str);
    nsAString_Finish(target_str);
    return hres;
}

unsafe extern "C" fn impl_from_IHTMLAnchorElement(
    iface: *mut IHTMLAnchorElement,
) -> *mut HTMLAnchorElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAnchorElement, IHTMLAnchorElement_iface)) as *mut HTMLAnchorElement
}
unsafe extern "system" fn HTMLAnchorElement_QueryInterface(
    mut iface: *mut IHTMLAnchorElement,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLDOMNode_QueryInterface(
        &raw mut (*This).element.node.IHTMLDOMNode_iface,
        riid,
        ppv,
    );
}
unsafe extern "system" fn HTMLAnchorElement_AddRef(mut iface: *mut IHTMLAnchorElement) -> ULONG {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLAnchorElement_Release(iface: *mut IHTMLAnchorElement) -> ULONG {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLAnchorElement_GetTypeInfoCount(iface: *mut IHTMLAnchorElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLAnchorElement_GetTypeInfo(
    iface: *mut IHTMLAnchorElement,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLAnchorElement_GetIDsOfNames(iface: *mut IHTMLAnchorElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return IDispatchEx_GetIDsOfNames(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLAnchorElement_Invoke(
    iface: *mut IHTMLAnchorElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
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
unsafe extern "system" fn HTMLAnchorElement_put_href(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMHTMLAnchorElement_SetHref((*This).nsanchor, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLAnchorElement_get_href(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut href_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(href_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLAnchorElement_GetHref((*This).nsanchor, core::ptr::addr_of_mut!(href_str));
    if NS_SUCCEEDED(nsres) {
        let mut href: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(href_str), core::ptr::addr_of_mut!(href));
        hres = nsuri_to_url(href as LPCWSTR, TRUE, p);
    } else {
        ERR!("GetHref failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(href_str));
    return hres;
}
unsafe extern "system" fn HTMLAnchorElement_put_target(iface: *mut IHTMLAnchorElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed::<nsAString>();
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
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_target\0" as *const u8 as *const ::core::ffi::c_char,
            267 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    nsAString_InitDepend(&raw mut nsstr, v as *const PRUnichar);
    nsres = nsIDOMHTMLAnchorElement_SetTarget((*This).nsanchor, &raw mut nsstr);
    nsAString_Finish(&raw mut nsstr);
    if nsres as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLAnchorElement_get_target(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut target_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_get_target\0" as *const u8 as *const i8,
            284 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }

    nsAString_Init(core::ptr::addr_of_mut!(target_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLAnchorElement_GetTarget((*This).nsanchor, core::ptr::addr_of_mut!(target_str));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(target_str), p);
}

unsafe extern "system" fn HTMLAnchorElement_put_rel(iface: *mut IHTMLAnchorElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMHTMLAnchorElement_SetRel((*This).nsanchor, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLAnchorElement_get_rel(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut nsstr: nsAString = nsAString {
        v: core::ptr::null_mut(),
        d1: core::ptr::null_mut(),
        d2: 0,
        d3: core::ptr::null_mut(),
    };
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null_mut());
    nsres = nsIDOMHTMLAnchorElement_GetRel((*This).nsanchor, core::ptr::addr_of_mut!(nsstr));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}
unsafe extern "system" fn HTMLAnchorElement_put_rev(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_rev\0" as *const u8 as *const ::core::ffi::c_char,
            325 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_rev(iface: *mut IHTMLAnchorElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0".as_ptr() as *const i8,
            b"HTMLAnchorElement_get_rev\0".as_ptr() as *const i8,
            332 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_put_urn(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_urn\0" as *const u8 as *const ::core::ffi::c_char,
            339 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_urn(iface: *mut IHTMLAnchorElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_put_Methods(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_put_Methods\0" as *const u8 as *const i8,
            353 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const u16),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_get_Methods(
    mut iface: *mut IHTMLAnchorElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_Methods\0" as *const u8 as *const ::core::ffi::c_char,
            360 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_put_name(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_name\0" as *const u8 as *const ::core::ffi::c_char,
            370 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    nsAString_InitDepend(&raw mut nsstr, v as *const PRUnichar);
    nsres = nsIDOMHTMLAnchorElement_SetName((*This).nsanchor, &raw mut nsstr);
    nsAString_Finish(&raw mut nsstr);
    if NS_FAILED(nsres) != 0 {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLAnchorElement_get_name(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(name_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLAnchorElement_GetName((*This).nsanchor, core::ptr::addr_of_mut!(name_str));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(name_str), p);
}

unsafe extern "system" fn HTMLAnchorElement_put_host(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_host\0" as *const u8 as *const ::core::ffi::c_char,
            398 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_host(iface: *mut IHTMLAnchorElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_host\0" as *const u8 as *const ::core::ffi::c_char,
            405 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_put_hostname(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_hostname\0" as *const u8 as *const ::core::ffi::c_char,
            412 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_get_hostname(
    mut iface: *mut IHTMLAnchorElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut hostname_str: nsAString = nsAString {
        v: core::ptr::null_mut(),
        d1: core::ptr::null_mut(),
        d2: 0,
        d3: core::ptr::null_mut(),
    };
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_get_hostname\0" as *const u8 as *const i8,
            422 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut hostname_str, core::ptr::null::<u16>());
    nsres = nsIDOMHTMLAnchorElement_GetHostname((*This).nsanchor, &raw mut hostname_str);
    return return_nsstr(nsres, &raw mut hostname_str, p);
}

unsafe extern "system" fn HTMLAnchorElement_put_pathname(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_pathname\0" as *const u8 as *const ::core::ffi::c_char,
            432 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_pathname(iface: *mut IHTMLAnchorElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_put_port(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_put_port\0" as *const u8 as *const i8,
            446 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const u16),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_get_port(
    mut iface: *mut IHTMLAnchorElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_port\0" as *const u8 as *const ::core::ffi::c_char,
            453 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_put_protocol(iface: *mut IHTMLAnchorElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_put_protocol\0" as *const u8 as *const i8,
            460i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_protocol(iface: *mut IHTMLAnchorElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_get_protocol\0" as *const u8 as *const i8,
            467 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_put_search(iface: *mut IHTMLAnchorElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(&raw mut nsstr, v as *const PRUnichar);
    nsres = nsIDOMHTMLAnchorElement_SetSearch((*This).nsanchor, &raw mut nsstr);
    nsAString_Finish(&raw mut nsstr);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLAnchorElement_get_search(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut search_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_Init(core::ptr::addr_of_mut!(search_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLAnchorElement_GetSearch((*This).nsanchor, core::ptr::addr_of_mut!(search_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(search_str), p);
}

unsafe extern "system" fn HTMLAnchorElement_put_hash(
    mut iface: *mut IHTMLAnchorElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_put_hash\0" as *const u8 as *const ::core::ffi::c_char,
            504 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_hash(iface: *mut IHTMLAnchorElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    let mut hash_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(hash_str), core::ptr::null());
    nsres = nsIDOMHTMLAnchorElement_GetHash((*This).nsanchor, core::ptr::addr_of_mut!(hash_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(hash_str), p);
}
unsafe extern "system" fn HTMLAnchorElement_put_onblur(iface: *mut IHTMLAnchorElement, v: VARIANT) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_put_onblur(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), v);
}

unsafe extern "system" fn HTMLAnchorElement_get_onblur(
    mut iface: *mut IHTMLAnchorElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_onblur\0" as *const u8 as *const ::core::ffi::c_char,
            534 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLElement2_get_onblur(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}

unsafe extern "system" fn HTMLAnchorElement_put_onfocus(iface: *mut IHTMLAnchorElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_put_onfocus(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), v);
}

unsafe extern "system" fn HTMLAnchorElement_get_onfocus(
    iface: *mut IHTMLAnchorElement,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_onfocus\0" as *const u8 as *const ::core::ffi::c_char,
            552 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLElement2_get_onfocus(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}

unsafe extern "system" fn HTMLAnchorElement_put_accessKey(iface: *mut IHTMLAnchorElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_put_accessKey(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), v);
}

unsafe extern "system" fn HTMLAnchorElement_get_accessKey(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_accessKey\0" as *const u8 as *const ::core::ffi::c_char,
            570 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLElement2_get_accessKey(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}

unsafe extern "system" fn HTMLAnchorElement_get_protocolLong(
    iface: *mut IHTMLAnchorElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const i8,
            b"HTMLAnchorElement_get_protocolLong\0" as *const u8 as *const i8,
            578i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAnchorElement_get_mimeType(
    mut iface: *mut IHTMLAnchorElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_get_nameProp(
    mut iface: *mut IHTMLAnchorElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlanchor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAnchorElement_get_nameProp\0" as *const u8 as *const ::core::ffi::c_char,
            592 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAnchorElement_put_tabIndex(iface: *mut IHTMLAnchorElement, v: INT16) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_put_tabIndex(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), v);
}

unsafe extern "system" fn HTMLAnchorElement_get_tabIndex(iface: *mut IHTMLAnchorElement, p: *mut INT16) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_get_tabIndex(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface), p);
}

unsafe extern "system" fn HTMLAnchorElement_focus(iface: *mut IHTMLAnchorElement) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_focus(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface));
}
unsafe extern "system" fn HTMLAnchorElement_blur(iface: *mut IHTMLAnchorElement) -> HRESULT {
    let mut This: *mut HTMLAnchorElement = impl_from_IHTMLAnchorElement(iface);

    return IHTMLElement2_blur(core::ptr::addr_of_mut!((*This).element.IHTMLElement2_iface));
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLAnchorElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAnchorElement, element.node)) as *mut HTMLAnchorElement
}

unsafe extern "C" fn HTMLAnchorElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAnchorElement_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAnchorElement_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLAnchorElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAnchorElement_iface) as *mut ::core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLAnchorElement_handle_event(iface: *mut HTMLDOMNode, eid: DWORD, event: *mut nsIDOMEvent, prevent_default: *mut BOOL) -> HRESULT {
    let This: *mut HTMLAnchorElement = impl_from_HTMLDOMNode(iface);
    let mut href_str: nsAString = core::mem::zeroed();
    let mut target_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if eid == EVENTID_CLICK {
        nsAString_Init(core::ptr::addr_of_mut!(href_str), core::ptr::null());
        nsres = nsIDOMHTMLAnchorElement_GetHref((*This).nsanchor, core::ptr::addr_of_mut!(href_str));
        'fallback: {
            if NS_FAILED(nsres) != 0 {
                ERR!("Could not get anchor href: %08x\n", nsres);
                break 'fallback;
            }

            nsAString_Init(core::ptr::addr_of_mut!(target_str), core::ptr::null());
            nsres = nsIDOMHTMLAnchorElement_GetTarget((*This).nsanchor, core::ptr::addr_of_mut!(target_str));
            if NS_FAILED(nsres) != 0 {
                ERR!("Could not get anchor target: %08x\n", nsres);
                break 'fallback;
            }

            return handle_link_click_event(
                core::ptr::addr_of_mut!((*This).element),
                core::ptr::addr_of_mut!(href_str),
                core::ptr::addr_of_mut!(target_str),
                event,
                prevent_default,
            );
        }
        nsAString_Finish(core::ptr::addr_of_mut!(href_str));
        nsAString_Finish(core::ptr::addr_of_mut!(target_str));
    }

    return HTMLElement_handle_event(core::ptr::addr_of_mut!((*This).element.node), eid, event, prevent_default);
}

unsafe extern "C" fn HTMLAnchorElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let mut This: *mut HTMLAnchorElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsanchor.is_null() {
        note_cc_edge(
            (*This).nsanchor as *mut nsISupports,
            b"This->nsanchor\0" as *const u8 as *const ::core::ffi::c_char,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLAnchorElement_unlink(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLAnchorElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsanchor.is_null() {
        let mut nsanchor: *mut nsIDOMHTMLAnchorElement = (*This).nsanchor;

        (*This).nsanchor = core::ptr::null_mut();
        nsIDOMHTMLAnchorElement_Release(nsanchor);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLAnchorElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLAnchorElement;
    let mut nsres: nsresult;
    ret = heap_alloc_zero(core::mem::size_of::<HTMLAnchorElement>() as usize) as *mut HTMLAnchorElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLAnchorElement_iface.lpVtbl = &raw const HTMLAnchorElementVtbl;
    (*ret).element.node.vtbl = &raw const HTMLAnchorElementImplVtbl;
    HTMLElement_Init(&raw mut (*ret).element, doc, nselem, &raw mut HTMLAnchorElement_dispex);
    nsres = nsIDOMHTMLElement_QueryInterface(nselem, &raw const IID_nsIDOMHTMLAnchorElement, &raw mut (*ret).nsanchor as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);
    *elem = &raw mut (*ret).element;
    return S_OK;
}

// COM vtable tables — generated from htmlanchor.c by vtbl_gen.py
/// htmlanchor.c:632 `static const IHTMLAnchorElementVtbl HTMLAnchorElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAnchorElementVtbl: IHTMLAnchorElementVtbl = IHTMLAnchorElementVtbl {
    QueryInterface: Some(HTMLAnchorElement_QueryInterface),
    AddRef: Some(HTMLAnchorElement_AddRef),
    Release: Some(HTMLAnchorElement_Release),
    GetTypeInfoCount: Some(HTMLAnchorElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLAnchorElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLAnchorElement_GetIDsOfNames),
    Invoke: Some(HTMLAnchorElement_Invoke),
    put_href: Some(HTMLAnchorElement_put_href),
    get_href: Some(HTMLAnchorElement_get_href),
    put_target: Some(HTMLAnchorElement_put_target),
    get_target: Some(HTMLAnchorElement_get_target),
    put_rel: Some(HTMLAnchorElement_put_rel),
    get_rel: Some(HTMLAnchorElement_get_rel),
    put_rev: Some(HTMLAnchorElement_put_rev),
    get_rev: Some(HTMLAnchorElement_get_rev),
    put_urn: Some(HTMLAnchorElement_put_urn),
    get_urn: Some(HTMLAnchorElement_get_urn),
    put_Methods: Some(HTMLAnchorElement_put_Methods),
    get_Methods: Some(HTMLAnchorElement_get_Methods),
    put_name: Some(HTMLAnchorElement_put_name),
    get_name: Some(HTMLAnchorElement_get_name),
    put_host: Some(HTMLAnchorElement_put_host),
    get_host: Some(HTMLAnchorElement_get_host),
    put_hostname: Some(HTMLAnchorElement_put_hostname),
    get_hostname: Some(HTMLAnchorElement_get_hostname),
    put_pathname: Some(HTMLAnchorElement_put_pathname),
    get_pathname: Some(HTMLAnchorElement_get_pathname),
    put_port: Some(HTMLAnchorElement_put_port),
    get_port: Some(HTMLAnchorElement_get_port),
    put_protocol: Some(HTMLAnchorElement_put_protocol),
    get_protocol: Some(HTMLAnchorElement_get_protocol),
    put_search: Some(HTMLAnchorElement_put_search),
    get_search: Some(HTMLAnchorElement_get_search),
    put_hash: Some(HTMLAnchorElement_put_hash),
    get_hash: Some(HTMLAnchorElement_get_hash),
    put_onblur: Some(HTMLAnchorElement_put_onblur),
    get_onblur: Some(HTMLAnchorElement_get_onblur),
    put_onfocus: Some(HTMLAnchorElement_put_onfocus),
    get_onfocus: Some(HTMLAnchorElement_get_onfocus),
    put_accessKey: Some(HTMLAnchorElement_put_accessKey),
    get_accessKey: Some(HTMLAnchorElement_get_accessKey),
    get_protocolLong: Some(HTMLAnchorElement_get_protocolLong),
    get_mimeType: Some(HTMLAnchorElement_get_mimeType),
    get_nameProp: Some(HTMLAnchorElement_get_nameProp),
    put_tabIndex: Some(HTMLAnchorElement_put_tabIndex),
    get_tabIndex: Some(HTMLAnchorElement_get_tabIndex),
    focus: Some(HTMLAnchorElement_focus),
    blur: Some(HTMLAnchorElement_blur),
};

/// htmlanchor.c:764 `static const NodeImplVtbl HTMLAnchorElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAnchorElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLAnchorElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLAnchorElement_handle_event),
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
    traverse: Some(HTMLAnchorElement_traverse),
    unlink: Some(HTMLAnchorElement_unlink),
    is_text_edit: None,
};
